# FOX-ALL-REVIEW-1 — independent review of the joined fox-all diff (review gate, before any run)

MAX-agent (review sub-agent, NOT the author), 2026-12-02. Read-only: no code edited, no build, no
game run, no subagent. Target: `W/build-fox-all`, branch `max/fox-all`.

**VERDICT: RUN WITH CHANGES** (conditions in section 6; the one P0 is already fixed at the current
HEAD — the change that matters is *which commit the exe is built from*, plus a hard picture gate on
the WC_BAR arm).

## 0. Target commit moved under the brief — read this first

The brief names head `651e1d051` and diff `e9129ed77..651e1d051`. The worktree HEAD is now
**`4030004c9`** (clean, `git status` empty). `651e1d051..4030004c9` is exactly one line in ab.rs.
Everything else in the joined diff is identical between the two, so the analysis below holds for
both; the ab.rs finding differs.

Sources used (per the rules): graphify-code `query_graph` (watch.rs `title_memory_written`/`came_back`/
`guards`/`Arming`/`settle_arming`; host.rs `Batch`/`ahead_insert`/`title_written_keyed` — snapshot
line numbers re-read in the worktree); graphify-kit `query_graph` (GPU_UPLOAD,
`OpenExistingHeapFromAddress`, `CopyBufferRegion`, XMem write-watch); `W/docs/contracts/` CP/GX/LD/
MEM/WT rule ids (kit 10.0.26100.9661); `W/docs/anchors/LOCK_ORDER.md` + `CODEBASE_MAP.md`; the port
notes FOX-FREEZE-1 / FOX-COPYUP-1 / FOX-ZEROCOPY-1 / BESIDE-FIX-3 / BESIDE-FIX-4 / FOX-ALL-AB-PLAN.
**Exa: not used** — no driver/D3D12 question arose that the kit graph + the code's own SAFETY
comments did not answer (GPU_UPLOAD mapping, `CopyBufferRegion` execution-time read, allocator
Reset-after-fence are all kit/code facts, not web facts). Every claim below is labelled.

## 1. P0 — found in the brief's commit, ALREADY FIXED at HEAD (verify the exe)

**P0-1 (CODE, ab.rs:129 in 651e1d051): the settled-world gate was left disabled.**
`Windows::new` had `lead_in: false, // MUST-FAIL DEMO: the gate removed`. With `lead_in` hard-off,
`VICTORY_AB_MIN_DRAWS` does nothing: the phase clock starts at the first present, the save's load
becomes phase 0, and the must-fail test `the_clock_waits_for_the_world_and_leaves_the_load_out`
FAILS (at second 21 it returns `Some(0)` where the test asserts `None`). This is exactly the
BESIDE-FIX-4 bug the port was meant to fix, re-introduced by the must-fail demo not being reverted.
- **Breaking sequence (651e1d051):** launch with `VICTORY_AB=20,...,VICTORY_AB_MIN_DRAWS=1000`;
  the load's 7-13-draw presents and the 21 s first-world frame land in the early phases; the
  beside/freeze arms are judged against the load, not a settled world -> the A/B is void (the
  21 s "stall" of run 232227 reads as an arm again).
- **Status:** fixed by MAX in `4030004c9` -> `lead_in: min_draws > 0`. Verified correct: min 0 =
  old clock (`without_the_gate_the_first_present_begins_the_clock` passes), min>0 waits for
  `settled_world` (draws>=min AND queued*100<=draws; reachable with the queue parked at 1-2 and
  6000 draws: 2*100<=6000). The must-fail test now passes.
- **ACTION (the "change" of the verdict):** build the exe from **HEAD 4030004c9**, NOT 651e1d051.
  Confirm check.py's `ab` group is green (the must-fail test is the control). If the exe was
  already built from 651e1d051, rebuild. Smallest fix if ever reverted: `lead_in: min_draws > 0`.

No other P0. I scanned the whole joined diff for other left-in demo/sabotage markers
(`MUST-FAIL DEMO`, `todo!`, `unimplemented!`, hard-coded gate-offs): none (the one `panic!` hit is a
legitimate refused-put test control).

## 2. P1 findings

**P1-1 (CODE + KIT CP-A25, shadow.rs wc_bar / lookup_with): WC_BAR=3 placed-copy WAR under relay is
unproven, and the gate does not cover it.** [KIT CP-A25 freedom clause: "once every reader of a
range has read it, **and not before**, the title's next bytes may replace ours."]
- The `!allow_uav` + whole-write-combined gate keeps **LD-A1** (shaders cannot store there, so the
  mapping never diverges from a GPU write) — that part is sound and tested
  (`wc_bar_places_only_read_only_write_combined_buffers`).
- It does **not** keep CP-A25's WAR freedom: a placed copy has no per-submission snapshot, so a
  refresh at submission N+1 writes the same mapping that submission N's shaders may still be
  **reading** under `VICTORY_RELAY` (exp2 runs RELAY=2). Bytes are replaced before every reader
  read them. The note (FOX-ZEROCOPY-1) admits this UNPROVEN; there is **no device-free must-fail**
  for it — the gate tests pass even if the WAR corrupts a frame.
- **Breaking sequence:** all-on arm, RELAY=2, a non-UAV WC buffer refreshed every submission;
  submission N's draw reads the mapping while N+1's refresh overwrites it -> torn/late texels
  (faces/hair/glass), intermittent.
- **Smallest fix / condition:** this is acceptable ONLY as a gated experiment. The all-on arm MUST
  picture-check against all-off (recorder KEEP, user eye; "a glitch A lacks ends the arm" — already
  in FOX-ALL-AB-PLAN step 3, elevated here to a hard gate). Before any default-on: a per-flight ring
  or a refresh wait on the last flight that read the buffer. Do not ship WC_BAR=3 on the fps number
  alone. (Same exposure as the judged-neutral WINDOWS_BAR_MB, but windows have no shader readers;
  WC buffers do.)

**P1-2 (CODE, host.rs SharedPreludeAlloc / Sent / Flight): the allocator reset-after-GPU-done is
correct by construction but has NO must-fail test on the real flight lifetime.**
- Verified sound (CODE): the shared allocator is taken+Reset at submit, moved into `Sent.prelude_alloc`
  (both handoff and late paths), then `Flight.prelude_alloc`, and dropped ONLY at the flight landing
  (host.rs:10387 / 11101, after the fence is crossed — `card_done`/`own.landed()`/`read_backs_flight`
  run first) or after the synchronous `WaitForSingleObject(INFINITE)` (host.rs:12139). The pool
  (`SHARED_PRELUDE_ALLOCS`) is fed only by that drop, and `take()` Resets only pooled allocators. So
  Reset never lands on an allocator whose lists still execute (GX-A10 / GX-A9 kept). The
  one-list-recording guard (`begin_recording`) is correct; `&mut self` + the submitting thread's
  sequential loop serialize recording.
- **Test gap:** `a_shared_prelude_allocator_records_one_list_at_a_time` and
  `..._returns_to_the_pool_only_when_dropped` exercise the TYPE in isolation (take/drop/pool). Neither
  would fail if a regression dropped the allocator at `Sent` (before the flight lands) instead of at
  `Flight` — the exact reset-while-executing corruption. The last-key cache DOES have a strong
  differential must-fail (`the_last_key_cache_of_add_changes_no_decision`).
- **Smallest fix (recommended, not a run blocker since the code is correct):** a test that builds a
  Sent with a prelude_alloc, drops the Sent without landing, and asserts the allocator did NOT return
  to the pool (or a flight-lifetime test that the pool only receives it after the fence). Name it in
  the note. Until then the reset timing rests on code reading, not a control.

## 3. P2 findings (safe / latent / test gaps — state the smallest fix, do not apply)

**P2-1 (CODE, watch.rs Arming::drop): panic-path lock-order inversion.** Normal order is sound:
`guard()` does `drop(g)` (GUARDS) THEN `arming.finish()` -> `arm()` -> `set()` -> `lock_vp_range`
(stripe), so no stripe is taken with GUARDS held; the entry points take `lock_vp_all()` before
`guards()`; `set()` releases its stripe before `arm()` takes GUARDS at the end. BUT on an unwind
inside `guard()` while `g` is held, locals drop in reverse order: `Arming::drop` -> `arm` -> `set` ->
`lock_vp_range` takes a stripe **with GUARDS held**, inverting the order against a VEH handler that
holds all stripes and waits for GUARDS -> deadlock during the panic. Exceptional path only.
Smallest fix: in `Arming::drop`, skip the stripe (or assert no GUARDS held) — the panic path need not
serialize protection. Not a run blocker.

**P2-2 (CODE, host.rs title_written_keyed + ahead_forget_over): STEPS_FAST + CHEAP_PREP combo is safe
but untested.** `title_written_keyed` removes `ahead` entries without setting `ahead_index_dirty` or
shrinking the envelope. Verified SAFE: removals only ever leave the envelope an **over-approximation**
(ahead_min<=true min, ahead_max>=true max, ahead_max_len>=true max span) and `ahead_sorted` a
**superset** of `ahead`; `ahead_forget_over`'s per-entry `dst<to && from<end` check is exact, and
`ahead_insert` re-initializes the envelope when `ahead.is_empty()`. So the binary search forgets
exactly the overlapping spans. The differential test only exercises `ahead_insert`/`title_written_at`,
not the keyed-removal path. Smallest fix: add a differential round that removes via
`title_written_keyed` (CHEAP_PREP on) with STEPS_FAST on. CHEAP_PREP is not in the all-on arm, so this
is latent for the planned run.

**P2-3 (CODE, watch.rs GUARD_SHARDED): the mapping/free arming-wait (WT-A14 narrowing) has no
concurrent test.** `armed_and_opened` now waits for every arming when sharded; `title_memory_freed`/
`title_memory_changed` take all stripes before GUARDS. The must-fail
`a_range_across_two_stripes_is_guarded_at_both` is single-threaded (guards two stripes, sees both
writes) — it fails if a stripe is skipped/split, but does NOT exercise a mapping/free racing an
outside arming. The note admits this ("an argument, not a test"). The early return in
`title_memory_freed` when `noted` is empty was checked: it returns before the arming wait only when
there are no noted blocks of the range, and `armed_and_opened` is still reached for the sharded case
via the `guard_sharded() ||` branch — safe. Smallest fix: a two-thread test (mapping change vs an
arming holding a stripe). Argument stands; count it in the A/B (map-time WAIT vs HOLD).

**P2-4 (CODE, shadow.rs L0_DMA): heap lifetime vs CopyBufferRegion execution is latent, not
exercised.** `try_open_low_l0_dma` -> `inplace::place_part` -> `private_whole` requires MEM_PRIVATE +
MEM_COMMIT + PAGE_READWRITE + one region covering the whole range. Title memory under write guards is
MEM_MAPPED / PAGE_READONLY (or split), so it **refuses safely** (Err -> None -> CPU side goes up as
before). Confirmed: on the default route L0 opens on nothing (the xmem MEM_PRIVATE|MEM_WRITE_WATCH
substrate is deliberately not ported). IF it ever opens (LOW_PRIVATE_WATCH returns), the L0Dma heap
lives in `Card`/`Shadow` but the title could VirtualFree/remap the backing while a `CopyBufferRegion`
from it executes — nothing here fences that (the note's CP-A25 "reads at execution" weakness). The
per-run gate (`card_l0_dma_allows`: !allow_uav, !changes_only, !send_changed, !written, bounds) is
correct and tested. Smallest fix when the substrate returns: hook `title_memory_freeing`/`changed` to
wait the last flight that DMA'd from the heap before the free. Not a blocker now (0 buffers opened).

**P2-5 (CODE, host.rs burial grave vs RETIRED_OLDEST): BURY_ASIDE drains without re-noting the
watermark — stale-LOW, safe.** `burial.rs` Grave drains `RETIRED` shards directly (line ~301) and does
not call `note_retired_oldest`. After a grave drain the true front rises but the watermark stays at
the old (lower) value -> `watermark > finished` is less likely -> `bury_lagged` takes the lock and
re-notes. Never stale-HIGH (every push/merge goes through `with_retired_shard` -> note; drains only
raise the front). So correctness holds; the skip optimization is partly defeated until the next
push/bury_lagged when BURY_ASIDE+LOCK_TRIM are both on. The lock-free read race (bury reads watermark,
a push lowers the front and notes just after) delays a due entry by at most one bury cycle — the safe
direction (held longer, never dropped early), within the existing bury_lag tolerance. Smallest fix
(optional): have the grave note the watermark after its drain. Must-fail
`a_wrong_watermark_would_hold_a_due_entry` is a strong negative control.

**P2-6 (CODE, host.rs writing/kernel_writing/title_memory_written/views_mapped/splitting/freed/
changed): stripes are dropped before `open()`/the GUARDS-held work.** The pattern
`let mut g = { let _vp = lock_vp_all(); guards() };` releases the stripes at the block end, before
`open(&mut g, ..)`. Verified this is NOT a hole: `open`->`unguard` marks `g.disturbed` for any block in
`g.arming` (watch.rs:5986), and `settle_arming` re-opens disturbed blocks after the outside `set()`
finishes — the pre-existing GUARD_OUTSIDE mechanism, which GUARD_SHARDED reuses. The stripes-before-
GUARDS take drains in-flight `set()`s; an arming that noted under GUARDS before us and waits for a
stripe we held proceeds after we drop, and its note is already in `g` (handled by disturbed/settle or,
for freed/changed, by `armed_and_opened`). `came_back` is the exception that HOLDS the stripes across
`open` (the MAX hoist): `let _vp = lock_vp_all(); open(&mut guards(), at, at+1) != 0 || writable(at)`
— `_vp` is a sibling let, alive through the tail expression; GUARDS temporary drops first, then `_vp`
(reverse order, correct). The hoist is CORRECT (stripe held across open, order stripes->GUARDS,
`_vp` lives long enough). No fix needed; recorded because the brief asked to attack it.

## 4. What I tried and could NOT break (per port, with the invariant that saves it)

- **fox-freeze LOCK_TRIM fast path** (the brief's named race: a block becoming PROTECTED/ARMING
  between the bitmap check and the write). Could not break it. CODE invariant: `g.clean ⊆
  g.protected` under GUARDS, and `PROTECTED`/`ARMING` mirror them; `unguard` clears clean+PROTECTED
  together. So a guarded-clean block ALWAYS has PROTECTED set -> the tell never skips it. A block
  with PROTECTED clear is not guarded-clean, so the next arming takes it WHOLE (copies the current
  bytes, including the DS/xmem write) — the skipped tell would have found `guarded==0` and done
  nothing anyway. The ARMING check covers the failed-change window (ARMING set, PROTECTED clear,
  g.arming present) — must-fail `the_lock_trim_fast_path_does_not_skip_a_block_being_armed`. The
  concurrent-transition safety is a CODE argument (whole-take + clean⊆protected), not directly
  tested; I could not construct a losing interleaving. Bitmap writers: arm_run/alias_note set under
  GUARDS; settle_arming/unguard clear under GUARDS. (P2-3 notes the missing concurrent test.)
- **fox-freeze GUARD_SHARDED lock order / deadlock.** Could not break the normal path. Global order
  VP_STRIPE(ascending)->GUARDS holds: `set()` takes a stripe and never GUARDS inside (keep_ahead/
  protection_changed/wtaudit take their own locks, not GUARDS); `arm()` takes GUARDS only after all
  `set()` stripes are released; `guard()` drops GUARDS before `finish()`; the VEH handler
  (`came_back`/install) takes all stripes before GUARDS and runs on a title thread holding neither.
  No thread holds a stripe while waiting for GUARDS, so the handler's lock_vp_all cannot cycle.
  `lock_vp_range` masks stripes ascending and takes all 64 for a range spanning >=64 stripes
  (`last_s - first_s + 1 >= VP_STRIPES` -> u64::MAX) — a long run is never split. Only the panic
  unwind inverts (P2-1).
- **fox-copyup ASK_FLUSH (ask_more).** Could not break CP-A25/WT-A19. `ask_more`'s tail is
  byte-for-byte `ask_ahead`'s (note_hot, epochs_start, journal_mut WRITE lock held across
  epochs_noting + ahead_asked + ahead + note_any), the only difference being `ahead` EXTENDED
  (take+extend+disjoint) vs replaced. Journal read semantics (`answer_ahead`): a covered copy gets
  `(ahead_asked, written[page])`; `written[page]` is the monotonic asking that last found the page
  written, and a copy re-copies iff `written[page] > its taken`. Moving `ahead_asked` forward while
  keeping old coverage loses nothing: old-covered pages with no new write keep `written<=taken`;
  newly-written pages get `written=now>taken`. A write between two flushes is re-asked (ask_more asks
  ALL handed ranges, not just uncovered) and noted — must-fail
  `ask_flush_asks_a_flush_once_and_a_later_write_is_still_found` (sabotage: skip covered ranges ->
  page unnoted -> FAILS). `asked.is_empty()` -> false -> caller falls back to ask_ahead (which
  no-ops when kept) -> per-copy asking as before. Safe.
- **fox-copyup STEPS_FAST envelope/binary search.** Could not break. `partition_point(from <
  dst.saturating_sub(ahead_max_len))` starts at/before the first overlapping span (to<=from+max_len,
  to>dst => from>dst-max_len); the `while from<end` loop + exact `dst<to && from<end` check forgets
  exactly the walk's set. Envelope maintained even when the switch is off (live A/B safe);
  `ahead_insert` re-inits on empty; `ahead_clear` resets min=MAX/max=0/len=0/sorted/dirty. Batch
  derives Default (ahead_min=0) but `ahead.is_empty()` guards every read, so the 0 default is never
  used. Differential (30x300 random, >=100 real forgets) + boundary (touch vs first/last byte)
  must-fails are strong.
- **fox-copyup last-key cache (PRELUDE_SHARED_ALLOC).** Could not break the invariant. Every `ahead`
  mutation clears `last_ahead`: ahead_insert, ahead_clear, ahead_forget_over (top), flush_one (when
  !front and key matches), title_written_keyed (after gone.drain), title_written/title_wrote (via the
  helpers). Every `index` mutation clears `last_index`: add (sets on insert/extend), flush_one
  (after index.remove, before swap_remove), flush (index.clear). The two direct `batch.ahead.insert`
  sites (host.rs:18204/18237) are TEST-only (`mod refresh_tests`, walk path). `add()`'s cached-range
  short-circuit is valid because last_ahead==ahead[key] whenever last_ahead.0==key. Differential
  must-fail `the_last_key_cache_of_add_changes_no_decision` (plain vs cached, 5 phases incl. narrower
  re-insert and flush-move) is strong.
- **fox-copyup SOFT_FAST.** Could not break. `gather_fills(wide,soft)=wide||soft` gathers at the step;
  `fill()` drains ALL (`drain(..)`) with one `started` Instant; `!wide_fills() || len<FEW` uses the
  ordered for-loop when wide off (soft_fast's case), else wide_each_at. `title_written_at` does
  `fill()` first when a fill reads the written source — must-fail
  `soft_fast_gathered_fills_all_land_and_before_a_write_they_read` (a drain that skipped a fill, or a
  check on destinations only, FAILS).
- **fox-zerocopy WC_BAR accounting / gate / fallback.** Could not break the bookkeeping.
  `wc_mapped_for(size)` adds `size` to WC_MAPPED_BYTES and CARD_BYTES[0]; `mapped_card_buffer` makes a
  GPU_UPLOAD buffer `Width=size.max(1)`; `Shadow::width()`=buffer.Width=size; Drop subtracts
  `width()`==size (and `wc_mapped_give_back(size)` on registration-replaced subtracts size) — no
  drift, no underflow. `Shadow::new` sets card=None/window=false/mapped=false; wc_mapped_buffer sets
  mapped=true -> Drop's `else if self.mapped` branch is the right one. Caps: `wc_room_ok` uses
  saturating_add (u64::MAX does not wrap); BAR1 cap=min(1024MiB or env, budget/4); the "fifth free"
  rule (used+size>budget/10*8) and `mapped_card_memory()` gate; a refused `mapped_card_buffer`
  subtracts both back. Modes 1/2 refused with a warning (LD-A1). Must-fails
  `wc_bar_places_only_read_only_write_combined_buffers` + `wc_bar_falls_back_over_the_caps` are
  strong for the GATE; the WAR (P1-1) is the untested part.
- **fox-zerocopy L0_DMA send layout.** Could not break. `laid_out_with` routes a run to l0_runs only
  when `len>=L0_RUN_MIN(512) && l0(a,b)`; short runs stay pairs; refused runs go through upload
  memory; `at==0 && l0_total==0` -> None; `memory(host, at.max(16))` avoids a 0-size upload when all
  runs went straight. `Own` does `CopyBufferRegion(shadow.buffer, a, l0, bias+a, n)` and
  `copied_any = runs||l0_runs` drives the state transitions. Must-fail
  `l0_runs_take_no_upload_room_and_refused_runs_do_not` (refused run sent straight -> FAILS).
- **beside-fix3 ab clock.** Could not break the FIXED gate (see P0-1). `settled_world` reachable
  (queue 1-2, draws 6000). The beside P1-D/P2-E load-order tests (in_flight read BEFORE the bits,
  count lowered after the tell) and the same-value-store tests are present and were reviewed in
  BESIDE-FIX-3; the cold flag (`BESIDE_COLD`) short-circuits all four asking sites when both switches
  are off (one relaxed load), and `copied`/`store` early-return when `copies_on()`/`stores_on()` are
  false -> default-off is behavior-identical (the sparse full<1 threshold and PIECE chunking are
  inside the gated path).
- **Default-off byte-identity (all five).** Could not break. Every new branch is `if switch {new}
  else {old}`; new state (ARMING/VP_STRIPE/RETIRED_OLDEST/ahead envelope/last-key/ask_more/
  wc_bar/L0/SharedPreludeAlloc) is only touched when its switch is on. With all off: lock_vp_*
  return empty VpStripes (one read), lock_trim/guard_sharded/ask_flush/steps_fast/soft_fast/
  prelude_shared_alloc/low_l0_dma/wc_bar_mode all read off, BESIDE_COLD false, retirement
  note_retired_oldest still runs (a Release store per push/drain — new state written even when off,
  but it is a private counter array, no title-visible effect and no lock-order change; bury_lagged's
  skip is gated by retired_skip()=lock_trim()=off). The register() 4th arg `false` in the
  title-allocation/card_steps/upcheck/upload tests is correct (those tests exercise lookup/relay
  mechanics, not the UAV gate; with WC_BAR/L0 off the flag is inert).

## 5. What was NOT checked

- No game run, no build, no card-level D3D12 test: the WC_BAR WAR (P1-1) and the L0 execution-time
  read / heap-lifetime (P2-4) need a device; they are picture-checked in the A/B, not proven here.
- check.py's full suite result (running separately per the brief; I did not wait on it). The ab
  must-fail test passes with the HEAD fix by inspection; quote the tool's line, do not hand-write
  "passed".
- All FPS/ms claims are [T] foxhound's 8C rig, NOT measured here (16C 9950X3D). The A/B decides.
- `prelude_pool::IDLE`/`record` fence-tracking when the closure swaps in the shared allocator: the
  command-LIST reuse safety is inherited unchanged from `record_own_prelude` (same pool call); I
  verified the shared-ALLOCATOR reset timing, not the pool's internal idle tracking. Low risk.
- SECTION_MB=2 (in the A/B plan) is NOT in this joined diff (it came from the earlier freeze-fix
  merge into exp2); not reviewed here.
- No multi-threaded stress of the stripe/LOCK_TRIM transitions (argued by invariant; P2-1/P2-3 are
  the residual test gaps).
- The 32-list stretch / NPC landing race and the tree-refresh open problems are unrelated to this
  diff and not re-examined.

## 6. Run conditions (the "WITH CHANGES")

1. **Build from HEAD `4030004c9`, not the brief's `651e1d051`.** Confirm check.py `ab` group green
   (the settled-world must-fail is the control). This is the one change that, if missed, voids the
   whole A/B (P0-1).
2. **WC_BAR=3 arm: hard picture gate.** Recorder KEEP, user eye on faces/hair/glass/exposure and the
   32-list stretch spot, compared against all-off; a glitch the off arm lacks ENDS the arm (P1-1).
   The fps headline is not evidence of correctness for this arm. Do not default-on without a
   per-flight ring / refresh wait.
3. L0_DMA arm: expect **0 MB / 0 buffers opened** on the default route (P2-4); the arm is a no-op
   that says why — do not read a 0 as a failure or a win.
4. Recommended before default-on (not blocking this gated A/B): the P1-2 flight-lifetime must-fail,
   the P2-2 keyed+STEPS_FAST differential, the P2-3 concurrent mapping-vs-arming test.
5. Standard gates stay (FOX-ALL-AB-PLAN): GAME-LOCK, fresh byte copy of the exe per launch, copied
   save, matched draws, AB_MIN_DRAWS=1000, stop as soon as answered, ledger ingest + verdict row.

## 7. Contract map (rule -> status -> control), kit 10.0.26100.9661

| rule | port | status | control |
|---|---|---|---|
| CP-A25 / WT-A19 (write before submit is in the bytes) | ASK_FLUSH | KEPT (CODE) | ask_flush_asks_a_flush_once_and_a_later_write_is_still_found |
| CP-A25 freedom clause (replace only after every reader read) | WC_BAR=3 | **UNPROVEN under relay** (P1-1) | none device-free; A/B picture check |
| CP-A25 (reads at execution, not prepare) | L0_DMA | KNOWN WEAKNESS, latent (P2-4) | gate tests; 0 opened default |
| WT-A1 (title store never waits/faults) | GUARD_SHARDED/beside | KEPT (CODE) | existing store tests; tell-wait maxima counted |
| WT-A7 (title owns write-watch dirty state) | ASK_FLUSH | KEPT (CODE) | RESET only by a noted asking (ask_run tail) |
| WT-A9 / MEM-A16 (page at many addresses) | GUARD_SHARDED/beside | KEPT (CODE) | a_range_across_two_stripes...; beside every-view tell tests |
| WT-A14 (SILENT: concurrent mapping access) | GUARD_SHARDED | SILENT, narrowed, **untested** (P2-3) | argument + map-time WAIT/HOLD in A/B |
| MEM-A26 / LD-A11 (CPU reads of WC legal) | WC_BAR=3 | KEPT for placed class (title reads its own memory, never the mapping) | gate test |
| LD-A1 (one copy; GPU store in place) | WC_BAR=3 / L0_DMA | KEPT by !allow_uav gate (CODE) | wc_bar_places_only...; l0_dma_refuses_anything_a_shader_writes |
| LD-A16 (never overwrite a title byte) | WC_BAR=3 | KEPT (no landing for placed; gate prevents declared writes) | gate test |
| GX-A9 / GX-A10 (allocator Reset only after fence crossed) | PRELUDE_SHARED_ALLOC | KEPT (CODE), **flight-lifetime untested** (P1-2) | type-in-isolation tests only |
| GX-A6 (completion order SILENT) | retirement watermark | KEPT (sorted shards; stale-low safe, P2-5) | a_wrong_watermark_would_hold_a_due_entry |
| our rule: default off = byte-identical | all five | KEPT (CODE) | section 4 last bullet |
| our rule: a must-fail per claim | all five | mostly KEPT; gaps P1-1/P1-2/P2-2/P2-3 | named above |

Design rules of ours stricter than the contract (default off, byte-identical off, told after every
piece, must-fail per claim) are kept except the named test gaps. No SILENT rule is treated as a
licence: WT-A14 is counted (map-time WAIT/HOLD) and CP-A2's read moment is unchanged.