# STREAM-HITCH-1: who holds the views' lock in the streaming hitches, and the smallest set of existing fixes that is not on

Read-only (no code, cargo, game, switches, posts). Written 2026-12-01 about 06:40 PC clock. Run: `rel045-dev2-check\wcnb256-world\bvh-runs\20261201-060649-mangrove-series-s-play` (`victory.log`, `env.txt`). Log times are UTC (04:xx = 06:xx PC clock). Code read in `build-wcnb` (max/wcnb, HEAD 4d97b1b0d; the log's own line says emulator d4d0f46df, build b99f876b). Labels: CODE / MEASURED / KIT / EXA / GUESS.

Sources used and what each gave:
- Code graph (`graphify query` on src-ondemand): found `physical()` (xmem.rs:921), `XMemMapPhysicalPages` (1522), `map_alias`, `map`, `commit`, `unmap`; confirmed by reading `build-wcnb` (the graph points, the worktree decides).
- Notes graph: MAX-HOLDER-1, MAX-HOLDER-2, MAX-FREEZE-LOCK-1, MAX-LANDFREE-1, MAX-BURYASIDE-1, MAX-MEMORY-1 and the WORKBOARD verdict lines (below).
- Kit graph (GDKX 10.0.26100.9661): `XMemMapPhysicalPages` remarks and `[kit-ref:543a145e]`. Own words: the console's map is a page-table edit and a map over mapped pages unmaps first; 64K/2M title pages are physical at allocation and the title never takes a fault stall on its own memory (no page file). The kit says nothing about how long a map may take, nor about a host that pages. So the seconds-long hold is a host effect with no console counterpart (KIT: silent). DirectStorage overview: nothing on mapping calls; only request-size advice.
- Exa (search words only): Microsoft Learn pages for VirtualAlloc2 / MapViewOfFile3 / UnmapViewOfFile2. One useful fact: committing a range that is already committed "can cause the call to take much longer"; ours is guarded by `lean()` (VICTORY_MAP_LEAN, default on), so it commits each page once. Nothing found on seconds-long stalls under memory pressure: **Exa gave no answer on page-fault behaviour; that part is GUESS.**

## 1. Who holds the views' lock

The views' lock is `PHYSICAL`, a `Mutex<Physical>` (CODE xmem.rs:913). The `held at most` figure is the hold of one `Decoupled` (XMemMapPhysicalPages, scatter, `map_alias`, batch ranges), timed to its drop (CODE xmem.rs:1462-1486).

What the line says (MEASURED, 04:13:37.72): `412 mapping calls ... waited 58.98 ms (longest 17.69) ... held at most 7384.05 ms; 0 page-mapping copy batches as 0 ranges; 15 urgent guards' takes found it held, waited 0.10 ms; 0 protection changes over 50 ms`. The next second (38.72): 12,816 calls, **waited 7634 ms (longest 7383.66)**, 25 batches. The 04:13:29 line (3.5 s) says held 2753 ms with 1 batch of 263 ranges, and the 30.11 line says waited 3238 ms (longest 2764.89).

Reading (the line is said only when a mapping call ends, at most once a second, CODE map_decouple_say):
1. **One mapping call held PHYSICAL for 7.38 s** (MEASURED: the longest waiter in the next second waited 7383.66 ms, equal to the hold). The 412 calls were done in the first fraction of the 7.6 s, then nothing ended until 37.72; no log line of any thread appears between 04:13:30.27 and 04:13:37.72 either (MEASURED: the log is silent for 7.4 s).
2. **Not a CopyPageMappings batch** (MEASURED+CODE): a batch counts itself at its start (`map_decouple_batch`, watch.rs:2879), and the window has 0. The holder is a single call: `XMemMapPhysicalPages` / `Scatter` / one `map_alias`. The 2.75 s hold at 04:13:29 had 1 batch of 263 ranges in the window, so that one may be a batch (GUESS).
3. **Not the guards' lock** (MEASURED): the mapping call's notices take the guards' lock "urgently"; 15 such takes waited 0.10 ms in total. **Not a protect** (0 over 50 ms). The 04:09:51 line (hold 1034 ms) is different: 113 urgent takes found the guards' lock held and waited 1034.85 ms, longest 1033.56 ms = the hold, so that one **was** a wait for the guards' lock (MEASURED). The 04:09:58 hold (1287 ms) had 0 urgent waits and 42 calls: same shape as the 7.4 s one.
4. What a call does under PHYSICAL (CODE xmem.rs:1522-1590, 2275-2360): `unmap` (UnmapViewOfFile2 with MEM_PRESERVE_PLACEHOLDER, split via VirtualFree), `show` (MapViewOfFile3 with MEM_REPLACE_PLACEHOLDER), `commit` (VirtualAlloc MEM_COMMIT on the view; on failure `trim_spare_all` and retry), then the notices (`title_memory_remapped`, `title_memory_view`, `allocclass::forget_within`). With 0 of the lock-and-notice causes left, **the 7.4 s is inside a Windows call or a page touch** (MEASURED by exclusion; which call is GUESS).
5. **Does a hard page fault under the lock fit? Partly.** The page-table map and bookkeeping (`physical.views`, `shown_mut`, our own heap) are touched under the lock; our process had working set 15.3 GB against 23.9 GB private, free memory 0.6-1.3 GB (MEASURED at 04:13:24-58), the system at 18-37k pages/s and 2-3.9k reads/s. A fault there is a soft fault or a decompress from the compression store in microseconds, or a disk read in 0.1-1 ms. Seven seconds needs thousands of serial misses in one call, which a map/unmap/commit does not make by itself (GUESS). The fitting reading is: the kernel call itself waits on the memory manager (working-set / address-space / PFN contention with the trimmer, the compressor and 17.5M-19M faults, 87k faults/s in the 30 s before: MEASURED pf counter 14.9M at 04:12:53 to 17.5M at 04:13:24), not our code reading a cold page. HOLDER-2 (run 225603) found the same class: a title thread inside NtProtectVirtualMemory for 4.2 s while "ready, not run" (CPU starvation or memory-manager contention, not told apart). Not settled here.
6. **Builds** (lock log `locks\log.jsonl`, PC clock): no slot was held 06:11:48-06:15:53, so **nothing granted by tools\lock overlapped 06:13:29-06:13:37** (the 7.4 s and 2.8 s). At 06:09:51 and 06:09:58 (1034 / 1287 ms) slot 3 `byte-store` (cargo test --release victory-gpu card_condrace, granted 06:06:48, released 06:11:48; its earlier runs took free memory from 15 GB to 4.7 GB) was running and `wcnb-keep` had ended at 06:09:45. So tests may have added to the memory squeeze for the two small ones, not for the large ones. Processes started outside tools\lock are not seen. Also at 04:08:45-04:09:19 the game itself went private 9.8 -> 18.1 GB and free 3.4 -> 0.38 GB (world load), before any hitch.

Naming the holder next run (all in this exe, all off in this run's env; counters are log-only):
| Switch | In exe | In this run | What it names |
|---|---|---|---|
| `VICTORY_FREEZE_HOLDER=1` + `VICTORY_FREEZE_HOLDER_STALLS=5` | yes (strings in victory.exe; `victory-hle\freeze_holder.rs`, `victory-gpu\holders.rs`) | no (no stall lines) | at a stall over 2 s: who holds the views' lock, the `file:line` it took it from, the hold, and the thread's stack (the HOLDER-2 method; the stack shows which Windows call) |
| `VICTORY_DSTORAGE_LOG=<file>` | yes | no (run dir has no dstorage log) | `M` lines per second: unmap / split / map / commit ms of the host calls. A hold with 0 host-call ms = notices; with all of it in one call = the kernel call |
| `VICTORY_FREEZE_COUNTERS=1` | yes | no | per second: hard faults, faults, thread states, waits (shows paging in the frozen second) |
| `VICTORY_STREAM_TRACE=1` | yes | no | streaming request timing (secondary) |

## 2. The hitching / streaming fixes

"Judged" = a verdict in WORKBOARD / MAX notes. Memory pressure needed = the fix only does something when memory is short.

| Fix | In this exe | On in this run | Live / launch | Judged | Memory pressure needed | Picture risk |
|---|---|---|---|---|---|---|
| map_decouple (3) | yes | **yes (3)** | live (perf.rs) | level 3 "huge" (user 12-01 00:55); one-run A/B 22:43-22:52Z: worst frame 248 vs 508 ms, not a lock fix for a call's own hold (MAX-FREEZE-LOCK-1 stop rule) | no | none seen |
| map_first | yes | **yes** | live | no stand-alone verdict (batch6 mosaic A/B 11-30 04:43 inconclusive; kept on) | no | low |
| stream_first | yes | **yes** | live | as map_first | no | low |
| DSTORAGE_RT_WORKERS=3 (with PRIORITY=below) | yes | **yes** | launch | no stand-alone verdict | no | none |
| show_new_only | yes | no (0) | live | **OFF by the user (flicker). Never propose.** | no | flicker |
| guard_lock_split | yes | no (0); level 3 already forces the same fault-opened-outside-the-lock path (log: 573 opened outside, 2 under) | live | 11-30 20:51: less waiting, no frame gain, "looks okay", off by default | no | none seen |
| open_unlocked | yes | no | live | 0 opens in our game (08:39 note): path unused | no | none |
| port_guard | yes | no | live | batch10 15:22: NEUTRAL | no | none |
| land_free (#3753) | yes | no | live | batch8 08:39: NEUTRAL. It is the lock-free landing bitmap; **it does not trim memory** (MAX-LANDFREE-1 s0a). The trimming is `VICTORY_AUTO_TRIM` (#3749), a separate switch in the same branch | no | none |
| VICTORY_AUTO_TRIM (EmptyWorkingSet) | yes (autotrim.rs) | no | launch | not judged; the note says do not judge it with the default 2560 MB line here; free memory sits 0.3-2.6 GB, so it would trim every 8 s | yes | none, but trimmed pages fault back in on title threads: a hitch risk. Not for this run |
| sweep_aside | yes | no (0) | live | not judged (batch11 built, never A/B'd for hitches) | yes (targets #3951: the sweep's trimmed spares under memory pressure; MAX-BURYASIDE-1) | none expected (release delayed by 16 submissions) |
| bury_aside | yes | no (0) | live | not judged | yes (same) | none expected |
| title_raise | yes (title_raise.rs) | no (0) | live | not judged. Targets the HOLDER-2 case: a below-normal title thread holding our lock waits for a CPU. This run sets DSTORAGE_PRIORITY=below | no | none (priority only, inside our locks) |
| texture_fresh_first | **no** (grep 0 in source and exe; ours already serves "again" before "fresh"; port queued, WORKBOARD l.1684) | - | - | no | no | unknown |
| TEXTURE_SWEEP | yes (resource.rs; default ON, `=0` lets nothing go) | on | launch | #3512's A/B (sweep off removed 650 ms/s stalls on one card) never run here | no | `=0` keeps copies longer = more card memory |
| DEFER_LIST_RECYCLE (#4109) | **no** | - | - | no (scout pick, TEST-FIRST) | no | unknown |
| texture_keep_free (#4005) | **no** | - | - | no (scout WATCH, for 8 GB cards) | yes | unknown |
| LIBRARY_SAVE_S=300 | yes | yes | launch | the saves ran at 04:12:10 (502 ms) and 04:17:11 (556 ms), **not** at any hitch | no | none |
| TITLE_PREWARM_COUNT=3584 | yes | set, but **made 0**: "finished ... reason=pressure" at 04:07:10 with 2904 MB available (stops under 3 GB) | launch | HOLDER-1 candidate 5; it can not help here as set | yes | none |
| MAPPED_SHARE / WAIT_RESIDENT | yes | no | launch | MEM1 "~0" in steady play | no | none |
| PRESSURE_PHYSICAL=1 | yes | yes | launch | on in all launchers | - | - |

Note for the table: sweep_aside and bury_aside are the only two switches here that act under memory pressure and have never been run. title_raise is the only one aimed at the stall class HOLDER-2 found. None of the judged-neutral ones is needed.

## 3. The memory side (existing switches only)

State (MEASURED, this log, "memory limits" lines): 04:08:45 private 9.8 GB, free 3.4 GB; 04:09:19 private 18.1 GB, free 0.38 GB, PC shared 4.2 GB; 04:13:24 private 24.3 GB, working set 15.8 GB, free 0.97 GB, commit 65.6 of 97.2 GB, card 8.5 GB, PC shared 5.5 GB; 04:13:58 free 0.59 GB. The title's own heaps are the biggest block and the contract allows them (MAX-MEMORY-1 P1: ~8.4 GiB in S), so they are not cut.

What could shrink without a picture change, per MAX-MEMORY-1 P2 (RAM freed, not private; census of other runs, not this one):
1. `VICTORY_WINDOWS_BAR_MB=1536` (windows in card memory the CPU writes, no PC-side copy): -1.3 to -1.7 GB RAM. Risk: card % goes up (the 68 % tier let-go), one tester set with it showed T-poses/black textures (never bisected); our one sample on dev.20 was frame-time neutral, no picture complaint; [Vice-Tay #278](https://github.com/TaynanGT/Vice-Tay/pull/278) measured free 0.7 -> 3.6 GB. The only cut that is big enough to change this run's 0.6-1.3 GB floor.
2. `VICTORY_WINDOW_KB=256` + `VICTORY_WINDOW_TAILS=1`: -0.8 to -1.1 GB; never run in a game; refresh changes. Not for this run.
3. `VICTORY_LOW_RAM=1`: not recommended (frees 24-132 MB, more let-go and re-make).
4. `VICTORY_AUTO_TRIM`: see table: it moves pages out, they come back as faults on title threads; not a cut.
5. Already on: TEXTURE_HELD_CAP=128. Other programs (13 GB used by others before the run in MAX-MEMORY-1): close them; free before the next run decides more than any switch.

Whether paging is the cause: **the numbers fit paging better than a lock bug.** The holder is a single call inside Windows with no guards wait and no protect, at free memory under 1 GB, 87k faults/s, a 3.9 GB compression store. No lock switch shortens a call's own hold (MAX-FREEZE-LOCK-1). Not proven: the Windows call is not named in this log.

## 4. The fix set for one run, and what it must show

Settings (launch env unless "live"):
- Names the holder (no picture risk): `VICTORY_FREEZE_HOLDER=1`, `VICTORY_FREEZE_HOLDER_STALLS=5`, `VICTORY_FREEZE_COUNTERS=1`, `VICTORY_DSTORAGE_LOG=<run dir>\dstorage.log`.
- Fixes already built, not on: live `title_raise=1`, `sweep_aside=1`, `bury_aside=1`. Picture-neutral by design.
- The memory arm: `VICTORY_WINDOWS_BAR_MB=1536`. Picture risk is the tester's T-pose report; put it in the run only with the user's word, otherwise leave it out of run 1 and add it if the stall lines point at paging.
- Same exe, same save (open-world free-roam copy), same route (load, drive the same streaming stretch as 04:09-04:14Z), tools\lock idle for the whole run (`wait-idle --gate 20`), other programs closed. Do not add `show_new_only`.

What the run must show:
1. Stall lines (over 2 s) with the holder, its `file:line` and stack. If the stack is in Mapview/Unmap/VirtualAlloc/NtProtect with the thread "ready, not run": priority/CPU (title_raise should cut it). If it is in a wait on I/O or a page fault: memory (WINDOWS_BAR arm).
2. Count of "views' lock held at most" over 1 s and frame gaps over 1 s per 10 minutes against this run's 17 of 148 seconds over 50 ms and 7.4 / 2.8 s gaps; free memory floor (this run 0.2-1.4 GB).
3. The `M` lines: whether the stalled second has host-call ms or none.

Control: live A/B inside the run for the three live switches (title_raise, sweep_aside, bury_aside: off / on / on / off, 5 min each, same stretch); the leg with them off is the control, and this run's log (same exe) is the second one. A zero stall count proves nothing unless the same route in the control leg hitches; must-fail case: the control leg must show at least one hold over 1 s. The memory arm has no live control (launch-only): compare free memory floor and hitch count against this run and the control leg.

Not checked: the thread that held PHYSICAL (no stall report in this exe's env), which Windows call it was in, what the 2.75 s hold at 04:13:29 was (batch or single call), whether the second `byte-store` test run overlapped the 04:09:51 hold, and exe ad223dcc against build-wcnb HEAD (play-coolfox\victory.exe is 530f5701..., the log says emulator d4d0f46df).
