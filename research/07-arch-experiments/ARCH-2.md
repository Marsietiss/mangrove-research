# ARCH-2: writer-aware 4 KiB guard parts for the 64 KiB guarded class

Implementation sub-agent (T3 thread 8e462611), 2026-12-03, PC clock ~18:4x.
Branch `exp/arch2-writer-aware`, worktree `build-arch2`, base **0b51433a7** (`max/texcam`,
the current bench line). Shell and file tools only; no game launch, no push.
Switch `VICTORY_ARCH2_PARTS` (launch, **0 default = the old whole-block path, behaviour
byte-identical**; 1 = the experiment). Secondary tunables `VICTORY_ARCH2_K` (fault budget,
default 2) and `VICTORY_ARCH2_CANARY` (sample 1 in N, default 64 when on, 0 = off).

## 0. The bet (CONDUCTOR "Redundancy is not a ceiling", "Architectural advancement directive")

The user census (~24 fps): copies from title memory into our CPU side of whole 64 KiB
guarded blocks run 230-290 MB/s at 3,300-4,100 calls/s, and **92.6-96.7% of their 4 KiB
pieces are unchanged**. This is approach (b) writer-aware tracking: know which 4 KiB part
the title wrote WITHOUT scanning, so the guarded population stops copying the ~95%
untouched parts. The objective is to **eliminate the unchanged re-read category**, not to
optimize a compare (approach (a), which still reads the bytes to decide). The redundancy
census establishes redundancy, not a ceiling: the saving is bounded by the write density,
which the experiment counts at the FAULT (not at the judge).

This is ARCH-PARKED-1 item A (ranked #2, D2 fine-grained write knowledge), parked class 4
(cost) with two fixable class-2 P0s. The directive says a correctness blocker is a research
obligation, not a reason to abandon the mechanism. This build answers the two P0s in code
and bounds the cost with a fault-budget escalation, behind an off-by-default switch on an
isolated branch (experimental freedom: no production admission gate claimed).

## 1. Today's guard mechanism (CODE, verified in build-arch2 at 0b51433a7)

The tracked unit is the 64 KiB block; the granularity loss is entirely in OUR handler.

- `PAGE = 64<<10` watch.rs:36, `KERNEL_PAGE = 4096` :38, `PARTS = 16` :41, `WHOLE = u16::MAX`
  :43. The comment :33-35 records the JUDGED cost of a global 4 KiB tracked unit (the asking
  walk over ~150,000 blocks/frame). This design keeps the block-level walk and adds a mask
  only for DIRTY blocks, so it does not repeat that cost.
- The journal ALREADY keeps 4 KiB parts: `Journal::note(page, parts, now)` :60 (a WHOLE note
  removes the parts entry :62-63; the first part note seeds all 16 with the page's previous
  mark :68), `parts_since` :90 (WHOLE when no entry :93). The refresh ALREADY cuts to written
  parts: `by_parts` shadow.rs:5588 (all-WHOLE early return :5590, cut :5601, first takes never
  cut :5596), called from `copy_stale` shadow.rs:8279. **The refresh side needs no new
  machinery.** `note_found` watch.rs:448 already takes `(page, parts)`.
- The guard's answer is hardcoded WHOLE: `writes_with` :2118, `guard(...).map(|p| (p, WHOLE))`
  :2177. `guard()` :4823 computes `written` = blocks not `clean & !(BESIDE|in_air) | absent`
  (:4975-4980); for each, if `protected` :5052 it tries `cover`/`cover_armed` :5062 and on
  success `g.clean.insert(block)` :5064; else if `rearmable` :5066 it re-protects via
  `guard_run`; else leaves it not-clean (resting/unarmable), reported every asking.
- The fault handler `on_write` :8058 has the EXACT address `at = ExceptionInformation[1]`
  :8090, `block = at/BLOCK` :8103. Store-beside first :8124-8132; otherwise three open paths,
  ALL whole-block and ALL clearing protected: alone (`open_alone_here` :6060,
  `open_alone_note` :6068, `open_alone_finish` :6152 VirtualProtect BLOCK :6166), together
  (`open_aliased_note` :6594 + open_alone_finish per view), locked (`open` :5855 ->
  `unguard` :6933 VirtualProtect BLOCK :6964). Then `g.opened(block)` :8222 stamps rest.
  **The whole-block open is the I_Lim: the fault knows the exact 4 KiB, but the handler opens
  and marks all 64 KiB.**
- Rest: `rest()` :3419 (default 3000 us :3431, off -> ZERO :3428; tests REST_IN_TEST).
  `rests(block)` :3586 = opened elapsed < rest. `rearmable` :3577 = !foreign && !left_alone
  && !rests && !busy && !armed_with_aliases. A resting block is WRITABLE, so title stores
  into it do NOT fault and are UNSEEN; the conservative re-report (WHOLE every asking) is
  the only thing that catches them. Skipping it bookkeeping-only LOSES writes (DESIGN-2 §4).
- Alias: `cover` :5620 re-protects the OTHER views (`protect_alias` :5653); `protect_alias`
  early-returns `!unsole && !armed_with_aliases` at :5657 when `protected` is set, NEVER
  reaching the rest refusal :5667. `open` with OPEN_ONE_VIEW keeps the other views read-only
  and only removes their clean :5890.
- Store-beside: `put_beside(block, weight, put)` :2803 keeps ONE block BESIDE bit :2842;
  `titlewrite::store` :472 refuses cross-BLOCK :492 but NOT cross-PART, and tells same-value
  on purpose :503.
- `inplace::pages_of(page)` returns the same physical 64 KiB page's address in every view
  (requires a K64-multiple offset); part index maps 1:1 across aligned views (SPEC: a map
  view's offset is a multiple of the 64 KB allocation granularity; protection is per 4 KiB).
- error-87 (inplace.rs): VirtualProtect inside an opened-heap range fails; the guarded COPY
  route views are not opened as heaps, so per-part protection is legal there (MEASURED on
  the 5080, WRITE-PREVENTION-ROUTES). The experiment refuses per-part on a protection failure
  and falls back to whole.

## 2. The experiment (the smallest correct mechanism)

**Per-part open through the LOCKED path only.** A new `open_part(g, at)` (watch.rs) opens
ONLY the faulted 4 KiB part (`VirtualProtect(at & ~4095, 4096, PAGE_READWRITE)`), under the
guards' lock, and is reached from an intercept in `on_write` BEFORE the decoupled
alone/together decision. The lock-free `open_unlocked`/`open_alone`/`open_aliased` protocol
is left UNTOUCHED (the riskiest code in the tree); eligible per-part faults hold the lock
during a 4 KiB protection change (smaller than today's 64 KiB), and the experiment measures
that cost. Ineligible blocks, escalation, and the switch off keep today's paths.

State: a per-block `open_parts: HashMap<usize, (u16 mask, u8 faults)>` on `Guards` (empty,
never touched off). `faults > 0` = this view was faulted directly and has writable parts
(the mask = the writable parts); `faults == 0` = an alias view, its parts still read-only,
the mask = parts written through another view.

The P0/P1 fixes (ARCH-PARKED-1 item A, GUARD-PARTS-REFUTE-A/B), each in code:
- **P0-1 (own view):** the block KEEPS `protected`/`PROTECTED` (so a store into a still
  read-only part faults into the handler and opens that part too), but a block with a
  non-empty mask is NEVER clean and NEVER `known`: `guard()` intercepts a directly-faulted
  block (faults>0) BEFORE the cover->clean branch, reports its mask, and re-protects the
  whole block (clearing the mask) only when rearmable. While it rests it is left not-clean
  and reported every asking (the conservative re-read, now 4 KiB not 64 KiB). This is the
  refute's fix (a) "make every protected=>clean site consult the mask", chosen over fix (b)
  "drop protected" because dropping protected while 15 parts stay read-only would leave the
  handler unable to recognise a fault on them (PROTECTED clear -> title access violation,
  a WT-A1 break). Keeping protected + the mask-aware intercept is the correct invariant.
- **P0-2 (alias):** `protect_alias` :5657 no longer early-returns covered for a block with a
  non-empty mask; it falls through to the rest/left_alone/busy refusal, so a resting source
  part refuses the cover and the alias is reported (its mask) every asking instead of being
  marked clean over a writable part. The dirty part is propagated to every view
  (`open_part` via pages_of), their clean/PUBLISHED cleared, their parts kept read-only.
- **P1-1 (beside straddle):** `beside_parts(block, at, size)` (watch.rs), called from
  `titlewrite::store` after a Done put, masks EVERY part `[at, at+size)` touches on every
  view, not only the part of `at`.
- **P1-2 (report rule / zero mask):** `guard()` captures each reported block's mask, mapping
  an empty mask to WHOLE; a zero mask is NEVER noted. A not-protected not-clean block
  (whole-open: escalation, kernel/our write, mapping change) reports WHOLE. `unguard` clears
  the mask on any whole-block open.
- **Refute B P0-2 (PUBLISHED/SOLE):** `open_part` and `beside_parts` clear `clean`,
  `PUBLISHED`, `SOLE` under the lock before the part is writable, so the published shortcut
  (`writes_with` :2130) cannot answer the block from the journal and skip the guard.
- **Escalation (the cost bound, refute B P1-4/P1-5):** a block that takes `k` distinct
  part-faults in one rest window escalates to today's whole-block open + WHOLE (the mask
  cleared atomically). A sparse single-part writer never escalates (4 KiB marks at ~today's
  fault count); a dense writer pays at most k-1 extra part-faults then whole (no worse than
  today). k defaults 2, set by the fault histogram.

Contract map (kit 10.0.26100.9661, docs/contracts, own words): CP-A25 (every title store
before submit is in the bytes read; the mask = the writable parts, re-read every asking
during rest, a read-only part faults) KEPT; MEM-7/WT-A19 (a write between flushes found;
part notes carry the asking number) KEPT; MEM-A16/WT-A9 (one physical page at many
addresses; the mask propagates 1:1 to every view) KEPT; WT-A1 + layer duty (the title may
write with no fault; more faults = more timing delay, bounded by escalation; the host guard
already bends the no-fault letter, WT-A26 SILENT) KEPT with a measured budget; WT-A20/A22
(kernel/our writes open WHOLE, unchanged) KEPT; LD-A1 (a same-value store is a write; the
fault marks its part regardless of value, beside tells same-value) KEPT; WT-A26 (SILENT:
per-part `guardable(old)` refuses a title-protected part, never clobbers) counted; MEM-A1/A5
(absent/foreign/left_alone keep whole handling) KEPT. PB-18/PB-23 NOT CLAIMED (this is the
COPY route, no live L0 read; opened-heap ranges excluded). Stricter than the kit: "told
after every piece, on every view" (our design rule).

## 3. Instrumentation and the canary (arch2.rs, shadow.rs)

Report line (target `victory_gpu::host`, once a second from the refresh path):
`arch2 parts (VICTORY_ARCH2_PARTS=1, k=K, Ns): part-faults F (R/s), escalations E, refusals R;
distinct faulting parts/block [1:a 2-3:b 4-7:c 8-16:d] of N finalized; rearm T ns avg over N;
copy: P blocks by part (Q parts) vs W whole, S MB/s no longer copied; canary divergences D ...`
- **faults/s by part**: the histogram of distinct FAULTING 4 KiB parts per block per window,
  taken at the FAULT (the mask bits), not at the judge (refute B P1-3: a same-value store
  faults and is counted). `part-faults F NOT REACHED` when none.
- **MB/s no longer copied**: `(16 - mask bits) * 4096` per guard report, the guarded
  population only (fed from writes_with, not the kernel's already-4 KiB answers).
- **parts copied vs whole blocks**: P blocks by part (Q parts) vs W whole.
- **guard re-arm cost**: ns per re-arm (the open parts made read-only again), averaged.
- **correctness canary** (shadow.rs `arch2_canary`, sampled 1 in N partial takes): after a
  partial take, compare the FULL 64 KiB of the copy against the title. A mismatch in a part
  NOT masked = a lost title write, counted with its address; a mismatch in a masked part = a
  concurrent store the next asking catches (counted apart). A page with a landing or a
  pending shader range is skipped (a card write is not a lost title write) and COUNTED, so
  `divergences 0` with `samples 0` prints NO OBSERVATION, never safety. Positive control: a
  planted missed write in an unmasked part MUST be counted (the must-fail test).

## 4. Foreseen blockers, classified 1-5 with a research route

1. **Fault multiplier (class 2/4, I_Lim).** Per-part opens fault once per written PART per
   window; a dense block could cost more title-thread time than the copy it saves. Route:
   the escalation bounds it to k-1 extra faults per dense block; the fault histogram (at the
   fault) sets k and shows the sparse share. The timing A/B at matched draws decides the ms;
   no fps credited before it. The census's 92.6-96.7% unchanged is the COPY-side sparse
   signal; the fault-side density is what the histogram measures.
2. **Holding the guards' lock during the per-part VirtualProtect (class 2, I_Lim).** The
   locked path forgoes the map_decouple freeze mitigation. Route: the re-arm cost counter
   and the fault handler wall measure it; a later refinement decouples the per-part protect
   (the alone/aliased paths) once the mask is proven correct. For the experiment the cost is
   measured, not assumed.
3. **The alias/cover ordering (class 2, I_Lim, the two P0s).** Fixed in code (mask-aware
   cover/protect_alias/intercept), each with a driven must-fail. Route: the canary is the
   runtime authority; a divergence ends the run.
4. **error-87 / title-protected parts (class 2, I_Lim).** `open_part` refuses per-part on a
   protection failure or a non-guardable old protection and falls back to whole (counted as
   a refusal). Route: the refusal counter shows the share; opened-heap ranges are excluded.
5. **The MANY_VIEWS cut (class 3, U_Lim, pre-existing).** pages_of propagates to every view
   it returns; the >64-view cut (WT-A9 ASSUMES) is pre-existing and not worsened. Route:
   count it; not a new P0.

Nothing here is H_Lim. The 64 KiB guard block, the rest blind window and the error-87
allocation shape are I_Lim/U_Lim: keep attempting. Finer than 4 KiB from kernel write-watch
is H_Lim (page-granular dirty bits) and is NOT the target.

## 5. What a run reads, and success

Run recipe (a TIMING A/B, not a count): the release exe below, fresh byte copy,
`VICTORY_ARCH2_PARTS=1` (arm) vs unset (control, byte-identical), `VICTORY_ARCH2_CANARY=64`,
shop front (-2029.14,-5326.99,5.98,0) noon, matched draws, both arms pass the picture
(skinning faces + RT flicker pass/fail). Read the `arch2 parts` line: part-faults/s and the
histogram (the sparse share = the prize, the dense share = the escalation cost), MB/s no
longer copied, parts vs whole, re-arm ns, and **canary divergences must be 0 among samples>0**
(0 with 0 samples = NO OBSERVATION = VOID, not safety). A divergence with its address ends
the run and is a lost write to fix.

Success = the MB/s and the work category eliminated: the guarded population's unchanged
64 KiB re-reads shrink to the written 4 KiB parts (the census's ~95% untouched stops being
copied), the blind unit drops 64 KiB -> 4 KiB, and the tell path (per-part notes through
store-beside) is built for later writer hooks. Credit the removed machinery (the whole-block
re-read of untouched parts), not only ms. The ms is decided by the timing A/B at matched
draws with the picture gate; this note credits no fps.

## 6. Build, gate, exe (DONE)

- Branch `exp/arch2-writer-aware`, worktree `build-arch2`, base **0b51433a7** (`max/texcam`,
  the bench line; its watch.rs guard machinery is line-for-line the code DESIGN-2 and both
  refutes read, and Journal.parts + by_parts already exist, so off = the bench control).
- Commit **11119e449** (one commit, 5 files, +863/-4): arch2.rs (new), lib.rs, watch.rs,
  shadow.rs, titlewrite.rs. Tree clean = the commit.
- Quoted gate (`python -I tools\check.py build-arch2 --base 0b51433a7`):

```
- 19:25 CHECK build-arch2 11119e449 vs base 0b51433a7: hostpoolcount 37/0; injector_admission 8/0; unified_back 6/0; keep_left 0/0 (NO TESTS RAN); shadow 157/0; lock 184/0; foxcopyup 4/0; cpuonly_count 0/0 (NO TESTS RAN); heap_probe 0/0 (NO TESTS RAN); readcensus 14/0; refreshclass 85/0; coz 15/0; arch2 7/0; NO NEW FAILURES; log check-logs\20261203-191726-build-arch2.log
```

  The `lock` group's 184 tests include the six watch arch2 tests (they pass beside the
  epochs/guard tests too, via a deterministic per-test reset of the global guard/journal
  state for the test's blocks, since the OS reuses a freed address). `arch2` group 7/0.
  A new `tools/check-groups.json` group `arch2` (filter `arch2_`, outside the worktree, not
  committed) pins the seven so a rename or miss shows as fewer, not a clean zero.
- **Must-fails demonstrated** (each plant failed its named test, then reverted; tree clean):
  - P0-1 plant (disable the partial-open intercept so cover->clean fires):
    `arch2_a_store_during_rest_is_seen_own_view` FAILED "MUST FAIL (P0-1): cover inserted
    clean while the mask is non-empty".
  - P0-2 plant (restore protect_alias's early return without the mask consult):
    `arch2_a_covered_alias_has_no_writable_part` FAILED "MUST FAIL (P0-2): protect_alias
    covered two over one's resting open part".
  - Canary plant (misclassify a lost write as a concurrent store):
    `arch2_canary_counts_a_missed_write_in_an_unmasked_part` FAILED "MUST FAIL: the missed
    part-1 write not counted as a divergence".
  - The other four (escalation, beside straddle, zero-mask->WHOLE, single-part journal note)
    pass and each names its plant in the comment.
- Release exe (built AFTER the commit, copied not moved): `W\arch2-exe\victory.exe`,
  15,715,328 B, SHA256 **BCEA2894FB7B8F483E1F108B32E63ADB6E50A4DC6F64D7ACDDD5BF18D2B4DF4A**.
  C: 28.1 GB free. No game launched, no push.

## 7. The log line a run reads, and what MUST be non-zero (MAX, in-game now)

Target `victory_gpu::host` (the launcher whitelists it), once a second from the refresh
path, search **`arch2 parts (VICTORY_ARCH2_PARTS=1`**:

```
arch2 parts (VICTORY_ARCH2_PARTS=1, k=2, Ns): part-faults F (R/s), escalations E, refusals R;
distinct faulting parts/block [1:a 2-3:b 4-7:c 8-16:d] of N finalized; rearm T ns avg over N;
copy: P blocks by part (Q parts) vs W whole, S MB/s no longer copied;
canary divergences D among C samples (K skipped, control X) [addr:mask ...]
```

For the run to be a real observation (NOT VOID), these MUST be non-zero:
- **part-faults F > 0** (else the line prints `NOT REACHED (no part fault)` = the per-part
  open never executed; the arm is not reaching the guarded population).
- **P blocks by part > 0** and **S MB/s no longer copied > 0** (the prize: the guarded
  population is being cut to parts; if P=0 and W>0 the guard is still reporting WHOLE).
- **canary samples C > 0** (the observer ran). `divergences 0` is only safety if C > 0;
  `0 among 0 samples` prints **NO OBSERVATION** = VOID, never a clean bill. K (skipped:
  landing/pending pages) is reported so a high skip share is visible.
- **canary divergences D MUST be 0** among C > 0 samples. Any D > 0 is a lost title write:
  the line names the address and the unmasked parts that differed; STOP the run, it is a
  correctness failure to fix (the P0 class). `control X` counts the comparator firing
  (a divergence or a concurrent-store maskdiff), proving the canary observes differences.

The arm is `VICTORY_ARCH2_PARTS=1` (+ `VICTORY_ARCH2_CANARY=64` default); the control is the
switch unset (byte-identical old path). This is a TIMING A/B at matched draws with the
picture gate (skinning faces + RT flicker pass/fail); the histogram's sparse share (bucket
`1:`) is the prize and the dense share (`8-16:`) + escalations E are the fault cost. No fps
is credited by this note; the rearm ns and the fault rate are the cost the A/B weighs.