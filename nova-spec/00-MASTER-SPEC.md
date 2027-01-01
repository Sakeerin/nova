# Nova — Master Specification

> **Audience:** Claude Code (or any AI coding agent / engineer) executing the build.
> **Mode:** All decisions are FINAL. No questions back to user. Execute in order.
> **Last updated:** 2026

---

## 0. Project Identity (FINAL)

| Field | Value |
|---|---|
| Language name | **Nova** |
| File extension | `.nova` |
| CLI binary | `nova` |
| Package manager | `nova` (subcommand) |
| Registry domain | `registry.novalang.dev` (placeholder, can change) |
| GitHub org | `novalang` (placeholder) |
| Primary repo | `novalang/nova` |
| License | **MIT OR Apache-2.0** dual license |
| Bootstrap language | **Rust** (edition 2021, MSRV 1.78) |
| Self-hosting target | Phase 5 (~month 42) |

**Amended 2026-10-09 (branch `phase-3-3b-index-publishing`):** Phase 3 has
no registry domain. The package index is the GitHub repository
`Sakeerin/nova-index`, read over HTTPS
(`docs/adr/0026-phase-3-scope.md`, `docs/adr/0031-package-index-and-publishing.md`).

If "Nova" is taken when you check the registry, fall back to: `Nyx`, `Lumen`, `Vela`, `Astra` — in that order.

---

## 1. Locked Technical Decisions

These are NOT up for debate. If a tradeoff appears mid-implementation, prefer the choice listed here.

### 1.1 Compilation
- **Backend (server):** Native AOT via LLVM (release) + Cranelift (debug, fast iteration)
- **Frontend (browser):** WebAssembly (WASM) + auto-generated JS shim
- **No JIT.** No interpreter beyond REPL eval.
- **No Virtual Machine.** No bytecode distribution format.

### 1.2 Memory
- **Default:** Tracing GC (mark-and-sweep, generational later)
- **GC implementation v0:** wrap MMTk (modular GC framework in Rust). Fall back to bdwgc if MMTk integration too heavy in Phase 1.
- **Future:** opt-in ownership annotations in v2.0 (`@own`, `@borrow`) — NOT in v1.0
- **No raw pointers in safe code.** `unsafe` block required.

### 1.3 Type System
- **Static, sound, with type inference** (Hindley-Milner + extensions)
- **Generics:** monomorphization (like Rust/C++)
- **Sum types (algebraic data types):** first-class
- **Traits:** Rust-style, no inheritance, no implicit conversions
- **Null safety:** `Option<T>`. There is no `null` keyword.
- **Error handling:** `Result<T, E>` + `?` operator. **No exceptions.** `panic!` for unrecoverable only.

### 1.4 Concurrency
- **async/await** as the default concurrency model
- **Lightweight tasks** scheduled on a work-stealing thread pool (Tokio model)
- **Channels** for message passing (`std/sync/channel`)
- **Structured concurrency**: every spawned task has a parent, cancellation propagates

### 1.5 Syntax Family
- **TypeScript / Swift inspired** — curly braces, expression-oriented
- **Significant whitespace: NO** (curly braces win every time)
- **Semicolons: optional** (newline terminates statement; semicolons allowed for one-liners)
  **Amended 2026-10-26 (branch `claude/loving-archimedes-frtf5q-50`):** the
  parser now implements "newline terminates statement" by the newline rule
  of the 5.0 spec
  (`docs/superpowers/specs/2026-10-26-phase-5-0-the-language-and-std-a-compiler-needs-design.md`
  §3.5): in a block, a line break ends an expression before a `(`, a `[`
  or a binary `-`, and a `return` or `break` at the end of a line takes no
  value; every other operator, and `.`, continue the line before.
  `11-PARSER.md` §2 and §6 have the details.
- **String interpolation:** `"Hello, ${name}"` (TS-style)
- **Comments:** `//` line, `/* */` block, `///` doc

### 1.6 Module System
- **File path == module path** (Go/Rust hybrid)
- **`pub` keyword** for visibility
- **No circular imports** (compiler-enforced)
- **One package per `nova.toml`**

### 1.7 Tooling
- **Single binary `nova`** dispatches all subcommands (no plugins in v1)
- **Formatter is opinionated** (no config, like gofmt)
- **LSP built-in:** `nova lsp`
- **No third-party build tools.** `nova build` is the only path.

### 1.8 Frontend
- **Reactivity model:** signals (SolidJS-style), NOT virtual DOM
- **SSR/SSG:** built-in flags on `nova build`
- **Bundler:** built-in (`nova bundle`)
- **HMR:** built-in (`nova dev`)
  **Amended 2026-10-18 (branch `claude/loving-archimedes-frtf5q-45`):**
  `nova dev` reloads the page on a change, live reload with no HMR, by the
  user's decision of 2026-10-14 (ADRs 0038 and 0044).

### 1.9 Versioning & Stability
- **Pre-1.0:** breaking changes allowed in minor versions, RFC required
- **Post-1.0:** semver strict, edition system (`edition = "2026"`) for opt-in breaking
- **Deprecation:** minimum 2 minor versions before removal

**Amended 2026-11-30 (branch `claude/loving-archimedes-frtf5q-62`, ADR
0064):** `docs/stability.md` and ADR 0064 make these rules precise, in
force from `1.0.0`. "Minimum 2 minor versions before removal" is the
notice: at least two minor releases carry a deprecation's warning, and
the removal comes only in a new major version or a new edition, as
strict semver requires. `edition = "2026"` is the only edition; a new
one is proposed by an RFC, arrives in a minor release and leaves every
earlier edition as it was. Two kinds of fix may break a program in a
minor or patch release, a soundness fix and a security fix, each
recorded in the CHANGELOG and an ADR. Before 1.0, each sub-phase's
approved spec and ADR stand as the RFC (ADR 0062); from 1.0, RFCs follow
`docs/rfcs/README.md`. `SECURITY.md` joins the root files §2 lists.

---

## 2. Folder Structure (FINAL)

Create exactly this layout:

```
nova/
├── README.md
├── LICENSE-MIT
├── LICENSE-APACHE
├── CONTRIBUTING.md
├── CODE_OF_CONDUCT.md
├── ARCHITECTURE.md
├── Cargo.toml                    # workspace root
├── rust-toolchain.toml           # pin Rust version
├── .github/
│   ├── workflows/
│   │   ├── ci.yml
│   │   ├── release.yml
│   │   └── benchmarks.yml
│   ├── ISSUE_TEMPLATE/
│   └── PULL_REQUEST_TEMPLATE.md
├── crates/
│   ├── nova-cli/                 # `nova` binary entry point
│   ├── nova-driver/              # orchestrates compile pipeline
│   ├── nova-lexer/
│   ├── nova-parser/
│   ├── nova-ast/
│   ├── nova-resolver/            # name resolution
│   ├── nova-typeck/              # type checker
│   ├── nova-hir/                 # high-level IR
│   ├── nova-mir/                 # mid-level IR
│   ├── nova-codegen-llvm/
│   ├── nova-codegen-cranelift/
│   ├── nova-codegen-wasm/
│   ├── nova-runtime/             # GC + async runtime (Rust, linked into binaries)
│   ├── nova-fmt/                 # formatter
│   ├── nova-lsp/                 # LSP server
│   ├── nova-test/                # test runner
│   ├── nova-pm/                  # package manager
│   ├── nova-bundler/             # frontend bundler
│   ├── nova-doc/                 # doc generator
│   └── nova-diagnostics/         # error reporting (shared)
├── std/                          # stdlib written in Nova
│   ├── core/
│   ├── io/
│   ├── fs/
│   ├── net/
│   ├── http/
│   ├── json/
│   ├── crypto/
│   ├── time/
│   ├── log/
│   ├── test/
│   ├── fmt/
│   ├── collections/
│   ├── strings/
│   ├── regex/
│   ├── process/
│   ├── sync/
│   ├── task/
│   └── ui/                       # frontend (Phase 4)
├── examples/
│   ├── 01-hello-world/
│   ├── 02-fibonacci/
│   ├── 03-http-server/
│   ├── 04-todo-cli/
│   ├── 05-json-api/
│   ├── 06-counter-spa/           # frontend example
│   └── 07-fullstack-blog/
├── tests/
│   ├── compile-pass/             # must compile
│   ├── compile-fail/             # must error with snapshot
│   ├── runtime/                  # must run with expected output
│   ├── ui/                       # frontend WASM tests
│   └── benchmarks/
├── docs/
│   ├── spec/                     # formal language specification
│   │   ├── grammar.bnf
│   │   ├── semantics.md
│   │   └── stdlib-reference.md
│   ├── book/                     # The Nova Book (mdBook)
│   │   ├── book.toml
│   │   └── src/
│   ├── adr/                      # architecture decision records
│   │   └── 0001-native-aot.md
│   └── rfcs/
│       └── 0000-language-overview.md
└── tools/
    ├── vscode-nova/              # VSCode extension
    ├── zed-nova/
    └── nvim-nova/
```

---

## 3. Build Order (Strict)

Execute phases sequentially. Each phase has gating criteria — do not advance until met.

**AMENDED 2026-09-03 (branch `phase-2-gate-benchmark`): Phase 2's gate below
is specified twice, with two criteria that are not equivalent.** This
section's own Phase 2 gate, below, reads "`examples/05-json-api` serves
10k+ req/sec on benchmark hardware"; `nova-spec/60-EXAMPLES.md` §5's own
gate for the same example reads "Benchmark vs Bun on same hardware shows
≥ 1.0x req/sec ratio." An absolute 10k and a ratio against Bun can disagree
in either direction — 10k could be reached while the ratio fails, or the
ratio could clear 1.0 well under 10k if Bun itself is slower on the same
machine. This increment measures only the absolute figure, on one host, one
run: `docs/benchmarks/README.md` documents the procedure and
`docs/benchmarks/http-fixed-response.md` records 11,940.0 req/sec against
`std/http`'s read-and-parse path, excluding response serialisation, on the
Cranelift backend rather than the optimising LLVM one, which numerically
clears the criterion stated below. The ratio against Bun that §5 also asks
for is entirely unmeasured, and `examples/05-json-api` itself still does not
exist (`nova-spec/60-EXAMPLES.md` §5 carries its own dated amendment on what
that example would need). No claim is made here that Phase 2's gate, below,
is passed.

**ALSO AMENDED 2026-09-03 (branch `phase-2-gate-benchmark`): these amendments
inserted lines at the top of section 3, so every line below them in this file
moved down, and line-number citations into this section written before this
date now point above what they meant.** No line count is given for the shift,
and that is deliberate rather than lazy: a stated offset is falsified by the
next edit to this section, including edits to this note. Two attempts at a
figure here were each true only until the paragraph containing them was
written or revised. What follows instead is a translation from each stale
anchor to something that does not move — a list position and the module it
names — which is itself the reason the durable form of a citation here is not
a number. The
Phase 2 gate that was at line 245 is the `**Gate:**` line under Phase 2 below;
the Phase 2 build-order entries that were at lines 238, 240 and 241 are
positions 8, 10 and 11 of the numbered list under the same heading —
`std/sync`, `std/http` and `std/json` respectively. So the compound form
`:240-241` names positions 10 and 11 *together*, which is how the documents
using it read it: they cite the pair to contrast `std/http` with `std/json`,
and losing `std/http` from that pair loses the contrast they were drawing.
Citations of `00-MASTER-SPEC.md:238`, `:240`, `:241`, `:240-241` and `:245`
appear in
`CHANGELOG.md`, `nova-spec/20-STDLIB.md`,
`docs/adr/0016-std-sync-partial-close.md`,
`docs/adr/0017-std-sync-channel-shape.md`,
`docs/adr/0018-std-json-scope-and-build-order.md`,
`docs/adr/0019-offset-table-intrinsic-boundary.md`, and earlier specs and
plans under `docs/superpowers/`. Each of those sits in a dated record this
project amends rather than rewrites, so every one is left exactly as written
and this note is what makes the shift discoverable — at the place a reader
following a stale citation arrives. **Cite this section by heading, not by
line number.** A line number in a file that gets amended is the same class of
fragile pointer as a branch-local commit hash: it dangles while still reading
as precise, and replacing one stale number with a fresh one only restarts the
countdown. That is why the citations this increment wrote for itself name the
section rather than a line.

**AMENDED 2026-09-03 (branch `std-crypto-hashes-hmac-random`, a different
increment from the `phase-2-gate-benchmark` one dated the same day): Phase 2
position 12 is now partially built — and the finding worth recording is that
NO claim in this section is falsified by that.** A reader arriving here
expecting a correction should stop looking for one. Position 12's entry under
Phase 2 below reads "`std/crypto` (wrap `ring` at runtime)": that was a
pending directive, and it is now carried out as written. `ring = "0.17"` is
declared in `crates/nova-runtime/Cargo.toml` and `ring` 0.17.14 is in the
tracked `Cargo.lock`, with `untrusted` 0.9.0, `wasi` 0.11.1 and `getrandom`
0.2.17 behind it; `std/crypto/lib.nova` reaches it through three runtime
intrinsics, which is the runtime layer the parenthetical specifies. Under §6
below, the `ring = "0.17"` line is the version this increment pinned, so that
line came true rather than going stale.

**What that entry does and does not commit to.** It names no primitive, so
what ships — SHA-256, SHA-512, HMAC-SHA-256, a constant-time HMAC tag check,
random bytes and a bounded random integer — and what does not — AEAD, and
BLAKE3, which the `ring` backing does not implement at all — leaves this
section untouched either way. That exposure belongs to
`nova-spec/20-STDLIB.md` §8, whose own declared surface names both and which
carries its own dated amendment; audit that section, not this one. Cited by
heading, per the instruction the note above gives.

**Two things this increment did not do, said here so a later reader does not
credit it with them.** It added no new deviation from the order this section
specifies: `std/crypto` shipped after `std/net`, `std/http` and `std/json`,
which is where position 12 sits relative to those three. **It did not ship
before `std/test`, and a build-order audit needs that pair the other way
round.** Position 13's `std/test/lib.nova` reached disk on 2026-08-07 (commit
`6aa4296`, an ancestor of `main`), a month ahead of `std/crypto` and ahead of
every lower-numbered position whose module reached disk after that date. That
is an older deviation than this increment, which neither created nor closes
it, and no record captures it:
`docs/adr/0014-stdlib-build-order-deviations.md`, the ADR *for* build-order
deviations, records position 2's skips and names neither `std/test` nor
position 13. The durable check is `git log --diff-filter=A --format=%ad --
std/<name>/lib.nova` for each entry in the Phase 2 list below, not this
sentence. And it put `ring` in a member crate's manifest rather than the
workspace root the line introducing §6's block asks for — continuing the
placement `httparse` had already established
before `std/crypto` existed, so the departure from that instruction is older
and broader than this increment and is not amended here.

**Phase 2's gate is still not reached.** `examples/05-json-api` still does not
exist, and no measurement in this increment bears on the throughput criterion
or on the ratio `nova-spec/60-EXAMPLES.md` §5 asks for. Nothing here narrows
the first amendment above.

**AMENDED 2026-09-10 (branch `examples-05-json-api`): `examples/05-json-api`
now exists and has been measured. Phase 2's gate, below, is still NOT met, and
the reason it is not met has changed.** Cited by heading, per the instruction
two amendments above. The example serves `GET /users`, `POST /users` and
`GET /users/:id` over `std/http`, written in the language that exists rather
than as `nova-spec/60-EXAMPLES.md` section 5's listing spells it — that
section carries its own dated amendment on the substitutions and on two
corrections to what it had recorded as absent. So the clause in the first
amendment above reading "`examples/05-json-api` itself still does not exist" no
longer holds, and neither does the same clause in the paragraph directly above
this one; both are left as written and superseded here.

**The figure, and what it is a figure for.** Measured 2026-09-10 against
`/users`, the endpoint section 5's own methodology names, at a ten-user
collection: **455.5 req/sec** over a 494-byte body, no errors, on the Cranelift
backend with the release runtime profile, 200 connections, 30s after a 5s
warmup. This section's Phase 2 gate asks for 10k+, so the endpoint the gate
names is short by a factor of roughly twenty-two. **Nothing here claims the
gate is passed, and no record should read this figure as passing it.** Every
axis above belongs to the number; `examples/05-json-api/BENCHMARK.md` holds the
run lines, two further collection sizes, and what the measurement does and does
not settle.

**AMENDED 2026-09-11: the 455.5 req/sec figure above is WITHDRAWN.** That run
measured a binary built by a debug `nova`, so the debug runtime was linked --
the hazard `docs/benchmarks/README.md` names in its own verdict table, in a
procedure that had no step checking it. The stale binary was still on disk
and was re-measured at 258.9 and 386.7 req/sec, beside 2364.8 for the same
source built by the release `nova`. Binary size turned out to be a pure
function of the `nova` profile, and a 2x2 over profile and source revision is
what established that, rather than a single matching size.
**Corrected, with one fresh server process per data point: 1875.2 to 3108.5
req/sec at ten users over six fresh-process runs, median 2328.2 -- twelve
release-runtime runs in all, fresh and aged, span 1769.6 to 3108.5.** So the
shortfall
against 10k+ is roughly **3x to 5x**, not twenty-two. The derived claims
invert too: response construction is about a third of per-request cost rather
than 7.6%, the amplification over the isolated body-building cost is 2x to 3x
rather than 13x, and the unattributed residual is on the order of a fifth
rather than 92%. **The gate is still NOT met and nothing here claims
otherwise.** `examples/05-json-api/BENCHMARK.md` carries the amendment, both
identification tables, the corrected runs, and two confounds found in the
withdrawn methodology.

**Only one of the gate's two statements has been measured, and they are still
not equivalent.** The first amendment above records that Phase 2's gate is
specified twice with criteria that can disagree in either direction: this
section's absolute 10k, and `nova-spec/60-EXAMPLES.md` section 5's ratio of at
least 1.0 against Bun. The absolute one is what 455.5 req/sec answers, and it
answers it in the negative. **The Bun ratio remains unmeasured** — but Bun
1.3.0 is installed on this project's development host, so that half is now
measurable rather than blocked, which is a different thing to inherit than it
was when the first amendment was written. A later increment can take it
deliberately.

**What this increment did not do, said here so a later reader does not credit
it.** It changed no build-order position and closed no deviation, including the
`std/test` ordering the amendment above records as older and open. It shipped no
language feature: the router's `Handler` type alias still does not parse,
`@derive` is not implemented, and there is no `?` operator and no turbofish.
`Map` still has `keys()` and no `values()`. The example routes around each of
those rather than removing any of them.

**Amended 2026-10-26 (branch `claude/loving-archimedes-frtf5q-50`):** the
`?` operator exists, on `Option` and `Result`, in 5.0a
(`docs/superpowers/specs/2026-10-26-phase-5-0-the-language-and-std-a-compiler-needs-design.md`
§3.3). It converts nothing: the error types must be the same, and `map_err`
converts. `@derive` and turbofish are still absent.

**AMENDED 2026-09-11: the gate's two criteria, recorded above as able to
disagree in either direction, now both have a measured figure — and they
agree.** The absolute figure, above, is 1875.2 to 3108.5 req/sec at ten
users against the 10k+ this section asks for, short by roughly 3x to 5x.
`nova-spec/60-EXAMPLES.md` section 5's own ratio against Bun is now
measured too, at the same ten-user `/users` collection this section's own
figure uses: 0.116 to 0.204 pinned (the headline), 0.185 to 0.231
unpinned — combined, 0.116 to 0.231 — against the ≥ 1.0 that section asks
for, short by roughly 4.3x to 8.6x. **Both criteria say the gate is not
met.** That they agree here is not guaranteed by their definitions — the
amendment above is explicit that an absolute figure and a ratio against a
second, independently-variable server can disagree in either direction —
it is what this increment found on measuring both. Full account, including
the fairness check on pinning and the wire-framing bias in Nova's favour,
in `examples/05-json-api/BENCHMARK.md` and `docs/benchmarks/README.md`.

**AMENDED 2026-09-12 (branch `remeasure-after-fast-path`): both of the
gate's criteria are re-measured against a binary built from `stringify`'s
scalar fast path, and both remain unmet.** That fast path shipped on a
separate, earlier branch; the amendment immediately above already named
every `stringify`-affected figure in this section as measuring the build
before it. Re-measured with one fresh process per point, across the pinned and
unpinned cells alike, against
`json-api.exe` at **690,688 bytes** (690,176 before — the identity check
working), the equivalence check re-run first and all nine exchanges still
matching on status and body bytes: this section's absolute criterion is
**2868.2 to 3392.4 req/sec** at ten users, short of the 10k+ asked for by
roughly **2.9x to 3.5x** rather than 3x to 5x. `nova-spec/60-EXAMPLES.md`
§5's ratio against Bun, re-measured as a four-cell matrix with replicates,
is **0.230 to 0.272**, short of its ≥ 1.0 by roughly **3.7x to 4.4x**
rather than 4.3x to 8.6x. **Both criteria moved and both say the gate is
still not met.** Nor does this bring it within reach through further work
on the response path — a claim with standing history rather than one
minted here: `CHANGELOG.md`'s `[0.2.0-alpha.4]` entry and
`docs/superpowers/specs/2026-09-11-bun-ratio-design.md` §2 both record
that the absolute criterion is not reachable by response-path work alone,
because the gate allows 100 microseconds per request and the empty-store
control already exceeds it. **This session's control, which never calls
`stringify`, reads 105.3 to 115.1 microseconds per request against that
100-microsecond line — the fastest reading is within about 5% of it,
while the control's own two readings differ from each other by 1.09x, a
wider swing than that margin.** The claim holds on every reading taken so
far, but it is not a settled impossibility: it rests on a quantity that
moves by more than the margin it has left, so a later reader should
re-derive it rather than quote it forward. What that change did to the
server's own per-request cost, and how it compares with the saving measured
inside `users_json`, is reported in `examples/05-json-api/BENCHMARK.md` and
deliberately not restated here: it is a comparison whose size depends on
which readings each side is drawn from, and repeating it in every record is
how it would go stale in every record. Full account in
`examples/05-json-api/BENCHMARK.md`.

**RE-DERIVED 2026-09-29, as the paragraph above instructs, and it moved.**
Four fresh-process readings of that same empty-store control, same route,
same parameters, on a binary of the same byte size, give **96.15 to 99.26
microseconds per request — all four clearing 10k req/sec and all four
below the 100-microsecond line.** The two readings above do not. Pooled,
the control spans a **1.20x range that straddles the criterion**, while the two sessions' ranges do NOT OVERLAP -- 8688.1 to 9501.0
against 10074.1 to 10400.4 -- so the movement is between sessions
rather than within one. (Within-session spreads are 1.09x for the
earlier pair and 1.03x for this session's four. An earlier draft cited
only the 1.03x and called it "within-session spread", generalising one
session's figure to both -- contradicted by the 1.09x these same records
already state.) **The claim that the absolute criterion is
unreachable by response-path work alone is therefore no longer supported by
this control — and it is not refuted either.** That is the outcome the
"not a settled impossibility" sentence above anticipated, and the figure
above is left standing as what was measured then. An empty store is not
the gate's workload, and the gate's own figure is unchanged: measured, and
not met. Readings and method in `docs/benchmarks/README.md` under
"Differential decomposition, 2026-09-29".

**Amended 2026-10-02 (gate-remeasure):** remeasured on `main` at `5efcc2e`
with the 2026-09-11 method (ten users, 200 connections, 30 s after a 5 s
warmup).
- **This section's absolute criterion, split by pinning:** met unpinned at
  10250.0–10382.4 req/sec, both readings 2.5–3.8% above 10k; not met pinned
  to one core, at 8424.0–8520.1.
- **Pooled the way the 2026-09-12 figure pooled them:** 8424.0–10382.4,
  straddling 10k.
- **`60-EXAMPLES.md` §5's ratio against Bun is still not met:** 0.70–0.79
  pinned, 0.79–0.81 unpinned.

The gate's two statements now disagree, the case the 2026-09-03 amendment
above anticipated. Under any reading that counts §5, the gate is not met.
The unpinned absolute pass rests on two readings with a thin margin. Full
account in `examples/05-json-api/BENCHMARK.md`, "AMENDMENT 2026-10-02
(gate-remeasure)".

**Amended 2026-10-02 (gate-remeasure-2):** remeasured on `main` at `cdaea7e`
with the same method, three replicates per cell.
- **This section's absolute criterion is met in all six readings:** pinned
  to one core at 10986.5–12403.2 req/sec, unpinned at 10768.5–12126.4.
- **`60-EXAMPLES.md` §5's ratio against Bun is still not met:** 0.854–0.976
  unpinned, with the ranges disjoint; 0.715–1.334 pinned, straddling 1.0.

The gate's two statements still disagree. This section's criterion is now
met under either pinning condition, and §5's is not. Under any reading that
counts §5, the gate is not met. Full account in
`examples/05-json-api/BENCHMARK.md`, "AMENDMENT 2026-10-02 (gate-remeasure-2)".

**Amended 2026-10-02 (gate-remeasure-3):** remeasured on `main` at `012ca55`
with the same method, after a byte-level `String.join`.
- **This section's absolute criterion is met in all six readings:** pinned
  at 17682.5–18528.1 req/sec, unpinned at 17400.4–20014.4. Every cell,
  Bun's included, ran much faster than in earlier runs, for reasons not
  measured, so these figures do not compare with earlier ones.
- **`60-EXAMPLES.md` §5's ratio against Bun is still not met:** 0.886–0.993
  pinned, with the ranges disjoint; 0.891–1.076 unpinned, straddling 1.0.

The gate's two statements still disagree. Under any reading that counts §5,
the gate is not met. Full account in `examples/05-json-api/BENCHMARK.md`,
"AMENDMENT 2026-10-02 (gate-remeasure-3)".

**Amended 2026-10-03 (gate-remeasure-4):** remeasured on `main` at `7f2b85e`
with the same method, six rounds per cell, after byte-level string search
and a runtime builtin behind `std/json`'s `quote`.
- **This section's absolute criterion is met in all twelve Nova readings:**
  pinned at 12010.9–14557.6 req/sec, unpinned at 13200.4–15506.7. Every
  cell, Bun's included, ran slower than in "(gate-remeasure-3)", for
  reasons not measured, so these figures do not compare with earlier ones.
- **`60-EXAMPLES.md` §5's ratio against Bun is not established:**
  0.708–1.334 pinned and 0.822–1.279 unpinned, both straddling 1.0.

The gate's two statements still disagree. Under any reading that counts §5,
the gate is not met. Full account in `examples/05-json-api/BENCHMARK.md`,
"AMENDMENT 2026-10-03 (gate-remeasure-4)".

**Amended 2026-10-03 (gate-ratio-criterion):** `60-EXAMPLES.md` §5's ratio
is now judged by twelve paired pinned rounds, with a margin for Bun's
`Date` header, per `docs/adr/0021-gate-ratio-paired-rounds.md`. This
section's absolute criterion is unchanged. Which of the two statements
governs is still not settled.

**Amended 2026-10-03 (gate-remeasure-5):** remeasured on `main` at
`1972b37`, the first run judged under `docs/adr/0021-gate-ratio-paired-rounds.md`.
- **This section's absolute criterion is met in all 24 Nova readings:**
  pinned at 13086.8–25031.1 req/sec, unpinned at 13463.0–24419.0. The
  upper ends are from rounds 9 and 10, when every reading, Bun's included,
  ran faster, for reasons not measured. So these figures do not compare
  with earlier runs'.
- **`60-EXAMPLES.md` §5's ratio against Bun is inconclusive:** Nova
  cleared the 1.0547 margin in 8 of 12 pinned rounds, where 10 are needed,
  though it was faster in plain req/sec in all 12.

The gate's two statements still disagree. Under any reading that counts §5,
the gate is not met. Full account in `examples/05-json-api/BENCHMARK.md`,
"AMENDMENT 2026-10-03 (gate-remeasure-5)".

**Amended 2026-10-03 (gate-remeasure-6):** remeasured on `main` at
`b24379e`, the second run judged under `docs/adr/0021-gate-ratio-paired-rounds.md`.
- **This section's absolute criterion is met in all 24 Nova readings:**
  pinned at 14455.1–22200.2 req/sec, unpinned at 14589.1–22089.4.
- **`60-EXAMPLES.md` §5's ratio against Bun is inconclusive:** Nova
  cleared the 1.0547 margin in 7 of 12 pinned rounds, where 10 are needed.
  Unpinned, which does not decide, it cleared it in all 12.

The gate's two statements still disagree. Under any reading that counts §5,
the gate is not met. Full account in `examples/05-json-api/BENCHMARK.md`,
"AMENDMENT 2026-10-03 (gate-remeasure-6)".

**Amended 2026-10-04 (gate-remeasure-7):** remeasured on `main` at
`6fda78b`, the third run judged under `docs/adr/0021-gate-ratio-paired-rounds.md`.
- **This section's absolute criterion is met in all 24 Nova readings:**
  pinned at 14198.0–16277.5 req/sec, unpinned at 15128.3–16301.7.
- **`60-EXAMPLES.md` §5's ratio against Bun is met:** Nova cleared the
  1.0547 margin in all 12 pinned rounds, where 10 are needed. Unpinned,
  which does not decide, it cleared it in all 12 too.

Both of the gate's statements are now met, so the `examples/05-json-api`
benchmark gate under Phase 2 below is met, on this development host,
Windows, with the load generator on the same machine. That gate line asks
for "benchmark hardware", which the spec does not define; these figures
are from this host. `60-EXAMPLES.md` §3 (`03-http-server`) and §4
(`04-todo-cli`) are also labelled Phase 2 gates; neither exists under
`examples/` and nothing here judges them, so this does not say Phase 2 is
complete. Full account in `examples/05-json-api/BENCHMARK.md`,
"AMENDMENT 2026-10-04 (gate-remeasure-7)".

**Recorded 2026-10-04 (branch `examples-03-http-server`):** `03-http-server`
now exists under `examples/`, and end-to-end tests of both of its gate
clauses run on all three CI operating systems; see `nova-spec/60-EXAMPLES.md`
§3. `04-todo-cli` still does not exist, so Phase 2 is still not complete.

**Recorded 2026-10-05 (branch `examples-04-todo-cli`):** `04-todo-cli` now
exists too, and end-to-end tests of its gate run on all three CI operating
systems; see `nova-spec/60-EXAMPLES.md` §4. Every example that file labels a
Phase 2 gate (§3, §4 and §5) now exists and passes. This note does not assess
whether Phase 2 is complete.

**Recorded 2026-10-06 (branch `phase-2-closeout`): Phase 2's boundary is
`docs/adr/0025-phase-2-boundary.md`.** Its inventory takes Phase 2's
promises item by item from the master spec's §3, `docs/phase-2-plan.md` and
`nova-spec/60-EXAMPLES.md` §3 to §5, adds the larger gaps in
`nova-spec/20-STDLIB.md`'s own sections, and says whether each shipped and
where it is recorded. Each item it lists as not built is on an unscheduled
backlog, or mapped to Phase 3 or Phase 6. With that ADR and
`nova-spec/20-STDLIB.md` §18 and §19, every item of the master spec's §7
Definition of Done is met but the last, the `v0.2.0` tag.

**Recorded 2026-10-06 (branch `release-0.2.0`): Phase 2 is complete as
`v0.2.0`.** With the tag this release carries, every item of the master
spec's §7 Definition of Done is met, within
`docs/adr/0025-phase-2-boundary.md`'s boundary.

**Recorded 2026-10-13 (branch `claude/loving-archimedes-frtf5q`): Phase 3
is complete as `v0.3.0`, within `docs/adr/0037-phase-3-boundary.md`'s
boundary.** Its inventory takes Phase 3's promises from the Phase 3 list
below, `docs/phase-3-plan.md` and `nova-spec/40-TOOLING.md`, and says
whether each shipped and where it is recorded; positions 7 and 8, the REPL
and the debugger, are among those ADR 0026 left out. The Phase 3 gate was
met on what `v0.3.0` published: `nova-cli` installed from crates.io on
three systems in CI, and the maintainer's own run, recorded in that ADR.
Every item of the §7 Definition of Done is met.

### Phase 0 — Foundation (week 1–4)
**Goal:** Repo skeleton + lexer + parser for a minimal subset.

Files to create in order:
1. Workspace `Cargo.toml`, `rust-toolchain.toml`, root README, LICENSE files
2. CI: `.github/workflows/ci.yml` (cargo test, fmt, clippy on PR)
3. `crates/nova-diagnostics/` — error reporting infrastructure (use `codespan-reporting`)
4. `crates/nova-lexer/` — see [10-LEXER.md]
5. `crates/nova-ast/` — AST node definitions
6. `crates/nova-parser/` — see [11-PARSER.md], use **chumsky** (Pratt-style for expressions)
   **Amended 2026-10-06 (branch `phase-2-closeout`):** the parser is
   hand-written recursive descent, with no chumsky and no Pratt combinator;
   `docs/adr/0025-phase-2-boundary.md` decides it stays.
7. `crates/nova-cli/` — wires `nova parse <file>` for testing parser
8. Snapshot testing harness (use `insta` crate)

**Gate:** parse all code in `examples/01-hello-world/` and `examples/02-fibonacci/` to AST.

---

### Phase 1 — MVP Compiler (week 5–24)
**Goal:** Compile Nova source → native binary that prints output.

1. `crates/nova-resolver/` — name resolution, module graph
2. `crates/nova-typeck/` — see [12-TYPESYSTEM.md], implement HM with extensions
3. `crates/nova-hir/` — desugar AST → HIR
4. `crates/nova-mir/` — lower HIR → MIR (3-address-style)
5. `crates/nova-codegen-cranelift/` — fast debug backend FIRST (faster iteration than LLVM)
6. `crates/nova-runtime/` — minimal: panic, allocator, basic types
7. `crates/nova-driver/` — pipeline orchestration
8. `nova-cli`: implement `nova run` and `nova build`
9. `crates/nova-codegen-llvm/` — release backend (use `inkwell`)

**Gate:** all 4 of these run via `nova run`:
- `examples/01-hello-world` (println)
- `examples/02-fibonacci` (recursion + arithmetic)
- A "match on enum" example
- A "generic function" example

---

### Phase 2 — Standard Library Core (week 25–40)
**Goal:** Server-side apps work. Benchmark vs Bun.

Implement std modules in order (each module is a doc in [20-STDLIB.md]):
1. `std/core` (primitives, Option, Result, traits)
2. `std/fmt`, `std/io` (println, eprintln, file handles)
3. `std/collections` (Vec, Map, Set)
4. `std/strings`
5. `std/fs`
6. `std/time`, `std/log`
7. `std/task` (async runtime — wrap Tokio in Rust runtime crate, expose Nova API)
8. `std/sync` (Mutex, channel, atomic)
9. `std/net` (TCP, UDP)
10. `std/http` (server first, then client; use hyper's HTTP/1 **parsing** internals — `httparse` — at the runtime layer; hyper's own executor and connection driver are unavailable on this runtime for three measured reasons, see `docs/adr/0019-offset-table-intrinsic-boundary.md`)
11. `std/json` (custom parser, type-safe codec via traits)
12. `std/crypto` (wrap `ring` at runtime)
13. `std/test` (test runner — `nova test`)

**Gate:** `examples/05-json-api` serves 10k+ req/sec on benchmark hardware. Document benchmark methodology in `docs/benchmarks/`.

---

### Phase 3 — Tooling (week 41–56)
**Goal:** DX matches or exceeds Rust/Go.

1. `crates/nova-fmt` — formatter (no options, only `--check`)
   **Amended 2026-10-07 (branch `phase-3-1-formatter`):** built in Phase 3.1.
   `nova fmt` also takes paths and `--stdin`, as `40-TOOLING.md` §2.3 asks;
   `docs/adr/0028-the-formatter.md` reads "only `--check`" as "no style
   options".
2. `crates/nova-pm` — package manager + `nova.toml` parsing + lock file
   **Amended 2026-10-09 (branch `phase-3-3b-index-publishing`):** built in
   Phases 3.0, 3.3a and 3.3b. `nova.lock`, the resolver and the offline
   package graph are in `nova-pm`; reading the index, downloading and
   publishing are in `crates/nova-index` (ADR 0030, ADR 0031).
3. Registry server (separate repo `novalang/registry`) — Rust + Postgres + S3
   **Amended 2026-10-09 (branch `phase-3-3b-index-publishing`):** no
   server. The registry is a git-backed index in a GitHub repository, with
   tarballs as release assets, written through GitHub's REST API (ADR 0026,
   ADR 0031).
4. `crates/nova-lsp` — LSP server (use `tower-lsp`)
   **Amended 2026-10-08 (branch `phase-3-2-lsp-core`):** built with
   `lsp-server` 0.7.8 and `lsp-types` 0.97 instead (ADR 0029).
5. `tools/vscode-nova` — VSCode extension (TypeScript)
6. `crates/nova-doc` — doc gen (output static HTML)
7. REPL: `nova repl` (use `rustyline`, evaluate via JIT… actually skip, use AOT-then-load via `dlopen`)
8. Debugger: emit DWARF debug info from LLVM/Cranelift; ensure VSCode debugger works via DAP

**Gate:** External user can `cargo install nova-cli`, init a project, write code with autocomplete, format, and publish a package.

---

### Phase 4 — Frontend / WASM (week 57–80)
**Goal:** Build SPA + SSR app end-to-end.

1. `crates/nova-codegen-wasm/` — WASM backend (wasm-encoder + walrus)
2. `crates/nova-bundler/` — bundle, tree-shake, code-split
3. `std/dom/` — low-level DOM bindings (auto-bindgen from web-sys descriptors)
4. `std/ui/` — signals, effects, memos, components
5. `std/ui/html/` — element builders
6. `std/ui/router/` — client router
7. `nova dev` — dev server with HMR
   **Amended 2026-10-18 (branch `claude/loving-archimedes-frtf5q-45`):**
   live reload, no HMR: a change rebuilds the program and reloads the page,
   whose state starts again, by the user's decision of 2026-10-14 (ADRs
   0038 and 0044).
8. SSR: render to string in native runtime, hydrate in WASM
   **Amended 2026-10-19 (branch `claude/loving-archimedes-frtf5q-46`):**
   `nova build --ssr` builds a project's client for WASM and its server,
   `src/server.nova`, natively. The server renders with
   `render_hydratable`, which marks regions and adjacent texts with
   comments, and serves through `ui::ssr::serve`, or through handlers of
   its own that call `ui::ssr::page`; the client calls
   `hydrate`, which adopts the server's nodes in order, or builds the view
   again after reporting a mismatch, by the user's decisions of 2026-10-19
   (ADR 0045).
9. SSG: compile-time route enumeration
   **Amended 2026-10-19 (branch `claude/loving-archimedes-frtf5q-46`):**
   the routes are enumerated when the built server runs, not by the
   compiler: `nova build --ssg` runs the server once with `--ssg <dist>`,
   and `serve` writes a page for each route with no `:name` piece that is
   not `*`; routes with parameters are skipped, by the user's decision 6
   of 2026-10-19 (ADR 0045).

**Gate:** `examples/06-counter-spa` and `examples/07-fullstack-blog` work in browser, pass Lighthouse 95+.

**Amended 2026-10-21 (branch `claude/loving-archimedes-frtf5q-47`):**
`examples/07-fullstack-blog` is built in 4.7: a server on `std/http` that
renders every page with `ui::ssr` beside the built site, and a client that
hydrates it, with signed session cookies, CSRF tokens and PBKDF2 password
hashes, by the user's decisions of 2026-10-21 (ADR 0046), and a JSON file in
place of SQLite (ADR 0038). CI's `browser` job drives it in Chromium; the
Lighthouse run, for both examples, is 4.8's.

**Amended 2026-10-22 (branch `claude/loving-archimedes-frtf5q-48`):**
Phase 4's boundary is `docs/adr/0047-phase-4-boundary.md`. Its inventory
takes Phase 4's promises from the list above, `docs/phase-4-plan.md` and
`nova-spec/60-EXAMPLES.md` §6 and §7, and says whether each shipped,
shipped differently or was left out, and where each is recorded; position
2's bundler is `nova-cli`'s, and `crates/nova-bundler` stays a stub. The
gate's "Lighthouse 95+" is a step of CI's `browser` job,
`tests/browser/lighthouse.mjs`: three runs of Lighthouse's mobile preset on
each of 06's `/` and 07's `/`, `/posts/1` and `/login`, each page's median
Performance score 95 or more, by the user's decisions of 2026-10-22. Where
4.8 was built, every median was 100. The job's other steps drive both
examples in Chromium, and the user opens both from `main` before the tag;
the release pull request records CI's run and the user's check in that
ADR. Tagging `v0.4.0` completes Phase 4 within that boundary.

---

### Phase 5 — Self-hosting (week 81–104)
**Goal:** Compiler written in Nova.

1. Port lexer to Nova
2. Port parser to Nova
3. Port AST + HIR + MIR to Nova
4. Port type checker to Nova
5. Backend bindings: bind LLVM via `unsafe` extern from Nova
6. Bootstrap: stage0 (Rust) → stage1 (Nova compiled by stage0) → stage2 (Nova compiled by stage1) → assert stage1 == stage2

**Gate:** CI builds stage2 == stage1 byte-for-byte (or close — may differ in non-deterministic codegen, document tolerances).

**Amended 2026-10-29 (branch `claude/loving-archimedes-frtf5q-50c`):** the
language and std the port needs land first, as Phase 5.0, in three parts
(`docs/superpowers/specs/2026-10-26-phase-5-0-the-language-and-std-a-compiler-needs-design.md`;
ADR 0048): 5.0a, `?`, `+=` on places, the newline rule, `String + String`
and the golden suite through LLVM in CI; 5.0b, tuples and patterns (ADR
0049); 5.0c, std (ADR 0050): `StringBuilder`, conversions between `Char`,
`Int` and a `String`'s bytes, number parsing, `Float.to_bits`, methods on
arrays, `OrderedMap`, whose order makes a stage's output the same on every
run, and `std/process`'s `run`, `status`, `env` and `current_exe`, for the
driver that runs `clang`.

**Amended 2026-10-30 (branch `claude/loving-archimedes-frtf5q-51a`):** step
1, the lexer, is ported, as 5.1a
(`docs/superpowers/specs/2026-10-30-phase-5-1-the-lexer-the-parser-and-the-ast-design.md`
§3; ADR 0051): the package `selfhost/`, whose `selfhost tokens FILE…` prints
the token dump S0's hidden `nova parse --dump-tokens` prints, and a
differential test that compares the two on every `.nova` file of the
repository and on fuzzed inputs, on all three systems. From here a change to
the tokens changes both compilers in one pull request. Step 2, the parser
and the AST, is 5.1b.

**Amended 2026-10-31 (branch `claude/loving-archimedes-frtf5q-51b`):** step 2, the parser and the AST, is ported
(`docs/superpowers/specs/2026-10-30-phase-5-1-the-lexer-the-parser-and-the-ast-design.md`
§4; ADR 0052): `selfhost/` gains the tree and a parser that follows
`nova-parser` function for function, and `selfhost ast FILE…` prints the
AST dump S0's hidden `nova parse --dump-ast` prints, errors, notes and
newline splits included; the differential compares the two wherever it
compares the token dumps. Both parsers refuse source nested past 128
levels with P0002, and S0 runs its pipeline on a 64 MB thread. N lexes and
parses std about 6× as slowly as release S0 with a release runtime. From
here a change to the grammar changes both compilers in one pull request.

**Amended 2026-11-02 (branch `claude/loving-archimedes-frtf5q-52a`):**
step 3 is split: the loader and the item-level resolver are ported
first, as 5.2
(`docs/superpowers/specs/2026-11-02-phase-5-2-the-loader-and-the-resolver-design.md`),
and HIR, which the type checker builds, moves to step 4's 5.3. 5.2a (ADR
0053): `selfhost/` loads a loose program and resolves it with all of
std, read from disk, and `selfhost resolve` prints the resolution dump
S0's hidden `nova check --dump-resolution` prints, which the
differential compares on std's part, every loose corpus program, the
resolver's error cases and a name-level fuzzer's programs. From here a
change to how names resolve changes both compilers in one pull request.
5.2b adds packages, the WASM target and test mode.

**Amended 2026-11-04 (branch `claude/loving-archimedes-frtf5q-52b`, ADR
0054):** `selfhost/` also loads a package's module, a file directly in its
`src/` or `tests/`, with its path dependencies' libraries, reading
`nova.toml` through a minimal reader of its own (the package graph's
M-codes stay S0's), and resolves for the WASM target (`--target wasm`) and
under test mode (`--test`, as `nova test` resolves); the differential
compares both compilers on the corpus's packages, WASM programs and files
with tests, the cases of each mode and the name fuzzer's package, WASM and
test-mode programs. The live heap of N resolving its largest inputs is
recorded in ADR 0054 §10.

**Amended 2026-11-11 (branch `claude/loving-archimedes-frtf5q-53a`, ADR
0055):** step 4's 5.3 is split by stage
(`docs/superpowers/specs/2026-11-06-phase-5-3-the-type-checker-and-hir-design.md`).
5.3a: `selfhost/` collects the items as `nova-typeck`'s item stage does
(records, sums, traits, impls and their checks, signatures, externs, the
16 item codes with their fixes) and `selfhost hir` prints the HIR dump
S0's hidden `nova check --dump-hir` prints, items only, with std's item
tables built once per process and mode on both sides; the differential
compares them on std's three parts, every corpus root in each mode, the
type checker's cases and a type-level fuzzer's programs. From here a
change to item collection changes both compilers in one pull request.
5.3b ports the bodies and the full HIR.

**Amended 2026-11-13 (branch `claude/loving-archimedes-frtf5q-53b`, ADR
0056):** `selfhost/` checks every body as `nova-typeck` does (inference
with its variables in S0's order, expressions, calls, methods, places,
closures, `?`, `.await`, `match` with its patterns and exhaustiveness,
`for`, views, the 38 codes with their notes and fixes), and `selfhost hir`
prints the full HIR dump S0's `nova check --dump-hir` prints: the item
tables, then every function's locals and typed body. std's bodies are
checked once per process and mode on both sides, but for a program that
implements anything on a type it does not own. The differential compares
them on std's three parts, every corpus root in each mode, the cases
with both line endings, a type-level and a body-level fuzzer's programs
and programs nested 128 levels deep, or as deep as the parser takes them
(64 levels of closures, 127 of patterns in a `match` arm and of `for`
loops). S0 now checks a program's methods in declaration order. From
here a change to the type checker changes both compilers in one pull
request.

**Amended 2026-11-15 (branch `claude/loving-archimedes-frtf5q-54`, ADR
0057):** step 3's MIR is ported for the native target alone
(`docs/superpowers/specs/2026-11-14-phase-5-4-mir-design.md`). `selfhost/` lowers a program
as `nova-mir` does natively: monomorphization from `main`, every reached
function lowered to temps, blocks, statements and terminators, `match`
compiled to switches and chains, the async transform into poll functions
and wrappers, and MIR's diagnostics in S0's order. std's checked bodies
are spliced into each program, their ids shifted, on both sides.
`selfhost mir` prints the MIR dump S0's hidden `nova check --dump-mir`
prints, after the async transform and, with `--before-async`, before it.
The differential compares them on the corpus roots that run, the HIR
cases that reach MIR, MIR's cases with both line endings, a MIR fuzzer's
programs (generic instances, awaits, match shapes and closures added to
corpus programs) and programs nested 128 levels deep, which N lowers on
a 1 MB stack. WASM's and test mode's MIR stay S0's. From here a change
to MIR changes both compilers in one pull request.

**Amended 2026-11-18 (branch `claude/loving-archimedes-frtf5q-55`, ADR
0058):** step 5's backend is the textual LLVM IR of ADR 0048, not
bindings, and it is ported in two parts
(`docs/superpowers/specs/2026-11-18-phase-5-5a-the-ll-emitter-design.md`):
5.5a, the `.ll` emitter, and 5.5b, the driver, linking and the golden
suite built by stage1. 5.5a: `selfhost/` emits a program's LLVM IR from
its native MIR as `nova-codegen-llvm` does, with `RtFunc`'s symbols and
signatures and the emitter's errors in S0's words, and `selfhost mir
--ll` prints each lowered root's `.ll` after its MIR, as S0's hidden
`nova check --dump-mir --ll` does. The differential compares them byte
for byte wherever it compares the MIR after the async transform: the
corpus roots that run, the HIR cases that reach MIR, MIR's cases with
both line endings (`ir_tests.rs`'s sources and a float `%` case among
them), the MIR fuzzer's programs and programs nested 128 levels deep,
which N emits on a 1 MB stack. No `clang` is needed: N is still built by
S0's Cranelift backend. From here a change to the emitter, to
`RtFunc`'s symbols or signatures, or to the runtime's ABI as the emitter
spells it changes both compilers in one pull request.

**Amended 2026-11-20 (branch `claude/loving-archimedes-frtf5q-55b`, ADR
0059):** 5.5b, the driver and linking
(`docs/superpowers/specs/2026-11-19-phase-5-5b-the-driver-and-linking-design.md`).
`selfhost/` builds programs: `selfhost build FILE [-o OUT] [--release]
--std DIR` writes the `.ll` S0 writes, runs `clang` and `cc` on it as
S0's `nova build --release` does, on Linux and macOS, finding the
runtime from `NOVA_RUNTIME_LIB` or beside the executable, and leaves the
same binary, byte for byte, for the same `-o` basename; it refuses
Windows. `selfhost check FILE --std DIR` prints each diagnostic's code
and locus, `error[CODE]: MESSAGE` and `PATH:LINE:COL`. A new CI step on
Ubuntu builds the 147 golden programs with stage1's own `build`, runs
them and holds each binary equal to S0 `--release`'s; two probe tests
hold N's `build` and `check` to S0's stdout, exit codes and messages.
std is found only where `--std` names it. Stage1 built N with its own
`build`, and the result was, byte for byte, the stage1 that S0's `nova
build --release` makes with the same `-o` basename.

**Amended 2026-11-22 (branch `claude/loving-archimedes-frtf5q-56`, ADR
0060):** 5.6a, the bootstrap gate
(`docs/superpowers/specs/2026-11-22-phase-5-6a-the-bootstrap-gate-design.md`).
CI builds stage2 == stage1 byte for byte, with no tolerance, and stage3
== stage2 too. On Ubuntu, on every pull request, a step of the Selfhost
job builds the chain in order:
- stage1 by stage0's `nova build --release`;
- stage2 by stage1's own `build`;
- stage3 by stage2's.

It holds the self-hosted compiler's `.ll` of itself equal from stage0,
stage1 and stage2, and the three binaries equal. This holds under four
conditions, which ADR 0060 records with what varies the binary and what
does not:
- one `-o` basename;
- one `clang` (18.1.3);
- one runtime archive;
- one `cc` and `ld` within a job.

The release `v0.5.0` and the boundary ADR closing Phase 5 follow in
pull requests of their own.

**Recorded 2026-11-26 (branch `claude/loving-archimedes-frtf5q-56b-records`):
Phase 5 is complete as `v0.5.0`, within
`docs/adr/0061-phase-5-boundary.md`'s boundary.** Its inventory takes
Phase 5's promises from the list above and `docs/phase-5-plan.md`, and
says whether each was built, shipped, replaced or left out, and where
each is recorded. N, the compiler written in Nova, is built in
`selfhost/` and held by CI on every pull request; it is not shipped, and
the release ships the Rust `nova`. Item 5 is replaced: N writes LLVM IR
as text and runs `clang`, with no binding (ADR 0048); item 3's MIR is
native only (ADR 0057). The gate is met on Ubuntu with no tolerance, as
ADR 0060 records: stage1 == stage2 == stage3, byte for byte, in `main`'s
CI run 45142347493 and in the release pull request's run 45345843046.
macOS and Windows, and the rest of what Phase 5 leaves out, are on that
ADR's backlog; building the compiler for WASM is mapped to Phase 6's
playground (Phase 6, item 5). Every item of the §7 Definition of Done is
met.

---

### Phase 6 — 1.0 Release (week 105–120)
1. Security audit (external)
2. Stability freeze — RFC for any breaking change
3. Documentation 100% (every public API has rustdoc-equivalent)
4. Tutorial site at `novalang.dev`
5. Interactive playground (compile in browser via WASM-compiled Nova compiler)
6. Submit to TechEmpower benchmarks
7. Launch posts: HN, Lobsters, Reddit r/programming, dev.to, Twitter

**Amended 2026-11-27 (branch `claude/loving-archimedes-frtf5q-60`):**
Phase 6 follows `docs/phase-6-plan.md`, which the user approved on
2026-11-26 and whose §1 gives the gate this list lacks, within the scope
`docs/adr/0062-phase-6-scope.md` records. All seven items are in it: the
in-repository part of each is built and gated, and the external parts
(an audit firm, the TechEmpower pull request, the launch posts, a
domain, switching GitHub Pages on) are the user's, recorded, and do not
block 1.0. Item 5's playground is the Rust `nova`'s front end and WASM
backend, built for WebAssembly and run in the browser, as a spike of
2026-11-26 measured it; building the Nova compiler in `selfhost/` for
WASM, which ADRs 0048 and 0061 mapped here, is on the backlog. Item 4's
site is on GitHub Pages until there is a domain. The phase's release is
`1.0.0`, in place of the `v0.6.0` that §7 would give it.

**Amended 2026-11-29 (branch `claude/loving-archimedes-frtf5q-61`, ADR
0063):** item 5 is built
(`docs/superpowers/specs/2026-11-28-phase-6-1-the-playground-design.md`):
the playground compiles Nova in the browser with the Rust `nova`'s own
front end and WASM backend, built for WebAssembly as the unpublished
crate `nova-playground`, the compiler in a worker and each program in a
sandboxed frame, with no network. In CI its compiler is 657,316 bytes
gzipped and compiles hello world in 82.2 ms in Chromium, and every depth
case at 128 survives, within ADR 0062's limits. The page is a CI
artifact until item 4's site carries it.

**Amended 2026-11-30 (branch `claude/loving-archimedes-frtf5q-62`, ADR
0064):** item 2's freeze has its rules
(`docs/superpowers/specs/2026-11-29-phase-6-2-the-stability-policy-design.md`):
`docs/stability.md` says what each 1.x release keeps working from
`1.0.0` and how each part may change, and `docs/rfcs/README.md` makes
"RFC for any breaking change" a process that, from `1.0.0`, covers every
change that enters or changes the promise. Snapshot tests of std's
public signatures and of every command's `--help` fail a pull request
that changes either until its snapshots are updated. `SECURITY.md`, a
part of item 1's in-repository hardening, asks for reports through
GitHub's private reporting, which the user switches on. The freeze holds
from `1.0.0`.

**Amended 2026-12-04 (branch `claude/loving-archimedes-frtf5q-63`, ADR
0065):** item 2's freeze has its remedy
(`docs/superpowers/specs/2026-12-01-phase-6-3-before-the-freeze-design.md`):
`@deprecated("note")` marks a public item that is to go, each use
outside its module gives the warning E0106, with the note, on every
target, and `nova doc` and the language server show it, so std can
deprecate an item for two minor releases before a major version or an
edition removes it, as `docs/stability.md` says. Before the freeze the
two bugs ADR 0061 kept are fixed in both compilers, std's bodies seeing
a program's impls and float `%` failing on every backend, and so is
issue #3: `nova run` finds libm's functions on Linux.

**Amended 2026-12-06 (branch `claude/loving-archimedes-frtf5q-64`, ADR
0066):** the plan's P9 has `std/regex`
(`docs/superpowers/specs/2026-12-05-phase-6-4-std-regex-design.md`):
regular expressions written in Nova, a Pike VM on both targets and in
the playground, imported with `import regex`. In place of the module
index's "PCRE-compatible" it reads a documented subset of Perl's syntax,
as Rust's `regex` crate reads it, without backreferences or look-around,
each left-out form an error that names it; its classes and `(?i)` are
ASCII, its offsets count characters, and matching takes time linear in
the text. Its answers equal the `regex` crate's on a fixed-seed corpus,
natively and under Node, and the name `regex` is std's, as `dom` and
`ui` are.

**Amended 2026-12-10 (branch `claude/loving-archimedes-frtf5q-65a`, ADR
0067):** the plan's P9 has its client, over plain HTTP, and handlers
that await
(`docs/superpowers/specs/2026-12-08-phase-6-5a-the-http-client-and-handlers-that-await-design.md`):
`get`, `post` and `ClientRequest` in `std/http`, native only, returning
the server's own `Response`, with redirects, one deadline and size
limits, and a handler that is an `async fn`, `fn(Request) -> Future<Response>`,
which the server awaits under the request's deadline. A host name is
looked up on a thread of the runtime's that touches no Nova object.
HTTPS waits for 6.5b, with its own spec, by the user's H1.

**Amended 2026-12-13 (branch `claude/loving-archimedes-frtf5q-65b`, ADR
0068):** the plan's P9 has its client speak HTTPS
(`docs/superpowers/specs/2026-12-11-phase-6-5b-https-for-the-http-client-design.md`):
an `https` URL is sent over TLS 1.3 or 1.2 by `rustls` in the runtime,
the server's certificate checked against Mozilla's root certificates from
`webpki-roots`, which each program that uses the client carries; a
redirect from `https` to `http` is refused, and no API changes. Every
native program is now linked without the code it never reaches, so TLS
costs only the programs that use the client.

**Amended 2026-12-18 (branch `claude/loving-archimedes-frtf5q-66`, ADR
0069):** the plan's 6.6 hardens the repository for an audit
(`docs/superpowers/specs/2026-12-13-phase-6-6-hardening-design.md`): a
threat model and the inventories of `unsafe` code and of dependencies in
`docs/security/`, each held by a test; `#![forbid(unsafe_code)]` in every
crate with no `unsafe`; fuzz targets on fixed seeds in `cargo test`; a
dependency check, `cargo-deny`, in CI; `THIRD-PARTY-NOTICES` in the
release archive; the workflows' token read-only but where a job writes,
every action pinned by its commit, and the release's files attested. No
external audit has been done.

**Amended 2026-12-20 (branch `claude/loving-archimedes-frtf5q-67a`, ADR
0070):** the plan's 6.7 is three pull requests
(`docs/superpowers/specs/2026-12-19-phase-6-7a-missing-docs-design.md`):
6.7a, Rust's documentation; 6.7b, the error index, each diagnostic's
link and `std/dom` in std's documentation; 6.7c, the references. 6.7a
does the Rust part of the plan's documentation gate: every public item
of the Rust library crates has a doc comment, `missing_docs` denied at
each library's root and held by a test, and CI checks the docs with
rustdoc, warnings denied.

**Amended 2026-12-22 (branch `claude/loving-archimedes-frtf5q-67b`, ADR
0071):** the plan's 6.7 is four pull requests
(`docs/superpowers/specs/2026-12-20-phase-6-7b-the-error-index-design.md`):
6.7a and 6.7c as above; 6.7b, the error index and each diagnostic's
link; 6.7b2, `std/dom` in std's documentation. 6.7b does the error
index's part of the plan's documentation gate: `docs/errors/` has a page
for every code a diagnostic carries, with an example that gives it and
a fix that compiles clean, held by tests, E0091 the one page without an
example; every rendered diagnostic with a code ends with a link to its
page, and the language server sends the same address as
`codeDescription`.

**Amended 2026-12-23 (branch `claude/loving-archimedes-frtf5q-67b2`, ADR
0072):** 6.7b2, `std/dom` in std's documentation
(`docs/superpowers/specs/2026-12-23-phase-6-7b2-std-dom-design.md`), is
done: std's documentation site holds `std/dom`, documented from a WASM
analysis of std, with signatures linked to std's other pages; its
examples are built for WebAssembly by a test, and its outline is among
the stability snapshots. This meets §7's documentation of the new public
surface for `std/dom`, which ADR 0047 left to its source.

**Amended 2027-01-01 (branch `claude/loving-archimedes-frtf5q-67c0`, ADR
0073):** 6.7c0, fixes before the references
(`docs/superpowers/specs/2026-12-25-phase-6-7c0-fixes-before-the-references-design.md`),
is done, and 6.7 is six pull requests: 6.7c is the command and
`nova.toml` references, and 6.7c2 the language reference. In both
compilers, integer division by zero panics on every backend, a shift's
amount is taken modulo 64, `main` returns nothing, and text that the
parser and the lexer read by guessing is refused, as is a name declared
twice in one list. A value whose type is not yet known is no longer taken
for one that never comes, and a `match` whose arms all have guards is
refused whatever its value's type, unless the value never comes (added
2027-01-01). The companions' notes say what each means
for their text.

---

## 4. Files in This Spec Bundle

This master file references these companions. Read them in order during implementation:

| File | Purpose | When |
|---|---|---|
| `00-MASTER-SPEC.md` | This file | Always |
| `10-LEXER.md` | Token spec, lexer rules | Phase 0 |
| `11-PARSER.md` | Grammar, parser approach | Phase 0 |
| `12-TYPESYSTEM.md` | Type rules, inference algorithm | Phase 1 |
| `13-RUNTIME.md` | GC, async, FFI | Phase 1–2 |
| `14-CODEGEN.md` | LLVM/Cranelift/WASM backends | Phase 1, 4 |
| `20-STDLIB.md` | Stdlib API per module | Phase 2 |
| `30-FRONTEND.md` | UI / signals / WASM specifics | Phase 4 |
| `40-TOOLING.md` | CLI, formatter, LSP, package mgr | Phase 3 |
| `50-TESTING.md` | Test strategy, fixtures, CI | All |
| `60-EXAMPLES.md` | Reference example programs | All |

---

## 5. Conventions Claude Code Must Follow

### 5.1 Code style
- Rust: `cargo fmt`, `cargo clippy --all-targets --all-features -- -D warnings` must pass
- All public Rust items have rustdoc
- Errors implement `std::error::Error` + `thiserror` derive
- No `unwrap()` outside tests; use `expect("reason")` or proper error propagation
- All async fn return concrete `Future` types (no `async-trait` unless necessary)

### 5.2 Testing
- Every new module ships with unit tests in `#[cfg(test)] mod tests`
- Snapshot tests via `insta` for parser, type errors, formatter output
  **Amended 2026-10-07 (branch `phase-3-1-formatter`):** the formatter's
  tests compare each whole output with an exact string written beside its
  input, rather than an `insta` snapshot, and also check that formatting the
  output again changes nothing
  (`docs/superpowers/plans/2026-10-07-phase-3-1-formatter.md`, decision 14).
- Integration tests in `tests/` use `assert_cmd` to run `nova` binary
- Property tests via `proptest` for parser, lexer, JSON
- Fuzz targets in `fuzz/` for parser, lexer, JSON, regex
  **Amended 2026-10-06 (branch `phase-2-closeout`):** there is no `fuzz/`
  directory; `docs/adr/0025-phase-2-boundary.md` maps fuzz targets to Phase 6.
  **Amended 2026-12-18 (branch `claude/loving-archimedes-frtf5q-66`, ADR
  0069):** the fuzz targets are tests in `cargo test`, on fixed seeds, in
  `crates/nova-cli/tests/fuzz.rs`: the lexer and the parser in process,
  and JSON, regex and `std/http`'s parsers through generated Nova
  programs; still no `fuzz/`, `cargo fuzz` or nightly toolchain.

### 5.3 Errors (user-facing)
- Style: Elm/Rust quality. Every error has:
  - Code (e.g. `E0042`)
  - Title (one line)
  - Source span with caret pointer
  - Explanation paragraph
  - Suggestion / fix-it (if applicable)
  - Link to docs
- Implement via `nova-diagnostics` crate using `codespan-reporting` + custom renderer
- **Amended 2026-12-22 (branch `claude/loving-archimedes-frtf5q-67b`, ADR
  0071):** the "Link to docs" is the last note a diagnostic prints, `see
  <url>`, its code's page in the error index, `docs/errors/<CODE>.md`
  (published by 6.8 at `errors/<CODE>.html`); the explanation and the
  fix are on the page, and the terminal shows the code, the title, the
  span and caret, the notes, the fixes and the link.

### 5.4 Commits
- Conventional commits: `feat:`, `fix:`, `chore:`, `docs:`, `refactor:`, `test:`
- One logical change per commit
- Commit body explains WHY

### 5.5 Documentation order in code
For every module/file:
1. Module-level rustdoc explaining purpose
2. Public types
3. Public functions
4. Private impl
5. Tests at bottom

### 5.6 Don't do these
- Don't add dependencies without justification in commit message
- Don't write benchmarks before correctness tests
- Don't optimize before profiling
- Don't add features outside the current phase's gate criteria
- Don't change locked decisions in Section 1 — open an ADR instead

---

## 6. Bootstrap Dependencies (Rust crates, FINAL list)

Add these to workspace `Cargo.toml`. Versions current as of 2026 — verify and pin.

```toml
[workspace]
members = ["crates/*"]
resolver = "2"

[workspace.package]
edition = "2021"
rust-version = "1.78"
license = "MIT OR Apache-2.0"
repository = "https://github.com/novalang/nova"

[workspace.dependencies]
# Parsing & errors
chumsky = "0.10"
ariadne = "0.4"
codespan-reporting = "0.11"
logos = "0.14"           # alternative lexer if chumsky lex too slow
thiserror = "1.0"
anyhow = "1.0"

# Compiler infra
salsa = "0.18"           # incremental computation
indexmap = "2"
smol_str = "0.2"
rustc-hash = "1.1"

# Codegen
inkwell = { version = "0.4", features = ["llvm17-0"] }
cranelift = "0.105"
cranelift-module = "0.105"
cranelift-jit = "0.105"
cranelift-object = "0.105"
wasm-encoder = "0.215"
walrus = "0.22"

# Runtime
tokio = { version = "1", features = ["full"] }
httparse = "1.10"        # std/http parsing; hyper's own runtime is unavailable here, see docs/adr/0019
ring = "0.17"

# Tooling
tower-lsp = "0.20"
clap = { version = "4", features = ["derive"] }
rustyline = "14"

# Testing
insta = "1"
proptest = "1"
assert_cmd = "2"
criterion = "0.5"

# Misc
serde = { version = "1", features = ["derive"] }
serde_json = "1"
toml = "0.8"
tracing = "0.1"
tracing-subscriber = "0.3"
```

**Amended 2026-10-06 (branch `phase-2-closeout`): eight crates in this list
are not in `Cargo.lock`, and no crate depends on them.**
- `chumsky`: the parser is hand-written;
  `docs/adr/0025-phase-2-boundary.md` decides it stays.
- `salsa`: ADR 0025 maps it to Phase 3.
- `inkwell`: the LLVM backend emits textual IR, which `nova-driver` compiles
  with `clang` or `llc`.
- `tokio`: `std/task` runs on Nova's own single-threaded executor
  (`docs/adr/0009-async-execution-model.md`).
- `wasm-encoder` and `walrus`: for Phase 4's WASM backend, position 1.
- `tower-lsp` and `rustyline`: for Phase 3's language server and REPL,
  positions 4 and 7.

**Amended 2026-10-08 (branch `phase-3-2-lsp-core`):** the language server
uses `lsp-server` 0.7.8, pinned, and `lsp-types` 0.97, not `tower-lsp`
0.20, whose last release was 2023's (ADR 0029). The dependency list's
`tower-lsp` line above is that plan.

The workspace `Cargo.toml` also declares three dependencies no crate uses:
`chumsky = "0.9"`, `rustyline = "14"` and `serde_json = "1"`.

**Amended 2026-10-11 (branch `claude/loving-archimedes-frtf5q`):**
`nova-doc` renders Markdown with `pulldown-cmark` 0.13.4, pinned, which
brings `pulldown-cmark-escape` and `unicase` (ADR 0034). `nova-doc` also
uses `serde_json`, which `nova-cli`, `nova-index` and `nova-lsp` already
used, so of the three dependencies the paragraph above names, only
`chumsky` and `rustyline` are unused.

**Amended 2026-10-13 (branch `claude/loving-archimedes-frtf5q`):** Phase
3 closed without `salsa`: the language server re-checks whole programs
within its budgets (ADR 0029), and `docs/adr/0037-phase-3-boundary.md`
closes ADR 0025's mapping. The workspace `Cargo.toml` also declares
`toml = "0.8"`, which no crate uses since `nova-pm` dropped it, so the
unused declarations are `chumsky`, `rustyline` and `toml`.

**Amended 2026-10-14 (branch `claude/loving-archimedes-frtf5q`):** Phase 4's
backend uses `wasm-encoder` 0.243.0, pinned, and validates with `wasmparser`
0.243.0 in tests only; each is the last release that declares a minimum Rust
under 1.78. There is no `walrus` (ADR 0038, ADR 0039).

---

## 7. Definition of Done (per phase)

A phase is DONE when:
1. All listed crates compile + pass CI
2. All gate criteria met with reproducible commands
3. Documentation written for new public surface
4. CHANGELOG.md updated
5. ADR written for any decision deviating from this spec
6. Tag a milestone release: `v0.{phase}.0`

---

## 8. What Claude Code Should Do First

When starting fresh:

```
1. Read 00-MASTER-SPEC.md (this file) end to end
2. Read 10-LEXER.md
3. Create the folder structure in Section 2
4. Create root files (Cargo.toml, rust-toolchain.toml, README, LICENSEs, .gitignore)
5. Create empty crate skeletons for all crates listed (lib.rs with module-level doc only)
6. Set up CI workflow (.github/workflows/ci.yml)
7. Implement nova-diagnostics first (everything else depends on it)
8. Implement nova-lexer following 10-LEXER.md
9. Run tests, commit
10. Move to nova-parser following 11-PARSER.md
```

Do not ask the user for approval between steps. Commit frequently. If blocked, write a SCRATCHPAD.md note and continue with the next independent task.

---

## 9. Recorded Drift Against `examples/` (added 2026-09-01, branch `std-http-parsing`)

Not a locked decision and not a rewrite of Section 2 above, which stays as
originally written — two facts about the tree noticed while building
`std/http`, measured against `examples/` rather than recalled, and recorded
here because neither is this increment's to fix.

**The third example's number and name have drifted from Section 2's tree.**
Section 2 above names `examples/03-http-server/`, and
`nova-spec/60-EXAMPLES.md` §3 names it too — the drift is in **two** spec
files, not one. `examples/` on disk holds `03-producer-consumer` instead.
Neither file is corrected by this note; a reader who needs the current
mapping should read `examples/` itself rather than either spec's tree.

**No example on disk has the README `60-EXAMPLES.md` §9 requires.** That
section's per-example template applies to every entry, and none of
`examples/01-hello-world`, `examples/02-fibonacci` or
`examples/03-producer-consumer` has a `README.md` at all — checked directly
(`ls examples/*/README.md` matches nothing), not assumed from one example
and generalised to the rest.

[Amended 2026-09-10, branch `examples-05-json-api`: one example on disk now has
that README. `examples/05-json-api/README.md` follows
`60-EXAMPLES.md` section 9's template. **The population changed, not the
check** — the paragraph above was measured against every entry under
`examples/` at its own date and was right about each of them; a fourth entry
was added, and `01-hello-world`, `02-fibonacci` and `03-producer-consumer`
still have no `README.md`. Nothing here brought them into line. The durable
check is `ls examples/*/README.md` against `ls -d examples/*/`, not this note.
Also worth knowing before sweeping for this claim: the version of it in
`60-EXAMPLES.md` section 9 wraps across a line break, so a line-oriented `grep`
for the phrase missed it there entirely — until that section's own 2026-09-10
amendment quoted the phrase on one line and thereby changed what such a `grep`
finds. Flatten before concluding a wrapped claim is absent, and re-measure
rather than trusting a count written into the file it counts.]

[Amended 2026-09-10, branch `examples-05-json-api`: the tree drift recorded
above is not narrowed by that addition. Section 2's tree above and
`60-EXAMPLES.md` section 3 both still name `examples/03-http-server/` while
`examples/` holds `03-producer-consumer`, and adding `05-json-api` touched
neither. Section 2's tree does name `05-json-api/`, so that entry of it is no
longer ahead of the disk.]

[Amended 2026-10-04, branch `examples-03-http-server`: `examples/03-http-server/`
now exists, beside `examples/03-producer-consumer/`, so Section 2's
`03-http-server/` entry is no longer ahead of the disk either. Slot 03 now
holds two entries; nothing was renumbered, by the user's decision of
2026-10-04. A second example now has the §9 README,
`examples/03-http-server/README.md`; `01-hello-world`, `02-fibonacci` and
`03-producer-consumer` still have none. The durable checks are still
`ls -d examples/*/` and `ls examples/*/README.md`, not this note.]

[Amended 2026-10-05, branch `examples-04-todo-cli`: `examples/04-todo-cli/` now
exists, so Section 2's `04-todo-cli/` entry is no longer ahead of the disk
either. A third example now has the §9 README, `examples/04-todo-cli/README.md`.
The durable checks are unchanged.]
