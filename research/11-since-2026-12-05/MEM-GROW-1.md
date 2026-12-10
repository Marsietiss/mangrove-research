# MEM-GROW-1: who holds the memory in Series X + host RT, what grows, and why the frame drops to 5 fps (Opus 5.5, 2026-12-07; no game launched)

Branch `max/mem-grow` (worktree `W\build-mem-grow`, from integration 0ce95f9e8). Run read: `bvh-runs\20261207-073029-mangrove-series-x-play` (exe 0ce95f9e8, the user's Series X + RT session; switches from the log's `switches` line, env.txt not read).
Labels: MEASURED (log line, time UTC) / CODE (file at the branch) / EXA / KIT / GUESS. Limits: H_Lim / I_Lim / U_Lim. Judged by bytes held and by ms a frame, said per row.

## Scope table

| id | status | evidence or what is left |
|---|---|---|
| S1 | done for what the run's lines can say; the rest is instrumented, not yet run in a game | Table 1. Card's 13.66 GB: 6.25 GB named by existing lines. Largest grower: host RT records, 184.6 -> 1060.7 MB (+0.88 GB of the +2.0 GB card growth). Private 34.7 GB: 2.7 GB of its +6.8 GB growth is unattributed (U_Lim: the census switch was off). New always-on lines, so the next run measures the rest: `card memory by owner` (with a signed rest), `memory pace` (hard faults, kernel CPU) and a records-by-kind clause. Larp comparison: section 3. |
| S2 | done in code, tests written; tests NOT RUN (section 6: one type error found and fixed; the user's game came back before the rerun) | `VICTORY_HOST_RT_SWEEP=count|1` (launch, default off) ends rehydrated host RT records once their title memory holds other bytes. Must-fail tests listed in section 6. Bytes held: the shadow line's `records by kind` (always) and `rehydrated records swept ... ended N (MB)`. |
| S3 | done from the log, plus a recipe. Cause class MEASURED; the title-side mechanism inside it is U_Lim | The 130-200 ms frames are the TITLE's threads not submitting. The lane stands 111-148 ms a frame "at an entry not free". The card is 14-17 % busy, with "nothing of ours queued ... while the title had not submitted". Not pipelines, not new-memory waits, not texture uploads, not the card. It comes with page-fault bursts (4-9x) and streaming. Which title-side wait it is: U_Lim. One-launch recipe (plus a Tracy / WPR capture): section 5. |

No item excluded; none recommended for exclusion.

## 1. Owners (S1)

### Card's own memory (MEASURED unless marked; 05:32:10 -> 05:40:53, card's own 11,662 -> 13,664 MB of a 14.2-14.6 GB budget)

| owner | line | 05:32:1x | 05:40:5x | change | note |
|---|---|---|---|---|---|
| title buffers' card copies | `host copies in the card's memory` | 3,983 MB | 3,414 MB | -569 | 0 turned down by the cap |
| **host RT structures (records' buffers)** | hostrt shadow line `records live N in M buffers, X MB` | 184.6 MB (2,129 records) | 1,060.7 MB (4,524 records) | **+876** | grows with movement; ended by a free: 0.00-0.53 a frame, while the title's free calls reach 178.8 a frame |
| host RT pool idle | `card buffer pool ... pool holds` | ~146 MB | 188.7 MB | +43 | under its 256 MB cap |
| free room in texture blocks | `MB of texture blocks free` | 776 MB | 1,405 MB | +629 | empty room held in blocks |
| heap twin (BAR) | heap twin line `twin used` | 176 MB | 176 MB | 0 | heap 185 MB |
| host textures and targets; windows in card memory the CPU maps (BAR, cap 3072); list scratch on the card (BAR, cap 512); driver, descriptor heaps, pipelines, DLSS | NO LINE in this exe | ? | ? | ? | the new `card memory by owner` line names them |
| **not attributed** | card's own minus the rows above | ~6,397 | ~7,406 | ~+1,009 | U_Lim in this run; the new line splits it |

Not an owner: `textures from the first level viewed ... (X MB on the card)` counts SINCE THE START (made), 558 -> 3,545 MB. It is not bytes held (CODE: the line says "since the start").

### Process private (MEASURED) 27,966 -> 34,730 MB (+6,764); working set 20,040 -> 20,180 (flat: Windows trims it; free 0.6-3 GB); commit 59.3 -> 67.3 of 97 GB

| part | 05:32:10 | 05:40:53 | change | label |
|---|---|---|---|---|
| shared with the card (PC memory the card uses: upload / read-back heaps, windows, CPU sides) | 3,602 | 5,627 | +2,025 | MEASURED |
| card's own (counted in private IF the 11-25 mirror claim holds) | 11,662 | 13,664 | +2,002 | size MEASURED; that it is in private: GUESS (MEM-CENSUS-1 sec. 0 item 3; the census tests it) |
| the rest (title memory, our heaps, windows in RAM, Rust heap) | 12,702 | 15,439 | +2,737 | U_Lim: `VICTORY_MEM_CENSUS=1` (built 12-06, merged) was off |

What grows while the player moves (MEASURED):
- The card's own memory: +2.0 GB. Of it, host RT structures +0.88 GB and texture-block room +0.63 GB.
- Shared with the card: +2.0 GB. GUESS: the system moves card allocations to PC memory as the card nears its budget. Exa not consulted; the 13 `the system changed the budget` lines are the hint.
- Page faults: 16.1 -> 46.4 million.

## 2. The grower and why it never shrinks (S1 -> S2)

CODE (`hostrt/build.rs`):
- A host structure is a record keyed by the title's destination address.
- It ends in one of three cases: `crate::watch` sees an OS free or unmap of its title memory (`freed`); a later build or copy lands on its range (`put`); or a build there is refused (`stale`).
- A rehydrated structure (the console builder's prebuilt output, in place inside a drawable's streamed memory: RT-A5, RT-A6) has no prebuild. So its record's extent is the start-only 256 bytes (`extent_of`).
- MEASURED in the last window: `record extent: console size 52.35 / start only 24.23` and `rehydrates built 21.84` a frame.

The title's streaming pager gives that memory back to its own pool, then fills it again through storage reads. It never calls an OS free or unmap.
- Larp sees the release because it re-implements the pager and calls `rt::released` from it (`ref\larp-20261207\crates\larp-gpu\src\pager.rs:659/767`, `rt.rs:1183`).
- We have no pager hook (I_Lim).
- HOST-RT-REVIEW-1 B-3 predicted this leak (U_Lim at the time); run 073029 measures it.

So the records and their card buffers stay for the whole session: +876 MB in 8.5 minutes, about 100 MB a minute while moving (MEASURED rate). Nothing bounds it.

## 3. Larp (S1's comparison; CODE of `ref\larp-20261207`, GPL-3.0-or-later, read only)

| population | Larp | ours |
|---|---|---|
| rehydrated structures | end when the title's pager releases the streamed block / small page they lie in (`pager.rs` -> `rt::released`); slabs shared, leased (`Lease`) | end only on OS free / unmap or an overlapping build: never during streaming (above) |
| built structures | live in the title's BVH arena, which is Larp's own host buffer (`xmem_alloc_wc_256_or_break` / `xmem_free_bvh` detours); freed with the arena range | own buffer per record (`dest_buffer`); end on overlap (bounded by the arena's reuse) |
| positions pool | one pool, `LARP_RT_POSITIONS_MB` default 512 MB, mapped chunk by chunk (sparse) | not ported |
| measured size | "host structures were 144.1 MB in one run and 229.4 MB in another" (Larp's own comment, `rt.rs:120-127`, their PC) | 1,060.7 MB after 9 minutes, and rising |
| streaming memory | Larp's pager counts the stream pool against the title's `g_mem_stream_pool_budget` and refuses maps over it (the title's own rule) | the title's pager runs as compiled; we do not see its budget (I_Lim) |

Not compared (U_Lim): Larp's card and private totals at the same spot. There is no Larp gameplay log on this PC yet (MAX's 07:52 line).

## 4. The fix (S2)

`VICTORY_HOST_RT_SWEEP`: launch switch, read once; values `count` and `1`; default `0` = off.
- Off: no sample is read, no state is kept, nothing ends. The shadow line only gains the always-on records-by-kind clause.
- Files: `crates\victory-gpu\src\hostrt\sweep.rs` (new); `hostrt\build.rs` (`Structure::rehydrated`, `kind_text`, `sweep_tick`, `live_bytes`); `hostrt.rs` (a tick each frame in shadow mode); `CHANGES.md`.

How it works:
- Each frame it visits up to `VICTORY_HOST_RT_SWEEP_PER_FRAME` (128) rehydrated bottom-level records, with a cursor over the record map.
- A record younger than `VICTORY_HOST_RT_SWEEP_AGE` (120 frames) is left alone. An in-place rehydrate rewrites its bytes when its list runs (RT.md RT-M4: "in-place rehydrate is not idempotent").
- After that age, it reads a sample (up to four 64-byte windows over the extent) through the kernel, the way the gather reads title memory. The hash of the first sample is the baseline; later visits compare against it.
- Unreadable: kept, and counted.
- Changed, with `count`: counted as "would end", with the buffer's MB.
- Changed, with `1`: the record ends in both maps (record time and run order), but only when both still hold that very structure. Its buffer goes once no list or top level holds it.
- A new structure at the same address (different identity) starts over: young, no baseline. This is the must-fail case.
- Built bottom levels and top levels are never visited: the console's own builds rewrite their bytes every frame.

Contracts:
- GX-A10, GX-A12, RT-A12: KEPT. We end later than the console does, only after the change is seen.
- RT-A5, RT-A6, RT.md K3 ("while resident"): the console's structure IS those bytes, so other bytes there mean it is gone.
- Same rule as our emulated path's header sweep (`memory.rs`: "a packed structure is gone when title memory has no header of it any more", RT-M4 / k5).
- Host-only memory: SILENT for the title. Stricter on our side: a record is kept while unreadable and while young.

Correctness observer: the shadow line's `naming no host structure N per frame` (counted on the card, RT-MISS-1). It was 0.0-2.6 a frame in run 073029. A rise with `=1` means an ended record was still named: stop, and go back to `count`.

Holds or stores game memory: no, it frees host memory. Whether an independent review is wanted before `=1` goes into the user's sessions is MAX's call.

Not done (I_Lim): a live switch (count <-> 1 in one launch). It would touch the shared switch goldens (`switch-order.txt`, `tests/golden/switches/*`), so it stays launch-only.

Always-on counts added (no switch; S1's "add a count line"):
- hostrt shadow line: `; records by kind (MEM-GROW-1): rehydrated bottom N (MB) + built bottom N (MB) + top N (MB) + unaccounted 0 = records; structure buffers alive N (MB) = named by a record N (MB) + held without a record (lists in flight, top levels' holds) N (MB)`.
- every 5 s after `memory limits`: `card memory by owner (MEM-GROW-1) of the card's own X MB: title buffers' card copies + their before twins + windows' card sides + windows in card memory the CPU maps (BAR) + host textures the title fills + host targets and twins + free room in texture blocks + host ray tracing structures + its pool idle + list scratch on the card (BAR) + heap twin used (BAR) = named N MB + not named by our counters R MB (...)`. R is signed; a NEGATIVE R says so (an owner counted twice, or lying in PC memory).
- `memory pace (MEM-GROW-1) over the last S s: page faults N a second, of them hard (read from disk or the page file) H a second; the process's CPU U cores in user code, K cores in the kernel`. Hard faults come from the system's process list (`NtQuerySystemInformation` class 5; x64 record: hard faults at +0x10, process id at +0x50). Not answered = `NOT OBSERVED`, never 0. Positive control test: `this_process_is_in_the_system_list`.

## 5. What the 130-200 ms frames are (S3)

MEASURED, run 073029, slow stretch 05:37:52-05:38:04 (frame lines 142-170 ms, pacing mean 149-175 ms, max 356 ms):
- `the submitting thread's wall`: 148-201 ms = working 37-52 + idle with an empty line 0.0 + **standing at an entry not free 111-148 ms**. The title's Present reaches the lane 138-198 ms later. CODE (`queue/behind.rs` serve): "not free" means the first entry waits on something the title's CPU writes without a call of ours (a value the title sets).
- `the card's clock`: **nothing of ours queued 118-146 ms**, 12-18 ms of it while the submitting thread worked, **the rest while the title had not submitted**. The card is 14-17 % busy. Frame line: `on the GPU 0.0`.
- So the frame waits for the TITLE's threads. Not our lane (working 37-52 ms, the same as in 35 ms frames), not the card, not card memory.
- Not pipelines: 1-4 are "being made", and draws without one are dropped, not waited on (frame line). Their making sits inside "working".
- Not new-memory waits: 1,000 waits per 10-25 s, about 15-40 ms a second over all threads (`new memory waited for` deltas). The longest, 791.7 ms, was at 05:31:00 (loading).
- Not texture uploads: `textures` 0.1-1.6 ms a frame (one 19.7 ms at 05:35:53).
- What comes with it (MEASURED co-occurrence, not shown to be the cause):

| | slow windows | steady |
|---|---|---|
| page faults per 5 s | 365-910 thousand | 60-100 thousand |
| draws | 5,500-9,900 (moving) | 2,350 (standing) |
| rehydrates a frame | 1.25-2.1 | 0.27 |

  Physical free memory in slow windows: 0.65-1.6 GB.
- Which title-side wait it is: U_Lim. This exe logs no title-thread line. Candidates, by zone name only, from the older Tracy summary `logs\prof\reflect16-20261207-063549.txt` (start scene):
  - `streaming: a request` (the storage requests);
  - `the title's CopyPageMappings` (one took 88 ms in a 125 ms frame there);
  - `the title's XMemMapPhysicalPages`;
  - `a fault looked at` (our guard and write-watch faults);
  - `write watch: GetWriteWatch`;
  - or paging (hard faults), with 0.6-1.6 GB free.

  The `memory pace` line separates paging from soft faults; Tracy names the zone.

### The launch recipe (MAX; one launch answers S2 and S3)
- Exe: the next train with `max/mem-grow`.
- Profile: as run 073029 (Series X, host RT shadow, reflections, `VICTORY_PROGRAM_REPLACE=all`, `VICTORY_HOST_RT_POOL=1`, `VICTORY_SCRATCH_BAR=1`, `VICTORY_WINDOWS_BAR_MB=3072`, `VICTORY_HEAP_TWIN=1`, `VICTORY_READBACK_POOL=1`), plus `VICTORY_HOST_RT_SWEEP=1`. Optional: `VICTORY_MEM_CENSUS=1` (private memory by kind). The log filter must keep `victory_gpu::hostrt=info` and `victory_gpu::host=info`.
- Route: the same drive as 073029 (moving through the city for 7-9 minutes; the growth showed from 05:35 on).
- Lines, in order:
  1. hostrt shadow line, `rehydrated records swept (VICTORY_HOST_RT_SWEEP=1, ..., observer on)`: `baselined` > 0, then `changed = ended N (MB)`; both `unaccounted 0`. `NO VISITS` = no observation.
  2. same line, `records by kind`: `rehydrated bottom ... MB` flat or falling while moving (073029: total records MB rose ~100 MB a minute). `records live ... MB` should stay near the standing level (~300 MB at 05:34).
  3. same line, `naming no host structure N per frame`: must stay at 073029's 0.0-2.6. Higher: stop, and go back to `count`.
  4. `card memory by owner`: `host ray tracing structures` lower than 073029's 1,060 MB at 9 minutes. `not named` is what is still unknown; its size answers S1's rest.
  5. `memory limits`: card's own at 7 minutes below 073029's 13.06 GB.
  6. `memory pace` in each slow stretch (frame line > 120 ms):
     - hard faults high (hundreds a second or more): paging is what the title waits on, and the lever is free RAM;
     - hard faults low, page faults high, kernel cores up: our own soft faults (guards, write watch: `a fault looked at`);
     - both low: the title waits on something else (its storage, its own threads).
- Capture during a slow stretch. It needs the Tracy exe of the same train (`python -I tools\prof.py build`, if that is how it is made; MAX's call). Run `python -I tools\prof.py tracy memgrow-slow --seconds 15 --no-pose`, then `python -I tools\prof.py summarize` on it, and read per-thread busy time for the title's threads and the zones above.
- Without Tracy: `python -I tools\prof.py wpr start` at the first slow frame, then `python -I tools\prof.py wpr stop --out <run folder>\memgrow.etl` after ~15 s (hard faults by file, CPU samples of the title's threads).
- Stop as soon as lines 1-3 have three windows each and one slow stretch has its `memory pace` line (`play-coolfox\STOP-RUN`).
- Expected (GUESS): card's own 0.5-1 GB lower at 9 minutes, with no further host RT growth. ms a frame unchanged, unless the card sitting near its budget was what pushed allocations to PC memory; then the slow stretches shorten (NOT a claim).

## 6. Tests (module only, through tools\lock)

`W\tools\lock run --kind test --owner MEM-GROW-1 -- cargo test -p victory-gpu --lib -- hostrt::sweep hostrt::build::tests memgrow every_victory_variable_read_is_declared memory_line_shape --test-threads=1`.
RESULT: **tests NOT RUN.**
- Attempt 1 (~08:2x, in the gap after the user closed the game; log `W\logs\mem-grow-1-test.log`) compiled the crate up to type checking and stopped at ONE error: `records` was shadowed by a local in `build::window_line`. Fixed in a67470afc.
- Attempt 2 was queued at 08:02 by the lock clock (log `mem-grow-1-test-b.log`). A game came up again, the lock was waiting on its memory floor, and the harness says no builds while the user plays. So I cancelled it before any grant; nothing ran.
- Borrow check and the tests themselves have NOT run. The train's cargo check is the first full compile; run the command above when the PC is free.

Tests written:
- `hostrt::sweep::tests` (10):
  - the mode parses;
  - a young record is never sampled;
  - unchanged bytes never end it, changed bytes do;
  - **a new structure at the same address starts over** (must fail without the identity check);
  - unreadable is kept;
  - the windows lie inside the extent;
  - the sample sees a change in any window, and fails on an unread one;
  - the batch keeps its cursor and wraps;
  - built records are never picked;
  - the clause balances, and says NO VISITS when nothing was visited.
- `hostrt::build::tests::mem_grow_sweep_ends_a_rehydrated_record_whose_memory_changed` (Windows; real record maps, real kernel read of a test buffer). It fails without the sweep. It checks:
  - off visits nothing;
  - unchanged is kept;
  - `count` ends nothing;
  - `1` ends the changed rehydrated record in both maps, and its buffer goes;
  - a built record with changed bytes stays;
  - a record not yet in run order stays.
- `mem_grow_kind_clause_balances`: a missing kind shows as unaccounted.
- `memgrow::tests` (4):
  - the card line sums, with a signed NEGATIVE rest;
  - the pace line says NOT OBSERVED;
  - the process-list walk (a cut record = no answer);
  - positive control: this process is in the system list.

## 7. Sources
- Code graph: not queried. The sites were named by the log lines (`records live`, `memory limits`, lane wall) and found with rg in the worktree, which is newer than the graph snapshot.
- Notes: rg over `notes\` and the WORKBOARD for "records live", "rehydrat" and "xmem_free_bvh". RT-CUBES-1 (watch for growth without end), HOST-RT-REVIEW-1 B-3 (the leak predicted; U_Lim then), HOST-RT-1 (CNF's two detours). Not judged before. graphify-notes MCP not used (rg answered).
- Contracts: `docs\contracts\RT.md` (RT-A5, RT-A6, RT-A12, RT-M4, K3, k5); `GX.md` (GX-A10, GX-A12).
- Kit graph: not used. Nothing title-visible changes (host structures and counters only), and the rules above are already the kit's, in our words.
- Exa: not used. No driver behaviour is claimed; the budget / demotion remark is marked GUESS.
- Larp: `ref\larp-20261207`, read only; no code taken; the idea is credited in the commit and in sweep.rs.

## 8. Not done / limits
- The 2.7 GB private rest and the ~7.4 GB card rest are not attributed in run 073029 (no line). The new lines measure them in the next run.
- Which title-side wait makes the slow frames: U_Lim until the pace line or a capture.
- A hook on the title's pager (Larp's way) would end rehydrated records at the release, not at the next overwrite: I_Lim (title offsets, a re-implemented pager). The sweep is the cheaper route.
- Built-structure records in the title's BVH arena are bounded by reuse, but not freed at `xmem_free_bvh` (no hook): I_Lim, small going by the run's `ended: replaced 50-75 a frame`.
