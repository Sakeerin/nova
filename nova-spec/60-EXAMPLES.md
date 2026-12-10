# 60 — Reference Examples

> Phase: parallel with each phase
> Location: `examples/`

These are the canonical programs that gate phase completion. Implement each as a full Nova project with `nova.toml`, `src/`, `tests/`, and `README.md`.

---

## 1. `01-hello-world` (Phase 1 gate)

**Goal:** Smallest working program.

`src/main.nova`:
```nova
import std/fmt { println }

fn main() {
    println("Hello, World!")
}
```

`README.md` covers: install, `nova run`, expected output.

**Gate:** `nova run` outputs `Hello, World!\n`

---

## 2. `02-fibonacci` (Phase 1 gate)

**Goal:** Recursion + arithmetic + CLI args + pattern match.

`src/main.nova`:
```nova
import std/fmt { println }
import std/process { args }

fn fib(n: Int) -> Int {
    match n {
        0 => 0,
        1 => 1,
        n => fib(n - 1) + fib(n - 2),
    }
}

fn main() {
    let argv = args()
    let n = argv.get(1)
        .and_then(|s| s.parse::<Int>().ok())
        .unwrap_or(10)
    println("fib(${n}) = ${fib(n)}")
}
```

**Gate:** `nova run -- 20` outputs `fib(20) = 6765`

**Recorded 2026-10-05 (branch `examples-04-todo-cli`): this gate is met, by an
example written in today's Nova.** `nova run -- 20` in `examples/02-fibonacci`
prints `fib(20) = 6765`; with no argument it prints `fib(10) = 55`. It needed
`std/process`'s `args()` and `nova run`'s `--` pass-through, both added on that
branch (`docs/adr/0023-program-arguments.md`). The listing is unchanged; its
substitutions are in
`docs/superpowers/specs/2026-10-05-examples-04-todo-cli-design.md` §3.

---

## 3. `03-http-server` (Phase 2 gate)

**Goal:** stdlib http server works end-to-end.

`src/main.nova`:
```nova
import std/http
import std/log

async fn main() {
    log.init()

    let app = http.Server.new()
        .get("/", |_| http.Response.text("Hello from Nova!"))
        .get("/health", |_| http.Response.json({ "status": "ok" }))

    log.info("listening on :3000")
    app.listen("0.0.0.0:3000").await.unwrap()
}
```

**Gate:** `curl http://localhost:3000/` returns `Hello from Nova!`. Process exits cleanly on SIGTERM.

**Recorded 2026-09-01 (branch `std-http-parsing`), not fixed here: this
example's number and name have drifted from what `examples/` holds.** Both
this section and `00-MASTER-SPEC.md` §2's tree name `03-http-server` — the
drift is in two spec files, not one — while `examples/` on disk holds
`03-producer-consumer` instead. Measured directly (`ls examples/`), not
recalled.

**Recorded 2026-10-04 (branch `examples-03-04-inventory`): this listing does
not compile as written, and its first gate clause is reachable in today's Nova
anyway.** `nova check` stops on line 1, where `import std/http` is `P0001`.
Every construct the listing uses is inventoried, with its diagnostic and a route
that ran, in `docs/superpowers/specs/2026-10-04-examples-03-04-inventory.md`
§3. A `Server` router written in Nova served `Hello from Nova!` on
`0.0.0.0:3000` on this Windows host. The second clause is open: nothing defines what "exits cleanly
on SIGTERM" means, and the runtime observes no signal (§3.3 there). The listing
above is unchanged.

**Recorded 2026-10-04 (branch `examples-03-http-server`): the example now
exists, beside `examples/03-producer-consumer`, and "exits cleanly" now means
graceful.** `examples/03-http-server` serves `/` and `/health` through
`std/http`'s new `Server`. On SIGTERM or SIGINT (Ctrl+Break or Ctrl+C on
Windows) it stops accepting, finishes the requests already in flight, and
exits 0; a second signal ends it at once. That definition is the user's
decision of 2026-10-04, recorded in
`docs/superpowers/specs/2026-10-04-examples-03-http-server-design.md`, whose
§3 lists every substitution the example makes for the listing above. The
listing is unchanged, kept as the aspiration it was, as §5's is. This settles
the 2026-09-01 drift note above only in part: `03-http-server` now exists on
disk, and slot 03 holds two entries.

---

## 4. `04-todo-cli` (Phase 2 gate)

**Goal:** filesystem + collections + JSON + async.

`src/main.nova`:
```nova
import std/fs
import std/json
import std/process { args, exit }
import std/fmt { println, eprintln }

@derive(ToJson, FromJson, Clone)
record Todo {
    id: Int
    title: String
    done: Bool
}

const DB_PATH = "todos.json"

async fn load_todos() -> [Todo] {
    if !fs.exists(DB_PATH).await { return [] }
    let bytes = fs.read(DB_PATH).await.unwrap_or([])
    let s = String::from_utf8(bytes).unwrap_or("[]")
    json.parse(s)
        .and_then(|v| Vec::<Todo>::from_json(v))
        .unwrap_or([])
}

async fn save_todos(todos: [Todo]) {
    let s = json.stringify_pretty(todos.to_json(), 2)
    fs.write_string(DB_PATH, s).await.unwrap()
}

async fn main() {
    let argv = args()
    match argv.get(1).map(|s| s.as_str()) {
        Some("add") => {
            let title = argv.get(2).unwrap_or("untitled".to_string())
            let mut todos = load_todos().await
            let id = todos.iter().map(|t| t.id).max().unwrap_or(0) + 1
            todos.push(Todo { id, title, done: false })
            save_todos(todos).await
            println("added: ${id}")
        }
        Some("list") => {
            for todo in load_todos().await {
                let mark = if todo.done { "[x]" } else { "[ ]" }
                println("${mark} ${todo.id}: ${todo.title}")
            }
        }
        Some("done") => {
            let id = argv.get(2).and_then(|s| s.parse::<Int>().ok()).unwrap_or(0)
            let mut todos = load_todos().await
            for todo in &mut todos {
                if todo.id == id { todo.done = true }
            }
            save_todos(todos).await
        }
        _ => {
            eprintln("usage: todo {add <title> | list | done <id>}")
            exit(1)
        }
    }
}
```

**Gate:** Full CLI cycle works (add → list → done → list).

**Recorded 2026-10-04 (branch `examples-03-04-inventory`): this listing does
not compile as written, and the one thing today's Nova has no portable route
for is the program's arguments.** `nova check` stops on line 1, where
`import std/fs` is `P0001`. A program today's Nova accepts, using no FFI, ran
the add → list → done → list cycle on this Windows host, one process per
command, with each command read from a file instead of argv. `args()` does not
exist; a built exe on Windows can read argv only through FFI, and `nova run`
cannot pass arguments through. `exit(code)` exists only through FFI. The full
inventory is `docs/superpowers/specs/2026-10-04-examples-03-04-inventory.md`
§4. The listing above is unchanged.

**Recorded 2026-10-05 (branch `examples-04-todo-cli`): the example now exists,
and its gate passes.** `examples/04-todo-cli` runs the add → list → done → list
cycle under `nova run -- ...` and as a built executable, with `todos.json` in
the working directory. What the note above found missing now exists:
`std/process` gives `args()` and `exit(code)`, and `nova run [FILE] -- ARGS`
passes arguments through (`docs/adr/0023-program-arguments.md`). Two behaviours
differ from the listing by the user's decision of 2026-10-05: a `todos.json`
that does not parse is refused rather than overwritten, and `add`'s title is
every argument after it. Every substitution is in
`docs/superpowers/specs/2026-10-05-examples-04-todo-cli-design.md` §3. The
listing above is unchanged.

---

## 5. `05-json-api` (Phase 2 gate — benchmark)

**Goal:** Combine HTTP + JSON + state for benchmarking vs Bun.

**AMENDED 2026-09-03 (branch `phase-2-gate-benchmark`): this listing is
written in a Nova that does not exist, and its own benchmark methodology
does not run on this project's development host.** Measurably absent from
the language, each needed by the listing below: `@derive` (used here as
`@derive(ToJson, FromJson, Clone)`) is not implemented —
`nova-spec/20-STDLIB.md:548` calls it "a compiler builtin (Phase 2)",
deferred rather than shipped; `Map` has `keys()` and no `values()`
(`std/collections/lib.nova`), and the listing below calls `users.values()`;
the language has no String-to-number conversion reachable from user code —
`req.params.get("id").parse::<Int>()` below needs one, and the one
conversion of that shape that exists, `str_to_float`, is `STD_ONLY`,
reachable only from within `std/` modules, not from a program shaped like
this one; the `Handler` type this listing's `http.Server.get`/`.post` need
is `P0001` — `nova-spec/20-STDLIB.md:504`'s own
`pub type Handler = async fn(Request) -> Response` does not parse; and
there is no `?` operator and no turbofish, both used twice below
(`req.body_json::<User>()?`, `req.params.get("id").parse::<Int>()?`). Its
`BENCHMARK.md` destination below is unsatisfiable until this example
exists — `examples/` holds `01-hello-world`, `02-fibonacci` and
`03-producer-consumer`, no `05-json-api` — so the measured number this gate
asks for lives in `docs/benchmarks/` instead. Its own benchmark
methodology, `wrk -t8 -c200 -d30s`, does not run on this project's Windows
development host either: of `wrk`, `oha`, `bombardier`, `hey`, `ab`, `k6`
and `vegeta`, none is installed there, and `wrk` itself is POSIX-only.
`crates/nova-bench-http` and `docs/benchmarks/` exist because of that
gap — see `docs/benchmarks/README.md` for the procedure used instead and
`docs/benchmarks/http-fixed-response.md` for the one number it has
produced. The listing below stays as written, as the aspiration it always
was.

**Amended 2026-10-26 (branch `claude/loving-archimedes-frtf5q-50`):** the `?`
operator exists, on `Option` and `Result`, in 5.0a
(`docs/superpowers/specs/2026-10-26-phase-5-0-the-language-and-std-a-compiler-needs-design.md`
§3.3); it converts nothing, so the error types must be the same, and
`map_err` converts. Turbofish, `@derive` and the `Handler` alias are still
absent.

**AMENDED 2026-09-10 (branch `examples-05-json-api`): the example now exists,
and the gate this section names is still NOT met.** `examples/05-json-api/`
holds `src/main.nova`, a `README.md` and a `BENCHMARK.md`. It serves the same
three routes the listing below describes — `GET /users`, `POST /users` and
`GET /users/:id` — written in the language that exists rather than the one the
listing assumes: routing is a `match` over `req.method` and
`req.path.split("/")`, `impl FromJson for User` is written out by hand, and
response bodies are interpolated strings rather than `Map`-backed
`JsonValue`s, because `Map` iteration order is seeded per process and a test
over JSON text would flake between runs. **The decision the amendment above
records — that the listing below stays as written, as the aspiration it always
was — is not reopened here.** Each substitution and the diagnostic that
established it are in
`docs/superpowers/specs/2026-09-10-examples-05-json-api-design.md` section 3.

**The `BENCHMARK.md` sentence in the amendment above has fallen in both
halves.** `examples/05-json-api` exists, so `examples/` no longer holds only
the three folders that sentence lists; and `examples/05-json-api/BENCHMARK.md`
exists and carries the figure, so the measured number this gate asks for no
longer lives in `docs/benchmarks/` instead. `docs/benchmarks/` keeps its own
separate figure for `std/http`'s read-and-parse path, which is a different
subject and not comparable to this one — `BENCHMARK.md` says why, and
`docs/benchmarks/` remains the destination `00-MASTER-SPEC.md` section 3 asks
for.

**Measured 2026-09-10, and the gate is NOT met.** Against `/users`, the
endpoint this section's own methodology names, at a ten-user collection:
**455.5 req/sec** over a 494-byte body, no errors. `00-MASTER-SPEC.md` section
3's Phase 2 gate asks for 10k+, so this is short by a factor of roughly
twenty-two, and no record may read this figure as the gate being reached. Two
other collection sizes were taken beside it — empty at 3100.6 and twenty users
at 232.1 — and cost is linear in response bytes at roughly four microseconds
each; a quadratic-accumulation hypothesis was tested and refuted. Backend,
runtime profile, generator settings and route all belong to the figure and are
recorded beside it in `examples/05-json-api/BENCHMARK.md`, which is what to
read before citing it. **This section's own criterion, a ratio of at least 1.0
against Bun, is still unmeasured** — but Bun 1.3.0 is installed on this
project's development host, so that half is measurable rather than blocked,
which is a weaker thing to inherit than the `wrk` gap the amendment above
records.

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
withdrawn methodology. The paragraph above also states cost as linear in
response bytes at roughly four microseconds each; the whole-server marginal is
**0.60 to 0.95 microseconds per byte**, computed within each replicate, and
that figure is withdrawn with the rest.

**Correction to the amendment above: a String-to-number conversion IS
reachable from user code, and this increment did not add it.** That
amendment's evidence is sound as far as it goes — `str_to_float` is
`Builtin::STD_ONLY`, and so is `char_to_int`, both verified inside that
array's real bounds in `crates/nova-resolver/src/lib.rs` — but the conclusion
does not follow from it. `std/json` exposes `pub fn parse` and
`pub trait FromJson` with an `impl FromJson for Int`, so `parse("42")` followed
by `Int::from_json(v)` yields `42` from ordinary user code. That is what
`examples/05-json-api`'s `path_id` does, and
`json_api_example_serves_its_routes` in `crates/nova-cli/tests/run_tests.rs`
drives it both ways, through `GET /users/1` and through `GET /users/zz`.
**That route existed before this increment and went unnoticed; no credit for
adding it belongs here.** A hand-rolled digit walk over `String::chars()` is a
second route — more code, and it repeats the range check `Int::from_json`
already makes — so neither should be called *the* route. What the amendment
above has right, narrower than what it wrote: `parse::<Int>()` as the listing
spells it does not exist, and neither does turbofish.

**On struct update syntax this amendment corrects nothing, because the
amendment above claims nothing about it.** Checked against that amendment's
own text rather than inherited from a summary of it: the features it names as
measurably absent, each needed by the listing, are `@derive`, `Map::values()`,
a String-to-number conversion, the `Handler` type alias, `?` and turbofish.
Struct update syntax is not among them, and it works — the listing below writes
`User { id, ..user }`, and `tests/runtime/records.nova` executes
`Point { x: 100, ..q }` against a golden `r = (100, 24)`, so the overridden
field and the inherited one are both driven by a fixture that runs. If a later
increment amends that list, re-read it rather than this sentence. Two tracked
records do get it wrong, and each is corrected where it sits rather than here:
`CHANGELOG.md`'s `[0.2.0-alpha.2]` prose names struct update syntax among what
the language lacks, corrected there under `[Unreleased]`; and this increment's
own design document says *this* amendment listed it, corrected at both of its
sites. That is the population searched — tracked files, both spellings
(hyphenated and not), flattened first because this repo's prose wraps — and not
a claim that no other record says it.

**Amended 2026-10-26 (branch `claude/loving-archimedes-frtf5q-50`):** the `?`
operator exists, on `Option` and `Result`, in 5.0a
(`docs/superpowers/specs/2026-10-26-phase-5-0-the-language-and-std-a-compiler-needs-design.md`
§3.3); it converts nothing, so the error types must be the same, and
`map_err` converts. Turbofish, `@derive` and the `Handler` alias are still
absent.

**What the amendment above still has right, and this increment left open.**
`@derive` is not implemented — an unknown attribute is `E0082`, and the message
lists what the resolver's `KNOWN_ATTRIBUTES` holds — `test` alone at this
amendment's date, so read that constant in `crates/nova-resolver/src/lib.rs`
rather than this sentence. `Map` has `keys()` and no `values()`
(`std/collections/lib.nova`), so this example walks
ids ascending from 1 instead of iterating values. The `Handler` type alias
still does not parse, so there is nothing for `Server.get`/`.post` to be built
on. There is no `?` operator. None of those moved here.

**Amended 2026-10-26 (branch `claude/loving-archimedes-frtf5q-50`):** the `?`
operator exists, on `Option` and `Result`, in 5.0a
(`docs/superpowers/specs/2026-10-26-phase-5-0-the-language-and-std-a-compiler-needs-design.md`
§3.3); it converts nothing, so the error types must be the same, and
`map_err` converts. Turbofish, `@derive` and the `Handler` alias are still
absent.

**Recorded 2026-10-04 (branch `examples-03-04-inventory`): the `Handler` alias
is not what stands between `std/http` and a `Server.get`.** It still does not
parse. But a router over `fn(Request) -> Response` fields, written in today's
Nova, served §3's routes on this Windows host, and an async handler held as
`fn(Request) -> Future<Response>` and awaited at dispatch also ran, though not
served over HTTP. Neither needs the alias. This listing's own handlers are
`async |..|` closures, and async closures do not exist: `nova check` stops on
them with `P0001`, found `async`. So its `.get`/`.post` calls would not compile
as written even on a router that takes async handlers; what ran in their place
is a named `async fn` held in the field. See
`docs/superpowers/specs/2026-10-04-examples-03-04-inventory.md` §3.1 and §3.2.

**Recorded 2026-10-04 (branch `examples-03-http-server`): `std/http` now has
a `Server` with `get`.** The sentence above that there is "nothing for
`Server.get`/`.post` to be built on" is no longer true of `get`; `post` still
does not ship, and this listing's `async |..|` handlers still do not parse.
Separately, two citations in the 2026-09-03 amendment above were already stale
and are corrected here rather than edited in place. The `@derive` sentence it
cites as `nova-spec/20-STDLIB.md:548` is in that file's §7 ("`@derive` for
ToJson/FromJson is implemented as a compiler builtin (Phase 2)"), and the
`pub type Handler` line it cites as `:504` is in §6's code block. Both are
given by section here because that file's line numbers move whenever §6 gains
a note.

**Amended 2026-12-10 (branch `claude/loving-archimedes-frtf5q-65a`, ADR
0067): `std/http`'s handlers are `fn(Request) -> Future<Response>`.** From
6.5a a handler is an `async fn` from a `Request` to a `Response`, passed by
its name, or a closure that calls one, and `Server` awaits it, so a handler
can await, the HTTP client among what it awaits (`nova-spec/20-STDLIB.md`
§6). This listing's `async |..|` closures still do not exist, and a closure
that returns a `Response` itself, as §3's listing writes its handlers, is
now E0010; `examples/03-http-server` writes its two as `async fn`s. The
listings are unchanged.

**AMENDED 2026-09-11: this section's own criterion, the ratio against Bun,
is no longer unmeasured.** Four cells, two replicates each, `/users`, a
ten-user collection, 200 connections, 30s after a 5s warmup, pinned and
unpinned both measured rather than one chosen: pinned Nova over pinned Bun
(the headline) is **0.116 – 0.204**; unpinned Nova over unpinned Bun is
**0.185 – 0.231**. Combined, the measured ratio is 0.116 to 0.231 — short
of the ≥ 1.0 this section asks for by roughly **4.3x to 8.6x**. Pinning
does not move the verdict — each side's pinned and unpinned ranges overlap
— and the wire framing biases the ratio in Nova's favour (Bun's response
head carries one more header than Nova's for the same body), which does
not change the outcome at this margin. **The gate is still NOT met.** Full
account, including each side's identity, the affinity read-back and the
equivalence check the ratio depends on, in
`examples/05-json-api/BENCHMARK.md` and `docs/benchmarks/README.md`.

**AMENDED 2026-09-12 (branch `remeasure-after-fast-path`): this section's
ratio against Bun is re-measured against a binary built from `stringify`'s
scalar fast path, and remains short.** Four cells, two replicates each,
the same method as the amendment above, against `json-api.exe` at
**690,688 bytes** (690,176 before), with the equivalence check re-run
first and all nine exchanges still matching on status and body bytes:
pinned Nova over pinned Bun is now 0.230 – 0.272 and unpinned is 0.234 –
0.242, combined **0.230 to 0.272** — short of the ≥ 1.0 this section asks
for by roughly **3.7x to 4.4x** rather than 4.3x to 8.6x. Part of the old
lower bound's apparent gain was Bun's own variance rather than Nova's: the
withdrawn 0.116 was computed against a Bun reading far above its other
three pinned-cell samples, and this session's two pinned Bun cells agree
to within 10 req/sec of each other. `00-MASTER-SPEC.md` §3's absolute
criterion, re-measured the same way, is 2868.2 to 3392.4 req/sec at ten
users over six fresh-process readings -- matching the six the earlier range
came from -- short by roughly 2.9x to 3.5x. **The gate is still NOT met on
either criterion.** Full account, including the four-cell matrix and the
compiled decomposition re-run, in `examples/05-json-api/BENCHMARK.md`.

**Amended 2026-10-02 (gate-remeasure):** the same four-cell matrix on `main`
at `5efcc2e`, with the equivalence check re-run first and all nine exchanges
matching:
- **this section's ratio:** pinned Nova over pinned Bun is 0.70–0.79, and
  unpinned 0.79–0.81. That is still short of 1.0, by 1.24x to 1.43x.
- **`00-MASTER-SPEC.md` §3's absolute criterion:** met unpinned at
  10250.0–10382.4 req/sec, a thin margin on two readings; not met pinned at
  8424.0–8520.1. Pooled, it is 8424.0–10382.4, straddling 10k.

**The gate is still NOT met**, because the ratio fails. Full account in
`examples/05-json-api/BENCHMARK.md`, "AMENDMENT 2026-10-02 (gate-remeasure)".

**Amended 2026-10-02 (gate-remeasure-2):** the same four-cell matrix on
`main` at `cdaea7e`, three replicates per cell, with the equivalence check
re-run first and all nine exchanges matching:
- **this section's ratio:** unpinned Nova over unpinned Bun is 0.854–0.976,
  short of 1.0, with the ranges disjoint. Pinned it is 0.715–1.334,
  straddling 1.0, because Bun's pinned readings spread 1.65x.
- **`00-MASTER-SPEC.md` §3's absolute criterion:** met in all six readings,
  pinned 10986.5–12403.2 req/sec and unpinned 10768.5–12126.4.

**The gate is still NOT met**, because the ratio is not. Full account in
`examples/05-json-api/BENCHMARK.md`, "AMENDMENT 2026-10-02 (gate-remeasure-2)".

**Amended 2026-10-02 (gate-remeasure-3):** the same four-cell matrix on
`main` at `012ca55`, three replicates per cell, with the equivalence check
re-run first and all nine exchanges matching:
- **this section's ratio:** pinned Nova over pinned Bun is 0.886–0.993,
  short of 1.0, with the ranges disjoint. Unpinned it is 0.891–1.076,
  straddling 1.0; round by round 1.049, 0.979 and 0.935.
- **`00-MASTER-SPEC.md` §3's absolute criterion:** met in all six readings,
  pinned 17682.5–18528.1 req/sec and unpinned 17400.4–20014.4, on a run
  where every cell, Bun's included, ran much faster than before.

**The gate is still NOT met**, because the ratio is not. Full account in
`examples/05-json-api/BENCHMARK.md`, "AMENDMENT 2026-10-02 (gate-remeasure-3)".

**Amended 2026-10-03 (gate-remeasure-4):** the same four-cell matrix on
`main` at `7f2b85e`, six rounds per cell, with the equivalence check re-run
first and all nine exchanges matching:
- **this section's ratio:** pinned Nova over pinned Bun is 0.708–1.334,
  straddling 1.0; round by round Nova was ahead in four rounds of six.
  Unpinned it is 0.822–1.279, also straddling; Nova was ahead in five
  rounds of six. Over the first three rounds alone, pinned was
  1.010–1.269, wholly above 1.0.
- **`00-MASTER-SPEC.md` §3's absolute criterion:** met in all twelve
  Nova readings, pinned 12010.9–14557.6 req/sec and unpinned
  13200.4–15506.7.

**The gate is still NOT met**, because the ratio is not established. Full
account in `examples/05-json-api/BENCHMARK.md`, "AMENDMENT 2026-10-03 (gate-remeasure-4)".

**Amended 2026-10-03 (gate-ratio-criterion):** how this section's ratio is
judged is now decided in `docs/adr/0021-gate-ratio-paired-rounds.md`.
- **A run takes twelve rounds.** Each round is one Nova and one Bun reading
  back to back, pinned to core 0, and the order alternates between rounds.
- **A margin for wire framing.** A round counts for Nova only if Nova's
  req/sec is at least *m* times Bun's, where *m* is Bun's response bytes
  over Nova's, never below 1.0, re-measured each run. On the sizes last
  measured *m* is about 1.055, because Bun's `Date` header favours Nova.
- **The verdict:** met if Nova clears the margin in 10 or more of the 12,
  not met if it falls short in 10 or more, and inconclusive otherwise.
- **Unpinned rounds** are run and reported, and do not decide.

The range-extremes reading every ratio measurement above used is no longer
the criterion. Those measurements are not re-judged.

**Amended 2026-10-03 (gate-remeasure-5):** the first run judged under
`docs/adr/0021-gate-ratio-paired-rounds.md`, on `main` at `1972b37`, with
the equivalence check re-run first and all nine exchanges matching:
- **this section's ratio: inconclusive.** Nova's response was 676 bytes
  and Bun's 713, so the margin is about 1.0547. Nova cleared it in 8 of the
  12 pinned rounds; 10 were needed. It was faster in plain req/sec in all
  12, at 1.025–1.161 round by round. Unpinned, which does not decide, it
  cleared the margin in 9 of 12.
- **`00-MASTER-SPEC.md` §3's absolute criterion:** met in all 24 Nova
  readings, pinned 13086.8–25031.1 req/sec and unpinned 13463.0–24419.0.
  The upper ends are from rounds 9 and 10, when every reading, Bun's
  included, ran faster.

**The gate is still NOT met**, because the ratio is inconclusive. Full
account in `examples/05-json-api/BENCHMARK.md`, "AMENDMENT 2026-10-03 (gate-remeasure-5)".

**Amended 2026-10-03 (gate-remeasure-6):** the second run judged under
`docs/adr/0021-gate-ratio-paired-rounds.md`, on `main` at `b24379e`, with
the equivalence check re-run first and all nine exchanges matching:
- **this section's ratio: inconclusive.** The margin was again about
  1.0547. Nova cleared it in 7 of the 12 pinned rounds; 10 were needed. Its
  pinned round ratios scattered from 0.907 to 1.517, and it was faster in
  plain req/sec in 8 of 12. Unpinned, which does not decide, it cleared
  the margin in all 12.
- **`00-MASTER-SPEC.md` §3's absolute criterion:** met in all 24 Nova
  readings, pinned 14455.1–22200.2 req/sec and unpinned 14589.1–22089.4.

**The gate is still NOT met**, because the ratio is inconclusive. Full
account in `examples/05-json-api/BENCHMARK.md`, "AMENDMENT 2026-10-03 (gate-remeasure-6)".

**Amended 2026-10-04 (gate-remeasure-7):** the third run judged under
`docs/adr/0021-gate-ratio-paired-rounds.md`, on `main` at `6fda78b`, with
the equivalence check re-run first and all nine exchanges matching:
- **this section's ratio: met.** The margin was again about 1.0547.
  Nova cleared it in all 12 pinned rounds; 10 were needed. Its pinned
  round ratios ran from 1.061 to 1.261, and it was faster in plain
  req/sec in all 12. Unpinned, which does not decide, it cleared the
  margin in all 12 too.
- **`00-MASTER-SPEC.md` §3's absolute criterion:** met in all 24 Nova
  readings, pinned 14198.0–16277.5 req/sec and unpinned 15128.3–16301.7.

**The gate is met**, on this development host. This run's pinned rounds
scattered far less than "(gate-remeasure-6)"'s, though not less than
"(gate-remeasure-5)"'s, for reasons not measured; the ADR judges each run
alone. This verdict is on the gate's own statement, a req/sec ratio,
judged by that ADR's method. It does not cover every bullet of the
methodology below: the load came from `nova-bench-http`, not `wrk -t8`,
because `wrk` does not run on this host, as the 2026-09-03 amendment above
records, though at the same 200 connections for 30 s; every reading was
warm, a fresh server measured for 30 s after a 5 s warmup, so no cold run
was measured; and `nova-bench-http` records no p50, p95 or p99 latency. Full account in
`examples/05-json-api/BENCHMARK.md`, "AMENDMENT 2026-10-04 (gate-remeasure-7)".

`src/main.nova`:
```nova
import std/http
import std/json
import std/sync { Mutex }
import std/collections { Map }
import std/log

@derive(ToJson, FromJson, Clone)
record User {
    id: Int
    name: String
    email: String
}

record AppState {
    users: Mutex<Map<Int, User>>
    next_id: Mutex<Int>
}

async fn main() {
    log.init()

    let state = AppState {
        users: Mutex.new(Map.new()),
        next_id: Mutex.new(1),
    }

    let app = http.Server.new()
        .get("/users", async |_| {
            let users = state.users.lock().await
            http.Response.json(users.values().to_json())
        })
        .post("/users", async |req| {
            let user = req.body_json::<User>()?
            let id = {
                let mut next = state.next_id.lock().await
                let id = *next
                *next += 1
                id
            }
            let with_id = User { id, ..user }
            state.users.lock().await.insert(id, with_id.clone())
            http.Response.json(with_id).status(201)
        })
        .get("/users/:id", async |req| {
            let id = req.params.get("id").parse::<Int>()?
            match state.users.lock().await.get(id) {
                Some(u) => http.Response.json(u),
                None => http.Response.status(404).text("not found"),
            }
        })

    log.info("listening on :3000")
    app.listen("0.0.0.0:3000").await.unwrap()
}
```

**Gate:** Benchmark vs Bun on same hardware shows ≥ 1.0x req/sec ratio. Document numbers in `examples/05-json-api/BENCHMARK.md`.

Benchmark methodology:
- `wrk -t8 -c200 -d30s http://localhost:3000/users`
- Same hardware, same kernel tuning
- Cold and warm runs
- Record p50, p95, p99 latency + req/sec

---

## 6. `06-counter-spa` (Phase 4 gate)

**Goal:** Smallest WASM frontend.

`src/main.nova`:
```nova
import nova/ui
import nova/ui/html { div, button, text }

component Counter() {
    let count = signal(0)

    view {
        div(class: "counter") {
            text("Count: ${count.value}")
            button(on_click: || count.update(|n| n + 1)) {
                text("+")
            }
            button(on_click: || count.update(|n| n - 1)) {
                text("-")
            }
        }
    }
}

fn main() {
    ui.mount(Counter, "#app")
}
```

`index.html`:
```html
<!DOCTYPE html>
<html>
<head><meta charset="utf-8"><title>Counter</title></head>
<body>
  <div id="app"></div>
  <script type="module" src="/app.js"></script>
</body>
</html>
```

**Gate:** `nova dev` opens browser, counter responds to clicks. Bundle size < 50 KB gzipped.

**Amended 2026-10-17 (branch `claude/loving-archimedes-frtf5q-44`):**
`examples/06-counter-spa` is built in 4.4 and differs from the above in
three places, each the API 4.3 built: `import ui` and `import
ui::html::{button, div}`, `count.value()`, and `mount("#app", Counter)`.
Its `index.html` loads `./app.js` as a module and calls `init()`, and it has
a `nova.toml` and a README. The gate is `nova build --target wasm` and
clicks in Chromium, since `nova dev` comes with 4.5; its `app.wasm` and
`app.js` are 21 KB gzipped (`docs/superpowers/specs/2026-10-17-phase-4-4-component-syntax-design.md` §8; ADR 0043).

**Amended 2026-10-18 (branch `claude/loving-archimedes-frtf5q-45`):** the
gate is now `nova dev`, as written above, but `nova dev` opens a browser
only with `--open`. CI's `browser` job starts `nova dev --port 0` in a copy of
`examples/06-counter-spa` and, through Playwright, clicks `+` and `-`;
edits `Count:` to `Clicks:` and sees the page reload with the change;
writes a type error and sees the overlay with the checker's message; and
restores the file and sees the overlay go and the page count again
(`tests/browser/dev.mjs`). The README runs the example with `nova dev`. Its
`app.wasm` and `app.js` are still 21 KB gzipped, by `flate2` at level 9
as `wasm_tests.rs` measures them
(`docs/superpowers/specs/2026-10-18-phase-4-5-router-and-nova-dev-design.md` §5.4; ADR 0044).

**Amended 2026-10-22 (branch `claude/loving-archimedes-frtf5q-48`):** the
Phase 4 gate's Lighthouse run measures this example in CI's `browser` job
(`tests/browser/lighthouse.mjs`): built with `nova build --target wasm`, a
debug build, and served from a static server, `/` gets three runs of
Lighthouse 13.5.0's mobile preset, with its simulated throttling, for the
Performance category alone, and passes when the median of the three scores
is 95 or more. Where 4.8 was built, its median was 100: the prototype's
three runs each scored 100, with median FCP 679 ms, LCP 1,054 ms, TBT 0 ms
and CLS 0. When the step was run again, every median was 100, though single
runs went as low as 94 on this page and 93 on 07's `/`.
The size limit is 50 KiB, 51,200 bytes, as `wasm_tests.rs` has measured it
since 4.4: 21,070 bytes there, by `flate2`, and 20,997 by zlib at the same
level. With `--release` and binaryen's `wasm-opt` on `PATH`, `app.wasm`
drops from 40,491 bytes to 16,525, and the client to 11,974 by zlib;
CI drives that build too
(`docs/superpowers/specs/2026-10-22-phase-4-8-the-gate-and-v0.4.0-design.md`
§3, §4; ADR 0047).

---

## 7. `07-fullstack-blog` (Phase 4 gate)

**Goal:** End-to-end full-stack: SSR + hydration + DB + auth.

Structure:
```
07-fullstack-blog/
├── nova.toml
├── src/
│   ├── main.nova          # entry point
│   ├── routes/
│   │   ├── home.nova
│   │   ├── post.nova
│   │   ├── login.nova
│   │   └── admin.nova
│   ├── components/
│   │   ├── header.nova
│   │   └── post_card.nova
│   ├── db.nova            # SQLite via std/db
│   └── auth.nova
├── public/
│   └── styles.css
├── tests/
└── README.md
```

Features required:
- Home page lists posts (SSR)
- Post detail page (SSR + hydration for comments)
- Login form (client-side validation, server-side auth)
- Admin: create/edit/delete posts (protected by session)
- SQLite for storage
- Cookie-based sessions
- CSRF protection

**Gate:** All pages work, Lighthouse Performance > 95, full CRUD via admin UI, no XSS via untrusted input.

**Amended 2026-10-21 (branch `claude/loving-archimedes-frtf5q-47`):**
`examples/07-fullstack-blog`, the package `fullstack-blog`, is built in 4.7
and differs from the above where the user decided so (ADR 0046). Its posts
and comments live in memory and are written to `data/blog.json`, a JSON
file written whole and renamed into place, made from `data/seed.json` the
first time, and its users are in `data/users.json`, which
`fullstack-blog-server --set-password` writes the same way: not SQLite
(ADR 0038). Its `src/` is flat, since a nested module path is E0900:
`main.nova` is the client, built for WASM, which hydrates each page;
`server.nova` is the server, a `std/http` `Server` beside the built site,
which `nova build --ssr` builds into
`target/<profile>/fullstack-blog-server`; `app.nova`, the pages `home`,
`post`, `login` and `admin`, the components `header` and `post_card`, and
`forms`, the checks, are shared; `store`, in place of `db.nova`, and `auth`
are the server's; and `lib.nova` is the library its `tests/*.nova` reach
the server's modules through. It also has `index.html` and
`data/seed.json`, and its README follows §9. Every page hydrates whole, the
post's included, and every form works without JavaScript; the login is
checked in the client as it is typed and on the server against a
PBKDF2-HMAC-SHA256 hash, which `fullstack-blog-server --set-password`
writes; sessions are signed cookies, `HttpOnly` and `SameSite=Lax`; every
form carries a CSRF token; and anyone may comment. CI's `browser` job
drives it in Chromium (`tests/browser/blog.mjs`): every page hydrates in
place, the admin creates, edits and deletes a post through its pages, a
script in a title or a comment stays text, and a form without its token is
refused with `403`. Lighthouse is 4.8's. Its client, built without
`--release`, is 49,472 bytes gzipped
(`docs/superpowers/specs/2026-10-21-phase-4-7-fullstack-blog-design.md`
§6; ADR 0046).

**Amended 2026-10-22 (branch `claude/loving-archimedes-frtf5q-48`):**
"Lighthouse Performance > 95" is measured in CI's `browser` job
(`tests/browser/lighthouse.mjs`), with the bar the master spec's gate sets,
a median of 95 or more (ADR 0047): built with `nova build --ssr`, a debug
build, its server started on port 0 with the admin's password set, `/`,
`/posts/1` and `/login` each get three runs of Lighthouse 13.5.0's mobile
preset, with its simulated throttling, for the Performance category alone.
`/admin` needs the admin's session and is not measured. Where 4.8 was
built, each page's median was 100: the prototype's runs all scored 100,
with median LCP 1,803 ms for `/`, 1,652 ms for `/posts/1` and 1,651 ms for
`/login`, TBT at most 6 ms, and CLS at most 0.001; when the step was run
again, one run of `/` scored 93. The example has no size limit, by the
user's decision of 2026-10-22, and `blog.mjs` prints its client's size.
With `nova build --ssr --release` and binaryen's `wasm-opt` on `PATH`, its
`app.wasm` drops from 116,579 bytes to 57,179, and the client from 49,472
bytes gzipped by zlib to 27,510; CI drives that build through `blog.mjs` too
(`docs/superpowers/specs/2026-10-22-phase-4-8-the-gate-and-v0.4.0-design.md`
§3, §4; ADR 0047).

---

## 8. Additional Examples (post-Phase 6)

These extend the canonical set after 1.0 release:

| Folder | Demonstrates |
|---|---|
| `08-todomvc/` | Canonical TodoMVC for direct comparison with frameworks |
| `09-realworld-app/` | RealWorld spec implementation (auth, CRUD, routing, comments) |
| `10-game-2048/` | WASM perf showcase, animation |
| `11-cli-todo-tui/` | Terminal UI app (via std/tui added in v1.1) |
| `12-grpc-server/` | gRPC service (via std/grpc in v1.2) |
| `13-graphql-api/` | GraphQL server example |
| `14-microservice/` | Production microservice template with health, metrics, tracing |
| `15-static-blog/` | SSG-only output (Markdown → HTML at build time) |

---

## 9. Per-example README Template

Every example folder must have a `README.md` that follows this template:

```markdown
# <example name>

<one-line description>

## What this demonstrates
- Feature 1
- Feature 2

## Run it
\`\`\`bash
cd examples/<name>
nova run
\`\`\`

## Expected output
\`\`\`
...
\`\`\`

## Notes
<Anything tricky, links to relevant spec sections>
```

**Recorded 2026-09-01 (branch `std-http-parsing`), not fixed here: no
example on disk has this README yet.** Checked directly against every entry
under `examples/` rather than assumed from one — `01-hello-world`,
`02-fibonacci` and `03-producer-consumer` each lack a `README.md` entirely.
An earlier draft of the `std/http` design work named only the third of
these, which was true of it and misleading about the other two.

**AMENDED 2026-09-10 (branch `examples-05-json-api`): one example on disk now
follows this template, and the rest still do not.**
`examples/05-json-api/README.md` follows it — name, one-line description, What
this demonstrates, Run it, Expected output, Notes. **The population changed,
not the check.** The 2026-09-01 record above was measured against every entry
under `examples/` at its own date and was right about all of them; writing one
README added a fourth entry rather than correcting a wrong reading of the three
it names, and `01-hello-world`, `02-fibonacci` and `03-producer-consumer` still
have no `README.md` at all. Nothing here brought them into line, and a reader
should not take this note as saying otherwise. The durable check is
`ls examples/*/README.md` against `ls -d examples/*/`, not either paragraph.

**That 2026-09-01 sentence is also this project's clearest instance of the
line-oriented sweep hazard, and it belongs here rather than only in a ledger.**
Measured against this file as it stood before this amendment:
`grep -c 'no example on disk'` returned **0**, because "no" ends one line of
that sentence and "example" begins the next. Flattened — line endings collapsed
to spaces — the phrase was there exactly once. So a line-oriented sweep of this
very file reported the claim absent while the claim was present and stale.

**Writing that measurement down changed it, which is the other half of the
lesson.** The paragraph above quotes the phrase on a single line, so the same
`grep -c` returns **1** against this file now, and it lands on that paragraph
rather than on the sentence the paragraph is about — re-measured after the edit,
not predicted. A count taken of a document and then written into that document
stops being a count of it. Two things to carry: flatten before concluding a
wrapped claim is absent, since a `grep` miss over wrapped prose is not evidence
the claim is not there; and re-measure rather than trusting a figure recorded
inside the file it counts.

**Recorded 2026-10-04 (branch `examples-03-http-server`): a second example
follows this template.** `examples/03-http-server/README.md` does, beside
`examples/05-json-api/README.md`. `01-hello-world`, `02-fibonacci` and
`03-producer-consumer` still have no `README.md`. The durable check is still
`ls examples/*/README.md` against `ls -d examples/*/`.

**Recorded 2026-10-05 (branch `examples-04-todo-cli`): a third example follows
this template,** `examples/04-todo-cli/README.md`. The durable check is
unchanged.

**Recorded 2026-10-11 (branch `claude/loving-archimedes-frtf5q`): a fourth
example follows this template,** `examples/05-geometry/README.md`. It takes
`05-` because §6 to §8 reserve `06-` to `15-`. The durable check is
unchanged.

---

## 10. Test Coverage per Example

Every example must include:
- `tests/` folder with at least one integration test
- A line in the workspace CI matrix that runs `nova test` in that directory
- A line that runs the example end-to-end and asserts expected behavior

CI snippet (in `.github/workflows/ci.yml`):
```yaml
examples:
  runs-on: ubuntu-latest
  strategy:
    matrix:
      example:
        - 01-hello-world
        - 02-fibonacci
        - 03-http-server
        - 04-todo-cli
        - 05-json-api
        - 06-counter-spa
        - 07-fullstack-blog
  steps:
    - uses: actions/checkout@v4
    - run: cargo build --release -p nova-cli
    - run: ./target/release/nova test
      working-directory: examples/${{ matrix.example }}
```

**Recorded 2026-10-04 (branch `examples-03-http-server`): no example meets
this section, `03-http-server` included.** Its tests live in
`crates/nova-cli/tests/run_tests.rs`, not in an `examples/03-http-server/tests/`
folder, for two reasons. `nova test` collects only `@test` functions reachable
from `src/main.nova`, so a `tests/` folder is invisible to it. And Nova code
cannot send a signal to another process, so a `nova test` could not test the
gate's second clause. The CI job above does not exist in
`.github/workflows/ci.yml`; the end-to-end tests run in its ordinary
`cargo test` step on all three operating systems.

**Recorded 2026-10-05 (branch `examples-04-todo-cli`):** `04-todo-cli`'s tests
live in `crates/nova-cli/tests/run_tests.rs` too, for the first of the two
reasons above. Whether any example meets this section is a check, not this
note: `ls -d examples/*/tests/` against the CI job above.

**Amended 2026-10-21 (branch `claude/loving-archimedes-frtf5q-47`):** the
first of the 2026-10-04 note's two reasons is stale: since Phase 3.3a,
`nova test` in a project runs every top-level `tests/*.nova` as well as the
tests of the `src/` files its program and its library reach (`40-TOOLING.md`
§7). `examples/07-fullstack-blog` is the first example with a `tests/`
folder: its four files hold 22 tests, which reach the server's modules
through its `src/lib.nova`, and `run_tests.rs`'s
`the_blog_example_passes_its_own_tests` runs `nova test` in a copy of it,
in the ordinary `cargo test` step on all three operating systems. Its server
is driven end to end over HTTP by `crates/nova-cli/tests/blog_tests.rs`,
in the same step, and in Chromium by CI's `browser` job. The CI job above
still does not exist (ADR 0046).
