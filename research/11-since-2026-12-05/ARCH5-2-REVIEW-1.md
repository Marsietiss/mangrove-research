# ARCH5-2-REVIEW-1: independent review of max/arch5-2 1d72696aa (`VICTORY_COPY_ENGINE=pipe|pipeab|order`)

2026-12-06, review sub-agent (role: independent verification, Opus 5.5). no cargo,
no game. Diff read: `git diff 9ba59e0fe..1d72696aa` (merge-base with integration = 9ba59e0fe): copyengine.rs +599,
host.rs +140, shadow.rs +35. Findings formed from the code first; the author's note (ARCH5-2.md) was read afterwards,
only to check its claims (section 5).

## Verdict: FIX FIRST (cost-and-risk, I_Lim; the two fixes are small)

The join placement itself held up: I found no path on which a step reads a half-refreshed copy, writes title memory
while a piece is pending, or lets a piece of submission N run after N's submit call returns. Two things need fixing
before the run counts as evidence:
- **P1-1**: the correctness observer is vacuous. Its "positive control" is an arithmetic tautology, and its detector
  is zero by construction. A run would print `planted = caught` and `0` whether or not the pipe is safe.
- **P1-2**: the pipe arm erases the steps' own time from the frame line's `preparing`, so its `preparing` reads low
  by about the step time (~2 ms by the note's own figure).

If MAX runs before fixing: read only the `PIPEAB ... ms/frame` pair (wall clock, unbiased). Ignore the `preparing`
column, `front on the submitting thread` and the detector fields. Say in the run line that correctness was NOT
OBSERVED.

## Sources, per source

- Code graph (`graphify-code`): not used. The graph predates this branch, and every new site is in the diff. I read
  the call sites (`submit_inner` L12483, `refresh_front` L16668, `run_deferred` L15135, the `Batch` methods,
  `Shadow::update` / `update_free_legacy`, `watch::ask_flush_ahead` / `ask_ahead_done` / `asked` / `writes_with`,
  `lazy::land_range`, `shadow::wide_with`) directly in W\build-arch5-2 at its exact lines.
- Contracts (`docs\contracts\CP.md`): CP-A2 and CP-A25 (rows 43-44, 82-83, 122-123). WT, LD, MEM and GX were only
  checked for whether they apply (below).
- Kit: not used. No finding turns on a console guarantee beyond CP-A2 and CP-A25, which the contracts already
  restate in our own words.
- Exa: not used. No driver or D3D12 behaviour is in question.
- FAST switches: `rel045-dev2-check\cause-b1-rev\play-coolfox\profile-fast.txt` (14:22).

## P1-1: the observer cannot see what we fear, and its control cannot fail (vacuous-zero rule)

What I found in the code:
1. **The planted control is a tautology.** In copyengine.rs `Pending::join_now`:
   `let planted = self.planted.then(|| self.ours_at.wrapping_add(1) != self.ours_at);`. A number always differs
   from itself plus one, so `caught == planted` holds by arithmetic. The control never goes through `OURS`, the
   thread-local, `ours_wrote()`'s `front_bits()` gate, or any write site. It would still read "caught" if
   `ours_wrote` were compiled out, if its gate were always false, or if the compare were inverted.
2. **The detector is zero by construction.** `ours_wrote()` is called only in `run_deferred`, in the Copy, Placed
   (free) and Run arms. None of those kinds is in `step_beside_front`, so the loop-top
   `batch.front_join(...)` (host.rs L15158) has already taken `front_pending` before any of those calls. As a
   result, `OURS` cannot change between hand-out and join on the submitting thread. The detector can only fire if
   a future edit makes one of those kinds "beside".
3. **It is blind to every other route.** `OURS` is a thread-local, so it does not see:
   - landings on helper threads (`VICTORY_LAND_ON_HELPER=1` is in FAST);
   - lazy landings done by a beside fill on the submitting thread (`lazy::land_range` writes title memory; no
     `ours_wrote`);
   - texture read-backs and kernel or HLE writes into title memory;
   - the heap-twin thread (`VICTORY_TWIN_AHEAD=1`);
   - other title threads.
   It also never looks at bytes, so a half-refreshed copy read by a step cannot show up in it.

Sequence that makes the run's evidence worthless: a future edit marks `Step::Placed` as beside. A Placed step then
writes title memory while a piece is still taking that range, so the copy gets the later epoch. Even then the
counter stays 0 on every route except the three instrumented arms, and `planted = caught` is printed regardless.
CONDUCTOR: "a broken observer produces exactly the result you want to see". Contracts: CP-A25 (no bookkeeping of
ours may lose or misplace a pre-call write) is what the observer claims to guard; as built, it observes nothing.

Smallest fix:
- **(a) A real control.** On a planted spread, call the production `crate::copyengine::ours_wrote()` on the
  submitting thread right after `Pending::begin`. At the join, caught = `OURS.get() - ours_at >= 1`; then subtract
  the planted 1 before computing `ours_while_pending`. This exercises the gate, the thread-local and the compare.
- **(b) An observer of the hazard itself.** Add a process-wide `PIPE_PENDING` atomic, set at hand-out and cleared
  at join. Check it in the title-write routes that can run beside the pipe: `copy_mapped(.., title_dst = true)`,
  `lazy::land_range` when it lands, `heap_twin::wrote_through` / `ours_at`, and the landing paths. Count by
  thread: submitting vs other. Other threads are expected to be non-zero, since that is the old path's race too.
  The submitting thread must read 0.
- **(c) Optional byte check.** At 1-in-N joins, re-read the first 256 bytes of each 64 KiB block of the piped spans
  and compare them with the copy. This is the `refresh_check` pattern in shadow.rs. It is NOT OBSERVED today, and
  the note says so.

Test that fails today:
- `copyengine_pipe_control_goes_through_ours_wrote`: with `FRONT = F_PIPE` and mode COUNT forced, make `ours_wrote`
  a no-op through a test hook. The planted join must then report `caught = false`. It reports `true` today.

## P1-2: the pipe arm erases the steps' time from `preparing` (measurement bias toward the pipe)

Where it happens (host.rs, the `finish` closure in `refresh_front`, pipe branch):
`summed[0] = PREPARING[0].now - before[0]`, followed by `PREPARING[0] -= summed[0]` and `+= paid_ns/1000`. On the
old path this ran right after the spread, so `summed` held only the pieces' `Self::update` time. Under `pipe` it
runs at the join. By then the following have also been added to `PREPARING[0]`:
- each finished list's `run_deferred` time (`PREPARING[0].fetch_add(us)`, L15343);
- `batch.fill()`'s `took` (L16952), which runs before `JOIN_END`.

All of it is subtracted. The pipe arm's `preparing` therefore loses the copies' and fills' time, about the "2.3 ms
of the submitting thread" the note cites.

Sequence: a pipeab launch where piping gains nothing in wall time. `preparing` still reads ~2 ms lower in the PIPED
turns, and the line reads like a win.

Smallest fix: time the pieces themselves. Add an `AtomicU64` in `Shared`; the `work` closure adds each piece's
`Self::update` / texture µs to it. `finish` subtracts exactly that, not the global delta.

Test that fails today: `pipe_finish_keeps_step_time_in_preparing`. Begin a Pending with no-op work, add 1000 µs to
`PREPARING[0]` on the submitting thread, then join. `PREPARING[0]` must still hold ≥ 1000 µs plus the paid time.

## P2

- **P2-1: front pieces run inside `batch.fill()` are misattributed.** `wide_with` makes the waiting thread pop any
  queued job (shadow.rs L4007-4016), including the Pending's helper jobs. So `batch.fill()` at the end of the steps
  (wide fills are on in FAST) can run the whole remaining front spread inline. Correctness is fine: each piece runs
  once and the join still waits. The effect is that `run by the submitting thread at the join` and `front on the
  submitting thread` read low, and `fill_wall` reads high. Fix: count pieces run on the submitting thread by thread
  id, wherever they run. No test needed beyond that count.
- **P2-2: the pending window is wider than the old spread.** The pieces now read title memory until the join, not
  just during the spread (~250 µs per spread). The journal's standing ask-ahead
  (`ask_flush_ahead` at hand-out, `ask_ahead_done` at join) also stays open longer. So:
  - other threads' writes after the call can reach the copy and miss a fill, or the reverse;
  - other askers through `watch::asked` / `writes` with `standing = true` get the hand-out-time answer for longer.
    The heap twin uses `writes_now` (`standing = false`) and is not affected.

  Contract: CP-A25 freedom (a write after the call need not be seen) and CP-A2 (reading later, up to execution, is
  legal), so this is kept. The note's claim "no later moment is used" (CP-A2 row) is wrong: a later moment is used,
  and it is still legal. WT: SILENT on how long an ask-ahead may stand; NOT OBSERVED.
- **P2-3: helper jobs outlive the submission.** Up to `jobs_n` helper jobs stay queued after the join if the joining
  thread drained the pieces. They hold `Arc<Shared>`, which holds the `work` closure: the spans' `Arc<Shadow>`, the
  front textures' `Arc<Staging>` and the spans `Vec`. Those are released later on a helper thread, not at the end of
  `refresh_front`. No piece runs: `claim` returns None. A shadow's last reference can therefore drop on a helper,
  later than before. Fix: drop `work` from `Shared` (an `Option` taken at the join) before `finish`.
- **P2-4: the host-level join placement has no test.** The note admits this. Feasible today: a unit test of
  `Batch::step_beside_front` over the variants that need no shadow (`Copy(0,0,0)`, `Fill(0,0,0,None)`,
  `Run(Box::new(||{}))`, `Host(..)`, `Plane(..)`) that must say false for Copy, Run, Host and Plane. A second test:
  a `Batch` with a `front_pending` built by `Pending::begin_with` (local spawn) must have `front_pending.is_none()`
  after each of `flush`, `flush_one`, `title_wrote`, `title_written`, `title_written_at` and `refresh_textures`.
  Today, removing `JOIN_END` or marking Copy as beside passes all 11 copyengine tests.
- **P2-5: a panicking piece hangs the join.** If a piece panics on a helper, `finished` never reaches `n`, and the
  join waits on its condvar with no timeout until the title's hang watchdog fires. `wide_with` has the same shape,
  so this is not new. I did not check whether either catches a panic. A panic on the submitting thread unwinds into
  `Drop for Pending`, which runs pieces during unwinding; a second panic there aborts.
- **P2-6: the non-gathered fill path is unchecked.** With wide fills and soft-fast both off, a Fill beside the pipe
  runs `slot.lux_fill` / `frame_fill` (native SR / camera hooks). I did not check whether they read host copies. FAST
  has wide fills on, so this path is unreachable there.

## Answers to the seven questions

1. **Every reader or writer is preceded by the join: yes on every path I found.**
   - Loop-top join for every kind except Refresh (`Batch::add`: only batch maps; `ahead` was filled before
     hand-out), Fill (gathered: `push_fill` only; not gathered: title memory into upload memory) and Texture with
     WIDE_TEXTURES (`texture_due_at` / `push_due` only).
   - Every Batch method that refreshes, flushes or writes joins first.
   - `JOIN_END` comes before `flush` and before anything goes to the card. Under the strict router there is also a
     join between lists.
   - Early exits: there is no `?` or return in the lists loop. `run_deferred` has only `continue`. A panic unwinds
     into `Drop for Pending`, which joins.
   - A submission with no steps joins at `JOIN_END`. A spread with fewer than 2 pieces or no helpers is refused and
     runs the old way (counted).
   - Between lists without the strict router, `prelude_uploads` joins through `refresh_textures` when it has
     uploads. `prelude_plan` / `record_*` only record states and commands.
   - Device lost and list recycling are outside this function: the Batch is a local in `submit_inner`, dropped at
     its end.
2. **The snapshot rule is kept.** A piece runs only through `claim` inside N's `submit_inner`, which joins before it
   returns. A title write ordered after N's call (same thread, or synchronised with its return) cannot meet a piece
   of N.
   - Write tracking between hand-out and join: the journal's ask-ahead stands from `ask_flush_ahead` (hand-out) to
     `ask_ahead_done` (in `finish`, at join).
   - Who else can change it: title threads (kernel bits, guard faults), the heap-twin ahead thread (asks
     `writes_now`), landings on helpers. Those are the same parties as on the old path, for a longer window (P2-2).
   - The journal records a per-page asking number; nothing consumes it, so a write after the hand-out is not lost.
     It is seen by the next asking.
3. **Refresh / Fill / Texture: none reads a refreshed copy or writes title memory.**
   - A fill reads title memory and writes list upload memory.
   - A pending piece reads title memory and writes the host copy and the heap twin (`heap_twin::refreshed`).
   - A lazy landing that either one triggers (`land_range`) is serialised by the slot lock before any read, so the
     order does not change the bytes either reads (CODE; LD kept).
   - FAST switches checked: heap twin, alias extra buffers (views of the twin), land changed / lazy land, PROT_LAZY=3
     (write protection; fills only read), unified back (copy-back only). None adds a write by a beside step.
   - Only a third-party write in the window can make the copy and the fill disagree. CP-A25 calls that the title's
     race (P2-2).
4. **The observer: no** (P1-1). It is blind to everything except three instrumented arms, which are structurally
   after the join. Its zero means "no observation". Its control fires by arithmetic, in test and in shipping alike.
5. **Reachability.**
   - Off (unset / `0`): the pipe branch sits inside `if copyengine::counting()`. `front_pending` stays None. The
     additions are one None test per step and per Batch method, relaxed loads in `ours_wrote` / `order_now` /
     `now()`, and one more `Batch` field. No lock, clock, allocation or behaviour change. `count` alone still takes
     the old path (refused `pipe_off`) plus counters, and its 1-in-8 sample now skips tables over 8,192 fills.
   - With `pipe` under FAST: `refresh_front()` is reached through `VICTORY_JOIN_PARTS=8`. The pipe needs at least
     2 pieces and helpers (`VICTORY_WIDE_THREADS=8`). WIDE_FILLS and WIDE_TEXTURES default on, so Fill and Texture
     steps are bookkeeping only.
   - `ahead_of_writes` needs REFRESH_AHEAD (default on), `wide_refresh` and `watch::light`. I did not trace those
     defaults; the author's run 132729 (21.1 front spreads a frame) is the reachability evidence (MEASURED by the
     author, not by me).
   - `pipe` forces mode COUNT, so compare against `count` (pipeab does), never against unset.
6. **Deadlock and stall: none new found.**
   - Joins run with only the HostList's deferred guard and the submission lock held. Neither is taken by the work
     the pieces do (shadow `pending` / `copied` locks, the journal, the lazy slot locks, the texture mapping lock).
   - No free helper: the joining thread claims every unclaimed piece itself, so it only waits on pieces already
     claimed.
   - The wait is unbounded (condvar), as `wide_with`'s is. The bound is the longest claimed piece. P2-5 covers the
     panic case.
7. **The tests (11 in copyengine::) would all pass if the claim were false.**
   - None touches host.rs.
   - The must-fail case calls `ours_bump` directly, not `ours_wrote` or a write site.
   - The control test asserts the tautology.
   - Findings with no failing test today: P1-1, P1-2, P2-4 (join placement), P2-3.

## 5. The author's note, checked

| claim (ARCH5-2.md) | review |
|---|---|
| "Positive control in the shipping configuration ... the detector must catch it" | WRONG: tautology (P1-1) |
| "WRITES OF OURS WHILE PENDING must be 0 (a write site that does not join first)" | zero by construction for today's sites; blind to other routes (P1-1) |
| CP-A2 "no later moment is used" | WRONG, but harmless: pieces read up to the join, a later moment that CP-A2 allows (P2-2) |
| join points list; "nothing of one submission is pending in the next" | CONFIRMED |
| "no step beside the spread calls the watch" | CONFIRMED for the submitting thread; other threads still read the standing ask-ahead longer (P2-2) |
| "refresh and fill both land before reading" | CONFIRMED (`land_range` under the slot lock) |
| off path byte-identical | CONFIRMED |
| 11 tests passed | not re-run (no cargo); they cannot fail for P1-1 / P1-2 / P2-4 |

## Tried and could not break

- A Copy, Placed, Run, Host, Plane or GpuWrite step before the join: the loop-top join catches every one.
- The Batch helpers called from steps (`title_wrote`, `title_written_at`, `flush_one`, `fill` + `title_wrote`),
  under both WRITTEN_AT and KEEP_AHEAD: each joins first.
- `prelude_uploads` beside the pipe: it joins through `refresh_textures`.
- Card-taken copies and fills (CARD_STEPS=2): skipped as on the old path; executed on the card after the join.
- A second spread overwriting `front_pending`: `refresh_front` is called once per `submit_inner`.
- A lost wakeup in `join_now`: `finished` is incremented before the lock and notify; the waiter re-checks under the
  lock.
- Memory ordering: `finished` is AcqRel and read with Acquire, so the pieces' copy writes happen-before the join's
  return.
- A piece of N after N+1: impossible without `submit_inner` returning, and every return path drops or joins.
- An early `ask_ahead_done` effect on the beside steps: none of them asks the watch.

## Not checked

- Whether any `submit_inner` runs after the title's submit call has returned (`late = true` or held-list paths).
  If one does, the wider window (P2-2) could cross the call. The old spread has the same exposure, but for less
  time. U_Lim.
- The defaults of `wide_refresh` / `watch::light` (reachability rests on the author's measured count).
- Panic handling in the helper loop (P2-5).
- The native fill hooks off FAST (P2-6).
- The deeper interplay between lazy landing and the journal for pages a piece skips as unchanged. It matches the
  old path; not traced further.
