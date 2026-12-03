# REFRESH-CAUSE-1: why each refresh read was made, what each cause costs, and who owned memory the title wrote while held

Worktree `build-count-batch`, branch `max/count-batch`, base for the gate 92670e84d, started from 49d39ed2f (REFRESH-WHO).
Count only, no new environment variable, no game run, no push, no merge. Every cargo went through `tools\lock.cmd` (owner REFRESH-CAUSE), one at a time, each after checking that no game ran and no GAME-LOCK / BUILD-HOLD existed; C: stayed above 33 GB.

Switches (no new one):
- `VICTORY_READ_CENSUS=1` alone: each refresh read's CAUSE, its TIME, its last reader's state, the byte counters and the page-stability histograms (parts 1 and 3).
- `VICTORY_READ_CENSUS=1` + `VICTORY_READER_CLASS=1`: the same, plus the CAUSE x OUTCOME table (part 2) and the REFRESH-WHO by-source splits.
- `VICTORY_HOST_POOL_COUNT=1` (+ `VICTORY_RING_BOOK=check`, its default scope): the split of S1's write-while-held hits by what the ownership layer knew (part 4).
Off (census off, host-pool count off) = the old path: one look at a launch switch per site, no lock, no allocation, no kernel call (details under Cost).

Changed from REFRESH-WHO: the journal's sources (who made each note) are now kept with the census ALONE (`refreshclass::cause_on`, refreshclass.rs), not only with the judging, so the cause works without `VICTORY_READER_CLASS`. REFRESH-WHO's printed by-source splits still need the judging. Its "count off" tests now turn the census off (three tests changed accordingly).

## Commits

| part | SHA | subject |
|---|---|---|
| 1+2 | `e40f7ae62` | refresh: say why each refresh read was made (its cause ...) and what each cause costs, timed at the read with the read census alone, with each page's last reader finished or in flight, and by outcome with the judging |
| 3 | `d3a88c2ea` | refresh: count per frame the title's CPU writes the journal saw ..., texture conversion bytes and time ..., and how long pages ... stayed unwritten, with the read census alone |
| 4 | `ce2d6f27a` | refresh: split the host-pool count's write-while-held hits ... by what the ownership layer knew at the write ...; and count how long holding each told signal until retirement would have made the title wait |

Gate on the final head, quoted:

```
- 12:25 CHECK build-count-batch ce2d6f27a vs base 92670e84d: hostpoolcount 37/0; injector_admission 8/0; unified_back 6/0; keep_left 0/0 (NO TESTS RAN); shadow 155/0; inplace 15/0; menu 150/1 (1 known); replan 23/0; lock 176/0; ladder 13/0; smoke 336/0; firstread 0/0 (NO TESTS RAN); foxcopyup 4/0; cpuonly_count 0/0 (NO TESTS RAN); heap_probe 0/0 (NO TESTS RAN); blockcount 63/0; readcensus 14/0; memclass 7/0; lowroom 0/0 (NO TESTS RAN); refreshclass 59/0; NO NEW FAILURES; log check-logs\20261203-122150-build-count-batch.log
```

The five NO TESTS RAN groups are modules this branch does not have (no observation, not passes). The menu failure is the known base failure (no environment variable was added). The gate ran on the final head only: on the two earlier commits of the series the writer census pin (holdpages/tests.rs) would fail, because the test calls of `watch::writing` they add are listed in the last commit. `tools/check-groups.json`: the `refreshclass` group now also selects on refreshcause.rs, refreshcause/tests.rs and host.rs (filter unchanged).

Release exe at the final head (tree clean, built 12:26 through the lock, `cargo build --release -p victory`):
`W\build-count-batch\target\release\victory.exe`, 15,455,232 B, SHA256 `507495E776A165B264A9D237C57885607CF49809F0475A6E328221ABD811B844`. Make a fresh byte copy for each run.

## What MAX searches in the log

All on the `read census per frame (VICTORY_READ_CENSUS=1)` line (target `victory_gpu::host`, info):
1. `refresh reads by cause` (census alone): per cause `X MB N reads T ms (u us/read, v ms/MB; last reader done a MB, in flight b, none known c)`, then `all causes ... ms summed over threads, of it ... ms on the submitting thread; the frame line's copies C ms (textures D ms), outside the timed refresh reads on the submitting thread R ms (...); timer calls K a frame`.
2. `; byte counters per frame (MB):` (census alone): CPU writes (kernel / guards), bytes that differ (judging only), allocator reuse, alias remaps, owner changed, placed resources (made / made again over the same place), texture conversion (whole / partly mapped, bytes and ms), page stability of reads under a 64 KiB mark alone, and of texture reads.
3. `[by cause and outcome (MB a frame):` (census + class): one row per cause (`first, changed, differed, echo, unchanged, unjudged`), then `the causes sum to S = <column totals>`, which equal the outcome buckets printed before it.
And the host-pool count's own third line (count on): `host-pool count, S1 by what the ownership layer knew at the write (REFRESH-CAUSE): byte_hit{...} false_share{...}; signals told behind flights N; holding each told flight's signal until it retired would have made the title wait N times, X ms summed, the longest Y ms (told to retired)`.

A cause with no reads prints `NOT REACHED (no refresh read was timed)` when nothing was timed at all, `0.00 (none among N reads)` otherwise. The cause x outcome bracket prints `NOT REACHED (no judged refresh read)` with nothing judged.

## Part 1: the cause of each refresh read, and its time (census alone)

### The causes, by precedence (refreshcause.rs `cause_at` :624, `of_source` :86)

| # | cause (log name) | decided by | where |
|---|---|---|---|
| 1 | `first take (the copy never held it)` | `Known::No` | `cause_at`; the known flag from `stale_runs` (shadow.rs `copy_stale`) |
| 2 | `whole-range fallback (the journal had no answer)` | `Known::Whole` | `Shadow::update_free`'s fallback |
| 3 | `no journal asked (a copy with no write evidence: a merge over another copy's write, a resend ahead)` | `Known::Unknown` | `Shadow::copy` callers (`merge_under_writes`, `resend_ahead`) |
| 4 | `generation change since the take (...)` | the page's backing changed identity at or after the asking the copy took it under | `generation_since` :519, from the generation sites below |
| 5 | `range edge page (held in part, never noted taken)` | the page lies partly outside the asked range | `Marks::at` (refreshclass.rs) |
| 6 | `title CPU write, kernel write watch (4 KiB parts or all 16)` | the mark's source is the kernel's write watch (own 4 KiB mark, or a whole note of all 16) | journal source `KernelAll` |
| 7 | `title write, guard (a fault or a store beside the guard, 64 KiB)` | source `GuardTitle` / `GuardBeside` | REFRESH-WHO's guard sub-sources |
| 8 | `our own write (landing, our writes, our openings of a guard)` | sources `GuardOurs`, `WroteWhole`, `WroteAll`, `LandedAll`, `LandedElsewhere`; and every page the landing compare reads (noted landing pages) | `take_landed_in` forces it |
| 9 | `owner-told write` | source `OwnerAll` (owner's 4 KiB and whole notes) | `watch::owner_wrote` |
| 10 | `guard report with no title write seen (...)` | sources `GuardOther`, `GuardAgain`, `GuardFirst`, `GuardArming` | |
| 11 | `parts not kept (VICTORY_PAGE_PARTS=0: the journal answers whole)` | source `PartsOff` | |
| 12-14 | `texture, a write marked in it` / `its signal said unwritten (hash turn, hot, exact)` / `no write signal` | the texture refresh's own reason | texture.rs, `of_why` :113 |
| 15 | `unknown (no source kept, no marks entered, or a site with no cause)` | a `Known::Yes` read with no marks entered, a page not listed, or a source with nothing kept at its number | |

For a part with its own 4 KiB mark the part's own note's source is used (the store now keeps the last 8 part notes' numbers and sources per page, and the last whole note: `part_noted`, `whole_sources`, refreshclass.rs); otherwise the page's whole mark. The map journal's seeded parts (a 4 KiB note after a whole one gives the others the whole note's number) are therefore the whole note's source, which removes REFRESH-WHY's "blur" for the cause.

The user's candidate list, confirmed or refuted:
- title CPU write seen by the kernel write watch: CONFIRMED (cause 6).
- title write seen by a guard fault: CONFIRMED (cause 7; includes stores put beside the guard).
- our own write (landing, copy-back, merge): landing and our writes CONFIRMED (cause 8). A "merge" refresh is a `Shadow::copy` with no journal asking: cause 3, which is also the "explicit refresh request by a consumer path with no write evidence".
- owner-told write: CONFIRMED (cause 9).
- generation change (reuse/remap): CONFIRMED as its own cause (4), with precedence over every mark (a remap usually also opens the guard; the read is a reuse, not a change).
- "no parts entry so the journal answers WHOLE": REFUTED as a cause of its own (REFRESH-WHO, watch.rs:86-91): an entry is missing only after a whole note, a `written_epochs` move, or for a page never noted. What remains is `parts not kept` (11) and `unknown` (15).
- whole-range fallback, first take, unknown: CONFIRMED (2, 1, 15).

### Generation sites (the page's allocation generation), all in the count arm, watch.rs at the head

A generation change is kept per 64 KiB page as `(asking number at the change, kind, time)` in a map of disjoint page ranges (refreshcause.rs `GENERATIONS` :467, `generation_changed` :502). A copy taken under asking `t` sees a change stamped `>= t` as a new generation (a change at the very number may have come after its read).

| site | kind |
|---|---|
| `title_memory_allocated` (watch.rs, called by xmem.rs:255, :607 and lowprivate.rs:461 in victory-hle) | reuse |
| `title_memory_freed` (called by xmem.rs:654, :2722; with no length the allocation's end is asked of Windows, in the count arm only) | reuse |
| `title_memory_unmapping` (xmem.rs:434, :2219, :2568, lowprivate.rs:283) | alias |
| `title_memory_remapped` (xmem.rs:417, :445, :2257, :2408, lowprivate.rs:460) | alias |
| `title_memory_splitting` (xmem.rs:2566) | alias |
| `views_mapped` (a new view of a section's bytes; inplace.rs:484 from `title_memory_view`): every view of those bytes | alias |
| `watch::own` / `disown` (the journal that answers for the range changes: memory.rs:230, :430, :433) | owner changed |

Not a generation of the title page: a placed resource made again (resource.rs `create_placed`): the title memory under it is the same bytes; its new host copy is a first take. It is counted in part 3 as "made again over the same heap and offset". No site resets the journal for a range (`epochs_follow` only moves notes).

### The last reader (refreshcause.rs `READERS` :549, `declared_read` :553, `reader_of` :590)

Recorded: every list's refresh step (`Step::Refresh`) in the drain declares a read of `[address, address + len)` for the submission being prepared (host.rs:14394, the same point as the host-pool count's reader point). Per 64 KiB title page the last two declaring submissions are kept. At a refresh read under submission S, the last reader is the newest declaring submission < S; it is `done` when `host::submissions().1` (FINISHED: the newest submission all before which finished, stored by the relay's landing, a settle or a synchronous wait) has reached it, `in flight` otherwise, `none known` when none declared the page.

What it covers and does not:
- Covered: the host queue's submissions (one queue, one fence: `Host::queue` / `Host::fence`) that declared a read through a list's refresh step.
- NOT covered: reads the GPU makes of a copy without a refresh step (a copy read by a later submission that skipped its refresh as "nothing new" is still declared: the step is recorded before the skip; a copy reached only through descriptors with no refresh step is not); textures (their readers are not recorded: `none known`); CPU-side readers; other queues (the copy queue's relay fetch, the title's own queues); the per-copy distinction (the record is per title page, any copy holding it).
- "Done" is our bookkeeping's FINISHED, which lags the card's fence by the landing: `in flight` may include submissions the card has finished but we have not landed.

### Timing (refreshcause.rs `start` :246, `book` :255, `timed` :435)

Each refresh read is timed AT THE READ OF TITLE MEMORY: `host::copy_mapped` (host.rs:16201-16207) and `host::read_into` (host.rs:16307) when the thread has a cause tag set, and the texture's in-place hash (texture.rs). Tags are set where the copy reads (`Shadow::copy_now` cuts a read into runs of one cause, last reader state and stability, page by page; the card compare per 64 KiB chunk; the landing compare's noted runs; the texture refresh around its reads). Bytes are counted as the census counts them (`readcensus::watched_bytes`). Per cause: bytes, reads, ns summed over threads, and the ns of reads made on the submitting thread (the thread that last called `shadow::preparing`). `us/read` and `ms/MB` per cause separate the fixed per-read cost from the per-byte cost. With the judging on, the same reads are judged inside the same tag (no extra timing of the judge: only the title read is timed).

### What the frame line's `copies X ms` measures (and the reconciliation)

`copies` is `PREPARING[0]` (host.rs), microseconds a frame, summed from:
- `Batch::update` (host.rs:15580): each copy's whole refresh, `Shadow::update`, i.e. the journal asking or answer, `nothing_new`, `stale_runs`, the marks, the take and its reads, the landing compare, locks and waits inside;
- the deferred steps (host.rs:14481): title buffer copies, placed copies, fills inline;
- `fill` (host.rs:15994), `retain_changed` (:16069), the flush's `ask_ahead` (:16093);
- FANNED-OUT work counted as its WALL, not the threads' sum: the front flush (host.rs:15883-15890: the summed time of the refreshes and of the TEXTURE refreshes run in that fanout is taken out and the flush's wall put in), `refresh_ahead` (:15949) and the wide flush (:16137).
So `copies` is close to the submitting thread's wall time in copy work; work on helper threads appears only through the walls of the fanouts the submitting thread waited for. It includes texture refresh time whenever textures are refreshed inside the front flush.

The line prints, next to it: the sum of all causes' read time over all threads, the part on the submitting thread, and `outside the timed refresh reads on the submitting thread = copies - submitting thread's timed reads`: journal askings, lookups, locks, waits, buffer copies and fills, texture hashing and detiling in the front flush, and fanned-out walls. If reads run on several threads, the summed thread time can exceed `copies`; the 9.6 ms of run 20261203-111121 is the `copies` figure: the submitting thread's view (wall where fanned out).

### Why the frame line's `textures X ms` read 0.0 while 21.9 MB of textures moved

`textures` is `PREPARING[2]` / `[3]` (host.rs): `Staging::refresh_in` adds each texture refresh's time and bytes (texture.rs `refresh_in`), and movie planes add theirs (host.rs:14462). But when textures are refreshed inside the FRONT flush's fanout (host.rs Batch's front flush: the textures go first in that fanout), the front flush SUBTRACTS everything the textures added to `PREPARING[2]` (host.rs:15888) and adds the flush's whole wall to `copies` (:15890), while the bytes in `PREPARING[3]` stay. So the textures' MB is printed under `textures` and their time under `copies`: `textures 0.0 ms 21.9 MB` means the texture refreshes ran in the front flush and their time is inside `copies 9.57 ms`. Part 3's `texture conversion ... ms` and part 1's texture causes now give that time separately.

### Cost of the count (part 1)

- Timer: two clock reads per timed read; measured 48.1 ns per pair (`refreshcause::tests::refreshclass_cause_the_timer_cost`, 200,000 pairs, this PC). `timer calls K a frame` is printed: K/2 reads x ~48 ns is the clock's own cost. Each timed read also books: one census range lookup (`watched_bytes`, a shared read lock), five relaxed atomic adds, a thread-local read. Not measured per read; read the ms of a run without the census for the uncounted figure.
- Cause runs: `copy_now` cuts a read into runs of one tag, which adds copy calls where the cause changes inside a read (more, shorter `copy_mapped` calls); `runs` takes the readers' lock once per read and looks up the marks per 64 KiB page.
- Journal notes: one leaf lock (`WHOLE_BY`) per note (whole and now part notes) in the count arm, under the journal's write lock in the map; `copy_stale` takes it once per refresh, and the generations lock once per page taken again.
- Readers: one lock and a range insert per declared refresh step.

## Part 2: cause x outcome (census + class)

`refreshclass::note_src` books each judged read's bytes into `OUTCOME[cause][bucket]` (refreshcause.rs :672, `outcome` :677) under the thread's cause tag: the same cause the read's time was booked under. The table follows the outcome figures on the census line; its columns sum to the outcome buckets (the rig asserts it after every driven step). Reads judged with no tag set are `unknown`.

## Part 3: byte counters (census alone)

| figure | what exactly | where |
|---|---|---|
| CPU writes, kernel write watch | 4 KiB pages the kernel names written at each asking, x 4096: DIRTIED BYTES AT PAGE GRANULARITY, not bytes stored | watch.rs `kernel_written_in` |
| CPU writes, guards | 64 KiB per block the guard reports written for a title write (fault or store beside) | watch.rs `guard` |
| bytes that differ | after a judged copy read, whole 64-byte lines that differ in each changed 4 KiB (a byte count would need a second compare loop), by cause; card and landing compares not counted | shadow.rs `copy_judged`, refreshcause.rs `differing_lines` :302 |
| allocator reuse | bytes of generation changes of kind reuse (allocated / freed / decommitted) | the generation sites above |
| alias remaps | bytes of kind alias (mapped, unmapped, remapped, split, a new view of a section) | same |
| placed resources | bytes of placed resources made, and of those made again at a heap and offset one was made at before (the same memory aliased anew) | resource.rs `create_placed`, refreshcause.rs `placed_made` :319 |
| texture conversion | per whole texture / partly mapped texture: bytes of title memory detiled, staging bytes written (what the card then uploads; the staging buffer's size, a PROXY for the upload), and ms | texture.rs `detile` (now timed), `partial_scope` in the partly mapped read and in `fill` |
| page stability, 64 KiB-only reads | MB read under a 64 KiB mark alone by frames since the page's journal note BEFORE the one that made it stale (0, 1, 2-7, 8-63, 64+, never: no earlier note since the count began) | refreshclass.rs `Notes::noted_in`, `whole_sources`; refreshcause.rs `stability` :372 |
| page stability, textures | MB of texture reads by frames since a read last found the texture changed (hash differed), never = not changed since its first read, not hashed = write-watched textures (read whole, no change known) | texture.rs `count_hashed` and the write-watched read |

Allocator paths we implement (for the reuse figure): xmem.rs's virtual alloc / free (`title_memory_allocated` :255, :607; `title_memory_freed` :654, :2722), lowprivate.rs :461. The title's own suballocators inside its heaps are NOT visible: a heap block the title reuses inside one allocation is no generation change here (U_Lim: no hook).

### What textures tracked by (generation, subresource, tile) would need (design (c), NOT built)

- The layout (victory-formats texture.rs `Layout` :163: `slice_size`, `mips[i].offset`, `block` dimensions, `first_tail_mip`, the 64 KiB swizzle pattern) gives, for a byte offset of the texture's memory, its array slice (`offset / slice_size`), its mip (the `mips` offset ranges within the slice), and for a 64 KiB-swizzled mip the 64 KiB block index in the mip's block grid; a 4 KiB write-watch page lies inside one 64 KiB block, so a dirty 4 KiB page names one block of one subresource, and the mip tail (one block for all tail mips) names all tail mips. `Layout::detile` (:881) walks a whole subresource (`walk` :896); a per-block detile would walk only the dirty blocks' rows (the walk's row runs already step block by block).
- Writers the CPU write watch does NOT see, for which today's whole-texture hash (texture.rs: every 8th frame, hot textures every frame) is the safety net and must be replaced by telling the generation, not dropped: GPU writes (render targets, unordered access) that land through the copy-back (`land.rs`, `watch::landing` / `landed_beside`: told to the journal by us, so they can be tagged); DirectStorage and file reads (`watch::kernel_writing` / `title_memory_written`: the kernel's or the runtime's own view writes the pages, nothing faults at the title's address); writes through another view of the same physical pages (`views_mapped`, aliases); our own uploads and fills; remaps that put other pages under the texture (`title_memory_remapped`). Each of these is a call site we own or are told of, so each can bump the texture's generation or mark its tiles; a write through a view we are not told of remains unseen (U_Lim), which is exactly what the periodic hash catches today.

## Part 4: S1 byte hits by what the ownership layer knew (host-pool count)

Title-visible fences and signals, and who controls them:
| what | where | ours? |
|---|---|---|
| title fence values set behind a flight (`Late::Signal`) | host.rs relay landing :10693-10697, settle :11452-11456 (`crate::fence::set`) | ours: told after the flight's card work was seen done and landed, before the landing's retirement (`retire_upto`, host.rs :10700 / :11450-ish) |
| bottom-of-pipe writes to title memory (`Late::Write`) | host.rs :10687-10691, :11448-11451 | ours, same order |
| a synchronous submission | waits for its fence, then FINISHED and retirement (host.rs :12521) | ours |
| ring book give-backs and takes of chunks | ringbook.rs `chunk_given_back` :390, `chunk_taken` :306, reported by hooks in the title's allocator (`victory-hle` `ringhook`) | the TITLE's: we observe them (epoch_violations), we do not decide them |

Classes (holdpages.rs `owner`, `owner_class`; precedence top first), counted at the same point S1 counts `byte_hit` / `false_share`, so each row sums exactly to its S1 figure:
- `generation_changed_d` (d): the memory's backing changed (free / remap / new view) after the span was held.
- `card_done_told_b` and `card_done_not_told_b` (b): the reading submission's card work was SEEN DONE (a landing, a settle or a synchronous wait began for it: `holdpages::card_done`) at the write. Not a hazard for the card: the hold was longer than the card's reading. Split by whether a signal behind it was already told.
- `released_early_a` (a): a signal or bottom-of-pipe write behind the reading submission was told the title (`holdpages::told`), and its card work was NOT seen done. This is the population the user's proposal ("do not reuse memory until every fence using that generation retires") fixes: holding the title's fence or give-back until every reader of that generation retires WOULD prevent it. In this tree a signal is told only after the landing began, so (a) should be ~0 by design; a non-zero (a) means a signal path that tells ahead of the card.
- `no_signal_of_ours_c` (c): nothing was told behind the reading submission and its card work was not seen done: the title reused the memory on its own bookkeeping (a ring it advances without waiting on our fence, a buffer it rewrites between submissions). Gating our fences CANNOT prevent these; only a hold that faults (a guard that makes the title wait or copies its write aside) or a copy of the bytes the card will read can.
- `unknown_e` (e): the reading submission could not be named.
"Covers that memory": a fence value does not name memory; a signal "covers" a held span when it was told behind a flight numbered at or after the span's reading submission (the line's order: everything ahead of a signal has landed). False shares are split the same way (the reading submission is the oldest still holding the part).

Cost of the proposal, from timestamps the count already keeps (`now_ns`, no new timer on the hot path; one clock read per told signal in the landing loop, count arm only): for each flight told and later retired, `told to retired` = how long holding its signal until retirement would have delayed the title. Printed as waits, summed ms and the longest. It does not count what the title would do while waiting (it might stall a frame or not).

## What the code cannot know (and so does not claim)

1. Readers are recorded per title page and per declaring refresh step, not per copy or per descriptor read; textures and CPU readers have no reader record; other queues' fences are not looked at; FINISHED lags the card.
2. A generation change is known only at the sites we are told of; the title's suballocations inside one allocation are invisible.
3. The cause is the source of the newest mark that made the page stale; earlier marks after the take are not counted separately.
4. The kernel's CPU-write figure is dirtied 4 KiB pages, not stored bytes; the guard's is 64 KiB per report; "bytes that differ" is by 64-byte line and only where the copy compare judges.
5. Page stability is measured by journal notes (several notes may stand for one write: aliases, several askings in a frame).
6. Part 4's (b) uses "landing began" as "card done" (the card had reached the flight's fence); a failed synchronous signal counts as done there (the count's own `signal_failed` handles its holds).

## Must-fail (each single-change plant failed the named tests; tree restored after each and checked clean)

Parts 1-2 (filter `refreshclass`):

| plant | failed |
|---|---|
| Q1 a mark wins over a generation change | 1: `refreshcause::tests::refreshclass_cause_the_precedence` |
| Q2 a range edge wins over a generation change | 1: `..cause_the_precedence` |
| Q3 a 4 KiB's own mark read by the page's source | 3: `..cause_the_precedence`, `shadow::..::refreshclass_cause_owner_generation_and_readers_through_the_refresh`, `..cause_the_kernels_write_watch_through_the_refresh` |
| Q4 a copy with no journal told unknown | 2: `..cause_the_precedence`, `..cause_owner_generation_and_readers..` |
| Q5 time and bytes booked by the reader's bits (the wrong bucket) | 23: `..cause_a_read_is_booked_under_its_tag` and 22 driven rig tests (the sum check in `Rig::buckets`) |
| Q6 the submission being prepared is its own last reader | 1: `..cause_the_last_reader` |
| Q7 finished and in flight swapped | 2: `..cause_the_last_reader`, `..cause_owner_generation_and_readers..` |
| Q8 a read with no tag is timed and counted | 1: `..cause_a_read_is_booked_under_its_tag` |
| Q9 a generation change before the take counts | 5: `..cause_a_generation_change_since_the_take` and 4 driven |
| Q10 a copy is read under its first page's cause (no cut where the cause changes) | 1: `..cause_owner_generation_and_readers..` |
| Q11 judged bytes counted under no cause | 3: `..cause_the_outcome_table`, `..cause_a_landing_is_ours`, `..cause_owner_generation_and_readers..` |
| Q12 a landing's pages read under no cause | 1: `..cause_a_landing_is_ours` |
| Q13 `copy_now` does not set the cause | 21 driven rig tests (sums) |
| Q14 the census-alone arm makes no causes (judging needed) | 4: `..cause_a_generation_change_since_the_take`, `..cause_a_read_is_booked_under_its_tag`, `..cause_the_last_reader`, `..cause_with_the_census_alone_and_off` |
| Q15 the copy call does not book its read | 23 driven rig tests (sums) |

Parts 3-4 (filters `refreshclass`, `holdpages::`, `watch::holdcount_tests`):

| plant | failed |
|---|---|
| R1 the kernel's writes not counted | 1: `shadow::..::refreshclass_cause_byte_counters_through_the_refresh` |
| R2 the guard's title writes not counted | 1: `..cause_the_guards_cpu_writes` |
| R3 the guard counts our openings as the title's | 1: `..cause_the_guards_cpu_writes` |
| R4 differing lines under no cause | 1: `..cause_byte_counters_through_the_refresh` |
| R5 a stability bucket edge moves | 1: `refreshcause::tests::refreshclass_cause_the_byte_counters` |
| R6 stability from the last note, not the one before | 1: `..cause_byte_counters_through_the_refresh` |
| R7 a first placement counts as made again | 1: `..cause_the_byte_counters` |
| R8 a partly mapped conversion counted as whole | 1: `..cause_the_byte_counters` |
| R9 reuse and alias swapped | 1: `..cause_byte_counters_through_the_refresh` |
| S1 a generation change does not win (d) | 1: `watch::holdcount_tests::refreshclass_cause_s1_by_what_the_owner_knew` |
| S2 told and card-done swapped ((a) and (b)) | 1: same |
| S3 a false share counted as a byte hit | 1: same |
| S4 a told signal not marked ((a) becomes (c)) | 1: same |
| S5 the told flight's wait not counted at retire | 1: same |
| S6 the reading submission taken as the newest holding the part | 1: same (after the test gained a second, newer holder: the first run of S6 did NOT fail, the test was strengthened and S6 re-run) |

Not covered by a must-fail: the texture causes and texture conversion and stability (no device texture in tests: unit functions only), the reader record at the drain (`declared_read` is driven directly, not through `run_deferred`), `card_done` / `told` at their host.rs sites (driven directly in the holdcount test, not through a landing), the generation sites in watch.rs other than `title_memory_allocated` and the views' remap.

## Tests

New: refreshcause/tests.rs (9: precedence, of each source, page ranges, generation since the take, last reader, booking under its tag, outcome table, byte counters, timer cost), shadow.rs (8 driven through the real refresh: owner + generation + readers, kernel write watch, guard, landing, census alone and off, byte counters, the guard's CPU writes), watch/holdcount_tests.rs (1: S1 by what the owner knew). Extended: `Rig::buckets` asserts after every driven step that the causes sum to the census's refresh total, every cause with bytes has reads, the readers' states sum to each cause, and the cause x outcome columns sum to the outcome buckets. The writer census pin (holdpages/tests.rs) lists the new test calls of `watch::writing`.
