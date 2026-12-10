# PLAYABLE-2: the playable configuration as a PROFILE of the integration exe (validated wins, proposed profile, release conditions)

no release. Implementation sub-agent (Sonnet 5.5), 2026-12-06, resumes the orphaned task "PLAYABLE build
finish" (PLAYABLE-1.md). No game launched, no build, no cargo. Sources used: STATE.md, WORKBOARD.md + archive (grep, all 12-05/12-06 lines),
`tools\make_profiles.py`, `notes\current\FAST-MANIFEST-1.generated.md`, rig launchers/profiles, `git` on `build-integration` and `build-play`,
integration source (named greps in crates\ only), memory notes. Not used: graphify (MCP servers still connecting when I started; the
questions here are board / branch / file facts, not code-structure ones), kit, Exa (no title-visible design question, no new driver claim).
Labels: MEASURED (named run) / EYE (the user's words, board line) / CODE (read or tested, not run in game) / GUESS / NOT VERIFIED.

## 0. State (verified 12-06)

- Canonical branch `integration` @ **2c0d45fe9** (merge of max/host-rt3). Exe `builds\integration-2c0d45fe9\victory-integration-2c0d45fe9.exe`
  sha256 `4ca48c945a8ce53073b9408fe08562dda3048a0816d7f80dcaf25a6ed5f4614b` (sha256sum of the file = MANIFEST.json = FAST-MANIFEST-1.generated.md).
  Profiles in the rig (`profile-{reference,fast,audit}.txt`) are generated for 2c0d45fe9. `profile-eye.txt` is STALE (still b95f76714 / sha 65fca90d):
  `Play-playable-EYE.cmd` points at it.
- `play/0.4.6-perf` 9498c7bc2 is an ancestor of `integration` (`merge-base --is-ancestor`). **But**: the six Darner visual switches, ASK_FLUSH and
  HEAP_LOOK_QUIET (the "ON arm" of PLAYABLE-1) default to 0 in code and are set by NO profile and NOT by `Play-playable.cmd` (grep, 12-06):
  the integration profiles do not carry the play046 win arm.
- Branch-merged check (`merge-base --is-ancestor <branch> integration`): merged = key-prompts, gj-controls, stats-plate, land-changed,
  gx21-honest, cnf-fixes, shadow-back, freecam-fly, freecam-motion, freecam-follow, freecam-observe, darner-visual, prot-fix, prot-lazy,
  prep-ask, semantic-own, phys-record, arch5, uma-positive, rel/0.4.6-dev.1. **max/skip-intro (ca38679d9) and max/desc-dedup (5a84f93cd)
  are NOT merged**: their branch tips equal integration commits (no work of their own), and crates\ has 0 hits for VICTORY_SKIP_INTRO /
  VICTORY_SKIP_BINK / VICTORY_DESC_BY_CONTENT. Skip intro = NOT merged (agent was held for acct 6, 14:00).
- Measured FAST numbers (ledger, one launch each, NOT a REFERENCE-vs-FAST pair on one exe): helipad (benchmark pose since 12-06) plain FAST on
  ca38679d9 = 30.5 / 30.2 ms @ ~5.15k draws (run fasthelipad); shop 064336 on 641e4078a = 30.3 ms @ 5.7-6.0k draws; stack 033635 = 29.45 ms @ 5494;
  best recorded 27-31 ms (194339). FPS-A1 (60 fps, 16.67 ms) status BROKEN, FAST 1.8x over. **There is no matched REFERENCE/FAST pair on the
  current exe (user rule: no baseline runs), so no per-switch ms can be attributed to FAST over REFERENCE: every "ms" below is either an
  isolated A/B from the cited run or "not isolated".**

## 1. Gate fields of PLAYABLE-1.md (item 1)

All six `@@` fields are filled in PLAYABLE-1.md from evidence. Summary: the play046 exe was never built (no exe, no target dir, no board
build line) -> fields say so; sha/exe = the integration exe above; gate = not run for that branch; targeted tests = NOT VERIFIED; target =
none. Nothing was guessed.

## 2. VALIDATED-WINS list (item 2)

Columns: item (switch) | in FAST? | evidence class | evidence (run / board line) | contract | verdict for the PLAYABLE profile.
"Known failure" = a contract break or picture failure that is MEASURED / CODE-proven. Contract ids are the ones the board / notes name; SILENT
where the notes say SILENT; "-" where no id is recorded (not looked up again).

### 2.1 In the FAST profile (every FAST switch)

| item | FAST | class | evidence | contract | PLAYABLE |
|---|---|---|---|---|---|
| WINDOWS_BAR_MB=3072 + WC_BAR=0 + WINDOWS_OWN=0 | yes (all 3 profiles) | MEASURED + CODE | run 20261203-190517: about -2.5 ms/frame at +500 draws vs the provisional baseline, kept by the user (PLAYABLE-1 row 4); BAR-WINDOWS-CHECK-1: SAFE (windows are GPU-RO copies the CPU only writes). No runtime counter names it (manifest: U_Lim) | - | ON |
| REFRESH_FROM_WRITERS=1 | yes | CODE + activation | activation line > 0 in 033635 (119 of 170 lines). No isolated ms. UMA-HOT-REVIEW-1 P0-1 (resend_ahead read of a bypassed block, "live under FAST via REFRESH_FROM_WRITERS=1") was fixed in uma-hot-fix 5f73992e4 (train 3); a re-review of THAT fix is not recorded | WT-A19 / CP-A25 | ON, flagged NOT VERIFIED (fix review) |
| UNIFIED_BACK=1 (+ KEEP_STORES=0) | yes | MEASURED (copy-back only) + EYE (old) + KNOWN LIMIT | copy-back 3.2-4 ms / ~4 MB vs 9.9 ms / 11.7 MB (REF-PERF 194807 vs REF-CORRECT 200658; draw counts 3312 vs 3576, not matched). USER 12-03 03:3x: the copy-back figure is "merely hidden", flashes are the symptom, do not rely on ms alone. EYE: faces judged OK at the shop front (12-03 exp3-fast). Shadow ghost lead = SHADOW-SHIFT-1 (WC read pool left on the card); read-blocks guard file present in the rig (md5 aa764d0c, checked 12-06). KEEP_STORES=1 = broken picture (judged) | MEM-A26 (README row 16) broken for legal WC CPU reads | ON as shipped in exp4 (user-accepted limit); KNOWN LIMIT, not a clean win |
| LAZY_LAND=1 | yes | CODE only, NOT EXERCISED | lazy::tell() never logged in any rig run (incl. 063242 on 641e4078a); config only | LD-A27 / MEM-A26 | keep as is (cannot be credited; cannot be shown harmful); U_Lim |
| PROT_STRIPES=1024 / PROT_LAZY=3 / PROT_FORGET_BATCH=1 | yes | CODE + review | PROT-LAZY-REVIEW-3: level 3 (FAST) = "RUN AS IS, judge by ms only" (no P0); STATE: prot-fix reviewed "FAST safe as is". PROT LAZY line merged (9469b4eb7) so the counters exist now but no run is recorded that reads them. No isolated ms | WT-A4 / MEM-A11 only for level 4 (not used) | ON |
| LATE_WAIT_LISTS=256 | yes | MEASURED (arm-level) + KNOWN LIMIT | late submission removes the ~15.6 ms synchronous GPU wait (074657 vs 074104, arms differ in more than this switch); peak 136 lists in the air (033635). By eye: NPC stretch above 32 lists hidden by UNIFIED_BACK=1, landing race NOT fixed | GX-A20 SILENT | ON; known limit recorded |
| CNF_BARRIER_FIX=1 | yes (all 3) | CODE | CNF-FIXES-PORT-1 + FIX-1: card tests 6/6, mutations 5/5 caught; launch line "enhanced barriers supported=true"; the donor's hazard is NOT shown on the 5080 (U_Lim) | GX-A30 unproven | ON (precaution, no ms claim, no eye) |
| HONEST_PACING=all | yes (all 3) | CODE + activation | gx21-honest: 11 tests + 2 source mutations caught; origin calls answered honestly (033635). Cost: flip held ~15 ms per frame on the flip thread, effect on the frame NOT separated | GX-A21/A23/A25 (a fix); frame pacing SILENT (user sign-off rule 12-02) | ON in the profile; exe default untouched; owes a sign-off before any default |
| HEAP_TWIN=1 | yes (FAST, AUDIT) | **KNOWN FAILURE (contract)** | TWIN-ALIAS-CONTRACT-1: LD-A1 + MEM-A26 BROKEN under =1; run 033635 line "shader writes declared on the twin 48.7/frame (1917 MB), ro: must be 0"; `ro` is the contract mode. No visible failure seen: the user's FAST eye run 101620 said "all is good" (about keys; not a picture verdict on the twin) | LD-A1, MEM-A26 | **OFF -> `ro`** (see 3); ms of `ro` NOT MEASURED |
| TWIN_LATE / TWIN_AHEAD / TWIN_JOIN / HEAP_SYNC_FIRST / SYNC_FINE / SYNC_IN_PLACE | yes | CODE + activation | ahead 11.7, join askings 22.0, late 18.5, rounds first 18.7, in place 160.3 (033635 / 194339); canary LOST 0 with positive control firing in 194339 and 032253. TWIN_JOIN / SYNC_FINE have only weak counters (I_Lim) | CP-A25 / WT-A19 (O1), CP-A20 (O4), kept | follow HEAP_TWIN (they act on the twin); whether they still act under `ro`: NOT VERIFIED |
| ALIAS_EXTRA_BUFFERS=1 | yes | MEASURED both ways | user-relayed 12-05: copies -2.2, prep -1.9, frame -0.8 ms; OUR run twinsync-alias 193252: SLOWER 42-48 vs 32-35 ms (make_waiting 12.1 ms, since changed); later 100 % direct, fallback 0 (033635: 9929 served). Net on the CURRENT exe never isolated | views served from the twin (LD-A1 family) | follows HEAP_TWIN; net ms NOT VERIFIED |
| LAND_CHANGED=1 | yes | CODE + counters + review | landed only card-changed pages: 12.7 MB/frame left out (032253), 1.30 MB in FAST v0; positive control PASS, put-back probe 0 differing of ~347, trips 0. LAND-CHANGED-REVIEW-1 "run with changes", FIX-1 closed both P1 (5 mutations). No A/B ms (that run was "observation, not judgment") | LD-A1, MEM-A26, LD-A15 SILENT | ON; ms not isolated |
| MOD_MENU / MENU_INPUT / MENU_FRAME = 1 | yes | CODE | menu 181/0 (GJ-CONTROLS-PORT-1 check); prep stages timed only while shown (9c-fix) so a closed menu costs 0 (CODE) | - | ON |
| FRAMEGEN=0, CONTROL=1, CONTROL_WRITE=1 | yes | platform | control port is the runner's; no player-visible effect | - | ON for the user's playable (MAX drives runs); OFF for a release zip |
| diag switches (CARD_TIMES, PACE_COUNT, PREP_SPLIT, TWIN_CANARY, REPLAN_COUNT, REFRESH_CHECK) | 0 in FAST | n/a | count/check only | - | OFF |
| ARCH-1 (DIRECT/SECTION/LEASE), L0 (LOW_L0_DMA, L0_PROMPT, GPU_RO_LEAVES), ARCH-2, DNM, UMAPOS, HOST_RT | not set (unset) | MEASURED losses / parked | ARCH-2 +5 ms (074657 vs 075255, I_Lim); UMAPOS +14.9 ms (I_Lim); DNM removes 1.95 of ~25 MB (I_Lim); L0: RING-PUTBACK-1 stale-byte risk (I_Lim); ARCH-1 never measured checks-off (U_Lim) | various | OFF (as in all profiles) |

### 2.2 Merged on 12-06 (and the other items the task named)

| item | default in exe | class | evidence | PLAYABLE |
|---|---|---|---|---|
| KEY_PROMPTS (`keys`) | off | **EYE PASS** + CODE | USER run 101620 (exe b95f76714, FAST + KEY_PROMPTS=keys): "good work, the keys work, all is good" (board 20:1x). Tests keyprompts 164/0, smoke 364/0, NO NEW FAILURES. NOT separately confirmed: vehicle prompts, F8 page, cursor release. Title-visible: default stays off until the user says (sign-off rule) | `keys` in profile-playable (the user saw it); exe default untouched |
| GrapeJuice controls (I/J/K/L look, U/O vehicle pitch) | ON | **EYE PASS** (bundled) + CODE | same verdict (board 20:1x "KEY-PROMPTS-1 + GJ controls: PASS by eye"); 9 tests, smoke 372/0, menu 181/0 NO NEW FAILURES (GJ-CONTROLS-PORT-1) | ON (exe default) |
| NATIVE_POOL_FILES (GJ part 2, startup memory) | off | CODE only | 8 tests; gate refuses with ARCH-1 import; never run | OFF |
| Stats plate (F6) | via MENU_FRAME=1 | CODE | STATS-PLATE-2 and the plate on integration: no eye verdict recorded | ON; eye owed |
| Freecam fly (key hook, image+0x4a24896) | ON (key-driven) | **EYE PASS** (works) + KNOWN DEFECT | board 09:4x "freecam fly WORKS in a game (eye-verified by the user)". Defect (EYE 12-06 19:xx): foliage / whole frame warps "like wet oil paint" while flying, still shot has blobby bushes; DLSS off did not remove it | ON (it is the user's tool); the defect is listed below |
| FREECAM_CONSISTENT | off | CODE only | FREECAM-MOTION-1 e798a471a: FOV pin + title camera global written; tests freecam 13 / camfly 5 / hud-camkey-control 44; "not run in game"; risk (GUESS): aim / audio / minimap follow the freecam | OFF until the 6-step eye check (FREECAM-KEY-1.md) |
| FREECAM_PLAYER_FOLLOW (+_M, _BEHIND_M, _END) | off | CODE only | FREECAM-FOLLOW-1 0d0d9f89d merged by train 8; no run recorded | OFF |
| Skip intro | - | NOT MERGED | no code on integration (see 0) | n/a |
| SHADOW_BACK (0/1/2) | off | CODE only | b7a5b6c20: unified_back 7/0, shadowback 7/0 (new group); "decide first from the `shadow chain copy-back` line, then 2 min of sun shadows" (SHADOW-SHIFT-1 s6-7); STATE: owed SHADOW_BACK=2. No run | OFF until the eye check |
| CNF barrier fix / HONEST_PACING / LAND_CHANGED | profile | see 2.1 | | |
| SECTION_MB=2 (freeze fix) | code default 0; launcher `Play-playable.cmd` line 258 sets 2 | CODE + release test | release_defaults test `the freeze fix is on in the release launcher`; REVIEW-MERGE-1 P2: SECTION_MB=2 silently ignored under ARCH-1. **Measured ab.py runs use the rig's older `Play-mangrove.cmd` (no SECTION_MB / HOLDBACK lines), so NO ledgered FAST number contains it** (STATE). Eye: the 12-06 run 101620 had a 1941 ms stall with the launcher line live (cause U_Lim, title stalled, not our prepare) | ON via launcher; pin in profile-playable; freeze fix NOT shown |
| MAP_DECOUPLE=3 (freeze fix, level 3) | code default 3 (exp4 default shift) + launcher line 227 | CODE + EYE (old) | live in the user's exp4 run 20261203-032026 (log-confirmed); no freeze verdict recorded in the board | ON |
| LAZY_HOLDBACK=1 + LAZY_COMPARE_MB=64 (tree flicker fix) | on by default only with LAZY_COMPARE_MB (profile pins 64); launcher line 178 | CODE + EYE (old) | same run; user correction 12-03: ms hide the flashes, judge by eye. No tree verdict recorded | ON; tree fix NOT shown |
| OWN_CPUS=off | pinned `off` (profile + launcher) | user sign-off 12-05 | "USER SIGNED OFF" board 19:0x | ON |
| ASK_FLUSH=1, HEAP_LOOK_QUIET=1 (play046 perf arm) | off | THEIRS measured + CODE | THEIRS isolated A/B (RTX 5080 / 3090: ww_ask 22.2->18.3 ms, heap pass 6.2->4.2 ms); OURS count only, expected 0-1 / 1-2 ms; HARD PICTURE GATE (skinning / write-watch reset): prison + Hawaiian-shirt scenes, RT flicker. Never run on integration | OFF until the picture gate is run |
| Six Darner visual switches (DLSS_WINDOW_HOLD, DLSS_PLANES_ORDER, TEARING, SHARPEN, AMBIENT_ALPHA, DESC_RECORD_PARTS) | all off | EYE (donor line) + review | user eye run 20261205-012257 saw all six on on exp/darner-visual; only complaint (shadow ghost) traced to the exp4 BASE (board 01:3x); review RUN OK + 3 P1 fixes; P2 fixes in 9efbd56c6 (targeted tests 36/0). Not seen on integration; TEARING changes present behaviour (~2 fps THEIRS) | OFF in profile-playable until one eye run on integration (then ON as a bundle) |
| SHOW_NEW_LATER / TABLED_REREAD / PRELUDE_UPLOADS (Darner flicker WIP) | off | CODE only | 9efbd56c6: finish of the WIP, tests 36/0; DARNER-FLICKER agent re-launched 12:28 (unfinished) | OFF |
| ASK_FAST / ASK_SERIAL | off | MEASURED LOSS | ~+3 ms/frame (board 12-04 16:4x) | OFF |

## 3. Proposed `profile-playable.txt` (item 3)

**Not generated, `make_profiles.py` untouched** (FAST / REFERENCE / AUDIT are byte-identical to before; no PLAYABLE function added, so no new test).
If MAX wants it in the tool: add `PLAYABLE_OVERRIDES` (the diff below) applied on top of `profile_switches('fast')`, write
`profile-playable.txt` + `exp-stack-playable.json`, and add one test that regenerates the three existing profiles to a temp dir and compares
sha256 with the committed ones (must fail if any byte differs) plus a test that `profile-playable` has no switch the "known failure" table
marks OFF. Proposal = FAST with these changes only (every other FAST line stays):

```
# changed vs FAST
VICTORY_HEAP_TWIN=ro            # was 1: LD-A1 / MEM-A26 BROKEN under =1 (2.1). ms of `ro` NOT MEASURED; needs one confirming run
VICTORY_KEY_PROMPTS=keys        # user eye PASS (run 101620); exe default stays off
# pinned from the launcher (REVIEW-MERGE-1 P2.5: in-code / launcher defaults not pinned by any profile)
VICTORY_SECTION_MB=2
VICTORY_MAP_DECOUPLE=3
VICTORY_LAZY_HOLDBACK=1
VICTORY_LAZY_COMPARE_MB=64      # already launcher-pinned in make_profiles (LAUNCHER_PINNED), listed for completeness
# NOT set (all default 0, kept OFF): ASK_FLUSH, HEAP_LOOK_QUIET, six Darner visual, SHADOW_BACK, FREECAM_CONSISTENT, FREECAM_PLAYER_FOLLOW,
# ARCH-1 / L0 / ARCH-2 / DNM / UMAPOS / HOST_RT, every diagnostic
```
Decision for the user / MAX, not mine: (a) FAST with `HEAP_TWIN=1` is the config the user has actually seen (run 101620) and the 27-31 ms
number belongs to it; `=ro` is the contract-conforming one and nobody has a frame time for it (INSTEAD: one launch of FAST + HEAP_TWIN=ro at
the helipad would give it); the twin-dependent switches (TWIN_*, SYNC_*, ALIAS_EXTRA_BUFFERS) were last exercised under `ro` only in the
12-05 correctness arm. (b) UNIFIED_BACK=1 / LAZY_LAND=1 / LATE_WAIT_LISTS=256 are also contract-limited (MEM-A26 / LD-A27 / GX-A20) but are the
exp4 "fastcopy" set the user accepted and published; I kept them rather than silently dropping the shipped baseline. Dropping them means
UNIFIED_BACK=0 + LAZY_LAND=0 = the REF-CORRECT arm (30.8 ms @ 3576 draws, copy-back 9.9 ms, 200658, draws not matched to FAST).

## 4. What the release condition still needs (item 4)

Recorded condition (user 12-01 18:40, memory `ship-046-when-trees-freezes-fixed`): trees (tree vanish / flicker) AND freezes fixed, "judged by the
user's eye plus my counts over two launches; not met by an agent's report"; publishing itself goes through scrub, pack, in-game check and the
user's OK for the push.

| need | status 12-06 |
|---|---|
| Trees fixed by eye, two launches | NOT MET. The tree fix is LAZY_HOLDBACK=1 (+ COMPARE_MB=64, in the exe since exp4). The only eye exposure on record is the 12-03 exp4 live play (run 032026), where the user judged perf, not trees; no tree verdict, no two-launch count anywhere on the board. 12-06 eye run 101620 reported foliage distortion in the FREECAM (separate, FREECAM_CONSISTENT) |
| Freezes fixed by eye, two launches | NOT MET / CONTRARY SIGNAL. Freeze fix = SECTION_MB=2 + MAP_DECOUPLE=3. Run 101620 (launcher lines live, exe b95f76714) showed 1941 ms / 179.6 ms / 107.1 ms stalls; card idle ~1.3 s "title had not submitted" (cause U_Lim; streaming, memory pressure with a cargo test beside, or the then-unreviewed prot-fix file-read waits are the named candidates). The run folder is no longer on disk (bvh-runs has no 20261206-101620*), so its switches line could not be re-read: live SECTION_MB value NOT VERIFIED |
| Counts over two launches | none recorded for trees or freezes on any 0.4.6-line exe |
| Publish scope | the 12-03 CONFIDENTIALITY rule: public Mangrove gets only user-cleared GPL feature / fix lines. rel/0.4.6-dev.1 (private fork, 1ae06f579 = freeze fix + holdback, no zero-copy store) is the natural carrier; the integration FAST profile (heap twin, protection arbiter, ...) is PRIVATE research. No item is recorded as user-cleared for publication: NOT VERIFIED |
| Gate | check.py on integration 2c0d45fe9 against 5806fb068: NOT RUN (see 5). No gate on the release carrier since 1ae06f579 (board 03:0x: NO NEW FAILURES + menu 151/0 at that commit) |
| Release itself | needs the user's explicit word; nothing tagged, pushed or zipped by this task |

Eye checks owed (the user), per item, one line each:
1. Trees: LAZY_HOLDBACK=1 on the profile-playable exe, two launches, walk / drive the known tree-vanish spots; say fixed / not.
2. Freezes: two launches, a move to a new area (the 1941 ms stall happened on a long move to -2590,-6056); say whether any stall > 0.5 s.
3. SHADOW_BACK=2: read the `shadow chain copy-back` line, then 2 min of sun shadows (SHADOW-SHIFT-1 s6-7).
4. FREECAM_CONSISTENT: the 6 steps of FREECAM-KEY-1.md (leaves / ground warp while flying); also aim / audio / minimap while on.
5. Six Darner visual as a bundle on integration; TEARING feel; shadows ghost on the new base.
6. KEY_PROMPTS leftovers: vehicle prompts, F8 page, cursor release (not separately confirmed in the 20:1x verdict); F6 plate.
7. ASK_FLUSH + HEAP_LOOK_QUIET: only if the user wants them; prison and Hawaiian-shirt scenes (skinning), RT flicker.
8. HEAP_TWIN=ro: faces, car-drive-by vertex lines (the ARCH-2 failure form), twin canary LOST must be 0 with its positive control > 0.
9. DLSS mode vs RAM lead (open item from 101620) and the Darner flicker switches (agent unfinished).

## 5. check.py on integration (item 5)

NOT RUN. The lock at 12:2x showed: a gate "MAX prepares a measured run" until 12:51:47 (hostrt/census/copyengine batch), a legacy GAME-LOCK
(ceab run), 0 of 3 slots busy but RT-CUBES-1 and DARNER-FLICKER tests queued behind the gate. Historical cost of a full check on integration:
75-160 min of queue + slots, and three earlier integration checks were stopped for trains; the lock rule is "0 during a measured run". Starting
it now would either queue behind the gate for the rest of the batch or block the agents' tests, and I cannot wait for it (one hand-back).
Command for MAX to run when the lock is idle: `python -I W\tools\check.py W\build-integration --base 5806fb068` (through the lock; quote
its WORKBOARD line, not "passed").

## 6. NOT verified (explicit)

- Any ms for FAST over REFERENCE per switch; any ms for `HEAP_TWIN=ro`; whether TWIN_* / ALIAS_EXTRA_BUFFERS act under `ro`.
- That the freeze fix (SECTION_MB=2 / MAP_DECOUPLE=3) and the tree fix (LAZY_HOLDBACK=1) work by eye; live switch values of run 101620.
- Test results of the 12-05 play046 composition; check.py on integration 2c0d45fe9; the review of uma-hot-fix 5f73992e4 (P0-1 fix).
- Which items are cleared for public release; contract ids not named in the notes (shown as "-").
- The ASK_FLUSH / HEAP_LOOK_QUIET picture gate on integration.
