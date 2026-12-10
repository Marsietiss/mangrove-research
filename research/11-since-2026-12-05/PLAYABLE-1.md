# PLAYABLE-1: the next playable exe (play/0.4.6-perf)

Implementation sub-agent (qwen 3.8), 2026-12-05. No game launched,
no screenshots, cargo foreground through `tools\lock` only. Labels: MEASURED (a named run of ours),
THEIRS (a donor's measurement on their rig), CODE (read in the tree), GUESS.

## Result

- Worktree `W\build-play`, branch `play/0.4.6-perf` from `fa5f067c7` (exp/darner-visual =
  release 0.4.5-exp4 `2ce1ceff0` + the 9 Darner visual commits). No other worktree touched.
- Exe: NEVER BUILT from this worktree (checked 12-06: no `victory-play046-*.exe` in the rig, no `build-play\target`, no
  WORKBOARD build line). SUPERSEDED by the one integration exe: `builds\integration-2c0d45fe9\victory-integration-2c0d45fe9.exe`
  sha256 `4ca48c945a8ce53073b9408fe08562dda3048a0816d7f80dcaf25a6ed5f4614b` (sha256sum of the file, 12-06; = MANIFEST.json = make_profiles).
  `play/0.4.6-perf` 9498c7bc2 IS an ancestor of `integration` (git merge-base --is-ancestor, 12-06), reached via play/stack-merged.
  The playable configuration is now a PROFILE of that exe: see PLAYABLE-2.md (validated wins, proposed profile, release conditions).
  NOTE: none of this note's ON-arm switches (six Darner visual, ASK_FLUSH, HEAP_LOOK_QUIET) is set by FAST/REFERENCE/AUDIT or by
  Play-playable.cmd (all default 0 in code, checked 12-06): the integration profiles do NOT carry the play046 ON arm.
- Settings (both CRLF, verified; the launcher skips LF-only lines):
  - `my-settings-play046.txt` (win arm: visual fixes + perf ports ON)
  - `my-settings-play046-base.txt` (base arm: the same lines, every new switch OFF;
    for the A/B against the previous playable exe, exp4 `f554b876`)
  - Name them via `MANGROVE_SETTINGS_FILE` (a by-hand launcher start ignores them).
- Gate: NOT RUN for play/0.4.6-perf 9498c7bc2 as an exe (no build). No check.py line for it exists on the WORKBOARD or in check-logs
  (`grep` of both, 12-06). The nearest recorded gates are on later heads: build-playable 641e4078a+dirty vs 58d80ff6e 3 NEW (08:2x, fixed by
  MERGE-TESTFIX-1), integration 36ed40990 `logs\max-check-integration-36ed40990.log` (file holds only "done", no table: NOT VERIFIED),
  integration 2c0d45fe9: check.py NOT run (12-06 lock gate up until 12:51 + RT-CUBES-1 / DARNER-FLICKER tests queued; earlier integration
  checks were stopped three times for trains).
- Targeted tests: NOT VERIFIED. No test result of this task (qwen 3.8, 12-05) was recorded. The look_quiet / ask_flush must-fails quoted
  in the table (6 / 4) are the SOURCE commits' own tests (PERF-PORTS-1), not a run on the composed tree.

## Integrated (each keeps its switch; off = byte-identical old path)

Base already in the branch (not re-picked): exp4 `2ce1ceff0` + Darner visual `db09ef48b..fa5f067c7`
(DLSS_WINDOW_HOLD, DLSS_PLANES_ORDER, TEARING, SHARPEN/SHARPENER, AMBIENT_ALPHA, DESC_RECORD_PARTS;
review RUN OK 17:27 + the three P1 fix commits; user eye run 20261205-012257 saw all six on, the
only complaint (shadow ghost/shift) was traced to the exp4 BASE with all six off, board 01:3x).

Cherry-picked onto play/0.4.6-perf (all three applied clean, `-x`, no conflicts; Co-Authored-By
attribution kept/added per brief):

| # | pick (source -> new) | switches (launch, default) | basis | settings arm |
|---|---|---|---|---|
| 1 | exp/darner-port `346f54194` -> `bb0854472` | VICTORY_ASK_FAST (0/1/check), VICTORY_ASK_SERIAL (0/1) | MEASURED on this machine (board 12-04 16:4x): ASK_FAST REJECTED (+3 ms/frame, helper re-notes ~910 pages/frame), ASK_SERIAL neutral | OFF in both files (explicit `=0`) |
| 2 | max/perf-ports `6b7678474` -> `9ccaa5b1d` | VICTORY_ASK_FLUSH (0/1) | THEIRS isolated paired A/B, RTX 5080 + 8-core: ww_ask 22.2->18.3 ms, +12 % fps, longest frame 327->85 ms. OURS: count only (492-504 askings/frame); expected 0-1 ms here. 4 must-fails shown (PERF-PORTS-1 s4) | ON in play046 |
| 3 | max/perf-ports `e88cd5aad` -> `81ad90b87` | VICTORY_HEAP_LOOK_QUIET (0/1) | THEIRS in-run A/B, RTX 3090: heap pass looks 6.2->4.2 ms/frame; wait at list close 5.98->4.51. OURS: exp4 eye run heap pass 4.2-7.8 ms/frame; expected 1-2 ms of pass time. 6 must-fails shown, one through the real draw::heap_buffer_pass | ON in play046 |
| 4 | no code needed: exp4 exe already reads it | VICTORY_WINDOWS_BAR_MB=3072 (+ VICTORY_WINDOWS_OWN=0 pinned) | MEASURED (run 20261203-190517, s5b): ~-2.5 ms/frame at +~500 draws vs provisional baseline; KEPT (user). BAR-WINDOWS-CHECK-1 verdict SAFE: windows are GPU-RO copies the CPU only writes; conditions WC_BAR=0 (switch absent in exp4 = satisfied), WINDOWS_OWN=0 (pinned in both files) | ON in both files (part of the kept baseline) |

Composition checks (CODE): my watch.rs = perf-ports' watch.rs + exactly darner-port's 490/16 watch
change and vice versa (diffstats match the sources line for line); host.rs = base + visual (107) +
askfast (4) + ask_flush/look_quiet (30) lines; descriptor/host.rs identical to the look_quiet source
(the visual commits do not touch it); draw.rs/descriptor.rs = look_quiet + exactly the visual changes.
UNTESTED COMBINATION: ASK_FAST=1 together with ASK_FLUSH=1 (both hook the asking path; the playable
config never sets both: ASK_FAST stays 0). look_quiet tests run against the composed descriptor tree.

### Picture gate for the ON arm (binding, from PERF-PORTS-1 s6)

VICTORY_HEAP_LOOK_QUIET touches buffer slots shaders pick by index (skinning/bone data): HARD
picture gate. VICTORY_ASK_FLUSH changes when write-watch bits reset: same gate. During the A/B,
watch faces/skinning (prison + Hawaiian-shirt scenes) and RT flicker. Any glitch the base arm lacks:
flip `VICTORY_HEAP_LOOK_QUIET=0` in my-settings-play046.txt FIRST (it is the picture-gated one),
then `VICTORY_ASK_FLUSH=0`. Neither costs a rebuild (launch switches, settings file).

### Reachability reads for the ON arm (no observation vs no events)

With the settings' VICTORY_LOG (host/shadow/watch/frame at info), a play046 run must show:
- `write-watch askings of a flush's copies per frame (VICTORY_ASK_FLUSH, now on): N flushes came by`
  with N > 0. `came by 0` in an on window = the switch never reached the code: VOID, no ms credit.
- `heap pass looks per frame (VICTORY_HEAP_LOOK_QUIET, now on): ~1 passes ... queueings left out` > 0
  about the number of slots the title wrote. passes 0 = VOID.
- BAR: the frame/memory lines as in run 190517 (windows on the card; the exe logs
  `card memory the CPU maps supported=true` on this rig, ReBAR live per AUDIT-FOXHOUND).
The base arm prints neither perf line (absent = off = no observation claimed, by design).

## Skipped, and why

### 3. Alias extra buffers (pool views served by extra buffers over the same pool heap): SKIPPED, I_Lim

Measured win on the board (01:1x 12-05, user-relayed parallel session: CPU copies -2.2 ms,
preparing -1.9 ms, frame -0.8 ms, 0 fallbacks). NOT PORTED, two independent I_Lim gaps:

1. **The implementation does not exist on this PC.** No commit, branch or switch name was ever
   recorded (research note `mangrove-research/research/02-backing-aliasing-allocation/ALIAS-EXTRABUF-AB-1.md`
   says so itself; board line says "user-relayed, parallel session"). Searches, mine and prior:
   `git log --all -S view_home` (only hits: the 11-24 `own_bytes` exact-copy commits 240ea7a2b/
   4b3552969/e888289c6 = the COPY mechanism the alias REPLACES, weeks before the A/B, and not in
   exp4 either), `-G "extra buffer"`, switch-name greps (VIEW_ALIAS/POOL_ALIAS/EXTRA_BUFFER/
   EXTRABUF) across all branches of ext/VIctory since 11-20, the recovered-uncommitted patches and
   tars, rig settings, mangrove + mangrove-zero-copy-audit repos. FULL-ARCH-1 (Opus, 12-05) and
   CODEX-COMBINED-PROTECTION (00:03) searched independently and concluded the same ("the code is
   not on this PC"). Re-implementing from one board line = new design work, forbidden on this track
   ("recover existing work; never reimplement").
2. **Its stated read-safety precondition is research-only machinery.** Board: "reads as safe as
   other pool in-place reads (RING_HOLD=2)". `RING_HOLD` has ZERO hits in every repo on this PC
   except the board line itself: it exists only in the parallel session's tree. Pool in-place reads
   are ring/zero-copy territory, which the PLAYABLE rules keep DISABLED. Porting the alias onto exp4
   without its ring-hold precondition would ship an unresolved read-safety question in the exe the
   user plays.

When the parallel session hands its commit over: port it as one commit onto play/0.4.6-perf HEAD
(it touches descriptor/host.rs `view_home` + shadow exact copies; re-check it against the exp4
descriptor tree, which now also carries DESC_RECORD_PARTS and HEAP_LOOK_QUIET in the same files).

### 5. Recovered uncommitted patches (W\recovered-uncommitted\): NONE taken

Bar: a finished, switch-gated perf or picture fix that applies to exp4 with board evidence of a
measured gain. One line per named candidate:

- `build-wcnb-keep-d5f419139.patch` (shadow.rs + wcnoback.rs, the keep_left/cover compare variant
  of WC_NO_BACK=2): SKIP. Not finished: the mechanism rides on WC_NO_BACK=2, which breaks
  MEM-A26/LD-A11 (experimental), is picture-unresolved ("flicker REDUCED not gone", board 3i) and
  whose only ms evidence (E1 ceiling A/B) was INVALIDATED (board 3v: 23.6 of 28.1 ms was the
  count's own cross-check). No measured-gain board line for keep_left itself (every board hit is a
  `keep_left 0/0 NO TESTS RAN` check row). Unresolved mechanism = stays out of PLAYABLE.
- `build-holder-s3b-c0d1a7d9a.patch` (ondemand.rs, watch.rs, dstorage/files/net; section-holder
  S3b kernel reads): SKIP. Research count stage of the section-pages design (refuted with 6 P0,
  "only count may be built", then KILLED by the user, MAX-MORNING s4). ARCH-1/section territory is
  on the PLAYABLE disabled list. No switch, no gain claim.
- `build-codex-tree-sweep-d8e4833fd.patch` + `build-codex-tree-sweep-ready-...patch` (sweepfirst.rs,
  thin.rs, inplace.rs, passframe.rs; VICTORY_SWEEP_FIRST/THIN_THREADS/SECTION_MB/MAP_TIME): SKIP.
  TREES/FREEZES research counts on base d8e4833fd (max/relay-progress, not exp4); SWEEP_FIRST was
  briefed "COUNT run only" (handoff 19:2x s21); carries SECTION_MB, which the user's exp3
  classification put in the xmem-rewrite bucket (board 2881). No measured-gain line.
- `build-codex-freezebatch-d8e4833fd.patch` (inplace.rs + xmem.rs; VICTORY_SECTION_MB/MAP_TIME):
  SKIP. Freeze-diagnostic research batch (handoff 19:2x s20), same SECTION_MB exclusion, count/
  diagnostic only, no measured gain.
- The other twelve patches (arch2-verfast, b1-lease, merged2, cpuonly-count, cullrb, priv-count-c,
  snap874, ondemand-probe, friend-wave1, exp-perfbatch2, mangrove-dstorage): not among the brief's
  candidates; each is research/count/diagnostics or on a non-exp4 base (exp-perfbatch2 is the known
  only copy of research work, left untouched per board 01:5x). Skipped by the same rule.

### Excluded by the brief (kept out, verified absent from the picks)

Protection arbiter (prot.rs), PROT_STRIPES/PROT_LAZY (exp4 has no arbiter: `prot.rs` absent from
this tree), zero copy / L0 / ARCH-1 / ARCH-2, heap twin, guard-hot, fastcopy 256+UNIFIED_BACK=1 as
a NEW default (the exp4 shipped fastcopy pair is what both settings files carry, unchanged; the
shadow-shift investigation's UNIFIED_BACK lead is a separate track, the SHADOW-SHIFT agent owns it).
CODE check: `git grep -l "VICTORY_PROT_LAZY\|ARCH1_SECTION\|ARCH2_PARTS\|HEAP_TWIN\|GUARD_HOT\|LOW_L0_DMA" crates/`
on play/0.4.6-perf HEAD = 0 hits (also 0 for L0_PROMPT / RING_HOLD / WC_BAR); `prot.rs` absent.

## Settings files (both CRLF, both pin the same baseline)

Common (both files): CONTROL=1, CONTROL_WRITE=1, PREP_SPLIT=1, the measurement VICTORY_LOG
(host/shadow/watch/frame + the visual targets dlss_window/sharpen/streamline/ambient/descriptor),
exp4 fastcopy pair UNIFIED_BACK=1 + KEEP_STORES=0 + LATE_WAIT_LISTS=256 (launch-time; no UNLOCK
needed at launch, the shipped fastcopy path), WINDOWS_BAR_MB=3072 + WINDOWS_OWN=0, ASK_FAST=0,
ASK_SERIAL=0.

| switch | play046 | play046-base |
|---|---|---|
| DLSS_WINDOW_HOLD / DLSS_PLANES_ORDER / TEARING / SHARPEN / AMBIENT_ALPHA / DESC_RECORD_PARTS | 1 (the eye-run 012257 recipe; SHARPENER unset = NIS, as the eye run) | 0 |
| ASK_FLUSH | 1 | 0 |
| HEAP_LOOK_QUIET | 1 | 0 |

A/B note for MAIN: base arm = previous-playable-equivalent behaviour from the new exe (every new
switch off = old paths, byte-identical by construction). Delta win-arm vs base-arm = the visual
fixes + ASK_FLUSH + HEAP_LOOK_QUIET together; BAR and the fastcopy pair are constant across both
arms and match the kept baseline. TEARING=1 changes present behaviour (~2 fps THEIRS) and is part
of the visual bundle; if MAIN wants perf-only isolation, a third arm with the six visual switches
off and the two perf switches on is one settings copy away.

## Gate and build

No gate or build was run for this branch; the build moved to the merge train (`tools\merge_train.py`, exe per train, one
check.py on integration). Current integration exe: see Result above. NOT VERIFIED: that the composed tree of this note (ASK_FAST,
ASK_FLUSH, HEAP_LOOK_QUIET) still behaves as described after the merge into integration (REVIEW-MERGE-1 found the ask_more
`if j.kept` guard missing; PREP-ASK-1 96351ea02 restored it, merged in integration).

## Disk

Before building: C: was at 15 GB (below the 20 GB floor). Deleted regenerable target dirs of
handed-back branches only: `build-arch1/target` (7.7 GB; its work is committed to exp/portals-menu,
board 01:5x; no exe inside; MAX deleted the same dir at 23:5x precedent), `build-heap-twin/target`
(1.2 GB; handed back 23:2x, its victory.exe verified byte-identical to the rig's
victory-heap-twin-e4392f68.exe before deleting), `build-codex-b1-rev/target` (3.9 GB; locks
released 12-04 10:14, no exe inside). C: 29 GB after. No rel/* or exp/* shipped target, no active
worktree (darner-visual, shadow-shift, guard-hot untouched). build-play's own target: none (`build-play\target` does not exist, 12-06; the worktree is clean at HEAD 9498c7bc2, git status empty).
