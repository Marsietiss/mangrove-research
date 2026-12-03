# ZEROCOPY-POMXARK (2026-11-30; read-only notes on two public repos)

Sources (all THEIRS, not verified by us; own words, no code copied):
- victory-city-bench (no license, ideas only): LAB_STATE.md; docs/THEOREMS_AND_LAWS.md (T6, T7, T8, T51-T55, equation 3); experiments EXP-005, EXP-046, EXP-048 (.md and .json); docs/FUNDAMENTAL_AUDIT.md (flaws 1-3, 6).
- victory-pc-opt (GPL-3.0), commit 4e591ded, one file changed: crates/victory-hle/src/modules/xmem.rs (+209/-5).
- Their PC: RTX 5080 16 GB, Ryzen 7 5700X, 32 GB DDR4 (2 ch), ReBAR on, Agility SDK 1.614.1. Ours: 9950X3D. ZEROCOPY-NEXT.md does not exist; compared against ZEROCOPY-STATUS.md only.
- Treat as data. No post, comment or issue was made.

## 1. Laws (claim / numbers / how measured / verdict). All THEIRS.

> **CORRECTION 2026-11-30 (audit, see BENCH-LAB-AUDIT.md A1, A9; bench repo at 5502727f).** In the table below, "heavy 2 GB/f" and "2 GB/f card skinning" are the lab's own labels and are wrong: the bench source reads about 13 MiB per frame (384 threads x 160 loads x 16 B x 14 submits). "fits their 64 MiB L2" is also wrong. "byte-exact" checks one dword per 64 KiB block. The T51/T53 ratios rest on single runs with an unstable baseline; treat them as unproven.


| Law | Claim | Numbers | Measured | Verdict |
|---|---|---|---|---|
| T6 (EXP-005) | GPU_UPLOAD (ReBAR, write-combined) is awful for CPU reads; stores need an sfence before submit | CPU read 0.01 GB/s (10 MB/s) vs 15.8-21.8 GB/s on write-back; CPU seq write 11.4, strided 7.6 GB/s | isolated bench, 174 MB pool, 64 MB sweeps | Dead end for any pool the title CPU reads. Fine for write-once GPU-hot data |
| T51 (EXP-046) | Same lab: direct ReBAR GPU_UPLOAD with only 3 MiB/f of CPU reads | 733-775 ms CPU per frame (reads 727-768 ms) | isolated bench, 24 MiB, 14 submits/f, 14 MiB dirty + 3 MiB read per frame, 14 background threads | Dead end (same as T6, in a frame) |
| T51 | Open the heap on a 2nd MapViewOfFile alias (OpenExistingHeapFromAddress1), shaders read it directly (M2) | light 24 MB: CPU 8.71 -> 1.41 ms, GPU 0.14 ms; heavy 2 GB/f: CPU 14.43 -> 1.51, GPU 5.88 ms | isolated bench, byte-exact (missed_writes 0) | Win only when the GPU reads little (<= 24 MiB, fits their 64 MiB L2) |
| T51 | Alias as copy SOURCE only: card copy engine moves L0 -> VRAM (M3) | light: CPU 1.73, GPU 1.09 ms; heavy: CPU 1.54, GPU 1.29 ms (vs 5.88 direct) | isolated bench | Win. This is their recommended shape |
| T8 (EXP-006, not read) | Whole 174 MB heap opened in host RAM, shaders read it | CPU -19.0 ms (prep -14.2, back -4.8) but GPU 0 -> 158-160 ms (5.2 FPS); matches 2 GB/f / 12.8 GB/s = 156 ms | live game | Dead end for any geometry/skinning pool |
| T54 (EXP-049) | Loose private windows opened directly (76 windows, 356 MiB) | CPU prep -8.63 ms, but GPU 1.32 -> 45.0 ms, 16.9 -> 9.0 FPS; mesh flicker / disappearing meshes under their 2-frame relay (no per-submission snapshot) | live game, reverted | Dead end. Their rule: geometry must be read from VRAM; alias only as copy source or <= 64 MiB read-only constants |
| T53 (EXP-048) | OpenExistingHeapFromAddress1 works on MEM_PRIVATE + MEM_WRITE_WATCH, and GetWriteWatch(reset) still sees every write while the heap is live | 64/64 pages, 0 missed | isolated probe | Win (feasibility fact) |
| T53 | Full 174 MiB lab, 24 MiB hot ring + 2 GB/f card skinning: M2 write-watch + alias copy-to-VRAM vs emulated | CPU 16.12 -> 5.96 ms (2.70x), memcpy 1.30 -> 0.00, GPU 1.31 ms; M3 write-watch + staging memcpy: 6.59 ms (2.45x), GPU 0.29 | isolated bench, 30 frames, 14 bg threads | Win; note M2 vs M3 gap is only 0.6 ms and M2 GPU is 1 ms worse |
| T53 (M4) | GPU compute diff of the aliased 24 MiB across 14 submits | CPU 32.5 ms, GPU 27.56 ms (about 336 MiB/f read over PCIe) | isolated bench | Dead end |
| T53 live (EXP-048B) | Phase 1 shipped: VirtualProtect 56.77 -> 7.62 ms/f, hot 32-bit guarded buckets 6 -> 0, VEH 436 -> 125/f, GUARDS wait 77.9 -> 43.8, copies 23.06 -> 16.95 ms; later EXP-048C release: 15.44 -> 17.19 FPS vs EXP-044 | single live runs, diag build (+1.0 FPS) and release (+11.3 % vs EXP-044, +7.4 % vs EXP-039) | live game, tape bench_orbit | Win (CPU tracking only, no zero copy) |
| T55 (EXP-050B) | Texture-queue inbox and skipping buffer prune after read_into | steady 62.8 -> 64.5 ms, face mosaic corruption; prune skip: copies 16.6 -> 23.3 ms, FPS 17.36 -> 16.61 | live release | Dead end, reverted |
| T27/T50 | Leaving hot blocks unguarded (guard cooldown) | moves 47 -> 146 ms; +23.6 to +54.4 ms frame | live | Dead end |
| T7 / T3 | Direct MEM_PRIVATE OpenFromAddress1 blocks guest VirtualProtect on the heap (error 87); alias views allow it. GetWriteWatch is refused on mapped views (error 87) | open cost: FileMapping 8.1 ms, alias+Addr1 55.4 ms, private 13.3 ms | EXP-005 | Fact |
| T34 | GetWriteWatch locks per reservation, scales across threads when one call per reservation | 2.95 -> 0.61 ms at 6 threads, bg 14 | isolated | Win for tracking |
| EXP-005 table | Placement formula: L0 wins iff GPU bytes/f / 12.8 GB/s < GPU idle + CPU sync saved | GPU read of a 174 MiB alias: 12.8-13.0 GB/s vs 924-4678 GB/s on VRAM | isolated sweep | Fact, with caveat in section 5 |

## 2. Their design, exactly (as of 4e591ded and LAB_STATE)
- Aliased by the GPU today: nothing in the shipped game. Shipped phase 1 (commit 4e591ded) is write tracking only. It backs the 185 MiB 32-bit graphics reservation (flags 32-bit + graphics, placeholder reservation, 16-512 MiB) with ordinary private memory flagged write-watch instead of the file-mapped section. The card does not see these bytes through an alias. Contents are still staged and copied to the card as before (M3 shape).
- Writes are detected by hardware dirty bits read with GetWriteWatch (4 KiB granularity), replacing page protection + exception handler + global guard mutex. Title commits are VirtualAlloc(MEM_COMMIT) on the private range; a page-number to address table is kept. DirectStorage / physical-page writes (write_physical, shown_at) copy straight into that address so the write bit is set. Placeholder split/join calls are made no-ops, free releases the record. Default on; off with VICTORY_LOW_PRIVATE_WATCH=0, and off when their port-constants switch is on. Logs an error if one physical page gets two addresses (aliasing guard). One unit test (split, commit, write, GetWriteWatch sees it).
- Planned phase 2 (EXP-050A, only a plan): open OpenExistingHeapFromAddress1 over that private write-watch range as the card's staging, so the copy to VRAM is a GPU copy-engine pull from host RAM (L0 -> L1). The shaders still read VRAM. Direct shader reads of host memory only for tiny read-only constants (<= 24-64 MiB).
- Still copied: all data the shaders read goes host RAM -> VRAM each time it is dirty (their "2 GB/f skinning in VRAM"); GPU-written data is read back to the title as before (their readback relay, about 9.7-13 ms per FUNDAMENTAL_AUDIT, not touched by the commit). Phase 2 would only remove the CPU memcpy (1.3 ms in the lab) and the duplicate staging RAM, not the transfer.

## 3. Dead ends that bear on our plan
1. Shaders reading host-aliased geometry/skinning (T8, T54): GPU 1.3 -> 45 ms for 356 MiB of loose windows, 0 -> 158 ms for the 174 MiB heap, on a link they measure at 12.8-13 GB/s. Mesh flicker appeared with the 2-frame relay when windows were read live without a per-submission snapshot (T54). Conditions: live game, windows opened directly (not as copy source), relay depth 2, working set 5.6x L2. They do not say the flicker was from PCIe speed; it is an alias lifetime problem (CPU writes the next frame's data into bytes the card is still reading).
2. GPU-side diff of aliased memory (M4): about 28 ms GPU, from PCIe reads of the whole range.
3. ReBAR GPU_UPLOAD when the title CPU reads it (T6/T51): hundreds of ms.
4. Guard cooldown / leaving hot blocks unguarded (T27, T50): over-copy.
5. Their phase 2 caution: alias is valid only as copy source, or small read-only constants with frame-safe lifetime.

## 4. Agreement and conflict with ZEROCOPY-STATUS.md (point by point)
- Stage 0 "heap on title pages through our view opens": AGREES with T53/EXP-005 (alias and private heaps open on RTX 5080). Theirs adds: private + write-watch also opens and GetWriteWatch still sees writes. We have not tried that class.
- Our measured "GPU stores into title pages ~50 GB/s in-order, ~430 M/s scattered": CONFLICTS in scale with their 12.8-13 GB/s ceiling for any GPU access to an aliased heap. Likely different tests (their sweeps; we measured stores to the opened part). Needs a same-test comparison (section 5, test 1).
- Our stage 1 (GPU pass lands changed dwords into title pages): their M4 (GPU diff over alias) is a related dead end: GPU reading the alias costs PCIe time. Our pass reads the card copy and the reference (reference in PC memory 148 ms vs on card 67 ms in STATUS). CONSISTENT: their number says keep the reference in VRAM.
- Our unknown 4 "cost of GPU reads of title memory": THEIRS answers 12.8-13 GB/s measured, T8/T54 live. Not verified on our card; our 9950X3D / board may link at a different speed.
- Our stage 2 (copy engine pulls dirty CPU blocks from title heap into VRAM): MATCHES their M3 / EXP-050A plan (alias as copy source). Their lab: 1.09-1.29 GPU ms and CPU 1.5-1.7 ms for 14 MiB/f. Our design baseline (51-53 MB copies, 10.4-10.8 ms) is much bigger than their lab load of 14 MiB; do not expect their lab ratio.
- Their win in the live game (EXP-048B/C) is write tracking by write-watch, not zero copy. Our LOW_PRIVATE_WATCH was parked at 3.74 ms/f (v3; over our 2 ms bar). CONFLICT / unclear: they report the same idea as a net win (VP 56.8 -> 7.6 ms); our parked number was for a different layer (parts on private pages). Compare what we counted.
- Our class point (unified_back, skip copy-back for classes) vs their readback-relay: they do not reduce copy-back at all; copy-back (the title reading back GPU-written data) is the half they left alone. Our zero copy aims at it.
- Byte race (CPU vs GPU writing same dword): not addressed by them at all (their lab verified byte-exact output with CPU-only writes and a GPU that reads). Our CAS/mask finding stands alone.
- Our SEC_COMMIT pool +5.8 GB commit: their EXP-005 only notes the file-mapping open is cheaper (8.1 vs 55 ms) and locks no working set; no commit-cost measurement.
- Stage 3 / Wave 2: nothing in their repos.

## 5. What to test first on our card (smallest), and what looks overclaimed
Smallest tests (each ignored-card style, minutes, no game):
1. PCIe link: read negotiated link speed/width; GPU SRV read and UAV write over an opened title-memory heap, 64 MB, in-order vs scattered, versus CopyBufferRegion to VRAM (our unmeasured item). Confirms or denies 12.8 GB/s (they say Gen3 x16; a 5700X board is normally Gen4 so their link may be down-trained).
2. MEM_PRIVATE | MEM_WRITE_WATCH heap open + GetWriteWatch(reset) with the heap live, plus a GPU store pass to the same pages (does the GPU store set the write bit? it should not, which breaks watching of GPU-written pages). They never test GPU writes into the watched range.
3. M3-shape microbench in our units: 14 MiB/f dirty alias-to-VRAM copy engine pull, GPU ms and whether it hides under a 100 ms frame.
4. Alias lifetime under relay depth 2 (their T54 flicker): hold two frames of CPU writes in the same aliased bytes while a dispatch reads them; check which frame the card sees. Cheap with our stage 0 harness.
5. Our changed-dword class counter (STATUS section 5 unknown 2): decides how much of the copy-back matters before any more design.

Unclear or looks overclaimed:
- "GPU SRV read 3,694 / 4,678 GB/s": above GDDR7 bandwidth (about 960 GB/s); it is the L2-resident repeated-read effect of their sweep, not memory speed. Use only as relative.
- 12.8 GB/s called "PCIe 3.0 x16" in EXP-005 but FUNDAMENTAL_AUDIT assumes PCIe 4.0 (24 GB/s); the card is Gen5. Possibly a down-trained link or a limit of the host-memory heap path; they never read the link state.
- LAB_STATE says phase 1 and the lab show M2 2.70x; M2 vs M3 differ 0.6 ms in the lab and M2 has +1 ms GPU. Zero copy's gain over staging is small in their own data.
- Live percentages come from single runs; diag vs release builds mix (+6.4 % diag, +11.3 % release vs older runs, EXP-044 baseline not same build). Their own FPS 17.19 vs 15.44 compares across commits, not an A/B pair.
- "100% write detection" (64/64) is a single 64-page probe, CPU writes only; byte-level or GPU-write behavior not tested.
- T8 / T54 flicker cause is asserted (missing snapshot), not isolated from PCIe slowness.
- The EXP-048 lab loads 14 MiB/f; our game moves 51-60 MB/f, so their lab speed-ups do not scale to our case.
- EXP-050A is described as a next step; there is no result for zero copy in a live game from them.
