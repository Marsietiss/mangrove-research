# REFRESH-PATH-1: the stale-page boolean, and the refresh reads by outcome

Worktree `build-count-batch`, branch `max/count-batch`, base 92670e84d, started from 66ec9a5f1.
Count only, off by default, no game run, no push, no merge. Every cargo went through `tools\lock.cmd` (owner REFRESH-PATH), one at a time; C: stayed above 45 GB.

## Commits

| change | SHA | subject |
|---|---|---|
| 1 | `cc20d493e` | refresh: stop at the first stale page when only asking whether there is one, and count the pages looked at |
| 2 | `66f4fbb16` | refresh: say what each refresh read turned out to be (first, changed, differed, echo, unchanged, unjudged), summing to the census total |

Gate on the final head, quoted:

```
- 08:46 CHECK build-count-batch 66f4fbb16 vs base 92670e84d: hostpoolcount 28/0; unified_back 6/0; keep_left 0/0 (NO TESTS RAN); shadow 136/0; inplace 15/0; menu 150/1 (1 known); replan 23/0; lock 168/0; ladder 13/0; smoke 336/0; firstread 0/0 (NO TESTS RAN); foxcopyup 4/0; cpuonly_count 0/0 (NO TESTS RAN); heap_probe 0/0 (NO TESTS RAN); blockcount 63/0; readcensus 14/0; memclass 7/0; lowroom 0/0 (NO TESTS RAN); refreshclass 20/0; NO NEW FAILURES; log check-logs\20261203-084203-build-count-batch.log
```

The four NO TESTS RAN groups are modules this branch does not have (no observation, not passes). The one menu failure, `switches::tests::every_victory_variable_read_is_declared`, fails on the base too (known); neither commit adds an environment variable.
New check group `refreshclass` (filter `refreshclass`, single-threaded) added to `tools/check-groups.json`; it selects on `refreshclass.rs`, `shadow.rs`, `texture.rs`, `readcensus.rs`.

## Change 1: the boolean lookup

`shadow.rs`:
- `page_is_stale` (5359): the one predicate, shared by both lookups so they cannot disagree. Exactly: `copied.get(page - base)`: None false, Some(0) true, Some(at) true iff `written` binary-searches to the page and `written[i].1 > at`.
- `stale_pages_in` (5346): unchanged semantics (same `a/PAGE..e.div_ceil(PAGE)` range, same `page >= base` filter), now built on `page_is_stale`; counts its pages when the census is on.
- `any_stale_page_in` (5378): the same pages, the same predicate, `.any()` so it returns on the first stale page, no Vec.
- Call sites converted, the three that only asked emptiness: `title_wrote_in` (7290), `stale_against_title` (7368), `stale_under_writes` (7620). Kept on the list: `merge_under_writes`, which iterates the stale pages.

Count (switch `VICTORY_READ_CENSUS=1` only), on the read census frame line, text starts `; stale-page lookups (any_stale_page_in) a frame: N calls, F found a stale page, X pages examined of R in the ranges (S skipped by stopping at the first stale page); list lookups (stale_pages_in) a frame: N calls, P pages examined`. `refreshclass.rs` `stale_ask`, `stale_list`, `stale_text`. No per-page timer. A line with no calls says `NOT REACHED, 0 calls (no observation)`, not a bare zero.

Must-fail (all run, each failed the named test; tree restored after each):

| revert | failing tests |
|---|---|
| M1 boolean does not stop at first stale page | `..stops_at_the_first_stale_page`, `..counts_are_off_with_the_census_off` (2) |
| M2 `stale_under_writes` back to `stale_pages_in(..).is_empty()` | `..the_emptiness_sites_use_the_boolean_lookup` (1) |
| M3 `title_wrote_in` back | same test (1) |
| M4 `stale_against_title` back | same test (1) |
| M5 predicate: never-taken page not stale | 4 failed (equivalence, early stop, off/line, sites) |
| M6 predicate: `>` to `>=` | `..is_false_exactly_when_the_list_is_empty` (1) |
| M7 counts taken with the census off | `..counts_are_off_with_the_census_off` (1) |

The distinguishing case asked for: a 4096-page range whose first page is stale. The list lookup answers `[base]` after examining 4096 pages; the boolean answers true after examining 1 (counts `[1,1,1,4096]`). Stale page last, none stale, and stale in the middle (101 of 4096) are the controls: the early exit is not what is counted, the examination is. The equivalence test (4000 generated copies and ranges, 300+ of each answer, a predicate written out again in the test with no shared code) asserts the boolean is false exactly when the Vec is empty and that the Vec equals the specified page set.

The three call sites are driven through the real methods on a copy over journal-owned memory (no device needed): each must reach the boolean count and not the list count.

## Change 2: the refresh reads by outcome

Switches: `VICTORY_READ_CENSUS=1` and `VICTORY_READER_CLASS=1` (the default count configuration of the road run; the buckets are checked against the refresh figure that only the per-kind count prints). Nothing else. No new variable.

Log target: `victory_gpu::host`, level info (the host line the launcher whitelist already keeps). It is the existing line that starts `read census per frame (VICTORY_READ_CENSUS=1)`; search the log for `refresh by outcome`. The outcome part sits directly after `; refresh: N reads a frame, X MB, P pages`, so it is beside the refresh figures; the stale-page part is at the end of the same line.

Shape:

```
; refresh: 1035 reads a frame, 68.95 MB, ... pages; refresh by outcome (MB a frame; a byte read is judged against what the copy or texture held): first A (n judged), changed B (n judged), differed C (..), echo 0.00 NOT REACHED (no site that fills it ran), unchanged D (..), unjudged E (..), unclassified U (refresh bytes at sites not judged); classified S + unclassified = refresh total T, whole-range fallback reads W of which unchanged V (n judged; counted in the buckets above) [judgements: copy compare N, card compare N, landing compare N, texture hash N, texture write-watch read N]
```

`S + U = T` by construction of U, but `T` is the census's own refresh bytes (counted at `record`) and `S` is counted at the judging sites, so U is a real measurement of what is not judged. Both count the part of each read that lies in a watched title range (`readcensus::watched_bytes`, tested equal to what `record` counts over 500 random ranges), so they are the same quantity.

### Bucket definitions (judged per 4 KiB, against what the copy or texture already held, after the read)

| bucket | meaning | where decided |
|---|---|---|
| `first` | the copy never held these bytes (the page was never taken, or the texture was never read); the read is how they get there at all | `Known::No` in `copy_judged` (shadow.rs 8595) and the card compare (8498); texture hash is None or the watched read is the first asking |
| `changed` | the copy held the bytes and title memory now differs | `Known::Yes` and not equal; card compare found a changed dword in the 4 KiB; landing compare not equal; texture hash differs |
| `differed` | title memory differs from what the copy held, and the site cannot say whether the copy held the bytes before (a first fill and a change are one here) | `Known::Unknown` / `Known::Whole` and not equal: `shadow.copy(..)` callers (merge, whole-range fallback) |
| `echo` | equal to what the copy holds because a landing of ours put those very bytes into title memory (noted landing page, compared equal) | `take_landed_in` (8395) |
| `unchanged` | equal to what the copy or texture held, and not by a landing: the read changed nothing | copy compare equal, card compare no changed dword, texture hash equal |
| `unjudged` | read, but the code does not compare: a copy whose bytes sit in card memory the CPU maps (`home`, `wc_bar_uav`, `mapped`: reading it back is slow), the diagnostic `upcheck` path, a write-watched texture read that has no count baseline yet | `copy_now` (8558), `copy_judged`, texture `count_watched` |
| `unclassified` | derived: census refresh bytes minus the buckets: reads at sites not judged (a read that failed or was made again, the texture `fill` after an unlocked remap, `refresh_check`) | `outcome_text` |

Judging sites (`refreshclass::Path`): copy compare (`Shadow::copy_judged`, the hot one: `take` to `copy_as` to `copy_now`), card compare (`Shadow::take_now` with a card side sending changes only), landing compare (`Shadow::take_landed_in`), texture hash (five reads: lockless, partial, through the copy, in place, unlocked; `Staging::count_hashed`, texture.rs 1636), texture write-watch read (`Staging::count_watched`, 1647, judged by a hash the count keeps itself in the new `Last::counted`, never set with the count off).

Known flag plumbing: `copy` is now `copy_as(.., Known)`; `take_now` passes `Known::from(known)`, `take_landed_in` passes `Known::Yes`, the whole-range fallback in `update_free` passes `Known::Whole`, plain `copy` is `Known::Unknown`. `known` is what the code already had (`stale_runs`: the page was taken before, including taken as part of an earlier whole-range take, which the memo and slots count as taken).

### What the code cannot distinguish (and so does not claim)

1. Whether a `changed` or `first` byte is read by any consumer. The GPU's reads of a copy are not tracked per byte, and the refresh is called for ranges lists declared. So "required" here means required for the copy to be current, NOT needed by a shader this frame. There is no "never needed by any consumer" bucket because the code cannot make that distinction; it is the gap between this proportion and the true required share.
2. Why an `unchanged` byte was read: the title wrote the same value, the journal is 64 KiB coarse while the bucket is 4 KiB (the likely bulk), or the range was asked about and never written. The journal's reason is not carried to the compare.
3. Which consumer asked for the refresh of a range.
4. For `differed`: first fill versus change (the whole-range fallback and the merge's copies carry no known flag; adding one would need the `copied` lock in the count arm).
5. For the write-watched texture path: `first` is "nothing asked before", `unjudged` is "read before by another path, so no baseline", and a texture's judged `changed` is hash-different against the count's own last hash, which only that path updates.
6. `echo` versus a title write of the same value: both are equal bytes, labelled by the noted landing.

### Write-watch rounding fallback (not fixed, exposed)

`whole-range fallback reads W of which unchanged V` totals the reads `update_free` makes when the write watch has no answer for a copy and all of it is copied (the 64 KiB rounding failure past an allocation's end, watch.rs near 718, is one way to land there; the cause is not attributed, any journal `None` lands here). `V/W` is how much of that waste was unchanged. It is also inside the buckets. `NOT REACHED` means no copy was taken whole in the interval. Nothing was changed in watch.rs.

### Must-fail (each single-change revert failed a named test)

| plant | failed |
|---|---|
| B1 first judged by the compare | 5 (table, card per 4K, copy first/changed, take_now flag, line) |
| B2 changed labelled differed | 4 |
| B3 differed folded into changed | 2 (table, copy_without_the_known_flag) |
| B4 echo and changed swapped (landing) | `..landing_compare_judges_echo_and_changed` |
| B5 copy compare never says same (unchanged) | 5 |
| B6 mapped-card copy compared like any (unjudged) | `..a_copy_in_mapped_card_memory_is_unjudged` |
| B7 pre-image not kept aside | 5 |
| B8 card compare judgements dropped (sum) | `..card_compare_judges_per_4k` (sum assert) |
| B9 card chunk gets one answer (not per 4 KiB) | same |
| B10 watched bytes counts the whole range | 8 (incl. buckets = census bytes, outcome part, copy, card, landing) |
| B11 zero for an unreached bucket printed as real | 2 (outcome part, line) |
| B12 judging runs without the per-kind count | `..off_judges_nothing` |
| B13 `take_now` drops the known flag | `..take_now_carries_the_known_flag` |
| B14 unclassified remainder not printed | `..the_outcome_part_shows_the_remainder_and_no_observation` |
| B15 texture in-place hash site removed | `..the_texture_sites_are_still_wired` (a PIN, see below) |
| W1 fallback site passes no tag | `..the_whole_range_fallback_is_totalled_apart` |
| W2 every copy totalled as fallback | 2 |
| W3 fallback bytes leave the buckets | 1 |

Sum test: `Rig::buckets` asserts, after every driven step, that the buckets equal the census's refresh bytes for the same reads (so the sum test is not tautological: the total comes from `record`, the buckets from the judging sites). A plain unit test also checks the printed identity `classified + unclassified = refresh total` and that a nonzero remainder is shown.

Zero-vs-no-observation: each bucket knows the judging sites that can fill it (`Bucket::paths`); a zero prints `NOT REACHED (no site that fills it ran)` if none of them judged anything in the interval, else `none among N judgements at its sites`. The whole line says `[no site judged a read: NOT OBSERVED]` when nothing judged. Positive controls run in the default count configuration (census on, per-kind count on, nothing else), not only under `cfg(test)`: the tests set exactly those two switches through the same `on()`/`class_on()` the production path reads.

## Reachability (the standard, applied to this work)

| mechanism | site | reached in the default count config? | evidence |
|---|---|---|---|
| copy compare | `copy_now` -> `copy_judged` | yes for any plain copy (no card compare, not home/mapped/upcheck) | driven by `refreshclass_copy_*`, `take_now_carries_the_known_flag` |
| card compare | `take_now` card branch | only with a card side sending changes only (`changes_only`, `send_changed`, or `ub_left` with `UNIFIED_KEEP_STORES`) | driven by `..card_compare_judges_per_4k`; the line prints `NOT REACHED` if the road run never takes it |
| landing compare | `take_landed_in` | needs `land_echo` (default on), a card side, a landing noted, `!upcheck` | driven by `..landing_compare..`; same NOT REACHED rule |
| whole-range tag | `update_free` fallback | when the journal answers None | driven by `..whole_range_fallback..` |
| texture hash sites (5), write-watched read | `texture.rs` | NOT DRIVEN by a test: staging a texture needs a device texture. Pure decision functions are tested (`texture_bucket`, `watched_bucket`), and a pin test fails if a call is removed, but that pin proves presence, not execution. The run's `[judgements: ... texture hash N, texture write-watch read N]` is the observation, and a zero there is `NOT REACHED` for those buckets' texture paths | pin: `refreshclass_the_texture_sites_are_still_wired` |

Not checked: a release build, any run with the game (none allowed), the effect of the judging on ms per frame.

## Cost and distortions of the count (read before comparing ms)

- With both switches on, `copy_judged` keeps the copy's bytes aside (a thread-local buffer, at most 4 MiB, reused) and compares 4 KiB at a time after the read: roughly one extra memcpy and one memcmp over the refresh bytes (tens of MB a frame in the road run). A write-watched texture read is hashed once more with the existing digest. Expect the prep time to be higher than in a run without `VICTORY_READER_CLASS`. Read ms per frame from a run without the per-kind count; read the proportions from this one.
- A copy read longer than 4 MiB counts as several reads in the census in this configuration (strips of 4 MiB), so `reads a frame` can be slightly higher than without the judging. Bytes are unaffected.
- OFF (census or per-kind count off): the old path. New cost on the hot path is the switch looks (`classify_on()`, two `OnceLock` loads) at copy, take, landing and texture hash sites, and one `on()` look at the end of each stale-page lookup. No lock, allocation or kernel call is added when off.

## What MAX reads at the shop

Settings (as the road run used them, plus nothing new): `VICTORY_READ_CENSUS=1`, `VICTORY_READER_CLASS=1` (and `VICTORY_BLOCK_COUNT=1` if the block count is wanted; not needed here). Remember the launcher reads the settings file only when `MANGROVE_SETTINGS_FILE` is defined in the launch environment.
Log: `victory_gpu::host` at info. Line: `read census per frame (VICTORY_READ_CENSUS=1) ...`.
Read in this order: (1) `refresh total` and `classified + unclassified` (they must add up; a large `unclassified` means texture fills or retried reads dominate and the proportions are not trustworthy); (2) `first` + `changed` as the required share, `unchanged` + `echo` as the redundant share, `differed` and `unjudged` as undecided, with the caveat that required means required for the copy to be current; (3) `whole-range fallback reads W of which unchanged V`; (4) `[judgements: ...]` to see which sites ran (a `NOT REACHED` there is the explicit no observation, not zero events); (5) the stale-page part at the end of the line, `pages examined of in the ranges`, for what stopping at the first stale page saves.
Do not extrapolate the sub-path counters (REFRESH_FROM_WRITERS about 110 KB a frame, the title-wrote compare 37.5 KB a frame) to the 68.95 MB; this count is separate and covers the whole refresh kind.
