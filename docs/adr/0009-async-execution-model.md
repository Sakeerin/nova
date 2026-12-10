# ADR 0009 — Async execution model, and the documentation rule the branch that built it needed

Two decisions taken to ship `async fn`, `.await`, `Future<T>` and `std/task`
(Phase 2.3a, branch `async-core`; the
`.superpowers/sdd/2026-08-07-phase-2-3a-async-core/` plans).

They share a file because the second is what the first cost. Section 1 is the
execution model: single-threaded cooperative state machines, and why the
alternative this project's own plan recommended is unsound *here* specifically.
Section 2 is a documentation rule — a module's doc must not assert its caller's
policy — which is recorded as a decision rather than a note because the branch
shipped ten documentation-accuracy defects of one shape, and this rule is the
only mitigation that demonstrably worked on it.

Both are accepted, and each names a real loss rather than arguing it away.

**Numbering:** `docs/adr/0010-conservative-scan-root-test-gating.md` was written
first and deliberately took 0010 rather than claiming the number this document
was already reserved for (it says so in its own numbering note). 0009 was never
used and never deleted — this document fills it.

---

## 1. Async is single-threaded cooperative state machines, and this reverses `docs/phase-2-plan.md` decision 1

### Status

Accepted (2026-08-08). Phase 2.3a, branch `async-core`: the MIR state-machine
transform (`crates/nova-mir/src/async_lower.rs`), the executor
(`crates/nova-runtime/src/task.rs`), and `std/task`.

**Reverses `docs/phase-2-plan.md` decision 1**, which recommended option (b),
"stackful coroutines / thread-per-task over Tokio", as the pragmatic choice for
Phase 2.0 and deferred option (a), full state-machine lowering, to "Phase 2.x
once collections/net are proven". That plan text is edited in place alongside
this document rather than left standing as current advice.

### Context

`nova-spec/13-RUNTIME.md` specifies two things about async, and they are
separable:

- **§4.2 Future Type** — "A Nova `Future<T>` compiles to a state machine struct
  (like Rust's async)", polled to `Pending`/`Ready`.
- **§4.1 Executor** — wrap Tokio, with a work-stealing thread pool sized to CPU
  count.

`docs/phase-2-plan.md` decision 1 judged the state-machine half too large to
build early and recommended thread-per-task instead: each task gets an OS
thread, `await` blocks a runtime worker, and the compiler needs almost no new
machinery. Read on its own that is a fair trade — it moves work out of the
compiler, which is where the risk in a young language usually is.

### Decision

**An `async fn` lowers to a resumable state machine, and every task on a thread
is driven by one cooperative single-threaded executor.** No Tokio, no thread
pool, no work stealing. So §4.2 is honoured as written, and **§4.1 is a
deliberate deviation** recorded here.

Concretely: the transform gives each `async fn` a heap state object (resume tag,
output slot, then one slot per temp) and a poll function whose every temp access
is a load or store against that object; a call to an `async fn` builds the fat
pointer `{ poll_code, state }`; `.await` splits its block, stores a resume tag,
and returns `POLL_PENDING`; the entry block becomes a `Switch` on the tag.
`std/task` exposes `spawn`, `JoinHandle`, `join`, `yield_now` and `block_on` over
the executor, and `async fn main` is driven by `block_on`.

### Why thread-per-task is not the cheaper option in this codebase

This is the load-bearing part of the decision, and it is a property of Nova's
collector rather than a general argument about async.

**The GC heap is thread-local.** `crates/nova-runtime/src/gc.rs` holds the entire
heap in a `thread_local!` — `HEAP`, a `RefCell<Heap>` with the object map inside
it — `alloc` routes every allocation through `HEAP.with`, and `collect()` walks
only the calling thread's own stack, from its own `stack_base()`. The root
registry `PINNED` (`gc::add_root` / `gc::remove_root`) is thread-local for the
same reason and says so in its own contract.

So an object allocated on task A's thread lives in A's heap map and **only A's
collector can see or free it**. Hand that object to task B — through a channel,
a shared handle, anything — and A's next collection frees it while B holds a
pointer to it. B's collector cannot save it either: the object was never in B's
map, so B has nothing to mark. That is a use-after-free, in the one subsystem
this project has been most deliberate about, reachable from ordinary source with
no diagnostic anywhere.

Making thread-per-task **sound** therefore is not "almost no compiler work". It
needs a global heap behind a lock, stop-the-world coordination across every live
thread, stack scanning for all of them, and safepoints where a thread can be
stopped in a scannable state. That is a larger and considerably subtler body of
work than the lowering it was supposed to avoid — and it moves the risk from the
compiler into the collector, where this project's tooling is weakest: mutation
testing, `NOVA_GC_STRESS` and adversarial review all bite hardest on the
compiler, and the collector's failures are the silent kind.

Single-threaded state machines leave the thread-local invariant **completely
untouched**. The only collector change this slice needed is the additive
`PINNED` registry, and a suspended task's state object has a real root rather
than an accidental one.

### What is given up

- **Real parallelism.** Nova gets concurrency, not multi-core execution. Tasks
  interleave at suspension points on one thread.
- **`spawn_blocking` cannot be honoured** (`nova-spec/20-STDLIB.md` §13's
  `spawn_blocking<T>(f: fn() -> T) -> JoinHandle<T>`). Its whole purpose is to
  move a blocking call off the async thread onto another one, and there is no
  other thread. It is not provided, rather than provided as a synonym for
  `spawn` that would silently block the executor.
  **Amended 2026-12-10 (branch `claude/loving-archimedes-frtf5q-65a`, ADR
  0067):** "there is no other thread" now reads "no other thread runs Nova
  code or touches its heap". The runtime starts its first thread in
  production for a host name's lookup (`crates/nova-runtime/src/resolve.rs`):
  given the host as an owned `String` and the port, it calls `std`'s
  `to_socket_addrs` and hands back the addresses through a `Mutex`, so no
  Nova pointer crosses either way, it calls nothing in the runtime and so
  touches no `thread_local!` of the executor's, it allocates on the Rust
  heap alone, never through the collector, and only the executor's thread
  turns its answer into a status and a socket. The executor learns the
  answer by polled deadlines, a wake source it already has. `spawn_blocking`
  stays unprovided: a Nova function on another thread is exactly what is
  unsound.
- **The spec's §4.1 executor.** Revisiting either of the two above means
  revisiting the collector first. That ordering is the point of this decision,
  not an accident of it.

### Residual gaps, stated plainly rather than left to be inferred

Every item here was found and disclosed during implementation, not discovered
afterwards.

- **No parking and no waking.** There are no wakers and no driver thread. A task
  that returns `POLL_PENDING` is pushed back onto the ready queue and re-polled
  on the next turn, round-robin. A task waiting on something therefore *spins* at
  one poll per turn rather than sleeping — `JoinHandle::join` is literally a
  `while !task_is_done(self.fut) { yield_now().await }` loop.

  **AMENDED 2026-08-10 (branch `park-set`): true only of `yield_now` now.** The
  executor gained a park set (`crates/nova-runtime/src/task.rs`'s `PARKED`,
  keyed on task id, plus `Wait::Deadline`/`Wait::Task`): a task that stages a
  park during a poll is moved out of the ready queue instead of being
  re-queued, and returns to it only when its deadline passes or the task it
  named completes. `sleep` (`Wait::Deadline`) and `join` (`Wait::Task`) both
  stage one; `yield_now` stages nothing and still re-queues every turn,
  deliberately — it means "let others run", not a wait on anything.
  `JoinHandle::join` is no longer the loop quoted above; it is
  `task_join_future(self.fut).await`, a single park (`std/task/lib.nova`).
  This does not close the gap the reversed plan decision above was named
  for: parking on a genuine external event (I/O readiness) is still owed to
  `std/io`, which is what this park set was built ahead of (see
  `docs/superpowers/specs/2026-08-10-park-set-design.md` §1). Two new
  accepted limitations follow this section's residual-gaps list below, both
  about where the new deadlock check still cannot see a real hang.
- **`block_on` drains the whole queue, and does not terminate if any queued task
  never reports ready.** Two consequences follow from the same loop. It
  **implicitly joins everything** spawned on the thread, unlike tokio's
  `block_on`, which returns as soon as its own future resolves — here nothing
  else would ever advance a task left pending, so returning early would strand
  it. And a task that reports `POLL_PENDING` forever is re-queued forever, so the
  loop **hangs**. Every *suspension* in 2.3a is `yield_now`-shaped and resumes on
  the next turn, so no ordinary async program reaches the hang that way — **but
  a second route to it, through a forged `JoinHandle`, was reachable and is now
  closed** (branch `task-identity`). `JoinHandle` had an `id` field next to
  `fut`, and both were public — Nova has no field privacy — so a hand-built
  value could set `id` to anything. Task ids are `0, 1, 2, …` in spawn order and
  `run_to_completion` spawns the `block_on` root *first*, so
  `JoinHandle { id: 0, fut: … }` — **`id` is no longer a field of
  `JoinHandle<T>` (`3bbe2d7`); this shape does not compile and is kept here
  only as the record of the hazard** — written inside that root named the root
  itself. `join`'s `while !task_is_done(id) { yield_now().await }` then waited
  for the task that was doing the waiting: a valid id, so nothing aborted, and
  it never became done. Measured on the pre-fix branch, 2026-08-09: `nova check`
  reported `ok` and `nova run` hung indefinitely with empty stdout and stderr
  (`timeout 8` → exit 124). The earlier disclosure of this shape said only that
  a hand-built handle with a *bogus* id aborts, which was true of an id no task
  ever had, and was the wrong half of the hazard: a valid-but-wrong id did not
  abort, it deadlocked. **What closed it:** `nova_rt_task_is_done` and
  `nova_rt_task_release` (`7bbd78d`) now take the future itself rather than an
  `Int`, read word 1 for its state address, and resolve the task through the
  executor's `BY_STATE` map keyed on that address
  (`crates/nova-runtime/src/task.rs`) — there is no id space left to forge,
  since the only way to obtain a state address is to call an `async fn`. **A
  state address is an identity only while the object at it lives, so the map is
  pruned when the collector frees a state object** (`gc.rs`'s sweep calls
  `task::forget_freed_state`; the property that makes this necessary is stated
  once, in `gc.rs`'s module doc comment, and referred to from everywhere else).
  Without pruning, keying on the address closed the forged-id hole and left a
  narrower one of the same shape open: a never-spawned future whose fresh state
  landed on the address of a collected one resolved to the old, released task,
  which reports done — so `join` skipped its wait loop, `task_release` no-opped,
  and the value handed back was the caller's own never-polled output slot, `0`
  for `Int` and a **null pointer** for `String`/`Array`/`Record`/`Sum`/`Fn`,
  typed to user code as that value. Not a use-after-free (a recycled address
  implies the old task was already released), but a wrong answer where the
  design requires a diagnostic. Found by this branch's final whole-branch
  review, reproduced from Nova source under `NOVA_GC_STRESS=1` on 2026-08-09,
  and fixed before the branch landed. Pruning is not a trade against `join`'s
  idempotence: a state object a handle can still reach is marked through that
  handle's own future — a scanned two-word value holding the state address — so
  it is never swept and its entry is never pruned. The one case still
  reachable, a handle on a future that was never spawned at all, now aborts
  (`nova_rt_task_join_future: this future was never spawned, so there is no
  task to ask about`) rather than hanging, however the state address was
  obtained: pinned end to end by `forged_join_handle_aborts_instead_of_hanging`
  and, for the recycled-address case,
  `a_recycled_state_address_does_not_resolve_a_never_spawned_future`
  **(quoted message corrected 2026-08-10, branch `park-set` — it read
  `nova_rt_task_is_done: this future was never spawned, so there is no task
  to ask about` here, because that was the builtin `join`'s old spin
  resolved `self.fut` through first; Task 3's rewrite of `join` made
  `task_join_future` the first resolver instead, both tests were updated to
  match at the time, and only this paragraph's quote was missed until now)**
  (`crates/nova-cli/tests/run_tests.rs`, with
  `tests/runtime/forged_join_handle.nova` and
  `tests/runtime/recycled_task_state.nova`), plus
  `a_swept_states_key_is_dropped_so_a_recycled_address_cannot_misresolve` and
  `a_reachable_futures_key_survives_a_collection_so_a_second_read_resolves`
  (`nova-runtime`), which assert the pruning and its limit deterministically
  and on every platform.
  The park-set gap itself is unrelated and unchanged: it is still owed by
  whatever adds the first primitive that can park on an external event (an
  `await` on a channel nothing sends to) — a park set plus a deadlock diagnostic
  when the ready queue is empty and the park set is not. A busy re-poll loop
  cannot tell "not ready yet" from "never will be".
  **Amended 2026-10-01 (gc-page-heap):** where this paragraph says "`gc.rs`'s
  sweep calls `task::forget_freed_state`", the sweep no longer calls a hook
  per freed object. The collector prunes the map once per collection, through
  `task::prune_freed_states`, before anything can be allocated again. The
  property and its home in `gc.rs`'s module doc comment are unchanged.
  ADR 0020.

  **AMENDED 2026-08-10 (branch `park-set`): the previous paragraph is now
  stale — the park set and the deadlock diagnostic it names as owed both
  exist.** `block_on`'s drive loop (`run_to_completion`) now wakes every due
  deadline on every turn and, when the ready queue drains with the park set
  non-empty and no `Wait::Deadline` left in it, reports a deadlock — naming
  each parked task and what it is waiting for — and aborts (`nova: deadlock:
  …`) instead of hanging: a mutual-join cycle (two tasks each joining the
  other, or a task joining itself) is the shape this actually catches. This
  narrows the "does not terminate" claim two paragraphs up; it does not
  retract it. What the park set does *not* do is decide *whether* a task will
  ever finish — only whether it is currently parked — so two shapes of the
  original hang survive, each recorded as its own accepted limitation below
  rather than folded into this one: a task that never parks at all keeps the
  ready queue non-empty forever and, by itself, suppresses the check for
  every other parked task too; and joining specifically *that* kind of task
  is a livelock the check is not designed to see, because seeing it would
  mean telling "will never finish" from "has not finished yet" — the halting
  problem, not an oversight. And as the paragraph above already says, this
  is still not a wake on a genuine external event (I/O readiness): that
  primitive, and its interaction with the park set, is `std/io`'s to add.
- **A permanently-runnable task masks a deadlock among the others, and that
  is accepted (added 2026-08-10, branch `park-set`).** The deadlock check
  only runs once the ready queue drains, so one task that never parks — any
  `yield_now` loop, including a legitimate "let others run" pattern — keeps
  the queue non-empty forever and suppresses the diagnostic even while two
  *other* tasks sit in a genuine mutual-join cycle. Telling that apart from
  ordinary slow progress needs a no-progress-in-*N*-turns heuristic, which is
  rejected for the reason the design gives for not attempting one at all: it
  cannot distinguish a slow program from a stuck one
  (`docs/superpowers/specs/2026-08-10-park-set-design.md` §4). Recorded as
  accepted, not fixed.
- **Joining a task that loops forever is a livelock, not a deadlock, and is
  deliberately not reported (added 2026-08-10, branch `park-set`).** If task
  A joins task B and B never completes because it keeps re-queueing itself
  (a `yield_now` loop) rather than parking, the ready queue is never empty —
  B is always back in it — so the deadlock check is never reached and A
  hangs with no diagnostic. This is the shape most likely to look like
  exactly the bug this branch fixes, and it is deliberately out of scope:
  separating "B has not completed yet" from "B will never complete" is the
  halting problem, and no heuristic is used to approximate it. A genuine
  deadlock — every remaining task is itself parked and no deadline remains
  for any of them to wake on — is still reported; a livelock — some task
  is always ready but never finishes — is not
  (`docs/superpowers/specs/2026-08-10-park-set-design.md` §6, which is also
  where the deadlock fixture's own shape is argued from this same
  distinction).

  **AMENDED 2026-08-16 (branch `io-poller-std-net`): two more footguns of
  this same shape, both consequences of the I/O poller's own design rather
  than oversights (`docs/adr/0013-io-poller.md`).** `Wait` gained a third
  variant, `Wait::Io`, when `std/net`'s `connect`/`read`/`write`/`read_timeout`
  gave a task something external to suspend on besides a deadline or a
  sibling task.

  **A permanently-runnable task starves I/O, joining the first footgun
  above rather than opening a new family.** The poller (`crates/nova-runtime/src/poll.rs`'s
  `wait`) is consulted only at the same drained-queue point `report_deadlock`
  already was — `run_to_completion`'s per-poll `wake_due` check still runs
  after every turn, but it only wakes a *due* deadline, never a socket, and
  the real socket wait happens exclusively in the branch reached once the
  ready queue is empty. So a task that never parks keeps that branch
  unreached indefinitely, and a sibling parked on a socket that is, in fact,
  ready gets no chance to notice — the identical suppression the
  permanently-runnable-task footgun above already names for a due deadline,
  now covering an I/O wait too, because both wake sources share the one
  drained-queue consultation point.

  **An I/O wait is never reported as a deadlock, so a program waiting on a
  peer that never sends hangs silently.** `run_to_completion`'s drained-queue
  match reaches `report_deadlock()` only when both the deadline dimension and
  the I/O dimension are empty (`docs/adr/0013-io-poller.md`'s Decision
  section); a park set holding even one `Wait::Io` instead calls `poll::wait`
  and blocks this thread on it, however long that takes. This follows the identical
  livelock precedent stated immediately above for a `yield_now`-looping join
  target: separating "waiting for a peer that will eventually send" from
  "waiting for a peer that never will" is the halting problem, and this
  project already declines to approximate it for the join case, so declining
  it again for I/O is consistency, not a fresh decision. **The cost is stated
  rather than hidden:** a program that connects to a peer that accepts the
  connection and then never writes back hangs with no diagnostic, and
  `nova test` has no per-test timeout to bound it.

  **AMENDED 2026-08-18 (branch `timeout-combinator`): the park set's staging
  rule widens, `Wait::Task` grows a field, and `sleep` stops being
  edge-triggered — plus the combinator this made possible.** `try_stage` no
  longer treats a second staged deadline as an automatic collision: a
  deadline may now accompany any wait, and two deadlines merge to the
  earlier by `min`. `Wait::Task(id)`, quoted above as a bare tuple, is now
  `Wait::Task { id: i64, deadline: Option<Instant> }`, following the shape
  `Wait::Io { deadline: Some(..), .. }` already had. Every other pairing —
  Task+Task, Io+Io — still collides and aborts, unchanged.
  `earliest_deadline` and `deadlock_report` are exhaustive matches the
  compiler forced onto the wider shape; `wake_due`'s `retain` is not — it
  ends in `_ => true` — so it needed an explicit added arm, and omitting it
  produces no compile error, no panic, and no diagnostic, only a silent
  hang.

  This is what let `poll_sleep` stop being edge-triggered: under `min`
  merging a task can now be woken for a deadline that is not its own, so
  `poll_sleep` re-checks `now >= deadline` on every poll instead of
  completing unconditionally on its second one — the same shape `poll_join`
  already had, and now structurally identical to it. It stores a
  **deadline** (epoch-nanoseconds) rather than a duration, computed once at
  construction; the slot is renamed again, `SLEEP_SLOT_NANOS` →
  `SLEEP_SLOT_DEADLINE_NANOS`, the second such rename in two increments
  (`std/time` renamed the whole parker for the identical reason: an `i64`
  slot's meaning can change while its name does not, invisibly to the
  compiler).

  **The new combinator this answers:** `timeout<T>(d: Duration, fut:
  Future<T>) -> Result<T, TimeoutError>` (`std/time`), over one new builtin,
  `task_timeout_future`, and one hand-written `PollFn`, `poll_timeout`,
  which polls the inner future before checking the deadline. `timeout`
  **abandons** its inner future on timeout rather than cancelling it — the
  poll ABI has no cancellation hook — which is free for `sleep`, `join`,
  and `read`/`write`, and leaks a socket for `connect` until process exit
  (`docs/adr/0012-file-descriptor-lifecycle.md`'s existing stance on any
  unclosed descriptor). No new ADR: none of this deviates from
  `nova-spec`; design in
  `docs/superpowers/specs/2026-08-18-timeout-combinator-design.md`, full
  detail in `nova-spec/20-STDLIB.md` §9's 2026-08-18 amendment.
- **`spawn` used to accept the same future twice, with no check at all** —
  registering it as two independent tasks that both drove one shared state
  object, corrupting whichever one polled second. **Closed on branch
  `task-identity` (`51b68b4`), narrower than the ideal fix.** `spawn_internal`
  now checks `Task::taken` and aborts (`nova_rt_task_spawn: this future is
  already a live task; spawn it again only after its task has been released`)
  when the future's state already names a task that has not been released.
  This is a *liveness* check rather than a presence check. **The reason it was
  originally written that way no longer applies, and the reason it stays is a
  different one.** When written, the argument was that `BY_STATE` never removed
  an entry, so a stale key could name a recycled address and rejecting on bare
  presence would abort a spawn that did nothing wrong. The map is pruned at the
  sweep now (§1 above), so a key names only a state object that is still the
  allocation it was spawned with, and that false positive cannot occur. What
  presence now means is exactly "this same future, again" — and re-spawning a
  future whose task has been *released* is deliberately allowed. `Task::taken`
  distinguishes *released* from *live*, not *dead* from *alive*, so a released
  future a caller still holds — Nova has no move checking to stop that — passes
  the check. `let h = spawn(f()); h.join().await; spawn(h.fut)` is therefore
  legal, and the second `spawn` re-polls the same completed state machine from
  its last suspend point. This is accepted, in the same family as this list's
  own "awaiting the same future twice" footgun below and for the same reason:
  `join` cannot consume the handle that makes the shape expressible, and the
  wrong answer stays inside the caller that asked for it rather than corrupting
  a task that did nothing. The sweep integration that would let the executor
  refuse it **now exists** — pruning is that integration — so this is a
  standing decision rather than a limitation, and
  `spawning_the_same_future_again_after_release_succeeds` (`nova-runtime`) is
  what pins it as one.

  **Amended 2026-09-30:** a *completed* spawned task is now released at
  completion, so its future may be spawned again without a `join` first --
  the same accepted re-poll, reached one step earlier. Two spawns with no
  executor run between them still abort, because the first task is still
  live (`spawning_the_same_future_twice_aborts`, `nova-cli`). Pinned by
  `spawning_a_completed_unjoined_future_again_succeeds` (`nova-runtime`).
- **No cancellation.** `nova-spec/13-RUNTIME.md` §4.4 specifies structured
  cancellation — dropping a handle cancels the child, plus an explicit
  `task.cancel()`. None of it exists. A `JoinHandle` is a plain value-semantics
  record; dropping it does nothing.
- **Async trait methods are still rejected, but by two different checks.** In a
  trait *declaration* and in a *default body* it is `E0900` ("async methods"),
  as it is for async `extern` functions ("async extern functions"). In an
  **impl** it is `E0072`: the `E0900` check is not applied there, and what
  refuses it is trait conformance — an `async fn` returns `Future<T>` while the
  trait declared `T`, rendered as ``method `m` returns `Future<Int>` but trait
  `T` declares `Int` ``. Both positions are refused and both diagnostics are
  legible, so this is one gap and not two, but the codes differ and only the
  declaration's is `E0900`
  (`async_trait_method_still_reports_e0900` and
  `async_trait_impl_method_is_refused_as_a_return_type_mismatch`, `nova-typeck`).
  Async *inherent* methods are accepted. Async closures are not in the grammar
  at all.
- **Every temp is spilled into the state object, not only those live across a
  suspend.** This is what buys the transform out of liveness analysis: no local
  lives in a register or on the stack across a suspension *by construction*. The
  cost is over-retention — a temp dead at every suspend point still occupies a
  slot and still roots whatever it points at. The collector is already
  conservative and over-retains by design, so this adds no new failure mode, only
  more of an accepted one; a liveness pass later narrows the state record and
  changes no observable semantics.
- **Awaiting the same future twice re-polls a completed future.** `let fut = g()`
  then `fut.await + fut.await` compiles, and re-enters `g`'s poll function at its
  stored resume tag, re-running the body's statements after its last suspend — so
  side effects after the final await run twice. Rust forbids this by move
  checking; **Nova has no move checking**, which is also why `JoinHandle::join`
  caches its value instead of consuming the handle (a `fn take(self)` can be
  called twice here). Measured on this branch, 2026-08-08: for `async fn g() ->
  Int { 1 }`, that expression yields `2`. Not unsoundness and not a miscompile,
  but this slice is what made the shape reachable.
- **A spawned task whose output is never taken leaks its state object.** The
  executor's `PINNED` root is released by `take_output` or by `task_release`,
  whichever a caller reaches; a task nobody ever joins keeps its state rooted for
  the rest of the process. This is the deliberate half of a trade: releasing the
  root at *completion* instead would free a heap-valued output while the task's
  own record still names it. A leak, not unsoundness. The natural fix point is a
  future `JoinHandle` drop or cancellation, i.e. the gap above.

  **Amended 2026-09-30 (branch `release-spawned-task-roots`): fixed for
  spawned tasks, without drop or cancellation.** `poll_one` now releases a
  spawned task's root at completion. The trade above assumed the output was
  read out of `Task::output`, and for a spawned task it is not: `join` reads
  it through the handle's own future, which keeps the state object
  reachable by ordinary tracing. Only `block_on`'s root still reads
  `Task::output`, so only it keeps release-at-take (`spawn_root_internal`).
  Measured on `examples/05-json-api` before the change: one retained root
  and about 58 objects per closed connection
  (`examples/05-json-api/BENCHMARK.md`, "FURTHER AMENDMENT 2026-09-30").
  Pinned by `a_spawned_tasks_root_is_released_at_completion` (`nova-runtime`).

  **The identical shape recurs for a different resource (added 2026-08-14,
  branch `file-open-openoptions`): a `File` that is never `close`d leaks its
  OS descriptor until the process exits.** Inherited from this footgun, not a
  fresh instance invented independently — but closing *that* gap raised a
  question this one does not, since the collector has a per-object hook
  (`gc.rs`'s sweep calls `task::forget_freed_state` on every freed address,
  not only a task's) that looks like it could back a close-on-collect
  backstop. Why it cannot, for `File` specifically, plus the platform gap
  that would make such a backstop dishonest even if it could, is recorded as
  its own decision rather than folded into this one:
  `docs/adr/0012-file-descriptor-lifecycle.md`.
  **Amended 2026-10-01 (gc-page-heap):** that per-object hook no longer
  exists (ADR 0020), so the question it raised is moot. ADR 0012's decision
  stands.
  **Amended 2026-10-05 (branch `gc-unix-stack-bounds`):** the platform gap
  this paragraph cites is closed too: collection runs on glibc Linux and
  macOS as well as Windows (`docs/adr/0024-gc-stack-bounds-on-unix.md`). ADR 0012's decision still
  stands, on its one remaining reason.
- **Each `yield_now()` costs four allocations** — `yield_now` is itself an `async
  fn` wrapping a builtin, so a state object and a fat pointer for each of the two
  layers. Nothing caches or pools them.
- **`poll_one`'s compiler-bug panic can still cross a generated poll frame.**
  This is the one residual hole in the constraint the whole transform rests on:
  no unwind may cross a poll function's boundary, because a Cranelift- or
  LLVM-emitted frame has no landing pads, no drop glue and no unwind
  description. Every other reachable diagnostic was moved to `abort_with` for
  exactly this reason — including `block_on`'s re-entrancy check, which
  `std/task` made reachable from ordinary Nova source. `poll_one`'s
  out-of-range-status check is deliberately still a `panic!`, because its
  observability is what a test asserts on and its precondition is already a
  broken compiler. Honestly disclosed rather than closed.
- **The eight tests that assert on a real `gc::collect()`'s outcome are
  `#[ignore]`d**, including the two that pin the executor registering and
  releasing a task's root through the registry. That gating is a separate
  decision with its own evidence: **ADR 0010**. It is not about the registry —
  the failure direction is over-retention, from a stale stack word in an
  already-returned frame — but it does mean this model's rooting behaviour under
  a real collection has **no ungated coverage at all**. What runs in an ordinary
  test step is `a_completed_tasks_state_stays_rooted_until_its_output_is_taken`,
  which asserts on `gc::root_count` and never collects, so it covers the registry
  being *populated*, not honoured. The end-to-end
  `gate_async_tasks_under_gc_stress` configuration does not close that: it
  collects on every allocation and proves no premature free in a live async
  chain, but every state object in its fixture is also reachable from the stack
  independently of the registry — `nova_rt_task_block_on` holds the root future's
  fat pointer as a live parameter for the whole drive, and the rest of the chain
  hangs off it — so removing the registry would not change its result. Measured
  on this branch, 2026-08-09: with `gc::add_root` neutered to a no-op, all three
  `gate_async_tasks_*` tests still pass while the four `root_count` unit tests
  fail. That corrects an earlier statement of this residual, which listed the
  gc-stress configuration as part of the coverage; `run_tests.rs`'s comment on
  that test carries the same correction.

### Consequences

- **Concurrency is cooperative and visible.** A task that never awaits never
  yields the thread. There is no preemption, so a long computation inside one
  task starves every other task on that thread, and the fix is always an
  `.await`.

  **AMENDED 2026-08-11 (branch `std-fs-strings`): "the fix is always an
  `.await`" no longer holds without qualification.** `std/fs`'s `async fn`s
  (`docs/adr/0011-io-error-kinds.md`) have bodies that contain no `.await` at
  all — the filesystem operation runs synchronously inside the first poll,
  because there is no I/O poller yet. Writing `.await` at the call site does
  not help: the callee's poll function runs to
  completion and reports `POLL_READY` before the calling task's own suspend
  machinery is ever reached, so a long `read_to_string` still starves every
  other task on the thread for its duration — the exact symptom this bullet
  describes, with an `.await` already present and not fixing it. The
  qualification this bullet was missing: the fix is an `.await` on something
  that can actually report pending, which requires a poller for I/O and does
  not exist yet.

  **AMENDED 2026-08-14 (branch `read-write-stdio`): a second instance,
  worse in degree.** `std/io`'s `Stdin::read` (`std/io/lib.nova`, over
  `nova_rt_io_stdin_read`) has the identical shape to `std/fs`'s functions
  above: no I/O poller exists yet, so a read from stdin runs synchronously
  inside the first poll and blocks the whole executor for as long as the OS
  read takes — **`stdin` blocks the whole executor until a real poller
  lands.** The degree is worse than the filesystem case, not merely another
  instance of it: a filesystem read finishes on its own, however long it
  takes, while a terminal read waits on a human, who may act at an
  arbitrary time or not at all. Concretely, `read_to_end` on an interactive
  terminal with nothing typed yet blocks until the user sends EOF, so **a
  program that spawns tasks and then reads stdin stalls every other task on
  the thread indefinitely**, not merely for a bounded duration. Recorded
  here, in §1, because this is where a reader debugging a stalled program
  looks first — a doc comment on the intrinsic alone is not enough.

  **AMENDED 2026-08-16 (branch `io-poller-std-net`): "no I/O poller yet" /
  "no I/O poller exists yet" in the two paragraphs above is now stale —
  a real poller exists (`crates/nova-runtime/src/poll.rs`,
  `docs/adr/0013-io-poller.md`) — but neither consequence is closed by it,
  for two different reasons.** `std/fs` still never suspends, and the reason
  has *changed*, not merely aged: it is no longer "no poller has been built
  yet" but "a regular file is not readiness-pollable by this poller, or any
  like it, on any of this project's three CI platforms" — an architectural
  fact rather than a roadmap gap (`docs/adr/0013-io-poller.md`,
  `nova-spec/20-STDLIB.md` §4's 2026-08-16 amendment). `std/io`'s `Stdin::read`
  still blocks the whole executor too, and unlike `std/fs` this one really is
  still just unbuilt: stdin is, in principle, a handle this poller's
  mechanism could watch, but nothing in this increment wires `std/io` to it —
  `std/net` is this poller's only caller (`crates/nova-runtime/src/net.rs`).
  Both consequences therefore stand exactly as stated above; only the reason
  for the first has moved from temporary to structural.
- **`spawn` starts nothing.** A task is queued, and the queue is drained only
  while a `block_on` call is running — so a `spawn` with no `block_on` anywhere
  above it never runs at all, silently. `async fn main` is driven by `block_on`,
  which is what makes the ordinary case work.
- **The poll ABI is a frozen contract that generated code and the runtime both
  reproduce from independent declarations.** `PollFn`, `POLL_PENDING`,
  `POLL_READY`, the slot indices and `STATE_MIN_SIZE` are declared in
  `nova-runtime` and mirrored in `nova-mir`; `nova-codegen-cranelift` depends on
  both crates and is where the cross-crate equality test lives, because a test
  pinning one crate's copy against literals would let the two drift
  together-but-wrong.
- **A state object must be allocated scanned, and never smaller than
  `STATE_MIN_SIZE`.** The output slot is read unconditionally on completion, even
  for a unit-returning `async fn` with no temps; and an unscanned state object
  would be marked but never traced, freeing a heap-valued output with its header
  still alive.
- **A generated poll function must return exactly `POLL_PENDING` or
  `POLL_READY`.** Any other value is a diagnostic, not a completion, so a codegen
  bug cannot become a wrong answer.
- **Nothing in this model is thread-safe, and none of it pretends to be.** The
  queue, the task table, the re-entrancy flag and the root registry are all
  thread-local, deliberately and for the collector's reason.

### Alternatives considered

- **Thread-per-task over Tokio** — `docs/phase-2-plan.md` decision 1(b), the
  recommendation this document reverses. Rejected on the thread-local-heap
  argument above: it is cheaper only if the collector is ignored, and it puts the
  risk in the collector.
- **A global locked heap with stop-the-world collection first, then
  thread-per-task.** Not rejected on the merits — it is the honest prerequisite
  for real parallelism, and it is what "revisit the collector first" above means.
  Rejected as *this* slice's work: it is a larger project than the async feature
  it would be enabling, and sequencing it after a working single-threaded model
  means the collector change can be judged on its own evidence.
- **Liveness-based state minimization**, spilling only temps live across a
  suspend. Deferred rather than rejected. Its bugs are the silent kind — a local
  wrongly judged dead is a use-after-free with no diagnostic — and it is a pure
  optimization that can land later on its own evidence without changing
  semantics.
- **A synchronous shim: make `async fn` ordinary functions and `.await` a no-op**,
  which would let `std/io` and `std/fmt` proceed on their spec signatures
  immediately. Rejected: it would make every `async` annotation in the standard
  library a lie, and there would be no point at which the lie got found, since
  every program would behave correctly right up until something actually needed
  to suspend.

---

## 2. A module's doc must not assert its caller's policy

### Status

Accepted (2026-08-08), during Task 4's second fix round, as the structural
response to a defect class that ordinary corrections had not stopped. Recorded
here because it currently lives nowhere durable — it is enforced only inside the
text of the one function it was first applied to, so the next person writing a
runtime primitive would not meet it.

### Context

This branch shipped a long run of documentation-accuracy defects, and they were
all one shape: **a comment narrating something owned somewhere else, which then
drifted.** Not sloppiness in the usual sense — in most instances the author had
reasoned correctly and then written a comment asserting more than they had
traced, or restated a neighbouring module's behaviour accurately at the time and
left it to rot.

The branch ledger's running tally reached **ten** instances by the round that
fixed the fourth batch of them (2026-08-08). That figure is a prose tally and
should be read as one; three specific instances are checkable and are what the
rule actually rests on:

1. **A collector primitive describing what the executor does.** `gc::add_root`'s
   own contract doc said the call "pairs with exactly one `remove_root` on that
   task's completion". The executor's rooting lifetime was changed in the same
   review round — the root is now released when a task's *output is taken*, not
   at completion — and the collector-side statement of that invariant went stale
   in the same commit. The worst possible place for it to be wrong, and it
   happened because the fix's own report treated "no change to `add_root`" as a
   virtue.
2. **The same falsified claim in two documents at once.** A CI comment and ADR
   0010 both asserted that eight `#[ignore]`d tests were the only coverage of
   `gc::add_root` being wired into the executor's spawn path. The very commit
   carrying that sentence added an ungated test that kills exactly that mutation
   on all three CI legs.
3. **A doc that contradicted its own inline comment three lines below it**, plus
   a cross-reference to a discussion that had never existed.

### Decision

**A module's documentation states its own contract and says nothing about who
calls it, or when.** Cross-module invariants live in exactly one place and are
referenced from the other, with the reference pointing in the direction that
cannot rot.

So `gc::add_root` now states multiset semantics, same-thread-only, and
**explicitly that pairing is the caller's duty and deliberately unspecified
there** — the last clause included so the removed text cannot creep back as a
missing detail. `remove_root` gained the contract half that had only been
inferable from code: over-removal is a no-op, and *which* duplicate a removal
cancels is unobservable, so the `rposition` + `swap_remove` implementation is
implementation rather than contract. Neither carries a back-reference to
`task.rs`.

Two companion rules, from the same evidence:

- **Invariant in the comment, measurement in the document.** A comment saying
  "measured: tests X and Y fail without this" drifts every time the test set
  changes. An ADR is the right home for a dated measurement; a source comment is
  not. (This project had already learned this once, when a `STD_ONLY` doc comment
  went stale across three consecutive review rounds.)
- **Saying what a feature is *for* survives the rule; saying when a caller uses
  it does not.** `gc.rs`'s module doc and `PINNED`'s field doc still name
  suspended async task state as the motivating case, with no verb tied to a call
  site or a moment. Purpose does not rot; sequence does.

### Consequences

- **The rule paid for itself in the round that adopted it.** Applying it, rather
  than patching only the four named sites, caught **two further instances the
  previous commit had itself introduced**: `gc::root_count`'s doc restated the
  executor's rooting policy verbatim, and a test comment justified a guard via
  "Task 4's executor". Both were added by the commit that fixed the class
  elsewhere.
- **A reader of a runtime primitive learns less about the system from that one
  file**, on purpose. Finding out when `add_root` is called now means reading
  `task.rs`. That is the trade: one authoritative place, at the cost of local
  convenience.
- **Reviews on this branch adopted a mechanical detector for the class** — scan
  added comment lines for narrated measurements. It began as a digit scan and
  **under-detected three times**, every time on a quantity written as words
  ("passes every other test in the workspace", "more than once", "both mistakes
  are pinned here"). Scan for measurement *phrases* and worded quantities, not
  for digits.

### Alternatives considered

- **Keep correcting instances as reviews find them.** This is what the branch did
  for its first several rounds, and it is why this is an ADR: three consecutive
  rounds each fixed an instance and introduced a fresh one, and one fix round
  introduced four.
- **Ban cross-module references in comments entirely.** Rejected as too strong: a
  reference is exactly how the one authoritative statement gets reached from the
  other side. The defect is *restating* the invariant, not pointing at it.
- **Rely on a lint or a doc test.** Nothing available checks whether English
  prose about another module is still true. The mechanical detector above is a
  review aid, not an enforcement mechanism, and is recorded as such.

---

## References

- Plan and ledger: `.superpowers/sdd/2026-08-07-phase-2-3a-async-core/`
- Design: `docs/superpowers/specs/2026-08-07-phase-2-3a-async-core-design.md`
  (§2 and §2.1 argue the reversal; §4.1 the all-temps trade)
- `docs/phase-2-plan.md` decision 1 — edited in place to record that option (b)
  was assessed and chosen against, and to point here
- `crates/nova-runtime/src/gc.rs`: `HEAP`, `PINNED`, `alloc`, `collect`,
  `stack_base`, `add_root`, `remove_root`, `root_count` (§1's thread-local
  argument; §2's worked example)
- `crates/nova-runtime/src/task.rs`: `PollFn`, `POLL_PENDING`, `POLL_READY`,
  `STATE_SLOT_*`, `STATE_MIN_SIZE`, `poll_one`, `run_to_completion`,
  `spawn_internal`, `take_output_internal`, `nova_rt_task_block_on`,
  `nova_rt_task_yield_future` — and, from the 2026-08-10 `park-set` amendment
  above, `Wait`, `PARKED`, `stage_park`, `wake_due`/`wake_due_deadlines`
  (`wake_due_deadlines` was **deleted** on 2026-08-15, branch
  `io-poller-std-net`: the drained-queue branch it served now matches on
  `(earliest_deadline(), io_parks().is_empty())` and the real sleep it owned
  moved to `poll::wait`, so no `thread::sleep` runs in `task.rs` at all —
  recorded at `two_not_yet_due_deadlines_drain_the_queue_then_wake_in_deadline_order`'s
  doc comment. Named here rather than removed, because this amendment is dated
  and its history is worth more than a tidy identifier list),
  `wake_tasks_waiting_on`, `nova_rt_task_sleep_future_nanos`,
  `nova_rt_task_join_future`, `deadlock_report`/`report_deadlock` —
  `nova_rt_task_sleep_future_nanos` was `nova_rt_task_sleep_future`, renamed
  and retyped from milliseconds to nanoseconds in the same change
  (2026-08-17, `std-time`) — and, from the 2026-08-18 `timeout-combinator`
  amendment above, `try_stage`, `earliest_deadline`, `poll_sleep`,
  `deadline_nanos_from_now`, `instant_from_deadline_nanos`,
  `SLEEP_SLOT_DEADLINE_NANOS` (was `SLEEP_SLOT_NANOS`), `poll_timeout`,
  `nova_rt_task_timeout_future`, `TIMEOUT_SLOT_INNER`,
  `TIMEOUT_SLOT_DEADLINE_NANOS`
- `crates/nova-mir/src/async_lower.rs`: the state-machine transform, the
  `Spiller`, and the state-size guard
- `std/task/lib.nova`: `spawn`, `JoinHandle`, `join`, `yield_now`, `block_on`
  (2026-08-10, `park-set`) — `sleep` no longer lives here; it moved to
  `std/time/lib.nova`, over a `Duration` rather than a bare `Int` of
  milliseconds (2026-08-17, `std-time`)
- `std/time/lib.nova`: `Instant`, `Duration`, `sleep` (2026-08-17,
  `std-time`) — `sleep` is `std/task`'s former primitive, retyped from
  `(ms: Int)` to `(d: Duration)` in the same change that retyped its parker,
  `nova_rt_task_sleep_future_nanos` above, from milliseconds to nanoseconds
  — `timeout<T>`, `TimeoutError` added (2026-08-18, `timeout-combinator`)
- Gate: `tests/runtime/async_tasks.{nova,stdout}`, registered as
  `gate_async_tasks_run`, `gate_async_tasks_build_standalone` and
  `gate_async_tasks_under_gc_stress` (`crates/nova-cli/tests/run_tests.rs`)
- Design (2026-08-10 amendment): `docs/superpowers/specs/2026-08-10-park-set-design.md`
  — the residual gaps this amendment closes and narrows, and the two new
  accepted limitations' own wording; gate: `tests/runtime/task_deadlock.nova`
  and `tests/runtime/task_sleep_order.{nova,stdout}`, registered as
  `task_deadlock_reports_and_aborts_instead_of_hanging_forever` and
  `gate_task_sleep_order_runs` (`crates/nova-cli/tests/run_tests.rs`)
- Design (2026-08-18 amendment): `docs/superpowers/specs/2026-08-18-timeout-combinator-design.md`
  — the staging widening, `poll_sleep`'s level-triggering, and the
  `timeout<T>` combinator itself; fixtures:
  `tests/runtime/timeout_ok.{nova,stdout}`,
  `tests/runtime/timeout_elapsed.{nova,stdout}`,
  `tests/runtime/timeout_value.{nova,stdout}`,
  `tests/runtime/timeout_join_ok.{nova,stdout}`,
  `tests/runtime/timeout_join_elapsed.{nova,stdout}`
- Spec: `nova-spec/13-RUNTIME.md` §4.2 (honoured), §4.1 and §4.4 (deviations
  recorded in §1); `nova-spec/20-STDLIB.md` §13 (`spawn_blocking`, not provided)
- `docs/adr/0010-conservative-scan-root-test-gating.md` — the `#[ignore]`d
  collection tests, including the two that cover the executor's rooting
- `docs/adr/0002-phase1-leaking-allocator.md` — why the collector is
  conservative, and why there is no unwinding to catch a panic with
- `docs/adr/0012-file-descriptor-lifecycle.md` (2026-08-14) — the identically-
  shaped leak this ADR's §1 first documented, recurring for `File`'s OS
  descriptor instead of a task's state object, and why closing *that* one
  needed its own document rather than a longer footgun bullet here
- `docs/adr/0013-io-poller.md` (2026-08-16) — the executor's third wake
  source, socket readiness, and the two footgun bullets this ADR's §1 gained
  in its 2026-08-16 amendment above, joining the deadline-starvation and
  livelock footguns this document already carried for the same reason
- `docs/adr/0022-process-shutdown-signals.md` (2026-10-04) — the graceful
  shutdown `std/http`'s `Server` builds on this ADR's implicit join: `listen`
  stops accepting, and `block_on` returns once every connection's task has
  finished its own bounded request
