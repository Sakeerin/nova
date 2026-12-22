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
  labels, notes and suggestions, and their order; the link to the error
  index each diagnostic ends with; `nova test`'s report;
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

The error index, `docs/errors/`, has a page per code, a retired code's
kept and marked retired.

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
fields were all public; adding a variant to a public sum type, or a field
to a record whose fields are all public; adding a required method to a
public trait; changing documented behaviour. For the `nova` command:
removing or renaming a command or flag, or changing a default or an exit
code's meaning. **Not breaking:** fixing a bug so that Nova does what its
documentation says; a new warning, since a warning never stops a build; a
new name in std's prelude, since a program's own item of that name hides
it. An addition that can, rarely, change what a name or method call
reaches, such as a new method on a std type that a program also gets from
a trait of its own, counts as an addition, and the CHANGELOG names it.
So does a new public name in a std module that programs `import`: a
module that imports all of it (`import regex`) and has an item or
another import of that name stops building, with E0002, while a module
that imports only the names it uses (`import regex::{Regex}`) is not
affected, and std's documentation shows that form first.

A new std module that programs `import`, as they import `dom`, `ui` and
`regex`, reserves its name: a project module or dependency of that name
stops building, so such a module needs an RFC that weighs it. A new
keyword comes only with a new edition.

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
- a std item is marked `@deprecated("...")` with a note saying what to
  use instead; each use outside its own module gives the warning E0106,
  which quotes the note, on every target, and std's documentation and
  the language server show it; a deprecated command, flag or key warns
  when used;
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
too. The golden programs, the WebAssembly suite and the formatter's,
manifest's, lock's and index's tests run on Linux, macOS and Windows on
every pull request, the browser suites on Linux, and CI's MSRV job
checks the workspace with Rust 1.78 (`cargo check`).

Found a break? Open an issue. A vulnerability: see `SECURITY.md`.
