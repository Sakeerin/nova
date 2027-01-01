//! The tests of the self-hosted lexer (spec
//! `docs/superpowers/specs/2026-10-30-phase-5-1-the-lexer-the-parser-and-the-ast-design.md`
//! §3 and §6.2, ADR 0051):
//!
//! - S0's hidden `nova parse --dump-tokens FILE…`: absent from `--help`, a
//!   header per file, and `IOERR` with the exit code 2 for a file it cannot
//!   read;
//! - N's own `@test`s, which `nova test` runs in `selfhost/`: as many must
//!   pass as its sources hold;
//! - the differential: N, the Nova package in `selfhost/`, built once by
//!   `nova build`, must print the same token dump as S0, byte for byte, on
//!   every `.nova` file of the repository and N's own sources, also with a
//!   Windows checkout's line endings; on the fixed cases in
//!   `tests/selfhost/cases/`; on the edge inputs; and on the fuzzer's soup
//!   and mutated corpus files from fixed seeds (`tests/selfhost/fuzz.rs`).
//!
//! 5.1b (spec §4, ADR 0052): the hidden `nova parse --dump-ast FILE…`, and
//! N's `selfhost ast FILE…`, which must print the same tree, errors and
//! notes byte for byte on every input set above, the token dump's beside
//! it, and must each name every kind of node somewhere in the corpus and
//! the cases; the error cases in `tests/selfhost/cases/`, the lexer's and
//! the parser's tests' inline sources; the deep inputs, through both
//! differentials, through S0's `parse --check` and `check`, which must meet
//! the depth limit, P0002, and never overflow their stack, and through N on
//! a 1 MB main thread, Windows' size, at 128 and 129 levels; and S0's
//! big-stack thread, which keeps a panic's message and exit code, and
//! leaves `nova run`'s program on the main thread.
//!
//! 5.2a (spec
//! `docs/superpowers/specs/2026-11-02-phase-5-2-the-loader-and-the-resolver-design.md`
//! §3.4–§3.7; ADR 0053): S0's hidden `nova check --dump-resolution FILE…`
//! and `--std`, absent from `--help`, with every other `check` command
//! line parsed as before; and N's `selfhost resolve --std DIR FILE…` and
//! `--std-part`, which must print the same resolution dump byte for byte,
//! with the same exit codes: std's part once; every loose corpus program,
//! each file run alone or a root with the sibling files it imports
//! (packages are 5.2b's); the resolver's error cases in
//! `tests/selfhost/cases/resolve/`; and the name-level fuzzer's inputs
//! from fixed seeds, among which every resolver code `check` can give
//! natively occurs. Every form of the dump appears in those dumps.
//!
//! 5.2b (spec §4; ADR 0054): S0's hidden dump also takes a package's
//! module as a root (a file directly in a package's `src/` or `tests/`),
//! `--target wasm`, and `--test`, `nova test`'s resolution; std's WASM and
//! test-mode parts, the corpus's packages, its WASM programs and its files
//! with tests, the cases of each mode (`cases/resolve-wasm/`,
//! `cases/resolve-test/`) and the name fuzzer's package, WASM and
//! test-mode inputs go through it, among which every one of the resolver's
//! 11 codes, E0004 and E0001's two notes occur. N's `selfhost resolve`
//! takes the same roots, `--target wasm` and `--test`, and must print the
//! same dump of each, byte for byte, with `\` read as `/` in the paths of
//! E0004's and E0093's messages on Windows; a manifest N's minimal reader
//! refuses stops it, with a message, and no input of the differential has
//! one.
//!
//! 5.3a (spec
//! `docs/superpowers/specs/2026-11-06-phase-5-3-the-type-checker-and-hir-design.md`
//! §3; ADR 0055): S0's hidden `nova check --dump-hir FILE…` and `--std`,
//! absent from `--help`, print each root's resolution, the type checker's
//! item tables and the diagnostics so far, and N's `selfhost hir --std DIR
//! FILE…` and `--std-part` must print the same dump byte for byte, with
//! the same exit codes: std's three parts, the corpus in each mode, the
//! type checker's cases of each mode (`cases/check/`, `cases/check-wasm/`,
//! `cases/check-test/`) and the type fuzzer's item mutations, among which
//! every item code occurs.
//!
//! 5.3b (spec §4; ADR 0056): the dump goes on to every function the type
//! checker built, its locals and its typed body, and N checks every body
//! as S0 does: the same full dump on every input set above, the cases with
//! both line endings too, the body fuzzer's inputs, and 45 programs nested
//! 128 levels deep, or as deep as the parser takes them, which N checks on
//! a 1 MB main thread; each of the type checker's 39 codes occurs, and N
//! given a std whose items or bodies give a diagnostic checks std for each
//! program.
//!
//! 5.4 (spec
//! `docs/superpowers/specs/2026-11-14-phase-5-4-mir-design.md` §3, §7; ADR
//! 0057): S0's hidden `nova check --dump-mir FILE…`, absent from `--help`,
//! prints each root's MIR natively, after the async transform or, with
//! `--before-async`, before it. N's `selfhost mir --std DIR [--before-async]
//! FILE…` must print the after form byte for byte, with the same exit
//! codes, on the native corpus's roots that run, the HIR cases that reach
//! MIR and MIR's cases (`cases/mir/`), with both line endings, and the
//! before form on those whose after form holds a poll function, the
//! transform's work; elsewhere the two forms are equal, which S0's dumps
//! show. The dumps must be well formed and hold every native form and
//! every code MIR gives from source. So must the MIR fuzzer's inputs, loose
//! corpus programs given generic instances, awaits, match shapes and
//! closures, each of which lowers clean, each kind in at least ten; and 25
//! programs nested 128 levels deep, or as deep as the parser takes them,
//! in bodies that lowering and the specializer walk and in an instance's
//! type argument, which N lowers on a 1 MB main thread.
//!
//! 5.5a (spec
//! `docs/superpowers/specs/2026-11-18-phase-5-5a-the-ll-emitter-design.md`
//! §3, §6): S0's after form is `nova check --dump-mir --ll FILE…`, each
//! root that lowered followed by its `.ll`, `(Ll ok)` and what `build
//! --release` writes, or `(Ll error "…")`, wherever the after form runs;
//! [`split_ll`] cuts the `.ll` off after the comparison, so 5.4's checks
//! read 5.4's text. N's after form is `selfhost mir --std DIR --ll FILE…`,
//! and the `.ll` is compared byte for byte with the rest of the dump; on
//! S0's side it is checked too: present exactly when the root lowered, an
//! error nowhere (the float `%` case's, until 6.3), and every form the
//! emitter handles occurring in it, or listed unreachable
//! ([`LL_UNREACHABLE`]). The `.ll`
//! equals `build --release`'s intermediate on a few programs. A
//! difference in it is reported by its line, `define` and block.
//!
//! 5.5b (spec
//! `docs/superpowers/specs/2026-11-19-phase-5-5b-the-driver-and-linking-design.md`
//! §6.2): N's `selfhost build FILE -o OUT --release --std DIR` writes the
//! `.ll`, runs `clang` and `cc` on it and leaves a binary.
//! [`s1_builds_the_golden_suite`], ignored here and run by CI's Selfhost
//! job on its Linux leg, builds every golden program `release_golden_suite`
//! walks with it, runs each with the tables both files include
//! (`golden/shared.rs`), and holds each binary equal to S0 `build
//! --release`'s, byte for byte. N's `selfhost check FILE --std DIR` prints
//! each diagnostic's header and loci (§4). On a probe set (§6.3) both
//! commands answer as S0's do: the same stdout, exit code and files left
//! behind, and N's stderr S0's as [`extracted_stderr`] extracts it;
//! [`n_build_and_check_answer_as_s0_does`] here, on every system, with no
//! `clang`, and [`n_build_answers_as_s0_does_with_clang`], ignored here and
//! run beside the golden walk.
//!
//! 5.6a (spec
//! `docs/superpowers/specs/2026-11-22-phase-5-6a-the-bootstrap-gate-design.md`
//! §3, §4; ADR 0060): [`the_bootstrap_holds_s1_s2_s3`], ignored here and
//! run by CI's Selfhost job on its Linux leg in a step of its own, builds
//! the chain in order, S1 by S0 `--release`, S2 by S1 and S3 by S2, one
//! `-o` basename, and holds N's `.ll` from S1 and S2 equal to S0's and
//! S1 == S2 == S3, byte for byte.
//!
//! `NOVA_SELFHOST_FUZZ=SEED:COUNT` runs a longer search locally, never in
//! CI. Every input that finds a difference becomes a fixed case.
//!
//! Each run builds N into a fixed directory under the system temp
//! directory, so the source tree gets no `target/`, and writes its inputs to
//! fixed directories there too. `nova build`, `nova test` and each side on
//! each batch are killed if they run past [`CHILD_LIMIT`].
//!
//! The target says `test = false`: `cargo test --workspace` skips this
//! file and `cargo test --workspace --test selfhost` runs it. CI runs it in
//! a job of its own on each system, N linked against a release runtime,
//! and N's own tests once more on the debug runtime (ADR 0055 §15), S0
//! built at `opt-level = 1` (ADR 0056 §14).

#[path = "selfhost/compare.rs"]
mod compare;
#[path = "selfhost/fuzz.rs"]
mod fuzz;
#[path = "golden/shared.rs"]
mod golden;

use std::env::consts::EXE_SUFFIX;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::OnceLock;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use compare::{first_difference, report, settle_paths, Dump, AST, TOKENS};
use fuzz::SplitMix64;
use golden::{
    golden_dir, golden_programs, quoted_stderr, run_golden, run_within_limit,
    RELEASE_GOLDEN_EXCLUDED,
};

/// How many files one process lexes.
const BATCH: usize = 50;

/// The fixed seeds and counts every run checks: 6,000 inputs of soup and
/// 750 mutated corpus files through the token dump, and 2,000 of the soup's
/// ([`AST_SOUP_SEED`]'s) and all 750 mutated files through the AST dump
/// too. Measured on a 4-core Linux machine, debug build: the whole file ran
/// in about 10 s with the token dump alone, building N included, and runs
/// in about 21 s (about 50 s of CPU) with the AST dump; all the soup through
/// both would add about 1 s of CPU.
const SOUP_SEEDS: [u64; 3] = [1, 2, 3];
const SOUP_COUNT: usize = 2000;
/// The one soup seed whose inputs go through the AST dump as well: soup is
/// made for the lexer, and most of it is one parse error after another, so
/// a third of it is kept for the parser, and its time for the mutations.
const AST_SOUP_SEED: u64 = 1;
const MUTATION_SEEDS: [u64; 3] = [101, 102, 103];
const MUTATION_COUNT: usize = 250;

/// The deep inputs' seeds, and how many of each seed's are mixed: with
/// every other kind at each of five depths, 90 inputs a seed.
const DEEP_SEEDS: [u64; 2] = [201, 202];
const DEEP_MIXED: usize = 20;

/// Words of each of the eleven lex errors' messages, no other's
/// (nova-lexer's `error.rs`).
const LEX_ERRORS: [&str; 11] = [
    "unterminated string literal",
    "unterminated string interpolation",
    "unterminated block comment",
    "invalid escape sequence",
    "invalid unicode escape sequence",
    "expected `\"` after the `#`s of a raw string",
    "invalid number `",
    "is too large for an `Int`",
    "is too large for a `Float`",
    "a carriage return with no line feed after it",
    "unexpected character",
];

/// The repository, two levels above this crate.
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..")
}

/// How long one process a test starts may run: `nova test`, `nova build`,
/// or one side on one batch. Most take a second or two here; the HIR
/// dumps' children start together, and on a loaded machine with four CPUs
/// take about two minutes, and CI's Windows runners are slower still. A
/// lexer that loops forever fails its test at this limit rather than
/// holding CI for hours.
const CHILD_LIMIT: Duration = Duration::from_secs(300);

/// `cmd`'s output, as `Command::output` gives it, if it exits and its
/// stdout and stderr close within `limit`; otherwise an error that names it
/// by `what`. Its stdout and stderr are read on threads of their own, so a
/// child that fills a pipe cannot stall the wait; its stdin is what `cmd`
/// sets.
/// - Past the limit, or if it cannot be waited for, it is killed. `kill`
///   reaches the child alone, not a process it started: an N `@test` that
///   looped would leave its test process running, orphaned, when
///   `nova test` is killed, but that process holds none of these pipes,
///   since `nova test` reads its output itself.
/// - After it exits, its pipes are read to their end within what is left
///   of the limit ([`read_by`]): a process it started may still hold them
///   open, and that is reported rather than waited for. After a kill the
///   readers are not waited for at all.
fn output_within(cmd: &mut Command, limit: Duration, what: &str) -> Result<Output, String> {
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
        .map_err(|e| format!("{what} could not start: {e}"))?;
    let stdout = drain(child.stdout.take());
    let stderr = drain(child.stderr.take());
    let deadline = Instant::now() + limit;
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if Instant::now() < deadline => std::thread::sleep(Duration::from_millis(5)),
            Ok(None) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(format!("{what} did not finish within {limit:?}: killed"));
            }
            Err(e) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(format!("{what} could not be waited for: {e}: killed"));
            }
        }
    };
    let [stdout, stderr] = read_by([stdout, stderr], deadline).ok_or_else(|| {
        format!(
            "{what} exited ({status}), but its stdout or stderr was still open at \
             {limit:?}: a process it started holds it"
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

fn nova() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_nova"))
}

/// A fresh, empty directory under the system temp dir. Its name is fixed,
/// so each run replaces the last run's.
fn fresh_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("nova-selfhost-{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("create the test directory");
    dir
}

#[test]
fn the_token_dump_flag_is_hidden() {
    let help = Command::new(nova())
        .args(["parse", "--help"])
        .output()
        .expect("run nova parse --help");
    let help = String::from_utf8_lossy(&help.stdout);
    assert!(help.contains("--check"), "{help}");
    assert!(!help.contains("dump-tokens"), "{help}");
    // A second file without the flag is refused as it was before the flag.
    let extra = Command::new(nova())
        .args(["parse", "a.nova", "b.nova"])
        .output()
        .expect("run nova parse");
    let stderr = String::from_utf8_lossy(&extra.stderr);
    assert_eq!(extra.status.code(), Some(2), "{stderr}");
    assert!(
        stderr.contains("unexpected argument 'b.nova' found"),
        "{stderr}"
    );
    assert!(!stderr.contains("dump-tokens"), "{stderr}");
    // Its usage line names the binary by the file name it was run by, as
    // clap's own errors do: here a link to `nova` under another name.
    let renamed = fresh_dir("renamed").join(format!("nova-renamed{EXE_SUFFIX}"));
    if std::fs::hard_link(nova(), &renamed).is_err() {
        std::fs::copy(nova(), &renamed).expect("copy nova");
    }
    // A copy, closed as it is, may still be open for writing in a child
    // that another test's thread forked meanwhile and has not yet exec'd:
    // running it then fails with ETXTBSY (26) until that child execs.
    let mut tries = 0;
    let extra = loop {
        match Command::new(&renamed)
            .args(["parse", "a.nova", "b.nova"])
            .output()
        {
            Err(e) if cfg!(unix) && e.raw_os_error() == Some(26) && tries < 50 => {
                tries += 1;
                std::thread::sleep(Duration::from_millis(100));
            }
            out => break out.expect("run nova under another name"),
        }
    };
    let stderr = String::from_utf8_lossy(&extra.stderr);
    let usage = format!("\nUsage: nova-renamed{EXE_SUFFIX} parse [OPTIONS] <FILE>\n");
    assert!(stderr.contains(&usage), "{stderr}");
    // An empty further file is refused in clap's words as well, naming the
    // first file after FILE, never the hidden list.
    for (args, named) in [
        (&["parse", "a.nova", ""][..], ""),
        (&["parse", "a.nova", "b.nova", ""], "b.nova"),
        (&["parse", "--ast", "a.nova", ""], ""),
    ] {
        let extra = Command::new(nova())
            .args(args)
            .output()
            .expect("run nova parse");
        let stderr = String::from_utf8_lossy(&extra.stderr);
        assert_eq!(extra.status.code(), Some(2), "{args:?}: {stderr}");
        assert_eq!(
            stderr,
            format!(
                "error: unexpected argument '{named}' found\n\n\
                 Usage: nova{EXE_SUFFIX} parse [OPTIONS] <FILE>\n\n\
                 For more information, try '--help'.\n"
            ),
            "{args:?}"
        );
    }
    // A first argument with no file name in UTF-8 gives clap no name, and
    // its usage line says `parse` alone. Only Unix's `Command` sets it.
    #[cfg(unix)]
    {
        use std::ffi::OsStr;
        use std::os::unix::ffi::OsStrExt;
        use std::os::unix::process::CommandExt;
        for arg0 in [&b""[..], b"/", b"..", b"\xff\xfe"] {
            let extra = Command::new(nova())
                .arg0(OsStr::from_bytes(arg0))
                .args(["parse", "a.nova", "b.nova"])
                .output()
                .expect("run nova with another first argument");
            let stderr = String::from_utf8_lossy(&extra.stderr);
            assert!(
                stderr.contains("\nUsage: parse [OPTIONS] <FILE>\n"),
                "{arg0:?}: {stderr}"
            );
        }
    }
    // The flag takes neither `--ast` nor `--check`.
    for other in ["--ast", "--check"] {
        let both = Command::new(nova())
            .args(["parse", "--dump-tokens", other, "a.nova"])
            .output()
            .expect("run nova parse");
        let stderr = String::from_utf8_lossy(&both.stderr);
        assert_eq!(both.status.code(), Some(2), "{other}: {stderr}");
        assert!(stderr.contains("cannot be used with"), "{other}: {stderr}");
    }
}

/// Each file's dump follows a header with its path as given; a file that
/// cannot be read is `IOERR` and its kind, the files after it are dumped,
/// and the exit code is 2.
#[test]
fn the_token_dump_has_a_header_per_file_and_ioerr_for_a_missing_one() {
    let dir = fresh_dir("headers");
    std::fs::write(dir.join("a.nova"), "let a = 1\n").expect("write a.nova");
    std::fs::write(dir.join("b.nova"), "b").expect("write b.nova");
    let out = Command::new(nova())
        .current_dir(&dir)
        .args(["parse", "--dump-tokens", "a.nova", "missing.nova", "b.nova"])
        .output()
        .expect("run nova parse --dump-tokens");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        "== a.nova\n0 3 Let\n4 5 Ident \"a\"\n6 7 Eq\n8 9 Int 1 PD\n10 10 Eof NL\n\
         == missing.nova\nIOERR NotFound\n\
         == b.nova\n0 1 Ident \"b\"\n1 1 Eof\n"
    );
    assert_eq!(out.status.code(), Some(2));
}

/// How many `@test` functions N's sources hold: the lines that are `@test`
/// in the `.nova` files of `selfhost/src/` and `selfhost/tests/`.
fn selfhost_test_count() -> usize {
    let mut count = 0;
    for sub in ["src", "tests"] {
        let Ok(entries) = std::fs::read_dir(root().join("selfhost").join(sub)) else {
            continue;
        };
        for entry in entries {
            let path = entry.expect("read a directory entry").path();
            if path.extension().is_some_and(|e| e == "nova") {
                let text = std::fs::read_to_string(&path).expect("read an N source");
                count += text.lines().filter(|l| l.trim() == "@test").count();
            }
        }
    }
    assert!(count > 0, "no @test in selfhost/");
    count
}

/// N's own `@test`s. `nova test` writes nothing into the package, so it
/// runs in place. Each one must pass, so as many must pass as the sources
/// hold: a run of no test at all fails.
#[test]
fn the_selfhost_tests_pass() {
    let home = fresh_dir("test-home");
    let out = output_within(
        Command::new(nova())
            .current_dir(root().join("selfhost"))
            .env("NOVA_HOME", &home)
            .arg("test")
            .stdin(Stdio::null()),
        CHILD_LIMIT,
        "nova test in selfhost/",
    )
    .unwrap_or_else(|e| panic!("{e}"));
    let stdout = String::from_utf8_lossy(&out.stdout);
    let all = format!(" {} passed; 0 failed;", selfhost_test_count());
    assert!(
        out.status.success() && stdout.contains(&all),
        "`{all}` is not in:\n{stdout}{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

/// N, built once per test binary by `nova build -o` into a fixed temporary
/// directory, from `selfhost/` in place: `-o` keeps the build out of the
/// source tree.
fn selfhost() -> &'static Path {
    static BUILT: OnceLock<Result<PathBuf, String>> = OnceLock::new();
    once(&BUILT, build_selfhost)
}

/// What `cell` holds, made by `make` the first time any test asks. A
/// failure is kept too, so it is made once and every test that asks
/// reports it, rather than each running the failed build again.
fn once(
    cell: &OnceLock<Result<PathBuf, String>>,
    make: impl FnOnce() -> Result<PathBuf, String>,
) -> &Path {
    match cell.get_or_init(make) {
        Ok(path) => path,
        Err(e) => panic!("{e}"),
    }
}

fn build_selfhost() -> Result<PathBuf, String> {
    let out = fresh_dir("build");
    let home = fresh_dir("home");
    let exe = out.join(format!("selfhost{EXE_SUFFIX}"));
    let built = output_within(
        Command::new(nova())
            .current_dir(root().join("selfhost"))
            .env("NOVA_HOME", &home)
            .arg("build")
            .arg("-o")
            .arg(&exe)
            .stdin(Stdio::null()),
        CHILD_LIMIT,
        "nova build of selfhost/",
    )?;
    if !built.status.success() {
        return Err(format!(
            "nova build of selfhost/ failed:\n{}{}",
            String::from_utf8_lossy(&built.stdout),
            String::from_utf8_lossy(&built.stderr)
        ));
    }
    Ok(exe)
}

/// Every `.nova` file under `dir`, as paths relative to `root` with `/`
/// between their parts, skipping directories named `target` or
/// `node_modules`, directories whose names begin with `.`, symbolic links,
/// and the directories in `skip`.
fn nova_files(root: &Path, dir: &Path, skip: &[PathBuf], out: &mut Vec<String>) {
    let mut entries: Vec<_> = std::fs::read_dir(dir)
        .expect("read a directory")
        .map(|e| e.expect("read a directory entry"))
        .collect();
    entries.sort_by_key(|e| e.file_name());
    for e in entries {
        let name = e.file_name().to_string_lossy().into_owned();
        let kind = e.file_type().expect("a file type");
        let path = e.path();
        if kind.is_dir() {
            let skipped = name == "target"
                || name == "node_modules"
                || name.starts_with('.')
                || skip.contains(&path);
            if !skipped {
                nova_files(root, &path, skip, out);
            }
        } else if kind.is_file() && name.ends_with(".nova") {
            let rel = path.strip_prefix(root).expect("under the root");
            let parts: Vec<String> = rel
                .components()
                .map(|c| c.as_os_str().to_string_lossy().into_owned())
                .collect();
            out.push(parts.join("/"));
        }
    }
}

/// The corpus: every `.nova` file of the repository outside `selfhost/` and
/// the fixed cases (which their own test runs), sorted, then N's own
/// sources.
fn corpus() -> Vec<String> {
    let root = root();
    let mut files = Vec::new();
    let skip = [root.join("selfhost"), cases_dir()];
    nova_files(&root, &root, &skip, &mut files);
    let mut own = Vec::new();
    for sub in ["src", "tests"] {
        let dir = root.join("selfhost").join(sub);
        if dir.is_dir() {
            nova_files(&root, &dir, &[], &mut own);
        }
    }
    files.extend(own);
    files
}

fn cases_dir() -> PathBuf {
    root()
        .join("crates")
        .join("nova-cli")
        .join("tests")
        .join("selfhost")
        .join("cases")
}

/// One side's run over one batch: its output, as bytes, and exit code.
struct Run {
    stdout: Vec<u8>,
    code: Option<i32>,
    stderr: String,
}

/// A batch, named for a report: the command, and how many files from which.
fn batch_name(program: &Path, args: &[&str], files: &[String]) -> String {
    format!(
        "{} {} on the batch of {} files from {}",
        program.display(),
        args.join(" "),
        files.len(),
        files.first().map_or("(none)", String::as_str)
    )
}

/// `program` with `args` on `files`, within [`CHILD_LIMIT`]. A resolution
/// dump's stdout, S0's or N's, is settled here ([`settled_stdout`]), so
/// every comparison of the two sides that runs them through `run` takes
/// it settled.
fn run(program: &Path, args: &[&str], dir: &Path, files: &[String]) -> Result<Run, String> {
    let out = output_within(
        Command::new(program)
            .current_dir(dir)
            .args(args)
            .args(files)
            .stdin(Stdio::null()),
        CHILD_LIMIT,
        &batch_name(program, args, files),
    )?;
    Ok(Run {
        stdout: settled_stdout(args, out.stdout, cfg!(windows)),
        code: out.status.code(),
        stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
    })
}

/// `stdout` of a run with `args` as S0's and N's are compared: a
/// resolution dump's, S0's `check --dump-resolution` or N's `resolve`, a
/// HIR dump's, S0's `check --dump-hir` or N's `hir` (5.3a), or a MIR
/// dump's, S0's `check --dump-mir` or N's `mir` (5.4),
/// with `\` read as `/` in the paths of E0004's and E0093's messages on
/// `windows` ([`settle_paths`], ADR 0054 §7); any other as it is.
fn settled_stdout(args: &[&str], stdout: Vec<u8>, windows: bool) -> Vec<u8> {
    // The HIR dump prints the loader's diagnostics too (5.3a, spec 5.3
    // §3.6): S0's `check --dump-hir` and N's `hir` are settled alike. The
    // MIR dump runs the loader too (5.4, spec §7.2), and no message of
    // MIR's names a path, so nothing changes in it today; one rule covers
    // every dump that runs the loader.
    if args.starts_with(RESOLUTION_S0)
        || args.starts_with(HIR_S0)
        || args.starts_with(MIR_S0)
        || matches!(args.first(), Some(&"resolve" | &"hir" | &"mir"))
    {
        settle_paths(&stdout, windows)
    } else {
        stdout
    }
}

/// One batch, `files` relative to `dir`, through `nova` and `selfhost` with
/// `dump`'s arguments: S0's output, or the report of where the two part,
/// in their dumps or in their exit codes, both of which must be `code`. The
/// report gives both exit codes and the start of anything either side
/// wrote to stderr, so a side that crashed or printed nothing says so; a
/// side that runs past the limit is killed and reported with the batch.
/// A resolution dump's paths in E0004's and E0093's messages are compared
/// with `\` read as `/` on Windows, as [`run`] settles them.
fn compare_batch(
    dump: &Dump,
    dir: &Path,
    files: &[String],
    code: i32,
    nova: &Path,
    selfhost: &Path,
) -> Result<String, String> {
    // The two sides run at once.
    let (s0, n) = std::thread::scope(|scope| {
        let s0 = scope.spawn(|| run(nova, dump.s0, dir, files));
        let n = run(selfhost, dump.n, dir, files);
        (s0.join().expect("S0's thread"), n)
    });
    let (s0, n) = (s0?, n?);
    let mismatch = first_difference(&s0.stdout, &n.stdout);
    if mismatch.is_none() && s0.code == Some(code) && n.code == Some(code) {
        return Ok(String::from_utf8_lossy(&s0.stdout).into_owned());
    }
    let mut text = match &mismatch {
        Some(m) => report(m, dump, dir, nova, selfhost),
        None => format!("the dumps agree on {files:?}, but not the exit codes"),
    };
    let shown =
        |c: Option<i32>| c.map_or("none (killed by a signal)".to_string(), |c| c.to_string());
    text.push_str(&format!(
        "\nexit codes, each must be {code}: S0 {}, N {}",
        shown(s0.code),
        shown(n.code)
    ));
    for (side, stderr) in [("S0", &s0.stderr), ("N", &n.stderr)] {
        if !stderr.trim().is_empty() {
            let start: Vec<&str> = stderr.lines().take(40).collect();
            text.push_str(&format!("\n{side}'s stderr:\n{}", start.join("\n")));
        }
    }
    Err(text)
}

/// Run `files`, relative to `dir`, through S0's and N's `dump`, `batch`
/// files to a process, and fail with the report of the first difference.
/// Both sides must exit with `code`. Returns S0's output.
fn agree_on(dump: &Dump, dir: &Path, files: &[String], batch: usize, code: i32) -> String {
    let (nova, selfhost) = (nova(), selfhost());
    let mut all = String::new();
    for chunk in files.chunks(batch) {
        match compare_batch(dump, dir, chunk, code, &nova, selfhost) {
            Ok(out) => all.push_str(&out),
            Err(report) => panic!("{report}"),
        }
    }
    all
}

/// [`agree_on`] the token dump, then the AST dump (ADR 0052): every input
/// set goes through both. Returns S0's token dump, then its AST dump.
fn agree(dir: &Path, files: &[String], batch: usize, code: i32) -> String {
    let tokens = agree_on(&TOKENS, dir, files, batch, code);
    let ast = agree_on(&AST, dir, files, batch, code);
    tokens + &ast
}

/// Which dumps an input set goes through.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Dumps {
    /// 5.1a's token dump.
    Tokens,
    /// The token dump, then 5.1b's AST dump.
    TokensAndAst,
    /// 5.2a's resolution dump, each input a program's root beside
    /// [`fuzz::NAME_SIBLINGS`].
    Resolution,
}

/// Write `inputs` to a fixed directory named after `name`, as
/// `f00000.nova` and on, and check that both sides agree on them through
/// `dumps`. Returns S0's output: its token dump and, with the AST dump, its
/// AST dump after it; or its resolution dump. The fuzzer's generators all
/// come through here, 5.1b's deep nesting and 5.2a's name fuzzer included.
fn agree_on_inputs(name: &str, inputs: &[String], dumps: Dumps) -> String {
    if dumps == Dumps::Resolution {
        let (dir, files) = write_name_inputs(name, inputs);
        return agree_on_resolution(&dir, &files, 0);
    }
    let dir = fresh_dir(name);
    let mut files = Vec::with_capacity(inputs.len());
    for (i, input) in inputs.iter().enumerate() {
        let file = format!("f{i:05}.nova");
        std::fs::write(dir.join(&file), input).expect("write a fuzz input");
        files.push(file);
    }
    match dumps {
        Dumps::TokensAndAst => agree(&dir, &files, 100, 0),
        _ => agree_on(&TOKENS, &dir, &files, 100, 0),
    }
}

/// `count` mutated files from `seed`, each one of `files`, under `root`,
/// that the seed picks. The files are picked from their sorted list and
/// read with each `\r\n` as `\n`, so a seed gives the same inputs on every
/// system, a Windows checkout's line endings included, for the same files;
/// an untracked local `.nova` file is one more to pick, and changes them.
fn mutations_of(root: &Path, files: &[String], seed: u64, count: usize) -> Vec<String> {
    let mut files = files.to_vec();
    files.sort();
    let mut rng = SplitMix64::new(seed);
    (0..count)
        .map(|_| {
            let file = rng.pick(&files);
            let source = std::fs::read_to_string(root.join(file))
                .expect("read a corpus file")
                .replace("\r\n", "\n");
            fuzz::mutate(&mut rng, &source)
        })
        .collect()
}

/// The mutated corpus: [`mutations_of`] the corpus.
fn mutations(seed: u64, count: usize) -> Vec<String> {
    mutations_of(&root(), &corpus(), seed, count)
}

/// The corpus as a Windows checkout has it, written to a fixed directory
/// named after `name`: git's `core.autocrlf`, which GitHub's Windows
/// runners set, writes each `\n` of a text file as `\r\n`, and leaves a
/// file that already holds a `\r` as it is. Returns the directory and the
/// files, relative to it.
fn windows_corpus(name: &str) -> (PathBuf, Vec<String>) {
    let root = root();
    let dir = fresh_dir(name);
    let files = corpus();
    for file in &files {
        let text = std::fs::read(root.join(file)).expect("read a corpus file");
        let path = dir.join(file);
        std::fs::create_dir_all(path.parent().expect("a parent")).expect("create a directory");
        std::fs::write(&path, crlf(text)).expect("write a corpus file");
    }
    (dir, files)
}

/// `text` as git's `core.autocrlf` checks it out ([`windows_corpus`]):
/// each `\n` as `\r\n`, unless it already holds a `\r`.
fn crlf(text: Vec<u8>) -> Vec<u8> {
    if text.contains(&b'\r') {
        return text;
    }
    let mut out = Vec::with_capacity(text.len() + text.len() / 16);
    for &b in &text {
        if b == b'\n' {
            out.push(b'\r');
        }
        out.push(b);
    }
    out
}

/// The corpus's and the fixed cases' dumps, each compared once a run
/// ([`agree`], from the repository): their files and S0's AST dump, which
/// is N's. `the_corpus_dumps_agree`, `the_fixed_cases_agree` and
/// `every_kind_appears_in_the_dumps_of_the_corpus_and_the_cases` read the
/// same dumps, so whichever test asks first compares them and the others
/// wait for it (5.2b, ADR 0054 §9).
struct Compared {
    files: Vec<String>,
    ast: String,
}

fn compared(files: Vec<String>) -> Compared {
    let root = root();
    agree_on(&TOKENS, &root, &files, BATCH, 0);
    let ast = agree_on(&AST, &root, &files, BATCH, 0);
    Compared { files, ast }
}

/// [`Compared`] of the corpus.
fn corpus_compared() -> &'static Compared {
    static DUMPS: OnceLock<Compared> = OnceLock::new();
    DUMPS.get_or_init(|| compared(corpus()))
}

/// [`Compared`] of the fixed cases: every `.nova` file under [`cases_dir`].
fn cases_compared() -> &'static Compared {
    static DUMPS: OnceLock<Compared> = OnceLock::new();
    DUMPS.get_or_init(|| {
        let mut files = Vec::new();
        nova_files(&root(), &cases_dir(), &[], &mut files);
        compared(files)
    })
}

#[test]
fn the_corpus_dumps_agree() {
    let compared = corpus_compared();
    let files = &compared.files;
    // 281 under std/, tests/ and examples/ alone at 5.0c.
    assert!(files.len() >= 290, "only {} corpus files", files.len());
    assert!(files.iter().any(|f| f == "selfhost/src/lexer.nova"));
    // Each file's tree, so the AST dumps were compared too.
    let trees = compared
        .ast
        .lines()
        .filter(|l| l.starts_with("(File"))
        .count();
    assert_eq!(trees, files.len());
}

/// Both lexers must agree on the corpus as a Windows checkout has it
/// ([`windows_corpus`]) on every system, not on Windows alone: on each
/// file the checkout changes. On a Windows checkout, which already has
/// each `\r\n`, the copy changes no file, and `the_corpus_dumps_agree`
/// has compared those bytes (5.2b, ADR 0054 §9).
#[test]
fn the_corpus_dumps_agree_with_windows_line_endings() {
    let (dir, files) = windows_corpus("crlf");
    let root = root();
    let read = |path: PathBuf| std::fs::read(path).expect("read a corpus file");
    let changed: Vec<String> = files
        .into_iter()
        .filter(|f| read(root.join(f)) != read(dir.join(f)))
        .collect();
    if changed.is_empty() {
        let text = read(root.join("selfhost/src/lexer.nova"));
        assert!(text.windows(2).any(|w| w == b"\r\n"), "no file changed");
        return;
    }
    let dumps = agree(&dir, &changed, BATCH, 0);
    assert!(dumps.contains(" NL\n"), "the corpus has line breaks");
}

/// A seed's mutations are the same on every system: from the corpus as a
/// Windows checkout has it, listed in another order, they are the
/// corpus's.
#[test]
fn the_mutations_are_the_same_with_windows_line_endings() {
    let (dir, files) = windows_corpus("crlf-mutations");
    let mut reversed = files.clone();
    reversed.reverse();
    for seed in MUTATION_SEEDS {
        assert!(
            mutations_of(&dir, &reversed, seed, 50) == mutations_of(&root(), &files, seed, 50),
            "seed {seed} mutates the Windows checkout otherwise"
        );
    }
    // The name fuzzer's too, from the loose programs (5.2a).
    let loose = loose_corpus();
    let mut reversed = loose.clone();
    reversed.reverse();
    for seed in NAME_SEEDS {
        assert!(
            names_of(&dir, &reversed, seed, 50) == names_of(&root(), &loose, seed, 50),
            "seed {seed} name-mutates the Windows checkout otherwise"
        );
    }
    // And its WASM and package siblings' (5.2b).
    for seed in PACKAGE_NAME_SEEDS {
        assert!(
            package_names_of(&dir, &reversed, seed, PACKAGE_NAME_COUNT)
                == package_names_of(&root(), &loose, seed, PACKAGE_NAME_COUNT),
            "package seed {seed} name-mutates the Windows checkout otherwise"
        );
    }
    let wasm = loose_wasm_corpus();
    let mut reversed = wasm.clone();
    reversed.reverse();
    for seed in WASM_NAME_SEEDS {
        assert!(
            wasm_names_of(&dir, &reversed, seed, WASM_NAME_COUNT)
                == wasm_names_of(&root(), &wasm, seed, WASM_NAME_COUNT),
            "WASM seed {seed} name-mutates the Windows checkout otherwise"
        );
    }
}

#[test]
fn the_fixed_cases_agree() {
    let files = &cases_compared().files;
    assert!(files.len() >= 10, "only {} fixed cases", files.len());
}

#[test]
fn the_edge_inputs_agree() {
    agree_on_inputs("edges", &fuzz::edges(), Dumps::TokensAndAst);
}

#[test]
fn the_soup_agrees_and_holds_every_lex_error() {
    let mut dumps = String::new();
    for seed in SOUP_SEEDS {
        dumps.push_str(&agree_on_inputs(
            &format!("soup-{seed}"),
            &fuzz::soups(seed, SOUP_COUNT),
            if seed == AST_SOUP_SEED {
                Dumps::TokensAndAst
            } else {
                Dumps::Tokens
            },
        ));
    }
    // One seed's trees were compared too.
    assert!(dumps.contains("\n(File"), "no tree in the soup's dumps");
    for error in LEX_ERRORS {
        let found = dumps.lines().any(|line| {
            line.starts_with("ERR ")
                && line
                    .splitn(4, ' ')
                    .nth(3)
                    .is_some_and(|m| m.contains(error))
        });
        assert!(found, "no `{error}` in the soup of seeds {SOUP_SEEDS:?}");
    }
}

#[test]
fn the_mutated_corpus_agrees() {
    for seed in MUTATION_SEEDS {
        let out = agree_on_inputs(
            &format!("mutated-{seed}"),
            &mutations(seed, MUTATION_COUNT),
            Dumps::TokensAndAst,
        );
        // Their trees were compared too.
        assert!(out.contains("\n(File"), "seed {seed}");
    }
}

/// `NOVA_SELFHOST_FUZZ=SEED:COUNT`: COUNT inputs of soup, COUNT mutated
/// corpus files and COUNT name-mutated loose programs from SEED. Unset, as
/// in CI, it does nothing.
#[test]
fn a_longer_search_from_the_environment() {
    let Ok(spec) = std::env::var("NOVA_SELFHOST_FUZZ") else {
        return;
    };
    let (seed, count) = spec
        .split_once(':')
        .and_then(|(s, c)| Some((s.parse::<u64>().ok()?, c.parse::<usize>().ok()?)))
        .expect("NOVA_SELFHOST_FUZZ is SEED:COUNT");
    agree_on_inputs(
        "search-soup",
        &fuzz::soups(seed, count),
        Dumps::TokensAndAst,
    );
    // Mutations go in batches of 500, each from a seed of its own, so a long
    // search keeps few inputs on disk at a time; the name fuzzer's beside
    // them.
    let mut done = 0;
    while done < count {
        let n = (count - done).min(500);
        agree_on_inputs(
            "search-mutated",
            &mutations(seed.wrapping_add(done as u64), n),
            Dumps::TokensAndAst,
        );
        agree_on_inputs(
            "search-names",
            &names(seed.wrapping_add(done as u64), n),
            Dumps::Resolution,
        );
        done += n;
    }
}

#[test]
fn unreadable_files_are_reported_alike() {
    let dir = fresh_dir("unreadable");
    std::fs::write(dir.join("ok.nova"), "let x = 1\n").expect("write ok.nova");
    std::fs::write(dir.join("latin1.nova"), b"let \xe9 = 1\n").expect("write latin1.nova");
    let files = ["missing.nova", "ok.nova", "latin1.nova"].map(String::from);
    let out = agree(&dir, &files, BATCH, 2);
    assert!(
        out.starts_with("== missing.nova\nIOERR NotFound\n== ok.nova\n0 3 Let\n"),
        "{out}"
    );
    assert!(
        out.ends_with("== latin1.nova\nIOERR InvalidData\n"),
        "{out}"
    );
    // An empty path after the first is a file that is not there, on both
    // sides; an empty first one is S0's clap error (ADR 0051).
    let files = ["ok.nova", ""].map(String::from);
    let out = agree(&dir, &files, BATCH, 2);
    assert!(out.ends_with("== \nIOERR NotFound\n"), "{out}");
}

/// No file at all: both sides refuse it, print nothing on stdout and exit
/// 2, for each dump: a resolution dump needs a root (or std's part), under
/// every mode. Test mode for the WASM target is refused alike, with a root
/// or std's part (5.2b, ADR 0054): `nova test` has no target.
#[test]
fn both_sides_refuse_no_file() {
    let wasm_test = Dump {
        s0: leak_args(&[RESOLUTION_S0, &["--test", "--target", "wasm"]].concat()),
        n: leak_args(&["resolve", "--std", &std_dir(), "--test", "--target", "wasm"]),
    };
    let wasm_test_std = Dump {
        s0: leak_args(&[wasm_test.s0, &["--std"]].concat()),
        n: leak_args(&[wasm_test.n, &["--std-part"]].concat()),
    };
    // The HIR dump's (5.3a): S0's `check --dump-hir` shares the resolution
    // dump's parser, N's `hir` the resolution dump's.
    let hir_wasm_test = Dump {
        s0: leak_args(&[HIR_S0, &["--test", "--target", "wasm"]].concat()),
        n: leak_args(&[HIR_N, &["--std", &std_dir(), "--test", "--target", "wasm"]].concat()),
    };
    let hir_wasm_test_std = Dump {
        s0: leak_args(&[hir_wasm_test.s0, &["--std"]].concat()),
        n: leak_args(&[hir_wasm_test.n, &["--std-part"]].concat()),
    };
    for dump in [
        &TOKENS,
        &AST,
        resolution(),
        resolution_in(Mode::Wasm),
        resolution_in(Mode::Test),
        hir_in(Mode::Check),
        hir_in(Mode::Wasm),
        hir_in(Mode::Test),
    ] {
        let out = compare_batch(dump, &root(), &[], 2, &nova(), selfhost());
        assert_eq!(out, Ok(String::new()));
    }
    let main = ["tests/runtime/array_helpers.nova".to_string()];
    assert!(root().join(&main[0]).is_file());
    for (dump, files) in [
        (&wasm_test, &main[..]),
        (&wasm_test_std, &[]),
        (&hir_wasm_test, &main[..]),
        (&hir_wasm_test_std, &[]),
    ] {
        let out = compare_batch(dump, &root(), files, 2, &nova(), selfhost());
        assert_eq!(out, Ok(String::new()));
    }
}

/// Both hidden forms take `--test` wherever an option may stand, and agree
/// on what each shape gives, stdout and exit code (5.2b, ADR 0054 §1):
/// before or after a root, beside an empty root (not found), twice
/// (refused), and with std's part for the WASM target in either order
/// (refused, as `nova test` has no target), and with a value (refused, as
/// clap refuses one for a flag); `--target VALUE` and `--target=VALUE`, as
/// clap takes them, an empty, repeated (either way round) or unknown value
/// refused. `--std` is N's
/// `--std-part`. A `--` is left out: N reads it as a root of that name, where S0's form
/// skips it, and the harness passes none (ADR 0053 §5).
#[test]
fn both_sides_take_test_in_every_position_alike() {
    let file = "tests/runtime/array_helpers.nova";
    assert!(root().join(file).is_file());
    let std = std_dir();
    let shapes: [(&[&str], i32); 15] = [
        (&["--test", file], 0),
        (&[file, "--test"], 0),
        (&["--test", ""], 2),
        (&["--test", "--test", file], 2),
        (&["--test=true", file], 2),
        (&["--target", "", file], 2),
        (&["--target", "", "--target", "wasm", file], 2),
        (&["--target", "wasm", "--target=native", file], 2),
        (&["--target", "wasm", "--target", "native", file], 2),
        (&["--test", "--std", "--target", "wasm"], 2),
        (&["--target", "wasm", "--std", "--test"], 2),
        (&["--target=wasm", "--std"], 0),
        (&["--target=", file], 2),
        (&["--target=wasm", "--target", "wasm", "--std"], 2),
        (&["--target=bogus", file], 2),
    ];
    // Both dumps: the HIR dump's forms take what the resolution dump's
    // take (5.3a, ADR 0055).
    for ((args, code), (s0, command)) in shapes.iter().flat_map(|shape| {
        [
            (shape, (RESOLUTION_S0, &["resolve"][..])),
            (shape, (HIR_S0, HIR_N)),
        ]
    }) {
        let n: Vec<&str> = command
            .iter()
            .copied()
            .chain(["--std", std.as_str()])
            .chain(
                args.iter()
                    .map(|a| if *a == "--std" { "--std-part" } else { a }),
            )
            .collect();
        let dump = Dump {
            s0: leak_args(&[s0, *args].concat()),
            n: leak_args(&n),
        };
        if let Err(report) = compare_batch(&dump, &root(), &[], *code, &nova(), selfhost()) {
            panic!("{command:?} {args:?}: {report}");
        }
    }
}

/// A root whose package's manifest N's minimal reader refuses (ADR 0054
/// §5): S0 dumps it with the package graph's M-code, an error stopping
/// it before the loader, and N, which gives no M-code, prints nothing of
/// it, says why on stderr, naming the manifest, and exits 1. No input
/// of the differential has such a manifest; this pins what N does
/// instead of printing a partial dump.
#[test]
fn a_manifest_n_cannot_read_stops_n_with_a_message() {
    let dir = fresh_dir("resolution-refused");
    for (name, extra) in [
        ("unknown", "color = \"red\"\n"),
        ("registry", "[dependencies]\njson = \"1.0\"\n"),
    ] {
        let pkg = dir.join(name);
        std::fs::create_dir_all(pkg.join("src")).expect("create src/");
        std::fs::write(pkg.join("nova.toml"), format!("{MANIFEST}{extra}"))
            .expect("write nova.toml");
        std::fs::write(pkg.join("src").join("main.nova"), "fn main() {}\n")
            .expect("write main.nova");
        let root = format!("{name}/src/main.nova");
        let s0 = Command::new(nova())
            .current_dir(&dir)
            .args(RESOLUTION_S0)
            .arg(&root)
            .output()
            .expect("run nova check --dump-resolution");
        let stdout = String::from_utf8_lossy(&s0.stdout);
        assert_eq!(s0.status.code(), Some(0), "{name}: {stdout}");
        assert!(stdout.contains("\"M00"), "{name}: {stdout}");
        // An error among the graph's M-codes stops S0 before the loader,
        // with no module; the unknown key's warning does not.
        let stopped = format!("== {root}\n(Program target=native resolved=false)\n(Diagnostics\n");
        assert_eq!(
            stdout.starts_with(&stopped),
            name == "registry",
            "{name}: {stdout}"
        );
        // The resolution dump's, and the MIR dump's, whose root runs
        // (5.4, spec §6.3).
        for (args, command) in [
            (resolution().n, "resolve"),
            (mir_in(MirForm::After).n, "mir"),
        ] {
            let n = Command::new(selfhost())
                .current_dir(&dir)
                .args(args)
                .arg(&root)
                .output()
                .expect("run selfhost");
            let stderr = String::from_utf8_lossy(&n.stderr);
            assert_eq!(n.status.code(), Some(1), "{name} {command}: {stderr}");
            assert!(n.stdout.is_empty(), "{name} {command}");
            assert!(
                stderr.starts_with(&format!(
                    "error: selfhost {command} cannot dump {root}: {name}/nova.toml: "
                )),
                "{name} {command}: {stderr}"
            );
        }
    }
}

/// A copy of std's sources in a fresh directory named for `name`.
fn std_copy(name: &str) -> PathBuf {
    let std = fresh_dir(name);
    let from = root().join("std");
    let mut sources = Vec::new();
    nova_files(&from, &from, &[], &mut sources);
    for rel in &sources {
        let to = std.join(rel);
        std::fs::create_dir_all(to.parent().expect("a parent")).expect("create a std directory");
        std::fs::copy(from.join(rel), &to).expect("copy a std file");
    }
    std
}

/// A trait that an imported std module exports reaches each program that
/// shares std through std's exports rebased past the program's own ids
/// (ADR 0054 §9), as a function and a type do; std's `ui`, which a root
/// may import, exports none, so a copy of std whose `ui` ends with a
/// `pub trait` stands in: two loose roots of one and of three definitions
/// import `ui`, and N's dump of each lists the trait in its scope with
/// the id N's std part gives it, and is otherwise S0's, whose std is
/// built in and lacks it (the trait is std's last definition, so no
/// other id moves).
#[test]
fn a_trait_a_shared_std_module_exports_keeps_its_id_in_each_program() {
    let std = std_copy("trait-std");
    let ui = std.join("ui").join("lib.nova");
    let text = std::fs::read_to_string(&ui).expect("read ui");
    std::fs::write(&ui, format!("{text}\npub trait Shade {{}}\n")).expect("alter ui");
    let std = std.display().to_string();
    let dir = fresh_dir("trait-roots");
    let roots = ["a.nova".to_string(), "b.nova".to_string()];
    std::fs::write(dir.join(&roots[0]), "import ui\n\nfn main() {}\n").expect("write a.nova");
    std::fs::write(
        dir.join(&roots[1]),
        "import ui\n\nrecord R { n: Int }\nrecord Q { n: Int }\n\nfn main() {}\n",
    )
    .expect("write b.nova");
    let part = run(
        selfhost(),
        &["resolve", "--std", &std, "--std-part"],
        &dir,
        &[],
    )
    .expect("run N's std part");
    let part = String::from_utf8_lossy(&part.stdout);
    let id = part
        .split("(Def.Trait ")
        .find_map(|d| {
            d.split_once(' ')
                .filter(|(_, rest)| rest.starts_with("\"Shade\" "))
                .map(|(id, _)| id.to_string())
        })
        .unwrap_or_else(|| panic!("no Shade in std's part: {part}"));
    let line = format!("    (Trait \"Shade\" {id})\n");
    let s0 = run(&nova(), RESOLUTION_S0, &dir, &roots).expect("run S0");
    let n = run(selfhost(), &["resolve", "--std", &std], &dir, &roots).expect("run N");
    assert_eq!((s0.code, n.code), (Some(0), Some(0)), "{}", n.stderr);
    let n = String::from_utf8_lossy(&n.stdout);
    for part in parts_of(&n) {
        assert_eq!(part.matches(&line).count(), 1, "{line}{part}");
    }
    assert_eq!(n.replace(&line, ""), String::from_utf8_lossy(&s0.stdout));
}

/// std never warns of its own deprecated items, in N (6.3, spec §3.1.5): a
/// copy of std whose `bytes` deprecates `bytes_from_ints`, which `io` and
/// `crypto` call, gives no diagnostic alone, so N still shares it; a root's
/// call of it gives one E0106, labelled at the root's use, and none in
/// std; N's dump is otherwise S0's, whose std is built in and deprecates
/// nothing (nova-typeck's own test pins S0's side).
#[test]
fn n_warns_at_a_roots_use_of_a_std_copys_deprecated_function_and_nowhere_in_std() {
    let std = std_copy("deprecated-std");
    let bytes = std.join("bytes").join("lib.nova");
    let text = std::fs::read_to_string(&bytes).expect("read bytes");
    let marked = text.replacen(
        "pub fn bytes_from_ints(",
        "@deprecated(\"use from_ints\")\npub fn bytes_from_ints(",
        1,
    );
    assert_ne!(marked, text, "no bytes_from_ints in std's bytes");
    std::fs::write(&bytes, marked).expect("alter bytes");
    let std = std.display().to_string();
    let part = run(
        selfhost(),
        &["hir", "--std", &std, "--std-part"],
        &root(),
        &[],
    )
    .expect("run N's std part");
    let part = String::from_utf8_lossy(&part.stdout).into_owned();
    assert!(
        part.contains("(Diagnostics)"),
        "std gave a diagnostic: {part}"
    );
    let dir = fresh_dir("deprecated-root");
    let roots = ["a.nova".to_string()];
    let source = "fn main() {\n    let b = bytes_from_ints([1])\n    println(\"${b.len()}\")\n}\n";
    std::fs::write(dir.join(&roots[0]), source).expect("write a.nova");
    let s0 = run(&nova(), HIR_S0, &dir, &roots).expect("run S0");
    let n = run(selfhost(), &["hir", "--std", &std], &dir, &roots).expect("run N");
    assert_eq!((s0.code, n.code), (Some(0), Some(0)), "{}", n.stderr);
    let at = source.find("bytes_from_ints").expect("the use");
    let warning = format!(
        "(Diagnostics\n  (Warning \"E0106\" \"`bytes_from_ints` is deprecated: use from_ints\"\n    \
         (Primary \"a\":{at}..{} \"deprecated\")))",
        at + "bytes_from_ints".len()
    );
    let n = String::from_utf8_lossy(&n.stdout);
    assert_eq!(n.matches("E0106").count(), 1, "{n}");
    assert!(n.contains(&warning), "{n}");
    assert_eq!(
        n.replace(&warning, "(Diagnostics)"),
        String::from_utf8_lossy(&s0.stdout)
    );
}

/// N shares std resolved once only when std alone gives no diagnostic and
/// holds no `@test` function, either of which the shared path would drop
/// (ADR 0054 §9): with a std whose `core` defines a name twice, or whose
/// `ui` marks a function `@test` (under test mode), N resolves std again
/// for each program, so each program that reaches the resolver keeps
/// std's E0002, or lists std's test, and its dump is otherwise S0's, whose
/// std is built in (nova-resolver's own test pins S0's side); the rest
/// are S0's. The roots are the first six loose programs and the first four
/// package roots of the mode's cases.
#[test]
fn n_resolves_std_for_each_program_when_std_gives_a_diagnostic_or_a_test() {
    let alterations = [
        (
            Mode::Check,
            "core/lib.nova",
            "fn mix64(x: Int) -> Int {",
            "fn escape_common(x: Int) -> Int {",
            "(Error \"E0002\" \"duplicate definition of `escape_common`\"",
        ),
        (
            Mode::Test,
            "ui/lib.nova",
            "\nfn flush() {",
            "\n@test\nfn flush() {",
            " \"flush\" should_panic=false)",
        ),
    ];
    std::thread::scope(|scope| {
        let runs: Vec<_> = alterations
            .into_iter()
            .enumerate()
            .map(|(k, (mode, file, old, new, mark))| {
                scope.spawn(move || {
                    // A copy of std's sources, `file` altered.
                    let std = std_copy(&format!("altered-std-{k}"));
                    let text = std::fs::read_to_string(std.join(file))
                        .expect("read the std file")
                        .replace("\r\n", "\n");
                    assert_eq!(text.matches(old).count(), 1, "{file}: {old}");
                    std::fs::write(std.join(file), text.replacen(old, new, 1))
                        .expect("alter the std file");
                    let cases = mode_cases_dir(mode);
                    let found = case_roots(&cases);
                    let roots: Vec<String> = found.loose[..6]
                        .iter()
                        .chain(&found.packages[..4])
                        .cloned()
                        .collect();
                    let std = std.display().to_string();
                    let n_args: Vec<&str> = ["resolve", "--std", std.as_str()]
                        .into_iter()
                        .chain(mode.flags().iter().copied())
                        .collect();
                    let s0 = run(&nova(), resolution_in(mode).s0, &cases, &roots).expect("run S0");
                    let n = run(selfhost(), &n_args, &cases, &roots).expect("run N");
                    assert_eq!((s0.code, n.code), (Some(0), Some(0)), "{}", n.stderr);
                    let (s0, n) = (
                        String::from_utf8_lossy(&s0.stdout).into_owned(),
                        String::from_utf8_lossy(&n.stdout).into_owned(),
                    );
                    let (s0_parts, n_parts) = (parts_of(&s0), parts_of(&n));
                    assert_eq!(s0_parts.len(), roots.len(), "{s0}");
                    assert_eq!(n_parts.len(), roots.len(), "{n}");
                    let mut resolved = 0;
                    for (s0_part, n_part) in s0_parts.iter().zip(&n_parts) {
                        if !s0_part.contains(" resolved=true\n") {
                            assert_eq!(n_part, s0_part);
                            continue;
                        }
                        resolved += 1;
                        assert_eq!(n_part.matches(mark).count(), 1, "{file}: {n_part}");
                        assert_eq!(
                            without_parens(&without_block(n_part, mark)),
                            without_parens(s0_part),
                            "{file}: {n_part}"
                        );
                    }
                    assert!(resolved >= 6, "{resolved} of {} resolved", roots.len());
                })
            })
            .collect();
        joined(runs);
    });
}

/// `part` without the line holding `mark` and the lines below it indented
/// further, a diagnostic and its labels or a test's line.
fn without_block(part: &str, mark: &str) -> String {
    let indent = |l: &str| l.len() - l.trim_start().len();
    let mut out = String::new();
    let mut inside: Option<usize> = None;
    for line in part.split_inclusive('\n') {
        if let Some(depth) = inside {
            if indent(line) > depth {
                continue;
            }
            inside = None;
        }
        if line.contains(mark) {
            inside = Some(indent(line));
            continue;
        }
        out.push_str(line);
    }
    out
}

/// `text` with the `)`s that end each line taken off, so that a part
/// with a line taken out compares with one that never had it.
fn without_parens(text: &str) -> String {
    text.lines()
        .map(|l| l.trim_end_matches(')'))
        .collect::<Vec<_>>()
        .join("\n")
}

/// A package's identity (ADR 0054 §5), in a directory named `run`: `app`
/// depends on `../geom` and `../b`, and `b` on `geom` by its absolute
/// path; `app3` on `geom` by its absolute path and on `../b3`, and `b3` on
/// `../geom`, so the absolute path comes first; `up` on `../geom` and
/// `../climb`, and `climb` on `../../run/geom`, which climbs above the
/// current directory and comes back down; `up2` on `../../run/geom` and
/// on `../b3`, so the climbing path comes first; `past` on `../geom` and
/// `../b4`, and `b4` on `geom` by thirty `../` and its absolute path
/// without the leading `/`, which climbs past `/`, where a `..` stays at
/// `/`. Under a root given by its
/// absolute path both sides read one `geom` in each. N cannot name the
/// current directory, so under a relative root it refuses each graph as
/// M0011, saying the two paths may name one directory, where S0, which
/// reads the real path, resolves it; and through a link to `geom` N
/// refuses the graph as M0011 under any root, where S0 resolves it. No
/// other input of the differential holds an absolute dependency path, a
/// path climbing above the current directory or a link; on Windows N's
/// paths read no drive, which 5.5 takes up with a root written with `\`,
/// so the test is Unix's.
#[cfg(unix)]
#[test]
fn a_directory_spelled_two_ways_is_one_package_under_an_absolute_root() {
    let dir = fresh_dir("resolution-identity").join("run");
    let geom = dir.join("geom").display().to_string();
    let past = format!("{}{}", "../".repeat(30), geom.trim_start_matches('/'));
    let manifest = |name: &str, deps: &[(&str, &str)]| {
        let mut text = MANIFEST.replace("pkg", name);
        if !deps.is_empty() {
            text.push_str("[dependencies]\n");
        }
        for (dep, path) in deps {
            text.push_str(&format!("{dep} = {{ path = \"{path}\" }}\n"));
        }
        text
    };
    let main = |deps: &[&str]| {
        let imports: String = deps.iter().map(|d| format!("import {d}\n")).collect();
        format!("{imports}\nfn main() {{}}\n")
    };
    let lib = |name: &str| format!("import geom\n\npub fn {name}() -> Int {{ area() }}\n");
    let files = [
        (
            "app/nova.toml",
            manifest("app", &[("geom", "../geom"), ("b", "../b")]),
        ),
        ("app/src/main.nova", main(&["geom", "b"])),
        (
            "app3/nova.toml",
            manifest("app3", &[("geom", &geom), ("b3", "../b3")]),
        ),
        ("app3/src/main.nova", main(&["geom", "b3"])),
        (
            "up/nova.toml",
            manifest("up", &[("geom", "../geom"), ("climb", "../climb")]),
        ),
        ("up/src/main.nova", main(&["geom", "climb"])),
        (
            "up2/nova.toml",
            manifest("up2", &[("geom", "../../run/geom"), ("b3", "../b3")]),
        ),
        ("up2/src/main.nova", main(&["geom", "b3"])),
        (
            "past/nova.toml",
            manifest("past", &[("geom", "../geom"), ("b4", "../b4")]),
        ),
        ("past/src/main.nova", main(&["geom", "b4"])),
        ("geom/nova.toml", manifest("geom", &[])),
        (
            "geom/src/lib.nova",
            "pub fn area() -> Int { 1 }\n".to_string(),
        ),
        ("b/nova.toml", manifest("b", &[("geom", &geom)])),
        ("b/src/lib.nova", lib("twice")),
        ("b3/nova.toml", manifest("b3", &[("geom", "../geom")])),
        ("b3/src/lib.nova", lib("thrice")),
        ("b4/nova.toml", manifest("b4", &[("geom", &past)])),
        ("b4/src/lib.nova", lib("past")),
        (
            "climb/nova.toml",
            manifest("climb", &[("geom", "../../run/geom")]),
        ),
        ("climb/src/lib.nova", lib("climb")),
        (
            "linked/nova.toml",
            manifest("linked", &[("geom", "../geom"), ("c", "../c")]),
        ),
        ("linked/src/main.nova", main(&["geom", "c"])),
        ("c/nova.toml", manifest("c", &[("geom", "../link")])),
        ("c/src/lib.nova", lib("c")),
    ];
    for (path, text) in &files {
        let path = dir.join(path);
        std::fs::create_dir_all(path.parent().expect("a parent")).expect("create a directory");
        std::fs::write(path, text).expect("write a package's file");
    }
    std::os::unix::fs::symlink("geom", dir.join("link")).expect("link geom");
    let absolute = |root: &str| dir.join(root).display().to_string();
    let roots: Vec<String> = ["app", "app3", "up", "up2", "past"]
        .iter()
        .map(|p| absolute(&format!("{p}/src/main.nova")))
        .collect();
    let out = agree_on_resolution(&dir, &roots, 0);
    assert_eq!(parts_of(&out).len(), roots.len(), "{out}");
    for (root, part) in roots.iter().zip(parts_of(&out)) {
        assert!(
            part.starts_with(&format!("{root}\n(Program target=native resolved=true\n")),
            "{part}"
        );
        assert_eq!(part.matches("(Module ").count(), 3, "{part}");
    }
    let refused = |root: &str, why: &str| {
        let s0 = run(&nova(), RESOLUTION_S0, &dir, &[root.to_string()]).expect("run S0");
        let s0_out = String::from_utf8_lossy(&s0.stdout);
        assert_eq!(s0.code, Some(0), "{root}: {s0_out}");
        assert!(s0_out.contains(" resolved=true\n"), "{root}: {s0_out}");
        assert_eq!(s0_out.matches("(Module ").count(), 3, "{root}: {s0_out}");
        let n = run(selfhost(), resolution().n, &dir, &[root.to_string()]).expect("run N");
        assert_eq!(n.code, Some(1), "{root}: {}", n.stderr);
        assert!(n.stdout.is_empty(), "{root}");
        assert_eq!(
            n.stderr,
            format!(
                "error: selfhost resolve cannot dump {root}: two packages named `geom` in one \
                 build (M0011){why}\n"
            )
        );
    };
    let or_one = ", or one directory spelled by two paths, which N cannot tell apart without \
                  the current directory";
    for root in ["app", "app3", "up", "up2", "past"] {
        refused(&format!("{root}/src/main.nova"), or_one);
    }
    refused(&absolute("linked/src/main.nova"), "");
}

/// On Windows a resolution dump's E0004 and E0093 messages are compared
/// with `\` read as `/` ([`settle_paths`], ADR 0054 §7, and decision 4 of
/// its §8), and nothing else is; elsewhere nothing is changed.
#[test]
fn the_paths_of_e0004_and_e0093_are_settled_on_windows_alone() {
    let dump =
        "(Diagnostics\n  (Error \"E0004\" \"`a` is both: app\\x5csrc\\x5ca.nova, and the entry at \
                app\\x5cnova.toml:6\"\n    (Primary \"a\\x5cb\":0..1 \"x\"))\n  \
                (Error \"E0093\" \"rename sub\\x5cui.nova\"\n  (Error \"E0001\" \"a\\x5cb\"\n";
    let settled =
        "(Diagnostics\n  (Error \"E0004\" \"`a` is both: app/src/a.nova, and the entry at \
                   app/nova.toml:6\"\n    (Primary \"a\\x5cb\":0..1 \"x\"))\n  \
                   (Error \"E0093\" \"rename sub/ui.nova\"\n  (Error \"E0001\" \"a\\x5cb\"\n";
    assert_eq!(settle_paths(dump.as_bytes(), true), settled.as_bytes());
    assert_eq!(settle_paths(dump.as_bytes(), false), dump.as_bytes());
}

/// The fault CI's Windows leg found in 5.2b (ADR 0054 §7): a test
/// compared S0's and N's resolution dumps of E0004 without settling its
/// paths, which S0 writes with `\` on Windows. [`run`] settles every
/// resolution dump, S0's and N's, so no comparison built on it can miss
/// that: here S0's dump of a dependency's E0004, each `/` of its message
/// written as Windows writes it, differs from N's as it is and equals it
/// settled as `run` settles it on Windows, under S0's arguments and N's;
/// a dump that is not a resolution dump is kept as it is.
#[test]
fn every_run_of_a_resolution_dump_settles_e0004s_paths_on_windows() {
    let cases = mode_cases_dir(Mode::Check);
    let root = ["a_dependencys_e0004_names_its_own_manifest/src/main.nova".to_string()];
    let s0 = run(&nova(), RESOLUTION_S0, &cases, &root).expect("run S0");
    let n = run(selfhost(), resolution().n, &cases, &root).expect("run N");
    assert_eq!((s0.code, n.code), (Some(0), Some(0)), "{}", n.stderr);
    assert_eq!(s0.stdout, n.stdout);
    let text = String::from_utf8_lossy(&s0.stdout);
    let windows: String = text
        .split_inclusive('\n')
        .map(|line| {
            if line.starts_with("  (Error \"E0004\" ") {
                line.replace('/', "\\x5c")
            } else {
                line.to_string()
            }
        })
        .collect();
    assert!(windows.contains("geo\\x5cnova.toml:7"), "{windows}");
    assert_ne!(windows.as_bytes(), &n.stdout[..]);
    for args in [RESOLUTION_S0, resolution().n] {
        let settled = settled_stdout(args, windows.clone().into_bytes(), true);
        assert_eq!(settled, n.stdout, "{args:?}");
    }
    let kept = settled_stdout(TOKENS.s0, windows.clone().into_bytes(), true);
    assert_eq!(kept, windows.as_bytes());
}

#[test]
fn the_mismatch_report_names_the_file_and_line() {
    let dir = fresh_dir("mismatch");
    std::fs::write(dir.join("a.nova"), "let a = 1\n").expect("write a.nova");
    std::fs::write(dir.join("b.nova"), "fn f() {}\n\nlet y = 2.5\n").expect("write b.nova");
    let files = ["a.nova", "b.nova"].map(String::from);
    let s0 = run(&nova(), TOKENS.s0, &dir, &files)
        .expect("run S0")
        .stdout;
    let s0 = String::from_utf8(s0).expect("a dump of UTF-8 files is UTF-8");
    let wrong = s0.replace("Float 4004000000000000", "Float 4004000000000001");
    assert_ne!(s0, wrong, "the dump holds 2.5's bits:\n{s0}");
    let m = first_difference(s0.as_bytes(), wrong.as_bytes()).expect("a difference");
    assert_eq!(m.file.as_deref(), Some("b.nova"));
    assert_eq!(m.dump_line, 10);
    let text = report(&m, &TOKENS, &dir, &nova(), Path::new("selfhost"));
    for part in [
        "in b.nova, at line 10 of its dump, source line 3",
        "S0 (nova parse --dump-tokens): 19 22 Float 4004000000000000",
        "N  (selfhost tokens):          19 22 Float 4004000000000001",
        "parse --dump-tokens b.nova > s0.txt",
        "selfhost tokens b.nova > n.txt",
    ] {
        assert!(text.contains(part), "{part:?} is not in:\n{text}");
    }
    // A side that stops before a file names that file.
    let short = &s0[..s0.rfind("== b.nova").expect("b's header")];
    let m = first_difference(s0.as_bytes(), short.as_bytes()).expect("a difference");
    assert_eq!((m.file.as_deref(), m.dump_line), (Some("b.nova"), 0));
    assert_eq!(m.n, None);
    let text = report(&m, &TOKENS, &dir, &nova(), Path::new("selfhost"));
    assert!(
        text.contains("in b.nova, at its header: one side's output ended before it"),
        "{text}"
    );
    // Bytes that are not UTF-8 differ as bytes, though each reads as the
    // same replacement character.
    let m = first_difference(
        b"== a.nova\n0 1 Ident \"\xff\"\n",
        b"== a.nova\n0 1 Ident \"\xfe\"\n",
    )
    .expect("a difference");
    assert_eq!((m.file.as_deref(), m.dump_line), (Some("a.nova"), 1));
    // An AST dump's line names its source line by its node's start or its
    // error's.
    std::fs::write(dir.join("c.nova"), "fn f() {\n    1\n}\n").expect("write c.nova");
    let files = ["b.nova", "c.nova"].map(String::from);
    let s0 = run(&nova(), AST.s0, &dir, &files).expect("run S0").stdout;
    let s0 = String::from_utf8(s0).expect("a dump of UTF-8 files is UTF-8");
    for (from, to, part) in [
        (
            "found `let`",
            "found `lot`",
            "in b.nova, at line 5 of its dump, source line 3",
        ),
        (
            "Int:1)",
            "Int:2)",
            "in c.nova, at line 5 of its dump, source line 2",
        ),
    ] {
        let wrong = s0.replace(from, to);
        assert_ne!(s0, wrong, "{from} is not in:\n{s0}");
        let m = first_difference(s0.as_bytes(), wrong.as_bytes()).expect("a difference");
        let text = report(&m, &AST, &dir, &nova(), Path::new("selfhost"));
        assert!(text.contains(part), "{part:?} is not in:\n{text}");
        assert!(text.contains("selfhost ast "), "{text}");
    }
}

/// A side that fails, here a stand-in for N that is `nova` given an
/// argument it refuses, so that it prints nothing: the report names the
/// file it never reached, both exit codes and its stderr. Two sides whose
/// dumps agree and whose exit codes do not are reported too.
#[test]
fn a_side_that_fails_is_reported_with_its_exit_code_and_stderr() {
    const BROKEN: Dump = Dump {
        s0: &["parse", "--dump-tokens"],
        n: &["parse", "--no-such-flag"],
    };
    const SAME: Dump = Dump {
        s0: &["parse", "--dump-tokens"],
        n: &["parse", "--dump-tokens"],
    };
    let dir = fresh_dir("broken");
    std::fs::write(dir.join("a.nova"), "let a = 1\n").expect("write a.nova");
    let nova = nova();
    let files = ["a.nova".to_string()];
    let text = compare_batch(&BROKEN, &dir, &files, 0, &nova, &nova).expect_err("N fails");
    for part in [
        "the dumps differ in a.nova, at its header: one side's output ended before it",
        "(selfhost parse --no-such-flag): (nothing: the output ended)",
        "exit codes, each must be 0: S0 0, N 2",
        "N's stderr:\nerror: unexpected argument '--no-such-flag' found",
    ] {
        assert!(text.contains(part), "{part:?} is not in:\n{text}");
    }
    let files = ["missing.nova".to_string()];
    let text = compare_batch(&SAME, &dir, &files, 0, &nova, &nova).expect_err("both exit 2");
    for part in [
        "the dumps agree on [\"missing.nova\"], but not the exit codes",
        "exit codes, each must be 0: S0 2, N 2",
    ] {
        assert!(text.contains(part), "{part:?} is not in:\n{text}");
    }
    assert!(compare_batch(&SAME, &dir, &files, 2, &nova, &nova).is_ok());
}

/// A process past its limit is killed, and the error names its batch: here
/// `nova lsp`, which reads its stdin, held open and empty, until it ends.
/// A limit that never fired would leave this test to fail at its own
/// deadline, a minute on.
#[test]
fn a_process_past_its_limit_is_killed_and_its_batch_named() {
    let (send, receive) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let files = ["a.nova", "b.nova"].map(String::from);
        let what = batch_name(&nova(), &["lsp"], &files);
        let mut lsp = Command::new(nova());
        lsp.arg("lsp").stdin(Stdio::piped());
        let _ = send.send(output_within(&mut lsp, Duration::from_millis(300), &what));
    });
    let out = receive
        .recv_timeout(Duration::from_secs(60))
        .expect("nova lsp was not killed at its limit");
    let error = out.expect_err("nova lsp does not end while its stdin is open");
    assert!(
        error.ends_with(
            " lsp on the batch of 2 files from a.nova did not finish within 300ms: killed"
        ),
        "{error}"
    );
}

/// A failed build of N is made once and reported by each test that asks.
#[test]
fn a_failed_build_is_made_once_and_reported_to_each_test() {
    let cell = OnceLock::new();
    let builds = std::cell::Cell::new(0);
    for _ in 0..2 {
        let failed = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            once(&cell, || {
                builds.set(builds.get() + 1);
                Err("nova build of selfhost/ failed".to_string())
            });
        }))
        .expect_err("a failed build fails the test that asks");
        assert_eq!(
            failed.downcast_ref::<String>().map(String::as_str),
            Some("nova build of selfhost/ failed")
        );
    }
    assert_eq!(builds.get(), 1, "the failed build ran again");
    // `selfhost()` asks `once`: however often a test asks, N is one.
    assert!(std::ptr::eq(selfhost(), selfhost()), "N was built again");
}

/// A pipe still open when the time is up, as when a process the child
/// started holds it after the child exits, is reported, not waited for:
/// here a reader that would finish two seconds on.
#[test]
fn a_pipe_still_open_at_the_deadline_is_reported() {
    let (stop, stopped) = std::sync::mpsc::channel::<()>();
    let held = std::thread::spawn(move || {
        let _ = stopped.recv_timeout(Duration::from_secs(2));
        b"late".to_vec()
    });
    let done = std::thread::spawn(|| b"out".to_vec());
    let start = Instant::now();
    let read = read_by([done, held], start + Duration::from_millis(100));
    assert!(read.is_none(), "a reader still open was waited for");
    assert!(start.elapsed() < Duration::from_secs(2));
    drop(stop);
    let done = std::thread::spawn(|| b"out".to_vec());
    let err = std::thread::spawn(Vec::new);
    let read = read_by([done, err], Instant::now() + Duration::from_secs(60));
    assert_eq!(read, Some([b"out".to_vec(), Vec::new()]));
}

/// Two lines that differ only in a final line break, which one side lacks,
/// read the same; the report marks the one without it.
#[test]
fn a_missing_final_line_break_is_marked() {
    let m = first_difference(b"== a.nova\n0 0 Eof\n", b"== a.nova\n0 0 Eof").expect("a difference");
    assert_eq!(m.s0.as_deref(), Some("0 0 Eof"));
    assert_eq!(m.n.as_deref(), Some("0 0 Eof (no line break)"));
    let text = report(&m, &TOKENS, Path::new("."), &nova(), Path::new("selfhost"));
    assert!(text.contains("0 0 Eof (no line break)"), "{text}");
    let m = first_difference(b"== a.nova\n1 2 Eof", b"== a.nova\n1 2 Eof\n").expect("a difference");
    assert_eq!(m.s0.as_deref(), Some("1 2 Eof (no line break)"));
    assert_eq!(m.n.as_deref(), Some("1 2 Eof"));
    // Lines that differ otherwise are shown as they are.
    let m = first_difference(b"== a.nova\n0 0 Eof\n", b"== a.nova\n0 1 Eof").expect("a difference");
    assert_eq!(m.n.as_deref(), Some("0 1 Eof"));
}

/// A MIR dump's line has no span, so for a MIR dump the report names the
/// root, the function and the block above the first line that differs and
/// the statement's index there (spec 5.4 §4.3), the nearest function's of
/// two; a function's or a block's header names the one it heads, a temp
/// its function, the root's first line the root alone, and a line outside
/// any function, an extern or a diagnostic, says so; the next root's header
/// names nothing.
#[test]
fn the_mir_mismatch_report_names_the_function_block_and_statement() {
    const MIR: Dump = Dump {
        s0: &["check", "--dump-mir"],
        n: &["mir"],
    };
    let s0 = [
        "== a.nova",
        "(Mir runs=true checked=true lowered=true async_lowered=true functions=2 externs=1",
        "  (Extern \"sqrt\" abi=C (F64) ret=F64)",
        "  (Function \"main\" params=0 takes_env=false captures=0 ret=Unit async=false",
        "    (Temp t0 Unit)",
        "    (Block bb0",
        "      (Call _ \"g.1\" ())",
        "      (Goto bb1))",
        "    (Block bb1",
        "      (ConstUnit t0)",
        "      (Return _)))",
        "  (Function \"g.1\" params=0 takes_env=false captures=0 ret=I64 async=false",
        "    (Temp t0 I64)",
        "    (Temp t1 I64)",
        "    (Block bb0",
        "      (Goto bb1))",
        "    (Block bb1",
        "      (ConstInt t0 1)",
        "      (ConstInt t1 2)",
        "      (Return t1)))",
        "(Diagnostics)",
        "== b.nova",
        "(Mir runs=true checked=true lowered=false)",
        "(Diagnostics",
        "  (Error \"E0601\" \"`main` function not found\"))",
        "",
    ]
    .join("\n");
    let reported = |from: &str, to: &str| {
        let n = s0.replacen(from, to, 1);
        assert_ne!(s0, n, "{from} is not in:\n{s0}");
        let m = first_difference(s0.as_bytes(), n.as_bytes()).expect("a difference");
        report(
            &m,
            &MIR,
            Path::new("."),
            Path::new("nova"),
            Path::new("selfhost"),
        )
    };
    assert_eq!(
        reported("(ConstInt t1 2)", "(ConstInt t1 3)"),
        "the dumps differ in a.nova, at line 18 of its dump, function \"g.1\", block bb1, \
         statement 1\n\
         \x20 S0 (nova check --dump-mir):       (ConstInt t1 2)\n\
         \x20 N  (selfhost mir):                (ConstInt t1 3)\n\
         reproduce, in .:\n\
         \x20 nova check --dump-mir a.nova > s0.txt\n\
         \x20 selfhost mir a.nova > n.txt\n\
         \x20 diff s0.txt n.txt\n\
         and add the file to crates/nova-cli/tests/selfhost/cases/ once it is fixed"
    );
    for (from, to, at) in [
        (
            "(Return t1)",
            "(Return t0)",
            "a.nova, at line 19 of its dump, function \"g.1\", block bb1, statement 2",
        ),
        (
            "captures=0 ret=I64",
            "captures=1 ret=I64",
            "a.nova, at line 11 of its dump, function \"g.1\", at its header",
        ),
        (
            "(Block bb1\n      (ConstInt",
            "(Block bb2\n      (ConstInt",
            "a.nova, at line 16 of its dump, function \"g.1\", block bb1, at its header",
        ),
        (
            "(Temp t1 I64)",
            "(Temp t1 F64)",
            "a.nova, at line 13 of its dump, function \"g.1\", at its temps",
        ),
        (
            "(Temp t0 Unit)",
            "(Temp t0 I64)",
            "a.nova, at line 4 of its dump, function \"main\", at its temps",
        ),
        (
            "functions=2",
            "functions=3",
            "a.nova, at line 1 of its dump, the root's first line",
        ),
        (
            "(F64) ret=F64",
            "(I64) ret=F64",
            "a.nova, at line 2 of its dump, outside any function",
        ),
        (
            "(Diagnostics)",
            "(Diagnostics",
            "a.nova, at line 20 of its dump, outside any function",
        ),
        (
            "not found",
            "missing",
            "b.nova, at line 3 of its dump, outside any function",
        ),
    ] {
        let text = reported(from, to);
        assert_eq!(
            text.lines().next(),
            Some(format!("the dumps differ in {at}").as_str()),
            "{text}"
        );
    }
    // N prints a line more before the next root's header, which is S0's line
    // there: it is in no function, and the report names none.
    let text = reported(
        "(Diagnostics)\n== b.nova",
        "(Diagnostics)\n(Diagnostics)\n== b.nova",
    );
    assert_eq!(
        text.lines().next(),
        Some("the dumps differ in a.nova, at line 21 of its dump"),
        "{text}"
    );
    assert!(!text.contains("outside any function"), "{text}");
    assert!(!text.contains("function \""), "{text}");
}

/// In a root's `.ll` (5.5a, spec §6.4) the report names the line of the
/// `.ll`, counted from the line after `(Ll ok)`, and the `define` and the
/// block it is in: a `define` line its own function, a label its own
/// block, a line outside any function (the header, a declaration, a
/// string global, the blank lines between) "outside any define", the C
/// entry wrapper as `main`; the `(Ll` line itself says so. The MIR part
/// before the `.ll` is reported as it was, and the next root's part starts
/// afresh.
#[test]
fn the_ll_mismatch_report_names_the_define_and_block() {
    const MIR_LL: Dump = Dump {
        s0: &["check", "--dump-mir", "--ll"],
        n: &["mir", "--std", "std", "--ll"],
    };
    let s0 = [
        "== a.nova",
        "(Mir runs=true checked=true lowered=true async_lowered=true functions=2 externs=0",
        "  (Function \"main\" params=0 takes_env=false captures=0 ret=Unit async=false",
        "    (Temp t0 I64)",
        "    (Block bb0",
        "      (Call t0 \"g.1\" ())",
        "      (Return _)))",
        "  (Function \"g.1\" params=0 takes_env=false captures=0 ret=I64 async=false",
        "    (Temp t0 I64)",
        "    (Block bb0",
        "      (ConstInt t0 7)",
        "      (Return t0))))",
        "(Diagnostics)",
        "(Ll ok)",
        "; LLVM IR emitted by the Nova compiler (release backend).",
        "; Requires LLVM >= 15 (opaque pointers).",
        "",
        "declare void @llvm.trap()",
        "declare void @nova_rt_println(ptr)",
        "declare ptr @nova_rt_str_new(ptr, i64)",
        "",
        "define void @\"nova_main\"() {",
        "entry:",
        "  %t0.slot = alloca i64",
        "  br label %bb0",
        "bb0:",
        "  %r0 = call i64 @\"g.1\"()",
        "  store i64 %r0, ptr %t0.slot",
        "  ret void",
        "}",
        "",
        "define i64 @\"g.1\"() {",
        "entry:",
        "  %t0.slot = alloca i64",
        "  br label %bb0",
        "bb0:",
        "  store i64 7, ptr %t0.slot",
        "  br label %bb1",
        "bb1:",
        "  %r0 = load i64, ptr %t0.slot",
        "  ret i64 %r0",
        "}",
        "",
        "@str0 = private unnamed_addr constant [2 x i8] c\"a\\0A\", align 1",
        "",
        "define i32 @main(i32 %argc, ptr %argv) {",
        "entry:",
        "  call void @nova_main()",
        "  ret i32 0",
        "}",
        "== b.nova",
        "(Mir runs=true checked=true lowered=true async_lowered=true functions=1 externs=0",
        "  (Function \"main\" params=0 takes_env=false captures=0 ret=Unit async=false",
        "    (Block bb0",
        "      (Return _)))",
        "(Diagnostics)",
        "(Ll error \"bitwise operators are not defined for Float\")",
        "",
    ]
    .join("\n");
    let reported = |from: &str, to: &str| {
        let n = s0.replacen(from, to, 1);
        assert_ne!(s0, n, "{from} is not in:\n{s0}");
        let m = first_difference(s0.as_bytes(), n.as_bytes()).expect("a difference");
        report(
            &m,
            &MIR_LL,
            Path::new("."),
            Path::new("nova"),
            Path::new("selfhost"),
        )
    };
    assert_eq!(
        reported("  ret i64 %r0", "  ret i64 %r1"),
        "the dumps differ in a.nova, at line 40 of its dump, line 27 of its .ll, \
         define \"g.1\", block bb1\n\
         \x20 S0 (nova check --dump-mir --ll):    ret i64 %r0\n\
         \x20 N  (selfhost mir --std std --ll):   ret i64 %r1\n\
         reproduce, in .:\n\
         \x20 nova check --dump-mir --ll a.nova > s0.txt\n\
         \x20 selfhost mir --std std --ll a.nova > n.txt\n\
         \x20 diff s0.txt n.txt\n\
         and add the file to crates/nova-cli/tests/selfhost/cases/ once it is fixed"
    );
    for (from, to, at) in [
        // The header, a declaration and the blank line after them.
        (
            "; Requires LLVM >= 15",
            "; requires LLVM >= 15",
            "line 2 of its .ll, outside any define",
        ),
        (
            "declare void @nova_rt_println(ptr)",
            "declare void @nova_rt_println(i64)",
            "line 5 of its .ll, outside any define",
        ),
        (
            "i64)\n\ndefine void",
            "i64)\n \ndefine void",
            "line 7 of its .ll, outside any define",
        ),
        // A `define` line, its entry block, a slot and its first MIR block.
        (
            "define void @\"nova_main\"() {",
            "define void @\"nova_main\"(ptr %p0) {",
            "line 8 of its .ll, define \"nova_main\"",
        ),
        (
            "{\nentry:\n  %t0.slot = alloca i64\n  br label %bb0\nbb0:\n  %r0",
            "{\nentry0:\n  %t0.slot = alloca i64\n  br label %bb0\nbb0:\n  %r0",
            "line 9 of its .ll, define \"nova_main\", block entry",
        ),
        (
            "  %t0.slot = alloca i64",
            "  %t0.slot = alloca ptr",
            "line 10 of its .ll, define \"nova_main\", block entry",
        ),
        (
            "  store i64 %r0, ptr %t0.slot",
            "  store i64 %r1, ptr %t0.slot",
            "line 14 of its .ll, define \"nova_main\", block bb0",
        ),
        (
            "  ret void\n}",
            "  ret void\n  unreachable\n}",
            "line 16 of its .ll, define \"nova_main\", block bb0",
        ),
        // The second function: its `define`, a block's label, its blocks.
        (
            "define i64 @\"g.1\"() {",
            "define i64 @\"g.2\"() {",
            "line 18 of its .ll, define \"g.1\"",
        ),
        (
            "  store i64 7, ptr %t0.slot",
            "  store i64 8, ptr %t0.slot",
            "line 23 of its .ll, define \"g.1\", block bb0",
        ),
        (
            "bb1:\n",
            "bb2:\n",
            "line 25 of its .ll, define \"g.1\", block bb1",
        ),
        // A string global, and the C entry wrapper.
        (
            "c\"a\\0A\"",
            "c\"a\\0a\"",
            "line 30 of its .ll, outside any define",
        ),
        (
            "  call void @nova_main()",
            "  call void @\"nova_main\"()",
            "line 34 of its .ll, define main, block entry",
        ),
        // The `(Ll` line, and the MIR before it as it was.
        (
            "(Ll ok)",
            "(Ll error \"no `main` function in MIR module\")",
            "at line 13 of its dump, at its (Ll line",
        ),
        (
            "(ConstInt t0 7)",
            "(ConstInt t0 8)",
            "at line 10 of its dump, function \"g.1\", block bb0, statement 0",
        ),
        // The next root's part, with no `.ll` walked.
        (
            "(Ll error \"bitwise operators",
            "(Ll error \"Bitwise operators",
            "b.nova, at line 6 of its dump, at its (Ll line",
        ),
        (
            "async=false\n    (Block bb0\n      (Return _)))",
            "async=false\n    (Block bb0\n      (Return t0)))",
            "b.nova, at line 4 of its dump, function \"main\", block bb0, statement 0",
        ),
    ] {
        let text = reported(from, to);
        let first = text.lines().next().unwrap_or("");
        assert!(
            first.starts_with("the dumps differ in ") && first.ends_with(at),
            "{at}: {text}"
        );
    }
    // N leaves the `.ll` out: the report is at S0's `(Ll` line.
    let text = reported(
        "(Diagnostics)\n(Ll error",
        "(Diagnostics)\n== c.nova\n(Ll error",
    );
    assert!(
        text.starts_with("the dumps differ in b.nova, at line 6 of its dump, at its (Ll line\n"),
        "{text}"
    );
}

// --- 5.1b: the AST dump, the depth limit and S0's thread (ADR 0052) ---

#[test]
fn the_ast_dump_flag_is_hidden_and_dumps_each_file_after_a_header() {
    let help = Command::new(nova())
        .args(["parse", "--help"])
        .output()
        .expect("run nova parse --help");
    let help = String::from_utf8_lossy(&help.stdout);
    assert!(help.contains("--check"), "{help}");
    assert!(!help.contains("dump-ast"), "{help}");
    for other in ["--ast", "--check", "--dump-tokens"] {
        let both = Command::new(nova())
            .args(["parse", "--dump-ast", other, "a.nova"])
            .output()
            .expect("run nova parse");
        let stderr = String::from_utf8_lossy(&both.stderr);
        assert_eq!(both.status.code(), Some(2), "{other}: {stderr}");
        assert!(stderr.contains("cannot be used with"), "{other}: {stderr}");
    }
    let dir = fresh_dir("ast-headers");
    std::fs::write(dir.join("a.nova"), "fn f() {}\n").expect("write a.nova");
    std::fs::write(dir.join("b.nova"), "fn g( {").expect("write b.nova");
    let out = Command::new(nova())
        .current_dir(&dir)
        .args(["parse", "--dump-ast", "a.nova", "missing.nova", "b.nova"])
        .output()
        .expect("run nova parse --dump-ast");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        "== a.nova\n(File\n  (Item.Function 0..9\n    \
         (Function vis=Private is_async=false is_component=false name=\"f\"@3..4\n      \
         (Block 7..9))))\n\
         == missing.nova\nIOERR NotFound\n\
         == b.nova\n(File)\n\
         PARSE 6 7 expected identifier (in parameter name), found `{`\n\
         PARSE 6 7 expected `)` (in function parameters), found `{`\n"
    );
    assert_eq!(out.status.code(), Some(2));
}

/// What `line` of an AST dump names among [`nova_ast::dump::KINDS`]'s
/// forms: its node's kind, `(Kind`; each word outside quotes that is a
/// field `key=value`, after the kind, `(Kind key=value`, when the value
/// is a `bool`'s or `children=`'s; and each word that begins with a
/// literal's prefix, `Int:`.
fn kinds_on(line: &str, found: &mut std::collections::HashSet<String>) {
    let node = line.trim_start();
    let mut kind = String::new();
    if let Some(rest) = node.strip_prefix('(') {
        kind = rest
            .chars()
            .take_while(|c| *c != ' ' && *c != ')')
            .collect();
        found.insert(format!("({kind}"));
    }
    // Words, split at the spaces outside quotes; a quote inside one is
    // written `\x22`, so each `"` opens or closes one.
    let mut quoted = false;
    let mut word = String::new();
    for c in node.chars().chain([' ']) {
        match c {
            '"' => {
                quoted = !quoted;
                word.push(c);
            }
            ' ' if !quoted => {
                let w = word.trim_end_matches(')');
                if let Some((prefix, _)) = w.split_once(':') {
                    if ["Int", "Float", "Str", "Char", "Bool"].contains(&prefix) {
                        found.insert(format!("{prefix}:"));
                    }
                }
                match w.split_once('=') {
                    Some((_, "true" | "false" | "Some" | "None")) => {
                        found.insert(format!("({kind} {w}"));
                    }
                    Some(_) if !w.contains('"') => {
                        found.insert(w.to_string());
                    }
                    _ => {}
                }
                word.clear();
            }
            _ => word.push(c),
        }
    }
}

/// Every kind of node, field-less value and literal the dump can print
/// appears in the AST dump of some corpus file or fixed case (spec §4.3),
/// which both sides print byte for byte: `the_corpus_dumps_agree` and
/// `the_fixed_cases_agree` compare the same dumps ([`Compared`]), so each
/// side's holds every kind. 5.1 ran both sides over the files again here;
/// from 5.2b the dumps compared are read (ADR 0054 §9).
#[test]
fn every_kind_appears_in_the_dumps_of_the_corpus_and_the_cases() {
    let mut found = std::collections::HashSet::new();
    for compared in [corpus_compared(), cases_compared()] {
        for line in compared.ast.lines() {
            kinds_on(line, &mut found);
        }
    }
    let missing: Vec<&str> = nova_ast::dump::KINDS
        .iter()
        .copied()
        .filter(|k| !found.contains(*k))
        .collect();
    assert!(missing.is_empty(), "no file's dump holds {missing:?}");
}

#[test]
fn the_deep_inputs_agree() {
    for seed in DEEP_SEEDS {
        let inputs: Vec<String> = fuzz::deeps(seed, DEEP_MIXED)
            .into_iter()
            .map(|(_, _, src)| src)
            .collect();
        let out = agree_on_inputs(&format!("deep-{seed}"), &inputs, Dumps::TokensAndAst);
        // The AST dumps were compared too: past the limit, P0002.
        assert!(out.contains(" this is nested too deeply"), "seed {seed}");
    }
}

/// N, on a main thread of `stack` KB where `ulimit -s` can set it (Unix),
/// or of the platform's size (Windows: 1 MB): `selfhost ast file` in `dir`,
/// its exit code and stdout.
fn n_on_stack(dir: &Path, stack: Option<u32>, file: &str) -> (Option<i32>, String) {
    let mut cmd = match stack {
        Some(kb) => {
            let mut sh = Command::new("sh");
            sh.args([
                "-c",
                &format!(
                    "ulimit -s {kb} && exec '{}' ast '{file}'",
                    selfhost().display()
                ),
            ]);
            sh
        }
        None => {
            let mut n = Command::new(selfhost());
            n.args(["ast", file]);
            n
        }
    };
    let out = output_within(
        cmd.current_dir(dir).stdin(Stdio::null()),
        CHILD_LIMIT,
        &format!("selfhost ast {file} on a {stack:?} KB stack"),
    )
    .unwrap_or_else(|e| panic!("{e}"));
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
    )
}

/// N's own stack (spec §4.4, §4.8): every kind of nesting the deep
/// generator writes, at 128 levels and at 129, through N on a main thread
/// of 8 MB, Linux's, and of 1 MB, Windows', on every system: it neither
/// overflows nor reports P0002 at 128, and reports one P0002 at 129. A
/// Nova program runs on its platform's main thread, so on Windows N runs
/// as it is, and elsewhere `ulimit -s` sets the size. N needed 256 KB at
/// most when measured (ADR 0052).
#[test]
fn n_parses_128_levels_of_every_kind_on_a_1_mb_main_thread() {
    let dir = fresh_dir("deep-n");
    let mut rng = SplitMix64::new(DEEP_SEEDS[0]);
    let mut files = Vec::new();
    for kind in fuzz::DEEP_KINDS {
        for depth in [128, 129] {
            let file = format!("{kind}-{depth}.nova");
            std::fs::write(dir.join(&file), fuzz::deep(&mut rng, kind, depth))
                .expect("write a deep input");
            files.push((depth, file));
        }
    }
    let stacks: &[Option<u32>] = if cfg!(unix) {
        &[Some(8192), Some(1024)]
    } else {
        &[None]
    };
    for &stack in stacks {
        for (depth, file) in &files {
            let (code, out) = n_on_stack(&dir, stack, file);
            let p0002 = out
                .lines()
                .filter(|l| l.starts_with("PARSE ") && l.contains("nested too deeply"))
                .count();
            let expected = usize::from(*depth > 128);
            assert!(
                code == Some(0) && p0002 == expected,
                "N on {file} with a {stack:?} KB stack: exit {code:?}, {p0002} P0002\n{out}"
            );
        }
    }
}

/// `nova` with `args` and `file`, in `dir`: its exit code and stderr.
fn nova_on(dir: &Path, args: &[&str], file: &str) -> (Option<i32>, String) {
    let out = output_within(
        Command::new(nova())
            .current_dir(dir)
            .env("NOVA_HOME", dir.join("home"))
            // The diagnostics are matched as plain text; termcolor's
            // `Auto` colours them on Windows, where it asks no terminal.
            .env("NO_COLOR", "1")
            .args(args)
            .arg(file)
            .stdin(Stdio::null()),
        CHILD_LIMIT,
        &format!("nova {} {file}", args.join(" ")),
    )
    .unwrap_or_else(|e| panic!("{e}"));
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

/// S0 meets the depth limit, not its stack, on every deep input, on every
/// system (spec §4.4, §4.8): `nova parse --check` passes each at 128 levels
/// and below and gives one P0002 past it, as `nova check` does at 128 and
/// 129, every stage after the parser included.
#[test]
fn s0_meets_the_depth_limit_on_the_deep_inputs_not_its_stack() {
    let dir = fresh_dir("deep-s0");
    for (i, (kind, depth, src)) in fuzz::deeps(DEEP_SEEDS[0], DEEP_MIXED)
        .into_iter()
        .enumerate()
    {
        let file = format!("{kind}-{depth}-{i}.nova");
        std::fs::write(dir.join(&file), &src).expect("write a deep input");
        let mut commands: Vec<&[&str]> = vec![&["parse", "--check"]];
        if depth == 128 || depth == 129 {
            commands.push(&["check"]);
        }
        for args in commands {
            let (code, stderr) = nova_on(&dir, args, &file);
            let what = format!("nova {} {file}", args.join(" "));
            assert!(!stderr.contains("overflowed"), "{what}:\n{stderr}");
            let p0002 = stderr
                .matches("error[P0002]: this is nested too deeply")
                .count();
            if depth <= 128 {
                // Nested items and optional types are E0900 to the
                // checker; nothing else is an error.
                let errors_ok =
                    stderr.matches("error[").count() == stderr.matches("error[E0900]").count();
                let unsupported = kind == "items" || kind == "optionals";
                let code_ok = code == Some(0) || (unsupported && code == Some(1));
                assert!(
                    p0002 == 0 && errors_ok && code_ok,
                    "{what}: {code:?}\n{stderr}"
                );
            } else {
                assert!(p0002 == 1 && code == Some(1), "{what}: {code:?}\n{stderr}");
            }
        }
    }
}

/// A panic on the pipeline's thread is printed once, naming the thread
/// `main` as before, and `nova` exits 101: here `println!` into a full
/// device, Linux's `/dev/full`.
#[cfg(target_os = "linux")]
#[test]
fn a_panic_on_the_pipelines_thread_exits_101_with_its_message() {
    let dir = fresh_dir("panic");
    std::fs::write(dir.join("a.nova"), "fn main() {}\n").expect("write a.nova");
    let full = std::fs::OpenOptions::new()
        .write(true)
        .open("/dev/full")
        .expect("open /dev/full");
    let out = Command::new(nova())
        .current_dir(&dir)
        .args(["parse", "a.nova"])
        .env("RUST_BACKTRACE", "0")
        .stdout(full)
        .output()
        .expect("run nova parse");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(101), "{stderr}");
    assert!(
        stderr.starts_with("\nthread 'main' ") || stderr.starts_with("thread 'main' "),
        "{stderr}"
    );
    assert_eq!(stderr.matches("panicked at").count(), 1, "{stderr}");
    assert!(
        stderr.contains("failed printing to stdout: No space left on device"),
        "{stderr}"
    );
}

/// ADR 0051's known bug: a decimal number of 4,000 characters overflowed
/// S0's main thread at 1 MB, Windows' size. On the pipeline's thread,
/// `nova parse --dump-tokens` lexes it with the main thread held at 1 MB.
#[cfg(unix)]
#[test]
fn a_long_decimal_number_lexes_with_a_1_mb_main_thread() {
    let dir = fresh_dir("long-number");
    std::fs::write(
        dir.join("a.nova"),
        format!("let a = {}\n", "1".repeat(4000)),
    )
    .expect("write a.nova");
    let script = format!(
        "ulimit -s 1024 && exec '{}' parse --dump-tokens a.nova",
        nova().display()
    );
    let out = output_within(
        Command::new("sh")
            .current_dir(&dir)
            .args(["-c", &script])
            .stdin(Stdio::null()),
        CHILD_LIMIT,
        "nova parse --dump-tokens under ulimit -s 1024",
    )
    .unwrap_or_else(|e| panic!("{e}"));
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(stdout.contains(" Eof NL\n"), "{stdout}");
}

/// `nova run` compiles on the pipeline's thread and runs the program on the
/// main thread, so the program has the stack it has when built, the
/// platform's main thread's (ADR 0052): with the main thread held at 8 MB,
/// a recursion 100,000 deep runs, and one 2,000,000 deep, which 64 MB would
/// hold, overflows it.
#[cfg(unix)]
#[test]
fn nova_run_runs_the_program_on_the_main_thread() {
    let dir = fresh_dir("run-stack");
    let program = |n: usize| {
        format!(
            "fn down(n: Int) -> Int {{\n    if n == 0 {{ return 0 }}\n    1 + down(n - 1)\n}}\n\n\
             fn main() {{\n    println(\"${{down({n})}}\")\n}}\n"
        )
    };
    for (n, file) in [(100_000, "shallow.nova"), (2_000_000, "deep.nova")] {
        std::fs::write(dir.join(file), program(n)).expect("write a program");
    }
    let run = |file: &str| {
        let script = format!("ulimit -s 8192 && exec '{}' run {file}", nova().display());
        let out = output_within(
            Command::new("sh")
                .current_dir(&dir)
                .env("NOVA_HOME", dir.join("home"))
                .args(["-c", &script])
                .stdin(Stdio::null()),
            CHILD_LIMIT,
            &format!("nova run {file} under ulimit -s 8192"),
        )
        .unwrap_or_else(|e| panic!("{e}"));
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stdout).into_owned(),
            String::from_utf8_lossy(&out.stderr).into_owned(),
        )
    };
    let (code, stdout, stderr) = run("shallow.nova");
    assert_eq!((code, stdout.as_str()), (Some(0), "100000\n"), "{stderr}");
    let (code, _, stderr) = run("deep.nova");
    assert_ne!(code, Some(0), "{stderr}");
    assert!(stderr.contains("has overflowed its stack"), "{stderr}");
}

// --- 5.2a: the resolution dump (spec
// `docs/superpowers/specs/2026-11-02-phase-5-2-the-loader-and-the-resolver-design.md`
// §3.4, §3.5; ADR 0053) ---

/// S0's arguments for the resolution dump, each file after them a
/// program's root.
const RESOLUTION_S0: &[&str] = &["check", "--dump-resolution"];

/// S0's HIR dump (5.3a, ADR 0055): the hidden `check --dump-hir`, before
/// the mode's flags and the roots.
const HIR_S0: &[&str] = &["check", "--dump-hir"];

/// A package's `nova.toml` with what the package graph requires and
/// nothing else: the tests' packages (5.2b, ADR 0054).
const MANIFEST: &str = "[package]\nname = \"pkg\"\nversion = \"0.1.0\"\nedition = \"2026\"\n";

/// What a program is resolved under (5.2b, ADR 0054): `check`'s pipeline
/// natively, `check`'s for the WASM target, or `nova test`'s.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mode {
    Check,
    Wasm,
    Test,
}

impl Mode {
    /// The arguments for the mode after [`RESOLUTION_S0`] on S0's side, and
    /// after `resolve --std DIR` on N's: the same on both.
    fn flags(self) -> &'static [&'static str] {
        match self {
            Mode::Check => &[],
            Mode::Wasm => &["--target", "wasm"],
            Mode::Test => &["--test"],
        }
    }
}

/// The error cases of the resolver (spec §3.5, §4): the inline sources of
/// `nova-resolver`'s tests and of the type checker's tests that reach the
/// resolver, each a file, or a directory whose `main.nova` is the root of
/// a program of several modules; and, from 5.2b (ADR 0054), the programs
/// the driver's, `run_tests.rs`'s and `wasm_tests.rs`'s tests resolve as
/// packages, for the WASM target or under test mode, packages each a
/// directory holding a `nova.toml` ([`case_roots`]). They are where the
/// mode they are resolved under puts them: `cases/resolve/` under `check`,
/// `cases/resolve-wasm/` for the WASM target, and `cases/resolve-test/`
/// under test mode. The directory names the mode, so a case needs no
/// marker of its own.
fn mode_cases_dir(mode: Mode) -> PathBuf {
    cases_dir().join(mode_cases_name(mode))
}

/// [`mode_cases_dir`]'s last component.
fn mode_cases_name(mode: Mode) -> &'static str {
    match mode {
        Mode::Check => "resolve",
        Mode::Wasm => "resolve-wasm",
        Mode::Test => "resolve-test",
    }
}

/// The programs of a directory of cases, each a root named from that
/// directory but those in `apart` (ADR 0053 §9, ADR 0054):
/// - a `.nova` file is a program;
/// - a directory holding a `nova.toml` is a package, and each `.nova` file
///   directly in its `src/`, then in its `tests/`, sorted, is a program's
///   root, a module of that package (`packages`);
/// - any other directory is a loose program whose root is its `main.nova`,
///   but one holding a module named for a std module (`dom.nova`,
///   `ui.nova`, `regex.nova`, `RESERVED_MODULE_NAMES`) runs from inside
///   it, its root named `main.nova` (`apart`): E0093 names that module by
///   its path, the root's directory joined with its file name, which S0
///   writes with `\` on Windows and N with `/`, so the path must have no
///   directory part (ADR 0053 §5).
struct CaseRoots {
    loose: Vec<String>,
    apart: Vec<PathBuf>,
    packages: Vec<String>,
}

fn case_roots(cases: &Path) -> CaseRoots {
    let mut entries: Vec<_> = std::fs::read_dir(cases)
        .expect("read the resolver's cases")
        .map(|e| e.expect("a directory entry"))
        .collect();
    entries.sort_by_key(|e| e.file_name());
    let mut roots = CaseRoots {
        loose: Vec::new(),
        apart: Vec::new(),
        packages: Vec::new(),
    };
    for e in entries {
        let path = e.path();
        let name = e.file_name().to_string_lossy().into_owned();
        if path.is_dir() && path.join("nova.toml").is_file() {
            let before = roots.packages.len();
            for sub in ["src", "tests"] {
                let Ok(dir) = std::fs::read_dir(path.join(sub)) else {
                    continue;
                };
                let mut files: Vec<String> = dir
                    .map(|e| e.expect("a directory entry").file_name())
                    .map(|n| n.to_string_lossy().into_owned())
                    .filter(|n| n.ends_with(".nova"))
                    .collect();
                files.sort();
                roots
                    .packages
                    .extend(files.into_iter().map(|f| format!("{name}/{sub}/{f}")));
            }
            assert!(
                roots.packages.len() > before,
                "{} has no root",
                path.display()
            );
        } else if path.is_dir() {
            assert!(
                path.join("main.nova").is_file(),
                "{} has no main.nova",
                path.display()
            );
            if ["dom", "ui", "regex"]
                .iter()
                .any(|std| path.join(format!("{std}.nova")).is_file())
            {
                roots.apart.push(path);
            } else {
                roots.loose.push(format!("{name}/main.nova"));
            }
        } else if name.ends_with(".nova") {
            roots.loose.push(name);
        }
    }
    roots
}

/// [`agree_on_resolution_in`] `mode` on the resolver's cases in `cases`
/// ([`mode_cases_dir`], or a copy of it) ([`case_roots`]): the loose
/// programs and the packages' roots from `cases`, in one process a side,
/// then each program apart from its own directory. Returns S0's output,
/// which is N's, and how many programs it holds.
fn agree_on_resolve_cases(mode: Mode, cases: &Path) -> (String, usize) {
    let roots = case_roots(cases);
    let count = roots.loose.len() + roots.apart.len() + roots.packages.len();
    let from_cases: Vec<String> = roots.loose.into_iter().chain(roots.packages).collect();
    let mut all = agree_on_resolution_in(mode, cases, &from_cases, 0);
    for dir in &roots.apart {
        all.push_str(&agree_on_resolution_in(
            mode,
            dir,
            &["main.nova".to_string()],
            0,
        ));
    }
    (all, count)
}

/// Whether `file`, a corpus file relative to the repository, is directly
/// in a package's `src/` or `tests/` (`nova_driver::package_of`).
fn in_package(file: &str) -> bool {
    let path = root().join(file);
    let parent = path.parent().expect("a parent");
    matches!(
        parent.file_name().and_then(|n| n.to_str()),
        Some("src" | "tests")
    ) && parent
        .parent()
        .is_some_and(|p| p.join("nova.toml").is_file())
}

/// The loose programs of the corpus: every corpus file but those directly
/// in a package's `src/` or `tests/` ([`package_corpus`]), each a file run
/// alone or a root with the sibling files it imports.
fn loose_corpus() -> Vec<String> {
    corpus().into_iter().filter(|f| !in_package(f)).collect()
}

/// The corpus files directly in a package's `src/` or `tests/` (5.2b):
/// each a root, a module of its package.
fn package_corpus() -> Vec<String> {
    corpus().into_iter().filter(|f| in_package(f)).collect()
}

/// The corpus files resolved for the WASM target (spec §4.2): those under
/// `tests/dom/` and `tests/wasm/`, packages included.
fn wasm_corpus() -> Vec<String> {
    corpus()
        .into_iter()
        .filter(|f| f.starts_with("tests/dom/") || f.starts_with("tests/wasm/"))
        .collect()
}

/// The corpus files resolved under test mode (spec §4.3): those that hold
/// a line beginning with `@test`, after its indentation.
fn test_corpus() -> Vec<String> {
    let root = root();
    corpus()
        .into_iter()
        .filter(|f| {
            let text = std::fs::read_to_string(root.join(f)).expect("read a corpus file");
            text.lines().any(|l| l.trim_start().starts_with("@test"))
        })
        .collect()
}

/// The resolution dump through both sides under `check` (ADR 0053):
/// [`resolution_in`] [`Mode::Check`].
fn resolution() -> &'static Dump {
    resolution_in(Mode::Check)
}

/// The resolution dump through both sides under `mode` (ADR 0053, ADR
/// 0054): S0's `check --dump-resolution`, and N's `resolve --std DIR`, DIR
/// the repository's `std/`, each with the mode's flags and followed by the
/// roots.
fn resolution_in(mode: Mode) -> &'static Dump {
    static DUMPS: [OnceLock<Dump>; 3] = [OnceLock::new(), OnceLock::new(), OnceLock::new()];
    DUMPS[mode as usize].get_or_init(|| dump_with(mode, &[]))
}

/// std's part through both sides under `mode`: S0's `check
/// --dump-resolution --std`, and N's `resolve --std DIR --std-part`, each
/// with the mode's flags.
fn std_resolution(mode: Mode) -> &'static Dump {
    static DUMPS: [OnceLock<Dump>; 3] = [OnceLock::new(), OnceLock::new(), OnceLock::new()];
    DUMPS[mode as usize].get_or_init(|| dump_with(mode, &["--std"]))
}

/// The resolution dump under `mode`, with `extra` after S0's flags: `--std`
/// is N's `--std-part`, and any other is passed to both as it is.
fn dump_with(mode: Mode, extra: &[&str]) -> Dump {
    let s0: Vec<&str> = RESOLUTION_S0
        .iter()
        .chain(mode.flags())
        .chain(extra)
        .copied()
        .collect();
    let std_dir = std_dir();
    let mut n = vec!["resolve", "--std", std_dir.as_str()];
    n.extend(mode.flags());
    n.extend(
        extra
            .iter()
            .map(|a| if *a == "--std" { "--std-part" } else { a }),
    );
    Dump {
        s0: leak_args(&s0),
        n: leak_args(&n),
    }
}

/// The repository's `std/`, which N reads its std modules from.
fn std_dir() -> String {
    root().join("std").display().to_string()
}

/// `args` for a [`Dump`], which holds them for the whole run.
fn leak_args(args: &[&str]) -> &'static [&'static str] {
    let owned: Vec<&'static str> = args
        .iter()
        .map(|a| &*Box::leak(a.to_string().into_boxed_str()))
        .collect();
    Box::leak(owned.into_boxed_slice())
}

/// [`agree_on_resolution_in`] [`Mode::Check`].
fn agree_on_resolution(dir: &Path, files: &[String], code: i32) -> String {
    agree_on_resolution_in(Mode::Check, dir, files, code)
}

/// [`agree_on`] the resolution dump under `mode`: `files`, relative to
/// `dir`, each a program's root, through both sides, all in one process a
/// side, each side exiting with `code`; fail with the report of the first
/// difference. Returns S0's output, which is N's. N reads and parses std
/// once per process, about 0.4 s with the debug runtime (0.55 s for the
/// WASM target, which also parses `STD_MODULES` for `missing`), so a set
/// of roots goes to one process, not to batches (5.2b, ADR 0054 §9), and
/// the callers run their sets side by side.
fn agree_on_resolution_in(mode: Mode, dir: &Path, files: &[String], code: i32) -> String {
    if files.is_empty() {
        return String::new();
    }
    compare_batch(resolution_in(mode), dir, files, code, &nova(), selfhost())
        .unwrap_or_else(|report| panic!("{report}"))
}

/// [`agree_on_resolution_in`] `files` in `parts` processes a side, side by
/// side, root `i` in part `i % parts`: for a set whose roots are slow to
/// load, the corpus's packages (`selfhost/src/`'s each reach most of N),
/// which in one process would make the longest wait of the file. Returns
/// S0's output, each root's part in the roots' order, each checked to be
/// its root's, and none left over, so no root is dropped or dealt twice.
fn agree_on_resolution_in_parts(
    mode: Mode,
    dir: &Path,
    files: &[String],
    code: i32,
    parts: usize,
) -> String {
    agree_in_parts(files, parts, |part| {
        agree_on_resolution_in(mode, dir, part, code)
    })
}

/// `agree` on `files` in `parts` processes a side, side by side, root `i`
/// in part `i % parts` ([`agree_on_resolution_in_parts`]): each root's
/// part of the outputs in the roots' order, each checked to be its root's,
/// and none left over. The HIR dump's sets go through it too (5.3a).
fn agree_in_parts(
    files: &[String],
    parts: usize,
    agree: impl Fn(&[String]) -> String + Sync,
) -> String {
    let parts = parts.clamp(1, files.len().max(1));
    let dealt: Vec<Vec<String>> = (0..parts)
        .map(|k| files.iter().skip(k).step_by(parts).cloned().collect())
        .collect();
    let agree = &agree;
    let outs: Vec<String> = std::thread::scope(|scope| {
        let runs: Vec<_> = dealt
            .iter()
            .map(|part| scope.spawn(move || agree(part)))
            .collect();
        joined(runs)
    });
    // Each output's parts, by its roots' headers, dealt back in order.
    let mut split: Vec<std::collections::VecDeque<String>> =
        outs.iter().map(|out| headed_parts(out)).collect();
    let mut all = String::new();
    for (i, root) in files.iter().enumerate() {
        let part = split[i % parts].pop_front().expect("each root's part");
        assert!(
            part.starts_with(&format!("== {root}\n")),
            "root {i}, {root}, was dealt the part of {}",
            part.lines().next().unwrap_or("")
        );
        all.push_str(&part);
    }
    assert!(
        split.iter().all(|s| s.is_empty()),
        "a part no root was dealt"
    );
    all
}

/// Each root's part of `out`, its header line first, in order; anything
/// before the first header is a part of its own.
fn headed_parts(out: &str) -> std::collections::VecDeque<String> {
    let mut roots = std::collections::VecDeque::new();
    for line in out.split_inclusive('\n') {
        if line.starts_with("== ") || roots.is_empty() {
            roots.push_back(String::new());
        }
        roots.back_mut().expect("a root's part").push_str(line);
    }
    roots
}

/// `nova check`'s help names neither hidden flag, and every `nova check`
/// command line whose first argument after `check` is not
/// `--dump-resolution` is parsed as before the flags (ADR 0053 §1): each
/// shape here gives the base's error, byte for byte, tips and usage line
/// included, which names neither flag; with `--help` before the flag,
/// `check`'s help. The dump's own parser refuses its misuses with one
/// error and the exit code 2.
#[test]
fn the_resolution_dump_flags_are_hidden_and_refused_as_before() {
    let help = Command::new(nova())
        .args(["check", "--help"])
        .output()
        .expect("run nova check --help");
    let help = String::from_utf8_lossy(&help.stdout).into_owned();
    assert!(help.contains("--target"), "{help}");
    assert!(!help.contains("dump-resolution"), "{help}");
    assert!(!help.contains("--std"), "{help}");
    assert!(!help.contains("--test"), "{help}");
    let out = Command::new(nova())
        .args(["check", "--help", "--dump-resolution"])
        .output()
        .expect("run nova check --help --dump-resolution");
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(String::from_utf8_lossy(&out.stdout), help);
    // The base's errors: (arguments, the argument named, the usage line's
    // arguments); a tip follows a refused flag, as clap gives it.
    let (opts, file, target) = ("[OPTIONS] [FILE]", "<FILE>", "--target <TARGET> [FILE]");
    for (args, named, usage) in [
        (&["check", "a.nova", "b.nova"][..], "b.nova", opts),
        (&["check", "a.nova", ""], "", opts),
        (&["check", "--std"], "--std", opts),
        (&["check", "--std", "a.nova"], "--std", opts),
        (&["check", "--", "a.nova", "b.nova"], "b.nova", opts),
        (
            &["check", "--target", "wasm", "a.nova", "b.nova"],
            "b.nova",
            opts,
        ),
        (&["check", "a.nova", "--std"], "--std", file),
        (&["check", "--st", "a.nova"], "--st", opts),
        (&["check", "--stdd", "a.nova"], "--stdd", opts),
        (&["check", "--std-part", "a.nova"], "--std-part", opts),
        (&["check", "--test", "a.nova"], "--test", opts),
        (&["check", "--test"], "--test", opts),
        (&["check", "a.nova", "--test"], "--test", file),
        (
            &["check", "--test", "--dump-resolution", "a.nova"],
            "--test",
            opts,
        ),
        (&["check", "--dump", "a.nova"], "--dump", opts),
        (&["check", "--dump-res", "a.nova"], "--dump-res", opts),
        (
            &["check", "--dump-resolutio", "a.nova"],
            "--dump-resolutio",
            opts,
        ),
        (&["check", "--std=1", "a.nova"], "--std", opts),
        (
            &["check", "--dump-resolution=1", "a.nova"],
            "--dump-resolution",
            opts,
        ),
        (&["check", "--std", "--std", "a.nova"], "--std", opts),
        (
            &["check", "a.nova", "b.nova", "--target", "bogus"],
            "b.nova",
            opts,
        ),
        (&["check", "--std", "--help"], "--std", opts),
        (&["check", "--std", "-h"], "--std", opts),
        (&["check", "a.nova", "b.nova", "--bogus"], "b.nova", opts),
        (
            &["check", "a.nova", "--dump-resolution"],
            "--dump-resolution",
            file,
        ),
        (
            &["check", "--target", "native", "--dump-resolution", "a.nova"],
            "--dump-resolution",
            target,
        ),
    ] {
        let out = Command::new(nova())
            .args(args)
            .output()
            .expect("run nova check");
        let stderr = String::from_utf8_lossy(&out.stderr);
        let tip = if named.starts_with('-') {
            format!("  tip: to pass '{named}' as a value, use '-- {named}'\n\n")
        } else {
            String::new()
        };
        assert_eq!(out.status.code(), Some(2), "{args:?}: {stderr}");
        assert_eq!(
            stderr,
            format!(
                "error: unexpected argument '{named}' found\n\n{tip}\
                 Usage: nova{EXE_SUFFIX} check {usage}\n\n\
                 For more information, try '--help'.\n"
            ),
            "{args:?}"
        );
        assert!(out.stdout.is_empty(), "{args:?}");
    }
    // The dump's misuses, which the base has no form of; `--test` is
    // native only, as `nova test` is (5.2b).
    for args in [
        &["--stdd"][..],
        &["--std", "--std"],
        &["--target", "bogus", "a.nova"],
        &["--help"],
        &["-h"],
        &["--dump-resolution", "a.nova"],
        &["--test", "--test", "a.nova"],
        &["--test=1", "a.nova"],
        &["--tests", "a.nova"],
        &["--test", "--target", "wasm", "a.nova"],
        &["--target=wasm", "--test", "--std"],
        &["--test", "--std", "a.nova"],
        &["--test"],
    ] {
        let out = Command::new(nova())
            .args(RESOLUTION_S0)
            .args(args)
            .output()
            .expect("run nova check --dump-resolution");
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert_eq!(out.status.code(), Some(2), "{args:?}: {stderr}");
        assert!(stderr.starts_with("error: "), "{args:?}: {stderr}");
        assert_eq!(stderr.matches("error:").count(), 1, "{args:?}: {stderr}");
        // A usage line, when clap gives one, is the dump's own.
        assert_eq!(
            stderr.matches("Usage: ").count(),
            stderr
                .matches("Usage: nova check --dump-resolution ")
                .count(),
            "{args:?}: {stderr}"
        );
        assert!(out.stdout.is_empty(), "{args:?}");
    }
}

/// Each root's part follows a header with its path as given; a root that
/// cannot be read is `IOERR` and its kind, the rest are dumped, and the
/// exit code is 2; a root in a package is a module of the package (ADR
/// 0054); a program that fails to load holds the diagnostics so far;
/// `--std` prints std's part for the target and mode. N prints the same
/// for the same roots.
#[test]
fn the_resolution_dump_has_a_header_per_root_and_std_its_own_part() {
    let dir = fresh_dir("resolution-headers");
    std::fs::write(dir.join("a.nova"), "fn main() {}\n").expect("write a.nova");
    std::fs::write(dir.join("b.nova"), "fn g( {").expect("write b.nova");
    std::fs::create_dir_all(dir.join("pkg").join("src")).expect("create pkg/src");
    std::fs::write(dir.join("pkg").join("nova.toml"), MANIFEST).expect("write nova.toml");
    std::fs::write(
        dir.join("pkg").join("src").join("main.nova"),
        "fn main() {}\n",
    )
    .expect("write pkg/src/main.nova");
    let out = Command::new(nova())
        .current_dir(&dir)
        .args(RESOLUTION_S0)
        .args(["a.nova", "missing.nova", "pkg/src/main.nova", "b.nova"])
        .output()
        .expect("run nova check --dump-resolution");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert_eq!(out.status.code(), Some(2), "{stdout}");
    assert!(
        stdout.starts_with(
            "== a.nova\n(Program target=native resolved=true\n  \
             (Module 0 \"a\" package=None)\n  (StdStart module=1 def=1 item=1)\n  \
             (Def.Fn u0 \"main\" \"a\":3..7 item=0)\n  (Scope 0\n"
        ),
        "{stdout}"
    );
    assert!(
        stdout.contains(
            "  (Items 0..1 0))\n(Diagnostics)\n\
             == missing.nova\nIOERR NotFound\n\
             == pkg/src/main.nova\n(Program target=native resolved=true\n  \
             (Module 0 \"main\" package=0)\n"
        ),
        "{stdout}"
    );
    assert!(
        stdout.contains(
            "  (Items 0..1 0))\n(Diagnostics)\n\
             == b.nova\n(Program target=native resolved=false\n  \
             (Module 0 \"b\" package=None))\n(Diagnostics\n  \
             (Error \"P0001\" \"expected identifier (in parameter name), found `{`\"\n    \
             (Primary \"b\":6..7 \"here\"))\n"
        ),
        "{stdout}"
    );
    // N prints the same, a package's root, a file that is not UTF-8 and a
    // root beside a `nova.toml` that is a directory, which makes no package,
    // included.
    std::fs::write(dir.join("latin1.nova"), b"fn \xe9() {}\n").expect("write latin1.nova");
    std::fs::create_dir_all(dir.join("dirpkg").join("nova.toml")).expect("create nova.toml/");
    std::fs::create_dir_all(dir.join("dirpkg").join("src")).expect("create dirpkg/src");
    std::fs::write(
        dir.join("dirpkg").join("src").join("main.nova"),
        "fn main() {}\n",
    )
    .expect("write dirpkg/src/main.nova");
    let files = [
        "a.nova",
        "missing.nova",
        "pkg/src/main.nova",
        "b.nova",
        "dirpkg/src/main.nova",
        "latin1.nova",
    ]
    .map(String::from);
    let out = agree_on_resolution(&dir, &files, 2);
    assert!(
        out.contains("== dirpkg/src/main.nova\n(Program target=native resolved=true\n"),
        "{out}"
    );
    assert!(
        out.ends_with("== latin1.nova\nIOERR InvalidData\n"),
        "{out}"
    );
    // No root: nothing printed, and 2; nor a root with `--std`.
    for args in [&[][..], &["--std", "a.nova"]] {
        let out = Command::new(nova())
            .current_dir(&dir)
            .args(RESOLUTION_S0)
            .args(args)
            .output()
            .expect("run nova check --dump-resolution");
        assert_eq!(out.status.code(), Some(2), "{args:?}");
        assert!(out.stdout.is_empty(), "{args:?}");
    }
    // An empty root is a file that is not there (ADR 0053 §1), not a
    // refused argument.
    let out = Command::new(nova())
        .current_dir(&dir)
        .args(RESOLUTION_S0)
        .arg("")
        .output()
        .expect("run nova check --dump-resolution \"\"");
    assert_eq!(out.status.code(), Some(2));
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        "== \nIOERR NotFound\n"
    );
    assert!(out.stderr.is_empty());
    for (args, head) in [
        (
            &["--target", "native"][..],
            "(Std target=native modules=22 ",
        ),
        (&["--target", "wasm"], "(Std target=wasm modules=17 "),
        (&["--test"], "(Std target=native mode=test modules=23 "),
    ] {
        let target = args.join(" ");
        let out = Command::new(nova())
            .args(RESOLUTION_S0)
            .arg("--std")
            .args(args)
            .output()
            .expect("run nova check --dump-resolution --std");
        let stdout = String::from_utf8_lossy(&out.stdout);
        assert_eq!(out.status.code(), Some(0), "{target}");
        assert!(stdout.starts_with(head), "{target}: {}", &stdout[..80]);
        assert!(stdout.ends_with("))\n(Diagnostics)\n"), "{target}");
        assert!(
            !stdout.contains(" u"),
            "{target}: std's part names a user definition"
        );
    }
}

/// std's part, every loose corpus program and every resolver case give the
/// same resolution dump on both sides, byte for byte (spec §3.5, §3.7):
/// std's part once, then the programs, [`BATCH`] to a process. 5.2b (spec
/// §4, §4.5; ADR 0054) adds std's WASM and test-mode parts, the corpus's
/// packages' files natively, its WASM programs (`tests/dom/`,
/// `tests/wasm/`) for the WASM target and its files with tests under test
/// mode, and the cases of every mode, each compared on both sides. Every
/// form of the dump's `KINDS` appears in these dumps, every form they print
/// is listed, and no form of `LATER_KINDS` appears; E0084 and E0085 occur
/// only under test mode, which keeps `@test` functions, and E0090 only for
/// the WASM target. The dumps are S0's and N's alike, so each holds them.
#[test]
fn the_resolution_dumps_agree_on_std_the_corpus_and_the_cases() {
    let root = root();
    // std's parts side by side, while the corpus and the cases are listed.
    let std_parts: Vec<String> = std::thread::scope(|scope| {
        let parts: Vec<_> = [Mode::Check, Mode::Wasm, Mode::Test]
            .into_iter()
            .map(|mode| {
                let root = &root;
                scope.spawn(move || {
                    compare_batch(std_resolution(mode), root, &[], 0, &nova(), selfhost())
                        .unwrap_or_else(|report| panic!("{mode:?}: {report}"))
                })
            })
            .collect();
        joined(parts)
    });
    for (part, mode) in std_parts.iter().zip([Mode::Check, Mode::Wasm, Mode::Test]) {
        assert!(part.ends_with("))\n(Diagnostics)\n"), "{mode:?}");
    }
    for (part, head) in std_parts.iter().zip([
        "(Std target=native modules=22 ",
        "(Std target=wasm modules=17 ",
        "(Std target=native mode=test modules=23 ",
    ]) {
        assert!(part.starts_with(head), "{}", &part[..80]);
    }
    let loose = loose_corpus();
    // 251 loose programs at 5.2a.
    assert!(loose.len() >= 240, "only {} loose programs", loose.len());
    // 5.2b: the 67 files directly in a package's src/ or tests/, in 11
    // packages (the nine the spec counts, `05-geometry`'s dependency and
    // the VS Code extension's fixture), each a root, which 5.2a skipped.
    let packages = package_corpus();
    let package_dirs: std::collections::BTreeSet<&str> = packages
        .iter()
        .filter_map(|f| f.rsplitn(3, '/').nth(2))
        .collect();
    assert!(
        packages.len() >= 60,
        "only {} package files",
        packages.len()
    );
    assert!(
        package_dirs.contains("examples/05-geometry/shapes") && package_dirs.len() >= 10,
        "{package_dirs:?}"
    );
    // 39 WASM programs at 5.2b, six of them a package's; 9 files with tests.
    let wasm = wasm_corpus();
    assert!(wasm.len() >= 35, "only {} WASM programs", wasm.len());
    let tests = test_corpus();
    assert!(tests.len() >= 8, "only {} files with tests", tests.len());
    eprintln!(
        "the resolution pass compares {} loose programs, {} package files in {} packages, \
         {} WASM programs and {} files with tests",
        loose.len(),
        packages.len(),
        package_dirs.len(),
        wasm.len(),
        tests.len()
    );
    // The corpus and the cases side by side.
    let (check, wasm_dumps, test_dumps, counts) = std::thread::scope(|scope| {
        let cases: Vec<_> = [Mode::Check, Mode::Wasm, Mode::Test]
            .into_iter()
            .map(|mode| scope.spawn(move || agree_on_resolve_cases(mode, &mode_cases_dir(mode))))
            .collect();
        let package_dumps =
            scope.spawn(|| agree_on_resolution_in_parts(Mode::Check, &root, &packages, 0, 3));
        let wasm_dumps = scope.spawn(|| agree_on_resolution_in(Mode::Wasm, &root, &wasm, 0));
        let test_dumps = scope.spawn(|| agree_on_resolution_in(Mode::Test, &root, &tests, 0));
        let mut check = agree_on_resolution(&root, &loose, 0);
        check.push_str(&package_dumps.join().expect("the packages' thread"));
        let mut wasm_dumps = wasm_dumps.join().expect("the WASM programs' thread");
        let mut test_dumps = test_dumps.join().expect("the tests' thread");
        let mut counts = Vec::new();
        for (mode, case) in [Mode::Check, Mode::Wasm, Mode::Test].into_iter().zip(cases) {
            let (dumps, count) = case.join().expect("a mode's cases' thread");
            counts.push(count);
            match mode {
                Mode::Check => check.push_str(&dumps),
                Mode::Wasm => wasm_dumps.push_str(&dumps),
                Mode::Test => test_dumps.push_str(&dumps),
            }
        }
        (check, wasm_dumps, test_dumps, counts)
    });
    // 103 cases at 5.2a; at 5.2b 145 programs under `check` (42 of them a
    // package's roots), 30 for the WASM target and 126 under test mode.
    assert!(counts[0] >= 130, "only {} resolver cases", counts[0]);
    assert!(counts[1] >= 25, "only {} WASM cases", counts[1]);
    assert!(counts[2] >= 115, "only {} test-mode cases", counts[2]);
    // Each root's part, so every program was compared.
    let parts = |dumps: &str, head: &str| dumps.lines().filter(|l| l.starts_with(head)).count();
    assert_eq!(
        parts(&check, "(Program target=native resolved="),
        loose.len() + packages.len() + counts[0]
    );
    assert_eq!(
        parts(&wasm_dumps, "(Program target=wasm resolved="),
        wasm.len() + counts[1]
    );
    assert_eq!(
        parts(&test_dumps, "(Program target=native mode=test resolved="),
        tests.len() + counts[2]
    );
    // E0084 and E0085 only under test mode, E0090 only for the WASM
    // target (decision 8; spec §4.2, §4.3), though cases of every mode hold
    // the programs that would give them; and test mode gives both.
    for (dumps, absent) in [
        (&check, &["E0084", "E0085", "E0090"][..]),
        (&wasm_dumps, &["E0084", "E0085"]),
        (&test_dumps, &["E0090"]),
    ] {
        let codes = codes_in(dumps);
        for code in absent {
            assert!(!codes.contains_key(*code), "{code} in {codes:?}");
        }
    }
    let test_codes = codes_in(&test_dumps);
    assert!(
        test_codes.contains_key("E0084") && test_codes.contains_key("E0085"),
        "{test_codes:?}"
    );
    assert!(codes_in(&wasm_dumps).contains_key("E0090"));
    let mut found = std::collections::HashSet::new();
    for dumps in [&check, &wasm_dumps, &test_dumps]
        .into_iter()
        .chain(&std_parts)
    {
        for line in dumps.lines() {
            found.extend(nova_driver::resolution_dump::forms_on(line));
        }
    }
    let missing: Vec<&str> = nova_driver::resolution_dump::KINDS
        .iter()
        .copied()
        .filter(|k| !found.contains(*k))
        .collect();
    assert!(missing.is_empty(), "no dump holds {missing:?}");
    let unlisted: Vec<&String> = found
        .iter()
        .filter(|f| !nova_driver::resolution_dump::listed(f))
        .collect();
    assert!(unlisted.is_empty(), "{unlisted:?} are in no list");
    let later: Vec<&str> = nova_driver::resolution_dump::LATER_KINDS
        .iter()
        .copied()
        .filter(|k| found.contains(*k))
        .collect();
    assert!(
        later.is_empty(),
        "{later:?} appear, which LATER_KINDS says no program prints"
    );
}

/// The resolver's cases of every mode as a Windows checkout has them
/// ([`crlf`]): git gives no `.gitattributes` rule for `cases/`, so CI's
/// Windows runner compares them with `\r\n`, `nova.toml`s included, and
/// every system does here. A mode whose copy changes no file, as on a
/// Windows checkout, which already has each `\r\n`, is not compared
/// again: `the_resolution_dumps_agree_on_std_the_corpus_and_the_cases`
/// has compared those bytes (5.2b, ADR 0054 §9).
#[test]
fn the_resolution_dumps_agree_on_the_cases_with_windows_line_endings() {
    let dir = fresh_dir("crlf-resolve");
    let mut crlf_files = 0;
    let mut changed_modes = Vec::new();
    for mode in [Mode::Check, Mode::Wasm, Mode::Test] {
        let from = mode_cases_dir(mode);
        let to = dir.join(mode_cases_name(mode));
        let (held, changed) = copy_crlf(&from, &to);
        crlf_files += held;
        if changed > 0 {
            changed_modes.push(mode);
        }
    }
    assert!(
        crlf_files > 300,
        "only {crlf_files} cases have CRLF line endings"
    );
    std::thread::scope(|scope| {
        let modes: Vec<_> = changed_modes
            .into_iter()
            .map(|mode| {
                let cases = dir.join(mode_cases_name(mode));
                scope.spawn(move || (mode, agree_on_resolve_cases(mode, &cases)))
            })
            .collect();
        for handle in modes {
            let (mode, (dumps, count)) = handle.join().expect("a mode's thread");
            let parts = dumps.lines().filter(|l| l.starts_with("(Program ")).count();
            assert_eq!(parts, count, "{mode:?}");
        }
    });
}

/// Copy every file under `from` to `to`, as a Windows checkout has it
/// ([`crlf`]); returns how many copies hold a `\r`, and how many differ
/// from their files.
fn copy_crlf(from: &Path, to: &Path) -> (usize, usize) {
    let (mut held, mut changed) = (0, 0);
    let mut entries: Vec<_> = std::fs::read_dir(from)
        .expect("read a directory of cases")
        .map(|e| e.expect("a directory entry"))
        .collect();
    entries.sort_by_key(|e| e.file_name());
    std::fs::create_dir_all(to).expect("create a directory");
    for e in entries {
        let target = to.join(e.file_name());
        if e.path().is_dir() {
            let (h, c) = copy_crlf(&e.path(), &target);
            held += h;
            changed += c;
        } else {
            let original = std::fs::read(e.path()).expect("read a case");
            let text = crlf(original.clone());
            held += usize::from(text.contains(&b'\r'));
            changed += usize::from(text != original);
            std::fs::write(&target, text).expect("write a case");
        }
    }
    (held, changed)
}

/// However its root is spelled, both sides form the same paths from it:
/// E0093 names the sibling it refuses by the root's directory, as
/// `Path::parent` gives it, joined with the sibling's file name. On Windows
/// `Path::join` writes `\` where N writes `/`, so there only a root with no
/// directory is compared (ADR 0053 §5). On Linux a file name that is not
/// UTF-8 sits beside the root too, which S0's listing drops and N's keeps
/// with U+FFFD: no import can name it, so the dumps still agree.
#[test]
fn a_root_spelled_any_way_names_its_siblings_alike() {
    let dir = fresh_dir("resolution-spellings");
    let sub = dir.join("sub");
    std::fs::create_dir_all(&sub).expect("create sub");
    std::fs::write(sub.join("main.nova"), "import ui\n\nfn main() {}\n").expect("write main.nova");
    std::fs::write(sub.join("ui.nova"), "pub fn f() {}\n").expect("write ui.nova");
    std::fs::write(sub.join("other.nova"), "import shapes\n\nfn main() {}\n")
        .expect("write other.nova");
    #[cfg(target_os = "linux")]
    {
        use std::os::unix::ffi::OsStrExt;
        let name = std::ffi::OsStr::from_bytes(b"shapes\xff.nova");
        std::fs::write(sub.join(name), "pub fn g() {}\n").expect("write a non-UTF-8 name");
    }
    let mut spellings = vec![("sub", "main.nova".to_string())];
    if !cfg!(windows) {
        for root in [
            "sub/main.nova",
            "./sub/main.nova",
            "sub/./main.nova",
            "sub//main.nova",
            "./sub/.//main.nova",
            "sub/../sub/main.nova",
        ] {
            spellings.push((".", root.to_string()));
        }
        for root in ["./main.nova", ".//main.nova", "../sub/main.nova"] {
            spellings.push(("sub", root.to_string()));
        }
        spellings.push((".", sub.join("main.nova").display().to_string()));
    }
    // The roots of each directory in one process.
    for cwd in [".", "sub"] {
        let roots: Vec<String> = spellings
            .iter()
            .filter(|(c, _)| *c == cwd)
            .map(|(_, root)| root.clone())
            .collect();
        if roots.is_empty() {
            continue;
        }
        let out = agree_on_resolution(&dir.join(cwd), &roots, 0);
        assert_eq!(
            out.matches("(Error \"E0093\"").count(),
            roots.len(),
            "{out}"
        );
    }
    let out = agree_on_resolution(&sub, &["other.nova".to_string()], 0);
    assert!(
        out.contains("(Error \"E0001\" \"cannot find module `shapes`\""),
        "{out}"
    );
}

/// A root with no directory part, and a package's (ADR 0053 §5): the
/// directory both sides list for the root's siblings is then `.`, so a
/// directory named `ui.nova` beside `main.nova` is E0093's, though it
/// cannot be read, and a root directly in a package's `src/` or `tests/`,
/// named from the package's directory, is a module of the package, as one
/// named from outside it is (ADR 0054). An empty root is a file that is
/// not there.
#[test]
fn a_root_with_no_directory_part_or_in_a_package_loads_alike() {
    let dir = fresh_dir("resolution-roots");
    std::fs::write(dir.join("main.nova"), "import ui\n\nfn main() {}\n").expect("write main.nova");
    std::fs::create_dir_all(dir.join("ui.nova")).expect("create ui.nova/");
    let out = agree_on_resolution(&dir, &["main.nova".to_string()], 0);
    assert!(
        out.contains("(Program target=native resolved=false\n"),
        "{out}"
    );
    assert_eq!(out.matches("(Error \"E0093\"").count(), 1, "{out}");
    let pkg = dir.join("pkg");
    for sub in ["src", "tests"] {
        std::fs::create_dir_all(pkg.join(sub)).expect("create a package's directory");
        std::fs::write(pkg.join(sub).join("main.nova"), "fn main() {}\n").expect("write main.nova");
    }
    std::fs::write(pkg.join("nova.toml"), MANIFEST).expect("write nova.toml");
    let roots = ["src/main.nova", "tests/main.nova"].map(String::from);
    let out = agree_on_resolution(&pkg, &roots, 0);
    for (root, label) in [("src/main.nova", "main"), ("tests/main.nova", "tests/main")] {
        assert!(
            out.contains(&format!(
                "== {root}\n(Program target=native resolved=true\n  \
                 (Module 0 \"{label}\" package=0)\n"
            )),
            "{out}"
        );
    }
    let roots = ["pkg/tests/main.nova", ""].map(String::from);
    let out = agree_on_resolution(&dir, &roots, 2);
    assert!(
        out.starts_with(
            "== pkg/tests/main.nova\n(Program target=native resolved=true\n  \
             (Module 0 \"tests/main\" package=0)\n"
        ),
        "{out}"
    );
    assert!(out.ends_with("\n== \nIOERR NotFound\n"), "{out}");
}

/// A root's package is found as S0's `package_of` finds it (ADR 0053 §3,
/// ADR 0054), on both sides: by asking whether the path `<dir>/nova.toml` is a file, or a link to
/// one, not by looking for that exact name in a listing of `<dir>`. So a
/// `Nova.toml` makes a package on a case-insensitive disk (macOS's and
/// Windows' by default) on both sides, and on a case-sensitive one on
/// neither; and, but on Windows, a link to a file makes one, a dangling
/// link none, and a directory that can be searched but not listed still
/// holds its `nova.toml` for both (as root, which lists it anyway, that
/// part is any other package). The test asks the disk whether it folds case.
#[test]
fn a_package_is_found_by_its_manifests_path_on_both_sides() {
    #[cfg(unix)]
    let _ = restore_listing(
        &std::env::temp_dir()
            .join("nova-selfhost-resolution-manifests")
            .join("locked"),
    );
    let dir = fresh_dir("resolution-manifests");
    let package = |name: &str| {
        std::fs::create_dir_all(dir.join(name).join("src")).expect("create a package's src/");
        std::fs::write(
            dir.join(name).join("src").join("main.nova"),
            "fn main() {}\n",
        )
        .expect("write main.nova");
        dir.join(name)
    };
    std::fs::write(package("cased").join("Nova.toml"), MANIFEST).expect("write Nova.toml");
    let folds = dir.join("cased").join("nova.toml").is_file();
    #[cfg(unix)]
    let (more, _relisted) = {
        use std::os::unix::fs::{symlink, PermissionsExt};
        std::fs::write(dir.join("real.toml"), MANIFEST).expect("write real.toml");
        symlink("../real.toml", package("linked").join("nova.toml")).expect("link nova.toml");
        symlink("missing.toml", package("dangling").join("nova.toml")).expect("link nova.toml");
        std::fs::write(package("locked").join("nova.toml"), MANIFEST).expect("write nova.toml");
        let relisted = Relisted(dir.join("locked"));
        std::fs::set_permissions(dir.join("locked"), std::fs::Permissions::from_mode(0o311))
            .expect("make locked/ unlistable");
        (
            vec![("linked", true), ("dangling", false), ("locked", true)],
            relisted,
        )
    };
    #[cfg(not(unix))]
    let more = Vec::new();
    let cases: Vec<(&str, bool)> = [("cased", folds)].into_iter().chain(more).collect();
    let roots: Vec<String> = cases
        .iter()
        .map(|(name, _)| format!("{name}/src/main.nova"))
        .collect();
    let out = agree_on_resolution(&dir, &roots, 0);
    for (root, (_, package)) in roots.iter().zip(&cases) {
        let part = if *package {
            "(Program target=native resolved=true\n  (Module 0 \"main\" package=0)\n"
        } else {
            "(Program target=native resolved=true\n  (Module 0 \"main\" package=None)\n"
        };
        assert!(
            out.contains(&format!("== {root}\n{part}")),
            "{root} (a case-folding disk: {folds}): {out}"
        );
    }
}

/// A directory made listable again when dropped, so that `fresh_dir` can
/// remove it next time, whether the test that locked it passed or failed.
#[cfg(unix)]
struct Relisted(PathBuf);

#[cfg(unix)]
impl Drop for Relisted {
    fn drop(&mut self) {
        let _ = restore_listing(&self.0);
    }
}

#[cfg(unix)]
fn restore_listing(dir: &Path) -> std::io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o755))
}

/// A module's label is its file's stem, which may hold what the dump's
/// strings escape: a root named `q"uo\te.nova` is the module
/// `"q\x22uo\x5cte"` on both sides. Windows refuses `"` in a file name.
#[cfg(not(windows))]
#[test]
fn a_root_whose_name_needs_escapes_is_printed_alike() {
    let dir = fresh_dir("resolution-escapes");
    let root = "q\"uo\\te.nova".to_string();
    std::fs::write(dir.join(&root), "fn main() {}\n").expect("write the root");
    let out = agree_on_resolution(&dir, std::slice::from_ref(&root), 0);
    assert!(
        out.contains("(Module 0 \"q\\x22uo\\x5cte\" package=None)"),
        "{out}"
    );
}

/// A root whose path is not UTF-8 (ADR 0053 §5): S0 dumps its program,
/// while N, whose arguments arrive as UTF-8 with U+FFFD in place of what
/// is not, cannot open it and prints `IOERR NotFound`, exiting 2, as for
/// 5.1's dumps (ADR 0051). No input of the differential has such a path;
/// this pins the difference. Linux only: macOS and Windows refuse such a
/// name.
#[cfg(target_os = "linux")]
#[test]
fn a_root_whose_path_is_not_utf8_is_dumped_by_s0_and_not_found_by_n() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;
    let dir = fresh_dir("resolution-non-utf8");
    std::fs::create_dir(dir.join(OsStr::from_bytes(b"sub\xfe"))).expect("create sub");
    for root in [&b"r\xff.nova"[..], b"sub\xfe/main.nova"] {
        let root = OsStr::from_bytes(root);
        std::fs::write(dir.join(root), "fn main() {}\n").expect("write the root");
        let s0 = Command::new(nova())
            .current_dir(&dir)
            .args(RESOLUTION_S0)
            .arg(root)
            .output()
            .expect("run nova check --dump-resolution");
        let stdout = String::from_utf8_lossy(&s0.stdout);
        assert_eq!(s0.status.code(), Some(0), "{root:?}: {stdout}");
        assert!(
            stdout.contains("\n(Program target=native resolved=true\n"),
            "{root:?}: {stdout}"
        );
        let n = Command::new(selfhost())
            .current_dir(&dir)
            .args(resolution().n)
            .arg(root)
            .output()
            .expect("run selfhost resolve");
        let stdout = String::from_utf8_lossy(&n.stdout);
        assert_eq!(n.status.code(), Some(2), "{root:?}: {stdout}");
        assert!(stdout.ends_with("\nIOERR NotFound\n"), "{root:?}: {stdout}");
    }
}

/// The name fuzzer's fixed seeds and counts every run checks (spec §3.5),
/// and, from 5.2b (spec §4.5, ADR 0054), its WASM and package siblings'.
/// The loose inputs are also resolved under test mode, which keeps their
/// `@test` functions; the package's under `check`, each in a package whose
/// manifests are one of four forms ([`fuzz::package_manifests`]), and the
/// first seed's also under test mode and the second's for the WASM target,
/// in the process of that mode's loose inputs, which keeps the fuzzer's
/// time in proportion (ADR 0054).
const NAME_SEEDS: [u64; 3] = [301, 302, 303];
const NAME_COUNT: usize = 50;
const WASM_NAME_SEEDS: [u64; 3] = [311, 312, 313];
const WASM_NAME_COUNT: usize = 20;
const PACKAGE_NAME_SEEDS: [u64; 3] = [321, 322, 323];
const PACKAGE_NAME_COUNT: usize = 30;

/// The resolver's 12 codes (spec §2; E0107 from 6.3). `check` gives a
/// loose native program 9 of them; E0084 and E0085 are a `@test`
/// function's, which only test mode keeps, and E0090 is the WASM target's
/// (decision 8).
const RESOLVER_CODES: [&str; 12] = [
    "E0001", "E0002", "E0082", "E0083", "E0084", "E0085", "E0089", "E0090", "E0092", "E0102",
    "E0107", "E0900",
];
const TEST_MODE_CODES: [&str; 2] = ["E0084", "E0085"];
const WASM_CODES: [&str; 1] = ["E0090"];

/// The two notes the loader puts on E0001 in a package (spec §4.1): a
/// package with no library imported from its own `tests/`, and a
/// dev-dependency imported from `src/`.
const E0001_NOTES: [&str; 2] = [
    " has no src/lib.nova\")",
    " is a dev-dependency, which only `tests/` files can import\")",
];

/// `count` name-mutated programs from `seed` ([`fuzz::name_mutate`]), each
/// one of `files`, under `root`, that the seed picks and that parses. As
/// for [`mutations_of`], the files are picked from their sorted list and
/// read with each `\r\n` as `\n`, so a seed gives the same inputs on every
/// system. Input `i` is written as `f{i:05}.nova`, which a self-import
/// names.
fn names_of(root: &Path, files: &[String], seed: u64, count: usize) -> Vec<String> {
    names_of_with(root, files, seed, count, fuzz::name_mutate)
}

/// [`names_of`], each input made by `mutate`, which takes the rng, the
/// source and the input's stem.
fn names_of_with<T>(
    root: &Path,
    files: &[String],
    seed: u64,
    count: usize,
    mutate: impl Fn(&mut SplitMix64, &str, &str) -> T,
) -> Vec<T> {
    let mut files = files.to_vec();
    files.sort();
    let mut rng = SplitMix64::new(seed);
    (0..count)
        .map(|i| loop {
            let file = rng.pick(&files);
            let source = std::fs::read_to_string(root.join(file))
                .expect("read a corpus file")
                .replace("\r\n", "\n");
            if fuzz::parses(&source) {
                break mutate(&mut rng, &source, &format!("f{i:05}"));
            }
        })
        .collect()
}

/// The name-mutated loose corpus: [`names_of`] it.
fn names(seed: u64, count: usize) -> Vec<String> {
    names_of(&root(), &loose_corpus(), seed, count)
}

/// The loose WASM programs of the corpus, which [`wasm_names`] mutates.
fn loose_wasm_corpus() -> Vec<String> {
    wasm_corpus()
        .into_iter()
        .filter(|f| !in_package(f))
        .collect()
}

/// The name-mutated loose WASM programs ([`fuzz::wasm_name_mutate`]).
fn wasm_names_of(root: &Path, files: &[String], seed: u64, count: usize) -> Vec<String> {
    names_of_with(root, files, seed, count, fuzz::wasm_name_mutate)
}

/// The name-mutated loose corpus as modules of [`fuzz::PACKAGE_FILES`]'
/// package ([`fuzz::package_name_mutate`]): whether each is in `tests/`,
/// and its text.
fn package_names_of(root: &Path, files: &[String], seed: u64, count: usize) -> Vec<(bool, String)> {
    names_of_with(root, files, seed, count, fuzz::package_name_mutate)
}

/// Write `inputs` to a fixed directory named after `name`, as
/// `f00000.nova` and on, beside [`fuzz::NAME_SIBLINGS`]: the directory, and
/// the inputs' files, each a program's root.
fn write_name_inputs(name: &str, inputs: &[String]) -> (PathBuf, Vec<String>) {
    let dir = fresh_dir(name);
    let files = write_name_inputs_in(&dir, inputs);
    (dir, files)
}

/// [`write_name_inputs`] into `dir`, which exists: the inputs' files.
fn write_name_inputs_in(dir: &Path, inputs: &[String]) -> Vec<String> {
    for (stem, source) in fuzz::NAME_SIBLINGS {
        std::fs::write(dir.join(format!("{stem}.nova")), source).expect("write a sibling");
    }
    let mut files = Vec::with_capacity(inputs.len());
    for (i, input) in inputs.iter().enumerate() {
        let file = format!("f{i:05}.nova");
        std::fs::write(dir.join(&file), input).expect("write a name-fuzz input");
        files.push(file);
    }
    files
}

/// Each seed's inputs, [`write_name_inputs`] into a directory named for
/// the seed in a fixed directory named after `name`: that directory, and
/// every seed's roots, relative to it (`301/f00000.nova`), so that one
/// process a side resolves all the seeds' inputs ([`seed_parts`]).
fn write_seeded_inputs(name: &str, seeded: &[(u64, Vec<String>)]) -> (PathBuf, Vec<String>) {
    let dir = fresh_dir(name);
    let mut roots = Vec::new();
    for (seed, inputs) in seeded {
        let sub = dir.join(seed.to_string());
        std::fs::create_dir_all(&sub).expect("create a seed's directory");
        let files = write_name_inputs_in(&sub, inputs);
        roots.extend(files.into_iter().map(|f| format!("{seed}/{f}")));
    }
    (dir, roots)
}

/// The parts of `dump`, a resolution dump of [`write_seeded_inputs`]'
/// roots, whose roots are `seed`'s, each from its `== ` header on.
fn seed_parts(dump: &str, seed: u64) -> String {
    parts_under(dump, &seed.to_string())
}

/// The parts of `dump` whose roots are in the directory `dir`, each from
/// its `== ` header on.
fn parts_under(dump: &str, dir: &str) -> String {
    let header = format!("== {dir}/");
    let mut out = String::new();
    let mut keep = false;
    for line in dump.split_inclusive('\n') {
        if line.starts_with("== ") {
            keep = line.starts_with(&header);
        }
        if keep {
            out.push_str(line);
        }
    }
    out
}

/// Write [`fuzz::PACKAGE_FILES`] to `dir`, which exists, once for each
/// form of [`fuzz::package_manifests`], `v0/` to `v3/`, each with its
/// manifests in that form and [`fuzz::NAME_SIBLINGS`] in its `app/src/` and
/// `app/tests/`, and input `i` as `f{i:05}.nova` in the `app/tests/` or
/// `app/src/` of form `i % 4`: the inputs' roots, relative to `dir`.
fn write_package_inputs_in(dir: &Path, inputs: &[(bool, String)]) -> Vec<String> {
    let forms = fuzz::package_manifests();
    // Form 3's manifests end every line with `\r\n`, which no other input
    // reaching N's manifest reader through the fuzzer does.
    for text in [&forms[3].0, &forms[3].1] {
        assert_eq!(text.matches("\r\n").count(), text.matches('\n').count());
        assert!(text.contains("\r\n"), "{text:?}");
    }
    for (k, (app_manifest, dep_manifest)) in forms.iter().enumerate() {
        let form = dir.join(format!("v{k}"));
        for (path, text) in fuzz::PACKAGE_FILES {
            let text = match path {
                "app/nova.toml" => app_manifest.as_str(),
                "dep/nova.toml" => dep_manifest.as_str(),
                _ => text,
            };
            let path = form.join(path);
            std::fs::create_dir_all(path.parent().expect("a parent")).expect("create a directory");
            std::fs::write(path, text).expect("write a package's file");
        }
        for sub in ["src", "tests"] {
            let app = form.join("app").join(sub);
            std::fs::create_dir_all(&app).expect("create a package's directory");
            for (stem, source) in fuzz::NAME_SIBLINGS {
                std::fs::write(app.join(format!("{stem}.nova")), source).expect("write a sibling");
            }
        }
    }
    let mut roots = Vec::with_capacity(inputs.len());
    for (i, (tests, input)) in inputs.iter().enumerate() {
        let sub = if *tests { "tests" } else { "src" };
        let root = format!("v{}/app/{sub}/f{i:05}.nova", i % forms.len());
        std::fs::write(dir.join(&root), input).expect("write a name-fuzz input");
        roots.push(root);
    }
    roots
}

/// How many diagnostics of each code `dump`, a resolution dump, holds.
fn codes_in(dump: &str) -> std::collections::BTreeMap<String, usize> {
    let mut codes = std::collections::BTreeMap::new();
    for line in dump.lines() {
        for kind in ["  (Error \"", "  (Warning \""] {
            if let Some(rest) = line.strip_prefix(kind) {
                let code = rest.split('"').next().unwrap_or("").to_string();
                *codes.entry(code).or_insert(0) += 1;
            }
        }
    }
    codes
}

/// What each of `handles` gave, in order: a thread that panicked fails the
/// test with its panic.
fn joined<T>(handles: Vec<std::thread::ScopedJoinHandle<'_, T>>) -> Vec<T> {
    handles
        .into_iter()
        .map(|h| h.join().unwrap_or_else(|e| std::panic::resume_unwind(e)))
        .collect()
}

/// Each program's part of `dump`, by its root's header.
fn parts_of(dump: &str) -> Vec<&str> {
    dump.split("== ").filter(|p| !p.is_empty()).collect()
}

/// Both sides give the same resolution dump of each of the name fuzzer's
/// inputs from the fixed seeds, and every input reaches the resolver; and,
/// from 5.2b, its inputs under test mode, its WASM sibling's for the WASM
/// target and its package sibling's, with the package's manifests in four
/// forms, one seed's also under test mode and another's for the WASM
/// target. A package's input reaches the resolver, or the loader stops it
/// with E0004 or a noted E0001, and E0004 names its entry on more than one
/// line of a manifest, as the forms place it. Among
/// them every one of the resolver's 12 codes, E0004 and E0001's two notes
/// occur twice or more; E0084 and E0085 only under test mode, E0090 only
/// for the WASM target. The loose inputs of every seed are written to
/// `names/<seed>/` and the WASM ones to `wasm-names/<seed>/`, each set
/// resolved in one process a side and mode ([`write_seeded_inputs`]).
#[test]
fn the_name_fuzzer_agrees_and_gives_every_resolver_code() {
    let root = root();
    let mut all = std::collections::BTreeMap::new();
    let mut add = |dump: &str, mode: Mode, what: &str| {
        let codes = codes_in(dump);
        let absent: &[&str] = match mode {
            Mode::Check => &["E0084", "E0085", "E0090"],
            Mode::Wasm => &TEST_MODE_CODES,
            Mode::Test => &WASM_CODES,
        };
        for code in absent {
            assert!(!codes.contains_key(*code), "{what}: {code} in {codes:?}");
        }
        for (code, n) in codes {
            *all.entry(code).or_insert(0) += n;
        }
        for note in E0001_NOTES {
            *all.entry(note.to_string()).or_insert(0) += dump.matches(note).count();
        }
    };
    let loose = loose_corpus();
    let loose_wasm = loose_wasm_corpus();
    // Every seed's loose inputs in one process a side under `check`, again
    // under test mode, and the WASM inputs in one, each mode in its own
    // thread, as each seed's package inputs, which run from inside their
    // own package; then counted in order, seed by seed.
    let names_inputs: Vec<(u64, Vec<String>)> = NAME_SEEDS
        .iter()
        .map(|&seed| (seed, names(seed, NAME_COUNT)))
        .collect();
    let (names_dir, names_roots) = write_seeded_inputs("names", &names_inputs);
    let wasm_inputs: Vec<(u64, Vec<String>)> = WASM_NAME_SEEDS
        .iter()
        .map(|&seed| {
            let inputs = wasm_names_of(&root, &loose_wasm, seed, WASM_NAME_COUNT);
            (seed, inputs)
        })
        .collect();
    let (wasm_dir, mut wasm_roots) = write_seeded_inputs("wasm-names", &wasm_inputs);
    let package_inputs: Vec<(u64, Vec<(bool, String)>)> = PACKAGE_NAME_SEEDS
        .iter()
        .map(|&seed| {
            (
                seed,
                package_names_of(&root, &loose, seed, PACKAGE_NAME_COUNT),
            )
        })
        .collect();
    // One seed's package inputs under test mode, and another's for the WASM
    // target, in the process of the loose inputs of that mode.
    let mut test_roots = names_roots.clone();
    for ((seed, inputs), (dir, roots)) in package_inputs[..2]
        .iter()
        .zip([(&names_dir, &mut test_roots), (&wasm_dir, &mut wasm_roots)])
    {
        let sub = format!("package-{seed}");
        std::fs::create_dir_all(dir.join(&sub)).expect("create a package seed's directory");
        let found = write_package_inputs_in(&dir.join(&sub), inputs);
        roots.extend(found.into_iter().map(|r| format!("{sub}/{r}")));
    }
    let (check, test, wasm, package_dumps) = std::thread::scope(|scope| {
        let test = scope.spawn(|| agree_on_resolution_in(Mode::Test, &names_dir, &test_roots, 0));
        let wasm = scope.spawn(|| agree_on_resolution_in(Mode::Wasm, &wasm_dir, &wasm_roots, 0));
        let packages: Vec<_> = package_inputs
            .iter()
            .map(|(seed, inputs)| {
                let dir = fresh_dir(&format!("package-names-{seed}"));
                let roots = write_package_inputs_in(&dir, inputs);
                scope.spawn(move || (*seed, inputs.len(), agree_on_resolution(&dir, &roots, 0)))
            })
            .collect();
        let check = agree_on_resolution(&names_dir, &names_roots, 0);
        let [test, wasm] =
            [test, wasm].map(|h| h.join().unwrap_or_else(|e| std::panic::resume_unwind(e)));
        (check, test, wasm, joined(packages))
    });
    for (seed, inputs) in &names_inputs {
        let count = inputs.len();
        let dump = seed_parts(&check, *seed);
        let resolved = dump.matches("resolved=true").count();
        assert_eq!(
            resolved, count,
            "seed {seed}: an input did not reach the resolver"
        );
        add(&dump, Mode::Check, &format!("seed {seed}"));
        let test = seed_parts(&test, *seed);
        assert_eq!(test.matches("resolved=true").count(), count);
        add(&test, Mode::Test, &format!("seed {seed} under test mode"));
    }
    for (seed, inputs) in &wasm_inputs {
        let dump = seed_parts(&wasm, *seed);
        assert_eq!(dump.matches("resolved=true").count(), inputs.len());
        add(&dump, Mode::Wasm, &format!("WASM seed {seed}"));
    }
    let under_modes = [
        (
            Mode::Test,
            parts_under(&test, &format!("package-{}", package_inputs[0].0)),
        ),
        (
            Mode::Wasm,
            parts_under(&wasm, &format!("package-{}", package_inputs[1].0)),
        ),
    ];
    let package_parts = package_dumps
        .into_iter()
        .map(|(seed, count, dump)| (Mode::Check, seed, count, dump))
        .chain(
            under_modes
                .into_iter()
                .zip(&package_inputs)
                .map(|((mode, dump), (seed, inputs))| (mode, *seed, inputs.len(), dump)),
        );
    // The line of each E0004's entry in a manifest, which the manifests'
    // forms put on different lines.
    let mut entry_lines = std::collections::BTreeSet::new();
    for (mode, seed, count, dump) in package_parts {
        for at in dump.split("and the entry at ").skip(1) {
            let entry = at.split('"').next().unwrap_or("");
            entry_lines.insert(entry.rsplit(':').next().unwrap_or("").to_string());
        }
        let parts = parts_of(&dump);
        assert_eq!(parts.len(), count);
        for part in parts {
            let stopped_by_the_loader = part.contains("\n  (Error \"E0004\"")
                || E0001_NOTES.iter().any(|n| part.contains(n));
            assert!(
                part.contains(" resolved=true\n") || stopped_by_the_loader,
                "package seed {seed}: an input did not reach the resolver: {part}"
            );
            assert!(part.contains(" package=0"), "{part}");
        }
        add(
            &dump,
            mode,
            &format!("package seed {seed} ({})", mode_cases_name(mode)),
        );
    }
    assert!(
        entry_lines.len() >= 2,
        "E0004's entries all on one line of a manifest: {entry_lines:?}"
    );
    eprintln!(
        "codes over seeds {NAME_SEEDS:?}, {WASM_NAME_SEEDS:?} and {PACKAGE_NAME_SEEDS:?}: {all:?}"
    );
    for code in RESOLVER_CODES.iter().chain(&["E0004"]).chain(&E0001_NOTES) {
        let n = all.get(*code).copied().unwrap_or(0);
        assert!(n >= 2, "{code} occurs {n} times, under 2, in {all:?}");
    }
}

// === 5.3: the HIR dump (spec 5.3 §3.6 and §4.6, ADR 0055 and ADR 0056) ===
//
// S0's hidden `check --dump-hir` and N's `selfhost hir`: the type
// checker's item tables, then every function with its body checked, then
// the diagnostics, fixes included, of std's three parts, every corpus root
// natively, for the WASM target and under test mode, the type checker's
// cases with both line endings, the type fuzzer's item inputs, the body
// fuzzer's inputs and the depth cases, each compared byte for byte, exit
// codes included, through [`compare_batch`].

/// N's side of the HIR dump ([`HIR_S0`]): `selfhost hir`, before `--std
/// DIR`, the mode's flags and the roots (or `--std-part`).
const HIR_N: &[&str] = &["hir"];

/// The item codes of 5.3a (spec 5.3 §3.2): each occurs among the HIR
/// dumps of the cases, the corpus and the fuzzer's inputs. E0092 is the
/// WASM target's. E0106 (6.3) comes from the item passes, a signature's or
/// a bound's use, and from the bodies.
const ITEM_CODES: [&str; 17] = [
    "E0001", "E0010", "E0012", "E0015", "E0070", "E0071", "E0072", "E0073", "E0074", "E0076",
    "E0077", "E0078", "E0092", "E0105", "E0106", "E0403", "E0900",
];

/// The type checker's body codes (spec 5.3 §4.4), beside the item codes
/// ([`ITEM_CODES`]): each of the 39 occurs among the HIR dumps of the
/// cases and the corpus.
const BODY_CODES: [&str; 24] = [
    "E0011", "E0013", "E0014", "E0016", "E0020", "E0021", "E0022", "E0060", "E0080", "E0081",
    "E0086", "E0087", "E0094", "E0095", "E0096", "E0097", "E0098", "E0099", "E0100", "E0101",
    "E0103", "E0104", "E0106", "E0403",
];

/// The type checker's cases under `mode` (5.3a): `cases/check/` under
/// `check`, `cases/check-wasm/` for the WASM target and `cases/check-test/`
/// under test mode, laid out as the resolver's ([`case_roots`]).
fn hir_cases_name(mode: Mode) -> &'static str {
    match mode {
        Mode::Check => "check",
        Mode::Wasm => "check-wasm",
        Mode::Test => "check-test",
    }
}

fn hir_cases_dir(mode: Mode) -> PathBuf {
    cases_dir().join(hir_cases_name(mode))
}

/// The HIR dump through both sides under `mode`: S0's `check --dump-hir`
/// and N's `hir --std DIR`, each with the mode's flags and followed by the
/// roots.
fn hir_in(mode: Mode) -> &'static Dump {
    static DUMPS: [OnceLock<Dump>; 3] = [OnceLock::new(), OnceLock::new(), OnceLock::new()];
    DUMPS[mode as usize].get_or_init(|| hir_dump_with(mode, &[]))
}

/// std's part of the HIR dump under `mode`: S0's `check --dump-hir --std`,
/// N's `hir --std DIR --std-part`.
fn std_hir(mode: Mode) -> &'static Dump {
    static DUMPS: [OnceLock<Dump>; 3] = [OnceLock::new(), OnceLock::new(), OnceLock::new()];
    DUMPS[mode as usize].get_or_init(|| hir_dump_with(mode, &["--std"]))
}

/// [`dump_with`] for the HIR dump: S0's `check --dump-hir` and N's `hir
/// --std DIR`, each with the mode's flags and `extra`, `--std` being N's
/// `--std-part`.
fn hir_dump_with(mode: Mode, extra: &[&str]) -> Dump {
    let s0: Vec<&str> = HIR_S0
        .iter()
        .chain(mode.flags())
        .chain(extra)
        .copied()
        .collect();
    let std_dir = std_dir();
    let mut n = HIR_N.to_vec();
    n.extend(["--std", std_dir.as_str()]);
    n.extend(mode.flags());
    n.extend(
        extra
            .iter()
            .map(|a| if *a == "--std" { "--std-part" } else { a }),
    );
    Dump {
        s0: leak_args(&s0),
        n: leak_args(&n),
    }
}

/// `dump` on `files`, relative to `dir`, in one process a side, each side
/// exiting with `code`, compared through [`compare_batch`]; the roots'
/// names stay under [`HIR_ARGS_LIMIT`], as Windows' command line needs, and
/// the dump is well formed ([`assert_well_formed`]). Returns S0's output.
fn agree_on_hir_dump(dump: &Dump, dir: &Path, files: &[String], code: i32) -> String {
    let bytes: usize = files.iter().map(|f| f.len() + 1).sum();
    assert!(
        bytes <= HIR_ARGS_LIMIT,
        "{bytes} bytes of root names on one command line, past HIR_ARGS_LIMIT"
    );
    let text = compare_batch(dump, dir, files, code, &nova(), selfhost())
        .unwrap_or_else(|report| panic!("{report}"));
    assert_well_formed(&text);
    text
}

/// The most bytes of root names one HIR dump's command line carries.
/// Windows caps a command line at 32,767 characters (`CreateProcessW`,
/// os error 206 past it), and `check`'s 825 cases' names come to about
/// 51,000; this leaves room for the program's path and the flags.
const HIR_ARGS_LIMIT: usize = 16_000;

// Twice the limit still fits under Windows' 32,767 characters.
const _: () = assert!(
    2 * HIR_ARGS_LIMIT <= 32_767,
    "HIR_ARGS_LIMIT past Windows' limit"
);

/// [`agree_on_hir_dump`] the HIR dump under `mode` on `files`, each a
/// program's root: in one process a side, or, when their names would pass
/// [`HIR_ARGS_LIMIT`], in [`agree_in_parts`] side by side, each part under
/// it.
fn agree_on_hir_in(mode: Mode, dir: &Path, files: &[String], code: i32) -> String {
    if files.is_empty() {
        return String::new();
    }
    let bytes: usize = files.iter().map(|f| f.len() + 1).sum();
    let parts = bytes.div_ceil(HIR_ARGS_LIMIT);
    if parts <= 1 {
        return agree_on_hir_dump(hir_in(mode), dir, files, code);
    }
    agree_in_parts(files, parts, |part| {
        agree_on_hir_dump(hir_in(mode), dir, part, code)
    })
}

/// [`agree_on_resolve_cases`] for the HIR dump: the loose programs and
/// the packages' roots of `cases` in one process a side, then each program
/// apart from its own directory. Returns S0's output and how many programs
/// it holds.
fn agree_on_hir_cases(mode: Mode, cases: &Path) -> (String, usize) {
    let roots = case_roots(cases);
    let count = roots.loose.len() + roots.apart.len() + roots.packages.len();
    let from_cases: Vec<String> = roots.loose.into_iter().chain(roots.packages).collect();
    let mut all = agree_on_hir_in(mode, cases, &from_cases, 0);
    for dir in &roots.apart {
        all.push_str(&agree_on_hir_in(mode, dir, &["main.nova".to_string()], 0));
    }
    (all, count)
}

/// [`agree_on_hir_cases`] on the cases of `mode` as they are, once a run,
/// for the tests that read them.
fn hir_cases(mode: Mode) -> &'static (String, usize) {
    static CASES: [OnceLock<(String, usize)>; 3] =
        [OnceLock::new(), OnceLock::new(), OnceLock::new()];
    CASES[mode as usize].get_or_init(|| agree_on_hir_cases(mode, &hir_cases_dir(mode)))
}

/// The forms `dump` prints, as the resolution dump's [`forms_on`] reads
/// them ([`nova_driver::resolution_dump::forms_on`]), each distinct line
/// read once.
fn hir_forms(dump: &str) -> std::collections::HashSet<String> {
    let mut lines = std::collections::HashSet::new();
    let mut found = std::collections::HashSet::new();
    for line in dump.lines() {
        if lines.insert(line) {
            found.extend(nova_driver::resolution_dump::forms_on(line));
        }
    }
    found
}

/// `dump` is well formed, as the grammar's nesting has it (ADR 0055 §2,
/// ADR 0056): after each `== ` header, an `IOERR` line or a part whose
/// every line starts two spaces deeper for each node still open and with
/// `(`, whose parentheses outside the quotes never close more than is open
/// and balance by the part's end, and whose quotes close on their line.
fn assert_well_formed(dump: &str) {
    let mut depth = 0usize;
    let mut part = "";
    for (n, line) in dump.lines().enumerate() {
        if line.starts_with("== ") || line.starts_with("IOERR ") {
            assert_eq!(depth, 0, "{part}: a node open before line {n}");
            part = line;
            continue;
        }
        let indent = line.len() - line.trim_start_matches(' ').len();
        assert!(
            indent == 2 * depth && line[indent..].starts_with('('),
            "{part}: line {n} at depth {depth}: {line}"
        );
        // By bytes: no byte of a character past ASCII is one of these.
        let mut quoted = false;
        for c in line[indent..].bytes() {
            match c {
                b'"' => quoted = !quoted,
                b'(' if !quoted => depth += 1,
                b')' if !quoted => {
                    assert!(depth > 0, "{part}: line {n} closes too much: {line}");
                    depth -= 1;
                }
                _ => {}
            }
        }
        assert!(!quoted, "{part}: line {n} leaves a quote open: {line}");
    }
    assert_eq!(depth, 0, "{part}: a node open at the end");
}

/// The well-formedness check refuses a line at the wrong depth, a closing
/// parenthesis too many, a node left open and a quote left open, and
/// takes parentheses inside quotes as text.
#[test]
fn the_well_formedness_check_refuses_what_it_should() {
    let good = "== a.nova\n(Hir target=native checked=true\n  (Function u0 \"(\" a=1\n    (Ret ())))\n(Diagnostics)\n== b.nova\nIOERR NotFound\n";
    assert_well_formed(good);
    for bad in [
        "(Hir\n(Ret ()))\n",
        "(Hir\n  (Ret ())))\n",
        "(Hir\n  (Ret ())\n",
        "(Hir \"open)\n",
        "== a.nova\n(Hir\n  (Ret ())\n== b.nova\n",
    ] {
        let caught = std::panic::catch_unwind(|| assert_well_formed(bad));
        assert!(caught.is_err(), "{bad:?} passed");
    }
}

/// `nova check`'s help names no `--dump-hir`, every `nova check` command
/// line whose first argument after `check` is not the hidden flag is
/// parsed as the base parses it (the resolution dump's test holds the
/// rest), and the HIR dump's own parser refuses what the resolution dump's
/// refuses, under its own usage line (5.3a, ADR 0055). 5.3b's scaffolding,
/// the item part alone as `--dump-hir-items`, is gone: refused as any
/// unknown argument is (ADR 0056).
#[test]
fn the_hir_dump_flag_is_hidden_and_refused_as_the_resolution_dumps() {
    let help = Command::new(nova())
        .args(["check", "--help"])
        .output()
        .expect("run nova check --help");
    let help = String::from_utf8_lossy(&help.stdout).into_owned();
    assert!(help.contains("--target"), "{help}");
    assert!(!help.contains("dump-hir"), "{help}");
    let out = Command::new(nova())
        .args(["check", "--help", "--dump-hir"])
        .output()
        .expect("run nova check --help --dump-hir");
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(String::from_utf8_lossy(&out.stdout), help);
    let (opts, file, target) = ("[OPTIONS] [FILE]", "<FILE>", "--target <TARGET> [FILE]");
    for (args, named, usage) in [
        (&["check", "--dump-hi", "a.nova"][..], "--dump-hi", opts),
        (&["check", "--dump-hirr", "a.nova"], "--dump-hirr", opts),
        (
            &["check", "--dump-hir-items", "a.nova"],
            "--dump-hir-items",
            opts,
        ),
        (&["check", "--dump-hir=1", "a.nova"], "--dump-hir", opts),
        (&["check", "--dump-hir=", "a.nova"], "--dump-hir", opts),
        (&["check", "a.nova", "--dump-hir"], "--dump-hir", file),
        (
            &["check", "--target", "native", "--dump-hir", "a.nova"],
            "--dump-hir",
            target,
        ),
        (&["check", "--test", "--dump-hir", "a.nova"], "--test", opts),
    ] {
        let out = Command::new(nova())
            .args(args)
            .output()
            .expect("run nova check");
        let stderr = String::from_utf8_lossy(&out.stderr);
        let tip = format!("  tip: to pass '{named}' as a value, use '-- {named}'\n\n");
        assert_eq!(out.status.code(), Some(2), "{args:?}: {stderr}");
        assert_eq!(
            stderr,
            format!(
                "error: unexpected argument '{named}' found\n\n{tip}\
                 Usage: nova{EXE_SUFFIX} check {usage}\n\n\
                 For more information, try '--help'.\n"
            ),
            "{args:?}"
        );
        assert!(out.stdout.is_empty(), "{args:?}");
    }
    for args in [
        &["--stdd"][..],
        &["--std", "--std"],
        &["--target", "bogus", "a.nova"],
        &["--target=", "a.nova"],
        &["--help"],
        &["-h"],
        &["--dump-hir", "a.nova"],
        &["--dump-resolution", "a.nova"],
        &["--test", "--test", "a.nova"],
        &["--test=1", "a.nova"],
        &["--tests", "a.nova"],
        &["--test", "--target", "wasm", "a.nova"],
        &["--target=wasm", "--test", "--std"],
        &["--std", "a.nova"],
        &["--test", "--std", "a.nova"],
        &["--test"],
        &[],
    ] {
        let out = Command::new(nova())
            .args(HIR_S0)
            .args(args)
            .output()
            .expect("run nova check --dump-hir");
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert_eq!(out.status.code(), Some(2), "{args:?}: {stderr}");
        assert!(stderr.starts_with("error: "), "{args:?}: {stderr}");
        assert_eq!(stderr.matches("error:").count(), 1, "{args:?}: {stderr}");
        assert_eq!(
            stderr.matches("Usage: ").count(),
            stderr.matches("Usage: nova check --dump-hir ").count(),
            "{args:?}: {stderr}"
        );
        // The form's own refusals, which are not clap's, name its flag.
        if !stderr.contains("Usage: ") && !stderr.contains("[possible values: ") {
            assert!(
                stderr.starts_with("error: --dump-hir "),
                "{args:?}: {stderr}"
            );
        }
        assert!(out.stdout.is_empty(), "{args:?}");
    }
}

/// Each root's part follows a header with its path as given; a root that
/// cannot be read is `IOERR` and its kind, the rest are dumped, and the
/// exit code is 2; a program that stops before the type checker prints
/// `checked=false` and the diagnostics so far; a package's root is a module
/// of its package; and a program's part holds only its own entries, its
/// functions after its items (5.3a, 5.3b). std's part, `--std`, is
/// [`the_hir_dumps_agree_on_std_the_corpus_and_the_cases`]'s.
#[test]
fn the_hir_dump_has_a_header_per_root_and_std_its_own_part() {
    let dir = fresh_dir("hir-headers");
    std::fs::write(dir.join("a.nova"), "record P { x: Int }\nfn main() {}\n")
        .expect("write a.nova");
    std::fs::write(dir.join("b.nova"), "fn g( {").expect("write b.nova");
    std::fs::write(dir.join("c.nova"), "fn f(x: Nope) {}\nfn f() {}\n").expect("write c.nova");
    std::fs::write(dir.join("latin1.nova"), b"fn \xe9() {}\n").expect("write latin1.nova");
    std::fs::create_dir_all(dir.join("pkg").join("src")).expect("create pkg/src");
    std::fs::write(dir.join("pkg").join("nova.toml"), MANIFEST).expect("write nova.toml");
    std::fs::write(
        dir.join("pkg").join("src").join("main.nova"),
        "import shapes\nfn main() {}\n",
    )
    .expect("write main.nova");
    std::fs::write(
        dir.join("pkg").join("src").join("shapes.nova"),
        "pub type Shape =\n  | Dot\n",
    )
    .expect("write shapes.nova");
    let files: Vec<String> = [
        "a.nova",
        "missing.nova",
        "b.nova",
        "c.nova",
        "latin1.nova",
        "pkg/src/main.nova",
    ]
    .iter()
    .map(|f| f.to_string())
    .collect();
    let out = agree_on_hir_in(Mode::Check, &dir, &files, 2);
    assert!(
        out.contains("== latin1.nova\nIOERR InvalidData\n== pkg/src/main.nova\n"),
        "{out}"
    );
    let headers: Vec<&str> = out.lines().filter(|l| l.starts_with("== ")).collect();
    assert_eq!(
        headers,
        files.iter().map(|f| format!("== {f}")).collect::<Vec<_>>()
    );
    assert!(
        out.contains("== missing.nova\nIOERR NotFound\n== b.nova\n"),
        "{out}"
    );
    assert!(
        out.contains("== a.nova\n(Hir target=native checked=true\n  (StdStart module=1 def=2 item=2)\n  (Record u0 \"P\" generics=0\n    (Field \"x\" Int))\n  (Sig u1 generics=0\n    (Ret ()))\n  (Function u1 \"main\" generics=0 takes_env=false captures=0 params=0 async=false \"a\":23..27\n    (Ret ())\n    (Block tail=false 30..32 ())))\n(Diagnostics)\n"),
        "{out}"
    );
    assert!(
        out.contains("== b.nova\n(Hir target=native checked=false)\n(Diagnostics\n  (Error \"P"),
        "{out}"
    );
    // E0002 is the resolver's: the type checker is not reached.
    assert!(
        out.contains(
            "== c.nova\n(Hir target=native checked=false)\n(Diagnostics\n  (Error \"E0002\""
        ),
        "{out}"
    );
    assert!(
        out.contains(
            "== pkg/src/main.nova\n(Hir target=native checked=true\n  (StdStart module=2 "
        ),
        "{out}"
    );
    assert!(
        out.contains("  (Sum u1 \"Shape\" generics=0\n    (Variant \"Dot\"))"),
        "{out}"
    );
}

/// The HIR dump's settling: S0's `check --dump-hir` and N's `hir` read `\`
/// as `/` in E0004's and E0093's paths on Windows, as the resolution
/// dump's are (5.3a, spec 5.3 §3.6).
#[test]
fn every_run_of_a_hir_dump_settles_e0004s_paths_on_windows() {
    let windows = b"(Diagnostics\n  (Error \"E0004\" \"`a` is both: app\\x5csrc\\x5ca.nova, and the entry at app\\x5cnova.toml:6\"\n".to_vec();
    let settled = settled_stdout(RESOLUTION_S0, windows.clone(), true);
    assert_ne!(settled, windows);
    let hir_args: Vec<&str> = HIR_S0.iter().chain(["a.nova"].iter()).copied().collect();
    assert_eq!(settled_stdout(&hir_args, windows.clone(), true), settled);
    assert_eq!(
        settled_stdout(&["hir", "--std", "std"], windows.clone(), true),
        settled
    );
    assert_eq!(settled_stdout(&hir_args, windows.clone(), false), windows);
}

/// std's three parts, every corpus root (natively, for the WASM target
/// and under test mode) and the cases of each mode, through the HIR dump
/// (5.3a, 5.3b, spec 5.3 §3.6 and §4.6): each root's part is there and
/// most reach the type checker; every form the dump prints is listed,
/// every listed form of the item part and of the functions occurs, and
/// none of [`nova_driver::hir_dump::LATER_KINDS`]; std's parts each hold
/// their functions and name no program's id; and each of the 39 codes
/// occurs, the item passes' E0092 only for the WASM target.
#[test]
fn the_hir_dumps_agree_on_std_the_corpus_and_the_cases() {
    let root = root();
    // The forms every dump prints, each read on the thread that made it.
    let found = std::sync::Mutex::new(std::collections::HashSet::new());
    let formed = |dump: String| {
        let forms = hir_forms(&dump);
        found.lock().expect("the forms").extend(forms);
        dump
    };
    let std_parts: Vec<String> = std::thread::scope(|scope| {
        let parts: Vec<_> = [Mode::Check, Mode::Wasm, Mode::Test]
            .into_iter()
            .map(|mode| {
                let (root, formed) = (&root, &formed);
                scope.spawn(move || formed(agree_on_hir_dump(std_hir(mode), root, &[], 0)))
            })
            .collect();
        joined(parts)
    });
    for (part, head) in std_parts.iter().zip([
        "(HirStd target=native records=",
        "(HirStd target=wasm records=",
        "(HirStd target=native mode=test records=",
    ]) {
        assert!(part.starts_with(head), "{}", &part[..80]);
        assert!(part
            .lines()
            .next()
            .is_some_and(|l| l.contains(" functions=")));
        assert!(part.contains("\n  (Function s"), "{head}");
        assert!(part.ends_with(")\n(Diagnostics)\n"), "{head}");
        let program_id = |w: &str| {
            w.len() > 1 && w.starts_with('u') && w[1..].bytes().all(|b| b.is_ascii_digit())
        };
        assert!(
            !part.split([' ', '(', ')', '\n']).any(program_id),
            "{head}: a program's id in std's part"
        );
    }
    let loose = loose_corpus();
    let packages = package_corpus();
    let wasm = wasm_corpus();
    let tests = test_corpus();
    // The resolution dump's floors (5.2b): 251 loose programs, 74 package
    // files, 39 WASM programs and 10 files with tests at 5.3a.
    assert!(loose.len() >= 240, "only {} loose programs", loose.len());
    assert!(
        packages.len() >= 60,
        "only {} package files",
        packages.len()
    );
    assert!(wasm.len() >= 35, "only {} WASM programs", wasm.len());
    assert!(tests.len() >= 8, "only {} files with tests", tests.len());
    let (check, wasm_dumps, test_dumps, counts) = std::thread::scope(|scope| {
        let cases: Vec<_> = [Mode::Check, Mode::Wasm, Mode::Test]
            .into_iter()
            .map(|mode| {
                let formed = &formed;
                scope.spawn(move || {
                    let (dumps, count) = hir_cases(mode).clone();
                    (formed(dumps), count)
                })
            })
            .collect();
        let package_dumps = scope.spawn(|| {
            agree_in_parts(&packages, HIR_PACKAGE_PARTS, |part| {
                formed(agree_on_hir_in(Mode::Check, &root, part, 0))
            })
        });
        let wasm_dumps = scope.spawn(|| formed(agree_on_hir_in(Mode::Wasm, &root, &wasm, 0)));
        let test_dumps = scope.spawn(|| {
            agree_in_parts(&tests, HIR_TEST_PARTS, |part| {
                formed(agree_on_hir_in(Mode::Test, &root, part, 0))
            })
        });
        let mut check = formed(loose_hir().clone());
        check.push_str(&package_dumps.join().expect("the packages' thread"));
        let mut wasm_dumps = wasm_dumps.join().expect("the WASM programs' thread");
        let mut test_dumps = test_dumps.join().expect("the tests' thread");
        let mut counts = Vec::new();
        for (mode, case) in [Mode::Check, Mode::Wasm, Mode::Test].into_iter().zip(cases) {
            let (dumps, count) = case.join().expect("a mode's cases' thread");
            counts.push(count);
            match mode {
                Mode::Check => check.push_str(&dumps),
                Mode::Wasm => wasm_dumps.push_str(&dumps),
                Mode::Test => test_dumps.push_str(&dumps),
            }
        }
        (check, wasm_dumps, test_dumps, counts)
    });
    // 5.3b's cases: 5.3a's 164, 642 of the body-level tests' sources and
    // 19 by hand under `check`; 2 for the WASM target; 5 under test mode,
    // 4 of them the body-level tests'.
    assert!(counts[0] >= 800, "only {} type-checker cases", counts[0]);
    assert!(counts[1] >= 2, "only {} WASM cases", counts[1]);
    assert!(counts[2] >= 5, "only {} test-mode cases", counts[2]);
    let parts = |dumps: &str, head: &str| dumps.lines().filter(|l| l.starts_with(head)).count();
    assert_eq!(
        parts(&check, "(Hir target=native checked="),
        loose.len() + packages.len() + counts[0]
    );
    assert_eq!(
        parts(&wasm_dumps, "(Hir target=wasm checked="),
        wasm.len() + counts[1]
    );
    assert_eq!(
        parts(&test_dumps, "(Hir target=native mode=test checked="),
        tests.len() + counts[2]
    );
    // Most programs reach the type checker.
    let checked = parts(&check, "(Hir target=native checked=true");
    assert!(
        checked * 10 > parts(&check, "(Hir ") * 8,
        "{checked} checked"
    );
    let found = found.into_inner().expect("the forms");
    let kinds = || {
        nova_driver::hir_dump::KINDS
            .iter()
            .chain(nova_driver::hir_dump::BODY_KINDS)
    };
    let listed = |f: &String| {
        f.ends_with("=<n>")
            || f.ends_with("=<id>")
            || kinds().any(|k| k == f)
            || nova_driver::hir_dump::LATER_KINDS.contains(&f.as_str())
    };
    let unlisted: Vec<&String> = found.iter().filter(|f| !listed(f)).collect();
    assert!(unlisted.is_empty(), "{unlisted:?} are in no list");
    let missing: Vec<&str> = kinds().copied().filter(|k| !found.contains(*k)).collect();
    assert!(missing.is_empty(), "no HIR dump holds {missing:?}");
    let later: Vec<&str> = nova_driver::hir_dump::LATER_KINDS
        .iter()
        .copied()
        .filter(|k| found.contains(*k))
        .collect();
    assert!(later.is_empty(), "{later:?} appear");
    // The resolver's E0092 (a std module the target lacks, imported)
    // occurs natively too; the item passes' only for the WASM target.
    assert!(
        wasm_dumps
            .contains("which target wasm does not have\"\n    (Primary \"every_item_e0092_site\""),
        "no item E0092"
    );
    let mut all = codes_in(&check);
    for dumps in [&test_dumps, &wasm_dumps] {
        for (code, n) in codes_in(dumps) {
            *all.entry(code).or_insert(0) += n;
        }
    }
    let absent: Vec<&str> = ITEM_CODES
        .iter()
        .chain(&BODY_CODES)
        .copied()
        .filter(|c| !all.contains_key(*c))
        .collect();
    assert!(absent.is_empty(), "{absent:?} occur nowhere: {all:?}");
    eprintln!(
        "the HIR dumps of {} loose programs, {} package files, {} WASM programs, {} files \
         with tests and {:?} cases: {} lines natively; codes {all:?}",
        loose.len(),
        packages.len(),
        wasm.len(),
        tests.len(),
        counts,
        check.lines().count(),
    );
}

/// The loose corpus's HIR dump under `check`, compared, once a run: the
/// corpus test's, and the type and body fuzzers' bases are read from it.
fn loose_hir() -> &'static String {
    static DUMP: OnceLock<String> = OnceLock::new();
    DUMP.get_or_init(|| agree_on_hir_in(Mode::Check, &root(), &loose_corpus(), 0))
}

/// How many parts the package corpus is dealt into, each a process a side
/// on a thread of its own ([`agree_in_parts`]): N's own 44 package roots,
/// each a dump of all of N, are most of the corpus's dump. Six since 5.4,
/// where three gave a process about 40 s alone on N's debug runtime and
/// 103 to 111 s in a full local run, near [`CHILD_LIMIT`], 120 s then,
/// before the MIR dump's N side ran beside it; eight once N's MIR dump
/// compared both forms, when six gave 103 to 105 s.
const HIR_PACKAGE_PARTS: usize = 8;

/// How many parts the files with tests are dealt into under test mode, as
/// [`HIR_PACKAGE_PARTS`] (5.4): in one process they took 88 to 96 s in a
/// full local run.
const HIR_TEST_PARTS: usize = 2;

/// The type checker's cases of every mode as a Windows checkout has them
/// ([`crlf`]), as the resolver's are compared
/// (`the_resolution_dumps_agree_on_the_cases_with_windows_line_endings`):
/// each part is there, and the codes are those of the cases as they are,
/// which a `\r\n` moves no diagnostic from or to; a mode whose copy
/// changes no file is not run again.
#[test]
fn the_hir_dumps_agree_on_the_cases_with_windows_line_endings() {
    let dir = fresh_dir("crlf-hir");
    let mut crlf_files = 0;
    let mut changed_modes = Vec::new();
    for mode in [Mode::Check, Mode::Wasm, Mode::Test] {
        let (held, changed) = copy_crlf(&hir_cases_dir(mode), &dir.join(hir_cases_name(mode)));
        crlf_files += held;
        if changed > 0 {
            changed_modes.push(mode);
        }
    }
    assert!(
        crlf_files > 700,
        "only {crlf_files} cases have CRLF line endings"
    );
    std::thread::scope(|scope| {
        let modes: Vec<_> = changed_modes
            .into_iter()
            .map(|mode| {
                let cases = dir.join(hir_cases_name(mode));
                scope.spawn(move || {
                    let crlf = agree_on_hir_cases(mode, &cases);
                    (mode, crlf, hir_cases(mode))
                })
            })
            .collect();
        for handle in modes {
            let (mode, (dumps, count), (lf, _)) = handle.join().expect("a mode's thread");
            let parts = dumps.lines().filter(|l| l.starts_with("(Hir ")).count();
            assert_eq!(parts, count, "{mode:?}");
            assert_eq!(codes_in(&dumps), codes_in(lf), "{mode:?}");
        }
    });
}

/// N shares std's item tables only when std alone gives no diagnostic, as
/// S0 does (5.3a, spec 5.3 §3.4): with a std whose `core` names a type it
/// lacks, an item E0001 and no resolver diagnostic, N checks std again
/// for each program, so each program that reaches the type checker keeps
/// std's E0001 among its diagnostics, and its dump is otherwise S0's,
/// whose std is built in; std's part holds it too. S0's own fallback is
/// unreachable today: its built-in std gives no item diagnostic, so no
/// input reaches it (the 5.3a plan's mutant 50, which passes by design).
/// The roots are the first eight loose cases of `cases/check/`.
#[test]
fn n_checks_std_for_each_program_when_std_gives_an_item_diagnostic() {
    let std = std_copy("item-error-std");
    let file = "core/lib.nova";
    let (old, new) = ("fn mix64(x: Int) -> Int {", "fn mix64(x: Intt) -> Int {");
    let text = std::fs::read_to_string(std.join(file))
        .expect("read the std file")
        .replace("\r\n", "\n");
    assert_eq!(text.matches(old).count(), 1, "{file}: {old}");
    std::fs::write(std.join(file), text.replacen(old, new, 1)).expect("alter the std file");
    let mark = "(Error \"E0001\" \"cannot find type `Intt`\"";
    let std = std.display().to_string();
    let cases = hir_cases_dir(Mode::Check);
    let roots: Vec<String> = case_roots(&cases).loose[..8].to_vec();
    let s0 = run(&nova(), HIR_S0, &cases, &roots).expect("run S0");
    let n_args = [HIR_N, &["--std", &std]].concat();
    let n = run(selfhost(), &n_args, &cases, &roots).expect("run N");
    assert_eq!((s0.code, n.code), (Some(0), Some(0)), "{}", n.stderr);
    let (s0, n) = (
        String::from_utf8_lossy(&s0.stdout).into_owned(),
        String::from_utf8_lossy(&n.stdout).into_owned(),
    );
    let (s0_parts, n_parts) = (parts_of(&s0), parts_of(&n));
    assert_eq!(n_parts.len(), roots.len(), "{n}");
    let mut checked = 0;
    for (s0_part, n_part) in s0_parts.iter().zip(&n_parts) {
        if !s0_part.contains(" checked=true\n") {
            assert_eq!(n_part, s0_part);
            continue;
        }
        checked += 1;
        assert_eq!(n_part.matches(mark).count(), 1, "{n_part}");
        assert_eq!(
            without_parens(&without_block(n_part, mark)),
            without_parens(s0_part),
            "{n_part}"
        );
    }
    assert!(checked >= 6, "{checked} of {} checked", roots.len());
    let part = run(
        selfhost(),
        &[HIR_N, &["--std", &std, "--std-part"]].concat(),
        &cases,
        &[],
    )
    .expect("run N's std part");
    assert_eq!(part.code, Some(0));
    assert_eq!(
        String::from_utf8_lossy(&part.stdout).matches(mark).count(),
        1
    );
}

/// N, given a std whose bodies give a diagnostic (a copy whose `core` ends
/// with a function whose body is a `Bool` where it returns an `Int`),
/// checks std for each program, as for an item diagnostic: std's items and
/// bodies alike decide whether std is shared (5.3b, ADR 0056 §4). Each
/// checked program's dump keeps std's E0010 and is otherwise S0's; std's
/// part holds it once. S0's std is built in, so it cannot be given one.
/// N's MIR dump (5.4, spec §6.3) splices std's functions only where std is
/// shared, so with such a std every program's check holds the E0010 and
/// none lowers: each of MIR's first eight cases, which S0 lowers on std as
/// it is, is `checked=false`.
#[test]
fn n_checks_std_for_each_program_when_std_gives_a_body_diagnostic() {
    let std = std_copy("body-error-std");
    let file = "core/lib.nova";
    let text = std::fs::read_to_string(std.join(file))
        .expect("read the std file")
        .replace("\r\n", "\n");
    let body = "fn nova_selfhost_body_error() -> Int { true }\n";
    std::fs::write(std.join(file), format!("{text}\n{body}")).expect("alter the std file");
    let mark = "(Error \"E0010\" \"`nova_selfhost_body_error` should return `Int` but its body has type `Bool`\"";
    let std = std.display().to_string();
    let cases = hir_cases_dir(Mode::Check);
    let roots: Vec<String> = case_roots(&cases).loose[..8].to_vec();
    let s0 = run(&nova(), HIR_S0, &cases, &roots).expect("run S0");
    let n_args = [HIR_N, &["--std", &std]].concat();
    let n = run(selfhost(), &n_args, &cases, &roots).expect("run N");
    assert_eq!((s0.code, n.code), (Some(0), Some(0)), "{}", n.stderr);
    let (s0, n) = (
        String::from_utf8_lossy(&s0.stdout).into_owned(),
        String::from_utf8_lossy(&n.stdout).into_owned(),
    );
    let (s0_parts, n_parts) = (parts_of(&s0), parts_of(&n));
    assert_eq!(n_parts.len(), roots.len(), "{n}");
    let mut checked = 0;
    for (s0_part, n_part) in s0_parts.iter().zip(&n_parts) {
        if !s0_part.contains(" checked=true\n") {
            assert_eq!(n_part, s0_part);
            continue;
        }
        checked += 1;
        assert_eq!(n_part.matches(mark).count(), 1, "{n_part}");
        assert_eq!(
            without_parens(&without_block(n_part, mark)),
            without_parens(s0_part),
            "{n_part}"
        );
    }
    assert!(checked >= 6, "{checked} of {} checked", roots.len());
    let part = run(
        selfhost(),
        &[HIR_N, &["--std", &std, "--std-part"]].concat(),
        &cases,
        &[],
    )
    .expect("run N's std part");
    assert_eq!(part.code, Some(0));
    assert_eq!(
        String::from_utf8_lossy(&part.stdout).matches(mark).count(),
        1
    );
    let mir_cases = mir_cases_dir();
    let mir_roots: Vec<String> = case_roots(&mir_cases).loose[..8].to_vec();
    let s0 = run(&nova(), MIR_S0, &mir_cases, &mir_roots).expect("run S0's MIR dump");
    let n_args = [MIR_N, &["--std", &std]].concat();
    let n = run(selfhost(), &n_args, &mir_cases, &mir_roots).expect("run N's MIR dump");
    assert_eq!((s0.code, n.code), (Some(0), Some(0)), "{}", n.stderr);
    let lowered = parts_by_root(&String::from_utf8_lossy(&s0.stdout))
        .iter()
        .filter(|(_, part)| part.contains(" lowered=true "))
        .count();
    assert!(lowered >= 4, "{lowered} of S0's eight lower");
    let n = String::from_utf8_lossy(&n.stdout).into_owned();
    let n_parts = parts_by_root(&n);
    assert_eq!(n_parts.len(), mir_roots.len(), "{n}");
    for (root, part) in &n_parts {
        assert_eq!(
            part, "(Mir runs=true checked=false)\n(Diagnostics)\n",
            "{root}"
        );
    }
}

/// N with `args` in `dir`, on a main thread of `stack` KB where `ulimit -s`
/// can set it (Unix), or of the platform's size (Windows: 1 MB): its exit
/// code and stdout, settled as [`run`] settles it ([`settled_stdout`]).
fn n_args_on_stack(dir: &Path, stack: Option<u32>, args: &[&str]) -> (Option<i32>, Vec<u8>) {
    let mut cmd = match stack {
        Some(kb) => {
            // `$0` is N and `$@` its arguments, so that no path is quoted.
            let mut sh = Command::new("sh");
            sh.arg("-c")
                .arg(format!("ulimit -s {kb} && exec \"$0\" \"$@\""))
                .arg(selfhost())
                .args(args);
            sh
        }
        None => {
            let mut n = Command::new(selfhost());
            n.args(args);
            n
        }
    };
    let out = output_within(
        cmd.current_dir(dir).stdin(Stdio::null()),
        CHILD_LIMIT,
        &format!("selfhost {} on a {stack:?} KB stack", args.join(" ")),
    )
    .unwrap_or_else(|e| panic!("{e}"));
    (
        out.status.code(),
        settled_stdout(args, out.stdout, cfg!(windows)),
    )
}

/// N's type checker on its own stack (spec 5.3 §3.7 and §4.6, ADR 0055
/// §12, ADR 0056 §12): N's `selfhost hir` on a main thread of 1 MB, as
/// [`n_parses_128_levels_of_every_kind_on_a_1_mb_main_thread`] runs N's
/// parser, on every written nesting at its deepest, its dump S0's, which
/// S0 checks on its 64 MB thread. The bodies: every kind the deep
/// generator writes ([`fuzz::DEEP_KINDS`]) at 128 levels, the parser's
/// limit, and every kind of [`fuzz::BODY_DEEP_KINDS`] at the deepest level
/// the parser takes, each well typed but `items` and `optionals`, whose
/// nested functions and `T?` are E0900. The items: every written nesting
/// of a type, 128 levels deep, in each item position (a parameter's and a
/// return's type, a field, a variant's payload, a constant, a trait's
/// method, an impl's self type, an impl's method alike and unlike its
/// trait's, an associated type's binding, a `where` bound and an
/// extern's signature). The item passes walk arrays, a generic record's
/// arguments, tuples and `fn` types' parameters and returns all 128 levels
/// deep. The other five kinds' depth is the parser's alone, which the
/// parser's test covers: parentheses are gone once parsed (`(T)` is `T`,
/// so the item passes see `Int`), and for optionals, references, mutable
/// references and pointers both sides stop at the outermost level with
/// one E0900 and walk no further inside. They stay here to pin that on
/// both sides.
#[test]
fn n_checks_128_levels_of_every_kind_on_a_1_mb_main_thread() {
    // Each kind's level, written around `Int`: an optional's first `?` is
    // not a level, each after it one more.
    const KINDS: [(&str, &str, &str); 10] = [
        ("arrays", "[", "]"),
        ("generics", "W<", ">"),
        ("tuples", "(", ", Int)"),
        ("fn-parameters", "fn(", ") -> Int"),
        ("fn-returns", "fn() -> ", ""),
        ("parentheses", "(", ")"),
        ("optionals", "", "?"),
        ("references", "& ", ""),
        ("mutable-references", "&mut ", ""),
        ("pointers", "*", ""),
    ];
    // Every item position of a type, `{T}` the deep type.
    const ITEMS: [&str; 12] = [
        "fn f(x: {T}) {}\n",
        "fn g() -> {T} {}\n",
        "record R { x: {T} }\n",
        "type S = | A({T}) | B\n",
        "const C: {T} = 1\n",
        "trait Tr { fn m(self, x: {T}) -> {T} }\n",
        "trait Tr2 {}\nimpl Tr2 for {T} {}\n",
        "trait Tr3 { fn m(self, x: {T}) -> {T} }\nrecord Q {}\nimpl Tr3 for Q { fn m(self, x: {T}) -> {T} {} }\n",
        "trait Tr4 { fn m(self, x: Int) -> Int }\nrecord M {}\nimpl Tr4 for M { fn m(self, x: {T}) -> {T} {} }\n",
        "trait It {\n    type Item\n    fn get(self) -> Self::Item\n}\nrecord P {}\nimpl It for P {\n    type Item = {T}\n    fn get(self) -> {T} {}\n}\n",
        "fn h<U>(x: U) where {T}: Eq {}\n",
        "extern \"C\" {\n    fn e(x: {T}) -> {T}\n}\n",
    ];
    let dir = fresh_dir("deep-n-hir");
    let mut files = Vec::new();
    for (kind, open, close) in KINDS {
        let extra = if kind == "optionals" { "?" } else { "" };
        let ty = format!("{}Int{}{extra}", open.repeat(128), close.repeat(128));
        let items: Vec<String> = ITEMS.iter().map(|item| item.replace("{T}", &ty)).collect();
        let file = format!("items-{kind}-128.nova");
        std::fs::write(
            dir.join(&file),
            format!("record W<T> {{ x: T }}\n\n{}", items.join("\n")),
        )
        .expect("write a deep input");
        files.push(file);
    }
    // Spec 5.3 §4.6's 128 levels, but where the parser stops sooner (ADR
    // 0056 §12): the closures at 64, a closure called at once being two of
    // the parser's levels; tuple and variant patterns in a `match` arm and
    // the `for` loops at 127, the arm and the innermost statement each a
    // level of their own; every other kind at 128.
    for (kind, depth) in fuzz::BODY_DEEP_KINDS {
        let level = match kind {
            "closures" | "closure-captures" | "closure-params" => 64,
            "tuple-patterns" | "variant-patterns" | "for-ranges" | "for-arrays"
            | "for-patterns" => 127,
            _ => 128,
        };
        assert_eq!(depth, level, "{kind}'s level");
    }
    let mut rng = SplitMix64::new(DEEP_SEEDS[0]);
    let bodies = fuzz::DEEP_KINDS
        .iter()
        .map(|kind| (*kind, 128, fuzz::deep(&mut rng, kind, 128)))
        .chain(
            fuzz::BODY_DEEP_KINDS
                .iter()
                .map(|&(kind, depth)| (kind, depth, fuzz::body_deep(kind, depth))),
        );
    for (kind, depth, text) in bodies {
        let file = format!("bodies-{kind}-{depth}.nova");
        std::fs::write(dir.join(&file), text).expect("write a deep input");
        files.push(file);
    }
    let s0 = run(&nova(), HIR_S0, &dir, &files).expect("run S0");
    assert_eq!(s0.code, Some(0), "{}", s0.stderr);
    // At the parser's limit, not past it: every program reaches the type
    // checker, and only `items` and `optionals` give a diagnostic.
    let text = String::from_utf8_lossy(&s0.stdout);
    assert_eq!(
        text.matches(" checked=true\n").count(),
        files.len(),
        "{text}"
    );
    assert!(!text.contains("\"P0002\""), "{text}");
    for (root, part) in parts_by_root(&text) {
        let e0900 = root.starts_with("items-")
            || root.starts_with("bodies-items-")
            || root.starts_with("bodies-optionals-");
        assert!(
            part.ends_with("\n(Diagnostics)\n") || e0900,
            "{root}: {part}"
        );
    }
    let std_dir = std_dir();
    let mut args = HIR_N.to_vec();
    args.extend(["--std", std_dir.as_str()]);
    args.extend(files.iter().map(String::as_str));
    let stack = if cfg!(unix) { Some(1024) } else { None };
    let (code, n) = n_args_on_stack(&dir, stack, &args);
    assert_eq!(code, Some(0), "N's `selfhost hir` on a {stack:?} KB stack");
    if let Some(m) = first_difference(&s0.stdout, &n) {
        panic!(
            "{}",
            report(&m, hir_in(Mode::Check), &dir, &nova(), selfhost())
        );
    }
    // The stack is the one set: `bodies-ifs-128.nova`, whose least stack is
    // about 224 KB (ADR 0056 §12), fails on 96 KB.
    if cfg!(unix) {
        let mut args = HIR_N.to_vec();
        args.extend(["--std", std_dir.as_str(), "bodies-ifs-128.nova"]);
        let (code, _) = n_args_on_stack(&dir, Some(96), &args);
        assert_ne!(code, Some(0), "N's `selfhost hir` passed on a 96 KB stack");
    }
}

/// Each root's part of `dump`, by the header line that starts it.
fn parts_by_root(dump: &str) -> Vec<(String, String)> {
    let mut parts: Vec<(String, String)> = Vec::new();
    for line in dump.split_inclusive('\n') {
        if let Some(root) = line.strip_prefix("== ") {
            parts.push((
                root.trim_end_matches(['\n', '\r']).to_string(),
                String::new(),
            ));
        } else if let Some((_, part)) = parts.last_mut() {
            part.push_str(line);
        }
    }
    parts
}

/// The type fuzzer's seeds (5.3a): its own, past the name fuzzer's.
const TYPE_SEEDS: [u64; 3] = [401, 402, 403];
const TYPE_COUNT: usize = 40;

/// The loose corpus programs the type fuzzer starts from: those that
/// import no module, whose HIR dump under `check` reaches the type checker
/// with no diagnostic, so that every diagnostic of an input is its
/// mutations'. Read from the loose corpus's dump ([`loose_hir`]), which is
/// the same on every system.
fn type_bases() -> Vec<String> {
    static BASES: OnceLock<Vec<String>> = OnceLock::new();
    BASES.get_or_init(clean_bases).clone()
}

/// [`type_bases`], read once a run.
fn clean_bases() -> Vec<String> {
    let root = root();
    let candidates: Vec<String> = loose_corpus()
        .into_iter()
        .filter(|f| {
            let text = std::fs::read_to_string(root.join(f)).expect("read a corpus file");
            !text.lines().any(|l| l.starts_with("import "))
                && fuzz::parses(&text.replace("\r\n", "\n"))
        })
        .collect();
    parts_by_root(loose_hir())
        .into_iter()
        .filter(|(root, part)| {
            candidates.contains(root)
                && part.starts_with("(Hir target=native checked=true")
                && part.ends_with("\n(Diagnostics)\n")
        })
        .map(|(root, _)| root)
        .collect()
}

/// `count` type-mutated programs from `seed` ([`fuzz::type_mutate`]), each
/// one of `bases` that the seed picks, read with each `\r\n` as `\n`, so a
/// seed gives the same inputs on every system.
fn type_inputs(bases: &[String], seed: u64, count: usize) -> Vec<String> {
    let root = root();
    let mut bases = bases.to_vec();
    bases.sort();
    let mut rng = SplitMix64::new(seed);
    (0..count)
        .map(|i| {
            let file = rng.pick(&bases);
            let source = std::fs::read_to_string(root.join(file))
                .expect("read a corpus file")
                .replace("\r\n", "\n");
            fuzz::type_mutate(&mut rng, &source, i)
        })
        .collect()
}

/// The type fuzzer's item mutations (5.3a, spec 5.3 §3.6): each seed's
/// inputs reach the type checker, and each code the mutations aim at
/// occurs at least twice over the fixed seeds.
#[test]
fn the_type_fuzzers_item_inputs_agree_and_hold_each_aimed_code() {
    let bases = type_bases();
    // 160 of the loose corpus at 5.3a.
    assert!(bases.len() >= 100, "only {} bases", bases.len());
    let seeded: Vec<(u64, Vec<String>)> = TYPE_SEEDS
        .iter()
        .map(|&seed| (seed, type_inputs(&bases, seed, TYPE_COUNT)))
        .collect();
    let dir = fresh_dir("types");
    let mut roots = Vec::new();
    for (seed, inputs) in &seeded {
        let sub = dir.join(seed.to_string());
        std::fs::create_dir_all(&sub).expect("create a seed's directory");
        for (i, input) in inputs.iter().enumerate() {
            let file = format!("f{i:05}.nova");
            std::fs::write(sub.join(&file), input).expect("write a type-fuzz input");
            roots.push(format!("{seed}/{file}"));
        }
    }
    let dump = agree_on_hir_in(Mode::Check, &dir, &roots, 0);
    let unchecked: Vec<&str> = dump
        .split("== ")
        .filter(|p| p.contains("(Hir target=native checked=false"))
        .map(|p| p.lines().next().unwrap_or(""))
        .collect();
    assert!(
        unchecked.is_empty(),
        "inputs that stop before the type checker: {unchecked:?}"
    );
    let codes = codes_in(&dump);
    let mut aimed: Vec<&str> = fuzz::TYPE_ITEMS.iter().map(|(c, _)| *c).collect();
    aimed.sort();
    aimed.dedup();
    let short: Vec<(&str, usize)> = aimed
        .iter()
        .map(|c| (*c, codes.get(*c).copied().unwrap_or(0)))
        .filter(|(_, n)| *n < 2)
        .collect();
    assert!(
        short.is_empty(),
        "aimed codes under two: {short:?}; all: {codes:?}"
    );
    for seed in TYPE_SEEDS {
        let part = seed_parts(&dump, seed);
        assert_eq!(part.matches("(Hir ").count(), TYPE_COUNT, "seed {seed}");
    }
    eprintln!("the type fuzzer's codes over seeds {TYPE_SEEDS:?}: {codes:?}");
}

/// The body fuzzer's seeds (5.3b, spec 5.3 §4.6): its own, past the type
/// fuzzer's. A seed picks from the sorted bases by index, so a corpus file
/// added reshuffles every pick: 503 became 539 in 6.3, when `extern_libm`
/// left E0015 once over 501, 502 and 503 (539 gives it five times, with
/// `float_remainder` too).
const BODY_SEEDS: [u64; 3] = [501, 502, 539];
const BODY_COUNT: usize = 40;

/// The codes the body fuzzer must give at least twice over its fixed
/// seeds (spec 5.3 §4.6): E0001 the type checker's, an unknown value or
/// function in a body.
const BODY_FLOORS: [&str; 13] = [
    "E0001", "E0010", "E0011", "E0013", "E0014", "E0015", "E0016", "E0020", "E0021", "E0060",
    "E0080", "E0098", "E0099",
];

/// The body fuzzer's inputs (5.3b, spec 5.3 §4.6, ADR 0056): the type
/// fuzzer's bases ([`type_bases`]), each mutated inside its bodies
/// ([`fuzz::body_mutate`]), `count` from `seed`, read with each `\r\n` as
/// `\n`, so a seed gives the same inputs on every system.
fn body_inputs(bases: &[String], seed: u64, count: usize) -> Vec<String> {
    let root = root();
    let mut bases = bases.to_vec();
    bases.sort();
    let mut rng = SplitMix64::new(seed);
    (0..count)
        .map(|i| {
            let file = rng.pick(&bases);
            let source = std::fs::read_to_string(root.join(file))
                .expect("read a corpus file")
                .replace("\r\n", "\n");
            fuzz::body_mutate(&mut rng, &source, i)
        })
        .collect()
}

/// The body fuzzer (5.3b, spec 5.3 §4.6): each seed's inputs, written to
/// `bodies/<seed>/` and checked in one process a side, reach the type
/// checker, and their full dumps agree; the body E0001s and each code of
/// [`BODY_FLOORS`] occur at least twice over the fixed seeds.
#[test]
fn the_body_fuzzers_inputs_agree_and_hold_each_aimed_code() {
    let bases = type_bases();
    assert!(bases.len() >= 100, "only {} bases", bases.len());
    let dir = fresh_dir("bodies");
    let mut roots = Vec::new();
    for seed in BODY_SEEDS {
        let sub = dir.join(seed.to_string());
        std::fs::create_dir_all(&sub).expect("create a seed's directory");
        for (i, input) in body_inputs(&bases, seed, BODY_COUNT).iter().enumerate() {
            let file = format!("f{i:05}.nova");
            std::fs::write(sub.join(&file), input).expect("write a body-fuzz input");
            roots.push(format!("{seed}/{file}"));
        }
    }
    let dump = agree_on_hir_in(Mode::Check, &dir, &roots, 0);
    let unchecked: Vec<&str> = dump
        .split("== ")
        .filter(|p| p.contains("(Hir target=native checked=false"))
        .map(|p| p.lines().next().unwrap_or(""))
        .collect();
    assert!(
        unchecked.is_empty(),
        "inputs that stop before the type checker: {unchecked:?}"
    );
    for seed in BODY_SEEDS {
        let part = seed_parts(&dump, seed);
        assert_eq!(part.matches("(Hir ").count(), BODY_COUNT, "seed {seed}");
    }
    let codes = codes_in(&dump);
    // Every E0001 here is the type checker's, in a body: the mutations
    // and the appended functions touch no item's names.
    let body_e0001 = dump
        .lines()
        .filter(|l| {
            l.starts_with("  (Error \"E0001\" \"cannot find `")
                || l.starts_with("  (Error \"E0001\" \"cannot find function `")
        })
        .count();
    assert_eq!(body_e0001, codes.get("E0001").copied().unwrap_or(0));
    let short: Vec<(&str, usize)> = BODY_FLOORS
        .iter()
        .map(|c| (*c, codes.get(*c).copied().unwrap_or(0)))
        .filter(|(_, n)| *n < 2)
        .collect();
    assert!(
        short.is_empty(),
        "aimed codes under two: {short:?}; all: {codes:?}"
    );
    eprintln!("the body fuzzer's codes over seeds {BODY_SEEDS:?}: {codes:?}");
}

// 5.4 (spec
// `docs/superpowers/specs/2026-11-14-phase-5-4-mir-design.md` §3, §7; ADR
// 0057): S0's hidden `nova check --dump-mir FILE…`, natively, and its
// before form, `--dump-mir --before-async`, which N's `selfhost mir
// [--before-async]` prints too: the after form compared on every input,
// the before form where the transform made a poll function
// ([`agree_on_mir_forms`]).

/// S0's MIR dump (5.4, ADR 0057): the hidden `check --dump-mir`, before
/// the roots; after the async transform.
const MIR_S0: &[&str] = &["check", "--dump-mir"];

/// S0's MIR dump after the async transform with each lowered root's `.ll`
/// after its part (5.5a, spec §3.1, §6.1): `check --dump-mir --ll`, the
/// after form wherever the harness runs it.
const MIR_LL_S0: &[&str] = &["check", "--dump-mir", "--ll"];

/// The float `%` case, which the emitters refused until 6.3 made it `frem`
/// (5.5a, spec §2 item 5).
const FLOAT_REMAINDER_CASE: &str = "ll_a_float_remainder.nova";

/// S0's MIR dump before the async transform: `check --dump-mir
/// --before-async`.
const MIR_BEFORE_S0: &[&str] = &["check", "--dump-mir", "--before-async"];

/// N's MIR dump, `selfhost mir --std DIR [--before-async | --ll]` (spec
/// 5.4 §6.3, 5.5a §5.1).
const MIR_N: &[&str] = &["mir"];

/// The MIR dump's two forms (spec 5.4 §3.1, §7.2): after the async
/// transform, what the emitter reads, S0's with each lowered root's `.ll`
/// (5.5a), and before it, as lowering left it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MirForm {
    After,
    Before,
}

impl MirForm {
    /// S0's arguments for the form.
    fn s0(self) -> &'static [&'static str] {
        match self {
            MirForm::After => MIR_LL_S0,
            MirForm::Before => MIR_BEFORE_S0,
        }
    }
}

/// The MIR dump through both sides in `form`: S0's `check --dump-mir`,
/// and N's `mir --std DIR`, each with `--before-async` for the before form
/// and with `--ll` for the after form, followed by the roots.
fn mir_in(form: MirForm) -> &'static Dump {
    static DUMPS: [OnceLock<Dump>; 2] = [OnceLock::new(), OnceLock::new()];
    DUMPS[form as usize].get_or_init(|| {
        let std_dir = std_dir();
        let mut n = [MIR_N, &["--std", std_dir.as_str()][..]].concat();
        if form == MirForm::Before {
            n.push("--before-async");
        }
        if form == MirForm::After {
            n.push("--ll");
        }
        Dump {
            s0: form.s0(),
            n: leak_args(&n),
        }
    })
}

/// `form` on `files`, relative to `dir`, each a program's root, in one
/// process a side, each side exiting with `code`: compared with N's
/// through [`compare_batch`] when `with_n`, S0's alone through [`run`]
/// otherwise; the roots' names under [`HIR_ARGS_LIMIT`], and the dump well
/// formed ([`assert_well_formed`]) with a header and a `(Mir` line per
/// root; in the after form, each root's `.ll` as [`check_ll`] says, cut
/// off first ([`split_ll`]). Returns S0's output, the `.ll` included.
fn mir_dump_of(form: MirForm, with_n: bool, dir: &Path, files: &[String], code: i32) -> String {
    let bytes: usize = files.iter().map(|f| f.len() + 1).sum();
    assert!(
        bytes <= HIR_ARGS_LIMIT,
        "{bytes} bytes of root names on one command line, past HIR_ARGS_LIMIT"
    );
    let text = if with_n {
        compare_batch(mir_in(form), dir, files, code, &nova(), selfhost())
            .unwrap_or_else(|report| panic!("{report}"))
    } else {
        let s0 = run(&nova(), form.s0(), dir, files).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(
            s0.code,
            Some(code),
            "{}: {}",
            batch_name(&nova(), form.s0(), files),
            s0.stderr
        );
        String::from_utf8(s0.stdout).expect("the MIR dump is UTF-8")
    };
    let (mir, ll) = split_ll(&text);
    if form == MirForm::After {
        check_ll(&mir, &ll);
    } else {
        assert!(ll.lines().all(|l| l.starts_with("== ")), "{form:?}: {ll}");
    }
    assert_well_formed(&mir);
    let parts = parts_by_root(&mir);
    assert_eq!(
        parts.iter().map(|(r, _)| r.as_str()).collect::<Vec<_>>(),
        files.iter().map(String::as_str).collect::<Vec<_>>(),
        "{form:?}: a header per root"
    );
    for (root, part) in &parts {
        assert!(
            part.starts_with("(Mir ") || part.starts_with("IOERR "),
            "{form:?} {root}: {part}"
        );
    }
    text
}

/// [`mir_dump_of`] on `files`: in one process a side, or, when their names
/// would pass [`HIR_ARGS_LIMIT`], in [`agree_in_parts`] side by side, each
/// part under it.
fn mir_dump_in(form: MirForm, with_n: bool, dir: &Path, files: &[String], code: i32) -> String {
    if files.is_empty() {
        return String::new();
    }
    let bytes: usize = files.iter().map(|f| f.len() + 1).sum();
    let parts = bytes.div_ceil(HIR_ARGS_LIMIT);
    if parts <= 1 {
        return mir_dump_of(form, with_n, dir, files, code);
    }
    agree_in_parts(files, parts, |part| {
        mir_dump_of(form, with_n, dir, part, code)
    })
}

/// S0's MIR dump split (5.5a, spec §6.2): 5.4's text, each root's part
/// without its `(Ll` part, and the `.ll` parts, each root's header then its
/// `(Ll` part, nothing for a root that printed none. A `(Ll` part runs from
/// its `(Ll` line, which follows a root's `(Diagnostics`, to the next
/// header or the end: no line of 5.4's grammar starts `(Ll`, and no `.ll`
/// line starts `(` or `== ` (spec §4).
fn split_ll(dump: &str) -> (String, String) {
    let (mut mir, mut ll) = (String::with_capacity(dump.len()), String::new());
    let mut in_ll = false;
    for line in dump.split_inclusive('\n') {
        if line.starts_with("== ") {
            in_ll = false;
            mir.push_str(line);
            ll.push_str(line);
            continue;
        }
        in_ll |= line.starts_with("(Ll ");
        if in_ll {
            ll.push_str(line);
        } else {
            mir.push_str(line);
        }
    }
    (mir, ll)
}

/// The `.ll` parts of S0's after form (5.5a, spec §4, §6.2), which N's
/// equal: `mir` and `ll` as [`split_ll`] gives them, the same roots in the
/// same order. A root's `(Ll` part is there exactly when its `(Mir` line says
/// `lowered=true`; it is `(Ll ok)` and the `.ll`, ending in a line break: no
/// program reaches an emitter error since 6.3 made a float `%` `frem`, the
/// last one a program reached.
fn check_ll(mir: &str, ll: &str) {
    let (mir, ll) = (parts_by_root(mir), parts_by_root(ll));
    assert_eq!(mir.len(), ll.len(), "a .ll part with no root");
    for ((root, part), (ll_root, ll)) in mir.iter().zip(&ll) {
        assert_eq!(root, ll_root);
        let lowered = part.starts_with("(Mir runs=true checked=true lowered=true ");
        if !lowered {
            assert_eq!(ll, "", "{root}: a .ll for a root that did not lower");
        } else {
            let text = ll
                .strip_prefix("(Ll ok)\n")
                .unwrap_or_else(|| panic!("{root}: {}", ll.lines().next().unwrap_or("")));
            assert!(
                text.starts_with("; LLVM IR emitted by the Nova compiler") && text.ends_with('\n'),
                "{root}: a .ll that does not end in a line break"
            );
        }
    }
}

/// Whether a root's part of the MIR dump holds a poll function, which the
/// async transform made of an async function (spec 5.4 §2 item 9).
fn holds_a_poll_function(part: &str) -> bool {
    part.contains("$poll\" ")
}

/// The MIR dump in both forms on `files`, relative to `dir`, each a
/// program's root, each side exiting with `code` (spec 5.4 §7.2): the
/// after form compared with N's on every root; the before form compared
/// on the roots whose part in S0's after form holds a poll function, so
/// that a difference the transform makes is placed, and S0's alone on the
/// rest, where the transform changed nothing and the forms are equal,
/// which [`the_mir_dumps_agree_on_the_corpus_and_the_cases`] checks. A root
/// that cannot be read holds no poll function, so the roots compared in
/// the before form exit 0. Returns S0's two outputs, after then before,
/// each with every root's part in the roots' order, the after form without
/// its `.ll` (5.5a), then the `.ll` parts ([`split_ll`]).
fn agree_on_mir_forms(dir: &Path, files: &[String], code: i32) -> (String, String, String) {
    let (after, ll) = split_ll(&mir_dump_in(MirForm::After, true, dir, files, code));
    let polls: Vec<bool> = parts_by_root(&after)
        .iter()
        .map(|(_, part)| holds_a_poll_function(part))
        .collect();
    let pick = |poll: bool| -> Vec<String> {
        files
            .iter()
            .zip(&polls)
            .filter(|(_, p)| **p == poll)
            .map(|(f, _)| f.clone())
            .collect()
    };
    let (with, without) = (pick(true), pick(false));
    let (compared, alone) = std::thread::scope(|scope| {
        let alone = scope.spawn(|| mir_dump_in(MirForm::Before, false, dir, &without, code));
        let compared = mir_dump_in(MirForm::Before, true, dir, &with, 0);
        (compared, joined(vec![alone]).remove(0))
    });
    let (mut compared, mut alone) = (headed_parts(&compared), headed_parts(&alone));
    let mut before = String::new();
    for (root, poll) in files.iter().zip(&polls) {
        let part = if *poll {
            compared.pop_front()
        } else {
            alone.pop_front()
        };
        let part = part.expect("each root's part");
        assert!(part.starts_with(&format!("== {root}\n")), "{root}: {part}");
        before.push_str(&part);
    }
    assert!(
        compared.is_empty() && alone.is_empty(),
        "a part no root was dealt"
    );
    (after, before, ll)
}

/// `nova check`'s help names no `--dump-mir`, every `nova check` command
/// line whose first argument after `check` is not the hidden flag is parsed
/// as the base parses it, `--dump-mir=…` included, and the MIR dump's own
/// parser takes `--before-async` and files and refuses everything else
/// with one error under its own usage line, `--std`, `--target`, `--test`,
/// `--help`, `-h` and the flag again among them; with no file, one line on
/// stderr; each exiting 2 with nothing on stdout (5.4, spec §3.1). Since
/// 5.5a it takes `--ll` once, anywhere after the flag, which no help names
/// and the base's parser refuses as before, `nova check --ll` and
/// `--dump-ll` among them; `--ll` twice or with a value is one clap error,
/// and with `--before-async`, in either order, one line of its own (spec
/// 5.5a §3.1).
#[test]
fn the_mir_dump_flag_is_hidden_and_refused_as_the_spec_says() {
    let help = Command::new(nova())
        .args(["check", "--help"])
        .output()
        .expect("run nova check --help");
    let help = String::from_utf8_lossy(&help.stdout).into_owned();
    assert!(help.contains("--target"), "{help}");
    assert!(!help.contains("dump-mir"), "{help}");
    assert!(!help.contains("before-async"), "{help}");
    assert!(!help.contains("--ll"), "{help}");
    let out = Command::new(nova())
        .args(["check", "--help", "--dump-mir"])
        .output()
        .expect("run nova check --help --dump-mir");
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(String::from_utf8_lossy(&out.stdout), help);
    let (opts, file, target) = ("[OPTIONS] [FILE]", "<FILE>", "--target <TARGET> [FILE]");
    for (args, named, usage) in [
        (&["check", "--dump-mi", "a.nova"][..], "--dump-mi", opts),
        (&["check", "--dump-mirr", "a.nova"], "--dump-mirr", opts),
        (&["check", "--dump-mir=1", "a.nova"], "--dump-mir", opts),
        (
            &["check", "--dump-mir=before-async", "a.nova"],
            "--dump-mir",
            opts,
        ),
        (&["check", "--dump-mir=", "a.nova"], "--dump-mir", opts),
        (
            &["check", "--before-async", "a.nova"],
            "--before-async",
            opts,
        ),
        (&["check", "a.nova", "--dump-mir"], "--dump-mir", file),
        (
            &["check", "--target", "native", "--dump-mir", "a.nova"],
            "--dump-mir",
            target,
        ),
        (&["check", "--test", "--dump-mir", "a.nova"], "--test", opts),
        (&["check", "--ll", "a.nova"], "--ll", opts),
        (&["check", "--dump-ll", "a.nova"], "--dump-ll", opts),
        (&["check", "--ll", "--dump-mir", "a.nova"], "--ll", opts),
        (&["check", "a.nova", "--ll"], "--ll", file),
        (&["check", "--dump-mir=--ll", "a.nova"], "--dump-mir", opts),
    ] {
        let out = Command::new(nova())
            .args(args)
            .output()
            .expect("run nova check");
        let stderr = String::from_utf8_lossy(&out.stderr);
        let tip = format!("  tip: to pass '{named}' as a value, use '-- {named}'\n\n");
        assert_eq!(out.status.code(), Some(2), "{args:?}: {stderr}");
        assert_eq!(
            stderr,
            format!(
                "error: unexpected argument '{named}' found\n\n{tip}\
                 Usage: nova{EXE_SUFFIX} check {usage}\n\n\
                 For more information, try '--help'.\n"
            ),
            "{args:?}"
        );
        assert!(out.stdout.is_empty(), "{args:?}");
    }
    for args in [
        &["--std"][..],
        &["--std", "a.nova"],
        &["--target", "native", "a.nova"],
        &["--target=wasm", "a.nova"],
        &["--test", "a.nova"],
        &["--help"],
        &["-h"],
        &["--dump-mir", "a.nova"],
        &["--dump-hir", "a.nova"],
        &["--before-async", "--before-async", "a.nova"],
        &["--before-async=1", "a.nova"],
        &["--before-asyn", "a.nova"],
        &["--before-async"],
        &[],
        &["--ll", "--ll", "a.nova"],
        &["--ll", "a.nova", "--ll"],
        &["--ll=x", "a.nova"],
        &["--ll=", "a.nova"],
        &["--ll", "--std", "a.nova"],
        &["--ll", "--help"],
        &["--ll", "--before-async", "a.nova"],
        &["--before-async", "--ll", "a.nova"],
        &["--ll", "a.nova", "--before-async"],
        &["--ll", "--before-async"],
        &["--ll"],
    ] {
        let out = Command::new(nova())
            .args(MIR_S0)
            .args(args)
            .output()
            .expect("run nova check --dump-mir");
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert_eq!(out.status.code(), Some(2), "{args:?}: {stderr}");
        assert!(stderr.starts_with("error: "), "{args:?}: {stderr}");
        assert_eq!(stderr.matches("error:").count(), 1, "{args:?}: {stderr}");
        assert_eq!(
            stderr.matches("Usage: ").count(),
            stderr.matches("Usage: nova check --dump-mir ").count(),
            "{args:?}: {stderr}"
        );
        // The form's own refusals, which are not clap's, name its flag:
        // `--ll` with `--before-async` before a missing file.
        if !stderr.contains("Usage: ") {
            let refusal = if args.contains(&"--ll") && args.contains(&"--before-async") {
                "error: --dump-mir --ll takes no --before-async\n"
            } else {
                "error: --dump-mir needs a FILE\n"
            };
            assert_eq!(stderr, refusal, "{args:?}");
        }
        assert!(out.stdout.is_empty(), "{args:?}");
    }
    // `--` before a root that starts with `-`.
    let dir = fresh_dir("mir-flag");
    std::fs::write(dir.join("-a.nova"), "fn main() {}\n").expect("write -a.nova");
    let out = Command::new(nova())
        .current_dir(&dir)
        .args(MIR_BEFORE_S0)
        .args(["--", "-a.nova"])
        .output()
        .expect("run nova check --dump-mir --before-async -- -a.nova");
    assert_eq!(out.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&out.stdout).starts_with(
        "== -a.nova\n(Mir runs=true checked=true lowered=true async_lowered=false functions=1 "
    ));
    // `--ll` anywhere after the flag, and before `--`.
    for args in [&["--ll", "--", "-a.nova"][..], &["--", "-a.nova"]] {
        let out = Command::new(nova())
            .current_dir(&dir)
            .args(MIR_S0)
            .args(args)
            .output()
            .expect("run nova check --dump-mir -- -a.nova");
        assert_eq!(out.status.code(), Some(0), "{args:?}");
        let text = String::from_utf8_lossy(&out.stdout);
        assert_eq!(
            text.contains("\n(Diagnostics)\n(Ll ok)\n; LLVM IR"),
            args[0] == "--ll"
        );
    }
    let out = Command::new(nova())
        .current_dir(&dir)
        .args(MIR_S0)
        .args(["--", "--ll"])
        .output()
        .expect("run nova check --dump-mir -- --ll");
    assert_eq!(out.status.code(), Some(2));
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        "== --ll\nIOERR NotFound\n"
    );
}

/// Each root's part follows a header with its path as given, in both
/// forms: a root that cannot be read is `IOERR` and its kind, the rest are
/// dumped, and the exit code is 2; a package's module that does not run is
/// `runs=false`, before the loader, whether it can be read or not; a
/// program that stops before MIR, in the parser, the resolver or the type
/// checker, `checked=false` with no diagnostic; E0601 `lowered=false` with
/// MIR's diagnostics, the first with no place; a clean program its
/// functions, whose async ones the before form shows with their awaits
/// (5.4, spec §4.1). The after form's roots that lowered, and they alone,
/// are followed by their `.ll`, without which the after form is `--dump-mir`'s
/// with no `--ll` (5.5a, spec §3.3, §4).
#[test]
fn the_mir_dump_has_a_header_per_root_and_says_how_far_each_got() {
    let dir = fresh_dir("mir-headers");
    let write = |name: &str, text: &[u8]| {
        std::fs::write(dir.join(name), text).unwrap_or_else(|e| panic!("write {name}: {e}"))
    };
    write("a.nova", b"fn main() {}\n");
    write("b.nova", b"fn g( {");
    write("c.nova", b"fn f(x: Nope) {}\nfn f() {}\n");
    write("d.nova", b"fn main() { let x: Int = \"s\" }\n");
    write("e.nova", b"fn helper() {}\n");
    write("f.nova", b"fn main(x: Int) {}\n");
    write(
        "g.nova",
        b"async fn h() -> Int { 1 }\nasync fn k() -> Int { h().await + 1 }\n\
          fn main() { println(\"${block_on(k())}\") }\n",
    );
    write("latin1.nova", b"fn \xe9() {}\n");
    std::fs::create_dir_all(dir.join("pkg").join("src")).expect("create pkg/src");
    write("pkg/nova.toml", MANIFEST.as_bytes());
    write("pkg/src/main.nova", b"import shapes\nfn main() {}\n");
    write("pkg/src/shapes.nova", b"pub type Shape =\n  | Dot\n");
    let files: Vec<String> = [
        "a.nova",
        "missing.nova",
        "b.nova",
        "c.nova",
        "d.nova",
        "e.nova",
        "f.nova",
        "g.nova",
        "latin1.nova",
        "pkg/src/main.nova",
        "pkg/src/shapes.nova",
        "pkg/src/missing.nova",
    ]
    .iter()
    .map(|f| f.to_string())
    .collect();
    let (after, before, ll) = agree_on_mir_forms(&dir, &files, 2);
    let plain = run(&nova(), MIR_S0, &dir, &files).expect("run S0's MIR dump");
    assert_eq!(plain.code, Some(2), "{}", plain.stderr);
    assert_eq!(String::from_utf8_lossy(&plain.stdout), after);
    let with_ll: Vec<String> = parts_by_root(&ll)
        .into_iter()
        .filter(|(_, part)| !part.is_empty())
        .map(|(root, part)| {
            assert!(part.starts_with("(Ll ok)\n"), "{root}: {part}");
            root
        })
        .collect();
    assert_eq!(with_ll, ["a.nova", "g.nova", "pkg/src/main.nova"]);
    for (form, out) in [(MirForm::After, &after), (MirForm::Before, &before)] {
        let parts: std::collections::BTreeMap<String, String> =
            parts_by_root(out).into_iter().collect();
        let first = |root: &str| parts[root].lines().next().unwrap_or("").to_string();
        assert_eq!(parts["missing.nova"], "IOERR NotFound\n", "{form:?}");
        assert_eq!(parts["latin1.nova"], "IOERR InvalidData\n", "{form:?}");
        for root in ["pkg/src/shapes.nova", "pkg/src/missing.nova"] {
            assert_eq!(parts[root], "(Mir runs=false)\n(Diagnostics)\n", "{form:?}");
        }
        for root in ["b.nova", "c.nova", "d.nova"] {
            assert_eq!(
                parts[root], "(Mir runs=true checked=false)\n(Diagnostics)\n",
                "{form:?} {root}"
            );
        }
        assert_eq!(
            parts["e.nova"],
            "(Mir runs=true checked=true lowered=false)\n(Diagnostics\n  \
             (Error \"E0601\" \"no `main` function found; `nova run` needs a `fn main()` \
             entry point\"))\n",
            "{form:?}"
        );
        assert_eq!(
            parts["f.nova"],
            "(Mir runs=true checked=true lowered=false)\n(Diagnostics\n  \
             (Error \"E0601\" \"`main` cannot be generic or take parameters\"\n    \
             (Primary \"f\":3..7 \"invalid `main` signature\")))\n",
            "{form:?}"
        );
        let lowered = |n: usize| {
            let flag = form == MirForm::After;
            format!(
                "(Mir runs=true checked=true lowered=true async_lowered={flag} functions={n} \
                 externs=0"
            )
        };
        assert_eq!(first("a.nova"), lowered(1), "{form:?}");
        assert_eq!(first("pkg/src/main.nova"), lowered(1), "{form:?}");
        assert!(
            parts["a.nova"].ends_with(
                "\n  (Function \"main\" params=0 takes_env=false captures=0 \
                 ret=Unit async=false\n    (Temp t0 Unit)\n    (Block bb0\n      \
                 (ConstUnit t0)\n      (Return _))))\n(Diagnostics)\n"
            ),
            "{form:?}: {}",
            parts["a.nova"]
        );
        // `main`, `block_on`'s instance, `k` and `h`; after the transform
        // each async function's poll function and wrapper.
        let g = &parts["g.nova"];
        let n = if form == MirForm::After { 6 } else { 4 };
        assert_eq!(first("g.nova"), lowered(n), "{form:?}");
        let awaits = g.matches("\n      (Await ").count();
        let flagged = g.matches(" async=true\n").count();
        match form {
            MirForm::After => assert_eq!((awaits, flagged), (0, 0), "{g}"),
            MirForm::Before => assert_eq!((awaits, flagged), (1, 2), "{g}"),
        }
    }
}

/// The MIR dump's runs are settled as the HIR dump's, in both forms, on
/// both sides (5.4, spec §7.2): no MIR message names a path, but the dump
/// runs the loader, whose E0004 does.
#[test]
fn every_run_of_a_mir_dump_settles_e0004s_paths_on_windows() {
    let windows = b"(Diagnostics\n  (Error \"E0004\" \"`a` is both: app\\x5csrc\\x5ca.nova, and the entry at app\\x5cnova.toml:6\"\n".to_vec();
    let settled = settled_stdout(RESOLUTION_S0, windows.clone(), true);
    assert_ne!(settled, windows);
    for form in [MirForm::After, MirForm::Before] {
        let args: Vec<&str> = form.s0().iter().chain(["a.nova"].iter()).copied().collect();
        assert_eq!(settled_stdout(&args, windows.clone(), true), settled);
        assert_eq!(settled_stdout(&args, windows.clone(), false), windows);
        assert_eq!(
            settled_stdout(mir_in(form).n, windows.clone(), true),
            settled
        );
    }
}

/// Both sides refuse the MIR dump's shapes alike, in both forms (5.4,
/// spec §3.1, §6.3): no root, `--target` either way, `--test`,
/// `--before-async` twice and std's part (S0's `--std`, N's `--std-part`)
/// exit 2 with nothing on stdout; since 5.5a, `--ll` twice, with a value,
/// and with `--before-async` in either order too (spec 5.5a §6.2), N
/// printing its usage line for each.
#[test]
fn both_sides_refuse_the_mir_dumps_shapes_alike() {
    let file = "tests/runtime/array_helpers.nova";
    assert!(root().join(file).is_file());
    let n = mir_in(MirForm::Before).n;
    let n = &n[..n.len() - 1];
    for extra in [
        &["--ll", "--ll", file][..],
        &["--ll=x", file],
        &["--ll", "--before-async", file],
        &["--before-async", "--ll", file],
    ] {
        let dump = Dump {
            s0: leak_args(&[MIR_S0, extra].concat()),
            n: leak_args(&[n, extra].concat()),
        };
        let out = compare_batch(&dump, &root(), &[], 2, &nova(), selfhost());
        assert_eq!(out, Ok(String::new()), "{extra:?}");
        let refused = run(selfhost(), dump.n, &root(), &[]).expect("run N");
        assert_eq!(
            refused.stderr.replace("\r\n", "\n"),
            "usage: selfhost mir --std DIR [--before-async | --ll] FILE...\n",
            "{extra:?}"
        );
    }
    for form in [MirForm::After, MirForm::Before] {
        let n = mir_in(form).n;
        let n = n.strip_suffix(&["--ll"]).unwrap_or(n);
        let s0 = if form == MirForm::After {
            MIR_S0
        } else {
            form.s0()
        };
        // The before form's flag, a second time.
        let twice: &[&str] = match form {
            MirForm::After => &["--before-async", "--before-async", file],
            MirForm::Before => &["--before-async", file],
        };
        for (s0_extra, n_extra) in [
            (&[][..], &[][..]),
            (&["--target", "native", file], &["--target", "native", file]),
            (&["--target=native", file], &["--target=native", file]),
            (&["--test", file], &["--test", file]),
            (twice, twice),
            (&["--std"], &["--std-part"]),
            (&["--std", file], &["--std", "std", file]),
        ] {
            let dump = Dump {
                s0: leak_args(&[s0, s0_extra].concat()),
                n: leak_args(&[n, n_extra].concat()),
            };
            let out = compare_batch(&dump, &root(), &[], 2, &nova(), selfhost());
            assert_eq!(out, Ok(String::new()), "{form:?} {n_extra:?}");
        }
    }
}

/// The codes MIR gives natively from source (5.4, spec §7.3), each with
/// its site's words, which the cases print: E0601 with no `main`, with one
/// that is generic or takes parameters and with one that returns a value
/// (`mono.rs`'s three), E0013 at the
/// bound check of monomorphization, E0075, E0078 at both of its limits and
/// E0079. E0013's other site, an unresolvable trait call in lowering
/// (`lower.rs`), is unreachable from source, as monomorphization's E0011
/// is, and E0091 is the WASM target's (ADR 0057).
const MIR_CODES: [(&str, &str); 8] = [
    ("E0601", "no `main` function found"),
    ("E0601", "`main` cannot be generic or take parameters"),
    ("E0601", "`main` cannot return a value"),
    ("E0013", "is not satisfied when instantiating"),
    ("E0075", "is declared with conflicting signatures"),
    ("E0078", "the chain of bindings is more than"),
    ("E0078", "it resolves to more than"),
    ("E0079", "is still an unresolved associated type"),
];

/// MIR's cases (5.4, spec §7.1): `cases/mir/`, the sources the native tests
/// of `nova-mir` lower, extracted, and by hand a case for each of MIR's
/// codes reachable from source, one holding every statement a native build
/// prints, and a package whose module that does not run is `runs=false`;
/// laid out as the resolver's ([`case_roots`]).
fn mir_cases_dir() -> PathBuf {
    cases_dir().join("mir")
}

/// The native corpus's roots that run (spec 5.4 §7.1): every loose program
/// and each package's `src/main.nova`, as `check` lowers them.
fn mir_corpus() -> (Vec<String>, Vec<String>) {
    let packages = package_corpus()
        .into_iter()
        .filter(|f| f.ends_with("/src/main.nova"))
        .collect();
    (loose_corpus(), packages)
}

/// The HIR cases that reach MIR (spec 5.4 §7.1): the roots of
/// `cases/check/` whose part in the HIR test's run ([`hir_cases`]) holds no
/// error, the loose programs' and the packages' names, and the directories
/// of those run apart; each part is read in the order the run dumped them.
fn mir_hir_cases() -> &'static (Vec<String>, Vec<PathBuf>) {
    static CASES: OnceLock<(Vec<String>, Vec<PathBuf>)> = OnceLock::new();
    CASES.get_or_init(|| {
        let roots = case_roots(&hir_cases_dir(Mode::Check));
        let from_cases: Vec<String> = roots.loose.into_iter().chain(roots.packages).collect();
        let (dump, _) = hir_cases(Mode::Check);
        let parts = parts_by_root(dump);
        assert_eq!(parts.len(), from_cases.len() + roots.apart.len());
        let clean: Vec<bool> = parts
            .iter()
            .map(|(_, part)| !part.contains("\n  (Error \""))
            .collect();
        let loose = from_cases
            .iter()
            .zip(&clean)
            .filter(|(_, c)| **c)
            .map(|(r, _)| r.clone())
            .collect();
        let apart = roots
            .apart
            .iter()
            .zip(&clean[from_cases.len()..])
            .filter(|(_, c)| **c)
            .map(|(d, _)| d.clone())
            .collect();
        (loose, apart)
    })
}

/// The MIR dump of the cases in both forms ([`agree_on_mir_cases`]).
struct MirCases {
    /// S0's after form, a part per program.
    after: String,
    /// S0's before form.
    before: String,
    /// S0's `.ll` parts, a header per program (5.5a, [`split_ll`]).
    ll: String,
    /// How many of the programs, the first, are HIR cases.
    hir: usize,
    /// How many programs in all.
    count: usize,
}

/// [`agree_on_mir_forms`] on the cases of `check` (in `check`, or a copy
/// of it) that reach MIR ([`mir_hir_cases`]) and on MIR's cases (in `mir`,
/// or a copy): each program apart from its own directory after the rest.
fn agree_on_mir_cases(check: &Path, mir: &Path) -> MirCases {
    let (loose, apart) = mir_hir_cases();
    let roots = case_roots(mir);
    assert!(roots.apart.is_empty());
    let (mut after, mut before, mut ll) = agree_on_mir_forms(check, loose, 0);
    for dir in apart {
        let name = dir.file_name().expect("a case's directory");
        let (a, b, l) = agree_on_mir_forms(&check.join(name), &["main.nova".to_string()], 0);
        after.push_str(&a);
        before.push_str(&b);
        ll.push_str(&l);
    }
    let own: Vec<String> = roots.loose.into_iter().chain(roots.packages).collect();
    let (a, b, l) = agree_on_mir_forms(mir, &own, 0);
    after.push_str(&a);
    before.push_str(&b);
    ll.push_str(&l);
    let hir = loose.len() + apart.len();
    MirCases {
        after,
        before,
        ll,
        hir,
        count: hir + own.len(),
    }
}

/// [`agree_on_mir_cases`] on the cases as they are, once a run.
fn mir_cases() -> &'static MirCases {
    static CASES: OnceLock<MirCases> = OnceLock::new();
    CASES.get_or_init(|| agree_on_mir_cases(&hir_cases_dir(Mode::Check), &mir_cases_dir()))
}

/// The MIR dump, in both forms, of the native corpus's roots that run,
/// the HIR cases that reach MIR and MIR's cases (5.4, spec §7.1 to §7.3):
/// compared with N's in the after form on every root and in the before
/// form on those whose after form holds a poll function
/// ([`agree_on_mir_forms`]); each root's part is there, well formed; every
/// form of `KINDS` occurs but those a native build never prints, and
/// nothing unlisted; `Await` and `async=true` in the before form alone,
/// which equals the after form on every root that holds no poll function;
/// and each of MIR's codes from source at its site occurs among the cases
/// ([`MIR_CODES`]).
#[test]
fn the_mir_dumps_agree_on_the_corpus_and_the_cases() {
    let (loose, packages) = mir_corpus();
    assert!(loose.len() >= 240, "only {} loose programs", loose.len());
    assert!(
        packages.len() >= 8,
        "only {} packages' src/main.nova",
        packages.len()
    );
    // The loose programs, the packages' mains and the cases side by side,
    // each once a run: the MIR fuzzer's bases read the loose programs', and
    // the coverage test of the `.ll` all three (5.5a).
    let (sets, cases) = std::thread::scope(|scope| {
        let cases = scope.spawn(mir_cases);
        let runs = vec![scope.spawn(loose_mir), scope.spawn(package_mir)];
        (joined(runs), joined(vec![cases]).remove(0))
    });
    let corpus = [
        sets[0].0.clone() + &sets[1].0,
        sets[0].1.clone() + &sets[1].1,
    ];
    // Most corpus roots lower; the HIR cases that reach MIR, most of them
    // clean, and MIR's cases.
    let count = cases.count;
    assert!(count >= 400, "only {count} cases");
    let mut forms: [std::collections::HashSet<String>; 2] = Default::default();
    for (form, corpus, in_cases) in [
        (MirForm::After, &corpus[0], &cases.after),
        (MirForm::Before, &corpus[1], &cases.before),
    ] {
        let first = |dump: &str, head: &str| {
            parts_by_root(dump)
                .iter()
                .filter(|(_, p)| p.starts_with(head))
                .count()
        };
        let lowered = first(corpus, "(Mir runs=true checked=true lowered=true ");
        assert!(lowered >= 200, "{form:?}: {lowered} corpus roots lower");
        assert!(
            first(in_cases, "(Mir runs=true checked=true lowered=true ") >= 380,
            "{form:?}: too few cases lower"
        );
        let flag = format!(" async_lowered={} ", form == MirForm::After);
        for dump in [corpus, in_cases] {
            for (r, part) in parts_by_root(dump) {
                let line = part.lines().next().unwrap_or("");
                if line.contains(" lowered=true ") {
                    assert!(line.contains(&flag), "{form:?} {r}: {line}");
                }
            }
            forms[form as usize].extend(hir_forms(dump));
        }
        eprintln!(
            "the MIR dump {form:?}: {} loose programs and {} packages' mains, {} lines, {} \
             bytes; {count} cases, {} lines, {} bytes",
            loose.len(),
            packages.len(),
            corpus.lines().count(),
            corpus.len(),
            in_cases.lines().count(),
            in_cases.len()
        );
    }
    let kinds = nova_driver::mir_dump::KINDS;
    let not_native = nova_driver::mir_dump::NOT_NATIVE;
    let all: std::collections::HashSet<&String> = forms[0].iter().chain(&forms[1]).collect();
    let unlisted: Vec<&&String> = all
        .iter()
        .filter(|f| !f.ends_with("=<n>") && !kinds.contains(&f.as_str()))
        .collect();
    assert!(unlisted.is_empty(), "{unlisted:?} are in no list");
    let missing: Vec<&str> = kinds
        .iter()
        .copied()
        .filter(|k| !not_native.contains(k) && !all.iter().any(|f| f == k))
        .collect();
    assert!(missing.is_empty(), "no native MIR dump holds {missing:?}");
    let native: Vec<&str> = not_native
        .iter()
        .copied()
        .filter(|k| all.iter().any(|f| f == k))
        .collect();
    assert!(native.is_empty(), "{native:?} in a native dump");
    for before_only in ["(Await", "(Function async=true"] {
        assert!(!forms[0].contains(before_only), "{before_only} after");
        assert!(forms[1].contains(before_only), "no {before_only} before");
    }
    // Where the after form holds no poll function the transform changed
    // nothing (spec §7.2), and N's before form was not compared.
    for (a, b) in [(&corpus[0], &corpus[1]), (&cases.after, &cases.before)] {
        let (a, b) = (parts_by_root(a), parts_by_root(b));
        assert_eq!(a.len(), b.len());
        for ((ra, pa), (rb, pb)) in a.iter().zip(&b) {
            assert_eq!(ra, rb);
            if holds_a_poll_function(pa) {
                continue;
            }
            let same = pa.replacen(" async_lowered=true ", " async_lowered=false ", 1);
            assert_eq!(&same, pb, "{ra}: the forms differ with no poll function");
        }
    }
    let polls = |dump: &str| {
        parts_by_root(dump)
            .iter()
            .map(|(_, part)| holds_a_poll_function(part))
            .collect::<Vec<bool>>()
    };
    let in_cases = polls(&cases.after);
    let held = |set: &[bool]| set.iter().filter(|p| **p).count();
    eprintln!(
        "the before form compared where a poll function is made: {} of {} loose programs, {} \
         of {} packages' mains, {} of {} HIR cases, {} of {} MIR cases",
        held(&polls(&sets[0].0)),
        loose.len(),
        held(&polls(&sets[1].0)),
        packages.len(),
        held(&in_cases[..cases.hir]),
        cases.hir,
        held(&in_cases[cases.hir..]),
        cases.count - cases.hir
    );
    let codes = codes_in(&cases.after);
    assert_eq!(codes, codes_in(&cases.before));
    let absent: Vec<&(&str, &str)> = MIR_CODES
        .iter()
        .filter(|(code, words)| {
            !cases
                .after
                .lines()
                .any(|l| l.starts_with(&format!("  (Error \"{code}\" \"")) && l.contains(words))
        })
        .collect();
    assert!(absent.is_empty(), "{absent:?} occur in no case; {codes:?}");
    eprintln!("the MIR cases' codes: {codes:?}");
}

/// The statements S0's emitter takes from a native build's MIR after the
/// async transform, by the MIR dump's kinds (5.5a, spec §6.3): every
/// native statement but `Await`, which the transform consumes and whose
/// arm is an error ([`LL_ERRORS`]).
const LL_STATEMENTS: [&str; 25] = [
    "ConstInt",
    "ConstFloat",
    "ConstBool",
    "ConstStr",
    "ConstUnit",
    "Copy",
    "Bin",
    "Neg",
    "Not",
    "BitNot",
    "Call",
    "CallIndirect",
    "CallRuntime",
    "MakeClosure",
    "MakeSum",
    "SumTag",
    "SumField",
    "MakeRecord",
    "RecordField",
    "SetField",
    "MakeArray",
    "ArrayAlloc",
    "ArrayLen",
    "ArrayGet",
    "ArraySet",
];

/// The terminators, by the MIR dump's kinds.
const LL_TERMINATORS: [&str; 5] = ["Goto", "Branch", "Switch", "Return", "Trap"];

/// The (operator, class) pairs the type checker admits in a `Bin` (spec
/// 5.5a §6.3): 16 on `Int`, 11 on `Float` (`Rem` since 6.3, `frem`), `Eq`
/// and `Ne` on `Bool`.
const LL_BINS: [(&str, &[&str]); 3] = [
    (
        "Int",
        &[
            "Add", "Sub", "Mul", "Div", "Rem", "BitAnd", "BitOr", "BitXor", "Shl", "Shr", "Eq",
            "Ne", "Lt", "Le", "Gt", "Ge",
        ],
    ),
    (
        "Float",
        &[
            "Add", "Sub", "Mul", "Div", "Rem", "Eq", "Ne", "Lt", "Le", "Gt", "Ge",
        ],
    ),
    ("Bool", &["Eq", "Ne"]),
];

/// The emitter's errors (`bail!`), each by a name and the start of its
/// words: a root's `(Ll error "…")` line is the form `(Ll error NAME)`.
const LL_ERRORS: [(&str, &str); 4] = [
    ("no main", "no `main` function in MIR module"),
    ("Await", "an `.await` marker reached codegen: "),
    ("Mem", "a WASM memory access ("),
    (
        "float bitwise",
        "bitwise operators are not defined for Float",
    ),
];

/// The forms of [`ll_forms`] the compared `.ll` may lack, each with its
/// reason (5.5a, spec §2 items 5 and 7, §5.3, §6.3).
const LL_UNREACHABLE: [(&str, &str); 7] = [
    (
        "call @nova_rt_test_selector",
        "TestSelector: only test mode's synthesized `main` calls it, and test mode's code \
         generation is not compared",
    ),
    (
        "call @nova_rt_task_is_done",
        "TaskIsDone: no native std function calls it, and a program's call is E0001",
    ),
    (
        "call @nova_rt_task_take_output",
        "TaskTakeOutput: no MIR statement emits it",
    ),
    (
        "(Ll error no main)",
        "lowering gives E0601 first, so no module without `main` reaches the emitter",
    ),
    (
        "(Ll error Await)",
        "an `Await` is in the before form alone, which takes no `.ll`",
    ),
    (
        "(Ll error Mem)",
        "a memory access is in a WASM build's MIR alone",
    ),
    (
        "(Ll error float bitwise)",
        "`&`, `|`, `^`, `<<` and `&=` on `Float` are E0013 and `~` E0010 before MIR, and lowering \
         makes no other float `Bin`",
    ),
];

/// Every form the emitter handles (5.5a, spec §6.3), as
/// [`ll_forms_of`] names what it finds: in the MIR after form, each
/// statement and terminator by its kind, `(ConstStr "")`, each `Bin` pair
/// of [`LL_BINS`] as `(Bin OP CLASS)`, `(Neg Int)` and `(Neg Float)`,
/// `(Switch I8)` and `(Switch I64)` by the discriminant's class, `(Return
/// a value)` and `(Return _)`, `(Temp Unit)`, `(Function takes_env=true)`
/// and `(Call an extern)`; in the `.ll`, `call @SYMBOL` of each of
/// `runtime`, a string global with each escape (`\22`, `\5C`, `a control
/// byte`, `a byte past ASCII`), `c"\00"`, `declare an extern`, `a
/// remainder's select`, by which an `Int` `%` divides by 1 where its divisor
/// is -1, and `a shift's mask`, of its amount (6.7c0, ADR 0073); and each
/// of [`LL_ERRORS`].
fn ll_forms(runtime: &[String]) -> Vec<String> {
    let mut forms: Vec<String> = LL_STATEMENTS
        .iter()
        .chain(&LL_TERMINATORS)
        .map(|k| format!("({k}"))
        .collect();
    for (class, ops) in LL_BINS {
        forms.extend(ops.iter().map(|op| format!("(Bin {op} {class})")));
    }
    forms.extend(
        [
            "(ConstStr \"\")",
            "(Neg Int)",
            "(Neg Float)",
            "(Switch I8)",
            "(Switch I64)",
            "(Return a value)",
            "(Return _)",
            "(Temp Unit)",
            "(Function takes_env=true)",
            "(Call an extern)",
            "\\22",
            "\\5C",
            "a control byte",
            "a byte past ASCII",
            "c\"\\00\"",
            "declare an extern",
            "a remainder's select",
            "a shift's mask",
        ]
        .map(String::from),
    );
    forms.extend(runtime.iter().map(|s| format!("call @{s}")));
    forms.extend(
        LL_ERRORS
            .iter()
            .map(|(name, _)| format!("(Ll error {name})")),
    );
    forms
}

/// The runtime functions an `.ll` declares, in order: the lines between
/// `llvm.trap`'s declaration and `nova_rt_str_new`'s, each `declare TYPE
/// @SYMBOL(…)` (spec 5.5a §6.3: every `.ll` declares them all).
fn ll_runtime(ll: &str) -> Vec<String> {
    ll.lines()
        .skip_while(|l| *l != "declare void @llvm.trap()")
        .skip(1)
        .take_while(|l| *l != "declare ptr @nova_rt_str_new(ptr, i64)")
        .map(|l| {
            let symbol = l.split('@').nth(1).and_then(|r| r.split('(').next());
            symbol
                .unwrap_or_else(|| panic!("a declaration: {l}"))
                .to_string()
        })
        .collect()
}

/// The forms of [`ll_forms`] in one root's MIR after form, `mir`, and its
/// `.ll` part, `ll` ([`split_ll`]), added to `found` with a count each: an
/// error's form alone for a root whose `.ll` is an error, whose MIR reaches
/// no `.ll`.
fn ll_forms_of(mir: &str, ll: &str, found: &mut std::collections::BTreeMap<String, usize>) {
    let mut add = |form: String| *found.entry(form).or_default() += 1;
    if let Some(error) = ll.strip_prefix("(Ll error \"") {
        let (name, _) = LL_ERRORS
            .iter()
            .find(|(_, words)| error.starts_with(words))
            .unwrap_or_else(|| panic!("an error of no list: {ll}"));
        add(format!("(Ll error {name})"));
        return;
    }
    let mut externs: Vec<&str> = Vec::new();
    let mut temps: Vec<&str> = Vec::new();
    for line in mir.lines() {
        if let Some(rest) = line.strip_prefix("  (Extern \"") {
            externs.push(rest.split('"').next().unwrap_or(""));
        } else if line.starts_with("  (Function ") {
            temps.clear();
            if line.contains(" takes_env=true ") {
                add("(Function takes_env=true)".to_string());
            }
        } else if let Some(rest) = line.strip_prefix("    (Temp t") {
            let class = rest.split([' ', ')']).nth(1).unwrap_or("");
            temps.push(class);
            if class == "Unit" {
                add("(Temp Unit)".to_string());
            }
        } else if let Some(rest) = line.strip_prefix("      (") {
            let fields: Vec<&str> = rest.split(' ').collect();
            let kind = fields[0].trim_end_matches(')');
            add(format!("({kind}"));
            match kind {
                "ConstStr" if line.ends_with(" \"\")") => add("(ConstStr \"\")".to_string()),
                "Bin" => add(format!("(Bin {} {})", fields[2], fields[3])),
                "Neg" => add(format!("(Neg {})", fields[2])),
                "Switch" => {
                    let disc: usize = fields[1][1..].parse().expect("a temp");
                    add(format!("(Switch {})", temps[disc]));
                }
                // A block's last line closes the nodes above it too.
                "Return" if fields[1].trim_end_matches(')') == "_" => add("(Return _)".to_string()),
                "Return" => add("(Return a value)".to_string()),
                "Call" if externs.contains(&rest.split('"').nth(1).unwrap_or("")) => {
                    add("(Call an extern)".to_string())
                }
                _ => {}
            }
        }
    }
    for line in ll.lines() {
        // A string global first: its text may hold `call `.
        if let Some((_, text)) = line
            .strip_prefix("@str")
            .and_then(|l| l.split_once(" x i8] c\""))
        {
            let text = text
                .strip_suffix("\", align 1")
                .unwrap_or_else(|| panic!("a string global: {line}"));
            if text == "\\00" && line.contains(" constant [1 x i8] ") {
                add("c\"\\00\"".to_string());
            }
            for escape in text.split('\\').skip(1) {
                let byte = u8::from_str_radix(&escape[..2], 16).expect("two hex digits");
                add(match byte {
                    b'"' => "\\22".to_string(),
                    b'\\' => "\\5C".to_string(),
                    0..=0x1f | 0x7f => "a control byte".to_string(),
                    0x80..=0xff => "a byte past ASCII".to_string(),
                    _ => panic!("{line}: \\{escape} escapes a printable byte"),
                });
            }
        } else if let Some((_, call)) = line.split_once("call ") {
            if let Some(symbol) = call.split_once(" @nova_rt_").map(|(_, s)| s) {
                // `nova_rt_str_new` is `ConstStr`'s, which no `RtFunc` names.
                let symbol = symbol.split('(').next().unwrap_or("");
                if symbol != "str_new" {
                    add(format!("call @nova_rt_{symbol}"));
                }
            }
        } else if line.starts_with("declare ") && line.contains(" @\"") {
            add("declare an extern".to_string());
        } else if line.contains(" = select i1 ") && line.contains(", i64 1, i64 ") {
            add("a remainder's select".to_string());
        } else if line.contains(" = and i64 ") && line.ends_with(", 63") {
            add("a shift's mask".to_string());
        }
    }
}

/// Every form S0's emitter handles occurs in the `.ll` compared on the
/// native corpus's roots that run and the cases (5.5a, spec §6.3, one run
/// with [`the_mir_dumps_agree_on_the_corpus_and_the_cases`]), read from S0's
/// output of the roots that printed one: their MIR after form, which
/// determines their `.ll`, and the `.ll` itself ([`ll_forms_of`]); or it is
/// in [`LL_UNREACHABLE`] with its reason, and absent. Every `.ll` declares
/// the same runtime functions, so every symbol and signature is compared on
/// every input, whatever the calls.
#[test]
fn every_form_the_emitter_handles_occurs_in_the_compared_ll() {
    let (loose, packages, cases) = std::thread::scope(|scope| {
        let cases = scope.spawn(mir_cases);
        let runs = vec![scope.spawn(loose_mir), scope.spawn(package_mir)];
        let mut runs = joined(runs);
        let packages = runs.pop().expect("the packages'");
        (
            runs.pop().expect("the loose programs'"),
            packages,
            joined(vec![cases]).remove(0),
        )
    });
    let mut found = std::collections::BTreeMap::new();
    let mut runtime: Option<Vec<String>> = None;
    let (mut roots, mut errors) = (0, 0);
    for (mir, ll) in [
        (&loose.0, &loose.2),
        (&packages.0, &packages.2),
        (&cases.after, &cases.ll),
    ] {
        let (mir, ll) = (parts_by_root(mir), parts_by_root(ll));
        assert_eq!(mir.len(), ll.len());
        for ((root, mir), (_, ll)) in mir.iter().zip(&ll) {
            if ll.is_empty() {
                continue;
            }
            roots += 1;
            if ll.starts_with("(Ll ok)\n") {
                let declared = ll_runtime(ll);
                match &runtime {
                    Some(first) => assert_eq!(&declared, first, "{root}"),
                    None => runtime = Some(declared),
                }
            } else {
                errors += 1;
            }
            ll_forms_of(mir, ll, &mut found);
        }
    }
    let runtime = runtime.expect("a .ll");
    assert!(runtime.len() >= 100, "{} runtime functions", runtime.len());
    // The `.ll`'s size by set, N's root apart from the packages'.
    let size = |parts: &[(String, String)]| {
        let lines: usize = parts.iter().map(|(_, ll)| ll.lines().count()).sum();
        let bytes: usize = parts.iter().map(|(_, ll)| ll.len()).sum();
        format!("{} roots, {lines} lines, {bytes} bytes", parts.len())
    };
    let (n_root, packages): (Vec<_>, Vec<_>) = parts_by_root(&packages.2)
        .into_iter()
        .filter(|(_, ll)| !ll.is_empty())
        .partition(|(root, _)| root == "selfhost/src/main.nova");
    let printed = |ll: &str| -> Vec<(String, String)> {
        parts_by_root(ll)
            .into_iter()
            .filter(|(_, ll)| !ll.is_empty())
            .collect()
    };
    let in_cases = parts_by_root(&cases.ll);
    eprintln!(
        "the .ll by set: loose programs {}; packages' mains but N's {}; N's root {}; HIR cases \
         {}; MIR cases {}",
        size(&printed(&loose.2)),
        size(&packages),
        size(&n_root),
        size(
            &in_cases[..cases.hir]
                .iter()
                .filter(|(_, l)| !l.is_empty())
                .cloned()
                .collect::<Vec<_>>()
        ),
        size(
            &in_cases[cases.hir..]
                .iter()
                .filter(|(_, l)| !l.is_empty())
                .cloned()
                .collect::<Vec<_>>()
        ),
    );
    // No root reaches an emitter error since 6.3 made the float `%` case's
    // `frem` (5.5a's one error).
    assert!(
        roots >= 600 && errors == 0,
        "{roots} roots, {errors} errors"
    );
    let forms = ll_forms(&runtime);
    let unlisted: Vec<&String> = found.keys().filter(|f| !forms.contains(f)).collect();
    assert!(unlisted.is_empty(), "{unlisted:?} are in no list");
    let unreachable: Vec<&str> = LL_UNREACHABLE.iter().map(|(f, _)| *f).collect();
    let stray: Vec<&&str> = unreachable
        .iter()
        .filter(|f| !forms.iter().any(|g| g == *f))
        .collect();
    assert!(
        stray.is_empty(),
        "LL_UNREACHABLE names {stray:?}, which is no form"
    );
    let missing: Vec<&String> = forms
        .iter()
        .filter(|f| !found.contains_key(*f) && !unreachable.contains(&f.as_str()))
        .collect();
    assert!(missing.is_empty(), "no compared .ll holds {missing:?}");
    let reached: Vec<&&str> = unreachable
        .iter()
        .filter(|f| found.contains_key(**f))
        .collect();
    assert!(
        reached.is_empty(),
        "{reached:?} occur, yet LL_UNREACHABLE lists them"
    );
    let rare: Vec<String> = found
        .iter()
        .filter(|(_, n)| **n < 3)
        .map(|(f, n)| format!("{f} {n}"))
        .collect();
    eprintln!(
        "the .ll of {roots} roots, {errors} an error: {} of {} forms, {} runtime functions \
         declared; {} unreachable; seen under three times: {rare:?}",
        found.len(),
        forms.len(),
        runtime.len(),
        unreachable.len()
    );
}

/// MIR's cases and the HIR cases that reach MIR as a Windows checkout has
/// them ([`crlf`]), in both forms as [`agree_on_mir_forms`] compares them
/// (spec 5.4 §7.2): each part is there and the codes are those of the
/// cases as they are, though E0601's and E0013's places are byte offsets.
/// A copy that changes no file, as on a Windows checkout, which already
/// has each `\r\n`, is not compared again, and only where the MIR cases as
/// checked out already hold `\r\n`:
/// `the_mir_dumps_agree_on_the_corpus_and_the_cases` has compared those
/// bytes, as the resolution and HIR dumps' tests do (ADR 0054 §9).
#[test]
fn the_mir_dumps_agree_on_the_cases_with_windows_line_endings() {
    let mut compared = false;
    agree_on_mir_cases_with_crlf(&mut compared);
    if !compared {
        let mut cases: Vec<PathBuf> = std::fs::read_dir(mir_cases_dir())
            .expect("read the MIR cases")
            .map(|e| e.expect("a directory entry").path())
            .filter(|p| p.is_file())
            .collect();
        cases.sort();
        let (case, text) = cases
            .into_iter()
            .map(|p| {
                let text = std::fs::read(&p).expect("read a case");
                (p, text)
            })
            .find(|(_, text)| text.contains(&b'\n'))
            .expect("a MIR case with a line break");
        assert!(
            text.windows(2).any(|w| w == b"\r\n"),
            "no copy changed, yet {} as checked out has no CR LF",
            case.display()
        );
    }
}

/// [`the_mir_dumps_agree_on_the_cases_with_windows_line_endings`]'s copies
/// and their comparison, which sets `compared`; a copy that changes no file
/// returns before it.
fn agree_on_mir_cases_with_crlf(compared: &mut bool) {
    let dir = fresh_dir("crlf-mir");
    let (check, mir) = (dir.join("check"), dir.join("mir"));
    let (held, changed_check) = copy_crlf(&hir_cases_dir(Mode::Check), &check);
    let (held_mir, changed) = copy_crlf(&mir_cases_dir(), &mir);
    assert!(held > 700 && held_mir > 70, "{held} {held_mir}");
    if changed_check + changed == 0 {
        return;
    }
    assert!(changed > 70, "{changed}");
    let (crlf, lf) = std::thread::scope(|scope| {
        let lf = scope.spawn(mir_cases);
        (agree_on_mir_cases(&check, &mir), joined(vec![lf]).remove(0))
    });
    assert_eq!((crlf.hir, crlf.count), (lf.hir, lf.count));
    for (form, dumps, lf) in [
        (MirForm::After, &crlf.after, &lf.after),
        (MirForm::Before, &crlf.before, &lf.before),
    ] {
        assert_eq!(parts_by_root(dumps).len(), crlf.count, "{form:?}");
        assert_eq!(codes_in(dumps), codes_in(lf), "{form:?}");
        assert_ne!(dumps, lf, "{form:?}: no place moved");
    }
    // A string literal's raw line break reaches the `.ll` (5.5a, spec §6.1).
    let raw = |crlf: bool| format!("c\"first{}\\0Asecond\"", if crlf { "\\0D" } else { "" });
    assert!(crlf.ll.contains(&raw(true)) && !crlf.ll.contains(&raw(false)));
    assert!(lf.ll.contains(&raw(false)) && !lf.ll.contains(&raw(true)));
    *compared = true;
}

/// The loose corpus's MIR dump in both forms and its `.ll` parts
/// ([`agree_on_mir_forms`]), compared, once a run: the corpus test's, and
/// the MIR fuzzer's bases are read from it.
fn loose_mir() -> &'static (String, String, String) {
    static DUMP: OnceLock<(String, String, String)> = OnceLock::new();
    DUMP.get_or_init(|| agree_on_mir_forms(&root(), &loose_corpus(), 0))
}

/// [`loose_mir`] of the corpus packages' `src/main.nova` ([`mir_corpus`]),
/// N's own among them: the corpus test's, and the coverage test of the
/// `.ll` reads it too (5.5a).
fn package_mir() -> &'static (String, String, String) {
    static DUMP: OnceLock<(String, String, String)> = OnceLock::new();
    DUMP.get_or_init(|| agree_on_mir_forms(&root(), &mir_corpus().1, 0))
}

/// The MIR fuzzer's seeds (5.4, spec §7.4): its own, past the body
/// fuzzer's.
const MIR_SEEDS: [u64; 3] = [601, 602, 603];
const MIR_COUNT: usize = 40;

/// How many of the fixed seeds' inputs must hold each kind's mark (spec
/// 5.4 §7.4).
const MIR_FLOOR: usize = 10;

/// The loose corpus programs the MIR fuzzer starts from (spec 5.4 §7.4):
/// those that import no module and lower clean, `lowered=true` with no
/// diagnostic. Read from the loose corpus's MIR dump ([`loose_mir`]), the
/// same on every system, as the type fuzzer reads its bases from the HIR
/// dump ([`type_bases`]).
fn mir_bases() -> Vec<String> {
    let root = root();
    let candidates: Vec<String> = loose_corpus()
        .into_iter()
        .filter(|f| {
            let text = std::fs::read_to_string(root.join(f)).expect("read a corpus file");
            !text.lines().any(|l| l.starts_with("import "))
                && fuzz::parses(&text.replace("\r\n", "\n"))
        })
        .collect();
    parts_by_root(&loose_mir().0)
        .into_iter()
        .filter(|(root, part)| {
            candidates.contains(root)
                && part.starts_with("(Mir runs=true checked=true lowered=true ")
                && part.ends_with("\n(Diagnostics)\n")
        })
        .map(|(root, _)| root)
        .collect()
}

/// `count` programs from `seed` given MIR additions ([`fuzz::mir_mutate`]),
/// each one of `bases` that the seed picks, read with each `\r\n` as `\n`,
/// so a seed gives the same inputs on every system.
fn mir_inputs(bases: &[String], seed: u64, count: usize) -> Vec<String> {
    let root = root();
    let mut bases = bases.to_vec();
    bases.sort();
    let mut rng = SplitMix64::new(seed);
    (0..count)
        .map(|i| {
            let file = rng.pick(&bases);
            let source = std::fs::read_to_string(root.join(file))
                .expect("read a corpus file")
                .replace("\r\n", "\n");
            fuzz::mir_mutate(&mut rng, &source, i)
        })
        .collect()
}

/// Which of [`fuzz::MIR_KINDS`]' marks a root's part of the MIR dump holds
/// in a function an addition of that kind declared ([`fuzz::mir_kind_of`]):
/// an instance's symbol, with type arguments; a poll function; a `Switch`;
/// a `MakeClosure` and a `CallIndirect` (spec 5.4 §7.4).
fn mir_marks(part: &str) -> [bool; 4] {
    let mut kind = None;
    let (mut instance, mut poll, mut switch, mut make, mut call) =
        (false, false, false, false, false);
    for line in part.lines() {
        let line = line.trim_start();
        if let Some(rest) = line.strip_prefix("(Function \"") {
            let name = rest.split('"').next().unwrap_or("");
            kind = fuzz::mir_kind_of(name);
            instance |= kind == Some('g') && name.contains('$');
            poll |= kind == Some('a') && name.ends_with("$poll");
            continue;
        }
        switch |= kind == Some('p') && line.starts_with("(Switch ");
        make |= kind == Some('c') && line.starts_with("(MakeClosure ");
        call |= kind == Some('c') && line.starts_with("(CallIndirect ");
    }
    [instance, poll, switch, make && call]
}

/// The MIR fuzzer (5.4, spec §7.4, ADR 0057): each seed's inputs, written
/// to `mir-fuzz/<seed>/` and dumped in one process a side, compared in the
/// after form and, where a poll function is made, in the before form
/// ([`agree_on_mir_forms`]); every input lowers clean, none skipped; and
/// each kind's mark ([`mir_marks`]) occurs in at least [`MIR_FLOOR`] of the
/// inputs.
#[test]
fn the_mir_fuzzers_inputs_agree_and_hold_each_kind() {
    let bases = mir_bases();
    // 183 of the loose corpus at 5.4.
    assert!(bases.len() >= 100, "only {} bases", bases.len());
    let dir = fresh_dir("mir-fuzz");
    let mut roots = Vec::new();
    for seed in MIR_SEEDS {
        let sub = dir.join(seed.to_string());
        std::fs::create_dir_all(&sub).expect("create a seed's directory");
        for (i, input) in mir_inputs(&bases, seed, MIR_COUNT).iter().enumerate() {
            let file = format!("f{i:05}.nova");
            std::fs::write(sub.join(&file), input).expect("write a MIR-fuzz input");
            roots.push(format!("{seed}/{file}"));
        }
    }
    let (after, _, ll) = agree_on_mir_forms(&dir, &roots, 0);
    let parts = parts_by_root(&after);
    assert_eq!(parts.len(), roots.len());
    let unclean: Vec<&str> = parts
        .iter()
        .filter(|(_, part)| {
            !part.starts_with("(Mir runs=true checked=true lowered=true async_lowered=true ")
                || !part.ends_with("\n(Diagnostics)\n")
        })
        .map(|(root, _)| root.as_str())
        .collect();
    assert!(
        unclean.is_empty(),
        "inputs that do not lower clean: {unclean:?}"
    );
    let mut counts = [[0usize; 4]; MIR_SEEDS.len()];
    let mut polls = 0;
    for (root, part) in &parts {
        let seed = MIR_SEEDS
            .iter()
            .position(|s| root.starts_with(&format!("{s}/")))
            .expect("a seed's input");
        for (count, held) in counts[seed].iter_mut().zip(mir_marks(part)) {
            *count += usize::from(held);
        }
        polls += usize::from(holds_a_poll_function(part));
    }
    let total: Vec<usize> = (0..4).map(|k| counts.iter().map(|c| c[k]).sum()).collect();
    let short: Vec<(&str, usize)> = fuzz::MIR_KINDS
        .iter()
        .zip(&total)
        .filter(|(_, n)| **n < MIR_FLOOR)
        .map(|((_, kind), n)| (*kind, *n))
        .collect();
    assert!(
        short.is_empty(),
        "kinds under {MIR_FLOOR} inputs: {short:?}"
    );
    for (seed, count) in MIR_SEEDS.iter().zip(&counts) {
        eprintln!(
            "the MIR fuzzer's seed {seed}: inputs holding each kind {:?}",
            fuzz::MIR_KINDS
                .iter()
                .zip(count)
                .map(|((_, kind), n)| format!("{kind} {n}"))
                .collect::<Vec<_>>()
        );
    }
    eprintln!(
        "the MIR fuzzer over seeds {MIR_SEEDS:?}: {} inputs from {} bases, each kind {total:?}; \
         {polls} compared in the before form; the after dump {} lines, {} bytes; its .ll {} \
         lines, {} bytes",
        roots.len(),
        bases.len(),
        after.lines().count(),
        after.len(),
        ll.lines().count(),
        ll.len()
    );
}

/// N's MIR on its own stack (5.4, spec §7.5, ADR 0057): N's `selfhost mir`,
/// since 5.5a with `--ll` (spec 5.5a §6.1), on a main thread of 1 MB, as
/// [`n_checks_128_levels_of_every_kind_on_a_1_mb_main_thread`] runs N's
/// type checker, its dump S0's, which S0 makes on its 64 MB thread. The
/// type checker's deep bodies, every kind of [`fuzz::BODY_DEEP_KINDS`] at
/// the deepest level the parser takes, each in a function `main` calls and
/// in a generic one `main` instantiates ([`fuzz::mir_deep`]), so that
/// lowering and the specializer both walk it; and every kind of
/// [`fuzz::MIR_DEEP_TYPES`], 128 levels deep, as an instance's type
/// argument ([`fuzz::mir_deep_type`]), so that `mangle_ty` and the
/// substitution walk it. Each lowers clean; none makes a poll function, so
/// the after form, its `.ll` included, is the only one to compare.
#[test]
fn n_lowers_the_depth_cases_on_a_1_mb_main_thread() {
    let dir = fresh_dir("deep-n-mir");
    let mut files = Vec::new();
    for (kind, depth) in fuzz::BODY_DEEP_KINDS {
        let file = format!("bodies-{kind}-{depth}.nova");
        std::fs::write(dir.join(&file), fuzz::mir_deep(kind, depth)).expect("write a deep input");
        files.push(file);
    }
    for (kind, _, _) in fuzz::MIR_DEEP_TYPES {
        let file = format!("types-{kind}-128.nova");
        std::fs::write(dir.join(&file), fuzz::mir_deep_type(kind, 128))
            .expect("write a deep input");
        files.push(file);
    }
    let s0 = run(&nova(), MirForm::After.s0(), &dir, &files).expect("run S0");
    assert_eq!(s0.code, Some(0), "{}", s0.stderr);
    let (text, ll) = split_ll(&String::from_utf8_lossy(&s0.stdout));
    check_ll(&text, &ll);
    eprintln!(
        "the depth cases' .ll: {} lines, {} bytes",
        ll.lines().count(),
        ll.len()
    );
    let parts = parts_by_root(&text);
    assert_eq!(parts.len(), files.len());
    for (root, part) in &parts {
        assert!(
            part.starts_with("(Mir runs=true checked=true lowered=true ")
                && part.ends_with("\n(Diagnostics)\n")
                && !holds_a_poll_function(part),
            "{root}: {part}"
        );
        // Walked twice, as `f` and as `g`'s instance at `Int`; or `id`'s
        // instance at the deep type.
        let walked = if root.starts_with("bodies-") {
            part.contains("\n  (Function \"f.")
                && part
                    .lines()
                    .any(|l| l.starts_with("  (Function \"g.") && l.contains("$i\" "))
        } else {
            part.lines()
                .any(|l| l.starts_with("  (Function \"id.") && l.len() > 256)
        };
        assert!(walked, "{root}: {part}");
    }
    let mut args = mir_in(MirForm::After).n.to_vec();
    args.extend(files.iter().map(String::as_str));
    let stack = if cfg!(unix) { Some(1024) } else { None };
    let (code, n) = n_args_on_stack(&dir, stack, &args);
    assert_eq!(
        code,
        Some(0),
        "N's `selfhost mir --ll` on a {stack:?} KB stack"
    );
    if let Some(m) = first_difference(&s0.stdout, &n) {
        panic!(
            "{}",
            report(&m, mir_in(MirForm::After), &dir, &nova(), selfhost())
        );
    }
    // The stack is the one set: `bodies-for-ranges-127.nova`, whose least
    // stack is about 212 KB (ADR 0057 §17), fails on 96 KB.
    if cfg!(unix) {
        let mut args = mir_in(MirForm::After).n.to_vec();
        args.push("bodies-for-ranges-127.nova");
        let (code, _) = n_args_on_stack(&dir, Some(96), &args);
        assert_ne!(
            code,
            Some(0),
            "N's `selfhost mir --ll` passed on a 96 KB stack"
        );
    }
}

/// The `.ll` the MIR dump prints is what `build --release` writes (5.5a,
/// spec §3.3), on S0 alone: on a loose program, a package's
/// `src/main.nova`, an async program, one with an extern and
/// `mir_every_native_form.nova` and the float `%` case, `nova build --release
/// FILE -o OUT` with no LLVM toolchain (`NOVA_CLANG` and `NOVA_LLC` a file
/// that is not there) and a fresh `$NOVA_HOME` exits 1 and leaves
/// `OUT.nova.ll`, byte for byte the root's `.ll` in one `check --dump-mir
/// --ll` of them all. The float `%` case left none until 6.3 made it `frem`.
#[test]
fn the_ll_dump_is_what_build_release_writes() {
    let dir = fresh_dir("ll-build-release");
    let home = dir.join("home");
    std::fs::create_dir_all(&home).expect("create $NOVA_HOME");
    let missing = dir.join("no-such-tool");
    let mir = "crates/nova-cli/tests/selfhost/cases/mir";
    let files: Vec<String> = [
        "tests/runtime/generics.nova".to_string(),
        "examples/05-geometry/src/main.nova".to_string(),
        "tests/runtime/async_tasks.nova".to_string(),
        "tests/runtime/extern_ffi.nova".to_string(),
        format!("{mir}/mir_every_native_form.nova"),
        format!("{mir}/{FLOAT_REMAINDER_CASE}"),
    ]
    .to_vec();
    let s0 = run(&nova(), MIR_LL_S0, &root(), &files).expect("run S0's MIR dump");
    assert_eq!(s0.code, Some(0), "{}", s0.stderr);
    let (_, ll) = split_ll(&String::from_utf8_lossy(&s0.stdout));
    let parts = parts_by_root(&ll);
    assert_eq!(parts.len(), files.len());
    for (i, (file, part)) in parts.iter().enumerate() {
        let out = dir.join(format!("out{i}"));
        let built = output_within(
            Command::new(nova())
                .current_dir(root())
                .args(["build", "--release", file.as_str(), "-o"])
                .arg(&out)
                .env("NOVA_CLANG", &missing)
                .env("NOVA_LLC", &missing)
                .env("NOVA_HOME", &home)
                // CI sets `RUST_BACKTRACE=1`, under which the error's
                // backtrace follows its words on stderr.
                .env("RUST_BACKTRACE", "0")
                .env("RUST_LIB_BACKTRACE", "0")
                .stdin(Stdio::null()),
            CHILD_LIMIT,
            &format!("nova build --release {file}"),
        )
        .unwrap_or_else(|e| panic!("{e}"));
        let stderr = String::from_utf8_lossy(&built.stderr);
        assert_eq!(built.status.code(), Some(1), "{file}: {stderr}");
        let written = dir.join(format!("out{i}.nova.ll"));
        assert!(
            stderr.contains("release build failed; generated LLVM IR left at "),
            "{file}: {stderr}"
        );
        let written = std::fs::read_to_string(&written).expect("read the intermediate .ll");
        assert_eq!(
            part.strip_prefix("(Ll ok)\n"),
            Some(written.as_str()),
            "{file}"
        );
    }
}

/// The runtime both sides of [`s1_builds_the_golden_suite`] link: the one
/// S1 links, so that S0's binary can equal S1's. `NOVA_RUNTIME_LIB` when it
/// is set; else the one [`build_selfhost`] unpacked into its fresh
/// `NOVA_HOME`, from a `nova` that carries a runtime, as CI's does
/// (`NOVA_EMBED_RUNTIME=1`), which must be the only one there; else the one
/// beside S0, where cargo leaves it in a checkout.
fn golden_runtime() -> PathBuf {
    runtime_in(&std::env::temp_dir().join("nova-selfhost-home"))
}

/// The runtime S0 links in a build whose `NOVA_HOME` is `home`, found in
/// S0's order (`link.rs`): `NOVA_RUNTIME_LIB` when it is set; else the one
/// S0 unpacked into `home/runtime/<version>-<crc32>/` from the runtime it
/// carries, which must be the only one there; else the one beside S0.
/// [`golden_runtime`] asks with [`build_selfhost`]'s home, and
/// [`the_bootstrap_holds_s1_s2_s3`] with the home of S1's build (spec
/// `docs/superpowers/specs/2026-11-22-phase-5-6a-the-bootstrap-gate-design.md`
/// §3.1).
fn runtime_in(home: &Path) -> PathBuf {
    if let Some(lib) = std::env::var_os("NOVA_RUNTIME_LIB") {
        return PathBuf::from(lib);
    }
    let name = "libnova_runtime.a";
    let unpacked = home.join("runtime");
    let mut found: Vec<PathBuf> = std::fs::read_dir(&unpacked)
        .map(|entries| {
            entries
                .map(|e| e.expect("read a directory entry").path().join(name))
                .filter(|lib| lib.is_file())
                .collect()
        })
        .unwrap_or_default();
    match found.len() {
        0 => {
            let beside = nova().parent().expect("nova's directory").join(name);
            assert!(
                beside.is_file(),
                "no runtime: NOVA_RUNTIME_LIB is not set, {} holds none, and none is \
                 beside S0 at {}",
                unpacked.display(),
                beside.display()
            );
            beside
        }
        1 => found.remove(0),
        _ => panic!(
            "{} holds more than one runtime: {found:?}",
            unpacked.display()
        ),
    }
}

/// Two binaries the same byte for byte, or where they first differ, each
/// given with the name of the side or stage that built it (spec
/// `docs/superpowers/specs/2026-11-22-phase-5-6a-the-bootstrap-gate-design.md`
/// §4): `b`'s size against `a`'s, and the first offset where they differ,
/// or the shorter's length. The golden test passes `"S0"` and `"S1"`.
fn same_binaries(a: (&str, &Path), b: (&str, &Path)) -> Result<(), String> {
    let ((a_name, a_path), (b_name, b_path)) = (a, b);
    let read = |path: &Path| {
        std::fs::read(path).map_err(|e| format!("cannot read {}: {e}", path.display()))
    };
    let (a_bytes, b_bytes) = (read(a_path)?, read(b_path)?);
    if a_bytes == b_bytes {
        return Ok(());
    }
    let at = a_bytes
        .iter()
        .zip(&b_bytes)
        .position(|(x, y)| x != y)
        .unwrap_or(a_bytes.len().min(b_bytes.len()));
    Err(format!(
        "{b_name}'s binary differs from {a_name}'s: {} bytes against {a_name}'s {}, first at \
         offset {at}",
        b_bytes.len(),
        a_bytes.len()
    ))
}

/// The golden suite built by S1's own `build` (spec
/// `docs/superpowers/specs/2026-11-19-phase-5-5b-the-driver-and-linking-design.md`
/// §6.2; decisions 1, 7 and 8a): every program `release_golden_suite`
/// walks, built by `selfhost build SRC -o DIR/s1/NAME --release --std
/// STD` and by S0's `nova build --release SRC -o DIR/s0/NAME`, one
/// basename, so one `NAME.nova.ll`, and one runtime ([`golden_runtime`])
/// for both; S1's binary run with the tables' standard input and variables
/// must print its `.stdout` and exit with its status, and must equal S0's
/// byte for byte. Four at a time; each pair of binaries is removed once
/// compared, and the directory at the end.
///
/// It needs `clang` (`NOVA_CLANG`, or `clang`): without one it says so and
/// passes, but under `NOVA_REQUIRE_CLANG=1` it fails. CI's Selfhost job
/// runs it on its Linux leg, in a step of its own after this file's, with
/// `clang-18` installed there, so the main step's time is untouched.
#[test]
#[ignore = "needs clang; the Selfhost job's Linux step runs it"]
fn s1_builds_the_golden_suite() {
    let required = std::env::var("NOVA_REQUIRE_CLANG").as_deref() == Ok("1");
    let clang = std::env::var("NOVA_CLANG").unwrap_or_else(|_| "clang".to_string());
    let Ok(probe) = Command::new(&clang).arg("--version").output() else {
        assert!(
            !required,
            "NOVA_REQUIRE_CLANG=1, but `{clang} --version` does not run"
        );
        eprintln!("s1 golden: not run (no clang)");
        return;
    };
    let version = String::from_utf8_lossy(&probe.stdout)
        .lines()
        .next()
        .unwrap_or("")
        .trim()
        .to_string();
    let s1 = selfhost();
    let runtime = golden_runtime();
    let std_dir = root().join("std");
    let source_dir = golden_dir();
    let walk = golden_programs();
    let dir = fresh_dir("golden");
    for side in ["s0", "s1"] {
        std::fs::create_dir_all(dir.join(side)).expect("create a side's directory");
    }
    let threads = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1)
        .min(4);
    let next = std::sync::atomic::AtomicUsize::new(0);
    let failures = std::sync::Mutex::new(Vec::<String>::new());
    // One build, of either side, within the walk's limit: its stdout, or
    // why it failed, its stderr quoted.
    let build = |program: &Path, args: &[&std::ffi::OsStr], what: &str| {
        let mut command = std::process::Command::new(program);
        command
            .args(args)
            .env("NOVA_RUNTIME_LIB", &runtime)
            .env("NO_COLOR", "1")
            .env("RUST_BACKTRACE", "0")
            .env("RUST_LIB_BACKTRACE", "0");
        match run_within_limit(command, None) {
            Ok((stdout, _, Some(0))) => Ok(stdout),
            Ok((_, stderr, status)) => Err(format!(
                "{what} failed, exit status {status:?}{}",
                quoted_stderr(&stderr)
            )),
            Err(why) => Err(format!("{what} {why}")),
        }
    };
    std::thread::scope(|s| {
        for _ in 0..threads {
            s.spawn(|| loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                let Some(name) = walk.get(i) else { break };
                let source = source_dir.join(format!("{name}.nova"));
                let s0_exe = dir.join("s0").join(name);
                let s1_exe = dir.join("s1").join(name);
                let tmp = dir.join(format!("{name}.tmp"));
                std::fs::create_dir_all(&tmp).expect("a temporary directory");
                let built = build(
                    s1,
                    &[
                        "build".as_ref(),
                        source.as_os_str(),
                        "-o".as_ref(),
                        s1_exe.as_os_str(),
                        "--release".as_ref(),
                        "--std".as_ref(),
                        std_dir.as_os_str(),
                    ],
                    "`selfhost build`",
                )
                .and_then(|stdout| {
                    let want = format!("built {}\n", s1_exe.display());
                    if stdout == want {
                        Ok(())
                    } else {
                        Err(format!("`selfhost build` printed {stdout:?}, not {want:?}"))
                    }
                })
                .and_then(|()| {
                    build(
                        &nova(),
                        &[
                            "build".as_ref(),
                            "--release".as_ref(),
                            source.as_os_str(),
                            "-o".as_ref(),
                            s0_exe.as_os_str(),
                        ],
                        "`nova build --release`",
                    )
                })
                .and_then(|_| run_golden(name, &s1_exe, &tmp))
                .and_then(|()| same_binaries(("S0", s0_exe.as_path()), ("S1", s1_exe.as_path())));
                for side in [&s0_exe, &s1_exe] {
                    let _ = std::fs::remove_file(side);
                    for ext in ["ll", "o"] {
                        let _ =
                            std::fs::remove_file(side.with_file_name(format!("{name}.nova.{ext}")));
                    }
                }
                let _ = std::fs::remove_dir_all(&tmp);
                if let Err(why) = built {
                    failures.lock().unwrap().push(format!("{name}: {why}"));
                }
            });
        }
    });
    let _ = std::fs::remove_dir_all(&dir);
    let failures = failures.into_inner().unwrap();
    println!(
        "s1 golden: {} passed, {} excluded, {version}, runtime {}",
        walk.len() - failures.len(),
        RELEASE_GOLDEN_EXCLUDED.len(),
        runtime.display()
    );
    assert!(
        failures.is_empty(),
        "{} of {} golden programs failed as S1 built them:\n\n{}",
        failures.len(),
        walk.len(),
        failures.join("\n\n")
    );
}

/// CI's clang steps, "S1 builds the golden suite (Linux)" (spec
/// `docs/superpowers/specs/2026-11-19-phase-5-5b-the-driver-and-linking-design.md`
/// §7) and "The bootstrap, S1 == S2 == S3 (Linux)" (spec
/// `docs/superpowers/specs/2026-11-22-phase-5-6a-the-bootstrap-gate-design.md`
/// §6.2), name after `--exact`, between them, exactly the tests this file
/// marks `#[ignore = "needs clang; ..."]`, each on one step alone: with
/// `--exact`, a name that matches no test runs nothing and the step still
/// passes, so a name misspelt or dropped there, or a test no longer ignored
/// here, would go unseen; so would a step that lost `--ignored`, which then
/// runs none of them, or `--test selfhost`. Each step must sit in the
/// Selfhost job, set `NOVA_REQUIRE_CLANG: "1"`, so that a runner without
/// `clang` fails it rather than skip its tests, and carry `if: runner.os ==
/// 'Linux'`, since only that leg installs `clang-18` (and N refuses `build`
/// on Windows). Each must also set `NOVA_CLANG: clang-18` in its `env:`,
/// and have no `continue-on-error:` key, which would let the job pass with
/// the step failed, and no `shell:` key, which could run its block without
/// `bash -e`; and its command must have no `--skip`, and nothing but test
/// names after `--exact`. A key is looked for among the step's own keys
/// alone, so the Test job's advisory step, which carries
/// `continue-on-error: true` on purpose, is not read. The bootstrap step's
/// command must also pass `--nocapture`,
/// and its block print `cc --version` and `ld --version`, so that its log
/// shows the gate's report and the two tools it ran under (ADR 0060 §2,
/// §7). A step's command is its `run:` line or, after `run: |`, the block's
/// `cargo test` line. Both files are read as text, with CRLF line endings
/// too, as a Windows checkout may leave them.
#[test]
fn the_ci_step_names_every_clang_test() {
    const STEPS: [&str; 2] = [
        "- name: S1 builds the golden suite (Linux)",
        "- name: The bootstrap, S1 == S2 == S3 (Linux)",
    ];
    let path = root().join(".github").join("workflows").join("ci.yml");
    let ci =
        std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
    let lines: Vec<&str> = ci.lines().map(|l| l.trim_end_matches('\r')).collect();
    let indent = |l: &str| l.len() - l.trim_start().len();
    // Each step's names after `--exact`, in the order of `STEPS`.
    let mut named: Vec<(&str, Vec<&str>)> = Vec::new();
    for step in STEPS {
        let at = lines
            .iter()
            .position(|l| l.trim() == step)
            .unwrap_or_else(|| panic!("ci.yml has no step `{step}`"));
        let body: Vec<&str> = lines[at + 1..]
            .iter()
            .take_while(|l| l.trim().is_empty() || indent(l) > indent(lines[at]))
            .copied()
            .collect();
        // The step's own keys, at the indent of its `name:`: a neighbour's
        // keys, and the lines of its `env:` or its block, are not among them.
        let key_indent = indent(lines[at]) + 2;
        let keys: Vec<&str> = body
            .iter()
            .filter(|l| indent(l) == key_indent && !l.trim().is_empty())
            .filter(|l| !l.trim().starts_with('#'))
            .filter_map(|l| l.trim().split(':').next())
            .map(|k| k.trim().trim_matches(|c| c == '"' || c == '\''))
            .collect();
        for (key, why) in [
            (
                "continue-on-error",
                "which would let the job pass with the step failed",
            ),
            (
                "shell",
                "which could run its block without `bash -e`, and pass with its tests failed",
            ),
        ] {
            assert!(
                !keys.contains(&key),
                "the step `{step}` has a `{key}:` key, {why}"
            );
        }
        // The step's `env:`: the lines under that key, and only those.
        let env: Vec<&str> = body
            .iter()
            .position(|l| indent(l) == key_indent && l.trim() == "env:")
            .map(|e| {
                body[e + 1..]
                    .iter()
                    .take_while(|l| l.trim().is_empty() || indent(l) > key_indent)
                    .map(|l| l.trim())
                    .collect()
            })
            .unwrap_or_default();
        assert!(
            env.contains(&"NOVA_CLANG: clang-18"),
            "the step `{step}` does not set `NOVA_CLANG: clang-18` in its `env:`, so its tests \
             would run whatever `clang` comes first on `PATH`"
        );
        let run_at = body
            .iter()
            .position(|l| l.trim().starts_with("run:"))
            .unwrap_or_else(|| panic!("ci.yml's step `{step}` has no `run:` line"));
        let run_line = body[run_at]
            .trim()
            .strip_prefix("run:")
            .unwrap_or("")
            .trim();
        let run = if run_line == "|" {
            body[run_at + 1..]
                .iter()
                .take_while(|l| l.trim().is_empty() || indent(l) > indent(body[run_at]))
                .map(|l| l.trim())
                .find(|l| l.starts_with("cargo test"))
                .unwrap_or_else(|| {
                    panic!("ci.yml's step `{step}` has no `cargo test` line in its `run: |` block")
                })
        } else {
            run_line
        };
        let words: Vec<&str> = run.split_whitespace().collect();
        let exact = words
            .iter()
            .position(|w| *w == "--exact")
            .unwrap_or_else(|| panic!("the step `{step}`'s command has no `--exact`: {run}"));
        assert!(
            !words
                .iter()
                .any(|w| *w == "--skip" || w.starts_with("--skip=")),
            "the step `{step}`'s command has `--skip`, which can leave a test it names unrun: \
             {run}"
        );
        if let Some(flag) = words[exact + 1..].iter().find(|w| w.starts_with('-')) {
            panic!(
                "the step `{step}`'s command has `{flag}` after `--exact`, where only test names \
                 may follow: {run}"
            );
        }
        let names: Vec<&str> = words[exact + 1..]
            .iter()
            .take_while(|w| !w.starts_with('-'))
            .copied()
            .collect();
        assert!(!names.is_empty(), "the step `{step}` names no test: {run}");
        // `--test selfhost`, then `--`, then `--ignored`, before `--exact`.
        let test = words.windows(2).position(|w| w == ["--test", "selfhost"]);
        let dashes = words.iter().position(|w| *w == "--");
        let ignored = words.iter().position(|w| *w == "--ignored");
        assert!(
            matches!((test, dashes, ignored), (Some(t), Some(d), Some(i)) if t < d && d < i && i < exact),
            "the step `{step}`'s command does not run `--test selfhost -- --ignored` before \
             `--exact`: {run}"
        );
        // The step's job: the nearest line above it at a job's indent.
        let job = lines[..at]
            .iter()
            .rev()
            .find(|l| indent(l) == 2 && !l.trim().is_empty() && !l.trim().starts_with('#'))
            .map(|l| l.trim());
        assert_eq!(
            job,
            Some("selfhost:"),
            "the step `{step}` is not in the Selfhost job"
        );
        assert!(
            body.iter().any(|l| l.trim() == "NOVA_REQUIRE_CLANG: \"1\""),
            "the step `{step}` does not set `NOVA_REQUIRE_CLANG: \"1\"`"
        );
        assert!(
            body.iter().any(|l| l.trim() == "if: runner.os == 'Linux'"),
            "the step `{step}` does not carry `if: runner.os == 'Linux'`"
        );
        if step == STEPS[1] {
            assert!(
                words.contains(&"--nocapture"),
                "the step `{step}`'s command has no `--nocapture`, so its log would not \
                 show the gate's report: {run}"
            );
            for tool in ["cc --version", "ld --version"] {
                assert!(
                    body.iter().any(|l| l.trim() == tool),
                    "the step `{step}` does not print `{tool}`"
                );
            }
        }
        named.push((step, names));
    }

    // This file's top-level tests: each name, and its attributes.
    let mut tests: Vec<(&str, Vec<&str>)> = Vec::new();
    let mut attrs: Vec<&str> = Vec::new();
    for line in include_str!("selfhost.rs")
        .lines()
        .map(|l| l.trim_end_matches('\r'))
    {
        if line.starts_with("///") {
            continue;
        }
        if line.starts_with("#[") {
            attrs.push(line);
            continue;
        }
        if let Some(rest) = line.strip_prefix("fn ") {
            if attrs.contains(&"#[test]") {
                tests.push((rest.split('(').next().unwrap_or(rest), attrs.clone()));
            }
        }
        attrs.clear();
    }
    let mut names: Vec<&str> = Vec::new();
    for (step, on_step) in &named {
        for name in on_step {
            let Some((_, attrs)) = tests.iter().find(|(test, _)| test == name) else {
                panic!("the step `{step}` names `{name}`, which is no test in selfhost.rs");
            };
            assert!(
                attrs.iter().any(|a| a.starts_with("#[ignore")),
                "the step `{step}` names `{name}`, which selfhost.rs does not mark #[ignore]"
            );
            assert!(
                !names.contains(name),
                "`{name}` is named more than once on the steps"
            );
            names.push(name);
        }
    }
    let mut clang: Vec<&str> = tests
        .iter()
        .filter(|(_, attrs)| {
            attrs
                .iter()
                .any(|a| a.starts_with("#[ignore = \"needs clang"))
        })
        .map(|(name, _)| *name)
        .collect();
    names.sort_unstable();
    clang.sort_unstable();
    assert_eq!(
        names, clang,
        "the steps' names are not the tests selfhost.rs ignores as needing clang"
    );
}

/// The inputs of the probe set (spec
/// `docs/superpowers/specs/2026-11-19-phase-5-5b-the-driver-and-linking-design.md`
/// §6.3), each written into every case's directory: a path relative to it
/// and its text. `dir.nova` is a directory, made beside them, and a copy
/// of `examples/05-geometry`, given an error in its library's second
/// module, goes into the case that checks it.
const PROBE_INPUTS: &[(&str, &str)] = &[
    // E0001, with a help.
    (
        "unknown.nova",
        "fn main() {\n    let count = 3\n    println(\"${cuont}\")\n}\n",
    ),
    // E0002, its secondary label on an earlier line than its primary.
    (
        "dup.nova",
        "fn helper() -> Int { 1 }\n\nfn helper() -> Int { 2 }\n\nfn main() {\n    \
         println(\"${helper()}\")\n}\n",
    ),
    // E0010 on spans of several lines, the second's start on line 12.
    (
        "multiline.nova",
        "fn pick(b: Bool) -> Int {\n    if b {\n        \"yes\"\n    } else {\n        \
         \"no\"\n    }\n}\n\nfn main() {\n    let x: Int = if true {\n        1\n    } \
         else {\n        \"two\"\n    }\n    println(\"${x} ${pick(true)}\")\n}\n",
    ),
    // Tabs before the span: one column each.
    (
        "tabs.nova",
        "fn main() {\n\tlet x: Int = \"tab\"\n\t\tlet y: Bool = 1\n    println(\"${x} \
         ${y}\")\n}\n",
    ),
    // L0001 after CJK, an emoji and Thai: a column per character.
    (
        "wide.nova",
        "fn main() {\n    let s = \"世界🎉 สวัสดี\" ¤ 1\n    println(s)\n}\n",
    ),
    // L0001 on each character of a Thai name, combining marks among them.
    (
        "thai.nova",
        "fn main() {\n    let ชื่อ = \"สวัสดี 世界 🎉\"\n    let n: Int = \"สวัสดี 世界 🎉\"\n    \
         println(\"${ชื่อ} ${n}\")\n}\n",
    ),
    // E0021 alone: a warning, and `ok:`.
    (
        "warn.nova",
        "fn main() {\n    let v = 1\n    match v {\n        _ => println(\"a\")\n        \
         1 => println(\"b\")\n    }\n}\n",
    ),
    // Two errors, the second on line 10.
    (
        "two.nova",
        "fn main() {\n    let a: Int = true\n    println(\"${a}\")\n\n\n\n\n\n\n    \
         let b: String = 5\n    println(b)\n}\n",
    ),
    // Windows line endings: `\r\n` is one line break.
    (
        "crlf.nova",
        "fn main() {\r\n    let x: Int = \"crlf\"\r\n}\r\n",
    ),
    // A sibling's error: its locus names the path the loader joined.
    (
        "d/a.nova",
        "import b::{twice}\n\nfn main() {\n    println(\"${twice(2)}\")\n}\n",
    ),
    (
        "d/b.nova",
        "pub fn twice(n: Int) -> Int {\n    n * \"2\"\n}\n",
    ),
    // E0074 labelled in two files, its primary in the second it names.
    (
        "g/a.nova",
        "import b::{Shape}\n\nimpl Shape {\n    fn area(self) -> Int { 0 }\n}\n\nfn \
         main() {\n    println(\"${Shape { w: 1 }.area()}\")\n}\n",
    ),
    (
        "g/b.nova",
        "pub record Shape { pub w: Int }\n\nimpl Shape {\n    pub fn area(self) -> Int \
         { self.w }\n}\n",
    ),
    // E0074 labelled in the program and in std: `<std/strings>`'s locus.
    (
        "overlap.nova",
        "impl String {\n    fn len(self) -> Int { 0 }\n}\n\nfn main() {\n    \
         println(\"${\"ab\".len()}\")\n}\n",
    ),
    // A parse error.
    ("parse.nova", "fn main() {\n    let x = (1 + \n}\n"),
    // Clean.
    ("clean.nova", "fn main() {\n    println(\"clean\")\n}\n"),
    // Float `%`: `check` is clean, and `build --release` writes `frem` (6.3).
    (
        "frem.nova",
        "fn main() {\n    let a = 5.5\n    let b = 2.0\n    println(\"${a % b}\")\n}\n",
    ),
    // A package whose `main` uses `old`'s deprecated items: E0106, a
    // warning, each at its use, and `ok:` (6.3).
    (
        "depr/nova.toml",
        "[package]\nname = \"depr\"\nversion = \"0.1.0\"\nedition = \"2026\"\n",
    ),
    (
        "depr/src/main.nova",
        "import old::{old_add, Counter}\n\nfn main() {\n    let c = Counter { n: 1 }\n    \
         println(\"${old_add(1, 2)} ${c.incr().n}\")\n}\n",
    ),
    (
        "depr/src/old.nova",
        "@deprecated(\"use `add` instead\")\npub fn old_add(a: Int, b: Int) -> Int { a + b }\n\n\
         pub record Counter { pub n: Int }\n\nimpl Counter {\n    \
         @deprecated(\"use `bump` instead\")\n    pub fn incr(self) -> Counter { Counter { n: \
         self.n + 1 } }\n}\n",
    ),
    // A package whose manifest has a key N's manifest reader does not read.
    (
        "pkg/nova.toml",
        "[package]\nname = \"pkg\"\nversion = \"0.1.0\"\nedition = \"2026\"\nfrobnicate = \"1\"\n",
    ),
    (
        "pkg/src/main.nova",
        "fn main() {\n    println(\"pkg\")\n}\n",
    ),
];

/// A `cc` that writes its arguments, one a line, to `cc-args.txt` in its
/// working directory, then runs `cc` with them: a probe's `CC`, made
/// executable in every case's directory on Unix, so that `cc`'s command
/// line is left behind and compared.
#[cfg(unix)]
const CC_ARGS: &str = "#!/bin/sh\nprintf '%s\\n' \"$@\" > cc-args.txt\nexec cc \"$@\"\n";

/// What the copy of `examples/05-geometry` gets appended to its library's
/// `src/units.nova`: an error on its line 27, a 2-digit line.
const GEOMETRY_ERROR: &str = "\npub fn broken() -> Int { \"no\" }\n";

/// N's refusal to build on Windows (spec 5.5b §3.5).
const N_REFUSES_WINDOWS: &str = "Error: selfhost build links on Linux and macOS only\n";

/// N's usage lines (spec 5.5b §3.1).
const N_BUILD_USAGE: &str = "usage: selfhost build FILE [-o OUT] [--release] --std DIR\n";
const N_CHECK_USAGE: &str = "usage: selfhost check FILE --std DIR\n";

/// How a probe's two sides are compared.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Expect {
    /// Stdout, the exit code, N's stderr against S0's extracted
    /// ([`extracted_stderr`]), and what each left behind, byte for byte.
    Same,
    /// A usage error: both exit 2, print nothing on stdout and leave
    /// nothing; N prints this line. clap's text is not matched (§3.6).
    Usage(&'static str),
    /// N alone, on a case S0 answers otherwise by design: N exits with
    /// this code, prints nothing on stdout, leaves nothing, and prints this
    /// stderr. S0 is not run.
    Alone(i32, &'static str),
}

/// One case of the probe set: its name; S0's arguments, `None` where N
/// alone is run (no `--std` or no FILE, a manifest N does not read, std
/// missing from `--std`'s directory: S0 has no form of these); N's,
/// `--std DIR` added to them when `std` is set; the variables both sides
/// get, a value naming a file of the case's directory by its name there;
/// whether it builds, which N refuses on Windows; and how it is compared.
struct Probe {
    name: &'static str,
    s0: Option<&'static [&'static str]>,
    n: &'static [&'static str],
    std: bool,
    vars: &'static [(&'static str, ProbeVar)],
    links: bool,
    expect: Expect,
}

/// A variable's value for a probe: a file in the case's directory, by its
/// name there, absolute; or a value as it is.
#[derive(Clone, Copy)]
enum ProbeVar {
    InDir(&'static str),
    Text(&'static str),
}

/// What one side did on one probe: its stdout, stderr and exit code, and
/// the files it left in the case's directory, by their paths there with
/// `/` between their parts, and their bytes.
struct ProbeRun {
    stdout: Vec<u8>,
    stderr: String,
    code: Option<i32>,
    left: std::collections::BTreeMap<String, Vec<u8>>,
}

/// S0's stderr as N's is compared with it (spec 5.5b §4.3): the lines that
/// begin `error[`, `warning[`, `note[` or `help[`; the lines whose first
/// non-blank text is `┌─ `, re-indented to two spaces, a `\` of their path
/// read as `/` on `windows`; and, from the first line that begins `Error: `
/// on, every line as it is, anyhow's error and its causes. A diagnostic's
/// snippet, notes and help, and the blank lines between, are left out. A
/// message holding a line break would lose its second line here, and N's
/// stderr, which keeps it, would then differ.
fn extracted_stderr(stderr: &str, windows: bool) -> String {
    let lines: Vec<&str> = stderr.lines().collect();
    let tail = lines
        .iter()
        .position(|line| line.starts_with("Error: "))
        .unwrap_or(lines.len());
    let mut out = String::new();
    for line in &lines[..tail] {
        if ["error[", "warning[", "note[", "help["]
            .iter()
            .any(|head| line.starts_with(head))
        {
            out.push_str(line);
            out.push('\n');
        } else if let Some(locus) = line.trim_start().strip_prefix("┌─ ") {
            out.push_str("  ┌─ ");
            if windows {
                out.push_str(&locus.replace('\\', "/"));
            } else {
                out.push_str(locus);
            }
            out.push('\n');
        }
    }
    for line in &lines[tail..] {
        out.push_str(line);
        out.push('\n');
    }
    out
}

#[test]
fn the_extraction_keeps_the_headers_the_loci_and_the_error() {
    let s0 = "error[E0074]: method `len` is defined by multiple overlapping inherent impls\n    \
              ┌─ overlap.nova:1:6\n    │\n  1 │ impl String {\n    │      ^^^^^^ here\n    \
              │\n    ┌─ <std/strings>:193:6\n    │\n193 │ impl String {\n    │      ------ \
              `len` is also defined by std's impl\n\nwarning[E0021]: unreachable match arm\n  \
              ┌─ d\\w.nova:5:9\n  │\n  = help: remove the unreachable arm\n\n\
              Error: release build failed; generated LLVM IR left at x.nova.ll\n\nCaused by:\n    \
              no LLVM toolchain\n";
    let tail = "Error: release build failed; generated LLVM IR left at x.nova.ll\n\n\
                Caused by:\n    no LLVM toolchain\n";
    let head = "error[E0074]: method `len` is defined by multiple overlapping inherent impls\n  \
                ┌─ overlap.nova:1:6\n  ┌─ <std/strings>:193:6\nwarning[E0021]: unreachable \
                match arm\n";
    assert_eq!(
        extracted_stderr(s0, false),
        format!("{head}  ┌─ d\\w.nova:5:9\n{tail}")
    );
    assert_eq!(
        extracted_stderr(s0, true),
        format!("{head}  ┌─ d/w.nova:5:9\n{tail}")
    );
    assert_eq!(extracted_stderr("", false), "");
}

/// The probe cases N's `build` and `check` answer as S0 does with no
/// `clang` (spec 5.5b §6.3): `check`'s, `build --release`'s that stop
/// before `clang` runs or find none, and the usage errors.
const PROBES: &[Probe] = {
    use Expect::{Alone, Same, Usage};
    use ProbeVar::InDir;
    const NO_TOOL: &[(&str, ProbeVar)] = &[
        ("NOVA_CLANG", InDir("no-such-tool")),
        ("NOVA_LLC", InDir("no-such-tool")),
    ];
    const NO_TOOL_NO_RUNTIME: &[(&str, ProbeVar)] = &[
        ("NOVA_CLANG", InDir("no-such-tool")),
        ("NOVA_LLC", InDir("no-such-tool")),
        ("NOVA_RUNTIME_LIB", InDir("no-such-runtime.a")),
    ];
    const fn check(name: &'static str, args: &'static [&'static str]) -> Probe {
        Probe {
            name,
            s0: Some(args),
            n: args,
            std: true,
            vars: &[],
            links: false,
            expect: Same,
        }
    }
    const fn build(
        name: &'static str,
        args: &'static [&'static str],
        vars: &'static [(&'static str, ProbeVar)],
    ) -> Probe {
        Probe {
            name,
            s0: Some(args),
            n: args,
            std: true,
            vars,
            links: true,
            expect: Same,
        }
    }
    const fn usage(name: &'static str, args: &'static [&'static str], line: &'static str) -> Probe {
        Probe {
            name,
            s0: Some(args),
            n: args,
            std: true,
            vars: &[],
            links: false,
            expect: Usage(line),
        }
    }
    const fn alone(name: &'static str, n: &'static [&'static str], line: &'static str) -> Probe {
        Probe {
            name,
            s0: None,
            n,
            std: false,
            vars: &[],
            links: false,
            expect: Usage(line),
        }
    }
    // N alone, failing: `std` when N is given the tree's std, `links` for
    // `build`.
    const fn n_fails(
        name: &'static str,
        n: &'static [&'static str],
        std: bool,
        links: bool,
        expect: Expect,
    ) -> Probe {
        Probe {
            name,
            s0: None,
            n,
            std,
            vars: &[],
            links,
            expect,
        }
    }
    &[
        check(
            "check an unknown name, with a help",
            &["check", "unknown.nova"],
        ),
        check("check a secondary label first", &["check", "dup.nova"]),
        check("check spans of several lines", &["check", "multiline.nova"]),
        check("check after tabs", &["check", "tabs.nova"]),
        check(
            "check after CJK, an emoji and Thai",
            &["check", "wide.nova"],
        ),
        check("check Thai combining marks", &["check", "thai.nova"]),
        check("check a warning alone", &["check", "warn.nova"]),
        check("check two errors, a 2-digit line", &["check", "two.nova"]),
        check("check Windows line endings", &["check", "crlf.nova"]),
        check("check a sibling's error", &["check", "d/a.nova"]),
        check("check a sibling's error from ./", &["check", "./d/a.nova"]),
        check("check labels in two files", &["check", "g/a.nova"]),
        check("check a label in std", &["check", "overlap.nova"]),
        check(
            "check a path dependency's error",
            &["check", "05-geometry/src/main.nova"],
        ),
        check("check a parse error", &["check", "parse.nova"]),
        check("check a clean program", &["check", "clean.nova"]),
        check("check float %", &["check", "frem.nova"]),
        check("check a package's E0106", &["check", "depr/src/main.nova"]),
        check("check a missing FILE", &["check", "nope.nova"]),
        check("check a directory as FILE", &["check", "dir.nova"]),
        build(
            "build compile errors",
            &["build", "--release", "two.nova"],
            NO_TOOL,
        ),
        build(
            "build a missing FILE",
            &["build", "--release", "nope.nova"],
            NO_TOOL,
        ),
        build(
            "build a directory as FILE",
            &["build", "--release", "dir.nova"],
            NO_TOOL,
        ),
        build(
            "build into a missing directory",
            &["build", "--release", "clean.nova", "-o", "nodir/x"],
            NO_TOOL,
        ),
        build(
            "build with no clang",
            &["build", "--release", "clean.nova", "-o", "nc"],
            NO_TOOL,
        ),
        build(
            "build with no clang, the default name",
            &["build", "--release", "clean.nova"],
            NO_TOOL,
        ),
        build(
            "build with no clang, a warning",
            &["build", "--release", "warn.nova", "--output", "wn"],
            NO_TOOL,
        ),
        build(
            "build with no clang and no runtime",
            &["build", "--release", "clean.nova", "--output=nr"],
            NO_TOOL_NO_RUNTIME,
        ),
        build(
            "build float %",
            &["build", "--release", "frem.nova", "-o", "fr"],
            NO_TOOL,
        ),
        usage(
            "build an unknown option",
            &["build", "--release", "--bogus", "clean.nova"],
            N_BUILD_USAGE,
        ),
        usage(
            "build -o twice",
            &["build", "--release", "clean.nova", "-o", "a", "-o", "b"],
            N_BUILD_USAGE,
        ),
        usage(
            "build a second FILE",
            &["build", "--release", "clean.nova", "two.nova"],
            N_BUILD_USAGE,
        ),
        usage(
            "build --release=yes",
            &["build", "--release=yes", "clean.nova"],
            N_BUILD_USAGE,
        ),
        usage(
            "check an unknown option",
            &["check", "--bogus", "clean.nova"],
            N_CHECK_USAGE,
        ),
        usage(
            "check a second FILE",
            &["check", "clean.nova", "two.nova"],
            N_CHECK_USAGE,
        ),
        usage(
            "check -o",
            &["check", "clean.nova", "-o", "x"],
            N_CHECK_USAGE,
        ),
        usage(
            "build an empty FILE",
            &["build", "--release", ""],
            N_BUILD_USAGE,
        ),
        usage("check an empty FILE", &["check", ""], N_CHECK_USAGE),
        alone(
            "N builds without --std",
            &["build", "clean.nova", "--release"],
            N_BUILD_USAGE,
        ),
        alone(
            "N builds without FILE",
            &["build", "--release", "--std", "std"],
            N_BUILD_USAGE,
        ),
        alone(
            "N checks without --std",
            &["check", "clean.nova"],
            N_CHECK_USAGE,
        ),
        alone(
            "N checks without FILE",
            &["check", "--std", "std"],
            N_CHECK_USAGE,
        ),
        // N alone, failing, its lines pinned and not compared with S0's:
        // S0 has no form of either case. A manifest key N's reader does not
        // read, which S0 warns of as M0006 and goes on (a difference ADR
        // 0059 §7 records); and std missing from `--std`'s directory, which
        // S0 has built in. A relative `--std`, a directory under the case's
        // own, names the same path on every platform. On Windows each
        // `build` is N's refusal, as for every case that builds.
        n_fails(
            "N checks a manifest it does not read",
            &["check", "pkg/src/main.nova"],
            true,
            false,
            Alone(
                1,
                "Error: selfhost check cannot read pkg/src/main.nova: pkg/nova.toml: the key \
                 `package.frobnicate` is not read\n",
            ),
        ),
        n_fails(
            "N builds a manifest it does not read",
            &["build", "--release", "pkg/src/main.nova"],
            true,
            true,
            Alone(
                1,
                "Error: selfhost build cannot read pkg/src/main.nova: pkg/nova.toml: the key \
                 `package.frobnicate` is not read\n",
            ),
        ),
        n_fails(
            "N checks with no std",
            &["check", "clean.nova", "--std", "no-std"],
            false,
            false,
            Alone(
                2,
                "error: cannot read std's no-std/core/lib.nova: NotFound\n",
            ),
        ),
        n_fails(
            "N builds with no std",
            &["build", "--release", "clean.nova", "--std", "no-std"],
            false,
            true,
            Alone(
                2,
                "error: cannot read std's no-std/core/lib.nova: NotFound\n",
            ),
        ),
    ]
};

/// A fresh directory for probe `name` under `under`, holding
/// [`PROBE_INPUTS`], the directory `dir.nova` and, when `geometry`, the
/// copy of `examples/05-geometry` with [`GEOMETRY_ERROR`].
fn probe_dir(under: &Path, name: &str, geometry: bool) -> PathBuf {
    let dir = under.join(name.replace([' ', ',', '%', '.', '/', '\''], "-"));
    let _ = std::fs::remove_dir_all(&dir);
    for (path, text) in PROBE_INPUTS {
        let file = dir.join(path);
        std::fs::create_dir_all(file.parent().expect("a parent")).expect("a case's directory");
        std::fs::write(&file, text).expect("write a probe input");
    }
    std::fs::create_dir_all(dir.join("dir.nova")).expect("make dir.nova");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let script = dir.join("cc-args");
        std::fs::write(&script, CC_ARGS).expect("write cc-args");
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755))
            .expect("make cc-args executable");
    }
    if geometry {
        let from = root().join("examples").join("05-geometry");
        for rel in [
            "nova.toml",
            "src/main.nova",
            "shapes/nova.toml",
            "shapes/src/lib.nova",
            "shapes/src/units.nova",
        ] {
            let to = dir.join("05-geometry").join(rel);
            std::fs::create_dir_all(to.parent().expect("a parent")).expect("a directory");
            std::fs::copy(from.join(rel), &to).expect("copy examples/05-geometry");
        }
        let units = dir.join("05-geometry/shapes/src/units.nova");
        let mut text = std::fs::read_to_string(&units).expect("read units.nova");
        text.push_str(GEOMETRY_ERROR);
        std::fs::write(&units, text).expect("write units.nova");
    }
    dir
}

/// Every file under `dir`, by its path there with `/` between its parts.
fn files_under(dir: &Path) -> std::collections::BTreeSet<String> {
    fn walk(base: &Path, dir: &Path, out: &mut std::collections::BTreeSet<String>) {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };
        for entry in entries {
            let path = entry.expect("a directory entry").path();
            if path.is_dir() {
                walk(base, &path, out);
            } else {
                let rel = path.strip_prefix(base).expect("under the case's directory");
                out.insert(rel.to_string_lossy().replace('\\', "/"));
            }
        }
    }
    let mut out = std::collections::BTreeSet::new();
    walk(dir, dir, &mut out);
    out
}

/// `program` with `args` in `dir`, `NOVA_HOME` at `home`, `NO_COLOR=1` and
/// no backtrace on either side (CI sets `RUST_BACKTRACE=1`), with `vars`
/// set and `removed` unset: what it printed and its exit code, and what it
/// left in `dir` beside `before`, which is read and removed, so the other
/// side finds the directory as this one did.
#[allow(clippy::too_many_arguments)]
fn probe_side(
    program: &Path,
    args: &[String],
    dir: &Path,
    home: &Path,
    vars: &[(&str, std::ffi::OsString)],
    removed: &[&str],
    before: &std::collections::BTreeSet<String>,
) -> Result<ProbeRun, String> {
    let mut command = Command::new(program);
    command
        .current_dir(dir)
        .args(args)
        .env("NOVA_HOME", home)
        .env("NO_COLOR", "1")
        .env("RUST_BACKTRACE", "0")
        .env("RUST_LIB_BACKTRACE", "0")
        .stdin(Stdio::null());
    for (name, value) in vars {
        command.env(name, value);
    }
    for name in removed {
        command.env_remove(name);
    }
    let what = format!("{} {}", program.display(), args.join(" "));
    let out = output_within(&mut command, CHILD_LIMIT, &what)?;
    let mut left = std::collections::BTreeMap::new();
    for rel in files_under(dir).difference(before) {
        let path = dir.join(rel);
        left.insert(
            rel.clone(),
            std::fs::read(&path).expect("read a file left behind"),
        );
        std::fs::remove_file(&path).expect("remove a file left behind");
    }
    Ok(ProbeRun {
        stdout: out.stdout,
        stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
        code: out.status.code(),
        left,
    })
}

/// A side's run, for a report.
fn shown(side: &str, run: &ProbeRun) -> String {
    format!(
        "--- {side}: exit {:?}, left {:?}\n--- stdout ---\n{}--- stderr ---\n{}",
        run.code,
        run.left.keys().collect::<Vec<_>>(),
        String::from_utf8_lossy(&run.stdout),
        run.stderr
    )
}

/// Where `s0` and `n`, the two sides of one case, part, if they do, as
/// `expect` compares them (spec 5.5b §6.3): `None` when they agree.
fn probe_difference(expect: Expect, s0: &ProbeRun, n: &ProbeRun, windows: bool) -> Option<String> {
    match expect {
        Expect::Same => {
            let extracted = extracted_stderr(&s0.stderr, windows);
            if s0.code != n.code {
                return Some(format!("exit {:?} against S0's {:?}", n.code, s0.code));
            }
            if s0.stdout != n.stdout {
                return Some("stdout differs".to_string());
            }
            if extracted != n.stderr {
                return Some(format!(
                    "stderr differs from S0's extracted:\n--- S0, extracted ---\n{extracted}"
                ));
            }
            if s0.left.keys().ne(n.left.keys()) {
                return Some("the files left behind differ".to_string());
            }
            for (name, bytes) in &s0.left {
                if n.left[name] != *bytes {
                    return Some(format!("{name}, left behind, differs from S0's"));
                }
            }
            None
        }
        Expect::Usage(line) => {
            for (side, run) in [("S0", s0), ("N", n)] {
                if run.code != Some(2) || !run.stdout.is_empty() || !run.left.is_empty() {
                    return Some(format!(
                        "{side} is not a usage error: exit 2, nothing on stdout, nothing left"
                    ));
                }
            }
            (n.stderr != line).then(|| format!("N's stderr is not {line:?}"))
        }
        Expect::Alone(code, stderr) => {
            if n.code != Some(code) || !n.stdout.is_empty() || !n.left.is_empty() {
                return Some(format!(
                    "N did not exit {code} with nothing on stdout and nothing left"
                ));
            }
            (n.stderr != stderr).then(|| format!("N's stderr is not {stderr:?}"))
        }
    }
}

/// The variables of a probe in `dir`.
fn probe_vars(
    vars: &[(&'static str, ProbeVar)],
    dir: &Path,
) -> Vec<(&'static str, std::ffi::OsString)> {
    vars.iter()
        .map(|(name, value)| {
            let value = match value {
                ProbeVar::InDir(file) => dir.join(file).into_os_string(),
                ProbeVar::Text(text) => std::ffi::OsString::from(text),
            };
            (*name, value)
        })
        .collect()
}

/// Each of `probes`, four at a time, each in a fresh directory of its own
/// under `under`, N then S0, S0 only where the case names its arguments;
/// the failures, each with both sides' output. On Windows N refuses to
/// build, so a case that builds is N's refusal there alone: exit 1,
/// nothing on stdout and nothing left (spec 5.5b §3.5, §3.6), and S0 is
/// not run.
fn run_probes(probes: &[Probe], under: &Path, home: &Path, n: &Path) -> Vec<String> {
    let std_dir = root().join("std");
    let windows = cfg!(windows);
    let next = std::sync::atomic::AtomicUsize::new(0);
    let failures = std::sync::Mutex::new(Vec::<String>::new());
    std::thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                let Some(probe) = probes.get(i) else { break };
                let geometry = probe.n.iter().any(|a| a.starts_with("05-geometry"));
                let dir = probe_dir(under, probe.name, geometry);
                let before = files_under(&dir);
                let vars = probe_vars(probe.vars, &dir);
                let mut n_args: Vec<String> = probe.n.iter().map(|a| a.to_string()).collect();
                if probe.std {
                    n_args.push("--std".to_string());
                    n_args.push(std_dir.to_string_lossy().into_owned());
                }
                let result = (|| -> Result<Option<String>, String> {
                    let n_run = probe_side(n, &n_args, &dir, home, &vars, &[], &before)?;
                    if windows && probe.links {
                        let refused = n_run.code == Some(1)
                            && n_run.stdout.is_empty()
                            && n_run.stderr == N_REFUSES_WINDOWS
                            && n_run.left.is_empty();
                        return Ok((!refused)
                            .then(|| format!("N did not refuse Windows\n{}", shown("N", &n_run))));
                    }
                    let s0_run = match probe.s0 {
                        Some(args) => {
                            let args: Vec<String> = args.iter().map(|a| a.to_string()).collect();
                            probe_side(&nova(), &args, &dir, home, &vars, &[], &before)?
                        }
                        // N alone: what S0 would do is not asked; a usage
                        // error is compared with itself.
                        None => ProbeRun {
                            stdout: Vec::new(),
                            stderr: String::new(),
                            code: Some(2),
                            left: std::collections::BTreeMap::new(),
                        },
                    };
                    Ok(
                        probe_difference(probe.expect, &s0_run, &n_run, windows).map(|why| {
                            format!("{why}\n{}{}", shown("S0", &s0_run), shown("N", &n_run))
                        }),
                    )
                })();
                let failure = match result {
                    Ok(None) => None,
                    Ok(Some(why)) => Some(why),
                    Err(why) => Some(why),
                };
                if let Some(why) = failure {
                    failures.lock().unwrap().push(format!(
                        "{} (`{}`): {why}",
                        probe.name,
                        n_args.join(" ")
                    ));
                }
                let _ = std::fs::remove_dir_all(&dir);
            });
        }
    });
    failures.into_inner().unwrap()
}

/// N's `build` and `check` answer as S0's do (spec
/// `docs/superpowers/specs/2026-11-19-phase-5-5b-the-driver-and-linking-design.md`
/// §6.3, decision 8b), on the cases that need no `clang` ([`PROBES`]): on
/// each, S0 and N in one fixed directory, a fresh `NOVA_HOME`, `NO_COLOR=1`
/// and no backtrace, must print the same stdout, exit with the same code,
/// and leave the same files, byte for byte (the `.ll` with no `clang`),
/// and N's stderr must be S0's as §4.3 extracts it: each diagnostic's
/// header and loci, then anyhow's error. §3.6's exceptions, where they
/// apply: clap's usage text, against which N's own line is pinned (exit 2
/// and empty stdout compared); N without `--std` or FILE, run alone; N
/// alone on a manifest it does not read and on std missing from `--std`'s
/// directory, its exit code and lines pinned, as S0 warns M0006 there and
/// has std built in; Windows, where N refuses each `build` and S0's is not compared, and a
/// locus's `\` is read as `/`.
#[test]
fn n_build_and_check_answer_as_s0_does() {
    let n = selfhost();
    let under = fresh_dir("probe");
    let home = under.join("home");
    std::fs::create_dir_all(&home).expect("create $NOVA_HOME");
    let failures = run_probes(PROBES, &under, &home, n);
    let _ = std::fs::remove_dir_all(&under);
    assert!(
        failures.is_empty(),
        "{} of {} probes failed:\n\n{}",
        failures.len(),
        PROBES.len(),
        failures.join("\n\n")
    );
}

/// N's full `check`, with std, answers as S0's does on each `std_bodies_*`
/// case of `cases/check/` (6.3, ADR 0065 §7), the case copied alone into a
/// fresh directory and compared as [`n_build_and_check_answer_as_s0_does`]
/// compares its cases. The differential's dumps of these cases take the
/// shared path, so N's full check of them is seen here alone: without the
/// filter, N's `find_assoc_fns` and `find_trait_assoc_fns` give E0015
/// inside std on two of them.
#[test]
fn n_checks_stds_bodies_beside_a_programs_impls_as_s0_does() {
    let n = selfhost();
    let under = fresh_dir("std-bodies-check");
    let home = under.join("home");
    std::fs::create_dir_all(&home).expect("create $NOVA_HOME");
    let cases = root().join("crates/nova-cli/tests/selfhost/cases/check");
    let mut names: Vec<String> = std::fs::read_dir(&cases)
        .expect("read cases/check")
        .map(|entry| entry.expect("a directory entry").file_name())
        .map(|name| name.to_string_lossy().into_owned())
        .filter(|name| name.starts_with("std_bodies_") && name.ends_with(".nova"))
        .collect();
    names.sort();
    let std_dir = root().join("std").to_string_lossy().into_owned();
    let mut failures = Vec::new();
    for name in &names {
        let dir = under.join(name.trim_end_matches(".nova"));
        std::fs::create_dir_all(&dir).expect("create a case's directory");
        std::fs::copy(cases.join(name), dir.join(name)).expect("copy a case");
        let before = files_under(&dir);
        let s0_args = ["check".to_string(), name.clone()];
        let n_args = [&s0_args[..], &["--std".to_string(), std_dir.clone()]].concat();
        let result = probe_side(&nova(), &s0_args, &dir, &home, &[], &[], &before).and_then(|s0| {
            let n_run = probe_side(n, &n_args, &dir, &home, &[], &[], &before)?;
            Ok(probe_difference(Expect::Same, &s0, &n_run, cfg!(windows))
                .map(|why| format!("{why}\n{}{}", shown("S0", &s0), shown("N", &n_run))))
        });
        if let Some(why) = result.unwrap_or_else(Some) {
            failures.push(format!("{name}: {why}"));
        }
    }
    let _ = std::fs::remove_dir_all(&under);
    assert_eq!(names.len(), 14, "the std_bodies_ cases: {names:?}");
    assert!(
        failures.is_empty(),
        "{} of {} cases differ:\n\n{}",
        failures.len(),
        names.len(),
        failures.join("\n\n")
    );
}

/// The probe cases that run `clang`, the runtime and `cc` (spec 5.5b
/// §6.3), each with the runtime both sides link given as
/// `NOVA_RUNTIME_LIB` where it does not name its own: success, with `-o`
/// and with the default name from a relative FILE; a warning and success;
/// `clang` and `cc` that fail, `clang` with no runtime too, which S0 looks
/// for after `clang` has run; `cc` and the runtime missing; a text file as
/// the runtime, where `ld`'s lines are the same on both sides; and `cc`'s
/// command line, which [`CC_ARGS`] records, beside a binary that does not
/// show every flag (`-lpthread`, `-ldl` and `-lm` are part of glibc 2.34's
/// libc and of macOS's libSystem).
const CLANG_PROBES: &[Probe] = {
    use Expect::Same;
    use ProbeVar::{InDir, Text};
    const fn build(
        name: &'static str,
        args: &'static [&'static str],
        vars: &'static [(&'static str, ProbeVar)],
    ) -> Probe {
        Probe {
            name,
            s0: Some(args),
            n: args,
            std: true,
            vars,
            links: true,
            expect: Same,
        }
    }
    &[
        build(
            "built with -o",
            &["build", "--release", "clean.nova", "-o", "hi"],
            &[],
        ),
        build(
            "built with the default name",
            &["build", "--release", "clean.nova"],
            &[],
        ),
        build(
            "built with a warning",
            &["build", "--release", "warn.nova", "-o", "wn"],
            &[],
        ),
        build(
            "clang fails",
            &["build", "--release", "clean.nova", "-o", "cf"],
            &[("NOVA_CLANG", Text("false"))],
        ),
        // The runtime is looked for after `clang` has run, as S0 does:
        // `clang`'s failure is the one reported.
        build(
            "clang fails, and no runtime",
            &["build", "--release", "clean.nova", "-o", "cfr"],
            &[
                ("NOVA_CLANG", Text("false")),
                ("NOVA_RUNTIME_LIB", InDir("no-such-runtime.a")),
            ],
        ),
        build(
            "cc fails",
            &["build", "--release", "clean.nova", "-o", "ccf"],
            &[("CC", Text("false"))],
        ),
        build(
            "cc missing",
            &["build", "--release", "clean.nova", "-o", "ccm"],
            &[("CC", InDir("no-such-tool"))],
        ),
        build(
            "cc's command line",
            &["build", "--release", "warn.nova", "-o", "ca"],
            &[("CC", InDir("cc-args"))],
        ),
        build(
            "NOVA_RUNTIME_LIB missing",
            &["build", "--release", "clean.nova", "-o", "rm"],
            &[("NOVA_RUNTIME_LIB", InDir("no-such-runtime.a"))],
        ),
        build(
            "NOVA_RUNTIME_LIB a text file",
            &["build", "--release", "clean.nova", "-o", "rt"],
            &[("NOVA_RUNTIME_LIB", InDir("clean.nova"))],
        ),
    ]
};

/// S0's words when no runtime is found beside it (`beside_exe`), as
/// written there, for an executable at `exe`.
fn no_runtime_words(exe: &Path) -> String {
    format!(
        "could not find the Nova runtime library (libnova_runtime.a) near {}, and this nova \
         does not carry one. Install nova with the release profile, which is `cargo \
         install`'s default, or build it with NOVA_EMBED_RUNTIME=1; in a checkout, `cargo \
         build -p nova-runtime` puts the library beside it. NOVA_RUNTIME_LIB can also name \
         one.",
        exe.display()
    )
}

/// N's `build` answers as S0's does where `clang` runs (spec 5.5b §6.3):
/// [`CLANG_PROBES`] compared as [`n_build_and_check_answer_as_s0_does`]
/// compares its cases, the binaries left behind byte for byte, and no
/// `.ll` or `.o` beside a binary built; then, on N alone, no runtime (N
/// copied alone into a fixed directory, `NOVA_RUNTIME_LIB` unset), against
/// `beside_exe`'s words as written there, since CI's S0 carries a runtime,
/// with N's own path (§3.6); and N's `build` without `--release`, which
/// builds as with it (decision 6), the same binary for the same name. It
/// needs `clang`, as [`s1_builds_the_golden_suite`] does, and runs in the
/// same CI step. A binary built here also shows the golden harness
/// refusing a wrong standard output and a different binary.
#[test]
#[ignore = "needs clang; the Selfhost job's Linux step runs it"]
fn n_build_answers_as_s0_does_with_clang() {
    let required = std::env::var("NOVA_REQUIRE_CLANG").as_deref() == Ok("1");
    let clang = std::env::var("NOVA_CLANG").unwrap_or_else(|_| "clang".to_string());
    if Command::new(&clang).arg("--version").output().is_err() {
        assert!(
            !required,
            "NOVA_REQUIRE_CLANG=1, but `{clang} --version` does not run"
        );
        eprintln!("n build probes: not run (no clang)");
        return;
    }
    let n = selfhost();
    let runtime = golden_runtime();
    let under = fresh_dir("probe-clang");
    let home = under.join("home");
    std::fs::create_dir_all(&home).expect("create $NOVA_HOME");
    // The runtime, where a case does not name its own.
    let runtime_var = [("NOVA_RUNTIME_LIB", runtime.clone().into_os_string())];
    let std_dir = root().join("std").to_string_lossy().into_owned();
    let mut failures = Vec::new();
    // Every case counts once as it runs, so the report's "N of M" is out
    // of the cases that ran.
    let mut ran = 0;
    for probe in CLANG_PROBES {
        ran += 1;
        let dir = probe_dir(&under, probe.name, false);
        let before = files_under(&dir);
        let mut vars = probe_vars(probe.vars, &dir);
        if !vars.iter().any(|(name, _)| *name == "NOVA_RUNTIME_LIB") {
            vars.extend(runtime_var.iter().cloned());
        }
        let mut n_args: Vec<String> = probe.n.iter().map(|a| a.to_string()).collect();
        n_args.extend(["--std".to_string(), std_dir.clone()]);
        let s0_args: Vec<String> = probe.s0.unwrap().iter().map(|a| a.to_string()).collect();
        let s0_run = probe_side(&nova(), &s0_args, &dir, &home, &vars, &[], &before)
            .unwrap_or_else(|e| panic!("{e}"));
        let n_run = probe_side(n, &n_args, &dir, &home, &vars, &[], &before)
            .unwrap_or_else(|e| panic!("{e}"));
        let mut why = probe_difference(probe.expect, &s0_run, &n_run, false);
        if why.is_none() && n_run.code == Some(0) {
            let intermediates: Vec<&String> = n_run
                .left
                .keys()
                .filter(|f| f.ends_with(".nova.ll") || f.ends_with(".nova.o"))
                .collect();
            if !intermediates.is_empty() {
                why = Some("a build left its .ll or its object".to_string());
            }
        }
        if let Some(why) = why {
            failures.push(format!(
                "{} (`{}`): {why}\n{}{}",
                probe.name,
                n_args.join(" "),
                shown("S0", &s0_run),
                shown("N", &n_run)
            ));
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    // No runtime: N alone, copied into a fixed directory with none near it.
    ran += 1;
    let alone = fresh_dir("alone");
    let exe = alone.join(format!("selfhost{EXE_SUFFIX}"));
    std::fs::copy(n, &exe).expect("copy N alone");
    for dir in exe.ancestors().skip(1).take(3) {
        assert!(
            !dir.join("libnova_runtime.a").exists(),
            "{} holds a runtime",
            dir.display()
        );
    }
    let dir = probe_dir(&under, "no runtime", false);
    let before = files_under(&dir);
    let args: Vec<String> = [
        "build",
        "clean.nova",
        "-o",
        "nr",
        "--release",
        "--std",
        &std_dir,
    ]
    .iter()
    .map(|a| a.to_string())
    .collect();
    let run = probe_side(
        &exe,
        &args,
        &dir,
        &home,
        &[],
        &["NOVA_RUNTIME_LIB"],
        &before,
    )
    .unwrap_or_else(|e| panic!("{e}"));
    let want = format!(
        "Error: release build failed; generated LLVM IR left at nr.nova.ll\n\nCaused by:\n    \
         {}\n",
        no_runtime_words(&exe)
    );
    if run.code != Some(1)
        || !run.stdout.is_empty()
        || run.stderr != want
        || run.left.keys().ne(["nr.nova.ll"].iter())
    {
        failures.push(format!(
            "no runtime: not S0's words with N's path\n--- want ---\n{want}{}",
            shown("N", &run)
        ));
    }

    // A runtime two directories up: N looks for it in its own directory,
    // the parent and the grandparent, as S0's `beside_exe` does (spec
    // §3.3), so a copy of N in `up/bin` finds the one beside `up`.
    ran += 1;
    let deep = alone.join("up").join("bin");
    std::fs::create_dir_all(&deep).expect("make up/bin");
    let deep_exe = deep.join(format!("selfhost{EXE_SUFFIX}"));
    std::fs::copy(n, &deep_exe).expect("copy N into up/bin");
    std::fs::copy(&runtime, alone.join("libnova_runtime.a")).expect("copy the runtime");
    let dir = probe_dir(&under, "a runtime two directories up", false);
    let before = files_under(&dir);
    let args: Vec<String> = [
        "build",
        "clean.nova",
        "-o",
        "up",
        "--release",
        "--std",
        &std_dir,
    ]
    .iter()
    .map(|a| a.to_string())
    .collect();
    let run = probe_side(
        &deep_exe,
        &args,
        &dir,
        &home,
        &[],
        &["NOVA_RUNTIME_LIB"],
        &before,
    )
    .unwrap_or_else(|e| panic!("{e}"));
    if run.code != Some(0) || run.stdout != b"built up\n" || run.left.keys().ne(["up"].iter()) {
        failures.push(format!(
            "a runtime two directories up: not found\n{}",
            shown("N", &run)
        ));
    }
    let _ = std::fs::remove_dir_all(&dir);
    let _ = std::fs::remove_dir_all(&alone);
    let _ = std::fs::remove_dir_all(&dir);

    // Without `--release`, as with it (decision 6); and the golden
    // harness, on a binary built here, refuses a wrong standard output and
    // a different binary.
    ran += 1;
    let dir = probe_dir(&under, "without release", false);
    let before = files_under(&dir);
    let mut runs = Vec::new();
    for release in [true, false] {
        let mut args: Vec<String> = ["build", "clean.nova", "-o", "hi", "--std", &std_dir]
            .iter()
            .map(|a| a.to_string())
            .collect();
        if release {
            args.push("--release".to_string());
        }
        runs.push(
            probe_side(n, &args, &dir, &home, &runtime_var, &[], &before)
                .unwrap_or_else(|e| panic!("{e}")),
        );
    }
    if runs[0].code != Some(0) || runs[0].stdout != runs[1].stdout || runs[0].left != runs[1].left {
        failures.push(format!(
            "without --release: not as with it\n{}{}",
            shown("N --release", &runs[0]),
            shown("N", &runs[1])
        ));
    } else {
        let hi = dir.join(format!("hi{EXE_SUFFIX}"));
        let other = dir.join("other");
        std::fs::write(&hi, &runs[0].left["hi"]).expect("write the binary back");
        let mut bytes = runs[0].left["hi"].clone();
        let last = bytes.len() - 1;
        bytes[last] ^= 1;
        std::fs::write(&other, &bytes).expect("write a binary one byte off");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&hi, std::fs::Permissions::from_mode(0o755))
                .expect("make the binary executable");
        }
        let tmp = dir.join("tmp");
        std::fs::create_dir_all(&tmp).expect("a temporary directory");
        // `clean.nova` prints `clean`: `arrays`'s `.stdout` is another
        // text, and `fs_already_exists`'s holds `cleaned`, which a check
        // looser than equality could take.
        for name in ["arrays", "fs_already_exists"] {
            ran += 1;
            match run_golden(name, &hi, &tmp) {
                Err(why) if why.starts_with("standard output differs") => {}
                other => failures.push(format!(
                    "the golden harness took a wrong standard output for {name}: {other:?}"
                )),
            }
        }
        ran += 1;
        if same_binaries(("S0", hi.as_path()), ("S1", hi.as_path())).is_err()
            || !same_binaries(("S0", hi.as_path()), ("S1", other.as_path()))
                .is_err_and(|why| why.ends_with(&format!("first at offset {last}")))
        {
            failures.push("the golden harness took a different binary".to_string());
        }
    }
    let _ = std::fs::remove_dir_all(&under);
    assert!(
        failures.is_empty(),
        "{} of {ran} clang cases failed:\n\n{}",
        failures.len(),
        failures.join("\n\n")
    );
}

/// N's `.ll` from stage `b`, the same byte for byte as stage `a`'s, each
/// given by the stage's name and the file's path; or where they first
/// differ (spec
/// `docs/superpowers/specs/2026-11-22-phase-5-6a-the-bootstrap-gate-design.md`
/// §4): each `.ll` is read as one root's MIR part, `(Mir bootstrap)`, then
/// `(Ll ok)`, then the `.ll`, which [`first_difference`] walks as it walks
/// a root's `.ll` in the MIR dump, so the report names the line of the
/// `.ll`, its `define` and its block, both lines, and the `diff` of the two
/// files, which are kept.
fn ll_difference(a: (&str, &Path), b: (&str, &Path)) -> Result<(), String> {
    let ((a_name, a_path), (b_name, b_path)) = (a, b);
    let read = |path: &Path| {
        std::fs::read(path).map_err(|e| format!("cannot read {}: {e}", path.display()))
    };
    let part = |ll: Vec<u8>| {
        let mut part = b"== selfhost/src/main.nova\n(Mir bootstrap)\n(Ll ok)\n".to_vec();
        part.extend(ll);
        part
    };
    let (a_ll, b_ll) = (read(a_path)?, read(b_path)?);
    // The line of the first differing byte, for a place the walk cannot
    // give: a line of one `.ll` that starts `== `, where the other ends.
    let line = 1 + a_ll
        .iter()
        .zip(&b_ll)
        .take_while(|(x, y)| x == y)
        .filter(|(x, _)| **x == b'\n')
        .count();
    let Some(m) = first_difference(&part(a_ll), &part(b_ll)) else {
        return Ok(());
    };
    let at = m.place.unwrap_or_else(|| format!("line {line} of its .ll"));
    let shown = |s: Option<String>| s.unwrap_or_else(|| "(nothing: the .ll ended)".to_string());
    Err(format!(
        "N's .ll from {b_name} differs from {a_name}'s at {at}\n  {a_name}: {}\n  {b_name}: {}\n\
         both kept: diff {} {}",
        shown(m.s0),
        shown(m.n),
        a_path.display(),
        b_path.display()
    ))
}

/// Stage `stage`'s binary under the bootstrap's directory `dir`:
/// `s1/selfhost` for S1. One basename for every stage, since the `.ll`'s
/// name is in the binary (its `STT_FILE`).
fn stage_binary(dir: &Path, stage: &str) -> PathBuf {
    dir.join(stage.to_lowercase()).join("selfhost")
}

/// N's `.ll` from stage `stage`'s front-end-only run under the bootstrap's
/// directory `dir`: `ll-s0/selfhost.nova.ll` for S0.
fn stage_ll(dir: &Path, stage: &str) -> PathBuf {
    dir.join(format!("ll-{}", stage.to_lowercase()))
        .join("selfhost.nova.ll")
}

/// The bootstrap's comparisons on the stages' files under `dir`, every one
/// run, in order (spec
/// `docs/superpowers/specs/2026-11-22-phase-5-6a-the-bootstrap-gate-design.md`
/// §3.4): N's `.ll` from S1, then from S2, against S0's
/// ([`ll_difference`]); then S2's binary against S1's, and S3's against
/// S2's ([`same_binaries`]); and each one's report that fails, in that
/// order. N's `.ll` comes first: equal `.ll`s and differing binaries point
/// at the toolchain or the link, differing `.ll`s at the front end.
fn bootstrap_failures(dir: &Path) -> Vec<String> {
    let mut failures = Vec::new();
    for (a, b) in [("S0", "S1"), ("S0", "S2")] {
        let (a_ll, b_ll) = (stage_ll(dir, a), stage_ll(dir, b));
        if let Err(why) = ll_difference((a, a_ll.as_path()), (b, b_ll.as_path())) {
            failures.push(why);
        }
    }
    for (a, b) in [("S1", "S2"), ("S2", "S3")] {
        let (a_exe, b_exe) = (stage_binary(dir, a), stage_binary(dir, b));
        if let Err(why) = same_binaries((a, a_exe.as_path()), (b, b_exe.as_path())) {
            failures.push(why);
        }
    }
    failures
}

/// The bootstrap gate (spec
/// `docs/superpowers/specs/2026-11-22-phase-5-6a-the-bootstrap-gate-design.md`
/// §3, §4; ADR 0060): S0's `nova build --release` builds N
/// (`selfhost/src/main.nova`, in place) into S1, then S1's own `build`
/// builds N into S2, then S2's builds it into S3, strictly in order, each
/// into a directory of its own with one `-o` basename, `selfhost`, so one
/// `selfhost.nova.ll`. Beside each build, and only there, its builder makes
/// N's `.ll` in a front-end-only run: the same command into a directory of
/// its own, with `NOVA_CLANG`, and `NOVA_LLC`, which only S0 reads, a file
/// that is not there, so it exits 1 and leaves the `.ll` that a build that
/// succeeds removes. S1's build has a fresh `NOVA_HOME`, where S0 unpacks
/// the runtime it carries, and S2's and S3's link the runtime S1 linked
/// ([`runtime_in`]): one archive for all three. Every run has a caller's
/// `CC` removed, which both drivers would link with, so every stage links
/// with `cc`, the link driver the step's `cc --version` names (ADR 0060
/// §2). Then N's `.ll` from S1 and
/// from S2 must equal S0's, and S2 must equal S1 and S3 equal S2, byte for
/// byte ([`bootstrap_failures`]); the test fails with each comparison that
/// fails. A stage that fails stops
/// the chain. When S0 carries a runtime (`nova version` prints `runtime:
/// embedded`, as CI's does) and `NOVA_RUNTIME_LIB` is not set, the runtime
/// handed to S2 and S3 must also be the one S0 unpacked under `home/`, not
/// one beside S0, which would let all three stages agree on another archive
/// than CI's. On success it prints the sizes, `clang`'s version, the
/// runtime and each stage's time, and removes its directory; on a failure
/// the directory is kept.
///
/// It needs `clang`, as [`s1_builds_the_golden_suite`] does: without one it
/// says so and passes, but under `NOVA_REQUIRE_CLANG=1` it fails. CI's
/// Selfhost job runs it on its Linux leg, in a step of its own after the
/// golden step.
#[test]
#[ignore = "needs clang; the Selfhost job's Linux step runs it"]
fn the_bootstrap_holds_s1_s2_s3() {
    let required = std::env::var("NOVA_REQUIRE_CLANG").as_deref() == Ok("1");
    let clang = std::env::var("NOVA_CLANG").unwrap_or_else(|_| "clang".to_string());
    let Ok(probe) = Command::new(&clang).arg("--version").output() else {
        assert!(
            !required,
            "NOVA_REQUIRE_CLANG=1, but `{clang} --version` does not run"
        );
        eprintln!("bootstrap: not run (no clang)");
        return;
    };
    let version = String::from_utf8_lossy(&probe.stdout)
        .lines()
        .next()
        .unwrap_or("")
        .trim()
        .to_string();
    let started = Instant::now();
    let dir = fresh_dir("bootstrap");
    for sub in [
        "s1", "s2", "s3", "ll-s0", "ll-s1", "ll-s2", "home", "home-ll",
    ] {
        std::fs::create_dir_all(dir.join(sub)).expect("create a stage's directory");
    }
    let home = dir.join("home");
    let home_ll = dir.join("home-ll");
    let missing = dir.join("no-such-tool");
    let source = root().join("selfhost").join("src").join("main.nova");
    let std_dir = root().join("std");
    // A build of N by `builder` into `out`, in S0's words for the first
    // stage, in N's for the others, as a printable line and a command,
    // without a caller's `CC`, so that it links with `cc`.
    let command = |builder: &Path, n_side: bool, out: &Path| {
        let mut args: Vec<String> = Vec::new();
        if n_side {
            args.extend(["build".to_string(), source.display().to_string()]);
            args.extend(["-o".to_string(), out.display().to_string()]);
            args.extend(["--release".to_string(), "--std".to_string()]);
            args.push(std_dir.display().to_string());
        } else {
            args.extend(["build".to_string(), "--release".to_string()]);
            args.push(source.display().to_string());
            args.extend(["-o".to_string(), out.display().to_string()]);
        }
        let line = format!("{} {}", builder.display(), args.join(" "));
        let mut command = Command::new(builder);
        command
            .args(&args)
            .current_dir(&dir)
            .env("NOVA_CLANG", &clang)
            .env_remove("CC")
            .env("NO_COLOR", "1")
            .env("RUST_BACKTRACE", "0")
            .env("RUST_LIB_BACKTRACE", "0")
            .stdin(Stdio::null());
        (line, command)
    };
    // What a run did, and how long it took.
    let timed = |mut command: Command, what: &str| {
        let start = Instant::now();
        let out = output_within(&mut command, CHILD_LIMIT, what);
        (out, start.elapsed())
    };

    let stages = [("S1", "S0"), ("S2", "S1"), ("S3", "S2")];
    let mut builder = nova();
    let mut runtime: Option<PathBuf> = None;
    let mut times = Vec::new();
    for (k, (stage, by)) in stages.into_iter().enumerate() {
        let n_side = k > 0;
        let out = stage_binary(&dir, stage);
        let ll = stage_ll(&dir, by);
        let (build_line, mut build) = command(&builder, n_side, &out);
        let (ll_line, mut front) = command(&builder, n_side, &ll.with_file_name("selfhost"));
        build.env("NOVA_HOME", &home);
        front
            .env("NOVA_HOME", &home_ll)
            .env("NOVA_CLANG", &missing)
            .env("NOVA_LLC", &missing);
        if let Some(runtime) = &runtime {
            build.env("NOVA_RUNTIME_LIB", runtime);
            front.env("NOVA_RUNTIME_LIB", runtime);
        }
        let ((built, build_time), (fronted, front_time)) = std::thread::scope(|s| {
            let fronted = s.spawn(|| timed(front, &format!("{by}'s front-end run")));
            let built = timed(build, &format!("{stage}'s build by {by}"));
            (built, fronted.join().expect("the front-end run's thread"))
        });
        let mut why = Vec::new();
        match built {
            Ok(o) if o.status.success() => {
                let want = format!("built {}\n", out.display());
                if o.stdout != want.as_bytes() {
                    why.push(format!(
                        "{stage}'s build by {by} printed {:?}, not {want:?}\n  {build_line}",
                        String::from_utf8_lossy(&o.stdout)
                    ));
                }
            }
            Ok(o) => why.push(format!(
                "{stage}'s build by {by} failed ({})\n  {build_line}{}",
                o.status,
                quoted_stderr(&String::from_utf8_lossy(&o.stderr))
            )),
            Err(e) => why.push(format!("{e}\n  {build_line}")),
        }
        match fronted {
            Ok(o) if o.status.code() == Some(1) && ll.is_file() => {}
            Ok(o) => why.push(format!(
                "{by}'s front-end run, `NOVA_CLANG` a file that is not there, ended ({}) and \
                 {} {}, where it must exit 1 and leave it\n  {ll_line}{}",
                o.status,
                if ll.is_file() {
                    "left"
                } else {
                    "did not leave"
                },
                ll.display(),
                quoted_stderr(&String::from_utf8_lossy(&o.stderr))
            )),
            Err(e) => why.push(format!("{e}\n  {ll_line}")),
        }
        assert!(
            why.is_empty(),
            "the bootstrap stopped at {stage}; no later stage was built:\n\n{}\n\nkept: {}",
            why.join("\n\n"),
            dir.display()
        );
        if runtime.is_none() {
            runtime = Some(runtime_in(&home));
        }
        times.push((stage, by, build_time, front_time));
        builder = out;
    }

    let compared = Instant::now();
    let failures = bootstrap_failures(&dir);
    let compared = compared.elapsed();
    assert!(
        failures.is_empty(),
        "the bootstrap does not hold: {} of 4 comparisons failed:\n\n{}\n\nkept: {}",
        failures.len(),
        failures.join("\n\n"),
        dir.display()
    );
    // S0 links the runtime it carries, unpacked into `home`, unless
    // `NOVA_RUNTIME_LIB` names another: S2's and S3's must then be that one.
    let about = output_within(
        Command::new(nova()).arg("version"),
        CHILD_LIMIT,
        "nova version",
    )
    .unwrap_or_else(|e| panic!("{e}"));
    let carried = String::from_utf8_lossy(&about.stdout)
        .lines()
        .any(|l| l == "runtime: embedded");
    if carried && std::env::var_os("NOVA_RUNTIME_LIB").is_none() {
        let unpacked = home.join("runtime");
        assert!(
            runtime.as_deref().is_some_and(|r| r.starts_with(&unpacked)),
            "S2 and S3 linked {}, not the runtime S0 carries, unpacked under {}\n\nkept: {}",
            runtime.as_deref().unwrap_or(Path::new("")).display(),
            unpacked.display(),
            dir.display()
        );
    }
    let size = |path: PathBuf| std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);
    println!(
        "bootstrap: S1 == S2 == S3, {} bytes each; N's .ll the same from S0, S1 and S2, {} bytes",
        size(stage_binary(&dir, "S1")),
        size(stage_ll(&dir, "S0"))
    );
    println!("bootstrap: {version}");
    println!(
        "bootstrap: runtime {}",
        runtime.as_deref().unwrap_or(Path::new("")).display()
    );
    for (stage, by, build_time, front_time) in &times {
        println!(
            "bootstrap: {stage} by {by} {:.2} s, {by}'s .ll beside it {:.2} s",
            build_time.as_secs_f64(),
            front_time.as_secs_f64()
        );
    }
    println!(
        "bootstrap: compared in {:.2} s; {:.2} s in all",
        compared.as_secs_f64(),
        started.elapsed().as_secs_f64()
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// The bootstrap's two reports (spec
/// `docs/superpowers/specs/2026-11-22-phase-5-6a-the-bootstrap-gate-design.md`
/// §4, §7), on short texts, with no `clang`: [`ll_difference`] names the
/// stage, the line of the `.ll`, its `define` and block, both lines and
/// the `diff` of the two files kept, on a difference in a block, on a
/// `define` line, outside any `define`, where one `.ll` ends first, and
/// where the other goes on with a line that starts `== `, which only the
/// fallback place names; [`same_binaries`] names both stages, both sizes
/// and the first differing offset, and keeps the golden test's words for
/// S0 and S1; each names a file it cannot read. And
/// [`bootstrap_failures`] runs all four comparisons, in order, on files
/// laid out as the gate lays them out: with one file made to differ, its
/// comparisons fail, and no other, so none is skipped, loosened or made
/// against the wrong stage.
#[test]
fn the_bootstrap_reports_name_the_stage() {
    let dir = fresh_dir("bootstrap-report");
    let s0 = [
        "; LLVM IR emitted by the Nova compiler (release backend).",
        "",
        "declare void @llvm.trap()",
        "",
        "define i64 @\"g.1\"() {",
        "entry:",
        "  %t0.slot = alloca i64",
        "  br label %bb0",
        "bb0:",
        "  store i64 7, ptr %t0.slot",
        "  ret i64 7",
        "}",
        "",
    ]
    .join("\n");
    let a = dir.join("ll-s0.ll");
    std::fs::write(&a, &s0).expect("write S0's .ll");
    let b = dir.join("ll-s2.ll");
    std::fs::write(&b, &s0).expect("write S2's .ll");
    assert_eq!(
        ll_difference(("S0", a.as_path()), ("S2", b.as_path())),
        Ok(())
    );
    let kept = format!("both kept: diff {} {}", a.display(), b.display());
    for (from, to, at, s0_line, s2_line) in [
        (
            "  store i64 7",
            "  store i64 8",
            "line 10 of its .ll, define \"g.1\", block bb0",
            "  store i64 7, ptr %t0.slot",
            "  store i64 8, ptr %t0.slot",
        ),
        (
            "@\"g.1\"() {",
            "@\"g.2\"() {",
            "line 5 of its .ll, define \"g.1\"",
            "define i64 @\"g.1\"() {",
            "define i64 @\"g.2\"() {",
        ),
        (
            "@llvm.trap()",
            "@llvm.debugtrap()",
            "line 3 of its .ll, outside any define",
            "declare void @llvm.trap()",
            "declare void @llvm.debugtrap()",
        ),
        (
            "  ret i64 7\n}\n",
            "",
            "line 11 of its .ll, define \"g.1\", block bb0",
            "  ret i64 7",
            "(nothing: the .ll ended)",
        ),
        (
            "}\n",
            "}\n== x\n",
            "line 13 of its .ll",
            "(nothing: the .ll ended)",
            "== x",
        ),
    ] {
        std::fs::write(&b, s0.replace(from, to)).expect("write S2's .ll");
        assert_eq!(
            ll_difference(("S0", a.as_path()), ("S2", b.as_path())),
            Err(format!(
                "N's .ll from S2 differs from S0's at {at}\n  S0: {s0_line}\n  S2: {s2_line}\n{kept}"
            )),
            "{from:?}"
        );
    }

    let one = dir.join("one");
    let other = dir.join("other");
    std::fs::write(&one, b"\x7fELF\x02\x01\x01\x00").expect("write a binary");
    std::fs::write(&other, b"\x7fELF\x02\x01\x01\x01").expect("write a binary");
    assert_eq!(
        same_binaries(("S1", one.as_path()), ("S2", one.as_path())),
        Ok(())
    );
    assert_eq!(
        same_binaries(("S2", one.as_path()), ("S3", other.as_path())),
        Err("S3's binary differs from S2's: 8 bytes against S2's 8, first at offset 7".to_string())
    );
    std::fs::write(&other, b"\x7fELF\x02").expect("write a shorter binary");
    assert_eq!(
        same_binaries(("S0", one.as_path()), ("S1", other.as_path())),
        Err("S1's binary differs from S0's: 5 bytes against S0's 8, first at offset 5".to_string())
    );
    let missing = dir.join("no-such-file");
    let unread = format!("cannot read {}: ", missing.display());
    assert!(
        ll_difference(("S0", a.as_path()), ("S1", missing.as_path()))
            .is_err_and(|why| why.starts_with(&unread)),
        "{unread}"
    );
    assert!(
        same_binaries(("S1", one.as_path()), ("S2", missing.as_path()))
            .is_err_and(|why| why.starts_with(&unread)),
        "{unread}"
    );

    // The four comparisons, each run, in order, on the stages' files: one
    // file made to differ at a time, its comparisons fail and no other.
    let stages = dir.join("stages");
    let lay_out = || {
        for stage in ["S0", "S1", "S2"] {
            let ll = stage_ll(&stages, stage);
            std::fs::create_dir_all(ll.parent().expect("a directory")).expect("make ll-sN");
            std::fs::write(&ll, &s0).expect("write a stage's .ll");
        }
        for stage in ["S1", "S2", "S3"] {
            let exe = stage_binary(&stages, stage);
            std::fs::create_dir_all(exe.parent().expect("a directory")).expect("make sN");
            std::fs::write(&exe, b"\x7fELF\x02\x01\x01\x00").expect("write a stage's binary");
        }
    };
    lay_out();
    assert_eq!(bootstrap_failures(&stages), Vec::<String>::new());
    let ll_from = |stage: &str| {
        format!(
            "N's .ll from {stage} differs from S0's at line 10 of its .ll, define \"g.1\", block \
             bb0\n  S0:   store i64 7, ptr %t0.slot\n  {stage}:   store i64 8, ptr %t0.slot\n\
             both kept: diff {} {}",
            stage_ll(&stages, "S0").display(),
            stage_ll(&stages, stage).display()
        )
    };
    let binary_of = |a: &str, b: &str| {
        format!("{b}'s binary differs from {a}'s: 8 bytes against {a}'s 8, first at offset 7")
    };
    for (changed, want) in [
        (stage_ll(&stages, "S1"), vec![ll_from("S1")]),
        (stage_ll(&stages, "S2"), vec![ll_from("S2")]),
        (stage_binary(&stages, "S1"), vec![binary_of("S1", "S2")]),
        (stage_binary(&stages, "S3"), vec![binary_of("S2", "S3")]),
        (
            stage_binary(&stages, "S2"),
            vec![binary_of("S1", "S2"), binary_of("S2", "S3")],
        ),
    ] {
        lay_out();
        if changed.ends_with("selfhost.nova.ll") {
            std::fs::write(&changed, s0.replace("  store i64 7", "  store i64 8"))
                .expect("write a different .ll");
        } else {
            std::fs::write(&changed, b"\x7fELF\x02\x01\x01\x01").expect("write a different binary");
        }
        assert_eq!(bootstrap_failures(&stages), want, "{}", changed.display());
    }
    // S0's `.ll` differing fails both `.ll` comparisons, S1's first.
    lay_out();
    std::fs::write(
        stage_ll(&stages, "S0"),
        s0.replace("  store i64 7", "  store i64 8"),
    )
    .expect("write a different .ll");
    let failures = bootstrap_failures(&stages);
    assert_eq!(failures.len(), 2, "{failures:?}");
    assert!(
        failures[0].starts_with("N's .ll from S1 differs from S0's at line 10")
            && failures[1].starts_with("N's .ll from S2 differs from S0's at line 10"),
        "{failures:?}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}
