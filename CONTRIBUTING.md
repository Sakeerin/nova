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

## Development Setup

1. Install Rust (1.78 or newer; see below): https://rustup.rs
2. Clone the repo
3. `cargo build --workspace`
4. `cargo test --workspace`
5. `cargo test --workspace --test selfhost`: the self-hosting
   differential, which `cargo test --workspace` skips (its target says
   `test = false`) and CI runs in a job of its own
   (docs/adr/0055-the-self-hosted-item-collection-and-the-hir-dump.md §15)

## Commit Style

Use conventional commits: `feat:`, `fix:`, `chore:`, `docs:`, `refactor:`, `test:`

## Code Style

- `cargo fmt` and `cargo clippy --all-targets --all-features -- -D warnings` must pass, and
  `cargo clippy --all-features --test selfhost -- -D warnings`, since
  `--all-targets` skips that target; and
  `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps`
- No `unwrap()` outside tests
- Every public item of a library crate has a doc comment, which
  `#![deny(missing_docs)]` at its root requires: one line for a field or
  variant, saying what it holds (ADR 0070)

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
package manager, `nova doc`, and the renderer, with the link it adds to
each diagnostic, which N does not print and the differential does not
read) exist once.

A new code needs its page in `docs/errors/` in the same pull request,
with an example that gives it and a fix that compiles clean; a code no
longer emitted keeps its page, marked retired (ADR 0071).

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
the old; they are not committed, and an `INSTA_UPDATE=always` run can
leave an earlier one behind, so delete any `.snap.new` before committing
(`git status` shows them). CI never updates a snapshot.

## The minimum Rust version

`nova` builds with Rust 1.78, which CI's MSRV job checks, so write code
that 1.78 compiles. The minimum is raised only on the maintainer's
decision, as `docs/stability.md` says.

## Pull Requests

- One logical change per PR
- Include tests for new functionality
- Update CHANGELOG.md
- Update the snapshots when std's API or a command's `--help` changes
- Update `docs/security/unsafe.md` when you add or remove an `unsafe`,
  saying what a new one is for; `crates/nova-cli/tests/security.rs` fails
  until the page matches the code
- Run `.github/scripts/inventory.sh` after changing `Cargo.lock`, with
  every package downloaded (`cargo fetch --locked`), and commit what it
  writes; a licence or a source that `deny.toml` refuses is the
  maintainer's to allow

## Security and conduct

Report a vulnerability privately, as [`SECURITY.md`](SECURITY.md) says,
never in an issue. Everyone taking part follows the
[Code of Conduct](CODE_OF_CONDUCT.md).
