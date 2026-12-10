# UMA-HOT-FIX-1: fixes for UMA-HOT-REVIEW-1 (VICTORY_GUARD_HOT=c<N>)

2026-12-06, Opus 5.5 (architecture / difficult implementation), Branch `max/uma-hot-fix` (from `integration` b544d6a05), worktree `W\build-uma-hot-fix`.
Scope narrowed by the user via MAX (binding): fix the two defects (P0-1, P1-1) with the smallest fixes, add the missing counters (P1-3, P1-2) and the population answer, hand back. No redesign.
Labels: CODE (read in the worktree), TEST (run through the lock), GUESS. Contract rules from `docs/contracts` (kit GDKX 10.0.26100.9661, not reopened: no new title-visible behaviour).

## Findings

### P0-1 unserved read of a bypassed block (WT-A19 / CP-A25): CLOSED
- Fix (CODE): `host.rs copy_mapped_inner`: when `hot_source` serves nothing and the read is not into title memory, `watch::hot_unserved_read(src, len)` runs BEFORE the read. Every bypassed block the read touches is forced: its next asking reports it whatever the compare finds (`hot::unserved_read`, the same `force` that `serve` already used for its own unserved case). With `diagnostics`, `Shadow::bulk_at` tells it before its own readers (`photo_bulk`, `instance_writer`), which skip `copy_mapped`. In those builds a plain-path read is counted twice; the force is set once.
- One site covers every reader that goes through `copy_mapped`: `resend_ahead` -> `copy` -> `copy_now` -> `bulk_at` -> `copy_mapped`, takes whose serve found no snapshot, and the 45 callers graphify lists (texture refresh, memory, send, card_steps, dnm, place, ...). Readers that do NOT go through `copy_mapped` are not covered by this fix: `host::read_into` / `read_there` (the compare's own read, correctly) and any raw `ptr::copy` of title memory. Those consumers ask with their own label and refuse at `decide` (UMA-POSITIVE-2, unchanged). NOT swept by hand (U_Lim).
- Test (q) `watch::tests::compare_mode_resend_ahead_forces_or_is_served`: the review's sequence through the real path. A `card_ahead` mark plus a passed fence makes the refresh resend the page. The title stores X after the asking, the resend copies X, and the title puts v1 back. Asserts: the copy holds v1 again, the block is reported, the unserved read is counted (reader `resend_ahead`) and set a new force. Positive control: served reads counted > 0 at the same observer.

### P1-1 reported without a compare, served an older snapshot: CLOSED (option b, end the bypass)
- Fix (CODE): in `watch::guard`, the two branches that report a written block with no `decide` / compare call `hot::end_uncompared(block, which)`:
  - the not-re-armable `else` (kernel write or mapping change under way, `busy` opening outside the lock / unsettled, `armed_with_aliases`)
  - the `port_guard` `skip` branch
  It clears the bit and drops the snapshot under the hot lock, called under the guards' lock as `hot::excluded` already is. The take then reads title memory, which is current. The block is not clean, so the next asking reports it again. It stays hot, so a later re-armable asking may bypass it again with a first-sight compare (reported).
- Why (b), not (a) stamps: (b) is two calls at the only two sites, and it removes the stale serve instead of detecting it. (a) needed the asking number threaded through `take_hot` / `serve`. FAST has `ALIAS_PROTECT_UNLOCKED=1` and `MAP_DECOUPLE=3`, so these windows are live. The cost is a first-sight compare plus one whole take per such block. The counter below shows how often that happens.
- Test (r) `watch::tests::compare_mode_a_block_reported_without_a_compare_is_not_served_an_older_snapshot`: the snapshot holds v1, a `kernel_writing` into the same block is under way, the title stores 0x7777 before the refresh, and the refresh is made. Asserts: the copy holds 0x7777, `bypass_ended_uncompared[unrearmable]` grew, and the bit is clear. Control: after the kernel write, the block is bypassed again with a first-sight compare.

### P1-2 the line did not print under FAST: CLOSED
- `host.rs`: the `guard hot` line is now logged under the host module's own target (`victory_gpu::host`). Every profile's `VICTORY_LOG` has `victory_gpu::host=info`, so no addition is needed. The line prints once a second whenever `VICTORY_GUARD_HOT` is 1 or more. Not covered by a unit test (a tracing target). The run's first read checks it (below).

### P1-3 counters for the feared events, with a positive control: CLOSED
Appended to the same line (`; UMA-HOT-FIX-1 population per frame: ... ; feared since the start: ...`):
- `title_reads_of_bypassed[served=S,unserved=U]`. S is counted in `hot::source` whenever a read is served. It is the positive control: it fires in the real configuration whenever the route serves anything, so with S > 0 the observer at the read sites is reached, and U = 0 means no unserved reads, not no observer.
- `unserved_forced_new`: unserved reads that set a force not already standing. `serve`'s own fallback has forced already, so it adds U but not forced_new.
- `unserved_by_reader[other, resend_ahead, copy_take]`.
- `bypass_ended_uncompared[unrearmable, skip]`: the P1-1 events, now ended instead of served stale. They are the "stale-snapshot serves refused" of the brief.

### Population (user's addition): one run says whether 1-3 ms is possible
- `eligible_hot_blocks`, `eligible_hot_MB`, `hot8`: hot now.
- `bypassing_blocks`, `bypassing_MB`: actually left writable.
- `arms_skipped`: per frame. Each skip is one asking that did not re-arm; it overcounts the saved cycles when several askings meet a block in one frame.
- `guard_cycles_saved = detect changed + first`, per frame (DERIVED). Each such compare stands for at least one title write since the last asking, i.e. one fault plus one re-arm the guard would have made.
- `protection_flips_saved = 2 x that`.
- `refused_for_good_per_frame[unlabelled, copy, copy_non_title, copy_other, texture, memory]`.

### Integration merge in `copy_mapped_inner` (costcount first, then the hot-serve take): CORRECT, unchanged
`costcount::copy(len)` counts copy operations done (`VICTORY_COST_COUNT`: what the copies of watched memory DO). A served take is still a memcpy of `len` bytes into the copy, from the snapshot instead of title memory, so counting it is right. The `hot_source` check still comes before any read of `src`, as UMA-HOT-REVIEW-1 P2-6 requires. The new unserved-read force sits after the serve and before the read.

### GUARD_TELLS_TEXTURES under FAST
Unset, so the default is off (`watch.rs`, `tells_textures()`). No hot block is told to the texture pass (`hot_told` stays empty). The route's eligibility does not depend on it: texture-pass askings (label TEXTURE) still refuse any hot block they meet. Expected engagement under FAST is therefore what `looks[...]` and `refused_for_good_per_frame[texture]` show. UMA-POSITIVE-2's warning (texture refusing about hot8) is a question for the run, not a premise.

## Off = old path
Each new site returns after one relaxed load of the cached switch with `VICTORY_GUARD_HOT` not `cN`:
- `hot_unserved_read`, `hot_reader`, `end_uncompared`
- the counter in `source`, which runs only while serving
- the re-shaped `else` branch in `guard`, which does what it did before plus one load
Checked by reading, not by a binary diff.

## Run (MAX): switch set and what to read
- Switches: the FAST profile plus `VICTORY_GUARD_HOT=c8`. Nothing else: no VICTORY_LOG change is needed now. From env.txt, confirm ARCH-2, LOW_L0_DMA, ARCH1_DIRECT and DIRECT_NO_MIRROR are off (each turns copies into refusers).
- The line, once a second: `guard hot (VICTORY_GUARD_HOT=c8 compare, cool 2 frames) per frame: ...`. If it is absent 30 s after load, the build is wrong; stop.
- Engaged: `bypassing_blocks` > 0, `detect[asked]` > 0, and `title_reads_of_bypassed[served]` growing. If any of them is 0, the route is NOT EXERCISED: read `refused_for_good_per_frame[...]` and `looks[...]` to see who refused.
- Population (the question): `eligible_hot_MB` against `bypassing_MB`, and `guard_cycles_saved` / `protection_flips_saved` per frame.
  - At ~75 us per cycle (UMA-POSITIVE-2 table, GUESS), 1 ms needs about 13+ cycles saved per frame on the submitting/helper side. 3 ms needs about 40.
  - The title-thread fault time is separate: `faults` in the preparing split.
  - If `bypassing_blocks` is far below `hot8` because of refusals, the predicted 1-3 ms cannot happen as built. Name the refusing kind.
- Safe (no lost-write class observed):
  - `unserved_forced_new` small and explained: each one is a forced re-report, which is correct but costs a take.
  - `unserved_by_reader[resend_ahead]` shows how live the P0-1 path is.
  - `bypass_ended_uncompared[...]`: how often P1-1's window opened (each now ends safely).
  - A zero in any of these is "no events" only when `served` > 0.
- Not observed in game: the picture and any lost write (no in-game canary for this route; the unit tests cover the sequences).

## Build / tests
- Commit **5f73992e4** on `max/uma-hot-fix` (parent integration b544d6a05). Queued on the merge train (`merge_train.py add`, switch "VICTORY_GUARD_HOT (default off)").
- Fails before the fix (TEST, through the lock; the 3 fix calls disabled = integration's code; `logs\uma-hot-fix-1-prefix.log`):
  - (q) failed at "MUST FAIL if the copy kept X, which the title overwrote (review P0-1: the lost write)"
  - (r) failed at "MUST FAIL if the take was served the snapshot of an earlier compare (review P1-1)"
- After the fix: `cargo test -p victory-gpu --lib -- watch:: --test-threads=1` gave 265 passed, 1 failed, 1 ignored (`logs\uma-hot-fix-1-watch.log`).
  - The 1 failure is `watch::arch2_tests::round2::arch2_round2_canary_does_not_judge_open_or_unconsumed_parts`, a known failure listed in `tools\check-groups.json` (not touched here).
  - All 10 `watch::hot::` tests and the 9 `compare_mode` tests passed, including (q) and (r).
  - These are targeted tests, not check.py. `--features diagnostics` was not built.

## Sources
- graphify-code: `explain host.rs::copy_mapped` (45 callers), used for the coverage statement; lines verified in the worktree.
- Contracts: CP-A25, CP-A2, WT-A19 rows.
- graphify-kit and Exa: not used. No title-visible or driver question: the fix changes only our bookkeeping.
- graphify-notes: not used; the review and the author's note were named and read directly.
