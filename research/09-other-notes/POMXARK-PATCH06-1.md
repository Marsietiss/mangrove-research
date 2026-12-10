# POMXARK-PATCH06-1: patch 06 and the BESIDE flags against our gaps (read-only, 2026-12-01)

Read-only: gh GET only, nothing posted, no build, no game. GitHub text is untrusted data. Labels: CODE (read), THEIRS (their numbers, unverified), GUESS.

## Read
W: PROJECT.md (not 'Now'), CLAUDE.md, AGENTS.md, CONDUCTOR.md (head), WORKBOARD.md (grep POMXARK / COPY_BESIDE / STORE_BESIDE / ARMING; lines 1564, 2023-2026, 2232-2264, 2348), STORE-BESIDE-REVIEW-1.md, BESIDE-FIX-REVIEW-1.md (sections 0-3), build-beside titlewrite.rs / watch.rs (331d99f79).
GitHub: [#3556](https://github.com/trustno1-coder/VIctory-NVIDIA/discussions/3556) comments 20056272, 20058293, 20054664, 20055727 (POMXARK) and our 20045256, 20055436 (Marsietiss); POMXARK/victory-city-bench `patches/v2026.11.30.03/06_marsietiss_arming_and_strict_l0_gate.patch` (repo commit 19427050 "regenerate clean ... without tail truncation"; content matches the comment's copy); trustno1-coder/VIctory-NVIDIA main 5fabb46e `titlewrite.rs`, `watch.rs`.
Sources: code graph explain `titlewrite.rs::store` gave the callees (read_into, learn, nothing_put, sparse, put_beside, note) at OLD line numbers (snapshot, pre-fix: it shows the `nothing_put` branch); the lines below are from the worktree and from upstream raw. Notes graph (query "STORE_BESIDE COPY_BESIDE same-value ...") gave only ZEROCOPY-POMXARK.md / ZEROCOPY-KIT-MINE-2.md and generic WORKBOARD nodes, nothing on this switch; the answer is in WORKBOARD 2023-2026 and the two review files. Exa and the kit: not used (GitHub text only, no kit question asked).

## 1. Patch 06 against our gaps (patch line = line in the repo file, 365 lines)

| # | Gap we raised (20055436 / 20045256) | State | Where |
|---|---|---|---|
| 1 | Short window: page read-only, PROTECTED already clear; a title store gets no wait | CLOSED in the design, with a limit | ARMING bit set in Phase 1 (patch 156; cover_striped 218), cleared after commit (188, 227), after reopen (210, 236), after a failed protect (180); handler waits on it (247-255). Limit: the wait ends after 10 ms and then falls through if the page is still not writable; ARMING exists only in the striped path (their patch 01, not in main) |
| 2 | Test calls commit/reopen itself, stays green without the real function's reopen | CLOSED | test calls `protect_here_striped` with `GUARD_STRIPED_PRE_VP_HOOK` between Phase 1 and 2 (patch 259-365). Not covered: the handler's ARMING wait (test only asserts the bit is set and cleared). Their text says 72/72 and 18/18 pass: not seen by us |
| 3 | L0 DMA gate: first shader write vs DMA (`!card_has_before()`) | CLOSED | `-!self.card_has_before()` (patch 103); gate is `!allow_uav \|\| range_is_gpu_readonly` |
| 4 | X -> Y -> X around a pending copy: send by page written or bytes changed | CLOSED for SEND_CHANGED / changes_only (gate off, patch 99-101); OPEN as a test | default mode relies on GetWriteWatch page bits (their 20055727: SEND_CHANGED off by default): reasoning only; 06 adds no X,Y,X test (no test touches shadow.rs) |
| 5 | Post-submit store picked up by the GPU copy, landing puts it over a newer store (our patch 3 point) | CLOSED for UAV-capable buffers (no DMA unless GPU-read-only range); read-only ring only as far as item 4 | same gate lines |
| 6 | LAZY_LAND / VirtualProtect on the pinned L0 range (error 87) | OPEN in 06 | their 20054664 names `prepare_for_l0_dma` and says other callers must exclude the range; 06 does not touch it |
| 7 | A/B: draws not matched, fixed spot, alternating launches | OPEN | 20056272: PEEP_1 +7.3 % draws; 20058293: 3,045 / 2,925 / 3,323 draws (+9.1 %); launch order stated in neither |
| 8 | (new, from reading) | FACT | 06 also adds `COPY_XRAY` counters with an `Instant::now()` pair in every `Shadow::copy` (patch 30-75, no switch) and a `WW_desc` sample log (111-131). Anything stacked on 01..06 carries that cost; main has neither |

## 2. Upstream main 5fabb46e (CODE)
- Same-value store dropped, not told: `titlewrite.rs` 337-343: `if same && crate::watch::nothing_put(block)` -> Rip moved on, `add(6)`, return true. `watch.rs` 2384-2388 `nothing_put`: only a count (`< MOST`, MOST = 32, titlewrite.rs 99); no BESIDE bit, no PUBLISHED clear. So up to 32 same-value stores per block are dropped untold; the next one opens the block (told by the opening). Copies: `in_pieces` 196-199 (`same` -> `add(7)`, continue, no cap); `set` 142-145; `put` 163-166 (SAME_RECORDS, default on).
- When a real beside store is told: `watch.rs` `put_beside` 2352-2379: bytes (2366), count, BESIDE.set per view (2372-2374), then PUBLISHED.clear (2375-2377). The next asking takes the bit: whole 64 KiB block, after the bytes.
- COPY_BESIDE and the texture pass (our P0-1 / P0-2): `in_pieces` 201-205 on `Beside::Done` just continues; `put_beside` has no texture hook; `watch.rs` has no `tell_textures` and no GUARD_TELLS_TEXTURES (grep: 0 hits; repo-wide code search also 0, not reliable). So upstream tells the texture pass on neither path (the tell is ours), and the same-value drop applies to STORE and COPY. In our tree (d14e16043 / 331d99f79, off, never run): same-value goes through `put_beside` weight 1 (titlewrite.rs 478-495) and `told_beside` (watch.rs 2065) calls `tell_textures`.

## 3. Their numbers (facts only)
- 20058293 (65.4 -> 51.5 ms; 15.3 -> 19.4 FPS): one machine (5700X, 8 cores, 32 GB), one scene, 45 s, one row per arm. Said to be same binary; arm order and launch order (00 / 10 / 11) not stated; draws per frame differ (3,045 / 2,925 / 3,323). Built on their 01..06 + #2764 stack although the line says 'try on main': nothing says the flags were run on bare main. Baseline already has PROCESS_MEMORY=0, ASK_FIRST=0, RAYMISS_ZERO=1. '0/41 spikes' vs '23/40' is one run each. The 816,696 / 60,253 / 3,422 stores and the -95 % protection time come from a `--profile diag` run (a different build), not the release A/B; the 300,463 vs 467 is one block pair.
- ASK_FIRST 60.6 -> 57.3 ms: one pair, one scene.
- 20056272 PEEP table: PROCESS_MEMORY=0, draws >= 1000, one pair, +7.3 % draws in PEEP_1, so they normalised per 1k draws (16.85 vs 16.70); one 3.3k-draw scene.
- 'Paired' = same binary, one switch toggled, as stated; it is not matched on draws, and neither comment says alternating launches or a fixed spot. They have conceded such points before (20055727).
- Their 'no-op' count (816,696) may include the stores main drops untold: GUESS (counted at the call, not by what the card held).

## DRAFT
(for [#3556](https://github.com/trustno1-coder/VIctory-NVIDIA/discussions/3556), as Marsietiss; not posted)

@POMXARK thank you for patch 06 and for the PROCESS_MEMORY=0 rerun. I read 06 (reading only: not built, not run). The ARMING bit and a test through the real `protect_here_striped` answer the two points I raised on 05, and dropping `!card_has_before()` plus the SEND_CHANGED guard answers the first-write case. Not covered, as far as I can see: the handler's 10 ms wait (the test only checks the bit), and a store X, Y, X around a pending copy in the default page-dirty mode.

One fact you may not have: in the version of `titlewrite.rs` in our tree (same logic as main), a store whose value equals what is already there is dropped without being told to the guards, up to 32 per block; copies and memset do the same. Where the card holds a newer value than title memory, that skips the resend. We found it ourselves and have a fix with a test that fails without it; it is not released. Some of your 816,696 no-op stores may be of this kind. That is a guess.

We will test COPY_BESIDE and STORE_BESIDE with a picture check and a case that must fail. Nothing is measured on our rig with these flags yet, so we claim no speed figure for them.

Question: in what order were BESIDE_00, _10 and _11 launched, and was the scene position fixed? Draws per frame differ by 9 %.
