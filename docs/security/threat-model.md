# The threat model

What Nova's code and its release defend, against whom, with what, and
what is left. It describes the repository as of 2026-12-18, Phase 6.6
(ADR 0069), from `main` at `1b267032`, and is written for an auditor who
has the repository and nothing else. Its companions are
`docs/security/unsafe.md`, the `unsafe` inventory and where each area's
`unsafe` is argued, and `docs/security/dependencies.md`, the dependency
inventory and the advisories met. `SECURITY.md` says how to report a
vulnerability and what is in scope.

**The rule:** no claim here says more than the code does. Each defence
ends in **Held by** and the test or the file that holds it, or is marked
**unheld**, with why. A test is cited `path::name`, a function of that
file; a file by its path from the repository's root, with lines where it
helps. `crates/nova-cli/tests/security.rs::the_security_pages_cite_what_exists`
holds the citations themselves: each file cited exists, each line range
lies within its file, and each test cited is a function its file
defines. That a cited test checks what the sentence says is this page's
claim, read by a reviewer, not by a test.

## 1. What it covers

- **`nova` and its tools on a developer's machine:** the compiler, the
  formatter, the language server, the package client, the documentation
  generator and the dev server.
- **std and the runtime inside every program `nova` builds:** a native
  program carries both, so a deployed program's process meets its peers
  through them.
- **The playground in a visitor's browser:** the compiler built to
  wasm32, and the frame a shared program runs in.
- **The release and the install scripts:** the archives, the VS Code
  extension, std's documentation, `SHA256SUMS`, and the scripts that
  install from them.
- **CI and GitHub:** the workflows, their token and actions, and the
  repository's settings.

Out of scope, as `SECURITY.md:65-68` has it: bugs in programs written in
Nova; the packages in the package index, which their authors maintain;
N, the compiler in `selfhost/`, which is not shipped; and running a
program or its tests, which runs that program's code by design.

## 2. What is protected, and from whom

- **A developer's machine,** from source and packages they did not write:
  a dependency, a cloned project, a file opened in an editor. Compiling,
  formatting, documenting or opening such a file must not run its code
  (running the program is another matter, §1), crash `nova` in a way
  that matters, or write outside the project and `$NOVA_HOME`.
- **A deployed program's process,** from its network peers: a client of
  a `Server`, a server the client reaches, a peer that lies about TLS.
  std's parsers and the runtime must refuse what they cannot read, within
  their limits, without a panic that aborts the process or an unbounded
  wait or allocation.
- **A playground visitor's origin,** from a program a shared link holds.
- **What users install,** from a compromised build, action or dependency.
- **The maintainer's tokens:** the crates.io token in the GitHub
  environment `crates-io` (`docs/releasing.md`), the token `nova login`
  stores for publishing to the index (ADR 0031,
  `docs/adr/0031-package-index-and-publishing.md`), and the workflows'
  `GITHUB_TOKEN`.

## 3. The surfaces

The ten the plan names first (`docs/phase-6-plan.md:163-166`), as it
names them, then the others, each with what an attacker controls, the
defences, and what is left. "Unheld" marks a defence no test or file
holds, and "accepted" what is left by an ADR's decision.

### 3.1 `std/http`'s parsing (the server)

**The attacker controls** every byte a client sends to a program's
`Server`: the request line, the headers, the body, and how slowly they
arrive.

**Defences:**
- `parse_request_head` (`std/http/lib.nova:672`) and `read_request`
  (`std/http/lib.nova:1403`) parse the head through the runtime's
  `nova_rt_http_parse_request` (`crates/nova-runtime/src/http.rs:164`,
  `httparse` 1.10.1). A head of at most 8 KiB and 100 headers are hard
  ceilings in the runtime (`crates/nova-runtime/src/http.rs:45`,
  `crates/nova-runtime/src/http.rs:53`); a caller's `Limits` can only be
  stricter, and the body is 1 MiB by default
  (`std/http/lib.nova:343-363`). **Held by** the goldens
  `tests/runtime/http_malformed.nova`, `tests/runtime/http_limits.nova`,
  `tests/runtime/http_partial.nova`, `tests/runtime/http_offsets.nova` and
  `tests/runtime/http_server_wire.nova`.
- A request has 10 s to arrive (`std/http/lib.nova:1677`), and one that
  stalls is dropped at its deadline. **Held by**
  `crates/nova-cli/tests/run_tests.rs::http_server_example_drops_a_stalled_request_at_its_deadline`.
- From 6.6, a fuzz target on two fixed seeds, 2,000 request heads a
  seed, mutated from seed heads and drawn from the protocol's atoms (bare
  CR and LF, NUL, `0xff`, two `Content-Length`s, 99 to 1,000 headers,
  heads around 8,192 bytes), each through `parse_request_head` with the default limits
  and with a 1,024-byte head; no panic, no head over 8,192 bytes or with
  more than 100 headers accepted, no two different `Content-Length`s
  accepted, the stricter limits never accepting what the default refuses.
  **Held by**
  `crates/nova-cli/tests/fuzz.rs::std_http_parses_its_fuzz_request_heads`.

**Left:** one core, and `FD_SETSIZE` sockets at once on Unix's `select`,
accepted by ADR 0013 (`docs/adr/0013-io-poller.md`) and ADR 0067 until
6.9. The limits are checked twice, by the runtime and again by std: a
change to one of the two alone passes the fuzz target, since the other
still holds the limit (defence in depth, which the target cannot tell
apart; ADR 0069).

### 3.2 `std/json`'s depth

**The attacker controls** a JSON text a program parses.

**Defences:**
- `parse` (`std/json/lib.nova:642`) returns a `JsonError` with the place
  it stopped, never a panic, and refuses nesting past 128 levels
  (`std/json/lib.nova:114`). **Held by**
  `tests/runtime/json_depth_empty.nova`,
  `tests/runtime/json_depth_leaf.nova` and the goldens
  `tests/runtime/json_parse_values.nova`,
  `tests/runtime/json_parse_numbers.nova` and
  `tests/runtime/json_parse_strings.nova`.
- `stringify` panics past 100,000 levels, with a message that names why
  (`std/json/lib.nova:302`), which `parse`'s output cannot reach, and
  renders a value nested deeper than a stack frame a level would allow.
  **Held by**
  `crates/nova-cli/tests/run_tests.rs::json_render_guard_panics_with_a_named_message`
  and `tests/runtime/json_render_deep.nova`.
- From 6.6, a fuzz target on two fixed seeds, 2,000 inputs a seed (soups
  of JSON atoms, mutated documents, nesting of 127 to 130, 500 and 5,000
  levels, lone surrogates, numbers of 25 digits and `1e400`, control characters, a
  byte order mark, trailing content, duplicate keys). No panic; an error's
  place lies within the input; past 128 levels is an error, within it a
  well-formed input parses; and what parses round-trips: with `t` the
  text `stringify` gives for it, `stringify(parse(t))` is the same value
  as `t`, compared as values with object members in any order, since std
  leaves member order unspecified. **Held by**
  `crates/nova-cli/tests/fuzz.rs::std_json_survives_its_fuzz_inputs` and,
  for the comparison,
  `crates/nova-cli/tests/fuzz.rs::the_json_round_trip_compares_values_with_member_order_free`.

**Left:** a target that accepted every round trip it judged to differ,
without the comparison, would pass on a correct std, so the comparison's
use at the call site is held by review alone (unheld; ADR 0069).

### 3.3 `std/crypto` on `ring`

**The attacker controls** the inputs a program hashes, signs or derives
keys from, and their sizes.

**Defences:** `ring` 0.17 does the cryptography; the runtime caps random
bytes and PBKDF2's output at 64 KiB a call
(`crates/nova-runtime/src/crypto.rs:94`,
`crates/nova-runtime/src/crypto.rs:103`), and no crypto intrinsic can
panic across the C ABI. **Held by**
`crates/nova-runtime/src/crypto.rs::no_crypto_intrinsic_can_panic`.

**Left:** `ring`'s own soundness, read by its authors and RustSec's
advisories (§3.18); no fuzzing of the intrinsics (unheld).

### 3.4 The blog's sessions

**The attacker controls** requests to the example blog
(`examples/07-fullstack-blog`, ADR 0046,
`docs/adr/0046-the-blog-and-what-std-gains-for-it.md`): forms, cookies,
and text a visitor posts.

**Defences:**
- A comment needs its session's CSRF token. **Held by**
  `crates/nova-cli/tests/blog_tests.rs::a_comment_needs_its_sessions_csrf_token`.
- Visitor text comes back escaped, and a script in a title stays text.
  **Held by** `crates/nova-cli/tests/blog_tests.rs::visitor_text_comes_back_escaped`
  and, in a browser, `tests/browser/blog.mjs` in CI's Browser job
  (`.github/workflows/ci.yml:336`).
- A name no user has takes as long to refuse as a wrong password, and the
  admin's pages need the admin. **Held by**
  `crates/nova-cli/tests/blog_tests.rs::a_name_no_user_has_takes_as_long_as_a_wrong_password`
  and `crates/nova-cli/tests/blog_tests.rs::the_admin_pages_need_the_admin`.
- The session key must be 32 bytes. **Held by**
  `crates/nova-cli/tests/blog_tests.rs::a_key_file_without_32_bytes_in_hex_is_refused`.

**Left:** the blog is an example, not a framework; what it shows is that
std can carry these defences, not that a program written with std has
them.

### 3.5 The collector and executor

**The attacker controls** nothing of them directly: they run the
program's own code, so what reaches them is what the program passes
through std, and a peer's input only through std's parsers (§3.1, §3.2,
§3.10).

**Defences:**
- A conservative, non-moving collector and a single-threaded executor,
  their `unsafe` argued area by area in `docs/security/unsafe.md` (ADRs
  0009, 0010, 0020 and 0024). Every `unsafe` is in the inventory, and
  every crate with none forbids it. **Held by**
  `crates/nova-cli/tests/security.rs::every_unsafe_is_in_the_inventory`;
  the arguments themselves are **unheld** (no Miri, §5).
- No exported intrinsic can panic across the C ABI. **Held by** a source
  scan in each module, the nine listed in `docs/security/unsafe.md`. An
  index out of bounds or a Nova panic prints its message and aborts the
  process (`crates/nova-runtime/src/lib.rs:1008-1024`), so nothing runs
  on after it; the fuzz programs read that line (§3.2, §3.12).

**Left:** no Miri or sanitizer run (unheld, §5); the collector's root
scan has tests that may flake, run in an advisory step that fails no job
(`.github/workflows/ci.yml:129-131`, ADR 0010).

### 3.6 `nova dev`

**The attacker controls** a web page in the developer's browser, which
can send requests to `127.0.0.1`, and a project's files.

**Defences:**
- The server listens on `127.0.0.1` alone
  (`crates/nova-cli/src/dev/server.rs:1-8`); the tests reach it there
  (`crates/nova-cli/tests/dev_tests.rs::it_serves_the_page_and_files_and_refuses_what_it_must`),
  but none holds that it listens nowhere else (**unheld**).
- The `Host` header must name the server and its port, against DNS
  rebinding. **Held by**
  `crates/nova-cli/src/dev/server.rs::the_host_must_name_the_server_and_its_port`.
- A path stays inside the output directory: one that leaves it, or holds
  a backslash or a NUL, is 403, and so is a link out of it. **Held by**
  `crates/nova-cli/src/dev/server.rs::a_path_that_leaves_the_directory_or_holds_a_backslash_or_nul_is_403`
  and
  `crates/nova-cli/src/dev/server.rs::a_link_out_of_the_directory_is_403_and_one_inside_is_served`.
- A head is at most 16 KiB (`crates/nova-cli/src/dev/server.rs:35`).
  **Held by** `crates/nova-cli/src/dev/server.rs::a_head_over_16_kib_is_invalid`.

**Left:** `nova dev` builds and serves the project, so a project's own
code runs in the page, by design (§1).

### 3.7 The WASM shim

**The attacker controls** nothing beyond its own program: a program
built for the browser is trusted code in its page, and std's DOM
bindings call the page's JavaScript through externs (ADR 0041,
`docs/adr/0041-std-dom-and-the-boundary-with-js.md`).

**Defences:** none of its own; the playground puts a shared program in a
sandboxed frame (§3.9).

**Left:** a site that runs a program it did not write is that site's
choice (accepted, ADR 0041).

### 3.8 The index and downloads

**The attacker controls** a package's tarball and its index line, if
they can publish, and anything on the network path, if they can.

**Defences** (ADR 0031, its decision 6):
- A package's SHA-256 must match the lock's before it is unpacked, and a
  locked version's checksum never changes. **Held by**
  `crates/nova-index/tests/sync.rs::a_locked_versions_checksum_never_changes`.
- At most 100 MiB and 10,000 entries (`crates/nova-index/src/cache.rs:19-22`).
  **Held by** `crates/nova-index/tests/pack.rs::limits_stop_unpacking`.
- Entries are files and directories inside the package, with names every
  system can hold; a symbolic link is refused. **Held by**
  `crates/nova-index/tests/pack.rs::unpacking_refuses_what_could_escape_or_merge`
  and `crates/nova-index/tests/pack.rs::a_symbolic_link_is_refused`.
- At most five redirects (`crates/nova-index/src/http.rs:8`), and the
  publishing token is sent to GitHub's API hosts alone, never on a
  redirect (ADR 0031, its decision 8). **Unheld** by a test cited here.
- A package's manifest takes `package`, `dependencies` and
  `dev-dependencies` alone (`crates/nova-pm/src/manifest.rs:111`), so it
  has no build script to run. **Unheld** by a test cited here.

**Left:** the index's integrity is GitHub's; there are no signatures; the
unpacker and the index's lines are not fuzzed (unheld; §5).

### 3.9 The playground

**The attacker controls** a program a shared link holds, run in a
visitor's browser.

**Defences:**
- The page's policy is `default-src 'none'`, with the runner admitted by
  its hash (`tools/playground/index.html:12`). **Unheld** as a policy:
  CI's Playground job runs the page under it
  (`tests/browser/playground.mjs`), which shows the runner's hash is
  right, not that the policy is strict.
- Each run is a fresh iframe with `sandbox="allow-scripts"` alone, an
  opaque origin, its own policy with a nonce and `connect-src 'none'`
  (`tools/playground/page.js:187-199`). **Held by**
  `tests/browser/playground.mjs:189-192`, in CI's Playground job, which
  checks the frame's origin is opaque and its sandbox exactly
  `allow-scripts`.
- What a `std/dom` program cannot do in the frame, as the review's probes
  found in Chromium's headless shell: run a script it inserts, even one
  carrying the runner's nonce; navigate the frame elsewhere; open a link
  to `_top` or `_blank`, or send a form; or reach the network (ADR 0063,
  `docs/adr/0063-the-playground.md:936-949`). The probes are a record,
  not a test (unheld but for the sandbox's value, above).
- The compiler crate denies `unsafe_code` but in its C ABI module
  (`crates/nova-playground/src/lib.rs:15`,
  `crates/nova-playground/src/abi.rs`). **Held by**
  `crates/nova-cli/tests/security.rs::every_unsafe_is_in_the_inventory`.

**Left:** a site's project pages share one origin on GitHub Pages, so a
program run outside the frame could read what the account's other sites
keep (`docs/phase-6-plan.md:924-926`); the playground never runs a share
link on open, and runs every program in the frame.

### 3.10 The client

**The attacker controls** a server a program's client reaches, a
redirect's `Location`, and, where a program builds its URL from input, the
URL itself.

**Defences:**
- **The URL parser** (`std/http/lib.nova:3293`) refuses what the grammar
  does not allow, before any connect. From 6.6, a fuzz target sends 1,000
  URLs a seed, on two fixed seeds, mutated from four seed URLs and drawn
  from URL atoms, and checks each against a model of the grammar: refused
  where the model refuses,
  `cannot look up <host>` where the host is a name, `cannot connect to
  <host>:<port>` where it is an address outside loopback, and the target
  the model gives where it is the test's own listener. **Held by**
  `crates/nova-cli/tests/fuzz.rs::the_client_reads_its_fuzz_urls`.
- **The response parser and its walls:** a head of at most 64 KiB
  (`crates/nova-runtime/src/http.rs:59`), at most 100 headers, and the
  body limit, 10 MiB by default (`std/http/lib.nova:2362-2366`); a body cut
  short is an error. **Held by** `tests/runtime/http_client_framing.nova`
  (the head and trailers past 64 KiB), `tests/runtime/http_client_api.nova`
  (the body limit) and, from 6.6, 300 responses a seed, on two fixed
  seeds, from a loopback server, no head over 64 KiB or with more than 100
  headers and no short body accepted:
  `crates/nova-cli/tests/fuzz.rs::the_client_reads_its_fuzz_response_heads`.
- **Redirects:** at most 10 by default; across hosts, `authorization`,
  `cookie` and `host` are dropped (`std/http/lib.nova:3514-3516`); from
  `https` to `http` is refused as `Tls` (`std/http/lib.nova:3442`); with
  `max_redirects(0)` a redirect is returned as it is, never followed.
  **Held by** `tests/runtime/http_client_redirects.nova`, and the response
  target, whose server counts one connection an input.
- **One deadline over every wait,** 30 s by default: the lookup, the
  connect, the handshake, the head and the body. **Held by**
  `tests/runtime/http_client_timeouts.nova`.
- **The lookup thread:** a name is looked up on a thread of the
  runtime's that touches no Nova object, at most eight at once
  (`crates/nova-runtime/src/resolve.rs:124`). **Held by**
  `crates/nova-runtime/src/net.rs::nine_lookups_that_never_end_start_eight_threads_and_the_ninth_waits_at_the_cap`;
  its soundness argument, ADR 0067's §5
  (`docs/adr/0067-the-http-client-and-handlers-that-await.md`) and
  `docs/security/unsafe.md`, is **unheld** by a test.
- **TLS** (ADR 0068, `docs/adr/0068-https-for-the-http-client.md`):
  `rustls` on `ring` over the runtime's poller, TLS 1.3 and 1.2, the
  server's certificate checked against Mozilla's roots, built in from
  `webpki-roots`; a panic in a step is caught and made a `Tls` failure.
  **Held by** `tests/runtime/http_client_https.nova`,
  `tests/runtime/http_client_https_failures.nova` and
  `crates/nova-runtime/src/tls.rs::a_step_made_to_panic_is_a_tls_failure_and_its_entry_is_gone`.
  A native program is linked without the code it never calls, so one that
  does not use the client carries no TLS (ADR 0068).
- **`NOVA_TEST_TLS_ROOTS`,** a test-only variable naming a file of roots
  added for loopback peers alone. **Held by**
  `crates/nova-runtime/src/tls.rs::a_loopback_peer_gets_the_test_roots_and_any_other_peer_the_bundled_roots`.
  It is outside the stability promise (`docs/stability.md:77-78`);
  misusing it needs code already running on the machine.
- **`NOVA_TEST_LOOPBACK_ONLY`,** from 6.6, a test-only variable read by
  any program `nova` builds, at each lookup a connect makes and at each
  address a connect tries. Set and not empty, every lookup a connect makes
  but `localhost`'s fails at once, with no thread and no DNS, `cannot look
  up <host>: NOVA_TEST_LOOPBACK_ONLY is set, so only localhost is looked
  up`; and every connect to an address outside loopback, IPv4 or IPv6,
  numeric or looked up, fails before its socket is made, `PermissionDenied`,
  `NOVA_TEST_LOOPBACK_ONLY is set, so only loopback addresses are connected
  to` (`crates/nova-runtime/src/resolve.rs:177-210`, and `open_connect`,
  `crates/nova-runtime/src/net.rs:1231-1232`). `bind`'s own lookup, in
  `nova_rt_net_listen` (`crates/nova-runtime/src/net.rs:588`), and
  listeners are outside both rules, as the spec has it (ADR 0069 §8);
  Nova's fuzz programs bind `127.0.0.1:0`. It only takes lookups and
  connects away, never adds a peer, a root or an address, so whoever sets
  it can at most stop a program's lookups and connects, and setting a
  program's environment already needs code running on the machine. Nova's
  own fuzz programs run under it, so that no fuzzed URL reaches DNS or
  leaves the machine. It is outside the promise (`docs/stability.md:77-78`)
  and documented in `crates/nova-runtime/src/resolve.rs`'s module doc,
  ADR 0069 and this page alone, not in the docs that serve programs.
  **Held by**
  `crates/nova-runtime/src/resolve.rs::only_localhost_is_looked_up_under_the_test_variable`,
  `crates/nova-runtime/src/resolve.rs::only_loopback_addresses_may_be_connected_to_under_the_test_variable`,
  `crates/nova-runtime/src/resolve.rs::the_test_variable_is_read_from_the_environment`
  and
  `crates/nova-runtime/src/net.rs::a_connect_outside_loopback_is_refused_before_any_socket`;
  and in a built program by the canary of the two fuzz programs that
  connect, which ask for `http://0.0.0.0:<port>/` and then
  `http://canary.invalid/` before any input and stop unless the connect
  rule refuses the first and the lookup rule the second.

**Left** (ADR 0068): the roots go stale in a built program, which keeps
the roots of the `nova` that built it until it is rebuilt
(`docs/stability.md:177-178`); no revocation check, no system store, no
pinning (accepted, ADR 0068). A lookup rule broken in a built program
alone, its code the same as in the unit tests' build but for their seam,
would send the canary's one name, `canary.invalid`, reserved, to the
system's resolver, and the fuzz programs would stop there, before any
input; the unit tests hold the rule, and the canary holds it in a built
program.

### 3.11 The compiler on untrusted source

**The attacker controls** a source file `nova` compiles, formats,
documents or opens in an editor: a dependency's, a cloned project's.

**Defences:**
- The lexer takes `&str` (`crates/nova-lexer/src/lib.rs::lex`), so a file
  that is not UTF-8 is refused before it; the parser
  (`crates/nova-parser/src/lib.rs::parse`) stops at 128 levels of nesting
  with P0002 (`crates/nova-parser/src/lib.rs:42`, ADR 0052); both run on a
  64 MB thread (`crates/nova-driver/src/lib.rs:774`). **Held by**
  `crates/nova-parser/tests/depth.rs::every_kind_of_nesting_parses_at_the_limit`.
- The lexer and the parser never panic: on random text, by three
  proptests, on fixed seeds from 6.6; and on the differential's fuzz
  inputs, S0's front end run as a subprocess in CI's Selfhost job.
  **Held by** `crates/nova-lexer/tests/lexer_tests.rs::lex_never_panics`,
  `crates/nova-lexer/tests/lexer_tests.rs::lex_never_panics_on_interpolation_soup`,
  `crates/nova-parser/tests/parser_tests.rs::parse_never_panics` and
  `crates/nova-cli/tests/selfhost/fuzz.rs`.
- From 6.6, an in-process target on two fixed seeds: 4,000 soups a seed,
  mutations of std's 26 sources, every kind of nesting at 127, 128, 129,
  1,000 and 20,000 levels, and a hostile set (50,000 unbalanced brackets, 20,000
  comment openers, sums and method chains of 20,000 terms, random bytes
  made text). No panic, no input past 5 s; the tokens end in one `Eof`;
  every span lies within the source; a nesting past 128 gives P0002 once,
  and one within it none. **Held by**
  `crates/nova-cli/tests/fuzz.rs::the_lexer_and_the_parser_survive_their_fuzz_inputs`.

**Left:** no bound on a whole compile's time or memory past the front
end; a `nova` panic is exit 101, "a bug to report"
(`docs/stability.md:49-50`); the type checker has no target of its own,
its inputs fed by the differential's mutators in the Selfhost job
(accepted, ADR 0069).

### 3.12 `std/regex`

**The attacker controls** a pattern a program compiles, where it takes
one from input, and the text it matches.

**Defences:** `Regex::new` (`std/regex/lib.nova:158`) returns a
`RegexError`, never a panic; at most 10,000 instructions
(`std/regex/lib.nova:1439`), 128 open groups (`std/regex/lib.nova:576`)
and counts of 1,000 (`std/regex/lib.nova:578`); a Pike VM, linear in the
text. **Held by** `tests/runtime/regex_limits.nova`,
`tests/runtime/regex_linear.nova` and the oracle against the `regex`
crate (`crates/nova-cli/tests/regex_oracle.rs`); from 6.6, a fuzz target
of 1,000 patterns a seed, on two fixed seeds (the oracle's soup,
look-around, back-references, `{1001}`, groups nested to 300, classes),
each through five operations on ASCII and other texts: no panic, every
pattern Nova accepts accepted by the crate too, `is_match` agreeing on
ASCII texts. **Held by**
`crates/nova-cli/tests/fuzz.rs::std_regex_survives_its_fuzz_inputs`.

### 3.13 The language server

**The attacker controls** the files of a workspace the editor opens.

**Defences:** `nova lsp` speaks over standard input and output; it starts
no process and opens no connection (`crates/nova-lsp/Cargo.toml` names no
network crate). It writes std's sources, for navigation, read-only under
`$NOVA_HOME/std/` (`crates/nova-lsp/src/std_cache.rs`). **Held by**
`crates/nova-cli/tests/lsp_navigation.rs::std_cache_is_reused_and_a_damaged_file_is_replaced`.

**Left:** untrusted workspace files reach the front end (§3.11) and the
type checker.

### 3.14 Release assets and install scripts

**The attacker controls** the network path to a download, and, if they
could compromise a build, an action or a dependency, the files
themselves.

**Defences:**
- `.github/workflows/release.yml` publishes four archives, the `.vsix`,
  std's documentation, the two install scripts and `SHA256SUMS`, made on
  the tag's own run. The install scripts check the archive against
  `SHA256SUMS` from the same release (`tools/install/install.sh:114-123`)
  and install nothing on a mismatch. **Held by**
  `crates/nova-cli/tests/install_scripts.rs::a_checksum_mismatch_installs_nothing`
  and
  `crates/nova-cli/tests/install_scripts.rs::an_archive_missing_from_sha256sums_installs_nothing`.
- Each archive carries `THIRD-PARTY-NOTICES` beside the licences. **Held
  by**
  `crates/nova-cli/tests/install_scripts.rs::pack_copies_what_release_yml_packs`.
- From 6.6, GitHub artifact attestations: the job `attest`, after
  `prepare` and on a `v*` tag alone, makes one build-provenance statement
  for every file the release publishes, `SHA256SUMS` among them, signed by
  a short-lived certificate bound to the run, with no key to keep; it
  alone holds `id-token: write` and `attestations: write`, and `publish`
  waits for it. `SECURITY.md` says how a user verifies a file, and
  `docs/releasing.md`'s release check verifies each. They show that this
  repository's workflow made the file at that tag; not that the code is
  sound, and nothing for a `nova` built from crates.io. **Held by**, for
  their form alone,
  `crates/nova-cli/tests/security.rs::the_workflows_are_pinned_read_only_and_wired`:
  the job's permissions, its tag condition, `publish`'s `needs`, and that
  it attests what `publish` releases, downloaded as `publish` downloads it.

**Left:** no attestation has run yet: the first is the next real
release's, and a failure there stops that release before `publish`
(accepted, ADR 0069). No signing key, no reproducible builds, no SBOM
(§5); the install scripts check checksums, not attestations, since that
would need the GitHub CLI.

### 3.15 `extern` in programs, and the JIT's `dlopen`

**The attacker controls** nothing here that is not already the program's
own code.

**Defences:** none by design. A program's `extern` functions are its own
code; `nova run`'s JIT finds them by `dlsym`, then in `libm.so.6`
(`crates/nova-runtime/src/jit.rs`, ADR 0065), and the JIT's entry calls
the compiled `main` through a `transmute`
(`crates/nova-codegen-cranelift/src/lib.rs:62-68`); both are in
`docs/security/unsafe.md`.

**Left:** running a program runs its code (out of scope, `SECURITY.md:65-68`).

### 3.16 External tools `nova` runs

**The attacker controls** the tools on the developer's `PATH`, if they
can write there.

**Defences:** none of `nova`'s own: it runs `cc` (or `CC`), `clang` or
`llc` (or `NOVA_CLANG`, `NOVA_LLC`) to link and compile
(`crates/nova-driver/src/link.rs:24-36`,
`crates/nova-driver/src/link.rs:205-216`), `wasm-opt` for a browser build
(`crates/nova-cli/src/bundle.rs:304`), and the system's opener for a
browser (`crates/nova-cli/src/cmd/dev.rs:362-366`), each found on `PATH`.

**Left:** whoever controls `PATH` controls those tools (accepted: the
developer's machine is theirs).

### 3.17 The VS Code extension

**The attacker controls** the files of a workspace the editor opens,
which reach the language server (§3.13).

**Defences:** the extension starts `nova lsp` and nothing else
(`tools/vscode-nova/src/extension.ts`; read, **unheld** by a test); its nine
npm packages, by version and licence, are in
`docs/security/dependencies.md`, held to
`tools/vscode-nova/package-lock.json` by
`crates/nova-cli/tests/security.rs::the_dependency_inventory_matches_the_lock`.

**Left:** no advisory check reads the npm packages, and the notices do
not cover them (unheld; §5).

### 3.18 The dependencies

**The attacker controls** a crate's next release, or its repository.

**Defences:**
- The lock is the build's: every job passes `--locked`, and a package is
  checked against the lock's checksum. The inventory lists every package
  and where it goes; `deny.toml` allows six code licences and two one-crate
  exceptions, crates.io alone, and warns on duplicates. **Held by**
  `crates/nova-cli/tests/security.rs::the_dependency_inventory_matches_the_lock`,
  and by `cargo-deny` and `.github/scripts/inventory.sh --check` in CI's
  Dependencies job (`.github/workflows/ci.yml:577-600`).
- RustSec's advisories, daily, on a change to `Cargo.lock` or `deny.toml`,
  and before each release, which they gate; never on an unrelated pull
  request. **Held by** `.github/workflows/advisories.yml`, and its wiring
  by `crates/nova-cli/tests/security.rs::the_workflows_are_pinned_read_only_and_wired`.
  Each advisory met, and what was decided, is in
  `docs/security/dependencies.md`.

**Left:** an advisory is known only once RustSec has it; GitHub disables
a public repository's scheduled runs after 60 days without activity,
and the release's check still gates (unheld: nothing watches the
schedule).

### 3.19 CI and GitHub

**The attacker controls** a pull request's code, and, if they could
compromise one, an action's repository.

**Defences:**
- Every workflow's token is `contents: read` at the top; only `publish`
  writes contents, and only `attest` holds `id-token: write` and
  `attestations: write`; every action is pinned by its full commit, its
  tag in a comment, and `dtolnay/rust-toolchain` names its toolchain; the
  MSRV job runs without a cache (ADR 0064's R6). **Held by**
  `crates/nova-cli/tests/security.rs::the_workflows_are_pinned_read_only_and_wired`,
  which reads every file in `.github/workflows/`.
- No workflow runs on `pull_request_target`, `workflow_run` or
  `issue_comment`, and none puts `${{ github.event.* }}` in a script, so
  a pull request's text never reaches a shell with a token that writes.
  **Unheld:** read, not tested.

**Left:** a pin is a commit of the right form, which GitHub resolves when
a job starts; the test does not know which commit a tag names (accepted,
ADR 0069). Pins get no fixes by themselves: updates are by hand. GitHub's
settings, unheld by any test, are the maintainer's: after 6.6, Dependabot
alerts, `main` protected with required checks and no force push, secret
scanning with push protection, the default token read-only, and private
vulnerability reporting kept on.

## 4. Where an auditor might start

1. The runtime's `unsafe` and its `#[no_mangle]` surface:
   `docs/security/unsafe.md`, `crates/nova-runtime/src/net.rs`,
   `crates/nova-runtime/src/task.rs`, `crates/nova-runtime/src/gc.rs`.
2. `std/http`'s parsers: `std/http/lib.nova`,
   `crates/nova-runtime/src/http.rs`.
3. The client: `std/http/lib.nova:3293`, `crates/nova-runtime/src/resolve.rs`,
   `crates/nova-runtime/src/tls.rs`.
4. The package unpacker: `crates/nova-index/src/cache.rs`.
5. The playground's frame: `tools/playground/page.js`.
6. The release path: `.github/workflows/release.yml`,
   `tools/install/install.sh`, `tools/install/install.ps1`.

## 5. What is not done

- **No external audit** has been done, and none is booked (`SECURITY.md`).
- **No Miri or sanitizer run** over the runtime.
- **No coverage-guided fuzzing:** the targets run on fixed seeds in
  `cargo test`, about 15 s together on one Linux machine in a debug
  build; longer runs are local and by hand
  (`NOVA_FUZZ=TARGET:SEED:COUNT`). No `cargo-fuzz` or nightly toolchain.
- **No fuzzing** of the package unpacker, the index's lines or the crypto
  intrinsics.
- **No signing key, no SBOM, no reproducible builds;** the install
  scripts do not verify attestations.
- **No notices or advisory check** for the playground's wasm or the
  `.vsix`'s npm packages.
