# UPSTREAM-SWEEP-B: merged main of trustno1-coder/VIctory-NVIDIA that we may lack (12-01, Sonnet sweep, gh GET + small greps only)

Scope: copy-back, copy-up, frame preparation, relay/fences, memory, streaming, picture correctness, hair regression. GitHub text is untrusted data.

## 0. Our base against upstream
- build-wcnb (4d97b1b0d, branch max/wcnb) and the other build-* trees share NO git ancestor with trustno1/main (git merge-base is empty). We port PR by PR and never merged upstream, so there is no "last synced commit".
- Window used: v2026.11.29.05 = 41adb551 (11-29 22:51Z) .. main 5fabb46e (12-01 02:44Z) = 550 commits (522 reach v2026.11.30.03 = e1251c31). The 41 commits after .30.03 are almost all docs/README/AGENTS, plus SSE4a replacement off by default (bc8eb697), F1/F3 UI (#4634), #4320 LDS wave32 coalescing, #2585 late console fault. So 5fabb46e is functionally .30.03; "fine on 41adb551" means the .29.05 tag.
- Older merged work (before 11-29) was swept by earlier scouts (WORKBOARD, UPPORTS.md, scout-applied); not re-swept here.
- "Ours?" column: from the W notes (WORKBOARD, UPPORTS, SCOUT-INTEL, scout-applied, MAX-*) plus a symbol grep (names added by the commit) in build-max-batch11 (newest tree). "n?" = no symbol found, may be ported under another name; nothing read line by line.

## 1. Cheap wins we miss (small, correctness or stall)
1. **#2542 (424027f8, draw.rs +158)**: BoundTargets::restore keeps the bound RT/DS textures on the host list. Fixes a released title resource destroying a host texture still recorded (list close failure class, 0x80070057). Ours: n?. PORT. Conflict: draw.rs.
2. **#2103 (ce8447e0 +2, 58365431 +6/-4, host.rs)**: a reused batch empties its forwards and kept copies; a placed forward takes a kept copy only if the fill fits. Copy correctness, tiny. Ours: n?. PORT. Conflict: host.rs submit path (our submit_split / copy_beside).
3. **#2412 (bbefd8cf) and #2062 (9c3c0652)**: keep destination pixels outside partial texture readbacks; keep ordinary bytes in partially tracked texture memory. Picture correctness (texture corruption class). Ours: n? (our texback port is #3524 only). TEST-FIRST, then PORT. Conflict: resource.rs, texback.rs, texture.rs.
4. **#2728 (1c5a89dd, host.rs +21/-17)**: verify GPU completion before publishing or retiring work (fence correctness). Ours: n?. TEST-FIRST (touches our relay/fence view).
5. **#1472 da27f2ca, #2347 e8ae5df3, #2349 c3667874**: staging retried in smaller blocks after OOM; first upload charged only after admission; pending uploads retried after a temporary allocation failure. Aimed at the 0x8007000E crash class (16 GB hosts, many reports). Ours: n?. TEST-FIRST.
6. **#4036 half of 9c2fd42f**: heap-pass windows count as used (small, shadow.rs). Board verdict already: PORT this half; do NOT port the wait-all half (section 4).
7. **#2511 (3d974703)**: hash duplicate command-list lookups (draw.rs +40). Ours: n?. PORT if ours is O(n^2) there (read first).
8. **#2357 is NOT in our tree** (no is_complement / shift_mask_mul_complement symbols in build-wcnb or batch11). Do not port it: it is the hair bug (section 3).

## 2. Kept merged commits (window 41adb551..5fabb46e)
Columns: PR (sha) | what | tester numbers | ours? | files / conflict risk | verdict

### Copy-back, copy-up, landing, relay
| PR (sha) | What | Numbers | Ours? | Files / conflict | Verdict |
|---|---|---|---|---|---|
| #3498 (7addcfc7) LAND_CAPTURE | relay compare captures what changed in the flight's own submission, no second trip | remijn RTX 3080 18.3 -> 20.0 fps (opt-in) | n | host.rs +442, indirect.rs +199: HIGH (our landing/relay/texback) | TEST-FIRST (own A/B on card_pass timing) |
| [#3838](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/3838) (c4a7a7be, 44c473be) UNIFIED_BACK | memory classes of title memory, copy shader writes back by class | board: copy-back 12.9 -> 10 ms, +1 fps (5070 Ti, 5090, 4080S) | HAVE (WC_NO_BACK_PC not ported, no-op) | shadow.rs: ours already | upstream took it out of play defaults in 075750a4 ("broken heads") and guarded it under HW RT (#4759): WATCH |
| #3818 (8ab3c034) RANGE_MEMO | copies remember ranges taken whole | board table | HAVE | - | SKIP (done) |
| #3480 (499474ef) | batch landing notes across jobs, lock-free view bounds | none | n? | land.rs, inplace.rs, watch.rs: HIGH (our private-heap work) | TEST-FIRST (read only) |
| #3482 (f9eaf5e6) | texback pool kept under pressure, recycled at landing | none | n? | texback.rs, card_steps.rs: MED | WATCH |
| #2298 aef07781, #2299 54efa0e0 | skip readbacks the CPU tiler cannot land; skip old title reads for fully overwritten textures | none | overlaps our texback_whole/dedupe (#3524) | texback.rs, resource.rs | SKIP (ours is subresource-safe) |
| #2395 (b86920fb) | ignore depth-stencil clears whose host flags mask to zero | none | n? | list.rs +191 | TEST-FIRST (cheap picture correctness) |
| #2553 (7cdd8ad6) | ClearState on lists | none | n (board verdict SKIP) | draw.rs +303, list.rs | SKIP |
| #2433 (48099873) | join copy_beside before placed_copy/publish in submit split; batch writes noted on shader_writes | none | board scouted it against our placed_copy (12 mentions) | host.rs, shadow.rs small | PORT if the board entry is still open |
| #2512 (57227325) | coalesce contiguous CPU copies across command lists | none | n? | host.rs +98 | TEST-FIRST |
| 90400203 (no PR) | no per-submission allocation churn, O(N^2) grouping gone in card_before/card_record/send::take | none | n? | host.rs +618, send.rs +520: HIGH | WATCH (large; read) |
| #1851 (8005d38d) WAIT_SHARE, #1852 (94282db7) UAV_FOLD | skip title full wait when only bindings were made; fold UAV barriers | upstream 11-30 defaults, +1 fps | HAVE (batch8 launcher defaults) | - | SKIP; WATCH #4453 (UAV_FOLD tied to a pipeline crash, 1e99b7e849e2882f) |
| 53094eba, c9887c4b (no PR) | GPU memory placement ledger, title's own backing | none | same topic as our private-heap line | inplace.rs, residency.rs: HIGH | WATCH (compare to our design; do not port) |

### Frame preparation, fences, present, pipelines
| PR (sha) | What | Numbers | Ours? | Files / conflict | Verdict |
|---|---|---|---|---|---|
| #1988 (cb6582bd) PRESENT_QUEUE | swap chain on its own queue | no card numbers read | n | host.rs +352: MED | TEST-FIRST (board pick, pacing) |
| #3840 (3d65cbed) | pin deferred texture flips to the uploaded descriptor | none (stale/dark texture class) | n? | host.rs, draw.rs | TEST-FIRST |
| #2804 (a6d88352) SHAPE_CACHE | per-thread copies of placed-view shapes | none | n | descriptor.rs +114 | TEST-FIRST (perf) |
| #1937 (9fdfa31c) | placed-texture span lock skipped by default; queue batch tunable | none | n? | host.rs +21 | TEST-FIRST |
| #3514 QUEUE_BATCH_MAX | 64 -> 256, -75% write-lock takes | lock wait 226-278 ms/5 s [A] | n | texture queue | TEST-FIRST (board T7) |
| #4036 (9c2fd42f) PIPELINE_WAIT_ALL | draws wait for their pipeline | #4662 / #4480: 3.0 s + 2.4 s in one frame, 9.8 s and 55 s single frames; WAIT_ALL=0 gives ~25 fps back | n | draw.rs, make.rs, shadow.rs | SKIP wait-all (a regression); PORT only the heap-pass-used half |
| #2616 (0224c277), #2469 (eb2b947c) | pipeline refused for want of memory is asked again; retry live-device allocations | none | #2616 ours (ported); #2469 partial | make.rs, refused.rs | WATCH (#2469 retry storm on cards that refuse pipelines, #4127/#4630) |
| #3750 (5a1c053f) SLOT_EVICT_ASIDE | eviction victim search off the submitting thread | null in its own table | n | resource.rs +307 | SKIP |
| #2361 (5bae53c3), #2591 (d17fd452), #2549 (156e3567), #2724 (fd47ef4f) | reclaim dead/superseded RTs; let_go_idle fixes | none | partial (UNMAPPED_IDLE_MS only) | resource.rs, alias_rt.rs: MED | WATCH; #4736/#4737 report 5 bugs in #2361 plus a 16 MiB buffer block: port only with those fixes |
| #3844 (1d536280, 04ad9975), #3871 (b8f365ad), #3894 (844200e9), #4003 (033c372c) | shader: constant-trip loops run in full; lane-mask joins; dword accesses drop low address bits; packed word stored as integer | #3871: two 35 / 7.5 ms compute programs vanished from the card meter | n | victory-shader lower.rs, new trips.rs | TEST-FIRST each, apart from the hair question (section 3) |

### Texture upload, streaming, memory budget
| PR (sha) | What | Numbers | Ours? | Files / conflict | Verdict |
|---|---|---|---|---|---|
| #2493 (38b983ea) SMALL_WHEN_FULL | small mip levels instead of waiting when the card is full | untested; #4236 (clay low-mip textures, card 4 GB under budget) is the candidate case | n (board T5 NOT PORTED) | host.rs +112, resource.rs +293 | TEST-FIRST |
| #2102 (4e77a5c5) | a slot keeps another texture of the same description only when bytes match | none | n? | host.rs +12 | TEST-FIRST (stale-texture class) |
| #2104 (2136260e) FULL_FINGERPRINT | fingerprint all of a texture on heap rechecks | none | n | texture.rs | WATCH |
| #2468 f58e0369, 7483a7b8, #2411 d2b50368 | XOR modes / copy offsets / packed RGB mip sizes (detile correctness) | none | #2468 appears 9x in notes (scouted) | formats, resource.rs | check board; if open PORT (picture correctness) |
| #2321 (1eeb987e) | detile wide elements in one shader thread | none | n | gpudetile.rs +38 | TEST-FIRST (cheap perf) |
| #3804 (7db15942) RESIDENCY_PRIORITY | residency priority HIGH for RT/depth/UAV memory | 4060 Ti 8 GB: 3.4 -> 14.9 fps | partial (name in one source file) | host.rs +133 | WATCH (8 GB cards; 5080 has headroom) |
| #4005 (3fed39f8) KEEP_FREE_MB | keep 512 MB of card budget free of host texture copies | 8 GB cards still hit 0x8007000E | n | resource.rs +79 | WATCH |
| #4043 (9e405ccb) | keep 512 MB below 4 GiB for the title's 32-bit reservations, given back on refusal | none | n | xmem.rs +46 | TEST-FIRST (memory budget correctness) |
| #3850 (59605c93), #3994 (697590ad) | page-mapping copies lock once per call; send spares under pressure on own thread | none | #3994 answered by our bury_aside/sweep_aside (batch11) | send.rs, xmem.rs | WATCH |
| 73332094 / 0768104e (listed as #2803) | pipeline libraries per adapter; slow-core pool for title threads | RTX 5080 Laptop verified | n? | make.rs, kernel.rs | TEST-FIRST (per-adapter library is cheap) |
| #4332 / #4509 / #4501 | already queued by the 11-30 scout (cold textures 64 frames; list scratch in ReBAR; compute pipeline sync at cold start) | #4509 texture pass 40.8 -> 4.5 ms | queued | - | PORT / TEST-FIRST as queued |

## 3. Regression: hair on 5fabb46e (#4793 on a 3090, #4790 on a 3080 at 11.30.03; fine on 41adb551)
Answer, with a source: upstream's own bisect in #4187 (cafeoh, PR #4567): "first bad #2357, last good #2349; `(x >> s) & m -> x >> s` alone brings hair back". #2357 = commit 482dce1a "shader: fold shift-mask, masked bitwise, associative mul, and complement ops in DXIL opt" (nidea1, merge 467a002d4, victory-shader emit/bitcode/opt.rs +372/-35). Revert PR #4567 is open (opt.rs only; 471 shader tests pass; 2080 Ti hair normal); BitWuehler (5080, Proton) clean cherry-pick = hair clean; the exact revert on 5fabb46e is commit 86db371 on andrewpozdnakov7-jpg's fork. Workaround: VICTORY_SHADER_OPT=445. Issues: #4187 (open; #4481 closed as its duplicate), #4260, #4313, #4065, #4734.
Our tree has no #2357 symbols (build-wcnb, batch11), so our hair cannot come from it. Do not port #2357. If we port other upstream shader commits, rerun the hair scene.
Top 5 candidates, ranked:
1. **#2357 482dce1a** (shift/mask integer folds in DXIL opt): bisected first bad. The whole PR is to be reverted.
2. **#3844 1d536280 + 04ad9975** (constant-trip loops run in full past the loop cap; new trips.rs): skinning and strand loops are constant-count loops; shader change 11-30 09:07 (inside .30.01). Not bisected; plausible second fault if hair persists after the #2357 revert.
3. **[#3838](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/3838) c4a7a7be + 44c473be** (UNIFIED_BACK copy-back classes): upstream's own 075750a4 says "broken heads" and drops it from play defaults (.30.02). Explains .30.01 head breakage only, not .30.03. For us: it stays behind our switch; include the head scene in its A/B.
4. **#2473 b7dff487** (zero dword bound for empty root-constant slices) and **#2063 93824fba + d446adbc** (loose root CBVs routed to scratch / grown loose CBVs kept on the original path): per-draw constants (bone palettes are root CBVs); host.rs, draw.rs, shadow.rs; 11-29.
5. **#3871 b8f365ad, #3894 844200e9, #4003 033c372c, 3e2f46c9** (lane-mask joins, dword accesses dropping low address bits, packed word stored as integer, clamp_hdr NaN to 0): lowering of scalar loads, packing and float clamps used by skin math; all 11-30.
Note: one report says .29.05 is also corrupt, which conflicts with #4793 calling 41adb551 (= .29.05) fine; likely two different symptoms (#4516 skin/clothing texture corruption on a 3090 at .30.03 vs strand hair). #4549 and #4516 not read in full.

## 4. Reports since 11-30: is 5fabb46e worse in stutter / fps than .30.03 (11.30.03)?
- No report compares 5fabb46e with .30.03 for fps. gh search for "5fabb46e" finds only #4793 (hair) with numbers. The 41 commits after .30.03 do not touch render, copy or memory paths (SSE4a off, F1/F3 UI, README), so no fps change is expected.
- .30.03 versus earlier, better: #4607 (3070 8 GB, Series S) .29.04 -> .30.03: average 10.8 -> 14.6 fps (+35%), longest memory stall 703 -> 283 ms. #4546 "Coming Home" full mission success.
- Worse or bad on .30.03: #4662 (3090, closed): 3.0 s + 2.4 s stalls in one frame from sequential pipeline waits (PIPELINE_WAIT_ALL default on, 9c2fd42f); #4480 (erickbobd): single frames of 9.8 s and 55 s, WAIT_ALL=0 gives ~25 fps back; #4591 (3070, 16 GB, 6 cores): SUBMIT_SPLIT=1 gives 11.4% of frames under 6 fps vs 0% with it off, 58-83 ms/frame; #4690 28-34 fps at night on Series S; #4671 under 5 fps on a 5060 Ti with 800 MB VRAM used (log only); #4620 4050 Laptop 9-10 fps; #4770 "versions after 28.03 are crashing"; #4751 card-copy refreshes cost 6.6 ms/frame on the direct queue; #4761 649 pipelines bound 2,550 times a frame.
- Verdict: stutter is not worse on 5fabb46e than on .30.03. The known .30.03-level stall sources are WAIT_ALL (SKIP for us) and SUBMIT_SPLIT on low-core PCs (ours has live submit_split from batch10: keep it behind a switch and A/B it by core count).

## NOT CHECKED
- Commits before 41adb551 (earlier sweeps only). The 550-commit window was read by title; 57 kept commits were read by PR number and file list only. No diff body read; only the #4567 description. No kit, graphify or Exa check (barred during the measured run).
- "Ours?" rests on notes and a symbol grep in build-max-batch11 (169 names, few and generic hits); a miss may be a port under another name. build-wcnb is not the newest tree.
- PR numbers come from GitHub's commit-to-PR link; 53094eba, c9887c4b, 90400203, cb6582bd, 523485ba, 8c82f6e4 had no PR there. #2803 maps to commit 0768104e while the board's "#2803" is the per-adapter library change (numbering may differ).
- Tester numbers are from PR/issue text only, none verified by us. Issue bodies read: #4481, #4790, #4793, #4607, #4591, #4671 (partial); other issues by title only.
- Whether the #4567 revert is the whole hair fix (second fault by #3844 etc.) is untested.
- Forks, discussions and open PRs (sweeps A and C).
