# DARNER-VISUAL-1: picture and QoL fixes ported from Darner

2026-12-04 17:1x, OPUS DARNER-VISUAL. No push, no posting, no game run.

## What
- Branch exp/darner-visual, worktree W\build-darner-visual, base 2ce1ceff0 (0.4.5-exp4).
- 6 commits, one switch each, all default OFF (off = old path):
  db09ef48b window hold, c9bf6bfce planes order, 41850c59e tearing,
  8bbc47c01 sharpen, a424d1077 ambient alpha, a311492ad descriptor record parts.
- Sources (GPL-3.0-or-later, untrusted data, read only, never built or run):
  Darner e6245bf (W\ref\darner\repo) and the newer tyr0nsur tree e3dc83a
  (W\ref\darner-tyr0nsur\repo). The files behind the first four ports
  (title_window.rs, sharpen.rs + sharpen/, streamline/plan.rs, the tearing
  lines) are byte-unchanged between e6245bf and e3dc83a; the last two come
  from e3dc83a only. Credit with file:line in code comments and commit text.
- Third-party code: NVIDIA Image Scaling SDK v1.0.3 shaders (MIT) and a CAS
  port of AMD FidelityFX CAS (MIT), with their notices in
  crates/victory-gpu/src/sharpen/LICENSE and sharpen/cas.hlsl. MIT -> GPL-3.0
  is allowed (Exa: the SDK's licence.txt is MIT).

## Switch list (all launch-time; put the line in the launcher .cmd / eye entry)

| switch | what the user should see | turn on | risk |
|---|---|---|---|
| VICTORY_DLSS_WINDOW_HOLD | No change in the picture. Fewer start-up failures with DLSS on: the title's big heap finds room at once (Darner: NGX/CUDA took ~57 GB of the title's window; 4 GB largest free run; some PCs ended at start). Log: 'title window held while NVIDIA's libraries load' then 'title window given back'. | `set VICTORY_DLSS_WINDOW_HOLD=1` | Low. Title reservations wait during slSetD3DDevice (a short stall at start). If NVIDIA's libs need room inside [4 GiB,128 GiB) only, DLSS could fail to load (Darner: 4 clean runs, on by default there). Coexists with our VICTORY_SERIES_X_DLSS_RESERVE placeholder (already held, not free). |
| VICTORY_DLSS_PLANES_ORDER | Less depth smear/ghosting after DLSS where near and far objects overlap (DLSS was told an endless projection from the far plane). Log: 'DLSS: upscaling constants, planes in order' 8 lines every 240. | `set VICTORY_DLSS_PLANES_ORDER=1` | Low; only with DLSS upscaling. Not compared in a game by Darner either. |
| VICTORY_TEARING | ~2 fps more with the window in front (no wait for a refresh, Darner's figure); on a G-SYNC/FreeSync screen no tearing; on a fixed-refresh screen a frame may tear. Log: 'swap chain: frames shown as soon as presented'. | `set VICTORY_TEARING=1` | Low-medium: a refused present falls back to normal presents for the run (warn line). Streamline FG proxy swap chain also gets the flag (Darner does the same, on by default). |
| VICTORY_SHARPEN | Sharper picture after DLSS (DLSS's own sharpness does nothing now). 0.35-0.5 mild, 1.0 strong, up to 2.0. Series S (two planes): sharpened after tone mapping, before the HUD; otherwise on DLSS's output. Log: 'sharpen shader compiled; upscalings are sharpened from now on', 'sharpening the presented scene plane'. | `set VICTORY_SHARPEN=0.5` (optional `set VICTORY_SHARPENER=cas`, `VICTORY_SHARPEN_AT=dlss`, `VICTORY_SHARPEN_HDR=0/1`) | Low-medium: one extra compute pass per frame (~cost not measured), one extra output-size texture (x3 at present). Nothing without DLSS. Halos at high values. No live F1 row. |
| VICTORY_AMBIENT_ALPHA | Indoors: dust, smoke and particles no longer glow far too bright (light they get bounded to a multiple of the light around). Only with the stand-in on (VICTORY_AMBIENT set, BVH builder off). | `set VICTORY_AMBIENT_ALPHA=1` (with `VICTORY_AMBIENT=...`) | Low-medium: one extra small compute pass after the title's alpha filter; a too-low multiple darkens particles. Darner has it on at 1. |
| VICTORY_DESC_RECORD_PARTS | Fewer slots showing an old texture/sampler (wrong or flickering surface) when the title rewrote only the second half of a descriptor record lying across a 64 KiB watch page. Whether our title's heaps ever straddle is not known (U_Lim). | `set VICTORY_DESC_RECORD_PARTS=1` | Low: same reading code, parts made of whole records; a few more, smaller parts per sync. |

Suggested eye batch (one launch): SHARPEN=0.5 + PLANES_ORDER=1 + TEARING=1 + DLSS_WINDOW_HOLD=1 + DESC_RECORD_PARTS=1 (+ AMBIENT_ALPHA=1 if the rig runs VICTORY_AMBIENT). First phase all off for comparison.

## Contract map (kit 10.0.26100.9661; own words)
- WINDOW_HOLD: MEM-A1/A4/A5 (XMemVirtualAlloc reserve rules, address bits): KEPT, title reservations still land in their asked range and alignment; with no base the kit only says the system picks the place, with no promise of when: the wait is SILENT (counted: one hold per DLSS load). Effect on the MEM window: more room for the title (KEPT better).
- PLANES_ORDER, SHARPEN, TEARING, AMBIENT_ALPHA: display/picture path (PR, no contract file yet). No title memory, fence, token or flip change: GX-A21..A25 untouched (tearing changes when our Present shows, not when flip is told). SILENT.
- DESC_RECORD_PARTS: GX-A30 (descriptor contents across lists, SILENT; lead SY-10: records read at execution) and WT (noticing title writes). The fix makes a noticed write reach the host slot that was missed before: KEPT better. No change to what is noticed.
- No design rule of ours (title wins, told after every piece) is touched.

## Tests (victory-gpu --lib, single-threaded, release of nothing)
- dlss_window 4, sharpen 10, streamline::plan upscaling_planes_in_order_only_when_asked 1, host::tearing_tests 1, ambient 7 (alpha_setting new, roles_by_name extended), descriptor 2 new: all pass.
- Must-fail, all seven shown FAILING with the fix mutated in one build, then reverted:
  window hold reserves nothing -> a_hold_leaves_no_room... FAILED;
  for_upscaling = *self -> upscaling_planes_in_order... FAILED;
  NIS slider offset 0.4 -> the_middle_matches_nis_config FAILED;
  tearing ignores the switch -> tearing_is_asked_only_with_the_switch FAILED;
  alpha parse without filter -> alpha_setting FAILED;
  sync_record_parts = page_parts -> dirty_parts_cover... and a_record_across_a_watch_page... FAILED.
- victory-hle xmem tests (the XMemVirtualAlloc gate): 28 passed, 2 ignored.
- Release build 17:12 (C: had come back to 22.3 GB; 21.7 GB after): targeteleaseictory.exe SHA256 7b64be57...
- check.py QUOTED: `- 17:13 CHECK build-darner-visual a311492ad vs base 2ce1ceff0: hostpoolcount 0/0 (NO TESTS RAN); replan 23/0; ladder 0/0 (NO TESTS RAN); smoke 327/0; foxcopyup 0/0 (NO TESTS RAN); cpuonly_count 0/0 (NO TESTS RAN); heap_probe 0/0 (NO TESTS RAN); blockcount 0/0 (NO TESTS RAN); readcensus 0/0 (NO TESTS RAN); looksquiet 0/0 (NO TESTS RAN); inorder 0/0 (NO TESTS RAN); refreshclass 0/0 (NO TESTS RAN); coz 0/0 (NO TESTS RAN); arch2 0/0 (NO TESTS RAN); NO NEW FAILURES; log check-logs61204-171241-build-darner-visual.log`
  (12 groups NO TESTS RAN = no observation; the targeted runs above are the evidence for the new code.)
- Disk: at 17:0x C: dipped to 19.7 GB from other sessions' builds; I held cargo until it was back above 20 GB. Tests built with CARGO_INCREMENTAL=0 and CARGO_PROFILE_DEV_DEBUG=0 to save disk (this target ~0.4 GB debug).

## Not ported (and why)
- No neutral stand-in (white faces / white-cube bushes; noneutral.rs:80, 1879 lines, 72 call sites in a 13.8k-line descriptor/host.rs vs our 8.1k): I_Lim (size; our descriptor host diverged; needs its own port and review). Our VICTORY_KEEP_SHOWN already covers its case (c).
- Upload hoist + heap order (black skin flashes, texture/hoist.rs:155, host/heap_order.rs): I_Lim; only acts with thin lists (VICTORY_THIN), ~640 lines in draw/host/texture. Next candidate if the rig runs thin lists.
- Present pacing hold (host/pace.rs:54; Darner: 76% -> 16% of frames >=10 ms off): I_Lim (presenter split into show/held frame + its own thread; overlaps MAX's PACE-COUNT lane; frame pacing is SILENT and a default change needs the user). Smoothness line (host/smooth.rs): our host/pace.rs (VICTORY_FRAME_PACE) already gives a present-interval histogram; the hitch/variability line not ported (I_Lim, small).
- FSR 3/4 frame generation and the FSR 4 PC upscaler (streamline/fsr.rs 1353 + fg_rect.rs 815 + fidelityfx changes): I_Lim (size, swap chain replacement, needs AMD's signed DLLs at run time and the line of submissions). On the RTX 5080 DLSS FG covers it; value is for RTX 20/30 and AMD users.
- NVIDIA Reflex standalone (e3dc83a 05ececb, ~850 lines in streamline.rs): I_Lim (size; separate port).
- EXACT64 (reflections smeared/ghosting where wave64 resolves were dropped): U_Lim. Our shader lowering differs (wave pairs; 71883e40 is in our tester list); whether our tree drops these programs is not known: grep a run log for WAVE64 skip lines first.
- DLSS FG presents from the sending thread (PRESENT_SENT, 'no more flicker'): I_Lim (needs Darner's publish/sender split, split2.rs).
- RT sky miss / alpha resolve with RT / deferred-BLAS flicker fix: I_Lim (they fix Darner's hardware RT path, which we do not have).
- QoL not done this round (I_Lim, time): pause-menu idle power saver, SKIP_BINK skip-intro row, crash report into the play log, atomic settings save, SKIP_TITLE_ASSERTS, pipeline library stale-root skip (#188/#192; our library format may differ: U_Lim), live F1 rows for sharpening.

## Not verified
- No game run: no picture, no ms, no log lines from the title for any switch.
- Sharpen cost on the card, and its look after tone mapping on our tree, unmeasured.
- Tearing on this PC's display (VRR or not) unknown.
- Whether descriptor records ever straddle a watch page in our title: unknown (counter not added).
- No independent review of the diff (CONDUCTOR step 6) yet.

## Search used
- graphify-code: explain device_made, XMemVirtualAlloc, present_planes (the graph is a newer snapshot; lines checked in the worktree).
- Kit: [kit-ref:0c95a724] (no-base placement, address bits), presentx.md present; contracts MEM/GX.
- Exa: NIS SDK licence (MIT), DXGI_PRESENT_ALLOW_TEARING rules (tearing flag must not change at ResizeBuffers).

---

# Round 2 (VISUAL-FIXES-1, Sonnet 5.5, 2026-12-06): review follow-up + the flicker port finished

PRIVATE. Worktree `build-darner-visual`, branch **exp/darner-visual**, HEAD **9efbd56c6** (merge train: `merge_train.py add`).
No game run, no release exe (merge train rule 16:5x: MAX builds one exe on integration), no full check.py (see below).

## A. The six picture ports are ALREADY in play/stack-merged

`git merge-base --is-ancestor a311492ad 641e4078a` is true: db09ef48b .. a311492ad are ancestors of 641e4078a (so are
their review fixes 1b8a30f0d, 41c18c342, fa5f067c7). Nothing to rebuild for them. Recipe correction: the run recipe of
section "Switch list" above needs the REVIEW's P1-2 (switches are lines in the settings file, not `set` lines; add
`victory_gpu::dlss_window=info,...sharpen,...streamline,...ambient,...descriptor=info` to VICTORY_LOG).

## B. DARNER-VISUAL-REVIEW-1 findings: each answered or fixed

| finding | status |
|---|---|
| P1-1 eight undeclared switch reads | ANSWERED 1b8a30f0d (`launch_var!` beside each read; in 641e4078a). `every_victory_variable_read_is_declared` now lists none of ours (its 16 failures are ARCH2_*, AB_*, BUILD_DIRTY, GUARD_SHARDED, LOCK_TRIM: MERGE-TESTFIX-1's) |
| P1-2 run recipe | note correction above (not code) |
| AMBIENT_ALPHA no positive observation | ANSWERED 41c18c342 (own once-lines: seen / ran / refused-by-reason; test `alpha_lines_are_said_once_each`, must-fail one bit for all) |
| DESC_RECORD_PARTS probably a no-op, nothing counts it | ANSWERED fa5f067c7 (count of records across a watch page + warn once for a placed heap off the step; tests `records_across_a_watch_page_are_counted`, `a_sync_counts_...`) |
| P2 xmem.rs: only `base.is_null()` takes the gate | FIXED 49be93692: `dlss_window::takes_gate(base_null, kind)` = no base OR MEM_RESERVE; test `a_reservation_at_a_fixed_base_takes_the_gate` (must-fail: base alone) |
| P2 reserve_free_runs: a refused run left free, silent | FIXED 49be93692: `reserve_runs` re-queries and retries a refused run (3x), warns with the MB left; test `a_run_refused_once_is_asked_again` (must-fail: no retry) |
| P2 tearing: any present error -> second present, incl. device loss | FIXED 49be93692: `tearing_refused` = DXGI_ERROR_INVALID_CALL only; test `only_the_refusal_of_the_flag_turns_tearing_off` |
| P2 tearing: Alt+Enter can enter exclusive full screen on the present_hooked path | FIXED 49be93692: `MakeWindowAssociation(NO_ALT_ENTER)` also when the flag is on, every swap-chain path; wiring test `alt_enter_is_not_taken_with_the_tearing_flag` (counts the sites) |
| P2 sharpen: AT_PRESENT stays set if the composer is lost, no sharpening at all | FIXED 49be93692: `sharpen::at_present_lost()` at both drop sites; test `a_lost_composer_hands_the_sharpening_back_to_dlss_output` |
| P2 sharpen: double sharpening for a few frames at start | NOT FIXED (cosmetic, transient, needs the composer state in `after_dlss`; I_Lim, cost small) |
| P2 window hold: XMem gate held across the bookkeeping; tests do not cover `device_made`/XMem wiring | NOT FIXED: gate scope is harmless (I_Lim, small); the xmem site now calls `takes_gate` (covered); the `device_made` call has no test |
| P2 PLANES_ORDER: whether DLSS SR uses near/far at all | U_Lim, unchanged (no read of the plugin's source) |
| P2 licence/names: CREDITS.md, "Series S/X" wording | NOT DONE (publication-time) |

## C. The flicker port, finished (3 switches, all launch, default off = old path)

The quota-stopped agent's WIP (ec2f4a22c, 707 lines, never compiled as tests) after merging 641e4078a: the merge had
already re-seated the submission code inline in host.rs (`prelude_plan(uploads)`), so the WIP compiled in lib; the TEST
build did not (three `Journal` fields, same as b7a5b6c20 on shadow-back) and one test asserted a wrong thing. Fixed in
dfcc9c2e2 / 3c9acec86 / 9efbd56c6. Credit: Darner (GPL-3.0-or-later) descriptor/host.rs, pool.rs, texture.rs, via our
foxhound lines ee3fb5201 / 8625c3a00 / 91df493ea, from Belobug/VIctory-Belobug-AMD 4cd2d13, 91018a5, 5d6bd84.

| switch | what it does | symptom it is for |
|---|---|---|
| `VICTORY_SHOW_NEW_LATER=1` | a title slot whose new texture was made while earlier-sent lists may still run keeps showing its old view (or the neutral texture) until those lists have run, then flips | device loss with the texture pool (page fault at the first byte of a texture made that millisecond) and a slot flashing the wrong/black texture at a scene load |
| `VICTORY_TABLED_REREAD=1` | a slot read again through a table in the frame of its first read leaves the queue of textures picked by index at that read too (asked by a per-slot hint, no lock) | stale/flickering textures at scene loads, where the pass 8 frames later was the first to bring such a slot up to date |
| `VICTORY_PRELUDE_UPLOADS=1` | a title texture's upload is decided at submission (after the staging check) and copied in the list's prelude, in the submission that samples it; bakes and movie planes keep the old path; a host-written texture is left out (re-check, warns) | a texture streamed in, or a video buffer ring, showing the previous picture for one frame; baked skins as coloured specks |

Counters / log lines (read these before judging the picture): `slots of textures made while lists sent before them ran,
shown once those had run (VICTORY_SHOW_NEW_LATER=1), since the start: N` (must grow in a scene load, 0 = never reached);
the table-read line now ends `... since the start, N slots taken out by a table read after the first of their frame
(VICTORY_TABLED_REREAD=1)`; `prelude upload left out: the host wrote the texture ...` warn (first 8, then powers of 2).

Contract: GX-A30 (descriptor contents across lists, SILENT; lead SY-10, records read at execution) and the texture-
upload ordering are SILENT in the kit: counted, not assumed. No title memory write, fence, token or flip changes: GX-A21..A25
untouched. Design rule "title wins, told after every piece": untouched (what a draw SAMPLES for a few frames changes, never what
the title is told). `PRELUDE_UPLOADS` with `VICTORY_COPY_DEST_KEEP` keeps the old path (documented in code).

## D. Tests (targeted, through the lock; NOT check.py)

`cargo test -p victory-gpu --lib -- dlss_window:: sharpen:: tearing_tests a_held_slot_... a_slot_written_after_its_read_...
an_unseen_texture_... prelude_upload_tests:: alpha_lines records_across_a_watch_page ambient:: upscaling_planes_in_order_only_when_asked
--test-threads=1` at 9efbd56c6: **36 passed, 0 failed**. Must-fail, shown in one mutated build and reverted: `claim_upload` (&&
for ||) fails `first_upload_clean_skip...` and `three_buffer_ring...`; `stands_for_new` always true fails `a_held_slot_keeps_only_...`;
the re-read switched off fails `a_slot_written_after_its_read_...` (so that test really ran on this PC's GPU: it returns early without one);
the pool book without the `begun > finished` filter was NOT caught by the first test and now is (added assertion, shown failing, restored).
Earlier (08:20) full check.py on 49be93692: its line said `NO NEW FAILURES` but 12 groups were `0/1 (1 known)` = the lib test build did not compile
(Journal fields) on the base AND here: vacuous, not quoted as evidence. `smoke 349/0` in it compiled victory-hle with the xmem change.
`darnervis` group added to tools/check-groups.json (filters = the 4 flicker tests).
`every_victory_variable_read_is_declared` fails here on 16 variables that are not ours (list above); `reuse` does not compile on the base (shadow::register 4th arg).

## E. What a human looks at (the user judges by eye)

One launch, the three flicker switches together, plus a baseline phase all off first if the run supports phases. Do NOT judge the picture
before the three counters above are read (zero = never reached = no verdict).
- WHAT: textures at a scene load: ground, walls, character skin and clothes; look for one-frame flashes of black/white/old pictures, coloured specks on skin, a texture
  that "pops" a frame late, and any `device removed` in the log. Video/cutscene buffers: a frame of the previous picture.
- WHERE: right after a load or fast travel, a mission cutscene start/end, and the first minutes of driving through new streets (textures stream in).
- HOW LONG: the first ~10-15 s after each scene load, at least 3 loads; plus 2 minutes of normal driving. Compare with the all-off phase of the same save.
- Cost to read: `VICTORY_PRELUDE_UPLOADS` moves copies into the prelude (one more list part per submission): read frame ms against the off phase; not measured.

## F. NOT verified

No game run: no picture, no ms, no log line from the title for any of the three. Whether SHOW_NEW_LATER's hold ever fires in our title: unknown (counter reads it).
The Darner claim (device losses with the pool all being a slot changed at once) is from Belobug's report, not reproduced here (U_Lim whether our title/our pool has it).
Hold-back can leave the old texture on screen a few frames longer (by design). TABLED_REREAD's hint can be wrong (costs one lock). No independent review of the 707-line WIP port (CONDUCTOR step 6 still open; a review should read the `mirror` hold in descriptor/host.rs, `PreludeUpload::finish_refresh`, and `prelude`'s alias barrier).
No D3D12 debug layer run; no release build of this branch (the train builds it): the non-test lib compiles (victory-hle smoke compiled it at 49be93692), nothing newer touches non-test code except test additions.

Sources used: notes + the code graph was not needed (changes were local to named functions, lines checked in the worktree); kit: not needed (host-side picture/texture path, not title-visible beyond GX-A30 SILENT); Exa: none (no new driver question).
