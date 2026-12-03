# ARENA-HOLE-1: item 11 of NOOP-REVIEW-1 (by-address arenas and the front pass, BASE tree)

2026-12-01, Opus. Paper only: nothing built, run or edited. Test not run either: `tools\lock` in MEASURE (gate to 12:30), 2.0 GB free.
Tree: build-wcnb 4d97b1b0d (line numbers are its). build-rel-exp 0167ca186: memory.rs, land.rs, watch `own` / front code the same (memory.rs and land.rs byte-identical; the host.rs diff has no hunk in the front pass / Batch / `run_deferred`), so every line below holds for the release branch too.
Sources: graphify src-ondemand (`memory_land` callers: only `ready`; `defer_host`; a snapshot, lines re-read in the tree). Contracts CP.md / LD.md. Kit graph not asked: the rule is written in CP-A25 and the question is which of our own steps runs between two of ours. Exa not used: no driver question. Judged history: WORKBOARD 365-366, 395 (the by-address fault = not the stretch), RT notes 2x, no earlier note on this hole.

## Verdict
- **The hole: REAL on paper (CODE)** in the base and the release branch, whenever the front pass is on and the structure builder runs (launcher argument `rt`).
- **Its effect in a run: UNPROVEN** (no counter sees it, no run read for it).
- **In the user's normal play (no `rt`): NOT the explanation of the one-frame wedge / hair jump.** See Reach.

## Contract map
| Rule | Design does | State |
|---|---|---|
| CP-A25 (bytes before the submit call are the bytes that submission reads) | `land` takes the title's bytes at our submit, but the card gets the CPU side as it was before `land` | BROKEN for that submission |
| LD-A1 (one copy) | arena, its CPU side and the card side are three copies of ours; the stale one is sent | layer artefact |
| LD-A11 (REF to MEM-A26) | CPU reads of title memory | not touched |
| SILENT | nothing leaned on (CP-A2: our read moment is ours) | - |

## Two things called "land"
Not flights' landings (`land.rs`): those write title memory and note it (`watch::landed_beside`), and an arena is memory of ours that no flight writes. The writer is **`Memory::land`** (memory.rs, the builder's `Step::Host`), through `take`, `place` -> `hold` -> `fill`.
A flight landing on a title page that an arena holds is another, older gap (see Beside it).

## Exact sequence (front on)
Record (list L): `ready` for a builder dispatch (memory.rs 1030-1058): bytes there now are brought (`bring`), `defer_host(land a)` (1052), `bring_up` -> `Step::Refresh(directory)`, `Step::Refresh(arena)` (once per list, `defer_refresh` 12762; `defer_host` does not clear `refreshed`).
Between record and submit the title's streaming fills `a`, or puts another structure's header there (the comment in `land` says this is why `land` exists).
Submit:
1. `ask_once` (title bytes of `a` are older than the call, so CP-A25 binds).
2. `refresh_front` (called in `submit` before the steps; 14512): walks every list's `Refresh` steps, also those that stand **behind** `Host(land a)`; inserts `ahead[arena] = whole span`, `ahead[directory] = whole span`; refreshes them **now**, with the bytes from before `land`.
3. `run_deferred` (13258): `Host(land a)` -> `take` writes the arena, `owner_wrote`, `resend(range)`; `place` / `hold` -> `fill` writes the directory. A `Step::Host` removes nothing from `ahead` and does not flush (13366-13391).
4. `Refresh(arena)`, `Refresh(directory)` -> `Batch::add`: inside the `ahead` range -> **returned** (14231). Nothing queued.
5. `batch.flush` has nothing of it. `card_before` / `card_take` sends the `resend` range **from the CPU side = the old bytes**, over the card's; the directory on the card has no entry for a page that `place` just took.
6. The card runs the builder: it unpacks old bytes or zeros; a page with no directory entry = reads 0, stores dropped.
7. Next submission with a by-address list: the note's number is above `taken`, so the front pass copies and sends (changed dwords). **Bytes heal in one submission; the structure does not**: the builder ran once on the old bytes, then the packed bytes arrive over its result, and `land` returns early on the same header for AGAIN = 8 frames. It stays wrong until the title names it again after that, or streams it again (how often: GUESS, not known).

What ends the `ahead` entry early: `Step::Run`, or a `Step::Copy` / free `Placed` with an alias or length 0 (`title_written`). The range check `title_written_at` never hits an arena (not title memory). MEASURED in existing logs: "flushed all (alias or empty)" = **0.0 a frame** in the last two lines of 3 runs, one of them `rt` (the rest of those logs, and how many `Step::Run` a frame there are, were not read). So the entry is hardly ever dropped: with JOIN_PARTS=8 the base is open nearly all the time. (The review's "JOIN_PARTS=8 hides it mostly" is about the noop change, not the base. For the base it is the other way round: JOIN_PARTS=8 **causes** it.)

## Settings
| Setting | Hole |
|---|---|
| JOIN_PARTS=8 (launchers) or REFRESH_FRONT=1 | open |
| JOIN_PARTS 0 / 1 / unset, REFRESH_FRONT unset | closed: `refresh_ahead` takes only copies given to shaders (`Step::GpuWrite`); arenas and the directory never are. The queued refresh runs at the last flush, after all `land`s. A flush in the middle comes only from steps that clear `refreshed` at record, so the next `bring_up` records the refresh again |
| REFRESH_AHEAD=0 | closed (front needs it) |
| WRITTEN_AT=0 and KEEP_AHEAD=0 | narrower only: each Copy of ours clears `ahead`, a later Refresh step heals; lists without one stay open |
| RT on | builder runs = the only proven writer |
| RT off | builder stages dropped before `ready` (draw.rs 4230, `builder_runs`): `land` only if another program has `Use::Builds` (below) |
| MEMORY_OWNED 0 / 1 | open both (owned or not, `owner_wrote` notes after the front) |
| REFRESH_FROM_WRITERS, LAZY_LAND | no effect: about flights and title memory, not about memory of ours |
| UNIFIED_BACK / lists in the air / SPLIT_SEND | no effect on the order above (`card_take` takes the same CPU side) |

## Reach in normal play
- By-address shaders do run without `rt` (MEASURED, two 12-01 runs): faults at one page, `made=0 held=6`.
- For the hole a program must be `Use::Builds` = it binds SLOT_MEMORY **and** has a flat / global store or atomic (pipeline.rs `stores_by_address`), or its code did not decode. Whether a non-rt program does was not settled (the line that says it, "per frame N dispatches that build", is `info` of `victory_gpu::memory`; the launchers log that module at `warn`).
- Even if one does: `land` acts only on a packed structure, or on a page first held at most YOUNG = 4 frames ago. MEASURED: `held=6` in all 88 + 128 lines of the two runs (first 40, then every 100th faulting frame: so thousands of frames; the longer run spans 5 minutes). No page came, so nothing to land, short of a header change inside those six pages. `held=6` fits read-only walkers (one page per structure view); a builder makes 64 pages per written view.
- Runs with no fault line say nothing either way (no data, not zero).
So: normal play = very likely no reach (CODE + sampled logs, not a count). `rt` = reached.

## How often (rt)
No counter of "landed after the front pass". Upper bound on new pages from the logged `held`: rt run 20261130-231622: 6,443 -> 20,136 pages in frames 10064-10163 (about 140 a frame while loading), 20,149 -> 21,411 in frames 10435-14412 (about 0.3 a frame net, reuse hidden). Not all are late (most are brought at record). Real rate = unknown.

## On screen
By-address memory serves ray-traced structures only (WORKBOARD 366: no vertex or mesh access goes this way). So: a missing or wrong structure in RT shadow / light / reflection for as long as that structure lives, worst while driving fast or just after loading; **not** a wedge of geometry, not hair moving for a frame. The wedge / hair jump were seen without `rt`; builder off means the walkers read never-built pages (zeros) all the time. **Not this.** (The re-plan hole P0-1 of HACKS1-REFUTE-REPLAN stays the candidate there.)

## What can be run without a build
1. **Reach, free rider** (no run of its own): in the next exp launcher copy append `,victory_gpu::memory=info` to the `VICTORY_LOG` line. One line per 10 s. Read "per frame A dispatches that read, B that build" and "N arenas". B = 0 (and 1 arena) in normal play = closed for normal play. B > 0 = reopen. Positive control: the same line in any `rt` run must show B > 0. (A builder also makes arenas until 1,024 pages are spare, so 2 or more arenas at 6 pages held = something builds.)
2. **Effect, rt only, two launches**: arm A `JOIN_PARTS=1`; arm B `JOIN_PARTS=1` + `REFRESH_FRONT=1`. Only the front differs (JOIN_PARTS 8 against 1 also changes joining, so it is not a clean control). Both with memory=info, same load, same drive. Read: fault pages that were neither made nor turned down while `made` < 128 ("pages that had no copy" - made - "turned down") = directory late; expect B > A. Plus the user's eye on RT lighting after a fast drive. Weak: differences between launches; a difference is a hint, a null proves nothing.
Not recommended tonight unless `rt` matters: it costs two rt runs and does not touch the user's fault. Number 1 costs nothing.

## Smallest fix (named, not built)
**F: the front pass leaves memory of ours to the flush.** A `Shadow` flag set where `memory.rs` makes the directory and an arena (NOT `changes_only`: windows of title memory and kept-stores copies have it too and are given to shaders; NOT `watch::owned`: off with MEMORY_OWNED=0). In `collect_front_spans` a `Step::Refresh` of such a copy is skipped; `Batch::add` then queues it and the last `flush` runs it after every `land`, as with JOIN_PARTS=1. About 8 lines. Behind a switch (`VICTORY_FRONT_ARENAS`, 0 = leave to the flush).
Alternative (drop `ahead` after a `Step::Host`) is not enough: `land a2` with no second Refresh step is not healed, the step has to be queued again.
Must-fail test, `a_land_behind_the_front_pass_reaches_the_copy` (host.rs tests): copy of owned memory flagged as above; list steps = [Refresh(copy), Host(write owned memory + `owner_wrote`), Refresh(copy)] and [Host..., nothing after]; `refresh_front` -> `run_deferred` -> `flush`; assert the copy's CPU side equals the memory. Fails today in both forms. Control: the same with a flag-less copy of title memory must still be in the front spans (else the fix removed the front pass). Second test: `resend` range taken by `card_dirty` after the flush equals the memory.
Counter (positive control in a run): at the last flush, arenas / directory whose `nothing_new` is false although `ahead` holds them: count + print address. Off today; expected > 0 in rt while streaming, 0 with F.
Risk of F: rt only. The arenas' check (up to 48 of 64 MiB, journal only) moves from the front (spread over the threads) to the last flush (`flush_all`, `retain_changed` on the submitting thread up to 256 entries, then spread). Time moved, not added, but in `rt` the last flush then has work where it was often empty. Not timed. No title-visible change but the bytes the submission reads, towards the console. Without `rt`: directory + one arena, small (not measured).

## Beside it (not item 11)
- **Every by-address reader, front on or off**: a title page in an arena is looked at once a frame at record, and only if named; others over SWEEP = 128 frames (memory.rs "shortcut"). Title bytes, or a flight's landing, between record and submit are not taken for `Use::Reads` (no `land`). CP-A25 broken by design, rt lighting only.
- `joinable` (6371) looks at Copy and Run, not at Host: with joined parts the `land` of part 2 is sent ahead of part 1's lists. By reading; not followed.

## Tried, could not break
- Record-time `bring` / `fill` on another thread after a submission's front pass: the writing list's own refresh is in its own later submission; `resend` consumed early sends the same CPU side and the changed dwords follow.
- Windows of title memory (`small`): given to shaders through `gpu_writes`; `land` does not write them.
- Other `defer_host` users (copykeep, texture, draw.rs, descriptor/host.rs): read by name only, none writes owned memory (`owner_wrote` is called in memory.rs alone).
- Flush in the middle with JOIN_PARTS=1: every step that can flush all clears `refreshed` at record (12708, 13214, place.rs 449).

## Not checked
Which non-rt programs store by address (no scan of the shader cache: measured run, 2 GB free); whether the title names a structure again after a failed unpack; whether RT looked worse since JOIN_PARTS=8 came (no such A/B found); timing of F; `Placed` beside arenas; kit and Exa (not needed, above).
