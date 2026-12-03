# REFRESH-WHY-1: why an unchanged refresh byte was read

Worktree `build-count-batch`, branch `max/count-batch`, base for the gate 92670e84d, started from 762dbbb5c.
Count only, off by default, no game run, no push, no merge. Every cargo went through `tools\lock.cmd` (owner REFRESH-WHY), one at a time, each after checking that no game ran and no GAME-LOCK / BUILD-HOLD existed; C: stayed above 38 GB.

## Commits

| change | SHA | subject |
|---|---|---|
| 1 | `08b35f3eb` | refresh: say why each unchanged refresh read was made (4 KiB mark, 64 KiB mark only with a sibling changed or not, range edge, plain copy, whole-range fallback, texture reasons), summing to the unchanged figure, and what 4 KiB write tracking would still read |

Gate on the final head, quoted:

```
- 10:47 CHECK build-count-batch 08b35f3eb vs base 92670e84d: hostpoolcount 36/0; injector_admission 8/0; unified_back 6/0; keep_left 0/0 (NO TESTS RAN); shadow 142/0; inplace 15/0; menu 150/1 (1 known); replan 23/0; lock 174/0; ladder 13/0; smoke 336/0; firstread 0/0 (NO TESTS RAN); foxcopyup 4/0; cpuonly_count 0/0 (NO TESTS RAN); heap_probe 0/0 (NO TESTS RAN); blockcount 63/0; readcensus 14/0; memclass 7/0; lowroom 0/0 (NO TESTS RAN); refreshclass 31/0; NO NEW FAILURES; log check-logs\20261203-104457-build-count-batch.log
```

The five NO TESTS RAN groups are modules this branch does not have (no observation, not passes). The menu failure is the known base failure (no environment variable was added).
A first full run at 10:44 (log `check-logs\20261203-104029-build-count-batch.log`) had one smoke failure, `modules::xmem::tests::copy_page_mappings_lets_a_title_map_run_between_ranges` (victory-hle, a timing assert: "behind one range, 308 ms"), and therefore only 246 smoke tests (cargo stopped before loader/pe). This commit touches no file of victory-hle/loader/pe (`git diff --stat 762dbbb5c HEAD` on those crates is empty). The group alone then passed 336/0 (`check-logs\20261203-104444-build-count-batch.log`), and the full re-run above is clean. Recorded as a timing flake under load, not fixed here.
`tools/check-groups.json`: the `refreshclass` group now also selects on `watch.rs` and `epochs.rs` (its new tests live there too); filter unchanged.

Release exe at the final head (tree clean, built 10:48 through the lock, `cargo build --release -p victory`):
`W\build-count-batch\target\release\victory.exe`, 15,344,128 B, SHA256 `37B3DBCD58956DF49BB5CF7B80232A7DEFE0DEE801A345D898F68B9B5DD8A7BC`. Make a fresh byte copy for the run.

## Investigation: what unit each structure uses (file:line at 08b35f3eb)

The belief "the journal marks 64 KiB, the judging is 4 KiB" is HALF right. The journal's page and the copy's bookkeeping are 64 KiB, but the journal also keeps 4 KiB parts and the refresh already reads only the written 4 KiB parts wherever those exist.

| structure | unit | where |
|---|---|---|
| `watch::PAGE`, "the unit tracked and copied" | 64 KiB | watch.rs:33-36 (`KERNEL_PAGE` 4096 at :38, `PARTS` = 16 at :41) |
| kernel answer (`GetWriteWatch`) | 4 KiB, folded into (64 KiB page, 16-bit part mask) | watch.rs:789 call, :826 fold |
| `Journal.written` | 64 KiB page -> last asking | watch.rs:536 |
| `Journal.parts` | per 64 KiB page, 16 x 4 KiB askings, kept only where known (`VICTORY_PAGE_PARTS`, default on, watch.rs:52) | watch.rs:540; `note` :60-73: a WHOLE note REMOVES the page's parts entry (:63); a page's first part note seeds all 16 parts with the page's previous mark (:66) |
| `parts_since` | 4 KiB mask; a page with no entry answers WHOLE (all 16) | watch.rs:86-91 |
| guard answer (view memory, not write-watched) | 64 KiB block, always WHOLE | watch.rs:2079 (`BLOCK = PAGE`, :2281) |
| our own writes (`wrote`) | WHOLE unless live switch `wrote_parts` (`VICTORY_WROTE_PARTS`, default 0, perf.rs:1559) | watch.rs:1868 / :1891 |
| owner-told writes (`owner_wrote`, memory we own) | exact 4 KiB parts | watch.rs:508 |
| `EPOCHS` table (`written_epochs`, default 0, perf.rs:1578) | a page's whole number AND 16 part numbers kept apart; `parts_since` uses max of both | epochs.rs:163 (note), :186 (parts_since) |
| `CopiedState.pages` (when the copy took each page) | 64 KiB | shadow.rs:29, `use crate::watch::PAGE` :26 |
| `stale_runs` (what a refresh takes) | 64 KiB pages; a page the range holds only in part is never noted as taken | shadow.rs:117, partial test :165 |
| `by_parts` (cut of taken-again runs) | 4 KiB: a page taken before and written since is cut to the parts `parts_written` names; never-taken pages are read whole | shadow.rs:5575 (all-WHOLE early return :5577), called from `copy_stale` at shadow.rs:8278-8288 |
| judging (`copy_judged`, card compare, landing compare) | 4 KiB | shadow.rs:8611, :8520, :8414 |

> CORRECTION 2026-12-03 11:38 (REFRESH-WHO): the row above says `wrote_parts` defaults to 0. That is the exe's own default only. The release launcher sets `VICTORY_WROTE_PARTS=1` (release_defaults.rs:85), and run 20261203-110231's env.txt and log both show `wrote_parts=1`. So in that run our own writes were already marked by 4 KiB; the 29.4 MB a frame read under 64 KiB-only marks does not come from `wrote_parts` being off, and the last paragraph's "a cheap A/B" with `VICTORY_WROTE_PARTS=1` is not a fix for it. REFRESH-WHO-1.md shows which source made those marks.

So the FINEST write signal per page is the 4 KiB part mask, where the page has one. It is real 4 KiB for kernel-watched memory (with page parts on) and for owner-told memory. It is only 64 KiB for: guarded view memory, our own writes with `wrote_parts` off, any page whose last note was WHOLE, and (map journal only) parts that inherited the seed of an earlier whole mark.
Was it available at the compare? No. `copy_judged` / `take_now` / `take_landed_in` got only `Known` (taken before, yes/no/unknown). The parts are known in `copy_stale` (one journal read in `parts_written`), and the taking runs on other threads (`take_all`, wide path shadow.rs:8305). It had to be carried, and now is (below).

Consequence for the decision: on kernel-watched memory the refresh ALREADY tracks at 4 KiB. Unchanged bytes under a 4 KiB mark are not a granularity problem: the title (or a write we noted by part) wrote those 4 KiB and the value stayed the same, or the mark is a seed blur. Finer tracking can only help where the mark is 64 KiB alone.

## How the reason is carried

- `copy_stale` (count arm only: `VICTORY_READ_CENSUS=1` + `VICTORY_READER_CLASS=1`) calls `watch::parts_written_marked` INSTEAD of `parts_written` (watch.rs:112): the same parts (a test proves equality over 4000 random notes, map and table) plus, per page, the parts whose 4 KiB mark is their own. Map: an entry exists -> its bits; no entry -> none. Table: a part's own number > taken. Same single look at the journal: no lock added.
- It builds `refreshclass::Marks` (copy span, asked range, (page, own-4KiB mask) for the pages taken again), refreshclass.rs:369, and passes it to `take_all`, which enters it (a thread-local pointer with a guard, no allocation) on the calling thread and on every wide-path worker for the duration of its part.
- At the compare, `refreshclass::judge` (refreshclass.rs:518) takes the 4 KiB of one 64 KiB page together; for an unchanged 4 KiB, `Known::why` (refreshclass.rs:240) asks `mark_at` for the mark under it. The landing compare does the same for echoes (shadow.rs:8414). Texture sites pass their own reason (texture.rs:1425 watched read, :1474 guard / no guard).

## Sub-buckets of `unchanged` (they sum exactly to `unchanged`; `Rig::buckets` asserts it after every driven step)

| sub-bucket (line text) | precise definition | decided at |
|---|---|---|
| `4 KiB mark, the title wrote the same value` | Known::Yes read; the 4 KiB lies in a page wholly inside the range; its part carries its own 4 KiB mark (map: page has a parts entry and the bit; table: the part's own number) after the copy's take; bytes equal. "Written same value" as far as the finest signal can tell (see blur below) | `Marks::at` -> `Mark::Part` |
| `64 KiB mark only, a sibling 4 KiB changed (proxy: coarse)` | Known::Yes; the page has no 4 KiB mark for this part (page marked whole); another 4 KiB of the SAME 64 KiB page, in the SAME judged read, changed. PROXY: no 4 KiB signal exists for that page | `Mark::Page` + `judge`'s per-page `changed` |
| `64 KiB mark only, nothing in the 64 KiB changed (proxy)` | as above, and no 4 KiB of the page in that judged read changed (a whole-page write of the same values, or a mark with no change under it). PROXY | same |
| `range edge page (held in part, never noted taken)` | Known::Yes; the 64 KiB page lies partly outside the asked range, by the exact test `stale_runs` uses to leave it un-noted (shadow.rs:165). Its mark stands for the next refresh that holds it, so an unchanged read there may be a re-read (or a same-value write). Takes precedence over the mark kind | `Marks::at` -> `Mark::Edge` |
| `plain copy, no journal asked` | `Known::Unknown`: `Shadow::copy` (carded copies refreshed over another's write, shadow.rs:2452; `resend_ahead`, :7576) | `Known::why` |
| `whole-range fallback, no journal answer` | `Known::Whole`: `update_free` copied the whole range because the journal had no answer (shadow.rs:8198) | `Known::why` |
| `texture, a write marked in it` | texture read whole because the journal (write-watched texture) or the view guard saw a write in it; hash equal | texture.rs:1425 / :1474 |
| `texture, its signal said unwritten (hash turn, hot, exact)` | a signal existed and said unwritten, the texture was read anyway (every 8th frame turn, hot texture, exact ask); hash equal | same |
| `texture, no write signal` | no guard / guard off / a read-once texture: hashed with no write signal; hash equal | same |
| `unattributed` | judged unchanged where no reason was carried (a Known::Yes read with no `Marks` entered, a page not among the marks). Expected zero in a run; a non-zero value means a path I did not wire | `Mark::None` |

`echo` is split by mark only: `[echo by mark: 4 KiB mark | 64 KiB mark only | range edge page | unattributed]`, summing to `echo`.

Derived figure, printed inside the same bracket: `4 KiB write tracking would still read X of the refresh total T (it saves at most Y, the unchanged reads under a 64 KiB mark alone, Z of them beside a changed 4 KiB ...)`, with Y = both `64 KiB mark only` sub-buckets and X = T - Y. Because those pages have NO 4 KiB signal, Y is a PROXY upper bound: true 4 KiB tracking there would still read any 4 KiB the title wrote with the same value. Z (sibling changed) is the likelier coarse share. Reads under 4 KiB marks are already taken by the 4 KiB, so finer journal tracking cannot save them; the texture reasons are whole-texture reads, a separate granularity this figure does not cover.

## What it cannot distinguish (and so does not claim)

1. In the map journal (the default, `written_epochs` 0), a page's first 4 KiB note seeds all 16 parts with the page's previous mark (watch.rs:66). If that earlier mark was a coarse whole-page mark made after the copy's take, the seeded parts are read and counted as `4 KiB mark` though they are coarse. The table keeps the two apart; the map does not. Pinned in `refreshclass_why_the_count_sees_the_same_parts_and_which_are_4k` (the "blur" case). Size of the blur: not measurable from the map (I_Lim: it does not keep the seed).
2. For pages with only a 64 KiB mark: coarse versus same-value whole-page write. Proxy only (sibling changed / not), and "sibling" is limited to the same judged read: a page split across two reads (landing-noted 4 KiB runs in the middle, a 4 MiB strip of a read that starts mid-page) is judged per piece.
3. `range edge page`: whether this read is the first read after the mark (same value) or a repeat because the page is never noted as taken. Both are in the one sub-bucket.
4. Never-taken edge pages are read as `first` at every refresh of a range not covered by the light-refresh memo slots (`taken` stays 0); that waste is in `first`, not here.
5. Texture reasons are not judged per 4 KiB; a texture is one judgement.
6. Which title or own write made a mark (title store, landing copy-back, our own write) is not recorded in the journal.

## Must-fail (each single-change plant failed the named tests; tree restored after each and checked clean)

Script: one replacement, `cargo test -p victory-gpu --lib refreshclass -- --test-threads=1` through the lock, `git checkout` of the file.

| plant | failed |
|---|---|
| W1 sibling flag taken per 4 KiB | 4: `..why_judge_takes_a_page_together`, `..why_a_64k_mark_and_a_4k_mark_through_the_refresh`, `..why_the_card_compare_carries_the_reasons`, `..why_the_marks_reach_the_wide_take` |
| W2 a part's own mark not told from the page's | 5: `..why_judge_takes_a_page_together`, `..why_the_mark_under_a_byte`, `..why_a_64k_mark_and_a_4k_mark..`, `..why_the_card_compare..`, `..why_the_echo_by_mark` |
| W3 `copy_stale` passes no reasons to the take | 5: `..64k_mark_and_a_4k_mark..`, `..a_page_held_in_part_is_an_edge`, `..card_compare..`, `..echo_by_mark`, `..marks_reach_the_wide_take` |
| W4 the wide take does not enter the reasons | 1: `..why_the_marks_reach_the_wide_take` |
| W5 no edge test | 2: `..why_the_mark_under_a_byte`, `..why_a_page_held_in_part_is_an_edge` |
| W6 a page marked whole said to have 4 KiB marks (map) | 5: `..64k_mark_and_a_4k_mark..`, `..card_compare..`, `..echo_by_mark`, `..marks_reach_the_wide_take`, `watch::parts_tests::..why_the_count_sees_the_same_parts_and_which_are_4k` |
| W7 unchanged reasons not counted (sum) | 14 (every driven step's `Rig::buckets` sum assert, plus the unit tests) |
| W8 the echo carries no mark | 1: `..why_the_echo_by_mark` |
| W9 tracking figure leaves out the quiet proxy | 1: `..why_the_line_after_unchanged` |
| W10 a zero reason printed bare | 1: `..why_the_line_after_unchanged` |
| W11 reasons made with the count off | 1: `..why_off_makes_no_reasons_and_takes_the_same` |
| W12 unchanged runs join across reasons | 3: `..why_judge_takes_a_page_together`, `..why_runs_split_by_reason`, `..why_the_marks_reach_the_wide_take` |
| W13 journal reasons' NOT REACHED keyed to the copy site, not a journal asking | 1: `..why_the_line_after_unchanged` |
| W14 table: whole number taken for a 4 KiB mark | 1: `watch::parts_tests::..why_the_count_sees_the_same_parts_and_which_are_4k` |

Not covered by a must-fail: the 4 MiB strip ending on a 64 KiB line (needs an unaligned read over 4 MiB); the texture reasons (no device texture in tests; the pin test still counts the 5 + 1 texture sites, and the compiler forces every site to pass a reason, but which reason is not executed).

The distinguishing cases asked for (driven through `update_free` -> `copy_stale` -> `take_all` -> the copy compare, over owned memory so the journal is the only source of marks):
- one 64 KiB page, one 4 KiB written with a new value, page marked WHOLE: buckets `[first 0, changed 4 KiB, differed 0, echo 0, unchanged 60 KiB, unjudged 0]`, all 60 KiB in `64 KiB mark only, a sibling changed`;
- the same with the 4 KiB's own mark: 4 KiB read in all, 1 changed, nothing else read;
- a 4 KiB marked by its own mark, written with the same value: `4 KiB mark, the title wrote the same value`, not the coarse proxy;
- a page marked whole with no change: all 64 KiB `nothing in the 64 KiB changed`.
The card compare and a 2 MiB wide-path read give the same answers; the echo test gives one echo under each mark kind.

## Reachability

| mechanism | site | reached in the default count config? | evidence |
|---|---|---|---|
| journal reasons (4 KiB, 64 KiB x2, edge) | `copy_stale` -> `take_all` (both paths) -> copy compare / card compare / landing | yes, any refresh that asked the journal (write-watched or guarded memory, owned memory) | driven: `..64k_mark_and_a_4k_mark..`, `..card_compare..`, `..echo_by_mark`, `..edge`, `..wide_take`. NOT REACHED on the line = no refresh asked the journal with the count on |
| ring book path | `copy_stale` from `update_free`'s ring-book branch | only with `VICTORY_RING_BOOK` live (off by default) | same code, not driven separately |
| plain copy | `Shadow::copy` callers | when carded copies are refreshed over another's write or ranges ahead are resent | driven: `..copy_without_the_known_flag_is_differed` |
| fallback | `update_free` whole-range | when the journal answers None | driven: `..whole_range_fallback..` |
| texture reasons | texture.rs refresh | NOT DRIVEN (device texture needed); the run's `[judgements: ... texture hash N, texture write-watch read N]` and the texture sub-bucket NOT REACHED rule are the observation | pin only |

## Cost

- No lock is added on or off. In the count arm `parts_written_marked` replaces `parts_written` (one journal read lock or none, exactly as before); there was nothing to measure for a lock.
- OFF (either switch off): per `copy_stale` one `classify_on()` look (two `OnceLock` loads); in `take_all` one `None` map and one integer compare per wide part; in the texture refresh one local bool and a two-bool match, and one more argument to the count functions (which return at once off). No allocation, no lock, no kernel call. The `refreshclass_why_off_makes_no_reasons_and_takes_the_same` test drives the same three refreshes on and off and asserts the same bytes and lengths taken and no reason made off.
- ON (count arm): one more Vec per `copy_stale` (one (page, mask) per page taken again); a thread-local read and a binary search per unchanged or echo 4 KiB; a 16-entry stack array per 64 KiB judged. Distortions against the REFRESH-PATH build: `unchanged (n judged)` counts runs, which now split by reason, so n is higher; a copy read longer than 4 MiB with an unaligned start ends its strips on 64 KiB lines (one more census read at most). Bytes unaffected. Read ms per frame from a run without `VICTORY_READER_CLASS`, as before.

## What MAX reads at the shop

Settings: `VICTORY_READ_CENSUS=1`, `VICTORY_READER_CLASS=1` (no new variable; the launcher reads the settings file only when `MANGROVE_SETTINGS_FILE` is defined). Exe: the release exe above (fresh byte copy).
Log: `victory_gpu::host` at info, the line starting `read census per frame (VICTORY_READ_CENSUS=1)`. Search `[unchanged by reason:`, `[echo by mark:` and `4 KiB write tracking would still read`.

Shape (right after the unchanged figure):
```
unchanged D (n judged) [unchanged by reason: 4 KiB mark, the title wrote the same value A (n judged) | 64 KiB mark only, a sibling 4 KiB changed (proxy: coarse) B (..) | 64 KiB mark only, nothing in the 64 KiB changed (proxy) C (..) | range edge page (held in part, never noted taken) E (..) | plain copy, no journal asked P (..) | whole-range fallback, no journal answer W (..) | texture, a write marked in it T1 (..) | texture, its signal said unwritten (hash turn, hot, exact) T2 (..) | texture, no write signal T3 (..) | unattributed U (..); the reasons sum to D; 4 KiB write tracking would still read X of the refresh total T (it saves at most B+C, ..., B of them beside a changed 4 KiB: a PROXY bound, ...)]
```
and after the echo figure `[echo by mark: 4 KiB mark a | 64 KiB mark only b | range edge page c | unattributed d]`. A zero prints `NOT REACHED (no site that fills it ran)` (for the journal reasons: no refresh asked the journal with the count on) or `none among N judgements at its sites`.

Read in this order: (1) `the reasons sum to` equals the unchanged figure, and `unattributed` is ~0 (else a path is unwired and the split is not trustworthy); (2) A versus B + C: A large = the title rewrites the same values at 4 KiB, finer journal tracking cannot remove it; B + C large = 64 KiB-only marks, an upper bound on what finer tracking could remove, with B the likelier part; (3) E = partial-page re-reads (a `stale_runs` bookkeeping matter, I_Lim, not granularity); (4) P, W, T1-T3 = not the journal's granularity at all; (5) `4 KiB write tracking would still read X of T`.
Where 64 KiB-only marks come from in this tree (to pick the fix if B + C is large): view memory's guards (64 KiB blocks: I_Lim, page protection is 4 KiB on this OS, cost unmeasured), our own writes with `wrote_parts` off (the live switch `VICTORY_WROTE_PARTS=1` already exists: a cheap A/B), whole kernel answers (all 16 written: genuinely whole).
