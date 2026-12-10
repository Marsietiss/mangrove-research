# LARP-STUTTER-PORT-1: port four open upstream hitch PRs behind switches

Started 17:2x 12-10. Worktree W\larp-stutter-port, branch perf/larp-stutter-port, from perf/larp-update aa663ba.
No push, no posting, no game launch.
Resume 2 (qwen4-max) 17:4x: two Sonnet workers died on account limits (acct 7 17:27, acct 3 17:33).
State on disk verified: CLEAN at d73cf60. The five upstream merges are ALL in (the resume brief and
MAX's 17:4x board line said #5561 remained; git log shows it committed as 07e8ed6 — disk wins):
07e8ed6 #5561, 0b2833b #5559, 4cf2c9f #5567, 9ace567 #5133 (xgamesave test pick used to resolve
#5572's conflict), 728fcea #5572, d73cf60 #5573. Remaining: the four switch PRs, tests, exe, hand-back.

## Status
IN PROGRESS (resume 2). Merges done. Commits: #4404 fe353d1 (7 gpu + 12 core
tests), #2694 62c6ff5 (5 tests), #2673 f6367c4 (8 tests). #3326 implemented
(host/sendprep.rs planner + execute keeping today's sweep->guard->submitted
order; submit split into submit+submit_locked; execute_late -> late_flight +
execute_late_locked; submit_cut gated; admission line; 3 planner + 1 device
test), compiling/tests running. Next: full crate tests vs 703/159/398/28,
must-fail runs, release exe + sha256, hand back.
MAX started the ONE combined build (larp-combined 8d4292d) 18:1x and waits on
this branch. NOTE: user 18:07 lifted CONFIDENTIALITY for research publication;
this task still hands back a branch (no push; pushes need the user's word per
target). The port code/notes are unaffected.

## Limits / not done (first lines of the hand-back)
(none yet)

## Scope (from the brief)
- [x] upstream main merges: #5561 #5559 #5567 #5572 #5573 (plain) — all in at d73cf60 (+#5133 test)
- [ ] #4404 port, launch switch, default off, test + must-fail run
- [ ] #3326 port, same
- [ ] #2673 port, same
- [ ] #2694 port, same
- [x] review bugs of each PR read (gh reviews of all four, final approved heads; fixes in the diffs)
- [ ] interaction with LARP_DEFER_LISTS=1 per PR
- [ ] tests: gpu + hle (defer-lists), shader, loader vs 703/159/398/28
- [ ] release exe + sha256
- [ ] run recipe, WORKBOARD line

## Plan, and what the earlier notes change in it
Order: #4404 (cleanest, biggest measured prize), #2694, #2673, #3326 (most invasive host refactor).
One commit per PR with its tests; cargo only through tools\lock.cmd, background, wait for each.
Switch readers: larp_core::switch::on latched in OnceLock, with a cfg(test) thread-local override
(added to larp-core switch.rs) checked BEFORE the latch so tests can set per-thread values.
All four switches are runtime-only (no shader/blob change) -> added to pipeline/manifest.rs
RUNTIME_ONLY so toggling them keeps the warm manifest (MAX's combined build stays cache-warm).

Prior work (graphify-notes + brief's pointers):
- LARP-ASYNC-SUBMIT-1 (#1959 port): NEUTRAL at the card-bound spot (run h1230) — the submit path is
  not what holds the average frame there. These four PRs target submit SPIKES and cold pipeline
  waits (a different cost): p99/longest-frame cut is the prize, mean ms little (GUESS, I_Lim until
  measured here).
- LARP-RQ-STUTTER-1: play.log hitches made=0 = driver #3977, not defer's; defer-lists is not the
  hitch source these PRs address.
- CNF-RELOOK-2 sec 2c + item 6: one-time LUT pipelines must never be dropped by a wait budget.
  #2673's claim_async_skip returns false for lasting() (compute + BAKE_PIXEL_SHADERS) — LUT/lighting
  caches are compute/lasting, so their waits stay. Kept.
- SUBMIT-DESCRIPTOR-DESIGN-1: the un-banked submit/descriptor CPU levers (pack/prune, MAP_CHEAP,
  HEAP_ROUNDS_COVER) are separate work; #3326's sendprep is the "send as prepared" lever, complementary.
- UPSTREAM-SWEEP-B "Frame preparation, fences, present, pipelines": earlier read of these PRs;
  no port attempted before this task.

## Review bugs found (gh reviews, final heads) and what our port does
- #4404 (head 04cec36, approved): earlier heads had (a) HashMap alloc on every call -> fixed by lazy
  SEEN_MAP_THRESHOLD=96; (b) tests reimplemented the scheduler -> fixed by shared emit_mips_waves;
  (c) self-copy f==i emitted invalid SOURCE->DEST -> fixed by refuse-before-step + skip in scheduler.
  All three fixes are in the downloaded diff; ported as-is.
- #3326 (head 3c37ee3, approved): review fixed O(1) weight preflight, guard-before-LINE-snapshot,
  page-aligned per-shadow refresh envelope. BUT the final head still has two defects our port fixes:
  (1) execute_late_locked -> submit_locked never calls sweep (sweep moved into submit, late path
  bypasses it) — our sendprep calls host.sweep(true) once before the guards;
  (2) the PR swaps the submit lock order (submitted.lock before enter_submit_guard) while
  execute_own keeps guard->submitted — a deadlock risk. Our tree's order is sweep -> guard ->
  submitted (host.rs:11018-11030, execute_own 10904-10906). Our port KEEPS it: sendprep acquires
  the group guards (max 2, PARTS=2) BEFORE submitted.lock, holds submitted across all groups,
  passes each group's guard into submit_locked (advance_started consumes one guard per submission).
  Unused guard drops via ActiveGuard::drop (the existing abort path).
- #2673 (head 9de4b0c): review fixed bounded dropped_once fallback, PHASES_DONE+120 gameplay frames
  + 3-window low-draw reset, env doc. Upstream enables bounded async BY DEFAULT; our port puts
  everything behind LARP_ASYNC_PIPELINES (off = today's synchronous wait_for). Values: off/0/unset
  = today; `once` = bounded first-miss skip (upstream's default behaviour); `1`/`repeat` = repeated
  skips (upstream's opt-in). lasting() pipelines and pre-world-load always wait.
- #2694 (head 5498336): review fixed OnceLock failure poisoning (non-caching try_precreate),
  the precreate/authoritative race (make_lock + get_or_init_serialized), Maker::Precreate attribution,
  PRECREATED_* retention counters. Remaining review concerns (title-streaming-thread latency of
  issued() precreate, retained-memory trade-off) are measurement asks, not code bugs — noted for
  MAX's run, not built around. Our port gates everything behind LARP_MIP_PRECREATE (off = today's
  plain get_or_init, no lock, report line unchanged).

## Commits
| PR | commit | switch | tests |
|---|---|---|---|
| #5561 | 07e8ed6 | (plain merge) | upstream |
| #5559 | 0b2833b | (plain merge) | upstream |
| #5567 | 4cf2c9f | (plain merge) | upstream |
| #5133 | 9ace567 | (test pick for #5572) | upstream |
| #5572 | 728fcea | (plain merge) | upstream |
| #5573 | d73cf60 | (plain merge) | upstream |
| #4404 | fe353d1 | LARP_MIPS_WAVE | 5 scheduler + 2 device; 12 core switch |
| #2694 | 62c6ff5 | LARP_MIP_PRECREATE | 3 serialization + 2 device |
| #2673 | f6367c4 | LARP_ASYNC_PIPELINES | 4 world-load/claim/parse |
| #3326 | (pending test) | LARP_SENDPREP | 3 planner + 1 device |
Base aa663ba (perf/larp-update). Branch perf/larp-stutter-port.

## Switches
| name | values | default | launch/live | PR |
|---|---|---|---|---|
| LARP_MIPS_WAVE | 0/1 (switch words) | off | launch (latched) | #4404 |
| LARP_MIP_PRECREATE | 0/1 | off | launch (latched) | #2694 |
| LARP_ASYNC_PIPELINES | off/0, once, 1/repeat | off | launch (latched) | #2673 |
| LARP_SENDPREP | 0/1 | off | launch (latched) | #3326 |

## Per PR (what it does, review bugs, our changes, LARP_DEFER_LISTS=1)
### #4404 O(1) seen + wave-batched barriers in Host::mips_send (host.rs:8823)
- find(): linear Arc::ptr_eq scan -> lazy HashMap at 96 unique textures (Arc::as_ptr keys; seen
  holds every Arc until the batch ends, so keys are stable).
- Per-op ResourceBarrier(&[1]) flushes -> emit_mips_waves batches disjoint transitions into one
  wave; a texture changing role within a wave (COPY_DEST<->COPY_SOURCE) flushes and advances
  wave_gen. Same-state reuse stays in the wave. Final rest-state barrier unchanged (one flush).
- Self-copy f==i refused before step building (say-once error + debug_assert), skipped in scheduler.
- LARP_DEFER_LISTS=1: mips_send drains crate::mips::OPS (the mip-handle queue), not title command
  lists; defer-lists changes who records title lists, not the mip op queue. No interaction: the
  switch works the same with defer-lists on or off. (Verified by reading mips.rs queue/take.)
### #2694 pre-create mip host textures off the submit thread (mips.rs issued/landed, texevents.rs)
- issued(): validated change, open==0 && !found && hosted not made -> try_precreate on the title's
  streaming thread. landed() Work::Change: try_precreate on the IO completion worker.
- try_precreate: non-caching (transient VRAM failure leaves made unset, NOT_MADE not incremented);
  make_lock serializes with texture()'s get_or_init_serialized so a successful precreate is never
  raced/discarded. Maker::Precreate=3, MADE_BY[4], PRECREATED_LIVE/PEAK/PENDING/PEAK_PENDING counters.
- Off path: texture() keeps plain get_or_init (no lock), Drop/report unchanged.
- LARP_DEFER_LISTS=1: precreate runs on issued/landed threads (title streaming / IO worker), never
  on a defer-lists recording worker; texture() is consumed by mips_send/drain on the submit thread.
  make_lock is per-Hosted, taken only by texture()/try_precreate — no lock-order interaction with
  the deferred-list mutexes. Same behaviour with defer-lists on or off.
### #2673 async non-lasting graphics pipelines after world load (pipeline/make.rs, host.rs Meter)
- ready() DefaultPath + waits_for_all(): claim_async_skip(lasting, world_loaded, dropped_once, repeat)
  decides skip vs wait_for. world_loaded = PHASES_DONE && GAMEPLAY_FRAMES>=120; Meter::frame_at
  notes gameplay frames (>=500 draws/window) and resets after 3 low-draw windows.
- LARP_DEFER_LISTS=1: with defer-lists, draws record on worker threads; ready() runs on whichever
  thread asks for the pipeline. dropped_once is a per-Pending AtomicBool (swap AcqRel) — exactly one
  skip across threads in bounded mode, same as upstream. The Meter hook is on the present thread
  (title presents), independent of who records. No interaction.
### #3326 sendprep: split large late submissions into closed groups (queue.rs submit_cut, host.rs, host/sendprep.rs)
- submit_cut's late path (first>0 && late()) -> sendprep::execute when on. Planner: weight>=96,
  >=2 lists, no duplicates; cut at 50% weight only where the suffix is closed against the prefix
  (no Run, no title-write-over-read, no read-over-write incl. page-aligned per-shadow refresh
  envelopes, no non-carded shadow refreshed in both). Max 2 groups, MAX_TRIES=4.
- Our fixes vs the PR head: sweep kept (once before guards); lock order kept (guards before
  submitted, held across groups); submit split into submit (prefix+lock) + submit_locked
  (caller's lock+guard), execute_late's post-submit part extracted to late_flight shared with
  execute_late_locked. Off path: submit_cut's today two lines unchanged; submit's call sequence
  unchanged (sweep->guard->lock->body).
- Admission line (per frame, switch on): considered = split + whole(small_or_dup) +
  whole(below_weight) + whole(no_safe_cut), unaccounted=0; cut attempts = accepted + refused by
  kind (run, non_carded_refresh, title_write_over_read, envelope_cross, envelope_same_widened,
  read_over_write).
- LARP_DEFER_LISTS=1: sendprep reads HostList::deferred() (the same steps defer-lists workers
  produce); with defer-lists the steps are translated by workers but final once the list is closed
  and submitted — the planner sees identical Step data. deferred() is a per-HostList mutex taken
  under submitted today (submit's ASK_SCRATCH loop) and in sendprep the same way: no new lock order.
  The split sends groups through the same execute_late path defer-lists already uses.

## Tests
(to fill: per-PR tests + must-fail runs + crate totals vs 703/159/398/28)

## Exe
(to fill)

## Run recipe
MAX's ONE combined build (user 17:24), all new switches on, one run, PresentMon CSV
(tools\presentmon_stats.py: p95/p99/>33/>100 ms). Waterfront night spot + a driving segment.
30-frame contact sheet + A-B-A blink map before any verdict (FIRST RULE).
Switch list for the combined build (launch env, all latched at first use):
- LARP_MIPS_WAVE=1
- LARP_MIP_PRECREATE=1
- LARP_ASYNC_PIPELINES=once   (upstream's measured bounded default; `1`/`repeat` is the
  aggressive arm — try it only if bisecting after the combined run, since repeated skips
  can drop a draw for the whole compile window)
- LARP_SENDPREP=1
- LARP_DEFER_LISTS=1 (the existing defer-lists arm; these four are independent of it)
Rejection criterion (written before measurement, from the brief): reject a switch whose
p99 AND >33 ms count do not fall, or that changes the picture. Mean ms at the card-bound
spot is expected to move little (GUESS, I_Lim until measured here); the prize is p99/longest.
Bisect only if the combined run fails (user 17:24). Each switch off = byte-identical old path,
so a bisect arm is just that switch unset.
Log lines that answer it: the per-5s "times between presents ... 99th ... longest" line
(host.rs intervals_line), plus the new per-frame admission lines while on:
"mips wave (LARP_MIPS_WAVE)", "async pipelines (LARP_ASYNC_PIPELINES ...)",
"sendprep (LARP_SENDPREP): ... considered = split + ... unaccounted 0".

## Sources: what each answered
- graphify-larp (rc2 snapshot): mips_send is in host.rs (not mips.rs; the Mips node is the op
  queue), framewaits.rs/pipeline.rs/descriptor.rs are the wait sites. Re-checked in the worktree:
  mips_send host.rs:8823, execute_late 10806, submit 11003, submit_cut queue.rs:288, Meter::frame_at
  host.rs:14938, ready() make.rs:651, Hosted texevents.rs:428, issued mips.rs:796, landed 979.
- graphify-notes: prior stutter/submit work = CNF-RELOOK-2 sec 2c, SUBMIT-DESCRIPTOR-DESIGN-1,
  UPSTREAM-SWEEP-B/C, LARP-ASYNC-SUBMIT-1 (neutral at card-bound spot), SWEEP-FIRST-1. No earlier
  attempt at these four ports. Changes to plan: keep LUT/lasting waits (#2673), prize is p99 not mean.
- gh -R larpcity/larp: all four PR bodies + diffs + full reviews/comments downloaded to
  W\builds\larp-stutter-port\pr\ (4404/3326/2673/2694 .diff/.comments.txt/.reviews.json).
  Reviews read: final approved heads carry the review fixes; two extra defects found in #3326's
  head (skipped sweep, lock-order swap) fixed in our port (above).
- graphify-kit: NOT applicable — none of the four PRs touches a console guarantee (they change
  host-side D3D12 recording scheduling, texture creation timing and pipeline wait policy; the
  title-visible contract is unchanged, and each switch off = today's path). No CP/GX/LD/MEM/WT
  rule is kept or broken differently by the on paths except timing (SILENT rules: counted by the
  new stats lines; title-visible behaviour change is the dropped-draw window of #2673, which the
  user's combined-run decision covers, and the picture check will judge).
- Exa/web: not needed — gh holds the PRs and their measured evidence; the brief's numbers come
  from LARP-RQ-UPSTREAM-1 (already read upstream comments).
- CPU stack summary W\logs\prof\n0700-q1.stacks.txt (read): sampled window (threads suspended per
  walk, NOT comparable frame times). The busy thread tid-42228 is 47% NtWaitForSingleObject (idle
  wait), the rest scattered 1-5% stacks in larp-ck2/nvwgf2umx (driver) — no single hot submit symbol
  dominates the capture; consistent with the brief's "spikes, not average" target and with
  LARP-ASYNC-SUBMIT-1's neutral result at the card-bound spot. The four PRs target the burst costs
  (mips_send scans/barriers, cold PSO waits, texture creation on submit) that a 10 s average capture
  does not resolve.