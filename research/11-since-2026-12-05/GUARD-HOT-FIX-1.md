# GUARD-HOT-FIX-1

Worktree `build-guard-hot`, branch `exp/guard-hot`, on 3bb330fd4 (base 4fce9302e, count
stage f62abb7f0). Module `crates/victory-gpu/src/watch/hot.rs` plus its call sites in
`watch.rs` and `shadow.rs`. Read first: `GUARD-HOT-REVIEW-1.md` (the independent review),
the `01:1x MAX: GUARD-HOT N=2 RUN = FAILED EXPERIMENT` board line, and run
`rel045-dev2-check\cause-b1-rev\bvh-runs\20261205-011226-mangrove-series-s-play\victory.log`.

Goal (the user's rule): **the guards must become faster, not more permissive.** Each asking
must still learn of every title write made since that consumer's previous take. "Report a
hot block written once per frame" is forbidden and was not built.

---

## 1. What the failed run actually cost (MEASURED, re-read from the log)

The board line named the copies. The log says the copies were not the biggest term:

`preparing split per frame` (victory.log:11480, 11533, 11571, steady ~5.6 fps, 6772 draws):

| stage | ms/frame |
|---|---|
| preparing | 157.6 - 171.2 |
| **card (`card_record`, 18.5 calls)** | **123.1 - 134.0** |
| copies (160.3 MB) | 19.9 - 23.9 |
| refresh_ask (all threads) | 17.4 - 22.4 |
| guards (all threads) | 15.6 - 20.7 |
| ask | 6.8 - 7.7 |
| faults (title threads, 556-587/frame) | 32.3 - 40.2 |

`ARCH1 SECTION per frame` (victory.log:11470, 11523, 11561):

| | this run (N=2) | level-3 baseline (run 001309) |
|---|---|---|
| prot vq | 14.4k - 16.9k calls / 351 - 371 ms | 3.6k / 79 ms |
| prot vp | 13.1k - 20.6k / 220 - 267 ms | 35.5k / 684 ms |
| vp_by hold_guard / drop_guard | 2870-3699 / 2797-3306 | 11221 / 8724 |
| vp_by hold_lease / drop_lease | 3754-4002 / 3852-4002 | 833 / 654 |

`guard hot` line (victory.log:11338-11547): guard_cycles 427-475, **blocks_written
206-225**, hot_blocks_now 976-996, **arms_skipped 4329-5921**, hot_cooled 1-22,
rechecks 7-29, hot_excluded 0.

Three things follow, and they change what the fix has to be:

1. **The dominant cost is `card_record`, not the memcpy.** 160 MB/frame of copied bytes
   only cost 19.9-23.9 ms of copy time (about 7 GB/s, normal). They cost 123-134 ms on the
   card side, because `Shadow::copy_now` calls `card_changed(whole range)` for every byte
   it copies, and every one of those bytes becomes an upload command to record. Cutting the
   *bytes sent* is worth about five times what cutting the *bytes copied* is.
2. **The bypass did what it promised on the arbiter and it was not enough.** hold_guard +
   drop_guard fell from about 20k to about 6k VP a frame (the ~230 hot guard cycles the
   count run identified are gone), yet the frame got 3x slower. The guard cycles were never
   the expensive part in this configuration; the bytes they caused were.
3. **The hot set is bigger than the written set.** 976-996 blocks are hot; only 206-225
   blocks a frame are observed written (and a bypassed block's writes are not observed at
   all, so this is the non-hot population). arms_skipped ~5000/frame over ~6 askings =
   about 980 block-reports an asking, i.e. **about 63 MB reported written per asking**,
   ~320 MB/frame of reports, of which ~160 MB became copies. And rechecks 7-29 against
   hot_cooled 1-22 says roughly half the re-checked blocks were not written at all in their
   re-check frame: a substantial part of the 980 is stale-hot (see P2-5, fixed here).

## 2. Route chosen, and the reachability evidence the brief asks for

### (a) Kernel write-watch with reset at each asking: NOT REACHABLE. 0 of the hot bytes are in write-watched regions.

Evidence (CODE, checked in this worktree, not from the graph alone):

- `GetWriteWatch` answers only for memory whose **allocation** carried `MEM_WRITE_WATCH`
  (`kernel_written_in`, watch.rs:711-751, returns `None` when the call fails).
- A block can only become hot by being guarded: `hot::written` is called from `on_write`
  only when `PROTECTED.any(block, block+1)` (watch.rs:8352-8354) and from `guard_open`
  (watch.rs:3789), and `PROTECTED` is set only by the guard's own arm (`arm_run`,
  watch.rs:5385, `protect_here`).
- `guard()` runs only on view memory: `if !known && !is_view(start, end) { return None; }`
  (watch.rs:4971-4973), and `is_view` answers on `info.Type == MEM_MAPPED`
  (watch.rs:5302-5336). The module comment says it outright: "the guards act on views only"
  (watch.rs:806).
- The title's streamed memory is `MEM_MAPPED` because it is a section view mapped into a
  placeholder (`MapViewOfFile3` / `MEM_REPLACE_PLACEHOLDER`, `xmem.rs:184-213`), and
  `xmem.rs:207-212` states the rule the code follows: `MEM_WRITE_WATCH` is added only when
  `kind & MEM_RESERVE_PLACEHOLDER == 0`, because "placeholders cannot be watched (their
  physical-page views are copied whole)".
- The only title memory that IS write-watched is (i) a non-placeholder `XMemVirtualAlloc`
  (`xmem.rs:211`), which is `MEM_PRIVATE`, for which `is_view` is false, which `guard()`
  therefore refuses, and which can never be hot; and (ii) a `VICTORY_LOW_PRIVATE_WATCH` run
  (`watch/lowprivate.rs:1-10`: the reservation "shows each mapping call through a
  write-watched private allocation of its own"), which carries no guards at all
  (watch.rs:806: "The private runs of `VICTORY_LOW_PRIVATE_WATCH` carry no guards").
- `VICTORY_LOW_PRIVATE_WATCH` is off (PROJECT.md: "judged, do not re-run ... asking
  3.7 ms/frame"), and it is not in run 011226's `env.txt`.

So the two are mutually exclusive in every configuration: **route (a) is reachable only
where hot blocks cannot exist, and hot blocks exist only where route (a) is unreachable.**
Classification: the unavailability of `GetWriteWatch` on a section view is **H_Lim** (an OS
allocation-flag constraint, and measured here as the kernel's refusal that the `refused`
fast path exists to avoid). That the title's streamed pages are section views rather than
private allocations is **I_Lim** of the memory representation: `VICTORY_LOW_PRIVATE_WATCH`
is exactly that alternative, it makes the range write-watched, and it was measured at
3.7 ms/frame of askings and parked for cost. It is parked for cost, not impossible. Under
it, a per-asking `GetWriteWatch` with reset over 63 MB at the module's own measured 14 us/MB
would be about 0.9 ms an asking, ~5 ms/frame, which is cheaper than the guard cycles it
would replace. That is the follow-up worth a bounded prototype, not this commit.

### (b)/(c) Route built: report every asking (unchanged, exact), and take only the 4 KiB parts that differ

`VICTORY_GUARD_HOT_PARTS=1` (new, default 0). The report is untouched: a bypassed block is
still reported written at every asking, so no consumer can miss a write between two
askings. What changes is what a copy DOES with the report: for the bytes of a run that lie
in bypassed blocks, the copy reads title memory once, compares it 4 KiB part by part with
what the copy already holds, and takes only the parts that differ. A part that is alike is
a part the copy already holds byte for byte, so it is not re-read, not written over itself,
and **not sent to the card**.

This is not a new mechanism: it is `Shadow::take_landed_in`'s compare (`land_echo`,
shadow.rs:9148-9176) applied to a bypassed block's bytes instead of a landing's, and it is
the same idea as `Shadow::take_now`'s card path (`word_runs`, shadow.rs:5116), which is
already how the tree sends only changed dwords when `VICTORY_SEND_CHANGED` or
`unified_keep_stores` is on.

Why it is the right lever here: neither of those compare paths is active in the measured
configuration. `VICTORY_SEND_CHANGED` is unset in run 011226's env.txt and
`VICTORY_UNIFIED_KEEP_STORES=0`, so `take_now`'s filter (shadow.rs:9216-9225) fails and the
refresh falls to `Shadow::copy` -> `copy_now` -> `card_changed(whole range)`. That is
precisely how 160 MB of copies became 134 ms of `card_record`.

Reachability of the built path (CONDUCTOR rule: name the site, the switches, the defaults):

- Site: `Shadow::copy_stale` (shadow.rs:8947), reached from `Shadow::update_free_legacy`
  (shadow.rs:8851, 8865), reached from `Shadow::update_free` (shadow.rs:8583-8585),
  reached from `Shadow::update_around` <- `Shadow::update` (shadow.rs:8414, 8433).
- `update_free` returns `update_free_legacy(from, to)` immediately when
  `!crate::arch2::on()`. **`VICTORY_ARCH2` is off in the measured arm** (the review's
  "default (ARCH-2 off) arm", and run 011226's env.txt has no ARCH2 variable), so this is
  the path the run takes. With ARCH-2 on, `update_free` diverts shared blocks to
  `update_backing` and only the unshared ranges reach `update_free_legacy`; the bypass
  already excludes ARCH-2 backing/parts/whole-cooldown blocks (`hot_excluded`), so the two
  do not overlap.
- The split: `split_bypassed` (shadow.rs, beside `by_parts`), called from `copy_stale`
  between `by_parts` and `take_all`. It asks `watch::bypassed_spans` ->
  `hot::bypassed_spans`, which returns empty after one relaxed load unless
  `VICTORY_GUARD_HOT >= 2` AND `VICTORY_GUARD_HOT_PARTS=1`.
- The compare: `Shadow::take_compared` (shadow.rs, after `take_landed_in`). Differing parts
  are taken by the ordinary `Shadow::take`, so the card side, the lazy-ahead skip, the
  `wcnoback` and `memclass` notes and the ARCH-2 epoch staging all behave as they do today
  for those bytes; alike parts reach none of them, which is the point.
- Do the title's regions qualify? Yes: the bypassed blocks are the guarded 64 KiB blocks of
  the title's mapped views, and the copy's CPU side (`Shadow.data`) holds exactly the bytes
  the last take put there, which is what the compare needs. The compare is skipped for a
  run the copy never held (`known == false`): there is nothing to compare with and
  everything differs.

### Also fixed, same commit series (P1-1, P2-5, P2-6)

`watch::BYPASSING`, one lock-free bit per bypassed block, set and cleared under the hot
table's lock in `hot::set_bypassing` / `hot::unhot` and nowhere else. It says what
`PROTECTED` says of an armed block minus the protection: *this is guarded view memory the
watch tracks by reporting it written*. It never stands in for `PROTECTED` where the
protection itself is what matters (`lease_block_guarded`, `crate::prot`), which is why
`guarded()` and `guarded_any()` are unchanged and the copy's question gets its own
`guarded_or_bypassed()`.

- **P1-1** `guard()`'s `known` test (watch.rs:4962-4983) and `writes_with`'s `refused` test
  (watch.rs:1969-1985) both look at the bit. A bypassed first block no longer costs one
  `is_view` `VirtualQuery` walk of the page tables an asking (the guard's own comment:
  0.6 ms for the 174 MB heap), and a range with a bypassed block no longer costs one
  refused `GetWriteWatch` an asking. Counted, both sites, with their siblings.
- **P2-6** `Shadow`'s `watched` note (shadow.rs:8823) asks `watch::guarded_or_bypassed`, so
  an all-bypassed range stays `GUARDED` instead of falling to `1`: `asked_ahead`
  (shadow.rs:6712) stops asking the kernel ahead for memory it would refuse.
- **P2-5** `hot::forget(at, len)` from `title_memory_changed` (watch.rs:8278ff, the common
  hook of both `title_memory_remapped` at watch.rs:7976 and the unmapping path at
  watch.rs:8000): a block unmapped while bypassed loses its run and its bit, so
  `hot_blocks_now` stops leaking upwards and an address reused for new memory does not
  inherit "hot" and get bypassed before it has any frames of evidence. Counted
  `hot_forgotten`. This is a direct attack on cause 3 above (the stale-hot part of the 980).
- **P2-2 partially**: `sweep`'s cool and `guarded_again` now go through `unhot`, which
  clears the bit and the `bypassing` count together, so `bypassing` can no longer drift; and
  `bypassing_now` is printed (P2-7's cheap half). `decide`'s dead `excluded` argument and
  the mutex-per-reported-block cost (P2-7's expensive half) are NOT addressed here.

Not addressed, with labels:
- **P2-3** (`arch2_whole` not excluded): ARCH-2 only, off in the measured arm. I_Lim, small.
- **P2-4** (env read on first use inside the VEH): `VICTORY_GUARD_HOT_PARTS` adds one more
  `OnceLock`, read from `copy_stale`, never from the fault handler, so this change does not
  widen the problem. I_Lim, still open.
- **P2-7** (one global `HOT` mutex take per reported block, ~5000 a frame): I_Lim. The
  smallest real fix is one `decide_run(&blocks, frame)` per asking instead of one `decide`
  per block (6 lock takes a frame instead of 5000); it needs the decision loop in `guard()`
  restructured, which is a bigger diff than this brief should carry blind.

## 3. Commits

| sha | what |
|---|---|
| (A) | `hot: a lock-free bit for the blocks the bypass leaves writable` — `BYPASSING`, the two asking fast paths (P1-1), the copy's `watched` (P2-6), `hot::forget` on a mapping change (P2-5), `bypassing_now` in the line, counters. |
| (B) | `hot: take only the 4 KiB parts of a bypassed block that differ` — `VICTORY_GUARD_HOT_PARTS`, `hot::bypassed_spans`, `split_bypassed`, `Shadow::take_compared`/`take_compared_all`, part counters. |

Switches after this series:

| switch | values | default | live? |
|---|---|---|---|
| `VICTORY_GUARD_HOT` | 0 / 1 / N=2..64 | 0 | launch (read once) |
| `VICTORY_GUARD_HOT_RECHECK` | 2..1_000_000 | 64 | launch |
| `VICTORY_GUARD_HOT_PARTS` | 0 / 1 | 0 | launch |

`0` and `1` are byte-identical in behaviour to 3bb330fd4: no bit is ever set, `hot::bypassed`
and `hot::parts` return false after one relaxed load, `split_bypassed` moves the runs back
untouched and allocates nothing, and no new counter is incremented (both `note_view` and
`note_kernel` return at `!bypass()`). `N >= 2` with `PARTS=0` is 3bb330fd4 plus the P1-1 /
P2-5 / P2-6 fixes, which is the arm that isolates them.

## 4. Tests and must-fails

New, in `watch.rs`'s tests beside the existing five (all drive the real `guard` /
`writes` / `Shadow` on mapped views, under `hot::tests_api::serial`):

| test | what it pins | must-fail (revert) |
|---|---|---|
| `a_bypassed_block_is_known_on_the_askings_fast_paths` (e) | P1-1 + P2-6: `PROTECTED` clear, bit set, `guarded_or_bypassed` true, `guarded` and `lease_block_guarded` still false; one `writes()` gives `view_bypassed >= 1` with `view_asked == 0`, and `kernel_bypassed >= 1` with `kernel_asked == 0` | drop `bypassed_first` from `known` -> `view_bypassed` 0 and `view_asked` 1. Drop `bypassed_any` from `refused` -> `kernel_bypassed` 0 and `kernel_asked` 1 |
| `the_bypassed_bit_goes_when_the_bypass_does` (f) | the bit does not outlive the bypass: clear at the re-check arm, clear after the cool, `PROTECTED` answers the copy's question again | make `unhot` skip `set_bypassing(false)` -> the bit is still set at frame 614/615 |
| `a_mapping_change_forgets_a_bypassed_block` (g) | P2-5: `title_memory_remapped` drops the run and the bit and counts `hot_forgotten=1` | remove `hot::forget` from `title_memory_changed` -> the block stays hot and the line has no `hot_forgotten=1` |
| `a_write_between_two_askings_of_one_frame_reaches_a_compared_copy` (h) | **THE RULE.** With `PARTS=1`: a store into a bypassed (writable, no fault, nothing observed) block made between two askings of the SAME frame is reported written at the second asking AND is in the copy after it; only the 4 KiB part written is taken and sent; `parts_compared == parts_alike + parts_differ`, `parts_differ >= 4 KiB`, `parts_alike > 0`, `parts_runs > 0` | make `take_compared` treat every part as alike -> the store is not in the copy. Make `bypassed_spans` return empty -> `took` is the whole block and `parts_compared` is 0 (no observer) |
| `with_parts_off_a_bypassed_block_is_taken_whole_as_before` (i) | the control for (h): with `PARTS=0` the same sequence takes the whole 64 KiB and compares nothing | ignore the switch in `parts()` -> `took != SIZE` or `parts_compared != 0` |
| `bypassed_spans_names_the_bypassed_bytes_of_a_range` (j) | the span walk: two bypassed blocks with a cold one between give two spans, clipped to a range that starts and ends inside them, joined when they adjoin, empty with `PARTS=0` | drop the `& bits` from the span mask (a bug the first draft of `bypassed_spans` had, found by reading it against this test before it ever ran: every block of the range came back, cold ones included) |

Mutation results: (fill in after the run)

## 5. Check line

(quoted from `python -I tools/check.py build-guard-hot --base 4fce9302e`, filled in below)

## 6. Exe

(to be filled: `rel045-dev2-check\cause-b1-rev\play-coolfox\victory-guard-hot-<sha8>.exe`, sha256)

## 7. What the next run must read

One launch, the same lazy-3 config as run 011226, `VICTORY_GUARD_HOT=2
VICTORY_GUARD_HOT_RECHECK=64 VICTORY_GUARD_HOT_PARTS=1`, canary on
(`L0_PROMPT_CANARY=1`, `VICTORY_REFRESH_CHECK=1`), log filter must include
`victory_gpu::watch`. Three arms are separable in one exe if a second launch is affordable:
`PARTS=0` isolates P1-1/P2-5/P2-6, `PARTS=1` adds the compare.

Stop rules (unchanged from the review): any `VERFAST stale`, any B1 mismatch, any ARCH-2
canary divergence, `probe_miss[guard] > 0`. Added: `refresh_check` warning lines repeating
on the same address (a hot block is refreshed at every asking, so a systematic missed write
shows as a repeated difference, not as the one-off "arrived between the refresh and the
look").

Read, in this order:

1. **`card` / `card_record` ms in the `preparing split per frame` line.** This is the
   prize. 123-134 ms in run 011226. If it does not fall to roughly the baseline's, the
   compare is not reaching the sends and nothing else matters.
2. **`copies ... MB` in the frame line** (160.3 MB in run 011226, ~47 MB in the count run).
   With the compare it should land near the count run's, because only differing parts are
   taken.
3. **`parts_compared_MB` / `parts_alike_MB` / `parts_differ_MB` / `parts_ms`** on the guard
   hot line. `parts_differ_MB/frame` is the real write rate of the hot population; the ratio
   `alike / compared` is the redundancy the compare removes. `parts_ms` is the compare's own
   cost (it reads the bytes): if `parts_ms` per frame approaches what `card_record` saved,
   route (b) does not pay either and the answer is the representation change in section 2(a).
   `parts_compared_MB=0` with `arms_skipped` live means NO OBSERVER (the split never
   reached a copy), not "nothing differed".
4. **`view_known[protected,bypassed,guards]` and `kernel_refused[protected,bypassed]`.**
   `bypassed` > 0 is the P1-1 fix firing; each triple's siblings are its positive control.
5. **prot `vq` calls/ms** (14.4-16.9k / 351-371 ms in run 011226, 3.6k / 79 ms at level-3
   baseline). If `bypassed` is live and `vq` does not fall, the VQ rise was not P1-1's
   `is_view` but the lease hold/drop rise (hold_lease went 833 -> 4002 between the two runs)
   and belongs to the arbiter lane, not this one.
6. **`hot_blocks_now` against `blocks_written`, and `hot_forgotten`.** 976-996 against
   206-225 was the stale-hot suspicion; `hot_forgotten > 0` proves the remap path fires, and
   a smaller `hot_blocks_now` with the same picture is the P2-5 fix earning its keep.
7. **`hot_reported_MB/frame` and `hot_reported_KB/asking`** with `askings`: the demand the
   bypass puts on the copy side, per frame and per asking. `askings=0` makes the per-asking
   figure 0, which is NO OBSERVER, not a cheap asking.
8. `rechecks` against `hot_cooled`: the cool rate of the re-check sample. In run 011226 it
   was 1-22 cooled of 7-29 rechecked. A high cool rate means N=2 is admitting blocks that
   are not written every frame at all, and the cheapest remaining lever is a larger N, not a
   cheaper report.

## 8. What was not checked

- No game was launched and no exe was run: the numbers in section 1 are a re-read of run
  20261205-011226's log, not a new measurement. The claim that cutting sent bytes cuts
  `card_record` roughly in proportion is CODE + the run's own numbers, not a measurement of
  the compare arm.
- The compare's cost is measured by `parts_ms` but not yet measured in a game. It reads the
  bytes, so an upper bound is the whole hot population once per asking (~63 MB x ~6 askings
  = ~378 MB/frame of reads) if every bypassed block is compared at every asking; whether it
  is anything like that depends on how many of the ~5000 reports reach `copy_stale` with
  `known == true`, which is what `parts_compared_MB` will say.
- No independent review of this diff yet.
- P2-3, P2-4, P2-7 (the mutex), and the dead `excluded` argument of `decide` (P2-2) are
  still open, labelled in section 2.
