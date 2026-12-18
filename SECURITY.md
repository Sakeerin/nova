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
([the form](https://github.com/Sakeerin/nova/security/advisories/new)).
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
the release's `SHA256SUMS`, which shows it is intact, not who made it;
its attestation shows who did, as "Verifying a release" says); the VS
Code extension; and the playground's sandbox. The Rust crates' API is
outside the stability promise, but a vulnerability in them is in scope.

Out of scope: bugs in programs written in Nova; packages in the package
index, which their authors maintain; N in `selfhost/`, which is not
shipped; and running a program or its tests, which runs that program's
code by design.

## Verifying a release

Each file a release publishes, from the first release made after Phase
6.6 on, has a GitHub artifact attestation: a build-provenance statement
that this repository's release workflow
(`.github/workflows/release.yml`), run for the release's tag, made the
file, signed for that run with no key to keep. It covers the four
archives, the VS Code extension, std's documentation, the two install
scripts and `SHA256SUMS`. With the GitHub CLI, for each file:

```sh
gh attestation verify <file> --repo Sakeerin/nova
```

An attestation shows where a file was built, not that its code is sound;
and it covers the release's files, not a `nova` built from crates.io by
`cargo install`. Since `SHA256SUMS` is attested, and the install scripts
check the archive they install against it, an attested `SHA256SUMS`
vouches for the archive the scripts installed. Releases made before
then have no attestation, only `SHA256SUMS`.

## Audits

No external security audit has been done, and none is booked. Before
`1.0.0` the repository has its own hardening, from Phase 6.6 (ADR 0069),
written for an auditor who has the repository and nothing else:
- **a threat model,** `docs/security/threat-model.md`: each surface, what
  defends it and the test or file that holds each defence, and what is
  left;
- **the inventories** of `unsafe` code, `docs/security/unsafe.md`, and of
  dependencies, `docs/security/dependencies.md`, each held to the code
  and to `Cargo.lock` by a test, and `#![forbid(unsafe_code)]` in every
  crate with no `unsafe`;
- **fuzz targets on fixed seeds** in every CI run
  (`crates/nova-cli/tests/fuzz.rs`): the lexer, the parser, `std/json`,
  `std/regex`, `std/http`'s request parser, and its client's URL and
  response-head parsers;
- **a dependency check,** `cargo-deny` with `deny.toml`: licences, sources
  and wildcard requirements on every pull request, where duplicate
  versions are reported; RustSec's advisories daily, on a change to
  `Cargo.lock` or `deny.toml`, and before each release, which they gate;
- **`THIRD-PARTY-NOTICES`** in each release archive: the licences of the
  crates in `nova` and in the runtime every program carries;
- **attestations** for each release's files (above);
- **CI's actions pinned** by their commits, and its token read-only but in
  the jobs that write.

These pages are written for an auditor; if an audit is done, this page
will link its report and say what was done about each finding.
