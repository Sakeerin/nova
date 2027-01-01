# Changelog

All notable changes to Nova are documented here.

Format follows [Keep a Changelog](https://keepachangelog.com/en/1.0.0/).
Nova uses [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

---

## [Unreleased]

**Recorded 2026-11-27 (branch `claude/loving-archimedes-frtf5q-60`):**
Phase 6.0, the plan and Phase 6's scope (spec
`docs/superpowers/specs/2026-11-26-phase-6-0-the-plan-and-adr-0062-design.md`;
ADR 0062, Phase 6's scope; `docs/phase-6-plan.md`). Phase 6, "1.0
Release", will release `1.0.0`, in place of the `v0.{phase}.0` milestone
`nova-spec/00-MASTER-SPEC.md` §7 reserves for a phase, and its
playground will compile Nova in the browser with the Rust `nova`'s own
front end and WASM backend, built for WebAssembly. Nothing in `nova`
changes yet.

### Added

- **The playground,** a page that compiles Nova in the browser with
  `nova`'s own front end and WASM backend, built for WebAssembly by the
  unpublished crate `nova-playground`, and runs the program in a
  sandboxed frame of its own: an editor that opens on hello world, Run
  and Stop, eight examples to pick from, the diagnostics as `nova`
  prints them, and a program's output. The program has no network, and
  one still running after 10 seconds, or printing more than 1 MB, is
  stopped, though a page waiting for clicks is left to wait. A function
  too long for the compiler in the browser is named, with the advice to
  split it. In CI the compiler is 657,316 bytes gzipped, after
  `wasm-opt`, and compiles hello world the first time in 82.2 ms in
  Chromium. The page is a CI artifact, `playground`, until 6.8 puts it
  on the site; no release carries it (6.1, ADR 0063).
- **`init` takes `print(fd, text)`:** a WASM build's `app.js` hands it
  every write to standard output (1) and error (2), whole and in order,
  in place of Node's streams or the console. Without it nothing changes
  (6.1, ADR 0063).
- **Nova's stability promise,** `docs/stability.md`: what each 1.x
  release keeps working from `1.0.0` (the language at edition
  `"2026"`, std, the `nova` command and its exit codes, `nova.toml`,
  `nova.lock`, the index's format), what it does not, and the rules for
  error codes, editions, deprecation, support and the minimum Rust
  version; the RFC process, `docs/rfcs/README.md`; and `SECURITY.md`,
  which asks for vulnerabilities through GitHub's private reporting.
  The promise takes effect at `1.0.0`; until then a minor release may
  still break things, each break through an approved design spec and
  its ADR (6.2, ADR 0064).
- **Snapshot tests of std's public signatures and of every command's
  `--help`,** `crates/nova-cli/tests/stability.rs`: one snapshot per page
  of std's documentation (22) and one per `--help` (21), so that a pull
  request that changes either fails until its snapshots are updated,
  with `INSTA_UPDATE=always cargo test -p nova-cli --test stability`,
  and the change shows in review. `nova-doc`'s `Site::outline` gives
  each page's public signatures as plain text (6.2, ADR 0064).
- **`@deprecated("note")`** marks a public function, record, sum type,
  trait or constant, an inherent method or associated function, or a
  trait's method. Each use outside the item's own module gives the
  warning E0106, "`old_add` is deprecated: use `add` instead", the note
  quoted, under every command and on every target; std's own code never
  gives it, and a registry dependency's own uses stay hidden, as its
  other warnings do. A misplaced or malformed one is the error E0107: on
  an impl block, an import, a module, an extern block, an associated
  constant or a trait impl's method, twice, on an item that is not
  public, or without one non-empty string as its note. Attributes now go
  on methods, an impl's constants and a trait's methods too, and an
  attribute's argument may be a string. std deprecates nothing yet
  (6.3, ADR 0065).
- **The language server tags E0106 `DEPRECATED`,** so an editor strikes
  the use through, and its hover shows the note; **`nova doc`** shows
  "Deprecated: note" on the item's page, and the outline starts its line
  `@deprecated` (6.3, ADR 0065).
- **The stability snapshots hold a trait impl's body and a default
  body:** a trait impl's associated types and methods under its header,
  and a provided method's line ending ` { ... }`, so changing either
  fails until the snapshots are updated; a std deprecation shows there
  too (6.3, ADR 0065).
- **`std/regex`,** regular expressions written in Nova, imported with
  `import regex` or `import regex::{Regex}`: `Regex::new`, which returns
  a `RegexError` saying what is wrong and where, its `message` and its
  `at`; `is_match`, `find`, `find_all`, `captures`, `captures_all`,
  `replace` and `replace_all` with `$1`, `$name`, `${1}`, `${name}` and
  `$$`, `split` and `Regex::escape`; a `Match` gives its offsets, in
  characters, and its text. The syntax is a documented subset of Perl's,
  as Rust's `regex` crate reads it, without backreferences or
  look-around, each form it leaves out an error that names it; `\d`,
  `\w`, `\s`, `\b` and `(?i)` are ASCII; matching takes time linear in
  the text, within three limits the documentation declares. It runs on
  both targets and in the playground, whose ninth example it is. The
  name `regex` is std's: a project module that an `import` reaches, a
  dependency and a package of that name are refused, as for `ui`
  (6.4, ADR 0066).
- **The HTTP client, over plain HTTP,** in `std/http`: `get(url)`,
  `post(url, content_type, body)` and `ClientRequest`, built by
  `ClientRequest::new(method, url)` and changed by `header`, `body`,
  `timeout_ms`, `max_body_bytes` and `max_redirects`, then sent with
  `send()`, each giving `Result<Response, HttpError>` with the server's
  own `Response`, and `Response::json_body()`. A response of any status
  is `Ok`. It reads bodies framed by `content-length`, as chunks or to the
  connection's close; follows `301`, `302`, `303`, `307` and `308`, at
  most 10 by default, without the request's own `authorization`, `cookie`
  and `host` once a redirect leads to another host or port; gives up at
  one deadline over the whole request, 30 seconds by default; and refuses
  a head over 64 KiB or 100 headers, and a body over 10 MiB by default.
  It sends `user-agent: nova` and `connection: close`, one connection a
  request. An `https` URL is refused, with the new kind `Tls`: HTTPS comes
  with 6.5b. Native only, as the server is (6.5a, ADR 0067).
- **`std/net`'s `connect` looks a host name up without stopping other
  tasks,** on a thread of the runtime's that touches no Nova object, and
  tries each address the name gives, in turn; the client's connect does
  the same, within its deadline (6.5a, ADR 0067).
- **HTTPS for the HTTP client:** `get`, `post` and `ClientRequest` send an
  `https` URL over TLS 1.3 or 1.2, after the connect and within the
  request's one deadline, the server's certificate checked against
  Mozilla's root certificates, which each program that uses the client
  carries from the `nova` that built it. A redirect from `http` to
  `https` is followed, and one from `https` to `http` refused with `Tls`.
  The roots' licence, CDLA-Permissive-2.0, ships in the release archive
  as `LICENSE-CDLA-PERMISSIVE-2.0`. No API changes; native only, as
  before (6.5b, ADR 0068).
- **A threat model and inventories** of `unsafe` code and of dependencies,
  in `docs/security/`, written for an auditor: each defence with the test
  or file that holds it, and each inventory held to the code and to
  `Cargo.lock` by a test; every crate with no `unsafe` forbids it (6.6,
  ADR 0069).
- **Fuzz targets on fixed seeds** for the lexer, the parser, `std/json`,
  `std/regex` and `std/http`'s request, URL and response-head parsers, in
  every CI run (6.6, ADR 0069).
- **A dependency check,** `cargo-deny` with `deny.toml`: licences, sources
  and wildcard requirements on every pull request, where duplicate
  versions are reported; RustSec's advisories daily, on a change to
  `Cargo.lock` and before each release, which they gate (6.6, ADR 0069).
- **`THIRD-PARTY-NOTICES`** in each release archive: the licences of the
  crates in `nova` and in the runtime every native program carries (6.6,
  ADR 0069).
- **Attestations** for every file a release publishes, from the next
  release on, and in `SECURITY.md` how to verify them with `gh
  attestation verify` (6.6, ADR 0069).
- **Every public item of the Rust library crates is documented,** and the
  build requires it: `missing_docs` is denied at each library's root, and
  CI checks the docs with rustdoc, warnings denied (6.7a, ADR 0070).
- **The error index,** `docs/errors/`: a page for each code a diagnostic
  carries, with its explanation, an example that gives it and the fix,
  held by tests; 6.8 publishes it on the project site (6.7b, ADR 0071).
- **Each diagnostic ends with a link to its code's page,** `see
  https://sakeerin.github.io/nova/errors/E0010.html`, and the language
  server sends it as `codeDescription`; the link answers once the site is
  published (6.7b, ADR 0071).
- **`std/dom` on std's documentation site:** its page in `nova doc --std`
  and every project's `nova doc`, with signatures linked to std's other
  pages, examples that CI builds for WebAssembly, and its outline among
  the stability snapshots (6.7b2, ADR 0072).

### Changed

- **`CONTRIBUTING.md` says who decides and how a change lands:** the
  maintainer; an issue first for something large; from `1.0.0`, an RFC
  for a change to the promise; the two compilers' rule; how to update
  the snapshots; the minimum Rust version; and where to report a
  vulnerability. **`CODE_OF_CONDUCT.md`** says where to report a breach
  of it, privately, to the maintainer. The README links them all, and
  the issue and pull request templates and the crates' READMEs point to
  the promise, the RFC process and `SECURITY.md` (6.2, ADR 0064).
- **`docs/stability.md`'s deprecation rule** names the form,
  `@deprecated("...")`, and the warning, E0106, which 6.3 brings;
  **E0082's list** of the known attributes names `deprecated`; and two of
  an attribute's parse errors say "in" once (6.3, ADR 0065).
- **`docs/stability.md`, on names added to an imported std module:** a
  new public name in a std module that programs `import` counts as an
  addition the CHANGELOG names, since a module that imports all of it
  and has an item of that name stops building, while one that imports
  only the names it uses does not; and `regex` joins `dom` and `ui`
  among the imported modules whose names are std's (6.4, ADR 0066).
- **A handler is now `fn(Request) -> Future<Response>`,** and
  `Server::dispatch` is `async`, so a handler can await, the client
  among what it awaits, under the request's 10-second deadline, which
  now covers every await of the handler. A handler written as
  `fn(Request) -> Response` stops compiling. Write it as an `async fn`
  that takes a `Request` and returns a `Response`, and pass its name, as
  in `.get("/", home)`; where it needs values from around it, pass a
  closure that calls one, as in `|req: Request| page(store, req)`. A
  closure that returns a `Response` itself, such as `|_|
  Response::text(200, "hi")`, is now E0010. `dispatch` is awaited:
  `app.dispatch(req).await` (6.5a, ADR 0067).
- **`HttpErrorKind` gains seven kinds** after `Transport`, for the
  client: `InvalidUrl`, `Resolve`, `Connect`, `Timeout`, `Tls`,
  `TooManyRedirects` and `BadResponse`; a `match` on it that names every
  kind needs the seven arms, or `_` (6.5a, ADR 0067).
- **`std/net`'s `connect` reports a host name it cannot look up as
  `NotFound`,** where it was `Other` (6.5a, ADR 0067).
- **Every native program is linked without the code it never calls**
  (`-Wl,--gc-sections` on Linux, `-Wl,-dead_strip` on macOS, by `nova
  build` and by the self-hosted compiler alike): hello world built
  `--release` with the release runtime, as an installed `nova` links it,
  from 8,270,848 bytes to 6,245,280 (6.5b, ADR 0068).
- **`Tls` is a TLS failure:** a failed handshake or a refused
  certificate, `TLS with <host>:<port> failed: ` and why, or a refused
  redirect from `https` to `http`; no longer `https is not supported yet`.
  A TLS connection that ends without `close_notify` where that could cut
  a body short is `Transport`, `the connection closed without TLS
  close_notify` (6.5b, ADR 0068).
- **`nova` trusts `webpki-roots` 1.0.12's 112 root certificates** for its
  own index and downloads, nine fewer than 1.0.9's (6.5b, ADR 0068).
- **`serde` 1.0.230 and `pin-project-lite` 0.2.19,** off yanked versions;
  and `rustls` 0.23.47, `rustls-webpki` 0.103.17, `serde_json` 1.0.157
  and `pulldown-cmark` 0.13.6, off the RustSec advisories against the
  versions before (6.6, ADR 0069).
- **CI's token is read-only but where a job writes, and its actions are
  pinned by commit** (6.6, ADR 0069).
- **An integer division by zero is a panic,** `divide by zero` or
  `remainder by zero`, under `nova run`, `nova build`, `nova build
  --release` and `--target wasm`, and so is the smallest `Int` divided by
  -1, `divide overflow`. `@test(should_panic)` accepts it, where the test
  was `TRAPPED`, and the exit status is 134 on Unix and under Node, where
  it was 132 or 136 (6.7c0, ADR 0073).
- **`main` returns nothing:** one that returns a value, a `Result` among
  them, is E0601, in an example of a documentation comment too; what it
  returned was lost. To report a failure, print it with `eprintln` and
  call `exit(1)`; in WebAssembly, which has no `exit`, `panic`. For a
  `Future`, write `async fn main()` and `.await` it there; for a
  `component main()`, give the component another name and mount it from
  `fn main()`. A constant named `main` is not a program: write `fn main()`
  (6.7c0, ADR 0073).
- **A name declared twice in one list is E0403:** among the parameters of
  a function, a method, a component, an `extern` function or a closure,
  the fields of a record, the methods of an `impl`, or the names a pattern
  binds. Give one of them another name, or `_` to a parameter or a binding
  that is not used. `fn a()` beside `fn a(self)` in one `impl`, which
  worked, needs another name for one of the two (6.7c0, ADR 0073).
- **A method's `self` comes first, once, and has no type:** write
  `fn m(self, a: Int)` for `fn m(a: Int, self)`, whose arguments were
  swapped, and `self` for `self: T`, whose type was ignored (6.7c0, ADR
  0073).
- **A range pattern has both its ends:** `1..` and `'a'..=` were the
  pattern `1` and `'a'`. Write the upper end, `1..=9`, or a guard,
  `n if n >= 1` (6.7c0, ADR 0073).
- **Malformed text that was read as if it were whole is refused,** by
  `nova fmt` too. Write the missing `>` after type parameters, `)` after a
  variant's fields, name after `::` or trait after `:` or `+`; take out an
  empty `<>` and a `>` too many; and give a trait no type arguments:
  `impl A for B`, not `impl A<Int> for B` (6.7c0, ADR 0073).
- **A number run into a word is refused:** `0b12`, `5i64` and `1.0e1_0`
  were a number and then another number or a name. Write the number
  alone, with its own digits: Nova has no number suffixes, and an exponent
  takes no `_`. **A `Float` too large,** `1e400`, was infinite: write a
  smaller one, or `1.0 / 0.0` for infinity. An `Int` too large says that
  it is, where it was an unexpected character (6.7c0, ADR 0073).
- **`pub` is refused where it did nothing:** on an `import`, an `impl`, a
  `module` and an `extern` block. Take it out, and mark an `impl`'s methods
  `pub`; for an `extern` function, write a `pub fn` that calls it (6.7c0,
  ADR 0073).
- **A carriage return with no line feed after it is refused** outside a
  string's or a character's text; one after a `//` comment hid the code
  that followed. Save the file with LF or CRLF line ends. **`\u{+41}`** is
  refused: write `\u{41}` (6.7c0, ADR 0073).
- **A closure that never returns has one type** unless a plain `let` binds
  the closure itself and it is called by that name, as with
  `let die = |m| panic(m)`. Bound by `let mut`, copied to another name,
  put in an array, a tuple or a `Some`, given by a block or an `if`, or
  passed to two functions, and used there as if it returned an `Int` and
  also a `String`, it is E0010. Write a generic function in its place,
  `fn die<T>(m: String) -> T { panic(m) }` (6.7c0, ADR 0073).
- **A value whose type is found only later is checked as that type:** with `let
  mut prev = None` and `prev = Some(1)` further on, `if c { match prev {
  Some(p) => p, None => panic("none") } }` is E0010, since an `if` with no
  `else` gives `()`. Write the type on the value, `let mut prev: Option<Int> =
  None`, to see what does not fit it, and here `Some(_) => ()`. Arithmetic
  or a comparison that meets only such values takes them for `Int`s, as in
  `|a, b| a * b`: after `let p = match prev { Some(v) => v, None =>
  panic("none") }`, a `p * p` or a `-p` makes a later `prev = Some(1.5)`
  E0010. `nova check` accepted it, and a program that ran it did not build.
  Write `let mut prev: Option<Float> = None`. A `Vec`, an
  `Option` or a `Result` that only `panic(..)` was put in, as by
  `xs.push(panic("todo"))`, has one type too: given as a `Vec<Int>` and also as
  a `Vec<String>`, it is E0010. Make one value for each. In code that is never
  reached, what a pattern binds in a value that never comes, `match panic("x")
  { Some(v) => .. }`, has one type too, and may need its arms or its type
  (6.7c0, ADR 0073).
- **A `match` whose arms all have guards is E0020** also when the value's
  type is a type parameter or is not yet known. It was accepted, and the
  program died when every guard was false, in a native build with no
  message. Add a last arm with no guard, `_ => ..` (6.7c0, ADR 0073).

### Fixed

- **std's code no longer sees a program's impls.** A program that
  implemented a trait of its own on a std type, with a method std's code
  calls on that type, failed with an error inside std (E0015) and now
  compiles; a program's inherent method on a std type no longer takes
  over std's call, as it took `ui::ssr`'s `stdout().flush()`
  (6.3, ADR 0065).
- **Float `%`** works under `nova run`, `nova build`, `nova build
  --release` and `--target wasm`, as C's `fmod`, where it was an internal
  compiler error on every backend (6.3, ADR 0065).
- **`nova run` finds libm's functions on Linux,** `sqrt`, `pow`, `fmod`
  and the rest, where each was E0902. Fixes issue #3 (6.3, ADR 0065).
- **`nova build --release` computes what `nova run` does:** a division by
  zero and the smallest `Int` by -1 could go on with a meaningless value;
  the smallest `Int` `%` -1, which is 0, could stop the program or be
  wrong; and a shift by 64 bits or more, or by a negative amount, could
  give a value that was an address of the program's memory. A shift's
  amount is taken modulo 64, as elsewhere (6.7c0, ADR 0073).
- **A value is no longer lost when its type is found only later.** After
  `let mut prev = None`, `last = match prev { Some(p) => p, None =>
  panic("none") }` left `last` as it was, with no message, in every build;
  others of its kind stopped with an illegal instruction or did not build.
  Such programs now compute what they say, or are refused, as above (6.7c0,
  ADR 0073).
- **A binary operation with an operand that never returns, and a call with
  such an argument,** as in `a * panic("no")`, `a + { return 1 }` or `g(1,
  panic("no"))`, work in every build, where `nova run` and `nova build`,
  and for some `nova build --release`, gave an internal compiler error; so
  do a record's field and a `let` with a type whose value never returns
  (6.7c0, ADR 0073).
- **Programs that E0011 or E0013 refused for no fault of theirs** are
  accepted: `match xs.pop() { Some(v) => v, None => return }` on a vector
  that nothing is put in, `let (a, b) = panic("x")`, and a closure that
  only panics, in a `let mut`, given another body later (6.7c0, ADR 0073).
- **`let 1..-1 = n`** is an error at the `-` that says what to write, a
  guard; `nova fmt` had split it into two statements. `1..-1` in a `match`
  has the same words (6.7c0, ADR 0073).
- **`nova fmt` keeps the `?` of `Vec<Vec<Int>>?`** on the outer type, where
  it moved it to the inner one (6.7c0, ADR 0073).
- **`fn m(self, self)`** no longer passes `nova check` and then breaks
  code generation: it is refused, as above (6.7c0, ADR 0073).

### Security

- **RustSec's advisories against `nova` 0.5.0,** read in RustSec's
  database at its commit `9af89d8d`, of 2026-12-11: eleven
  vulnerabilities in versions of five crates that 0.5.0's `nova` was
  built from, each below with the version now, two of which touch Nova,
  and one notice. The programs 0.5.0 builds carry none of them: the
  runtime a native program links has no TLS, JSON or Markdown crate,
  and a WASM build carries no crate. The runtime's HTTPS, 6.5b's, not
  released yet, takes `rustls` and its roots at the versions below
  (6.6, ADR 0069).
- **RUSTSEC-2026-0381, `webpki-roots` 1.0.9:** its roots include emSign
  ECC Root CA - G3, through which a certificate from a distrusted emSign
  intermediate, whose private key is now known, can be accepted. It
  touches 0.5.0, whose `nova` trusts these roots for its own HTTPS, to
  the package index and for downloads. Now 1.0.12, without that root,
  moved in 6.5b as ADR 0068 records (6.6, ADR 0069).
- **RUSTSEC-2026-0382, `rustls-webpki` 0.103.15:** verification may
  accept a certificate path through those distrusted intermediates when
  the trusted roots allow it, as 0.5.0's do. It touches the same HTTPS.
  Now 0.103.17, which rejects such paths (6.6, ADR 0069).
- **`rustls` 0.23.45, four, none of which touches Nova:**
  RUSTSEC-2026-0346, `Debug` of client session values shows TLS secrets,
  only in a session store an application writes itself that formats the
  values with `Debug`; neither Nova nor `ureq`, through which `nova`
  makes its own HTTPS requests, writes one, and `rustls`'s own store,
  which both keep, leaves the sessions out of its `Debug`;
  RUSTSEC-2026-0347, data sent to the outer server after an ECH
  rejection, only with ECH turned on, which Nova never does;
  RUSTSEC-2026-0348, brotli certificate decompression can allocate 1 GiB,
  only with `rustls`'s `brotli` feature, which nothing in Nova turns on;
  RUSTSEC-2026-0349, an unauthenticated ServerHello can move later
  connections from a post-quantum key exchange to a classical one, where
  the `ring` provider Nova's `rustls` runs on has no post-quantum one,
  only X25519, P-256 and P-384. Now 0.23.47 (6.6, ADR 0069).
- **`serde_json` 1.0.151, three, none of which touches Nova:**
  RUSTSEC-2026-0649, a `RawValue` read from a `Map` skips validation, and
  RUSTSEC-2026-0650, a crafted input overflows the stack when a `Value`
  is parsed, both only with `serde_json`'s `raw_value` feature, which
  nothing in Nova turns on; RUSTSEC-2026-0659, an error message may not
  be UTF-8, only for a map keyed by `bool` read from JSON text, which
  Nova has none of. Now 1.0.157 (6.6, ADR 0069).
- **`pulldown-cmark` 0.13.4, two, neither of which touches Nova:**
  RUSTSEC-2026-0414, events growing exponentially, and RUSTSEC-2026-0433,
  nested image wikilinks parsed in quadratic time, both only with
  wikilinks turned on, which `nova doc` never does: it turns on tables
  and strikethrough alone. Now 0.13.6 (6.6, ADR 0069).
- **RUSTSEC-2020-0168, `mach` 0.3.2,** in `nova` on macOS alone, through
  `cranelift-jit`'s `region`, is a notice that the crate is unmaintained,
  not a vulnerability. No version fixes it; `deny.toml` ignores it with
  that reason, and it is still 0.3.2 (6.6, ADR 0069).

## [0.5.0] - 2026-11-24

**Phase 5, "Self-hosting", is released.** This is the `v0.{phase}.0`
milestone `nova-spec/00-MASTER-SPEC.md` §7 reserves for a phase. Nova
gained what a compiler written in Nova needs: `?`, `+=` on fields and
elements, tuples, nested patterns and or-patterns, `Char` literals and
ranges, and in std `StringBuilder`, number parsing, `OrderedMap` and
`std/process`. That compiler, N, lives in `selfhost/` and is not
shipped: the release ships the Rust `nova`, as before. The bootstrap
passes its gate in CI: `nova build --release` builds N into S1, S1
builds N into S2, and S2 builds N into S3, and S1 == S2 == S3, byte for
byte, in `main`'s CI run 45142347493
(https://github.com/Sakeerin/nova/actions/runs/45142347493;
`docs/adr/0060-the-bootstrap-gate-and-its-tolerances.md`). The boundary
Phase 5 closes within will be recorded in
`docs/adr/0061-phase-5-boundary.md`. `nova --version` now reports
0.5.0.

Phase 5.0a, the small language and CI (spec
`docs/superpowers/specs/2026-10-26-phase-5-0-the-language-and-std-a-compiler-needs-design.md`
§3; ADR 0048, Phase 5's scope and backend), 5.0b, tuples and
patterns (§4; ADR 0049), and 5.0c, std (§5; ADR 0050). Phase 5.1a, the
self-hosted lexer and the differential (spec
`docs/superpowers/specs/2026-10-30-phase-5-1-the-lexer-the-parser-and-the-ast-design.md`
§3; ADR 0051), and 5.1b, the self-hosted parser, the AST dump and the
depth limit (§4; ADR 0052). Phase 5.2a, the self-hosted loader and
resolver for loose programs and the resolution dump (spec
`docs/superpowers/specs/2026-11-02-phase-5-2-the-loader-and-the-resolver-design.md`
§3; ADR 0053), and 5.2b, packages, the WASM target and test mode in the
resolution dump (§4; ADR 0054). Phase 5.3a, the self-hosted item
collection and the HIR dump (spec
`docs/superpowers/specs/2026-11-06-phase-5-3-the-type-checker-and-hir-design.md`
§3; ADR 0055), and 5.3b, the self-hosted type checker's bodies and the
full HIR dump (§4; ADR 0056). Phase 5.4, the self-hosted MIR and the MIR
dump, natively (spec
`docs/superpowers/specs/2026-11-14-phase-5-4-mir-design.md`; ADR 0057).
Phase 5.5a, the self-hosted `.ll` emitter and the `.ll` dump (spec
`docs/superpowers/specs/2026-11-18-phase-5-5a-the-ll-emitter-design.md`;
ADR 0058).
Phase 5.5b, the self-hosted driver and linking (spec
`docs/superpowers/specs/2026-11-19-phase-5-5b-the-driver-and-linking-design.md`;
ADR 0059).
Phase 5.6a, the bootstrap gate (spec
`docs/superpowers/specs/2026-11-22-phase-5-6a-the-bootstrap-gate-design.md`;
ADR 0060).

**Recorded 2026-11-26 (branch
`claude/loving-archimedes-frtf5q-56b-records`):** `v0.5.0` is published:
- the tag `v0.5.0` and its GitHub release (run 45373121044);
- the 20 crates at 0.5.0 on crates.io (run 45548505763);
- the VS Code extension 0.5.0, in the Marketplace and Open VSX;
- "Release gate", which passed all six jobs (run 45596343684).

The maintainer installed the published `nova` with `cargo install
nova-cli --locked` and ran `nova new` and `nova run` with it. The
boundary Phase 5 closes within is recorded in
`docs/adr/0061-phase-5-boundary.md`, whose "The gate's record" has each
run and the try.

### Added

- **`?` on `Option` and `Result`.** `e?` gives the value inside `Some` or
  `Ok`, and otherwise returns `None`, or the same `Err`, from the
  enclosing function: the nearest `fn` or closure, whose declared return
  type it uses in an `async fn`, and which it infers in a closure.
  Nothing is converted: the error types must be the same, and `map_err`
  converts. It is E0098 on any other type, a program's own `Option`
  included, and E0099 in a function that returns neither, or the other of
  the two, with a note that suggests `.ok_or(err)?` or says that `main`
  and `@test` functions return `()`, and in a constant's initializer,
  though not in a closure inside one. It works on every backend, WASM
  included.
- **`+=` and its kin on fields and elements:** `self.pos += 1`,
  `self.counts[k] -= 1`, `grid[i][j] *= 2`, with all ten operators. The
  receiver and the index are evaluated once, then the old value, then the
  right-hand side; the errors are those of plain assignment (E0060) and of
  the operator (E0010, E0013).
- **`String + String`,** a new `String`, so `s += t` works on a local, a
  field or an element. Each `+` copies both strings, so appending in a
  loop is quadratic, as interpolation is. `String + Char` and `String +
  Int` are still errors, now with a note that suggests interpolation.
- **E0102, a warning:** a variant of a program's own sum, or of a path
  dependency's, whose name is also a variant std brings into every
  module, as `Number` is `JsonValue::Number`'s. In that module the bare
  name means the program's own variant.
- **E0103, a warning, "this value is not used":** a statement, not a
  block's tail, that is an operator expression other than an assignment,
  `&&` or `||`, a literal, a name, or a parenthesised, tuple or array
  expression. **E0103 also warns at each place the newline rule ends a
  statement the parser before it would have continued:** a line that
  starts with `(`, `[` or `-`, and a line after a `return` or `break` at
  the end of a line. A `;` written at the end of the line before says the
  break is meant, and silences it. Before a `(`, `[` or `-` it warns only
  where the old reading could have been well typed: after a function, an
  array, or an `Int` or `Float` operand, so `g()` then a tuple `(a, b)` on
  the next line does not warn unless `g` returns a function.
- **Tuples:** tuple types `(Int, String)` and literals `(a, b)`, with a
  tuple of one written `(a,)`; `()` is still unit and `(a)` still `a`.
  `t.0` reads an element, counted from 0, `t.1.0` an element of an
  element, and `t.0 = x` and `t.0 += x` write one through a mutable
  binding. Tuples work as type arguments, in generic functions, closures,
  `Option`, `Vec` and arrays, and across `.await`, on every backend, WASM
  included, laid out as records are. A tuple has no impls, so `==`,
  interpolation and a `Hash`, `Eq` or `Display` bound refuse it (E0013,
  with a note that says why), and a tuple is not a `Map` key; no `impl` can
  name one. A tuple of the wrong arity or element type is E0010, an index
  past the end E0014, and `t.0` on a value whose type is not yet known
  E0011. A tuple index is plain decimal digits: `t.01`, `t.1_0` and
  `t.0x1` are P0001.
- **Patterns nest, with guards, or-patterns, `Char` literals and ranges:**
  a variant's fields and a tuple's elements are patterns to any depth,
  `Some(Token::Ident(name)) if is_keyword(name) =>`, `Some(Int(0) | Int(1))`,
  `'a'..='z'`, `0..10` and `10..=99`. A guard is a `Bool` that sees the
  arm's bindings and runs after they bind; when it is false, matching goes
  on with the next arm. On an or-pattern it runs once, with the bindings of
  the first alternative that matches, and a false guard goes on to the next
  arm, where Rust would try a later alternative:
  `match (1, 9) { (a, _) | (_, a) if a > 5 => "big", _ => "small" }` gives
  `small`. Every alternative of an or-pattern binds the same names at the
  same types (E0100 otherwise, naming the binding), and a range that matches
  nothing is E0101. Exhaustiveness and unreachable arms cover all of them:
  E0020 names a nested witness, `Some(Err(_))`, and E0021 also warns at an
  or-pattern's alternative that nothing reaches, in the order the chain
  tries them, a guarded arm's included, with a note there that the guard
  runs once. Literals and ranges need a `_` or a name to be exhaustive;
  ranges are not split, so an arm that earlier ranges cover is not
  reported. Record and array patterns, `x @ p` and `Float` literal patterns
  are still E0900.
- **Destructuring `let` and `for`:** `let (q, r) = div_mod(a, b)`,
  `let Wrap(x, y) = w` for a sum with one variant, `let mut (a, b) = p`,
  and `for (name, n) in pairs`. A pattern that does not match every value
  is E0022, with the values it misses.
- **`for x in arr` over an array:** in order, `arr` evaluated once and each
  element read when the loop reaches it, with `break`, `continue` and a
  pattern, on every backend, WASM included.
- **`StringBuilder`,** in std/strings: `new`, `push`, `push_char`,
  `byte_len`, `is_empty`, `clear` and `to_string`, and `Display`, so
  `"${b}"` interpolates it. `push` is constant time amortised and
  `to_string` joins every part in one copy, so building a string from any
  number of pushes is linear, where `+` or interpolation in a loop is
  quadratic. `to_string` leaves the builder as it was. A record over a
  `Vec<String>`, on every backend, WASM included.
- **`Char` and `Int`, and a `String`'s bytes:** `'a'.to_int()`;
  `char_from_int(n)`, `None` below 0, above `0x10FFFF` and for the
  surrogates; `string_from_chars(cs)`; and `byte_len`, `byte_at(i)` and
  `byte_slice(a, b)` on `String`, in constant time, counting bytes.
  `byte_at` panics past the end, and `byte_slice` when a bound is out of
  range, `a > b`, or a bound falls inside a character, so neither
  allocates an `Option`.
- **`parse_int`, `parse_int_radix` and `parse_float`** on `String`, each
  an `Option`: an optional sign and digits, nothing else, and `None` out
  of `Int`'s range, its least value included; radix 2 to 36, letters of
  either case, no prefix, and a panic on any other radix; and the text
  Rust's `f64::from_str` takes, with its value, `inf` and `nan` included,
  the same on WASM.
- **`Float.to_bits`,** the IEEE 754 bits as a signed `Int`, as Rust's
  `f64::to_bits`: a runtime call natively and a shim entry on WASM, each
  giving the bits of the value it is handed. A NaN made by arithmetic can
  have other bits on another backend: `0.0 / 0.0` is `0xFFF8…` under
  `nova run` and `0x7FF8…` built `--release`, where LLVM folds it. There
  is no `from_bits`.
- **Methods on arrays and between arrays and `Vec`:** `iter()`, which
  yields each element in order, and `slice(a, b)`, a copy, on every
  `[T]`; `Vec::to_array` and `Vec::from_array`, which copy; and `Vec::at(i)`
  and `Vec::last()`, which read without an `Option` and panic where `get`
  and `pop` give `None`. A program may write an inherent impl on arrays,
  `impl<T> [T]` or `impl [Int]`, as on `String`, where any impl on an
  array was E0010 before; one that defines `iter`, `slice` or `len` is
  E0074, and a trait impl on an array stays E0010.
- **`OrderedMap`,** in std/collections: a map that keeps its keys in the
  order they were first inserted, with `new`, `len`, `is_empty`, `insert`,
  `get`, `contains_key`, `remove`, `keys`, `values`, `entries`, which gives
  `(key, value)` tuples, and `iter`, which yields them. Updating a key
  keeps its place; removing it and inserting it again puts it last. The
  order is the same on every run, where a `Map`'s is unspecified, and
  `Map` does not change. Lookups go through a `Map`, so its keys need
  `Hash` and `Eq`; the gaps removals leave are compacted as the map grows.
  On every backend, WASM included (ADR 0050).
- **`run`, `status`, `env` and `current_exe`,** in std/process, with the
  record `ProcessOutput`: `run(program, args)` runs another program, a
  path or a name looked for on `PATH`, with its arguments as they are and
  no shell, waits for it, and returns its exit status and its captured
  standard output and error; `status` runs one that reads and writes this
  program's streams and returns its status. A death by signal on Unix is
  `128 + signal`; a missing program is `NotFound`. Both block the thread,
  every task included. The child inherits the environment, less
  `NOVA_TEST_INDEX`, so a `@test` that runs its own binary through
  `current_exe()` does not run itself again. `env(name)` reads an
  environment variable, and `current_exe()` gives the running executable's
  path, `nova` itself under `nova run`. Native only: on WASM, naming one
  is E0092. The four names are in every module's scope, and a program's
  own shadows them (ADR 0050).
- **The self-hosted lexer, `selfhost/`:** N's first module, a Nova
  package whose `selfhost tokens FILE…` lexes each file exactly as
  `nova-lexer` does, quirks included, and prints its token dump. A
  differential test, `crates/nova-cli/tests/selfhost.rs`, builds it with
  `nova build` and compares its dumps with S0's, byte for byte, on every
  `.nova` file of the repository, on fixed cases, and on a fuzzer's soup
  and mutated corpus files from fixed seeds, on every system, the corpus
  also with a Windows checkout's `\r\n` line endings;
  `NOVA_SELFHOST_FUZZ=SEED:COUNT` searches longer. A change to the tokens
  now changes both lexers in one pull request (ADR 0051).
- **`nova parse --dump-tokens FILE…`, hidden:** each file's tokens with
  their spans, line-break and plain-decimal marks, then its lex errors and
  comments, one per line, after a header `== FILE`; a file that cannot be
  read is `IOERR` and its kind, and the exit code 2. The text comes from
  `nova_lexer::dump_tokens`. It is absent from `--help` and carries no
  stability promise. `nova parse` without it still takes one file, and
  refuses a second in clap's words as before; the further files are a
  hidden argument only the flag reads (ADR 0051).
- **`nova parse --dump-ast FILE…`, hidden:** each file's tree as an
  indented S-expression, one node per line with its span and fields, its
  newline splits, then its lex errors, its parse errors and their notes,
  after a header `== FILE`, with `--dump-tokens`'s further files, `IOERR`
  and exit code 2. The text comes from `nova_parser::dump_ast`. It is
  absent from `--help` and carries no stability promise (ADR 0052).
- **The self-hosted parser and its tree, in `selfhost/`:** N parses a file
  as `nova-parser` does, function for function, and builds the same tree;
  `selfhost ast FILE…` prints the same dump as `nova parse --dump-ast`,
  errors, notes and newline splits included. The differential compares
  the two dumps on every input set it compares the token dumps on (one
  soup seed of three), checks that every kind of node appears in both
  sides' dumps, and runs N on 128 and 129 levels of every kind of nesting
  on a 1 MB main thread. A change to the grammar now changes both parsers
  in one pull request. N lexes, parses and dumps all of std about 6× as
  slowly as release S0 with a release runtime (ADR 0052).
- **`nova check --dump-resolution FILE…` and `--std`, hidden:** what the
  loader and the resolver built for each program whose root is FILE, as
  an indented S-expression after a header `== FILE`: its modules, their
  imports, its definitions with their ids and mangled names, each
  module's namespaces sorted by name, its exports, its items and newline
  splits, then every diagnostic with its labels, notes and fixes. std's
  part, the same in every native program, is printed once by `--std`, and
  a program's part names std's definitions by std-relative ids. A root
  that cannot be read is `IOERR` and its kind, and the exit code 2; a root
  in a package's `src/` or `tests/` is a module of its package, with the
  package graph's diagnostics first, and `--target wasm` and `--test` (as
  `nova test` resolves) dump the WASM target's and test mode's resolution
  (5.2b, ADR 0054).
  std is parsed once for all the roots. It is absent from `--help` and
  carries no stability promise. It is taken only when `--dump-resolution`
  comes first after `check`, and parsed apart, so every other `nova check`
  command line is parsed, refused and helped exactly as before (ADR 0053).
- **The self-hosted loader and resolver, in `selfhost/`:** N loads a loose
  program, its root and the files beside it that it imports, breadth
  first as the driver does, and resolves it with all of std, read from
  `--std DIR`, as `nova-resolver` does, function for function: the
  definitions and their ids, mangled method names, the three namespaces
  with the builtins, std's glob and std-only names, the exports, and
  every diagnostic in S0's order, word for word. `selfhost resolve --std
  DIR FILE…` prints the same dump as `nova check --dump-resolution`, and
  `--std-part` std's. The differential compares the two on std's part,
  every loose program of the corpus, the resolver's error cases (the
  inline sources of the resolver's and the type checker's tests) and a
  name-level fuzzer's mutated programs, among which every resolver code
  `check` gives natively occurs. A change to how names resolve now
  changes both compilers in one pull request. With the debug runtime N
  resolves and dumps the corpus's loose programs 1.5 to 2.0× as slowly as
  S0's debug build (ADR 0053). From 5.2b N also loads a package's module
  with its path dependencies, reading `nova.toml` with a minimal reader
  of its own, and resolves for `--target wasm` and under `--test`, compared
  with S0 on the corpus's packages, WASM programs and tests, the cases of
  each mode and the fuzzer's (ADR 0054). Nothing a user sees changes with
  5.2b: `nova check`, `nova test` and `nova build` give what they gave,
  byte for byte, on every file and package of the repository.
- **`nova check --dump-hir FILE…` and `--std`, hidden:** what the type
  checker's item stage built for each program whose root is FILE, after
  the resolution dump's pipeline: its records, sums, traits, impls, every
  signature and its externs, by structure and with the resolution dump's
  ids, then every diagnostic so far, fixes included; `--std` prints std's
  part once, and `--target wasm` and `--test` as `--dump-resolution` takes
  them. std's item tables are built once for all the roots. It is absent
  from `--help`, carries no stability promise and is taken only when
  `--dump-hir` comes first after `check`, by the resolution dump's own
  parser (5.3a, ADR 0055).
- **The self-hosted item collection, in `selfhost/`:** N collects a
  program's items as `nova-typeck`'s item stage does, function for
  function: the generic-parameter checks, arities, supertraits, records,
  sums, traits, impls with their checks, signatures, externs, `convert_ty`
  and the normalization of associated types, and the 16 item codes in
  S0's order, word for word, with their import and "did you mean" fixes.
  `selfhost hir --std DIR FILE…` prints the same dump as `nova check
  --dump-hir`, and `--std-part` std's; the differential compares them on
  std's three parts, every corpus root natively, for the WASM target and
  under test mode, the type checker's cases and a type-level fuzzer's
  programs. A change to how items are collected now changes both
  compilers in one pull request (ADR 0055). Nothing a user sees changes
  with 5.3a: `nova check`, `nova test` and `nova build` give what they
  gave, byte for byte, on every file of the repository.
- **The full HIR dump:** from 5.3b, `nova check --dump-hir` prints, after
  the item tables, every function the type checker built, the program's
  functions, methods, constants, closures and wrappers, each with its
  generics, bounds, parameters, return type, locals and its body, a tree
  of every node's kind, type and span with its callee, type arguments and
  patterns; `--std` prints std's functions in std's part. std's bodies are
  checked once for all the roots, but for a program that implements
  anything on a type it does not own, which is checked in full
  (5.3b, ADR 0056).
- **The self-hosted type checker, in `selfhost/`:** N checks a program's
  bodies as `nova-typeck` does, function for function: inference with
  its variables numbered in S0's order, expressions, calls and builtins,
  records, fields and methods, assignment and places, closures and
  functions as values, `?`, `.await`, `match` with its patterns,
  exhaustiveness and witnesses, `for`, destructuring `let`, views and
  components, and all 38 of the type checker's codes word for word with
  their notes, labels and fixes. `selfhost hir` prints the full dump, as
  `nova check --dump-hir` does; the differential compares them on std's
  three parts, every corpus root in three modes, the type checker's 832
  cases with both line endings, a type-level and a body-level fuzzer's
  programs, and programs nested 128 levels deep in every way that
  type-checks, or as deep as the parser takes it (64 levels of closures,
  127 of patterns in a `match` arm and of `for` loops), which N checks
  on a 1 MB stack. A change to the type checker now changes both
  compilers in one pull request (ADR 0056).
- **`nova check --dump-mir FILE…` and `--before-async`, hidden:** the
  native MIR of each program whose root is FILE, after the async
  transform, or before it with `--before-async`: the externs and every
  function monomorphization reached, its temps with their classes, its
  blocks, statements and terminators, then MIR's diagnostics. A root
  that does not run (a package's module) prints `runs=false`, and one
  that stops before MIR `checked=false`. std's checked bodies are kept
  once for all the roots and spliced into each program with their ids
  shifted, but for a program that implements anything on a type it does
  not own, or for every program when std alone gives a diagnostic or
  holds a test, which is checked in full. It takes no `--std`,
  `--target` or `--test`, is absent from `--help`, carries no stability
  promise and is taken only when `--dump-mir` comes first after `check`,
  by a parser of its own (5.4, ADR 0057).
- **The self-hosted MIR, in `selfhost/`:** N lowers a program natively
  as `nova-mir` does, function for function: monomorphization from
  `main` with S0's names and mangling, every reached function lowered to
  temps and blocks, the builtins, `match` by switches and chains,
  closures and functions as values, the async transform into poll
  functions and wrappers with an async `main`'s shim, and MIR's
  diagnostics in S0's order, word for word. `selfhost mir --std DIR
  [--before-async] FILE…` prints the same dump as `nova check
  --dump-mir`; the differential compares them on the corpus roots that
  run, the HIR cases that reach MIR, MIR's cases with both line endings,
  a MIR fuzzer's programs and programs nested 128 levels deep, which N
  lowers on a 1 MB stack. WASM's and test mode's MIR stay S0's. A change
  to MIR now changes both compilers in one pull request (ADR 0057).
  Nothing a user sees changes with 5.4: `nova check` gives what it gave,
  byte for byte, on every `.nova` file the repository tracks, and `nova
  test` and `nova build` on its 11 packages outside `crates/`; the
  packages under `crates/`, test fixtures, were not compared.
- **`nova check --dump-mir --ll FILE…`, hidden:** after the MIR of each
  program that lowered, after the async transform, its LLVM IR: `(Ll
  ok)` and the text `nova build --release` writes for it, byte for byte,
  or one line `(Ll error "…")` with the emitter's own words, as for a
  float `%`, which type-checks and which the emitter refuses. A program
  that did not lower prints none. It is refused with `--before-async`,
  is absent from `--help`, carries no stability promise and is taken
  only after `--dump-mir` (5.5a, ADR 0058).
- **The self-hosted `.ll` emitter, in `selfhost/`:** N emits a
  program's textual LLVM IR from its native MIR as `nova-codegen-llvm`
  does, function for function: the runtime functions' declarations with
  their symbols and signatures, every function's slots, blocks and
  instructions, the escapes, floats as their bits in hex, the string
  globals and the C `main`, and the emitter's errors word for word.
  `selfhost mir --std DIR --ll FILE…` prints the same dump as `nova
  check --dump-mir --ll`; the differential compares them byte for byte
  on the corpus roots that run, the HIR cases that reach MIR, MIR's
  cases with both line endings, among them `ir_tests.rs`'s sources and a
  float `%` case, a MIR fuzzer's programs and programs nested 128 levels
  deep, which N emits on a 1 MB stack. N is still built by Cranelift and
  needs no `clang`. A change to the emitter, to the runtime functions'
  symbols, signatures or order, or to the runtime's ABI as the emitter
  spells it now changes both compilers in one pull request (ADR 0058).
  Nothing a user sees changes with 5.5a: `nova check` gives what it
  gave, byte for byte, on every `.nova` file the repository tracks, and
  `nova test` and `nova build` on its 11 packages outside `crates/`; the
  packages under `crates/`, test fixtures, were not compared.
- **The self-hosted driver, `selfhost build` and `selfhost check`:**
  `selfhost build FILE [-o OUT] [--release] --std DIR` builds a program
  as `nova build --release FILE -o OUT` does, on Linux (macOS's linking,
  S0's line, has not yet run; the tests that link run on Linux only): its
  `.ll` written beside OUT as `<out>.nova.ll`, `clang -O2 -c` and `cc` run
  on it with S0's lines, the runtime found from `NOVA_RUNTIME_LIB` or
  beside the executable, `built OUT` printed, and S0's messages and exit
  codes on every failure; without `--release` it builds the same way.
  It refuses Windows with its own message. `selfhost check FILE --std
  DIR` prints each diagnostic's code and locus, `error[CODE]: MESSAGE`
  and `  ┌─ PATH:LINE:COL`, then `ok: FILE` or `Error: found N
  error(s)`. std is read only from `--std`; there is no project mode
  (5.5b, ADR 0059).
- **S1 builds the golden suite, in CI:** a new step of the Selfhost
  job's Linux leg installs `clang-18` 18.1.3 and runs
  `s1_builds_the_golden_suite`: the self-hosted compiler, built by the
  Rust one, builds every golden program the release walk builds with its
  own `selfhost build`, runs each with the walk's stdin and variables
  against its `.stdout`, and holds each binary equal, byte for byte, to
  `nova build --release`'s for the same `-o` basename. The walk's tables
  are now one file both test files include. A main-step test,
  `the_ci_step_names_every_clang_test`, holds the step's `--exact` names
  to the tests `selfhost.rs` ignores as needing `clang`, since a name
  that matches no test would run nothing (ADR 0059).
- **Two probe tests** hold N's `build` and `check` to S0's on the same
  inputs: the same stdout, exit code and files left behind, and N's
  stderr equal to S0's cut to each diagnostic's header and loci and to
  anyhow's error. `n_build_and_check_answer_as_s0_does` runs 45 cases
  with no `clang` in `selfhost.rs`'s main step on all three systems, 8
  of them on N alone with N's lines pinned;
  `n_build_answers_as_s0_does_with_clang` runs 10 with it, and N's
  `build` with no runtime, with a runtime two directories up and without
  `--release`, in the new step. What cannot match (clap's usage text,
  Windows, a signal's status text, `check`'s snippets) is listed in ADR
  0059. Nothing a user sees changes with 5.5b: S0's sources are
  unchanged, so `nova build` and `nova check` are too.
- **The bootstrap gate, in CI:** a new step of the Selfhost job's Linux
  leg, after the golden step, runs `the_bootstrap_holds_s1_s2_s3`. The
  Rust compiler's `nova build --release` builds the self-hosted compiler
  into stage 1. Stage 1's own `build` then builds it into stage 2, and
  stage 2's into stage 3, in that order, with one `-o` basename and one
  runtime archive. The self-hosted compiler's `.ll` of itself must be
  the same from all three compilers, and stage 1, stage 2 and stage 3
  must be the same binary, byte for byte. A mismatch is reported by the
  `.ll`'s line, `define` and block, or by both binaries' sizes and first
  differing offset, and the files are kept. The step prints `cc`'s and
  `ld`'s versions. `the_ci_step_names_every_clang_test` now holds both
  clang steps, each to `NOVA_REQUIRE_CLANG: "1"`, `NOVA_CLANG: clang-18`
  and its Linux-only `if:`, with no `continue-on-error:` or `shell:` key,
  no `--skip` and nothing but test names after `--exact`, and the
  bootstrap step to `--nocapture` and both versions; a main-step test
  holds the two reports and the four comparisons (5.6a, ADR 0060).
- **ADR 0060, the bootstrap gate and its tolerances:** there is no
  tolerance on the bytes, under four conditions: one `-o` basename, one
  `clang` (18.1.3), one runtime archive, and one `cc` and `ld` within a
  job. It records what varies the binary and what does not, why the
  Cranelift-built stage 1 is not the chain's start, and a search of the
  self-hosted compiler for `Map` iteration that could reach its output.
- **`selfhost/README.md`:** what the self-hosted compiler is (in the
  repository, not shipped), its commands and their usage lines, how to
  build stage 1, 2 and 3 by hand and compare them, how its tests run,
  and the rule that the two compilers change together in one pull
  request.

### Changed

- **Methods are checked in declaration order.** The type checker checks
  a program's functions, then its methods, then its constants, each in
  the order they are declared, and then std's, so the errors inside
  methods are reported in the order the methods are written, where they
  came in an order of their own before. Closures and functions used as
  values are numbered in the same order, the program's before std's, and
  their numbers show only in the names of the symbols they compile to.
  One more order moves with it: when a program makes std's own code
  report errors, which a known bug lets an impl on a std type do (ADR
  0056 §4), the errors in the program's methods and constants now come
  before every error in std's code, where they came after those in std's
  functions.
- **Deeply nested source is now P0002, not a crash.** Past 128 levels of
  nesting, "this is nested too deeply (more than 128 levels)" at the token
  where the limit was crossed; the parser stops there, so it is the
  file's last error and the items before it are kept. A level is an
  expression, a type or a pattern inside another, a prefix operator's
  operand, an `else if`, each further operator of a binary chain, each
  further operator of a postfix chain (a call directly after any `.`
  postfix counts with it: `.f(…)`, `.await(…)` and `.0(…)` are one each),
  each further `?` of an optional type `T?`, an item inside a block, or a
  view's children; the outermost is level 0, so
  128 nested parentheses, blocks, calls, `if`s or types parse and 129 do
  not. A call's arguments are a level deeper than the call, so after a
  name a chain of 129 method calls without arguments parses and 130 does
  not, and of 128 with arguments parses and 129 does not; a router built
  as one chain from `Router::new()`, a route a `.get("/", h)`, parses 127
  routes and not 128; a parameter's type `Int` with 129 `?`s parses and
  with 130 does not. Counting postfix chains, which the 5.1 spec's levels
  do not name, is the user's ruling of 2026-10-31, and it covers a type's
  `?`s by the same principle: uncounted, 40,000 of them overflowed `nova
  fmt --check` even on the 64 MB thread (ADR 0052).
  Before, a debug `nova check` aborted with a stack overflow: it passed
  230 nested parentheses and aborted at 240, passed 190 nested `if`s and
  aborted at 200, passed a chain of 750 operators and aborted at 800, and
  passed a chain of 500 method calls and aborted at 600. But for the test
  cases written to sit at the limit, the deepest file in the repository
  nests 25 levels. `ParseError::code` gives P0002 or P0001, and every
  caller attaches it.
- **Every command runs its pipeline on a thread with a 64 MB stack,** as
  do the language server's checker and `nova dev`'s rebuilds, so the
  depth limit, not the platform's main-thread stack (1 MB on Windows),
  decides what deeply nested source meets. A decimal number of 4,000
  characters no longer overflows `nova` on a 1 MB main thread (ADR 0051's
  known bug), though one of 210,000 digits or more still aborts a debug
  build's 64 MB thread, `logos`'s per-digit recursion being no level of
  the limit, and shorter ones lex in time quadratic in their length
  (20,000 digits take about 8 s). A panic prints and exits 101 as
  before; `nova run` still runs the program on the main thread, the stack
  it has when built (ADR 0052).

- **The newline rule.** In a block, a line break ends an expression
  before a `(`, a `[` or a binary `-`: the token begins the next
  statement or match arm. A `return` or `break` at the end of a line
  takes no value, wherever it is, so `(return` / `x)` no longer parses.
  Every other operator, and `.`, continue the line before, as before, and
  inside parentheses, brackets, arguments, record literals and the heads
  of `if`, `while`, `for` and `match` a `(`, `[` or `-` on a new line
  continues as before. This implements the master spec's "newline
  terminates statement". **One way a program changes meaning:** a line
  that starts with `(`, `[` or `-` and meant to continue the line before
  now begins a statement; E0103 warns at each such place. No file in the
  repository changes, and every `.nova` file in it parses to the same
  tree, with no split for E0103 to warn at; of the two new warnings,
  only E0102 fires, twice, at the parser fixture `sum_type.nova`, whose
  variants hide std's.
- **`nova fmt`** keeps a `;` the author wrote before a statement that
  starts with `(`, `[` or `-`, and after a statement that ends in a bare
  `return` or `break`, however deep (`let f = || return;`), and adds none
  where there was none, so a program's statements and warnings
  are as they were; it no longer prints a `,` before an arm that starts
  with `(`, `[` or `-`. A long chain with a `-` in it now breaks after
  each operator, so no line starts with `-`; other chains still break
  before each operator. A `view`'s children keep their `;` rule.
- **The lexer marks each token that follows a line break,** a comment
  holding one included, and a lone `\r` counting as one: `lex` returns
  `Tokens`, which reads as a slice of the tokens, and `parse` takes it.
- **A `match` with a nested, or-, range or tuple pattern, or a guard,
  lowers to MIR by test chains:** the scrutinee once, then each arm's tests
  in order, each projection once, a failed test or a false guard jumping to
  the next arm; or-patterns join where they succeed. A match whose arms are
  all flat lowers exactly as before, to one `switch`, so no existing
  program's code changes. No MIR statement is new, so no backend changed.
  `hir::Pattern` is recursive (`Variant { fields }`, `Tuple`, `Or`, `Range`,
  `LitChar`) and `hir::Arm` has a `guard`.
- **A bare name inside a variant pattern that names a variant now matches
  that variant, as in Rust, and so a program can run differently:** before
  5.0b a variant's fields could only be names or `_`, so `Some(Red)` bound a
  local named `Red` and matched every `Some`; now it matches `Some(Red)`
  alone, so in `match c { Some(Red) => 1, _ => 2 }` a `Some(Green)` now
  takes the second arm, and exhaustiveness says nothing, since the `_`
  covers it. A name that is a variant of another type is E0001 there, with
  a note: to bind a value, use a lower-case name; a bare variant that has
  fields, `Some(Leaf)` for `Leaf(String)`, is E0016. No repository program
  wrote such a pattern. A new warning, E0104, marks a pattern binding whose
  name starts with an upper-case letter, most often a variant misspelt or
  not in scope (`Some(Rde)`, with "did you mean" for a near variant of the
  matched value's type, and a note to write `Tok::Eof` or import it for a
  variant of the matched sum that is not in scope), or a constant, which a
  pattern cannot match by name (a guard can); a name that starts with `_` is
  not warned about.
- **The lexer splits a float after a `.`:** `t.1.0` is `t`, `.`, `1`, `.`,
  `0`, by the source text, so `t.1.10` is `(t.1).10`. A float anywhere
  else, `0..1.5` included, is unchanged. `Tokens::plain_decimal` says
  whether an integer is written in plain decimal digits.
- **CI:** `nova fmt --check` covers `selfhost/` with `std/` and
  `examples/` (ADR 0051).
- **CI:** the `test` job's Linux leg runs on `ubuntu-24.04`, installs
  Ubuntu's `clang-18` and asserts that it is 18.1.3. With
  `NOVA_REQUIRE_CLANG=1` and `NOVA_CLANG=clang-18`, a new test,
  `release_golden_suite`, builds every golden program of `tests/runtime/`
  but the nine its exclusion table names with `--release`, through
  `clang`, runs it and compares its output; elsewhere it skips (ADR 0048).
- **An array has a type head,** `hir::TyHead::Array`, so impls on `[T]` are
  looked up as other types' are, after an array's built-in `len`; an
  unknown method on an array is E0014 as before, its fix now offering the
  impls' methods with `len`. Ten std-only builtins are new, `STD_ONLY`
  growing from 90 to 100: `str_as_bytes` and `int_to_char`, register
  moves, `str_is_float` and `float_to_bits`, runtime calls natively and
  shim entries on WASM, and the six process builtins below.
- **On WASM, the shim's `str_to_float` gives `-nan` a NaN with its sign
  bit set,** as Rust's parser does natively; before, it dropped the sign,
  which no program could see until `to_bits`. The NaN is read from a
  one-element `Float64Array` made from its bits, since V8's optimising
  tiers turn an expression `-NaN`, or any whose every value is a NaN, into
  the positive NaN once the code is hot.
- **std's new inherent methods take a call before a program's trait
  method of the same name, and a program's own inherent method of that
  name is E0074.** `String`'s `byte_len`, `byte_at`, `byte_slice`,
  `parse_int`, `parse_int_radix` and `parse_float`, `Char`'s `to_int`,
  `Float`'s `to_bits`, `Vec`'s `at`, `last` and `to_array`, and an array's
  `iter` and `slice` are std's inherent methods now, and `Vec::from_array`
  its inherent function. A program whose `impl Size for String { fn
  byte_len … }` made `"é".byte_len()` run its trait's method runs std's
  now, as in Rust, and the new warning E0105 marks the hidden method, with
  how to reach it: through a function generic over the trait, whose
  `x.byte_len()` is the trait's, or by renaming it. A static trait
  function `from_array` on `Vec<Int>` is warned of too: the path
  `Vec::from_array(…)`, E0011 before, since `Vec` alone could not pick the
  impl, is std's now, and the trait's is reached through a function
  generic over the trait, as before; a trait method and a std function
  of which only one takes `self` never meet, and draw nothing. E0105 marks
  a hide by any of std's inherent methods a program can call, older ones
  such as `Vec`'s `iter` or `Map`'s `len` too, private ones included,
  since a method's privacy is not enforced at a call. A program's own
  `impl String { fn byte_len … }`, which compiled before, is E0074, as is
  an `impl<T> [T]` that defines `iter`, `slice` or arrays' built-in
  `len`. E0074 between two inherent impls labels both now, the program's
  impl as the primary label when the other is std's.
- **A method's name in a diagnostic** is the source's type where the
  resolver's mangled one showed: `[T]::slice`, `[Int]::bump` and
  `[Vec<Int>]::bump` for an array's (E0016, E0060), not `Arr_T.slice` or
  `[Vec_Int]::bump`, and `Vec::at` for a generic type's, not `Vec_T.at`.
  A plain type's stays `P.of`.
- **An array in an interpolation** is E0013 as before, without the advice
  to implement `Display`, which a trait impl on an array cannot do.
- **Calling `char_to_int`, `int_to_char`, `str_from_chars`,
  `str_as_bytes`, `str_is_float`, `str_to_float` or `float_to_bits` by
  name** is E0001 as before, std's alone having them, now with a note
  naming the public form, such as `c.to_int()`, where "did you mean"
  offered `char_from_int` for `char_to_int`.
- **Six std-only builtins run programs and read the environment,** on
  `std/fs`'s wire contract: `process_run`, a status code, then
  `process_take_status`, `process_take_stdout` and `process_take_stderr`,
  and `process_env` and `process_current_exe`, whose text and errors go
  through `fs_take_string` and `fs_last_error_message`.
- **`release_golden_suite` sets environment variables on a program** its
  `RELEASE_GOLDEN_ENV` table names, as it gives standard input:
  `process_env` reads one.
- **A glob import's E0002s come out in declaration order.** When `import
  m` brings in names the importing module already has, the "is already
  defined or imported in this module" errors follow the order `m`
  declared those names in, its values first, then its types, then its
  traits, where they followed a hash map's order before (spec
  `docs/superpowers/specs/2026-11-02-phase-5-2-the-loader-and-the-resolver-design.md`
  §3.1). The errors themselves are unchanged.

### Fixed

- **`return` inside a closure** checks against the closure's return
  type, not the enclosing function's.
- **`nova build` on Windows with a runtime built by Rust 1.100** failed to
  link, with LNK2019 for `WaitOnAddress`, `WakeByAddressSingle` and
  `WakeByAddressAll`: the linker is now also given `synchronization.lib`.
- **A `nova` without a runtime of its own, run from a cargo build
  directory**, looks for the runtime library in the directory above a
  `build/` among its four nearest directories too, where Rust 1.100's
  cargo runs integration tests (`<profile>/build/<package>/<hash>/out/`);
  it looked only in its own directory and the two above it, which found
  nothing there.

## [0.4.0] - 2026-10-23

**Phase 4, "Frontend / WASM", is complete**, within the boundary
`docs/adr/0047-phase-4-boundary.md` records. This is the `v0.{phase}.0`
milestone `nova-spec/00-MASTER-SPEC.md` §7 reserves for a completed phase.
Nova builds a program for WebAssembly, with `std/dom`, `std/ui` and its
router, components, `nova dev`, and server rendering, hydration and
static generation, as far as that ADR's inventory records. The gate
examples `examples/06-counter-spa` and `examples/07-fullstack-blog` work
in Chromium, in CI's `browser` job, and in the maintainer's own browser,
built from `main`. Lighthouse's median Performance score is 100 on each
of their public pages, three runs each with its mobile preset; CI's run
of the 4.8 pull request printed the medians as
`06 / 100, 07 / 100, 07 /posts/1 100, 07 /login 100`
(https://github.com/Sakeerin/nova/actions/runs/39891767287). Each item
the ADR lists as left out is on its backlog. `nova --version` now reports
0.4.0.

**Recorded 2026-10-25 (branch
`claude/loving-archimedes-frtf5q-48-records`):** `v0.4.0` is published:
- the tag `v0.4.0` and its GitHub release (run 40063515984);
- the 20 crates, `nova-codegen-wasm` on crates.io for the first time
  (run 40074121811);
- the VS Code extension 0.4.0, in the Marketplace and Open VSX;
- "Release gate", which passed all six jobs (run 40107204392).

The maintainer installed the published `nova` and built both examples
with it. `docs/adr/0047-phase-4-boundary.md`'s "The gate's record" has
each run and the check.

### Added

- **`nova build --target wasm`, and its alias `nova bundle`,** compile a
  program to WebAssembly: `dist/` holds `index.html`, `app.js` and
  `app.wasm`, which run in a browser, or under Node with `node
  dist/app.js`, and a `package.json` that tells Node `app.js` is a module.
  A program may use the whole language, async included, and std's core,
  bytes, collections, strings, fmt, task, sync, time, json and log; hello
  world is about 4 KB gzipped. Under Node a panic exits with status 134, as
  natively, and a trap such as a division by zero with 132 (ADR 0039).
- **Async on WASM:** an `async fn main` returns to JS while its tasks wait
  on timers, and each timer runs the next turn; a turn also returns after
  about 10 ms of work. `block_on` works too, but holds the page while it
  waits (ADR 0040).
- **A collector on WASM:** mark-sweep between turns, on the native
  collector's page design. In a program with an `async fn main`,
  `NOVA_GC_DEBUG` writes the native collector's line under Node, and
  `NOVA_GC_STRESS` collects at the end of every turn, where natively it
  collects at every allocation (ADR 0040).
- **`nova check --target wasm`** checks a program against WASM's std and
  rules: an `extern` block is E0090, and a name from a std module WASM
  lacks is E0092, naming the module.
- **`std/dom`** builds and changes a page from a program built for WASM:
  elements and text, attributes and properties, listeners, selectors,
  `location` and `history`, timers, and an async `fetch`. A program
  imports it with `import dom`; it is std's first module outside the
  prelude. A collection releases a JS object's handle once no value holds
  it, and each outermost call from JS, such as a click, is a turn, so the
  collector runs in a program whose `main` is synchronous too, once it adds
  a listener, a timer or a `fetch` (ADR 0041).
- **A CI job drives a WASM program in Chromium** through Playwright, which
  only that job installs.
- **`std/ui`:** signals, effects and memos, with owners that dispose of
  what they made and run its cleanups, and `batch` and `root`. `set` runs
  the effects that read a signal before it returns, each once. Views are
  values the builders of `std/ui/html` make, `div([class("x")],
  [text("hi")])`, with `show` and `for_each` for parts that change;
  `mount` keeps one up to date in the page on WASM, and `render_to_string`
  writes one as escaped HTML on either target. A program imports them with
  `import ui` and `import ui::html` (ADR 0042).
- **Component syntax:** `component Name(params) { … }` is a function that
  returns a `View`, and `view { … }` writes one as elements, text and
  views: `div(class: "c") { text("Count: ${count.value()}") }`. An
  element's named arguments are its attributes, `value` its property and
  `on_click` its handler; a text or attribute that is not a literal follows
  the signals it reads. Elsewhere `component` and `view` stay names, but
  for the two cases ADR 0043 names (RFC 0001, ADR 0043).
- **`||` is a closure with no parameters**, `let f = || 1`, wherever an
  expression starts.
- **`nova build --target wasm` finishes the bundle:** a project's own
  `index.html` is copied into `dist/`, `public/` becomes `assets/`, and
  `manifest.json` lists what was built; `--release` runs `wasm-opt -Oz`
  when it is on `PATH`. The generated page has `<div id="app"></div>`,
  and loads `/app.js` by its absolute path.
- **`examples/06-counter-spa`**, the smallest WASM frontend, 21 KB
  gzipped.
- **`std/ui/router`:** `Router(routes)` shows the component of the first
  `Route` whose path matches the URL's hash, `#/posts/1`, and
  `HistoryRouter(routes)` the one matching its path, `/posts/1`, through
  the history API. A path holds `:name` parameters, which `use_params()`
  reads, and the route `*` matches every location; `use_query()` reads the
  query, and `navigate(to)` goes to a path. `link(to: "/posts/1") { … }` is
  an `<a>` whose plain click goes to its route without loading the page; a
  click with a modifier key or another button, or on a link with a
  `target`, is the browser's. A program imports it with `import
  ui::router`; natively the location is `/` (ADR 0044).
- **`nova dev`** builds a program into `dist/`, as `nova build --target
  wasm` does, and serves it on `127.0.0.1`, on port 3000 or the one
  `--port` names, printing its URL; `--open` opens a browser. When a source
  changes, it builds again and reloads the page, or shows the build's
  errors over it until a good build. A path with no `.` in its last piece
  that names no file, nor a directory with an `index.html`, gets the page,
  so a `HistoryRouter` page can be reloaded,
  with the generated page or a page of the project's own that loads
  `/app.js` by its absolute path; a path that leaves `dist/`, or a request
  whose `Host` is not the server's, is refused (ADR 0044).
- **`Event.modified()`** in `std/dom`: whether Ctrl, Meta, Shift or Alt was
  down, or a mouse button other than the main one was pressed.
- **`nova build --ssr` and `--ssg`:** a project with `src/server.nova`
  beside `src/main.nova` builds its client into `dist/` and its server
  into `target/debug/<name>-server`; `--ssg` then runs the server once,
  which writes `dist/<path>/index.html` for each route other than `*` with
  no parameter, already rendered, and lists the pages in `manifest.json`
  (ADR 0045).
- **Hydration:** `render_hydratable(f)` writes a view as HTML a client can
  adopt, and `hydrate("#app", App)` adopts it in the page: the server's
  nodes stay, and their effects and handlers start.
  `hydrate_with("#app", fallback, App)` reads the server's data, written as
  JSON into the page just after its root, with `FromJson`, or uses
  `fallback` when the page holds none, as under `nova dev`. A page whose
  nodes differ from the view says so with `console.error`, and is built
  again (ADR 0045).
- **`std/ui/ssr`,** which a native program imports with `import ui::ssr`:
  `serve(Site { … })` serves a built `dist/` and renders each other `GET`
  into its `index.html`, with `404` for a path no route but `*` serves;
  `page`, `page_with` and `document` render a page to a string, for a
  server written by hand (ADR 0045).
- **`with_location`, `found` and `static_paths`** in `std/ui/router`:
  render a router at a given path, tell whether a route other than `*`
  serves a path, and list the routes other than `*` with no parameter.
- **`Server::fallback` and `Server::listen_on`** in `std/http`: a handler
  for every `GET` no route matches, and serving a listener the program has
  already bound, such as one on port 0.
- **`console_error`** in `std/dom`.
- **A CI test of SSR and SSG in Chromium,** `tests/browser/ssr.mjs`: a
  server-rendered page and a statically generated one hydrate without
  making their nodes again.
- **Routes by method in `std/http`:** `post`, `put`, `delete` and
  `route(method, pattern, handler)` beside `get`, with patterns whose
  `:name` pieces the handler finds in `req.params`, as in
  `.get("/posts/:id", |req: Request| …)`. A path is matched without its
  query, decoded, as `std/ui/router` reads one. A request whose path a
  route matches with another method gets `405 Method Not Allowed`, with an
  `allow` header (ADR 0046).
- **`Request::query()`, `form()` and `cookies()`** read a request's query,
  the fields of a form a browser posted, and its cookies, by name.
- **Cookies and redirects:** `Cookie::new(name, value)`, `HttpOnly` and
  `SameSite=Lax` unless changed, and `Cookie::expired(name)`;
  `Response::with_cookie(c)`, one `set-cookie` header per cookie;
  `Response::html(status, s)`; and `Response::redirect(location)`, a
  `303 See Other`.
- **`Dist` in `std/ui/ssr`:** the built site, for a server written by hand
  that serves it beside routes of its own. `Dist::open(dir)` reads it,
  `file(req)` answers a request for one of its files, and
  `respond(status, page)` answers with a page (ADR 0046).
- **`std/fs::rename`,** which replaces the file at its destination, on
  Windows too.
- **`pbkdf2_sha256` and `pbkdf2_sha256_verify`** in `std/crypto`, for
  storing and checking a password, through `ring`, already a dependency.
- **`Bytes::to_hex` and `bytes_from_hex`,** on both targets.
- **`examples/07-fullstack-blog`,** a blog that a visitor reads and
  comments on, and that its admin writes: a server on `std/http` that
  renders every page, and a client that hydrates it, with plain HTML forms,
  signed session cookies, CSRF tokens and PBKDF2 password hashes, and its
  posts in a JSON file. `nova build --ssr` builds it, and
  `fullstack-blog-server --set-password <name>` sets its admin's password
  (ADR 0046).
- **A CI test of the blog in Chromium,** `tests/browser/blog.mjs`: every
  page hydrates in place, the admin creates, edits and deletes a post, a
  script in a title or a comment stays text, and a form without its CSRF
  token is refused.
- **Lighthouse in CI, Phase 4's gate measured,**
  `tests/browser/lighthouse.mjs`: the `browser` job installs Lighthouse
  13.5.0 and runs it three times on each of 06's `/` and 07's `/`,
  `/posts/1` and `/login`, with its mobile preset, and fails when a page's
  median Performance score is under 95, a run fails, or a page gets other
  than three runs; each page's line gives its runs' benchmark indexes,
  Lighthouse's measure of the host's speed. The rules it
  applies, the pages, the runs, the median and the verdict, are tested
  first without Lighthouse, under `node --test`
  (`tests/browser/lighthouse.test.mjs`). Where 4.8 was built, every
  page's median was 100: the prototype's runs all scored 100, and the step
  run again, 94 runs in all, gave one 93, a run of 07's `/` (ADR 0047).
- **A CI test of release builds with binaryen's `wasm-opt`:** the same job
  builds 06 and 07 with `--release`, checks that `wasm-opt` ran and made
  each `app.wasm` smaller, and drives both builds in Chromium.
- **`gate.sh` builds its new project for WASM** too, so CI's install and
  package jobs, the release's smoke test and the Release gate test a
  packaged and an installed `nova` on WASM: `dist/` holds the page, the
  shim, the module, the manifest and the `package.json` that makes the
  shim a module to Node, the module begins with WASM's magic number, and,
  where `node` is on PATH, `node dist/app.js` prints what the native
  build prints. With `--node`, which CI's install and package jobs
  and the release's smoke test pass, and the Release gate when the tag's
  `gate.sh` takes it, from `v0.4.0` on, a PATH without `node` fails it.
- **A "Web" section in the README and in `nova-cli`'s README,** which
  crates.io shows: `nova build --target wasm`, `nova dev`, `--release` and
  `wasm-opt`, `--ssr` and `--ssg`, `std/ui` and its modules, `std/dom`,
  which std's documentation site leaves out, and the two examples.

### Changed

- **The names `dom` and `ui` are std's:** a project's module named either,
  which an `import` reaches, is E0093, and `nova new`, a manifest and
  `nova publish` refuse either as a package name.
- **`nova-codegen-wasm` is published** with the next release: 20 crates.
- **`nova fmt` prints `||`** for a closure with no parameters, where it
  printed `| |`, and puts `;` before a statement that begins with `||`.
- **`nova build --target wasm --release` builds** where it was refused.
- **A record named `view` can no longer be written as a literal**, as
  `view {` where an expression starts begins a view (ADR 0043).
- **`examples/06-counter-spa`'s README runs it with `nova dev`**, where it
  built it and served `dist/` with another server.
- **`Request` has a `params` field and `Response` a `cookies` field,** so
  a `Request` or `Response` literal must name it (ADR 0046).
- **`Server::get` takes a pattern, and the query no longer takes part:**
  `/add` now matches `/add?x=1` and `/add/`, and `/posts/:id` matches
  `/posts/7`.
- **A request to a path a route serves with another method gets `405`,**
  with an `allow` header, where it got `404`, `HEAD` included; and a `GET`
  of a path only a route of another method matches no longer reaches the
  `fallback`.
- **The status line names 301, 302, 303, 401 and 403** by their reason
  phrases, `303 See Other` where it was `303 Redirection`.
- **`nova build --help`** says that `--release` optimizes `app.wasm` for
  size with binaryen's `wasm-opt`, where it named `wasm-opt -Oz`.
- **`nova-cli`'s description and keywords on crates.io** name WebAssembly
  and the web; the keyword `wasm` replaces `formatter`.

### Fixed

- **`nova build --target wasm --release` with binaryen's `wasm-opt` on
  PATH** failed for every program: it passed `-Oz` alone, and `wasm-opt`
  refuses the `memory.copy` and `memory.fill` the backend writes unless
  bulk memory is enabled. It now passes `--enable-bulk-memory` too, and
  `--ssr` and `--ssg` with `--release` build their client the same way.
  With binaryen 132, 06's client is 11,974 bytes gzipped by zlib at level
  9, from 20,997, and 07's 27,510, from 49,472 (ADR 0047).

## [0.3.2] - 2026-10-14

A patch release for the VS Code extension: its display name is **Nova
Language Tools**. The Marketplace refused `0.3.1`'s display name, `Nova`:
two other extensions are called `nova` and `NOVA`, and it compares
display names without regard to case. `0.3.1`'s extension reached neither
store. `nova` itself is unchanged; `nova --version` reports 0.3.2.

### Changed

- **The VS Code extension's display name is Nova Language Tools.** Its ID
  stays `sakeerin.vscode-nova`: install it with
  `code --install-extension sakeerin.vscode-nova`, or find **Nova
  Language Tools** by `sakeerin` in the Extensions view. If you installed
  `0.3.0`'s `.vsix`, uninstall it first:
  `code --uninstall-extension sakeerin.nova`.

## [0.3.1] - 2026-10-13

A patch release for the VS Code extension: it is in the Marketplace and
Open VSX as `sakeerin.vscode-nova`, because the Marketplace refused the
name `nova` that `0.3.0`'s extension had
(`docs/adr/0037-phase-3-boundary.md`). `nova` itself is unchanged;
`nova --version` reports 0.3.1.

### Changed

- **The VS Code extension's ID is `sakeerin.vscode-nova`.** Install it
  with `code --install-extension sakeerin.vscode-nova`, or find **Nova**
  by `sakeerin` in the Extensions view; its display name stays Nova. If
  you installed `0.3.0`'s `.vsix`, uninstall it first
  (`code --uninstall-extension sakeerin.nova`): VS Code counts the two
  IDs as two extensions that claim the same settings and command, so
  whichever starts second fails, and the one left running may be the old
  one.

## [0.3.0] - 2026-10-12

**Phase 3, "Tooling", is released.** This is the `v0.{phase}.0`
milestone `nova-spec/00-MASTER-SPEC.md` §7 reserves for a phase:
`nova fmt`, `nova lsp` and the VS Code extension, packages with
`nova.toml`, `nova add` and a git-backed package index, `nova doc` and
doc tests, and `nova` itself on crates.io, with install scripts for
Linux, macOS and Windows. The Phase 3 gate runs on this release, as it
must: it installs what the release published. Its result, and the
boundary Phase 3 closes within, will be recorded in
`docs/adr/0037-phase-3-boundary.md`. `nova --version` now reports
0.3.0.

### Added

- **Projects.** `nova new <name>` and `nova init [--name <name>]` write a
  project: `nova.toml`, `.gitignore`, `README.md`, and a `src/main.nova`
  whose one test passes. With no file argument, `run`, `build`, `check` and
  `test` find the project by walking up to the nearest `nova.toml`. In a
  project, `build` writes `target/debug/<name>`, or `target/release/<name>`
  with `--release`.
- **`nova.toml`** is parsed by `nova-pm`: `[package]`, where `name`,
  `version` and `edition = "2026"` are required, plus `[dependencies]` and
  `[dev-dependencies]`. Diagnostics point at the key or value at fault
  (M0001–M0004), and unknown keys warn (M0006). Nothing resolves
  dependencies yet, so a declared one is an error (M0005).
- **An installed `nova` needs nothing beside it.**
  - A release-profile build, which is what `cargo install` makes, builds
    the runtime library and embeds it, gzip-compressed.
  - `nova` unpacks it to `~/.nova/runtime/<version>-<crc32>/` the first
    time it links; `NOVA_HOME` moves that directory.
  - `NOVA_RUNTIME_LIB` still comes first, and `NOVA_EMBED_RUNTIME=1` or `0`
    overrides the profile.

  ADR 0027.
- **`nova version`** prints the version, the target `nova` was built for,
  and whether it carries its runtime.
- **Releases.** Each `v*` tag gets a GitHub release with an archive per
  target and `SHA256SUMS`. The archives are smoke-tested on the three
  targets the runners execute. Pull requests that change how `nova` is
  built run the same workflow, without the publish.
- **CI** installs `nova` on all three systems and runs the gate script,
  `.github/scripts/gate.sh`, against it.
- **`std/` is the crate `nova-std`,** so `cargo package` keeps std's
  sources.
- **ADR 0026** records Phase 3's scope.
- **`nova fmt`** prints Nova source in one fixed layout: the project's
  `src/`, or the files and directories given; `--check` lists each file that
  would change and exits 1; `--stdin` formats standard input.
  - It keeps every comment and the author's parentheses, and each file's
    line endings unless `.editorconfig` says otherwise.
  - It refuses, and leaves the file untouched, any output that would change
    the program or lose a comment: every run parses its own output again.
  - `nova-fmt`'s library offers the same through `format`, `format_file`
    and `format_text`, for 3.2's language server.

  ADR 0028.
- **Doc comments.** `///` before an item, a trait or impl member, a record
  field, a variant or an extern function documents it. Anywhere else it is
  an error.
- `nova_lexer::lex_with_comments` returns the tokens and every comment.
- **`nova lsp`**, a language server over stdio.
  - **Diagnostics.** Whole projects are re-checked on every edit and on
    every watched change on disk, including unsaved buffers.
  - **Completion.** After `.`, fields and methods (std's included).
    Elsewhere, the locals, the names in scope, the primitive types and the
    keywords. It works in a file that has syntax errors.
  - **Formatting.** It formats through `nova-fmt`, with `.editorconfig`.

  Edits and completions take at most 200 ms on `examples/05-json-api`
  (ADR 0029).
- **`tools/vscode-nova/`**, the VS Code extension: the language, a
  grammar, and a client for the installed `nova lsp`. Each release attaches
  its `.vsix`.
- **`nova_driver::analyze`** runs the front end over editor buffers and
  past errors, for the language server.
- **`nova-fmt`'s `format_buffer`** formats an editor's text as
  `format_file` would format the file.
- **Packages with path dependencies** (ADR 0030).
  - `geom = { path = "../geom" }` in `[dependencies]` makes `import geom`
    reach that library's `src/lib.nova`. A `-` in a name becomes `_` in
    its import.
  - Each package's files are its own: two packages may each have a
    `utils.nova`, and so may one package's `src/` and `tests/`.
  - M0007–M0013 report a bad path, a misnamed or non-library dependency,
    a cycle, two packages with one name, an import-name clash, and a
    package with no target. E0004 reports a file and a dependency with
    one name.
- **`nova add <name> --path <dir> [--dev]`** and **`nova remove <name>
  [--dev]`** edit `nova.toml`, keeping its comments and layout.
- **`nova new --lib`** and **`nova init --lib`** make a library, with a
  test in `tests/`.
- **`nova test` runs `tests/*.nova`.** A test there is named
  `<file>::<function>`.
- **`nova check`** checks the library as well as the program.
- **The language server** follows packages. A dependency's problems show
  on the manifest's entry for it, and a project's `nova.toml` gets its
  own diagnostics.
- **The package index** (ADR 0031).
  - `json = "1.4"` in `[dependencies]` resolves against the index that
    `NOVA_INDEX` names, by default `Sakeerin/nova-index` on GitHub. One
    version of each name per build, recorded in `nova.lock`.
  - `nova run`, `build`, `check` and `test` download what the lock names
    into `~/.nova/registry/`, checked against its SHA-256. With the lock
    and the cache complete, they need no network.
  - M0014–M0017 report a package the index lacks, a conflict, an
    unreadable lock, and a path dependency in a package to publish.
- **`nova add <name>[@<req>]`** adds a dependency from the index, writing
  the version it resolved. **`nova update [<name>]`** and **`nova fetch`**
  move and download locked versions.
- **`nova package`** packs a library reproducibly and verifies it.
  **`nova publish`** publishes it, to a local index or to GitHub.
  **`nova login`** stores the GitHub token it needs, read from a pipe.
- **The language server** re-checks when `nova.lock` changes, and leaves
  downloaded packages alone.
- **Navigation in the editor.** `nova lsp` answers:
  - hover: a name's declaration, a local's inferred type, and `///` docs;
  - go to definition: into other modules, dependencies, and std, whose
    sources are written to `$NOVA_HOME/std/`;
  - find references;
  - rename.

  Rename covers the owning project, a trait method with its impls, and
  shorthand fields. It refuses, saying why, a rename that would change
  what a name means. ADR 0032.

- **Fixes and colour in the editor.** Diagnostics suggest fixes: make a
  local mutable, import a name, "did you mean", make an item public,
  and remove an unreachable arm. `nova check` prints each as a `help:`
  line, and `nova lsp` offers each as a quick fix. `nova lsp` also
  organizes imports, the dependencies first and then the project's own
  modules, and colours every name by what it means. ADR 0033.

- **`nova doc`** writes a project's documentation site to
  `target/doc/`: a page per module, each item's signature as written
  with every name linked, its `///` docs as Markdown, a search box and
  light and dark themes. The site carries the dependencies the program
  uses and std. `--std` writes std's site alone, and `--open` opens
  it. Every run checks the site's links. ADR 0034.
- **std is documented:** every public item has `///` docs, which
  hover shows too, and every module `//!` docs.
- **`examples/05-geometry`,** a program and the path library beside
  it.
- **Each release attaches std's documentation site.**
- **Doc tests.** `nova test` runs the Nova code examples in a library's
  docs, after its unit and integration tests, each as a test named by
  the item it documents and the example's line. `nova test --doc` runs
  them alone, and `nova test --doc --std` runs std's. A `# ` line in an
  example runs but is not shown, and a compile error in an example
  points at its line in the doc comment. ADR 0035.
- **std's examples:** every module's docs have an example that runs,
  and so do 15 items' docs. `examples/05-geometry`'s library has two,
  which CI runs with the installed `nova`.
- **Install scripts.** Each release attaches `install.sh`, for Linux and
  macOS, and `install.ps1`, for Windows. They install the latest
  release's `nova`, or the version `NOVA_VERSION` names, into
  `~/.nova/bin` (`$NOVA_HOME/bin`), after checking its archive against
  the release's `SHA256SUMS`. The new `nova` must run before it replaces
  the old one, so one that cannot start on the machine replaces nothing.
  `install.ps1` adds the directory to the user's PATH, and `install.sh`
  prints the line to add. The release workflow runs both on its own
  archives. ADR 0036.
- **"Publish to crates.io",** a workflow run only by hand, on a release's
  tag, publishes the 19 crates `nova` needs in dependency order. Before
  the first upload it stops if crates.io has any of the names under
  another owner than the repository's. It skips a crate crates.io
  already has at the version and waits out its rate limit, so a run
  that stopped can be started again.
- **"Release gate",** a workflow run only by hand, installs a released
  `nova` from crates.io and with the install script, on Linux, macOS and
  Windows, and runs the gate on each.
- **"Packaged nova (os)"** in CI packages the 19 crates on three systems,
  installs `nova` from the packages as crates.io would, and runs the gate
  on it.
- **The crates' READMEs and licence texts.** `nova-cli` has a README of
  its own, its crates.io page, and the other 18 share one. Each of the 19
  carries both licence texts.
- **The extension's CHANGELOG,** which the Marketplace shows.
- **The release runbook,** `docs/releasing.md`: every step of a release,
  each marked where it stops for the maintainer's word.

### Changed

- **Organize imports keeps the comments that start a file** above the
  imports, even when the first import is removed or moved.
- **The import fix steps over block comments:** after an import whose
  line opens one, and above a first item one sits on.
- **A panic answering code actions or semantic tokens** no longer ends
  the language server.
- **`nova init --lib` in a package without a library** says how to add
  one: write `src/lib.nova`. It still refuses a directory that has a
  `nova.toml`.
- **`ignore` code blocks are highlighted as Nova** in `nova doc`'s site.
  An info string's empty words are dropped, so a block whose info string
  is `,text` is `text`, no longer Nova.
- **Hover leaves out an example's hidden lines,** as the site does.
- **The crates' metadata:** the real repository and homepage,
  `https://github.com/Sakeerin/nova`; descriptions that name Nova and say
  the libraries are internal; keywords and categories on `nova-cli`.
- **`nova-bench-http`, `nova-bundler`, `nova-codegen-wasm` and
  `nova-test` are `publish = false`,** since `nova` does not need them.
- **One workspace version,** in `[workspace.package]`, with exact pins
  between the crates in `[workspace.dependencies]`.
- **The templates `nova new` and `nova init` write are in `nova fmt`'s
  layout,** so a new project passes `nova fmt --check`. What a new
  program prints is unchanged.
- **The Linux release archive is built on Ubuntu 22.04,** so its `nova`
  runs with glibc 2.35 and later, not only with 24.04's 2.39; the release
  workflow checks it.
- **`nova fmt` keeps a blank line between imports,** as gofmt does, and
  sorts each group of imports on its own (ADR 0028).
- **E0060's note gives way to its fix.** Where a `let` or a parameter
  can be made mutable, `nova check` prints ``= help: make `x` mutable``
  in place of the note advising `let mut`, and the language server's
  published message loses that note too. A match binding, a `for`
  variable and `self` keep the note.
- In a project, `nova build` without `-o` writes `target/debug/<name>`,
  or `target/release/<name>` with `--release`, instead of `<file stem>` in
  the current directory. Outside a project, and with a file argument,
  nothing changes.
- `nova-pm` no longer depends on `serde`, `toml`, `anyhow` or `tracing`.
- `////` is a plain comment. It used to lex as a doc comment that no file
  could contain.
- An unterminated `/*` is an error, `UnterminatedBlockComment`, instead of
  silently commenting out the rest of the file.
- A `where` clause takes a trailing comma.
- `std/` and `examples/` are formatted with `nova fmt`, and CI checks that
  they stay so.
- The parser keeps an unfinished `foo.` as a field access with an empty
  name, after the same P0001. Parsing continues past it, so a few broken
  programs report fewer follow-on errors.
- An entry without `fn main` is E0601, even when a module it imports
  declares one. That module's `main` used to run.
- An import matches a file's name in its exact case on every system, so
  `import Utils` no longer loads `utils.nova` on Windows or macOS.
- A file argument directly in a package's `src/` or `tests/`, such as
  `nova run src/main.nova`, is a module of that package: it reads the
  manifest and sees the dependencies, and a broken manifest stops it. So
  `nova check src/lib.nova` checks the library as a module, where it used
  to report E0601. Any other file argument is unchanged.
- A declared dependency is no longer M0005 "cannot be used yet": a path
  dependency resolves, and a version-only one is M0005 "a registry
  dependency".
- `nova run` and `nova build` in a library without `src/main.nova` say
  so, and a package with neither target is M0013.
- A version-only dependency is no longer M0005 "a registry dependency":
  it resolves against the index, and M0005 means an entry the cache
  cannot satisfy, with `nova fetch` to fix it.
- `nova run`, `build`, `check` and `test` sync a package's dependencies
  first, and a sync's errors stop them before compiling.
- A warning in a downloaded dependency is not shown.

### Fixed

- **A test program may hold a closure,** or a function passed as a
  value. `nova test` used to fail to build it, with an internal codegen
  error.

## [0.2.0] - 2026-10-06

**Phase 2, "Standard Library Core", is complete**, within the boundary
`docs/adr/0025-phase-2-boundary.md` records. This is the `v0.{phase}.0`
milestone `nova-spec/00-MASTER-SPEC.md` §7 reserves for a completed phase.
Every module group on the master spec's Phase 2 list ships, as far as that
ADR's inventory records; `examples/05-json-api` serves 10k+ req/sec on the
development host the gate was measured on; and the gate examples 03, 04 and
05 exist and pass. Each item the ADR lists as not built is on its backlog,
or mapped to Phase 3 or Phase 6. `nova --version` now reports 0.2.0.

### Added
- **Phase 2's boundary is recorded, and two standard-library modules are
  documented.** `docs/adr/0025-phase-2-boundary.md` takes Phase 2's promises
  item by item from the master spec's §3, `docs/phase-2-plan.md` and
  `nova-spec/60-EXAMPLES.md` §3 to §5, adds the larger gaps in
  `nova-spec/20-STDLIB.md`'s own sections, and says whether each shipped and
  where it is recorded. What it lists as not built is on an unscheduled
  backlog, except `salsa` and fuzzing, which map to Phase 3 and Phase 6. The
  ADR makes three decisions: the hand-written parser stays, the four alpha
  tags stand in for per-sub-phase tags, and "benchmark hardware" means this
  development host. `nova-spec/20-STDLIB.md` gains §18 `std/strings` and
  §19 `std/bytes`. Dated notes point at the ADR from the master spec,
  `docs/phase-2-plan.md` and the specs for the lexer, parser, runtime,
  codegen, testing and standard library. The Phase 0 guides no longer name
  chumsky, `inkwell`, `tokio`, `salsa`, `hyper` or MMTk as what an existing
  crate uses, and the parser's rustdoc no longer claims chumsky.
- **`crates/nova-bench-http` can vary two request inputs: `--header
  NAME:VALUE` (repeatable) and `--body-bytes N`.** Each is validated — a
  header needs a non-empty, space-free name and a colon, neither half may
  carry CR or LF, and a body is bounded at `std/http`'s own
  `max_body_bytes` of 1048576 so an operator's typo is not allocated
  before any server sees it. An explicit `content-length` header is
  refused outright, because one that disagrees with `--body-bytes`
  measures framing confusion and one with no body at all makes the server
  wait for bytes that never arrive. **With neither flag the request is
  byte-identical to the 36 bytes every previously recorded figure was
  taken with**, and a test asserts those exact bytes.
- **`docs/benchmarks/profile-http-head.nova`, a tracked profiling
  harness.** It times `parse_offsets` against `parse_request_head` across a
  header sweep in a compiled binary; the difference is materialisation in
  isolation. It is tracked because the harness that produced this
  project's existing per-call figures lived outside the repository and no
  longer exists, so those figures cannot be reproduced from a checkout.
- **A source guard pins where a `NovaStr`'s pointer may be written.**
  Since every string header became a leaf, a `ptr` pointing into another
  GC object would not keep it alive.
  - The test `only_the_two_builders_write_a_novastr_ptr` scans the
    production code of every `.rs` file under the runtime's `src`. It
    finds them by walking the directory at test time, so a new module is
    covered.
  - It fails on a `.ptr =` assignment outside `alloc_str_object` and
    `nova_rt_str_new`, a `.ptr` whose address is taken, a `NovaStr` struct
    literal or `impl` block, or any production call to `nova_rt_str_new`,
    the way a zero-copy slice would reach it.
  - Seven mutants each fail it: a new module file, a slice through
    `nova_rt_str_new` and a write through `addr_of!(..).cast_mut()` are
    among them. A `.ptr ==` comparison passes, as it should.
  - It is a text scan, not a proof; its doc names some of what it cannot
    see.

  The rule that `gc_str_filled`'s `fill` does not allocate is now
  documented as a convention, not an invariant.
- **`examples/03-http-server`, the Phase 2 gate in `nova-spec/60-EXAMPLES.md`
  §3, beside `examples/03-producer-consumer`.** It serves `/`
  (`Hello from Nova!`) and `/health` (`{"status":"ok"}`) on port 3000. On
  SIGTERM or SIGINT (Ctrl+Break or Ctrl+C on Windows) it stops accepting,
  finishes requests already in flight, and exits 0; a second signal ends it
  at once. End-to-end tests on all three CI operating systems drive both
  routes, a body on a keep-alive connection, pipelining, a malformed
  request, a request that straddles the signal, a stalled request dropped
  at its deadline, a taken port, and the second signal. The listing is kept
  as aspiration; the substitutions are in
  `docs/superpowers/specs/2026-10-04-examples-03-http-server-design.md` §3.
- **`std/http` gains a router: `Server` with `new`, `get`, `dispatch` and
  `listen`, and a `Response::json` constructor, all written in Nova.**
  Handlers are `fn(Request) -> Response`. `listen` polls the shutdown flag
  every 100 ms, bounds every read and the response's write by a 10 s
  per-request deadline, and answers pipelined requests in order.
- **The runtime can be asked to stop: a process-wide shutdown flag behind
  one new `STD_ONLY` builtin, `shutdown_requested()` (`STD_ONLY` 77 → 78).**
  Its first call installs a SIGTERM/SIGINT handler (Unix) or a
  console-control handler for Ctrl+Break/Ctrl+C (Windows); the handler only
  stores an atomic. A second signal takes the default action, and an
  inherited SIGINT or Ctrl+C ignore stays ignored. Programs that never call
  it keep every signal's default action. See
  `docs/adr/0022-process-shutdown-signals.md`.
- **`examples/04-todo-cli`, the Phase 2 gate in `nova-spec/60-EXAMPLES.md`
  §4.** It keeps a todo list in `todos.json` in the working directory, with
  `add <title>`, `list` and `done <id>`. End-to-end tests on all three CI
  operating systems run the add → list → done → list cycle under `nova run --`
  and as a built executable. They also cover a Thai title, a corrupt
  `todos.json` (refused with exit 1, the file untouched) and the usage error
  (exit 1). The listing is kept as aspiration; the substitutions are in
  `docs/superpowers/specs/2026-10-05-examples-04-todo-cli-design.md` §3.
- **`examples/02-fibonacci` meets its gate for the first time:** `nova run --
  20` prints `fib(20) = 6765`. With no argument it prints `fib(10) = 55`, where
  it used to print `fibonacci(10) = 55`.
- **`std/process`: `args()` and `exit(code)`, over three new `STD_ONLY`
  builtins (`STD_ONLY` 78 → 81).** `args()[0]` is the program: the source file
  under `nova run`, the executable when built. `exit` flushes stdout and ends
  the process with `code`, without joining running tasks. See
  `docs/adr/0023-program-arguments.md`.
- **`nova run [FILE] -- ARGS` passes arguments to the program.** Without `--`,
  `args()` is `[FILE]`.

### Measured
- **Eager header materialisation and body accumulation now carry figures.**
  Ten-header materialisation measures **21.3 to 22.1 microseconds**
  isolated. The long-standing inferred ~18 microseconds and the "three or
  more allocations per header" that reading the source suggests instead
  **bracket that measurement rather than either matching it**, so neither
  allocation count is established — and a cost consistent with ~900 ns per
  allocation is consistent with other mechanisms of similar size anyway.
  Serial-against-isolated amplification for the same nine headers is
  **2.23x to 2.94x** on matched populations. That falls inside the 2.0x to
  3.2x band `examples/05-json-api/BENCHMARK.md` records but **does not
  confirm it**: that band was inferred for response-side work on a
  different server. Body accumulation is **sublinear, not triangular**, at
  about 1.0 to 1.3 ns per byte in the upper range — but this generator
  delivers the whole body in one write, so the triangular worst case, which
  needs a dribbling peer, is not exercised and remains unmeasured. Method,
  limits and every reading are in `docs/benchmarks/README.md` under
  "Differential decomposition, 2026-09-29".
- **`examples/05-json-api`'s empty-store control moved across the
  100-microsecond line.** Four fresh-process readings give 96.15 to 99.26
  microseconds per request, all clearing 10k req/sec, against the 105.3 to
  115.1 previously recorded on a binary of the same byte size. Pooled, that
  control spans a 1.20x range straddling the criterion. **So the standing
  claim that the absolute criterion is unreachable by response-path work
  alone is no longer supported by that control — nor is it refuted.** An
  empty store is not the gate's workload, and the gate's own figure is
  unchanged: it remains measured and not met.
- **The collector's cost is measured at the gate's own workload, and
  removing it does not reach the gate.** At ten users, disabling collection
  raises `examples/05-json-api` from 2981.1–3410.3 to 4892.4–5561.1
  req/sec, ranges disjoint: **88.8 to 155.6 microseconds per request, 30%
  to 46% of throughput.** With no collection at all the server still needs
  179.8–204.4 microseconds per request, **1.8x–2.0x over the budget**. The
  cost scales mostly with bytes allocated rather than with collection
  count. An 82- to 94-fold cut in collections cuts total collector time by
  only 8.5% to 23%, and throughput does not move. **The live set's growth
  over a run follows the load generator's warmup boundary.** In one run
  per arm, moving `--warmup` moved the step, and with no warmup there was
  no step. The roughly 11,600 objects added when 200 connections close
  and 200 open stay live for the rest of the run; what holds them is the
  next entry. The figures come from an instrumented runtime that is
  **not on `main`**. The patch, method and limits are in that example's
  `BENCHMARK.md` under "AMENDMENT 2026-09-30".
- **What holds them: a spawned task that is never joined stays a collector
  root for the life of the process.** `examples/05-json-api` spawns each
  connection's task and drops the `JoinHandle`. For a spawned task, the
  executor's root on its state is released only by `JoinHandle::join`
  (through `task_release`). `block_on` releases only the root task it
  spawns itself, and `std/task` has no detach. In one run per arm, the
  registered-root count rose by the number of connections that closed
  (200 and 50), about 58 objects each. An experiment-only switch that
  releases the root at completion removed the step, and the old tasks'
  state was freed. That switch breaks `block_on`'s own take and is not a
  fix. Whether the retention costs throughput is not established. Details
  are under "FURTHER AMENDMENT 2026-09-30" in
  `examples/05-json-api/BENCHMARK.md`. **Fixed since: see `### Fixed`
  below.**
- **What one request allocates on the collector's heap, measured.** On
  `examples/05-json-api`, with no warmup so the whole load is counted, a
  ten-user request allocates 38,330-38,372 bytes in 963.0-963.1 objects
  through `gc::alloc`; Rust-side allocations are not counted. An
  empty-store request allocates 5,900-5,954 bytes in 173.8 objects, so
  serving ten users adds about 79 objects and 3.2 KB per user. Each extra
  request header adds about 17 objects, nearly independent of the header
  value's length (16.93 to 17.08 objects per header over 4 to 32
  characters). 77% of a ten-user request's objects are 16 bytes or
  smaller, carrying 29% of its bytes. Which code allocates them is the
  next entry. From scratch instrumentation that is **not on
  `main`**; details are in `examples/05-json-api/BENCHMARK.md`,
  "AMENDMENT 2026-09-30 (alloc-per-request)".
- **Which functions make those objects, measured one at a time.**
  `stringify` of a string allocates about ten objects plus one per
  character: 11 at 1 character, 25 at 13 and 66 at 52. Its two calls per
  user, on the name and the email, make about 55 of the 79 objects per
  user. The per-character object is `Vec::get`'s `Some`, one 16-byte
  allocation per call (0.993 measured), which `stringify`'s string path
  makes once per output character. All of the ~17 objects per extra header
  are inside `parse_request_head`, though about 20% of the per-header bytes
  are not. `json_response` plus `to_bytes` is about 93 objects at both body
  sizes measured. The isolated counts reproduce the server's to within
  about 34 objects per request, which fall outside the three pieces
  measured. Details are in `examples/05-json-api/BENCHMARK.md`,
  "AMENDMENT 2026-09-30 (alloc-attribution)".
- **Where a request's time goes, measured.** On `examples/05-json-api`
  after the n-ary interpolation change, with scratch timers and a
  calibrated allocation sample, a ten-user request's 211-238 microseconds
  split as follows: collector 40%; everything else (compiled code,
  runtime helpers, the scheduler, the profiling's printing) 22-23%; socket
  read and write calls 20%, about 3 per request at 14-16 microseconds each;
  allocation outside collection 16-17%, at 66-77 ns per allocation; and
  idle readiness wait under 0.5%. Collection plus allocation is 118-136
  microseconds, over the 100-microsecond budget on its own. With both
  removed, the rest sums to 93-102, about the whole budget. So unless
  allocation falls almost to nothing, socket calls or everything else must
  fall too. Details are in
  `examples/05-json-api/BENCHMARK.md`, "AMENDMENT 2026-10-01
  (noncollector-cost)".
- **Where one collection's time goes, measured.** Scratch phase timers ran
  on the ten-user workload in six fresh processes, as two sets of three.
  Collection time splits as follows:
  - sweep: 42-46%;
  - mark: 27-28%;
  - clearing marks and rebuilding the sorted index: 24-27%, most of it
    the sort.

  The sweep, the mark clearing and the index rebuild together take 69-71%
  in every run. All three are work over every object on the heap, about
  three quarters of which were allocated since the last collection. In the
  three runs with request counts, the collector cost 94-102 microseconds
  per request, about the whole 100-microsecond budget. Its largest phase,
  the sweep, was 43-46 of that, with `dealloc` at 42-49 ns per freed
  object. The other set measured `dealloc` at 26-35 ns. The two ranges are
  disjoint, and four other measures also differ between the sets
  for no known reason. No collection threshold was varied, so how this
  split changes with collection frequency is not measured. Details are in
  `examples/05-json-api/BENCHMARK.md`, "AMENDMENT 2026-10-01
  (gc-phase-cost)".
- **The size-class page heap roughly doubles `examples/05-json-api`'s
  throughput.** At ten users, alternated fresh-process readings went from
  3983.0-4411.0 to 7559.7-9129.2 req/sec, ranges disjoint, a gain of 1.71x
  to 2.29x. That is 109.5-132.3 microseconds per request, so the gate's
  absolute criterion is now short by 1.10x-1.32x. (Superseded on
  2026-10-02 by the gate remeasurement below, "(gate-remeasure)", and
  again by "(gate-remeasure-2)".)
  - Peak working set fell from 12.0-12.2 MB to 9.3-10.0 MB.
  - In a profiling build of the change:
    - the collector costs 11.6-12.9 microseconds per request, against
      93.8-101.6 in the earlier gc-phase-cost profiling build, and marking
      is now 84-86% of it;
    - an allocation costs 29.8-34.9 ns, against 65.6-77.4 measured with a
      bracket that held extra counter work, so not all of that drop is the
      change;
    - no object took the large path.

  Collection plus allocation is 27.1-31.0 microseconds of a request there.
  Subtracting them leaves 87.9-94.5, derived rather than measured and
  including the profiling's own overhead. That is nearly the whole budget
  on its own. Details are in
  `examples/05-json-api/BENCHMARK.md`, "AMENDMENT 2026-10-01
  (gc-page-heap)".
- **What the rest of a request is made of, split.** After the page heap,
  a ten-user request in a profiling build splits as follows:
  - everything else, derived by subtraction (compiled code, runtime
    helpers, the scheduler, the profiling's own cost and any OS time on
    other threads): 49.7-52.5 microseconds, 41-42%;
  - the one socket write per request: 35.5-38.6, 30%;
  - allocation: 14.3-16.8, 12-13%;
  - the collector: 11.6-12.0, 9-10%;
  - the OS call of the one read that returns data: 3.6-4.0;
  - the OS calls of the 0.98 reads per request that find nothing waiting:
    1.5-1.7 in all;
  - the readiness wait: about 1.

  The write alone costs more than the gate's remaining gap, 12.4-28.7
  microseconds over budget in the plain build. It costs about ten times a
  data read, and why is not measured. Details are in
  `examples/05-json-api/BENCHMARK.md`, "AMENDMENT 2026-10-01
  (remainder-split)".
- **Where the server thread's time goes, by function.** A scratch sampling
  profiler walked the server thread's stack about 650 times a second over
  three ten-user runs. `users_json` is 39% of the thread's time, and within
  it `std/json`'s `quote` alone is 25-28%: it rebuilds each string one
  character at a time. The rest of the picture:
  - the socket send path: 37-38%;
  - `gc::alloc`, collection inside it included: 23-24%;
  - the system heap, used by the runtime's string helpers: 10-11%, which
    no earlier counter isolated;
  - request-head parsing: 1.8-2.0%.

  Nova's generated functions have no Windows unwind info, so the sampler
  walked them by frame pointer. Details are in
  `examples/05-json-api/BENCHMARK.md`, "AMENDMENT 2026-10-02
  (sampled-profile)".
- **`quote`'s fast path, measured.** Per call, `stringify` on a string with
  nothing to escape went from 747-824 to 402-459 ns for a 13-character
  name, and from 986-1024 to 408-431 ns for a 17-character email. An
  escaped string, the control, went from 1029-1080 to 1066-1140 ns,
  overlapping.

  Ten-user `examples/05-json-api` throughput rose from 8603.0-9340.5 to
  9954.7-10806.2 req/sec, ranges disjoint. Two of the three after readings
  exceed 10,000 req/sec under the file's 15 s method. Neither gate
  criterion was measured: not the 10k at the 30 s runs used before, and
  not the Bun ratio. Details are in `examples/05-json-api/BENCHMARK.md`,
  "AMENDMENT 2026-10-02 (quote-fast-path)".
- **The Phase 2 gate, remeasured on both criteria.** This used the
  2026-09-11 method on `main` at `5efcc2e`: ten users, 200 connections,
  30 s after a 5 s warmup, four cells alternated, with the equivalence check
  passing first.
  - **The absolute 10k+ is not cleanly met.** Unpinned it ran at
    10250.0-10382.4 req/sec, both readings 2.5-3.8% above, a thin margin on
    two readings. Pinned to one core it ran at 8424.0-8520.1. Pooled, as
    the 2026-09-12 figure was, it spans 8424.0-10382.4, straddling 10k.
  - **The ratio against Bun is not met:** 0.70-0.79 pinned and 0.79-0.81
    unpinned, against 1.0, short by 1.24x-1.43x. Bun still sends a 37-byte
    `Date` header Nova does not, which favours Nova.

  **The gate's two statements now disagree, and under any reading that
  counts the Bun ratio it is not met.** `nova-spec/00-MASTER-SPEC.md`
  §3 and its five twins, `nova-spec/60-EXAMPLES.md` §5,
  `docs/benchmarks/README.md` and the status table at the top of
  `examples/05-json-api/BENCHMARK.md` carry dated amendments. The twins are
  `13-RUNTIME.md`, `20-STDLIB.md`, `docs/phase-2-plan.md` and ADRs 0018
  and 0019. Details are in "AMENDMENT 2026-10-02 (gate-remeasure)".
- **The server thread re-profiled after `quote`'s fast path.** The socket
  send path is now the largest item, at 38-39% of the thread. `users_json`
  fell from 39% to 33%, and `quote` from 25-28% to 16%. The
  per-character rebuild no longer appears. What remains on the Nova side:
  - half of `quote`'s cost is `s.chars()`, at 8%, which builds a character
    array only to scan it;
  - the header check `is_crlf_free` is 5%, mostly spent building character
    arrays;
  - `users_json`'s two-piece string growth through `nova_rt_str_concat` is
    8-9%.

  `gc::alloc` holds at 23-24%. Throughput varied 1.41x across three runs
  of one binary, while every share in the record's inclusive table stayed
  within 1.5 points. Details are in
  `examples/05-json-api/BENCHMARK.md`, "AMENDMENT 2026-10-02 (reprofile)".
- **`nova_rt_str_chars` writing straight into GC memory, measured.** Per
  call, `chars()` went from 160-201 to 33-38 ns on a 13-character string
  and from 164-226 to 35-43 ns on a 17-character one. `stringify` on a
  clean name went from 348-368 to 215-258 ns. All three are disjoint.

  The ten-user server's ranges overlap over six alternated pairs, so no
  server gain is claimed: before 9597.7-11933.1 req/sec, after
  10308.3-11824.1. After was faster in 5 of the 6 pairs, and its mean was
  6.0% higher. Details are in `examples/05-json-api/BENCHMARK.md`,
  "AMENDMENT 2026-10-02 (str-chars-direct)".
- **Each json-api server measured beside a fixed-response variant.**
  Unpinned, Nova's json-api ran at 11392.3-13400.0 req/sec and Bun's twin
  at 11834.1-12844.0, a ratio of 0.943-1.043 round by round and 0.89-1.13
  from the ranges' extremes. Part of that move from 0.79-0.81 is Bun
  reading lower than in "(gate-remeasure)". This is not a gate
  measurement: there were no pinned cells, and the gate's recorded status
  stood until "(gate-remeasure-2)", the next bullet.

  Within Nova, the fixed path is most of a request: 52.1-57.5 us of
  74.6-87.8, with response building 22.1-32.3 us by round. Against Bun,
  only the totals compare like for like. Building the request object
  falls on opposite sides of a split at Bun's static route, unless that
  route also builds one, which was not checked. Details are in
  `examples/05-json-api/BENCHMARK.md`,
  "AMENDMENT 2026-10-02 (fixed-vs-json)".
- **The Phase 2 gate remeasured on `cdaea7e`.** This used
  "(gate-remeasure)"'s four-cell method, with three replicates per cell.
  - The absolute criterion is met in all six Nova readings: pinned
    10986.5-12403.2 req/sec, unpinned 10768.5-12126.4.
  - The ratio against Bun is not met. Unpinned it is 0.854-0.976, with the
    ranges disjoint. Pinned it is 0.715-1.334, straddling 1.0, because
    Bun's pinned readings spread 1.65x.
  - The gate is still not met.

  Details are in `examples/05-json-api/BENCHMARK.md`,
  "AMENDMENT 2026-10-02 (gate-remeasure-2)".
- **The fixed path measured against a native floor.** A scratch native
  Rust server in the shape of Nova's runtime was measured unpinned beside
  Nova's fixed variant and Bun's static route.
  - One `send` costs about 34 us or more on this host in plain Rust too:
    33.5-60.3 us per 50,000-response window after the warmup.
  - In this session Bun's static route ran within 2.3 us of native in two
    of three rounds, and 17.7 us slower in the first.
  - Nova's fixed path sat 3.2-16.8 us per request above native, round by
    round. That is about the size of the gate's remaining unpinned gap,
    3.1-12.4 us round by round in "(gate-remeasure-2)".
  - No effect of `TCP_NODELAY` was resolved.

  Details are in `examples/05-json-api/BENCHMARK.md`,
  "AMENDMENT 2026-10-02 (native-floor)".
- **Nova's fixed path profiled.** A sampled build of the fixed variant ran
  three times.
  - Socket system calls are 84.3-87.0% of its server thread. The send
    path alone is 68.8-70.4%.
  - Everything outside the system calls is 13.0-15.7%, 4.7-6.8 us per
    request. That is about the size of the gate's remaining unpinned gap,
    3.1-12.4 us round by round in "(gate-remeasure-2)". It includes
    `read_request`'s own work at 2.7-4.0 us and `gc::alloc` at 2.1-3.0 us,
    which overlap.
  - Response building holds two to five times as much, comparing across
    runs: 22.1-32.3 us per request in "(fixed-vs-json)".

  Details are in `examples/05-json-api/BENCHMARK.md`,
  "AMENDMENT 2026-10-02 (fixed-profile)".
- **A byte-level `String.join`, and `users_json` joining once, measured.**
  - Per call, `users_json` at ten users went from 10166-10337 to
    8205-8491 ns. A ten-part join went from 4987-6463 to 160-181 ns. Both
    are disjoint.
  - The ten-user server went from 10734.5-11382.1 to 11893.7-12269.5
    req/sec, disjoint after three pairs: 6.6-10.8% higher per pair.

  Details are in `examples/05-json-api/BENCHMARK.md`,
  "AMENDMENT 2026-10-02 (fast-join)".
- **The Phase 2 gate remeasured on `012ca55`, after the fast join.** This
  used "(gate-remeasure-2)"'s four-cell method, three replicates per cell.
  - The absolute criterion is met in all six Nova readings: pinned
    17682.5-18528.1 req/sec, unpinned 17400.4-20014.4.
  - The ratio against Bun is not met. Pinned it is 0.886-0.993, with the
    ranges disjoint. Unpinned it is 0.891-1.076, straddling 1.0.
  - Every cell, Bun's included, ran much faster than in earlier runs, for
    reasons not measured, so the absolute figures do not compare with
    them.
  - The gate is still not met.

  Details are in `examples/05-json-api/BENCHMARK.md`,
  "AMENDMENT 2026-10-02 (gate-remeasure-3)".
- **A byte-level `String.index_of` and `String.contains`, measured.**
  - Per call, a `contains` miss on `"application/json"` went from 168-390
    to 23-26 ns.
  - `Response.to_bytes` went from 2265-2278 to 1228-1331 ns, a 41.6-45.8%
    cut per pair. Both are disjoint.
  - The ten-user server's ranges overlap over six pairs, so no server gain
    is claimed: after was faster in 4 of 6, with a mean 1.7% higher.

  Details are in `examples/05-json-api/BENCHMARK.md`,
  "AMENDMENT 2026-10-02 (byte-search)".
- **The json-api re-profiled after three string changes.** A sampled
  build ran three times on `369a82c`.
  - Allocation is the largest Nova-side cost in two of three runs, and in
    all three once the collector's samples are set aside: `gc::alloc`,
    collection included, is 22.7-23.6% of the server thread, 12.0-13.3 us
    per request.
  - The collector, its callees included, is only 4.4-4.9 us of that.
    Allocation proper is 7.6-8.5 us.
  - Which allocation triggers a collection moves from run to run, so
    `Response.to_bytes`' share swung from 4.3% to 12.7%.
  - `user_json` is 8.8-9.5 us per request, `quote` 5.1-5.4 us of it.

  Details are in `examples/05-json-api/BENCHMARK.md`,
  "AMENDMENT 2026-10-03 (reprofile-2)".
- **A trimmed allocation path, measured and not landed.** One `HEAP`
  borrow per allocation and constant-size zeroing for the smallest slots
  were implemented and profiled alternately against the base.
  - Allocation proper ran at 13.9-15.1% of the server thread on the base
    and 13.7-14.0% on the branch, so no reduction is established.
  - The zeroing moved into `alloc_slot` rather than vanishing.
  - Only the four characterization tests written first landed: zeroing in
    every slot class, the crossing allocation, and the small/large
    boundary.

  Details are in `examples/05-json-api/BENCHMARK.md`,
  "AMENDMENT 2026-10-03 (alloc-fast-path)".
- **`std/json`'s `quote` as a runtime builtin, measured.**
  - Per call, `stringify` of a clean name went from 207.3-220.2 to
    102.6-118.0 ns, and of an escaped string from 517.2-538.1 to
    158.2-181.1 ns. `users_json` at ten users went from 7688.8-7921.8 to
    5331.9-5775.6 ns. All are disjoint.
  - The ten-user server went from 12322.9-12706.9 to 13506.0-13988.8
    req/sec over six alternated pairs, three in each order: 8.6-11.6%
    faster per pair, disjoint in both orders.

  Details are in `examples/05-json-api/BENCHMARK.md`,
  "AMENDMENT 2026-10-03 (json-quote)".
- **The Phase 2 gate remeasured on `7f2b85e`, after `json_quote`.** This
  used "(gate-remeasure-3)"'s four-cell method, with six rounds per cell
  instead of three, because after three the unpinned ranges overlapped.
  - The absolute criterion is met in all twelve Nova readings: pinned
    12010.9-14557.6 req/sec, unpinned 13200.4-15506.7.
  - The ratio against Bun is not established. Pinned it is 0.708-1.334,
    and unpinned 0.822-1.279; both straddle 1.0. Over the first three
    rounds alone, pinned was 1.010-1.269, wholly above 1.0.
  - Every cell, Bun's included, ran slower than in "(gate-remeasure-3)",
    for reasons not measured.
  - The gate is still not met.

  Details are in `examples/05-json-api/BENCHMARK.md`,
  "AMENDMENT 2026-10-03 (gate-remeasure-4)".

- **The Phase 2 gate remeasured on `1972b37`, the first run judged under
  ADR 0021.** Twelve paired rounds, the order alternating.
  - Nova's response was 676 bytes and Bun's 713, so the margin is about
    1.0547.
  - The ratio is inconclusive. Nova cleared the margin in 8 of 12 pinned
    rounds, where 10 are needed, though it was faster in plain req/sec in
    all 12, at 1.025-1.161 round by round.
  - The absolute criterion is met in all 24 Nova readings: pinned
    13086.8-25031.1 req/sec, unpinned 13463.0-24419.0. The upper ends are
    from rounds 9 and 10, when every reading, Bun's included, ran faster.
  - The gate is still not met.

  Details are in `examples/05-json-api/BENCHMARK.md`,
  "AMENDMENT 2026-10-03 (gate-remeasure-5)".
- **The json-api's server thread, sampled again after `json_quote`.**
  - `quote` fell to 4.1-4.4% of the thread, 2.0-2.1 us per request, from
    9.2-9.6%. Only 23.4-24.8% of `nova_rt_json_quote`'s samples land in
    its own code, the escaping loop and an inlined copy; 32.7-35.9% land
    in the system heap, for the Rust `String` it builds before copying
    into the GC heap.
  - The system heap is 4.7-4.9% of the thread. Its three largest callers,
    `nova_rt_json_quote`, `nova_rt_str_concat_n` and `nova_rt_int_to_str`,
    hold 3.5-3.6%, about 1.7 us per request.
  - Allocation, collection included, is 18.2-18.6% of the thread; the
    collector is 3.3-3.5 us of it.

  Details are in `examples/05-json-api/BENCHMARK.md`,
  "AMENDMENT 2026-10-03 (reprofile-3)".
- **String builtins writing straight into GC memory, measured.**
  - Per call, `stringify` of a clean name went from 103.5-111.6 to
    77.2-80.1 ns, and of an escaped string from 161.6-168.0 to 87.3-90.6
    ns. `users_json` at ten users went from 5307.7-5647.7 to 4054.6-4372.1
    ns. All are disjoint.
  - The ten-user server went from 14421.1-14720.4 to 15137.2-15481.7
    req/sec over six alternated pairs, three in each order: 4.2-6.7%
    faster per pair, disjoint in both orders.

  Details are in `examples/05-json-api/BENCHMARK.md`,
  "AMENDMENT 2026-10-03 (gc-direct-strings)".

- **The Phase 2 gate remeasured on `b24379e`, after the GC-direct string
  builtins, under ADR 0021.** Twelve paired rounds, the order alternating.
  - The margin was again 713/676, about 1.0547.
  - The ratio is inconclusive. Nova cleared the margin in 7 of 12 pinned
    rounds, where 10 are needed. Its pinned round ratios scattered from
    0.907 to 1.517; the host's speed also fell during the run, not
    steadily. Unpinned, which does not decide, it cleared the margin in
    all 12.
  - The absolute criterion is met in all 24 Nova readings: pinned
    14455.1-22200.2 req/sec, unpinned 14589.1-22089.4.
  - The gate is still not met.

  Details are in `examples/05-json-api/BENCHMARK.md`,
  "AMENDMENT 2026-10-03 (gate-remeasure-6)".
- **How far the pinned setup moves a ratio on its own, measured.** Two
  pinned readings of the same server, back to back, over six rounds.
  - In this run their ratios scattered about as much as Nova against Bun
    did in (gate-remeasure-6): a standard deviation of the log ratio of
    0.139, against 0.146. One pair carries most of it.
  - 9 of the 24 A/A pairs moved by more than ADR 0021's 1.0547 margin.
    Most pairs agree within a few percent; the largest ratios were 0.751,
    1.527 and 0.603.
  - The readings fall into separate speed levels, and every large move is
    between them.
  - Keeping the load generator off core 0 did not reduce the standard
    deviation or remove the large jumps, and throughput was lower with it.
  - It judges nothing.

  Details are in `examples/05-json-api/BENCHMARK.md`,
  "AMENDMENT 2026-10-03 (aa-noise)".
- **An interleaved-window gate method fails its validation.** Two
  servers alive at once, and four short load windows per round in ABBA
  order, were to replace ADR 0021's round structure if an A/A run passed
  marks fixed in advance.
  - It failed both. The standard deviation of the log A/A ratio was 0.094,
    against at most 0.07, and 12 of 24 A/A ratios were at or beyond the
    margin, against at most 2.
  - Two windows of the same server, about 10 s to 30 s apart, moved by
    more than the margin in 25 of 48 pairs, so throughput on this host
    moved within about 10 s.
  - ADR 0021 stands unchanged.

  Details are in `examples/05-json-api/BENCHMARK.md`,
  "AMENDMENT 2026-10-03 (aa-interleaved)".
- **The json-api's server thread, sampled again after the GC-direct string
  builtins.**
  - The system heap fell to 1.50-1.55% of the thread, from 4.7-4.9%.
  - Allocation, collection included, is 22.6-24.7%, 10.4-10.9 us per
    request; allocation proper, without the collector, is 7.4-7.5 us.
  - Inside `nova_rt_json_quote`, about half the samples now sit under
    `gc::alloc`, and no system-heap leaf remains.

  Details are in `examples/05-json-api/BENCHMARK.md`,
  "AMENDMENT 2026-10-04 (reprofile-4)".
- **What a ten-user request allocates, counted.** A scratch count by size
  class and scan flag, on `45d05b0`, three runs.
  - 300.91-300.94 objects per request; 66.98 of them leaves, 22.3%, which
    the code shows are all string and `Bytes` buffers.
  - 77.7% of objects are in the 16-byte class; no object is above 2,048
    bytes.
  - 11,742-11,758 bytes zeroed per request, 39.5-39.6% of them in leaves.

  Details are in `examples/05-json-api/BENCHMARK.md`,
  "AMENDMENT 2026-10-04 (alloc-mix)".
- **One allocation per runtime string, measured.**
  - A ten-user request allocates 233.94-234.00 objects, against
    300.91-300.94; about 71 literal headers per request are now leaves.
  - Per call, all four are disjoint. `stringify` of a clean email went
    from 79.7-82.8 to 65.4-66.6 ns, and `users_json` at ten users from
    4031.4-4578.2 to 3289.8-3383.4 ns.
  - The ten-user server's ranges overlap, 14892.1-15178.5 against
    14846.5-15874.0 req/sec over six alternated pairs, so no gain is
    claimed.

  Details are in `examples/05-json-api/BENCHMARK.md`,
  "AMENDMENT 2026-10-04 (one-alloc-strings)".
- **The json-api's server thread, sampled again after one allocation per
  string.**
  - Socket system calls are 71.1-72.0% of the thread; the send path alone
    is 60.6-61.2%, 25.2-25.5 us per request.
  - Everything outside the socket system calls is 11.6-12.0 us per
    request, against 17.4-18.2 in "(reprofile-4)"; without the socket
    libraries' own user-mode code, 11.0-11.4 against 16.8-17.6. The runs
    are about five and a half hours apart and the host's state was not
    recorded; the send path's cost rose and the receive path's fell, for
    reasons not separated. So the drop is not attributed to the code alone.
  - Allocation, collection included, is 15.7-16.4%, 6.5-6.8 us per
    request: the collector 2.6-2.7 us and allocation proper 3.9-4.2 us.

  Details are in `examples/05-json-api/BENCHMARK.md`,
  "AMENDMENT 2026-10-04 (reprofile-5)".
- **The Phase 2 benchmark gate for `examples/05-json-api` is met, on
  `6fda78b`.** The third run judged under ADR 0021, after one allocation
  per string.
  - Nova cleared the 1.0547 byte margin against Bun in all 12 pinned
    rounds, where 10 are needed, at round ratios of 1.061-1.261, median
    1.176. Unpinned, which does not decide, it cleared it in all 12 too.
  - All 24 Nova readings clear 10k req/sec: pinned 14198.0-16277.5,
    unpinned 15128.3-16301.7.
  - So both of the gate's statements are met, on this development host,
    Windows, with the load generator on the same machine.
  - This run's pinned round ratios scattered far less than
    "(gate-remeasure-6)"'s, a standard deviation of the log ratio of 0.054
    against 0.146, though not less than "(gate-remeasure-5)"'s 0.040, for
    reasons not measured. The verdict needed 10 of 12; the three closest
    rounds cleared the margin by 0.6%, 2.5% and 6.1%.

  Details are in `examples/05-json-api/BENCHMARK.md`,
  "AMENDMENT 2026-10-04 (gate-remeasure-7)".
- **What blocks the two Phase 2 gate examples that do not exist yet,
  `03-http-server` and `04-todo-cli`, is now inventoried construct by
  construct.** Neither `nova-spec/60-EXAMPLES.md` listing compiles as written:
  each stops on line 1 with `P0001` at `import std/...`. Measured on this
  development host, Windows.
  - §3's first gate clause is reachable in today's Nova: a `Server` router
    written in Nova served `Hello from Nova!` on `0.0.0.0:3000`. Its second
    clause, "exits cleanly on SIGTERM", is undefined, and the runtime observes
    no signal. [Amended 2026-10-04, branch `examples-03-http-server`:
    `examples/03-http-server` now exists, "exits cleanly" now means a graceful
    exit 0, and the runtime observes SIGTERM and SIGINT (Ctrl+Break and Ctrl+C
    on Windows) through an opt-in flag; see that example's bullet under Added.
    `04-todo-cli` still does not exist.]
  - §4's add → list → done → list cycle ran with one process per command,
    each command read from a file. What has no portable route is the
    program's arguments: there is no `args()`, and `nova run` cannot pass
    arguments through. Separately, `exit(code)` exists only through FFI.
    [Amended 2026-10-05, branch `examples-04-todo-cli`: `04-todo-cli` now
    exists, `std/process` gives `args()` and `exit(code)`, and `nova run`
    passes arguments through; see the bullets under Added.]
  - Found while probing, and not fixed here: a built (Cranelift) executable
    drops a trailing partial line written through std/io's
    `stdout().write(...)` when `main` returns, where `nova run` keeps it.

  Details are in
  `docs/superpowers/specs/2026-10-04-examples-03-04-inventory.md`.

### Changed
- **CI: the advisory GC-scan step runs every test binary, and clippy lints
  macOS.** The advisory `cargo test -- --ignored` step gained
  `--no-fail-fast`. Without it, ubuntu's run stopped at the first test binary
  with a failure, `nova-cli`'s `run_tests` (through `extern_ffi_run`, issue
  #3), before `nova-runtime`'s GC scan tests ever ran. Clippy gained a
  `macos-latest` leg, because `gc.rs` now has `#[cfg(target_os = "macos")]`
  code that no other leg compiles.
- **Each runtime string is one leaf GC object.** `String` and `Bytes`
  values made at run time were a scanned header over a separate leaf
  buffer; now the header and bytes share one leaf object, built by
  `alloc_str_object`. Literal headers are leaves too. Output is unchanged.
- **Five string builtins write their result straight into GC memory.**
  `json_quote`, `str_concat_n`, `str_join`, `str_concat` and `int_to_str`
  used to build a Rust `String` and copy it into a GC buffer. A new runtime
  helper, `gc_str_filled`, allocates the GC buffer at its exact final
  length and lets the caller write into it, saving a system-heap
  allocation, a free and a copy per call. The sources are now read after
  the result's allocation, kept alive by the conservative scan, and two
  `std/json` fixtures also run under `NOVA_GC_STRESS`. Output is
  unchanged. [Amended 2026-10-04: since one allocation per string, the GC
  buffer and its header are one object.]
- **The Phase 2 gate's ratio against Bun is judged by twelve paired
  rounds.** `docs/adr/0021-gate-ratio-paired-rounds.md` records the
  decision.
  - Each round is one Nova and one Bun reading back to back, pinned to
    core 0, and the order alternates between rounds.
  - A round counts for Nova only if Nova's req/sec is at least a margin
    times Bun's. The margin is Bun's response bytes over Nova's, never
    below 1.0, re-measured each run. On the sizes last measured it is
    about 1.055, because Bun's `Date` header favours Nova.
  - The ratio is met if Nova clears the margin in 10 or more of the 12,
    not met if it falls short in 10 or more, and inconclusive otherwise.
  - Unpinned rounds are reported and do not decide.
  - Within one run, the range-extremes reading used until now cannot
    resolve an overlap, because added readings only widen ranges.
    Earlier runs are not re-judged.
  - These files carry dated notes:
    - `nova-spec/60-EXAMPLES.md` §5 and `nova-spec/00-MASTER-SPEC.md`;
    - `docs/benchmarks/README.md` and `examples/05-json-api/BENCHMARK.md`;
    - `docs/superpowers/specs/2026-09-11-bun-ratio-design.md`.
- **`std/json`'s `quote` escapes in one runtime pass.** A new std-only
  builtin, `json_quote(s)` (`Builtin::STD_ONLY` 76 → 77), backs it. Its
  runtime function copies the string's bytes into one buffer, escaping as
  it goes. `needs_escape`, `escape_control` and `hex_digit` are gone.
  Output is unchanged.
- **`std/strings`' `String.index_of` and `String.contains` search bytes.**
  A new std-only builtin, `str_index_of(haystack, needle)`
  (`Builtin::STD_ONLY` 75 → 76), backs both. Its runtime function finds
  the first match with a byte search, then counts the characters before
  it. `contains` no longer allocates an `Option`. Results are unchanged.
- **`std/strings`' `String.join` copies bytes instead of characters.** A
  new std-only builtin, `str_join(sep, parts)` (`Builtin::STD_ONLY`
  74 → 75), backs it. Its runtime function copies every part and separator
  into one buffer sized up front. Output is unchanged.
- **`examples/05-json-api`'s `users_json` joins once.** It fills a
  `[String]` sized by `s.users.len()` and joins it with `","`, instead of
  appending two pieces at a time to a growing string.
- **`nova_rt_str_chars` builds a string's character array straight into
  GC memory.** It used to collect the characters into a Rust `Vec<char>`
  on the system heap and copy that into the GC array. It now counts them,
  allocates once and fills the array directly. Output, size and scan flag
  are unchanged.
- **`std/json`'s `quote` no longer rebuilds a string that needs no
  escaping.** It scans first for `"`, `\` or a control character below
  `0x20`. A string with none is returned in quotation marks by one
  interpolation, and any other string takes the old per-character loop
  unchanged. Output is identical. The escapes fixture gains boundary cases
  (`0x1f`, space and `~`, and an escapable character first or last). Each
  of the four weakening mutants run fails both string fixtures.
- **The collector allocates small objects from size-class pages.** Every
  object of 2048 bytes or less now takes a slot in a 64 KiB page of one of
  24 size classes, tracked by out-of-band allocated, marked and scan
  bitmaps.
  - Marking finds a slot by searching a directory of page bases, instead
    of a sorted index of every object rebuilt at each collection.
  - The sweep frees slots by bitmap instead of calling `dealloc` per
    object.
  - Up to 16 empty pages (1 MiB) are kept for reuse, and the rest go back
    to the system.
  - Larger objects keep a system allocation each.
  - The executor's state map is pruned once per collection
    (`task::prune_freed_states`), instead of once per freed object. So the
    collector no longer has a per-object notification hook, and ADRs 0009,
    0012, 0016 and 0017 and `nova-spec/13-RUNTIME.md` and `20-STDLIB.md`
    carry dated amendments saying so.

  `gc::alloc`'s signature, its callers and codegen are unchanged.
  `docs/adr/0020-size-class-page-heap.md` records the decision, and the
  measured effect is under `### Measured`.
- **String interpolation of three or more parts is joined once, not
  pairwise.** The MIR lowering used to make *n* - 1 calls to
  `nova_rt_str_concat` for an *n*-part interpolation, each building a new
  two-object string that copied everything built so far. [Amended
  2026-10-04: since one allocation per string, a runtime string is one
  object.] It now makes one
  `MakeArray` of the parts and one call to a new `nova_rt_str_concat_n`,
  which copies each part once. Two-part interpolations keep the pairwise
  call, and output is byte-identical. `user_json`'s 7-part interpolation
  falls from 18 objects to 9. On `examples/05-json-api` a ten-user request
  allocates about 105 fewer objects (620.6-620.9 -> 515.9-516.0), matching
  the 105 predicted from the code before the change was measured (104.8-105.0
  per alternated pair). Ten-user throughput rose
  from 3929.3-4071.1 to 4257.0-4770.4 req/sec, ranges disjoint in one
  alternated session. The gate is still not met. An existing flake, in
  which compiled child programs crash or exit with empty stderr under the
  parallel `nova-cli` suite, appears more often on this branch. It is
  present on `main` too. The extra load from the two new tests is
  consistent with the higher rate, but that is not established. Details are in `examples/05-json-api/BENCHMARK.md`, "AMENDMENT
  2026-10-01 (nary-interpolation)".
- **`std/json`: draining a `Vec` no longer allocates an `Option` per
  element.** `vec_chars_to_string` and `vec_to_array` read the vector's
  backing array directly instead of calling `Vec::get`. Their loops run
  only below `len`, so `get` could never return `None` there, and each
  `Some` was a 16-byte heap object. `stringify` of a string now allocates
  exactly its output length fewer objects: 25 -> 10 at 13 characters, 66
  -> 12 at 52. On `examples/05-json-api` a ten-user request allocates about
  342 fewer objects (962.4-963.2 -> 620.8-621.0), and ten-user throughput
  rose from 3098.1-3290.1 to 3798.1-4217.1 req/sec, ranges disjoint in one
  alternated session. The gate is still not met. Output is unchanged. The
  two mutations, a space in place of each character and `Null` in place of
  each element, fail 8 and 2 of the JSON tests respectively. Details are in
  `examples/05-json-api/BENCHMARK.md`, "AMENDMENT 2026-09-30
  (json-drain-no-option)".
- **`std/json`: a scalar fast path for `stringify`.** A top-level scalar --
  `Null`, `Bool`, `Number` or `String` -- now matches before `stringify`
  allocates its work-list stack and output buffer, and returns finished text
  directly; `Array`, `Object`, and a scalar reached through either, still
  fall through to the unchanged general path -- a caller passing a
  top-level `Array` or `Object` pays one extra match arm for no saving,
  since the scalar arms inside that general path are untouched. No public
  API was added or exposed: an earlier design was going to expose the
  internal `quote` helper as public API, and dropped that for the reason
  `std/strings`' `join` comment already gives -- a top-level `pub fn` is
  glob-imported into every module and would take that name from user code,
  and `quote` is more collision-prone than either of the two global
  **function** names (`stringify`, `parse`) `std/json` already claims
  (`std/json` also glob-exports `JsonValue`, `JsonError`, `ToJson`,
  `FromJson` and six variant constructors, several more collision-prone
  than `quote` would have been, but none of them a `pub fn`). The fast path
  removes the need for a new name entirely, and speeds up every existing
  caller that passes a top-level scalar instead -- which is what
  `examples/05-json-api` does.

  **Only the `String` arm's saving was measured; `Null`, `Bool` and `Number`
  got the same match arm with no separate measurement, and no figure here
  covers them.** Measured with a dedicated harness, three separate process
  invocations per cell, reported as ranges beside the harness binary's byte
  size: `stringify` on a `String`, per call, measured 4330 to 4491 ns before
  this change (511488-byte binary) and 2161 to 2314 ns after (512000-byte
  binary) -- roughly 1.9x to 2.1x faster. `users_json` -- which calls that
  same top-level `String` path twice per user rather than stringifying an
  assembled `JsonValue::Object` -- improved at every size measured: 5 users,
  80227 to 82254 ns before and 46627 to 49438 ns after; 10 users, 163015 to
  165525 ns before and 94620 to 106971 ns after; 20 users, 342292 to 346948
  ns before and 198884 to 221441 ns after; 40 users, 644027 to 656796 ns
  before and 428785 to 456048 ns after -- roughly 1.4x to 1.8x faster across
  the four sizes. Full figures and raw output are in
  `.superpowers/sdd/2026-09-12-stringify-scalar-fast-path/task-1-results.md`
  (gitignored, not part of this entry).

  **Mutation, reported rather than predicted:** changing the fast path's
  `String` arm to return its argument unquoted and unescaped took the suite
  from 1130 passed / 0 failed / 8 ignored to 1124 passed / 6 failed / 8
  ignored across the same 45 targets -- `json_stringify_run`,
  `json_stringify_escapes_run`, `json_traits_run`,
  `json_object_forged_map_run`, `json_parse_strings_run`, and
  `json_api_example_serves_its_routes`. Reverting to `String(s) => return
  quote(s)` restored 1130 passed / 0 failed / 8 ignored.

  **`examples/05-json-api/BENCHMARK.md` now carries an amendment marking
  its `stringify`-affected figures as measuring a superseded build** --
  its 1875.2-to-3108.5-req/sec absolute-criterion range, its
  0.116-to-0.231 Bun-ratio range, AND its compiled per-call decomposition
  (`users_json` at 158,399 ns/call and the shares and amplification derived
  from it), all measured through the `stringify` this change replaces. Two
  figures in that file are named as unaffected: its empty-store req/sec
  rows, which never call `stringify`, and a comparison figure that is
  another program's. Re-measurement of the server figures is deferred --
  it is the full four-cell Bun-ratio matrix and the fresh-process
  absolute-criterion series, both with replicates, plus the equivalence
  check that gates the ratio, not a single rerun -- and recorded as owed
  work in that file rather than only here.

  **Re-measured 2026-09-12 (branch `remeasure-after-fast-path`): the
  re-measurement deferred above is done, against a binary built from this
  fast path, and the gate moved on both criteria without closing.** All
  three items named as owed above -- the fresh-process absolute-criterion
  series, the four-cell Bun-ratio matrix with replicates, and a re-run of
  the compiled decomposition -- are complete, with the equivalence check
  re-run alongside them (all nine exchanges still match on status and body
  bytes). Binary: `json-api.exe`, **690,688 bytes** (690,176 before this
  branch). The absolute criterion is now **2868.2 to 3392.4 req/sec** at ten
  users over six fresh-process readings -- matched against the six the
  earlier range came from -- short of `00-MASTER-SPEC.md` §3's 10k+ by
  roughly **2.9x to 3.5x** rather than 3x to 5x; the Bun ratio is now
  **0.230 to 0.272**, short of `60-EXAMPLES.md` §5's >= 1.0 by roughly
  **3.7x to 4.4x** rather than 4.3x to 8.6x. **Neither criterion is met.**
  (Superseded on 2026-10-02: see the gate remeasurements above,
  "(gate-remeasure)" and "(gate-remeasure-2)".)
  **Part of the ratio's apparent movement is Bun's own variance rather than
  Nova's gain:** the old 0.116 lower bound was computed against a Bun
  reading far above its other three, and this session's two pinned Bun
  cells agree within ten req/sec. The absolute series measures the
  Nova-side change more cleanly than the ratio does.
  **The 2.0x to 3.2x amplification between `users_json`'s isolated saving
  and the server's whole per-request saving is neither confirmed nor
  refuted.** Compared median against median on matched six-reading
  populations it is about **1.6x**, but propagating the ranges instead puts
  it anywhere from about -0.4x to 3.8x -- an interval that contains the band
  entirely, because the best before reading is faster than the worst after
  one. The measurement locates the quantity no better than the inference it
  was meant to test. The before six also span several sessions where the
  after six come from one, and only the after six include pinned cells. An
  earlier draft of this entry reported 3.06x to 3.30x by comparing against
  the two lowest of the six before readings, and is withdrawn --
  traceability is not the same property as a matched population. Mechanism
  unestablished either way: GC pressure, cache behaviour and allocator
    contention are candidates and none is measured here. `to_bytes` and
  `json_response`, both unchanged by this fast path,
  read slightly slower than before rather than the same or faster. The
  empty-store control cell, which never calls `stringify`, moved 0.95x to
  1.06x -- its before and after ranges overlap, which is what lets the
  ten- and twenty-user cells be read as this change's effect rather than
  machine drift. `examples/05-json-api/BENCHMARK.md` now carries this as a
  further dated amendment, with the 2026-09-11 and 2026-09-12 amendments
  above each marked with which new series supersedes them rather than
  edited.

### Fixed
- **The garbage collector now runs on Linux and macOS, not only on Windows.**
  Until now `gc.rs`'s `stack_base()` returned `None` everywhere else, so
  `collect()` returned before marking and every allocation lived until the
  process exited: a server on Linux or macOS grew with every request. The
  calling thread's stack top now comes from `pthread_getattr_np` and
  `pthread_attr_getstack` on glibc Linux, and from `pthread_get_stackaddr_np`
  on macOS. On GCC and Clang the register-spill shim also calls
  `__builtin_unwind_init`, because glibc's and Apple's `setjmp` scramble some
  of the registers they save. Any other platform still skips collection, and
  under `NOVA_GC_DEBUG` now says so once per thread. The GC tests that were
  Windows-only now build everywhere. Two new tests send 3,000 requests to
  `examples/03-http-server`, each on its own connection, one client at a time
  and then eight at once, and require every collection to stay under 1,000
  and 2,000 live objects respectively. Decision:
  `docs/adr/0024-gc-stack-bounds-on-unix.md`.
- **A spawned task whose handle is never joined no longer keeps its state
  alive for the life of the process.** The executor now releases a spawned
  task's GC root when the task completes; only `block_on`'s own root keeps
  it until its output is taken. `join` is unaffected, because it reads the
  output through the handle's future. One behaviour follows: a completed
  spawned task's future may be spawned again without a `join` first, as it
  already could after one. `nova_rt_task_take_output` on a spawned task now
  panics, naming the release; the test harness that used it reads
  `nova_runtime::task::output_bits` instead. Measured on
  `examples/05-json-api`, alternated in one session: registered roots after
  the load generator's warmup boundary 412 -> 201, live objects
  22,301-22,305 -> 9,887-9,899, and ten-user throughput 3394.0-3487.3 ->
  3886.4-4008.8 req/sec, ranges disjoint. The gate is still not met. Details
  in `examples/05-json-api/BENCHMARK.md`, "AMENDMENT 2026-09-30
  (release-spawned-task-roots)".

## [0.2.0-alpha.4] - 2026-09-12

Phase 2's gate now carries a **measured figure on both of its criteria for the
first time, and they agree it is not met.** A pre-release on purpose for the
reason the three before it were: `nova-spec/00-MASTER-SPEC.md` §7 reserves
`v0.{phase}.0` for a *completed* phase.

**This tag exists partly to correct the one before it.** `v0.2.0-alpha.3`
published **455.5 req/sec** for the gate's absolute criterion. That run
measured a binary built by a **debug** `nova`, so the debug runtime was
linked, while the record beside the figure asserted "release runtime profile"
as a stated parameter. The stale binary was still on disk and re-measured at
**258.9 and 386.7** req/sec against **2364.8** for the same source built by
the release `nova`. Ten tracked files, and the GitHub release body, now carry
dated amendments. **`v0.2.0-alpha.3`'s annotated tag message still states the
withdrawn figures and is left standing deliberately** -- a tag message cannot
be corrected without moving a published tag -- which is why the corrected
figures are stated here rather than pointed at.

**The absolute criterion: 1875.2 to 3108.5 req/sec** at a ten-user collection
over six fresh-process runs, median 2328.2; twelve release-runtime runs in
all, fresh and aged, span 1769.6 to 3108.5. Cranelift backend, release runtime
profile established by the binary's 690,176-byte size rather than asserted,
200 connections, 30s after a 5s warmup, `errors=0`. Against the 10k+
`§3` asks for, short by roughly **3x to 5x** -- not the twenty-two the
withdrawn figure implied.

**The ratio criterion, measured for the first time: 0.116 to 0.204 pinned,
0.185 to 0.231 unpinned.** `nova-spec/60-EXAMPLES.md` §5 asks for at least
1.0 against Bun on the same hardware, so short by roughly **4.3x to 8.6x**.
Bun 1.3.0, the same generator driving both sides, an identical 534-byte body
confirmed before every run, two replicates per cell taken alternating sides,
one fresh process per data point.

**What makes that ratio mean anything.** An equivalence check compares status
codes and response body bytes across the nine exchanges the example's golden
test already pins, and it was proven to fire before it was trusted: mutating
the Bun side's JSON spacing fails 4 of 9, and weakening its router to count
segments only fails exactly 1 of 9. Both sides were pinned to one core and
measured unpinned as well; their ranges overlap, so the fairness choice does
not move the verdict, and CPU time across the window confirms Bun used about
one core either way.

**What this release does not establish, stated rather than left to be
inferred.** Why Nova is slower -- this measures and diagnoses nothing. The
absolute criterion is **not reachable by response-path work alone**: it allows
100 microseconds per request, and with a 2-byte body the example already costs
108.9 to 111.9. Response construction is **29% to 49%** of per-request cost,
not the 7.6% the withdrawn record derived, so `users_json` is the largest
single identified cost and the old advice against starting there inverts.
Latency percentiles remain unmeasured. One host, Windows.

**Spawning an extensionless binary fails on this host and the mechanism is not
diagnosed.** A single `.exe` works; an extensionless copy of a different
executable also launched, which no account on record explains. What is
load-bearing regardless: the binary must stay one file with that stem, because
two files sharing a stem with one of them stale is the arrangement that
produced the withdrawn figure.

### Fixed

- **The published Phase 2 gate figure was measured against the wrong binary,
  and every claim derived from it inverts.** `v0.2.0-alpha.3` reported 455.5
  req/sec. That run measured a binary built by a **debug** `nova`, so
  `find_runtime_lib` linked the debug runtime staticlib -- the hazard
  `docs/benchmarks/README.md` names in its own verdict table as "measurable,
  misleading". The record beside the figure asserted "release runtime
  profile" as a stated parameter, which was a claim about a build nobody had
  checked. **Corrected, with one fresh server process per data point: 1875.2
  to 3108.5 req/sec at ten users over six fresh-process runs, median
  2328.2 -- twelve release-runtime runs in all, fresh and aged, span 1769.6
  to 3108.5.** The gate
  asks 10k+, so the shortfall is roughly **3x to 5x**, not twenty-two.
  **Phase 2's gate is still not met and nothing here claims otherwise.**
- **How the wrong binary got measured, because the mechanism is the reusable
  part.** `nova build -o NAME` writes exactly `NAME`, with no platform
  executable suffix -- documented in `docs/benchmarks/README.md`. An earlier
  build had left a `NAME.exe` beside it, and the measurement asked for
  `NAME.exe`. An explicit path that does not exist fails loudly; a stale file
  at the path you asked for succeeds and answers every sanity check. Nothing
  else could have caught it: the example's golden test drives it with
  `nova run` on the source and never builds a binary, and the one test that
  does run the load generator asserts no throughput number by design and also
  drives its server with `nova run`. No test in this workspace compares a
  throughput figure against anything.
- **Identified by measuring, then by a 2x2 rather than one matching cell.**
  The stale binary was still on disk and was re-measured at 258.9 and 386.7
  req/sec, beside 2364.8 for the same source built by the release `nova`.
  Binary size is a pure function of the `nova` profile and does not move with
  the source revision -- 690,176 bytes release, 965,632 debug, for both
  revisions -- which a single size match could not have established.
- **The derived claims, all withdrawn and replaced.** Response construction
  is about **a third** of per-request cost, not 7.6%; the amplification over
  the isolated body-building cost is **2x to 3x**, not 13x; the unattributed
  residual is on the order of **a fifth**, not 92%. So `users_json` is the
  largest single identified cost and the previous guidance against starting
  there points the wrong way. The re-profiling was done in a **compiled**
  binary, because the original used `nova run` while the measured server is
  compiled; the JIT figures transfer within about 4% on the dominant term, so
  the numerator was never the problem -- the denominator was.
- **The quadratic-accumulation refutation still stands**, and is now
  supported from a second direction: the isolated per-byte cost is flat
  across a factor of eight in collection size.
- **The harness ceiling figure is not invalidated**, only noisy.
  `--self-test` runs its server inside the generator binary, so the target
  binary is irrelevant to it; a second sample of the same quantity gave
  63455.4 against the recorded 122129.0.

### Changed

- **`docs/benchmarks/README.md`'s procedure now checks rather than warns.**
  It deletes both `NAME` and `NAME.exe` before building, asserts exactly one
  file written, and records the binary's **byte size** beside every figure so
  the runtime profile is auditable from the record instead of asserted in
  prose. It also now prescribes **one fresh server process per data point**:
  a server that has already served roughly 280,000 requests measures 1.29x
  to 1.38x slower on the same workload, measured in both replicates of an
  alternated design, so the withdrawn table varied heap age alongside payload
  size and attributed the whole difference to payload. ADR 0002's leaking
  allocator is a plausible mechanism and is not established by those runs.
- **Every tracked record stating the withdrawn figure now carries a dated
  amendment beside it** rather than a silent rewrite: `CHANGELOG.md`,
  `docs/adr/0018-std-json-scope-and-build-order.md`,
  `docs/adr/0019-offset-table-intrinsic-boundary.md`,
  `docs/benchmarks/README.md`, `docs/phase-2-plan.md`,
  `examples/05-json-api/BENCHMARK.md`, `nova-spec/00-MASTER-SPEC.md`,
  `nova-spec/13-RUNTIME.md`, `nova-spec/20-STDLIB.md` and
  `nova-spec/60-EXAMPLES.md`. That population was found by a set difference
  over every tracked file naming the figure, not by recalling where it had
  been written; the durable check is `git grep -n '455\.5'`. The
  `v0.2.0-alpha.3` annotated tag message carries the figure too and cannot be
  corrected without moving a published tag, so it is left standing and named
  here instead.

### Added

- **The Bun ratio, `60-EXAMPLES.md` section 5's own criterion, is measured
  for the first time.** Pinned Nova over pinned Bun (the headline): **0.116
  to 0.204**. Unpinned Nova over unpinned Bun: **0.185 to 0.231**. The
  section asks for at least 1.0; combined, the measured ratio is 0.116 to
  0.231, short by roughly **4.3x to 8.6x**. Four cells, two replicates
  each, `/users`, a ten-user collection, 200 connections, 30s after a 5s
  warmup, `crates/nova-bench-http` driving both sides.
- **The equivalence check that licenses the comparison.**
  `docs/benchmarks/bun-equivalence.js`, against a fresh instance of each
  server, drives the nine exchanges `crates/nova-cli/tests/run_tests.rs`
  already pins and compares status code and response body bytes:
  `EQUIVALENCE OK: all 9 exchanges match on status and body bytes` -- and
  it is load-bearing rather than vacuously green, since mutating the Bun
  side's body formatting or routing fails 4 of 9 and 1 of 9 respectively.
  It gates the measurement, not the build, and runs by hand: CI has no
  Bun, and an `#[ignore]`d test would fail every push inside the advisory
  step rather than occasionally.
- **Both sides were pinned to one core, and measured unpinned too, rather
  than pinning being assumed fair.** Nova's executor is single-threaded by
  ADR 0009, so pinning Bun to one core as well is the matching comparison;
  each side's pinned and unpinned ranges overlap, so the choice does not
  move the verdict. CPU time across the measurement window confirms the
  pin took (33.07 of a possible ~35 cpu-seconds pinned, 34.98 unpinned)
  and that Bun was not exploiting the host's twelve cores on this workload
  either way.
- **The wire framing is not identical, and the difference favours Nova.**
  Nova's response head is 70 bytes for a 2-byte body; Bun's is 107,
  `Bun.serve` adding one `Date` header -- both read with `curl` against
  each server, not assumed. Bun pays for framing this
  measurement does not charge Nova for, which biases every ratio above in
  Nova's favour without changing which side of 1.0 they land on.

## [0.2.0-alpha.3] - 2026-09-11

Phase 2's gate example exists and its gate is **measured and not met**. A
pre-release on purpose for the reason the two before it were:
`nova-spec/00-MASTER-SPEC.md` §7 reserves `v0.{phase}.0` for a *completed*
phase.

`v0.2.0-alpha.2` closed the module inventory. This closes the artifact gap:
`examples/05-json-api` had never existed, so the gate could not be assessed
at all. It exists now, written in the Nova that exists rather than the one
`60-EXAMPLES.md` §5's listing assumes, and it has been measured.

**The figure is 455.5 req/sec against the 10k+ the gate asks for** -- short
by roughly twenty-two times -- at a ten-user collection, Cranelift backend,
release runtime profile, 200 connections over 30s. Every parameter that
belongs to that number is recorded beside it in
`examples/05-json-api/BENCHMARK.md`, the destination §5 names and which was
unsatisfiable until now.

**What this release does not establish, stated rather than left to be
inferred.** Response construction is only 7.6% of per-request cost, so the
remaining 92% is unmeasured and the record names no mechanism for it -- a
quadratic-accumulation hypothesis was tested and refuted. §5's other
criterion, a ratio against Bun, is unmeasured; Bun 1.3.0 is installed on the
development host, so that half is measurable rather than blocked, which is a
different thing to inherit. And not every error arm of the example's handler
is asserted by its golden test.

**AMENDED 2026-09-11: the figures in this entry are WITHDRAWN, and this note
supersedes every occurrence of them in this file rather than editing any of
them.** The 455.5 req/sec run measured a binary built by a debug `nova`, so
the debug runtime was linked; "release runtime profile" above is false of the
binary measured, not merely an inaccurate number. Corrected, one fresh server
process per data point: 1875.2 to 3108.5 req/sec at ten users across nine
fresh-process runs, median 2328.2 (twelve release-runtime runs in all,
fresh and aged, span 1769.6 to 3108.5) -- short of 10k+ by roughly 3x to 5x
rather than
twenty-two, so **the gate is still not met**. The 7.6% response-side share
and its unmeasured 92% divided a per-request budget taken from that debug
build; response construction is about a third of per-request cost and
`users_json` is the largest single identified cost, which inverts this
entry's advice against optimising it. The figure also appears in forward
markers inside the `0.2.0-alpha.2` and `0.2.0-alpha.1` sections below; the
durable check is `git grep -n '455\.5'` rather than any count here. The
entry's "cost is linear in response bytes at roughly four microseconds each"
is withdrawn too: the whole-server marginal is 0.60 to 0.95 microseconds per
byte, computed within each replicate. Full account in the `[Unreleased]`
entry above and in `examples/05-json-api/BENCHMARK.md`.

### Added
- **`examples/05-json-api`, Phase 2's gate example**, in the language that
  exists rather than the one `nova-spec/60-EXAMPLES.md` §5's listing assumes —
  that listing's own dated amendment already ruled it "written in a Nova that
  does not exist", and this makes the substitutions instead of waiting on the
  features. `src/main.nova` serves `GET /users`, `POST /users` and
  `GET /users/:id` over `std/http`: routing is a `match` over `req.method` and
  `req.path.split("/")` because the spec's `Handler` type alias does not parse;
  `impl FromJson for User` is written out because `@derive` is not implemented
  (an unknown attribute is `E0082`, whose message lists what the resolver's
  `KNOWN_ATTRIBUTES` holds — `test` alone when this entry was written, so read
  that constant in `crates/nova-resolver/src/lib.rs` rather than this
  sentence); a path segment becomes an `Int` through `parse` and then
  `Int::from_json` because there is no
  `parse::<Int>()` and no turbofish; and the store is a plain record with a
  `mut self` method because ADR 0009 makes single-threading a correctness
  requirement, leaving a `Mutex` nothing to protect. Response bodies are
  interpolated strings rather than `Map`-backed `JsonValue`s: `Map` is seeded
  per process, so an object built through it emits its keys in an order that
  varies between runs and a test over JSON text would flake. The response
  HEADERS are still `Map`-ordered, so anything reading this server looks them
  up by name.
- **`examples/05-json-api/README.md`**, the first example README on disk to
  follow `nova-spec/60-EXAMPLES.md` §9's per-example template. **It brought no
  other example folder into line** — `01-hello-world`, `02-fibonacci` and
  `03-producer-consumer` still have none, and §9's own 2026-09-01 record was
  right about each of them at its date; the population changed, not the check.
- **`json_api_example_serves_its_routes`** in
  `crates/nova-cli/tests/run_tests.rs`: spawns the example, parses the port out
  of its one printed line, and asserts a status code and a whole response body
  per exchange. The exchanges: the three routes, an unparseable id, an unknown
  id, a one-segment unknown path, a two-segment path with the wrong resource,
  a `POST` whose name carries a quote and a backslash, and a second
  `GET /users` that is the only exchange driving `users_json`'s loop body —
  the earlier `[]` comes out of a loop that never enters. **That is a roster
  and not every arm of the example's `handle`**: a `POST` to an unknown path,
  a `POST` whose body is not UTF-8, is not JSON or is not an object, and any
  method other than `GET` or `POST` all answer without being asserted, so
  deleting a response line from the example and re-running is what settles any
  particular arm. The two-segment exchange is the only one that can tell a
  router checking the resource segment from one that merely counts them —
  measured: reverting that check leaves it the sole failing assertion.
  `Content-Length` is pulled from the head case-insensitively and the head
  itself is never compared, because header order is not fixed.
- **`--path` and a response-status check in `crates/nova-bench-http`.**
  `--path` defaults to `/`, so a generator invoked as
  `docs/benchmarks/README.md` already invoked it sends the same bytes it always
  sent. The status check makes `errors=0` mean the route answered 2xx;
  previously any completed round trip counted, so a run against the wrong route
  reported `errors=0` while measuring a not-found handler. It does not inspect
  bodies.
- **`examples/05-json-api/BENCHMARK.md`**, the measurement.
  `nova-spec/60-EXAMPLES.md` §5 has named that path as the destination for this
  example's numbers since before the example existed; this is its first
  content.

### Measured, and the gate is NOT met
- **455.5 req/sec against `/users`** — the endpoint `nova-spec/60-EXAMPLES.md`
  §5's own methodology names — at a ten-user collection, 494-byte body, no
  errors. Taken 2026-09-10 on the Cranelift backend with the release runtime
  profile, 200 connections, 30s after a 5s warmup, `--path /users`.
  **`nova-spec/00-MASTER-SPEC.md` §3's Phase 2 gate asks for 10k+, so the
  endpoint the gate names is short by a factor of roughly twenty-two, and
  nothing in this increment claims the gate is passed.** Two other collection
  sizes were taken beside it, empty at 3100.6 and twenty users at 232.1, and a
  harness ceiling of 122129.0 shows the generator was not the constraint. Cost
  is linear in response bytes at roughly four microseconds each; **a quadratic
  accumulation hypothesis was tested and refuted** — doubling the collection
  halved throughput rather than quartering it. Naming the mechanism needs
  profiling and was not attempted.
- **The gate's other criterion is still unmeasured.** §5 asks for a ratio of at
  least 1.0 against Bun, which is not the same claim as the absolute 10k and
  can disagree with it in either direction. Bun 1.3.0 **is** installed on this
  project's development host, so that half is measurable rather than blocked —
  a weaker gap to inherit than the one `docs/benchmarks/README.md` records for
  `wrk`.
- Suite after this increment: **1130 passed / 0 failed / 8 ignored across 45
  targets**, summed over every `test result:` line rather than sampled.

### Corrections to earlier records
- **A String-to-number conversion IS reachable from user code, and this
  increment did not add it.** `nova-spec/60-EXAMPLES.md` §5's 2026-09-03
  amendment says the language has none, and `[0.2.0-alpha.2]` below repeats it
  as `String::parse`. The evidence behind that claim is sound as far as it
  goes — `str_to_float` is `Builtin::STD_ONLY`, and so is `char_to_int`, both
  inside that array's real bounds — but the conclusion does not follow.
  `std/json` exposes `pub fn parse` and `pub trait FromJson` with an
  `impl FromJson for Int`, so `parse("42")` then `Int::from_json(v)` yields
  `42` from ordinary user code; that is what the example's `path_id` does, and
  the golden test drives it through `GET /users/1` and `GET /users/zz`. **That
  route existed already and went unnoticed; no credit for adding it belongs to
  this increment.** A hand-rolled digit walk over `String::chars()` is a second
  route, so neither is *the* route. What stands, narrower: `parse::<Int>()` as
  the listing spells it does not exist, and neither does turbofish.
- **Struct update syntax works.** `[0.2.0-alpha.2]` below names it among what
  "the language has" not, and that is wrong: `tests/runtime/records.nova`
  executes `Point { x: 100, ..q }` against a golden `r = (100, 24)`, so both
  the overridden field and the inherited one are driven by a fixture that runs.
  **`nova-spec/60-EXAMPLES.md` §5's amendment is not the record at fault here**
  — checked against its own text, it never names struct update syntax; the
  claim to correct is the one in this file.
- **`[0.2.0-alpha.2]`'s "`examples/05-json-api` does not exist" is now
  false**, along with the same clause in the forward markers further down this
  file. Those are released, dated sections and are left byte-identical, per
  this file's convention; the markers added there record it at each site.
- **Append-only correction to a commit body on this branch**, which cannot be
  edited. The commit whose subject is
  `feat(examples): add 05-json-api, Phase 2's gate example` asserts in its body
  that the golden test "asserts no duration and no rate, so it cannot flake on
  timing". **The premise is true and the conclusion is false.** That test's
  `exchange` helper installs a ten-second read and write timeout on each
  socket, whose own comment reads "A stalled peer must fail this test rather
  than hang the suite"; exceeding it turns the exchange into a
  `(0, "read failed: ...")` outcome that then fails its assertion. What is true
  is the narrower statement the tracked files now carry: the test asserts no
  duration and no rate, which is not the same as having no timing dependency,
  and a red there reads as a stall rather than as a slow machine. The margin is
  unmeasured — no round trip has been timed against this example. No SHA is
  cited because it is branch-local.

### Known limitations / follow-ups
- **Nothing in the language or `std` changed here, and the example routes
  around each gap rather than closing it.** Still absent, each named rather
  than counted: the router's `pub type Handler = async fn(Request) -> Response`
  does not parse (`P0001`), `@derive` is not implemented, there is no `?`
  operator, and there is no turbofish. And `Map` has `keys()` and no
  `values()` — `users_json` walks ids ascending from 1 and looks each up
  instead of iterating values.
- **The example has no shutdown path.** `block_on` cannot return while a task
  is parked and the accept loop parks forever, so a caller kills the process.
  `docs/benchmarks/server.nova` records the same constraint.
- **The measurement is one host, one run per configuration.** It says nothing
  about other hosts, does not diagnose the per-byte cost, and reaches neither
  of the two costs already recorded against `std/http` — eager header
  materialisation and quadratic body accumulation — because the generator sends
  one header and no body. A header-carrying and a body-carrying run against
  this example are both still unmeasured.
- **The short-write retry loop in `serve` is not driven by the golden test**, a
  response that small not getting a short write on loopback. It is written for
  correctness rather than pinned by a fixture, and it is not the only undriven
  arm; deleting a line and re-running is what settles any particular one.

## [0.2.0-alpha.2] - 2026-09-09

Phase 2's module inventory completed, and a **pre-release on purpose** for the
same reason `v0.2.0-alpha.1` was: `nova-spec/00-MASTER-SPEC.md` §7 reserves
`v0.{phase}.0` for a *completed* phase, and Phase 2's gate is not met.

What changed since `v0.2.0-alpha.1` is the inventory rather than the gate. New
module directories, by the date each `lib.nova` reached disk: `std/time`,
`std/fmt`, `std/log`, `std/sync`, `std/json`, `std/http` and `std/crypto` --
which leaves no Phase 2 module group **unstarted**. Unstarted is not the same
as complete, and this paragraph claims only the weaker thing: position 10 is
`std/http` "server first, then client" and the client half does not exist,
and `std/crypto` ships neither AEAD nor BLAKE3. `STD_MODULES` carries fifteen
entries, with `std/test` riding alongside rather than folded in, so sixteen
`std/*/lib.nova` files exist; the durable check is
`git log --diff-filter=A --format=%ad -- std/<name>/lib.nova` per entry rather
than this paragraph.

**The gate is still not reached, and this tag claims nothing about it.** Phase
2's gate is `examples/05-json-api` serving 10k+ req/sec with methodology in
`docs/benchmarks/`. The methodology exists and carries one measured figure for
`std/http`'s read-and-parse path; `examples/05-json-api` does not exist, and the
listing `nova-spec/60-EXAMPLES.md` §5 gives for it is written in a Nova that
does not exist -- it needs a router, `@derive`, `?`, turbofish, struct update
syntax, `String::parse` and `Map::values()`, none of which the language has.

[Forward marker, 2026-09-10, branch `examples-05-json-api`: the gate claim in
the paragraph above still holds. What has fallen is named below rather than
counted, and naming it is not a certificate for the rest of the paragraph.
`examples/05-json-api` **exists** — see the `[Unreleased]` section at the top
of this file — and was measured at 455.5 req/sec against `/users` at a
ten-user collection, short of the 10k+ this paragraph names by a factor of
roughly twenty-two, so **the gate is still not reached and this tag's claim
about it still holds**. The other fallen clause is the roster's closing "none
of which the language has". Entry by entry, that roster:

- **a router** — absent.
- **`@derive`** — absent.
- **`?`** — absent.
- **turbofish** — absent.
- **struct update syntax** — **wrong when written**: it works, and
  `tests/runtime/records.nova` executes `Point { x: 100, ..q }` against a
  golden `r = (100, 24)`.
- **`String::parse`** — absent *as spelled*; the capability behind it is not.
  A String-to-number conversion is reachable from user code through
  `std/json`'s public `parse` plus `impl FromJson for Int`, which existed
  before this increment and went unnoticed. Right about the spelling, wrong
  about the language.
- **`Map::values()`** — absent.

Read the entries, not a tally. An earlier draft of this marker said "two
entries are wrong" over that seven-entry roster and then declared six of them
absent, which put `String::parse` on both sides and left 2 + 6 standing
against 7. Left byte-identical above, per this file's convention.]

### Added
- **`std/time`**, a ninth `STD_MODULES` entry (`"$std.time"`, `STD_MODULES`
  8 → 9): `Instant { nanos: Int }` and `Duration { nanos: Int }`, both a
  nanosecond count — `Instant`'s since a single process-monotonic origin
  (`crates/nova-runtime/src/time.rs`'s `epoch()`, a `OnceLock<Instant>`),
  `Duration`'s a plain span. Eight methods, each one line of Nova arithmetic
  over the field: `Instant::now()`, `Instant::elapsed(self)`,
  `Instant::duration_since(self, earlier)` (saturating at zero rather than
  going negative), and `Duration::from_secs`/`from_millis`/`from_micros`/
  `as_secs`/`as_millis`. The three constructors **saturate** at the largest
  representable value instead of wrapping Nova's `Int` past `i64::MAX`, so a
  duration built from an overflowing count clamps rather than silently
  going negative and making `sleep` wake instantly. `net.rs`'s own
  `deadline_epoch` is a second, separate origin that predates this change
  and remains, by choice, for `read_timeout`'s deadline arithmetic — not
  folded into `epoch()`. One new runtime intrinsic, `time_now_nanos() ->
  Int` (`Builtin::STD_ONLY` 58 → 59), narrows the clock reading to `i64`,
  itself saturating at `i64::MAX` rather than wrapping.
  `RESERVED_TYPE_NAMES` stays at 7 — `Instant`/`Duration` are ordinary,
  glob-imported, shadowable `std/time` records, not builtin types, the
  same standing `TcpStream` and `File` already have.
- `pub async fn sleep(d: Duration)`, in `std/time` — see Changed, below, for
  the breaking half of moving it out of `std/task`.
- The sleep parker is retyped from milliseconds to nanoseconds and renamed
  in the same change, so the unit change cannot pass silently: `Builtin::
  TaskSleepFuture` → `Builtin::TaskSleepFutureNanos`, `"task_sleep_future"`
  → `"task_sleep_future_nanos"`, `RtFunc::TaskSleepFuture` → `RtFunc::
  TaskSleepFutureNanos`, `nova_rt_task_sleep_future` → `nova_rt_task_sleep_
  future_nanos`, `deadline_from_ms` → `deadline_from_nanos`, `SLEEP_SLOT_MS`
  → `SLEEP_SLOT_NANOS`. Every compiler-seam call site — resolver, typeck,
  MIR, and the runtime symbol table — was updated mechanically to match;
  the typed and MIR signatures are unchanged (`(Int) -> Future<unit>` /
  `(vec![MirTy::I64], MirTy::Ptr)`) — only the integer's meaning and every
  name carrying "ms" changed.
- The poller's zero-timeout invariant now holds down to sub-millisecond
  deadlines: a remaining duration greater than zero converts to **at least
  one** platform timeout unit — 1µs on Unix (`select_timeout`), 1ms on
  Windows (`wsapoll_timeout_ms`), both in `crates/nova-runtime/src/poll.rs`
  — never truncating to a zero timeout that would turn a park into a busy
  spin. A remaining duration of exactly zero still converts to zero, since
  the deadline has already passed. Both arms are pinned by their own unit
  tests, one per platform.
- A structural test accessor, `staged_deadline_for_test()` (mirroring the
  existing `staged_io_for_test()`), closes a gap this design found rather
  than assumed: the only existing sleep coverage
  (`tests/runtime/task_sleep_order.nova`) is scale-invariant, so a
  millisecond-to-nanosecond conversion off by a factor of a million would
  still pass unnoticed. The new test asserts a 50ms sleep stages a deadline
  whose **magnitude**, not merely presence, is right — measured against a
  `before = Instant::now()` taken ahead of the poll, so the lower bound
  holds by monotonicity regardless of scheduling jitter.
- **`timeout<T>(d: Duration, fut: Future<T>) -> Result<T, TimeoutError>`**,
  in `std/time` (`Builtin::STD_ONLY` 59 → 60; `STD_MODULES` stays 9;
  `RESERVED_TYPE_NAMES` stays 7 — `TimeoutError {}` is an ordinary record,
  the one record in `std/time` with no field to disclose because it has none;
  `std/io`'s `Stdin`/`Stdout`/`Stderr` are fieldless too, so this is not a
  first anywhere wider than its own library). Built
  over one new builtin, `task_timeout_future`, and one hand-written
  `PollFn`, `poll_timeout`, which polls the inner future *before* checking
  the deadline — so work that already completed is never reported as timed
  out, and `timeout(Duration::from_secs(0), ready_future)` returns `Ok`, the
  least surprising answer. **The contract is abandonment, not
  cancellation**: on timeout, `timeout` returns `Err(TimeoutError {})` and
  simply stops polling the inner future — nothing tells it that it lost the
  race, and the poll ABI has no cancellation hook to tell it with. Measured
  against what each inner future owns mid-park, this is free for `sleep`
  (its state is GC-reclaimed), `join` (the joined task runs on
  independently), and `read`/`write` (the caller still holds the
  `TcpStream`). **`connect` is the one leak**: `start_connect` registers a
  socket in the poller's table and only `finish_connect` removes it, so a
  timed-out `connect` leaves a socket entry nothing can reach or close — it
  leaks until process exit, the same standing
  `docs/adr/0012-file-descriptor-lifecycle.md` already accepts for any
  unclosed descriptor. Documented at `timeout`'s own doc comment and at
  `std/net::connect`. **Abandoning the inner future also discards the park it
  staged**: `poll_timeout` snapshots the executor's `PENDING_PARK` slot before
  polling the inner and restores that snapshot on both of its completing
  exits. `poll_one` does take the slot unconditionally, but once per *task
  poll* rather than once per future, so without this an abandoned inner's
  `Wait::Task` or `Wait::Io` was still staged when the next suspension in that
  same task poll staged its own — a collision, and a `std::process::abort()`
  reachable from `timeout(d, h.join())` followed by any other parking
  suspension, under a diagnostic that misattributed it to an inner future's
  `POLL_PENDING` not propagating. The snapshot is *restored* rather than
  cleared, which makes the guarantee local ("the slot is handed back exactly
  as it was found") and so composes with nested timeouts and with an earlier
  abandonment in the same poll. Seven new fixtures (`timeout_ok`,
  `timeout_elapsed`, `timeout_value`, `timeout_join_ok`,
  `timeout_join_elapsed`, `timeout_elapsed_then_join`,
  `timeout_elapsed_twice`) cover both branches, the `task_output(fut)` read
  that must come from the inner future's own slot, both directions of the
  `timeout`-over-`join` pairing that used to abort the process, and both
  shapes of the abandoned-park collision. A third test accessor,
  `staged_task_for_test()`, joins `staged_io_for_test()` and
  `staged_deadline_for_test()`: with only two of the three fields readable no
  test could assert the staged slot is *empty*, which is exactly the
  postcondition the abandonment path has to establish.
- **`SystemTime`, a wall-clock addition to `std/time`** (`pub record
  SystemTime { nanos: Int }`, nanoseconds since the Unix epoch) —
  deliberately a **separate type** from `Instant`, not a method on it:
  `Instant`'s whole contract is monotonicity within one process, and a wall
  clock has none — it can jump backwards when NTP corrects it. Two methods:
  `SystemTime::now()`, reading a new runtime intrinsic,
  `time_now_epoch_nanos() -> Int` (`Builtin::STD_ONLY` 60 → 61) that shares
  nothing with the existing `now_nanos()`/`epoch()` — those answer "how
  long has this process been running," this answers "what time is it," and
  the two must not be confused despite sharing a unit and a width, the same
  register `SLEEP_SLOT_MS` → `SLEEP_SLOT_NANOS` → `SLEEP_SLOT_DEADLINE_
  NANOS` was renamed twice to avoid; and `SystemTime::to_iso8601() ->
  String`, rendering fixed-width ISO-8601 UTC to milliseconds
  (`2026-08-19T02:40:13.123Z`) computed entirely in Nova via Hinnant's
  civil-from-days algorithm, behind private `pad2`/`pad3`/`civil_from_days`
  helpers. **UTC only, and permanently so**: `00-MASTER-SPEC.md` §6's Rust
  crate list is FINAL and carries no date/time crate, so there is no
  timezone database to consult and a local-time offset would be a guess
  that is wrong twice a year in every DST zone. The intrinsic
  (`crates/nova-runtime/src/time.rs`'s `nova_rt_time_now_epoch_nanos`)
  saturates at `i64::MAX` — the rendered timestamp silently stops advancing
  past the year 2262, recorded rather than guarded — and returns `0` for a
  clock set before 1970 rather than propagating a negative value into the
  calendar math. `RESERVED_TYPE_NAMES` stays at 7 — `SystemTime` is an
  ordinary, glob-imported `std/time` record, the same standing `Instant`
  and `Duration` already have. This discharges the wall-clock deferral
  `std/time`'s own design recorded: "`std/log` will eventually want a
  timestamp, which is a wall clock; adding one now is speculation, so it
  waits for the increment that needs it" — this is that increment.
- **`std/log`, a tenth `STD_MODULES` entry** (`"$std.log"`, `STD_MODULES` 9
  → 10): `Log`, `LogLevel`, `LogFormat`, `LogOutput`, `LogConfig`, and
  `init`/`init_with`. The five level functions — `trace`/`debug`/`info`/
  `warn`/`error` — ship as **associated functions on an empty record,
  `Log`** (`Log::info("...")`), not the top-level `pub fn`s `nova-spec`
  §10 originally showed: Nova has no import statements and no qualified
  paths, so every std module's public names are glob-imported into every
  other module, and `import_std_module` resolves a name collision silently
  in the *user's* favour (`crates/nova-resolver/src/lib.rs:1305-1311`) — a
  top-level `error` would have made `std/log`'s own `error` unreachable
  with no diagnostic. `std/strings`'s `join` (`std/strings/lib.nova:
  248-252`) set this precedent first, for the identical reason. Filtering
  compares `LogLevel::to_int()` (`Trace` 0 through `Error` 4) against a
  configured threshold with `<`, inclusive at the threshold, because Nova
  has no `==` on sum types. Two outputs ship, `Stderr` and `Stdout`;
  `LogFormat` has one variant today, `Human`. Configuration lives in the
  runtime (`crates/nova-runtime/src/log.rs`), a thread-local
  `Cell<Option<Config>>` whose getters resolve `None` to `Config { level: 2
  /* Info */, to_stderr: true }` — the entire auto-initialize rule: a
  program that never calls `Log::init()` still logs, and
  `init()`/`init_with(config)` are an explicit override rather than a
  prerequisite, with last-writer-wins semantics. Three new intrinsics,
  `log_config_level`, `log_config_to_stderr` and `log_set_config`
  (`Builtin::STD_ONLY` 61 → 64) — **two separate getters, not one packed
  integer**, deliberately: packing would reintroduce the exact hazard this
  project has now hit twice, an `i64` whose meaning changes while its type
  does not. Log calls return nothing and cannot fail — a logger has
  nowhere left to report a stderr write failure. Deferred to a named later
  increment, not left as unnoticed gaps: `LogFormat::Json`,
  `LogOutput::File(String)`, and the TTY detection needed to choose
  between `Human` and `Json` automatically. `RESERVED_TYPE_NAMES` stays at
  7 — `Log` and `LogConfig` are ordinary, glob-imported `std/log` records
  and sum types, not builtin types.
- **`std/fmt`, an eleventh `STD_MODULES` entry** (`"$std.fmt"`, `STD_MODULES`
  10 → 11, placed immediately after `$std.strings`): `Int::pad(width: Int)
  -> String`, `String::pad_left(width: Int) -> String`,
  `String::pad_right(width: Int) -> String`, and `Float::fixed(places: Int)
  -> String`. All four ship as **methods on the primitive types they
  format, not top-level `pub fn`s**, because Nova has no imports or
  qualified paths — every std module's public names glob-import into every
  other module, and a top-level name would take `pad`/`pad_left`/
  `pad_right`/`fixed` away from any program defining its own, the same
  trade `std/strings`'s `join` and `std/log`'s five level functions already
  declined. `Int::pad` zero-pads with the sign counted toward the
  requested width (`(-5).pad(3)` is `"-05"`); `String::pad_left`/
  `pad_right` space-pad on the left/right. All three return the value
  **unpadded, never truncated**, when it is already at or beyond `width`
  — the same early return doubles as the negative-width clamp, since
  `String::repeat` panics on a negative count. `Float::fixed` renders a
  fixed number of decimal places (`(100.0 / 3.0).fixed(2)` is `"33.33"`)
  over one new runtime intrinsic, `float_fixed` (`Builtin::STD_ONLY` 64 →
  65; `nova_rt_float_fixed`, `extern "C"`), clamping `places` to `0..=17`
  — Nova has no `Float`→`Int` conversion at all, so fixed-place decimal
  rendering was inexpressible in the language before this.
  `RESERVED_TYPE_NAMES` stays at 7 — nothing here is a new type. See
  `nova-spec/20-STDLIB.md` §3's amendment and
  `docs/adr/0015-std-fmt-scope.md` for what §3 specifies that this does
  not ship, and why.
- **`std/sync`, a twelfth `STD_MODULES` entry** (`"$std.sync"`, `STD_MODULES`
  11 → 12, placed immediately after `$std.task`): an *async* `Mutex<T> {
  locked: Bool, value: T }` with `new(value: T) -> Mutex<T>`, `try_lock(mut
  self) -> Option<MutexGuard<T>>`, and `async fn lock(mut self) ->
  MutexGuard<T>`, plus `MutexGuard<T> { owner: Mutex<T>, released: Bool }`
  with `get(self) -> T`, `set(mut self, v: T)` and an idempotent
  `release(mut self)`. `released` is what makes that idempotence true and
  not merely stated — without it `release` was an unconditional
  `self.owner.locked = false`, so a second `release` on a guard whose mutex
  had since been reacquired freed a lock another task was holding — and
  `set` is the write half of the pair `Vec` already ships
  (`std/collections/lib.nova:49`, `:53`), because `get` returns the value
  and a `T` with no assignable interior (`Int`, `Bool`, `Float`, `Char`,
  `String`) is therefore read-only through the guard. `set` is a no-op on a
  released guard, for the same reason `release` is. Contention is handled
  by yielding and retrying (`while !self.take() { yield_now().await }`),
  not by parking, so neither the executor nor the poll ABI changes; the
  cost is that a waiter stays *runnable*, so `report_deadlock` cannot see
  it and a never-released lock spins instead of being diagnosed. Release
  is explicit, not RAII,
  for one reason and one only: `Drop` is described in three spec files
  (`12-TYPESYSTEM.md:192`, `13-RUNTIME.md:96`, `14-CODEGEN.md:24`) and
  implemented in none of them, so a guard's release
  (`self.owner.locked = false`) is pure Nova with no language mechanism to
  hook a scope exit to. This closes position 8 of `00-MASTER-SPEC.md` §3's
  build order **partially** — `std/sync` also specifies `channel<T>`, and
  `20-STDLIB.md` §13's neighbouring `std/task` entry (position 7) specifies
  `spawn_blocking` and `JoinHandle::cancel`; none of the three ship this
  increment. `00-MASTER-SPEC.md:238` names a third position-8 item,
  `atomic`, which this increment does not touch either. Zero new runtime
  intrinsics — `Builtin::STD_ONLY` stays at 65 — and
  `RESERVED_TYPE_NAMES` stays at 7; `Mutex`/`MutexGuard` are
  ordinary, glob-imported `std/sync` records. See
  `nova-spec/20-STDLIB.md` §13's amendment and
  `docs/adr/0016-std-sync-partial-close.md` for what §13 specifies that
  this does not ship, why, and why release being explicit is not itself a
  shortcut.
- **A bounded async channel in `std/sync`**, pure Nova: `Channel<T>` over a
  private fixed-capacity ring, plus `Sender<T>` and `Receiver<T>` as two
  views onto it. `channel<T>(buffer: Int) -> Channel<T>` constructs one and
  `ch.sender()`/`ch.receiver()` reach the pair; `Sender` has
  `try_send(mut self, v) -> Bool`, `async send(mut self, v) -> Bool` and an
  idempotent `close(mut self)`, `Receiver` has
  `try_recv(mut self) -> Option<T>` and
  `async recv(mut self) -> Option<T>`. Those `mut` receivers are
  load-bearing at the call site: per ADR 0005 `mut` is a permission on the
  binding, so handles must be bound as `let mut tx = ch.sender()` —
  ``error[E0060]: `Sender_T.try_send` mutates its receiver, but `tx` is
  immutable`` otherwise. The channel itself needs no `mut`.
  **The signature deviates from `20-STDLIB.md` §13**, which writes
  `channel<T>(buffer: Int) -> (Sender<T>, Receiver<T>)`: that return type
  is a tuple and Nova has none — `error[E0900]: tuple types are not
  supported yet` — so `channel` returns `Channel<T>` instead, the record
  §13's original code block declares immediately above the function and
  never returns. The deviation is confined to the return type and the type
  it moved to is one that block already declares; all three of the channel
  type names it uses are now built. (Scoped to that block because §13 now
  also carries this increment's amendment, which does return `Channel<T>`.)
  The blocker was not lifted but routed around: Nova still has no tuples,
  and §13's literal signature still produces `E0900` today. The two
  `try_`/`async` pairs differ on purpose: `try_send` returns `false` when
  the channel is **full or closed** while `send` returns
  `false` **only** when closed, and `try_recv` returns `None` when
  **empty** while `recv` returns `None` **only when closed and drained** —
  every iteration dequeues before reading `closed`, so buffered values
  drain before a close is reported and a consumer loop has a termination
  condition at all. `buffer < 1` **clamps to 1** rather than panicking,
  following `Int::pad`'s early-return precedent; a zero-capacity
  rendezvous channel would need a second wait state. **Call sites must
  annotate** — `let ch: Channel<Int> = channel(2)` is the only available
  form, because `T` appears only in the return type and Nova has no
  turbofish (`channel<Int>(2)` parses as two chained comparisons, not a
  call). Contention is handled by yielding and retrying, as `Mutex`
  already does, so neither the executor nor the poll ABI changes: no
  fourth `Wait` variant and no arm added to any of `task.rs`'s three
  non-exhaustive `retain` matches. The cost is the same one `Mutex`
  carries — a waiter stays *runnable*, so `report_deadlock` cannot see a
  channel nobody drains, which spins forever instead of being diagnosed.
  That cost was **observed**, not just predicted: a mutation making `recv`
  answer `None` on an empty-but-open channel truncated its fixture's
  output and then hung indefinitely. The field-privacy hazards are
  likewise documented and not prevented, and **ranked by reach**: forging
  a `Sender { ch: c }` grants *nothing*, because the literal needs a
  `Channel<T>` to name and `sender()`/`receiver()` are `pub`; what does
  escalate is `ch.closed = false`, which reopens a closed channel from any
  legitimately-held handle and destroys the terminal-`None` property a
  consumer loop terminates on, and writes through the ring
  (`ch.ring.head`, `ch.ring.len`), which break the invariant the
  truncating `%` depends on. Unenforceable rather than unenforced: a
  field's `vis` is dropped at AST→HIR lowering
  (`crates/nova-hir/src/lib.rs:918-923`), so `check_field_set` has no
  visibility left to check. An earlier version of this entry named forgery
  alone — the same understatement corrected for `MutexGuard` above.
  Zero new runtime
  intrinsics — `Builtin::STD_ONLY` stays at 65 — `RESERVED_TYPE_NAMES`
  stays at 7, and `STD_MODULES` stays at 12; `std/sync/lib.nova` grows
  from 166 to 329 lines and the only *Rust* change is the registration of
  the new `channel_*` fixtures in `crates/nova-cli/tests/run_tests.rs` —
  no runtime, compiler or codegen crate is touched. Three of those
  fixtures exist because a record or a claim was checked against the code
  rather than because the code was written:
  `channel_clamps_buffer_below_one` pins the `buffer < 1` clamp, which no
  test had exercised; `channel_send_refuses_when_closed` pins the async
  `send`'s refusal on a closed channel, the one point where `send` and
  `try_send` are specified to differ and which no test had called; and
  `channel_enqueue_wraps_after_dequeue` pins the ring's *enqueue* modulo,
  `(head + len) % cap`, which no test executed in a state where it wraps
  and which no record had named as either covered or missing. **This
  supersedes the `std/sync` entry above where it says `channel<T>` does
  not ship** — true of that increment, no longer true of the tree — but it
  does **not** close position 8, which stays partial: §13 specifies
  `Mutex` and `Channel` and both now ship, while `RwLock` (named at
  `20-STDLIB.md:27` only) and `atomic` (named there and at
  `00-MASTER-SPEC.md:238`) have no signature or section anywhere in
  `nova-spec/`, and the two position-7 `std/task` items, `spawn_blocking`
  and `JoinHandle::cancel`, are untouched. See
  `docs/adr/0017-std-sync-channel-shape.md` and `20-STDLIB.md` §13's
  2026-08-21 amendment for the shape decision, the two rejected inference
  escapes, and why the livelock is untestable by construction.
- **`std/json`, a thirteenth `STD_MODULES` entry** (`"$std.json"`,
  `STD_MODULES` 12 → 13), built at `00-MASTER-SPEC.md` §3's position **11
  ahead of position 10**: position 10 `std/http` is specified as "use hyper
  internals at runtime layer" — a Rust dependency and runtime surface this
  workspace does not have — while position 11 is a "custom parser" that
  `20-STDLIB.md` §7 writes entirely in Nova. **Position 10 stays unstarted
  and unblocked**; nothing here makes it harder.
  [Forward marker, 2026-09-01: position 10 is no longer unstarted, and
  "use hyper internals at runtime layer" is no longer what it used. See the
  Added entry below beginning "`std/http`, a fourteenth `STD_MODULES`
  entry" and `docs/adr/0019-offset-table-intrinsic-boundary.md`. The wording
  here is left byte-identical and superseded by this marker rather than
  edited, this file's own convention: a shipped entry keeps what it claimed
  at the time.]
  `20-STDLIB.md` §7's
  `pub type JsonValue = | Null | Bool(Bool) | Number(Float) |
  String(String) | Array([JsonValue]) | Object(Map<String, JsonValue>)`
  compiles **verbatim**, shadowing variant names included — measured, not
  assumed. Shipped with it: `pub record JsonError { msg: String, at: Int }`
  (which §7 names in the trait signatures but never declares),
  `stringify`, total **over values** (no `JsonValue` shape it cannot render,
  no error channel) but **not over nesting depth**, on which see the two
  unbounded costs below — **AMENDED 2026-08-25 (branch
  `std-json-hardening`): neither of those costs is unbounded any more, so
  read them together with the retraction at the end of this entry and with
  the `std/json` hardening entries added below. `stringify` is still not
  total over nesting depth; the reason is now a declared cap that refuses a
  value past it, rather than the stack running out underneath it** —
  `parse`, accepting all six `JsonValue` forms, one
  value per document with trailing content rejected, RFC 8259 section 7's
  nine escape forms (its eight one-character escapes, and `u` followed by
  four hexadecimal digits — both counted after the backslash, where the RFC
  counts the backslash too and calls them two-character and six-character
  sequences), a high surrogate combined with a following low surrogate
  (though *requiring* that low surrogate is this parser's decision rather
  than conformance: RFC 8259 section 8.2 notes its own ABNF admits a lone
  unpaired surrogate and calls the behaviour of software that receives one
  unpredictable), and JSON's number grammar, whose six rejections belong to
  two mechanisms — `parse_value`'s dispatch refuses a leading `+` and a
  bare leading `.` as `expected a value` before the number scanner is
  reached, while the scanner itself rejects a leading zero before another
  digit, a `-` with no digit after it (wider than "a lone `-`" — `-a`,
  `-.5`, `-+1` and `-]` all land there, since only a digit after the sign
  gets past it), a fraction point with no digit after it and an exponent
  with no digits — a list of what is built and pinned by
  `tests/runtime/json_parse_values.nova`, `json_parse_strings.nova` and
  `json_parse_numbers.nova`, not a conformance claim against the whole RFC;
  and `ToJson`/`FromJson` with impls for `Int`, `Float`, `Bool` and `String`
  and **nothing else** — no container impl and no blanket impl, each
  rejected as untested public API rather than overlooked.
  `stringify_pretty` and `@derive` do **not** ship, so §7 is not closed.
  One new intrinsic, `str_to_float(s: String) -> Float`
  (`Builtin::STD_ONLY` 65 → 66), the inverse of `float_fixed` and a builtin
  for the same reason, which is **correctly rounded decimal-to-binary
  conversion being research-grade and nothing else**: a `digits × 10^exp`
  accumulation double-rounds, and a codec whose numbers do not round-trip
  is a bad property to choose deliberately. Nova's missing `Int`-to-`Float`
  conversion (no builtin, `as` casts `E0900`) makes a Nova parser awkward
  rather than impossible — an if/else chain from `Int` to a `Float` literal
  spans any fixed digit range, exactly as `std/json`'s own `hex_digit` does
  — so it is a cost and not a wall; the rounding ground alone carries the
  refusal. `RESERVED_TYPE_NAMES` stays at 7. Adding one intrinsic touches
  **12 sites**, of which **7 are compiler-forced** (measured by adding only
  the two enum variants and letting the compiler name the rest); reaching 7
  needs `--all-targets`, because one forced site is a description table
  under `#[cfg(test)]` and a plain `cargo check --workspace` finds **6 and
  reports success**. The 12 follows a stated counting rule (ADR 0018 §3) —
  one declaration, `match` arm, array or function body per site, so a
  variant's doc comment counts with its variant and an array's length with
  its array — because a seam count with no rule behind it is not
  reproducible, which is how an earlier draft of that section published an
  unreachable 13. Three deliberate data-integrity rules, each documented
  at the code: a non-finite `Number` renders as `null`, since JSON has no
  `NaN` and no `Infinity` — deliberately lossy, and a live path rather than
  a theoretical one, because Nova can produce both (`0.0 / 0.0`,
  `1.0 / 0.0`, measured); `Int::to_json` rounds **silently** beyond ±2^53,
  because the trait returns `JsonValue` and has no error channel; and
  `Int::from_json` **rejects** a fractional `Number` and a magnitude
  outside `i64::MIN..=i64::MAX` rather than truncating or wrapping either.
  That decode path first used `Float`'s `Display`, which is
  shortest-round-trip rather than exact, so `i64::MIN` rendered as
  `-9223372036854776000` — off by 192 and out of range — and it now takes
  its digits from `float_fixed(n, 0)`; `Display` is still read, but only
  for the fraction check, since `float_fixed` rounds a fraction away. The
  range check is exact rather than merely plausible because `i64::MAX` is
  **not** representable as an `f64` and its nearest `f64` is 2^63, the very
  bound the check rejects. `\uXXXX` needed no second intrinsic: there is no
  `Int`-to-`Char` conversion anywhere, so a code point becomes UTF-8 bytes
  encoded in Nova, then `bytes_from_ints`, then `Bytes::to_string() ->
  Option<String>`, **whose `Option` is the validation** — where an
  `Int`-to-`Char` primitive would have been strictly worse: it would have
  wrapped the runtime's own `nova_rt_char_to_str`, whose body silently
  substitutes U+FFFD for exactly the inputs that must be rejected —
  `char::from_u32(v as u32).unwrap_or(char::REPLACEMENT_CHARACTER)`. **No
  fixture reaches that `None` arm**, though: the surrogate checks ahead of
  it leave every code point that gets to the encoder a scalar value, so it
  cannot fire as written — a second line of defence, recorded at the code
  and unexercised by construction. One-character escapes and raw characters
  never pass through that `Option` at all. **Two unbounded costs, both
  measured and both deliberate, recorded because the Phase 2 gate puts this
  module in front of a socket.** (1) **Nesting depth is unbounded in both
  directions and exceeding it kills the process** — `parse` and `stringify`
  each recurse one native frame per level, and exhausting the stack is a
  hard abort, not a `JsonError`, since `parse` cannot return from a frame
  that no longer exists and `stringify` has no error channel. Measured,
  debug build: `parse` of `[` × 5000 `1` `]` × 5000 succeeds and 6000 dies;
  `stringify` of a value 8192 levels deep renders and 20000 dies — so
  **roughly 12 KB of input text aborts the process.** RFC 8259 section 9
  permits a depth cap; none is imposed, deliberately, a stack-size
  threshold being no portable budget to derive one from. **A caller putting
  `std/json` on a socket must cap depth above it.** (2) **Four string
  accumulators are quadratic, and the dominant pair is `stringify`'s** —
  `quote` and `scan_str` are quadratic in one string literal, while
  `stringify`'s `Array` and `Object` arms are quadratic in the whole
  rendered document, so every document pays. Measured with the flat ~180 ms
  compile baseline subtracted: 4 000 / 8 000 / 16 000 one-character numbers
  parse in 279 / 282 / 344 ms, effectively flat, and render in 236 / 1 309
  / **11 622** ms, so a ~32 KB document takes about twelve seconds to
  render; one string literal costs 182 ms at 8 000 characters and 15 624 at
  64 000. Absolutes are debug-build numbers, asymptotics are not, and
  neither is fixable without a growable string buffer the language does not
  have.
  **AMENDED 2026-08-25 (branch `std-json-hardening`): both numbered costs
  above are retracted, and this is the second of the two places in this
  entry that stated them** — the other is the `stringify` clause much
  further up, amended in the same change, because a mechanism claim in this
  file is rarely written down only once. (1) Nesting depth is **bounded in
  both directions and differently in each**: `parse` declares
  `MAX_DEPTH = 128` and reports an ordinary `JsonError`,
  `maximum nesting depth exceeded`, while `stringify` does not recurse at
  all and refuses past its own declared `MAX_RENDER_DEPTH = 100_000` with a
  panic, `stringify: nesting too deep or cyclic value`. So "exceeding it
  kills the process" is false of both, and "**A caller putting `std/json` on
  a socket must cap depth above it**" is retracted with it — the module
  self-limits in the direction that reads untrusted text. (2) "**and neither
  is fixable without a growable string buffer the language does not have**"
  is retracted too — quoted from mid-sentence above, which is why it opens on
  a lower-case "and" rather than being tidied into a capital. That claim is
  true only of a growable `String` **type**, which
  Nova still lacks, and false in the sense the sentence was used, because
  `Vec<Char>` plus `str_from_chars` composes into exactly such a buffer —
  both already shipped, and both already called from `std/json/lib.nova`
  itself, `Vec` at `vec_to_array` and `str_from_chars` at `span`. The fix
  needed no language change. The measured numbers above are superseded by
  the ones in the hardening entries below; quote those as absolutes rather
  than as the per-doubling ratios this paragraph gives, which understate a
  quadratic because memcpy throughput rises with block size. **End of the
  2026-08-25 amendment; the 2026-08-23 entry resumes here, and everything
  after this sentence is its text and carries its date** — including the test
  count immediately below, which was current then and is not the tree's total
  now.
  Nine new tests, 1048 → 1057: seven `json_*` `nova run` fixtures,
  one for `Map::keys`, and one Rust unit test on the intrinsic. See
  `docs/adr/0018-std-json-scope-and-build-order.md` and `20-STDLIB.md` §7's
  2026-08-23 amendment. **This does not close Phase 2**: position 10
  `std/http` and position 12 `std/crypto` are both unstarted, and the Phase
  2 gate still needs `examples/05-json-api` and `docs/benchmarks/`, neither
  of which exists.
  [Forward marker, 2026-09-01: position 10 `std/http`'s server half has
  since shipped — see the Added entry below beginning "`std/http`, a
  fourteenth `STD_MODULES` entry". Position 12 `std/crypto` is the one of
  the two named here still unstarted; naming both together as "unstarted"
  is now wrong, naming `std/crypto` alone is not. `examples/05-json-api`
  and `docs/benchmarks/` still do not exist, so the Phase 2 gate named here
  is still not reached. Left byte-identical above, per this file's
  convention.]
  [Forward marker, 2026-09-03, branch `std-crypto-hashes-hmac-random`: the
  marker directly above carved `std/crypto` out as the one of the two still
  unstarted, and that carve-out is spent — position 12 has started, so
  neither position this bullet names is unstarted now. Started is not
  complete: hashes, HMAC and random ship, AEAD does not, and BLAKE3 is
  refused by the `ring` backing rather than deferred. Two clauses of the
  marker above are separately worth splitting apart, because only one of
  them is this increment's doing: `examples/05-json-api` still genuinely
  does not exist, while `docs/benchmarks/` had already existed since the
  `phase-2-gate-benchmark` increment recorded further down this same
  section, so that clause was already false before `std/crypto` shipped and
  is not credited here. The gate is still not reached. Both markers above
  left byte-identical.]
  [Forward marker, 2026-09-10, branch `examples-05-json-api`: the
  `examples/05-json-api` clause carried by the marker above is now false — the
  example exists, and was measured at 455.5 req/sec against `/users` at a
  ten-user collection. **The gate is still not reached**, for a different
  reason than absence: that is short of the 10k+ criterion by a factor of
  roughly twenty-two, and the ratio against Bun that
  `nova-spec/60-EXAMPLES.md` §5 also asks for is still unmeasured, though Bun
  1.3.0 is installed on this project's development host and so that half is now
  measurable rather than blocked. See the `[Unreleased]` section at the top of
  this file and `examples/05-json-api/BENCHMARK.md`. Nothing else the marker
  above names moved here. Left byte-identical above, per this file's
  convention.]
  **It also splits `docs/phase-2-plan.md` §2.4**, which
  bundles `std/net` + `std/http` + `std/json` as one increment: `std/net`
  shipped alone with the I/O poller, `std/json` ships alone here and ahead
  of `std/http`, and nothing is left of the bundle as a unit. That plan
  still describes it as one step; recorded here because a commit that
  changes a decision must sweep every document asserting it, and this
  branch's sweep reached `20-STDLIB.md`, `13-RUNTIME.md`, ADR 0017, ADR
  0018 and this file but not that one — the same way the ADR-0009
  divergence from `docs/phase-2-plan.md` decision 1 is recorded below.
- `Map::keys(self) -> [K]`, in `std/collections` — position 3's public API,
  changed from a position-11 increment, because `Object(Map<String,
  JsonValue>)` cannot be serialised without enumerating its keys and `Map`
  had every operation except the one that visits what is there. Taken as a
  `std/collections` change rather than a private `std/json` helper because
  a map that cannot be enumerated is arguably incomplete regardless of
  json. Returns **table order, not insertion order**, documented at the
  method as explicitly not a guarantee. The precise statement is that
  **`keys()` order is not a function of the key set alone**: hash order
  alone reverses insertion order with **no growth at all** (measured —
  inserting `"a"`, `"c"`, `"e"` returns `"e"`, `"c"`, `"a"`, three entries
  in a cap-8 table that never reaches the 3/4 threshold), and linear
  probing makes slot order depend on arrival sequence, with a `grow`
  reinserting every entry as a further reordering rather than the only one.
  Naming only `grow` would suggest a map that never grows preserves
  insertion order; it does not.

- **A server side for `std/net`** — `TcpListener`, `bind`, `local_port` and
  `accept` — so that Phase 2 position 10 (`std/http`) has a transport to
  build a server on. Position 9's own section had assigned all three to "a
  future increment"; this is that increment, so it closes a position in order
  rather than deviating from the build order, and adds no ADR.
  `pub record TcpListener { fd: Int }` plus
  `bind(addr: String) -> Result<TcpListener, IoError>`,
  `local_port(self) -> Result<Int, IoError>`,
  `async accept(self) -> Result<TcpStream, IoError>` and an
  `async close(self) -> Result<(), IoError>` matching `TcpStream`'s. The
  `async` markers belong in this list rather than being flattened out of
  it: `bind` and `local_port` cannot suspend and so are plain `fn`, while
  `close` is `async` anyway to match `TcpStream::close` — the one
  deliberate exception to that rule, and the distinction §16 spends a
  paragraph on. Three intrinsics (`STD_ONLY` 66 → 69): `net_listen` and
  `net_local_port` cannot suspend and so take `net_close`'s plain
  status-word shape with no poll function, while `net_accept` does suspend
  and has one hand-written `extern "C-unwind"` poll function, written
  level-triggered and tag-free because the frozen ABI carries no waker and
  records no reason for a wake. `close` needed no fourth intrinsic: the
  runtime removes a table entry by key regardless of kind, so a listener and
  a stream share one. Listeners live in the existing socket table as a
  two-variant enum, which keeps one descriptor space, one closedness
  invariant and one `close` — and makes a kind mismatch an ordinary error
  rather than a lookup that succeeds oddly.
  `accept` returns a `TcpStream` indistinguishable from a connected one, so
  every existing `Read`, `Write`, `read_timeout` and `close` works on it.
  The poller's `Interest` and its wait logic did not change:
  accept-readiness is read-readiness on both `select` and `WSAPoll`, so
  `Interest` gained no variant. This said "nothing in the poller changed",
  which was too broad: `poll.rs`'s module doc comment changed, and so did
  `Interest`'s own doc comment — no executable line in that file did. The
  first correction here said "nothing else in the file did", which the very
  commit that wrote it falsified by editing `Interest`'s doc two findings
  later.
  **Two failures collapse to `IoError { kind: Other }`, deliberately**:
  `IoErrorKind` has eight variants and `AddrInUse` is not one, so an
  address already in use is separable only by the OS message; wrong-kind
  access collapses the same way, because one kind-checked table reports
  absent and wrong-kind through the same `None`. Adding a variant is a
  wire-contract change across two crates and was not made.
  **What this does not close.** Concurrency is not proven *at scale*.
  This said "no fixture parks two sockets at once"; the fixture added by
  this increment falsifies that, parking two tasks on two sockets on every
  run, which is what shows the park path works at all. What stays unproven
  is *many* concurrent connections: there is no `select`/`race`/`join_all`,
  and one socket wait per task is enforced by process abort, so a server
  needs two tasks minimum. `accept` also makes a many-descriptor process
  the first *realistic* shape for this module. It does not make the
  poller's `FD_SETSIZE` rejection path reachable — that rejection is on a
  descriptor's number, one socket at a time, so one socket has always
  sufficed, and `std/fs`'s long-lived descriptors could already push a
  socket's number past the ceiling with no listener involved. On Unix a
  descriptor at or above the ceiling is skipped, never re-watched, and its
  task is never woken and never errors; no `IoError` reaches the Nova
  program, though the process does emit a rate-limited warning line. That
  path has still never executed on any platform; see the dated amendment
  in `docs/adr/0013-io-poller.md`. The non-blocking assertions are
  platform-conditional, decided by a kernel-calibrated probe, and where it
  declines the coverage is *unknown* rather than claimed. UDP and Unix
  sockets stay unbuilt. **Phase 2 is not complete**: positions 10 and 12,
  `examples/05-json-api` and `docs/benchmarks/` are all still absent, and
  the tag stays `v0.2.0-alpha.1` because §7 of `00-MASTER-SPEC.md` makes
  `v0.{phase}.0` assert that a phase is done.
  [Forward marker, 2026-09-03, branch `std-crypto-hashes-hmac-random`, the
  first marker this bullet has carried: of the four absences it names, one
  is this increment's doing and two were already false before it. Position
  12 `std/crypto` has started here — hashes, HMAC and random ship; AEAD does
  not. Position 10 `std/http` shipped its server half in the earlier
  increment recorded further down this same section, and `docs/benchmarks/`
  was created by the `phase-2-gate-benchmark` increment recorded there too,
  so neither is credited to `std/crypto`. `examples/05-json-api` is still
  absent, "UDP and Unix sockets stay unbuilt" still holds, "**Phase 2 is not
  complete**" still holds, and the tag reasoning is untouched. Left
  byte-identical above, per this file's convention.]
- **A declared depth cap on `std/json`'s `parse`, `MAX_DEPTH = 128`**, tested
  at `parse_value`'s entry. Exceeding it is an **ordinary `JsonError`**
  carrying `maximum nesting depth exceeded` — the same channel as a syntax
  error, and deliberately indistinguishable in shape from one, so a caller
  that must tell them apart has to match on the message. That is a weak
  contract and is named as one rather than left to be discovered. RFC 8259
  section 9 permits a depth limit, so this **exercises** that permission
  instead of only noting it. **128 is a declared contract and is not derived
  from this build's stack**, which answers the objection the module used to
  raise against any cap: it is the budget `serde_json` starts a deserializer
  with — a bare `remaining_depth: 128` literal on a `u8` field in its
  `src/de.rs`, not a named constant there, and defeatable there through
  `disable_recursion_limit` — read at `master` on 2026-08-25 and cited as a
  precedent that makes 128 defensible, not as a standard. It is not one:
  Jackson's `StreamReadConstraints.maxNestingDepth()` defaults to 1000,
  CPython has no JSON-specific constant and inherits the interpreter's
  recursion limit, and Go's `encoding/json` caps nothing.
  **Corrected 2026-08-26, before merge: "Go's `encoding/json` caps nothing" is
  false and is retracted.** It declares `const maxNestingDepth = 10000` in
  `src/encoding/json/scanner.go` and enforces it in `pushParseState`, which
  reports `exceeded max depth` — read at `master` on 2026-08-26. It was the one
  comparison in that sentence with no file and no read date, next to a
  `serde_json` claim that had both. The neighbours hold as read on 2026-08-26:
  Jackson's `StreamReadConstraints.DEFAULT_MAX_DEPTH` is `1000`
  (`src/main/java/com/fasterxml/jackson/core/StreamReadConstraints.java`, branch
  `2.x`), and CPython's C accelerator declares no JSON-specific constant and
  calls `_Py_EnterRecursiveCall` in `scan_once_unicode` (`Modules/_json.c` at
  `main`). The argument for 128 is unchanged. **The counting rule
  is asymmetric**: a leaf costs a depth level, because `parse_value` is what
  tests the depth and a leaf is a `parse_value` call, while an empty
  innermost container costs none, because `scan_array`'s and `scan_object`'s
  empty-container fast paths return without re-entering it. So **128
  containers wrapping a leaf is accepted and 129 is not, while 129 containers
  ending empty is accepted and 130 is not**, and both boundaries are pinned —
  `json_depth_leaf.nova` and `json_depth_empty.nova` — because one fixture
  asserting "129 is rejected" would be true of one shape and false of the
  other. Declaring an input limit is not novel in `std`: `std/time` declares
  `MAX_SECS`, `MAX_MILLIS`, `MAX_MICROS` and `MAX_NANOS` and clamps against
  them.
- **A separate declared cap on `stringify`, `MAX_RENDER_DEPTH = 100_000`**,
  with one pop-time check, panicking `stringify: nesting too deep or cyclic
  value`. It is a panic and not a `JsonError` because `stringify` returns
  `String` and has no error channel — a named panic being better than the
  alternatives, which were a stack overflow with no message under the old
  recursive form and, once the walk moved to the heap, an allocator abort
  that prints neither a `nova: panic:` prefix nor a location. **It exists for
  cycles but refuses more than cycles.** A cyclic `JsonValue` is
  constructible in ordinary Nova, because arrays are heap references, and it
  has no rendering at all; the guard, however, tests **nesting depth alone**
  and cannot tell a cycle from a legitimate deep value, so a **legitimate
  acyclic value** past the cap is refused by the same mechanism. It is
  guarded on depth rather than on work-list length deliberately: a cycle
  grows depth without bound while a wide, shallow document grows only length,
  and a length bound would refuse legitimate input. The cap is pinned rather
  than merely approached — `json_render_guard_under.nova` renders at exactly
  `MAX_RENDER_DEPTH` and `json_render_guard.nova` panics one level past it,
  with `json_render_deep.nova` rendering 20 000 levels and
  `json_stringify_cycle.nova` covering the cyclic case. The two caps are
  **independent numbers chosen for independent reasons**, and the module no
  longer states one depth property for both directions.
  **Scoped 2026-08-26, before merge, on two counts.** First, that pair pins one
  **shape**: this cap counts the way `MAX_DEPTH` does, a leaf costing a level and
  an empty innermost container costing none, so measured against the shipped
  binary a chain of arrays ending in a leaf renders at 100000 containers and
  panics at 100001 while one ending in an empty array renders at 100001 (200002
  characters) and panics at 100002. Nothing pins that second boundary, which is
  disclosed at the guard rather than fixed with a third render fixture costing
  seconds of suite time. Second, the named panic is a promise about **narrow**
  cycles: the work list gains about `2w` items per level at container width `w`,
  so both its peak and the time to fire grow with the bound times the width —
  measured, min of 3 after a warm-up, 1.78 s at width 1 against 14.24 s at width
  10 with the cycle at the last member, absolutes machine-specific and the growth
  with width the claim — and past the widths measured the reasoning is that the
  process meets the allocator abort this guard exists to replace before it meets
  the panic. `json_stringify_cycle.nova` builds a width-1 cycle and no fixture
  builds a wider one; this bullet said "both cycle fixtures" until 2026-08-26,
  over a pair in which only that one closes a cycle.

- **The HashDoS resistance property is now executed by a test instead of only
  argued in prose.** `hashdos_precomputed_key_set_does_not_survive_a_new_process`
  (`crates/nova-cli/tests/run_tests.rs`) builds a key set that collides under
  one process's seed and asserts the same set spreads when re-hashed in a
  second, separately launched process. One Nova program searches candidate keys
  with `.hash()` until 32 of them share a bucket at capacity 64 and prints
  their indices; the Rust test inlines those indices into a second Nova
  program and runs it as its own process, which therefore draws a fresh seed,
  and asserts the largest bucket holds at most 10 of the 32. The searching
  phase also re-hashes the set it emits and checks those keys still share one
  bucket under its own seed, so a filter that emitted 32 arbitrary keys cannot
  make the comparison vacuous. Thresholds and their derived error rates are in
  the test's own doc comment rather than restated here.
  **This retracts a claim in the known-limitations bullet below beginning
  "Seeding `str_hash` narrowed".** That bullet says "**The resistance property
  itself is not test-asserted, and cannot be**: building a colliding set
  requires the seed the design exists to keep unknown." Its first clause, "is
  not test-asserted", was accurate when written and is **now false** — the
  property is asserted. Its second clause, "and cannot be", was **false when
  written**, and its stated reason with it: the route that works
  needs no seed at all, because the runtime hashes on request, so a fixture
  **searches** for a colliding set where that sentence assumed it would have to
  **derive** one. The remainder of that bullet stands.
  **The gate claim's scope did not move; only its evidence did.** It stays
  claimable for string-keyed maps against a precomputing attacker — one who
  must build a colliding key set before it can observe the process that will
  receive it, which is exactly what the two phases operationalise — stays
  **not** claimed against an adversary who can observe timing and adapt, and
  stays **not** claimed for `Int`, `Bool` or `Char` keys, `mix64` being
  unseeded.
  [Forward marker, 2026-08-28: the exclusion of `Int`, `Bool` and `Char` keys
  is closed by the Changed
  entry beginning "`std/core`'s `Int`, `Bool` and `Char` hashing is seeded
  once per process too". Those keys are seeded now, from a draw separate
  from `str_hash`'s, and the gate claim covers them on the same
  precomputing-attacker terms. The exclusion of the timing-adaptive adversary,
  in this same sentence, is unchanged. The wording here is left byte-identical
  and superseded by this marker rather than edited, which is the convention
  this file already uses: a shipped entry keeps what it claimed at the time,
  and a later entry plus a marker corrects it. Its 2026-08-26 and 2026-08-27
  forward markers do the same.]
  The searching phase is not evidence about the timing adversary
  either: it calls `.hash()` directly, which requires code running inside the
  target process and is a stronger capability than observing timing from
  outside.
  **What this test does not reliably cover is the splitmix64 finalizer.**
  Without the finalizer the six bucket-selecting bits depend on `seed & 63`
  alone, so dropping it is partly rather than wholly invisible here, and a
  failure of this test must not be read as a dead seed without checking the
  finalizer separately. `tests/runtime/hash_diffusion.nova` fails
  deterministically when the finalizer is missing. The enumeration behind those
  two sentences, with its figures, is in the test's doc comment.
  **Records amended rather than rewritten:** `nova-spec/20-STDLIB.md` §7 and
  `docs/adr/0018-std-json-scope-and-build-order.md` §8 gain dated amendments
  recording the moved evidence and the unmoved scope, and
  `docs/superpowers/plans/2026-08-26-map-hashdos.md` gains a dated note
  restoring its own amendment's mechanism, which the design record for this
  increment had wrongly called impossible — Nova can walk a `String`'s bytes
  through `std/bytes` and `std/strings`, and `std/core`'s statement that it
  cannot was true when written and is now **stale, not scoped**: every member
  of `Builtin::STD_ONLY` is seeded into every std module's scope with no
  condition beyond `is_std_module`, so the byte surface reaches even
  `std/core`, which makes that conclusion stronger rather than weaker. An
  earlier draft of the note defended the sentence as scoped to `std/core`'s
  position in `STD_MODULES`; that defence is withdrawn, and the plan's note
  and the design record's closing section both carry the withdrawal.
  `docs/adr/0005-mutable-receivers-and-one-shot-hash.md` **was** checked
  rather than assumed — against test-assertability, per-process
  randomisation, precomputation resistance and the readability of the seed —
  and ruled to need no amendment. **That ruling was correct when it was made
  and is reversed here.** It now gains a dated 2026-08-27 amendment, because
  the byte-walking claim it uses to justify `str_hash` went stale later in
  this same increment, once the `std/bytes` and `std/strings` facts were
  established, and nobody returned to a ruling a later finding had
  invalidated. The builtin itself stands — it is a one-shot primitive whose
  algorithm and per-process seed live in the runtime, and a Nova copy would
  have to track both — so only the reason is corrected. The sequence is
  recorded rather than tidied away: a check that examined the right things and
  was then overtaken is a different failure from a check never made, and only
  the first one is invisible to a reader who sees the word "checked".
- **`std/http`, a fourteenth `STD_MODULES` entry** (`"$std.http"`,
  `STD_MODULES` 13 → 14, the array's last entry), the server half of Phase 2
  position 10 — request-head parsing and response serialisation over
  `std/net`'s already-shipped TCP transport, with no router: `Method`,
  `Request`, `Response`, `Limits`, `HttpError`, `read_request`,
  `write_response`, `parse_offsets`. See
  `docs/adr/0019-offset-table-intrinsic-boundary.md` for the design
  reasoning this entry only summarises.
  [Forward marker, 2026-09-03, branch `std-crypto-hashes-hmac-random`: three
  words above are stale and the rest of the parenthetical is not.
  `$std.crypto` was appended after `$std.http`, so `$std.http` is no longer
  "the array's last entry" — it is the fourteenth of fifteen. The delta
  `STD_MODULES` 13 → 14 and the word "fourteenth" are true of this
  increment forever and are deliberately left byte-identical: rewriting the
  delta to 14 → 15 would falsify a correct record of what this increment
  did.]
  [Forward marker, 2026-10-04, branch `examples-03-http-server`: "with no
  router" is true of this increment forever and stays as written. `std/http`
  gained its router, `Server`, on that later branch.]
  One new intrinsic, `http_parse_request(buf: Bytes) -> [Int]`
  (`Builtin::STD_ONLY` 70 → 71), parsing an HTTP/1.1 request head into a
  flat table of **byte offsets into the caller's own buffer** — status
  first, then method/path/version, header count, one quadruple of offsets
  per header, and `body_start`. On any non-zero status the array has length
  1, so a caller who skips the status check indexes out of bounds rather
  than reading a plausible-looking offset — deliberate. One new dependency,
  `httparse` 1.10.1, with no dependencies of its own; `Cargo.lock` changes
  by exactly two hunks, `httparse`'s own package block and `nova-runtime`'s
  dependency list gaining it.
  **Hyper does not drive the server.** `nova-spec/00-MASTER-SPEC.md`'s
  Phase 2 list said "use hyper internals at runtime layer"; hyper's own
  executor and connection driver cannot run here, for three measured
  reasons: this runtime's executor cannot be re-entered
  (`IN_BLOCK_ON`, pinned by `run_aborts_when_an_async_fn_calls_block_on`);
  there are no wakers (`task.rs` names a deadline and another task's
  completion as the executor's only two wake sources, both scheduled by the
  executor itself); and `docs/adr/0009-async-execution-model.md` makes
  single-threading a correctness requirement, so hyper cannot have its own
  thread. What survives is the spec's own distinction — hyper's
  *internals*, which is `httparse` — narrowed accordingly at
  `00-MASTER-SPEC.md:240`, with `:416`'s dependency table now recording
  `httparse` where `hyper` stood.
  **Not in this increment:** the client (`get`, `post`, `Response::json`),
  the router (`Server`, `Handler`, `Middleware`, path params), HTTPS,
  HTTP/2, chunked transfer-encoding, and request pipelining — a pipelined
  second request is silently consumed and dropped, and the connection
  deadlocks, which is a sharper claim than "unsupported."
  **Keep-alive is in**: `read_request`/`write_response` loop over one
  connection, pinned by `tests/runtime/http_keepalive.nova`. Header names
  are lower-cased on insert and the original casing is not preserved;
  `Content-Length` is the only body framing, and a request without one is
  treated as bodiless. `Method` gains an `Unknown(String)` arm carrying the
  raw token, named `Unknown` rather than the spec's `Other` because
  `std/io` already exports an `Other` variant and every `STD_MODULES` entry
  is glob-imported into every other module. `write_response` returns
  `Result<Int, IoError>`, not the spec's `Result<(), IoError>`, because
  `std/net`'s `write` is one attempt returning a count and discarding it
  would hide a truncated write.
  **Two costs recorded as open risks, not smoothed over.** Eager header
  materialisation costs roughly 20 GC allocations per request at this
  project's measured ~900 ns each — about 18 µs, roughly 18% of one core at
  10k req/sec before parsing, I/O or the handler run. The escape hatch does
  not disturb the intrinsic: keep the offset table and materialise a header
  only on lookup, moving only `Request`'s internals. Separately,
  `read_request`'s body loop accumulates with `Bytes::concat`, which copies
  everything accumulated so far on every call — a measured ~128x
  amplification assembling a 1 MiB body from 4096-byte reads (a floor, not a
  ceiling: a peer returning fewer bytes per read than asked only raises it),
  worse still at smaller read sizes. Bounded by `max_body_bytes`, but real work
  amplification on attacker-controlled input; recorded in full at
  `read_request`'s own doc comment and in
  `docs/adr/0019-offset-table-intrinsic-boundary.md`. **No claim is made
  that the Phase 2 gate is reached.** This increment makes it measurable,
  which it was not before.
  Six new fixtures (`http_offsets`, `http_partial`, `http_malformed`,
  `http_limits`, `http_serialise`, `http_keepalive`), eleven new Rust unit
  tests on the intrinsic, and one MIR lowering test —
  `http_parse_request_lowers_to_a_runtime_call`
  (`crates/nova-mir/tests/lower_tests.rs`). Eighteen new tests, 1081 → 1099.
- **`crates/nova-bench-http`, a dependency-free keep-alive HTTP/1.1 load
  generator (`std::net` and `std::thread` only, no dependencies), and
  `docs/benchmarks/`, the Phase 2 gate's measurement procedure plus its
  first recorded number.** The generator drives keep-alive HTTP/1.1 against
  a target and prints a machine-readable `RESULT` line; its `--self-test`
  mode drives the same load against a trivial fixed-response server built
  into the same binary, which is how the procedure gets the generator's own
  ceiling with nothing external installed — mandatory calibration, not
  optional context, since a Nova figure without it cannot be told apart from
  the generator's own limit. `docs/benchmarks/server.nova` answers every
  request with the same fixed JSON body, built once outside its accept loop
  and reused for every write, so the number this procedure produces
  **excludes response serialisation** — a ceiling for a real server that
  serialises a response per request, not a simulation of one that does.
  `docs/benchmarks/README.md` is the procedure;
  `docs/benchmarks/http-fixed-response.md` is one dated observation against
  it.
  **The first recorded run:** self-test ceiling `rps=92923.6`
  (driven at `--connections 200 --duration 30 --warmup 5`, reporting
  `connections=200` and `errors=0`; the `RESULT` line carries neither the
  duration nor the warmup, so both must be recorded beside it), Nova figure
  `rps=11940.0` against `docs/benchmarks/server.nova` under identical
  settings (`errors=0`), a ratio of about 0.128 — the generator had headroom
  to spare and was not the binding constraint on this run, read alongside
  `docs/adr/0009-async-execution-model.md`'s single-threading requirement
  rather than as a multiple-slower comparison, since the self-test server is
  one OS thread per connection across the host while
  `docs/benchmarks/server.nova` is 200 tasks cooperatively scheduled on the
  one thread the collector's thread-local heap requires. Only
  release-`nova` plus the Cranelift backend is measurable on this host:
  `clang`, `llc`, `clang-17`, `llc-17`, `clang++` and `lld` are all absent
  from its `PATH`, so `nova build --release`'s optimising LLVM path cannot
  run there at all, and that figure stays entirely unmeasured.
  **11,940.0 numerically clears the 10k+ absolute criterion**
  `nova-spec/00-MASTER-SPEC.md` §3's Phase 2 gate states. Where this figure
  landed is the finding this increment set out to produce. **No claim is
  made that the Phase 2 gate is passed**: this is one host and one run; it
  is the Cranelift backend rather than the optimising LLVM one; it excludes
  response serialisation; the gate's other stated criterion — a ratio of at
  least 1.0 against Bun (`nova-spec/60-EXAMPLES.md` §5) — is entirely
  unmeasured; and the gate names `examples/05-json-api`, which does not
  exist and cannot be written as the spec currently states it (see that
  section's own dated amendment). `nova-spec/00-MASTER-SPEC.md` §3,
  `nova-spec/13-RUNTIME.md` §10, `nova-spec/20-STDLIB.md` §7,
  `docs/adr/0018-std-json-scope-and-build-order.md`,
  `docs/adr/0019-offset-table-intrinsic-boundary.md` and
  `docs/phase-2-plan.md` each carry a dated amendment recording this; none
  is rewritten.
  [Forward marker, 2026-09-10, branch `examples-05-json-api`: one of the
  reasons this bullet gives for making no gate claim has changed — the last
  one, that the gate names `examples/05-json-api`, "which does not exist and
  cannot be written as the spec currently states it". Named rather than
  counted, so a reader reconciles this marker against the bullet's own
  semicolon-separated list rather than against a number written here.
  `examples/05-json-api` **exists** and was measured at 455.5 req/sec against
  `/users` at a ten-user collection — so "which does not exist" is false, while
  "cannot be written as the spec currently states it" is still true: the
  router's `Handler` type alias, `@derive`, `?` and turbofish are all still
  absent, and the example substitutes for each rather than closing any.
  **The gate is still not passed**, and 455.5 is short of the 10k+ absolute
  criterion by a factor of roughly twenty-two, which is a sharper reason than
  the one this bullet had. Every other reason this bullet gives stands as
  written, each named here: one host and one run; the Cranelift backend rather
  than the optimising LLVM path; that the figure **excludes response
  serialisation**; and the Bun ratio unmeasured — though Bun 1.3.0 is installed
  on this host, so that last one is now measurable rather than blocked. **The
  response-serialisation caveat is the one that separates the two figures**, and
  it stands of the 11,940.0 only: that figure is `std/http`'s read-and-parse
  path with the response bytes built once outside the accept loop, while 455.5
  includes serialising a response per request, which is why
  `examples/05-json-api/BENCHMARK.md` records the two as not comparable. Left
  byte-identical above, per this file's convention.]
- **`std/crypto`** (`"$std.crypto"`, `STD_MODULES` **14 → 15**, appended
  after `$std.http`), the hash/HMAC/random third of Phase 2 position 12:
  `sha256`, `sha512`, `hmac_sha256`, `hmac_sha256_verify`, `random_bytes`,
  `random_int`, plus a `CryptoError` record over a `CryptoErrorKind` sum
  (`EntropyUnavailable`, `InvalidLength`, `RequestTooLarge`,
  `InvalidRange`). **Position 12 is started, not closed** — see "Not in this
  increment" below.
  Three new intrinsics, `crypto_hash`, `crypto_random_bytes` and
  `crypto_random_int` (`Builtin::STD_ONLY` **71 → 74**), each returning a
  **status word** and stashing its payload in `Slot::Buffer` for
  `fs_take_bytes()` — the convention `std/fs` and `std/net` already use,
  chosen over `nova_rt_http_parse_request`'s GC-allocated-array shape
  because ADR 0019 argues that shape on FFI-crossing count and
  leak-freedom, neither of which applies here. `crypto_hash` selects among
  four operations by an `Int` constant duplicated on both sides of the
  boundary; nothing in the compiler ties the two copies together.
  **One new dependency, `ring = "0.17"`** in
  `crates/nova-runtime/Cargo.toml` (not the workspace root, continuing the
  placement `httparse` already established), resolving to **`ring`
  0.17.14** with **four new `Cargo.lock` entries** observed rather than
  predicted: `ring` 0.17.14, `untrusted` 0.9.0, `wasi`
  0.11.1+wasi-snapshot-preview1 and `getrandom` 0.2.17. A pre-existing
  `getrandom` 0.3.4 remains, and `proptest` is not the only thing that
  reaches it. Measured from this increment's `Cargo.lock`: the packages
  whose own `dependencies` list names `getrandom` are `ring` 0.17.14
  (0.2.17), `rand_core` 0.9.5 (0.3.4) and `tempfile` 3.27.0 (0.3.4), and
  `tempfile` is itself pulled by `insta` and `rusty-fork` as well as by
  `proptest`. So a record calling `proptest` *the* route to 0.3.4 closes a
  world it never enumerated, and no count of routes stated here would stay
  true as the dev-dependency graph moves; the durable check is to re-derive
  the parent set by searching `Cargo.lock`'s `dependencies` lists for
  `getrandom`. Chosen over the RustCrypto family because
  `00-MASTER-SPEC.md` §3 names it, it needs one dependency
  argument rather than four, and it adds fewer lockfile entries; its own
  MSRV 1.66 sits under this workspace's 1.78 floor. `hyper` and `blake3`
  are both absent from `Cargo.lock`.
  **Adding `ring` broke `nova build`'s standalone linking on Windows before
  it fixed anything**, and the fix is part of this increment:
  `getrandom` resolves `BCryptGenRandom` through `bcrypt.lib` and its
  `SystemFunction036` fallback through `advapi32.lib`, neither of which was
  in `crates/nova-driver/src/link.rs`'s hardcoded `MSVC_LIBS` (**6 → 8**).
  The failure surfaced as `LNK2019: unresolved external symbol
  __imp_BCryptGenRandom` across every `*_build_standalone` test, and the
  array was recomputed from `cargo rustc -p nova-runtime --lib --crate-type
  staticlib -- --print native-static-libs`, the source that array's own doc
  comment already names, rather than guessed at. A dependency that only the
  runtime crate declares can therefore break the *driver*; nothing in the
  seam count above predicts that.
  **The seam count, measured against ADR 0018 §3's arithmetic rather than
  scaled from it.** `grep -rn 'CryptoHash\|CryptoRandomBytes\|CryptoRandomInt'
  crates/ --include=*.rs` returns **34** lines. Under that ADR's own
  counting rule three are coverage rather than seam (they sit inside the new
  lowering test) and one is not a site at all (a doc-comment line inside
  `Builtin::CryptoRandomInt`'s doc comment that names the other two
  variants; the rule assigns a doc comment to the variant it sits on). The
  remaining **30** are the *grep-visible* seam sites, and re-running that
  ADR's own grep for its single intrinsic still returns **10** for
  `StrToFloat`: **30 against 10**, a ratio of 3.
  **30 is not this change's site count, and 10 is not the ADR's
  one-intrinsic figure.** ADR 0018 §3 headlines "Adding one intrinsic
  touches **12 sites**" and says its prescribed grep sees only 10 of them,
  the other 2 being the `extern "C" fn nova_rt_str_to_float` definition and
  its `symbols()` entry, "which name the C symbol instead". Crypto's six
  analogues exist, and the grep above returns not one line from any of them:
  the three `extern "C"` definitions in `crates/nova-runtime/src/crypto.rs`
  (`nova_rt_crypto_hash`, `nova_rt_crypto_random_bytes`,
  `nova_rt_crypto_random_int`) and the three matching name/pointer pairs in
  `symbols()` in `crates/nova-runtime/src/lib.rs`, all six of which spell
  `nova_rt_crypto_*` rather than a `Builtin` or `RtFunc` variant. So under
  that ADR's own rule this change touched **36 sites against a one-intrinsic
  figure of 12** — also a ratio of 3. The `symbols()` half is worth naming
  separately, because that ADR singles it out as the seam whose omission
  survives every compile in the pipeline and is held by a guard test alone.
  **The naive scaling held here, and that is a measurement rather than an
  assumption** — it can fail, because an array or a `match` can take three
  entries in one edit; in this change no site collapsed that way, and the one
  shared `hint` arm that does batch contains `Builtin::StrToFloat` too, so
  the baseline batches identically and both ratios above survive it. The 34
  figure is itself dated: the same grep returned 33 at the commit that wired
  the seam, and the doc-comment line was added by the commit after it.
  **Known vectors, and the claim their provenance does and does not
  make.** Every expected digest and tag in `tests/runtime/crypto_hashes.nova`
  and in `crates/nova-runtime/src/crypto.rs`'s unit tests was cross-checked
  against Python's `hashlib`/`hmac` before being written down. The SHA-256
  of "abc" and the HMAC case are also widely published, as FIPS 180-4's
  worked example and RFC 4231's first case — **this project has verified the
  cross-check, not the documents**, and the fixtures say so at themselves so
  a later reader can upgrade the claim rather than assume it.
  **The constant-time property of `hmac_sha256_verify` is inherited from
  `ring::hmac::verify`, not demonstrated.** No test of this module observes
  timing, which is the scope `crates/nova-runtime/src/crypto.rs`'s own header
  states at itself ("No test here observes timing") and is not a claim about
  the rest of the suite, which does time things in
  `crates/nova-cli/tests/run_tests.rs`. It ships anyway because the comparison
  a caller would otherwise reach for, `Bytes::eq`, is exact but leaks — it
  returns early on a length mismatch and then reaches `memcmp`.
  **Digest lengths are documented, not typed.** `nova-spec/20-STDLIB.md` §8
  declares `[u8; 32]` and `[u8; 64]`; neither is writable — `u8` gives
  `error[E0001]: cannot find type u8` and a fixed-length array type gives
  `error[P0001]: expected ] (in array type), found ;`, the parser having no
  length branch — so a digest is a `Bytes` whose length lives in a comment,
  and nothing can force a caller to hold exactly 32 bytes. That section now
  carries its own dated amendment.
  **Not in this increment:** AEAD (`Aead`, `aes_gcm_256`,
  `chacha20_poly1305`, `encrypt`, `decrypt`), and any streaming or
  incremental hasher, so a caller with more data than fits in one `Bytes`
  has no route here. **BLAKE3 is refused rather than deferred:** `ring`,
  which §8 names as the backing, does not implement it, so that declaration
  cannot be satisfied without a second dependency.
  **Nova can now obtain randomness through the compiler's own surface — and
  this is not the first route from Nova to entropy.** `str_hash` already
  was one: `("").hash()` returns splitmix64's finalizer over the raw
  per-process seed and that finalizer inverts, and an `extern "C"`
  declaration already reached the C runtime. What is new is a **deliberate,
  per-call** entropy surface as distinct from a seed recoverable as a side
  effect of hashing. `nova-spec/20-STDLIB.md` §7's entropy item carries the
  distinction and records that its own headline claim was already false
  before this increment.
  **Five mutations, and one survived as predicted.** Swapping `OP_SHA256`
  and `OP_SHA512` in `std/crypto/lib.nova` moved four golden lines and
  failed the hashes fixture; swapping them in
  `crates/nova-runtime/src/crypto.rs` instead failed the same fixture while
  **all eleven of that crate's crypto unit tests passed** — those tests call
  `digest_bytes(OP_SHA256, ...)` and the dispatch matches `OP_SHA256 =>
  SHA256`, so both sides move together and the renumbering is invisible to
  them by construction, which is why a cross-language fixture is what pins a
  wire protocol. Making `sha256` return SHA-512's digest failed both the
  fixture and `sha256_matches_a_cross_checked_vector` — a useful contrast,
  since a changed digest is observable to a same-language vector where a
  renumbering is not. Deleting `reduce`'s rejection guard — leaving
  `Some(draw % span)` — failed cleanly rather than hanging, on
  `reduce_rejects_the_low_tail_and_is_uniform_above_it`. **Replacing
  `ring::hmac::verify` with a direct slice comparison
  survived the whole suite**, including
  `hmac_verify_accepts_the_right_tag_and_rejects_others`: that test asserts
  only *which* tags are accepted, and both implementations accept exactly
  the same tags, so no test of that shape can tell them apart. Recorded
  rather than omitted — it is the honest measure of what this suite covers
  and the reason the constant-time property is described as inherited.
  **The `1 => EntropyUnavailable` arm is exercised by nothing here**, being
  reachable only when the OS entropy source itself fails; disclosed at the
  arm rather than covered.
  Fourteen new tests, 1110 → 1124: eleven Rust unit tests in
  `crates/nova-runtime/src/crypto.rs`, two `nova run` fixtures
  (`crypto_hashes`, `crypto_random`), and one MIR lowering test,
  `crypto_builtins_reach_their_runtime_functions`
  (`crates/nova-mir/tests/lower_tests.rs`). `RESERVED_TYPE_NAMES` stays at
  **7**: `CryptoError` and `CryptoErrorKind` are ordinary glob-imported,
  shadowable `std/crypto` items, not builtin types.
  Records amended, each with a dated marker rather than a rewrite:
  `nova-spec/20-STDLIB.md` §7 (the entropy item and the Phase 2 status
  chain), §8 and §10; `nova-spec/00-MASTER-SPEC.md` §3;
  `nova-spec/13-RUNTIME.md` §1; `docs/adr/0018-std-json-scope-and-build-order.md`;
  and `docs/adr/0019-offset-table-intrinsic-boundary.md`.

### Changed

Filed here as well as under Added, because this changes the meaning of code
that already compiled.

- **`std/task::sleep(ms: Int)` is removed; `sleep` now lives in `std/time`,
  over a `Duration` instead of a bare `Int`** (full detail in the Added
  entry above). This breaks every program calling `sleep` with a raw
  integer: `sleep(200)` becomes `sleep(Duration::from_millis(200))`.
  Same-name coexistence across the two modules was not available to soften
  the move — `import_std_module` seeds each std module's exports
  first-write-wins with no diagnostic (`scope.values.entry(n).or_insert(*r)`,
  `crates/nova-resolver/src/lib.rs`), and `$std.task` is registered ahead of
  `$std.time`, so a lingering `std/task::sleep` would simply have made
  `std/time::sleep` invisible in every importing module instead of
  coexisting with it. Accepted rather than fixed a different way, in the
  same register `Bytes` joining `RESERVED_TYPE_NAMES` was: a trap silently
  resolving to whichever definition loads first is worse than one migration
  line.
- **A deadline may now accompany any wait, not only `Wait::Deadline` and
  `Wait::Io`.** `try_stage` no longer treats a second staged deadline as an
  automatic collision: two deadlines merge to the earlier by `min`, and
  `Wait::Task` grows a field to carry one — `Wait::Task(i64)` becomes
  `Wait::Task { id: i64, deadline: Option<Instant> }`. Every other pairing
  (Task+Task, Io+Io) still collides and aborts, unchanged.
  `earliest_deadline` and `deadlock_report` are exhaustive matches the
  compiler forced onto the new shape; `wake_due` is not — its `retain` ends
  in `_ => true` — so it needed an explicit added arm, pinned by a test that
  fails if that arm is missing (omitting it does not fail to compile, panic,
  or diagnose anything; it just hangs).
- **`sleep` is level-triggered, not edge-triggered.** `poll_sleep` now
  re-checks `now >= deadline` on every poll instead of completing
  unconditionally on its second one, becoming structurally identical to
  `poll_join` — forced by the widening above, since a task can now be woken
  for a deadline that is not its own. It also stores a **deadline** in
  epoch-nanoseconds rather than a duration: the slot is renamed again,
  `SLEEP_SLOT_NANOS` → `SLEEP_SLOT_DEADLINE_NANOS`, and `deadline_from_
  nanos` is replaced by two helpers, `deadline_nanos_from_now` (clamps a
  raw duration argument to non-negative, once, at construction) and
  `instant_from_deadline_nanos` (converts the stored absolute deadline back
  to an `Instant` for staging, replacing a panicking `Instant + Duration`
  with `checked_add` plus a halving-loop fallback). The fallback's own
  guarantee is stated carefully rather than absolutely: it is **not**
  structurally impossible for it to hand back an instant the executor treats
  as already due — the loop's lower bound is `base + headroom/2`, which the
  arithmetic alone does not put ahead of `now`. What holds is empirical and
  holds twice over: `Instant` headroom from a process-start `base` vastly
  exceeds process uptime on every supported backend, so the loop lands
  astronomically far out; and the fallback is unreachable through this
  crate's API at all, because `deadline_nanos_from_now` saturates at
  `i64::MAX` nanoseconds and `checked_add` of that always succeeds on the
  first attempt. Clamping the result forward to `now + 1ns` to make the
  property structural is recorded at the function as a **rejected**
  alternative: it would reintroduce exactly the livelock the fallback
  replaced, because `poll_sleep` re-checks the stored *integer* deadline and
  would re-stage on every 1ns wake. Consequence worth naming: a sleep or
  timeout's deadline now runs from **construction**, not first poll — invisible for
  `sleep(d).await` written inline, observable for a future built and held
  before being awaited.
- **`timeout<T>`, previously recorded here as deliberately not delivered,
  shipped in this increment** — see Added, above, for the abandonment
  contract. Its three blockers are each resolved by a change above: the
  staging collision, by the widened `try_stage`; `poll_sleep`'s
  edge-triggering, by making it level-triggered; and the undefined
  abandonment semantics, by choosing abandonment and documenting its one
  leak (`connect`). Also recorded in `nova-spec/20-STDLIB.md` §9's own
  amendment and
  `docs/superpowers/specs/2026-08-18-timeout-combinator-design.md`.
- **`std/time`'s private `pad2`/`pad3` helpers are gone, replaced by
  `.pad(2)`/`.pad(3)` calls on the values themselves**, inside
  `SystemTime::to_iso8601`'s single interpolation line. **Internal only,
  with no surface effect** — `pad2`/`pad3` were never `pub`, so no caller
  outside `std/time` could reach them, and the six ISO-8601 golden outputs
  (`1970-01-01T00:00:00.000Z`, `2000-02-29T00:00:00.000Z`,
  `2024-02-29T00:00:00.000Z`, `2100-03-01T00:00:00.000Z`,
  `2025-12-31T23:59:59.999Z`, `2025-08-31T00:01:03.007Z`) are unchanged
  byte-for-byte — a reader diffing this branch should not go looking for a
  breaking change here. Verified beyond the goldens: a review compared the
  deleted hand-rolled padding against `Int::pad` across every integer
  0–1000, with zero mismatches.

- **`nova-spec/13-RUNTIME.md` section 4 corrected**, and it was false in every
  subsection. It specified a Tokio-backed, work-stealing, multi-threaded
  executor; a `trait NovaFuture` with a `Context` and a `Poll<NovaValue>`;
  `task.spawn(async { ... })` module-path syntax with an awaitable handle;
  structured cancellation via drop-cancels-child and `task.cancel()`; and a
  channel destructured from a tuple, backed by Tokio's `mpsc::channel`.
  Measured against the tree: the workspace depends on **no Tokio at all**
  (zero hits across every `Cargo.toml` and `Cargo.lock`), `task.rs` opens
  "A single-threaded cooperative executor", the real poll ABI is a frozen
  `unsafe extern "C-unwind" fn(*mut u8, *mut u8) -> i64` whose `task_ctx` is
  always null, `spawn`/`block_on`/`yield_now` are free functions with
  `handle.join().await` rather than `handle.await`, cancellation is filed by
  ADR 0009 as an open residual gap, and the channel is pure Nova over a
  private ring. Section 4.4 is relabelled **NOT BUILT** rather than deleted,
  since cancellation remains intent; its two blockers are now named (`Drop`
  unimplemented, and no interrupt hook in a frozen ABI). The correction also
  reaches outside section 4, because fixing the wording alone would have left
  the file contradicting itself: section 1's premise no longer cites Tokio as
  the thing being leveraged, its architecture diagram no longer lists a
  "Tokio executor" component, section 8's "No Tokio" for WASM no longer
  implies Tokio elsewhere, and section 9's `--minimal` no longer excludes a
  dependency that does not exist. Section 9's comparison to a ~3 MB
  Rust+Tokio hello world stays — that is a claim about Rust, not about Nova.
  This is the first dated amendment in `13-RUNTIME.md`; `20-STDLIB.md` had
  been the only file under `nova-spec/` carrying the convention. Routed here
  by `docs/adr/0017-std-sync-channel-shape.md`.
- **`nova-spec/13-RUNTIME.md` sections 2.1 and 3 corrected in the same pass.**
  Section 3 named bdwgc then MMTk; the collector is hand-written, and the
  workspace depends on no third-party collector at all. Its declared
  compiler-facing interface — `nova_gc_alloc(size, type_id)`,
  `nova_gc_register_root(slot)`, `nova_gc_safepoint()`, `nova_gc_init()` —
  exists in **no** form; the real API is `alloc(size, scan: bool)` plus
  `add_root`/`remove_root` taking an object pointer rather than a slot, with
  `nova_gc_scan_range` and a `nova_gc_collect_roots` shim in `gc_stack.c`.
  Three differences are substantive, not cosmetic: `scan: bool` replaces
  `type_id` because a conservative collector has no use for type identity;
  roots pin by address, not by slot; and **there is no safepoint** — the
  claim that the compiler emits `nova_gc_safepoint()` at loop back-edges was
  false, and collection triggers from `alloc` on a growth threshold, so a
  program that allocates nothing never collects. 3.2 (MMTk) is relabelled an
  aspiration, with the note that its blocker is the same fact that forces 3.1
  to be conservative: neither codegen backend emits stack maps. 3.4's
  `Drop`-based finalizer is relabelled NOT BUILT, and the per-object hook
  that *does* exist is named — the sweep calls `task::forget_freed_state(addr)`
  for every freed object, receiving the address and nothing else, which is
  precisely why ADRs 0012 and 0017 both chose an explicit `close`.
  Section 2.1 followed because it could not be left standing: it specified an
  in-band `ObjectHeader { type_id, flags }` before every object's fields, and
  there is **no header** — metadata lives in a side table
  (`struct Obj { addr, size, scan, marked }`), which is the same fact that
  makes 3.3's `type_id` wrong. Section 1's diagram and section 8's WASM notes
  were updated for both, since "No bdwgc" implied bdwgc elsewhere exactly as
  "No Tokio" did.

- **`nova-spec/13-RUNTIME.md` sections 5 through 10 audited, completing the
  file.** Section 5 contradicted itself: it said a panic aborts the current
  task "not whole process by default" and propagates to an `await` site as
  `Err`, three lines above a block calling `std::process::abort()`. A panic
  ends the process; there is no unwinding and no per-task recovery, the entry
  point is `nova_rt_panic_str(s: *const NovaStr) -> !` rather than
  `nova_panic(msg, len)`, and the `Err` claim is precluded by 4.2 rather than
  merely unimplemented — a generated poll frame has no landing pads. No
  `--panic=abort` flag exists and none is needed. Section 7 was worse, because
  it is what a contributor reads to add a runtime hook: it described reaching
  the runtime via `extern "nova-rt"` declarations, which exist in no `.nova`
  file and which `std/core/lib.nova` records as **deliberately rejected** —
  `nova_`-prefixed extern symbols are compiler-reserved, "so a user-visible
  `extern` was not an option either." Rewritten to describe the real route (a
  compiler-known `Builtin`, a `nova_rt_*` function, and a line in `symbols()`)
  and to name the one seam the compiler cannot enforce, `symbols()`, where an
  omission compiles clean and fails at JIT link time — with
  `every_rt_func_symbol_is_registered_with_the_jit` as its guard. It gives no
  count of forced seams on purpose: that number has moved as the compiler grew.
  Four of section 7's six example functions did not exist at all. Sections 6
  and 10 get labels rather than rewrites, since they are unmarked intent rather
  than a misdescribed mechanism: 6.1/6.2 need a `nova.toml`, `@c_import`,
  `unsafe` blocks and a `--crate-type` flag that do not exist, and section 10's
  stress and benchmark bullets have no harness behind them.
- **`std/json`'s `stringify` no longer recurses.** It walks a work list on the
  heap — `Work` is `Chunk(String)` or `Value(Pending)`, and `Pending { v, d }`
  is a record rather than a second payload on the variant because Nova rejects
  tuples (`E0900`) — so nesting depth is no longer a native stack cost. Filed
  as a change and not only as an addition, because it changes the meaning of
  code that already compiled, in both directions: a value deeper than the old
  stack limit now **renders** where it used to end the process (the recursive
  form overflowed somewhere between 10 000 and 16 000 levels, measured), and a
  value past `MAX_RENDER_DEPTH` now **panics with a named message** where it
  used to die by stack overflow with no message at all. The `Object` arm's
  `None` fallback is deliberately unchanged and now pinned: the member
  separator is pushed **outside** the `match`, so a key that `keys()` reports
  and `get()` misses leaves a comma with no member after it, exactly as before
  the function stopped recursing. That arm is reachable, because `Map` exposes
  every field and Nova has no field privacy — `json_object_forged_map.nova`
  builds such a map and pins the output, so the separator's position is
  load-bearing rather than cosmetic. Repairing the fallback is a separate
  change with its own record.
- **Every string accumulator in `std/json` is linear in what it emits.** Each
  one appends into a `Vec<Char>` and drains once through
  `vec_chars_to_string`, replacing `out = "${out}..."`, which rebuilds the
  whole string per step: `quote`'s and `scan_str`'s, each building one string
  literal, and `stringify`'s own output buffer, which replaces the
  whole-document rebuild its `Array` and `Object` arms performed. Read that
  roster rather than a count of it — a count is what goes stale when a later
  increment adds an accumulator — and re-run the module's own mechanical
  check, `grep -n 'out = "${out}' std/json/lib.nova`, which must match nothing
  but text a comment quotes for illustration. The drain's **exact-length copy
  is load-bearing** and is not redundant with the `Vec`'s backing array: that
  array is capacity, not length, so encoding it directly would append the
  filler character of every unused slot, and because capacity is always a
  power of two here a mutation returning it passes at any length that happens
  to equal one. **Measured 2026-08-25, debug build, Windows**: an array of
  4 000 / 8 000 / 16 000 one-character numbers — 8 001 / 16 001 / 32 001
  characters of output — renders in **108 / 126 / 247 ms** net and parses in
  **112 / 121 / 164 ms** net, where net is the minimum of five `nova run`
  invocations minus the minimum of five `nova check` invocations of the same
  program, two invocations discarded as warm-up first, that compile baseline
  being 51-62 ms across every program timed. So the **~32 KB document the
  earlier entry says takes about twelve seconds to render takes about a
  quarter of a second**, and rendering is within a small factor of parsing
  instead of tens of times worse. **The before-evidence to quote is the
  same-build one**, and this bullet cited the wrong measurement until
  2026-08-25: `docs/superpowers/specs/2026-08-25-std-json-hardening-design.md`
  records the pre-change library timed on **this same build on 2026-08-25** at
  **231 / 1 239 / 9 482 ms net of a 129 ms baseline**, for exactly these three
  sizes. So rendering 32 001 characters went from **9 482 ms net to 247 ms net,
  a reduction of about 9.2 seconds**, with both halves from one build. The
  2026-08-23 figures (236 / 1 309 / 11 622 ms, ~180 ms baseline) are the older
  **corroborating** measurement: same shape, same order of magnitude, a
  different session and a different baseline. This bullet's earlier text leaned
  on those and claimed "a change of over eleven seconds"; that **overstated
  what one build supports and is corrected to ~9.2 s**. What still crosses
  sessions is only the after-measurement's own baseline, ~52 ms against that
  document's 129 ms, and no gap of that size accounts for a multi-second change
  either way; a single controlled A/B in one sitting would need the pre-change
  `std/json/lib.nova` reinstated and the workspace rebuilt, since it is
  `include_str!`'d into the binary, and that was not done in the session that
  produced the after-numbers. And **quote the absolutes, not a ratio per
  doubling**: the
  old entry's own "5.5x then 8.9x" understates a quadratic because memcpy
  throughput rises with block size, and a ratio from the new numbers
  understates the improvement because a fixed per-run cost the netting does
  not remove flattens it at small N. Measured in the same session on the
  retired idiom itself, for shape rather than for absolutes: the same text
  built in user space by rebuilding an accumulator with interpolation once per
  element cost 26 / 62 / 155 ms net at those sizes — 6.0x the time for 4x the
  work, against 2.3x for the shipped path — and that is a **floor** under what
  the old `Array` arm paid rather than a reconstruction of it, since that arm
  rebuilt the whole accumulator twice per element, once for the separator and
  once for the element.

- **`str_hash` is seeded once per process and finalized, so a `String`'s hash
  differs between runs of the same binary.** `nova_rt_str_hash`
  (`crates/nova-runtime/src/lib.rs`) was unseeded FNV-1a over the bytes; it is
  now FNV-1a whose offset basis is a per-process seed, followed by splitmix64's
  finalizer — the same function `std/core`'s `mix64` computes. The seed is a
  `OnceLock<u64>` initialised on first use from
  `std::collections::hash_map::RandomState`, which is how Rust's own `HashMap`
  seeds itself: **no new dependency** and nothing above MSRV 1.78. One value for
  the whole process, deliberately not per thread and not per call, since a `Map`
  built under one seed and probed under another finds nothing.
  **Nova code can recover that seed exactly, in one call**, and an earlier draft
  of this entry claimed the opposite — it read "no route from Nova to the seed
  value", which is false: `str_hash` is the route. `("").hash()` returns
  splitmix64's finalizer applied to the raw seed, FNV's loop body never running
  on an empty string, and that finalizer is a bijection with a published
  inverse. Measured: one `("").hash()` was inverted to a seed, that seed then
  predicted two further hashes from the same process exactly, and four processes
  gave four different values. **Precomputation resistance still holds** — the
  seed is drawn per process, so a colliding key set cannot be built offline
  against a process that has not started, and recovering the seed means first
  obtaining a hash *from the running process*. **The adaptive case is now
  concrete rather than a category**: an attacker who can obtain one `String`
  hash from the process can recover its seed and construct collisions for that
  process. That is the mechanism behind the out-of-scope statement the
  known-limitations bullet below already carries, not a separate exposure. The
  channel is ADR 0005's one-shot `fn hash(self) -> Int` returning a whole
  64-bit result in one call, which predates this increment: seeding did not open
  it, it made the value behind it worth recovering.
  **No API changed, and nothing has to be edited to keep compiling.** `pub trait
  Hash { fn hash(self) -> Int }` keeps its signature, no `impl Hash` was edited,
  no intrinsic was added, and no `std` library source changed behaviour. That is
  source compatibility, not behavioural compatibility — a program that read a
  `String`'s hash and expected the same answer from a later run of the same
  binary now gets a different one. What a caller can observe is
  layout: **`Map::keys()` order can now differ between runs of one unchanged
  binary when the keys are `String`s** — not must, since a different seed may
  land on the same layout — so an observed order must not be treated as
  reproducible. Sort, or assert per key. `Int`, `Bool` and `Char` keys hash
  through `mix64`, which is not seeded, so their layout is unchanged and stable
  across runs.
  [Forward marker, 2026-08-28: that sentence is now false, and it is retracted
  by the Changed entry below beginning "`std/core`'s `Int`, `Bool` and `Char`
  hashing is seeded once per process too". Those impls XOR a separate
  per-process seed into `mix64`'s input, so an `Int`-, `Bool`- or
  `Char`-keyed layout moves between runs exactly as a `String`-keyed one
  does. `mix64` itself is still not seeded, which is a different statement.
  The wording here is left byte-identical and superseded by this marker rather
  than edited, by the convention this file's 2026-08-26 and 2026-08-27 forward
  markers also follow: a shipped entry keeps what it claimed at the time.]
  **Why the finalizer and not the seed alone**, which was the cheaper design and
  was measured and rejected: `Map` selects buckets with `hash & (cap - 1)`, the
  low bits, and FNV-1a's low bits barely depend on its basis — bit 0 of the
  result is bit 0 of the basis XOR the parity of the input bytes' low bits, so
  changing the basis flips bit 0 identically for both keys of a colliding pair
  and leaves the collision standing. The absolute figures, **seed-specific and
  not machine-specific** — this is deterministic integer arithmetic over given
  bytes, so a different seed moves them and a different machine does not: a
  constructed 48-key attack at capacity 64 put all 48 in one bucket under the
  shipped hash; without the finalizer, four fresh seeds left 30, 7, 6 and 16 in
  one bucket, and those same four seeds with the finalizer left 3, 4, 4 and 3,
  where an ideal keyed hash gives about 2. At capacity 256 with 192 keys: 192
  under the shipped hash, then 28, 7, 9 and 21 without the finalizer against 3,
  5, 4 and 4 with it, ideal about 2. Those columns are per seed, so the worst
  pairing is 30 against 3 and no single number stands for either design. Diffusion, keys changing bucket when
  the seed changes: 66.7% without the finalizer and 87.3% with it at capacity 8,
  against an ideal of 87.5%; 66.7% and 93.5% at capacity 16, ideal 93.8%.
  Independently, of 500 pairs colliding in the low 16 bits under the shipped
  basis, 9 still collided under a different basis where chance alone predicts
  0.01. Method and full figures are in
  `docs/superpowers/specs/2026-08-26-map-hashdos-design.md` §2; the reasoning is
  at `splitmix64_finalize` in the runtime. Re-run that harness rather than
  trusting these numbers.
  **Records amended rather than rewritten:**
  `docs/adr/0005-mutable-receivers-and-one-shot-hash.md` gains a dated amendment
  recording that its Migration-path closing paragraph — "replacing FNV-1a inside
  `nova_rt_str_hash` ... and seeding either from a process-start value" — governs
  this change, not its Consequences bullet reading "a seeded hasher is a
  `Hasher`-shaped question, i.e. it is the migration below"; the broader reading
  nearly produced a breaking change with a deprecation cycle for a change that
  needed neither. `nova-spec/20-STDLIB.md` §7 and §12 and
  `docs/adr/0018-std-json-scope-and-build-order.md` §8 carry dated amendments of
  their own.

- **`std/core`'s `Int`, `Bool` and `Char` hashing is seeded once per process
  too, so those hashes — and a `Map`'s `keys()` order over such keys — differ
  between runs of the same binary.** Each of those impls now computes
  `mix64(key ^ int_hash_seed())`. The seed is a `OnceLock<u64>` drawn inside the
  runtime from `std::collections::hash_map::RandomState` by a call separate from
  the string seed's, so the two differ **effectively certainly** — equality is
  possible by chance at about 2^-64, and what the separate call buys is that
  they differ rather than that they are independent. **No new dependency** and
  nothing above MSRV 1.78. It goes into `mix64`'s **input**, not its output,
  and that is load-bearing rather than stylistic — `Map` selects buckets with
  `hash & (cap - 1)`, so `mix64(x) ^ seed` would leave the consulted bits as
  `(mix64(x) & mask)` XOR `(seed & mask)`, a permutation of the buckets that
  leaves every colliding pair still colliding. It would look like seeding and
  buy nothing.
  **`mix64` itself is deliberately untouched, and what that preserves is a
  freedom.** ADR 0005 makes it module-private on purpose, since publishing it
  would make its exact definition a compatibility surface, and reserves the
  right to replace "`mix64`'s constants or rounds". A ruling to publish it, so
  that the golden fixture could call it directly, was made during this
  increment and **retracted on those grounds**; the reserved freedom is still
  reserved rather than spent, and seeding the mixer in place would have been the
  other way to spend it.
  **One new intrinsic**, `int_hash_seed` (`Builtin::STD_ONLY`), backed by
  `nova_rt_int_hash_seed` — plain `extern "C"` and not `"C-unwind"`, for the
  reason that export's doc comment gives. `pub trait Hash { fn hash(self) ->
  Int }` keeps its signature and nothing has to be edited to keep compiling,
  `std` being embedded with `include_str!` and recompiled on every `nova`
  invocation. The `impl Hash` blocks for `Int`, `Bool` and `Char` did change,
  which is where the observable difference comes from.
  **Nova code can recover this seed too, in one call.** `(0).hash()` is
  `mix64(0 ^ seed)`, hence `mix64(seed)`, and `mix64` is a bijection.
  `tests/runtime/hash.nova` now carries a `mix64_inv` and performs that
  recovery, so the channel is demonstrated by a test rather than only stated —
  it has to be, because cancelling the seed is how that fixture reaches
  `mix64`'s canonical splitmix64 vectors without calling a module-private
  function. The consequence takes the shape the entry above records for
  `("").hash()`: an attacker who can obtain one primitive hash from a running
  process recovers that process's seed and can construct collisions for it,
  while an attacker who cannot observe the process still cannot build a
  colliding set before it starts. **Precomputation resistance is the half that
  survives**, and it is asserted rather than argued, by
  `hashdos_precomputed_int_key_set_does_not_survive_a_new_process`
  (`crates/nova-cli/tests/run_tests.rs`), whose threshold and derived bound are
  in its own doc comment. The `Int`, `Bool` and `Char` path is **exactly as
  strong as the `String` path and no stronger**: the timing-adaptive adversary
  stays out of scope and the hash stays non-cryptographic.
  **What moved in the goldens, and which way each moved.**
  `tests/runtime/hash.stdout` lost its two `&7` histograms outright — they
  pinned exact bucket counts, which the seed randomises, and the obvious
  replacement, a largest-bucket bound, is a trap at eight buckets. Where an
  exact count used to print, a derived bound prints now on the `buckets
  reached` line, at 6 of 8; on the `keys -64..63 reach` line, at 76 of 256; and
  on the negative-hash count over the keys 0 to 255, confined to `80..176`. One
  exact count did not move at all and its standing changed instead: the
  complement-collision count still reads `0`, and it is now a theorem holding
  at every seed rather than a measurement over sampled ones. The golden's
  `splitmix64 canonical x1=true x3=true` line is byte-identical to its
  pre-increment form. `tests/runtime/collections.nova` dropped a printed count
  of how many of 16 `Int` keys hash negative, which under seeding is
  `Binomial(16, 1/2)`, and which `collections_run`,
  `collections_build_standalone` and `collections_under_gc_stress` would each
  have had to agree on in a separately launched process. Every derivation is in
  `tests/runtime/hash.nova`'s header rather than restated here, including what
  the figures are and are not: each is exact for a model in which the hashes are
  independent and uniform, they are not independent — every one is a
  deterministic function of a single 64-bit seed — so each is an estimate for
  the run, and any figure summing non-disjoint events is a Bonferroni upper
  bound within that model.
  **A probe that cannot check this, recorded because it was used.**
  Standing a literal `0` in for the seed call reproduces the unseeded output by
  construction, since `x ^ 0 == x`, so such a probe cannot tell "invariant at
  every seed" from "equal at seed 0". Two golden lines were misclassified that
  way while the split was being planned. Reason about whether the seed cancels,
  or sample many seeds.
  **Records amended rather than rewritten:**
  `docs/adr/0005-mutable-receivers-and-one-shot-hash.md` gains a dated amendment
  closing its Phase 2.2a disclosure for `Int`, `Bool` and `Char`, recording that
  the earlier decision to leave them attackable was right when written and that
  this increment took the other side, and recording that its `mix64` privacy
  decision and its reserved freedom were tested and held. `nova-spec/20-STDLIB.md`
  §7 and §12, `docs/adr/0018-std-json-scope-and-build-order.md` §8 and
  `nova-spec/13-RUNTIME.md` §7 gain dated amendments of their own. The bullets in
  this file whose gate wording this falsifies carry forward markers to here,
  with their wording left byte-identical and superseded by the marker rather
  than edited — the convention this file's 2026-08-26 and 2026-08-27 forward
  markers already follow.

### Known limitations / follow-ups

- **Adversarially chosen object keys make both `std/json` directions
  quadratic in the number of keys, and neither new cap touches it.** This is
  a disclosure rather than a regression: it was true before this increment and
  is stated now because the increment invites the question. `stringify`'s
  `Object` arm performs one `Map` lookup per member and `parse` one insert per
  key; `Map` selects buckets as `k.hash() & (cap - 1)` and probes **linearly**
  (`std/collections/lib.nova`, `slot_of` with the probe loops in `insert` and
  `find`); and `impl Hash for String` in `std/core` is `str_hash`, FNV-1a,
  which the runtime documents at `nova_rt_str_hash`
  (`crates/nova-runtime/src/lib.rs`) as "*not* collision-resistant" and not to
  "be used for anything security-sensitive". [Forward marker, 2026-08-26: the
  algorithm named in that sentence is superseded — `str_hash` is now seeded
  FNV-1a followed by splitmix64's finalizer, recorded in the Changed entry
  above and in the bullet below beginning "Seeding `str_hash` narrowed"; the
  wording here is left byte-identical because that bullet quotes it, and the
  "not collision-resistant" caution it carries still holds.] Keys chosen to
  collide therefore
  grow one probe chain that every lookup and insert walks — quadratic in the
  number of keys, independently of `MAX_DEPTH`, of `MAX_RENDER_DEPTH` and of
  the buffer, because neither cap counts keys and the buffer only makes
  emitting text linear. Depth is not the shape of this one; width is.
  **The governing decision is already recorded**, in
  `docs/adr/0005-mutable-receivers-and-one-shot-hash.md`, which states that
  "**Hashes are not randomized per process**, so a `Map` is HashDoS-attackable
  by adversarial keys", that neither FNV-1a nor `mix64` is collision-resistant,
  and that this is "Acceptable for Phase 2.2a". What is new here is not the
  exposure but its **`std/json`-specific consequence** — one `Map` lookup per
  member and one insert per key turn it into a quadratic in *both* directions
  of the codec — and the gate ruling below.
  **Phase 2's throughput gate is therefore not claimable on untrusted input on
  the strength of this increment.** That gate (`00-MASTER-SPEC.md:245`) is
  `examples/05-json-api` serving 10k+ req/sec, which needs positions 10 and 11
  together — this module reading object keys somebody else chose, behind an
  HTTP server that does not exist yet — and a depth cap plus a linear buffer
  do not answer a collision attack.
  **The remedy is the one ADR 0005 names, not a new intrinsic.** That ADR
  frames it as a `Hasher`-shaped question: per-map hasher choice, or HashDoS
  resistance via a seed, reached through the accumulating-`Hasher` migration
  it describes — a breaking change with a deprecation cycle, and a
  `std/collections` question rather than a `std/json` one, since every
  `Map<String, _>` in the language has the same exposure and `std/json` is
  only where it faces untrusted input. An earlier draft of this entry called
  the remedy "a new intrinsic first"; that is **retracted** as a
  misdescription of a decision ADR 0005 had already taken. A seed does still
  need entropy, and the accurate statement is narrower than the one drafted
  here before: **no runtime function exposes entropy to Nova**, with the
  durable form of that being the *check* rather than the assertion.
  **Amended 2026-08-26, before merge: the check named here was itself a false
  closed world.** It read "Nova reaches the runtime **only** through a
  compiler-known `Builtin` paired with a `nova_rt_*` function and a line in
  `symbols()`, so grep those lists rather than trust this sentence". The
  **only** is false and the prescribed grep cannot see what it misses: an
  `extern "C"` declaration in any `.nova` file is declared under its raw
  symbol name with `Linkage::Import` by `declare_externs`
  (`crates/nova-codegen-cranelift`) and satisfied by the JIT's dlsym fallback
  under `nova run` or the system linker under `nova build`, with no `Builtin`
  and no `symbols()` line involved. `collect_externs`
  (`crates/nova-typeck`) refuses `main` and every `nova_`-prefixed name as
  reserved (`E0900`, measured), so that route cannot alias a `nova_rt_*`
  symbol — but it reaches the C runtime, which is where this question lands.
  Measured 2026-08-26 on a debug build on Windows: `extern "C" { fn rand() ->
  Int }` runs under `nova run` and prints 41 then 18467, and the same file
  with `srand`/`time` built through `nova build` prints a `time(0)` that
  advances between runs. So the answer is narrower than "no": through the
  compiler's own surface Nova cannot obtain a random value —
  `random_bytes`/`random_int` are unstarted declarations, with no `ring` in
  `Cargo.lock` and no `std/crypto/` directory — while through the C runtime by
  FFI a Nova program already can. No `std` module declares an `extern` today
  (a grep under `std/` matches only prose), which is why `std/collections` has
  no seed to hand a `Hasher`; the routes to re-check are `collect_externs`,
  `declare_externs` and the `Builtin` table rather than this sentence. The draft claimed instead that the *runtime* has no
  entropy anywhere, citing the absence of a `rand` or `getrandom` dependency;
  that is retracted as well, being true only of the `Cargo.toml`s and false of
  the lockfile this file consults for `ring` — `getrandom` is in `Cargo.lock`
  by way of `rand` under `proptest`, and every `std` `HashMap` the runtime
  builds (`crates/nova-runtime/src/file.rs`) already seeds a `RandomState`
  from OS entropy. The barrier is exposure to Nova, not availability to the
  process. Where a `DefaultHasher` appears in the workspace it hashes a path
  deterministically for a cache-directory name, which is not an entropy
  source; the durable check is the predicate rather than a count of such
  sites, so grep for the constructor rather than trusting a tally here.
  [Forward marker, 2026-09-03, branch `std-crypto-hashes-hmac-random`: the
  inventory above is now false in several clauses, and the headline it was
  built around — "**no runtime function exposes entropy to Nova**" — was
  already false before this increment, by two routes this file records
  itself. The `extern "C"` route is the one measured in this very bullet; the
  other is `str_hash`, which the bullet directly below makes seeded, so
  `("").hash()` returns splitmix64's finalizer over the raw per-process seed
  and that finalizer inverts. **`std/crypto` is therefore not the first route
  from Nova to entropy**, and nothing here should be read as saying it is.
  What it adds is a deliberate, per-call entropy surface as distinct from a
  seed recoverable as a side effect of hashing: `random_bytes` and
  `random_int` over `Builtin::CryptoRandomBytes`/`CryptoRandomInt` and
  `ring`'s `SecureRandom`, returning `Result<Bytes, CryptoError>` and
  `Result<Int, CryptoError>`. So "through the compiler's own surface Nova
  cannot obtain a random value" is false, as are "`random_bytes`/`random_int`
  are unstarted declarations", "no `ring` in `Cargo.lock`" and "no
  `std/crypto/` directory"; "through the C runtime by FFI a Nova program
  already can" still stands and is not this increment's doing. The
  `extern` finding survives measurement — a grep under `std/` still matches
  only prose, and `std/crypto` crosses into Rust through intrinsics rather
  than an `extern` — but the inference drawn from it does not:
  `std/collections` does now have a seed available, because every
  `STD_MODULES` entry globs into every module, std into std included
  (`import_std_module`, `crates/nova-resolver`). That inference had already
  failed on the seeding work's account before this increment; a swappable
  seeded `Hasher` is still unbuilt for ADR 0005's reason rather than for want
  of a source, and the two reasons must not be merged. Two further clauses
  move: `crates/nova-runtime/Cargo.toml` now declares `ring` itself, so
  "true only of the `Cargo.toml`s" no longer holds, and `getrandom` no
  longer reaches `Cargo.lock` only "by way of `rand` under `proptest`" —
  `ring` pulls 0.2.17 directly, and the pre-existing 0.3.4 was never
  `proptest`'s alone either. The `std/crypto` entry above names the
  `Cargo.lock` parents that declare `getrandom` and gives the search that
  re-derives them; no count of routes belongs in this bullet, because that
  set moves with the dev-dependency graph. And "the barrier is exposure to
  Nova, not availability to the process" is discharged rather than narrowed:
  that exposure is what shipped. The `RandomState` and `DefaultHasher`
  clauses are untouched. Left byte-identical above, per this file's
  convention.]
- **Seeding `str_hash` narrowed the HashDoS exposure above; it did not close
  it, and two statements in the entry above are now too broad.** Read this
  before citing either. That entry says "`impl Hash for String` in `std/core`
  is `str_hash`, FNV-1a" — accurate when written, and superseded by the
  Changed entry above: it is seeded FNV-1a plus splitmix64's finalizer. And it
  says "**Phase 2's throughput gate is therefore not claimable on untrusted
  input on the strength of this increment**", which stays true of the
  `std/json` increment it describes and is too broad as a standing statement.
  What is claimable now: the gate **for string-keyed maps against a
  precomputing attacker**, one who must build a colliding key set before it can
  observe the process that will receive it.
  **What stays exposed.** `mix64` is untouched, so **`Int`,
  `Bool` and `Char` keys remain attackable by chosen keys** — their buckets are
  still a function of the key alone. That is a decision rather than an
  oversight: `tests/runtime/hash.stdout` pins `mix64`'s bucket histograms, its
  complement-collision count and its canonical splitmix64 values as a
  specification of the low-bit spreading `Map`'s masking depends on, and
  seeding it would trade that specification for a partial win on a path
  `std/json` does not take, its object keys being strings.
  [Forward marker, 2026-08-28: both halves of that are overtaken by the
  Changed entry above beginning "`std/core`'s `Int`, `Bool` and `Char`
  hashing is seeded once per process too". Those keys are seeded now, so a
  bucket is a function of the key and the process's seed rather than of the
  key alone, and an attacker who cannot read a hash out of the running
  process can no longer build a colliding set for it.
  `tests/runtime/hash.stdout` prints no histograms at all any more: the two
  `&7` lines were deleted and three exact counts became derived bounds. The
  decision this sentence records was right when it was written, and this
  increment took the other side of it, having established that the
  specification did not have to be spent in order to seed the impls. The
  wording here is left byte-identical and superseded by this marker rather than
  edited, by the convention this file's 2026-08-26 and 2026-08-27 forward
  markers also follow: a shipped entry keeps what it claimed at the time.]
  **Records still carrying the superseded exclusion**, named here because a
  reader who sweeps for that wording will land on them with no pointer
  otherwise: `docs/superpowers/plans/2026-08-26-map-hashdos.md`,
  `docs/superpowers/plans/2026-08-27-hashdos-resistance-test.md`,
  `docs/superpowers/specs/2026-08-25-std-json-hardening-design.md` and
  `docs/superpowers/specs/2026-08-26-map-hashdos-design.md`. The first two
  state the exclusion of `Int`, `Bool` and `Char` keys directly; the last two
  reach it through the Phase 2.2a disclosure that hashes are not randomized
  per process. What finds them, rather than a list that can go short as this
  one did: sweep for `not claimed for `Int``, for ``mix64` is unseeded`, and
  for `hashes are not randomized per process`, flattening comment and
  blockquote gutters first, since several of these sentences wrap. They are
  left to their own increments rather than edited from here, and ADR 0005's
  2026-08-28 amendment governs the wording in all of them. **The result
  is not cryptographic** — seeded, finalized FNV-1a is not SipHash and is not
  collision-resistant, which ADR 0005's wording already said and still says
  truly. And **an adversary who can observe timing and adapt is out of
  scope**; what the change buys is precomputation resistance plus diffusion,
  and even that lands near rather than at an ideal keyed hash — a constructed
  48-key attack at capacity 64 left 3, 4, 4 and 3 keys in a bucket across the
  four seeds measured, where an ideal gives about 2; seed-specific in the
  absolute and not machine-specific, this being deterministic integer
  arithmetic over given bytes. Figures
  and method are in the Changed entry above and in
  `docs/superpowers/specs/2026-08-26-map-hashdos-design.md` §2 and §4.
  **The resistance property itself is not test-asserted, and cannot be**:
  building a colliding set requires the seed the design exists to keep unknown.
  What is asserted is that the seed is live and varies across processes, that
  hashing is stable within one, and that diffusion holds as a seed-independent
  statistic. Anyone strengthening this should re-run the spec's §2 harness
  rather than trust its numbers. [Forward marker, 2026-08-27: the bolded
  sentence immediately above is retracted in both halves by the Added entry
  beginning "The HashDoS resistance property is now executed" — the property is
  asserted now, and its "cannot be" was false when written. The wording here is
  left byte-identical because that entry quotes it, and the assertions this
  sentence goes on to list are all still in place.]
  **A swappable seeded `Hasher` object is still unbuilt** and still needs the
  accumulating-`Hasher` migration ADR 0005 records, with its deprecation cycle;
  that is what the entry above was pointing at, and it remains the answer for
  per-map hasher choice rather than for this.
- **`stringify` is still not total over nesting depth**, and the reason
  changed rather than went away. `MAX_RENDER_DEPTH` tests depth alone, so it
  refuses a **legitimate acyclic value** past the bound as well as a cyclic
  one; the guard cannot tell them apart, and no error channel exists to report
  either through. Heap exhaustion still aborts the process without a
  `JsonError` too — `gc::alloc` calls `handle_alloc_error` with no
  alloc-error hook installed, there is no collect-and-retry on that path, and
  off Windows the collector is a no-op, so nothing is reclaimed until the
  process exits.
- **The asymptotic claims above are not test-asserted, and no timing
  assertion was added on purpose.** A wall-clock bound on a debug build,
  across fixtures that run in parallel on three platforms under variable
  load, is the shape that flakes; this suite has already had one
  intra-invocation flake investigated at length. What the suite does carry is
  `json_render_deep.nova`, and its discriminator is stronger than any timing
  claim: a 20 000-level value **ended the process** before this increment and
  renders now. That is measured, not projected — the recursive form spent one
  native stack frame per level, and this build rendered depth 10 000 and
  overflowed its stack at 16 000, which is why no fixture exercised deep
  nesting at all before (one that crashed the process would have failed the
  suite by construction). An earlier draft of this bullet said the fixture
  "completes in milliseconds now and would have taken about nine seconds
  before the change", which was **false and is retracted**: nine seconds was
  the flat 16 000-element array's figure, a different shape and a different
  fixture, and at 20 000 levels there was no slow path to be nine seconds
  slower than — the process died. That draft also called the fixture a
  discriminator that works "by completing rather than by hanging", a
  comparison that never existed, since the fixture is new in this increment.
  The asymptotic claim itself rests on the measurement above — recorded with
  its method, and re-runnable.
- **Phase 2 is still not complete**, and nothing here moves its gate:
  `examples/05-json-api` and `docs/benchmarks/` do not exist, position 10
  `std/http` and position 12 `std/crypto` are unstarted, and `20-STDLIB.md`
  §7 stays open on its own terms — `stringify_pretty` and
  `@derive(ToJson, FromJson)` remain unimplemented. `JsonValue`, `JsonError`,
  `ToJson`, `FromJson` and both `parse`/`stringify` signatures are unchanged
  by this increment; the caps, the guard and the buffer are all interior.
  [Forward marker, 2026-09-01: position 10 `std/http` is no longer
  unstarted — its server half ships, see the Added entry below beginning
  "`std/http`, a fourteenth `STD_MODULES` entry" and
  `docs/adr/0019-offset-table-intrinsic-boundary.md`. Position 12
  `std/crypto` remains the one Phase 2 module group this tree has not
  started; `examples/05-json-api` and `docs/benchmarks/` still do not
  exist, so Phase 2's gate is still not reached, for a narrower reason than
  when this bullet was written. `20-STDLIB.md` §7's own openness is
  unaffected by this note. Left byte-identical above, per this file's
  convention.]
  [Forward marker, 2026-09-03, branch `std-crypto-hashes-hmac-random`: of
  the four things the marker directly above names, this increment moves one.
  Position 12 `std/crypto` has started — hashes, HMAC and random ship, AEAD
  does not, BLAKE3 is refused by the `ring` backing — so "the one Phase 2
  module group this tree has not started" no longer names anything.
  `examples/05-json-api` is still genuinely absent. `docs/benchmarks/` had
  already existed since the `phase-2-gate-benchmark` increment recorded
  earlier in this section, so that clause of the marker above was already
  false before `std/crypto` shipped and is not credited here. Phase 2's gate
  is still not reached, and "**Phase 2 is still not complete**" in the bullet
  above still holds, as does `20-STDLIB.md` §7's own openness. Left
  byte-identical above, per this file's convention.]
  [Forward marker, 2026-09-10, branch `examples-05-json-api`: the
  `examples/05-json-api` clause carried by the marker above is now false — the
  example exists, and was measured at 455.5 req/sec against `/users` at a
  ten-user collection. **The gate is still not reached**, for a different
  reason than absence: that is short of the 10k+ criterion by a factor of
  roughly twenty-two, and the ratio against Bun that
  `nova-spec/60-EXAMPLES.md` §5 also asks for is still unmeasured, though Bun
  1.3.0 is installed on this project's development host and so that half is now
  measurable rather than blocked. See the `[Unreleased]` section at the top of
  this file and `examples/05-json-api/BENCHMARK.md`. Nothing else the marker
  above names moved here. Left byte-identical above, per this file's
  convention.]

- **The `C-unwind` exports in `nova-runtime` that are nullary and return `i64`
  — `nova_rt_log_config_level`, `nova_rt_log_config_to_stderr`,
  `nova_rt_time_now_nanos` and `nova_rt_time_now_epoch_nanos`, which is all of
  them at that signature — use `extern "C-unwind"` while being reachable from
  compiled Nova frames, and whether that is right is open rather than
  settled.** The shape is the point, and naming it keeps the list from reading
  as every `C-unwind` export in that crate: others fall outside it, among them
  `nova_rt_log_set_config`, which takes two parameters and returns nothing, and
  `nova_rt_task_yield_future`, which is nullary but returns a pointer. Only the
  signature this increment's own export shares is in question. This increment
  gave its
  own new export, `nova_rt_int_hash_seed`, plain `extern "C"`, on the reasoning
  that `crate::task::PollFn`'s doc reserves the `"C-unwind"` permission for that
  module's Rust-side entry points rather than for compiled Nova frames, and that
  a generated Nova frame carries no landing pads, no drop glue and no unwind
  table for an unwinder to resolve an unwind against. By that reasoning each
  export named above is the same question with a different panic profile — what
  can panic inside each differs, and none of them was examined here. The
  divergence predates this increment, no export named above was changed by it,
  and it wants a decision recorded somewhere other than a doc comment. Nothing
  in this increment supplies one, and this entry does not decide it either.
  [Examined, 2026-08-30: **the hazard the paragraph above anticipates does not
  exist for any of the four, so the ABI question is moot rather than open.** Each
  was read for its panic paths. `nova_rt_time_now_epoch_nanos` handles both arms
  of `duration_since` and clamps its conversion, so nothing in it can panic.
  `nova_rt_log_config_level` and `nova_rt_log_config_to_stderr` reduce to a
  `Cell` read behind `thread_local!`, whose `with` fails only during or after
  that thread-local's destruction at thread exit -- reasoning, not measurement,
  but Nova code does not run at thread exit. `nova_rt_time_now_nanos` was the one
  real finding and is fixed rather than argued about: it reached `Instant::elapsed`,
  whose saturation `std` documents while reserving the right to "reintroduce the
  panic in some circumstances", so its panic-freedom was on loan. It now calls
  `saturating_duration_since`, whose contract *is* the saturation, moving the
  property into this repository's own code. **No ABI was changed**, because with
  no panic to permit the `"C-unwind"` grant confers nothing. The tripwire, for
  whoever adds to these: a panicking path introduced into `log`'s config reader
  or either time helper would make that grant live, and the question in this
  paragraph would become real -- it is moot on the current bodies, not on the
  signature.]

## [0.2.0-alpha.1] - 2026-08-16

Standard-library-core progress milestone, and a **pre-release on purpose**.
Phase 2 is not done: of the 13 module groups in `nova-spec/00-MASTER-SPEC.md`
§3, six are complete, two are partial, and five are unstarted — and the Phase 2
gate (`examples/05-json-api` at 10k+ req/sec, with methodology in
`docs/benchmarks/`) cannot yet be assessed, because neither artifact exists.
§7 reserves `v0.{phase}.0` for a phase that is DONE, so this ships as
`v0.2.0-alpha.1` and leaves `v0.2.0` for the gate.

What it does deliver, on top of v0.1.0: a module system, an async runtime with
a real single-threaded executor and three wake sources, a `Bytes` type,
`std/io` with `Read`/`Write` and stdio, `std/fs` on both Strings and bytes with
`File`/`open`/`OpenOptions`, `std/collections`, `std/strings`, `std/test` with
`nova test`, and an I/O poller with a `std/net` TCP client that demonstrably
suspends rather than spins.

Verified at the tag: `cargo build --locked --workspace` then 973 passed, 0
failed, 8 ignored across 44 targets; `clippy --locked --all-targets
--all-features -D warnings` and `cargo fmt --all --check` clean; seven CI
checks green on ubuntu, windows and macos, including an MSRV 1.78 leg that
asserts the compiler it runs.

### Added (Phase 2 — standard library core, in progress)
- Module system (Phase 2.0): multi-file programs with `import`. One file is one
  module (its file stem); `import m` brings all of module `m`'s `pub` items into
  scope, `import m::{a, b}` brings the named ones, and only `pub` items are
  importable — private items stay module-local (ADR 0003). The driver loads the
  entry plus every transitively imported `<name>.nova` beside it; the resolver
  builds per-module namespaces, enforces visibility, and merges all items into
  one program so whole-program monomorphization is unchanged. Cross-module
  records, functions, and traits (including generic bounds over an imported
  trait) work under both backends. Dangling imports and private-item imports
  report `E0001`. (`import as` aliases and qualified `m::name` paths are later
  increments.)
- Method-level generics (Phase 2.0): an inherent method may introduce its own
  generic parameters on top of the impl's — e.g. `impl<T> Box<T> { fn map<U>(self,
  f: fn(T) -> U) -> Box<U> { … } }`. The method's parameters are inferred from
  the call arguments (the impl's from the receiver), inline bounds (`<U: Show>`)
  are enforced at monomorphization, and each concrete instantiation is
  monomorphized separately. Implemented via a flat generic layout — impl
  parameters first, method parameters after — so substitution, bound checking,
  and monomorphization stay uniform. Generic parameters that shadow an impl
  parameter report `E0403`.
- Generic trait methods (Phase 2.0): a trait method may now declare its own
  generic parameters — `trait Mapper { fn remap<U>(self, f: fn(Int) -> U) -> U }`
  — in the trait declaration (required or default-bodied) and in its impls. The
  method's type arguments are inferred per call site (`Self` at `Param(0)`, the
  method's generics after) and threaded into monomorphization so each concrete
  instantiation is compiled separately; inline bounds are enforced at
  monomorphization (`E0013`). An impl method whose generic arity *or* bounds
  disagree with the trait's is rejected (`E0072`), so the trait method signature
  the caller programs against is the contract every impl honors — an impl may
  neither drop nor add a method-generic bound. Dispatch works both on concrete
  receivers and through a `T: Trait` bound in a generic function. `async` on a
  trait-method declaration is rejected (`E0900`) like every other method site.
- Duplicate generic parameter names are now rejected (`E0403`) at every site a
  generic list can be written — free functions, records, sum types, trait
  methods, and `impl` blocks — not only impl methods. A silent duplicate had
  kept just the last binding, leaving the earlier parameter a phantom the
  program could never name.
- `where` clauses (Phase 2.0): an out-of-line spelling of generic bounds on
  functions, impl blocks, and inherent methods — `fn label<T>(x: T) -> String
  where T: Show { … }` is equivalent to the inline `<T: Show>`, and
  `impl<T> Box<T> where T: Show { … }` is the conditional impl `impl<T: Show>`.
  Bounds accumulate on top of any inline bounds and are enforced at
  monomorphization. A `where` clause may only constrain one of the item's own
  type parameters; constraints on concrete/compound types (`where Box<T>:
  Trait`) and on trait methods are rejected with `E0900`.
- Prelude (Phase 2.0): `Option<T> = | Some(T) | None` and `Result<T, E> =
  | Ok(T) | Err(E)` are now built in — available in every module with no import
  or definition. They are compiled as an implicit module and glob-imported into
  every user module, so they use the ordinary generic sum-type and
  monomorphization machinery (and cost nothing when unused). A program may still
  define its own `Option`/`Result`, which shadows the prelude.
- extern / FFI (Phase 2.0): `extern "C" { fn sqrt(x: Float) -> Float }` declares
  external C functions callable like ordinary functions. Symbols resolve against
  the C runtime with no extra configuration — the Cranelift JIT's dlsym fallback
  under `nova run`, and the system linker under `nova build`. The emitted symbol
  is the raw (unmangled) declared name, imported into both backends. Supported:
  the C ABI (`"C"` or omitted) and FFI-safe scalar types — `Int`↔`int64_t`,
  `Float`↔`double`, `Bool`↔`_Bool`, and a unit (`void`) return. Non-scalar types
  (String, records, arrays — GC heap values), other ABIs, and generic/async/
  `where` extern declarations are rejected with `E0900`; symbols that collide
  with the compiler's own (`nova_*`, `main`) are reserved. Note: because `Int`
  is 64-bit, C functions that use narrower integers (32-bit `int`, e.g. `abs`,
  `getchar`) cannot be declared correctly yet and will truncate — declare only
  `int64_t`/`long long`/`double` C functions for now. (Pointers, strings,
  variadics, `link_name`, and fixed-width C integers are later increments.)
- `panic(msg: String)` builtin (Phase 2.1): aborts the process — prints
  `nova: panic: <msg>` to stderr and calls `std::process::abort()` (no
  unwinding) — via a new runtime function, `nova_rt_panic_str`. Typed
  `Never`, so a `panic(...)` call unifies with whatever type its context
  expects and can stand as a match arm's or `if`-branch's tail expression,
  e.g. the `None`/`Err` arm of `std/core`'s `unwrap()`. Declared in both
  codegen backends' runtime-declaration lists (Cranelift's `ALL_RT`, LLVM's
  `DECLS`). Like `println`/`print`, `panic` is seeded into *every* module's
  scope (`Builtin::GLOBAL`), so it is now a reserved word: a user
  `fn panic(...)` reports `E0002: duplicate definition of 'panic'` with the
  note "`panic` is a compiler builtin". This is deliberate — `panic` is
  user-visible language surface — and is the opposite of `str_cmp` below,
  which is scoped to `std/core` alone precisely so it does *not* reserve a
  name in user code.
- `nova_rt_str_cmp` (Phase 2.1): a runtime function comparing two strings
  byte-lexicographically and returning `-1`/`0`/`1`. Needed because Nova has
  no built-in string ordering to write one *in* Nova source — `String` has
  neither length nor indexing, and `String < String` is `E0013` by design —
  and `std/core`'s `Ord for String` needs one (below).
- Associated-function call syntax, `Type::f(args)` (Phase 2.1): a self-less
  method — one declared with no `self` receiver, in an inherent impl or a
  trait impl — is now callable as `Type::f(...)`, e.g. `P::new()` for
  `impl P { fn new() -> P { ... } }`, or `Int::zero()` for
  `trait Zero { fn zero() -> Self }` + `impl Zero for Int { ... }`. Also
  dispatches through a generic bound inside a generic function
  (`fn make<T: Zero>() -> T { T::zero() }` resolves `T::zero()` to whichever
  concrete impl the call site's `T` turns out to be). `Type` may now also be
  a primitive (`Int`/`Float`/`Bool`/`Char`/`String`) for both inherent and
  trait associated functions — primitive type names previously had no entry
  in the resolver's type namespace at all, so every `Primitive::f()` call
  fell through to a misleading `E0900: module-qualified paths are not
  supported yet`. `std/core`'s `Int::default()` (and the equivalent for
  every other primitive) depends on this.
- Supertraits, `trait Ord: Eq` (Phase 2.1): a trait declaration may name one
  or more supertraits; an impl of the subtrait for a type `R` must be paired
  with an impl of each direct supertrait for that same `R`, or `E0072` names
  the specific supertrait that is missing. A bound `T: Subtrait` (and a
  subtrait's own default-method bodies, reaching the supertrait through
  `Self`) has the supertrait's bounds folded in too, so `std/core`'s
  `Ord`-bounded code can call `Eq`'s `eq`/`ne` without a function separately
  requiring `T: Eq`. Diamond and cyclic supertrait graphs are deduplicated
  and the expansion always terminates. A trait's own `where` clause is now
  parsed and rejected as `E0900` (previously parsed and silently discarded
  with no effect at all — `trait B where Self: A` enforced nothing).
- `std/core`, Nova's first standard-library module (Phase 2.1): real Nova
  source at `std/core/lib.nova`, embedded into the compiler binary
  (`include_str!`) and compiled as one more implicit module — appended last
  and glob-imported into every user module at the lowest priority, so its
  names need no `import` and a user definition of the same name silently
  shadows it (`docs/adr/0004-stdlib-compile-model.md` records this compile
  model and why it is an embed rather than a disk search path or a
  precompiled artifact). Silent shadowing covers the *item* namespaces only:
  a user `impl<T> Option<T>` (or `impl<T, E> Result<T, E>`) that redefines a
  method `std/core` already provides — `map`, `unwrap`, `is_some`, … — is a
  normal overlapping-inherent-impl conflict and reports `E0074: method 'x' is
  defined by multiple overlapping inherent impls`; `std/core`'s impls get no
  immunity from coherence. The method names the six traits claim on the five
  primitives are likewise not shadowable (see ADR 0004's Consequences).
  Contents: `Option<T>`/`Result<T, E>` (previously a
  hardcoded two-line prelude string, now real source checked and diagnosed
  like any other module) gain full method sets — `Option`: `is_some`,
  `is_none`, `map`, `and_then`, `unwrap`, `unwrap_or`, `ok_or`; `Result`:
  `is_ok`, `is_err`, `map`, `map_err`, `and_then`, `unwrap`, `unwrap_or` —
  plus six core traits, each implemented for all five primitive types
  (`Int`, `Float`, `Bool`, `Char`, `String`): `Display` and `Debug` (a
  direct `.fmt()`/`.dbg()` call and a generic `T: Display`/`T: Debug` bound
  now work uniformly across primitives and user types alike; `Debug` quotes
  where `Display` does not — `String` as `"…"`, `Char` as `'…'`, with `Char`
  escaping the backslash, the delimiting quote, and the control escapes the
  lexer accepts, so its output round-trips as a Nova char literal. Known
  limitation: `Debug for String` cannot escape its content, so a string
  containing `"` or `\` debugs to something that is not a valid literal —
  Nova has no way to inspect a string's contents from Nova source, so closing
  this needs a new `std/core`-scoped builtin); `Eq` (`eq`, plus a defaulted `ne`);
  `Ord: Eq` (`cmp(self, other: Self) -> Ordering`; `Bool` orders via
  `if`/`else` and `String` via the new `str_cmp` builtin above — seeded only
  into `std/core`'s own module scope, not a globally reserved word, since
  `String` fails FFI-safety and a `nova_`-prefixed `extern` symbol is
  reserved, ruling out the two ways a library-level string comparison would
  normally reach the runtime); `Clone`; and `Default` (including
  `Default for Char`, `'\0'`).
- Deferred from `std/core` (Phase 2.1), each needing its own design before
  it can be added rather than being an incidental extension of what's here:
  `std/fmt` (richer formatting beyond `Display`/`Debug`), `std/io`,
  `Iterator` (needs a laziness / `for`-loop-desugaring story), `Hash` (best
  designed alongside the collection types it would serve), and `Copy`
  (implicit-copy value semantics, tied to an ownership/move model Nova does
  not have yet).
- Record field assignment, `rec.f = v` (Phase 2.2a): records were immutable
  after construction, which blocked every collection and most future std work.
  Mutability reuses the existing `place_root` chain walk that array element
  assignment already used, so `rec.inner.f = v` and `make().f = v` are rejected
  at the root with `E0060` exactly as `arr[i] = v` is. The store mirrors the
  field *read*'s `8 * index` offset in both backends — the index/type lookup is
  now one shared function — so reads and writes cannot disagree about layout.
  Records are heap objects, so **assignment is alias-visible**: two bindings to
  the same record see each other's writes (`let mut alias = c` then
  `alias.n = 99` changes `c.n`), and the same holds through a `mut self` method
  because the receiver is passed as the same pointer, not copied. That is
  deliberate reference semantics, not an oversight, and it is executed under
  both backends by `tests/runtime/field_assign.nova`. The `E0900` fallback for
  an assignment target that is none of the assignable forms now names all three
  ("a local variable, array element, or record field") instead of only the two
  that predated this change.
- The mutable-receiver rule (Phase 2.2a, `docs/adr/0005-mutable-receivers-and-one-shot-hash.md`
  §1): **calling a method that declares `mut self` now requires a mutable
  receiver place**, reported as `E0060` with the same ``declare it as `let mut
  …` `` note the two assignment forms carry — except when the immutable root is
  a method's own receiver, where the note says to declare it as `mut self`,
  since `let mut self` is not Nova syntax and the advice would be
  unfollowable. All three forms (`arr[i] = v`, `rec.f = v`, and a `mut self`
  call) now share one `require_mutable_place` helper, so the classification, the
  code and the note exist once. Previously `let v = Vec::new()`
  followed by `v.push(1)` was accepted while the equivalent `v.len = v.len + 1`
  was `E0060` — the same effect got two different answers depending on whether
  it was spelled as a field assignment or wrapped in a one-line method, which
  reduced `mut` to gating a syntax rather than an effect. The receiver may be
  any place, not just a bare local (`self.map.insert(k, v)` from inside a
  `mut self` method resolves through the `self` root — that is how `Set` is
  built on `Map`), a temporary receiver (`make().bump()`) is rejected as not a
  place, and the check is a no-op for plain `self` readers, so only the `mut`
  keyword demands anything of callers. Consequently every mutating std API
  declares `mut self` and every caller needs `let mut`. **Known gap, documented
  rather than closed:** trait-method calls are *not* covered — for a generic
  receiver there is no single impl to consult and `hir::TraitMethod` has no
  receiver-mutability field, so `impl Tr for P { fn m(mut self) { … } }` called
  as `p.m()` on an immutable `p` is still accepted. The collections use
  inherent impls only; ADR 0005 §1 records the three-step migration path and
  why closing it first needs a conformance rule for an impl whose receiver
  mutability disagrees with its trait's.
- Repeat-array literal, `[init; n]` (Phase 2.2a): arrays could only come from
  element-by-element literals, so there was no way to allocate one of *runtime*
  length — exactly what a growable collection needs. `init` is a
  **caller-supplied** value rather than a zero or null fill, which is what
  keeps a fresh array from ever holding uninitialized memory and is why no
  `Default` bound is needed anywhere in `std/collections`: `Vec::push` fills
  with the element being pushed, and `Map` fills its key/value arrays with the
  pair being inserted (`state`'s `0` filler happens to be exactly the "empty"
  tag, so a fresh table is empty by construction). `init` is evaluated
  **once**, and that one value is stored into every slot — these are *not* `n`
  copies, so for a heap element type all `n` slots are the same object:
  `[Cell { n: 0 }; 3]` is one `Cell` seen three times and `a[0].n = 42` shows
  through `a[1]` and `a[2]`, and `[Vec::new(); rows]` is one `Vec`, not `rows`
  of them. That is the same deliberate reference semantics as field assignment
  above (Nova has no `Copy` and so no per-slot clone to insert), and
  `tests/runtime/array_repeat.nova` executes the record case under both
  backends. The fill loop is emitted in MIR with the existing block machinery,
  so both backends need only the new `ArrayAlloc` statement. **Both ends of the
  length range abort** rather than being clamped — `[x; -1]` and
  `[x; 1 << 60]` both call the same `nova_rt_panic_str` path, with "array
  length must not be negative" and "array length is too large" — following
  `check_bounds`' abort-on-bad-input precedent. Both bounds are memory safety,
  because the backends compute the allocation size as `8 * len + 8` with
  *wrapping* arithmetic: a large negative length overflows the multiplication,
  and a length above `(i64::MAX - 8) / 8` wraps the size back to negative,
  which `gc::alloc`'s `size.max(8)` clamps to an 8-byte block that the
  deliberately unchecked fill loop then runs off the end of. A clamp instead of
  an abort would also let a clamped-to-zero capacity silently spin a growable
  collection.
- A second embedded std module (Phase 2.2a): `std/core` was loaded through a
  seam that assumed exactly one implicit module. It is now a list, so
  `std/collections` lives in its own file (`std/collections/lib.nova`) with the
  same compile model as `std/core` (ADR 0004 — embedded with `include_str!`,
  appended last, glob-imported at lowest priority, silently shadowable). The
  driver registers a `FileId` per std module so diagnostics still name a real
  file, and the std-only builtin gating now asks whether a module is *a* std
  module rather than *the* std module.
- `Hash` (Phase 2.2a, ADR 0005 §2): `pub trait Hash { fn hash(self) -> Int }`
  in `std/core`, with impls for `Int`, `Bool`, `Char` and `String` and the
  contract that `a.eq(b)` implies `a.hash() == b.hash()`. It is **one-shot**
  rather than `nova-spec`'s streaming `Hasher` protocol, which Nova cannot
  express: a hasher must accumulate into a field, needing `mut` on a parameter
  plus a `mut self` *trait* method — precisely the gap §1 leaves open — and the
  whole mechanism would then rest on alias visibility rather than on anything
  the type says. ADR 0005 §2 records that this is a commitment, not a stopgap:
  `hash` is the trait's only method, so switching shapes would break every impl
  and call site. Backed by `mix64`, the splitmix64 finalizer (module-private, so
  it enters no user namespace) for `Int`/`Bool`/`Char`, and two std-only
  builtins: `str_hash` (over the runtime's new FNV-1a `nova_rt_str_hash`,
  because `String` has no length, indexing or iteration and is not FFI-safe, so
  Nova cannot walk its bytes) and `char_to_int` (Nova has no `as` casts and no
  other `Char` → `Int` conversion; it is the first builtin with no runtime
  function at all, since `Char` and `Int` are both `MirTy::I64` and `nova-mir`
  lowers it to a register move). Being std-scoped rather than global, neither
  becomes a reserved word. **Mask a hash; never shift one and never read its
  high bits** — `hash & (cap - 1)` over a power-of-two capacity is the only
  supported way to get a bucket index, because a hash spans the full `Int`
  range including negatives (so `hash % cap` can be a negative index), the high
  bits are not an independent second hash, and `mix64`'s guarantees are stated
  over its whole 64-bit result. **There is deliberately no `Hash for Float`**, a
  documented deviation from `20-STDLIB.md`: NaN never equals itself, so a NaN
  key would be inserted and then unfindable even by the expression that
  produced it, and `0.0 == -0.0` while their bit patterns differ, so any
  bitwise hash would break the `eq` ⇒ equal-hash contract. That needs a NaN
  decision belonging with the `Ord for Float` caveat, and `float_has_no_hash_impl`
  pins the absence so re-adding it is a deliberate act.
- `std/collections`, Nova's second standard-library module — `Vec`, `Map` and
  `Set`, written **in Nova** (Phase 2.2a):
  - `Vec<T>`: `new`, `len`, `is_empty`, `push`, `pop`, `get`, `set`, `clear`.
    Growth doubles from 4 by allocating `[x; newcap]` with the pushed element
    as the filler and copying the existing elements back; the record object's
    address never changes and the array's only referent is that field, so the
    conservative non-moving collector needs no special handling. `get` returns
    `Option<T>` *by value* rather than the spec's `Option<&T>` — Nova has no
    references, and for heap types the value is the pointer, so it still
    behaves referentially. `set` out of range panics.
  - `Map<K, V>` for `K: Hash + Eq`: `new`, `len`, `is_empty`, `insert`, `get`,
    `contains_key`, `remove`. Open addressing with linear probing over a
    power-of-two capacity, so a bucket is `hash & (cap - 1)`. Removal leaves a
    **tombstone**, which is what keeps probe chains intact across a deletion —
    including chains that wrap past the end of the table — and tombstones count
    toward the 3/4 load threshold, so a remove-heavy workload cannot degrade
    into an all-tombstone scan. `insert` probes *past* a tombstone to either the
    key itself or an empty slot before storing back into the first tombstone it
    passed, so a replacement can never leave a second, permanently shadowed
    copy behind the hole. Growth doubles and reinserts only the live entries,
    which is also what clears the tombstones. `insert` returns the previous
    value; `remove` returns the removed one.
  - `Set<T>` for `T: Hash + Eq`: `new`, `len`, `is_empty`, `insert`,
    `contains`, `remove`, backed by a `Map<T, Bool>` so the probing, tombstone
    and growth logic lives in exactly one place. `insert` and `remove` report
    whether the set changed.
  - The bound sits on each `impl`, not on the record's generic parameters: a
    bound on a record's generic parameter is rejected with `E0900`, not
    silently accepted (see "Fixed" below). On the impl it is real, and a
    non-`Hash` key is `E0013` at monomorphization. Reachability pruning rooted
    at `main` keeps a program that touches no collection from paying for any
    of it.
    *(Superseded in Phase 2.2d for **records**: a bound on a record's type
    parameter is now accepted, as a resolution scope for projections in field
    types, and is not enforced at construction. The **sum-type** form is
    unchanged and still `E0900`. `Map` and `Set` still carry their bounds on the
    impl, so nothing about this entry's collections changed. See the Phase 2.2d
    entry below and `docs/adr/0007-record-parameter-bounds.md` §1.)*
  - The whole module is exercised end-to-end by `tests/runtime/collections.nova`
    under `nova run`, `nova build` **and `NOVA_GC_STRESS=1`** (collect on every
    allocation): `Vec` across three growths, `Map` through two rehashes with the
    load-factor arithmetic visible, mid-chain and wrapping-chain removals with
    lookups past the hole, tombstone reuse, replacement-behind-tombstones with
    no shadowed duplicate, a user record as a key/element with its own `Hash`
    and `Eq`, `Map<String, Int>` through the runtime hash, negative `Int` keys,
    and `Set` dedup.
- Deferred from `std/collections` (Phase 2.2a), each blocked on a language
  feature rather than on effort:
  - **Iteration on any collection** — `iter()` and `for x in coll`. Needs
    `Iterator` *plus* associated types (`type Item`), which Nova does not have;
    `for` currently works only over integer ranges. Iterating a `Map`'s pairs
    additionally needs tuples, which Nova also lacks, so even
    `for (k, v) in m` has no expressible element type. This is the single
    biggest gap: today a collection can only be read back through the keys or
    indices the caller already holds.
    *(Superseded in two steps, and only in part. Phase 2.2c shipped
    `Iterator`, `VecIter<T>` and `Vec::iter()`; Phase 2.2d added `for x in it`
    and six default methods; the position-11 `std/json` increment added
    `Map::keys(self) -> [K]`. So a `Vec` no longer needs its indices held,
    and a `Map`'s keys can be enumerated without them. What still holds of
    the sentence above: a `Map`'s **values** and **pairs** have no API at
    all, `Set` cannot be enumerated even though it is a `Map` underneath,
    and no container is itself iterable — there is no `IntoIterator`, so it
    is `for x in c.iter()` and never `for x in c`. See the Phase 2.2c and
    2.2d entries below and the `std/json` entry above.)*
  - `Queue` / `Deque` — a ring buffer is expressible, but its `pop_front` would
    want the same iteration story to be useful, and `20-STDLIB.md`'s shape is
    not settled.
  - `Vec::with_capacity` — it would need a `T` to fill the reserved slots with,
    and Nova cannot express reserved-but-uninitialized capacity at all (which is
    the same reason `[init; n]` takes a caller-supplied filler).
  - `Hash for Float` — see the `Hash` entry above; it needs a NaN decision.
  - `std/strings` — string operations beyond `Eq`/`Ord`/`Display`. `String` has
    no length, indexing or iteration from Nova source, so every operation needs
    a new std-scoped builtin plus a runtime function; that is a module-sized
    design, not an increment on this one.
- `std/strings`, Nova's third standard-library module — five new runtime-backed
  intrinsics plus 18 inherent `String` methods, written in Nova (Phase 2.2b):
  - Five new std-only builtins (`Builtin::STD_ONLY` grows from `[Builtin; 3]` to
    `[Builtin; 8]`, so none becomes a reserved word in user code): `str_len_chars`,
    `str_chars` (`String -> [Char]`), `str_from_chars` (`[Char] -> String`),
    `str_to_upper` and `str_to_lower`, each backed by its own `nova_rt_str_*`
    runtime function. `str_chars` is the first intrinsic to construct a Nova
    array from the runtime (`{ len, elem0, elem1, … }`, scanned, matching
    codegen's own array layout byte-for-byte) — a layout mistake there would be
    a silent miscompile, not a crash, so it is pinned by a Nova-level test that
    reads `.len()` back and indexes elements, not by inspecting the Rust code.
  - `std/strings/lib.nova`, the third embedded std module (same compile model as
    `std/core` and `std/collections`: `include_str!`, appended last, glob-imported
    at lowest priority, silently shadowable — ADR 0004), holding the language's
    first inherent `impl String` block, with 18 methods: `len`, `is_empty`,
    `chars`, `char_at`, `slice`, `contains`, `starts_with`, `ends_with`,
    `index_of`, `split`, `trim`, `trim_start`, `trim_end`, `to_upper`, `to_lower`,
    `repeat`, `reverse`, `join`. **Every index and length is in codepoints
    (Unicode scalar values), never bytes** — `"café".len()` is 4 though its UTF-8
    is 5 bytes, and `"日本語".len()` is 3. Consequently these 18 names are now
    reserved on `String`, but by *shadowing* rather than by conflict: an
    inherent method wins by priority over a same-named trait method, so a user
    trait implementing e.g. `trim` for `String` still compiles and `s.trim()`
    silently resolves to the std method instead — gentler than the `E0015`
    ambiguity a second *trait* impl would cause, but still a permanent
    commitment.
  - Error-handling shape follows the `std/collections` precedent: `char_at`
    returns `Option<Char>` (`None` for an out-of-range *or* negative index,
    matching `Vec::get`); `slice(start, end)` panics on an invalid range
    (`start < 0`, `end > len`, or `start > end` — `start == end` is valid and
    yields `""`), matching `Vec::set`; `index_of` returns `Option<Int>` rather
    than encoding absence as `-1`. `split`'s pinned semantics: a missing
    separator yields a one-element array holding the whole string, never an
    empty one; adjacent/leading/trailing separators produce empty pieces with
    no collapsing; an empty separator splits into single codepoints (the
    JavaScript behaviour — Rust adds boundary empties, Python raises, so there
    is no consensus to inherit) and `"".split("")` is `[]`. `join` hangs off the
    separator (`",".join(parts)`, Python-style) rather than being a free
    function, so it does not take the name `join` away from every module via
    glob import. Case mapping (`to_upper`/`to_lower`) is whole-string, not
    `Char -> Char`, because it is not always 1-to-1: `"ß".to_upper()` is `"SS"`
    (2 codepoints, longer than the input) and `"İ".to_lower()` is `"i"` plus a
    combining dot-above (2 codepoints).
  - Deliberate limitations, accepted for this increment rather than overlooked:
    the `trim` family's whitespace test is an explicit list (space, `\t`, `\n`,
    `\r`, and four common Unicode spaces), not Unicode's full `White_Space`
    property; every method that decodes the string at all — `char_at` (the one
    the module's own header flags as the quadratic hazard when called in a
    loop), `slice`, `starts_with`, `ends_with` (which decodes twice, once per
    operand), `contains`, `index_of`, `split`, the `trim` family, `reverse`,
    `repeat`, `join`, and `std/core`'s `Debug for String` — decodes the whole
    string to a `[Char]` first, so each call is O(n) allocation — a 1 MB
    haystack allocates roughly 8 MB — accepted because the Nova-level API is
    unchanged if a `str_find` fast path is ever added underneath it; and there
    is no `replace`, no `pad_start`/`pad_end`, no `split_once`, and no
    `String -> Int`/`Float` parsing.
  - The whole module is exercised end-to-end by `tests/runtime/strings.nova`
    under `nova run`, `nova build` **and `NOVA_GC_STRESS=1`**: byte-vs-codepoint
    length, `chars()`'s array read back from Nova, both `char_at` boundaries,
    `slice`'s half-open boundary plus a nonzero-`start` offset with a
    multi-byte prefix, a round-trip through `slice`+`join` for ASCII/accented/
    CJK/emoji input, every pinned `split` row including a self-overlapping
    separator, search boundaries (an anchored vs. merely-occurring-somewhere
    needle, an odd-index mismatch inside the shared `chars_match_at`
    primitive that backs `starts_with`/`ends_with`/`index_of`/`contains`/
    `split`, empty needle, same-length haystack/needle), the trim family's
    own all-whitespace fallback, an odd-length whitespace run, non-ASCII
    whitespace and `\r`, `repeat`, `reverse`, and whole-string case mapping
    including both directions on `""`.
- Deferred from `std/strings` (Phase 2.2b), each blocked on a language feature
  or a scope decision rather than on effort: `replace`, `pad_start`/`pad_end`,
  `split_once`; `String -> Int`/`Float` parsing (needed by `std/json` later, but
  it raises its own questions — radix, overflow, leading `+`, surrounding
  whitespace — that would widen this increment); grapheme-cluster segmentation
  (Nova's `Char` is a Unicode scalar value, not a grapheme); an exact
  `char::is_whitespace` intrinsic (the approximate list above stands in for
  it); and `nova_rt_str_find`/other fast paths for the O(n)-per-call cost
  noted above.
- **Associated types (Phase 2.2c)** — `trait Iterator { type Item }` and
  projections written `Self::Item` / `I::Item`. A trait may declare associated
  types; an impl binds each one (`type Item = T`), and conformance checks the
  set in both directions — `E0070` for a binding the trait requires and the
  impl omits, `E0071` for one the trait never declared.
  - **Syntax is `::`, deviating from `nova-spec/20-STDLIB.md:95`, which wrote
    `Self.Item` with a dot** (ADR 0006, and the spec is corrected). `::` reuses
    a path form the parser already produced — `A::B` in type position always
    parsed and was rejected by *typeck*, so the projection syntax cost zero
    parser work — and it is already Nova's reach-into-a-type operator
    (`P::new()`, `T::default()`). `Self.Item` does not parse at all.
  - **Represented as `Ty::Assoc { on, assoc }`**, where `assoc` is the
    associated type's own `DefId` under a new `DefKind::AssocType`. Resolved by
    **normalization at seams, not by deferred obligations**: the unifier is a
    210-line Robinson engine whose entire state is `vars: Vec<Option<Ty>>`, with
    no impl table and no constraint queue, and giving it one would have been the
    larger change. The shared core is `hir::normalize_ty(&Ty, &[ImplInfo])` in
    `nova-hir` — a free function over a slice, which is the one signature both
    the type checker (`&self.impls`) and monomorphization (`&module.impls`) can
    satisfy. It is never called from `unify`.
  - Normalization runs **wherever a checked type is consumed** — considerably
    more places in the type checker than the design's three predicted seams —
    plus impl signature checking and, after `subst`, monomorphization. (No count
    is given deliberately: three readers counting the call sites during review
    got three different answers depending on whether they counted logical seams
    or `self.normalize(` calls, and a number here would go stale on the next
    task. `grep` is the authority.) Impl signature checking needed a **separate
    pass after the impl table is complete**: `collect_impls` calls conformance
    ten lines before pushing the `ImplInfo`, so normalizing in place cannot see
    the impl being checked, and hoisting the push instead would make resolution
    depend on declaration order — which Nova deliberately does not have for
    impls.
  - **`Self` is no longer a legal generic-parameter name (`E0076`).** It had
    been accepted, so `impl<Self: It> W<Self>` type-checked with `Self` meaning
    an ordinary parameter rather than the impl's self type — two meanings for
    one token in one scope.
  - Cyclic bindings are rejected (`E0077`, `type Item = Self::Item` and mutual
    chains), while the legitimate chain `type A = Self::B` / `type B = Int`
    still resolves. Normalization is bounded by **two** independent allowances
    and reports rather than diverging: a depth limit (`E0078`, reachable from a
    chain longer than 64) and a total-work allowance (`E0078`, for a *branching*
    chain, which is exponential in depth). Both are load-bearing and measured:
    dropping the work allowance makes a 58-line accepted program take longer
    than 60 seconds; dropping the depth limit overflows the stack.
  - A projection that somehow survives to monomorphization is `E0079` rather
    than reaching code generation. That path is not reachable from source today
    — every probe of it hit an earlier diagnostic first — and is pinned by a
    `nova-mir` unit test, which is the honest way to test a backstop.
  - **The mutable-receiver rule now covers trait methods** (`E0060`), closing
    ADR 0005 §1's documented gap, which `Iterator::next(mut self)` required.
    The check sits at the single point where a trait call's receiver is emitted,
    because the gap turned out to have **five** routes, not one: a direct call,
    a generic bound, a supertrait bound, a trait default body delegating to a
    mutator, and string interpolation reaching a `fmt(mut self)` through a path
    that bypasses ordinary method dispatch entirely.

    **This is a behaviour change, not only an addition.** Code that compiled
    before may now report `E0060`: calling a `mut self` trait method on an
    immutable binding was silently accepted and did mutate. The fix at a call
    site is `let mut x = …`; at a function parameter it is `mut x: T` in the
    signature — note the `E0060` message currently suggests `let mut` even for
    a parameter, which is the wrong advice for that case and is queued. Nothing
    in `std` relied on the permissive behaviour — `VecIter::next` is std's only
    `mut self` in a trait impl and nothing in `std` calls it; every other
    `mut self` method there is in an inherent impl and takes the pre-existing
    route — and no gate fixture output moved.
  - Deliberately out of scope: `Map::iter()` yielding key/value pairs, which
    needs tuples; generic associated types (`I::Item<Int>` is `E0012`); and
    bounds on an associated type (`type Item: Display` is `E0900`).
  - **Known limitation — a projection parameter must not precede the parameter
    that determines it.** `fn f<I: It>(y: I::Item, x: I)` *declares* fine, but
    every call reports `argument to 'f' has type 'Int' but '?0::Item' was
    expected`: `I` is not yet pinned when the first argument is checked, and
    normalization has nothing to resolve. **There is no workaround** —
    annotating the argument does not help — so put the determining parameter
    first (`fn f<I: It>(x: I, y: I::Item)`), which works. This is the price of
    resolving projections at seams instead of deferring them to a constraint
    queue, and the `?0` in that message is an internal inference variable that
    should not be user-visible; both are recorded in the design doc §4.2.
  - **`Iterator` in `std/core`, `VecIter<T>` and `Vec::iter()` in
    `std/collections`** — the consumer the whole increment exists for.
    `pub trait Iterator { type Item  fn next(mut self) -> Option<Self::Item> }`,
    with `pub record VecIter<T> { v: Vec<T>, i: Int }` and
    `impl<T> Iterator for VecIter<T> { type Item = T }`. `iter()` went into
    `std/collections`' **existing** `impl<T> Vec<T>` block rather than a second
    inherent impl on the same type, which nothing in std or the test suite
    exercises. `Item` is bound to the impl's own parameter, not to a primitive,
    so every projection through it goes through `subst` — a monomorphic
    `type Item = Char` would have left that path untested while appearing to
    pass. The impl writes `-> Option<T>` rather than echoing
    `-> Option<Self::Item>`; both are accepted, and the equivalence was checked
    on the shipped impl, not only on a test-local trait.
    - **An iterator must be held in a `mut` binding or arrive as a `mut`
      parameter**, or `next()` is `E0060`. That is the visible face of the
      `mut self` trait-method rule above, and `mut` on a *parameter* is what
      carries it when the iterator arrives as an argument — there is no `let mut`
      to reach for there. (The `E0060` note still advises `let mut` on that
      route, which is wrong advice for a parameter; queued.)
    - `mut self` on `next` is load-bearing, not stylistic: with plain `self` on
      both the trait and the impl, `VecIter::next`'s own body does not compile
      (`E0060`, cannot assign to a field of immutable self). Measured, which is
      why the trait could not be declared before ADR 0005 §1's gap closed.
    - **`Iterator` is implemented for no primitive**, unlike the six traits
      above it in `std/core`, so `next` is *not* taken away from user code on
      `Int`/`Float`/`Bool`/`Char`/`String` the way `fmt`/`eq`/`cmp`/`clone`/
      `default` are (ADR 0004, "method names are not soft-reserved").
    - `VecIter` holds the `Vec` by pointer, so it **aliases** the caller's
      storage rather than copying it: a `push` during iteration is visible to
      the iterator, and an element appended after `next` has already answered
      `None` is still yielded by the following call. Documented and pinned by a
      test rather than prevented — preventing it needs borrow tracking the
      language does not have. Record field visibility is also parsed and never
      enforced, so `VecIter`'s cursor (like `Vec`'s `len`) is writable from any
      user program; pre-existing, and bounded — breaking the invariant produces
      a bounds-check abort, not memory unsafety.
    - Iterating today means a hand-written `while` plus a `match` on the
      `Option`. Still absent, all deliberate: **no `for x in it`** desugar; **no
      default methods**, so no `map`/`filter`/`collect`/`fold`; **no `Set` or
      `String` iterator** (`chars()` already returns an indexable `[Char]`, so
      nothing regresses); **no `IntoIterator`**; and no backwards inference —
      unifying a projection with a concrete type never deduces its `Self`.
  - **The gate:** `tests/runtime/assoc_types.{nova,stdout}`, run three ways
    (`assoc_types_run`, `assoc_types_build_standalone`,
    `assoc_types_under_gc_stress`) — a fourth committed fixture beside
    `collections`, `std_core` and `strings`, and the first coverage of
    associated-type code through the object-file backend and under
    `NOVA_GC_STRESS=1` at all.
    - One measured fact from building it is worth recording, because it makes an
      obvious-looking test toothless: **`mir_ty` maps `Int` *and* `Char` to
      `MirTy::I64`, and `String`/`Record`/`Sum`/`Array` to `MirTy::Ptr`, which is
      `pointer_type()` — `types::I64` on x86-64.** So at the level a backend can
      see, `Int`, `Char`, `String` and every heap type are one type. A generic
      function naming a projection resolved to the *wrong* one of them
      miscompiles silently: `fn first_or<I: Iterator>(mut it: I, dflt: I::Item)
      -> I::Item` at `Vec<Int>` + `Vec<String>` survives a mutation that makes
      monomorphization's normalization cache its first answer, byte-identically,
      and so does `Vec<Int>` + `Vec<Char>`. Only `Bool` (`I8`) and `Float`
      (`F64`) have distinguishable machine classes. Every generic block in the
      fixture therefore instantiates at `Bool` and at `Float`, and each one
      independently kills that mutation.
  - **Three constructs that compiled before now do not.** All three were
    silently accepted, and each was found by review or probing rather than
    predicted:
    - **A projection in an impl's self type** — `impl<T: It> Tr for W<T::Item>`
      — is now `E0900`. It type-checked, but impl selection recovers an impl's
      arguments by structural matching and cannot invert a projection, so such an
      impl could never be selected; worse, it was invisible to overlap checking,
      so it coexisted with `impl Tr for W<Int>` without the `E0074` that pair
      would otherwise get. Dead code that also punched a hole in coherence.
    - **A trait declaring the same associated type twice**, and — the same
      defect wearing different clothes — **a trait declaring the same method
      name twice** — are now `E0403`, the existing duplicate-name code. Both
      previously kept one binding silently.
  - **Fixed, all pre-existing and none introduced by this increment:**
    - `Ty::Error` no longer reaches a user-facing `E0072` as the literal
      `{error}`. A poisoned or unresolvable associated-type binding produced its
      real diagnostic *plus* a meaningless follow-on comparing against
      `{error}`. The cause is worth recording: `Ty` derives `PartialEq` with no
      `Error` absorption, so at the impl signature comparison an `Error` on one
      side **forces** a mismatch — the exact opposite of its behaviour at
      `unify`, where it absorbs. The guard is transitive, because
      `Option<{error}>` is a `Sum`, not a `Ty::Error`.
    - **An impl may now echo a supertrait's associated type.** A trait method
      could name `Self::Elem` inherited from a supertrait, but its impl writing
      the same signature reported `E0001` — the trait side resolved against the
      expanded supertrait bounds and the impl side did not.
    - **Parser recovery no longer escapes an impl body.** One bad token inside
      an `impl` consumed every following top-level item, because the item-boundary
      sync did not treat `}` as a stop — so a following `record` was reported as
      an illegal impl member and `fn main` was parsed *into* the impl and
      discarded with it. Fixing it needed a checked-progress guard rather than
      the obvious "advance first": `parse_file`'s own loop syncs *without*
      advancing, and `}` is the first stop it has no arm for, so the obvious fix
      made `nova check` hang on a two-line file — measured, and caught only
      because the plan required verifying the invariant it also asserted.

- **Iteration (Phase 2.2d)** — `for x in it` over any `Iterator`, plus six
  default methods, so iterating no longer means a hand-written `while` and a
  `match` on the `Option`.
  - **`for x in it` desugars to the loop you would have written**:
    `let mut __it = it` and then `while true { match __it.next() { Some(x) =>
    body, None => break } }`. The hidden iterator is bound `mut` regardless of
    the source expression's mutability, so `for x in <an immutable local>`
    advances that local; the loop variable itself stays immutable, exactly as in
    the range form. The integer-range form (`for i in 0..n`) is unchanged and
    still takes its own counter-driven path.
  - **`for x in v` is NOT supported — write `for x in v.iter()`.** There is no
    `IntoIterator`, deliberately, so a container is not an iterator. `for x in 5`
    and every other non-iterator reports `E0900` naming both accepted forms. The
    desugar keys on `next`'s *shape* rather than on std's `Iterator`'s identity —
    the same duck-typing string interpolation uses for `fmt` — so a user trait
    declaring `next` is as good an iterator as std's.
  - **Six default methods**: `map`, `filter`, `fold`, `count`, `any`, `collect`.
    `map` and `filter` are **lazy** — each returns an adapter record
    (`MapIter<Self, U>`, `FilterIter<Self>`) that pulls one element per `next`,
    so nothing is consumed until a consumer runs, and `f` is never called for
    elements nobody asks for. `collect` returns `Vec<Self::Item>`; `any`
    short-circuits (which is why it is not written over `fold`). Adapters chain
    on adapters, so `v.iter().filter(f).map(g).collect()` works as one
    expression.
  - **`collect` makes `std/core` depend on `std/collections` for the first
    time**, because it returns a `Vec`. Accepted deliberately: one method and one
    type, and the whole-program merge means there is no layering *mechanism* to
    violate, only a convention. The alternative, `Vec::from_iter(it)` in
    `std/collections`, keeps `std/core` free of collections and reads worse at
    every call site.
  - **A bound on a record's type parameter now resolves projections in field
    types, and is NOT enforced at construction** (`docs/adr/0007-record-parameter-bounds.md`
    §1). `record MapIter<I: Iterator, U> { it: I, f: fn(I::Item) -> U }` used to
    be `E0900`; it is now accepted, and the bound is a **resolution scope** —
    it exists so the field type may name `I::Item` at all. It is deliberately
    *not* a constraint, because `MakeRecord` carries no type arguments and MIR
    erases records to `Ptr`, so there is nowhere for the check to live that would
    fire reliably. This is the one thing in this increment a reader could
    reasonably be surprised by, so: what happens instead is **three different
    answers**, not one. Where a field type names the projection (std's two
    adapters), a wrong instantiation is `E0079` **at construction**, even
    undriven — earlier and stricter than the bound would have been. Where it does
    not, but a bounded impl method is instantiated, it is `E0013`. Where neither
    holds, it **compiles, runs and prints, with no diagnostic** — a residual hole,
    pinned by a test as accepted so it cannot be rediscovered as a bug or closed
    silently. A bound on a *sum type*'s parameter is still `E0900`.
  - **`Iterator`'s four consumers take plain `self`, not `mut self`** (ADR 0007
    §2, which amends ADR 0005 §1). `mut self` rejects a temporary receiver, so
    `v.iter().filter(f).map(g).collect()` — the form this increment exists for —
    was `E0060`. The consumers now open with `let mut it = self` and drive `it`.
    `next` remains the only `mut self` method, so driving an iterator by hand
    still needs a mutable binding. **The cost is real and is not the goal:** the
    same relaxation also lets a consumer accept an *immutable* local and advance
    it silently (`let it = …; it.count()` twice gives `3` then `0`, no
    diagnostic). ADR 0005's promise that "every std API that mutates must declare
    `mut self`" no longer holds, and ADR 0005 has been amended in place to say so.
  - **Adapters share their source by pointer, so mutating a source mid-iteration
    is observable.** A `MapIter` holds its inner iterator the way `VecIter` holds
    its `Vec` — records are heap objects, and there is no copy anywhere — so
    advancing an adapter advances its source, and a `push` to the underlying
    vector partway through a chain is visible to it. The same alias visibility
    `VecIter` already documented; preventing it needs borrow tracking Nova lacks.
    It is also what makes `let mut it = self` inside a consumer correct rather
    than merely convenient.
  - **The gate:** `tests/runtime/iterator.{nova,stdout}`, run three ways
    (`iterator_run`, `iterator_build_standalone`, `iterator_under_gc_stress`) —
    joining `collections`, `std_core`, `strings` and `assoc_types` among the
    fixtures driven through all three of those configurations. Every generic
    block in it is instantiated at `Bool` **and** at
    `Float`, which is not decoration: `mir_ty` collapses `Int` and `Char` to
    `MirTy::I64` and every heap type to `MirTy::Ptr`, so those are one machine
    class and a wrong `Item` hides in them. Measured on this fixture — an
    `Int`-only reduction of it survives a mutation that makes monomorphization's
    normalization cache its first answer **byte-identically**, and of the two
    distinguishable classes only the `Float` lines catch that one while the `Bool`
    lines pass. `Float` is the strictly stronger of the two — `Bool` is `MirTy::I8`
    and its only values 0 and 1 survive an `I64` confusion intact in the low byte
    of a register, whereas `Float` is `MirTy::F64` and crosses register banks — so
    the fixture carries both but the `Float` half is the one that must not be
    trimmed. (`assoc_types`' header records its own kill on the `Bool` half of the
    *same* mutation, so what flips which class catches it is the usage shape, not
    the mutation.)

- `@name(args)` attributes on items (Phase 2.2e): a leading `@name` or
  `@name(arg, ...)` immediately before a function, record, type declaration,
  trait, impl block, const, `import`, `module`, or `extern` block — every
  item kind that can carry one is validated the same way. Arguments are bare
  identifiers, not arbitrary expressions or `key = value` pairs. The
  recognized vocabulary is closed: an attribute name outside it is always
  `E0082`, never silently accepted. This matters most for `@test` itself — a
  mistyped `@tset` that compiled would define a function that looks like a
  test and never runs as one, the least visible member of this project's
  "parses, then enforces nothing" family (a record-parameter bound that
  bounds nothing when unused, an impl-level `const` parsed and discarded,
  `pub` on a method accepted and ignored, record field visibility parsed and
  never enforced). Adding a new attribute is therefore always a compiler
  change, not something a library can register on its own
  (`docs/adr/0008-attributes-and-test-isolation.md` §1).
- `@test` and `@test(should_panic)` (Phase 2.2e): mark a function as a test,
  collected in source order. `@test` on anything but a function is `E0083`;
  a `@test` function declaring parameters, generics, or an explicit
  non-`Unit` return type is `E0084`; an unknown `@test(...)` argument is
  `E0085`.
- `nova test [filter]` (Phase 2.2e): compiles the program once to a
  standalone test binary, then runs each collected `@test` function in its
  own process, one at a time — never in parallel and never sharing a process
  with another test, because a panic aborts with no unwinding anywhere in
  this runtime, so a shared-process runner could not survive one failing
  test to report on the rest. A finished test process is reported `ok`,
  `FAILED` (with the panic message printed beneath it), or `TRAPPED` (an
  exit code and nothing else — an illegal instruction, a segfault, whatever
  the runtime did not choose to do). The discriminator is whether stderr
  contains a `nova: panic:` line, never the raw exit code — the exit code is
  mediated by the platform and the shell and carries no message of its own,
  so on its own it cannot distinguish a checked panic from a hard trap
  (`docs/adr/0008-attributes-and-test-isolation.md` §2).
  **A hard trap is reported distinctly from a panic and does not satisfy
  `should_panic`** — integer division by zero is the example that matters,
  since it traps directly rather than reaching a checked panic path.
  `@test(should_panic)` inverts only the `Panicked` outcome; a trapped test
  still reads `TRAPPED` and still fails the run, and so does a
  `should_panic` test that neither panics nor traps. `[filter]` selects
  tests whose name contains the given substring anywhere, not only as a
  prefix; a filter matching no test still exits 0. `nova test` itself exits
  nonzero if anything failed or trapped.
  **A program's own `fn main` is shadowed under `nova test`, not treated as
  the entry point** — every pre-existing `main` is renamed before the test
  dispatcher is installed, so a program with both `@test` functions and an
  ordinary entry point (the common case: `nova build`/`nova run` both
  require a `main`, so a real program having one already is unremarkable)
  compiles its `main` but `nova test` never executes it. Not part of the
  original design — a Critical defect found and fixed during implementation
  (`docs/adr/0008-attributes-and-test-isolation.md` §3).
- `std/test` (Phase 2.2e): `assert`, `assert_eq` and `assert_ne`, each
  failing via `panic` with a message naming what was compared
  (`assert_eq`/`assert_ne` require `Eq + Debug`). Seeded only when compiling
  under `nova test`, not into every program: always embedding them would
  take `assert`, `assert_eq` and `assert_ne` away from every module of every
  ordinary program via glob import, the same hazard `join` hanging off the
  separator already avoided (`std/strings`, Phase 2.2b). Outside
  `nova test` those names are simply unresolved (`E0001`).
- Deferred, each for a stated reason rather than left unmentioned
  (`nova-spec/20-STDLIB.md` §11,
  `docs/adr/0008-attributes-and-test-isolation.md` §2): `assert_throws`
  (this runtime has no unwinding, so a
  panic cannot be caught, inspected, and recovered from —
  `@test(should_panic)` is the only supported way to assert that something
  panics, and there is no supported way to assert *what* it panics with);
  `@bench` (unrecognized by the resolver today — writing it reports
  `E0082`, the same as any other unknown attribute); parallel test
  execution and a per-test timeout (deferred together — a hanging test
  currently blocks `nova test` indefinitely, indistinguishable from slow
  work); and `nova test --doc` (`nova-spec/20-STDLIB.md` §15).
- Recorded, not implemented here: `nova-spec/50-TESTING.md` specifies a
  `tests/compile-pass` / `tests/compile-fail` harness (§§1.1-1.2, with the
  Rust integration-test shape — `insta`-snapshotted compiler diagnostics —
  in §2.1) and, separately, a `tests/ui` harness (§1.5: WASM tests via
  `wasm-bindgen-test`, headless-browser tests via Playwright); neither
  exists yet. `nova test` runs `@test` functions written in Nova; it is a
  different mechanism aimed at a different layer, and its existence
  narrows neither gap.

- `async fn`, `.await` and `Future<T>` (Phase 2.3a): an `async fn` returns a
  `Future<T>` of its declared return type, and `.await` inside another
  `async fn` suspends until that future produces its value. `Future<T>` is a
  compiler-known type rather than a std record — the compiler knows no
  library type by name, so there is no other place it could live — and it **is**
  nameable in source: `fn take(f: Future<Int>) -> Int { block_on(f) }`
  type-checks and runs. What a program cannot do is *construct* one without
  calling an `async fn`: there is no future literal and no constructor, and
  `Future` is not FFI-safe, so an `extern` signature cannot mention one either.
  Both backends compile the same
  transform, because it runs on the monomorphized MIR module that Cranelift
  and LLVM both consume. `.await` outside an `async fn` is `E0086`;
  `.await` on a non-future is `E0087` and names the type. `async` on a
  *trait* method is still refused, but by two different checks: in a trait
  declaration and in a default body it is `E0900`, while in an **impl** it is
  `E0072` — an `async fn` returns `Future<T>` and the trait declared `T`, so
  trait conformance rejects it as a return-type mismatch. `async` on an
  `extern` function is `E0900`. Async **inherent** methods are supported. Async
  closures are not in the grammar at all. A `@test` function may not be
  `async` (`E0084`): a test's result is discarded rather than awaited, so an
  `async` one's body would never run. Drive the future from a non-`async` test
  instead, as the diagnostic's note spells out — `@test fn t() {
  assert_eq(block_on(f()), 42) }`. The `assert_eq` is not decoration: a `@test`
  body must have type `()`, so a bare `block_on(f())` returning a value is
  itself `E0010`.
- **The execution model is single-threaded cooperative state machines, which
  reverses `docs/phase-2-plan.md` decision 1** (`docs/adr/0009-async-execution-model.md`
  §1). That plan recommended thread-per-task over Tokio as the pragmatic
  choice and deferred state-machine lowering; the recommendation was measured
  false *for this codebase*. Nova's GC heap is a `thread_local!`, so an object
  allocated on one task's thread is invisible to every other task's collector
  and is freed by its own thread's next collection while another thread still
  holds a pointer to it — a use-after-free reachable from ordinary source with
  no diagnostic. Making thread-per-task sound needs a global locked heap,
  stop-the-world coordination, all-thread stack scanning and safepoints:
  larger and subtler than the lowering it was meant to avoid, and it moves the
  risk out of the compiler and into the collector. Single-threaded state
  machines leave the thread-local invariant untouched. `nova-spec/13-RUNTIME.md`
  §4.2 (state machines) is honoured; §4.1 (Tokio, work-stealing thread pool)
  and §4.4 (cancellation) are deviations recorded in the ADR. **What that
  costs: real parallelism, and `spawn_blocking`** (`nova-spec/20-STDLIB.md`
  §13), which is not provided rather than provided as a synonym for `spawn`
  that would silently block the executor.
- `std/task` (Phase 2.3a) — the fourth embedded std module, glob-imported like
  the others: `spawn(fut) -> JoinHandle<T>`, `JoinHandle::join`, `yield_now()`
  and `block_on(fut)`, plus `async fn main`, which is driven by `block_on`.
  **`spawn` starts nothing on its own**: the task is queued, and the queue is
  drained only while a `block_on` call is running, so a `spawn` with no
  `block_on` above it never runs — silently. `join` **caches** rather than
  consumes, deliberately: Nova has no move checking, so a `fn join(self)`
  cannot prevent a second call, and the value is re-read from the future's own
  output slot instead. **`block_on` is not callable from inside an `async fn`**
  — a nested call would run a second executor loop inside the first one's
  frame, and the runtime ends the process with a diagnostic rather than
  corrupting the shared queue. It aborts rather than panicking for the reason
  the whole transform rests on: a generated poll function's frame has no
  landing pads and no unwind description, so no unwind may cross one.
- Known gaps in async, each disclosed during implementation rather than found
  afterwards, and each recorded in full in ADR 0009 §1: **no parking and no
  waking** — a task that reports pending is re-queued round-robin and
  re-polled, so waiting spins at one poll per turn rather than sleeping
  *(true of `yield_now` only as of 2026-08-10 — `sleep` and `join` now park
  instead of spinning; see the park set entry below and ADR 0009 §1's dated
  amendment)*;
  **`block_on` drains the whole queue**, so it implicitly joins everything
  spawned on the thread (unlike tokio's, which returns as soon as its own
  future resolves) **and does not terminate if any queued task never becomes
  ready** *(narrowed, not retracted, as of 2026-08-10: a genuine deadlock —
  every remaining task itself parked and no deadline left for any of them
  to wake on, e.g. two tasks joining each other — now aborts with a
  diagnostic instead of hanging; a task that never parks
  at all still leaves this un-terminating, since it alone keeps the queue
  non-empty forever; see below and ADR 0009 §1's dated amendment)* — no
  ordinary async program reaches this, since every suspension
  resumes on the next turn *(true only of Phase 2.3a, before this same
  2026-08-10 park set — `sleep` and `join` now suspend without resuming on
  the next turn, each waking on its own deadline or completion instead; a
  second, unforged route to an undiagnosed hang also exists today, since
  joining a task that loops on `yield_now` forever is a livelock rather
  than a deadlock and is deliberately not reported — see below)*, but it
  **was reachable** by forging a
  `JoinHandle`: the record's fields were public and task ids were `0, 1, 2, …`
  in spawn order with `block_on`'s own root spawned first, so
  `JoinHandle { id: 0, fut: … }` — **`id` is no longer a field of
  `JoinHandle<T>`; this no longer compiles, kept here as the record of the
  hazard** — inside that root made `join` wait for the task that was doing the
  waiting, so `nova check` reported `ok` while `nova run` hung with empty
  output. **Closed on branch `task-identity`**: `JoinHandle<T>` now holds only
  its future, and the two Nova-facing lookups resolve a task by the future's
  state address instead of a forgeable `Int`, so a hand-built handle can no
  longer name a task other than its own; the one remaining case, a handle on a
  future that was never spawned, now aborts instead of hanging. **What makes
  the first half of that true is that the executor's state-address index is
  pruned when the collector frees a state object**, not merely populated at
  spawn: an address is an identity only while the object at it lives (`gc.rs`'s
  module doc comment), so an entry left behind let a never-spawned future whose
  fresh state landed on a recycled address resolve to the old, released task —
  reported done, so `join` skipped its wait loop, the release no-opped, and the
  value read back was the caller's own never-polled output slot, `0` for `Int`
  and a null pointer for every heap class. Pruning costs `join`'s idempotence
  nothing rather than trading against it: a state object a handle can still
  reach is marked through that handle's own future, so it is never swept.
  Pinned by `tests/runtime/recycled_task_state.nova` under `NOVA_GC_STRESS=1`
  and, deterministically and on every platform, by
  `a_swept_states_key_is_dropped_so_a_recycled_address_cannot_misresolve`
  (ADR 0009 §1 has the full mechanism, the footgun the `spawn`-liveness check
  accepts, and that check itself); the park set and the deadlock diagnostic
  *(shipped 2026-08-10 — see the Added and Changed entries below, and ADR
  0009 §1's dated amendment)* are no longer owed; what remains owed is a
  primitive that parks on a genuine external event, `std/io`'s job, which
  this park set was built ahead of; **no cancellation** of any kind, so
  dropping a `JoinHandle` does nothing;
  **every temp is spilled into the state object**, not only those live across
  a suspend, which is what buys the transform out of liveness analysis at the
  cost of over-retaining (a later liveness pass narrows the state record and
  changes no semantics); **awaiting the same future twice re-polls a completed
  future**, re-running the body after its last suspend, because there is no
  move checking to forbid it; **a spawned task whose output is never taken
  leaks its state object**, the deliberate half of a trade whose alternative
  frees a heap-valued output while the task still names it; **each
  `yield_now()` costs four allocations**; and **the executor's
  out-of-range-poll-status check is still a `panic!`**, the one place an unwind
  can still cross a generated frame — kept because its precondition is a
  broken compiler and its observability is what a test asserts on.
- Gate: `tests/runtime/async_tasks.{nova,stdout}` — two tasks spawned, joined,
  yielding inside each so the executor interleaves them, and a `Float` result —
  driven through `nova run`, `nova build` and `NOVA_GC_STRESS=1`, joining
  `std_core`, `collections`, `strings`, `assoc_types`, `iterator` and
  `nova_test` among the fixtures registered in all three configurations. The
  GC-stress configuration carries the most weight of the three here: a
  suspended task's state object is reachable from no stack and no register, so
  its only root is the executor's entry in the collector's root registry, and
  collecting on every allocation is what distinguishes "the registry is
  populated" from "the registry is honoured" on real generated code. The
  interleaving rather than the totals is what the fixture exists to pin — a
  run-to-completion scheduler would print the same total with all of one
  task's lines before all of the other's — and the `Float` line is not
  decoration, since `Int` and every pointer-like type share one machine class
  and only `F64` crosses register banks.
- Recorded, not implemented in this slice: channels and `Mutex` (2.3b),
  `Instant`/`Duration`/`sleep`/`timeout` (2.3c) *(`sleep` and real parking
  and waking shipped 2026-08-10, below — see the park set entry under this
  same heading and the Changed entry for `join`/`block_on`; `Instant`,
  `Duration` and `timeout` are still absent from Nova source, and parking on
  an external I/O event is still `std/io`'s to add)*, `std/log` (2.3d),
  `spawn_blocking`, cancellation, async trait methods,
  async closures, liveness-based state minimization, and parallelism. A
  recursive `async fn` is accepted and recurses without bound, the same
  undiagnosed class as `fn f() { f() }`.
- **Park set (2026-08-10, a Phase 2.3a follow-up)** — the executor gained a
  park set: a way for a task to register *why* it is suspended (a deadline,
  or another task's id) and be pulled out of the ready queue until that
  deadline passes or that task finishes, instead of being re-queued and
  re-polled every turn regardless of what it is waiting for.
  `sleep(ms: Int)`, in `std/task`, is the first primitive to use it — it
  registers a deadline and is not polled again until that deadline passes,
  so a sleeping task costs no polls at all (`ms` is whole milliseconds; Nova
  has no duration type, and a negative value wakes immediately rather than
  being rejected). `join` now parks the same way, described under Changed
  below. `yield_now` stages no wait and keeps re-queueing itself every turn,
  deliberately — it is the primitive that means "let others run", not a
  wait on anything. When the ready queue drains with tasks still parked and
  no deadline left for any of them to wake on, the executor reports a
  deadlock — naming every parked task and what it is waiting for — and
  aborts, e.g. two tasks each `join`ing the other, or a task joining itself.
  This is not a general wake-on-I/O mechanism: parking on a genuine external
  event (a socket or pipe with nothing ready) is still `std/io`'s to add, and
  this park set exists ahead of it for exactly that reason
  (`docs/superpowers/specs/2026-08-10-park-set-design.md` §1). Two shapes of
  hang are deliberately still undiagnosed, both recorded as accepted
  limitations rather than defects: a task that never parks (loops on
  `yield_now`) keeps the ready queue non-empty forever and, by itself,
  suppresses the deadlock check even for two *other* tasks in a genuine
  cycle; and joining specifically that kind of task is a livelock, not a
  deadlock, and separating "will never finish" from "has not finished yet"
  is the halting problem, not an oversight
  (`docs/adr/0009-async-execution-model.md` §1's 2026-08-10 amendment).
- The six built-in type names — `Int`, `Float`, `Bool`, `Char`, `String`, and
  `Future` — are now reserved: declaring a `record` or a sum `type` under one
  of them is rejected (`E0089`) instead of compiling. `convert_ty` resolves
  each of these names to its built-in type, or to a shadowing generic
  parameter, wherever it runs — never to a user declaration — so such a
  declaration could never be referred to in a type annotation.
  **This is a breaking change, not a no-op**: construction and pattern
  matching resolve through a different path (a record literal through
  `resolve_type` directly; a sum type's variants through the value
  namespace) and worked, before this change, for a type declared under one
  of these names. An `impl` header's self type is a `convert_ty` site too,
  so an `impl` written for one of these names attaches to the built-in,
  never to the declaration — already true before this change. See the
  Changed entry below for exactly what breaks. Generic parameters and trait
  names are separate namespaces and are unaffected:
  `fn f<Int>(x: Int) -> Int { x }` and `trait Int { fn m(self) -> Int }`
  both remain legal.

- `std/io`'s error surface, eight `std/fs` functions plus `DirEntry`, and
  `eprint`/`eprintln` (increment 1 of the `std/fs`-on-Strings decomposition,
  `docs/superpowers/specs/2026-08-11-std-fs-strings-design.md`): Nova's first
  file I/O.
  - **`std/io`** gains `IoError { kind: IoErrorKind, message: String }` and
    `IoErrorKind`'s eight variants — `NotFound`, `PermissionDenied`,
    `AlreadyExists`, `InvalidData`, `Interrupted`, `TimedOut`,
    `ConnectionRefused`, `Other` — plus `io_error_kind_of(code: Int) ->
    IoErrorKind`, the Nova-side half of the status-code boundary described
    below. `AlreadyExists` and `InvalidData` are additions to
    `nova-spec/20-STDLIB.md` §4's original six, amended in place; see
    `docs/adr/0011-io-error-kinds.md`.
  - **`std/fs`** gains eight `async fn`s matching `nova-spec/20-STDLIB.md` §5's
    signatures exactly — `read_to_string`, `write_string`, `exists`,
    `create_dir`, `create_dir_all`, `remove_file`, `remove_dir_all`,
    `read_dir` — plus `record DirEntry { name, path, is_file, is_dir }` and
    `temp_dir() -> String`. `temp_dir` is a plain `fn`, not `async`: it only
    queries the environment and touches no filesystem, and it is not in the
    spec at all (`docs/adr/0011-io-error-kinds.md`). This is the
    `String`-and-`Bool` subset of §5 — `read`, `write`, `open` and `File` need
    a byte type Nova does not have yet, deferred to a later increment.
  - **`eprint`/`eprintln`** join `println`/`print`/`panic` in
    `Builtin::GLOBAL` (`[Builtin; 3]` to `[Builtin; 5]`), mirroring
    `println`/`print` at every seam. Like `panic` before them (Phase 2.1
    above), this makes both names reserved words: a user `fn eprint(...)` or
    `fn eprintln(...)` now reports `E0002: duplicate definition of 'eprint'`
    (or `'eprintln'`) with the note "is a compiler builtin", the same
    treatment `println`/`print`/`panic` already had — not the silent,
    lowest-priority shadowing `std/core`'s glob-imported items get under ADR
    0004, which is a different mechanism for a different `Builtin` category
    (`STD_ONLY`, not `GLOBAL`).
  - **The boundary: an intrinsic returns one word, and the status code is the
    error kind.** Nova has no out-parameters and building a Nova aggregate
    from Rust would duplicate its layout there — precisely the drift this
    project has already shipped a miscompile from once — so every `std/fs`
    intrinsic that can fail returns a status `Int` (`0` success, otherwise an
    `IoErrorKind` code) and, on success, leaves its payload (a string, a
    `[String]`, or an error message) in a thread-local, GC-rooted
    `Cell<usize>` slot for a follow-up intrinsic to take. `std/fs`'s Nova
    wrappers alone build every `Result`, `IoError` and `DirEntry`; no Nova
    aggregate layout enters Rust. The status numbering is one wire contract
    with independent copies in `crates/nova-runtime/src/fs.rs` and
    `std/io/lib.nova`'s `io_error_kind_of`, rather than a "keep in sync"
    comment — but a fixture pins only four of the eight kinds for real
    (`NotFound`, `AlreadyExists`, `InvalidData`, and `PermissionDenied` on
    Windows); the other four are either unreachable from `std/fs` or reachable
    but not yet exercised. See `docs/adr/0011-io-error-kinds.md`. Thirteen new
    `Builtin::STD_ONLY` intrinsics land this way (`[Builtin; 17]` to
    `[Builtin; 30]`), and `STD_MODULES` grows from 4 to 6 (`$std.io`,
    `$std.fs`).
  - **These eight `async fn`s never suspend**: each runs its filesystem
    operation synchronously inside the first poll, because there is no I/O
    poller yet (pinned by `no_filesystem_intrinsic_registers_a_park`, which
    asserts `fs.rs`'s own source contains no `stage_park` call). The
    signature is what matters for forward compatibility — it does not change
    when a poller lands — but the cost is real: a call blocks the whole
    executor for its duration, so a sibling task makes no progress during a
    large read. This is a new instance of the starvation
    `docs/adr/0009-async-execution-model.md` §1 already named, and that
    ADR's "the fix is always an `.await`" consequence is amended in place to
    say so (`docs/adr/0011-io-error-kinds.md`).
  - **`exists` returns `Bool`, not `Result`, per the spec** — so a path that
    exists but cannot be examined is indistinguishable from one that is
    absent. This is the spec's own choice and is left alone.
  - All three deviations from `nova-spec/20-STDLIB.md` and both limitations
    above are recorded in full, with the reasons behind each, in
    `docs/adr/0011-io-error-kinds.md`.

- `Bytes`, `std/bytes`, and byte-based `fs::read`/`fs::write` (increment 2 of
  the `std/fs`-on-Strings decomposition,
  `docs/superpowers/specs/2026-08-12-byte-type-design.md`): Nova's first byte
  type, closing the byte-type gap increment 1 (above) deferred `read`/`write`
  on.
  - **`Bytes` is a new nullary `hir::Ty` variant mapping to `MirTy::Ptr`**,
    represented exactly as `String` is: a scanned `{len, ptr}` header over a
    GC **leaf** buffer, reusing `crate::NovaStr` rather than a second Rust
    struct with the identical layout. [Amended 2026-10-04: since one
    allocation per string, a runtime-made String or Bytes value is one leaf
    object, its header followed inline by its bytes; a String literal's
    header is a 16-byte leaf pointing at static data.] `Bytes` and `String`
    are therefore
    structurally identical and semantically distinct — same representation,
    but `String` carries a UTF-8 guarantee and `Bytes` does not, and nothing
    converts between them implicitly. `Bytes` reaches codegen as the same
    `MirTy::Ptr` every other heap pointer already lowers to, so **neither
    codegen backend changes** — not because every `Bytes` operation is an
    intrinsic (`index_of`/`contains` are pure Nova control flow over
    `to_ints`, no intrinsic of their own), but because codegen dispatches on
    MIR types, and `Ptr` needed no new arm.
  - **`std/bytes`**, a seventh `STD_MODULES` entry, gives `Bytes` eight
    methods — `len`, `byte_at` (`Option<Int>`, matching `String::char_at`),
    `slice`, `concat`, `to_ints`, `to_string` (`Option<String>`, `None` on
    invalid UTF-8), `index_of` (`Option<Int>`), `contains` — plus two
    constructors, `bytes_from_string(s: String) -> Bytes` and
    `bytes_from_ints(ints: [Int]) -> Bytes` (aborts on an element outside
    `0..=255`), and `impl Eq for Bytes`. `index_of`/`contains` are Nova-level
    over `to_ints`, the same shape `std/strings` already builds over
    `str_chars` — but not every bounds check is: `slice`'s clamp, `bytes_at`'s
    intrinsic-level range guard and `from_ints`'s `0..=255` guard are
    Rust-level, and `byte_at`'s own Nova-level check tests `self.len()`
    directly rather than paying for a `to_ints()` conversion just to
    bounds-check.
  - **`fs::read(path: String) -> Result<Bytes, IoError>` and
    `fs::write(path: String, content: Bytes) -> Result<(), IoError>`** join
    `std/fs`, over three more intrinsics on increment 1's existing
    status-boundary. **No new thread-local slot**: `String` and `Bytes` share
    one payload slot (renamed `BUFFER_SLOT`), since both have the identical
    `{len, ptr}` representation and the distinction is carried entirely by
    which builtin stashed into it and which one reads it back.
  - **Thirteen new `Builtin::STD_ONLY` intrinsics land this way** (ten byte
    intrinsics plus the three above), taking `STD_ONLY` from `[Builtin; 30]`
    to `[Builtin; 43]`; `STD_MODULES` grows from 6 to 7.
  - **`Bytes` joins the six reserved built-in type names above via the
    identical `E0089` mechanism** (`RESERVED_TYPE_NAMES`: six names to
    seven). See the Changed entry below for exactly what breaks.
  - Deferred, per `docs/adr/0011-io-error-kinds.md`'s narrowed deviation:
    `open`, `File`, the `Read`/`Write` traits, and `stdin`/`stdout`/`stderr`.
    **References are removed from the roadmap entirely, not merely
    unimplemented** — Nova's byte I/O is buffer-returning, so
    `nova-spec/20-STDLIB.md` §4's `&mut [u8]`/`&[u8]` parameters are amended
    in place (dated note) rather than eventually built against.

- `std/io`'s `Read`/`Write` traits and the three standard streams
  (`docs/superpowers/specs/2026-08-13-read-write-and-stdio-design.md`):
  closes the deferral the `Bytes` entry above left open for the `Read`/
  `Write` traits and `stdin`/`stdout`/`stderr` — only `open`/`File` remain
  deferred now (`docs/adr/0011-io-error-kinds.md`, narrowed in place).
  - **`trait Read { fn read(self, max: Int) -> Future<Result<Bytes,
    IoError>>; fn read_to_end(self) -> Future<Result<Bytes, IoError>> {
    .. } }` and `trait Write { fn write(self, buf: Bytes) ->
    Future<Result<Int, IoError>>; fn flush(self) -> Future<Result<(),
    IoError>> }`**, plus fieldless records `Stdin`/`Stdout`/`Stderr`
    (built by lowercase `stdin()`/`stdout()`/`stderr()`) implementing them
    against the process's three standard streams.
  - **Both traits are spelled `fn … -> Future<T>`, not `async fn … -> T`.**
    `async fn` in a trait *declaration* is `E0900`, so neither trait can be
    declared the second way at all. Calling an `async fn` without `.await`
    produces its `Future` without running it, so a plain, non-`async` `fn`
    can still return one, unawaited — every method on both traits,
    including `read_to_end`'s default body, follows this shape.
    `nova-spec/20-STDLIB.md` §4 is amended in place (dated note) to record
    this, since the spec text there still shows the `async fn` spelling.
  - **`stdin`/`stdout`/`stderr` return the concrete records, not `impl
    Read`/`impl Write`**, because `impl Trait` in return position does not
    parse at all (`P0001`) — the same amendment covers this.
  - **EOF is an empty result from `read`; a short read is not EOF.** A pipe
    or a terminal may hand back far fewer bytes than asked for and still
    have more to give later, so `read_to_end`'s default loop keeps reading
    on anything non-empty and stops only on a genuinely empty result.
    Stopping as soon as a result looks "short" instead truncates output
    against the common case, not an edge case — a real pipe or terminal
    rarely hands back a chunk of exactly the size asked for.
  - **`Write::write` may write fewer bytes than `buf` holds, and reports
    exactly how many** — deliberately unlike `std/fs::write`'s write-all,
    count-less `Result<(), IoError>`. A caller that needs a guaranteed full
    write must loop on the returned count itself.
  - Five new `Builtin::STD_ONLY` intrinsics (`io_stdin_read`,
    `io_stdout_write`, `io_stderr_write`, `io_stdout_flush`,
    `io_stderr_flush`) land this way, taking `STD_ONLY` from `[Builtin; 43]`
    to `[Builtin; 48]`. `STD_MODULES` and `RESERVED_TYPE_NAMES` are both
    unchanged at 7 — nothing new is reserved, and no existing program
    breaks.
  - `docs/adr/0009-async-execution-model.md` §1 gains a second instance of
    its cooperative-scheduling hazard, worse in degree than `std/fs`'s:
    with no I/O poller yet, `Stdin::read` blocks the whole executor for as
    long as the OS read takes, so a program that spawns tasks and then
    reads stdin on an interactive terminal with nothing typed stalls every
    other task on the thread until the user sends EOF — a filesystem read
    finishes on its own; a terminal read waits on a human. Amended in place
    (dated note).
  - `open` and `File` remain deferred — the same two items
    `docs/adr/0011-io-error-kinds.md` tracks: building either needs a
    handle with real lifetime management, which `Stdin`/`Stdout`/`Stderr`
    (process-global, always open, never closed) do not. `OpenOptions`,
    `open`'s parameter type, does not exist yet either, but it is not a
    separately deferred item in its own right — just part of the
    signature `open` has not shipped.
  - **`print`/`println`/`eprint`/`eprintln` are deliberately unchanged.**
    They are synchronous language-level output primitives seeded into
    `Builtin::GLOBAL` (Phase 2.1 above), calling `nova_rt_print`/
    `nova_rt_println`/`nova_rt_eprint`/`nova_rt_eprintln` directly — not
    `std/io` trait methods, and not routed through `Stdout`/`Stderr` or the
    `Write` trait. Nothing about this increment touches them, gives them a
    `Future`-returning signature, or makes them fallible; they stay exactly
    the fire-and-forget calls they already were.

- `File`, `open`, `OpenOptions`, and `impl Read`/`impl Write for File`
  (increment 3c of the `std/fs`-on-Strings decomposition, the last of it —
  `docs/superpowers/specs/2026-08-14-file-open-and-openoptions-design.md`):
  `open`/`File` were `docs/adr/0011-io-error-kinds.md`'s last remaining
  deviation from `nova-spec/20-STDLIB.md`, now **closed rather than narrowed
  further** — every item that ADR ever named as deferred is shipped.
  - **`File` is Nova's first value holding an OS resource across more than
    one intrinsic call.** Every `std/fs` function before it opens, acts and
    closes inside a single intrinsic, and increment 3b's three standard
    streams are process-global and never closed, so nothing shipped so far
    needed real handle lifetime management. `File` does:
    `File { fd: Int }`, where `fd` keys a new thread-local table of open
    `std::fs::File`s (`crates/nova-runtime/src/file.rs`), not an OS file
    descriptor number.
  - **`OpenOptions`** is a record of six `Bool` flags — `read`, `write`,
    `append`, `truncate`, `create`, `create_new` — with `impl Default`
    (every flag false) and three named constructors, `reading()`,
    `writing()` (write + create + truncate) and `appending()` (append +
    create), each forwarding one for one onto `std::fs::OpenOptions`'s own
    method of the same name. No chainable builder: a receiver-mutating
    method cannot be called on a temporary (`E0060`, measured), so
    `OpenOptions::reading().with_write()` does not compile in this
    language — an exotic combination starts from `OpenOptions::default()`
    plus field assignment on a `let mut` local instead.
  - **`pub async fn open(path: String, options: OpenOptions) -> Result<File,
    IoError>`**, plus an inherent `pub async fn close(self) -> Result<(),
    IoError>` on `File` — plain `async fn`, not the `Future<T>` spelling
    increment 3b's *trait* methods needed, because that spelling is forced
    only where `async fn` is illegal (a trait declaration) and `close` is
    not one — and `impl Read for File` / `impl Write for File` over the same
    two traits increment 3b shipped.
  - **`close` is idempotent, and any other operation on a closed `File` is
    an ordinary `IoError { kind: Other }`, never a panic, an abort, or a
    read of freed memory.** Nova has no move checking, so `self` by value
    cannot stop a second call to `close`, and no `IoErrorKind` variant
    exists for "closed" — the message names the condition instead. A forged
    handle (`File { fd: 9999 }`, constructible because Nova has no field
    privacy) gets identical treatment, because **absence from the handle
    table is what closedness is**: a closed fd, a stale fd and a forged fd
    all miss the same lookup and become the same error.
  - **Explicit `close` is the only release mechanism, and forgetting it
    leaks the descriptor until the process exits — on every platform,
    deliberately.** The collector already has a per-object notification
    hook it could in principle use (`gc.rs`'s sweep calls
    `task::forget_freed_state` on every freed address), but `File`'s
    `fd: Int` representation makes using it impossible rather than merely
    unbuilt — the collector never sees an integer field inside a record —
    and collection does not run at all off Windows, so a backstop reachable
    only there would encode a guarantee two of three supported platforms
    cannot honor. Recorded in a new ADR, rather than fixed:
    `docs/adr/0012-file-descriptor-lifecycle.md`.
  - Five new `Builtin::STD_ONLY` intrinsics
    (`file_open`, `file_close`, `file_read`, `file_write`, `file_flush`),
    taking `STD_ONLY` from `[Builtin; 48]` to `[Builtin; 53]`. **`STD_MODULES` and
    `RESERVED_TYPE_NAMES` are both unchanged at 7** — `File` and
    `OpenOptions` are ordinary `std/fs` definitions, glob-imported and
    shadowable like any other, so no name is reserved and no existing
    program breaks.
  - `std/io`'s `decode_count` — the function decoding a write's byte count
    back out of the 8 little-endian bytes it crosses the runtime boundary
    as — is now `pub`, so `std/fs`'s `File` wrappers can call it directly
    for `open`'s new fd and `Write::write`'s byte count, rather than
    duplicating it. Forced, not chosen: Nova's `Visibility` has exactly two
    levels, `Pub` and `Private` — there is no `pub(crate)` tier — and only a
    `Pub` item enters a module's exports, so `pub` was the only mechanism
    available at all. Widens `std/io`'s public surface as a side effect.
  - `nova-spec/20-STDLIB.md` §5 is amended in place (dated notes) to add
    `OpenOptions`'s `pub record` declaration, with no `pub` on any field —
    Nova has no field privacy to enforce either way — together with its
    `impl Default` and the `impl OpenOptions` block holding `reading()`,
    `writing()` and `appending()`, bodies elided in that section's own
    style. The section had named `OpenOptions` as `open`'s parameter since
    before this increment existed but never declared it as a type, and its
    own prose described the `Default` impl and the three constructors while
    the code fence showed neither. Amended also to record that `File`
    carries an `Int` descriptor with explicit `close`, not the opaque shape
    the code sample there still shows. Two one-sentence gaps increment 3b
    left in §4
    are also closed: a short write is legal (`Write::write` may report
    fewer bytes than `buf`
    holds — already true of increment 3b's shipped `write`, just not
    previously stated), and `nova_rt_io_stdin_read` charges a generous `max`
    in full, allocating its whole capacity eagerly before any read happens
    (`File::read` shares the identical shape).
  - Four new fixtures: `file_roundtrip.nova` (open for writing, write,
    close, reopen for reading, `read_to_end`, close — exercising both trait
    impls and the `Read` default increment 3b shipped), `file_lifetime.nova`
    (idempotent close; a closed handle and a forged handle both fail as an
    ordinary error rather than a panic or a hang), `file_errors.nova` (two
    portable failures — `create_new` on an existing path, `open` under a
    missing parent directory — ungated, on every platform), and
    `file_open_dir.nova` (opening a directory for reading,
    `#[cfg(windows)]`, split out from `file_errors.nova` so its two portable
    checks run everywhere rather than only where the directory check needs).

- **The I/O poller and `std/net`** (`docs/superpowers/specs/2026-08-15-io-poller-and-std-net-design.md`,
  `docs/adr/0013-io-poller.md`): the executor's third wake source, and
  Nova's first standard-library networking — a program can now connect to a
  loopback server, write, read with a timeout, and close, with a sibling
  task demonstrably running while it waits.
  - **A new module, `crates/nova-runtime/src/poll.rs`, gives the executor a
    third wake source: socket readiness**, alongside the existing deadline
    (`sleep`) and task-completion (`join`) sources. `Wait` gains a third
    variant, `Wait::Io { socket, interest, deadline: Option<Instant> }` —
    the deadline rides inside the variant rather than becoming a second
    `PARKED` entry — and `stage_park`'s staging area widens from one `Wait`
    slot to a `deadline`/`io`/`task` triple, so a `read_timeout` can stage a
    deadline and an I/O wait together in one poll, the one new legal
    combination. The poller itself is `select` on Unix and `WSAPoll` on
    Windows behind one `#[cfg]` seam, both reached through one
    platform-independent `poll::wait(sockets, deadline)`.
  - **The wait happens only where `run_to_completion`'s ready queue drains,
    not once per task turn.** The existing per-poll `wake_due` check (a
    cheap `Vec` scan) still runs after every single poll so a self-requeuing
    task cannot starve a due deadline or a due I/O timeout, but the real
    wait — now covering both a deadline and a socket set at once — is
    reached only once nothing is left to run, exactly where
    `std::thread::sleep` used to be called directly. That call is now
    deleted from `task.rs` entirely: an empty socket set with a timeout *is*
    a sleep, and `poll::wait`'s own empty-set branch does it, so there is no
    second timing path to keep in sync.
  - **A task parked on I/O is never reported as a deadlock.** The
    drained-queue branch now matches both the earliest deadline and the
    live socket set at once, and reaches `report_deadlock()` only when
    *both* are empty — a park set holding even one `Wait::Io` instead blocks
    in `poll::wait`, however long that takes. `docs/adr/0009-async-execution-model.md`
    §1 gains two footguns of this same shape in a 2026-08-16 amendment: a
    permanently-runnable task starves I/O the identical way it already
    starves a deadline (joining that existing footgun rather than opening a
    new family), and a program waiting on a peer that never sends hangs
    with no diagnostic at all, following this project's own livelock
    precedent — telling "will eventually answer" from "never will" is the
    halting problem.
  - **`std/net`**, an eighth `STD_MODULES` entry (`"$std.net"`,
    `STD_MODULES` 7 → 8): `TcpStream { fd: Int }` — an `Int` key into a
    runtime-owned socket table, not an OS handle, the same shape `File`
    already established — with `connect(addr: String) -> Result<TcpStream,
    IoError>`, an inherent `close`, an inherent `read_timeout(max, ms)`
    (no `std/fs` analogue takes a deadline, so this is a second method
    beside `close` rather than folded into `Read`), and `impl Read`/`impl
    Write for TcpStream` reusing `std/io`'s existing traits. `close` is
    idempotent and any operation on a closed, stale, or forged handle
    (`TcpStream { fd: 9999 }` compiles — Nova has no field privacy) is an
    ordinary `IoError { kind: Other }`, never a panic, identically to
    `File`. Five new `Builtin::STD_ONLY` intrinsics (`net_connect`,
    `net_close`, `net_read`, `net_write`, `net_read_timeout`) land this way,
    taking `STD_ONLY` from `[Builtin; 53]` to `[Builtin; 58]`.
    `RESERVED_TYPE_NAMES` stays at 7 — `TcpStream` is an ordinary `std/net`
    definition, glob-imported and shadowable like any other, so no name is
    reserved and no existing program breaks.
  - **`connect`, `read`, `write`, and `read_timeout` genuinely suspend the
    calling task when they cannot complete immediately** — unlike every
    `std/fs` operation shipped so far, and unlike `std/net`'s own `close`
    and `flush`, neither of which suspends: `close` calls a plain
    status-returning intrinsic with no `.await` at all, the identical shape
    `std/fs`'s `File::close` already uses, and `flush` is a hardcoded
    `Ok(())` with no runtime call whatsoever, since one `write` here is
    already one unbuffered syscall with no userspace buffer to push out.
    The four that do suspend are Rust-built futures with their own poll
    functions (`crates/nova-runtime/src/net.rs`), parked through the new
    poller exactly as `sleep` parks on a deadline, joining the family of
    hand-written poll functions `task.rs` already contains
    (`poll_yield_once`, `poll_sleep`) as the first such functions outside
    `task.rs` itself. `connect` is a two-phase parker: a non-blocking
    socket and `connect` syscall on the first poll, parked on *write*
    readiness, then a `SO_ERROR` check (via `std::net::TcpStream`'s own
    `take_error`) on the second poll to tell a genuine connection from a
    refusal — a blocking `connect` would pass every loopback test in this
    project while defeating the whole increment, so the non-blocking
    two-phase shape is specified out, not merely chosen. `read`/`write`
    have no such phase split: the same non-blocking attempt is retried on
    every poll, which is also what gives them `poll_join`'s own
    would-already-be-ready optimisation for free. `read_timeout` computes
    its absolute deadline once, on its first poll, then re-derives "ready
    vs. timed out" on every later poll by retrying the read first and
    consulting the stored deadline only on a would-block — the same pattern
    `finish_connect` already uses to re-derive a refusal from `SO_ERROR`
    rather than being told one occurred, not a wake-reason channel (an
    earlier design draft's per-task-slot-table description of this was
    factually wrong and is corrected in place,
    `docs/superpowers/specs/2026-08-15-io-poller-and-std-net-design.md` §3.5).
  - **`ConnectionRefused` and `TimedOut` gain their first producers.** Both
    have carried their status-code numbering since increment 1
    (`docs/adr/0011-io-error-kinds.md`) with nothing able to produce either,
    because no filesystem operation can: `connect` against a loopback port
    nothing is listening on is `std/net`'s first `ConnectionRefused`, and
    `read_timeout` against a peer that never answers before the deadline is
    its first `TimedOut`. `crates/nova-runtime/src/fs.rs`'s pinned-kinds
    status comment goes four fixture-pinned kinds to six accordingly,
    dated in place rather than silently rewritten — only `Interrupted`
    remains unreachable from either module's `async fn`s now.
  - **Five new fixtures**, each run under `nova run` against a real
    loopback `TcpListener` a small test-only echo server binds per fixture
    (`crates/nova-cli/tests/run_tests.rs`'s `EchoServer`): `net_roundtrip.nova`
    (connect, write, read, close — the correctness baseline); `net_interleave.nova`
    (the fixture that decides the increment — asserts a spawned counter
    task's own output lands *between* a socket task's "wrote" and "read"
    lines, which only a real, non-blocking poller can produce, since a
    merely-correct round trip cannot tell a real poller from a blocking or
    busy-spinning one underneath the identical Nova-level surface);
    `net_timeout.nova` (`read_timeout` pinned in both directions — a
    deadline shorter than the peer's own delay must report `TimedOut`, and
    one comfortably longer must still succeed with the real data);
    `net_refused.nova` (`ConnectionRefused` against a reserved-then-dropped
    loopback port); and `net_lifetime.nova` (idempotent `close`, and a
    closed, stale, or forged handle all treated as an ordinary error,
    following `file_lifetime.nova`'s own shape).
  - `nova-spec/20-STDLIB.md` gains a `std/net` section (§16, appended rather
    than inserted so no existing numbered section — several of which are
    cross-referenced by number elsewhere in this repository — needs
    renumbering) and a §4 note on the asymmetry this increment leaves
    standing: **`std/fs` suspends nowhere and `std/net` suspends
    everywhere**, two different wrapper shapes now both live in this
    stdlib — an honest consequence of regular files not being
    readiness-pollable the way sockets are, on any of this project's three
    CI platforms, not an inconsistency to reconcile.
  - **Threads and a completion-based file-I/O poller (IOCP/`io_uring`) were
    both considered and declined, for two different reasons.** A poller
    thread or a worker pool would be invisible to `PARKED`, `QUEUE`,
    `SLOTS`, `FILES`, and the collector's own thread-local roots — the
    identical use-after-free argument `docs/adr/0009-async-execution-model.md`
    §1 already makes against thread-per-task generally, applied here to a
    narrower case. IOCP is declined for a separate, scope reason instead:
    it is the only route that would make `std/fs` itself genuinely
    suspend, and building it is a subsystem of its own, out of scope for an
    increment whose surface is `std/net`. Full reasoning, including why the
    thread-local argument does not by itself decide the IOCP question, is
    in `docs/adr/0013-io-poller.md`.

### Changed (Phase 2 — behaviour changes)

Filed here as well as under Added, because each of these changes the meaning of
code that already compiled. Full detail is in the `### Added` entries above.

- **A `mut self` trait method now requires a mutable receiver** (`E0060`), closing
  ADR 0005 §1's gap. Calling one through an immutable binding was silently
  accepted and did mutate. Fix: `let mut x = …` at a call site, `mut x: T` at a
  parameter. Reachable through five routes including string interpolation, so a
  program can hit this without an obvious method call.
- **Three constructs that compiled are now rejected**: a projection in an impl's
  self type (`E0900`), a trait declaring the same associated type twice, and a
  trait declaring the same method name twice (both `E0403`). All three were
  silently accepted, and the first was invisible to overlap checking.
- **A `record` or sum `type` declared under a reserved built-in type name is
  now rejected** (`E0089`; full detail in the Added entry above), rather than
  compiling. This breaks a program that declared one and either used it only
  through construction, pattern matching, and inferred local bindings, or
  did not use it at all — naming the type in a signature, or giving it a
  method, already did not work. Accepted rather than fixed a different way,
  because a type that can be built and matched but never named in any
  annotation, or given a method, is a trap not worth leaving open.
- **`JoinHandle::join` no longer spins, and `block_on` can now abort instead
  of hanging forever (2026-08-10, a Phase 2.3a follow-up).** `join` used to
  re-poll `task_is_done` once per turn until its target finished, spinning
  at 100% CPU the whole time; it now parks on the park set below and wakes
  only on the target's completion. Consequently `block_on`'s drive loop,
  which used to hang forever if a queued task never became ready, now
  detects the one case where every remaining task is parked and none can
  wake — most simply, two tasks joining each other, or a task joining
  itself — and aborts with a diagnostic naming each one and what it is
  waiting for, instead of hanging. This does not make every hang
  diagnosable: a task that never parks (loops on `yield_now`) keeps the
  ready queue non-empty forever regardless, and joining it is a livelock the
  executor still cannot tell apart from slow progress. Full detail,
  including both limitations this does not close, is in the park set entry
  under Added above and in `docs/adr/0009-async-execution-model.md` §1's
  2026-08-10 amendment.
- **A top-level `fn` or `const` named `eprint` or `eprintln` is now rejected**
  (2026-08-11, the `std/fs`-on-Strings increment): joining `Builtin::GLOBAL`
  seeds both names into every module's scope ahead of user item collection,
  so a same-named top-level declaration is now `E0002` ("is a compiler
  builtin"; full detail in the Added entry above) instead of compiling.
  Before this increment neither name was resolved to anything, so
  `fn eprint(s: String) { ... }` was ordinary, working, callable code — a
  **stronger** break than the reserved-built-in-type-names entry above,
  whose type was already unusable in a signature or an impl before that rule
  existed. A local `let`-binding or parameter of either name is unaffected:
  the conflict is checked only where `Builtin::GLOBAL` is seeded, at
  top-level item collection, which a local binding never reaches. Accepted
  as the same trade `panic`'s Phase 2.1 entry above already made:
  `eprint`/`eprintln` are ordinary language-level output primitives, not
  `std/core`-scoped implementation details like `str_cmp`, so they take
  their names away from user code the same way panic's did, and this is a
  different mechanism from — not an instance of — `std/core`'s silently
  shadowable, glob-imported names (ADR 0004), which are seeded at the
  *lowest* priority instead of the highest.
- **`Bytes` is now a reserved built-in type name: a `record` or sum `type`
  declared under it is rejected** (`E0089`; full detail in the Added entry
  above), joining the six built-in type names already reserved above
  (`RESERVED_TYPE_NAMES`: six names to seven). This breaks a program that
  declared a type named `Bytes` and either used it only through construction,
  pattern matching, and inferred local bindings, or did not use it at all —
  naming it in a signature, or giving it a method, already did not work, for
  the identical `convert_ty`-resolves-to-the-builtin reason the six-name
  entry above gives. Accepted rather than fixed a different way, for the
  identical trap-not-worth-leaving-open reason.

### Fixed (Phase 2)
- An allocation whose size is too large to *describe* now aborts with a Nova
  diagnostic instead of a Rust panic and backtrace. `gc::alloc` built its
  `Layout` with `Layout::from_size_align(size, ALIGN).expect("valid heap
  layout")`; at `ALIGN = 16` a size that rounds up past `isize::MAX` makes that
  call fail, and the `expect` ended the process with "thread caused
  non-unwinding panic" — an `expect` on a path reachable from user input, which
  the repo convention forbids. It was reachable at the very top of the *legal*
  array-length range: `[x; MAX_ARRAY_LEN]` asks for `8 * len + 8` =
  9223372036854775800 bytes, which both length guards accept and `ALIGN` rounds
  8 bytes too far. The check now lives in `gc::alloc`, the choke point every
  allocation site in the language funnels through (records, strings, closures,
  sum construction, `Vec`/`Map`/`Set` growth), rather than in one lowering, and
  it asks `Layout::from_size_align` whether the size is legal rather than
  restating its rule. The message names both the request and the limit
  ("allocation of N bytes exceeds the maximum object size of M bytes"), so it
  is distinguishable from a genuine out-of-memory, which still reports
  "memory allocation of N bytes failed" through `handle_alloc_error` and is
  what a merely-too-big length such as `2^40` produces. The neighbouring
  behaviours are unchanged: `[x; -1]` and `[x; 1 << 60]` still abort in the
  lowering's own guards, since those exist to stop a *different* bug (the
  wrapping `8 * len + 8` size arithmetic collapsing to a tiny block).
- A trait bound on a **record** or **sum type** type parameter
  (`record Keyed<K: Hash, V>`, `type Wrap<T: Hash> = …`) is now rejected with
  `E0900` instead of being silently discarded. It parsed and then enforced
  nothing: `hir::RecordType`/`hir::SumType` carry no bounds, and monomorphization
  discharges only function and impl bounds, so `Keyed { k: NoHash { … }, v: 2 }`
  compiled and ran with a `NoHash` that had no `Hash` impl.
  *(Superseded in Phase 2.2d for **records only** — and note that the
  `Keyed { k: NoHash { … }, v: 2 }` behaviour described here is deliberately back:
  it is case 3 of `docs/adr/0007-record-parameter-bounds.md` §1, accepted so that
  a field type may name a projection on a bounded parameter, which is what lazy
  iterator adapters require. The mechanism sentence above — no bounds on
  `RecordType`, mono discharging only function and impl bounds — is still exactly
  true, and is the reason the bound is still not enforced. The **sum-type** half
  of this entry stands unchanged.)* Enforcing the bound
  instead would need a notion of "record instantiation site" that no pass has —
  a record's type arguments survive only in the enclosing expression's `Ty`,
  `ExprKind::MakeRecord` does not record them, and MIR erases them — so the
  construct is rejected loudly, following the precedent set for
  `trait B where Self: A`. Write the bound on the `impl` block instead
  (`impl<K: Hash + Eq, V> Map<K, V>`), where it *is* enforced; that is what
  `std/collections` already does, so no stdlib or test-suite program changes.
  Bounds on functions, impl blocks, generic trait methods, and `where` clauses
  are unaffected. `nova-spec/20-STDLIB.md`'s `Map`/`Set` declarations, which had
  shown the unenforced form, now show the enforced one.
- A `${…}` string-interpolation hole now ends at the `}` matching its `${`
  rather than at the first `}`, so an expression containing braces works inside
  one — most visibly a record literal (`"${f(R { v: 1 })}"`), nested to any
  depth, and a block expression (`"${if a { 1 } else { 2 }}"`). Previously these
  produced two confusing errors, the first being "expected `}` (in record
  literal), found `}`", and every affected call site had to bind the value to a
  local first. A `}` inside a nested string, char, or raw-string literal within
  the hole is text, not structure (`"${g("}")}"`). A hole left unclosed is now
  reported as "unterminated string interpolation" instead of cascading into
  parse errors. A record literal in a hole also parses where the enclosing
  string sits in an `if`/`while`/`for`/`match` scrutinee.
- Cross-module symbol collision: two modules each defining a same-named item
  (function, generic function, or same-named type's inherent method) no longer
  collapse to one symbol at monomorphization. Symbols are now mangled by their
  owning `DefId`, fixing silent wrong-dispatch and a memory-unsafe type
  confusion; qualified/nested import paths (`a::b`) are rejected with `E0900`.
- A generic sum type used as a record field or a sum-variant payload
  (e.g. `record Slot { tag: Option<Int> }`) no longer gets a spurious `E0012`
  "expects 0 type arguments": type arity is precomputed, so it no longer depends
  on collection order (this also fixes forward-referenced generic records).
- Importing a module that exports a name coinciding with a prelude name
  (`Option`/`Result`/`Some`/`None`/`Ok`/`Err`) no longer raises a spurious
  `E0002`: the prelude is glob-imported last, as the lowest-priority binding, so
  a local definition *or* an import of the same name shadows it.
- Nested generic type annotations whose closing brackets abut (`Option<Option<
  Int>>`, `Box<Box<Int>>`) now parse: a glued `>>`/`>>>` token is split when
  closing generic argument lists (the `>>` right-shift operator is unaffected).
- Calling an `extern` function whose C symbol cannot be resolved no longer
  crashes `nova run` with a Rust panic — the JIT's finalize-time panic is caught
  and reported as a clean `E0902`, mirroring the `nova build` linker error.
- Two modules declaring the same C symbol with conflicting signatures now report
  `E0075` instead of crashing codegen / emitting invalid LLVM IR.
- Self-less methods (Phase 2.1): an impl method declaring no `self` receiver
  had its parameter types silently shifted by one slot — signature
  collection unconditionally prepended the receiver's type ahead of every
  method's declared parameters, even when the method had none. Three
  independent symptoms followed from the one root cause, all now fixed: a
  silent miscompile when the shifted types happened not to conflict (a later
  parameter checked against the wrong declared type, with no diagnostic
  produced at all); a bogus `E0001: no variant 'f' on type 'Type'` when
  calling such a method by qualified syntax (a two-segment path was until
  then understood only as a sum-type variant constructor); and a Cranelift
  ICE that `nova check` had already accepted — `nova check` reported exit 0
  for a self-less method called on an instance (`p.make()`), and only `nova
  run`/`nova build` crashed, with a verifier error ("mismatched argument
  count: got 1, expected 0") surfaced as "internal codegen error (this is a
  compiler bug)". Self-less methods are now tracked explicitly, so their
  signatures are never shifted, and calling one on an instance is a clean
  `E0014`. The same family of bug existed on the trait-method dispatch path
  too — a receiver-less trait method called on an instance ICE'd the same
  way, and a trait/impl pair disagreeing about whether a method takes
  `self`, in either direction, was accepted with no conformance check at
  all — now `E0014` and `E0072` respectively, with no ICE either way.
- `Type::f()` on an inherent impl no longer dispatches by impl declaration
  order. An associated function is selected by the impl's nominal head alone
  (deliberately, so `Box::make(5)` works before the qualifier's type argument
  is known), so two *disjoint concrete* impls of one generic type —
  `impl Box<Int> { fn tag() }` and `impl Box<Bool> { fn tag() }` — were both
  candidates and the first one declared silently won. Coherence does not catch
  that pair either: their self types do not overlap, so there is no `E0074`.
  Reordering the two `impl` lines changed the program's output with no
  diagnostic at all. Now every candidate is collected and an ambiguous
  qualifier reports `E0015`, mirroring the trait-associated-function path; the
  single-candidate case is unchanged.
- Record field *assignment* diagnostics now match the field *read* path's
  wording: an unknown field on a record reports "no field `x` on record `P`"
  (it used to say "no field `x` on type `P`"), and a receiver that is not a
  record at all now gets its own "cannot access field `x` on `Int`" message
  instead of being folded into the unknown-field one — the distinction the
  read path already made. `check_field_set` also no longer drops an
  independent mistake on the right-hand side when the field name itself is
  wrong: `p.nope = undefined_fn()` now reports `undefined_fn` as unresolved
  too, rather than only the unknown-field error, matching how the array path
  (`a[i] = undefined_fn()`) already behaved. The cascade guard for a receiver
  that is already `Ty::Error` is unchanged — it still reports exactly one
  error, not two.
- `Debug for String` now escapes its contents into a valid Nova literal
  (Phase 2.2b): `("a\"b").dbg()` previously produced `"a"b"`, which is not
  valid Nova source — noted as a known limitation in the `std/core` entry
  above. The fix reuses `Debug for Char`'s existing per-character escape
  table (`\\`, `\n`, `\t`, `\r`, `\0`) through one shared private helper,
  decoding the string with the new `str_chars` builtin (see `std/strings`
  above) rather than the dedicated `nova_rt_str_escape` that `std/core`'s
  stale comment had predicted — so the fix needed no new ABI symbol.
  `String` escapes `"` where `Char` escapes `'`, and additionally escapes
  every `$` as `\u{24}`: a string literal (unlike a char literal) opens an
  interpolation hole on `$` immediately followed by `{`, so a literal `$`
  left unescaped in the output could silently reopen one when pasted back
  as source — the whole-branch review caught this gap in the initial fix,
  where a string built to contain `${` still printed it unescaped. With that
  arm in place, both `Debug for Char` and `Debug for String` round-trip back
  through the lexer to the original value.
- `std/fs`'s payload-passing slots move from three thread-global slots to one
  per-task table (2026-08-13, branch `per-task-slots`,
  `docs/superpowers/specs/2026-08-12-per-task-payload-slots-design.md`): the
  `thread_local! { Cell<usize> }` slots (`BUFFER_SLOT`, `ARRAY_SLOT`,
  `MESSAGE_SLOT`) that carry a payload from a status-returning intrinsic to
  the wrapper that reads it back are now one `RefCell<Vec<Slots>>`, indexed
  by the current task (index `0` reserved for no task). This closes a latent
  cross-task clobber that today's straight-line, never-suspending `async
  fn`s cannot reach (`docs/adr/0011-io-error-kinds.md`) but a future I/O
  poller would: once a `std/fs` call can suspend between its stash and its
  take, a second task polled in the gap would previously have stashed into
  the same thread-global slot, overwriting the first task's payload and its
  GC root. `release_task_slots(id)` is called immediately after each of the
  two points `task.rs` already releases a task's state root
  (`release_internal`, `take_output_internal`), so a task's payload is
  released in the same call that releases its state, not deferred to some
  later, separate event. Every `SLOTS` access is a fallible borrow (`try_borrow_mut`/
  `get_mut`), never `borrow_mut`, aborting instead of panicking on the
  believed-unreachable contended case — a `RefCell` panic here would cross a
  generated poll boundary with no landing pad. `no_slot_access_can_panic_on_a_borrow`
  (`fs.rs`) mechanically pins that borrow half, plus `unwrap()`/`.expect(`/`panic!`/
  `format!` (final review, M1); that no access is written as indexing (`[i]`)
  instead is held by review, not by the guard, since a substring scan cannot see it.
  **Does not fix** the pre-existing leak of a task whose output is neither
  taken nor released (`docs/adr/0009-async-execution-model.md` §1): such a
  task's last unread payload still leaks until the process exits, one per
  leaked task now instead of one per thread. No Nova-visible signature
  changed; `std/fs/lib.nova` was not touched.

### Known limitations / follow-ups (not blockers for this pre-release)
- **Phase 2 is incomplete.** Unstarted: `std/time`, `std/log`, `std/sync`,
  `std/http`, `std/json`, `std/crypto`. Partial: `std/net` is a TCP **client**
  only where the spec calls for TCP and UDP; and `std/fmt` has no module of its
  own — its `print`/`println`/`eprint`/`eprintln` surface ships as compiler
  builtins, while the `Formatter` builder in `nova-spec/20-STDLIB.md` §3 is not
  delivered. The Phase 2 gate needs `examples/05-json-api` and
  `docs/benchmarks/`, neither of which exists yet.
  [Forward marker, 2026-09-01: of the six named "Unstarted" above, `std/http`
  has since shipped its server half — see this file's own later Added entry
  beginning "`std/http`, a fourteenth `STD_MODULES` entry" and
  `docs/adr/0019-offset-table-intrinsic-boundary.md`. `std/crypto` is the one
  of the six this marker can still confirm unstarted. The status of
  `std/time`, `std/log` and `std/sync` named alongside it is not re-verified
  here — each has its own later Added entry in this file to check instead of
  this sentence. `examples/05-json-api` and `docs/benchmarks/` still do not
  exist, so the Phase 2 gate this bullet names is still not reached. Left
  byte-identical above, per this file's own convention for a released,
  dated section.]
  [Forward marker, 2026-09-03, branch `std-crypto-hashes-hmac-random`:
  `std/crypto` has started — hashes, HMAC and random ship over three
  intrinsics; AEAD does not, and BLAKE3 is refused by the `ring` backing —
  so the marker above can no longer confirm any of the six unstarted, and its
  own carve-out naming `std/crypto` is spent. It remains true that the status
  of `std/time`, `std/log` and `std/sync` is not re-verified in either
  marker; each has its own later Added entry to check. `examples/05-json-api`
  is still absent, so the gate this bullet names is still not reached. The
  `docs/benchmarks/` clause of the marker above was already false before this
  increment — the `phase-2-gate-benchmark` increment created that directory
  — and is not credited here. The 2026-08-16 bullet above and the marker
  above it are both left byte-identical, per this file's convention for a
  released, dated section.]
  [Forward marker, 2026-09-10, branch `examples-05-json-api`: the
  `examples/05-json-api` clause carried by the marker above is now false — the
  example exists, and was measured at 455.5 req/sec against `/users` at a
  ten-user collection. **The gate is still not reached**, for a different
  reason than absence: that is short of the 10k+ criterion by a factor of
  roughly twenty-two, and the ratio against Bun that
  `nova-spec/60-EXAMPLES.md` §5 also asks for is still unmeasured, though Bun
  1.3.0 is installed on this project's development host and so that half is now
  measurable rather than blocked. See the `[Unreleased]` section at the top of
  this file and `examples/05-json-api/BENCHMARK.md`. Nothing else the marker
  above names moved here. Left byte-identical above, per this file's
  convention.]
- Precise GC stack bounds remain Windows-only: `gc::stack_base` returns `None`
  everywhere else, so collection is skipped there (leak-until-exit). The eight
  `#[cfg(windows)]` root tests that exercise a real conservative scan stay
  `#[ignore]`d and run advisory-only in CI, per
  `docs/adr/0010-conservative-scan-root-test-gating.md`.
- A task whose output is neither taken nor released still leaks its last
  payload until the process exits (`docs/adr/0009-async-execution-model.md` §1).
- Files are deliberately blocking: no OS reports readiness for regular files,
  so `std/fs` reads and writes do not park. Only sockets, timers and joins do.
- `nova build --release` needs a discovered LLVM toolchain on the machine —
  `clang` (or `NOVA_CLANG`), falling back to `llc` (or `NOVA_LLC`).
- The MSRV leg checks `--workspace` but not `--all-targets`, so an MSRV
  violation in a test or bench still passes unnoticed; widening it is blocked
  on an `assert_cmd` floor. `Cargo.lock` is now tracked, which pins the
  dependency set CI resolves — so upstream breakage no longer surfaces unaided.

## [0.1.0] - 2026-07-23

Phase 1 (MVP compiler) milestone. Gate verified: all gate programs compile and
run via `nova run` (Cranelift JIT) and `nova build` (native executables), the
workspace test suite is green, and `clippy -D warnings` + `cargo fmt --check`
pass.

### Added (Phase 1 — MVP compiler)
- `nova run <file>`: compile and execute Nova programs natively via the
  Cranelift JIT; `nova check <file>`: type-check only
- `nova build <file> [-o out]`: compile to a standalone native executable —
  Cranelift object emission with an exported C `main` wrapper, linked
  against the `nova-runtime` static library via the platform linker
  (MSVC `link.exe` through cc-rs on Windows, `cc` elsewhere); gate
  programs produce ~130 KB executables
- `nova-resolver`: item-level name resolution (functions, sum types,
  variants), builtin prelude (`println`, `print`), E0002 duplicates
- `nova-typeck` + `nova-hir`: Hindley-Milner inference with occurs check,
  explicit generics at function boundaries, sum types with minimal
  exhaustiveness checking (E0020), typed & desugared HIR output
- `nova-mir`: monomorphization reachable from `main`, CFG lowering,
  match compilation to switches, short-circuit lowering
- `nova-runtime`: C-ABI strings, console output, sum allocation
  (leaking allocator pending GC — ADR 0002)
- `nova-codegen-cranelift`: MIR → native code via cranelift-jit
- Records: declarations, literals (explicit fields, shorthand, `..base`
  spread), field access, generic records; boxed as tagless heap structs
- Traits: inherent methods, trait declarations with required and default
  methods, trait impls, method-call resolution by receiver type
  (E0015 on ambiguity), generic trait bounds verified at monomorphization
  (E0013), impl conformance (E0070/E0071), static dispatch; string
  interpolation bridges to a user `Display` (`fmt(self) -> String`)
- For loops over integer ranges (`for i in a..b` / `a..=b`), desugared to
  a counter-driven `while`
- Closures (`|x| body`) with by-value capture, and bare functions used as
  values: both compile to fat pointers `{ code, env }` with an env-first
  ABI; lifted to standalone functions and monomorphized like generics
- `break` and `continue` in `while`/`for` loops (E0080 outside a loop);
  `continue` in a `for` still advances the counter
- Top-level `const NAME: T = value` (compiled as a zero-arg function,
  referenced by call); constants may reference other constants; a cyclic
  constant is reported as E0081
- Arrays `[T]`: literals `[a, b, c]`, indexing `arr[i]`, element assignment
  `arr[i] = v` (mutable base required), and `arr.len()`; out-of-bounds
  access aborts with a message (heap layout `{ len, elems… }`)
- Match exhaustiveness and reachability via Maranget's usefulness algorithm:
  a `match` is non-exhaustive (`E0020`) when a wildcard row is still useful
  against the arms, and the diagnostic names witness patterns for the uncovered
  values (`Some(_)`, `false`, `_`); an arm is unreachable (`E0021`) when it is
  useless against the earlier arms. This fixes `match` on `Bool` being rejected
  when both `true` and `false` are covered, and detects redundant arms that the
  previous catch-all-only check missed
- Generic impl blocks: `impl<T> Box<T> { … }` (inherent) and
  `impl<T> Trait for Box<T> { … }` (trait), with the impl's type parameters
  usable in method signatures and bodies; a method is monomorphized per
  instance by recovering the impl's type arguments from the receiver type.
  Conditional impls `impl<T: Bound> Trait for Box<T>` are supported — the
  bound on the impl's parameter is verified at monomorphization (E0013),
  including transitively through nested generic impls (`where` clauses on
  impls remain unsupported)
- Garbage collector: `nova-runtime` now reclaims heap memory with a
  conservative, non-moving mark-and-sweep collector (`gc.rs`), replacing the
  leaking allocator (supersedes ADR 0002). All heap values — records, sums,
  arrays, closures, and strings — route through `gc::alloc`; collection is
  triggered at allocation past a growth threshold. Roots are found by scanning
  the stack plus callee-saved registers (flushed via a small `setjmp` C shim),
  and marking is range-based so interior pointers keep their object alive. It
  needs no codegen support and no external GC library. `NOVA_GC_DEBUG` logs
  collections; `NOVA_GC_STRESS` collects on every allocation (used to validate
  root scanning — the whole e2e suite passes under it). Precise stack bounds
  are implemented on Windows; other platforms retain leak-until-exit for now
- `nova build --release`: optimizing build through a new LLVM backend
  (`nova-codegen-llvm`) that emits textual LLVM IR from MIR and compiles it
  with a discovered LLVM toolchain (`clang`, or `llc`, at `-O2`; override with
  `NOVA_CLANG`/`NOVA_LLC`), then links via the same platform linker as the
  debug build. The IR mirrors the Cranelift backend's layouts and runtime ABI,
  so a program behaves identically across `nova run`, `nova build`, and
  `nova build --release`. Requires LLVM ≥ 15 (opaque pointers); with no
  toolchain found, the generated `.ll` is left in place with a clear message
- Gate programs verified end-to-end: hello-world, fibonacci,
  match-on-enum, generic functions, records, traits, for-loops, closures,
  break/continue, constants, arrays, generic impls (e2e stdout tests under
  both `nova run` and `nova build`)

### Fixed
- Lexer: leading whitespace in a string segment directly after `${expr}`
  was skipped when resuming string mode
- Lexer: position drifted into comment text because the logos wrapper
  advanced by the token length, ignoring skipped comment/whitespace
  trivia — any program with a comment failed to parse
- Lexer: a comment immediately before a string (spurious error cascade)
  or raw string (silent mis-lex to `Ident("r")` + plain string) — comments
  are now skipped before literal dispatch (adversarial review)
- Typeck: a trait impl whose method signature diverged from the trait
  declaration (arity, parameter, or return type) was accepted and
  miscompiled — a wrong parameter type was memory-unsafe; now `E0072`
  (adversarial review)
- `nova check` now runs monomorphization so it catches unsatisfied trait
  bounds (`E0013`) that previously only `nova run`/`nova build` rejected
  (adversarial review)
- Record literal field initializers now evaluate in source order (adversarial review)
- Typeck: closure return type is resolved through inference (closure bodies
  previously returned `()` and discarded their result)
- Typeck: closures now capture all referenced enclosing locals — assignment
  targets and called function values were missed, causing miscompiles or a
  compiler panic (adversarial review)
- Typeck: `for` loops use an independent hidden counter (assigning the loop
  variable is rejected, not silently corrupting the trip count), unscoped
  counter locals (no name capture), and an overflow-safe inclusive form
  (an inclusive range ending at `Int::MAX` no longer loops forever)
  (adversarial review)
- Typeck: an `if`/`match` with a diverging branch (`return`/`break`/
  `continue`) is typed by its non-diverging branch instead of `Never`, and
  the `while` lowering guards a diverging condition — a `Never`-typed
  condition (e.g. `while (if c { return x } else { b }) {}`) previously
  crashed codegen with an internal error (adversarial review)
- Typeck: `break`/`continue` in a loop's own condition now target that loop
  (were rejected as "outside a loop" or mis-scoped) (adversarial review)
- Typeck: a function-typed value that is not a local (e.g. a fn-typed
  constant `CONST(args)`, or a fn returned from a field/call) can now be
  called directly instead of erroring with E0900 (adversarial review)
- Typeck: element assignment `arr[i] = v` now checks the mutability of the
  place's root binding, walking through field and nested-index projections —
  `rec.data[0] = v` and `grid[0][1] = v` on an immutable binding, and
  `make()[0] = v` on a temporary, were silently accepted and mutated
  immutable heap storage; now `E0060` (adversarial review)
- Typeck: a restricted inherent method (`impl<T> Pair<T, T> { … }`) no longer
  shadows an applicable trait method for a receiver it does not fit (e.g.
  `Pair<Int, String>`) — method resolution now falls through to the trait impl
  instead of rejecting the call, and the string-interpolation `Display` bridge
  is likewise no longer blocked (adversarial review)
- Monomorphization: the trait-bound satisfaction check no longer has a
  recursion depth cap that could accept an unsatisfiable bound for a very
  deeply nested conditional-impl type; the recursion is well-founded on the
  finite structure of the type, so deep nests are checked exactly
  (adversarial review)
- Impl selection is now structural at every site. `resolve_method_full` (trait
  dispatch) and the monomorphization bound check selected the *first* impl
  sharing a type head, so a program with two non-overlapping impls for the same
  head (`impl Foo for Pair<Int, Bool>` + `impl Foo for Pair<Int, String>`) was
  accepted or rejected depending on declaration order; both now scan for the
  impl that structurally fits (adversarial review)
- Impl methods are mangled by their full self type, not just its head, so two
  concrete impls sharing a head (`Pair<Int, Bool>` vs `Pair<Int, Int>`) no
  longer collide to one symbol and miscompile each other's calls (adversarial
  review)
- Overlapping implementations are rejected (`E0074`): two trait impls of the
  same trait whose self types share a ground instance, or two inherent impls
  that overlap and define the same method (Phase 1 has no specialization);
  previously dispatch silently depended on declaration order (adversarial
  review)
- An impl type parameter that never appears in the self type is rejected
  (`E0073`) instead of leaking an uninferrable variable that made every method
  on the impl uncallable (adversarial review)
- Exhaustiveness: an empty `match` on a value of generic type (`match x { }`
  where `x: T`) was silently accepted and trapped at runtime; a match with no
  arms is now reported non-exhaustive (`E0020`) for any inhabited scrutinee
  (adversarial review)
- A bare identifier pattern that names a nullary variant of a *different* sum
  type is now rejected (`E0001`) rather than silently treated as a catch-all
  binding, which had masked uncovered cases and produced a spurious
  unreachable-arm warning — matching the `Path`/`TupleStruct` pattern arms
  (adversarial review)
- LLVM backend: a `match` on a `Bool` emitted `switch i64` over the `i8`
  scrutinee, producing a type-mismatched module that LLVM rejects (so
  `--release` failed for any boolean match); the switch now uses the
  discriminant's own type (adversarial review)
- `nova build`: intermediate object/IR files are now named so they can never
  alias the `-o` output path — previously `-o out.ll` (or `-o out.obj`) made an
  intermediate the output file and deleted the built binary on success
  (adversarial review)

### Known limitations / follow-ups (not Phase 1 blockers)
- Precise GC stack bounds are implemented on Windows; other platforms skip
  collection (leak-until-exit) until their stack-bounds query is added
- `nova build --release` needs an LLVM toolchain (`clang`/`llc`, ≥ 15) on the
  machine to produce the final binary from the emitted IR
- Spec drift to reconcile in Phase 2: chumsky 0.9 (spec calls for 0.10),
  `salsa` not yet integrated, `fuzz/` targets not yet written

## [0.0.0] - 2026-05-10

Phase 0 (Foundation) milestone. Gate verified: `examples/01-hello-world` and
`examples/02-fibonacci` parse to AST with zero errors.

### Added
- Initial workspace setup (Phase 0)
- `nova-diagnostics`: error reporting infrastructure with codespan-reporting
- `nova-lexer`: full token set for Nova source files (logos-based)
- `nova-ast`: AST node type definitions
- `nova-parser`: recursive descent + Pratt parser (chumsky-based)
- `nova-cli`: `nova parse <file>` command for parser testing
- CI workflow (cargo test, fmt, clippy)
- Snapshot testing harness via `insta`
- Example files: hello-world, fibonacci
