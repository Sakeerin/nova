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
