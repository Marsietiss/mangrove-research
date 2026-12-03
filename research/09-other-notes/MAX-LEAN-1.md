# MAX-LEAN-1: what the `diagnostics` feature costs, and a lean exe for the A/B

Commit 02257a00f (0.3.0-dev.1 release head). Worktree `build-max-lean`, branch `exp/max-lean` (no code change; it built without diagnostics as is). Nothing pushed, game never launched. Written 2026-11-30 00:15.

## Result in four lines
- Without `--features diagnostics` the exe is 12.8 MB instead of 17.7 MB. The cfg sites: 706 lines in 6 crates (victory-gpu 670, victory-hle 15, apps/victory 10, victory-loader 8, victory-shader 2, victory-core 1).
- Hot-path items found (all compiled out lean): a clock read pair plus 4 counter updates around **every recorded list call** (`list.rs with_state`, `copystat::recorded`), the **counting global allocator**, a `capture::op` check and `note_op` closure per recorded command, flicker/skip-hash checks per draw (`is_skipped`, `flicker::epoch`), and a stack of timers/atomics in the submission, refresh, watch (guard fault) and texture paths. Nobody has timed the sum; Flamingo's 9% is the only number.
- `get_stats` keeps `ms_per_frame`, `draws_per_frame`, `preparing_ms`, `gpu_wait_ms`, `perf_switches`, pace, vram, ram, position. The F8 menu, `set_switch`, `teleport`, `press_keys`, time-of-day and the frame pacing lines also work. Lost: the `split_*` fields, `capture_frames`, PNG screenshots (BMP instead), most counter lines and all debug/trace log lines.
- Lean exe ready: yes. `play-coolfox\mangrove-max-lean.exe`, sha256 `62133414d9e18b1d21504bae5e552cc68fef94dad65868d2796f3291d11111ca`.

## 1. Audit: what `feature = "diagnostics"` turns on

Feature chain: `victory` -> victory-core, victory-hle (also pulls `windows`, victory-gpu, victory-loader), victory-loader, victory-shader. `cargo build -p victory` builds none of it. (The "Yes, already lean" answer in FLAMINGO-PICKS.md:40 is wrong: every shipped and measured exe so far has the feature on; the released exe's version string says `pub/0.3.0-dev.1, diagnostics`.)

Cost class: D = per draw / per recorded list call (tens of thousands a frame), S = per submission or per texture/buffer refresh (dozens to thousands a frame), F = per frame, s = per second or once.

| Group | Where (victory-gpu unless named) | What it does | Hot path | Class |
|---|---|---|---|---|
| Counting global allocator | `copystat.rs:432` `#[global_allocator] Counting` | 2 atomic adds on alloc and on free, plus a 64-slot scan for blocks of 32 MB or more, for the whole process (every thread, title threads included) | all allocation, incl. per-draw Vec/Arc | D (every allocation) |
| Clock reads around every list method | `list.rs:154 with_state` -> `copystat::recorded` | `Instant::now` + `elapsed`, `timeline::called`, 2 counter adds, 2 thread-locals, a mutex every ~2 ms of recording | every call the title makes on a command list that records | D, the heaviest item |
| Per-draw checks and tracing | `draw.rs` (91 sites): `self.trace("draw")`, `note_op(\|\| op_text...)`, `pipeline::is_skipped`, `flicker::epoch` + `flick.add`, `flicker_skip`, `capture::note_target`, `note_first_read`, `wide_write` | atomic loads and hash lookups per draw/dispatch; closures that build strings only when capture/DRED is on (the `capture::op` guard reads `queue::presented()` and `listed(frame)` first) | prepare_for / draw / dispatch / indirect | D |
| `note_op` / `capture::op` markers | `list.rs`, `queue.rs`, `queue/behind.rs`, `host.rs note_op`, `texture.rs` | per recorded command: a runtime check (`dred_on`, `capture::listed`) | recording | D (cheap each) |
| Per-part timers in submission | `host.rs`: `Split::begin/part` (16 parts), `SPLIT[]`, `called`, `snapshots`, `copystat::submission_begins/ends`, `timeline::sent/ticks`, `card_waited` | 20-40 clock reads and atomic adds per submission; `stamps` (GPU timestamp queries) | execute / submission (about 40 a frame per `card_clock_line`) | S |
| Refresh / copy / compare timers | `host.rs` 11774-12960 (`refresh`, `flush`, `SpreadTimed`, `FLUSHES`, `REFRESH_SPLIT`), `copystat::range/compared/add(C::...)`, `shadow.rs` (`BackSyncUs`, `scanning`), `texture.rs` (`TexUploads/Watched/Hashed/Changed/Hot`), `descriptor/host.rs` (`DynamicAsked/Ns`, clock per dynamic-slot search), `place.rs` (constant snapshot allocation timer) | an `Instant` pair and 1-3 adds per refreshed range, per texture, per descriptor-table ask | per refresh | S (thousands a frame) |
| Write-watch / guard fault path | `watch.rs` (55 sites): `waited()` lock-wait timers, `tally(...)` x14 atomics, `Instant` around `guard()` and `VirtualProtect`, `slow()`, `WANTED`, `VIEW_SKIPS`, `faultbook::note` (a locked journal of every ask/take/known range) | per write-watch asking and per protection change; the fault handler itself is not timed, but the asks that follow it are | per fault / per ask | S to D (faultbook::note takes a lock) |
| Per-second counters / summary lines | `Meter::lines`: `spans::line`, `split_line`, `log_blame`, `watch::slow_asks`, `pipeline::take_drops`, `crate::deser::report` (every 5 s), `copystat::log`, `panel` (overlay, `p.panel.draw` each present) | formatting and draining of ~10 extra lines | once a second | s (negligible) plus `panel.draw` per present (F) |
| Extra hashing / compares | `pipeline::flicker_hash`, `twin_peek`, `TWINS` list; `memory.rs` `trace`/`dump` (`m.trace.dispatch`, `m.dump.built` entry per dispatch); `book::root/made/check` (runtime-gated by `book::on()`; `descriptor/host.rs` allocates its `written` array only then) | a HashMap entry per built memory range and a trace call per dispatch in `memory.rs` (compiled in, runtime-gated inside `trace`) | per dispatch | D (small) |
| `VICTORY_AB` live A/B | `ab.rs`; `toggled!`/`opted!` macros (`switch.rs:26,58`), `ab::pick` calls (~20 sites) | each switch read goes through `ab::bit/on` (an atomic load per read) instead of a `OnceLock<bool>` | every switch read in the hot path | D (an atomic load, tiny) |
| Log level cap | `victory-core/logging.rs:14` | lean caps logging at INFO (debug/trace statements are compiled to nothing); diagnostics keeps DEBUG/TRACE callsites live (a disabled debug! is one cached-interest load) | `frame.rs wait` `tracing::debug!(... "frame wait")` per frame wait, `Meter::frame` `debug!("present")` | F |
| Frame wait counters | `frame.rs:375` `copystat::add(PaceWaits/PaceUs)`, `copystat::presented()` in `Meter::frame` | 3 adds per wait, one `now_us` per present | per frame | F |
| Fence/queue timeline | `fence.rs` (`timeline::polled/told`), `queue.rs` `timeline::title_thread`, `presented`, `faultbook::frame`, `frame_ends`, `blinks` (a mutex per resource state note) | a clock read and a record per fence poll/set and per Present | per fence call | S |
| Debug tools only | `capture.rs`, `flicker.rs`, `replay.rs`, `popwatch.rs`, `ab.rs`, `book.rs`, `deser.rs`, `grab.rs`, `faultbook.rs` (modules), `victory replay` subcommand, `victory_hle::modules::audio::capture`, `gameinput kbm::Script` (`VICTORY_KEYS`), `loader` `stacks`/`profile`/`save_on_crash`, `VICTORY_SHADER_LOOP_LIMIT`, `VICTORY_XMA_DUMP`, `VICTORY_MAP_THREADS` A/B | code and data only; nothing runs unless an env var is set, except `gameinput` `kbm.keys()` polled each input read | n/a | none (one call per input poll for `kbm`) |
| Shader cache key | `victory-shader emit/mod.rs:286 translation_fingerprint` pushes `cfg!(feature = "diagnostics")` | **a lean exe has its own translated-shader cache keys: its first run translates everything cold** | startup | one-off, but it wrecks a naive first A/B |

Honest limit: I did not count call frequencies per frame; the hot-path calls (`with_state`, allocations, `draw.rs`) are the only ones I expect to matter, and the allocator is probably the largest by volume. The A/B decides.

### Log targets of the release launcher (`VICTORY_LOG=warn,...=info`)
Targets at info: `victory_gpu::{bufpool, host, pipeline, lazy, device, deser, frame, list, queue, copykeep, descriptor, copystat}`, `victory_hle::{mousehook, controls, modules::dstorage}`.
- Almost all `info!` sites in list/queue/descriptor/copykeep/pipeline/frame/lazy/device are events (once, first 8, state change); I found none that formats per draw. In a diagnostics build, `deser` and `copystat` are only compiled in with the feature (no lean output for them).
- The per-frame class is `host`: `Meter::lines` (host.rs:13579-13800) runs once a second and makes 15-25 `info!` lines of counters (indirect, a0, shadow, bufpool, descriptor sync, perf, tile_lists, guard lock, late, behind, streamline, card clock, ...). The counter drains (`swap(0)`) and `crate::*::line()` calls run first and unconditionally, even when the line would be filtered out; the format arguments run only if the level is enabled. Cost: once a second, tens of microseconds. The per-5-second block adds more. This is not a frame-time item.
- Lines go to stderr into `victory.log` (`>> victory.log 2>&1`): a file write per line, once a second.
- `VICTORY_TIMER_LOG=1` (`frame.rs mod pace`): on every frame begin (title's origin wait, `FRAME` token) it takes a `Mutex`, an `Instant::now`, a band increment; every 5 s it logs one `frame pacing` line. One lock + clock read per frame. Negligible (microseconds a frame) but nonzero and the same in lean and diag. It stays on in both A/B launchers.

## 2. What breaks without diagnostics

| Thing | Lean build | Source |
|---|---|---|
| `get_stats`: `fps`, `ms_per_frame`, `preparing_ms`, `gpu_wait_ms`, `draws_per_frame`, `age_s` | **kept.** They come from `Meter::lines` (always on) -> `modmenu::publish`. `drawn()` (draw counter) and `SUBMISSION_US` are unconditional. | host.rs:13518-13617, modmenu.rs:106 |
| `perf_switches`, pace p50/p90/p99/over33.., vram, ram, frames_begun, player_x/y/z, `desc_copy_*`, `pso_queued/pso_compiling` | kept (pace needs `VICTORY_FRAME_PACE=1`, as before) | modmenu.rs:860-930, pipeline/make.rs:618 |
| `split_*` fields (`split_write_watch_ms`, `split_list_steps_ms`, `split_refreshes_ms`, `split_copies_fills_ms`, ...) | **read 0.** They are filled by `split_line` (diagnostics). `prep_copies_ms/prep_textures_ms/copy_back_ms` are set from `PREPARING[]` in the Meter; some of those adds are in diagnostics blocks, so check the first lean run. | host.rs:12045 |
| F8 mod menu, `set_switch`, `teleport`, `get_position`, `press_keys`, `set_time`, time-of-day, memory read/write | kept (no gating; `VICTORY_MOD_MENU`, `VICTORY_CONTROL` are runtime env) | modmenu.rs, control.rs |
| `screenshot` | kept, writes BMP instead of PNG | control.rs:531 |
| `capture_frames` | **breaks**: returns "needs a diagnostics build". `tools-victory\sample_spot.py` calls it as its last line: the sample table has printed by then, the script then dies with RuntimeError. Wrap it or ignore the last traceback. | control.rs:440 |
| Frame pacing lines (`frame pacing: times between frame beginnings`, `frame pace per second:`), memory lines | kept (pace logging is plain `info!`; the pace line also calls `deser::report` only in diag) | frame.rs, host.rs |
| debug/trace log lines, `copystat` lines, `deser`, `spans`, `split`, blame, `panel` overlay | gone (logger caps at INFO) | logging.rs |
| Smallest always-on source of ms/frame and draws | `get_stats` already; second source: the 1/s `victory_gpu::host` frame line (the `Meter` line) and the 5 s `frame pacing` line with `VICTORY_TIMER_LOG=1` | no change needed |
| Shader cache | lean has different cache keys (fingerprint contains the diagnostics bit): first lean run translates shaders again (the same `VICTORY_CACHE_DIR` holds both, they do not clash) | emit/mod.rs:286 |

## 3. Build

- Worktree: `build-max-lean`, branch `exp/max-lean` = 02257a00f, clean, no commits.
- Lean: `cargo build --locked --release -p victory` with `CARGO_TARGET_DIR=build-max-lean\target`, low priority, under BUILD-HOLD. Finished in 39.5 s (40 `victory-gpu` warnings, dead code that diagnostics normally uses; no errors, no source edit). Log: `build-max-lean\lean-build.log`.
- Lean exe: 12,825,600 bytes. `play-coolfox\mangrove-max-lean.exe` (+ `.pdb`, 47.8 MB), sha256 `62133414d9e18b1d21504bae5e552cc68fef94dad65868d2796f3291d11111ca`. Version string: `02257a00f` `exp/max-lean`, no ", diagnostics".
- Diagnostics side: **not rebuilt.** The released exe is used as is: `play-coolfox\mangrove-max-lean-diag.exe` = byte copy of `release-0.3.0-dev.1-final3\Mangrove-0.3.0-dev.1\play-coolfox\victory.exe` (17,738,752 bytes, sha256 starts `d6959e01`, full `d6959e01e6e9a3b4b8ea9e6f01ddd91ef1c899ca54078e8cd3111e9ac41fce6c`, version string `02257a00f` `pub/0.3.0-dev.1, diagnostics`). Same commit, built in another worktree/target dir; to get a path-matched pair, build `--features diagnostics` into `build-max-lean\target-diag` (about 1 min) and swap the file.

## 4. Launchers and the A/B

Base: `Play-rel03-guardlock-test.cmd` (newest rig launcher for 0.3-era builds, same switches as the release's `Play-mangrove.cmd` plus guard-lock split and the rig's mod addresses, existing save, `cache-0.2.0-dev.6`). Its VICTORY_LOG (warn + info on 15 targets, as the release) and `VICTORY_TIMER_LOG=1` are unchanged in both new launchers. Note it is "not a release test" (HANDOFF-16.md): guard lock on, no first-start settings; fine for an A/B because both sides get it.

- `play-coolfox\Play-max-lean.cmd`: copies `mangrove-max-lean.exe` to `victory-mod17-run.exe` (fresh byte copy per launch).
- `play-coolfox\Play-max-lean-diag.cmd`: same with `mangrove-max-lean-diag.exe`.
- The two files differ in 2 lines (run folder name, exe name; CRLF, ASCII, no tabs). Each differs from the base by those 2 lines plus one rem line.
- Arguments as the base: `s` (Series S), second `-`, third empty (uncapped), fourth `auto` for the scripted menu keys.
- Third variant, logging cut to warn (make by copying Play-max-lean.cmd; not created): replace the two lines `set "VICTORY_LOG=warn,victory_gpu::bufpool=info,..."` with `set "VICTORY_LOG=warn"` and delete `set "VICTORY_TIMER_LOG=1"`. Compare lean+warn against lean (log/TIMER cost), then diag+warn against diag if wanted. Frame time then comes from get_stats only (no frame lines).

### Recipe (OFF = lean, ON = diagnostics; order OFF, ON, OFF, ON)
Per HOW-WE-MEASURE.md "Relaunch A/B": two launches of each, close the game fully between (`stop_session force`, no `victory-mod17-run.exe` left), no cargo/rustc running, BUILD-HOLD and GAME-LOCK taken by the one who runs.

0. **Warm-up run of the lean exe first** (discard): the lean exe translates shaders and compiles pipelines cold (cache key contains the diagnostics bit). Run it to the heavy spot and let `pso_queued + pso_compiling` reach 0 (sample_spot prints "pipelines pending"); then stop. Without this the first lean sample is a cold-cache number. The diag exe's cache is warm from the 0.3 runs.
1. Launch (lean / diag alternately), enter the save in free roam (existing save, gray screen Enter as usual).
2. Teleport to (-2058.00, -5257.83, 5.99), heading 0, `hold_frames` 120; `set_switch time_of_day 12` right before sampling; wait 20-30 s for streaming to settle.
3. Sample: `python tools-victory\sample_spot.py 12 30` (n = 12, settle 30 s): each sample taps J then L (60 ms, 2.5 s wait: stops the idle cinematic camera) then reads `get_stats`: median ms/frame, mean draws, us/draw, median preparing_ms, builds running. In the lean exe its final `capture_frames` call fails (diagnostics only): ignore the traceback after the summary line.
4. Reset the time (`time_of_day 12`) and repeat after relaunch.
5. Verdict by us/draw and preparing_ms across both pairs (OFF1/ON1, OFF2/ON2); only a difference that holds in both pairs counts. Samples with a build running or `pipelines pending` are dropped. Expect ms/frame to differ in the diag exe by its extra work only; draws should be within 5%.
6. Pictures: diag gives PNG capture, lean gives BMP screenshot only; no picture comparison is claimed here.

## 5. Open points
- The 9% of Flamingo (FLAMINGO-PICKS.md:40) is for their tree; ours is untimed.
- The lean exe misses `split_*` numbers, so a per-part attribution of any gain needs the diag exe.
- A byte-matched diag rebuild (path/target-dir) was skipped; do it if the pair differs in code size or the A/B gives a surprising small delta.
