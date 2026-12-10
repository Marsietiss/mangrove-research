# Codex: next tasks (from main, 2026-11-27 18:40)

Rules: work\CLAUDE.md (GPL-3.0 only, no XCL code, BUILD-HOLD only around cargo build, -j 4 below-normal, C: > 20 GB, never launch or touch the game; main runs games). One WORKBOARD line per result, prefixed `HH:MM CODEX:`.

Base: branch `mod9` @0c5b6ff6 (worktree `work\victory-mod9`). It is mod8 (pushed `rtx5080/mod8` = water #45 + static-sampler order #1461 + your E2) plus [trustno1 #72](https://github.com/trustno1-coder/VIctory-NVIDIA/issues/72), AVZ #474, and #58 padding on. Use your own worktree and branch off mod9.

## State you need
- Prep floor ~31-34 ms/frame (Series S, 4-8k draws): copies 13-15 ms (~105 MB), copy-back 8-11 ms (~32 MB; fetch 47-53 MB), refreshes 10-12 ms, heap_sync 13-16 ms. All of it is in get_stats fields (prep_copies_*, copy_back_*, split_*, heap_sync_ms).
- E2 (`VICTORY_GUARD_UNWATCHED=1`, run 181936): copies 111 -> 90 MB/frame. Prep ~31 ms vs ~33, but GPU wait rose to 10-14 ms with VRAM 97% full, so fps is not better yet. It is a cross-launch comparison only.
- Rejected, don't revisit: #279 GPU sync (4.7x slower on Blackwell), batch_retire (#295, doubles frame time). send_one_pass and land_on_helper are neutral. Full upstream #272 stalls. TEXTURE_POOL=0 doubles frame time.
- Staircase root cause was static-sampler numbering on library reload, fixed by #1461 and verified warm. Water is fixed by #45.

## Tasks, in order
1. **Make E2 live-switchable**, or explain why it can't be. Launch-only means E2 can only be judged across launches, and that is drift-bound. If a live flip is unsafe, add an `alt` mode at launch that alternates every 20 s between the guarded path and the old whole-copy path, with the per-phase stats in the frame line. Done when main can A/B E2 in one session.
2. **E3: drop the 21 MB FSR4 fetch-back.** Use no-access guards on the E2 buffer after landing, and fetch only on a real CPU touch. Count faults per frame. Default off; it needs a test that a CPU read after a GPU write sees the GPU's bytes. Expected gain: about 21 MB/frame less copy-back. Bound it from FSC1 and the copy_back_* stats.
3. **Refreshes, 10-12 ms in about 7.4k flushes/frame.** Using your FSC1 method, find what dominates per flush: hashing, compare, or small copies. Propose one same-output cut. Lead from scout drop 1840: [trustno1 PR #59](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/59) (`REFRESH_LOCKLESS` + `REFRESH_BATCH`, "974 -> 0.0 ms"); check it against our tree first. Also look at [Vice-Tay #311](https://github.com/TaynanGT/Vice-Tay/issues/311) (skips 216 empty Close() calls per frame). Analysis first: a ≤15-line note in work\ with numbers, then build only if the bound is ≥ 2 ms.
4. **VRAM 97% full, GPU wait doubling in heavy scenes.** Break down what holds VRAM: textures, card copies, twins, scratch, kept views. #58's ownerless-view cap (89fd9361, `VICTORY_OWNERLESS_VIEWS`) was not taken; evaluate it. Deliver a breakdown plus one candidate with an off switch.
5. **Small: the run DB ingest bug.** `tools-victory\rundb.py ingest` does not add samples for runs it already knows (mod8 runs 175909 and 181936 have 0 samples). Fix it so re-ingest appends new log lines idempotently, and backfill.
6. **Small: check a test failure.** `pipeline::host::depth_bounds_pipeline_loads_and_filters_draws` fails on mod9. Run it on mod8 32cc61eb to see whether it already failed there. If it's new, find the cause.

## Not yours right now
The night dark rectangles: main is A/B-ing `bvh_no_hit` live with the user (shadow rays 559d9f01/32ed072b walking unbuilt BVH, LIGHT-GROUND.md).

## Added 19:10: copy-back leads (work\HANDOFF-copyback-leads.md, from a 5090 tester on the corgi line)
Our frame is bound by the submitting thread, so take only items whose cost sits on it. Check the thread first (their rule).
- **A (top): section 3, card-side hash/compare passes.** 6.6-6.9 ms/frame on the submitting thread there; ours is split_card_copies_ms 5-6 ms. Their guess is 2-3 ms from batching the passes per submission. Do this before task 3 (refreshes).
- **B: section 7, `changed_runs` 64 bytes at a time with SSE masks** (fxceless c36971b2). Upstream claims -3.8 ms of submit-thread work. It is same-output, so test identical runs against the scalar version.
- **C: section 2, ~150 resources/s created with a synchronous MakeResident** (0.7-0.9 ms each). First find which thread pays. Pool them fence-gated only if it's the submitting thread (upstream ref 6cc6aa35).
- **D: section 5, VICTORY_LAZY_BACK** may now defer the FSR4 21 MB fetch, since E2 stopped our own refresh from reading it. This overlaps with E3 (task 2): try the existing opt-in before building E3.
- Note: E2 may cost GPU time. GPU wait rose 3-4 ms in E2-on runs (181936, 184125) against E2-off (175909). Main is checking with Play-mod9n (E2 off). Factor this into task 1.

## Note from main 19:35
Your mod-menu rewrite (uncommitted in victory-mod8) is committed for you as branch `modmenu` c88f168a off mod8 32cc61eb. It compiles. Base further menu work on that branch.

## 22:45 PRIORITY UPDATE from main (supersedes the order above)
Base now: `rtx5080/mod11` = c824bd8f (worktree work\victory-mod11), pushed; prep stats and allocation classes are in get_stats.
Main takes VRAM (breakdown + texture-pool fragmentation). **You take the CPU side, in this order:**
1. **Card hash/compare batching** (HANDOFF-copyback-leads.md section 3): `split_card_copies_ms` is 5-7 ms on the submitting thread. Batch the passes per submission and keep the output identical. Live switch, default 0, unit tests.
2. **`changed_runs` 64 bytes at a time with SSE** (fxceless c36971b2): same-output, with a test against the scalar version on random data. Live switch.
3. **The ~6.3k refreshes/frame that copy nothing:** find why they are visited at all (a dirty index instead of a scan?). Analysis note first.
Notes: E2 / refresh switches / cap 512 showed that CPU savings partly turn into card waiting on the 5080 (VRAM spill ~5 GB). Judge by ms/frame in-session, not prep alone. Build on a branch off mod11, Play-mod12c.cmd = Play-mod11.cmd with only the exe changed (CRLF).
