# Bench lab audit — POMXARK/victory-city-bench and POMXARK/victory-pc-opt

Checked 2026-11-30, read-only through `gh api`. Bench repo at `5502727f`; code repo at `1c5bf418` (xmem.rs read at `4e591ded`). Nothing was built, run or posted.
Every entry below was re-opened by the checker; line numbers are those of the files at these commits. "UNSURE" marks a cause we could not settle; in those cases only the data contradiction is claimed.

Counts: 57 auditor findings. 54 confirmed (3 of them are duplicates folded into another entry, so 51 entries below). 3 dropped. 9 sub-claims removed from confirmed entries (listed in C).

Correction to our own first read: `ZEROCOPY-POMXARK.md` L15 and L20 repeat "heavy 2 GB/f" and "fits their 64 MiB L2". Both are wrong for the reasons in A1 and A12.

## A. Confirmed findings, strongest first

### Lab benchmarks (EXP-046 / EXP-048, the headline)

1. **"2.0 GB/f GPU skinning" is about 13 MiB/f.** Claim: README L34, LAB_STATE L16, THEOREMS T51/T53 (L99, L101), EXP-048 md L12/L16/L40, EXP-046 md L16/L40. Data: `src/exp048_writewatch_l0_alias.rs` L491 `skinReads=160`, L495 `Dispatch(384/64)`; each of 384 threads does 160 loads of 16 B: 384 x 2,576 B = 0.94 MiB per dispatch, x14 submits = ~13.2 MiB/f. `src/exp046_hot24m.rs` L283 `("Heavy 2GB", 160)`, L443: ~13.1 MiB/f. Counting the whole 256 B stride as footprint still gives only ~210 MiB/f. Consequence (was a separate finding): their own placement rule gives 2.0 GB / 12.8 GB/s = 156 ms (THEOREMS L40), but M2 Heavy measured 5.88 ms (`exp046_hot24m.json`), so the "4.56x GPU" comparison is not about 2 GB.
2. **EXP-048 M3 vs M1 (2.45x) is not shown to come from the tracking method.** Claim: README L41, LAB_STATE L16. Data (`exp048_writewatch_l0_alias.json`): write 3.39 vs 2.32, track 0.74 vs 0.60, memcpy 1.30 vs 1.30, submit+sync 10.68 vs 2.37 ms. 8.31 of the 9.53 ms gap (87%) is in submit+sync, where both modes record the same lists (src L456-464) and GPU time is the same (0.2888 vs 0.2904 ms). One run, 30 frames, fixed order M1 first (L327-332). Cause of the 8.3 ms: UNSURE.
3. **EXP-046: the same CPU work measures 8.71 and 14.43 ms.** M1 Light and M1 Heavy differ only in a shader constant, and GPU time is subtracted (src L466). `exp046_hot24m.json`: 8.71 vs 14.43 ms. The 6.18x and 9.37x ratios (EXP-046 md L29-34, LAB_STATE L17) sit on that spread. Fixed order (L283-284), one run.
4. **EXP-046 M3 has no dirty tracking.** It copies exactly the blocks the bench just wrote (src L423-427, `start_blk + k`). "missed_writes == 0" therefore tests only M1. The tracked version in EXP-048 gives 2.45-2.70x, not 9.37x.
5. **"Byte-exact verification" checks one dword per 64 KiB block.** Claim: README L15, EXP-046 md L22 ("every block of every frame"). Data: exp048 L511-514 and exp046 L464-473 compare 384 dwords once per frame; every written block has all 16 pages written (exp048 L398-400), so page-level detection is not exercised. `exp023.rs` L939-955: 3 u64 per block, every 5th frame. `demo.rs` L1811: `verified_ok: true` is a constant, quoted as proof in EXP-004 md L67.
6. **"Full 174 MiB foundation proof" opens and watches 24 MiB.** EXP-048 md L1, L41; LAB_STATE L37. Data: heap opened over `HOT_BYTES` only (src L239); `GetWriteWatch` only on that range (L237, L257, L426); every `VirtualProtect` targets the other mapping (L112, L352, L373, L419, L536). Their own probe says a title-side `VirtualProtect` on a privately opened range fails (`exp005_probe.json` row 5 `guest_vp_allowed: false`; THEOREMS L55, error 87), and the code repo's `inplace.rs` L33-36 says the same for decommit/release. The shipped unmap path ignores the `VirtualFree(MEM_DECOMMIT)` result (xmem.rs diff at `4e591ded`). Phase 2 as planned is untested against these. (Includes auditor 2's phase-2 finding.)
7. **P1 "100% write detection (64/64)" is one trial, count only.** exp048 L258-266 (`cnt == 64`), fence wait after every submit (L506): CPU writes only, no concurrent GPU access, no GPU writes into the watched range.
8. **T51 and T53 "CPU" numbers are different metrics.** EXP-046 = wall minus GPU timestamps (L466), background threads yield (L135). EXP-048 = full wall incl. 14 fence waits (L386, L523), background threads spin (L319-322). Shown side by side in LAB_STATE L16-17.
9. **"Light 24MB" reads ~0.36 MiB/f.** exp046 L283 (4 loads) = 384 x 68 B per dispatch. Its 0.14 ms says nothing about a 24 MiB set fitting a 64 MiB L2 (EXP-046 md L16/L39, LAB_STATE L17/L21, THEOREMS L102). The "<= 64 MiB" threshold is untested.
10. **M4 refutation covers one design.** Arithmetic holds (336 MiB/f in 27.56 ms = 12.8 GB/s), but the bench diffs the whole 24 MiB on each of 14 submits (L476-485). "Never implement GPU-side diff" (EXP-048 md L38) is wider than that.

### Physical constants

11. **4,678 GB/s is used as GDDR7 speed.** THEOREMS L11, L13, L41 ("L1 GDDR7 (931-4,678 GB/s)"), EXP-046 md L17, PROGRESS L31. A 256-bit GDDR7 bus at 30 Gbps is 960 GB/s. `probe.rs` reads the same 64 MiB 16 times; EXP-005 md L26/L39 itself says "L2-cached".
12. **PCIe generation is stated three ways and never read.** EXP-005 md L45: "PCIe 3.0 x16 Link Speed" for 12.8-13.0 GB/s. EXP-004 md L18/L70, FUNDAMENTAL_AUDIT L38/L80, THEOREMS L31: "PCIe 4.0 x16, 24 GB/s". PROGRESS L30-32: "PCIe 4.0 x16 ... 12.8-24 GB/s". `exp017_gpu_hw.csv` header has no link field. Which limit 12.8 GB/s is: UNSURE.
13. **UPLOAD -> DEFAULT copies run far above the "PCIe" figure.** `exp008_results.json` copy_queue: 42 MiB in 0.1438 ms (DIRECT, ~306 GB/s) and 0.3644 ms (COPY, ~121 GB/s), labelled "PCIe Upload". EXP-046 M1 Light: 14 MiB in 0.0708 ms GPU. Cause UNSURE; the label and the "staging copy is PCIe-bound" assumption do not match the data.
14. **Strided-write GB/s counts footprint, not bytes written.** `demo.rs` `k += 8`, `probe.rs` comment "Logical cache-line footprint"; 96 MB / 13.41 ms = 7.16 GB/s carries ~12 MB. The WC vs WB comparison (README L51-52, EXP-004 md L71) is not like for like.
15. **WB write constant "17.6-23.8 GB/s" (THEOREMS L15)** vs `exp005_probe.json` sequential WB 10.17, 9.60, 17.87 GB/s: two of three below the floor.
16. **Equation 3 "empirically confirmed" (EXP-006 md L51-53):** the 2.0 GB/frame input is asserted, not counted, so 156.25 vs 158.1 ms is a fit. Compare A1: the lab's own "2 GB" shader moves 13 MiB.
17. **T6:** CPU read of GPU_UPLOAD was measured only with scalar 8-byte loads (`probe.rs` L168-173); the sfence remedy has no control (`probe.rs` has no sfence; the C->G check at L549-552 has no with-sfence run; exp046 L370 always uses it).
18. **T31 "one core saturates the UPLOAD WC bus at 2.70 GB/s"** (THEOREMS L79, EXP-023 md L49) vs 11.40 GB/s sequential WC on the same machine (`exp005_probe.json`). The limit belongs to the 8-byte scatter pattern.

### Laws contradicted or not supported by their own raw files

19. **T17 30.79x** (THEOREMS L65) vs `exp011_calibrated.json`: A 0.841, D 0.249 (3.37x), E 0.146 ms (5.76x); EXP-016 md L33-35 says so. THEOREMS not updated.
20. **T18** (THEOREMS L66, 200 us optimal) vs calibrated bg=14: 50 us 0.486 (best), 0 us 1.469, 200 us 0.883, 500 us 3.064. T23 (L71) corrects it but T18 stays listed.
21. **T13 "exact optimum G=2"** (THEOREMS L61): in `exp008_results.json` gaps 4/8/16/64/4096 all make 1 call over 103.125 MB and give 1.32/1.64/1.42/1.09/1.17 ms. That 0.55 ms spread for identical work exceeds the 0.23 ms win (0.999 -> 0.771); G=2 p90 1.515 is worse than G=0 1.262. md table omits G=16 and G=64.
22. **T1 "VAD lock collapse 2.37 -> 10.53 ms"** (THEOREMS L49): that is per-call time summed over threads (`guards.rs` L761). Frame time in the same tables: 23.45 vs 23.55 ms (EXP-001), 17.19 vs 17.02 ms (EXP-003).
23. **T3 vs T53.** EXP-003 md L16 shows Faults/f = 0 for write-watch; "~15,000 traps/f" (L26) is asserted. T3 (THEOREMS L51) says do not replace 64 KiB read-only guards with 4 KiB write-watch; T53 (L101) does exactly that and wins. Both stand. (Includes auditor 2's duplicate.)
24. **T2 "+42% memcpy from TLB shootdown"** (THEOREMS L50): EXP-003 L15 Move 23.69 -> 33.62 ms is summed over 6 threads; frame 17.19 -> 18.03 ms; no TLB/IPI counter; one run.
25. **T34 "per-reservation lock, 4.80x"** (THEOREMS L82): no lock instrumentation; 4.80x mixes gap and thread count. `exp026_rtx5080.json`, threads alone at gap 8 MiB: 0.874 -> 0.538 ms (1.62x) at bg=0, 2.275 -> 0.615 (3.70x) at bg=14. At bg=14 W5/W6/W7 (1.87/2.17/2.02 ms) beat 1T (2.95). md table omits W4-W6.
26. **T30 (2.07-2.42x):** timed work differs per variant. `exp023_rtx5080.json` bg=14: copied 19.48 MB/f (A1) vs 6.36 (A5), faults 648 vs 373; the full-pool catch-all is untimed (`exp023.rs` L920-937). Lock-wait ratios from the json are 166x and 421x, not "155-327x".
27. **Demo, T4/T5 (README L49-53):** `exp004_demo_bench.json` city: ExecuteIndirect alone moves list time 0.174 -> 0.081 ms and frame 13.78 -> 13.70 ms; "35x" compares 2.82 ms (emulated, city) with 0.08 ms and README L53 pairs it with the indoor list count (204). The architectures also carry different amounts of data to the GPU; no GPU timestamps in `demo.rs`.
28. **EXP-017 md L30-32 ranges vs `exp017_gpu_hw.csv`:** "Heavy outdoor gpu_util 84-100%" but rows 20:52:49-20:54:46 include 62, 32, 47, 18, 53, 58, 15, 37, 0, 28, 23, 46, 15, 19; clk 2182 MHz and 47.76 W at 20:53:10. Loading window "98-100%" includes 39 and 3.
29. **EXP-018 md L23: "41.2% mean busy, 54% idle"** vs `exp018_gpu_hw.csv` from 21:03:48: 39 samples, mean 83.1%, min 57. The md's own nvidia-smi cell says "64-90%". The two are not reconciled; the 41% source has no raw file.
30. **T54 cause** (PROGRESS L104, THEOREMS L102): "L2 overflow over PCIe" and "missing snapshot" are inferred from one reverted diag run; bytes over the link not measured (45 ms x 12.8 GB/s would be ~576 MB/f for a 356 MiB set). "NEVER direct L0" as a law is wider than one run.

### Live numbers, baselines, pairing

31. **Diag numbers under a `--release` label.** README L6 and PROGRESS L21 put VirtualProtect -86.6%, VEH -71.3%, GUARDS -43.7% under "Live Production --release OOTB"; EXPERIMENTS L71 and LAB_STATE L13 say these are the diag run EXP-048B vs EXP-047B. Their own EXP-050B shows a diag win becoming a release loss (LAB_STATE L33).
32. **One run has three sets of numbers.** EXP-020: 13.80 FPS all-3D, 2,925 frames, p95 98.7, 0/145 s hitches (its own md L14-18); 14.98 FPS, 3,476 frames, p95 114.3, 13/197 s (EXP-029 md L12-19); 11.97 FPS (EXPERIMENTS L57, PROGRESS L18/L48, README L6). "+51.5%" uses 11.97.
33. **"+51.5% first 80 s" is not like for like.** Input tape changed after EXP-020 (EXPERIMENTS L52; EXP-029 md L34); many stacked changes between; the window is the one AGENTS L154 calls "3D warmup", while README L21 (Rule 4) says to measure only the 186-240 s plateau.
34. **"Paired A/B" for T53 is one run per arm.** Code README L4; n=41 / n=16 are windows inside one run (16 x 5 s = 80 s). The switch is read once into a LazyLock (xmem.rs `low_private_watch`), so in-process pairing cannot apply. `experiments_ledger.csv` ends at EXP-029 (53 lines) though README L64 says it covers to EXP-048C. No raw files for EXP-030 onward; the tree has only EXP-001..029, 046, 048.
35. **No noise estimate behind +11.3%.** EXP-039 and EXP-044 are effectively the same config (both launchers already set the join switch to 8: `Play-VIctory.cmd` L34, `scripts/play.ps1` L24, unchanged since the root commit; EXPERIMENTS L63 says so) yet give 16.01 vs 15.44 FPS, first 80 s 16.09 vs 15.05 (PROGRESS L19-20). EXP-041, same effective config: 18.37 FPS / 56.92 ms.
36. **EXP-044 is "RELEASE_VERIFIED_4" but slower** than the release before it (15.44 vs 16.01; 15.05 vs 16.09). Its ledger row (L66) gives no all-3D figure; 15.44 first appears as the baseline for +11.3%.
37. **EXP-039 has two all-3D values**, 16.21 (EXPERIMENTS L61, COMMUNITY_UPDATES L40) and 16.01 (L72, LAB_STATE L10). Against 16.21 the gain is +6.0%, not +7.4%.
38. **EXP-039 "+8.1% vs EXP-035" uses 14.88**; EXP-035's own row gives 15.41 for its first 80 s (L57). Against 15.41: +4.4%.
39. **"First time < 60 ms"** (EXPERIMENTS L72, PROGRESS L94): EXP-041 reported 56.92 ms (L63), on a different window that is not stated.
40. **EXP-048B GUARDS wait is 43.81 ms (LAB_STATE L13) and 68.13 ms (L38)** for the same run, unexplained.
41. **EXP-050B "0 switch diff vs EXP-048C" uses 17.36 FPS and copies 16.59 ms** as baseline (LAB_STATE L33); EXP-048C is 17.19 and 16.15.
42. **Plateau "-28.2% vs EXP-044":** EXP-044's plateau entry is at "4.7k dr" (L66) vs 5,204 draws/f; its Refr baseline is published nowhere. EXP-047B (the diag "before") ran with an extra filter later reverted (L69).
43. **"Live paired A/B won -5.39 ms"** (PROGRESS L55): that is EXP-027 B vs EXP-025 A, two runs (EXPERIMENTS L49). The paired part is -2.65 ms.
44. **Diag baselines against release results:** EXP-020 "2x-2.8x" (EXPERIMENTS L42) compares to diag EXP-016/018 (EXP-020 md L12); EXP-029 "3x-4x total" (md L33) likewise.
45. **No visual check recorded for the memory-backing change.** EXPERIMENTS L71-72 list "0 err" only; EXP-044 does record screenshots (L66). AGENTS L156 requires visual correctness; PROGRESS L105 says "0 flicker".
46. **Headline puts the unshipped alias next to live numbers.** README L5-6, COMMUNITY_UPDATES L65. Shipped code opens no heap: `4e591ded` touches only xmem.rs; in-place level defaults to 0 (`inplace.rs` L89); launchers set neither switch. 2.70x is lab M2; shipped is M3 (README L41 says so).
47. **Tested build hashes are not in the public code repo.** 73ab8ba, acffb7b, c543d04, a88e94e, 7e654af, ef20a2a: "No commit found" (a 7-char control, 4e591de, resolves). Public history is six commits from a parentless root.
48. **Shipped doc comment credits the default switch with "release 16.21->18.37 FPS"** (host.rs diff in `8ec801c7`), the EXP-039 vs EXP-041 comparison the ledger itself labels DIAGNOSTIC_AUDIT (L63); it also says T48, which is the reverted pair (L64).
49. **FUNDAMENTAL_AUDIT L53-54, L62** still recommends GPU_UPLOAD or direct L0 heaps "in 0.2 ms"; later results close both (733-775 ms/f, T54). 0.2 ms is the code repo's `inplace.rs` L27 figure (header L10: software adapter); their own probe measured 8.13 ms.
50. **Headline numbers rest on unpublished runs** (README L6, LAB_STATE L9-13): every live delta is one run per build, across builds.
51. **New memory path is tested by one case** (xmem.rs diff at `4e591ded`): map 4 fresh pages, one store, `count >= 1`. Visible in the diff and untested: commit does not carry over existing page bytes; `VirtualFree` result ignored; alias logged in one order only; release drops the reservation entry but not the page maps. Whether the title hits these: UNSURE. Facts only; not for the public issue.

## B. What holds and is useful

- Headline numbers match the raw files: EXP-048 (16.12 / 5.96 / 6.59 / 32.51 ms), EXP-046, demo table, EXP-005, EXP-008, EXP-023, EXP-026. The problems are in method and wording, not transcription. Every percentage recomputed is arithmetically right.
- Feasibility fact: on their driver `OpenExistingHeapFromAddress1` succeeds on a `MEM_PRIVATE | MEM_WRITE_WATCH` range and `GetWriteWatch(RESET)` still reports CPU writes (64/64 pages, one trial).
- M2 vs M3 is shown honestly: dropping the 1.30 ms CPU memcpy costs ~1.02 ms GPU (1.31 vs 0.29 ms). Zero-copy over staging is worth ~0.6 ms in their lab.
- GPU_UPLOAD with ordinary scalar CPU reads is a real cliff (727-768 ms for ~3 MiB/f). Do not place read-back pools there.
- M4 arithmetic is consistent with the probe's host-heap rate (12.8 GB/s).
- EXP-005 itself labels the 4,678 figure "L2-cached"; the error is in later reuse.
- Micro-measurements (CreateSRV 0.943 vs CopyDescriptors 0.028-0.050 ms; ExecuteCommandLists CPU 0.192 -> 0.063 ms) hold as one-driver numbers.
- EXP-017: no power-plan clock throttle in the outdoor window (all P0, 15001 MHz memory clock).
- They publish dead ends and reverts (EXP-034, 042, 045, 049, 050B), EXP-016 recalibrates EXP-011 openly, and LAB_STATE L13 separates diag from release.
- EXP-043 is a real in-process paired A/B (4/4 pairs). EXP-029 checked scene alignment (4,750 vs 4,568 indirect execs/f).
- Shipped shape is described correctly in README L41 and LAB_STATE L8: write-watch plus staging copy, default on; the release delta EXP-044 -> EXP-048C is one commit, one file (+209/-5).

## C. Dropped, and why

Dropped findings (3):
- "Zero-copy / DMA" naming (auditor 1): taste. The M2 GPU cost is kept in B.
- "0 VP/VEH" overgeneralised (auditor 2): README L5 states it under the lab bullet and EXP-048 md L40 scopes it to the one reservation; live data (hot buckets 6 -> 0) agrees inside that scope. Not a contradiction.
- DirectStorage in-place path bypasses the private range (auditor 2): the commit does leave `page_window` untouched and `dstorage.rs` `into_pages` calls it first, but that the bytes then miss the private address rests on code reading alone and its impact was marked UNSURE. Not settled without a test.

Sub-claims removed from confirmed entries (9): "a property of the tiny dispatch" as cause of the 4.56x (A1); "inflated by the preceding GPU_UPLOAD frames" (A3); "23.8 GB/s may be cache-resident" (A15); "isolated values are in no raw file" (A20); "pre-flush mode also moves VirtualProtect to a separate pass" (A24); "counters exist only under the diagnostics feature" (A31); "pipeline cache state not recorded" (A33); "EXP-029's 20.14 FPS is above today's 17.19" (A50, routes differ); root-commit line counts (A47).

Folded duplicates (3): EXP-046 H1/H2 arithmetic into A1; phase-2 plan into A6; T3 vs T53 into A23.

## ISSUE DRAFT

**Title: Several headline numbers do not match the raw files and sources in this repo**

Thanks for publishing the raw JSON, the sources and the dead ends (EXP-049, EXP-050B, the EXP-016 recalibration). That made it possible to check the claims. The transcription is accurate; the items below are about what the numbers mean.

1. **"2.0 GB/f skinning" (README L34, T51/T53).** `exp048_writewatch_l0_alias.rs` L491/L495: 384 threads x 160 loads x 16 B x 14 submits is about 13 MiB/f. Same in `exp046_hot24m.rs` L283.
2. **4,678 GB/s as GDDR7 speed (THEOREMS L41).** A 256-bit bus at 30 Gbps is 960 GB/s. `probe.rs` reads the same 64 MiB 16 times; EXP-005 calls it "L2-cached".
3. **PCIe.** EXP-005 L45 says "PCIe 3.0 x16"; THEOREMS L31 and EXP-004 L18 say "PCIe 4.0 x16, 24 GB/s". The negotiated link is never logged.
4. **EXP-048 M1 vs M3 (2.45x).** In the JSON, 8.31 of the 9.53 ms gap is submit+sync (10.68 vs 2.37 ms), where both modes record the same lists and GPU time is equal (0.289 vs 0.290 ms). One run, fixed order.
5. **EXP-046.** M1 Light and M1 Heavy do the same CPU work but measure 8.71 and 14.43 ms. The 6.18x and 9.37x ratios rest on that baseline. M3 copies the blocks the bench just wrote (L423-427), with no tracking.
6. **"Byte-exact" check.** exp048 L511-514 compares one dword per 64 KiB block. `demo.rs` L1811 sets `verified_ok: true` as a constant.
7. **"Full 174 MiB proof".** The heap is opened and watched over 24 MiB only (L239).
8. **README L6** lists VirtualProtect/VEH/GUARDS deltas under "--release"; LAB_STATE L13 says they are diag telemetry.
9. **Baselines.** EXP-020 is 13.80 FPS in its own report, 14.98 in EXP-029 and 11.97 in the "+51.5%" line. EXP-039 is both 16.21 and 16.01.
10. **THEOREMS still lists** T17 at 30.79x (`exp011_calibrated.json`: 3.37x and 5.76x), T18 (reversed by T23) and T3 (opposite of T53).
11. **EXP-017** reports gpu_util 84-100% outdoors; the CSV has samples from 0 to 62% in that window.
12. **`experiments_ledger.csv`** ends at EXP-029, and there are no raw files for EXP-030 onward.

Suggestions:

- Run each comparison as a paired A/B on the same build, interleaved and repeated, and report n and spread. Where the tracking method is the variable, time the stages separately.
- Call the results measurements on one machine and one driver rather than laws or theorems, and mark superseded entries in THEOREMS.
- Log the negotiated link speed and width with each run, and derive stated workloads (bytes read per frame) from the shader parameters.
