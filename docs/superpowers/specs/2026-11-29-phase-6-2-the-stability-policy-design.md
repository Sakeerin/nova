# Phase 6.2: the stability policy, the RFC process, the MSRV policy and SECURITY.md

- **Date:** 2026-11-29. **Status:** approved by the user (2026-11-29), as
  drafted.
- **The user's decisions** of 2026-11-29, S1 to S14, are quoted in §12,
  with the spec's own. By S1 this spec carries each document's full
  proposed text (§3): approving the spec approves the words.
- **Branch:** `claude/loving-archimedes-frtf5q-62`, from `main` at
  `fcab9506` (6.1 merged). Nothing is pushed without the user's word.
- **The records' rule:** every record this pull request writes names
  `main`'s commits only, by 8 characters; pull request numbers are
  allowed; no local or scratch path, no person's name or email, no model
  identifier; the user is "the user". The conduct contact (§3.6) appears
  in `CODE_OF_CONDUCT.md` alone, never in a record.
- **Inputs:** `docs/phase-6-plan.md` §1 (P6 `:103-106`, P11 `:124-125`),
  §3 decisions 1, 4 and 10 (`:285-289`, `:310-325`, `:356-359`), §4's 6.2
  (`:485-503`) and 6.3 (`:505-524`); ADR 0062 decisions 2, 5, 11 and 12
  (`docs/adr/0062-phase-6-scope.md:111-113`, `:146-156`, `:183-191`); the
  master spec's §1.9 (`nova-spec/00-MASTER-SPEC.md:99-102`); the research
  of 2026-11-29 at `fcab9506`; the 6.0 and 6.1 specs.

## 1. What 6.2 delivers

What `1.0.0` promises and how it changes, written before 6.3's
freeze-affecting fixes, in force from `1.0.0` (ADR 0062 decision 5):
`docs/stability.md` (§3.1); `docs/rfcs/README.md` and `template.md`
(§3.2, §3.3); `SECURITY.md` (§3.4); `CONTRIBUTING.md` rewritten (§3.5);
`CODE_OF_CONDUCT.md` with a contact (§3.6); the links (§3.7); the
snapshot tests, `Site::outline` in `nova-doc` and
`crates/nova-cli/tests/stability.rs` (§4); ADR 0064 and the notes (§9).
No `Cargo.toml`, `Cargo.lock`, workflow, compiler, std, version or
error-code change.

## 2. The starting point

Read at `fcab9506`; nothing built.

- **`docs/rfcs/`:** `0000-language-overview.md` (Informational, `:3`; its
  MMTk and Tokio bullets, `:11`, `:13`, are not what was built:
  `Cargo.lock` has neither) and `0001-component-syntax.md` (Accepted
  2026-10-17 with ADR 0043, `:3`); no README, template or states; naming
  `docs/rfcs/NNNN-short-title.md` (`agent.md:289`); RFCs "propose new
  features that the spec doesn't yet cover" (`README.md:245`).
- **`CONTRIBUTING.md`** (32 lines): setup, "MSRV 1.78" (`:7`), commits,
  code style, PRs; nothing on who decides, RFCs, how a change lands, or
  two compilers, whose rule is ADR 0056 §16
  (`docs/adr/0056-the-self-hosted-type-checker-and-the-full-hir-dump.md:1203-1211`).
  **`CODE_OF_CONDUCT.md`:** "Report issues to the maintainers." (`:7`),
  no contact. **Templates:** `feature_request.md:21` asks "Does this
  require an RFC?"; no `config.yml`; the PR template's "Phase Gate
  Criteria" (`:19-21`). No `SECURITY.md`, no `docs/stability*`.
- **README** links only `selfhost/README.md` and ADR 0060 (`:128-129`),
  and calls "CLI flag names (within reason)" flexible (`:186`);
  `crates/README.md:8-11` (18 crates' readme) and
  `crates/nova-cli/README.md:87-88` call the libraries internal.
- **§1.9** (`:99-102`): pre-1.0 breaks in minors with an RFC; "semver
  strict, edition system"; "minimum 2 minor versions before removal",
  which strict semver makes a notice (§3.1).
- **The edition:** `EDITION = "2026"`, "The only edition this nova
  knows" (`crates/nova-pm/src/manifest.rs:13-14`), another refused with
  M0003 (`:158-172`), as in N (`selfhost/src/manifest.nova:238`); nothing
  past the manifest reads it.
- **Hidden flags:** `hide = true` on `nova parse --dump-tokens`,
  `--dump-ast` and `more` (`crates/nova-cli/src/cmd/parse.rs:37-50`);
  `nova check --dump-resolution`, `--dump-hir`, `--dump-mir` parsed
  before clap (`main.rs:100-113`); `nova parse` is "for debugging"
  (`main.rs:43`).
- **Exit codes:** an `Err` from `main` (`main.rs:110`) exits 1; clap's
  usage errors 2 (`crates/nova-cli/tests/selfhost.rs:317`); `nova fmt` 0,
  1 when `--check` finds a file, 2 on any error (`cmd/fmt.rs:26-95`);
  `nova lsp` 0 after `shutdown` then `exit`, else 1 (`cmd/lsp.rs:4-5`);
  `nova run` runs the program in its own process (`main.rs:151-155`);
  `build --ssg` passes a failed server's code (`cmd/run.rs:357`); a panic
  in `nova` exits 101 (`main.rs:135-137`).
- **Error codes:** a free `String` per `Diagnostic`
  (`crates/nova-diagnostics/src/lib.rs:86-94`), no registry; about 74 in
  the sources (heuristic), each allocated by the spec or ADR adding it.
- **The MSRV:** `Cargo.toml:13`, the master spec `:21`,
  `CONTRIBUTING.md:7`, `agent.md:210`, CI's MSRV job
  (`.github/workflows/ci.yml:454-533`; `cargo check --locked --workspace`
  `:525`); four pins held back (`Cargo.toml:68-73`, `:115-136`,
  `crates/nova-index/Cargo.toml:33-37`); R6 (ADR 0063 §14), for 6.6.
- **insta** 1.48.0 (`Cargo.lock:760-763`) is a dev-dependency of
  `nova-cli` (`crates/nova-cli/Cargo.toml:74`), unused there, and
  `nova-doc` a dependency (`:44`), both in the lock's `nova-cli` entry
  (`Cargo.lock:962-988`); the lexer's and parser's 16 snapshots pass on
  Windows' CRLF checkout; no `cargo-insta`, no `INSTA_*` in CI.
- **`nova-doc`'s model is private:** `document_std()` and `Site` are
  public (`crates/nova-doc/src/lib.rs:19`), `Site`'s fields and the item
  types `pub(crate)` (`model.rs:48-193`); a signature is HTML (`:122-123`,
  five characters escaped, `lib.rs:27-41`); std's package holds 21
  modules, 7 primitives and 5 builtins, `version` its crate's
  (`model.rs:1191-1230`); `sample_site()` is a test fixture (`:1245`).
- **clap** 4.5.61 with `derive` alone: `clap_builder`'s lock entry has no
  `terminal_size` (`Cargo.lock:256-265`), so help wraps at 100 columns
  whatever the terminal; `NO_COLOR` turns colour off; the usage line names
  the binary as run, `nova.exe` on Windows (`selfhost.rs:345`).

## 3. The documents

Each block is the file's full text as proposed. `docs/stability.md` is
the plan's name (`:487`); the template is `docs/rfcs/template.md`, since
`0000-*` is the overview's. **`<repo>`** stands for the repository's URL,
`Cargo.toml:15`'s `repository`, which the files write out in full; the
spec, a record, names no account.

### 3.1 `docs/stability.md` (S2, S3, S6 to S9)

````markdown
# Nova's stability promise

From `1.0.0` on, what works with one `1.x` release of Nova keeps working
with every later `1.x` release. This page says what the promise covers,
what it leaves out, and how each part may change. Before `1.0.0` it is
not yet in force (see "Before 1.0.0").

## What is promised

1. **The language, at edition `"2026"`.** A program that one 1.x release
   accepts is accepted by every later 1.x release, and does what it did.
2. **std's public API, on both targets,** native and WebAssembly: every
   public module, item, field, variant, method, trait method and impl
   that std's documentation shows, with the signature it shows, and the
   behaviour the documentation states; `std/dom` on WebAssembly too.
3. **The `nova` command:** its commands, the flags and arguments each
   command's `--help` shows, their defaults, and the exit codes below.
4. **`nova.toml`:** a manifest that a 1.x release accepts is accepted by
   later 1.x releases, each key meaning what it meant.
5. **`nova.lock`, `version = 1`:** a later 1.x release reads every lock
   an earlier one wrote.
6. **The package index's format:** the index line (`v = 1`) and the
   index's `config.json` (`dl`, `api`). A package that a 1.x release
   published stays installable by later 1.x releases.
7. **`nova fmt`'s style** changes only in a minor release, never a patch,
   and that release's CHANGELOG says what changed: a project whose
   `nova fmt --check` fails after the upgrade runs `nova fmt` once.
8. **A WebAssembly build's `dist/`:** the files `nova build --target
   wasm` writes there (the page, `app.js`, `app.wasm`, `manifest.json`,
   `package.json`, `assets/`), and `app.js`'s default export, `init`,
   with its options `wasm` (the module's bytes, in place of fetching
   `app.wasm`) and `print(fd, text)` (each write to standard output, 1,
   or standard error, 2).
9. **Two environment variables:** `NOVA_HOME`, which moves `~/.nova`,
   and `NOVA_INDEX`, which names another package index.

### Exit codes

| Code | Meaning |
|---|---|
| 0 | The command succeeded. |
| 1 | The command failed: errors in the program, a test that failed, `nova fmt --check` finding a file to format, or any other error. |
| 2 | The command line is wrong: an unknown command or flag, or an argument missing or extra. |

Four commands differ. `nova fmt` exits 2 on any error, not only a wrong
command line. `nova run`, once the program has started, exits with the
program's own code, and `nova build --ssg` with its server's when the
server fails. `nova lsp` exits 0 after the protocol's `shutdown` and
`exit`, and 1 otherwise. Any other code, such as 101 when `nova` itself
panics, is a bug to report.

## What is not promised

- **Anything `--help` does not show:** the hidden flags (`nova parse
  --dump-tokens` and `--dump-ast`, `nova check --dump-resolution`,
  `--dump-hir` and `--dump-mir`) and any hidden command, which serve
  Nova's own tests.
- **`nova parse`,** a command for debugging, though `--help` lists it:
  its output and flags may change in any release.
- **The words of output meant for people:** diagnostics' messages,
  labels, notes and suggestions, and their order; `nova test`'s report;
  progress lines; the prose of `--help`. A diagnostic's code is promised
  as below. No output is meant for machines yet; the RFC that adds one
  will make its format part of the promise.
- **The Rust crates** (`nova-*` on crates.io), published so that
  `cargo install nova-cli` works; their API changes with every release.
- **N,** the compiler written in Nova in `selfhost/`, which is not
  shipped.
- **What a build generates** beyond item 8: `app.wasm`'s imports and
  exports, the rest of `app.js`, `manifest.json`'s contents, and a
  native build's runtime ABI, LLVM IR, objects and symbols.
- **The playground,** the language server's set of features, the VS Code
  extension, and `nova doc`'s HTML and URLs.
- **Performance:** speed, memory, binary size and compile time.
- **Behaviour the documentation leaves open,** such as an order it does
  not state, a panic's message, or timing.
- **Other `NOVA_` environment variables,** which serve Nova's own tests
  and tools; and anything else this page does not name.

## Error codes

Every diagnostic carries a code, such as `E0042` or `M0003`. A code that
a release has used keeps its meaning and is never given to another
diagnostic. A release may add codes, for new diagnostics; split a code,
giving some of its cases a new code while the old one keeps the rest or
is retired; and retire a code that is no longer emitted, whose entry the
error index keeps, marked retired. Which code a given program gets is not
promised: a fix may give it another code, or none. A warning does not
become an error, except as an exception (below).

## Semantic versioning

From `1.0.0`, every release follows [semantic
versioning](https://semver.org/spec/v2.0.0.html).
- **A patch release** (`1.4.1`) fixes bugs, security flaws and
  documentation, and may make Nova faster. It adds nothing to the
  promise and never raises the minimum Rust version.
- **A minor release** (`1.5.0`) may also add language features that
  break no program, std items, modules, methods and impls, commands,
  flags, `nova.toml` keys, warnings, error codes and format versions; it
  may deprecate, change `nova fmt`'s style, raise the minimum Rust
  version, and introduce a new edition.
- **A major release** (`2.0.0`) is the only release that may break the
  promise outside an edition. None is planned.

**Breaking** means that a program, manifest, lock, index or command line
a 1.x release accepted is refused by a later one, or means something
else. For std: removing or renaming an item, field, variant, method or
impl; changing a signature; adding a private field to a record whose
fields were all public; adding a required method to a public trait;
changing documented behaviour. For the `nova` command: removing or
renaming a command or flag, or changing a default or an exit code's
meaning. **Not breaking:** fixing a bug so that Nova does what its
documentation says; a new warning, since a warning never stops a build; a
new name in std's prelude, since a program's own item of that name hides
it. An addition that can, rarely, change what a name or method call
reaches, such as a new method on a std type that a program also gets from
a trait of its own, counts as an addition, and the CHANGELOG names it.

A new std module that programs `import`, as they import `dom` and `ui`,
reserves its name: a project module or dependency of that name stops
building, so such a module needs an RFC that weighs it. A new keyword
comes only with a new edition.

**Exceptions.** Two kinds of fix may break a program in a minor or patch
release: a **soundness fix**, when Nova accepted a program its rules
refuse (a type error it missed, say), and a **security fix**, when
keeping the old behaviour would leave users exposed. Each is recorded in
the CHANGELOG, with what to change, and in an ADR.

## Editions

`edition = "2026"` is the only edition. Every `nova.toml` names its
edition, and a release refuses one it does not know (M0003). A file
compiled outside a project, with no `nova.toml` (a loose `main.nova`, the
playground), is edition 2026.

A change that would break programs can come only in a new edition, which
a project takes up by changing its `edition`. A new edition is proposed
by an RFC and arrives in a minor release. It may add keywords and
reserved names, change defaults and syntax, and hide deprecated items
from code written in it. It leaves every earlier edition as it was: a
release that knows an edition compiles every earlier one, packages of
different editions build together in one program, and one std serves
them all. When a second edition comes, its RFC also decides which edition
a file without a `nova.toml` gets; the machinery to compile two editions
is built with it.

## Deprecation

A public item, command, flag or `nova.toml` key that is to go is first
deprecated:
- a std item is marked `@deprecated` (which arrives before `1.0.0`) with
  a note saying what to use instead; each use outside its own module
  warns, on every target, and std's documentation and the language
  server show it; a deprecated command, flag or key warns when used;
- the CHANGELOG lists each deprecation under "Deprecated", and each
  removal under "Removed";
- at least two minor releases carry the warning before the release that
  removes the item;
- the removal comes only in a new major version, or in a new edition,
  where code of earlier editions keeps the item.

## Support

Only the latest release is supported. Fixes, security fixes included,
are made on `main` and ship in the next release, a patch or a minor one;
there are no release branches and no backports. Moving up within 1.x is
what the promise makes safe. From `1.0.0`, 0.x releases get no fixes.
std and the runtime are compiled into each program, so a fix to either
reaches a program when it is rebuilt with the fixed `nova`.
[`SECURITY.md`](../SECURITY.md) says how to report a vulnerability.

## The minimum Rust version

Building `nova` from source (`cargo install nova-cli --locked`, or a
checkout) needs Rust 1.78 or newer; the release archives, the install
scripts and programs written in Nova need no Rust.
- The minimum is raised only on the maintainer's decision, recorded in
  an ADR, and only in a minor release, never a patch. The CHANGELOG names
  the new minimum and, when the raise can be planned, the release before
  says it is coming.
- A security advisory that only a newer Rust can fix, in a dependency
  held back for 1.78, can force a raise; the next minor release then
  follows promptly, with it.
- CI's MSRV job checks every pull request with Rust 1.78. A raise
  changes the workspace's `rust-version`, that job, `CONTRIBUTING.md`
  and this page together.

## Before 1.0.0, and changing the promise

Nova is at 0.x, and the promise takes effect at `1.0.0`. Until then a
minor release may break things, each break through an approved design
spec and ADR, which stand in for an RFC
([ADR 0062](adr/0062-phase-6-scope.md), decision 5). From `1.0.0`, a
change that enters or changes the promise starts as an RFC:
[`rfcs/README.md`](rfcs/README.md) says which changes need one and how it
is decided. Smaller additions come as pull requests.

## How the promise is held

Snapshot tests (`crates/nova-cli/tests/stability.rs`) hold std's public
signatures, one snapshot per module, and every command's `--help`, whole:
a pull request that changes either fails until its snapshots are
updated, so the change shows in review. They run now, before `1.0.0`
too. The golden programs, the WebAssembly and browser suites and the
formatter's, manifest's, lock's and index's tests run on Linux, macOS and
Windows on every pull request, and CI's MSRV job builds with Rust 1.78.

Found a break? Open an issue. A vulnerability: see `SECURITY.md`.
````

### 3.2 `docs/rfcs/README.md` (S4, S5)

````markdown
# RFCs

An RFC, a request for comments, proposes a change to what Nova promises
([`../stability.md`](../stability.md)) and records the decision on it.
Each is a file here, `NNNN-short-title.md`, written from
[`template.md`](template.md).

## When an RFC is needed

From `1.0.0`, a change needs an RFC when it enters or changes the
promise, which is hard to take back:
- a breaking change, other than the soundness and security fixes the
  stability page lists as exceptions, which an ADR records;
- a change to the language: syntax, a keyword, what a construct means,
  an attribute;
- a new std module, or a new name in std's prelude;
- a new `nova` command;
- a new `nova.toml` key or table;
- a new format version of `nova.lock` or of the index line;
- a new edition.

Anything else is a pull request, with no RFC: a fix, documentation,
speed, a new function, type, method or impl in an existing std module, a
new flag on an existing command, a new warning or error code, a
deprecation, a change to `nova fmt`'s style. When it changes std's API or
a command's `--help`, the snapshot diff in the pull request is its
record. Raising the minimum Rust version takes an ADR. In doubt, ask in
an issue; the maintainer may ask for an RFC. Before `1.0.0`, each
sub-phase's approved design spec and ADR stand in for an RFC
([ADR 0062](../adr/0062-phase-6-scope.md), decision 5).

## How an RFC goes

1. Talk first, if you like, in an issue (the "Feature Request" template).
2. Copy `template.md` to `NNNN-short-title.md`, `NNNN` being the next
   number taken neither by a file here nor by an open RFC pull request
   (0002 is next), and fill it in, with **Status: Proposed**.
3. Open a pull request titled "RFC NNNN: ...". The discussion happens
   there; revise the file as it goes.
4. The maintainer decides on the pull request, and writes the decision
   and its reasons there and in the RFC's header. A **breaking** RFC stays
   open at least 7 days from the pull request's opening before it can be
   accepted.
5. The pull request is merged with the RFC's new status, whatever the
   decision, so every number and its reasons stay; no number is reused.
6. An accepted RFC is built in later pull requests. An ADR records what
   was built, and the RFC's status becomes **Implemented**, with the
   release that shipped it.

## States

| Status | Meaning |
|---|---|
| Proposed | Open for discussion on its pull request. |
| Accepted | The maintainer accepted it; it may be built. |
| Declined | The maintainer declined it; its header gives the reasons. |
| Withdrawn | Its author withdrew it. |
| Postponed | Not now; a later pull request may propose it again. |
| Implemented | Built and released, in the version its header names. |
| Superseded | Replaced by the later RFC its header names. |

## Who decides

The maintainer, the repository's owner, who is today Nova's only
maintainer. If more maintainers join, this page will say how they decide.

## RFCs 0000 and 0001

- **0000, the language overview,** is Informational and predates this
  process. Its MMTk and Tokio points describe the plan as first written,
  not what was built; the specifications in `nova-spec/` and the ADRs say
  what was.
- **0001, component syntax,** was accepted on 2026-10-17 with ADR 0043,
  before this process, and built in Phase 4.4, released in `0.4.0`.
````

### 3.3 `docs/rfcs/template.md` (S5)

````markdown
# RFC NNNN: Title

- **Status:** Proposed
- **Opened:** YYYY-MM-DD, in pull request #NNN
- **Breaking:** no / yes (a breaking RFC stays open at least 7 days)
- **Decision:** the maintainer's, with its date and reasons, once made
- **Implemented:** the release, and the ADR that records it, once built

## Summary

One paragraph: what changes, and for whom.

## Motivation

What users cannot do, or do badly, today, with examples.

## The design, for users

How it reads and how it is used: Nova examples and, for a command or a
key, the command lines and manifests.

## The design, in detail

Exact enough to build and test: grammar, typing rules, std signatures, a
command's flags and exit codes, a key's values, a format's fields.

## Compatibility

Which part of the stability promise it touches; whether it breaks
anything, and for whom; the edition, if any; what it deprecates, and when
that goes; what the snapshot tests will show.

## Both compilers and both targets

What changes in the Rust `nova` and in N (`selfhost/`), natively and on
WebAssembly, and in the playground.

## Drawbacks

## Alternatives

What else was considered, doing nothing included, and why not.

## Unresolved questions

## Not in this RFC
````

### 3.4 `SECURITY.md` (S3, S11)

At the root, beside the other community files, where GitHub shows it. Its
form link answers only once the user has switched the feature on: the
repository's **Settings**, the sidebar's **Security** section, its
code-security page, **Private vulnerability reporting**, **Enable**
(GitHub's names, which move; the plan's `:496-497`, `:727`).

````markdown
# Security policy

## Supported versions

Only the latest release of Nova gets fixes, security fixes included. They
are made on `main` and ship in the next release; there are no release
branches and no backports. From `1.0.0`, 0.x releases get none.

| Version | Supported |
|---|---|
| The latest release | Yes |
| Any earlier release | No: upgrade to the latest |

std and Nova's runtime are compiled into each program, so a fix to either
reaches a program only when it is rebuilt with the fixed `nova`.

## Reporting a vulnerability

Please do not open a public issue. Report it privately through GitHub:
the repository's **Security** tab, then **Report a vulnerability**
([the form](<repo>/security/advisories/new)).
Only the maintainer sees the report. Please include the version
(`nova --version`), your system, what you did, what happened, and what
an attacker could gain; a small program or command line that shows it
helps most.

## What to expect

Nova has one maintainer, and these are commitments one person can keep:
- an acknowledgement within 7 days;
- an assessment (whether it is a vulnerability, how serious, which
  releases it affects), and news as the fix goes;
- a fix in a release as soon as it is ready;
- coordinated disclosure: the details stay private until the fixed
  release is out, or for up to 90 days from the report, whichever comes
  first, unless we agree on another date; a flaw already being exploited
  may be disclosed sooner;
- credit in the advisory and the CHANGELOG, unless you would rather not
  be named. There is no bug bounty.

## Disclosure

When the fix is released, a GitHub security advisory for the repository
names the affected and fixed versions, with a CVE, requested through
GitHub, when one is warranted; the release's CHANGELOG entry lists it
under "Security"; and the affected versions of the `nova-*` crates may
be yanked on crates.io, which hides them from new resolution and keeps
them for lockfiles that already name them (`docs/releasing.md`). Release
archives and the VS Code extension's published versions stay, so the fix
is always a new version. Packages in Nova's package index cannot be
yanked.

## Scope

In scope: `nova` itself (the compiler, the formatter, the language
server, the package client, the documentation generator and the dev
server); std and the runtime, which every program carries (a flaw in
std's HTTP request parser or JSON reader, for example); the install
scripts and the release archives (the scripts check an archive against
the release's `SHA256SUMS`, which shows it is intact, not who made it);
the VS Code extension; and the playground's sandbox. The Rust crates'
API is outside the stability promise, but a vulnerability in them is in
scope.

Out of scope: bugs in programs written in Nova; packages in the package
index, which their authors maintain; N in `selfhost/`, which is not
shipped; and running a program or its tests, which runs that program's
code by design.

## Audits

No external security audit has been done. Before `1.0.0` the repository
adds its own hardening: a threat model, inventories of `unsafe` code and
of dependencies, fuzzing, and a dependency check in CI. This page will
say when each is in place, and where an audit's report is, if one is
done.
````

### 3.5 `CONTRIBUTING.md`, rewritten

The two-compilers rule as ADR 0056 §16 states it, in a contributor's
words, N's parts as `selfhost/README.md`'s table lists them. Between
"How a change lands" and "Two compilers", today's "Development Setup"
(`:5-14`), "Commit Style" (`:16-18`) and "Code Style" (`:20-26`) stay
word for word, but `:7`, which becomes `1. Install Rust (1.78 or newer;
see below): https://rustup.rs`; "Pull Requests" (`:28-32`) gains one
bullet, shown below.

````markdown
# Contributing to Nova

Thank you for your interest in contributing! This page says who decides,
how a change lands, and the rules that hold Nova together.

## Who decides

Nova has one maintainer, the repository's owner, who reviews and merges
every change and decides what this page leaves open. A decision that
departs from the specifications in `nova-spec/` is recorded as an ADR in
`docs/adr/`. From `1.0.0`, a change to what Nova promises is decided as
an RFC in `docs/rfcs/`.

## How a change lands

- **A fix, a test, documentation or a speed-up:** open a pull request.
- **Something larger:** open an issue first, so its shape is agreed
  before the work.
- **A change to the stability promise**
  ([`docs/stability.md`](docs/stability.md)): from `1.0.0`, an RFC first;
  [`docs/rfcs/README.md`](docs/rfcs/README.md) says which changes need
  one.

The maintainer's own work, and large contributions, are designed before
they are built: a design spec in `docs/superpowers/specs/`, then a plan
in `docs/superpowers/plans/`, each approved by the maintainer; then the
work on a branch, reviewed, as one pull request. Every pull request needs
CI green on Linux, macOS and Windows, and is merged by rebase on the
maintainer's word; nothing merges itself.

## Two compilers

Nova has two compilers. The Rust `nova`, in `crates/`, is the one
released. N, in `selfhost/`, is Nova's compiler written in Nova: it is
not shipped, and the self-hosting differential holds it to the Rust
`nova`, byte for byte. N has the lexer, the parser, the resolver, the
type checker, MIR and the LLVM IR emitter. A change to one of those
parts, a diagnostic's words, order, notes, labels or fixes included,
changes both compilers in the same pull request
(docs/adr/0056-the-self-hosted-type-checker-and-the-full-hir-dump.md
§16). Both type-check std, so a change to std must pass both. The other
parts (the formatter, the language server, the WebAssembly backend, the
package manager, `nova doc`) exist once.

## The stability promise and its snapshots

`docs/stability.md` says what each release keeps working. Snapshot tests
hold two parts of it: std's public signatures, one snapshot per module,
and every command's `--help` (`crates/nova-cli/tests/stability.rs`, the
snapshots in `crates/nova-cli/tests/snapshots/`). A change to either
makes them fail and print the difference. Check that the change is
meant, then update them:

```sh
INSTA_UPDATE=always cargo test -p nova-cli --test stability
```

(in PowerShell, `$env:INSTA_UPDATE = "always"` first), and commit the
changed `.snap` files with the change, so that the review sees them. A
run without the variable leaves the new text in `.snap.new` files beside
the old; they are not committed, and the next passing run removes them.
CI never updates a snapshot.

## The minimum Rust version

`nova` builds with Rust 1.78, which CI's MSRV job checks, so write code
that 1.78 compiles. The minimum is raised only on the maintainer's
decision, as `docs/stability.md` says.

## Pull Requests

- One logical change per PR
- Include tests for new functionality
- Update CHANGELOG.md
- Update the snapshots when std's API or a command's `--help` changes

## Security and conduct

Report a vulnerability privately, as [`SECURITY.md`](SECURITY.md) says,
never in an issue. Everyone taking part follows the
[Code of Conduct](CODE_OF_CONDUCT.md).
````

### 3.6 `CODE_OF_CONDUCT.md` (S12)

The summary and `:5` kept word for word, the contact added.
**`<CONDUCT_CONTACT>`**, in the first sentence under "Reporting", is a
placeholder: the user gives the address, and the commit that writes this
file (§8's commit 5, the documents) is blocked until the user does; the
spec's own commit (1) keeps the placeholder, as every record does.

````markdown
# Code of Conduct

Nova follows the [Contributor Covenant](https://www.contributor-covenant.org/version/2/1/code_of_conduct/)
Code of Conduct v2.1, in its issues, pull requests and reviews, and
wherever someone speaks for the project.

Be respectful, inclusive, and constructive. Harassment of any kind will not be tolerated.

## Reporting

Report behaviour that breaks it to the maintainer, privately, at
<CONDUCT_CONTACT>. Every report is read, answered and kept confidential.
The maintainer decides what follows, as the Covenant's enforcement
guidelines describe: a correction, a warning, a temporary ban or a
permanent one. For content on GitHub itself, GitHub's own reporting is
open to you too. A security vulnerability is not a conduct matter: see
[`SECURITY.md`](SECURITY.md).
````

### 3.7 The links (S14)

Relative links in the repository's files; absolute ones, on `<repo>`,
where a file is read elsewhere (crates.io, GitHub's issue chooser).

**`README.md`:** after "Self-hosting" (`:122-130`), before the `---` at
`:132`, a section 6.8's rewrite keeps:

```markdown
### Stability and contributing

From `1.0.0`, Nova keeps a stability promise: the language, std, the
`nova` command, `nova.toml`, `nova.lock` and the package index's format
change only as [`docs/stability.md`](docs/stability.md) allows, and a
change to the promise starts as an [RFC](docs/rfcs/README.md).
[`CONTRIBUTING.md`](CONTRIBUTING.md) says how a change lands,
[`SECURITY.md`](SECURITY.md) how to report a vulnerability privately,
and [`CODE_OF_CONDUCT.md`](CODE_OF_CONDUCT.md) what everyone taking part
agrees to. [`CHANGELOG.md`](CHANGELOG.md) lists each release's changes.
```

and, after `:186`, a dated note, the bundle's list being approved text:

```markdown
**Amended 2026-11-29 (6.2, ADR 0064):** from `1.0.0`, the commands and
flags `--help` shows are part of Nova's stability promise
(`docs/stability.md`), so their names are no longer flexible; an error
message's wording still is.
```

**`.github/ISSUE_TEMPLATE/config.yml`,** new; blank issues stay allowed,
GitHub's default:

```yaml
blank_issues_enabled: true
contact_links:
  - name: Report a security vulnerability
    url: <repo>/security/advisories/new
    about: Please report it privately, as SECURITY.md says, never in a public issue.
  - name: Propose a change to Nova's stability promise (an RFC)
    url: <repo>/blob/main/docs/rfcs/README.md
    about: From 1.0.0, language changes, new std modules, commands and manifest keys start as an RFC.
```

**`feature_request.md`:** `:21` becomes a comment: `<!-- Does this change
what Nova promises (docs/stability.md)? From 1.0.0, a language change, a
new std module or prelude name, a new command, a new nova.toml key, a new
format version, an edition or any breaking change needs an RFC: see
docs/rfcs/README.md. A function or method in an existing std module, or
a flag on an existing command, can go straight to a pull request. -->`,
wrapped at 72 columns. **`bug_report.md`:** after the front matter
(`:5`), `<!-- A security vulnerability? Please do not open an issue:
report it privately, as SECURITY.md says. -->`; `:29` becomes `- Nova
version (nova --version):`.

**`PULL_REQUEST_TEMPLATE.md`:** before "Phase Gate Criteria" (`:19`),
which stays until Phase 6 closes:

```markdown
## Stability

<!-- See docs/stability.md. Tick what applies. -->

- [ ] Changes nothing the stability promise covers
- [ ] Changes std's public API or a command's `--help`: the snapshots are updated, and the diff is meant
- [ ] Needs an RFC (docs/rfcs/README.md): RFC ____
- [ ] Breaks the promise, or is an exception: recorded in CHANGELOG.md and an ADR
```

**`crates/README.md`:** `:8-11` becomes the first paragraph below, the
second following; both reach crates.io with the next release:

```markdown
Its API is internal to `nova`. It is published only so that `nova` can be
installed from crates.io, and it changes with every release, without
notice: it is outside Nova's
[stability promise](<repo>/blob/main/docs/stability.md),
which covers the language, std and the `nova` command. Every crate of a
release depends on the others at exactly that release's version.

To report a vulnerability, see the repository's
[security policy](<repo>/blob/main/SECURITY.md).
```

**`crates/nova-cli/README.md`** (`nova`'s crates.io page): in "Links"
(`:81-86`), after the repository's line:

```markdown
- [What each release keeps working](<repo>/blob/main/docs/stability.md),
  from `1.0.0`, and [how to report a vulnerability](<repo>/blob/main/SECURITY.md).
```

## 4. The snapshot tests (S13)

### 4.1 `Site::outline`, in `nova-doc`

A new module, `crates/nova-doc/src/outline.rs`, with `mod outline;` and
`pub use outline::Outline;` in `lib.rs`. It reads the private model from
inside the crate, so no model type becomes public:

```rust
/// One page of a site's public API as plain text: what the stability
/// snapshot tests hold (6.2).
pub struct Outline {
    /// The page's title: `std` for std's front page (its builtin
    /// functions and primitive types), else the module's, `std::core`
    /// or `app::util`.
    pub title: String,
    /// The page's public signatures, one a line, in a fixed order, with
    /// no docs.
    pub text: String,
}

impl Site {
    /// Every page's public API, as plain text, sorted by title.
    pub fn outline(&self) -> Vec<Outline>;
}
```

**A signature as text:** the model's HTML (`Item::signature`,
`Member::signature`, `Impl::header`, `BuiltinDoc::signature`), its tags
dropped and the five entities `escape` writes decoded (`&amp;` last), and
each line break with the indentation after it joined: nothing after `(`,
`[`, `<` or `{` or before `)`, `]`, `>` or `}`, a `,` just before a
closing bracket dropped, one space elsewhere. `signature::gap` already
makes every other gap nothing or one space (`signature.rs:174-178`), so
a reformatted declaration reads the same and a string's spaces stay.

**A module's page:** its items sorted by name, then kind; under each, two
spaces in: fields and variants in the site's order; a trait's associated
types, then its methods, each sorted by name; `(private fields)` when
`hidden_fields` holds; the item's impls sorted by header, each header's
methods sorted, four spaces in. Then the module's `other_impls` (an impl
on `[T]`, say), sorted, methods two spaces in. **std's front page:** the
builtins, sorted, then `primitive Bool` and the rest, sorted, each with
its impls. **Left out:** docs, anchors, URLs, the version; a docs-only
change to std changes no outline. About 60 lines with docs, in 1.78's
forms (the MSRV job checks them). The form (not std's real lines):

```text
pub fn read_to_string(path: String) -> Result<String, IoError>
pub record File
  (private fields)
  impl File
    pub fn open(path: String) -> Result<File, IoError>
  impl Read for File
```

### 4.2 `crates/nova-cli/tests/stability.rs`

A new test target, which cargo finds by itself; it uses `nova_doc` (a
dependency), `insta` (a dev-dependency) and the built binary
(`env!("CARGO_BIN_EXE_nova")`, as `dev_tests.rs:66`).

1. **`std_public_signatures_match_their_snapshots`:** `document_std()`
   once, then `site.outline()`; each page's snapshot is named from its
   title, `::` as `_` (`std`, `std_bytes`, ..., `std_ui_html`: 22 at
   `fcab9506`), asserted by `insta::assert_snapshot!` under
   `with_settings!` (`description`: the title; `omit_expression`).
2. **`every_commands_help_matches_its_snapshot`:** `nova --help`, then
   `nova <command> --help` for each command under its "Commands:" (a line
   two spaces in, not three; clap's `help` left out), each run with
   `NO_COLOR=1`, `CLICOLOR_FORCE` removed and `NOVA_HOME` a fresh
   `nova-stability-test-home`, exiting 0 with standard error empty;
   snapshots `help` and `help_<command>` (21 at `fcab9506`). A new
   command gets its snapshot by itself; `help`'s shows it.
3. **`the_usage_line_names_nova`:** `normalise(text, suffix)` reads
   `\r\n` as `\n` and, where a line starts `Usage: nova{suffix} ` (or
   continues the usage, seven spaces then `nova{suffix} `), writes
   `nova`; tested on fixed strings with `".exe"` on every system. Test 2
   passes `std::env::consts::EXE_SUFFIX` and asserts no `nova.exe` left.

**Every failure shown:** tests 1 and 2 run each assertion under
`catch_unwind` (insta prints each difference), collect the names that
failed and fail at the end naming them all. **No stale snapshot:** each
lists `tests/snapshots/stability__std*.snap` (or `__help*`) and fails,
naming the file to delete, on one it did not assert. **Where:** insta's
default, `crates/nova-cli/tests/snapshots/stability__<name>.snap`, each
with insta's short header. **Line endings:** written with `\n`; insta
compares with `\r\n` read as `\n` and trailing whitespace dropped
(`snapshot.rs:753-765` in its 1.48.0 source), as the 16 existing
snapshots pass on Windows; no `.gitattributes` change. **Size:** 150 to
200 lines of test; snapshots about 700 to 1,000 lines for std and 250 to
350 for help (heuristic; the prototype counts).

### 4.3 Updating them, and what fails

insta 1.48.0, read from its source: with `INSTA_UPDATE` unset it updates
nothing where `CI` is set, as GitHub sets it, and fails; elsewhere it
writes `<name>.snap.new` beside the snapshot and fails.
`INSTA_UPDATE=always` (or `1`) rewrites the `.snap` and passes; a passing
assertion removes a stale `.snap.new`; `INSTA_FORCE_PASS=1` lets a
failing assertion pass, which the collection above makes unneeded.
`cargo insta` is neither installed nor needed (§3.5's command).

**What fails (the gate):** in std, an item, field, variant, method or
impl added, removed or renamed, a signature or a constant's value
changed, a record's fields made private, a page added or removed; in the
CLI, a command, flag, argument, default or help text changed, a hidden
flag shown, a command added or removed. **What passes:** std's docs
changed, its items or methods reordered, a declaration reformatted.

## 5. Testing

Test first: each test seen to fail before its code (the unit tests before
`outline.rs`; tests 1 and 2 under `CI=1` before any snapshot exists). No
test touches the internet; fixed temporary names,
`nova-doc-outline-<name>` and `nova-stability-test-home`; 1.78's forms;
no `unwrap()` outside tests; rustdoc on every public item.

1. **The outline's unit tests,** in `outline.rs`: on `sample_site()`, the
   titles sorted (`app`, `app::util`, `std`, `std::core`), `Point`'s field
   then `(private fields)`, the builtin as `fn println(String) -> ()` (an
   entity decoded, a link dropped), `primitive Int`; on packages written
   to a fixed temporary directory, as the model's tests write them: impls
   sorted under their type, a trait impl's header under the trait, a
   signature over three lines read as one, a `///` change leaving the
   outline equal and a parameter's type changed making it differ.
2. **§4.2's three tests,** in the Test job on three systems. **3. The
   existing suites unchanged:** no test edited; counts up by the new ones.

**Mutants,** once in the prototype, each caught, recorded in ADR 0064: a
std function's parameter type changed (`std_strings`); a std function
added; a record's field made private; a `nova build` flag's doc line
changed (`help_build`); a flag added to `nova fmt`; `hide = true` removed
from `--dump-tokens` (`help_parse`); a new subcommand (its missing
snapshot under `CI=1`, and `help`); a snapshot deleted, and a stale one
added; the join rule or the entity decoding broken (test 1); `normalise`
not replacing (test 3). One must pass: a `///` line changed in std.

## 6. CI

No workflow changes (S10: R6 is 6.6's). On the pull request every job of
`ci.yml` runs (no path filter, `:3-6`), as 6.1's 20 did: the new tests in
Test's `cargo test --locked --workspace --all-features --no-fail-fast`
(`:78`) on ubuntu-24.04, windows-latest and macos-latest; Clippy and Fmt
over the new Rust; MSRV checks `outline.rs` on 1.78 (`:525`, not the
tests); the package gate packs `crates/README.md`. `release.yml`'s
pull-request paths (`:15-27`) name none of 6.2's files, so no Release
run; Benchmarks runs on `main` after the merge. Expected: each Test count
up by §5's tests; Selfhost and its lines unchanged.

## 7. The prototype

A local branch from the spec's commit, never pushed. It finds out the
outline's real lines and count, read against std's sources (a sample of
pages, and each page's item count against the site's); the help texts on
Linux; the time both tests add; §5's mutants; 1.78's check of `nova-doc`,
if the local toolchain allows. Windows' and macOS's help texts are first
seen by this pull request's own CI: no CI file changes, so its run tests
all three systems, and a difference beyond `nova.exe` is fixed in the
review's fixes. **No draft pull request** (recommended): it would
measure nothing the real one does not.

## 8. The cut

One pull request, "Phase 6.2: the stability policy, the RFC process, the
MSRV policy and SECURITY.md", test first, merged by rebase on the user's
word: 1. `docs: the Phase 6.2 spec is approved`; 2. `Plan Phase 6.2: the
stability policy, the RFC process, the MSRV policy and SECURITY.md`, with
any dated amendment to this spec; 3. `nova-doc: Site::outline, a page's
public signatures as plain text` (§4.1, §5 test 1); 4. `nova-cli:
snapshot tests of std's signatures and every command's --help` (§4.2,
the snapshots); 5. `docs: the stability promise, the RFC process and
SECURITY.md` (§3, every document and link; it waits for the conduct
contact); 6. `6.2: the review's fixes`; 7. `docs: ADR 0064, the
stability promise, and the notes for 6.2` (§9). About 550 to 650 lines
of documents, 250 to 300 of code and tests, and 1,000 to 1,350 of
generated snapshots: the plan's 600 to 1,000 of prose and 200 to 400 of
tests (`:498-499`), the snapshots outside both.

## 9. Records

- **ADR 0064, `docs/adr/0064-the-stability-promise.md`:** coverage and
  exclusions (confirming ADR 0062 decision 5, with S8's four); the exit
  codes; error codes (S2); semver, "breaking" and the two exceptions;
  editions (S6); deprecation (S7), §1.9's `:102` read as a notice;
  support (S3); the MSRV policy (S9, confirming decision 11); the RFC
  process (S4, S5); the channel (S11); the conduct contact (S12, by
  reference); the outline and snapshots (S13), with the prototype's
  counts and mutants; the links (S14); R6 left to 6.6 (S10). Its
  consequences: 6.3 builds `@deprecated` to the "Deprecation" section;
  6.6 updates `SECURITY.md`'s "Audits" and fixes R6; 6.7a's error index
  keeps retired codes; 6.7b's CLI reference repeats the exit codes; the
  promise takes effect with `1.0.0`.
- **`CHANGELOG.md`'s `[Unreleased]`,** `### Added`, after 6.1's lines:

  ```markdown
  - **Nova's stability promise,** `docs/stability.md`: what each 1.x
    release keeps working from `1.0.0` (the language at edition
    `"2026"`, std, the `nova` command and its exit codes, `nova.toml`,
    `nova.lock`, the index's format), what it does not, and the rules for
    error codes, editions, deprecation, support and the minimum Rust
    version; the RFC process, `docs/rfcs/README.md`; and `SECURITY.md`,
    which asks for vulnerabilities through GitHub's private reporting
    (6.2, ADR 0064).
  ```
- **The plan's 6.2 entry:** a dated note after `:503`, as 6.1's: what
  was written, the snapshot counts, CI's run, the contact given and the
  reporting switched on (or the user's to do); "This plan's `path:line`s
  stay `4fe11d55`'s."
- **The master spec's §1.9:** a dated note after `:102`, not an edit:

  ```markdown
  **Amended 2026-11-29 (branch `claude/loving-archimedes-frtf5q-62`, ADR
  0064):** `docs/stability.md` sets these rules out in full. "Minimum 2
  minor versions before removal" is the notice: at least two minor
  releases carry a deprecation's warning, and the removal comes only in a
  new major version or a new edition, as strict semver requires. Before
  1.0, each sub-phase's approved spec and ADR stand as the RFC (ADR 0062);
  from 1.0, RFCs follow `docs/rfcs/README.md`. `SECURITY.md` joins the
  root files §2 lists.
  ```

Each note (the README's of §3.7 too) and the ADR take the day of the
commit that writes them; the user's decisions stay 2026-11-29. `README.md:245` and `nova-spec/README.md:119`
keep their line; `docs/rfcs/README.md` says the rest.

## 10. Risks

1. **Promising too much:** the exit codes, `fmt`'s style and `dist/` bind
   every later release; the text names each case the code has, and
   "Behaviour the documentation leaves open" keeps the rest free.
2. **Help that differs by system** beyond `nova.exe`: the width is fixed
   and `NO_COLOR` set, but only this pull request's CI shows Windows and
   macOS (§7).
3. **Churn:** 6.3 to 6.5 change the prelude, the handler type and std's
   size; each pull request updates snapshots, which is the point.
4. **What the outline does not hold:** which target has a module
   (`ui::ssr` native-only, `dom` WebAssembly-only: E0092's tests),
   `std/dom` until 6.7a documents it, and behaviour (the suites').
5. **The user's part** (§13): without the contact, commit 5 waits;
   without the switch, `SECURITY.md`'s form does not answer.
6. **One maintainer:** 7 and 90 days are commitments; the text says
   whose. **insta's behaviour** is 1.48.0's, held by `Cargo.lock`.

## 11. Not in 6.2

R6 (6.6, S10); `@deprecated`, its code and a deprecated mark in the
outline (6.3); the error index and the references, an exit-code table
among them (6.7a, 6.7b); `std/dom` on the site and in the snapshots
(6.7a); edition plumbing (the backlog, ADR 0062 decision 2); the threat
model, inventories, dependency check, Dependabot and branch protection
(6.6); the README's rewrite (6.8); release branches, a governance
document, a CLA, CODEOWNERS; any change to the compilers, std, the codes,
a manifest or `Cargo.lock`.

## 12. Decisions

The user's, of 2026-11-29, quoted as given: each option's name in Thai
ends "(แนะนำ)", "recommended"; the text after it says what was chosen.

- **S1** "ผมร่างใน spec คุณอนุมัติ (แนะนำ)": the documents drafted here,
  approved with the spec. **S2** "ความหมายคงเดิม ไม่ reuse (แนะนำ)": a
  released code keeps its meaning, never reused; added, split or retired.
  **S3** "เฉพาะ release ล่าสุด (แนะนำ)": the latest release only, fixes
  from `main` in the next, no release branches. **S4**
  "สิ่งที่เข้า/เปลี่ยนสัญญา (แนะนำ)": an RFC for breaks, language changes,
  new std modules and prelude names, commands, manifest keys, format
  versions, editions; small additions by pull request, the snapshot diff
  their record.
- **S5** "มี 7 วันสำหรับ breaking (แนะนำ)": the next free number after
  0001; Proposed, then Accepted, Declined, Withdrawn or Postponed, then
  Implemented or Superseded; the maintainer decides on the pull request;
  `docs/rfcs/template.md`; a breaking RFC open 7 days. **S6** ""2026"
  เดียว, กฎ edition ไป backlog (แนะนำ)": one edition, loose files at 2026,
  the next by RFC, its plumbing later. **S7** "เตือน + 2 minor + ลบใน
  major/edition (แนะนำ)": a warning at use, two minors' notice, removal
  only in a major or edition.
- **S8,** all four: "fmt: เปลี่ยนสไตล์เฉพาะ minor + แจ้ง (แนะนำ)", "dist/
  และ init() ของ app.js (แนะนำ)", "env var ที่เขียนไว้ใน doc (แนะนำ)",
  "exit code 0/1/2 เขียนใน policy (แนะนำ)": `fmt`'s style in a minor with
  notice; `dist/` and `init({ wasm, print })`; `NOVA_HOME` and
  `NOVA_INDEX`; the exit codes written; `nova parse` and hidden flags
  outside.
- **S9** "ADR ของคุณ ใน minor เท่านั้น (แนะนำ)": 1.78; a raise on the user's
  word, in an ADR, in a minor, never a patch; an advisory means a prompt
  minor. **S10** "6.6 hardening (แนะนำ)": R6 in 6.6, no CI change here.
  **S11** "GitHub private reporting, ตอบ 7 วัน, embargo 90 วัน (แนะนำ)":
  private reporting, switched on by the user; 7 days; up to 90 days'
  embargo. **S12** "email ที่คุณจะให้ภายหลัง (แนะนำ)": an address the user
  gives before the commit; the summary kept.
- **S13** "insta ใน nova-cli + outline จาก nova-doc (แนะนำ)": a `pub fn` in
  `nova-doc`, insta snapshots in `nova-cli`, one per module, every
  `--help` whole, `nova.exe` as `nova`, no manifest or lock change.
  **S14** "README + CONTRIBUTING + templates (แนะนำ)": a README section,
  `CONTRIBUTING.md`, the templates, a `config.yml`, `crates/README.md`.

**Made in this spec, each (recommended, not asked):**

1. The names `docs/stability.md`, `docs/rfcs/template.md`, a root
   `SECURITY.md`, ADR 0064 `the-stability-promise`.
2. The exit codes as the code has them: 0, 1, 2 and four commands that
   differ; 101 named a bug, not promised.
3. "Anything `--help` does not show" as the hidden rule; `nova parse`
   outside though listed; outside too, named by no decision: the language
   server's features, the VS Code extension, `nova doc`'s HTML and URLs,
   the other `NOVA_` variables (the install scripts' among them).
4. "A published package stays installable" in the index's promise; the
   lock's promise backward only.
5. "Breaking" per surface; a warning never becomes an error but as an
   exception; the two exceptions recorded by the CHANGELOG and an ADR.
6. Deprecations, `fmt`'s style and new codes by pull request; the MSRV by
   ADR; RFCs merged whatever the decision, no number reused, the 7 days
   from the pull request's opening.
7. RFCs 0000 and 0001 left as written, the README giving their standing.
8. §1.9's `:102` as a notice of two minor releases before the removing
   one, in a dated note; the README's `:186` in another.
9. `SECURITY.md`'s scope, no bounty, "Audits" for 6.6 to update.
10. `<CONDUCT_CONTACT>` as the placeholder, commit 5 waiting for it;
    GitHub's own reporting named.
11. Links beyond S14: `crates/nova-cli/README.md`, a security line in
    `bug_report.md`; "Phase Gate Criteria" kept until Phase 6 closes;
    blank issues kept.
12. `Site::outline` returning `Vec<Outline>`; the join rule; items,
    methods and impls sorted, fields and variants in their order.
13. The outline computed once, every failure collected, stale snapshots
    caught, the command list read from `nova --help`, `normalise` tested
    everywhere, `NO_COLOR`.
14. `CONTRIBUTING.md`'s commit-style line kept as it is.
15. No draft pull request; seven commits in one pull request.

## 13. Gate

6.2 is done when its pull request is merged by rebase on the user's word,
CI green on it and on `main`'s merged commit, and:
- **the documents are merged and linked from the README:**
  `docs/stability.md`, `docs/rfcs/README.md` and `template.md`,
  `SECURITY.md`, `CONTRIBUTING.md` and `CODE_OF_CONDUCT.md` as §3 has
  them, with §3.7's links;
- **the snapshot tests pass on three systems, and fail on a changed
  signature or flag,** as §5's mutants showed, recorded in ADR 0064;
- the existing suites pass unchanged; fmt, Clippy, MSRV and the package
  gate pass; no workflow, manifest or `Cargo.lock` changed;
- **ADR 0064 and §9's notes are merged;**
- **the user's part is done:** the conduct contact given and in
  `CODE_OF_CONDUCT.md`; private vulnerability reporting switched on, or
  recorded in ADR 0064 and the plan's note as the user's to do before
  `1.0.0`. Then 6.3 waits for the user's word.

## Amendment (2026-11-29)

Dated, with the plan
(`docs/superpowers/plans/2026-11-29-phase-6-2-the-stability-policy.md`),
after the prototype, the main session's rulings on its open items, and the
plan's split, replay and mutants. It is dated 2026-11-29 to match the
plan's name. The prototype's first part and the user's ruling P1, with its
edits, came on 2026-11-29; the prototype's records, its second part's,
early on 2026-11-30; and the main session's rulings (a) to (c), the user's
ruling P2, the split, its replay and the fix passes after the first and
second fact-checks, on 2026-11-30. Where this section and the text above
differ, this section holds; ADR 0064 records each point. It names `main`'s
commits only.

1. **Two approved sentences corrected: the user's ruling P1 of
   2026-11-29,** "แก้ถ้อยคำให้ตรงความจริง (แนะนำ)" ("make the wording
   match the truth", recommended) (§3.1's "How the promise is held",
   §3.5's snapshot section). The prototype found the code contradicting
   two sentences of the approved text, written as approved and then
   corrected, nothing else in them changed:
   - **`docs/stability.md`** (this spec's `:315-317`) said "the
     WebAssembly and browser suites ... run on Linux, macOS and Windows
     on every pull request". The browser suites, Chromium driven by
     `tests/browser/*.mjs`, run only in the Browser job and the
     Playground job's page test, both on `ubuntu-24.04` (`ci.yml`'s
     "Ubuntu only: one browser job suffices"); the WebAssembly suite,
     `wasm_tests` under `NOVA_REQUIRE_NODE=1`, runs in the Test job on
     the three systems. The sentence now reads, its last words as P2 has
     them (item 18): "The golden programs, the WebAssembly suite and the
     formatter's, manifest's, lock's and index's tests run on Linux,
     macOS and Windows on every pull request, the browser suites on
     Linux, and CI's MSRV job checks the workspace with Rust 1.78 (`cargo
     check`)."
   - **`CONTRIBUTING.md`** (this spec's `:609-610`) said of the
     `.snap.new` files "the next passing run removes them". A plain run
     that fails writes `<name>.snap.new`; the `INSTA_UPDATE=always` run
     that follows passes and rewrites the `.snap`, but leaves that
     `.snap.new` behind, and only a later plain passing run removes it,
     so `git add -A` would commit it. The sentence now reads: "they are
     not committed, and an `INSTA_UPDATE=always` run can leave an earlier
     one behind, so delete any `.snap.new` before committing (`git
     status` shows them)." `.snap.new` is not ignored by `.gitignore`.
   §4.3's "a passing assertion removes a stale `.snap.new`" (`:851-852`)
   holds for a plain run only, the same finding.
2. **clap does not wrap help at all** (§2, `:94-97`, "so help wraps at
   100 columns whatever the terminal"). Without its `wrap_help` feature
   clap 4.5.61's `StyledStr::wrap` is an empty function, so a long line
   of help stays one line: 18 lines of the help snapshots pass 100
   columns, the longest 337 (`nova build --help`). What §2 needed holds:
   the text does not depend on the terminal, and `NO_COLOR` turns
   colour off.
3. **`nova run` runs the program in `nova`'s own process** (§2, `:72`,
   "runs the program in its own process"). `nova` compiles it on its
   pipeline thread and runs it, compiled to memory, on its main thread
   (`crates/nova-cli/src/main.rs:151-158`; `Compiled::run`,
   `cmd/run.rs:148-153`). The exit codes promised stand: `exit(3)` gives
   3, and a panic the signal the native build gives (both checked, item
   6).
4. **The figures, against the estimates,** with the split's fixes (items
   12 and 13).
   - **Documents** (§8, "about 550 to 650 lines"): 545 lines added and 8
     removed over 13 files, after P1: `docs/stability.md` 211,
     `docs/rfcs/README.md` 74, `template.md` 46, `SECURITY.md` 76,
     `CONTRIBUTING.md` 105 (32 before), `CODE_OF_CONDUCT.md` 17 (7),
     `config.yml` 8, and the links' edits.
   - **Code and tests** (§8, "250 to 300"): 519 lines: `outline.rs`
     298, of them 163 of code and docs (§4.1, "about 60 lines with
     docs") and 135 of four unit tests; `lib.rs` 2; `stability.rs` 219
     (§4.2, "150 to 200 lines of test"). With the unit tests, 354 lines
     of tests, within the plan's 200 to 400.
   - **Snapshots** (§8, "1,000 to 1,350"; §4.2, "about 700 to 1,000
     lines for std and 250 to 350 for help"): 43 files, 1,106 lines,
     35,101 bytes; std's 22, 785 lines with their four-line headers (697
     of outline: `std` 101, `std::core` 100, `std::http` 81,
     `std::collections` 62, `std::ui::html` 57, down to `std::bytes` and
     `std::test` 3 and `std::fmt` empty); help's 21, 321 lines (237 of
     help). 22 std pages and 21 help pages, as §4.2 counted at
     `fcab9506`.
   - **Time** (§7): the test target 0.17 to 0.28 s, about 0.3 to 0.5 s
     of wall time; alone, test 1 0.35 s, test 2 0.13 s, test 3 under 0.01
     s; the outline's unit tests 0.73 to 1.24 s.
   - **Tests** (§6, "each Test count up by §5's tests"): 7 more, 4 unit
     tests and §4.2's 3: locally 2,860 passed, 1 failed (the IPv6 test)
     and 10 ignored, against 2,853, 1 and 10, in 116 `test result:`
     lines, against 115; `selfhost.rs` 71 and 3, unchanged.
5. **The outline read against std's sources** (§7): on each module's
   page the lines at the left margin are the site's items, one each,
   with `std::collections`' one impl on another type besides; the 21
   modules' sources hold 425 `pub` lines and the outline 425; std's two
   signatures over several lines, `std::crypto`'s `pbkdf2_sha256_verify`
   and `std::http`'s `Server::route`, each read as one line; `std::fmt`
   has no public item, so its snapshot is empty. A temporary probe test
   gave these counts and was removed.
6. **The promises checked against the built `nova`** (§3.1's text,
   recommendation 2): 43 checks, all as written. Exit 0, 1 and 2 in each
   case the table names (unknown commands and flags, missing and extra
   arguments, a bad `--target` value among the 2s); `nova fmt` 2 on a
   missing file, a syntax error in plain, `--check` and `--stdin` use,
   and outside a project; `nova run` passing `exit(3)` and a panic's
   signal as the native build gives them; `nova lsp` 0 after `shutdown`
   and `exit`, 1 on `exit` alone and at the end of input; `NOVA_INDEX`
   naming a local index that serves `add` and `run`, its packages under
   a moved `NOVA_HOME`, and a missing one failing with 1; `dist/`'s six
   entries; `init({ wasm, print })` with `app.wasm` moved away, `print`
   given each write with its descriptor. `build --ssg` passing a failed
   server's code is an existing test's. Beside the 43, checked by hand:
   an unknown edition, `"2027"`, is M0003 and exit 1; the five hidden
   dumps work and no `--help` shows them; the plan's review checked both
   again, with the same results.
7. **The mutants as built** (§5): 22, all as expected, 19 caught and 3
   passing as they must, each with `CI=1` so that insta wrote nothing.
   §5's "a std function's parameter type changed (`std_strings`)" became
   two: `std/test`'s `assert` given an `Int` message, caught by
   `std_test`, and `string_from_chars`' parameter renamed, caught by
   `std_strings`. Added beyond §5: a std function removed and a record's
   fields reordered (`std_process`, caught: fields keep their order),
   `nova doc --open` removed (`help_doc`), `nova init`'s description
   changed (`help` and `help_init`), a stale help snapshot as well as a
   std one, and two more that must pass: two std items reordered, a
   declaration reformatted over five lines. The entity mutant left
   `&gt;` encoded (21 pages, all but the empty `std_fmt`); the sort
   mutant left a page's items unsorted (19 pages). **Test 3** passed
   when first run, `normalise` being written with it; the `normalise`
   mutant shows it failing. Tests 1 and 2 were seen to fail under
   `CI=1` before any snapshot existed, naming all 22 and 21, writing
   nothing.
8. **Decided in the prototype, left open by this spec,** each cheap to
   change:
   - the outline's order: names by byte order, so capitalised types
     come before functions; a tie broken by the kind's word; impls by
     header, then their sorted methods, so two impls with one header
     take no order from the source;
   - `feature_request.md`'s comment wrapped greedily at 72 columns, six
     lines, the longest 71; `bug_report.md`'s comment kept on one line
     of 105 characters, which §3.7 did not wrap;
   - insta 1.48.0 prints "Stopped on the first failure. Run `cargo insta
     test` to run all snapshots." after each failing assertion, though
     the test goes on under `catch_unwind` and `cargo insta` is not
     needed; only its `glob` feature, which the workspace does not
     enable (`Cargo.toml:80`), or silencing its output would stop it,
     so the test's own last message names the command that updates the
     snapshots;
   - every page of the outline ends with a newline, an empty page with
     none (its snapshot ends with its header, item 12).
9. **The records** (§9), as written in the prototype and brought up to
   date by item 15:
   - **ADR 0064** has §9's points in fifteen numbered sections, with the
     prototype's figures and mutants and, after the split, the plan's (§13
     names when each figure was taken), its departures from this spec (the
     split's fixes and P1 and P2 among them) and decisions it left open,
     and the user's part (§15); 72 `path:line` citations, each checked by
     script at the prototype's tip.
   - **`CHANGELOG.md`:** §9's bullet keeps its words and gains one
     sentence, "The promise takes effect at `1.0.0`; until then a minor
     release may still break things, each break through an approved
     design spec and its ADR"; a second bullet under `### Added` for the
     snapshot tests and `Site::outline`; and a `### Changed` bullet for
     `CONTRIBUTING.md`, `CODE_OF_CONDUCT.md` and the links, as 0.4.0's
     entry put README changes under "Changed". `release-notes.sh
     Unreleased` exits 0 and prints it; `0.5.0`'s notes are unchanged.
   - **The master spec's §1.9 note:** §9's text with its first sentence
     reworded, "`docs/stability.md` sets these rules out in full"
     becoming "`docs/stability.md` and ADR 0064 make these rules precise,
     in force from `1.0.0`", and two sentences added: that `edition =
     "2026"` is the only edition and how a new one comes, and the two
     exceptions; and a second dated note under Phase 6's list, after
     6.1's, as 6.0's and 6.1's set the pattern: item 2's freeze has its
     rules.
   - **The plan's note** names no CI run (item 15 (a)): §9's "CI's run"
     is left out.
   - **Each record's day** is the day of the commit that writes it (§9):
     the plan's `redate.sh` sets README's note in the documents' task and
     the ADR's Status and the three notes in the records' task, every
     history date as written.
10. **The user's part, as it stands** (§13): the conduct contact is
    given before execution (the user's word of 2026-11-29,
    "ให้ทีหลัง ก่อน execute (แนะนำ)"): the main session asks for it once,
    before the plan's first task, in the same message as the question of
    how to execute the plan, and writes it to a file the plan names; the
    documents' task fills `<CONDUCT_CONTACT>` from it (item 15 (b));
    private vulnerability reporting is the user's to switch
    on, and the main session asks before the merge whether it is (item 15
    (c)). The records name neither the address nor a state of the switch.
11. **Checked, unchanged:** 1.78's `cargo check --locked --workspace`
    with `-D warnings` clean (54 s in the prototype, 26, 27 and 46 s in
    the replays), `outline.rs` among it; `cargo fmt` and both of CI's clippy
    commands clean, on Rust 1.97 and 1.100.0; no `Cargo.toml`,
    `Cargo.lock` or workflow changed; every link in the documents resolves
    (19 relative, 8 on the repository's `blob/main`).
12. **A line's trailing spaces, and the empty page** (§4.2, "insta
    compares with `\r\n` read as `\n` and trailing whitespace dropped";
    §4.3). insta 1.48.0 trims only the end of a snapshot when it compares
    (its `normalize`), not each line's: clap's blank line of ten spaces
    among `nova check --help`'s possible values stayed inside
    `help_check`'s snapshot, and insta ends the empty page's snapshot,
    `std::fmt`'s, with a blank line. `git apply` reports both, and the
    plan applies each commit as a patch, so the split fixed them:
    `normalise` drops each line's trailing spaces as well (test 3 checks
    it), so that line is empty in the snapshot; and
    `stability__std_fmt.snap` ends with its header, which insta reads as
    the same empty snapshot (it joins the lines after the header) and
    rewrites only when forced to (`INSTA_UPDATE=force`, insta's documented
    form; `INSTA_FORCE_UPDATE=1` is its deprecated one). §4.2's
    `normalise` gains that one rule.
13. **The pages' order was untested** (§5 test 1, "the titles sorted").
    The plan's mutants left `Site::outline`'s pages unsorted and no test
    failed: std's site and the sample site hold their pages in title order
    already, and the stability test asserts each page by its name. The
    first unit test now also reverses the sample site's packages and finds
    the same titles.
14. **The cut** (§8). The plan makes one commit a task, test first: 1,
    `Site::outline` (§8's 3; its tests patch is the unit tests alone,
    failing to build); 2, the snapshot tests (§8's 4; `stability.rs` alone
    fails under `CI=1` before the snapshots, test 3 passing at once, its
    failure shown by mutants); 3, the documents (§8's 5; a script that
    checks them against this spec fails before and passes after, and the
    43 promise checks run); 4, the records (§8's 7). The review's fixes
    (§8's 6) come after the records, so that the review reads them with
    the code, and the records' checks run again after any fix.
15. **The main session's rulings** on the prototype's open items, each
    carried out in the prototype and the plan:
    - **(a) No CI run in the records:** they state the local figures and
      name no CI run of their own pull request, as 6.0's named none of
      theirs; CI's run is in the pull request's body and the plan's
      ledger. The prototype's placeholder and its sentence are gone from
      ADR 0064's §13 and the plan's note, and the plan's records check
      fails on one.
    - **(b) The conduct contact:** the user gives it before execution,
      asked once by the main session before the plan's first task, with
      the question of how to execute the plan; the main session writes it
      to the plan's file, the documents' task
      fills the placeholder from it (stopping if the file is missing or
      empty) and checks that no placeholder is left outside the spec and
      the plan, which name it by design; the records say the contact is
      given, by the user, before the documents' commit.
    - **(c) Private vulnerability reporting:** the records say the user
      switches it on and that `SECURITY.md`'s channel works once it is on,
      not that it is on; before the merge the main session asks the user
      whether it is on and records the answer in the ledger.
16. **The replay** of the plan's tasks, on one Linux machine (Rust 1.97,
    1.100.0 and 1.78, Node 22.23.4), as the plan writes each step: the
    base `2853 1 10` and `selfhost.rs` 71; Task 1's tests failing to build
    (eleven errors, E0425 and E0599), then `2857 1 10`; Task 2's two tests
    failing under `CI=1`, naming 22 and 21 pages and writing nothing, then
    `2860 1 10`; Task 3's check failing (14) before and passing after,
    with a stand-in contact, and 43 promise checks; Task 4's checks
    (`cites` 72, the records' rule, each day); at the last commit the
    suite with `RUST_BACKTRACE=1`, `selfhost.rs`, Rust 1.78 and the lock.
    Tasks 3 and 4 and the last commit were replayed again after the
    first fact-check's fixes, and Task 4 after the second's, which
    changed only the records. The suite's third run makes about 2.4 GB of
    the tests' fixed directories: in the first replay the disk read 6,047
    and then 6,110 MiB right after it, under the plan's floor of 6,451
    MiB, the second though the directories had been removed before the
    suite. So the plan removes them before each run, needs 8,900 MiB free
    before the third, and reads the disk again right after each run; in
    the replay after the first fact-check's fixes, the last to run the
    suite, the lowest reading was 6,992 MiB.
17. **The plan's mutants** (§5): 38 at the last commit, 35 caught, each
    by exactly the tests or checks expected, and 3 passing as they must (a
    std doc comment changed, a declaration reformatted, and the
    prototype's two std items reordered, §4.3's "items reordered"); none
    accepted. Each of the prototype's 22 is among them. Beyond §5's and the
    prototype's: the outline's sort of members, impls,
    builtins, primitive types and pages, a comma before a closing bracket
    kept, and a record's private fields not noted; `normalise` keeping a
    line's trailing spaces; the command list read as empty; and seven of
    the plan's own documents and records checks.
18. **One more word corrected: the user's ruling P2 of 2026-11-30,**
    "แก้เป็น "checks" (แนะนำ)" ("change it to 'checks'", recommended)
    (§3.1's "How the promise is held", this spec's `:317`). The sentence
    item 1 corrects said "and CI's MSRV job builds with Rust 1.78"; the
    MSRV job runs `cargo check --locked --workspace` (`ci.yml:525`), not
    a build. Its last words now read "and CI's MSRV job checks the
    workspace with Rust 1.78 (`cargo check`)." No workflow changes; §3.1's
    "The minimum Rust version" already says the job checks every pull
    request with Rust 1.78.
19. **The plan's review, its findings R1 to R6, and the rulings of
    2026-11-30 on them** (the user's on R1, R2 and R5, the main
    session's on the rest), carried out in the review's fixes on
    2026-12-01, after the records (item 14):
    - **P3 (R2), two cases added to std's list of what breaks:**
      "เพิ่ม 2 กรณีในรายการ (แนะนำ)" ("add two cases to the list",
      recommended) (§3.1's "Semantic versioning", this spec's
      `:217-222`). The list named adding a private field to a record
      whose fields were all public, but not adding a variant to a public
      sum type, which breaks an exhaustive `match`, nor adding a field
      to a record whose fields are all public, which breaks a record
      literal without it; the general definition covers both, but beside
      "A minor release may also add ... std items" the list read as if
      both were allowed. Its middle now reads "adding a private field to
      a record whose fields were all public; adding a variant to a
      public sum type, or a field to a record whose fields are all
      public; adding a required method to a public trait". The snapshots
      already catch both. The edit adds one line: `docs/stability.md`
      has 212, and the documents 546 lines added (item 4's 211 and 545
      are after P1).
    - **R1, the outline's two blind spots, recorded:**
      "บันทึกใน ADR, ปิดใน 6.3 (แนะนำ)" ("record it in the ADR, close it
      in 6.3", recommended) (§10's risk 4). A trait impl's body, its
      associated types (such as `type Item = T`) and its methods, is not
      in the outline, only the impl's header; and a trait method with a
      default body prints as a required one, so removing a default
      passes the snapshot test though it is breaking. ADR 0064's §12
      names both; closing them, in the outline and the snapshots, is
      left to 6.3.
    - **R5, part 1's two slips, in one sentence:**
      "เพิ่ม 1 ประโยคใน ADR §13 (แนะนำ)" ("add one sentence to ADR §13",
      recommended): one test run built with `-p nova-cli`, where the
      rule is `--workspace` only, and one run of the promise checks that
      included `nova login`, which tried to reach GitHub's API and
      failed at the TLS handshake with no request sent; the case was
      then removed. ADR 0064's §13 says so.
    - **R3, R4 and R6:** item 6 now says that the unknown edition and
      the hidden dumps were checked beside the 43, not among them (R3);
      ADR 0064's §15 names the code-security page in the path to private
      vulnerability reporting, as §3.4 does (R4); this section's date
      and its reason stand (R6).
