# MAX-ZEROCOPY-1: zero-copy design (GPU reaches title memory directly for chosen classes) (2026-11-30)

Design only. No code, cargo or game run. Trees read: `W\build-max-titlewins` (exp/max-titlewins 0153d5750) and `W\build-max-batch9d`.
S = `build-max-titlewins\crates\victory-gpu\src`, H = `build-max-titlewins\crates\victory-hle\src`.
Kit: GDKX 10.0.26100.9661, `[kit-dir:52e6d8ab]`. Docs root
`...\Microsoft [kit-docs-root]/` (`KIT\`). The kit is paraphrased here, nothing is copied.
Numbers come from batch 9d run `bvh-runs\20261130-123918-max-batch9d-series-s-play\victory.log` (cap 256, frames at 10:47:27 and 10:47:32), the
9c probe run (`...-122926-max-batch9c...`), and the scout record (SCOUT-INTEL.md lines 469, 479, 1113, 1209, 1423).

**Bottom line first.** On this rig, letting shaders *read* title memory in place is a measured loss. The GPU then reads the PC's
memory over PCIe, and NVIDIA loads from imported heaps are much slower than from a driver heap. PORT_CONSTANTS raised GPU wait on the
RTX 5080 from 38 to 119 ms, VICTORY_INPLACE lost on a 5090, and xcl #2844 measured loads 18-39x slower. The kit's one memory has no
such cost, which is the difference to design around. Zero-copy is still worth doing, in two places where the bytes cross PCIe **once**:
1. **GPU writes land in title memory on the card's own timeline** ("land in place"). This removes the CPU landing (most of the
   ~9 ms "copying back") and the late landing that causes the stretch.
2. **Uploads pulled by the copy engine straight from title pages** ("pull in place"). This removes the CPU memcpy/hash part of the
   10-12 ms copies.

Shaders keep reading and writing the card's copy in VRAM.

## 1. Kit answer (question 1)

- **One memory with per-allocation caching attributes.** The title picks a memory type when it allocates: onion (CPU cached, GPU
  coherent), garlic (CPU write-combined, GPU non-coherent), cached garlic (CPU cached, GPU non-coherent), plus fence-writeback and
  command-buffer types (`[kit-ref:2ab7229e]`, the allocation-flags table and the cached-garlic section;
  `[kit-ref:0c95a724]`). The attribute changes only **how caches see the same bytes**. It never
  adds a second copy. For visibility, the title has to write back CPU caches (`clwb`; the title has its own leaf at RVA 0x4e4b670,
  see MAX-GDKX-TRACKING-1 s3), fence write-combined stores, and have the GPU write back or invalidate its caches at the end of the
  pipe (`[kit-ref:798aa357]`, `[kit-ref:0238014e]`).
- **What that implies for a PC host:**
  - **Semantics allow in-place for every linear GPU-visible allocation.** Order between title CPU writes and GPU access comes only
    from the title's fences, bottom-of-pipe labels and frame depth. The title never relies on a copy existing.
    - A GPU read of title memory at execution time is what the console does. A GPU write that reaches memory at bottom of pipe,
      before the fence the title waits on, is what the console does.
    - So in-place is *more* faithful than our copies. It holds only while our fences and labels are published after the GPU work
      really finished, which is true today: landing comes before bottom-of-pipe writes and fences (MAX-BATCH9D).
    - The caching attribute does not matter on the PC side. A heap opened on the PC's memory is write-back, and PCIe access to it
      is snooped, so the title's `clwb`/`sfence` are harmless no-ops for it. A write-combined title page seen through a cached heap is
      still coherent. Nothing is lost by the mismatch, only the console's non-coherent speed tricks.
  - **What must stay copied regardless of semantics:**
    1. **Textures with tile modes or swizzle.** The PC's layouts are opaque. An imported heap takes only row-major, single-level
       textures, and tile mappings into it remove the device (S\inplace.rs:28-32).
    2. **Everything we translate:** descriptor heaps (mirrored records), indirect arguments (clamped), command memory, and
       root-descriptor CBVs that are not 256-byte aligned on the host (raw twins; "constant buffer not 256-byte aligned" warnings).
    3. **GPU-written data the GPU reads again many times** (skinning output read by several passes). It can be written in place, but
       then every later read crosses PCIe. Keep it on the card and land a copy in place.
  - **Bottom line for the PC (not from the kit):** semantics are not the deciding criterion. **Read multiplicity per frame is.**
    Bytes the GPU reads many times (constants read by every wave, vertex and index data, textures) must live in VRAM. Bytes that
    cross once per frame (CPU→GPU uploads, GPU→CPU landings) can be zero-*CPU*-copy: moved by a GPU engine directly to or from
    the title's pages.

## 2. Inventory of title memory by class (9d, cap 256, per frame)

Frame line: 34.2-34.7 ms = preparing 21.5-23.0 (copies 10.4-10.8 ms, 51.6-53.5 MB; textures 19-22 MB), card 1.8-2.8, copying back
8.8-9.5 ms (7.8-7.9 MB).

| # | Class (title attribute, host form) | Who writes | Per-frame traffic (9d log) | Share of copies (~53 MB / ~10.5 ms) | Share of copying back (~9 ms) |
|---|---|---|---|---|---|
| A | Textures in the garlic/cached-garlic page pool (3,977 + 1,795 MB, section views; tiled) | CPU (streaming), some GPU-written (texback) | 19-22 MB uploads; texture refreshes 3.9 ms (hash and detile); texback 0.9 MB, 0.24 ms | separate "textures" figure (not in the 53 MB) | ~0.3 ms (read-backs) |
| B | **Card copies** ("host copies in the card's memory": 3,464 copies, 978 MB in VRAM). Includes the **174 MB 32-bit dynamic heap** copy (constants ring plus GPU-written dynamic data, physical pages mapped into a 185 MB placeholder) | **both** | 25.5 MB sent in 19,055 ranges; 9,079 pieces compared on the card; **935 pieces fetched (52.5 MB) back** | ~25 MB, about half | **almost all.** Landed 931-941 pieces, 540-557 with a new byte, 15.5-15.7 MB of 4 KiB pages changed; 644-650 pieces through our view, 281-297 through the title's. Time: fetch waits 2.8 ms, merge 4.9 ms (17.5 ms over 4 threads), guard opens 1.0-1.1, read-backs/lists 0.9-1.2, choosing 0.5-0.8 |
| C | Two-sided PC-memory copies (SEND_OWN), mostly windows and small buffers in private onion/garlic (write-watch) | CPU | 23.8-27.2 MB in ~600 runs; 1.6-1.8 ms taking out | ~24 MB, the other half | small (WC_NO_BACK showed ~1 %) |
| D | Windows outside buffers (4 MiB shared-buffer copies, 562-604 of them, 2.1-2.7 GB RAM; MEMORY-CUT) | CPU | refreshed in place by memcpy (part of C/B's MB) | in the above | - |
| E | Descriptor heap pages | CPU | 18.9 MB read, 302 pages, 6.7 ms mirror | not a copy (translation) | - |
| F | Fence, label and command memory (private, write-watch) | both | tiny | - | - |
| G | Hot blocks 0x47ff0000 / 0x47780000 / 0x477a0000 / 0x47fc0000 (+0x48010000) | **GPU writes, the title writes the next frame's bytes** | 48-90 previous-frame-writer hits a frame in the probe, 10-19 on each | part of B | part of B; **the stretch carrier** |

**Naming the hot blocks.** They sit in 0x3c..0x48xxxxxx, the same range as the title's CBVs (the warning at 0x406626e0 in 9c) and
the refault at 0x3cfa0000. That is the 174-185 MB 32-bit dynamic heap: a placeholder reservation (kind 0x42000) with physical
pages mapped into it, so view memory, "Scattered" across sections (scout lines 469 and 1260). They are GPU-written (the probe
counts them as landing writes) and CPU-written by the title for the next frame. This fits skinning, bone or compute output
sub-allocated from the dynamic heap next to the constants ring. **Confirm in stage 0:** log the section, offset, card copy and
writer shader for these four blocks.

Note on the split: the ~53 MB "copies" ≈ B's 25.5 MB sent plus C's 24-27 MB. The 52.5 MB "fetched" is B's landing traffic
(card → PC), so the ~55-60 MB of copies and the landing are two separate PCIe crossings of mostly the same class B.

## 3. Per class: zero-copy feasible? How, and what breaks

**Common machinery (exists):**
- `inplace::open` (S\inplace.rs:225) offers From::Region, From::Part (`OpenExistingHeapFromAddress1`, any committed part, parts may
  overlap) and From::Section. `open_section` by view (S\inplace.rs:273, #3650 port, `SECTION_BY_VIEW` default on) uses a view of
  our own, so the title's views stay free to unmap and remap. `inplace::place`/`Placed` (S\inplace.rs:107-130, 348) place one
  buffer, 64 KiB aligned. `Shadow::placed` (S\shadow.rs:4596) is the pattern.
- The views table maps VA to (section, offset): `views_of_section`, `pages_of`, `shown_elsewhere` (S\inplace.rs:497-570). Every
  alias of a physical page then maps to **one GPU address**. That is the console's one memory, and it solves aliasing and
  CopyPageMappings destinations by construction.
- **Blocker:** the page pool sections are made `SEC_RESERVE` on Windows (H\modules\xmem.rs:1005; `SEC_COMMIT` only on Wine), and
  reserved pages are refused (S\inplace.rs:297-299). The fix is a launch switch to make them `SEC_COMMIT` (commit charge = pool size;
  61 of 97 GB committed today). Then open **parts** of our whole-section view with `OpenExistingHeapFromAddress1`, which locks
  only the opened parts, never the whole pool. Opening by view keeps no commit after exit (inplace.rs:241-249).

| Class | Zero-copy? | How | What breaks / changes |
|---|---|---|---|
| A textures | **No** (tiled). Stage 3 alternative: pull the tiled bytes by DMA from an in-place buffer, detile on the GPU | - | stays copied; GPU detile removes the 3.9 ms CPU hash/detile |
| B, GPU-written ranges (incl. G) | **Yes, as land in place.** Shaders still write the VRAM card copy. At the flight's end a compute pass writes changed dwords into a buffer placed over the title's pages | Pass inputs: card copy (VRAM), reference (see risks), title bytes (PCIe, changed pages only), titlewins stamp table. Rule per dword: card != ref → write unless the title changed it (title != ref) **and** the block's title stamp > flight put (titlewins case 2). Then ref := card. Runs before the flight's bottom-of-pipe writes and fence signal | CPU fetch, merge and guard opens go away for those pieces (no CPU write, no fault). The title's guards stay for its own CPU writes. The landing thread only reads a small changed-block bitmap the pass writes, to tell the texture pass (99.7 % of faults are under texture views). Landing time = card completion, as on the console, not relay time |
| B, CPU-written ranges | **Yes, as pull in place (stage 2).** The copy engine copies dirty 64 KiB blocks from the in-place buffer into the card copy | Dirty set from write tracking (guards / write-watch, still needed). No CPU memcpy or hash; whole dirty blocks (more PCIe bytes, ~50 GB/s, ~1 ms of DMA for 50 MB, async) | Snapshot time moves from preparation to execution (console-like, see risks). The `refresh`/`send_copied` CPU paths (S\shadow.rs:4611, 1169) are skipped for those copies |
| B, read-mostly static buffers (VB/IB) | No (shader reads in place lose) | stay in VRAM. They are not per-frame copies anyway | - |
| C two-sided PC copies | Partly, stage 2: becomes a card copy with pull in place, or stays | as above | removes the SEND_OWN memcpy share (1.6-1.8 ms plus copies) |
| D windows | No for shader reads (INPLACE=1 loss on 5090). Stage 3: fold into card copies with pull | - | RAM -2 GB as a side win |
| E/F/G-adjacent translated data | No | - | - |

**Residency and locking.** Opened parts are locked in RAM. Open only the parts that class-B writers or dirty uploads touch, in
2 MiB parts, keyed by (section, offset). Cap them with a budget like `VICTORY_INPLACE_MB` (S\inplace.rs:95). While a part is open
the title cannot decommit it. Physical pages are allocated once and kept, so this is acceptable.
**PCIe cost on the 5080** (Gen5 x16, ~50 GB/s, high latency): land in place reads ~2 × the changed pages (title + ref, ~31 MB
→ ~1 ms GPU) and writes the changed dwords (≤ 8 MB). Pull in place is ~50 MB a frame of DMA. Both fit easily in 2-6 ms of card time.
Hot data never crosses PCIe more than once.

## 4. Staged plan

**Stage 0 (no game run, ~0.5 day).**
- Probe test: a `SEC_RESERVE` vs `SEC_COMMIT` section with our view, and a 2 MiB part opened with `OpenExistingHeapFromAddress1`;
  a UAV write from the card into it; the title view sees it. This is an extension of `inplace::tests`, S\inplace.rs:1490ff.
- Hot-block naming log: for a block, give section, offset, card copy id, writer list, and pieces per frame.

**Stage 1: `zero_copy=1` = land in place for class B, through a live switch `zero_copy` (`VICTORY_ZERO_COPY`, `0 | 1 | alt`, default 0).**
Plus a launch switch `VICTORY_POOL_COMMIT=1`, needed by it (if it is 0, zero_copy stays off and counts "not openable").
Scope: card copies whose title pages are page-pool view memory or private memory committed whole. All writers, not only the hot
blocks. A narrower scope (the 32-bit heap only) is an option: `VICTORY_ZERO_COPY_RANGE`.

Code points (titlewins tree):

| Where | Change |
|---|---|
| S\perf.rs:752 (beside WC_NO_BACK), :1516 `perf::ALL`; S\host\modmenu.rs:511 SWITCHES | register `ZERO_COPY` (choice 0 = "0"), and adjust the registry test counts |
| H\modules\xmem.rs:998-1005 | `SEC_COMMIT` when `VICTORY_POOL_COMMIT=1` (as on Wine); :1025 passes `committed=true` |
| S\inplace.rs:398 `title_memory_section` / :273 `open_section` | keep our whole-section view per section (no heap on the whole); new `inplace::part_of(section, offset_2mib) -> Placed` (From::Part on our view, cached, budgeted) and `inplace::gpu_of(va) -> Option<u64>` through `views_of_section`/`pages_of` (:520-570) |
| S\host\flight.rs:279-511 (CARD_COMPARE / CAPTURE shaders) | new `CARD_LAND_IN_PLACE` compute shader with the same root signature: card, ref, title-in-place UAV, stamp SRV, changed-block bitmap UAV. Reference design: [Vice-Tay PR #269](https://github.com/TaynanGT/Vice-Tay/pull/269) MASKED_PATCH (dword patches applied on the card) |
| S\host.rs:9987 `send_late` / execute of a writer flight | record the pass for the flight's declared write ranges whose `gpu_of` is known, after its lists and **before** its bottom-of-pipe writes and fence signal; mark those pieces "landed on card" |
| S\host.rs:9576 `relay_land` | skip fetch and merge for pieces marked landed on card; read the bitmap to tell textures (`guards tell textures`) and update counters |
| S\shadow.rs:6843-6864 `land_back` (keep_title, land::piece S\land.rs:590), :5010 `relay_merge` / :1522 `merge_piece` | not reached for those pieces (assert in tests) |
| S\titlewins.rs stamp table | allocate it in private memory committed whole and open it with `place_part` (S\inplace.rs:120) so the pass reads stamps live |
| S\watch.rs:5815 `on_write` | unchanged (stamps already written) |
| counters | `zero copy per frame (VICTORY_ZERO_COPY=..): pieces landed in place N (MB), on the CPU M, not openable K, parts open P (MB locked), pass ms on the card` |

Tests: the titlewins reproducer and the 500 random interleavings re-run with the GPU rule (WARP device, as the inplace tests do);
an alias test (two VAs, one physical page, the land lands once); byte-identity vs the CPU landing on random pieces with switch 0/1.

**Stage 2: `zero_copy=2` adds pull in place** for class B CPU-written dirty blocks and class C converted to card copies. Code:
`Shadow::refresh` (S\shadow.rs:4611), `send_copied` (:1169), `take_all` (:6036), the SEND_OWN send path (S\host\send.rs). The
dirty set comes from guards and write-watch as today. The copy is a `CopyBufferRegion` from the in-place buffer, in queue order.

**Stage 3:** textures pulled tiled by DMA and detiled on the card (MiniVI/trustno1 #41 detiler as the reference); windows folded
into card copies (RAM win).

## 5. Risks and how to measure

1. **Top risk: the reference for the GPU rule.** Today "held"/reference lives in PC memory per copy. If the pass reads it over
   PCIe, cost is ~1 ms; if refresh and landing ever disagree about it, a torn or old byte appears (the MAX-ALIASCARD-2 family).
   Mitigation: test byte identity against the CPU landing first (switch 0 vs 1 on the same flights), and keep `alt` for live A/B.
2. **Late GPU vs title stores (stretch).** Landing on card completion narrows the window but does not close it while flights run
   ~1 frame late. Keep the titlewins stamp rule in the pass. landing_yield remains available.
3. **Pull at execution time (stage 2).** If the title reuses a ring slot by frame count without a fence, the card reads newer
   bytes than today. Judge by eye at the stretch spot and in the city.
4. **Locked RAM** (32 GB rigs): budget the parts and log MB locked. **Commit charge** from `SEC_COMMIT` pool: watch the memory line.
5. **Driver**: UAV writes into imported cross-adapter heaps from compute are untested on 616.56. Stage 0 probe answers it; if
   refused, use a copy-engine copy of only the changed blocks (loses byte merge: only for blocks the title did not write after the put).
6. **Device removal**: never tile-map into imported heaps (inplace.rs:30-32).

**Measure** (live ABAB, `zero_copy` 0/1, cap 256, stretch spot -2029.14, -5326.99, 5.98, clock 12, matched draws):
- Frame line: `copying back X ms` (expect 9 → 1-3), `preparing`, `copies ms/MB` (stage 2: 10.5 → 3-5 ms).
- `land: landed per frame` pieces fall to the not-openable remainder; the new `zero copy per frame` line, with pass ms on the card;
  "the card's clock" busy %.
- Stretch by eye with frame_throttle 0. Garbage meshes or black patches mean STOP-RUN.
- Memory line: locked MB and commit.

## 6. Effort

| Stage | Work | Effort |
|---|---|---|
| 0 | probe tests (commit section, part heap, UAV write), hot-block naming log | 0.5 day |
| 1 | pool commit switch, part cache, `gpu_of`, land shader, flight hook, relay skip, stamp table in place, tests | 3-4 days (one agent), one ~6 min judge run |
| 2 | pull in place for card copies and the class C conversion | 3-5 days |
| 3 | GPU detile pull, windows folding | 1-2 weeks |

Expected stage 1 gain: copying back ~9 → ~1-3 ms. If copying back is serial in the frame, as the frame line's sum suggests, that
is ~-6 ms a frame (34 → ~28 ms at cap 256). It also lands on the console's timeline, which should cut the stretch hits, with the
stamp rule for the rest. Stage 2 adds ~-5 ms preparing. Weaker CPUs gain the most, since both stages move CPU memcpy/merge
onto the card's engines.

## Refute (independent) (2026-11-30)

BUILD (stage 0 first, with the fixes below). I checked the code it cites: xmem.rs:1005 (SEC_RESERVE on Windows, SEC_COMMIT on Wine), inplace.rs:20-32 and
225-300 (From::Part = OpenExistingHeapFromAddress1; open_section by view; reserved pages refused), titlewins.rs:150-215 (byte rule), flight.rs:279ff
(card compare is hash-only). The direction holds: shaders keep VRAM, only once-per-frame crossings go in place. Blocking problems:

1. **The pass merges dwords; the rule is per byte.** `keep_bytes` (titlewins.rs:155) decides each byte. A UAV store is 4 bytes wide.
   If the card changed byte 0 of a dword and the title stores byte 2 between the pass's read and its write (a PCIe round trip, µs,
   longer than the CPU merge's window), the title's byte is overwritten. That is the stretch/torn family again, made by the fix.
   **Fix:** for each dword, compose the merge from the title value it read, then `InterlockedCompareExchange` it into the in-place
   buffer, and retry on a miss. Stage 0 must test CAS on an imported heap (PCIe atomics to host memory through
   OpenExistingHeapFromAddress1, driver 616.56), not only a plain UAV store. If atomics are refused, keep the hot blocks (G) and any
   block with `wrote_after` on the CPU path. Land only blocks with no title write since the put.
2. **There is no reference on the card.** The card compare is hash-only (flight.rs:279-330). `held` lives in our PC memory and
   refresh uses it too. **Fix:** do not copy it into VRAM, because a second truth means a disagreement. Open `held` itself in place
   (private memory, committed whole, `place_part`). The pass reads it and writes it over PCIe before the flight's fence. The CPU
   touches it only after waiting on that fence. That makes one owner per flight phase. Count this as +~16 MB of PCIe reads and +8 MB
   of writes per frame (the plan's ~1 ms estimate already allows for it).
3. **Untested lock interaction with the guards.** inplace.rs:32-36 says a heap opened from an address makes VirtualProtect/unmap fail
   (87) on its pages. The design opens our own view. Whether a lock taken through our view leaves the **title's** view of the same
   physical page free to be protected (guards, stamps, watch.rs) and unmapped or remapped (CopyPageMappings) is not known.
   **Fix:** add it to stage 0: open a part on our view, then VirtualProtect, unmap and remap the title's view of the same pages, all
   of which must succeed. If they fail, stage 1 dies, because stamps come from guard faults.
4. **The gain is overstated.** -6 ms assumes every piece is openable and the CPU stops waiting. But 281-297 of ~935 pieces land
   "through the title's view" (private or non-pool memory, possibly not openable whole). The 2.8 ms of fetch waits are mostly
   waits for the card, and they become waits for the pass, which must finish before the fence/labels are published. The pass adds
   ~1-2 ms of card time in series. **Realistic stage 1: -3 to -5 ms** (34 → ~30 ms). The plan should state -6 only as a ceiling.
5. **The stretch is not fixed by timing.** Flights run ~1 frame late, and landing on card completion only removes the CPU's ~9 ms
   tail. The fix for the 4 hot blocks is the titlewins stamp rule, which is built but **not judged yet** on the CPU path.
   **Fix (order):** judge title_wins=1 (CPU) in the next batch run first. The GPU port of an unjudged rule must not be the first
   test of that rule. Stage 1 then compares byte identity against the judged CPU rule.
6. Minor: pool `SEC_COMMIT` adds ~5.8 GB of commit (the xmem comment warns of error 1450 on busy hosts). Fall back per section to
   reserve, and count it as "not openable", never failing the allocation. Stage 0's hot-block naming log must confirm the blocks
   are pool or committed-whole pages before stage 1 is scoped to them.
