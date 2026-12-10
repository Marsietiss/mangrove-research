# LIVE-RES-3-REVIEW: independent review of VICTORY_UNIFIED_RT, VICTORY_CONSOLE_LATCH (LIVE-RES-3) and the bound on the render reset drive (LIVE-RES-FIX-2 S1) (Opus 5.5, 12-07)

Reviewer: I did not write the code under review (max/live-res3 e3bab85ef, max/live-res-fix2 c7900e872, both in integration c9350aab6).
Built here: branch `max/live-res-fix3` (worktree `W\build-live-res-fix3`, from c9350aab6), 3 commits. No game launched.
Labels: MEASURED (run log), CODE (source read, nothing executed), KIT (GDKX 10.0.26100.9661, own words), EXA (web, untrusted), GUESS. Limits: I_Lim / U_Lim; no H_Lim is claimed anywhere below.
Sources: graphify-notes (LIVE-RES history; the code graph is a snapshot older than these commits, so changed symbols were read in the worktree at c9350aab6); kit: device-type reference page and the dynamic-resolution paper (graphify-kit + the page); docs/contracts LD; Exa: D3D12 residency / video memory budget pages (Microsoft Learn).

## 1. Verdict per switch

| switch / path | verdict | condition |
|---|---|---|
| `render_resolution` row with the reset drive (`VICTORY_GAME_SETTINGS=write` + `_RESET=1`, `VICTORY_RENDER_RESET_DRIVE` default 1) | **DO NOT RUN** on c9350aab6 or any exe without max/live-res-fix3 d46bc18e7. **RUN WITH CHANGES** = with fix3, under PC-SAFETY-1 | fix3 refuses the ask on the 005405 card (2,750 MB free < 4,096). On a Series X 4K launch at the usual 11.3 of 14.1 GB the row is now REFUSED (honest, see P0-2): to see the title move, test where the card has 4 GB free (menu / before the world loads, Series S, or a lower output size) |
| `VICTORY_UNIFIED_RT=1` (S3) | **RUN WITH CHANGES**: one diagnostic arm, with fix3 0db6025c3 (per-page stale count) in the exe; not for default or any played profile | P1-1 stays open: a page taken after a write was left there gets stale bytes. The arm measures how often (count) and whether RT blinks |
| `VICTORY_RT_LIVE=1` host route with `BVH_BUILDER=1` (S1: no switch of its own) | **RUN WITH CHANGES**: same arm, fix3 in the exe | P1-2: host -> console flip leaves the host period's left writes stale |
| `VICTORY_CONSOLE_LATCH=1` (S2) | **RUN WITH CHANGES**: only with fix3 1b2ec8aa9 (never above the start console), in a Series X start (x -> s -> x) | stores into title memory; breaks a kit assumption (sec. 5); opt-in |

## 2. Findings (concrete sequence, smallest fix)

**P0-1 (fixed in fix3 d46bc18e7): the drive's done test cannot hold on the measured title, so it raised until its cap.** MEASURED 005405: at 1/1 the globals were render 2560x1440 with output 3840x2160. After reset 1 they were mode 1, render 2560x1440, output 3840x2160, block kept false. `done` needs render == output x 1/2 = 1920x1080, so it is never true. The drive raised (1 of 3) and reset 2 ran. Had the title kept going, the drive would have raised again until 3. Fix: `MOST_RAISES` 3 -> 1; done also when the render global MOVED after a reset since the ask; a named give-up (branch b2) after one raise and a reset that changed nothing. Must-fail test: `frame_reset::tests::the_measured_runaway_raises_once_and_stops` (the 005405 globals; the old drive's answer after reset 2 was a second Raise).

**P0-2 (fixed in fix3): nothing checked the card before a frame reset was asked.** In 005405 the card stood at 11,345 of 14,095 MB (80 %) BEFORE the ask. It grew to 14,404 of 14,418 MB within ~4 s of reset 1, before the reset-2 line (MEASURED from the line order). So the title's OWN first reset was already enough to fill the budget, and the raise bound alone would not have saved the PC. Fix: every change the title takes at its frame reset (`render_scale` row, F4 / port `set_choice`, presets with a reset row) is refused unless the card has `VICTORY_RENDER_RESET_HEADROOM_MB` (launch, default 4096) free of the process budget, and also refused with no reading (`liveres_ask::reset_room`). `render_resolution` also refuses a new ask while the last one is still being taken. Must-fail test: `liveres_ask::tests::a_frame_reset_needs_room_on_the_card` (the 005405 numbers are refused).

**P0-3 (fixed in fix3): no card observer in the drive; raises could be bought by repeated asks.** Fix: the drive's `Seen` carries `victory_gpu::card_memory_mb()`, a fresh DXGI local reading taken only while armed. It never creates the device (`host_made`). The drive gives up, named, on no reading, on +1,024 MB since the ask, or at 85 % of budget (`card_stop`). It does not raise for 30 frame begins after the ask or the last reset, so the growth from the title's own reset is read first (in 005405 our raise came about 2 s after reset 1). A second ask while one is driven keeps the raises and the first card reading (`arm_over`). Must-fail tests: `card_memory_growth_stops_the_drive_before_a_raise`, `a_second_ask_keeps_the_raises_and_the_first_reading`.

**P1-0 (not fixed; owner MAX / PC-SAFETY-1): PC-SAFETY-1's memory thresholds would not have fired in 005405.** Its card trigger is nvidia-smi used >= 92 % of the card's total (16,303 MB) = 15,000 MB. The process's DXGI budget topped out at 14,418 MB: 14,404 / 16,303 = 88 %. Physical available was still 1,316 MB (> 250) and commit left was 23 GB (> 6 GB). Only the 15 s log-silence rule would have fired: the log was silent from ~00:55:39 to 00:56:06. Whether that was early enough to save the machine is U_Lim. Smallest fix: add a reading against the process budget (the log's `memory limits` line, or the drive's DXGI view), e.g. card in use >= 97 % of budget for 2 readings, plus nvidia-smi >= 85 % of total. Arithmetic MEASURED from the log; the trigger values are CODE (ab.py 482-485).

**P1-1 (VICTORY_UNIFIED_RT / S3, open, I_Lim): a by-address page taken AFTER a write was left on the card holds stale bytes.** `memclass::by_address` guards only writes that come after it. With `unified_back=1` from launch, writes are left from the first frames, while the builder keeps taking new arena pages as geometry streams. Any page first written by the GPU (left) and then taken reads title memory's old bytes until the GPU writes it again. The old counter was a run-wide flag, so after the first left write it counted every page ("may hold stale bytes") and could not tell a clean page from a stale one. Fixed in fix3 0db6025c3: left pieces are noted per 64 KiB page (guards armed only, forgotten on release), so `M of them taken after a write was left` now counts only pages that hold one. Must-fail test: `memclass::tests::a_page_is_late_only_where_a_write_was_left`. Still open, and the smallest real fix: when `by_address` takes a page whose `LEFT_PAGES` bit is set, fill it from the shadow's card copy (or copy that page back once) before it is used. Next stage, I_Lim (cost: one card-to-title copy per late page).

**P1-2 (S1, open, I_Lim): the host -> console flip does not bring back what host left on the card.** While host, `unified_back` is free; at the flip `held_off` turns on for NEW writes only. Writes left during host stay stale in title memory. Title CPU readers on the console route (the reason the hold existed: upstream blink report, notes\gpu\RT-HELP-keys-i.md) and arena pages taken after the flip see them. Smallest fix: at the frame the route latches console, copy back once the pages in `LEFT_PAGES` (fix3 now tracks them), or keep the latch waiting until that copy is done. Count the pages and the MB in the `route taken` line.

**P2-1 (S1): RT-resolve pipelines are waited for only if a draw asked for one while host.** `defer()` hands a pipeline to `rtlive::twin_for` only from `ready` / `made_or_start`. A resolve program first used after the flip is made lazily, so its draws drop until it is made (counted by `dropwhy`, not waited for). It is visible at most as a short gap after the flip (GUESS). Fix: at the console ask, queue every `until_console` pipeline known to the cache, not only the ones asked for.

**P2-2 (S1, recorded by the author, I_Lim): the console builder keeps building while host** (75-161 builder dispatches a frame, MEASURED 002849). Its cost was not split from the other differences in that run (U_Lim). The next step is the author's (top-level builds skipped while host).

**P2-3 (S2, fixed in fix3 1b2ec8aa9): the latch could raise the title's answer above the console its memory was sized for.** In a Series S start, `console_mode x` wrote 0 into the cached byte. The title's 70 sites would then answer Series X inside the pools its one-shot set-up (title+0x1e1cf60) sized for S. The risk is title-side overrun or more PC memory: the same class as the 00:58 hard reset (GUESS for the size of the effect, CODE for the one-shot set-up). Fix: `direction_refusal`: an S start never goes to X; an X start may go to S and back. Must-fail test: `console_latch::tests::the_answer_never_rises_above_the_start`.

**Checked, not a finding:** `memclass::note_blocks` cannot ratchet up for the run, because releases cut `READ_BLOCKS` (memclass.rs, `memory_changed` path) and the blocks are never written to the learned file. `title_read` is correct for non-overlapping spans. The interaction with HOST-RT-REFLECT-2 is handled in integration: `until_console` is false when `rtreflect::resolve_on()`. Integration's frame_reset / hle / liveres_ask are byte-identical to c7900e872 (git diff empty). `ask_scene_fraction` has no caller in integration (DLSS-X-1 does not call it).

## 3. Reachability (site, configuration, every switch default on the path)

| site | reached by | switch defaults on the path |
|---|---|---|
| reset drive: hooks `victory_hle::game_settings::install_reset_drive` (size callback title+0x26192A0, frame begin title+0x2484313); `frame_reset::frame_begins` | `VICTORY_GAME_SETTINGS=write` AND `VICTORY_GAME_SETTINGS_RESET=1` AND build 1.0.2.1 hash; acts after a `render_scale` change | GAME_SETTINGS default off (not in canonical.json v2), _RESET default 0, RENDER_RESET_DRIVE default 1, RENDER_RESET_HEADROOM_MB default 4096 (fix3). Default launch: NOT reached (byte-identical). Positive control: boot line `game settings  render reset drive: resets counted at ...` |
| `reset_room` (fix3) | every `set_choice` / `queue_preset` of a `Takes::Reset` row after the game-settings gate; `render_resolution` set | same gates; before them the gate's own reason is given |
| `memclass::held_off_of` / guards (`by_address`, `whole_here`, `left_somewhere`) | `VICTORY_BVH_BUILDER=1` AND (`VICTORY_UNIFIED_RT=1` OR `VICTORY_RT_LIVE=1` with RT_SITES=host, HOST_RT=shadow) | BVH_BUILDER default off (canonical: not set, so the hold is not reached and unified_back=1 is already free in the canonical host-RT launch); UNIFIED_RT 0; RT_LIVE 0; UNIFIED_BACK=1 in canonical. Positive control: start line `unified_back is free with ray-traced lighting ...` / `follows the host_rt route ...` and the frame-line suffix `; ray-traced lighting (unified_rt ...` |
| `pipeline::make` `until_console` | RT_LIVE=1 (refusal None) and not `rtreflect::resolve_on()` | RT_REFLECT default off. Control: `LeftOutRtResolve` drops while host |
| `console_latch::install` / `write` | `VICTORY_CONSOLE_LATCH=1` AND hash AND code bytes at +0x75165 / +0x75194; `console_mode` row change after the static is initialised | LATCH default 0. Control: `console latch  armed: ...` or `NOT armed: <why>` |
| tools-ab `make_fast_arm` line 146 | an arm with BVH_BUILDER=1 drops the `unified_back` activation | must be updated for an arm with UNIFIED_RT=1 or RT_LIVE=1 (there unified_back IS active), or the identity gate does not ask for the line that proves S1/S3 ran (vacuous pass). Owner: MAX (tool) |

## 4. Can the 00:58 runaway repeat?

- On c9350aab6 (no fix3): **yes**, given the same arm (Series X 4K, GAME_SETTINGS=write + RESET=1, render_scale 1/2). MEASURED preconditions, CODE path.
- With fix3: the same ask is **refused** (2,750 MB free < 4,096; CODE + test). If an ask is allowed (>= 4 GB free), the drive raises at most once, only after 30 settled frames, with < 1 GB growth and < 85 % of budget, and stops at once on growth (CODE + tests). **Not bounded by us:** the growth of the title's OWN reset per allowed ask. In 005405 that was >= 3,059 MB, capped by the budget, so the true demand is unknown. Its cause is U_Lim (GUESS: our host resources for the old-size title targets are not freed when the title remakes them; LIVE-RES-FIX-2 [S2]). A config with more than 4 GB of targets could still overflow. Second line: PC-SAFETY-1, whose memory rules would not have fired in 005405 (P1-0).
- Why the machine itself went down: U_Lim (no dump). EXA (Microsoft residency pages, untrusted): a process over its local budget is frozen at intervals and, as a last resort, has heaps moved to system memory. That fits the title stall and the 30.8 GB private on a 32 GB PC, but it does not explain a hard power loss.

## 5. What the title can see, per rule

| change | rule | status |
|---|---|---|
| title's own `set` + its frame reset for `render_scale` | SILENT (no title-settings rule in docs/contracts; KIT: the dynamic-resolution paper leaves render size to the title) | kept: we ask through its own path |
| one write of 1 to the title's reset-request byte (drive) | SILENT | stricter now: at most once per run of asks, never without a card reading |
| refusal of reset rows on a full card (fix3) | SILENT; our design rule (PC safety) is stricter than any contract | the title sees nothing: the change is not given |
| `unified_back` free with ray-traced lighting (S1 host / S3) | LD-A1 / LD-A2 (one copy; after the release event the CPU sees what the GPU wrote) | **breaks** for writes left on the card (as unified_back=1 already does). **Kept** for by-address pages guarded before the write and for builder results (whole). **Breaks** for pages taken after a left write (P1-1) and for host-period writes after a flip (P1-2) |
| RT-resolve pipelines left out while host | SILENT (host-only route) | counted (`LeftOutRtResolve`) |
| cached device-type answer rewritten (latch) | no docs/contracts rule (SILENT). KIT: the device-type query reports the console MODE, which on a console changes only with a restart, so a title may take it as fixed for its life | **breaks the kit's assumption**. Opt-in; with fix3 never above the start console. Recommend a contract rule (MEM or a new SYS id) |

## 6. Log lines a run must show, and the case that must fail

Arm (one launch, MAX, PC-SAFETY-1 on, fix3 in the exe): Series X, `VICTORY_RT_LIVE=1 VICTORY_RT_SITES=host VICTORY_HOST_RT=shadow VICTORY_BVH_BUILDER=1 VICTORY_UNIFIED_BACK=1 VICTORY_UNIFIED_RT=1 VICTORY_CONSOLE_LATCH=1 VICTORY_GAME_SETTINGS=write VICTORY_GAME_SETTINGS_RESET=1` (drive default on). The `unified_back` activation must be REQUIRED (fix make_fast_arm first). Recorder on: 30-frame sheet + blink map at the RT spot (CLAUDE.md first rule).
- Boot: `unified_back is free with ray-traced lighting (VICTORY_UNIFIED_RT=1) ...`; `console latch  armed: ...`; `game settings  render reset drive: resets counted at ...`.
- Each second: `unified memory per frame (unified_back=1, ...; ray-traced lighting (unified_rt 1, host_rt route host; unified_back free): N by-address pages taken (...), M of them taken after a write was left ...`. M = 0 with N > 0 means no stale page in this window. M > 0 means P1-1 is live: report N, M and the sheet.
- `set_switch host_rt console` / `host`: `route taken ...`; the suffix route changes; sheet across the flip (P1-2).
- `set_switch console_mode s`: `console mode (VICTORY_CONSOLE_LATCH=1): the title's cached Series S answer (title+0x71b63b0) 0 -> 1 ...`; then `x` back: `1 -> 0`. Watch the `live resolution:` lines and the picture for 20 s.
- `set_switch render_resolution 1/2` (the row): expect `refused: the card has <free> MB free (...) and a frame reset needs 4096 MB` on a 4K Series X world (if so, stop the ask there: that is the bound working). If allowed: `render reset drive: ... card <u> of <b> MB ...` then `done` / `taken` or `given up: ...` with at most one `raised ... (1 of 1)`.
- **Must fail (the case):** with fix3, a second `render_resolution` ask while `asked ... waiting` shows `refused: the last render_scale change is still being taken`. A `raised ... (2 of ...)` line anywhere = the bound is broken: stop the run.
- Stop as soon as these are answered.

## 7. What I tried and could not break

- The drive with a reset arriving between our raise and our next frame begin: it waits (resets_at_raise); no double raise. CODE + test.
- The drive with the request byte set by the title itself: it waits. With the restart flag set and no request: one raise after the settle window, then the cap.
- `console_latch` refusal on another build or other code bytes (existing tests). The guard test matches MSVC's thread-safe static states (0 never, -1 being made, other = done; CODE reasoning).
- `READ_BLOCKS` growth across releases (cut on release); `title_read` correctness for disjoint spans.
- `held_off` read per declaration (`memclass::mode`), so the route flip takes effect from the next submission; no stale cached mode.
- Default path: no launch var of fix3 is read unless the row or the drive is reached; `card_memory_mb` is called only while armed; `left_somewhere` returns at once unless the guards are armed.

## Scope table

| id | status | evidence or what is left |
|---|---|---|
| LIVE-RES-3 [S1] host RT on / off live without the launch paying for it | open: reviewed, RUN WITH CHANGES; NOT RUN | author's code: unified_back free while host (CODE); fix3 makes the stale-page count per page. Left: P1-2 (flip copy-back), P2-1, P2-2, the arm in sec. 6 |
| LIVE-RES-3 [S2] console mode S / X live has a visible effect | open: reviewed, RUN WITH CHANGES; visible effect U_Lim; NOT RUN | the exact reason (cached static at title+0x71b63b0, CODE) stands; fix3 bounds the direction. Left: the arm's 20 s watch, or a static classification of the 70 sites |
| LIVE-RES-3 [S3] RT with unified_back on, bytes copied back by range, no blink | open: reviewed, RUN WITH CHANGES; NOT RUN | P1-1 open (fill late pages from the card copy, I_Lim); "no blink" NOT OBSERVED until the arm's sheet |
| LIVE-RES-FIX-2 [S1] (record: render_resolution makes the title draw at the new size, measured; 1/1 back), this brief's part "bound the drive: one re-raise per change, stop on card growth, must-fail test" | open: the bound is built (max/live-res-fix3 d46bc18e7, module tests, queued on the train); the move of the title's scene is NOT RUN / not measured | left: the arm in sec. 6 in a config with >= 4 GB card free; the title's own reset growth is not bounded by the drive (sec. 4, LIVE-RES-FIX-2 [S2]) |
| LIVE-RES-FIX-2 [S2] no corruption or hang over the change | open (not this review's build) | depends on freeing old-size targets (sec. 4 GUESS); NOT RUN |

Tests: see the WORKBOARD line `LIVE-RES-FIX-2:` (module tests through tools\lock, log `W\logs\live-res-fix3-test.log`).
