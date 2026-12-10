# ZEROCOPY-STATUS (2026-11-30, read-only map; no build, no game)

Sources: MAX-WAVE1-CHECK.md, WORKBOARD.md, docs/zerocopy/* on friend/max-gdkx-findings (MAX-ZEROCOPY-1/0, HANDOFF), STAGE2-PULL-IN-PLACE.md (lxcky77), branch logs, headers of memclass.rs / land.rs / shadow.rs in build-rel045-dev2. Friend = lxcky77. Kit: GDKX 10.0.26100.9661 (paraphrased).
No friend branch has a push newer than the Wave 1 check: tips are stage1 bae627057, heaps 203cb8780, shader 69211a347, counters 1a694be59, stage2-design ece40e7d3 (all 11-30 13:40-13:58). So no later push fixes anything below.

## 1. Stages as designed, and state

| Stage | What | Designed | Built | Tested | Measured |
|---|---|---|---|---|---|
| 0 | Probes: heap on title pages through our view, GPU store/CAS, view-B protect/unmap/remap, byte race, commit cost | MAX-ZEROCOPY-1 | exp/max-zerocopy0 a3d274ad5 (tests only) | 4 ignored card tests, 5080 | DONE. In-order stores ~50 GB/s (8 MB 0.17 ms), scattered ~430 M/s, CAS 8 MB 1.05 ms. Part opens on today's SEC_RESERVE pool if pages committed. View B protect/unmap/remap 13/13 incl. 200 rounds during a 159 ms dispatch. Byte race: plain store loses 41-65 % of racing CPU bytes, CAS+retry ~1 %, AND+OR ~6 %, 16-bit masked store 0. SEC_COMMIT pool = +5.8 GB commit. Source: MAX-ZEROCOPY0.md |
| Counters (Task E) | VICTORY_COPYBACK_SPLIT: where copy-back time goes per frame | friend | -copyback-counters 1a694be59 | 10/0/0 + registry green | NOT measured in a game. Ready for a run |
| 1 core (Task A) | GPU pass lands changed dwords of a card copy into title pages before the fence ("land in place") | HANDOFF Task A | -shader 69211a347 (zerocopy_merge.rs, still masked CAS) | 21/0/1 software; FXC cs_5_1 compiles; 5080 race test FAILS 3/3 | Branch pass 148 ms (ref in PC mem) / 67 ms (ref on card) per 8 MiB dense; scratch masked 1-thread-per-dword + bitmap on card 0.44 / 0.16 ms. Source: WAVE1-CHECK s.2-3 |
| 1 parts (Task B) | Title pages as heaps (2 MiB From::Part cache, VICTORY_POOL_COMMIT, private path) | friend | -heaps 203cb8780 | inplace 20/4/5, parts_logic 10/0, xmem 30/0/1 | 5080 part test passes only with VICTORY_BURY_LAG=0; commit-leak test undecidable (system commit noise +-900 MB) |
| 1 hooks (Task C) | Flight hook points, CAS pass wired in, indirect dispatch, land_in_place at flight end | friend | -stage1 bae627057 (merge of A,B,C; zero_copy switch default 0) | plan 10/0; WARP hook tests 0/4 as pushed | none; no game run |
| 2 | Pull in place: copy engine pulls dirty CPU-written blocks from title heap into VRAM card copies (zero_copy>=2) | STAGE2-PULL-IN-PLACE.md (375 lines, design + refute) | no code | none | none. Design baseline only: preparing 21.5-23 ms, copies 10.4-10.8 ms (51-53 MB), copy-back 8.8-9.5 ms (7.8-7.9 MB) at cap 256 |
| 3 | not defined in the files I read | - | - | - | - |

Estimates only (no stage measured in game): stage 1 -3..-5 ms (ceiling -6), stage 2 about -5 more, stage 1+2 -8..-12 ms. Stage 1 prize is smaller now: WORKBOARD 16:05 notes copy-back is ~3.7 ms with unified_back (see 4).

## 2. Open faults from the Wave 1 check (12) vs later pushes
No later push exists, so all 12 are open at the pushed tips.
- A1 P0: merge uses CAS, loses CPU bytes on the 5080 (84,878-106,897 undone per 2,000 landings). Fix known: masked stores (0 lost).
- A2 P1: dense landing 67-171 ms per 8 MiB. Fix measured: one thread per dword, bitmap/counts on card (0.44 ms); also look at stamps once per piece.
- A3 P1: race test pattern (alternate bytes) cannot be landed by masked stores; model/WARP tests cannot catch A1. Needs card test as gate.
- B1 P1: locked-bytes budget freed only after the retire lag (64 submissions): 3 WARP tests + card test fail; trim compares an inflated count.
- B2 P0 (private path only): title VirtualFree fails with 87 while heap open. B3 P0 (private only): free with counters 0 skips epoch bump (read only, not reproduced). B4 P1: VirtualQuery BaseAddress bug refuses addresses past the first 4 KiB of a 64 KiB block. B5 P1 design: parts only open on SEC_COMMIT, but stage 0 showed reserve-pool parts open if committed. B6 P2: evict_idle_parts has no caller. B7 P2: wrong HRESULT (1453 vs 1455) cached forever.
- C1 P1 test: all 4 WARP hook tests fail (Shadow::carded_over leaves lazy at 0; private memory gated off). One-line patch in WAVE1-CHECK s.8. C2 P2: switch off is not byte-identical code (OWNERS mutex twice per landing, stamp table from VirtualAlloc).
- D: stage 2 design stale in 3 places (calls POOL_COMMIT a prerequisite, treats stage 0 as open, builds phantom-write case on CAS).
- E: none.
Private path (B2, B3) stays gated off by default in 203cb8780; VICTORY_ZERO_COPY must stay 0 in games.

## 3. Blocked on the friend vs buildable by MAX now
Friend owns (do not collide): zerocopy_merge.rs, host/zerocopy*.rs, inplace.rs / parts_logic.rs, titlewins.rs, STAGE2 doc, branches -shader/-heaps/-stage1/-stage2-design. WAVE1-CHECK.md and the scratch masked pass were handed to them; whether they apply it is their call.
Blocked on friend (their files): A1-A3 pass rewrite in their module, B1-B7, C1/C2 test and code fixes, stage 2 update (D).
MAX can build now without touching those branches:
- Task E game run (counters ready): launch with VICTORY_COPYBACK_SPLIT=1, read per-frame split by class. Needs a queued run slot (rules: batch it).
- Stage-0-style measuring step MAX-ZEROCOPY0 asked for: count changed dwords per frame by class (whole dword / whole 16-bit half / lone byte, run lengths) in CPU merge_piece, plus the two naming logs (placeholder part replaced; per-hot-block writer pipeline). Decides how much stage 1 can cover. Lives in shadow.rs/xmem.rs on a MAX branch off dev, not their branches.
- MAX-WAVE1-masked-scratch.rs: a standalone masked-store pass + race and timing harness as its own module (dxc needed for 16-bit stores; FXC cannot).
- Test of GPU read cost of title/reference memory (in-order 16-31 MB from an imported part vs CopyBufferRegion to VRAM first), unmeasured.
- Reference-in-card-memory / one-copy-at-end design for `held`.
- LOW_PRIVATE_WATCH is parked (v3 asking 3.74 ms/frame, over the 2 ms bar), so parts stay on section views.

## 4. Which title memory first, and what copy-back it removes
- First target (stage 0, section 5): the 174 MB heap (0xae00000) in the 185 MB placeholder reservation, flags 0x7 (32-bit graphics address memory), section views, per-draw constants mixed with dynamic data. Hot 64 KiB blocks (9c probe, hits/lines): 0x47ff0000 2399/142, 0x477a0000 2210/128, 0x47780000 2174/127, 0x48010000 1495/89, 0x48030000 1129/67, 0x47fc0000 532/33. Pages already committed, so parts open on today's pool. Their GPU writer is unknown and the memory class of these pages is not logged (recording gap at xmem.rs:164).
- Class view (memclass.rs): classes unknown, gpu-ro, wc, coherent, noncoherent, cpu-only, uncached. Console contract lets us skip copy-back only for gpu-ro. unified_back=1 (port of [#3838](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/3838)) skips wc/coherent etc. but is NOT contract-safe; upstream made it default 11-30 but off under hardware ray tracing (DXR lighting blinked). Zero copy is the contract-safe way to the same saving because all classes become "the same bytes".
- Today's copy-back volume: at cap 256 about 9 ms per frame (fetch 2.8, merge 4.9, guard opens 1.1) for 7.8-7.9 MB per frame (9d line); 55-60 MB per frame of copies in (preparing). land.rs: earlier run record-1 landed ~1,500 pieces of 64 KiB, 98 MB, on 58-60 ms of a 104 ms frame. Stage 1 only covers changed bytes the card wrote into openable parts; share not yet counted (the changed-dword-class counter is the unknown). With unified_back 1 WORKBOARD notes ~3.7 ms copy-back, so what remains for stage 1 to remove is roughly that, not 9 ms. Bytes removed per frame: not measured.
- 11-28 reader probe: 1.3 GB WC pool the title reads (75 blocks read; 11.08 MB of 12 MB skippable copy-back is in the allocation that is read), so class skipping alone is unsafe, zero copy is not.

## 5. Unknowns
1. No measurement of stage 1 in a game (zero_copy=1 never run; Task E counters never run).
2. Share of changed bytes that are whole dwords / whole halves / lone bytes in hot blocks (lone bytes stay on CPU).
3. GPU writer and exact memory class of the hot blocks.
4. Cost of GPU reads of reference/title memory for the pass; whether the card-held reference is enough.
5. Commit-leak of opened parts (test undecidable on a busy machine).
6. B3 reproduction; private path need at all.
7. Whether lxcky77 will take the masked-store fix, and when Wave 2 is planned.
8. Whether guard faults, stamps (titlewins) and relay landing order still hold with the pass in a real flight (no game run).
9. Stage 3 and Wave 2 scope not in the files read.
10. Remaining gain after unified_back (~3.7 ms copy-back) and after resend fixes.
