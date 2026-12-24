# ADR 0064 — The stability promise

## Status

Accepted (2026-11-30). Branch `claude/loving-archimedes-frtf5q-62`
(`docs/superpowers/specs/2026-11-29-phase-6-2-the-stability-policy-design.md`,
which the user approved on 2026-11-29 as drafted, and its plan
`docs/superpowers/plans/2026-11-29-phase-6-2-the-stability-policy.md`),
written as 6.2's prototype was built, from `main` at `fcab9506` (6.1,
#155). It carries out ADR 0062 decisions 5 and 11. There was no draft
pull request, by the spec's own recommendation; the figures here are
local (§13), and name no CI run of this pull request, as 6.0's records
named none of theirs. It names `main`'s commits only.

The user's decisions, each of 2026-11-29 but P2, P3, R1 and R5, of
2026-11-30, quoted in the spec's §12, and P1 to P3, R1 and R5 in its
amendment; each option's name ends "(แนะนำ)", "recommended", and the
words after it say what was chosen:
- **S1** "ผมร่างใน spec คุณอนุมัติ (แนะนำ)": the documents' words
  drafted in the spec, approved with it. **S2** "ความหมายคงเดิม ไม่ reuse
  (แนะนำ)": a released error code keeps its meaning, never reused (§2).
  **S3** "เฉพาะ release ล่าสุด (แนะนำ)": the latest release only (§6).
  **S4** "สิ่งที่เข้า/เปลี่ยนสัญญา (แนะนำ)": an RFC for what enters or
  changes the promise (§8).
- **S5** "มี 7 วันสำหรับ breaking (แนะนำ)": the RFC's mechanics, a
  breaking RFC open at least 7 days (§8). **S6** ""2026" เดียว, กฎ
  edition ไป backlog (แนะนำ)": one edition, its rules on the backlog
  (§4). **S7** "เตือน + 2 minor + ลบใน major/edition (แนะนำ)": a
  warning, two minors' notice, removal only in a major or an edition
  (§5).
- **S8,** all four: "fmt: เปลี่ยนสไตล์เฉพาะ minor + แจ้ง (แนะนำ)", "dist/
  และ init() ของ app.js (แนะนำ)", "env var ที่เขียนไว้ใน doc (แนะนำ)",
  "exit code 0/1/2 เขียนใน policy (แนะนำ)" (§1).
- **S9** "ADR ของคุณ ใน minor เท่านั้น (แนะนำ)": a raise of the minimum
  Rust version on the user's word, in an ADR, in a minor release (§7).
  **S10** "6.6 hardening (แนะนำ)": R6 in 6.6, no CI change in 6.2 (§7).
  **S11** "GitHub private reporting, ตอบ 7 วัน, embargo 90 วัน (แนะนำ)"
  (§9). **S12** "email ที่คุณจะให้ภายหลัง (แนะนำ)": an address the user
  gives (§10).
- **S13** "insta ใน nova-cli + outline จาก nova-doc (แนะนำ)" (§12).
  **S14** "README + CONTRIBUTING + templates (แนะนำ)" (§11).
- **The spec,** "อนุมัติตามร่าง (แนะนำ)", approved as drafted, with the
  recommendations it made itself (§1, §3, §5, §8, §12); **the conduct
  contact,** "ให้ทีหลัง ก่อน execute (แนะนำ)": the address given before
  the documents are committed (§15).
- **P1,** "แก้ถ้อยคำให้ตรงความจริง (แนะนำ)" ("make the wording match the
  truth", recommended): the two approved sentences that the prototype
  found the code contradicting, corrected (§14).
- **P2,** "แก้เป็น "checks" (แนะนำ)" ("change it to 'checks'",
  recommended): the first of them said CI's MSRV job builds with Rust
  1.78, and the job runs `cargo check`, so it says the job checks the
  workspace with Rust 1.78 (§14).
- **P3,** "เพิ่ม 2 กรณีในรายการ (แนะนำ)" ("add two cases to the list",
  recommended): std's list of what breaks, which the plan's review found
  leaving out two cases that break programs, names adding a variant to a
  public sum type, or a field to a record whose fields are all public
  (§3, §14).
- **After the review,** R1, "บันทึกใน ADR, ปิดใน 6.3 (แนะนำ)" ("record
  it in the ADR, close it in 6.3", recommended): the outline's two blind
  spots the review found, recorded (§12) and left to 6.3; and R5,
  "เพิ่ม 1 ประโยคใน ADR §13 (แนะนำ)" ("add one sentence to ADR §13",
  recommended): part 1's two slips (§13).

Part 1 of the prototype wrote the documents from the spec's text, byte
for byte, `Site::outline` and the snapshot tests, checked the promises
against the built `nova` and ran the mutants (§13); part 2 made P1's two
edits and wrote these records. The plan's split fixed and measured the
prototype again on 2026-11-30, and P2's edit came that day (§13, §14).
P3's edit came after the plan's review, with the review's other fixes to
these records (§12 to §15).

## Context

The plan's P6 has the promise cover the language, std, the CLI,
`nova.toml`, `nova.lock` and the index format, but not the hidden flags,
the Rust crates, N or diagnostics' wording, with a written policy, an
RFC process and `SECURITY.md` (`docs/phase-6-plan.md:103-106`); P11
keeps the minimum Rust version at 1.78 with a written policy, a raise
only on the user's word (`:124-125`). ADR 0062 decision 5 has the
promise written in 6.2 and in force from `1.0.0`, and lets a
sub-phase's approved spec and its ADR stand as the RFC until then
(`docs/adr/0062-phase-6-scope.md:146-156`); decision 11 asks the MSRV
policy (`:183-185`); decision 12 asks a new crate, target or CI tool in
its sub-phase's spec (`:186-191`), and 6.2 needs none: `nova-doc` is
already a dependency of `nova-cli` (`crates/nova-cli/Cargo.toml:44`) and
`insta` a dev-dependency (`:74`). The master spec's §1.9
(`nova-spec/00-MASTER-SPEC.md:99-102`) allows breaking changes before
1.0 with an RFC, then asks strict semver, the edition system and
"minimum 2 minor versions before removal".

At `fcab9506` there was no stability page, RFC process, RFC template or
`SECURITY.md`; `CONTRIBUTING.md`, 32 lines, said nothing of who decides,
RFCs or the two compilers; `CODE_OF_CONDUCT.md` named no contact;
nothing held std's signatures or the commands' flags. The edition was
`"2026"`, the only one `nova` knows
(`crates/nova-pm/src/manifest.rs:13-14`); the hidden flags carried
`hide = true` (`crates/nova-cli/src/cmd/parse.rs:37-50`) or were parsed
before clap.

## Decision

### 1. What is promised, and what is not (P6, S8)

From `1.0.0`, what works with one 1.x release keeps working with every
later 1.x release (`docs/stability.md:3-6`). **Promised**
(`docs/stability.md:8-35`), P6's six as ADR 0062 decision 5 has them:
the language at edition `"2026"`; std's public API on both targets,
`std/dom` included, every item, field, variant, method and impl its
documentation shows, with that signature and the behaviour it states;
the `nova` command, its commands, the flags and arguments each
`--help` shows and their defaults; `nova.toml`; `nova.lock` at `version
= 1`, read backward only; the index line (`v = 1`) and the index's
`config.json` (`dl`, `api`), a published package staying installable.
And S8's four: `nova fmt`'s style changing only in a minor release, its
CHANGELOG saying what changed; a WebAssembly build's `dist/` files and
`app.js`'s `init`, with its options `wasm` and `print(fd, text)`;
`NOVA_HOME` and `NOVA_INDEX`; and the exit codes, written down.

**The exit codes** (`:37-50`), as the code has them (the spec's
recommendation): 0 success; 1 failure, errors in the program, a failing
test, `nova fmt --check` finding a file, any other error; 2 a wrong
command line. Four commands differ: `nova fmt` exits 2 on any error
(`crates/nova-cli/src/cmd/fmt.rs:26-28`); `nova run`, once the program
has started, exits with the program's code, and `nova build --ssg` with
its server's when the server fails; `nova lsp` exits 0 after `shutdown`
and `exit`, else 1 (`crates/nova-cli/src/cmd/lsp.rs:4-5`). Any other
code, 101 when `nova` panics among them, is a bug, not promised.

**Not promised** (`docs/stability.md:52-78`), as the spec recommended:
anything `--help` does not show, the hidden flags and any hidden
command; `nova parse`, a debugging command, though `--help` lists it;
the words of output meant for people (diagnostics' messages, labels,
notes and suggestions, `nova test`'s report, progress lines, `--help`'s
prose), a diagnostic's code being promised (§2); the Rust crates,
published so that `cargo install nova-cli` works; N; what a build
generates beyond `dist/`'s files and `init`; the playground, the
language server's features, the VS Code extension and `nova doc`'s HTML
and URLs; performance; behaviour the documentation leaves open; the
other `NOVA_` variables, and anything else the page does not name.

### 2. Error codes (S2)

A code a release has used keeps its meaning and is never given to
another diagnostic; a release may add codes, split one, giving some of
its cases a new code, and retire one no longer emitted, which the error
index keeps, marked retired; which code a given program gets is not
promised; a warning does not become an error except as an exception
(`docs/stability.md:80-89`). A code stays a free string on each
diagnostic (`crates/nova-diagnostics/src/lib.rs:87-94`), allocated by
the spec or ADR that adds it; new codes come by pull request.

### 3. Semantic versioning, "breaking" and the two exceptions

From `1.0.0` every release follows semantic versioning 2.0.0, as ADR
0062 decision 4 has it (`docs/stability.md:91-130`): a
patch release fixes bugs, security flaws and documentation, adds
nothing to the promise and never raises the minimum Rust version; a
minor may add language features that break no program, std items,
commands, flags, `nova.toml` keys, warnings, error codes and format
versions, and may deprecate, change `nova fmt`'s style, raise the
minimum Rust version and introduce an edition; a major is the only
release that may break the promise outside an edition, and none is
planned.

**"Breaking"** is defined for each surface (the spec's recommendation):
a program, manifest, lock, index or command line a 1.x release accepted
being refused by a later one, or meaning something else; for std,
removing or renaming an item, field, variant, method or impl, changing a
signature, adding a private field to a record whose fields were all
public, adding a variant to a public sum type or a field to a record
whose fields are all public (P3, §14), adding a required method to a
public trait, changing documented behaviour; for the command, removing
or renaming a command or flag, or changing a default or an exit code's
meaning. Not breaking: a fix that makes Nova do what its documentation
says; a new warning; a new name in std's prelude, which a program's own
item hides. An addition that can, rarely, change what a name or method
call reaches counts as an addition, and the CHANGELOG names it. A new
std module that programs `import` reserves its name, so it needs an RFC;
a new keyword comes only with a new edition.

**Amended 2026-12-06 (branch `claude/loving-archimedes-frtf5q-64`, ADR
0066):** `docs/stability.md`'s paragraphs on additions and imported
modules changed with `std/regex`, in the words of the 6.4 spec's §3.7.4:
a new public name in a std module that programs `import` counts as an
addition the CHANGELOG names, since a module that imports all of it and
has an item or another import of that name stops building, with E0002,
while one that imports only the names it uses does not; and `regex`
joins `dom` and `ui` among the imported modules, its name reserved, the
spec's §3.1 and ADR 0066 §5 weighing it.

**The exceptions** (`:126-130`): a soundness fix, when Nova accepted a
program its rules refuse, and a security fix, when keeping the old
behaviour would leave users exposed, may break a program in a minor or
patch release; each is recorded in the CHANGELOG, with what to change,
and in an ADR.

### 4. Editions (S6)

`edition = "2026"` is the only edition; every `nova.toml` names its
edition, and a release refuses one it does not know with M0003; a file
compiled outside a project, a loose `main.nova` or the playground, is
edition 2026 (`docs/stability.md:132-148`). A change that would break
programs comes only in a new edition, which a project takes up by
changing its `edition`: proposed by an RFC, arriving in a minor
release, it may add keywords and reserved names, change defaults and
syntax and hide deprecated items from code written in it, and it leaves
every earlier edition as it was, one std serving them all and packages
of different editions building together. The second edition's RFC
decides which edition a loose file gets, and the machinery for two
editions is built with it; edition rules stay on the backlog (ADR 0062
decision 2, `docs/adr/0062-phase-6-scope.md:111-113`).

### 5. Deprecation (S7)

A public item, command, flag or `nova.toml` key that is to go is first
deprecated (`docs/stability.md:150-163`): a std item is marked
`@deprecated` with a note saying what to use instead, each use outside
its own module warns on every target, and std's documentation and the
language server show it; a deprecated command, flag or key warns when
used; the CHANGELOG lists each deprecation under "Deprecated" and each
removal under "Removed"; at least two minor releases carry the warning
before the release that removes the item; and the removal comes only in
a new major version, or in a new edition, where code of earlier
editions keeps the item. §1.9's "minimum 2 minor versions before
removal" (`nova-spec/00-MASTER-SPEC.md:102`) is read as that notice,
since strict semver allows no removal in a minor release; a dated note
under §1.9 says so. A deprecation lands by pull request, with no RFC.
`@deprecated` itself is 6.3's.

**Amended 2026-12-04 (branch `claude/loving-archimedes-frtf5q-63`, ADR
0065):** `@deprecated` is built, in the form `@deprecated("...")`, its
note required: each use outside the item's own module gives the warning
E0106, which quotes the note, on every target, and never inside std; a
misplaced or malformed one is the error E0107; `nova doc` shows
"Deprecated: note", and the language server tags the use and shows the
note on hover. `docs/stability.md`'s bullet names the form and the code.
std deprecates nothing yet.

### 6. Support (S3)

Only the latest release is supported (`docs/stability.md:165-173`,
`SECURITY.md:3-15`): fixes, security fixes included, are made on `main`
and ship in the next release, a patch or a minor one; there are no
release branches and no backports; from `1.0.0`, 0.x releases get no
fixes. std and the runtime are compiled into each program, so a fix to
either reaches a program when it is rebuilt with the fixed `nova`.

### 7. The minimum Rust version (S9, S10)

Building `nova` from source needs Rust 1.78 (`Cargo.toml:13`); the
release archives, the install scripts and programs written in Nova need
no Rust (`docs/stability.md:175-189`). The minimum is raised only on the
maintainer's decision, the user's, recorded in an ADR, and only in a
minor release, never a patch; the CHANGELOG names the new minimum and,
when the raise can be planned, the release before says it is coming. A
security advisory that only a newer Rust can fix, in a dependency held
back for 1.78, can force a raise, and the next minor release then
follows promptly. CI's MSRV job checks every pull request with 1.78
(`.github/workflows/ci.yml:525`); a raise changes the workspace's
`rust-version`, that job, `CONTRIBUTING.md` and the stability page
together. This confirms ADR 0062 decision 11. **R6,** the MSRV job's
cache step under cargo 1.78 (ADR 0063 §14), is 6.6's (S10): 6.2 changes
no workflow.

**Amended 2026-12-18 (branch `claude/loving-archimedes-frtf5q-66`, ADR
0069):** 6.6 fixed it (K15): the MSRV job runs without
`Swatinem/rust-cache`.

### 8. The RFC process (S4, S5)

`docs/rfcs/README.md` and `docs/rfcs/template.md`, the template not
`0000-*`, which is the overview's. **When an RFC is needed**
(`docs/rfcs/README.md:8-30`): from `1.0.0`, for a change that enters or
changes the promise, which is hard to take back: a breaking change
other than the two exceptions; a change to the language; a new std
module or a new name in std's prelude; a new `nova` command; a new
`nova.toml` key or table; a new format version of `nova.lock` or of the
index line; a new edition. Anything else is a pull request, with the
snapshot diff, if any, as its record: a new function, method or impl in
an existing module, a new flag, a new warning or code, a deprecation, a
change to `nova fmt`'s style. Raising the minimum Rust version takes an
ADR; before `1.0.0` the approved spec and ADR stand in for an RFC.

**How an RFC goes** (`:32-48`): the next number taken neither by a file
nor by an open RFC pull request (0002 is next), filled in from the
template with **Status: Proposed**; a pull request titled "RFC NNNN:
..."; the maintainer decides on it and writes the decision and its
reasons there and in the RFC's header; a breaking RFC stays open at
least 7 days from the pull request's opening; the pull request is merged
with the RFC's new status whatever the decision, so no number is reused;
an accepted RFC is built in later pull requests, an ADR records what was
built, and its status becomes **Implemented** with the release. **The
states** (`:50-60`): Proposed; Accepted, Declined, Withdrawn or
Postponed; Implemented or Superseded. **Who decides** (`:62-65`): the
maintainer, the repository's owner, today the only one. RFCs 0000 and
0001 stay as written, the README giving their standing (`:67-74`). The
template's header (`docs/rfcs/template.md:1-7`) holds the status, the
opening pull request, whether it breaks, the decision and the release
that implemented it; its sections ask the design for users and in
detail, compatibility, and both compilers and both targets.

### 9. `SECURITY.md` (S11)

At the root, where GitHub shows it: the supported versions (§6); a
report made privately through GitHub's private vulnerability reporting,
the **Security** tab's **Report a vulnerability**, which only the
maintainer sees, never a public issue (`SECURITY.md:17-25`); an
acknowledgement within 7 days, an assessment and news as the fix goes,
a fix in a release as soon as it is ready, the details private until
the fixed release or up to 90 days from the report unless agreed
otherwise, credit unless the reporter would rather not, no bug bounty
(`:27-39`); disclosure through a GitHub security advisory, with a CVE
when one is warranted, the CHANGELOG's "Security" and yanked crates,
releases and the extension's versions staying (`:41-51`). **In scope**
(`:53-68`): `nova` itself, std and the runtime, the install scripts and
release archives, the VS Code extension and the playground's sandbox,
and the crates, whose API the promise leaves out; out of scope: programs
written in Nova, packages in the index, N, and running a program's own
code. **"Audits"** (`:70-76`): none done; 6.6's hardening named, for
6.6 to update. The form answers only once the user has switched the
feature on (§15).

### 10. The conduct contact (S12)

`CODE_OF_CONDUCT.md` keeps the Contributor Covenant v2.1 and its summary
line word for word, and says where to report: to the maintainer,
privately, at the address the user gave before the documents' commit
(`CODE_OF_CONDUCT.md:9-17`).
Every report is read, answered and kept confidential; the maintainer
decides what follows, as the Covenant's enforcement guidelines describe;
GitHub's own reporting stays open; a vulnerability goes to
`SECURITY.md`. The address appears in `CODE_OF_CONDUCT.md` alone, never
in a record (§15).

### 11. The links (S14)

Relative links in the repository's files, absolute ones on the
repository's URL where a file is read elsewhere, on crates.io or in
GitHub's issue chooser. `README.md` gains "Stability and contributing"
after "Self-hosting" (`README.md:132-141`) and a dated note after "CLI
flag names (within reason)", which from `1.0.0` are no longer flexible
(`:199-202`); `CONTRIBUTING.md` is rewritten (who decides, how a change
lands, two compilers, the snapshots, the minimum Rust version, security
and conduct), its setup, commit and code style kept; a new
`.github/ISSUE_TEMPLATE/config.yml` keeps blank issues and links the
security form and the RFC README (`.github/ISSUE_TEMPLATE/config.yml:1-8`);
the feature request's RFC question becomes a comment
(`.github/ISSUE_TEMPLATE/feature_request.md:21-26`); the bug report gains
a security line (`.github/ISSUE_TEMPLATE/bug_report.md:7`) and asks
`nova --version`; the pull request template gains "Stability" before "Phase
Gate Criteria", which stays until Phase 6 closes
(`.github/PULL_REQUEST_TEMPLATE.md:19-26`); `crates/README.md` says the
crates are outside the promise and where to report a vulnerability
(`crates/README.md:8-16`), and `nova-cli`'s crates.io page links both
(`crates/nova-cli/README.md:83-84`).

### 12. The snapshot tests (S13)

**`Site::outline`** (`crates/nova-doc/src/outline.rs:8-41`, exported by
`crates/nova-doc/src/lib.rs:20`) gives each page of a site's public API
as plain text, sorted by title; it reads the private model inside the
crate, so no model type becomes public. A signature is the model's HTML
with its tags dropped, the five entities `escape` writes decoded,
`&amp;` last, and each line break joined with the indentation after it:
nothing after an opening bracket or before a closing one, a comma just
before a closing bracket dropped, one space elsewhere
(`crates/nova-doc/src/outline.rs:124-162`), so a reformatted declaration
reads the same. A module's page (`:65-91`): its items sorted by name,
then kind; under each, two spaces in, fields and variants in the site's
order, a trait's associated types and then its methods, each sorted,
`(private fields)` when a record hides some, and the item's impls sorted,
their methods two spaces further in; then the module's impls on other
types. std's front page (`:43-63`): the builtins, sorted, then each
primitive type with its impls. Docs, anchors, URLs and the version are
left out, so a docs-only change to std changes no outline. Four unit
tests (`:206-298`) hold the sample site's pages, in title order whatever
order the site holds its packages in, the joining rule, a package's
sorted page, and a `///` change leaving the outline equal where a
parameter's type changes it.

**`crates/nova-cli/tests/stability.rs`,** a new test target:
1. `std_public_signatures_match_their_snapshots` (`:77-93`):
   `document_std()` once, then a snapshot per page, named from its
   title, `::` as `_`.
2. `every_commands_help_matches_its_snapshot` (`:157-178`): `nova
   --help`, then `nova <command> --help` for each command it lists under
   "Commands:" (`:142-155`), each with `NO_COLOR=1`, `CLICOLOR_FORCE`
   removed and a fresh `NOVA_HOME`, `nova-stability-test-home`, exiting
   0 with nothing on standard error (`:119-140`). A new command gets its
   snapshot by itself, and `help`'s shows it.
3. `the_usage_line_names_nova` (`:180-219`): `normalise` (`:95-117`)
   reads `\r\n` as `\n`, drops each line's trailing spaces, and writes
   `nova` for the binary as run, `nova.exe` on Windows, where a line
   starts or continues the usage, tested with `.exe` on every system;
   test 2 asserts no `nova.exe` is left.

Tests 1 and 2 assert through `assert_all` (`:26-75`): each assertion
under `catch_unwind`, so that every difference prints in one run; a
`stability__std*.snap` or `stability__help*.snap` file no page asserted
named for deletion; one failure at the end naming each page and file,
with the command that updates them.

**The 43 snapshots,** in `crates/nova-cli/tests/snapshots/` under
insta's default names, each with insta's short header (the source and a
description): 22 of std's pages, `stability__std.snap` to
`stability__std_ui_ssr.snap`, and 21 of help, `stability__help.snap`
and one per command. They are written with `\n`; insta compares with
`\r\n` read as `\n` and a snapshot's trailing whitespace dropped, as the
lexer's and parser's 16 snapshots pass on Windows' checkout, so
`.gitattributes` is unchanged; spaces at the end of a line inside a
snapshot count, so `normalise` drops them (§14). **Updating them**
(`CONTRIBUTING.md:68-86`): `INSTA_UPDATE=always cargo test -p nova-cli
--test stability`, and the changed `.snap` files committed with the
change. With `INSTA_UPDATE` unset insta writes nothing where `CI` is
set, as GitHub sets it, and fails; elsewhere it writes a `.snap.new`
beside the snapshot and fails.
An update can leave an earlier `.snap.new` behind, which is deleted
before committing (P1, §14). CI never updates a snapshot, and `cargo
insta` is neither installed nor needed.

**What fails** (the gate): in std, an item, field, variant, method or
impl added, removed or renamed, a signature or a constant's value
changed, a record's fields made private or reordered, a page added or
removed; in the CLI, a command, flag, argument, default or help text
changed, a hidden flag shown, a command added or removed. **What
passes:** std's docs changed, its items or methods reordered, a
declaration reformatted. **What the outline does not hold:** which
target has a module, `std/dom` until 6.7a documents it, and behaviour,
which the suites hold; and two blind spots the plan's review found: a
trait impl's body, its associated types (such as `type Item = T`) and
its methods, of which only the impl's header is in the outline; and
whether a trait method has a default body, since one with a default
prints as a required one, so removing a default passes the test though
it is breaking. Closing these two, in the outline and the snapshots, is
left to 6.3.

**Amended 2026-12-04 (branch `claude/loving-archimedes-frtf5q-63`, ADR
0065):** both blind spots are closed. Under a trait impl's header, on
its type's side, the outline lists the impl's associated types, such as
`type Item = T`, then its methods, each sorted, and a provided method's
line ends ` { ... }`; a deprecated item's or member's line starts
`@deprecated `. **What fails** then also holds a trait impl's binding or
method changed, added or removed, a default body added or removed, and
an item deprecated; std's snapshots gained 67 lines and 8 changed.

**Amended 2026-12-23 (branch `claude/loving-archimedes-frtf5q-67b2`, ADR
0072):** the outline holds `std/dom` since 6.7b2, in
`stability__std_dom.snap`; which target has a module it still does not
hold.

### 13. The figures

Each figure was taken at one of three times, which its row names, or
its paragraph below the table. **In part 1** of the prototype, on
2026-11-29, on one Linux machine: Rust 1.97 and 1.78, Node 22.23.4,
`insta` 1.48.0 and clap 4.5.61 as `Cargo.lock` holds them. **After
P1:** the documents with P1's two edits, made in part 2 that day; P2's
edit, on 2026-11-30, changed none of their counts; P3's, after the
plan's review, adds one line to `docs/stability.md` (212) and so to the
documents' lines added (546). **After the split:** the plan's split
fixed the prototype (§14) and replayed it on 2026-11-30, on the same
machine, with Rust 1.100.0 too. The two paragraphs that name no time,
the outline against std's sources and the promise checks, are part 1's.

| Measure | Figure |
|---|---|
| The documents, after P1 | `docs/stability.md` 211 lines; `docs/rfcs/README.md` 74; `docs/rfcs/template.md` 46; `SECURITY.md` 76; `CONTRIBUTING.md` 105, from 32; `CODE_OF_CONDUCT.md` 17, from 7; `config.yml` 8 |
| The documents and links, after P1 | 13 files, 545 lines added and 8 removed |
| The code and tests, after the split | `outline.rs` 298 lines, 163 of code and docs and 135 of unit tests (130 in part 1, before the split's check, §14); `nova-doc`'s `lib.rs` 2; `stability.rs` 219 (207 in part 1, before the split's fix, §14) |
| std's outline, lines per page, in part 1, the same after the split | `std` 101 (5 builtins, 7 primitive types and their impls); `std::core` 100; `std::http` 81; `std::collections` 62; `std::ui::html` 57; `std::io` 36; `std::fs` and `std::ui` 31; `std::sync` 29; `std::log` 27; `std::json` 24; `std::time` 22; `std::ui::ssr` 18; `std::crypto` 16; `std::net` 15; `std::strings` and `std::ui::router` 12; `std::process` 10; `std::task` 7; `std::bytes` and `std::test` 3; `std::fmt` none: 22 pages, 697 lines |
| The snapshots, after the split | 43 files, 1,106 lines, 35,101 bytes, with the split's fix: std's 22, 785 lines with their four-line headers; help's 21, 321 lines (237 of help) |
| Help lines past 100 columns, in part 1, the same after the split | 18, the longest 337 (`nova build --help`) |
| The tests' times, in part 1 | the target 0.27 to 0.28 s (about 0.5 s of wall time); alone, test 1 0.35 s, test 2 0.13 s, test 3 under 0.01 s; the outline's four unit tests 1.24 s |
| The promise checks, in part 1 and again after the split | 43 of 43, the unknown edition and the five hidden dumps not among them (below) |
| The mutants, in part 1 and after the split | part 1's 22: 19 caught, 3 passing as they must; after the split, the plan's 38: 35 caught, 3 passing as they must |

**The outline against std's sources:** on each module's page the lines
at the left margin are the site's items, one each, with
`std::collections`' one impl on another type besides; the 21 modules'
sources hold 425 `pub` lines and the outline 425; std's two signatures
over several lines, `std::crypto`'s `pbkdf2_sha256_verify` and
`std::http`'s `Server::route`, each read as one line.

**The 43 promise checks,** against the built `nova`, in a directory of
their own: exit 0 from `check`, `run`, `fmt`, `fmt --check` on a
formatted file and `--version`; exit 1 from errors in the program under
`check`, `run`, `build`, `build --target wasm` and `parse --check`, a
failing test, `fmt --check` finding a file, a missing file, `add`
outside a project, `new` on an existing directory and `doc` outside a
project; exit 2 from an unknown command, three unknown flags, three
missing arguments, two extra ones and a bad `--target` value; `fmt` 2 on
a missing file, a syntax error under plain, `--check` and `--stdin`
use, and no project; `nova run` passing `exit(3)`'s 3, and a panic's
signal, each as the native build gives it; `nova lsp` 0 after `shutdown`
and `exit`, 1 on `exit` alone and 1 at the end of input; a local index
named by `NOVA_INDEX` serving `add` and `run`, its packages under a
moved `NOVA_HOME`, and a missing one failing with 1; `dist/` holding
`app.js`, `app.wasm`, `assets/`, `index.html`, `manifest.json` and
`package.json`; `init({ wasm, print })` running with `app.wasm` moved
away and handing `print` each write with its descriptor. A failing
server under `build --ssg` passing its code is an existing test's.
Beside the 43, checked by hand: an unknown edition, `"2027"`, gives
M0003 and exit 1; the five hidden dumps work and no `--help` shows them;
the plan's review checked both again, before its fixes, with the same
results.

**Part 1's mutants,** each run with `CI=1`, so that insta wrote nothing, and
the tree restored after each: a std parameter's type changed (`std/test`'s
`assert`, caught by `std_test`) and a parameter renamed (`std_strings`);
a std function added, a function removed, a record's field made private
and its fields reordered (`std_process`); a `nova build` flag's doc line
changed (`help_build`); a flag added to `nova fmt` (`help_fmt`);
`nova doc --open` removed (`help_doc`); `--dump-tokens` shown (`help_parse`);
`nova init`'s description changed (`help` and `help_init`); a new
command (`help`, and its missing snapshot under `CI=1`); a snapshot
deleted (`std_json`); a stale std and a stale help snapshot added, each
named for deletion; the join rule broken (`std_crypto` and `std_http`);
`&gt;` left encoded (21 pages, all but the empty `std_fmt`); a page's
items left unsorted (19 pages); `normalise` not replacing (test 3). Passing
as they must: a std doc comment changed, two std items reordered, a
declaration reformatted over five lines. A std mutant took about 10 s
(std's crate rebuilt), a command's about 3 s.

**The plan's mutants,** after the split, on 2026-11-30, at its last
commit, each one edit (or two in one file) or one snapshot file added
or deleted, the tree restored after each: 38. 35 were caught, each by
exactly the tests or checks expected: ten in `Site::outline` (its sorts
of items, of members' and impls' methods, of impls, builtins, primitive
types and pages, its joining, a comma kept before a closing bracket,
`&gt;` left encoded and a record's private fields not noted); six in
std's signatures; six in the commands' help; three in the test's own
checks (`normalise`'s two rules and the command list); three in the
snapshot files (one missing, a stale std one and a stale help one); and
seven in the documents and records, which the plan's own checks hold.
Three pass, as they must: a std doc comment changed, since the outline
leaves docs out; two std items reordered, since a page sorts its items;
and a declaration reformatted over five lines, since the outline joins
its line breaks.

**Verification,** at part 1's tip: `cargo fmt` and both of CI's clippy
commands clean; the full suite, Node required, 2,860 passed, 1 failed
(the IPv6 test, no IPv6 on this machine) and 10 ignored, 2,853 before and
the 7 new tests; `selfhost.rs` 71 passed, 3 ignored; 1.78's
`cargo check --locked --workspace` with `-D warnings` clean in 54 s; no
`Cargo.toml` or `Cargo.lock` changed.

**Part 1's two slips:** one test run was built with `-p nova-cli`, where
the rule is `--workspace` only; and one run of the promise checks
included `nova login`, which tried to reach GitHub's API and failed at
the TLS handshake with no request sent, and that case was then removed.

### 14. Departures from the spec, and decisions it does not settle

**From the spec,** each recorded in its dated amendment:
- **P1's two sentences,** by the user's ruling. `docs/stability.md`
  said the WebAssembly and browser suites run on Linux, macOS and
  Windows; the browser suites, Chromium driven by `tests/browser/`, run
  only in the Browser and Playground jobs, on Ubuntu
  (`.github/workflows/ci.yml:281-286`, `:375-377`), so it now says the
  WebAssembly suite runs on the three systems and the browser suites on
  Linux (`docs/stability.md:207-210`). `CONTRIBUTING.md` said the next
  passing run removes the `.snap.new` files; an `INSTA_UPDATE=always`
  run passes and leaves an earlier one, which only a later plain passing
  run removes, so it now says to delete any before committing,
  `git status` showing them (`CONTRIBUTING.md:83-86`).
- **P2's word,** by the user's ruling of 2026-11-30: the same paragraph
  of `docs/stability.md` said CI's MSRV job builds with Rust 1.78; the
  job runs `cargo check --locked --workspace` (§7), so the paragraph's
  last line now says the job checks the workspace with Rust 1.78
  (`cargo check`). No workflow changed.
- **P3's two cases,** by the user's ruling of the same day, after the
  plan's review: `docs/stability.md`'s list of what breaks std left out
  adding a variant to a public sum type, which breaks an exhaustive
  `match`, and adding a field to a record whose fields are all public,
  which breaks a record literal without it; the general definition
  covered both, but beside a minor release's "std items" the list read
  as if both were allowed. It now names them, after the private field;
  the snapshots catch both.
- **clap does not wrap help at all** (the spec's §2 had it wrap at 100
  columns): without its `wrap_help` feature, clap 4.5.61's wrapping
  does nothing, so 18 snapshot lines pass 100 columns, the longest 337.
  The text is still the same in any terminal, which is what the
  snapshots need.
- **`nova run` runs the program in `nova`'s own process** (the spec's §2
  had it in a process of its own): `nova` compiles it on the pipeline's
  thread and runs it, compiled to memory, on its main thread
  (`crates/nova-cli/src/main.rs:151-158`,
  `crates/nova-cli/src/cmd/run.rs:148-153`). The promise is unchanged:
  the program's own exit code is `nova`'s, as §13's checks showed.
- **The figures against the estimates:** documents 545 lines, 546 with
  P3's (550 to 650); code and tests 519 (250 to 300), `outline.rs`'s
  code and docs 163 lines ("about 60") and its tests 135; `stability.rs`
  219 (150 to 200); snapshots 1,106 lines (1,000 to 1,350), std's 785
  (700 to 1,000) and help's 321 (250 to 350), each with the split's fix
  (below).
- **Two mutants as built:** the spec's parameter type changed in
  `std_strings` became a type changed in `std/test` and a parameter
  renamed in `std/strings`, each caught; test 3 passed when first run,
  `normalise` being written with it, and the `normalise` mutant shows it
  failing.
- **A line's trailing spaces, and the empty page** (the spec's §4.2 had
  insta drop trailing whitespace): insta 1.48.0 trims only the end of a
  snapshot, so clap's blank line of ten spaces among `nova check
  --help`'s possible values stayed inside `help_check`'s snapshot; and
  insta ends the empty page's snapshot, `std::fmt`'s, with a blank line.
  `git apply` reports both, and the plan applies each commit as a patch,
  so the plan's split fixed them: `normalise` drops each line's
  trailing spaces, which test 3 checks, so that line is empty in the
  snapshot; and `stability__std_fmt.snap` ends with its header, which
  insta reads as the same empty snapshot and rewrites only when forced
  to.
- **The pages' order, held** (§5's first unit test has the titles
  sorted): the plan's mutants found that `Site::outline` leaving its
  pages unsorted failed no test, std's site and the sample site holding
  their pages in title order already; the unit test now also reverses
  the sample site's packages and finds the same titles.

**Decisions the spec does not settle,** each cheap to change:
- **The sort order:** names by byte order, so capitalised types come
  before functions; a tie broken by the kind's word; impls by header,
  then their sorted methods, so two impls with one header are in no
  order of the source's.
- **The templates' wrapping:** `feature_request.md`'s comment wrapped
  greedily at 72 columns, six lines, the longest 71; `bug_report.md`'s
  kept on one line of 105 characters, which the spec did not wrap.
- **insta's message:** after each failing assertion insta 1.48.0 prints
  "Stopped on the first failure. Run `cargo insta test` to run all
  snapshots.", though the test goes on and `cargo insta` is not needed;
  only its `glob` feature, which the workspace does not enable
  (`Cargo.toml:80`), or silencing its output would stop it. The test's
  own message names the right command
  (`crates/nova-cli/tests/stability.rs:67-74`).

### 15. The user's part

- **The conduct contact:** the user gave it before the documents'
  commit; it is in `CODE_OF_CONDUCT.md`, in the first sentence under
  "Reporting" (`CODE_OF_CONDUCT.md:11-12`), and in no record.
- **Private vulnerability reporting:** the user switches it on, before
  `1.0.0`, in the repository's **Settings**, the sidebar's **Security**
  section, its code-security page, **Private vulnerability reporting**,
  **Enable**; `SECURITY.md`'s channel, its form, works once it is on.

## Consequences

- **The promise takes effect with `1.0.0`.** Until then a minor release
  may break things, each break through an approved spec and its ADR
  (ADR 0062 decision 5); the snapshot tests run from now.
- **A pull request that changes std's public API or a command's
  `--help` updates its snapshots,** and the diff shows in review; 6.3 to
  6.5 will, as they change the prelude, the handler type and std's size.
- **6.3 builds `@deprecated`** to §5: a warning at each use outside the
  item's module on every target, shown by `nova doc` and the language
  server, with its code, and a deprecated mark in the outline.
- **6.6** updates `SECURITY.md`'s "Audits" as each part of the hardening
  lands, and fixes R6.
  **Amended 2026-12-18 (branch `claude/loving-archimedes-frtf5q-66`, ADR
  0069):** 6.6 lands as one pull request, so "Audits" was
  rewritten once, with all of it: no external audit, the hardening and
  its pages in `docs/security/`; and R6 is fixed (K15).
- **6.7a's error index** keeps retired codes, marked retired, and puts
  `std/dom` on the site and in the snapshots; **6.7b's CLI reference**
  repeats the exit codes.
  **Amended 2026-12-22 (branch `claude/loving-archimedes-frtf5q-67b`, ADR
  0071):** 6.7 is four pull requests (ADR 0070, ADR 0071). The error index
  is 6.7b's and is done: `docs/errors/`, a page per code, E0088's kept
  and marked retired, as §2's rule asks. `std/dom` on the site and in the
  snapshots is 6.7b2's; the CLI reference is 6.7c's.
  **Amended 2026-12-23 (branch `claude/loving-archimedes-frtf5q-67b2`, ADR
  0072):** `std/dom` on the site and in the snapshots is done, by 6.7b2:
  its page, from a WASM analysis of std, and `stability__std_dom.snap`.
- **A raise of the minimum Rust version** is an ADR and a minor release
  (§7); an RFC, from `1.0.0`, takes the number 0002 or the next free one.

## References

- Spec: `docs/superpowers/specs/2026-11-29-phase-6-2-the-stability-policy-design.md`,
  and its plan, `docs/superpowers/plans/2026-11-29-phase-6-2-the-stability-policy.md`
- `docs/phase-6-plan.md` §1's P6 and P11, §3 decisions 1, 4 and 10, and
  §4's 6.2
- ADRs 0062 (Phase 6's scope: decisions 2, 4, 5, 11 and 12), 0063 (the
  playground; R6 in §14) and 0056 (§16, the two compilers)
- `nova-spec/00-MASTER-SPEC.md` §1.9
- `docs/stability.md`; `docs/rfcs/README.md` and `template.md`;
  `SECURITY.md`; `CONTRIBUTING.md`; `CODE_OF_CONDUCT.md`;
  `.github/ISSUE_TEMPLATE/config.yml`
- `crates/nova-doc/src/outline.rs`; `crates/nova-cli/tests/stability.rs`
  and `crates/nova-cli/tests/snapshots/stability__*.snap`
