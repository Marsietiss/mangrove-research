# LARP-RC3-COMBO-1: DLSS RR, weather progression, LARP_FRAME_RATE, LARP_AMORTIZE onto rc3 (Opus 5.5, acct 7; no game launched)

STATUS: DONE (all four features in one exe, sec. 6; tests sec. 5; target deleted at the end).

Branch `perf/larp-rc3-combo` in W\larp-rc3-combo, on perf/larp-rc3-stack **d0ea2c3** (not moved; W\larp-rc3 untouched).

## 0. Scope
All four features are carried over, each at its combo-base default. Nothing excluded.
The two GPU tests of LARP-RC3-STACK-1 (f16 every-f32, occupancy) went back to the restarted LARP-RC3-STACK-1 (MAX 20:5x board line); not mine.

## 1. Commits (oldest first)
| stage | commit | source commits | conflicts and how they were resolved |
|---|---|---|---|
| 1 RR | `b5a9299` | net diff of the combo merge e88a439 (pr/930-rr: dab82f2 23cbf20 11a7835 f28ee5a 6803c91 2390cdc 0673bb8 6d297cd a6d4060 e714409), applied 3-way | `apps/larp/src/run.rs`: rc3's `runtimes_hint` + its test module kept, `apply_denoiser_patches` appended. `crates/larp-gpu/src/draw.rs` indirect dispatch: `observe_rr_dispatch(p)` first, then rc3's `omm_bake` (Indirect); the direct dispatch reordered the same way (observe before the OMM bake, the order the combo base d541b16 has). `docs/environment-variables.md`: rc3's longer HDR rows kept, the 7 LARP_RR* / LARP_TITLE_DENOISERS rows inserted. `locales/it.json` (rc3 added Italian after the combo base): the two RR keys in English, as the other catalogs without a translation have them (else i18n test `every_catalog_is_sorted_unique_complete...` fails 552 of 554). 0673bb8's homie/main side (6 upstream commits) is not part of the net diff: rc3 is newer than it. |
| 2 weather | `a722bf4` | 19353fc | See sec. 2. `apps/larp/src/run.rs`: rc3's `larp_hle::weather::install` kept first, ours called after it. |
| 3 FRAME_RATE | `074e0f9` | 78f981d | `crates/larp-core/src/lib.rs` doc list: rc3's `runinfo` line kept beside `pacing`. rc3 test `settings::tests::a_number_field_keeps_its_variables_range` (rc3 2a22a4c, later than PR 3480's base) expected `0` refused; under PR 3480 `0`/`uncap` are the title's own no-limit cap, as on the combo base, so the test now asserts that (+ `uncap`, and `1001` refused). |
| 4 AMORTIZE | `fd625b3` | c22147c a6335ab d5703d3 673172a d541b16 | `crates/larp-gpu/src/draw.rs` (c22147c): `amortized()` added beside rc3's `omm_bake`/`omm_unrecorded` (both kept). The amortized returns of `dispatch` and of the indirect path call `omm_unrecorded()` (kind 2), as perf/larp-omm-bake cb8848e had them with AMORTIZE in context (LARP-RC3-STACK-1 had dropped that context). CARD_TIMES_ALL/_TOP come with c22147c: rc3 had neither (`git grep` 0 hits; the STACK note's "rc3 already has" was wrong). |

## 2. Weather: ours vs rc3's (which wins where, with evidence)
- rc3 (58a568f/92add2a/7a487cf, `larp_hle::weather`, `LARP_WEATHER_FIX` / F10 `weather_fix`, off): ONE hook at the weather update entry **+0x2370f50**: expired hold clear, release of script locks left behind, story season forward.
- ours (19353fc, sov87): 11 sites; one of them, `update_dynamic`, is the **same entry +0x2370f50** for the same three faults (hooks.rs doc: "clears expired/mismatched hold timers, reconciles progression-stage seasons, free-roam orphaned-lock watchdog").
- The other ten are faults rc3 does not touch: `SET_WEATHER_TYPE` persist patch (+0x3e95141, `mov r8b,1`->`mov r8b,bl`), `CLEAR_WEATHER_TYPE_PERSIST` (+0x3eb8510), `_RESET_WEATHER_OVERRIDES` stub (+0x3e8fc40), seasonal lookup (+0x2370a60), handoff to dynamic (+0x2370c10), forecast offset (+0x2370e40), day-0 wrap (+0x2370f00), Stage-2 overtime clock (+0x2371b40), clock save/load (+0x2880cb0/+0x2880d50).
- Collision check: none of those ten detour/patch byte ranges (5-9 bytes each) overlaps any byte rc3 verifies (its 23 uses, 3 entries, +0x2370e86/+0x2370e95). Without a resolution, ours would have failed its all-sites pre-check on rc3's jump at +0x2370f50 and installed nothing.
- Resolution: rc3's hook wins at +0x2370f50 (upstream-reviewed, F10 row, verifies 23 instructions; covers the same three faults). `larp_hle::weather::hooked_site()` (new, pub) says whether it was placed; ours then skips that one site and installs the other ten, logging it. With rc3's off or not placed, ours installs all eleven exactly as on the combo base.
- Switch: ours renamed **LARP_WEATHER_PROGRESSION=1** (default off, as `LARP_WEATHER_FIX` was on the combo base), because on rc3 `LARP_WEATHER_FIX` is rc3's fix. **For MAX: a launcher that had LARP_WEATHER_FIX=1 for the combo base now gets rc3's fix only; add LARP_WEATHER_PROGRESSION=1 for ours too.**
- Test: `weather::tests::the_weather_update_entry_is_left_to_the_stuck_weather_fix` (larp bin): table's `update_dynamic` == rc3's `WEATHER_UPDATE`, exactly 1 of 11 sites left when rc3 holds it, 0 otherwise (must-fail: the table moved, or a second site matched).
- 11-26 flicker note (weatherParticle CS_BeginUpdate 7f61193d, archive WORKBOARD ~L975): that was VIctory's pipeline refusal; 19353fc changes no shader, pipeline or draw path (`git grep 7f61193d` 0 hits in this tree). U_Lim only in the sense that more rain (the purpose of the fix) runs the title's weather particles more often: the 30-frame sheet in rain should be looked at.

## 3. Switch / settings table (defaults as on the combo base)
| name | values | default | live / launch |
|---|---|---|---|
| `ray_reconstruction` (settings.ini, F10 Picture) / `LARP_RR` (env, also DARNER_RR) | off / on | **off** | start (restart needed; denoiser patches once at start). Needs DLSS upscaler and `bin\dlss\nvngx_dlssd.dll`; else status says unavailable and DLSS SR runs |
| `LARP_RR_PRESET` | default / d / e / f | f | launch |
| `LARP_RR_HIT` | 0 / 1 | 1 | launch |
| `LARP_RR_REACTIVE` | 0 / 1 | 1 | launch |
| `LARP_RR_TRANSLATION` | 0 / 1 | 1 | launch |
| `LARP_RR_GBUFFER`, `LARP_RR_PROBE(_DIR)` | spec / none; frames | built-in | launch (diagnostics) |
| `LARP_TITLE_DENOISERS` | 0 / 1 | auto (RR on: spatial filters patched) | start |
| `LARP_WEATHER_PROGRESSION` | 1 = install | off | start |
| `LARP_WEATHER_FIX` / `weather_fix` (rc3's, unchanged) | 0 / 1 | off | start |
| `LARP_FRAME_RATE` | 30/40/60/1..1000, `uncap`/`unlimited`/`0` | unset (title's own) | live through settings; frame clock at launch |
| `LARP_AMORTIZE` | `fog`, `gi`, `fog,gi`, `N:<hash16>|...;...` (N 1..=4) | unset = off | launch |
| `LARP_AMORTIZE_PHASES` | seconds | unset | launch |
| `LARP_CARD_TIMES_ALL` / `LARP_CARD_TIMES_TOP` | non-0 / number | off / 40 | launch |
All rc3-stack switches (LARP-RC3-STACK-1 sec. 2) unchanged, LARP_RT_COUNTS_VRAM still ON.

## 4. Upstream (gh, read-only)
- PR 3480: **OPEN, not merged** (head 5b1cf3c0, 12-08 18:55, 3 commits). Fetched read-only: `git diff` of the PR's 3 commits vs 78f981d is identical in all 6 files, so our port IS the newest head. rc3 does not contain it (no `larp_core::pacing`).
- PR 930: **CLOSED, not merged** (closed 12-08; head e7144090 = our e714409). Its author describes a later head `102d1731` (rebased on 6e1c82a2): no env switches at all, ray_reconstruction ON by default when nvngx_dlssd.dll is present, and only the 2 reflection spatial-filter patches (shadow patches and `denoiser_histories` dropped, which a tester said removed shadow grain/flicker). That head was never pushed to the PR (not fetchable). Ported here: ours (combo-base behaviour, as the brief says). **Possibly better:** the narrowed 2-patch denoiser scope; on ours `LARP_TITLE_DENOISERS` auto already patches only `denoiser_filters` (not histories) with RR on. U_Lim: whether 102d1731's filter list is narrower than our `denoiser_filters` list is unknown without its code.

## 5. Tests (through tools\lock; logs in W\builds\larp-rc3-combo\)
`cargo check -p larp --tests`: 0 errors (check-all.log; warnings = the OMM dead code of the stack).
First pass (test-libs.log, test-larp.log), as printed:
- larp-core: `test result: FAILED. 36 passed; 1 failed` (i18n it.json, fixed in stage 1)
- larp-game: `test result: ok. 70 passed; 0 failed; 0 ignored`
- larp-gpu: `test result: ok. 619 passed; 0 failed; 34 ignored` (d0ea2c3: 590 passed, 33 ignored; +29 = rr / amortize / cardzones / frame tests, +1 ignored = the amortize device test)
- larp-hle: `test result: FAILED. 366 passed; 1 failed; 8 ignored` (frame_rate test, fixed in stage 3)
- larp-shader: `test result: FAILED. 129 passed; 1 failed; 10 ignored` = d0ea2c3 exactly (the known `ray_valid_clamps_negative_tmin...on_gpu`)
- larp (bin): `test result: ok. 120 passed; 0 failed`
Re-test larp-core + larp-hle on the final branch fd625b3 (test-libs2.log), as printed:
- larp-core: `test result: ok. 37 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out`
- larp-hle: `test result: ok. 367 passed; 0 failed; 8 ignored; 0 measured; 0 filtered out`
So vs d0ea2c3 the only failure left anywhere is the known larp-shader one (identical on d0ea2c3).

Device test `draw::amortize_site_tests::amortize_site_dispatches_are_recorded_as_before_when_off_and_halved_when_listed` on the RTX 5080 (`--ignored`, no game up):
- off (device-off.log): `test result: ok. 1 passed; 0 failed` = all 40 dispatches recorded (asserted `recorded == DISPATCHES`).
- `LARP_AMORTIZE=2:5a3295d0cae5d6da` (device-on.log; the hash the off run printed): `test result: ok. 1 passed; 0 failed` = 21 of 40 recorded (asserted `recorded == 21`): the must-differ control fires.
- Both print the side panic `larp-pipelines-0 ... shader_replace.rs:331:48` that LARP-120-2 sec. 3 recorded on the combo base (the test never opens shader_replace; not reachable by a launch).

## 6. Exe
`W\builds\larp-rc3-combo\bin\larp.exe`, sha256 **`3585248eec588c6bd5d599f07636d9eeb579c700594f7c456cd2c20fe0731885`**, 19,169,792 bytes; `larp.pdb` sha256 `1f630b6aa41b4a40198a414992ea6905df3ebc559efda309f2ba42ad84f9f416`; `SHA256SUMS.txt` and `larp.exe.sha256` beside them.
- From fd625b3 (clean tree), `cargo build --release -p larp`. My first locked build died with the session at 21:23 (no release line in the log). MAX then built the same commit in this worktree (WORKBOARD 21:2x). My second locked build (release.log, 21:25:33) found it up to date: `Finished release profile [optimized + debuginfo] target(s) in 0.13s`, `exit 0`. So this file is that build.
- Byte-identical to the exe MAX installed as Desktop\Larp131\Larp\bin\larp.exe (same sha256, checked 21:25).
- Switch names in the exe as strings: LARP_RR_REACTIVE, LARP_WEATHER_PROGRESSION, LARP_AMORTIZE, LARP_CARD_TIMES_ALL, ray_reconstruction. `uncap`/`unlimited` do not appear as strings: they are only compared in `parse_rate`, where the release build inlines them as immediates. The parser is covered by `pacing::tests`.
- W\larp-rc3-combo\target deleted after the copy (brief).

## 7. Sources
- graphify-larp (first call; graph is larp-rc2, older than rc3: dlss.rs/cardzones.rs nodes only, no rr/amortize/weather nodes) -> code read by name.
- graphify-notes: LARP-RC3-STACK-1 (the dropped AMORTIZE/RR draw.rs context), LARP-120-2 (AMORTIZE switch table, device test), LARP-RT-GRAIN-1 (denoiser background), the 11-26 flicker line.
- git: cherry, 3-way apply, conflict diffs, the PR 3480 fetch.
- gh read-only: PR 930, PR 3480 (sec. 4).
- graphify-kit: SILENT (no contract question: host-side upscaler, host hooks of the title's weather code use the title's own functions, host frame clock).
- Exa: not used (gh answered the upstream questions).

## 8. For MAX (EXPERIMENT, not run here)
1. Launch with `ray_reconstruction = on` (settings.ini, DLSS upscaler): log lines `dlss ... Ray Reconstruction: patched N title denoiser filter(s)` and the RR feature created; 30-frame sheet.
2. `LARP_FRAME_RATE=uncap` (or 120): the fps / times-between-presents line.
3. `LARP_WEATHER_PROGRESSION=1` with and without `weather_fix`: `weather: ... installed (10/11 ...; 1 left ...)` vs `(11/11 ...)`.
4. AMORTIZE as LARP-120-2 sec. 5 (it was inert there: 100 % refused).
