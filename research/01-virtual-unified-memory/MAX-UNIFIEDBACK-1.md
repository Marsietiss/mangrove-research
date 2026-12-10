# MAX-UNIFIEDBACK-1: copy-back by memory class ([#3838](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/3838), ported by hand) (2026-11-30)

Kit: GDKX 10.0.26100.9661, `[kit-dir:52e6d8ab]` (docs root `[kit-docs-root]/`, `KIT\` below). This is the source of truth. Everything here is in our own words, and no kit text is copied.

- Branch `exp/max-unifiedback`, worktree `W\build-max-unifiedback`, from `exp/max-batch9d` 453b55735. It has its own `target\`, which was deleted after the exe was copied out.
- Tip: **8e609265c (one commit on 453b55735; repo identity; Credit line names x86 / trustno1-coder PR [#3838](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/3838), tester figures ColorC and Kassadd)**. Not pushed, and no game was run.
- Credit: x86's [trustno1-coder/VIctory-NVIDIA PR #3838](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/3838) (commits c4a7a7be, 44c473be, a39daa7a). Tester figures in the PR thread come from ColorC and Kassadd.

## 1. Kit answer (question 1)

**Question:** which title memory classes may the title read back after the GPU wrote them, by the console contract? Which copy-backs can therefore be skipped or reduced safely?

**Answer:** by the contract the title may read back every class the GPU can write. The only copy-back we may leave out by contract is that of GPU read-only memory, because shaders cannot write it there. Every other class is CPU-readable by contract. Leaving its copy-back out is a speed trade that holds only where this title happens not to read.

The protection the title passes to `XMemVirtualAlloc` names how each processor reaches the range. This is described in `[kit-ref:2ab7229e]` (flags and the memory-type table) and `[kit-ref:0c95a724]` (values; the cache mode is fixed at reserve). The table also lists what this title asks for, taken from its "title memory asked for as protection" lines in run 20261130-135943.

| class (ours) | protection | can the CPU read GPU writes? (kit) | skip safe by contract? | this title |
|---|---|---|---|---|
| `gpu-ro` | `PAGE_GRAPHICS_READONLY` / `_EXECUTE` / `_EXECUTE_READ` (0x1000 / 0x4000 / 0x8000) | the GPU cannot write it, so there is nothing to read back | **yes** (the only one) | none seen in the protection log. The 11-27 copy-back split measured GPU-RO at 0 MB/frame |
| `wc` ("garlic") | `PAGE_WRITECOMBINE` + GPU read-write (0x2404) | **yes**. CPU reads are uncached and slow, and titles are told to avoid them, but nothing forbids them. Example: CPU reads of shader-visible descriptor heaps are WC reads on the GDK (graphics-memory-overview, descriptor heap section) | **no** | a 1277 MB pool at 0x948a00000 (flags 0x283), a 1790 MB mappable reservation, and a 64 KiB uncached one (below) |
| `coherent` ("onion") | `PAGE_GRAPHICS_COHERENT` + RW (0x22004) | yes. This class is made for the CPU to read GPU results. The GPU caches are flushed before the CPU reads (`[kit-ref:0238014e]`, coherence section) | no | 2 reservations, 1356 MB |
| `noncoherent` ("cached garlic") | GPU RW, CPU cached, no COHERENT (0x2004) | yes, after both sides flush their caches (rules in the overview's cached-garlic section). The whitepaper calls GPU-write/CPU-read on cached non-coherent memory dangerous and hard to get right, but does not forbid it | no | a 3977 MB mappable reservation plus 4 MB. The title carries its own 64-byte cache-line write-back routine (MEM-6) |
| `uncached` (new here) | `PAGE_GRAPHICS_NOCACHE` + RW (0x42404), or CPU `PAGE_NOCACHE` + RW | yes, at once. The kit gives the GPU-uncached flag for fence write-back memory, which the CPU is to see without delay | no, never | 64 KiB at 0x998700000. [#3838](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/3838) counts this as `wc` |
| `cpu-only` | no GPU bits (0x4, 0x801, 0x1) | yes. The GPU reaches these pages only through another mapping, one page shows the same bytes at every alias (AL-1), and the CPU reads them here | no | the 16 GB page-pool view, a 185 MB placeholder, and many small 0x4 reservations |
| `unknown` | nothing recorded (memory our heap gave out, or our own 32-bit blocks) | not known | no | `XMemAlloc` heap blocks |

What can be reduced safely without changing bytes at any title read point: GPU-RO pieces (`unified_back=ro`), and the dedupe and whole-coverage work already on batch 9d (texback). Lazy landing with a fault-in path (MEM-14) is also safe but not built. Nothing else is contract-safe.

### The 11-28 objection ("skip copy-back of WC memory" closed as unsafe), answered

1. **It is the same memory class.** The 1.3 GB allocation the 11-28 probe found title reads in (`read 1 0x83 0x4fd00000 0` in `bvh-runs\attr-learned.txt`) is the 0x2404 pool, which is `wc` both in [#3838](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/3838) and here.
2. **[#3838](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/3838)'s measured set does not avoid it.** `wc` is in its class list. But with `VICTORY_WC_NO_BACK=1`, `WC_PIECES=2` and a floor of 1024 bytes, the WC pieces of **every** copy of at least 1 KiB are left on the card, windows and PC-memory copies included, unless another copy under 1 MiB holds them. For WC memory that is close to `attr_skip=2`'s WC half, which is exactly what 11-28 closed.
3. **Reads.** The probe saw 5089 title reads in 75 blocks of 64 KiB, all in that pool. The blocks are 6273-6274, 17690, 18190-18253 (every 5th), and 18389-18448 (`bvh-runs\attr-learned-6.txt`). [#3838](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/3838)'s account is that what the title reads back from WC memory sits in 64-256 byte copies that the floor keeps. That account is consistent with the probe but not proven for those blocks.
   - **New guard here:** `VICTORY_UNIFIED_READ_BLOCKS=<learned file>`. A piece that touches a block the probe saw read is always copied back. The launcher sets it to a copy of `attr-learned-6.txt`.
   - The probe gives a lower bound, not a full list. It could not arm pages under the write guard, and it never saw rare scenes.
4. **Writes (the "write hole").** 11-28 counted 42.5 title writes per frame into skipped blocks. After a skip, a title write to the page sent the whole page up, which took back the shaders' bytes beside it.
   - Here, a copy **in the card's memory** whose writes are left there is switched to `keep_stores`: only the dwords the title changed go up. Test: `a_card_copy_with_writes_left_sends_only_what_the_title_changed`.
   - A copy **in the PC's memory** (below `VICTORY_CARD_BUFFERS_MIN_KB=64` in our launchers, which covers most of [#3838](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/3838)'s ~650 small copies a frame) has no second side to tell the two apart. The hole stays open there. It is counted on the frame line as "MB of PC-memory copies with writes left taken whole from title memory".
5. **Verdict.**
   - `unified_back=1` ([#3838](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/3838)'s set) is **not contract-safe**. It is a TEST-FIRST speed trade, now with more guards than [#3838](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/3838) has: read blocks, the uncached class always copied back, and the write hole closed for card copies.
   - `unified_back=ro` is contract-safe, but it buys roughly nothing for this title, which declares about 0 MB/frame into GPU-RO memory.
   - So the 11-28 objection still stands against the WC skip as a contract. The judge run decides whether the trade holds for this title in practice.

## 2. Design

### Record: `crates\victory-gpu\src\memclass.rs` (new; runs in lean builds)
- `title_memory_protection(at, len, protect, flags, reserve, fresh)` is fed by `XMemVirtualAlloc` (`xmem.rs`). It is called for every successful call, including placeholder reservations and placeholder parts the title replaces.
- A **commit keeps the cache bits (0x200 and 0x400) of its reservation**, as the kit says. A newer GPU protection replaces the older one where it lies.
- `title_memory_protection_freed`: a release (`title_virtual_free` with `MEM_RELEASE`) forgets the reservation. A decommit keeps the record, since the cache mode stays with the reservation and a recommit records again.
- `XMemAllocDefault`'s 32-bit blocks carry our own `PAGE_READWRITE`, so they are set to `unknown`.
- A generation counter goes up with each change. Each copy caches its whole-copy class (`Shadow::ucls`), so a declare usually costs only two atomic loads.
- **Gap compared with [#3838](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/3838):** we do not hook the title's `VirtualProtect`. [#3838](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/3838)'s `note_gpu_protection` also listens there. A GPU-bit change made through `VirtualProtect` is not seen here; the class stays as allocated.

### Decision: `Shadow::gpu_writes` calls `Shadow::unified_pieces` first
- At `0` the method returns `None`, after one atomic load, and the old path follows byte for byte.
- Otherwise the method:
  1. splits the declared range by class;
  2. decides each piece;
  3. applies the guards;
  4. declares only the pieces that come back, with adjacent pieces joined.
- Pieces that are left are not declared: no snapshot, hash, compare, fetch or landing.

### Live switches (perf.rs and the mod menu; `set_switch`)

| switch | choices (first = launch default) | what |
|---|---|---|
| `unified_back` (`VICTORY_UNIFIED_BACK`) | `0`, `1`, `ro`, `alt` | `0`: as before. `1`: [#3838](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/3838)'s measured set whole. `ro`: GPU-RO pieces only. `alt` switches between 0 and 1 every 20 s |
| `wc_pieces` (`VICTORY_WC_PIECES`) | `2`, `1`, `0` | (only under `1`) which copies the floor takes. `2`: any copy at least the floor long. `1`: copies in the card's memory. `0`: those only when the whole copy is WC. A mapped window is always taken |
| `unified_alias` (`VICTORY_UNIFIED_ALIAS`) | `1`, `0`, `2` | (under `1`/`ro`) a left piece another host copy holds is copied back. `1`: [#3838](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/3838)'s rule, for copies under `VICTORY_UNIFIED_ALIAS_MAX` (1 MiB). `0`: off. `2`: any copy, plus memory that views of physical pages show at another address |

Environment variables, read once:
- `VICTORY_UNIFIED_BACK_CLASSES` (default `wc,coherent,cpu-only,unknown`; `uncached` always).
- `VICTORY_WC_NO_BACK_MIN_BYTES` (the floor, 1024).
- `VICTORY_UNIFIED_ALIAS_MAX` (1 MiB).
- `VICTORY_UNIFIED_READ_BLOCKS` (no file means no guard).

### Rule under `1`
- A piece is left on the card when its class is not in the set (`gpu-ro` and `noncoherent` by default), or when it is `wc` and the floor takes its copy.
- `uncached` is never left.
- A left piece goes back again when it touches a title-read block, or when `unified_alias` finds another holder. `gpu-ro` pieces skip both guards: the console GPU cannot write them, so title memory already has the console's bytes.
- When a non-GPU-RO piece is left:
  - in a card copy, `keep_stores()` is called (write hole closed);
  - in a PC-memory copy, later whole refreshes are counted.

### Who owns the decision when `unified_back` and `wc_no_back` are both on
**`unified_back` owns it.**
- While it is not 0, every declared write goes through the class rule and returns before `wc_no_back` is asked. `wc_no_back`'s per-copy state is never touched. Test: `off_looks_at_nothing_and_on_it_owns_the_decision`.
- At 0, `wc_no_back` works exactly as before.
- **Why this way round:** [#3838](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/3838)'s floor rule already covers every copy `wc_no_back` would keep (big WC card copies), and the ABAB has to compare 0 with [#3838](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/3838)'s set whole. Two per-copy state machines deciding at once would make the A/B unreadable.
- Copies that `wc_no_back` made card-only earlier keep `keep_stores`, which is harmless.

### Deliberate differences from [#3838](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/3838) (beyond the record gap above)
- The `uncached` class, always copied back.
- The read-block guard.
- `keep_stores` on card copies whose writes are left.
- `unified_alias=2`.
- GPU-RO pieces skip the guards.
- `VICTORY_WC_NO_BACK_PC` is not ported. In [#3838](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/3838)'s code it only acts when `UNIFIED_BACK` is unset, so it is a no-op inside the measured set.
- `VICTORY_WC_NO_BACK_MIN_BYTES` sets only the class rule's floor. `wc_no_back` keeps its own `_MIN_KB` (1024 KiB).
- `VICTORY_UNIFIED_BACK` is the live switch here; the class list moved to `_CLASSES`.
- The per-class counters run whenever the switch is on. [#3838](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/3838) needed `VICTORY_UNIFIED_STATS=1`. Here they cost nothing at 0.

### Limits ([#3838](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/3838) has the same, plus the counted PC-memory hole)
- Textures, planes and host reads built from title memory over a left piece see the older bytes. The alias guard looks at host buffer copies only, plus views under `2`.
- A window over a left piece may be let go when idle, and its bytes go with it.
- Switching `1` back to `0` live leaves the left bytes unlanded until shaders write them again.

### Frame line (under `victory_gpu::host`, once a second)
`unified memory per frame (unified_back=1, wc_pieces=2, floor 1024 B, unified_alias=1 below 1048576 B, read blocks on): shader writes by memory class, MB: declared [...]; copied back [...]; left on the card [...]; N of M declared ranges left whole (no snapshot, no compare); copied back as another copy holds them X MB, as the title was seen reading there Y MB; R runs the title changed in card copies with writes left; Z MB of PC-memory copies with writes left taken whole from title memory`

## 3. Tests
All tests ran with `--test-threads=1` from the debug lib test exe of `victory-gpu`, with no game running and BUILD-HOLD held from 14:39 to 14:42.

| group | result |
|---|---|
| `memclass::` (new) | 5/5 |
| `shadow::unified_back_tests` (new) | 4/4 |
| `shadow::` except `memo_tests` (includes `land_tests`, `wc_no_back_tests`, windows, lazy, card, relay) | 82/82 (+1 ignored) |
| `perf::` (registry: every switch once, old behaviour first; `unified_back` first choice `0`, alt = 0/1) | 6/6 |
| `host::modmenu::` (`perf_switches_match_their_module`: the 3 new switches) | 48/48 |
| `wcnoback::`, `land::`, `texback::` | 1/1, 9/9 (+1 ignored), 7/7 |
| **lock sample: 21 tests, each `--exact`, run alone 3 times** (shadow::land_tests 13, unified_back_tests 4, wc_no_back_tests 2, host::refresh_tests written_at_does_first_whatever_reads_the_written_bytes and landings_title_writes_and_light_refreshes_at_once) | **63/63** |

Not run:
- `shadow::memo_tests`, about 154 s. My change to the refresh path there is a counter behind `ub_left`, which is false unless `unified_back` was on.
- The `victory-hle` tests. The `xmem.rs` change only records protections; it compiles in the release build.

The new tests:
- `the_class_rule_never_skips_a_copy_back_the_title_can_read`. This is the byte-identical test, run through the real PC-copy copy-back (`writing`, snapshots, `copy_back`, `copy_back_done`). Title memory has eight 64 KiB regions: unknown, wc, coherent, noncoherent, gpu-ro, cpu-only, uncached, and wc marked title-read. The GPU writes all of the copy.
  - At `0`: everything lands.
  - At `ro`: every class the title can read is **byte for byte** as at 0. Only GPU-RO keeps the title's bytes, as on the console.
  - At `1`: unknown, coherent, cpu-only, uncached, the title-read WC block, and a 512-byte WC copy below the floor are as at 0. wc, noncoherent and gpu-ro differ. The test states this outright: `1` is not the contract.
- `what_another_copy_holds_comes_back`. Under `unified_alias=1`, a small copy under a window comes back, and a 1 MiB copy another copy holds stays left. `0` comes back for neither. `2` comes back for both. A copy nobody else holds stays left under every rule.
- `a_card_copy_with_writes_left_sends_only_what_the_title_changed`. Under `1`, a left card copy turns on `keep_stores`, and a title dword write sends only (400, 404). Under `ro`, a GPU-RO card copy is refreshed as before.
- `off_looks_at_nothing_and_on_it_owns_the_decision`. At 0, `None` and nothing is looked up. At 1 and at ro, with `wc_no_back=1` too, the class rule answers and `wc_no_back`'s state stays UNKNOWN.
- `memclass::tests`:
  - the newest protection wins;
  - a commit keeps the reservation's WC bit but may change the GPU bits;
  - a decommit keeps the record and a release forgets it;
  - our own blocks are unknown;
  - this title's protections fall in the kit's classes (0x2404 wc, 0x22004 coherent, 0x2004 noncoherent, 0x42404 uncached, 0x4/0x801/0x1 cpu-only);
  - each choice leaves only its classes;
  - the floor by `wc_pieces`;
  - the learned-file parse.

## 4. Exe and launcher
- Lean build: `cargo build -j 8 --locked --release -p victory`. The target dir was deleted after the copy.
- In `W\freezerun-20261129-213123\Mangrove-0.3.0-dev.1\play-coolfox\`:
  - `victory-unifiedback.exe`, sha256 `d09bdf90432fa3cd7c2e71cf8a203c59b79f6726adc27f69c15cf3bc8f9dfed8`
  - `victory-unifiedback.pdb`, sha256 `9e0c806196aafcc48c3b47cf7bf032edb36531da10aeee9fd941f040bd792271`
  - `unified-read-blocks.txt`, a byte copy of `W\bvh-runs\attr-learned-6.txt`, sha256 `2322fafd...87b4`.
- `Play-max-unifiedback.cmd` is made from that folder's `Play-max-batch9d.cmd`, with its LF line endings kept (312 lines). Its changes:
  - run tag `max-unifiedback`;
  - `EXE=victory-unifiedback.exe`;
  - `VICTORY_UNIFIED_BACK=0`;
  - `VICTORY_UNIFIED_READ_BLOCKS=%~dp0unified-read-blocks.txt`;
  - `VICTORY_LOG` gains `victory_gpu::memclass=info`.
- `VICTORY_THROTTLE_PROBE=0` was already 0 in that copy. Everything else is batch 9d's.
- `wc_pieces`, `unified_alias`, the floor and the class list are left unset, so [#3838](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/3838)'s measured values apply.

## 5. Judge plan (one run, about 6-8 min; stop as soon as it is answered)
**Setup**
- `Play-max-unifiedback.cmd` (batch 9d's launcher, plus `unified_back=0`, the read-blocks file and the memclass log target).
- Heavy route at cap 256: `late_wait_lists 256` live (the unlock is set). Frame generation off and `OWN_CPUS` auto, as in 9d.

**Phases: ABAB**, about 45-60 s each, the same walk each time, at least 6 frame lines per phase:
1. `set_switch unified_back 0`
2. `set_switch unified_back 1`
3. `0`
4. `1`

(`alt` also works: 20 s halves, and the frame lines say which half they ran under.)

**What to read**
- The frame line's `copying back X ms` (ours is about 9 ms/frame), `preparing Y ms` and the draw count, giving µs/draw at matched draws.
- The `unified memory per frame` line:
  - left MB by class (expected mostly `wc`, some `noncoherent`);
  - "N of M ranges left whole";
  - the guard MB;
  - the two hole counters.
- At start, `victory_gpu::memclass`: the kept classes and "blocks the title was seen reading ... allocations 1".

**Pass and stop**
- **Pass:** `copying back` clearly down, with at least -1.5 ms frame or at least -3 % µs/draw at matched draws, and the picture clean through both `1` phases.
- **Neutral:** close the item. The time is not in these passes in our tree.
- **Stop at once (STOP-RUN)** on any of the user's picture items below. Before stopping, one quick try: `set_switch unified_alias 2`. If that heals it, the cause is aliasing. Note it and stop.
- `ro` needs no phase: the class line will show `gpu-ro 0.00` declared, so `ro` has nothing to save here.

### Picture check list for the user (watch each `1` phase against the `0` phase before it)
1. **Brightness / exposure:** no darker or brighter screen, no flash when the switch flips (small WC read-backs).
2. **Faces close up (Jason, Lucia, NPCs):** no vertices pulled to one point, no spikes ([#3838](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/3838)'s aliasing failure).
3. **Characters walking:** no new stretch beyond what `0` shows.
4. **Objects:** nothing missing, popping or flickering (occlusion and visibility read-backs); trees and foliage steady.
5. **Water, sky, clouds, fog, wet surfaces;** at night, street lamps and shadows.
6. **Car (press F only per the vehicle rule):** dashboard, interior, reflections.
7. **UI:** HUD, minimap, menu.
8. **After flipping back to `0`:** anything that stays wrong (left bytes that did not heal).

## 6. Why it sparkled (run 20261130-144357, cap 256, live flips; read-only analysis, no code change)

MAX's result:
- `unified_back=1`: frame 39.1 -> 34.8 ms, copying back 10.0 -> 3.9 ms (8.4 -> 3.5 MB).
- Within seconds the user saw "sparkly, very broken" surfaces. Fine again at 0.
- Flips in the log: 0 at 12:45:39, 1 at 12:46:23, 0 at 12:47:09, 1 at 12:47:53, 0 at 12:48:30.

### 6.1 An objective signature in the log: indirect mesh dispatch sizes blow up under `1`
The `indirect mesh dispatches: the largest group count asked for` line (every ~3 s):

| phase | largest group count | groups per frame |
|---|---|---|
| 0 (12:45:40-12:46:23) | 198-384 | 11-27 k |
| **1** (12:46:26-12:47:10) | **10,065 -> 15,149 -> 19,169 -> 20,993**, then 16,384 / 13,3xx | 30-75 k |
| 0 (12:47:13-12:47:53) | 264-425 | 15-35 k |
| **1** (12:47:59-12:48:08) | **15,776 -> 27,842 -> 32,768 -> 32,769** | 36-67 k |

Points about this table:
- It **rises within each `1` phase and drops within ~3 s of flipping back to 0**. The rise is an accumulation, not a fixed stale value. The look of it is GPU-appended counters that are never reset, turned into mesh dispatches with tens of thousands of groups: geometry thrown everywhere, which is the "sparkle".
- This line is the cheap objective check for any follow-up (healthy is about 425 or less here).
- The other lines barely move between phases (guards, relay, present drain: lists in the air peak 111-137, most 197).

### 6.2 What our port did in that run (the "unified memory per frame" lines, phase 1)
Mind the units: "declared MB" sums every declaration before the list's dedupe, so it is not unique bytes.
- **Left on the card, per frame:**
  - wc 10-25 GB declared;
  - noncoherent 1.15-1.58 GB;
  - gpu-ro 311-425 MB;
  - 1,300-1,570 of 2,000-2,500 declared ranges left whole.
- **Guards that were active:**
  - **Read blocks:** on (allocations 1, blocks 75 loaded), and fired: 1.1-12.4 GB/frame of declared bytes copied back "as the title was seen reading there". Note that it keeps the whole class piece touching a read block, not just the block.
  - **unified_alias=1:** 27-40 MB/frame copied back because another copy holds them.
  - **keep_stores (changed dwords only) on card copies with writes left:** on. **122,000-185,000 runs/frame** of dwords the title changed in such copies.
- **PC-memory hole counter:** **0.00 MB all the time.** No PC-memory copy with writes left was refreshed on the counted route (`copy_now` of a copy with no card side).
  - Measurement gap: whole sends of **card** copies (`update_free` on unwatched memory, `take_landed`'s un-noted runs, AHEAD bytes, `resend`) go through `copy_now`/`card_changed` and were **not** counted. They also bypass keep_stores.

### 6.3 Differences from upstream [#3838](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/3838) that matter (re-read of the diff and of trustno1/main 41adb551)
- **Class record:** the same in effect. Upstream also records placeholder reservations and the parts of split placeholders it replaces (EXECUTE_READ sub-regions of the shared pool). Its `VirtualProtect` hook records only when the host call succeeds.
  - Ours keeps the reservation's write-combine bit on a commit. Upstream lets a commit drop it, so upstream leaves *more* there, not less.
- **`unknown`:** copied back in both.
- **`VICTORY_WC_NO_BACK_PC`:** re-checked, still a **no-op inside the measured set**. Both unified branches (`gpu_writes` and `shader_writes`) return before the `_PC` term. It only acts with `UNIFIED_BACK` unset.
- **The floor and the pieces:** the same rule.
  - Upstream's floor needs `VICTORY_WC_NO_BACK=1`. Its `victory play` defaults set that (`apps/victory/src/play.rs`: WC_NO_BACK=1, MIN_KB=1024), so testers do have the floor active.
  - Ours turns the floor on with `unified_back=1` alone.
- **Alias rule:** the same scope (host buffer copies and windows under 1 MiB; upstream `peek_overlapping`, ours `others_hold`).
  - Ours exempts gpu-ro pieces. A busy table counts as "shared" in ours; upstream takes a lock instead.
- **On-demand fetch of skipped bytes:** neither tree has one. There is no read-fault or lazy fetch for undeclared writes. Our `LAZY_LAND` only defers *declared* landings.
- **The one large behavioural difference: `keep_stores`.**
  - Upstream deliberately sends a page the title wrote **whole** from title memory. Its own `wc_no_back` comment rejects dwords-only because a title write of a value it wrote before (a counter set to 0 again) would not go up.
  - Our port switched every card copy with writes left to **dwords-only**, as its "write hole" guard. That is exactly the case upstream warns about. With the shader's count left on the card and the CPU side still holding the 0 the title wrote before, the title's per-frame reset to 0 compares equal and is **never sent**. The GPU then appends on top of last frame's count, and the count grows frame after frame.
  - This matches 6.1 (a rise within the phase, gone at 0, where landings bring the CPU side back to the card's value so the next 0 differs and goes up) and the 170 k runs/frame.
- **Tree-level differences (not in the diff):**
  - Our tree has readers of title memory or other copies that upstream lacks: `REFRESH_FROM_WRITERS` (reader copies get writer bytes only for *declared* in-air ranges, then "whole from title memory at the next refresh"), card steps, range memo / written_at, texture scope.
  - Undeclared (left) writes are invisible to all of them, just as they are to upstream's textures.

### 6.4 Why more lists in flight could matter (second suspect)
- A declaration does two jobs:
  1. it copies back;
  2. while the range is pending, **no refresh or send copies title memory over it**, and from-writers or card steps know who writes it.
- A left piece loses job 2. With 256 lists in the air (peak 110-197 here, against far fewer at the default), a send or refresh for a later flight can be made from title memory while an older flight that writes the same bytes is still queued. Today's finding: the resend route gives a copy title-memory bytes while an older flight is in the air. On any path not strictly ordered behind that flight, the older flight's output is torn or overwritten.
- At the default cap the window is much smaller.
- This explains stale or torn bytes better than a steadily *growing* count. That is why the keep_stores same-value hole ranks first.

### 6.5 The one-minute separating test (existing live switches; objective: the indirect line above, plus the eye)
Same spot, cap 256. Each step is about 15 s, which gives 5 indirect lines; go back to 0 for about 6 s between steps:
1. `unified_back ro`. Leaves gpu-ro only and turns on no keep_stores. Expected about 425 or less and clean. If it rises: our gpu-ro record is wrong somewhere (the GPU does write "read-only" ranges).
2. `unified_back 1` + `unified_alias 2` (any copy, plus views). Still rising means it is not aliasing by another copy or view.
3. `unified_back 1` + `unified_alias 1` at **`late_wait_lists 32`**. Still rising means it is not the lists-in-flight race.
4. Result:
   - If 2 and 3 both still rise, what is left is the keep_stores same-value hole (or the classes themselves). Confirm it with the next build's live switch (6.6).
   - If 3 is clean, the cap is the trigger.

### 6.6 What a safe variant needs, and what it would save
- **Contract-safe:** only `ro`.
  - Its saving here is small: the gpu-ro pieces are over-wide declarations over EXECUTE_READ parts of the shared pool, 311-425 MB/frame declared. They cost compare passes, but few bytes.
  - Estimate: under 1 ms of copy-back. Measure it with step 1.
- **The speed trade ([#3838](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/3838)'s set), made no worse than upstream:**
  - **(a)** A live `unified_keep_stores` with default 0, meaning upstream's whole-page sends. This restores the counter reset; the 11-28 write hole stays open, as upstream accepts it.
  - **(b)** Count whole card sends over copies with writes left. That is the gap in 6.2.
  - **(c)** For every page the title wrote in a copy with writes left, fetch the card's bytes for that page's left pieces and land them before the refresh. Title writes and GPU writes then merge as in the normal path. This is a narrow declared copy-back of written pages only.
  - **(d)** Keep `noncoherent` copied back at first (`VICTORY_UNIFIED_BACK_CLASSES=wc,coherent,cpu-only,unknown,noncoherent`), so the A/B isolates the write-combined floor.
  - CPU **reads** of left bytes stay unprotected in every variant (no read fault). So it stays TEST-FIRST, judged by the indirect line plus the eye.
- **Expected saving:**
  - (a) alone should keep most of the measured -6.1 ms copy-back and -4.3 ms frame, if it is clean.
  - With (c) and (d), my estimate is about -2 to -4 ms frame. (c) gives back part of the gain on the ~170 k title-changed runs/frame, and (d) keeps the ~1.2-1.6 GB/frame declared noncoherent.
  - These are estimates, not measured.

## 7. Build 2: `unified_keep_stores`, whole-send counters, live non-coherent (2026-11-30, after run 144357)

**Tip ea45e24e8** on `exp/max-unifiedback`, on 8e609265c. Not pushed; the target dir was deleted.

### Live switches (all read live; while `unified_back` is 0 none is looked at)

| switch | choices | what it does |
|---|---|---|
| `unified_keep_stores` (`VICTORY_UNIFIED_KEEP_STORES`) | **0** (default), 1, alt | 0 = upstream [#3838](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/3838): a page the title wrote in a card copy with writes left goes up whole. 1 = the first build's changed-dwords-only guard, which loses counter resets. Read at every refresh; nothing stays switched on a copy any more. |
| `unified_noncoherent` (`VICTORY_UNIFIED_NONCOHERENT`) | **0**, 1, alt | 1 = with `unified_back=1`, cached non-coherent memory is copied back too. This is the live part of `VICTORY_UNIFIED_BACK_CLASSES`; the full list itself stays launch-only. |

### Frame line `unified memory per frame` (target `victory_gpu::host`, lean build)
- The header now shows:
  - `unified_keep_stores=` and `unified_noncoherent=`;
  - **`indirect mesh largest group count N`**, the same value as the host's "indirect mesh dispatches" line, so one line answers the run.
- New tail: `R runs, K KB sent whole to card copies with writes left`. This counts whole refreshes, un-noted landing runs and resends over such copies.
- The PC-memory count is still on the line.

### Tests
All with `--test-threads=1`, under `tools\lock.py run`.

| group | result |
|---|---|
| `shadow::unified_back_tests` | 5/5 |
| `memclass::` | 5/5 |
| `shadow::` except memo | 83/83 |
| `perf::` | 6/6 |
| `host::modmenu::` (both new switches registered) | 48/48 |
| `land::`, `texback::`, `wcnoback::` | 9/9, 7/7, 1/1 |
| lock sample: 22 tests `--exact`, alone, ×3 | 66/66 |

The new and changed tests:
- **`a_counter_reset_reaches_the_card_only_without_keep_stores`**, the run-144357 reproducer. The title sets a counter to 0 each frame, and a shader adds 1 on the card. The count after 3 frames is **3 with keep_stores 1** (the reset is lost) and **1 with 0** (the reset is sent). The line shows the whole sends.
- **`a_card_copy_with_writes_left_sends_written_pages_whole_unless_keep_stores`**. At 0, a left copy sends a written page **whole**, exactly as a copy no switch touched (upstream's send). At 1 it sends only the dword. `ro` changes nothing.
- **`the_class_rule_never_skips_a_copy_back_the_title_can_read`** now also checks that `unified_noncoherent 1` lands non-coherent memory as at 0, while write-combined above the floor stays left.

### Exe and launcher
- `victory-unifiedback.exe` sha256 `0a3763f22e70d8149808cb2b07fa3e108eb1774d49e6ebf2438801a747a263a0`.
- `.pdb` sha256 `f0dec0ed5d8ada0e1876685f4a7aeaaaf82eae6754d94fb6c6ec44ce0b495a00`.
- Both are in the rig's play-coolfox. They replace build 1 under the same names.
- `Play-max-unifiedback.cmd` is the same launcher, LF kept, plus `VICTORY_UNIFIED_KEEP_STORES=0` and `VICTORY_UNIFIED_NONCOHERENT=0`. `VICTORY_UNIFIED_BACK=0` at launch, as before.

### Judge steps (no eye needed; the user can watch for sparkle as a check)
- **Measure:** read the line's `indirect mesh largest group count`.
- **Clean:** **at most about 425**. Run 144357 had 198-425 at 0, and 10,000-32,769 broken.
- **Each step:** about 15 s, which gives 5 lines. Put `unified_back 0` for about 6 s between steps (the count drops back within about 3 s).
- **Order:** do every step at `late_wait_lists 256`, then repeat at `32`:

| # | switches | expect |
|---|---|---|
| 1 | `unified_back ro` | clean; nothing but gpu-ro left; no keep_stores |
| 2 | `unified_back 1`, `unified_keep_stores 1` | **control** = build 1's behaviour: must climb again (proves the build reproduces it) |
| 3 | `unified_back 1`, `unified_keep_stores 0` | upstream's way: clean if the same-value hole was the cause |
| 4 | (only if 3 climbs) step 3 + `unified_alias 2` | aliasing check |
| 5 | (only if 3 is clean) step 3 + `unified_noncoherent 1` | how much of the gain non-coherent was |

Read alongside, for steps 3 and 5:
- `copying back` ms and `preparing` ms;
- µs/draw at matched draws;
- the `KB sent whole to card copies with writes left` tail (this is the cost of keep_stores 0).

If step 3 is clean at both 256 and 32, the run's sparkle was the same-value hole and not the lists in flight. Judge the speed with the ABAB of section 5, using `unified_keep_stores 0`.
