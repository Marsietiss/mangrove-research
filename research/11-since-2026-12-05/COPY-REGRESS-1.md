# COPY-REGRESS-1: why larpmem2 copies 38 MB a frame, and the three routes that no longer copy more than the old path (Opus 5.5, acct 2, 2026-12-08 00:04-)

No game launched by this task.
Branch `max/copy-regress` from integration c9cdfc51f (worktree `W\build-copy-regress`), commit **ea291ee14** (queued on the merge train 00:2x; merge-tree onto max/stretch3 clean; target dir deleted). Labels: MEASURED (a log line, named), CODE (file:line at the branch), TEST (a test run), GUESS.
Sources: graphify-code (asked 00:2x; the snapshot predates uploaded / pagerwin / finals / one_owner_heap, files read in the worktree), graphify-notes (asked; the branch notes named in the brief read by path), Larp donor `W\ref\larp-scout-20261207` (`crates/larp-gpu/src/bufobj.rs` 1-50, 376-440; `wcheap.rs` 389-466; `apps/larp/src/hooks.rs` 1402-1416, 1574-1592; `apps/larp/src/pieces.rs` 120-140). Kit: not opened (no console rule beyond the contract ids the branches already name). Exa: not used (no driver question; WC reads were checked in our code instead).

## 1. Attribution (MEASURED)
Runs: larpmem1 `R\bvh-runs\20261207-225452-mangrove-series-x-play`, larpmem2 `...\20261207-235955-...`. Every 1 s window with 6,300-9,000 draws (5 windows in 225452, 12 in 235955), medians (min-max). Parser: `scratchpad\attr.py` over the frame line, `preparing split`, `COPY ENGINE`, `uploaded`, `pager windows`, `one owner heap`, `copy_mapped`.

| line | larpmem1 | larpmem2 | delta |
|---|---|---|---|
| frame line: preparing ms | 20.2 (17.2-23.1) | 40.0 (34.2-44.1) | +19.8 |
| frame line: copies ms / MB | 4.9 / 16.0 | 26.6 / 38.3 | +21.7 ms / +22.3 MB |
| preparing split: the rest ms | 15.2 | 12.2 | -3.0 |
| preparing split: ask ms; kernel_asks (submitting) | 8.5; 219 calls 5.5 ms | 4.6; 196 calls 4.2 ms | -3.9 |
| COPY ENGINE refreshes of window copies: count / MB | 83 / 2.9 | 671 / 24.1 | **+588 / +21.1 MB** |
| COPY ENGINE two-sided card copies: count / MB | 548 / 3.4 | 530 / 3.6 | +0.2 MB |
| COPY ENGINE FILLS MB | 8.9 | 8.8 | -0.1 |
| COPY ENGINE refreshes ms (all threads) | 2.4 | 35.2 | **+32.8** |
| COPY ENGINE front spreads, submitting thread at the join ms | 1.5 | 21.4 (in the 22:02:02 window) | +19.9 |

The +22.3 MB is the window copies (+21.1). Per switch, from the window MB (24.1) split by the two lines that route window refreshes (they add up to 23.8 of 24.1):
| switch | what it did (MEASURED, 235955 medians) | MB a frame | ms a frame (all threads) |
|---|---|---|---|
| `VICTORY_FINALS_PARTLY=1` (P5) | window copies left the submission's asking AND their pre-checks (`window_unasked` -> `nothing_new` false: CODE shadow.rs `nothing_new`), so every window refresh reached the route: `[window] candidates` 83 -> 644-708. Of them: final parts + small gaps taken whole with no asking 124 refreshes 7.9 MB 19.1 ms; gaps past the cap asked (own kernel asking per gap, `gap past the cap 540 parts 979 MB` of hull walked) 503 refreshes 3.6 MB 10.9 ms; busy (old path whole) 16 refreshes 0.7 MB 1.1 ms | **12.2** (was 2.9 for all window refreshes) | **31.0** (route's own timers) |
| `VICTORY_UPLOADED=1` (P1) | `TAKE whole, no asking` 18.8 takes 7.1 MB (~380 KB each) + write-lock-open takes 1.8 4.5 MB (~2.5 MB each, every refresh while open: not noted); refused 1,168 of 1,196 candidates `no object of the class holds the range` because CREATIONS 23.8 = IN CLASS 0.2 + borrowed 22.7 | **11.6** | not timed live (old path 0.000 in the line); GUESS ~3 by subtraction (35.2 - 31.0 - two-sided ~1.3) |
| `VICTORY_HEAP_NO_STEPS=1` (P2) | `REFRESH STEPS of twin placements 32,803 = ... kept: VICTORY_CARD_STEPS=2 32,803`: never engaged (no copy change) | 0 | 0 (the steps stage 2.2-3.5 ms of the rest stayed) |
| `VICTORY_TABLES_FED=1` (P4) | NO FILL 1,169 tables 0.5 MB; 18,223 of 20,581 refused `not on 256 bytes` | -0.5 | - |
| `VICTORY_LARP_PIECES_STEPS=1`, `_ALIAS=1`, `VICTORY_COPY_MAPPED_DIRECT=1`, `VICTORY_TEX_EVENTS=count` | no copy route changed (steps / census / count only); copy_mapped's 43 MB is a count of ALL our reads of title memory (fills + refresh takes), not extra bytes | 0 | - |

Why the whole takes are slow (8 MB in 19 ms = 0.4 GB/s, where larpmem1's window first takes read 0.66 MB in 0.1 ms): NOT write-combined host memory (CODE: nothing in our tree maps title memory `PAGE_WRITECOMBINE`; only censuses test the flag). GUESS: the per-refresh cost of the route (finals book plan / note under its lock from ~8 threads, `Shadow::copy`'s per-take bookkeeping, every changed byte then sent up whole) times 7x more refreshes. U_Lim; no profiler capture of 235955 (the reason: the fix removes the route, and the next run's `pager windows` line times the new route).

## 2. Fixes (each a new switch value; default = the c9cdfc51f behaviour)
| switch | values (default first) | fix | admission line (unaccounted 0) |
|---|---|---|---|
| `VICTORY_FINALS_PARTLY` | `0` / `count` / `1` / **`journal`** (new) | journal: window copies stay in the submission's asking and keep their pre-checks (an unchanged window is answered by the journal, as in larpmem1); a refresh that reaches the route skips only final parts the copy took in their generation (checked 1 in `VICTORY_FINALS_PARTLY_CHECK`); every other part, adjacent ones joined, goes through the old path (changed pages only); a final part the old path went over is noted for its generation. CODE shadow.rs `update_window_journal`, pagerwin.rs `window_journal` / `window_planned` | `pager windows (... VICTORY_FINALS_PARTLY=Journal ...)`: `[window] candidates = taken off ... + journal: taken final parts skipped, the other parts through the old path ... + unaccounted 0`; new `TAKEN WHOLE WITH NO ASKING x MB (must be 0 with journal)` |
| `VICTORY_UPLOADED_TAKE` (new) | **`whole`** / `journal` | journal: a take (newer generation, open lock, hand-back) on a copy the write watch covers is the old path over the refreshed range (changed pages only); the copy is noted for the generation over THAT range only (a taker now records its covered range; a skip needs the refresh inside it: a refresh elsewhere in the object is a take, never a stale skip). Only skips leave the submission's asking; takes stay in it. Unwatched copies (old path whole anyway) keep the whole take. CODE shadow.rs `update_uploaded` / `uploaded_take_journal` / `uploaded_pre` / `uploaded_spares_ask`, uploaded.rs `Taker.covered`, `took_covering`, `judge` | `uploaded (...)`: `TAKES (VICTORY_UPLOADED_TAKE=journal) by the old path, changed pages only n (MB) + whole, no asking n (MB)` beside the existing verdict buckets (`REFRESHES candidates ... + unaccounted 0`) |
| `VICTORY_UPLOADED_BORROWED` (new) | **`0`** / `1` | Larp's borrowed rule (larp `wcheap::created_borrowed` 389-446): a creation on borrowed memory is a candidate by the same rule as one that allocated, unless a book object or a buffer VICTORY_WCHEAP took holds a byte of it; it ends at `gbuf_release` (our existing detour in `victory_hle::pieces_hook`, now also calling `uploaded::buffer_releasing`; Larp `hooks.rs` 1402-1416), not at `gbuf_release_parts`. Without the detour placed (needs VICTORY_PIECES or VICTORY_LARP_PIECES): none taken, counted. Difference from Larp (U_Lim, counted nowhere): Larp also refuses one whose creation registered an API resource inside the call; our book is by memory range, so that condition does not change what we skip | `CREATIONS c = IN CLASS k (of them on borrowed memory b; VICTORY_UPLOADED_BORROWED=1, gbuf_release detour placed) + out [... borrowed memory (=0 or detour not placed), ..., borrowed memory over a live object or taken buffer] + unaccounted 0`; `borrowed released at gbuf_release r` |
| `VICTORY_HEAP_NO_STEPS_CARD2` (new) | **`keep`** / `hull` | hull (with `VICTORY_HEAP_NO_STEPS=1` and `VICTORY_CARD_STEPS=2`): a kept twin placement's refresh makes no step; the list keeps one hull per placement (its refreshed ranges joined) and the card plan reads the hulls where it read the steps: `card_steps::copied_read` (`kept_read_meets`) and `does_of` (a `Does::Refresh` per hull, read by `elsewhere`; never taken, so its index is never used). A hull is a superset of the steps' ranges with the same copy, so the plan can refuse more, never less. CODE host.rs `Deferred.kept_reads`, `HostList::note_kept_read`, card_steps.rs `copied_read` / `kept_read_meets` / `does_of`, shadow.rs `Shadow::refresh`, one_owner_heap.rs `step_route` | `one owner heap (...)`: `REFRESH STEPS of twin placements N = not made ... + not made, the card plan reads the list's hull (VICTORY_HEAP_NO_STEPS_CARD2=hull, COPY-REGRESS-1) h + count only ... + kept: ..., VICTORY_CARD_STEPS=2 k; unaccounted 0` |

Why the CARD_STEPS=2 conflict is a conflict only of bookkeeping (CODE): the only readers of refresh steps that a placed copy's step reaches are `card_steps::copied_read` (host.rs 5665, 7721, 13492 call it) and `elsewhere` in the plan; the refresh itself copies nothing (`update_inner` returns 0 at `place`). Both only ask "is this range refreshed through a copy other than the writer's", which the hull answers conservatively.

## 3. Tests (through tools\lock, module only, --test-threads=1)
TEST (tools\lock, `cargo test -p victory-gpu --lib -- --test-threads=1 copy_regress pagerwin uploaded one_owner_heap finals card_steps wcheap`): **94 passed, 0 failed, 1 ignored** (`logs\copy-regress-test2.log`). The first run (`logs\copy-regress-test1.log`) failed `pagerwin_line_accounts_and_names_absence`: index out of bounds, because the window counters grew from 10 to 11 (`W_DIRECT_BYTES`). Its array is now sized `WS`.
Must-fail (`COPY_REGRESS_MUSTFAIL=1` runs each test with the switch at its old value; `logs\copy-regress-mustfail.log`): 4 FAILED, 3 ok, exit 101. The 4 fix tests fail, one per fix:
- `copy_regress_window_journal_keeps_the_asking_and_takes_nothing_whole`, at copy_regress_tests.rs:89: with `1`, the window copy leaves the asking.
- `copy_regress_uploaded_journal_take_copies_the_refreshed_range_only`, at :184: with `whole`, the take leaves the asking and copies the whole object.
- `copy_regress_borrowed_creations_join_the_class_and_end_at_gbuf_release`, at uploaded/tests.rs:262: with `0`, in the class (0,0) instead of (1,1).
- `copy_regress_card2_hull_makes_no_step_and_the_plan_still_sees_the_read`, at one_owner_heap/tests.rs:314: with `keep`, the verdict is CardSteps2, not CardSteps2Hull.
The 3 controls pass in both modes, as they must: the journal check catches a write with no event; unwatched uploaded copies stay whole; allocated objects end at gbuf_release_parts as before.
cargo check `-p victory-gpu -p victory-hle` exit 0. The two dead-code warnings from this branch (`step_verdict`, `no_step` in one_owner_heap.rs) are removed: `step_verdict` is now cfg(test), and `no_step` is replaced by `step_route`.
Not tested: the hle wiring (`pieces_hook::released` -> `uploaded::buffer_releasing`, `install` -> `borrowed_releases_seen`) has no unit test. Its proof is the run line `gbuf_release detour placed` and `borrowed released at gbuf_release r > 0`.

## 4. For MAX: profile larpmem3 and the lines that prove each fix engaged
larpmem3 = every difference larpmem2 has from canonical v2, except the four changes marked **bold**. Exe: the integration exe that carries max/copy-regress.
```
python -I tools\canon.py profile larpmem3 VICTORY_AMBIENT_HOST_RAYS=yield VICTORY_CONTROL=1 VICTORY_CONTROL_WRITE=1 VICTORY_COPYBACK_DECLARED=1 VICTORY_COPY_MAPPED_DIRECT=1 VICTORY_FINALS=1 VICTORY_FINALS_PARTLY=journal VICTORY_FRONT_SUM=1 VICTORY_HEAPFEED=1 VICTORY_HEAPFEED_FROM=larp VICTORY_HEAP_HOOKS=0 VICTORY_HEAP_NO_STEPS=1 VICTORY_HEAP_NO_STEPS_CARD2=hull VICTORY_LARP_PIECES=liveplus VICTORY_LARP_PIECES_ALIAS=1 VICTORY_LARP_PIECES_ASKS=cached VICTORY_LARP_PIECES_RESEND=tracked VICTORY_LARP_PIECES_STEPS=1 "VICTORY_LOG=warn,victory_gpu::host=info,victory_gpu::frame=info,victory_gpu::throttle=info,victory_gpu::lazy=info,victory_gpu::heap_twin=info,victory_gpu::shadow::alias_extra=info,victory_gpu::descriptor=info,victory_gpu::descriptor::host=warn,victory_gpu::hostrt=info,victory_gpu::pipeline=info,victory_gpu::ambient=info,victory_gpu::progreplace=info,victory_gpu::copyengine=info,victory_gpu::watch=info,victory_gpu::chain=info,victory_gpu::queue=info,victory_gpu::liststeps=info,victory_gpu::memgrow=info,victory_gpu::memcensus=info,victory_gpu::heap_events=info,victory_hle::heap_hooks=info,victory_gpu::cores=info,victory_gpu::heapfeed=info,victory_gpu::finals=info,victory_gpu::readers=info,victory_gpu::larp_census=info,victory_gpu::larp_pieces=info,victory_gpu::wcheap=info,victory_gpu::declback=info,victory_gpu::texevents=info" VICTORY_PIECES=0 VICTORY_SENT_OVER_BACK=0 VICTORY_START_CAMERA=gameplay VICTORY_START_CLOCK=12 VICTORY_START_ONFOOT=1 VICTORY_START_SKIP_CUTSCENE=1 "VICTORY_START_SPOT=-2029.14,-5326.99,5.98,0" VICTORY_START_TIMEOUT_S=420 VICTORY_SUBRENDER=8 VICTORY_TABLES_FED=1 VICTORY_TEX_EVENTS=count VICTORY_TITLE_CORES=fast VICTORY_UPLOADED=1 VICTORY_UPLOADED_BORROWED=1 VICTORY_UPLOADED_TAKE=journal VICTORY_WATER_TURQ=local VICTORY_WAVE_WIDE_ONLY=6871d6e4b3ac9a10,926c46bab3b86bd6,a10179ab7eda0dc3,369cbe906ea72764,2cc4c197ee29e291,71883e40620a567a VICTORY_WCHEAP=1 --why "COPY-REGRESS-1: larpmem2 with the copies fixed (FINALS_PARTLY=journal, UPLOADED_TAKE=journal, UPLOADED_BORROWED=1, HEAP_NO_STEPS_CARD2=hull; CARD_STEPS=2 kept, set by the base launcher); answer = copies MB/ms and preparing vs larpmem1 225452 (16 MB / 4.9 ms / 20.2 ms) and Larp 3-7 ms"
```
Changes from larpmem2: **FINALS_PARTLY 1 -> journal**, **+UPLOADED_TAKE=journal**, **+UPLOADED_BORROWED=1**, **+HEAP_NO_STEPS_CARD2=hull**. TEX_EVENTS stays `count`, because ONE-OWNER-REVIEW-2 F-T1 is not fixed. VICTORY_LOG is unchanged: the three lines are on the targets it already has (host / finals / wcheap; all three lines are in 235955, 333 matches).
VICTORY_CARD_STEPS=2 is NOT in canonical.json or the profile. It comes from the base launcher (the rig's `Play-canonical-base.cmd` line 136, copied to `Play-larpmem2-base.cmd`; 235955 env: `VICTORY_CARD_STEPS=2`, read with session_start --env). The hull fix needs it there, as in larpmem2. Without it, `HEAP_NO_STEPS=1` alone already takes the steps off, and `_CARD2` does nothing (counted under `not made`).
All four switches are launch-only (read once). They can only be compared across launches, not flipped live.

Lines that prove each fix engaged (grep victory.log):
- **P5 journal**: `pager windows (ONE-OWNER-PAGER-1 row P5, VICTORY_FINALS_PARTLY=Journal`:
  - `TAKEN WHOLE WITH NO ASKING 0.000 MB`;
  - `[window] candidates` back near larpmem1's 83 (was 644-708);
  - the route `journal: taken final parts skipped, the other parts through the old path` > 0, or `skip` > 0;
  - `window copies left out of ask-ahead questions 0.0`;
  - `unaccounted 0`.
  COPY ENGINE `refreshes of window copies` ~83 / <= 2.9 MB.
  NOT EXERCISED if the candidates are 0.
- **P1 journal take**: `uploaded (VICTORY_UPLOADED=`:
  - `TAKES (VICTORY_UPLOADED_TAKE=journal) by the old path, changed pages only n (x MB) + whole, no asking ~0` (whole > 0 only for unwatched copies);
  - `REFRESHES candidates ... unaccounted 0`.
- **P1 borrowed**: same line:
  - `IN CLASS k (of them on borrowed memory b; VICTORY_UPLOADED_BORROWED=1, gbuf_release detour placed)` with b > 0;
  - `borrowed released at gbuf_release r` > 0;
  - `no object of the class holds the range` well under 1,168;
  - `CREATIONS ... unaccounted 0`.
  `detour NOT placed` = the fix did not engage: no borrowed object is taken, by design.
- **P2 hull**: `one owner heap (ONE-OWNER-HEAP-1`:
  - `not made, the card plan reads the list's hull (VICTORY_HEAP_NO_STEPS_CARD2=hull, COPY-REGRESS-1) h` with h ~32k (the 32.8k steps of 235955);
  - `VICTORY_CARD_STEPS=2 0.0`;
  - `unaccounted 0`.
  The preparing split's steps stage should fall by ~2-3.5 ms.
- Correctness lines that must stay at 0:
  - uploaded `VIOLATIONS`; its positive control must be > 0;
  - pager windows `VIOLATIONS`;
  - card_steps' own lines (a card plan that refuses more is allowed; one that refuses less is not possible by construction);
  - the 30-frame sheet with blink map (CLAUDE.md first rule).

## 5. Expected (labelled)
- Copies, MB a frame: **at most larpmem1's 16 MB** (CODE). Every route copies a subset of what the old path copies:
  - window refreshes and uploaded takes go through `update_old` (changed pages only), or skip;
  - nothing is taken whole with no asking, except unwatched uploaded copies, which the old path also takes whole.
  - GUESS 10-16 MB, lower in proportion to how many borrowed objects the class attaches and skips (235955: 22.7 of 23.8 creations a frame were borrowed).
- Copies, ms a frame: GUESS 3-5 ms. larpmem1 was 4.9 ms at 16 MB (MEASURED), and the bytes go back to the old path's cost per byte.
- Asking: GUESS 6-9 ms. Window copies and uploaded takes return to the submission's asking (larpmem1 8.5 MEASURED, larpmem2 4.6). Uploaded skips leave it, and borrowed objects add skips.
- Rest of preparing: GUESS 9-12 ms (larpmem2 12.2 MEASURED). The bookkeeping cut stays, and the hull removes the ~32.8k twin-placement steps (steps stage 2.2-3.5 ms MEASURED in 235955).
- Preparing: GUESS 15-21 ms. That is below larpmem1's 20.2 (MEASURED median), still not Larp's 3-7.
- What is left between us and Larp (U_Lim/I_Lim, not this task):
  - TABLES_FED refusing 18.2k of 20.6k fills `not on 256 bytes` (8.8 MB of fills a frame, MEASURED);
  - the asking itself (~200 kernel calls a frame, MEASURED 4-6 ms);
  - two-sided card copies, 3.6 MB.

## Contracts
- P5 journal: CP-A25 kept by the old path for every part but a final part taken in its generation (the same skip as `1`, same check). Nothing new is trusted. LD-A1 / MEM-A26 unchanged (busy copies keep the old path whole).
- P1 journal take: CP-A25 kept: a take is the old path (asking + journal); a skip needs the generation AND the covered range (stricter than `whole`). Borrowed rule: widens the population that relies on the TITLE rule (writes only inside lock windows; Larp's premise) to borrowed objects: SILENT for the console, measured by the class's VIOLATIONS (sampled) and positive control; off by default; the user's sign-off before any default.
- P2 hull: nothing title-visible: SILENT. The card plan sees a superset of what it saw.
