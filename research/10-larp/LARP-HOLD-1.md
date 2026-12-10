# LARP-HOLD-1: Larp's pipeline hold (menu + render phases) ported behind VICTORY_LARP_HOLD (2026-12-07)

Branch `max/larp-hold` (worktree `W\build-larp-hold`, from integration 6f21e8f5f). Opus 5.5, acct 2 (second session; the first died at the acct-5 limit with nothing on disk).
User (verbatim, 12-07 19:10): "maybe there's a reason why larp compiles everything for what feels like hours in the menu first and doesn't let you advance further"

Sources: graphify-notes (gate / prefetch / drop-reason notes: STAIRCASE-2, HOST-RT-REFLECT-2, NATIVE-RANK-1, MAX-GATE3-*), graphify-code (draw.rs `DROPPED` / `drop_for`, make.rs), then file reads for exact lines. Kit: not used. The change is host-side scheduling of pipeline making plus a longer menu / loading-screen stay; no kit rule covers how long a menu may stand without input (contract SILENT, below). Exa: not used. No D3D12 pipeline-library question came up.

## 0. First finding: the 179-186 "dropped without a host pipeline" are NOT first-use misses (MEASURED + CODE)

- MEASURED, run 20261207-190247 (`victory.log`): every gameplay frame line reads `dropped 175-264 without a host pipeline (0 being made)`. The queue was already empty at the menu (`3926 being made` at 17:02:57, `1934` at +10 s, `0` from then on).
- CODE, `crates/victory-gpu/src/dropwhy.rs:1-20` and `draw.rs:1488-1500`: the frame line's N counts every draw, mesh dispatch and dispatch the host did not run, for any of 29 reasons (`Why`, dropwhy.rs:55-150): builder-off, left-out-*, refused, wrong-kind, bind-*, ... and `pending`. Only `pending` is a pipeline still being made.
- In that run: `VICTORY_DROP_REASONS` was off, so the split was not printed. The log does show a refused compute pipeline (`host pipeline refused ... [compute 407eca669212d400]`) and a creation method that is not implemented (`slot=0x218 ... the title goes without this pipeline`). The last split with reasons on (STAIRCASE-2 sec. 1, bvh-runs 20261130-021007) was left-out RT resolve + 77-96 "builder off" + 1 refused. GUESS: today's ~180 are builder-off + refused + not-implemented. RT resolve is made now under RT_REFLECT_RESOLVE.
- Result: a menu hold cannot bring that total to 0. The brief's MINIMUM ("dropped 0 without a host pipeline") mixes in drops the hold does not touch. The arm's answer is therefore the `pending` entry of the reason line (0) plus this task's own in-play counter (section 3). Taking the total to 0 is other work: builder-off belongs to the host-RT track, refused 407eca66 to the translator, and slot 0x218 needs a creation method. Recommendation for the assigner: re-word MINIMUM to "pending = 0 and no first-use waits in play". The brief's wording stays in scope until the assigner changes it.
- Also seen in that run (rig, not code): `VICTORY_PREFETCH_ORDER` file `play-coolfox\first-use-0.4.5.txt` and `VICTORY_EARLY_SEED` `play-coolfox\early-seed-0.4.5.bin` are **missing**, so those warnings fire at every launch. The prefetch then runs unordered from the cache's own early list (5,351 keys in `bvh-runs\cache-0.4.5\pipelines\early-pipelines.txt`). For MAX: restore the files or drop the two switches.

## 1. [S1] Larp's hold and upstream's pre-build against our gates

| Larp (ref\larp-scout-20261207, a8d0dee) | Ours (build-larp-hold @ 6f21e8f5f) before this branch | What we lacked |
|---|---|---|
| Every title creation queued at once: `make.rs:1150-1158` `created` -> `queue`; plus every pipeline of earlier runs' **creation** list (84k) queued at the first creation, `make.rs:1160-1205` `listed` | At creation only pipelines an earlier run **drew** (early list, 5,351 here) or scene inputs are started: `make.rs:833-858` `early` -> `library::wanted_early` (library.rs:1388-1400). The prefetch describes the early list from the books at the first creation: `make.rs:1806-1820` (switch), `:1968-2078` `prefetch_run`. `VICTORY_EARLY_ALL=1` (library.rs:1391) starts every creation. | Breadth: Larp makes every created pipeline (graphics ones only for their blob, then released: `make.rs:140-165`, 102,687 in 43-47 s with blobs on disk, 17 GB of blobs). We make the drawn ones. Releasing after the blob is written has no counterpart here (our `Pending::made` is a `OnceLock`). That would be a separate memory-design task (I_Lim). |
| **Menu input hold**: `holding_input` (make.rs:1217-1233), set at the first creation (`:1172`), ended by `progress` once the queue has stood empty 3 s with the listed ones queued (`:1282-1361`, HOLD_EMPTY `:1233`). Read by gameinput (`larp-hle/src/modules/gameinput.rs:814`: all pads, keys and mouse buttons neutral). | None. The world-entry gate (`VICTORY_FIRST_FRAMES_WAIT`, make.rs:958-1075) and gate level 3's load hold (`VICTORY_GATE_ALWAYS=3`, `wait_hold` make.rs:3081, BY_QUIET / BY_BURST / BY_SETTLE :2750-2821) make the title's **draws** wait, bounded per frame (<= 20 s, below the watchdog). They never stop the title advancing past its menu. `gameinput/menu_gate.rs` holds input only for the mod menu. | **Lacked: ported** (hold.rs `holding_input`, gameinput.rs Hub::poll). |
| **Render-phases hold**: detour of `frame_render_phases_create` (hooks.rs:1021-1052, RVA 0x1D87EF0 in larp-game hooks.rs:1446), then `wait_until_all_made` (make.rs:1235-1265): the second batch (~23,500 after start) is made before the world starts. The watchdog heartbeat is fed meanwhile (`feeder`, make.rs:899-935; heartbeat title+0x71b6338, larp-loader hooks.rs:9-25). | None. The title's own wait for its jobs ends at once (our creations return at once). The world starts, and the gates then wait per draw. | **Lacked: ported** (hold.rs `wait_until_all_made`, `phases_hook.rs`; the watchdog is fed only when its trap bytes match). |
| Count across the top of the picture (`progress_panel`, make.rs:1363-1395) | The F6 full plate shows "(N being made)" (hud.rs:532), off by default; the caption shows fps only (host.rs:19649). | **Ported as a caption count** ("pipelines made X / Y, the title held at its menu"). The in-frame plate is not forced on (see section 5). |
| Workers raised while held (make.rs:1561-1727) | Workers + `VICTORY_PREFETCH_SLOW` (make.rs:2089-2108: slow ones at once before world entry), `PSO_BOOST`, extra workers | Not ported: our workers already take all cores before world entry. |
| `LARP_PRELOAD` (make.rs:1868): a preload-only run | `victory warm` (apps/victory/src/warm.rs, known.rs:1-19): makes every book pipeline offline in child processes into the driver cache | Equivalent exists. |

Upstream pre-build (Marvisak/VIctory main 63bcca43c, 2026-11-26): `apps/victory/src/prebuild.rs:1-14` makes every pipeline of the title's **shader pack** into the host library ahead of a run. It needs `victory-game/src/shaderpack.rs`, `pipelines.rs` and `cityhash.rs` (21,036 of 25,471 pack records fully named). Licence: that ref's Cargo.toml and LICENSE already say GPL-3.0-or-later. The brief and PROJECT.md place the xcl relicense on 11-27 (PR #3002), so the provenance of this fork's 11-26 tree is unclear: recorded here for XCL-AUDIT-1, nothing taken. Route choice: the pre-build is an offline step like our `victory warm`, extended to pipelines no run has seen. It does not hold the title, and porting it means a pack parser of ~1k lines. Larp's hold reuses our workers, prefetch, books and early list and closes S3 for every pipeline an earlier run drew, at the lowest menu wait. A warm rig's queue already empties ~20 s into the menu (run 190247). **Chosen: Larp's hold.** The pack pre-build is the follow-up for pipelines never seen in any run (a first visit to a place), U_Lim until a run counts how many such first uses remain (section 3's in-play line counts them).

## 2. [S2] The port: `VICTORY_LARP_HOLD=1` (launch; default off; unset = no title byte touched, no input changed, no thread)

Files (all new code behind `hold::on()`):
- `crates/victory-gpu/src/pipeline/hold.rs` (new): the menu hold (begins at the title's first pipeline creation, ends when the prefetch has started all it described AND the queue is empty for 3 s; `VICTORY_LARP_HOLD_MAX_S`, 600 s default, ends it at the latest, with a WARN), the scripted keys' clock (`held_for`, `script_time`), the caption count, the render-phases wait, the watchdog feed, and the in-play observer.
- `crates/victory-gpu/src/pipeline/make.rs`: `early` begins the hold (after starting the prefetch); `ready` times a lookup that finds its pipeline not made (only with the switch on); `hold_counts()` (WAITING, JOBS_DONE, LATER_FED).
- `crates/victory-gpu/src/host.rs` caption: `| pipelines made X / Y, the title held at its menu|loading screen (VICTORY_LARP_HOLD)`.
- `crates/victory-hle/src/phases_hook.rs` (new) + `apps/victory/src/run.rs`: detour of `frame_render_phases_create` (build b99f876b, 4 pushes compared before writing); the heartbeat is fed only when the watchdog's trap bytes at title+0x23cf683 match.
- `crates/victory-hle/src/modules/gameinput.rs`: while held, pads at rest (still connected), no keys, no mouse buttons. The mod menu read its keys before this point. `VICTORY_KEYS`' clock stands still while held, so the arm's scripted start is delayed, not lost.

Contract: the title sees time only: a longer menu and loading screen, as a slow console disk gives. CP / GX / LD / MEM / WT are SILENT on menu dwell and on host pipeline order. Our own rule here is stricter than the kit: input withheld at the menu changes nothing the title can read except that time passes. Not proven against the kit; this is measured by the hold's lines.

## 3. [S3] Tests and the arm

Commit: `max/larp-hold` **8639b1dde** (one commit on 6f21e8f5f), queued on the merge train (owner LARP-HOLD-1).
Must-fail module tests: `tools\lock run --kind test --owner LARP-HOLD-1 -- cargo test -p victory-gpu -p victory-hle -p victory larp_hold`, 19:30, exit 0: 6 passed.
- `pipeline::hold::larp_hold_switch_is_off_unless_asked`: unset, "0" and "" are off; the limit is clamped.
- `larp_hold_menu_hold_ends_only_when_all_made_and_quiet`: must-fail cases: still queued, prefetch not done, empty for less than 3 s; the limit ends it.
- `larp_hold_script_clock_stands_still_while_held`: must fail if the held time were ignored.
- `larp_hold_count_and_in_play_lines`: the caption count, the end line, the in-play line ("observer armed").
- `phases_hook::larp_hold_phases_hook_refuses_another_build_or_other_bytes` and `larp_hold_heartbeat_fed_only_where_the_watchdog_is`: another build or other bytes are refused; Larp's offsets are as written.
Not tested by a module test: the detour placement and the input neutralisation run only in the title (the run answers them with the two activation lines).

Arm: `W\tools-ab\exp-arm-larphold1.json` (from exp-arm-larptrace1.json): `VICTORY_LARP_HOLD=1`, `VICTORY_DROP_REASONS=1`, `VICTORY_LARP_PIECES` removed (off), one 60 s phase `larphold-on`, start timeout 900 s, recorder on. Exe / commit / sha256 / running path = `TBD-by-MAX`.
The lines that answer it:
1. `LARP-HOLD-1 menu hold ended: every queued pipeline is made, the title gets its input: held X s, made N, still queued 0` (not "its limit").
2. `LARP-HOLD-1 render phases built: the title was held X s until every queued pipeline was made (Q queued at its start, M made meanwhile, 0 left; watchdog fed K times)`.
3. In the 60 s window: `drops by reason, per frame:` has **no `pending`** entry, and the frame line says `(0 being made)`.
4. `LARP-HOLD-1 in play (observer armed ...), last 10 s: 0 lookups found their pipeline not made, 0 of them dropped, 0.0 ms waited` in each line of the window (= no first-use pipeline waits).
Not the answer: the frame line's total "dropped N without a host pipeline" (section 0).
Picture check: 30-frame sheet + blink map from the recording before any verdict (CLAUDE.md first rule).

## 4. Status

| id | status | evidence / what is left |
|---|---|---|
| S1 | done | Section 1 table, file:line on both sides. Lacked: the menu input hold, the render-phases hold and the count, all ported. The breadth of Larp's list (every created pipeline, graphics released after their blob) was not ported, I_Lim (memory design). Upstream's pack pre-build was not taken (route and provenance, section 1). |
| S2 | done | 8639b1dde, `VICTORY_LARP_HOLD=1` (launch; default off), `VICTORY_LARP_HOLD_MAX_S=600`. The count is in the window caption, not drawn into the picture (I_Lim, section 5). |
| S3 | done (handed back), NOT MEASURED | 6 must-fail tests pass. Arm `exp-arm-larphold1.json`, answer lines in section 3. The run is MAX's. The brief's literal MINIMUM (frame-line total 0) is not reachable by this mechanism: ~180/frame are non-pending (section 0). Recommended re-wording for the assigner: pending = 0 and in-play first uses = 0. |

## 5. Not done / risks

- The count is in the window caption, not drawn into the picture. Not visible in borderless fullscreen, where the caption is hidden. The in-frame plate is drawn only when the F6 plate is on; forcing it on would change the user's kept plate mode (I_Lim, a follow-up if the user wants it in the picture).
- Mouse **motion** still reaches the title while held (buttons, keys and pads do not): the menu cursor can move, nothing can be pressed.
- If memory pressure parks the early lane (`wake_workers`), the queue does not empty and the hold ends only at its limit (WARN line). Larp's design shares this risk.
- Breadth: pipelines no earlier run drew are still made at their first draw. The in-play line counts them; `VICTORY_EARLY_ALL=1` together with the hold makes every creation, but the memory is unmeasured (Larp: 11.7 GB if all kept), so it is not in the arm.
