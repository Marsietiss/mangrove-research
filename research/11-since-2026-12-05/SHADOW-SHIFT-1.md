# SHADOW-SHIFT-1: whole shadows shift in play — cause, evidence, fix (2026-12-05)

Branch **exp/shadow-shift** (worktree `build-shadow-shift`) from exp/darner-visual **fa5f067c7**
(= exp4 base 2ce1ceff0 + 9 off-by-default picture commits). No push, no posting, no game run by this agent.

Symptom (user, eye, 2026-12-05): the WHOLE shadow shifts or jumps out of place (not a trail), with DLSS
planes order on and off and with all six Darner switches off. Runs 20261205-012257 / 012819 (32 lists) and
013014 / 013411 (256 lists), exe 522e861d, rig `rel045-dev2-check\cause-b1-rev`.

## 0. MAX's steer, checked FIRST: UNIFIED_BACK=1 class copy-back — SUPPORTED (CODE + LOG), the exact buffer is GUESS

Which copy-backs UNIFIED_BACK=1 skips for the shadow chain's UAV writes, and whether the title reads them on the CPU:

- CODE (`memclass.rs` `leaves`, `shadow.rs:5216` `Shadow::unified_pieces`): with `unified_back` 1, every declared
  shader write of a **write-combined piece of a copy at or above the 1024 B floor** (WC_PIECES=2: any copy that
  long) and of **cached non-coherent memory** (UNIFIED_NONCOHERENT=0 in every run) is left on the card: it is
  never copied back into title memory. The title's CPU then reads the bytes from before the shaders wrote —
  for as long as the switch is on, not one frame. `memclass.rs` says it in its own doc: "NOT the console's
  contract: write-combined and cached non-coherent memory may be read by the title's CPU, which then sees the
  bytes from before the shaders wrote."
- BOARD, 12-01 (MAX-UNIFIEDBACK-1, board line 1535): "the **1.3 GB read pool is 0x2404 = wc** and #3838's floor
  (WC_PIECES=2, 1024 B) **leaves its pieces**; guards added beyond #3838: **read-blocks file** (attr-learned-6:
  the read blocks always copied back) ...". The pool the title reads GPU-written data from is exactly the class
  the rule leaves on the card, and the learned-blocks file is the only per-range guard besides `unified_alias`
  (copies under 1 MiB that another copy also holds).
- **LOG, the guard was INERT in all four user runs**: the rig's launcher sets
  `VICTORY_UNIFIED_READ_BLOCKS=%~dp0unified-read-blocks.txt`, but `cause-b1-rev\play-coolfox\` never had that
  file (rig-creation oversight; every other rig has the identical file, md5 aa764d0c...). Run 013411 log line 32:
  `WARN victory_gpu::memclass: VICTORY_UNIFIED_READ_BLOCKS: not read error=... (os error 2)`; frame line:
  `read blocks none`, `copied back as the title was seen reading there 0.00 MB`, while `left on the card` reads
  wc 23,208 MB and noncoherent 2,595 MB of declared writes per frame. The 12-04 16:54 review (COPYBACK-SRE-REFUTE-B,
  board line 3125) had already noticed "the env names a read-blocks file that does not exist, so the 0.00 MB
  title-read is unobserved" — and it was never fixed.
- BOARD, 12-04 04:1x (line 3246): `VICTORY_UNIFIED_BACK=1` was **added to this rig's settings on 12-04** (for the
  lease experiment). The user's shadow-shift reports begin on this rig on 12-05. The 12-03 exp4 eye run on the
  rig **with** the file ("read blocks on") drew no shadow complaint. Correlation, not proof (MEASURED-weak).
- CODE (shadow chain, CPU-read output): SHADOW-TILES-1 names **413a52a2 SetDirectionalVisibleBuffer** and leaves
  it out of the tile data precisely because "the CPU may read it". The TAY1 ops dump (frame-8150, op 2324) shows
  it: a 1x1x1 dispatch, a **root UAV over title 0x98be61430+0x10000 (64 KiB)** and a 4-byte table UAV
  (0x91B4C75D0). Our `root_uav` (draw.rs:2742) declares "the rest of the buffer" (64 KiB here) as the shader
  write; 64 KiB >= the 1024 B floor, so under `unified_back` 1 with no read-block guard and no alias holder the
  visibility result is **never copied back**: the title's CPU reads a stale visibility/cascade-fit input, and the
  whole shadow is placed from old data — shifted, jumping when the stale value changes. That this exact buffer is
  what shifts the picture is **GUESS** (not yet measured); the counter in section 2 names it in one run.
- Precedent that the class bites (CODE, upstream): `memclass.rs` `held_off()` holds unified_back at 0 under
  hardware RT because "testers saw the ray-traced lighting blink with it (**the first case seen of the title
  reading memory the set leaves on the card**)". The launcher text says fastcopy stretches faces and people —
  the same stale-read class on skinning data.

**Answer to the brief's question (32 lists?): YES — it also happens at 32 lists** (MEASURED, user eye: runs
012257/012819 ran `VICTORY_LATE_WAIT_LISTS=32`, same exe, same shift; MAX confirms). Lists in the air are NOT
the cause; UNIFIED_BACK=1 + the inert read-block guard was on in all four runs, and so were TILE_LISTS=both
(which demonstrably worked: `0.00 copied, 0 bytes` into tile data, 96 waits — the SHADOW-TILES mechanism is not
this bug) and LAZY_LAND/LAZY_NARROW/LAZY_HOLDBACK.

**Would the safe pair (UNIFIED_BACK=0, 32 lists) answer it in one eye run? YES.** With unified_back 0 every
declared shader write is copied back (the pre-#3838 path; the `rt`/`copyall` launchers force exactly this pair).
Shift gone in that one run = the class-rule stale read confirmed as the mechanism; shift still there = this
cause is wrong and the counter below still tells us whether any chain write was left. Note the rig file
restore (section 3) is a second, independent way the shift could vanish — to split them, read the counter
line, not only the picture.

## 1. Ruled out (this bug)

- **Lists in the air / LATE_WAIT_LISTS**: happens at 32 (MEASURED, user). At 256 the queue ran 122-210 lists
  deep, but that state changes no constant the shadow passes read that 32 does not also change.
- **Tile data going stale under title bytes (SHADOW-TILES-1)**: TILE_LISTS=both was ON in all four runs and its
  counter shows keep working (0 refreshes copied title bytes into tile data, 0 put under flights' writes, all
  left out; 68-96 fences). That mechanism also shows as 16-px tile blocks/staircases, not a whole-shadow shift.
- **Darner picture ports**: all six off in 013411, shift persists (MEASURED, user). All nine commits between
  2ce1ceff0 and fa5f067c7 are launch switches default off (CODE, git log).
- **Zero-copy code**: not in this exe (board 01:3x: ARCH1/L0/ARCH2 strings absent).
- **Dropped draws**: 161/frame + 699 indirect in 013411 is the same steady-state range as the other runs that
  day (187-239 + 67x-7xx); pipelines being made 0. Dropped shadow passes at scene starts caused the old
  "staircase at scene start" (board 00:46, 11-30), not a persistent shift in steady play.

## 2. The fix: `VICTORY_SHADOW_BACK` (launch, default off = byte-identical)

New module `crates/victory-gpu/src/shadow_back.rs` (+ hooks in shadow.rs, draw.rs, host.rs, watch.rs x4, lib.rs).

- `0`/unset (default): nothing noted, counted or changed. One `OnceLock` load per declared write at most.
- `1` count only: the shadow chain's CPU-readable outputs are noted and every declared GPU write into them is
  counted, split by what the class rule leaves on the card (the stale-read exposure). Nothing else changes.
- `2` count and copy back: what the class rule would leave inside the chain's ranges is declared for the
  copy-back whatever its memory class, so title memory holds what the card wrote. Cost: the chain's bytes are
  small (tile lists 58 KB + records 800 B + ray buffers ~2 KB + visibility 64 KiB, once per submission each):
  well under 0.1 MB/frame against the ~0.2-3 MB/frame already copied back.

Chain ranges = the noted UAV outputs of **413a52a2** (table views like the makers', and root views with
`root_uav`'s own "rest of the buffer" length, clamped to 1 MiB, most 8 ranges) **plus the tile data ranges
`tile_lists` already holds** (the makers' UAVs — cheap, and covers any chain result a CPU reads that we have
not named). Ranges go with their memory (the four `watch.rs` hooks that also carry `tile_lists::let_go`) and
the next bind takes them again.

Counter line (frame lines, `victory_gpu::host`, printed whenever the switch is on):

```
shadow chain copy-back (VICTORY_SHADOW_BACK=<mode>, SHADOW-SHIFT-1), per frame: <V> dispatches of the
visibility pass 413a52a2e694f25c; <D> declared GPU writes into the chain's outputs (<KB>), <L> of them
the class rule leaves on the card (<KB>; the title's CPU reads those bytes stale), <F> the switch forces
back (<KB>); observer: <R> output ranges held (<T> taken since the start), <tile> tile ranges held
```

Reading it (vacuous-zero rule):
- **NO OBSERVER** suffix (V=0 and no ranges): the pass was never seen / no range ever noted — the zeros say
  nothing was observed, NOT that nothing happened. (Then the hash or the noting is wrong for this title build.)
- V ~1.00/frame with R>0: observer armed. **L>0 with the switch at 1 = the stale read is happening** (chain
  writes left on the card while the title's CPU reads title memory). With the switch at 2, F=L and the bytes
  are back. L=0 under an armed observer = no event: the class rule (or the read-blocks file, or the alias
  guard) already brings everything back — look elsewhere.

## 3. Rig mitigation done (config, not code)

`rel045-dev2-check\cause-b1-rev\play-coolfox\unified-read-blocks.txt` **restored** (byte copy of the identical
file every other rig has, md5 aa764d0ce942f4c8179bf29ed27d6737). The launcher already pointed at it; all four
user runs ran with the guard inert. With the file back, the ~94 learned CPU-read blocks of the 1.3 GB WC pool
are copied back again — if the shadow chain's read-back lives in them, the shift should vanish on this rig even
on the old exe. If it does not, the learned file simply never saw those blocks (the probe is one scene, 11-28),
and `VICTORY_SHADOW_BACK=2` is the fix that does not depend on the file.

## 4. Next eye run (one launch answers it)

Same rig, fastcopy settings as 013411 (they mirror the release defaults), plus `VICTORY_SHADOW_BACK=2` in the
settings file. Read the `shadow chain copy-back` line in victory.log:
1. `NO OBSERVER` -> the noting does not fire on this build; report back, do not judge the picture.
2. L>0, F=L, shift GONE -> cause CONFIRMED (class-rule stale read of the chain's outputs), fix works.
3. L=0 -> the chain's writes were already coming back (read-blocks file or alias); shift must have another
   cause; the picture verdict on the restored file still splits "missing file" vs "not the file".
Optional second launch: `VICTORY_SHADOW_BACK=1` (count only). If the shift is STILL visible with L>0 at mode 1
and gone at mode 2, that is the A/B, in one session, on the same exe.

## 5. Tests (each fails when its change is reverted)

- `shadow_back::the_visibility_pass_is_known_and_apart_from_the_chains` — the hash is the one SHADOW-TILES-1
  names and tile_lists does not cover it (revert: wrong hash -> noting never fires; the wiring test below
  catches removal).
- `shadow_back::the_mode_is_off_by_default` — unset/unknown = off (revert: a default-on would change the
  release path).
- `shadow_back::outputs_go_with_their_memory` — noting, clamping of root-view lengths, let_go with the memory,
  re-note at the next bind.
- `shadow_back::tile_data_is_part_of_the_chain` — tile_lists ranges count as chain.
- `shadow_back::the_line_tells_no_observer_from_no_events` — the vacuous-zero standard on the line itself.
- `shadow_back::the_sites_are_wired` — include_str! wiring: the hook in `unified_pieces`, the noting in
  `draw.rs`, the frame line, the four watch hooks (removing any one fails).
- `shadow::unified_back_tests::the_shadow_chain_outputs_come_back_with_the_switch` — the real copy-back through
  the real class rule on real (test) title memory: at mode 2 the write-combined chain output lands in title
  memory (0x22) while non-coherent memory outside the chain stays left; at mode 1 the exposure is counted and
  the bytes stay stale; at mode 0 nothing is counted and nothing changes. **Removing the hook in
  `unified_pieces` fails the mode-2 assertion** (demonstrated in section 6).

## 6. Build, gate, exe (VISUAL-FIXES-1, Sonnet 5.5, 2026-12-06 08:xx)

State found: the quota-stopped agent's uncommitted work was saved by MAX as a2f25da70 (WIP, unbuilt), merged
with play/stack-merged 641e4078a (52e7f6c3f), plus b7a5b6c20 (watch tests: Journal fields so the lib test
build compiles). Branch **max/shadow-back**, worktree `build-shadow-shift`, HEAD **b7a5b6c20**. No code change
made by this pass: the section-2 design was complete (module, hooks, counter line, 7 tests); this pass built,
tested and packaged it.

**Not already in integration (proved):** `git grep -l "SHADOW_BACK\|413a52a2e694f25c" 641e4078a -- crates` is
empty; `shadow_back.rs` does not exist in play/stack-merged. The read-blocks file restore (section 3) is a rig
file, not code, so it is not in any commit either.

check.py (`--base 641e4078a`, quoted verbatim):

```
- 08:19 CHECK build-shadow-shift b7a5b6c20 vs base 641e4078a: hostpoolcount 0/0 (NO TESTS RAN); injector_admission 0/0 (NO TESTS RAN); unified_back 7/0; keep_left 0/0 (NO TESTS RAN); shadow 0/1 (1 known); replan 23/0; lock 231/1 NEW: watch::arch2_tests::round2::arch2_round2_canary_does_not_judge_open_or_unconsumed_parts; ladder 0/0 (NO TESTS RAN); foxcopyup 7/0; cpuonly_count 0/0 (NO TESTS RAN); heap_probe 0/0 (NO TESTS RAN); blockcount 0/0 (NO TESTS RAN); readcensus 0/0 (NO TESTS RAN); looksquiet 4/0; refreshclass 0/0 (NO TESTS RAN); coz 0/0 (NO TESTS RAN); arch2 71/1 NEW: watch::arch2_tests::round2::arch2_round2_canary_does_not_judge_open_or_unconsumed_parts; prot 73/0; shadowback 7/0; 2 NEW FAILURE(S); log check-logs61206-072921-build-shadow-shift.log
```

Reading it: **shadowback 7/0** = the new group (I added it to `tools/check-groups.json`: no group ran
`shadow_back::`; the 7 = the 6 `shadow_back::` tests + `the_shadow_chain_outputs_come_back_with_the_switch`),
**unified_back 7/0**. The two "NEW" are ONE test, `arch2_round2_canary_does_not_judge_open_or_unconsumed_parts`
(`unjudged >= 2`, arch2_round2_tests.rs:232), which is not in this diff (no change to arch2 / its test; the
only watch.rs change is the four `shadow_back::let_go` hooks and three Journal test fields). It fails the same
way on play/stack-merged: MERGE-TESTFIX-1 board line 08:2x and FREECAM-FLY-1 (fails on 496906e5c, masked on
641e4078a by the lib-test compile error); another agent has since put it in the `known` list of groups `lock`
and `arch2` in check-groups.json, so a re-run would print it as known. `shadow 0/1 (1 known)` = "group did not
run to a test result" on the base too. Groups with NO TESTS RAN = no observation.

Exe: `builds\shadowshift-b7a5b6c20ictory-shadowshift-b7a5b6c20.exe`, sha256
`6e55116301c17b80d1ae99d90a2ac2b198cb2968041898a96d9443aa726c2573`, 17,117,696 bytes (+ mangrove-b7a5b6c20.exe,
MANIFEST.json). `cargo build --release -p victory -p mangrove` through the lock, 1m19s. Strings in the exe:
VICTORY_SHADOW_BACK, 413a52a2e694f25c, "shadow chain copy-back" present (compiled in; says nothing of behaviour).

## 7. What the user judges by eye (and the log line that decides first)

Switch: `VICTORY_SHADOW_BACK=2` (launch; settings-file line `VICTORY_SHADOW_BACK=2`; the rig launcher clears `VICTORY_*`
environment variables, so it must be a line in the settings file). Run it with the SAME settings as the run
013411 (fastcopy mirror, `VICTORY_UNIFIED_BACK=1`, TILE_LISTS=both, LATE_WAIT_LISTS 32) so the only change is the
switch. Rig `unified-read-blocks.txt` must stay (restored, section 3) for the "file back" split; for a clean
A/B of the switch alone, run once with the file moved away.

- **What to look at:** the sun shadows of the open world, in motion: drive or walk across the area where the
  shadow shifted/jumped as a WHOLE (not trails, not tile staircases). Watch the long shadows of buildings,
  poles and cars at the edge of the lit area while the camera turns and while moving 1-2 minutes. The symptom:
  the entire shadow pattern slides sideways or snaps to another place for a few frames, then back or stays off.
- **How long:** at least 2 minutes of open-world play in the scene where it happened (user saw it within a
  minute or two in runs 012257 .. 013411). One launch, mode 2. A second launch at mode 1 (count only) is the A/B if
  the shift is still there at 2.
- **Decide FIRST from victory.log, not the picture:** the `shadow chain copy-back (VICTORY_SHADOW_BACK=2 ...)`
  frame line. `NO OBSERVER` = the noting does not fire on this build: report, do not judge the picture.
  `L>0, F=L` + shift gone = cause confirmed. `L=0` = the chain's writes already came back: another cause.

NOT verified (all of it): no game run by this agent; the cause is CODE + LOG-weak (the inert read-blocks file,
correlation with the 12-04 UNIFIED_BACK add), the exact buffer (413a52a2 visibility) is GUESS; no mode-2
frame-time cost measured (design bound: < 0.1 MB/frame); the pass hash 413a52a2e694f25c is from an old dump
of this title build, not re-checked against 641e4078a's title; the noting is not seen to fire in any
real run. Contract: copy-back by class is the MEM / WT area; the switch only widens what is copied back
(KEEPS the "title's CPU reads what the card wrote" direction; the class rule's own stricter-than-contract
leave-on-card is what it overrides for these ranges). Frame pacing untouched (SILENT, none changed).
Label: if mode 2 does not fix it, "the shift is not this" is an U_Lim about the cause, not an impossibility.

Sources used: notes of this file and the board (the lead's own evidence), `git grep` on 641e4078a for
presence; no code-graph/kit/Exa query was needed for a build-and-package pass of finished code (kit: the
chain is title-visible but its rules were set in section 0 by the predecessor).

## 8. Resume check 2026-12-06 (SHADOW-SHIFT resume, Sonnet 5.5): the fix IS in integration; nothing missing; the exact eye check

**Supersedes the "Not already in integration (proved)" line of section 6** (that was true on 641e4078a; since then
`ffb5d2c5a Merge max/shadow-back (b7a5b6c20) into integration (VISUAL-FIXES-1)` landed, and integration 2c0d45fe9 contains it).

Comparison exp/shadow-shift @ da5caa2f9 (WIP) against `integration` 2c0d45fe9 (CODE, git, measured by diff, not by run):
- da5caa2f9 = fa5f067c7 + 7 files (draw.rs +25, host.rs +3, lib.rs +3, shadow.rs +68, shadow_back.rs +418 new,
  tile_lists.rs +16/-4 (insert / drop_overlapping made `pub(crate)`, new `ranges_held`), watch.rs +10).
- `crates/victory-gpu/src/shadow_back.rs`: byte-identical in WIP, in a2f25da70 (MAX's save of the same work) and in integration.
- All 82 + 3 added lines of the other six files: every non-blank added line was looked up in the integration version
  of its file: **0 missing**. The 4 lines the WIP removed (tile_lists.rs, the two private `fn` signatures + doc) are gone in integration too.
- Tests present in integration: the 6 `shadow_back::` tests + `shadow::unified_back_tests::the_shadow_chain_outputs_come_back_with_the_switch`;
  check group `shadowback` is in tools/check-groups.json (7/0 at b7a5b6c20, section 6).
- Built integration exe `builds\integration-2c0d45fe9\victory-integration-2c0d45fe9.exe` (sha256 4ca48c94...):
  strings VICTORY_SHADOW_BACK, 413a52a2e694f25c, "shadow chain copy-back", "NO OBSERVER" present (compiled in; says nothing of behaviour).
- Rig file `rel045-dev2-check\cause-b1-rev\play-coolfox\unified-read-blocks.txt` exists (section 3 restore).
- Verdict: **WIP is entirely in integration. Missing: nothing. Still needed: nothing in code.** No worktree, no new branch, no train entry made.
  What remains is the user's eye check below. (Contract: widens copy-back only, MEM/WT class area; frame pacing SILENT, untouched.)
  The orphan branch exp/shadow-shift @ da5caa2f9 can be dropped from ORPHANED-TASKS.md once MAX agrees.

### The eye check (one launch answers it; MAX launches, the user judges; recorder on, GAME-LOCK on)

Exe: `builds\integration-2c0d45fe9\victory-integration-2c0d45fe9.exe`, fresh byte copy into the rig (never the original).
Rig: `rel045-dev2-check\cause-b1-rev\play-coolfox` (the rig of runs 012257 / 012819 / 013014 / 013411).
Settings file (the launcher clears `VICTORY_*` from the environment, so every switch is a LINE in the settings file):
- the SAME lines as run 013411 (fastcopy mirror: `VICTORY_UNIFIED_BACK=1`, `VICTORY_TILE_LISTS=both`, `VICTORY_LATE_WAIT_LISTS=32`,
  the three LAZY_* lines of that run), so the only change is the new line;
- NEW: `VICTORY_SHADOW_BACK=2`;
- log target so the counter line is written and is not silently absent:
  `VICTORY_LOG=warn,victory_gpu::host=info,victory_gpu::frame=info,victory_gpu::shadow=info`.
- Keep `unified-read-blocks.txt` in the rig for run 1. (Optional run 3, only if run 1 is ambiguous: same settings with that file moved
  away and `VICTORY_SHADOW_BACK=2`, to split "file back" from "switch".)
Scene: open world, the place where the user saw it (within 1-2 minutes in the four old runs; sun shadows, daylight). Walk or drive
for **at least 2 minutes**, turn the camera, look at the long shadows of buildings, poles and cars at the edge of the lit area.

What the BUG looks like: the WHOLE shadow pattern slides sideways or snaps to another place for a few frames (then back, or it stays off).
Not trails, not 16-px tile staircases/blocks (that is SHADOW-TILES, a different mechanism), not shadows missing at a scene start.

Decide FIRST from `victory.log`, then the picture (frame line, logger `victory_gpu::host`):
`shadow chain copy-back (VICTORY_SHADOW_BACK=2, SHADOW-SHIFT-1), per frame: <V> dispatches ...; <D> declared GPU writes ... <L> left ... <F> forced back ...`
1. line absent, or suffix `NO OBSERVER` (V=0, no ranges): the noting does not fire on this build/title. Do NOT judge the picture; report (U_Lim: hash or noting wrong).
2. V ~ 1.00/frame, R>0 (armed), **L>0 and F=L**: the stale read was happening and is now forced back. Then the picture:
   - **PASS**: no whole-shadow shift or jump in the 2+ minutes in the scene where it used to happen. Cause confirmed (class-rule stale read of the visibility output).
   - FAIL with L>0, F=L and the shift still visible: this buffer is not the (only) cause; the shift has another cause (U_Lim, not an impossibility).
3. V ~ 1.00, R>0 but **L=0**: the chain's writes were already coming back (read-blocks file or alias guard); this cause does not apply on this run; picture verdict still recorded (shift present = other cause).
Control for FAIL claims: if the shift is gone at mode 2 and you want the A/B, one more launch with `VICTORY_SHADOW_BACK=1` (count only) must show L>0 and
the shift again; a shift that appears at 1 and not at 2 on the same exe is the proof. (No baseline arm otherwise: no-baseline-runs rule; the mode-1 launch is the A/B, not a baseline.)
Stop the run as soon as the line and 2 minutes of picture are in (`play-coolfox\STOP-RUN`).

NOT verified (resume pass): no game run; cause still CODE + LOG-weak (inert read-blocks file; UNIFIED_BACK=1 added to this rig 12-04); the buffer (413a52a2 visibility) is GUESS;
the pass hash is from an old dump, not re-checked on today's title build; the noting is not seen to fire in any real run; no mode-2 frame-time cost measured; whether the
integration exe's defaults equal run 013411's fastcopy settings is not checked (read the switch list / frame line).
