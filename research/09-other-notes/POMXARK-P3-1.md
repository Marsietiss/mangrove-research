# POMXARK-P3-1: audit of POMXARK patch 3 (SIM-010 M4, `VICTORY_LOW_L0_DMA`) (Opus, 2026-12-01, read-only)

Source (untrusted, read as data, nothing executed): discussion [trustno1-coder/VIctory-NVIDIA #3556](https://github.com/trustno1-coder/VIctory-NVIDIA/discussions/3556), comment 20045091 (06:10Z), and POMXARK/victory-city-bench `patches/v2026.11.30.03/03_*.patch` (5765f9868, 6 files), SIM_010 md / json / rs, EXP-046, EXP-048, LAB_STATE. Base upstream e1251c31 (shadow.rs, host/send.rs, port.rs, xmem.rs read by gh GET). Ours: build-wcnb 4d97b1b0d; exp/max-lowprivate 7cef695f9.
Labels: KIT / MEASURED (ours) / CODE / THEIRS / EXA / GUESS. Rules: docs/contracts (kit 10.0.26100.9661, own words).

## Verdict: PORT THE COUNT (our own count, section 8); the patch itself is NOT FOR US
1. It is two things under one switch: (A) private write-watched backing = `LOW_PRIVATE_WATCH` again, default ON (judged by us 11-30, parked: asking 3.74 ms a frame); (B) a live GPU copy out of title memory. Their number is A+B against neither. B alone has no in-game number.
2. B lets the relay put stale bytes over newer TITLE memory (P0-1, CODE). Not a picture-only risk.
3. B saves at most about 0.4 ms of thread time here (GUESS from MEASURED parts, section 5).

## 1. What it does, in our terms (CODE)
- **Backing.** A system-placed 32-bit graphics placeholder reservation (16..512 MiB, no commit) becomes `MEM_PRIVATE | MEM_RESERVE | MEM_WRITE_WATCH`. `XMemMapPhysicalPages` inside it = `VirtualAlloc(MEM_COMMIT)`; a null list = `MEM_DECOMMIT` (return value ignored). Placeholder split / coalesce calls return 1 and do nothing. Two tables: page number -> address and back.
- **Dirty detection.** GetWriteWatch with reset, 4 KiB, per submission asking as for any private memory; no guards on this range.
- **Copy 1 stays.** The refresh still copies named pages title -> CPU side; `dirty` comes from that. Only copy 2 (CPU side -> upload memory, `send::take`) is skipped, for runs that are not pairs (SHORT = 256 B at e1251c31; the post says >= 512 B).
- **The GPU copy.** One heap + one placed buffer over the whole title buffer, opened once when the card copy is made (`inplace::place_part`). In the send prelude: `CopyBufferRegion(card copy, a <- title heap, bias + a)`. Recorded at submit, reads title memory when the GPU reaches it. No protection, no stall, no recheck, no exclusion of pages under writers.
- **Writers of those title pages:** title CPU, our landings, DirectStorage (`write_physical` to the private address; `page_window` refused), kernel I/O.
- **Which memory.** The one 185 MiB flags-0x7 reservation: 11 MiB (descriptor heaps) + one 174 MiB buffer (constants ring, and what skinning reads and writes through one view of all of it, per upstream port.rs). The base moves per run (theirs 0x10000, 0x3d150000; ours 0x3b080000, 0x2fbe0000); the patch keys on flags and size.
- **How they know it is un-aliased:** an upstream source comment, five boot mappings, an error line. Not proved. Ours: run 20261130-135943, 5 private runs, 0 fall-backs; one run. **If the title aliases it:** an error is logged and the two addresses then hold different bytes. **Frees / protects:** Windows refuses decommit, release and any tightening protect with error 87 while a heap stands (MEASURED, ZEROCOPY-PRIVATE-CARD row 4).

## 2. Contract map
| Rule | Patch 3 | Verdict | Must-fail test |
|---|---|---|---|
| CP-A25 duty (written before submit = read) | watch names the page before the take | kept for CPU stores; UNPROVEN for kernel writes | store returns, then submit: seen; control: drop one named page |
| CP-A25 freedom / CP-A2 (written after submit, before the GPU copy) | read live | legal for a conforming title without a wait; breaks our stricter rule (bytes as at submit) | overwrite after submit; leak must be ~100 % with B, 0 with staging |
| GX-A31(b) (reuse on frame events alone) | nothing | SILENT; our flights run far ahead (65-109 lists peak, MEASURED) so we may tell a frame before the copy ran | ring rewritten at the flip with the prelude queued |
| GX-A17 / GX-A1 (held lists) | as today | unproven | - |
| LD-A1, LD-A13 (a byte the GPU did not store keeps the CPU's value) | P0-1 | **BROKEN** | R1 |
| MEM-A16 (one page, many addresses) | one copy per address | **BROKEN** on any second mapping (logged only) | map twice, write one, read the other |
| MEM-A14 (remap replaces) with A16 | first map shows zeros, not the page's streamed bytes; same-address remap keeps the OLD page's bytes; unmap drops bytes | **BROKEN** | stream-then-map; A->B at one address; unmap and map elsewhere |
| MEM-A5 (split, exact replace) | split is a no-op: releasing one piece fails, releasing the base frees all five | **BROKEN** | release piece 3; 1, 2, 4, 5 must read |
| MEM-A18 (no call across two reservations) | accepted | title's duty; looser | - |
| MEM-A9 (decommit / release) | refused 87 under the heap; record forgotten before the failing call | **BROKEN** while open | free with lists in the air |
| MEM-A10 (title VirtualProtect) | refused 87 under the heap | **BROKEN** (GUESS: not called) | protect an open part |
| MEM-A11 / MEM-A33 / WT-A6 | type view -> private, one allocation base, region size, write-watch bit | WT-A6 covers the bit; the rest SILENT: user's sign-off | query on = query off |
| WT-A1 (no fault, no wait) | kept; better than guards | kept | - |
| WT-A20 (file / DirectStorage) | mixed page list: partial write then false; no gate between map and a write | UNPROVEN + defect | stream across the range's edge; map during a stream |
| WT-A26, MEM_RESET, guard pages | row 4: guard refused, reset taken (bytes kept), RESET_UNDO refused 170 | SILENT | - |
| MEM-A22 / A23 (page-mapping copy from the range) | no section slice to show | fails if it happens | map_alias from it |
| MEM-A26 | host memory stays write-back | kept | - |

**Write-watch blind spots.** GPU stores: 0 of 256 named (MEASURED). Opening a heap names every page of it (MEASURED), so one 174 MB re-take. Kernel / driver writes: nobody tested it with a heap open; Microsoft's page is silent (EXA). Own test needed: unbuffered ReadFile into a watched, opened page. Big pages: the host strips them, 4 KiB. An asking across allocations is refused and reads as "not watched" = whole copy (our 4 fps build, 11-30); their single reservation avoids that one.

## 3. Sequence attacks
- **P0-1, stale bytes land over the title (CODE; e1251c31 and wcnb).** `card_merge_relay` takes every byte where the fetched card bytes differ from the CPU side as a shader's write (`merge_piece`). The comment at `card_send_whole` states the invariant: both sides must start the same. B breaks it. Sequence: take gives CPU side S1; shaders of the same submission declare the range; title writes S2; GPU copies S2; a shader stores elsewhere in that 64 KiB piece, so it is fetched; merge: card S2 != held S1 -> "the card wrote S2"; title has written S3; S2 goes into title memory. The `sent` / `dirty` skip covers only bytes not yet up at the fetch, not these. The declared range can be the whole 174 MiB (one skinning view), so ring bytes are exposed wherever a shader shares the piece. Test R1: must fail with B, pass with staging.
- **P0-2, ABA.** CPU side S1, card S2, title back to S1 before the next refresh. Where the refresh compares (landed echo, changes-only) it sees equal and sends nothing; the card keeps S2. R2.
- **P0-3, bytes lost or split at map / unmap / alias** (MEM-A14 / A16 rows), and the page table is cleaned only by a null-list unmap or a replacing map: after `XMemFreePhysicalPages` or a release it still names the old address, so a later DirectStorage write for that number goes to a wrong or freed address (whether numbers are reused: not checked). R3.
- **P1, one frame of N+1 bytes.** Re-dirtied page while a copy is in flight: the next asking names it, so it heals, but frame N drew N+1's constants / skinning inputs (our stretch family). lxcky77 1c (THEIRS, 4090): 98.6-100 % overwrite leaks without protection, 0 of 4,200 with read-only view + stall. Patch 3 has neither. Their own T54 (live reads, 2-frame relay) had mesh flicker.
- **P1, tear.** A 64 KiB read during CPU stores may be torn (EXA, DirectX spec: worst case a structurally torn value). Runs can hold addresses and counts.
- **P1, dirty runs that are not refresh runs** (`card_send_whole` to card.size; merged pieces sent by `card_merge`): CPU-side bytes are the truth there, B reads title memory instead. Not shown on this buffer; unproven.
- **P1, our LAZY_LAND=1** protects title pages; under an open heap that is refused (87). Not tested together.
- **P1, resize / free / remap:** the flight's Shadow keeps the heap, so free is refused and ignored: stale, not a crash. **P2, device removed:** nothing new.
- **Partial 4 KiB dirty beside a card write; copy of a range the card writes in the same submission:** same run list and list order (copy first) as staging; new only through P0-1.
- **P2:** opened once; one read-only or uncommitted page then = staging for good, one warning.

## 4. Opening rules (MEASURED unless marked)
`OpenExistingHeapFromAddress1` needs a 64 KiB aligned start (else the heap opens but no buffer can be placed), any 4 KiB multiple of length, inside one allocation. Our gate `private_whole` (CODE) asks one VirtualQuery region: committed, private, PAGE_READWRITE, so one read-only page refuses. MEM_WRITE_WATCH opens (20 of 20 64 MiB parts; 1,277 MiB whole; the low-private shape too) and stays exact: 4,096 of 4,096 named, 0 missed, 0 extra; 3,163 pages in 200 rounds. Sections: parts of a view open if committed; whole view / uncommitted refused (MAX-ZEROCOPY0); a section cannot be write-watched; a range over two views is refused (EXA, other card). Their proof is one probe, 64 of 64 pages.

## 5. Compared, and our MB
| | Patch 3 | R4-S | lxcky77 1c | our U1 |
|---|---|---|---|---|
| Half | copy up, copy 2 only | copy back | copy up | copy up, both copies |
| Late read safe by | nothing | lease | read-only view + stall | writers excluded, fence, hand-back |
| Title sees | type, protect, free | stalls (WT-A1) | fault (WT-A1 / WT-A26) | nothing (our own view) |
| Memory | private | section | section | section |
- **Windows 17-21 MB:** untouched (the patch gives them no L0 source; ours are `no_card` copies).
- **Guard 20-22 MB read (9-10.5 staged, 3.7-4.6 changed, helpers 4-5 ms):** only A touches it. **The share in this range is not in the run:** `copyup_count` is by cause, xmem logs at warn. Closest MEASURED: LOW_PRIVATE run 141539 named 1,554-1,663 pages = 6.4 MB a frame there (about 1.2 ours, 5.1 the title's; THEIRS 6.7 MB), and protection changes fell about 440 -> 168, so about 60 % of them were in this range. GUESS: 6-13 of the 21 MB.
- **Unchanged 8, steps 7-8:** steps untouched; unchanged partly (A only, not known).
- **B alone:** "taking them out of the CPU sides" is 1.44 ms for 22.5 MB a frame (MEASURED, run 20261201-075750, count build); 6.4 MB of it is about **0.4 ms**. Bytes over PCIe stay the same. Their lab: M5 - M4 = 1.1 ms.
- **A alone:** up to 4-5 ms of helper time and about 2 ms of lock waits fall in part; 3.74 ms of asking is added (THEIRS WW_low 4.94 ms, bursts 20-26 ms). Already judged.

## 6. Their evidence
- One binary, one switch, one run per arm: 67.60 -> 58.45 ms, 3,759 vs 3,686 draws, 3 screenshots; no A/A, n, spread or order. The off arm has a max of 823 ms and 87 warnings against 19: a hitch. The base is their own stack (patches 1 and 2, COLD_WW). Also in the diff, outside the switch: a clock around every GetWriteWatch, the COLD_WW retry stop, a rewritten `record_preludes`.
- WW_high fell 6.49 -> 1.87 ms in the same A/B: that memory is not touched by the patch, so part of the gain is lock relief or run drift; not separated.
- Lab (SIM-010): `wait_direct()` after every submit and CPU stores only before recording, so no store can meet a copy. 0 missed / 0 clobbers prove nothing about the race; the title never writes the shader's slot. Two dwords per block checked.
- 5700X, DDR4, about 13 GB/s link. Transfers: heap opens on watched memory, watch stays exact. Does not transfer: the ms (their refreshes 23 ms; our guard lock waits 2-3.4 ms). tikD1337 (4070 Ti S + 7600): A cut VirtualProtect 19 -> 2.25 ms with no frame gain.

## 7. Licence
"MIT-0 / public domain" is one sentence in the post; the bench repo has no licence file (404). Patch author line is "Antigravity" with a no-reply address (an AI tool), not the poster. It is a diff of GPL-3.0 code, so in our tree it is GPL-3.0 either way. May be re-implemented with credit to POMXARK behind a switch (user rule 11-30); note it as AI-made, unreviewed. Nothing needs copying: exp/max-lowprivate has the backing without P0-3.

## 8. Smallest safe experiment: count only, today's section backing, no heap opened
- **C1** for the one flags-0x7 reservation, per frame: guard takes, bytes read / staged / changed, protection changes, faults, runs > 256 B (the region column `copyup_count` lacks).
- **C2** of those runs: under a declared writer; in a block landed this or last frame; in a lazily held page; not from a refresh. Pages the card wrote (fetched pieces) beside them.
- **C3** late-read exposure: keep the run's staged bytes (or a hash); when the submission's fence signals, compare with title memory; a difference = what a live copy could have read. An upper bound (the fence is later than the prelude). Sampled, 1 run in 16.
- **C4** map / unmap / scatter / page-mapping-copy / protect / free calls that touch the range, at info, with "shown at a second address".
- **Controls:** a test thread overwrites a run after submit (C3 must count it); a second mapping (C4 must count it); a store into a page whose name is dropped (C1 against a full compare must differ). A zero without these is nothing.
- Own cost printed, expected under 1 ms (GUESS; the last count cost 10 ms, so shares only).
- **Stop** if C1 read < 8 MB a frame or the modelled saving < 1.5 ms thread time, or C4 shows an alias. C3 > 0 closes any live-read copy without protection, and is also the number U1 lacks.
- If it passes: design U1 for this range (our own view, writers excluded, reference kept equal), refute, build. Not this patch.

## 9. List
- **P0:** P0-1 title bytes overwritten by the relay; P0-2 ABA; P0-3 map / unmap / alias / stale page table.
- **P1:** N+1 bytes in frame N; tear; non-refresh runs; LAZY_LAND and title protect / free refused; query facts change (sign-off); DirectStorage partial write and map race; kernel I/O against the watch; default ON; asking bursts.
- **P2:** opened once; 174 MB re-take at open; the SHORT figure.
- **Strongest argument against:** every check of ours assumes the card got what the CPU side held at submit. B breaks that silently, the relay turns the difference into a store into the title's memory, and the prize is about 0.4 ms.
- **Best argument for:** the 32-bit range probably holds most guard changes, and half A is real; we already built A safely and measured its price.

## 10. Sources
- **Code graph** (src-ondemand, confirmed in build-wcnb): place_part -> private_whole; send::take <- card_take / card_record; card_merge and merge_under_writes -> card_changed; card_send_whole <- lookup_with / copied_buffer. `card_merge_relay` not found in it; read in both trees.
- **Kit graph:** XMemMapPhysicalPages, XMemGetWriteWatch, 32-bit mapping nodes; nothing on a host's backing. Rules by id from docs/contracts.
- **Notes graph:** only the switch name. The judged history came from grep (WORKBOARD, MAX-LOWPRIVATE-1, ZEROCOPY-POMXARK, ZEROCOPY-PRIVATE-CARD, ZEROCOPY-UPLOAD, BENCH-LAB-AUDIT, COPYUP-READ-1).
- **Exa:** DirectX spec on CPU writes during GPU reads; GetWriteWatch page (silent on kernel I/O); vkd3d-proton test that expects VirtualFree refused under an open heap.
- **Not checked:** upstream's page-number reuse; what is outside the six files of their tree (COLD_WW); any run. The audit is of the patch text; it was not applied or built.
