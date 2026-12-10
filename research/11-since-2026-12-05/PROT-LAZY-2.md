# PROT-LAZY-2: review fixes, counter slots, guard records

2026-12-04 23:3x. Author: Opus sub-agent PROT-LAZY-2 (restart; the earlier agent's 14 uncommitted lines, a `cut` field, were kept and used).
Branch `exp/prot-lazy` (worktree `W\build-prot-lazy`), on 5eac7d38d:
- **1159618e8** review fixes (P0-A/B, P1-C..G, P2s) + counters; guard records wired but off.
- **a30d174b1** guard records at `VICTORY_PROT_LAZY=3` / `4` + their tests.

Exe: `W\rel045-dev2-check\cause-b1-rev\play-coolfox\victory-prot-lazy2-cfc8256c.exe`, sha256 `cfc8256cae5b12a83d5843dbfd5f0684735f56c6e6a19dc67e3d2a4523a14f00`, 15,273,472 B, `cargo build --release -p victory` through tools\lock (54 s), embeds a30d174b1 (MEASURED: string in the exe). victory.exe untouched. Not run (no game by brief). Not independently reviewed (CONDUCTOR step 6 owed, or MAX reads the diff).

## Switch `VICTORY_PROT_LAZY` (launch, read once; now declared with `launch_var!`, as is `VICTORY_PROT_STRIPES`)

| value | runs | title-visible change vs 0 |
|---|---|---|
| 0 (default) | today's arbiter. Every level-0 path keeps its old code (`release_piece` level-0 copy, `grant_rw` old order, `host_write` old page list, `kernel_pin` = old `wake`); cost line unchanged | none (CODE) |
| 1 | stage A (lease holds from records) + all review fixes + counters | none expected (CODE) |
| 2 | 1 + stage B (idle lease pages) | XMemVirtualQuery sees idle pages read-only longer (WT-A4 / MEM-A11; needs sign-off before any default) |
| **3 (new)** | 1 + **guard records** | none expected (CODE): no protection differs from today when the records are right; on a record that is wrong see "probe" below |
| 4 (new) | 2 + 3 | as 2 |

**Run level 3 first** (the big VirtualQuery lever, no stage-B exposure). Level 2/4 only after this diff is reviewed.

## What changed, per finding (all CODE unless labelled)

| finding | fix | level | test (prot:: unless named) |
|---|---|---|---|
| P0-A non-lazy drop over an idle page gave it back and left `idle` | `release_piece_lazy`: a page with no hold of the drop's kind/owner is LEFT ALONE (counted `left_alone`); every give-back clears idle | >=1 | `a_drop_with_no_hold_of_its_kind_leaves_an_idle_page_alone` |
| P0-B give-back over two allocations fails (487), failure ignored | idle cleared only after the call succeeds; a failed run goes again one region at a time (`split_after_failure`, one VirtualQuery per region, only on failure), the boundary page is marked `cut` so later runs break there with no failed call; committed pages still failing stay idle (doors keep trying), counted `give_back_failed`; uncommitted ones become unknown, not idle. Same for record-decided holds and drops | >=1 | `idle_pages_of_two_allocations_in_one_group_are_given_back`, `a_last_drop_over_two_allocations_in_one_group_gives_both_back`, `a_decommitted_idle_page_is_not_counted_given_back` |
| P1-C `writing()` woke before `host_write` re-idled | `host_write` first, then `wake` (watch.rs `writing`) | all (no-op at 0: `IDLE_NOW`=0) | `shadow::arch1_lease::tests::writing_gives_back_the_pages_its_own_lease_releases_left_idle` (real kernel copy) |
| P1-D wake one-shot during a kernel write | `prot::kernel_pin` / `kernel_unpin` (registered BEFORE the wake; leaf mutex under the stripe lock), held by `watch::KernelWrite`; a lease last drop inside a pin gives back instead of idling (`pinned_not_idled`) | >=1 | `a_lease_released_during_a_kernel_write_does_not_leave_the_page_idle` (through `watch::kernel_writing`) |
| P1-E `grant_rw` looked outside the lock | `grant_rw_locked`: look + change under one stripe lock | >=1 | `grant_rw_looks_and_changes_under_one_lock` (test hook in the window) |
| P1-F ARCH1 line printed SWEPT as `unclaimed_ro` | `arch1_lease::leak_fields()` prints `unclaimed_ro= base_ro= swept=` each from its own slot (old labels `lost_ro` / `restore_failed` gone) | all | `a_foreign_read_only_page_is_not_ours_and_a_guarded_page_is_the_watchs` (+ assert on the printed text) |
| P1-G >64-group title VirtualProtect ran unlocked | `outside_change` always holds the deduplicated stripe set (all stripes when the range has more groups than stripes), ascending, across the change; marks walk records, not every page | >=1 (only bound at >=1) | `a_long_outside_change_runs_under_the_stripe_locks` (a hold from another thread must wait) |
| P2 idle on a non-writable base | idle needs `writable_base` | 2/4 | `a_page_with_a_base_that_takes_no_store_is_never_idle` |
| P2 `wake` endless on a saturated length | long ranges walk each stripe's records | all | (covered by give-back tests; no dedicated test) |
| P2 binding unobservable | warn line + `title_protect_bound` | >=1 | `binding_the_titles_virtual_protect_is_counted` |
| P2 switches undeclared | `launch_var!` for both; MEASURED: `every_victory_variable_read_is_declared` no longer lists them (it still fails on 7 older names: known) | - | switches:: |
| P2 (older) `host_write` waited only on each entry's first 4 KiB page | every 4 KiB page of the write that an entry covers, entries from 64 KiB below | >=1 | `shadow::arch1_lease::tests::host_write_waits_for_a_lease_on_a_later_sub_page` |
| review's suggested observer | 1 in 64 idle reuses is looked at: `idle_sampled` / `idle_not_ro` (costs 1/64 VirtualQuery per idle reuse) | 2/4 | `the_idle_sample_sees_an_idle_page_that_is_not_read_only` |

### Guard records (brief item 3; a30d174b1)
MEASURED (runs 175359/175611/170454, board): `vq_guard[hold,drop]` = 6.8-8.0k / 7.0-8.6k of ~18k VirtualQuery a frame. At level >= 3 a guard's hold and drop on pages the arbiter has records for are decided like a lease's: hold = every page has an entry not marked unknown; drop = every page this guard holds is not unknown (pages without its hold are left alone). No VirtualQuery. The `VirtualProtect` the hold/drop makes anyway is the check (EXA, MS docs: VirtualProtect returns the first page's previous protection; one call cannot span two reservations):
- hold: VirtualProtect(RO) returns the old protection; if it differs from the record (a change nobody told us of, e.g. new memory at a guarded address) it is adopted as the base and reported to the watch's `guardable` test, as the asking path would (`probe_miss[guard]`, warn line, first 8).
- drop: VirtualProtect(base) returns the old protection; not read-only = another owner changed it under our hold untold: its protection is put back and adopted (`probe_miss[guard]`).
- This keeps `watch::tests::other_memory_at_a_guarded_address_keeps_its_protection` passing at level 3 (new test `..._with_guard_records`), and that test FAILS at level 3 if the check is skipped (mutation G2+G3, MEASURED below). So the untold-replacement rule is enforced by the check, not by asking.
- The same check runs for every record-decided lease change at >= 1 (`probed[lease]`).
- Positive control in the run: `guard_vq_skipped[hold,drop]` > 0 every line at level 3 with guards active, and `probed[guard]` > 0. Zero = NOT EXERCISED.

### VirtualProtect per caller (brief item 3)
`vp_by[hold_lease,hold_guard,drop_lease,drop_guard,idle,forget,grant,other]`: every `set_run` names its caller, so the slots add up to `vp` of `prot_cost` (test `every_virtual_protect_is_counted_under_its_caller` asserts the sum and that each slot fires). VPs skipped as provably in place: only the P0-A leave-alone (a page with no hold of the drop's kind gets no give-back). No other provable skip found without a query (I_Lim): the watch's hold-then-not-guardable rollback (2 VPs for nothing) could be skipped at level 3 because the record knows `old` before the VP, but needs a watch API change; `vp_by[hold_guard]` vs `[drop_guard]` in the run says whether it is worth it.

## Tests and must-fails
`python -I tools\check.py`: **- 23:29 CHECK build-prot-lazy a30d174b1 vs base 7499390c3: hostcopy 11/0; hostpoolcount 0/0 (NO TESTS RAN); injector_admission 0/0 (NO TESTS RAN); shadow 155/0; lock 159/0; foxcopyup 4/0; cpuonly_count 0/0 (NO TESTS RAN); refreshclass 0/0 (NO TESTS RAN); coz 0/0 (NO TESTS RAN); arch2 0/0 (NO TESTS RAN); prot 63/0; NO NEW FAILURES; log check-logs\20261204-232536-build-prot-lazy.log** (NO TESTS RAN = filters of other branches: no observation, not a pass). Stage 1159618e8 alone: prot/lease/watch filters 59/0 (the 4 guard tests are in a30d174b1). The `prot` group in tools/check-groups.json now also runs the two watch untold-replacement tests.

Must-fail: the new tests use functions 5eac7d38d does not have, so they cannot compile against it; each fix was instead reverted by a mutation in the new tree (W scratch `mutate.py`, three builds) and the named test FAILED (MEASURED, cargo test through the lock), then the tree was restored:

| mutation (reverts) | failed test, message |
|---|---|
| C: `wake` before `host_write` | `writing_gives_back_..._left_idle`: "MUST FAIL (P1-C): writing() left its destination read-only" |
| D: `kernel_pinned` false | `a_lease_released_during_a_kernel_write_...`: "MUST FAIL (P1-D): idle under a kernel write" |
| E: look before lock in grant | `grant_rw_looks_and_changes_under_one_lock`: "MUST FAIL (P1-E): read-only with no owner" |
| G: locks dropped before the change | `a_long_outside_change_runs_under_the_stripe_locks` (a hold got in during the change) |
| F: old slot order | `a_foreign_read_only_page_...`: "MUST FAIL (P1-F): unclaimed_ro=0 base_ro=1 swept=0" |
| P2 base rule `!= RO` | `a_page_with_a_base_that_takes_no_store_is_never_idle`: "MUST FAIL (P2): not idle" |
| old `host_write` page list | `host_write_waits_for_a_lease_on_a_later_sub_page` (no wait) |
| A: drop takes every entry, no unidle | `a_drop_with_no_hold_of_its_kind_leaves_an_idle_page_alone` (first assert: drop reported writable) |
| B2: failed drop give-back ignored | `a_last_drop_over_two_allocations_...`: "MUST FAIL (P0-B): level 1" |
| B: idle marks first, failure ignored | `idle_pages_of_two_allocations_...`: "MUST FAIL (P0-B): round 0: first allocation given back"; `a_decommitted_idle_page_...`: "MUST FAIL (P0-B): only the pages given back are counted" |
| G1: guard records off (= 5eac7d38d's guard rule) | `guard_records_make_no_query_for_a_known_page`: "MUST FAIL on 5eac7d38d: guard records ask nothing" |
| G2: hold check ignored | `guard_records_adopt_...`: "MUST FAIL: the guardable test sees what was there"; watch `..._with_guard_records` failed (watch.rs:8839) |
| G3: drop check ignored | `guard_records_put_back_...`: "MUST FAIL: the other owner's protection stands"; watch `..._with_guard_records` failed |

Setup witness (MEASURED): at level 0 the two-allocation test's one give-back call fails and the pages stay read-only (asserted as today's behaviour), so the 487 case is real on this machine (agrees with the review's probe and EXA).
Side finding during the mutation runs: the old M1 test (`a_re_lease_of_an_idle_page_makes_no_protection_syscall`) failed once because the new 1-in-64 idle sample landed on its reuse; the test now sets the sample phase (`sample_skip_idle`). So a lease reuse of idle pages costs 1/64 VirtualQuery in shipping (CODE).
Counter tests rely on the `prot` group's single thread (shared statics), as the old ones did.

## Reading the run (MAX)
Same exe, same config as 170454 (ab-1024 settings, SECTION=all LEASE=1 L0_PROMPT), `VICTORY_PROT_LAZY=0` then `=3` (then `=4` if wanted). Canary on if the run allows (review: level 1+ = experiment with canary).
- **Lever (level 3):** `prot_cost[vq= vq_by[hold,drop,...]]` and `prot_lazy[vq_guard[hold,drop]]`: guard queries should fall from ~7k+8k to near 0; `guard_vq_skipped[hold,drop]` takes their place (positive control). Prize: `vq_ms`, `held_ms`, `wait_ms`, lease `release_us`/`acquire_us`, preparing ms, ms/frame at matched draws.
- **Where VP goes:** `vp_by[...]` (sum must equal `vp`). Expect hold_guard/drop_guard and hold_lease/drop_lease to be the bulk.
- **Check of the records:** `probed[lease,guard]` > 0 (observer armed); `probe_miss` should be 0. Non-zero = untold protection changes exist on guarded/leased pages; the warn lines "PROT-LAZY-2: guard record at ... said ..., the page was ..." name the first 8. Not a crash risk by itself (adopted), but read them before level 3 goes further.
- **P0-B traffic:** `split_runs` small and falling (each cut learnt once; a steady rate = new allocations every frame); `give_back_failed` must be 0 or near.
- **P1-D reach:** `kernel_pins` > 0 at level >= 1 (every title file read; positive control that the pin is reached in the shipping config); `pinned_not_idled` only at 2/4.
- **Stage B observer (2/4):** `idle_sampled` > 0 whenever `idle_reused` > 0; `idle_not_ro` must be 0.
- `left_alone`: drops over pages with no hold of their kind (the P0-A shape); a count, not an error.
- `title_protect_bound` 1 = the title imports VirtualProtect (then `title_protects` counts its calls); 0 = not bound (now distinguishable).
- **ARCH1 SECTION `unclaimed_ro` (now from its own slot). Positive control:** in this config the level-0 runs logged 16-19 "unclaimed read-only write fault" ERROR lines each (170454=19, 170055=18, 164556=16; MEASURED, board 18:0x) and 175359's `lost_ro` (the misprinted slot) summed 113. So with this exe `unclaimed_ro` must be non-zero in that config, and its run sum >= the count of those ERROR lines (the log samples after 16). `unclaimed_ro`=0 while such ERROR lines appear = the print is still broken.
- Lead (GUESS, CODE-based): level 0's lease last drop over a group holding two views fails its one give-back call silently (setup witness above); those pages are read-only with no hold until a fault heals them. Whether this feeds the "unclaimed read-only" lines is not shown. At level >= 1 `split_runs` > 0 with fewer unclaimed lines than level 0 would support it.

## Contract map (docs/contracts, kit 10.0.26100.9661; contracts read, kit not reopened)
- WT-A1 (writable page takes stores, no fault): level 3 keeps it (no protection differs from today when records are right). Levels 2/4 as PROT-LAZY-1 (a handled fault after a lease; SILENT on time, counted).
- WT-A20 (file/DirectStorage writes, no fault): improved at 2/4 by the pin (P1-D) and the order fix (P1-C). Still open: a lease taken DURING a kernel write (pre-existing, review), `writing()` / `kernel_will_write` has no end token so it gets the wake only (I_Lim), unwrapped kernel writers (U_Lim).
- WT-A4 / MEM-A11 (query reports the title's protection): level 3 none; 2/4 widened as before (sign-off needed).
- MEM-A10: unchanged.
- Stricter design rules kept: VirtualProtect stays under the stripe lock everywhere (now also past 64 groups); a read-only base is never made writable; the other owner wins (now also when its change was untold, via the check).

## What was NOT done / limits (labels per CLAUDE.md)
- No game run, no ms measured (by brief). No independent review of this diff yet (owed before level 2/4; level 3 is experiment-grade). I_Lim (time).
- Commits: fixes and counters share one commit (1159618e8), because the per-caller VP counter threads a parameter through every protection call the fixes touch; the guard-records behaviour is isolated in a30d174b1. I_Lim.
- The check reads only the FIRST page's old protection; on a miss over a multi-page run the other pages are adopted the same (GUESS that an untold change covered the run). A per-page check would cost a query or more calls. I_Lim.
- On a drop's miss, our base stands on the page between the two calls (microseconds, under the stripe lock) before the other owner's protection is put back; a thread using that page in the window sees our base. Only on `probe_miss` (counted). I_Lim (a query before such drops would close it at the old cost).
- Pre-existing, not fixed: `prepare_rw` and `lazy::protect` change protection and tell `touched` after, outside the lock (route through `outside_change`, I_Lim small); stage A does not re-assert held pages in a mixed piece (P2); a title VirtualProtect over a held page (P2).
- Level 0 keeps today's two-allocation give-back failure (byte-identical rule). I_Lim: the same split would fix it at level 0.
- `wake` long-range path and the binding counter have no dedicated must-fail test.
- Sources used: graphify-code (`explain` watch.rs::kernel_writing; the Dec-3 snapshot has no prot.rs, so prot callers came from grep); contracts WT-A1/A4/A20, MEM-A10/A11 read (kit not reopened: no new title-visible question); Exa: VirtualProtect docs (one call cannot span separate reservations; old value of the first page) and two forum threads on error 487 (untrusted, agree with the docs and the review's probe).
- C: has ~21 GB free after the build (floor 20 GB).


---

# PROT-LAZY-3 (finish): status of every review finding, 2026-12-06 09:0x (Sonnet)

Branch `exp/prot-lazy` @ **336123b36** (worktree `build-prot-lazy`; merge-base with `play/stack-merged` = 641e4078a, MEASURED `git merge-base`). Commits over 641e4078a: `ca2466ce0` (P1-I(b)/(c), P1-D R1/R3, P2-a) on `5cafb7216` (cherry-pick of `4fce9302e`: the one-page rule, R1 pin in host.rs, R2 order, P1-H, P1-I(a)), merge `625943ecb`, `3399c09d5` (P2-b/c/f), `336123b36` (this session: see "Found and fixed" below).

**Result: no review finding is still open in code.** The orphan row's list (P1-H, P1-I, P1-D remainder = R1/R2/R3, P2 last_look/self_check) was already done by the predecessor's commits; what was missing was a compile and a run of the tests on the MERGED tree (below).

## Found and fixed this session (the one real defect)
- **The lib tests of `victory-gpu` did not compile on the merged tree** (E0063 `watch::Journal` missing `asking`, `flush`, `res` in the `fast_tests::World::new` fixture, `watch.rs:15846`; the same failure is on the base 641e4078a). So after the merge (625943ecb) NO `prot::` test had run: the predecessor's 04:11 check log stops at "Running unittests", and the board's "NO NEW FAILURES" lines for this branch are older than the merge. Fixed in `336123b36` (3 fields in the fixture). MERGE-TESTFIX-1 may fix the same line on its side: take either, they are identical.
- **`grant_rw_looks_and_changes_under_one_lock` (P2-b test) failed on its first run**: with the look correctly under the lock, the second thread is held back past the window's 300 ms wait, the receiver is gone, and its `tx.send(()).unwrap()` panicked. Now `let _ = tx.send(())`. The test passes, and (mutation M1 below) fails when `grant_rw` is reverted to the unlocked look.

## Finding -> commit -> test (all `crates\victory-gpu\src\prot.rs` `tests::` unless named)
| finding | closed by | test | must-fail (who/how) |
|---|---|---|---|
| P0-A leave-alone | 1159618e8 | `a_drop_with_no_hold_of_its_kind_leaves_an_idle_page_alone` | predecessor's mutation A (note above) |
| P0-B 487 / failed give-back | 1159618e8 | `idle_pages_of_two_allocations_in_one_group_are_given_back`, `a_last_drop_over_two_...`, `a_decommitted_idle_page_is_not_counted_given_back` | mutations B, B2 |
| P1-C host_write before wake | 1159618e8 | `shadow::arch1_lease::tests::writing_gives_back_the_pages_its_own_lease_releases_left_idle` | mutation C |
| P1-D one-shot wake -> pin | 1159618e8 | `a_lease_released_during_a_kernel_write_does_not_leave_the_page_idle` | mutation D |
| P1-D **R1** kernel copy has no pin (`host.rs:16792` `pin_copy_destination`) | 5cafb7216 (host.rs from the stack), test ca2466ce0 | `the_kernel_copy_pins_its_destination_at_stage_b` | **M3 (this session): pin = 0 -> "MUST FAIL: no idle page under the copy"** |
| P1-D **R2** `IDLE_NOW==0` fast path (`kernel_pin` -> `wake_locked` at stage B) | 5cafb7216 | `a_kernel_pin_orders_with_the_first_idle_release` | **M4: `wake` instead of `wake_locked` -> assert_eq failed (the first idle page not given back)** |
| P1-D **R3** overlapped `ReadFile` outlives its pin (`KernelWrite::goes_on`, `keep_pin_until_done`, files.rs:714) | ca2466ce0 | `an_overlapped_read_keeps_its_pin_until_it_is_done`, `an_overlapped_read_keeps_nothing_off_stage_b` | **M5: keep returns false -> "pending_reads kept fires" failed** |
| P1-E look under the lock | 1159618e8; test 3399c09d5 (P2-b), test fixed 336123b36 | `grant_rw_looks_and_changes_under_one_lock` | **M1: `grant_rw` at level>=1 uses the old unlocked body -> "MUST FAIL (P1-E): read-only with no owner"** (a plain revert; before 3399c09d5 this passed) |
| P1-F section line fields | 1159618e8; line test 3399c09d5 (P2-c) | `the_section_line_prints_the_leak_fields_from_the_one_helper`, `a_foreign_read_only_page_is_not_ours_and_a_guarded_page_is_the_watchs` | commit message / mutation F (leak_fields); line test not re-mutated |
| P1-G >64 groups outside change | 1159618e8 | `a_long_outside_change_runs_under_the_stripe_locks` | mutation G |
| P1-H spread of the first page's old protection | 4fce9302e = 5cafb7216 (the **one-page rule**: a records-decided hold/drop piece may change at most one page: `changes <= 1` in `hold_lazy`, `last_drops <= 1` in `ours_known`; else the piece is asked) | `record_hold_preserves_distinct_protections_inside_a_group` | **M2: both gates removed -> "the first page's old protection must not spread" (page 9 read 0x20 = the first page's execute-read: the spread)** |
| P1-I(a) blind tail | same rule | `record_drop_preserves_a_tail_page_changed_by_another_owner` | **M2: failed ("preserve the outside change ...")** |
| P1-I(b) split path, no probe | same rule (the failing call cannot span two allocations any more) + ca2466ce0 test | `a_split_group_keeps_an_untold_protection_on_its_second_allocation` | **M2: failed ("page 8 keeps the other owner's protection")** |
| P1-I(c) guard taking an idle page unsampled | ca2466ce0 (`sample_idle` for guards, `idle_guard[taken,sampled]`) | `a_guard_taking_an_idle_page_is_sampled` | **M8: sample only for leases -> "the guard's take is looked at" failed** |
| P2-a `last_look` / `self_check` keep idle | ca2466ce0 | `the_last_look_repair_clears_the_idle_mark`, `the_self_check_sweep_clears_the_idle_mark` | **M6: `unidle` removed from `last_look` -> failed; M6b: removed from `self_check` -> failed** (my first self_check mutation hit `restore_base`, which the test does not call: the test passed; re-done on the right site) |
| P2-b / P2-c | 3399c09d5 | see P1-E / P1-F rows | M1 |
| P2-f failed give-back marks any page idle | 3399c09d5 (`failed_give_back_stays_idle_if_read_only`, counter `give_back_not_ro`) | `a_failed_give_back_marks_a_page_idle_only_if_it_is_still_read_only` | **M7: always idle -> "give_back_not_ro fires for the changed page only" failed** |
| P2-d field names renamed at every level | not a code defect; stays a note: tools keyed on `lost_ro` / `restore_failed` must read `unclaimed_ro` / `base_ro` / `swept` | - | - |
| P2-e `forget` one page per call | stack (`VICTORY_PROT_FORGET_BATCH`, FAST sets 1) | `forget_batches_*` (3 tests) | in the stack's check |
| P2-g `host_write` per-4-KiB `fault()` cost on long `fread` over leased views | OPEN, a cost question not a correctness one: no counter (I_Lim, small) | - | - |

Mutation runs (MEASURED, cargo test through the lock, owner PROT-LAZY-3-mut, one build each, the tree restored from a copy after each): round 1 = M1+M2+M3+M4+M5+M6+M7 applied together, 11 tests selected: the 8 expected failed, each with its MUST FAIL message; 3 passed: `an_overlapped_read_keeps_nothing_off_stage_b` (negative control), the older `the_last_look_repairs_only_our_own_leftover_read_only` (unrelated) and `the_self_check_sweep_...` (I had hit `restore_base`, the wrong site: row M6b); round 2 = M6b+M8+M2: 3 of 3 failed. `an_overlapped_read_keeps_nothing_off_stage_b` passes under M5 by design (it is the negative control: nothing kept off stage B).

## Check (tools\check.py, through the lock)
`- 08:59 CHECK build-prot-lazy 336123b36 vs base 641e4078a: hostpoolcount 0/0 (NO TESTS RAN); injector_admission 0/0 (NO TESTS RAN); lock 231/1 (1 known); smoke 349/0; foxcopyup 7/0; cpuonly_count 0/0 (NO TESTS RAN); refreshclass 0/0 (NO TESTS RAN); coz 0/0 (NO TESTS RAN); arch2 71/1 (1 known); prot 82/0; NO NEW FAILURES; log check-logs\20261206-085218-build-prot-lazy.log`
The one known failure (`arch2_round2_canary_does_not_judge_open_or_unconsumed_parts`, `unjudged >= 2`) is the same on the base and has nothing to do with prot (table's reason: masked on 641e4078a by the compile error). NO TESTS RAN groups are filters of other branches: no observation. Before this session's fix the same check (08:19, 3399c09d5) printed "did not run to a test result" for every lib group: that was the compile error, not a pass. MAX's log `logs\max-checks-0800.log` had no build-prot-lazy section when I started (read 07:29) and none was added by 09:00.

## Exe
`W\builds\protlazy-336123b36\victory-protlazy-336123b36.exe`, sha256 `ed686160030b19d5546f6d4ef207f4626a6b4dd0ea191af95a1404d70a5acc4c`, 17,114,112 B (+ `mangrove-protlazy-336123b36.exe`, `b3a0d4fc...fbc0`, MANIFEST.json). `cargo build --release -p victory -p mangrove` through the lock (2m47s, exit 0); embedded identity `336123b36` (MEASURED: string in the exe). Not run, not in the rig folder.

## What a run must look at (MAX)
Config: the FAST profile already sets `VICTORY_PROT_LAZY=3` (tools-ab\exp-stack-fast.json:32; UMA-MATRIX-1 row). **At level 3 most of this session's fixes are inert** (CODE): stage B is off (no idle pages: R1 pin, R2, R3 pending reads, P1-I(c) guard sampling, P2-a, P1-D `pinned_not_idled` are stage-B paths, `stage_b(level)` = levels 2 and 4). What is live at 3: stage A lease holds from records, guard records, the one-page rule (P1-H/I(a)/(b)), the `kernel_pin` count, P2-f, P1-G, P1-E, and the counters. To exercise the stage-B fixes one run at `VICTORY_PROT_LAZY=4` is needed (needs the user's sign-off before any default: idle pages report read-only to a VirtualQuery, WT-A4 / MEM-A11, review 1 P2).

Runs (same exe, same config as the ledgered FAST run, only the switch changes): `VICTORY_PROT_LAZY=0` vs `3` is the cost question; `=4` is the stage-B/safety question. Canary ON (233416 had it off: `judged_divergences=0` there meant NOT EXERCISED).

Lines (`prot_lazy[...]` on the cost line, once a second at level >= 1; `prot_cost[...]` has `vq=`, `vp=`, `vq_by`):
- **Lever (level 3):** `vq_guard[hold,drop]` and `guard_vq_skipped[hold,drop]`. **Expect LESS skipped than run 233416's [8791, 8811]**: that run was before the one-page rule. Now a guard piece is decided from records only when at most ONE of its pages changes protection (e.g. a block whose other pages another hold already keeps read-only); a fresh 16-page guard block falls to the asking path as at level 0 (CODE, `hold_lazy` `known`, `ours_known`). So the guard VQ saving is smaller than 233416 suggested; how much smaller is the first thing the run answers (`guard_vq_skipped` vs `vq_guard` sum). The lease side (stage A) keeps its skips (`hold_vq_skipped`, `drop_vq_skipped`). The price of the rule is correctness (P1-H/P1-I(a)), and a bigger saving needs a sampled per-page check (I_Lim, see below).
- **VirtualProtect where:** `vp_by[hold_lease,hold_guard,drop_lease,drop_guard,idle,forget,grant,other]` sums to `vp`; `forget` was 10,560 a frame in 233416 (a third of all VP): with `PROT_FORGET_BATCH=1` (FAST) it should be far lower; a high `forget` with batching on = the batch is not reached (read before judging).
- **Record check:** `probed[lease,guard]` > 0 (observer armed), `probe_miss` must be 0; a non-zero value plus the warn lines "PROT-LAZY-2: guard record at ... said ..." = an untold protection change on a leased/guarded page (adopted, not a crash; name the first 8). Stop rule from the review: `probe_miss[guard] > 0` -> stop and read before level 4.
- `split_runs` small and flat, `give_back_failed` 0 or near, `give_back_not_ro` 0 (>0 = a refused give-back found a page that was not our read-only: P2-f).
- `kernel_pins` > 0 (every title file read; positive control that the pin is reached; at 3 it only walks nothing since `IDLE_NOW`=0). `pending_reads[kept,done,gone,refused]` all 0 at levels 0-3 (stage-B only); at 4: `kept` > 0 only if the title overlaps reads at all (`ReadFile: a read of the title's goes on after the call` once in the log = yes), `done+gone` catches up with `kept`, `pending_reads_now` ~ 0, `refused` 0. `idle_guard[taken,sampled]` (4): `sampled` ~ taken/64, `idle_not_ro` 0.
- ARCH1 SECTION line: `unclaimed_ro` / `base_ro` / `swept` (renamed fields, P2-d). Positive control as in "Reading the run" above.
- Picture/ms: ms/frame at matched draws, `vq_ms`, `held_ms`, `wait_ms`, lease `acquire_us`/`release_us`, preparing ms. Compare level 0 vs 3 at the same draws; the eye judges the picture (canary on).

## Expected cost / benefit of PROT_LAZY in FAST (level 3), honest
- **Benefit (CODE + older MEASURED, not measured on this exe):** removes the VirtualQuery of lease holds/drops decided from records (stage A) and of guard pieces with at most one changing page. Run 233416 (pre-rule, canary off, MEASURED): ~15-17k of ~18k VQ a frame were guard hold/drop; the one-page rule gives part of that back (guess: most 16-page guard blocks fall to asking; unmeasured). Each VQ is a syscall of order microseconds, so the prize is bounded by (VQ skipped) x (VQ cost) out of the 18.7-22.5 ms preparing: plausibly a fraction of a ms to ~1 ms at 5.7-6.0k draws, NOT a 10 ms lever (GUESS, from the cost-line counts and syscall size; the run measures it).
- **Cost:** one `VirtualProtect` old-value compare per record-decided run (no extra call), a small mutex on `kernel_pin` per file read (`KERNEL`, leaf), 1/64 VQ at stage B only. At level 3 nothing is idle, so no WT-A4/MEM-A11 exposure; the protections equal today's when the records are right.
- **Risk left (labelled):** an untold protection change on a PAGE inside a multi-page piece that records decide only when the other pages are already read-only: covered by the one-page rule + first-page old-value check; a change on a held read-only page by another owner is still not seen until its drop (I_Lim: a sampled per-page walk, 1 in 64, would observe it; not built). Overlapped reads (R3) and `host.rs` copy pins only matter at stage B (U_Lim: how often the title overlaps reads: count `pending_reads[kept]` at level 4).

## Other kernel writers not pinned (new, small; labelled)
`host\modmenu\memory.rs:684` (`kernel_will_write` then `host::read` into title memory: the control-port write, only with `VICTORY_CONTROL_WRITE=1`) holds no pin; `dstorage.rs:2342` is inside `into_destination`'s `kernel_writing` pin and `dstorage.rs:2371` / `xmem.rs:2089` are notices after the bytes are there (not kernel writes). The mod-menu write is a developer path, off by default; at stage B its window is one wake-to-write gap on a page another thread leases and releases at that moment. I_Lim, not fixed here (a `pin_copy_destination` line would do; no cheap must-fail test without a hook). Contract: WT-A20 (file/kernel writes: no fault), MEM-A10.

## Contract map for this session
WT-A1 / MEM-A10 (title's protection stands): one-page rule, split path (P1-H, P1-I). WT-A20 (kernel writes, no fault): R1/R2/R3 pins. WT-A4 / MEM-A11 (query): unchanged, level 2/4 only, still needs sign-off. The ids were read in `docs/contracts` via the prior notes; not re-read against the kit (no new title-visible question).

## Sources
graphify-code: not used (the Dec-3 snapshot has no `prot.rs`, per the review; every fact here comes from reading `prot.rs` / `host.rs` / `files.rs` / `dstorage.rs` in the worktree and from tests run). graphify-notes / kit / Exa: not used (no new title-visible or driver question; notes read by path: RESTART-0830-COMMON, PROT-LAZY-2, PROT-LAZY-2-REVIEW (in `notes\copies\`)).

## Not verified
No game run (by brief), no ms measured. No independent review of the PROT-LAZY-3 diff (CONDUCTOR step 6 owed before level 4; MAX reads the diff). The mutation M6/M8 etc. were applied to the final tree, but the P0-A/B, P1-C/D/G, F mutations are the predecessor's (not repeated). The `lock` group's single known failure is not mine.
