# ARCH2-COPYCOST-1: why the part copy costs ~2x per MB, and what was fixed

Worktree `build-codex-arch2-vf2`, branch `exp/arch2-copycost`
(on 601b701b2). Labels: CODE (read from the tree), LOG (read from the two measured runs),
GUESS (inference not yet observed). All times are per rendered frame unless said.

## The measurement being explained

Same exe 601b701b2, same rig, locked camera ~2060-2120 draws, ARCH-2 parts ON vs OFF.

| | ON (PARTS=1 BATCH=1 VERFAST=1) | OFF (PARTS=0) |
|---|---|---|
| frame | 41.9-42.1 ms | 33.2-33.6 ms |
| preparing | 30.0 ms | 21.7 ms |
| copies | **20.2 ms for 65.4 MB (0.309 ms/MB)** | **9.9-10.0 ms for 73.3 MB (0.136 ms/MB)** |
| front (+copies) | 0.63 + **15.85 ms** | 0.63 + **7.55 ms** |

`LOG` runs `rel045-dev2-check/cause-s5-arch2/bvh-runs/20261204-083746-*` (ON) and
`20261204-084110-*` (OFF). ON copies **8 MB fewer bytes at 2.27x the cost per MB**;
+8.3 ms/frame of preparing. Both envs identical except `VICTORY_ARCH2_PARTS=1`.
`VICTORY_UNIFIED_BACK=0` in both.

## The decomposition inside the ON run (`LOG`, frame 41721)

`ARCH2 cost frame 41721`: `copy shared 1265 calls/14588 us legacy 2543 calls/12185 us;
guards acquire fault 698/26360 take 4088/46300, contended 3361/90255`.
`ARCH2 lock sites frame 41721`: `backing.rs:453 1207` (snapshot), `backing.rs:557 1153`
(consumed), `backing.rs:435 749` (still_closed), `watch.rs:5225 785` (fault), `watch.rs:8827 690`.

- Shared copy: 36.28 MB in 1265 calls = **28.7 KB/call, 11.5 us/call, 2.49 GB/s,
  0.402 ms/MB** (`LOG`).
- Legacy (unshared gaps) copy: 39.43 MB in 2543 calls = **15.5 KB/call, 4.8 us/call,
  3.24 GB/s, 0.309 ms/MB** (`LOG`).
- The two timers sum 26.8 ms across threads; prep_split's wall copies are 20.2 ms
  (`LOG`), so the timers overlap other threads' waits.
- Copy-path guard-lock takes: 1207 snapshot + 1153 consumed + 749 still_closed =
  **3109 of 4088 take-stage calls per frame**; 82% of ALL takes contended
  (3361/4088, `LOG`). Acquire time 46.3 ms + contention 90.3 ms summed per frame
  against 20.2 ms of wall copy time (`LOG`).

## Hypotheses, tested

**(a) Fragmentation into many small copy operations.** `LOG` + `CODE`: partly real,
not the cause of the 2x. The shared path issues one `take` per contiguous dirty 4 KiB
run inside one 64 KiB block (`shadow.rs:8556` `for (part,count) in arch2::runs(parts)`);
the legacy path merges adjacent runs across pages (`shadow.rs:8814`
`if *end == lo { *end = hi }`) and then copies the merged list in `take_all`. Yet the
shared calls average 28.7 KB, LARGER than legacy's 15.5 KB: the shared path is not the
more fragmented of the two. Fragmentation therefore cannot explain shared-vs-legacy; it
only means both pay a per-call overhead. Op-count/size histogram now printed on the
cost line (`copy ops shared <=4K .. >64K legacy ...`, `arch2.rs COPY_OPS`), filled by
`note_copy_op` in `Shadow::take`/`Shadow::copy_as` — zero until the lead's next run.

**(b) Per-part bookkeeping.** `CODE`: `snapshot_in` walks 16 parts twice
(`known` scan, dirty fold), does `parts_of`/`covers_parts`, `prune` and `rearm`; `consumed`
walks 16 parts twice. This is per BLOCK (~1.2k/frame), not per part, and it is inside the
guards take (it is what makes the take long, not a separate timer). It cannot be the
per-MB gap on its own.

**(c) Lost contiguity / an upload per part.** `CODE`: no upload is issued per part; the
send/upload bookkeeping is per changed-word-run, unchanged by ARCH-2. What is lost is
cross-block merging on the shared path (runs merge only within one 64 KiB block; the
legacy path already merges across pages). This is a real next lever, measured by the new
histogram; it is NOT implemented here (see "not fixed").

**(d) Extra synchronisation during copy preparation. DOMINANT, per `LOG` + `CODE`.**
Three global guards takes per shared block per copy: `snapshot` (1207), `consumed` (1153),
`still_closed` (749). 82% contended; 46.3 ms acquire + 90.3 ms contention summed per frame
against 20.2 ms of wall copies. This is the largest copy-attributable cost and it scales
with shared BLOCKS, not bytes — the structural reason the part path costs more per MB
while copying fewer bytes. FIXED (below).

**(e) The shared take's own body (not in (a)-(d)).** `LOG`: 11.5 us for 28.7 KB is far
from memcpy. `CODE`: the shared path reaches `Shadow::take` -> `take_now`, which, when
`changes_only`/`send_changed` selects it, reads title memory into a scratch page, compares
word by word (`word_runs`) and writes only changed words, then `changed()`
(`shadow.rs:9065-9165`); when the route is off it falls through to the same `copy_as` the
legacy path uses. The run env has `VICTORY_CHANGED_RUNS=1`, no `VICTORY_SEND_CHANGED`;
`keep_stores()` is only called on the WC_NO_BACK path (`shadow.rs:6942`), which this
config does not establish. **GUESS** that part of the 11.5 us is the compare route; there
is no counter for the route, so it is UNVERIFIED and not addressed. What IS certain:
28.7 KB in 11.5 us is ~2.5 GB/s, i.e. per-call overhead dominates both paths' copy body.

## The fix: `VICTORY_ARCH2_COPYFAST=1` (launch, default 0 = byte-identical old path)

`arch2::copyfast()` is `ARCH2_PARTS=1` + `ARCH2_VERFAST=1` + `VICTORY_ARCH2_COPYFAST=1`
(the per-view `(Key, version)` slot is what proves a lock-free reader still shows the
snapshot's backing; the run has VERFAST=1). Off: every fast branch is skipped and the
locked path runs unchanged.

1. **Consume off the guards lock** (`backing::consumed` -> `consumed_fast`). The page's
   write generations and exposure are now atomics (`PageShared { written:[AtomicU64;16],
   open:AtomicU32, capped:AtomicBool }`); each consumer's taken generations are atomics
   (`Consumer.taken`) and it carries `live:AtomicBool`. The consume advances only this
   copy's own `taken` for `covered & dirty` (never a part it did not copy), with a final
   re-read of the generations so a store during the scan is not marked clean. `clean`
   additionally requires the consumer still `live` and the view's published
   `(Key, version)` unchanged (`unchanged`, the same identity check `VerCache::clean`
   trusts): a remap, a join of another view or a prune moved one of them. Rules kept:
   dirty follows the PHYSICAL backing (Key), and `taken = snapshot.generation`, so a
   write during the copy stays dirty.
2. **The range's batched snapshot feeds the copy** (`shadow.rs update_free` ->
   `arch2_verfast_clean`, `CF_SNAPSHOT`). The one batched take per range already produced
   a `Snapshot` per dirty block; it is handed to `update_backing` instead of taking the
   guards lock again for the same block. The snapshot is taken BEFORE the range's first
   byte; consumed records it. No retry take is made for a carried snapshot: anything
   written after it stays dirty by construction (the locked path's second take was a
   latency nicety, not the correctness rule).
3. **`still_closed` keeps the lock, deliberately.** Its answer is a lasting claim (the
   page's journal stamp) and depends on view/exposure STRUCTURE; three callers clear
   PUBLISHED before `invalidate` bumps in the same critical section (watch.rs
   open/one-view, open_aliased_note/one, title_memory/splitting), so a lock-free version
   match can see a mutator mid-section (review P1-1). It remains the one copy-path take
   (749/frame), to be narrowed to a per-backing lock in a later stage.

Expected effect: removes 1153 + (multi-block ranges' share of 1207) guard takes per frame,
i.e. ~2 of the 3 copy-path takes, and the lock contention that goes with them; the copy
timers and bytes are unchanged. `GUESS`: the +8.3 ms/frame preparing delta should fall by
more than half; the lead's run decides.

New instrumentation on the existing `ARCH2 cost frame` line: `copy ops shared
<=4K/4-8K/8-64K/>64K legacy ...` (op counts by size) and `lock-free consume N, batched
snapshots M`. Both are zero with the switch off (and the ops histogram also needs
PARTS=1). A zero there now means the arm did not run, not that the cost is absent.

## Tests (all `cargo test -p victory-gpu --lib -- --test-threads=1 <filter>`, via tools\lock)

- `arch2`: **65 passed; 0 failed** (`test result: ok. 65 passed; 0 failed`).
- `watch::`: **235 passed; 0 failed; 1 ignored** (`test result: ok. 235 passed; 0 failed;
  1 ignored`).
- New `watch/arch2_copyfast_tests.rs`, one must-fail control per rule, each MUTATED and
  shown failing, then restored:
  1. `arch2_copyfast_consume_advances_only_the_parts_copied` — mutation
     `taken_parts = u16::MAX` (mark uncopied parts): FAILED at "the high half was never
     copied".
  2. `arch2_copyfast_a_pruned_consumer_cannot_consume_as_clean` — mutation removes both
     detach checks (`Consumer::live` and the `(Key, version)` identity): FAILED ("a
     pruned consumer must not consume as clean"). (Either check alone catches this case;
     the pair is removed to make the control real.)
  3. `arch2_copyfast_a_write_after_the_snapshot_stays_owed` — mutation takes the
     CURRENT generation instead of the snapshot's: FAILED ("the part written after the
     snapshot stays owed").
  4. `arch2_copyfast_a_range_consumes_the_batched_snapshot` — mutation disables the
     carried snapshot: FAILED (cf_snapshot 0, not 2).
- Existing VERFAST soundness tests (bump sites, seqlock, replacement/ABA) all pass
  unchanged; the atomic refactor preserves every locked-path answer (same code, atomics
  instead of plain fields).

## Not fixed / not verified

- **Cross-block run merging** on the shared path (hypothesis (c)): not implemented. The
  legacy path already merges (`shadow.rs:8814`); the shared path copies per block. The new
  histogram is the evidence to size it; estimate from `LOG`: 1265 calls at 28.7 KB for
  36.3 MB means many blocks under 64 KiB, so a merge could remove some per-call overhead,
  but it is second to the lock.
- **The copy body's per-call overhead** (hypothesis (e)) and whether the changed-runs
  compare route runs in this config: UNVERIFIED; no counter exists yet.
- **The paper numbers above are from the old exe with COPYFAST off.** The new exe must be
  run by the lead with COPYFAST=0 (control) and 1 to confirm the guard-take drop and the
  ms/frame gain; nothing here is a measured win yet.
- `still_closed` still takes the global lock; a per-backing narrow lock is the next step.
- Reusing the batched snapshot skips `rearm` for that block during this visit (it ran at
  the batch take). Open parts stay open up to one frame longer; they are always in
  `dirty` (`dirty = exposure | generations`), so no clean claim is made for them
  (`CODE`).