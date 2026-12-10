# CARD-IDLE-1: why the card is busy in time but not loaded, and the first fix (Opus 5.5, 2026-12-07 ~03:10-04:00; no game launched)

Branch `max/card-idle` in `W\build-card-idle`, from integration a53d0ebf2. Labels: MEASURED (run logs) / CODE (this tree, file:line) / EXA (web, untrusted) / GUESS. Limits: H_Lim / I_Lim / U_Lim. No millisecond claims: MAX measures.

## Answer in 6 lines
1. MEASURED (run 030100, "the card's clock" line): per 40 ms frame the card is busy ~31 ms and idle 8.9 ms with nothing of ours queued, 8.4 ms of that while the submitting thread was working. Card times (run 025524): busy 36.7 of 46.0 ms, title draws 15.6 + dispatches 16.1, flat tail of 1,654 kinds. So even a perfect feed leaves ~31 ms of card work: the card's own busy time is the bound for 16.7 ms, the idle is second.
2. S2, CODE + MEASURED: nothing on the card's queue serializes it by fences: settles 0.3 a frame (2.1 ms, CPU side), the only queue-side `Wait` calls are the put-off fills (host.rs ~12182 / ~13467, only with `VICTORY_LATE_FILLS` / learn: not set in this profile), the copy queue (copy-backs, `RELAY_COPY=1`) is never waited on by the direct queue. List structure inside the busy time: list starts 0.71 ms (244 lists a frame) + unattributed (preludes, barriers, our unbracketed lists) 1.22 ms + our passes 0.98 + our lists 0.59: ~3.5 ms. The rest is the title's draws and dispatches themselves.
3. S1, CODE: the card's draws and dispatches read the PC's memory through these binds: (a) every constant buffer of a descriptor table is copied per list into LIST SCRATCH (draw.rs:6093 `scratch_held` + `defer_constants`), and every root CBV off 256 bytes too (draw.rs:1525 `root_view` -> `fill_scratch`); list scratch chunks are UPLOAD heaps (host.rs:3240 `take_chunk` -> `upload_buffer` host.rs:18159 `D3D12_HEAP_TYPE_UPLOAD`) = the PC's memory; (b) windows of title memory made after the card passed 80 % of its budget (shadow.rs:1033 `window_mapped_for` refuses at 80 %; the run sits at 11.85 of 14.61 GB = 81 %) fall to `new_window` shadow.rs:13564 -> `shared_buffer` (CUSTOM L0 write-back, host.rs:20176); (c) list uploads with `VICTORY_CARD_STEPS=2` (host.rs:15150 `upload`: shared = L0). Title buffers have card copies (MIN_KB=64, 3,417 copies 4,067 MB, 0 refused) and vertex/index views were 0.0 MB in PC memory (card-times line, MEASURED).
4. GUESS (the census below tests it): constants read from the PC's memory at the start of the waves of nearly every draw and dispatch = latency-bound waves, low power, every kind a little slower (the flat tail). EXA (untrusted): imported/opened memory is not cached by NVIDIA cards (2-150x on small hot regions); driver L0 heaps are cached but read at bus speed on a miss; AMD's GPU_UPLOAD article: per-frame constants belong in GPU_UPLOAD (VRAM through BAR).
5. S3 BUILT: `VICTORY_SCRATCH_BAR=1` (launch, default off): list scratch chunks are made in the card's own memory the CPU maps (`GPU_UPLOAD`, host.rs:20218 `mapped_card_buffer`), same address for CPU and card, no copy, no new order. Cost side (precedent `VICTORY_SEND_BAR`: the CPU's writes through the bus took the submitting thread 8-9 ms instead of 3 for 73-93 MB): the frame line's `preparing` / `copies`.
6. S1 instrument BUILT: `VICTORY_PC_READS=1` (launch, default off): one line every 2 s, binds and MB a frame by reader x kind x pool, unaccounted, a planted-upload-buffer positive control, NOT OBSERVED kinds named.

## Scope table
| id | item | status | evidence |
|---|---|---|---|
| S1 | per-frame census of what the card reads from PC memory, by kind and reader, MB and count, unaccounted 0 | done (code census + switch-gated counter; the per-frame NUMBERS need MAX's launch) | creation-site table below; `pcreads.rs` line with positive control and unaccounted; tests below. Table buffer views, reads by address and copies are NOT OBSERVED by the new line (named in it; I_Lim: a per-draw walk of every table costs what an instrument should not) |
| S2 | list and fence structure of a frame, which serialize the card | done | section S2 from the existing lines of runs 025524 / 030100 + CODE of every `.Wait(` / `ExecuteCommandLists` site; ECL calls per title submission (cuts) NOT counted by any line (U_Lim; not added: no fence serialization found that it would decide) |
| S3 | one switch-gated change for the largest cause, tests that fail without it, on the train | done (queued) | `VICTORY_SCRATCH_BAR=1`; test `scratch_bar_puts_a_new_chunk_on_the_card` fails without the route (chunk stays PC); "largest cause" is CODE + GUESS until the census line of the launch confirms it |

## S1: creation sites, by heap type (CODE, this worktree)
| heap | site | who uses it | read by the card's draws/dispatches? |
|---|---|---|---|
| UPLOAD (PC) | host.rs:18159 `upload_buffer_once` | list scratch chunks host.rs:3240 `take_chunk` (via `scratch_buffer` host.rs:3233) and big scratch host.rs:15177 `scratch_at`; list uploads host.rs:4078 `take_upload` (CARD_STEPS<=1); staging blocks pool.rs:521; texture staging texture.rs:2318; sends host/send.rs:169 (SEND_BAR off); descriptor/host.rs:660, :2400 | YES: scratch = table CBVs (draw.rs:6093) and root CBVs off 256 (draw.rs:1525); others are copy sources (copies read them once) |
| CUSTOM L0 write-back (PC) | host.rs:20176 `create_shared_buffer` (`shared_buffer`) | windows shadow.rs:13564 `new_window`; card-copy fallbacks shadow.rs:884, :1003; title buffers' CPU sides host/title_stock.rs:285; list uploads with CARD_STEPS=2 host.rs:15150; list budget, faults memory.rs:232, flight captures host/flight.rs:471, stamps, rtreflect counts | YES for windows without a card side (root views / vertex / table views into them); copy-back targets otherwise |
| CUSTOM L0 write-back heaps (PC) | bufferheaps.rs:362 `heap` Kind::Title | title buffers' CPU sides (title_stock.rs `placed_title_buffer`) | no while the buffer has its card copy (all, MIN_KB=64) |
| GPU_UPLOAD (card, CPU-mapped) | host.rs:20218 `mapped_card_buffer`; heap_twin.rs:2548 twin heap | windows under `VICTORY_WINDOWS_BAR_MB` (3072 in the profile) while the card is under 80 % of budget (shadow.rs:1033); the 32-bit heap twin; with this branch list scratch | yes, from the card's memory |
| READBACK (PC) | host.rs:18060 `read_back_buffer_made`, host.rs:14093, host/send.rs:694, hostrt/build.rs:1635, pipeline/host.rs:1712 | copy-back destinations | written by copies, not read |
| opened title memory (PC, uncached per EXA) | inplace.rs:247-305, shadow/arch1_section.rs | `VICTORY_INPLACE` (0), ARCH1 (off) | not in this profile |
Held by kind: existing switches, not armed in run 030100: `VICTORY_OTHER_COUNT=1` (live bytes by class: windows / title buffers / staging / sends / host.rs scratch; 12-06 Series S: 2,347 of 2,895 MB named), `VICTORY_WINDOW_AUDIT=1` (windows by how made: shared / card-mapped / in place), `VICTORY_MEM_CENSUS=1`.

## S2: a frame's list and fence structure (MEASURED unless marked)
| item | per frame | source | serializes the card? |
|---|---|---|---|
| title submissions (flights) | 19.3 | 'submissions sent ahead' 030100 | each is >=1 ECL call + a Signal; cuts per submission NOT counted (U_Lim) |
| title lists | ~244 (5,431 recordings / 22 frames) | card times 025524 | list starts 0.71 ms in all |
| our lists on the direct queue | 26.4 brackets (sync list 9.8, compare 14.2, refresh from writers 2.4) | card times | 0.59 ms busy |
| our passes in title lists | 246.9 list-close passes + 5.2 host RT | card times | 0.98 ms |
| copy queue | 11.6 copy-backs, 0.11 ms | card times | no: never waited on by the direct queue (CODE: only `.Wait(` sites are put-off fills) |
| GPU-side queue waits | 0 in this profile | CODE host.rs ~12182, ~13467 (put-off fills, learn/LATE_FILLS off) | no |
| CPU settles | 0.3 a frame, 2.1 ms | 'submissions sent ahead' | CPU only |
| fence signals behind flights / memory-value waits met by bottom-of-pipe writes | 23.0 / 24.6 | same line | no card wait |
| card idle, nothing queued | 8.9 ms, 8.4 of it while the submitting thread worked | 'the card's clock' 030100 | YES: the lane feeds the card late (FRAME-SPLIT-1's lane, 84 % busy) |
| relay waiting for the card | 25.3 ms | relay line | the card is the bound for the rest |
Where I differ from FRAME-SPLIT-1: it ranked lane / pacing items; with Larp's tracers the card's busy time (~31 ms) is now itself above 16.7 ms, so a lane fix alone cannot reach 60 fps (I_Lim: card work as translated today), hence S3 aims at the card's busy time.

## S3: `VICTORY_SCRATCH_BAR` (launch, default off)
- `crates/victory-gpu/src/scratchbar.rs`: `route()` (pure): on the card unless no GPU upload heaps / over `VICTORY_SCRATCH_BAR_MB` (512) / the card's use would pass 95 % of its budget / the card refused; admission line, unaccounted 0. `host.rs:3233 scratch_buffer` is the only new branch: off = `host.upload_buffer(size)` exactly as before.
- Contracts: SILENT (where our scratch lies is not title-visible). CP-A5 kept (chunks held until their flights landed, same pool). Stricter design rule of ours: none touched. Correctness observer: the bytes the card reads are the bytes the CPU wrote at the same address, as before; NOT OBSERVED beyond that.
- Risks: GPU_UPLOAD counts in the card's own budget (11.8 of 14.6 GB used): up to 512 MB more; the 95 % line keeps it under the budget the system gives. CPU writes through the bus cost the preparing threads (SEND_BAR precedent).

## The ONE launch MAX runs (no kit question; host only)
Exe of the next train. Profile-reflect4 + `VICTORY_PC_READS=1` in both phases; phase A `VICTORY_SCRATCH_BAR` unset, phase B (second launch: launch-only switch) `VICTORY_SCRATCH_BAR=1`. Same start scene, follow camera, ~60 s each after the scene settles. Optionally `VICTORY_WINDOW_AUDIT=1 VICTORY_OTHER_COUNT=1` in phase A for the held-by-kind split.
Lines to read (target victory_gpu::host, every 2 s):
1. `card reads by memory pool per frame (VICTORY_PC_READS=1 ...)`: phase A: `control ... placed pc in N of N` (else the instrument is broken: no verdict); `unaccounted 0`; `table CBV via scratch` all `pc` (second control). The `pc` binds a frame tell what crosses the bus: if table CBVs via scratch dominate the `pc` count, S3 is the right lever; if `root SRV`/`root CBV` into `pc` (windows) dominate, the next lever is the windows' 80 % rule (shadow.rs:1033), not scratch. Phase B: `table CBV via scratch` moves to `card-mapped`.
2. `list scratch chunks (VICTORY_SCRATCH_BAR=1 ...)`: `on the card` > 0, `unaccounted 0`; many `PC: the card's budget would pass 95 %` = the card is full, the switch does little.
3. `card's clock`: % busy and 'nothing of ours queued' ms; frame line ms/frame and `preparing` / `copies` ms (cost side). Card busy down with frame flat = the lane is now the bound (FRAME-SPLIT-1 items next).
4. nvidia-smi power during B vs A: power up at the same or lower busy % = the card is loaded rather than waiting.
5. Picture: none expected to change (same bytes); MAX's own pictures at the start scene.

## Sources used
- Code graph: `graphify query` for heap creation (found resource.rs / bufferheaps / host `create`); file:line then read in this worktree (graph snapshot 12-06 is behind). CODEBASE_MAP / VICTORY_FLAGS: not opened (rg on the worktree answered the switch reads directly). Offline specs `ref/api-docs`: not used (heap pool semantics are already encoded in cardzones.rs `place_of_heap` and confirmed by the Microsoft page in the Exa results). Exa: one search (heap pool read behaviour; results named above, untrusted). Kit: not used (host-only, brief says no kit question).

## Tests (tools\lock, module only)
`tools\lock run --kind test --owner CARD-IDLE-1 -- cargo test -p victory-gpu --lib -- pcreads:: scratchbar:: scratch_bar_puts --test-threads=1` (exit 0; logs\card-idle-1-test.log): `test result: ok. 9 passed; 0 failed; 0 ignored; 2464 filtered out`. Device test on this PC's card (`super::host()` must exist: it panics instead of passing vacuously); which branch its `mapped_card_memory()` took is not printed (the run log's 'card memory the CPU maps' line said supported=yes). Must-fail cases: GPU_UPLOAD placed as pc; a bind asked and never placed (unaccounted 1); a chunk asked and never routed (unaccounted 1); the run's 81 % card use refused by the route; the chunk left in the PC's memory with the switch on. Not run: a release `cargo check` without cfg(test) (the train's check covers it); full check.py (conductor's).
