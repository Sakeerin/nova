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
