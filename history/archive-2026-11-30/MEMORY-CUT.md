# Where VIctory's memory goes, and how to cut it

Read-only study, 2026-11-25 evening. Nothing was built or run. No file was changed except this one.

**Sources**
- Code: `victory-fx-0b00-b4` (fx-0b00-batch4). The diag runs used the `victory-fx-0b00-b3` exe (batch3c). The memory code is
  the same in both trees: b4 adds only FX #936 (SNAPS flush) and the water/trace commits.
- Runs (in `bvh-runs\`, ANSI stripped, times UTC):
  - Series X: `20261125-215358-auto-x720` (cold shaders), `20261125-214353-fx-0b00-batch3c-play` (also **Series X**: the
    launcher was started without `s`; the title's heaps are 4628 MB, the X figure).
  - Series S: `20261125-213438-auto-batch3c`, `20261125-210451-auto-batch2`.
  - Release, 84 min: `20261125-181040-fx-0b00-play` (no process-memory lines).

**Labels:** **[V]** = read from a log line or the code. **[I]** = inferred.

## 0. The short version

1. **"Private" is commit, not RAM.** The memory line prints `PROCESS_MEMORY_COUNTERS.PagefileUsage`
   (`copystat.rs::process_memory`). The private kinds of the memory-map walk add up to it within 1–2 % **[V]**: for X at
   19:59:50, 4628 + 3228 + 2254 + 10718 + 2768 + 1 = 23,597 MB, and the line says 23,858 MB. Only **14.5 of 20.6 GB (S)** /
   **13.5 of 23.9 GB (X)** of it is in RAM. The rest is committed and never (or no longer) touched.
2. **The biggest owner is the graphics card's own memory.** Every allocation in the card's memory shows up in our address
   space as a committed **write-combined** private region of the same size, so it counts toward private and toward the
   system commit charge. **9.7 GB (S) / 10.7 GB (X)** of private is this, and **only ~0.9 GB of it is in RAM**. **[V]** for
   the figures. **[I]** for the mechanism (WDDM charging commit so that it can evict). Evidence in §2.
3. **The title's own memory** is the next owner:
   - its heaps, 2.9 GB (S) / 4.6 GB (X), committed but only ~0.9–1.3 GB in RAM;
   - its physical pages, about 6.1 GiB on S. These are committed in sections, so they count toward **system** commit but
     **not** toward private.
4. **Our own copies:**
   - windows outside buffers: 2.1–2.7 GB;
   - CPU sides of buffer copies whose GPU side lives in the card's memory: 0.66–0.94 GB;
   - the process heap: 3.2 GB, of which 1.4 GB are our Rust allocations;
   - upload heaps: ~0.9 GB;
   - audio: 251/401 MB;
   - lists, shader containers and translations: ~1 GB, all inside the heap figure.

   Snapshot buffers (≤ 7 MB), texture staging (60–200 MB) and the write-watch bookkeeping are already small.
5. **What to do, in order:**
   1. Enlarge the page file. Most of the commit is never in RAM, so this costs disk space only.
   2. Two small, safe code changes to the texture sweep: commit-aware idle times, and letting go sooner of host copies
      whose title memory is unmapped. Together about **1–2 GB at the world-load peak**, which is where every run touched
      0.35–0.8 GB "left to commit".
   3. A switch test of the window grid (`VICTORY_WINDOW_KB=256` with `VICTORY_WINDOW_TAILS=1`): **~0.8–1.1 GB** of
      commit and RAM, permanently.
   4. One diag run with `VICTORY_INPLACE_PROBE=1`, to learn whether `VICTORY_INPLACE=1` could drop the windows (up to
      ~2.3 GB).

## 1. Breakdown by owner

Late steady state. Series S is `213438` at 19:40:22, private 20,581 MB. Series X is `215358` at 19:59:50, private 23,858 MB.
Each cell is "committed MB (MB in RAM)". The source is the memory-map line unless the row says otherwise.

| Owner | S | X | Source / how known | Counts toward |
|---|---|---|---|---|
| **The card's memory, mirrored as write-combined private regions** (host textures, render targets, card copies of title buffers, card buffers, swap chain) | **~8,720** of the 9,677 (932) WC | **~9,840** of the 10,718 (896) WC | The WC total is from the map. The card's own "in use" is 8,723 / 9,840 MB in the "video memory … with the memory line" / "memory of textures … the card:" lines. Breakdown below. **[V]** figures, **[I]** mechanism. | private + system commit |
| ↳ host copies of title-filled textures | 5,624 | 4,693 | `memory of textures: … host copies the title fills: 13224 alive 5624 MB` (S) / `10289 alive 4693 MB` (X) **[V]** | |
| ↳ render targets and textures the host writes | 1,299 | **2,767** | `host copies the host renders to or writes: 715 alive 1299 MB` / `723 alive 2767 MB` (2560×1440 targets on X). These are never let go. **[V]** | |
| ↳ card copies of title buffers (GPU side) | 664 | 942 | `host copies in the card's memory: 81 copies 664 MB` / `98 copies 942 MB, their bytes from before 0 MB` **[V]** | |
| ↳ card buffers (indirect args, hashes, twins' copies), depth twins | ≤830 | ≤1,266 | `made so far: … 1408 card buffers 830 MB` / `1357 card buffers 1266 MB` (made, not alive); twins 56 / 78 MB **[V]** | |
| **Upload heaps** (texture staging + spare pool ≤256 MB, list scratch 133 MB of which 80 spare, queue landing) | ~950 | ~880 | WC minus the card's "in use". Tracked parts: `staging of textures: 207 alive 88 MB`, `their scratch memory: 202 chunks 133 MB`. **[I]** for the split | private |
| **The title's heaps** (`XMemVirtualAlloc`, console addresses, committed as the title asked) | 2,943 (876) | **4,628** (849) | map line, kind 0 **[V]** | private |
| **Process heap** (NT heap segments of 15.8 MB) | 3,263 (2,384) | 3,228 (1,942) | map. Our Rust part is `our own allocations: 1353 MB` / `1385 MB`. Of that: shader containers 189 MB, translations 221 MB, distinct views 63–109 MB, ~1.38 M blocks under 4 KiB 225 MB. The remaining ~1.8 GB is the D3D12 runtime and NVIDIA driver (pipelines, lists, CPU descriptor heaps) plus heap slack. **[V]** / **[I]** | private |
| **Windows outside buffers** (shared buffers, 4 MiB each) | 2,088 (1,792) | 2,254 (1,876) | map, kind 4. Memory line: `562 windows outside buffers 2320 MB` / `594 … 2440 MB` **[V]** | private |
| **Other private ≥1 MB** | 2,305 (1,754) | 2,768 (2,071) | `memory map, other private allocations by size` **[V]**. Breakdown below. | private |
| ↳ CPU sides of card copies (shared buffers of the title buffer's size: 1×174 MB, 49–59×8 MB, …) | ~664 | ~942 | The same sizes appear once write-combined (the card side) and once not. **[V]** sizes, **[I]** pairing | |
| ↳ audio memory the title asked for | 251 | 401 | `audio memory for the title from our allocator mb=251` / `mb=401` **[V]** | |
| ↳ 24–30 allocations of 32 MB, not write-combined | 750 | 720–938 | most likely the driver's sub-allocation of read-back buffers and small shared buffers **[I]** | |
| **The title's physical pages** (pagefile-backed sections, committed per page on first map, never decommitted) | ~6,100 | more than S (unknown) | `xmem.rs::new_section` (`SEC_RESERVE`), `map` → `commit`. The title asks for 6.1 GiB at once on S (CHASE-CRASH §2) and maps its 3,977 MB TileHeap whole (batch2's `the title's page pool … 3977 MB`). **[V]** code, **[I]** amount. Views at console addresses: 8.1–8.4 GB (S) / 12–13 GB (X), counted once per alias. | **system commit only** |
| Files and other mappings at host addresses | 25,590 (1.2–5.4 GB) | 25,590 | map. Inside: the pipeline library file 998 MB (`mapped=true`, file-backed, not commit), the driver's shader cache file, the title's files. One 8 GiB mapping appears at world load (17,398 → 25,590) and is not ours (no such mapping in our code). **[V]** / **[I]** | RAM only (file-backed), except pagefile-backed driver mappings (unknown) |
| Programs and libraries | 483 | 482 | map | — |
| Snapshot buffers, write-watch | 0–7 | 0–7 | `snapshot buffers kept: 0 reserving 0 MB`. Write-watch bitmaps live in the kernel, ~KB. **[V]** | — |

**Sums**
- Private: S ~20.6 GB, X ~23.9 GB.
- System commit due to the process: private + section commit, ≈ **26.5 GB (S)**, **≥ 30 GB (X)**. **[I]**
- In RAM: S 14.5 GB, X 13.5 GB (`… MB of it in memory`). This includes the file cache in the host mappings.

**Peaks** come at world load. These are the moments that matter for the commit limit:

| Run | Private at the peak | "Left to commit" | Host textures alive |
|---|---|---|---|
| X auto | 26,395 MB (19:56:00) | 1,231 MB, 553 MB at 19:55:54 | 15–16k, 9.4 GB |
| X play | 26,002 MB | **350 MB at 19:46:38** | 16,427, 9.1 GB |
| S auto | 22,082 MB (19:37:38) | 500 MB | 16–17k, 8.0–8.3 GB |

Afterwards the sweep brings S down to 6.4–6.9 GB. **Every run came within 0.35–0.8 GB of the commit limit** while the world
loaded. The page file then grows, as OUR-PROGRESS.md notes ("grows ~14 GB"). **[V]**

### Series X vs S (late, MB)

| | S | X | Δ |
|---|---|---|---|
| Private | 19,900–20,600 | 23,100–24,300 | +3.5–4.0 GB |
| Title's heaps | 2,943 | 4,628 | +1,685 |
| Render targets (card, so commit) | 1,299 | 2,767 | +1,468 |
| Audio | 251 | 401 | +150 |
| Card copies of buffers (GPU + CPU side) | 2 × 664 | 2 × 942 | +556 |
| Title page views (aliases) | 8.1–8.4 GB | 12–13 GB | more physical pages committed on X **[I]** |
| Windows, heap, upload | about the same | | |

### The 84-minute release session

It logs no process memory. The card stood at 9.2–10.1 GB in use and its shared memory at 4.6–5.2 GB (CHASE-CRASH §2).
By §2 below, that is ~9–10 GB of commit for the card's memory alone. With fx-0b00's single 6.1 GiB section, all of it is
committed on first map. The process was probably ~27 GB of the 66 GB system commit. The rest was other programs, kernel
and driver. **[I]**: there is no per-process line in that log.

## 2. Why the card's memory counts as private commit (the key finding)

- **The write-combined total tracks the bytes of host textures alive**, with a nearly constant offset:
  - S `213438`, nine walks: WC − host-texture MB = 2,562 / 2,712 / 2,411 / 2,666 / 2,673 / 2,690 / 2,628 / 2,728 / 2,752.
  - X `215358`: 3,046 / 3,058 / 3,712 / 3,218 / 3,189 / 3,172 / 2,931 / 2,985.

  The offset is the render targets, the card copies and the card buffers. **[V]**
- **WC grows with the textures, not with upload buffers:**
  - Run `214353`, 19:45:23 → 19:45:59: WC +10.0 GB while host textures went from 1,604 to 14,982 (+7.7 GB). Only
    3.6 GB of upload buffers were ever made by then, and 42 MB of staging were alive.
  - X 19:54:46 → 19:55:18: WC +5.9 GB, host textures +4.7 GB, 12 MB of staging alive. **[V]**
- **The sizes give it away.** These groups appear in the "biggest groups" lines:
  - `11 of 14.06 MB write-combined` on X only: 2560 × 1440 × 4 B = 14.06 MiB, the X render targets;
  - `1 of 174.00 MB write-combined` next to `1 of 174.00 MB`: the 174 MB card copy, its GPU side and its CPU side
    (`a buffer's host copy is in the card's memory … len=182452224`);
  - `158 of 10.69 MB`, `34 of 5.38 MB` and `5 of 21.38 MB` write-combined: 4096² BC1, 2048² BC7 and 4096² BC7 textures
    with full mip chains (×4/3). **[V]**
- **WC minus the card's own "in use" is ~0.9 GB.** That is the size of the real upload heaps. **[V]**/**[I]**
- The emulator's upload buffers are all small and pooled. Its only sources of upload memory are scratch chunks, staging
  ≤ 8 MiB pooled, and list uploads (`host.rs` `upload_buffer`, `texture.rs` `staging_buffer`). So the 7–8.7 GB of
  `32.00 MB write-combined` chunks are the driver placing small textures in 32 MB heaps, not leaked upload buffers. **[I]**
- **Consequence:** every MB that the texture sweep, the card copies or the render targets keep in the card's memory is
  also a MB of system commit. That is why switches that **raise** card use also raise commit. Avoid these for memory:
  - `VICTORY_VRAM_IDLE_MS=30000` (keeps idle textures 6× longer);
  - `VICTORY_CARD_WINDOWS_MB` / UP #2734;
  - FX #693 (shadow buffers in the card's memory);
  - `VICTORY_LEVELS_ON_DEMAND` heaps.

  The commit is backing that is never touched (90 % not in RAM), so a larger page file absorbs it with no speed cost.

## 3. What is duplicated, and what can go

| Data | Copies alive (commit) | Avoidable? |
|---|---|---|
| **Title buffers ≥1 MiB with a card copy** (98 copies, 942 MB on X) | (1) title memory, (2) the CPU side `Card::staging` (a shared buffer of full size), (3) the card side (card memory, so commit). The "before" twins are 0 MB now: hashes are compared instead. **≈ 3× the bytes.** | (2) is needed by the merge as "what the card had" (`shadow.rs` card docs, `card_merge`). Dropping it means rewriting the merge to read the old bytes from the card. Saves 0.66–0.94 GB. **Large change, high risk: later.** `VICTORY_CARD_BUFFERS=0` drops (3) but costs 130–230 ms a frame (runs 190–192). **No.** |
| **Windows outside buffers** (562–604, 2.1–2.7 GB) | title memory + a 4 MiB shared-buffer copy each. Only **1,571–1,632 MB of their pages were ever copied**, and **1,287–1,316 MB lie between the lowest and highest address ever asked for** (`memory let go since the start … of the windows alive, 1287 MB lie between …`). 437–458 windows (1.7–1.8 GB) were asked for without a length (root views), and those keep the 4 MiB grid. **[V]** | **Yes:** (a) `VICTORY_WINDOW_KB=256` + `VICTORY_WINDOW_TAILS=1` (both exist) cut the never-asked part, ~0.8–1.1 GB. (b) `VICTORY_INPLACE=1` places a window over the title's own private memory: no copy, no refresh. Up to the whole 2.3 GB, if the windows lie in private memory (the probe tells). Opening locks those pages in RAM. That costs RAM, not commit, and the pages are the title's anyway. |
| **Textures** | title memory + staging (short-lived: 58–200 MB alive, ≤256 MB spare pool) + host copy in the card's memory (so commit) | The card's copy is needed to draw. What can go: (a) **copies of placed textures whose title memory is unmapped**: up to 1,238–1,464 MB on S at moments (`host copies of placed textures whose title memory is not mapped any more (estimate): 1238 MB, of them still shown by a descriptor slot 0 MB`), 516 MB on X. They are let go only after 30 s idle (`VICTORY_VRAM_IDLE_MS=30000`). (b) Idle textures under commit pressure. Staging is already let go when idle (`texture::let_go_idle`; FX #822 shortens it on low commit). |
| **Placed textures asked again with other filler words** (24.5k / 32k) | one resource and host copy each | Already deduplicated by default. `VICTORY_PLACED_FILLER=1` would bring the duplicates back. **Leave it unset.** **[V]** |
| **Snapshot buffers** | 0–8, ≤7 MB | Nothing to gain. Keep `VICTORY_KEEP_SNAPSHOTS` unset (it would pool up to 256 MB). |
| **Pipelines** | library file 998 MB (file-backed, trimmed: `let go from memory so far: 5991 MB`) + shader containers 189 MB + translations 221 MB (Rust heap) + driver pipeline objects (process heap, part of the ~1.8 GB non-Rust heap) **[I]** | The library is fine as it is (mapped, not commit). Containers and translations could be dropped once every variant is made (~0.2–0.4 GB), but variants are made late (new target formats). Low value. |
| **Host lists** | 815–845 alive, 513–565 MB of private grew while they were made | Pooled already (`VICTORY_LIST_POOL`, lazy preludes). Low value. |
| **Physical pages** | one commit per page (aliases share it) | Needed. No duplication. Opening them as D3D12 heaps would need `SEC_COMMIT` sections (inplace.rs header: a reserved section is refused). It would let buffers in view memory skip their CPU copy, but textures must be row-major with one level there. **Research only.** |

## 4. Switches (exist in b4) and scout PRs

### Memory-relevant switches

| Switch | Default | Effect on memory | Cost / risk | Set? |
|---|---|---|---|---|
| `VICTORY_WINDOW_KB=<64..4096>` | 4096 | Windows of asks with a length on a finer grid | More windows over the same memory (more refresh work). Untested in a game run ("default stays 4 MiB until a run … has shown"). | **Try 256**, with TAILS |
| `VICTORY_WINDOW_TAILS=1` | off | Root-view windows begin at the ask's 256 KiB step, not at the 4 MiB line (1.7–1.8 GB of windows are such asks) | A longer tail is another buffer. Correct only because every list brings its bound copy up to date (`shadow.rs` doc). Untested. | **Try**, with `WINDOW_KB=256` |
| `VICTORY_INPLACE=1` | 0 | Windows in private memory committed whole: no copy at all | Never run in our trees. Needs `ID3D12Device13::OpenExistingHeapFromAddress1`. While a heap is open the title cannot `VirtualFree`/`VirtualProtect` those pages (error 87). Locks pages in RAM. `INPLACE=2` must not be combined with `VICTORY_LATE_WAIT` (not set). | **Probe first** |
| `VICTORY_INPLACE_PROBE=1` | 0 | none: a probe on our own memory, then a census at 30 s and 150 s (`in place census, windows outside buffers: … private, committed whole …`) | Diagnostic only, ~1 s once. Level 2 touches title memory briefly: **use 1.** | **Yes, one run** |
| `VICTORY_VRAM_IDLE_MS` | 5000 (launcher: **30000**) | Longer means more idle textures in the card's memory, so more commit | 5 s brought back the #1080 black flashes | Keep 30000. Use 10000–15000 only as a fallback if commit stays short after the code changes below |
| `VICTORY_CARD_BUFFERS_MB` | 1024 | Caps the card copies (card memory + CPU side) | Copies left on the CPU: +130–230 ms a frame | No |
| `VICTORY_TEXTURE_ROOM_PERCENT` / `VICTORY_TEXTURE_BUDGET_MB` | 90 / none | Fewer index-picked textures in the card's memory | Textures wait, so the picture changes | No |
| `VICTORY_STAGING_POOL=0`, `VICTORY_SCRATCH_POOL=0` | on | Free ≤256 MB / ≤128 MB of spare upload memory | Brings back the per-texture create/free dips (run 213: 25 ms a frame) | No |
| `VICTORY_SWEEP`, `VICTORY_TEXTURE_SWEEP`, `VICTORY_LIBRARY_MAP`, `VICTORY_LIBRARY_TRIM`, `VICTORY_LAZY_TEXTURES`, `VICTORY_LAZY_PRELUDE`, `VICTORY_LIST_POOL` | on | Already lower memory | — | **Leave on** |
| `VICTORY_KEEP_SNAPSHOTS`, `VICTORY_PLACED_FILLER`, `VICTORY_CARD_WINDOWS_MB`, `VICTORY_LEVELS_ON_DEMAND`, `VICTORY_QUEUE2` (96 MB landing), `VICTORY_CARD_FETCH_INFLIGHT` (64 MB) | off | Each would **add** memory | — | **Leave off** |
| `VICTORY_SECTION_MB=2` | (launcher: 2) | Lets a 2 MiB section and its commit go when all its pages are freed. One 6.1 GiB section never returns commit. | — | **Keep** |
| `VICTORY_MEMORY_MAP=0` | on in diag | none (only the walk) | — | Keep on: it is the measuring tool |
| Series S (`Play-batch3c.cmd s`) | — | −3.5–4 GB private and fewer committed physical pages than X | Changes the console the title sees | **Already the choice for long sessions** |

### Scout PRs

| PR | What it does | In b4? | For memory |
|---|---|---|---|
| **FX #822** (110817a0) | Idle staging buffers and loose windows go sooner when commit is low (`committed_cache_idle_ms`: 5 s below 4 GB, 2 s below 2 GB) | **Yes** | Covers staging and windows only, **not host textures**, which are the real commit owner. Most windows are held by descriptor slots anyway (580 of ~600), so it frees little. |
| **FX #1082** `VICTORY_MEMORY_RECLAIM` | LRU reuse of `memory.rs`' 1,023 raw-address copy numbers. Those copies are kept "for the rest of the run". | No | Its subject is running out of numbers (with the BVH builder), not RAM. `no number left` never appears. A numbered window is also held by slots. Reuse risks a frame of zero reads. **Not for memory.** |
| **FX #432** | Release a placed texture's host copy at once on unmap | No (deferred in BATCH3-PICKS: no switch, not tested in game, its first version stalled save loading) | The aim is right: 0.5–1.5 GB of such copies at moments. **Do the conservative version in §5 R2** instead of picking it. |
| **FX #1048** | Centralize, clamp and log `VICTORY_TEXTURE_STAGE_MB` / `_MS` / `_CATCHUP` | No (retired as N/A in SCOUT-INTEL) | Bounds upload staging in flight. At most tens of MB. Not needed. |
| **FX #1031** | Bounded texture queue + resident-mip clamp | Base in tree (bfb858ae) | Queue CPU work, not memory. The `tiles.rs` MinLODClamp bug is inert with levels-on-demand off. |
| **FX #265** `VICTORY_LEAN_WINDOWS=1` | Old PR, claims −0.8 GB commit / −2.1 GB RAM on windows | **No** (no such switch here) | Same target as `WINDOW_KB`/`TAILS`. Try those first. They exist and are cheaper. |
| **FX #1103** | Skip redundant `MEM_COMMIT` calls in `xmem::map` | No | Speed only. Commit unchanged. |
| **FX #936** | SNAPS flush on Shadow drop (use-after-free) | **Yes** (29ab207d) | Stability. No memory change. |
| UP #2737 | Direct depth-twin copy without a scratch buffer | No | Tens of MB of card memory. Low. |
| FX #693, UP #2734, `VICTORY_CARD_WINDOWS_MB` | Put buffers or windows in the card's memory | — | **Raise commit** (§2). Not for this goal. |
| FX #606, #1007, #1068, #1066 | — | — | Break lighting in our tree. Not recommended (and not memory work). |

`VICTORY_BACK_OWN_VIEW=1` changes copy traffic, not memory. It maps whole sections through a view of our own; with
2 MiB sections that is negligible.

## 5. Ranked plan

Expected savings are for Series S unless noted.

### R0. Page file (no code, no risk)

Set a fixed page file, e.g. 64 GB initial and 96 GB maximum, on a drive with room. This is CHASE-CRASH's advice, now with
the reason: ~11 of the 20.6 GB private is never in RAM (the card mirror, untouched title heap pages, heap slack). That
commit has to exist, but it never becomes paging traffic.

- **Saves:** 0 MB. Removes the commit-limit crash as long as the limit stays ≥ 25–30 GB above the rest of the system.
- **Verify:** `memory: … MB left to commit` never under ~5 GB during the world load (19:35:50–19:37:40 in S runs).

### R1. Commit-aware texture sweep (code, ~10 lines; low–moderate risk)

**Saves:** ~1–2 GB **at the world-load peak**, only when commit is short.

Host textures are the biggest commit owner. Yet `resource::let_go_idle` looks only at the card's fill
(`vram_idle_ms`: 30 s below 75 %), never at commit. At the peak, 15–17k textures (8–9.4 GB) are alive. The sweep later
brings them to 11–14k (6.4–7.8 GB). Under commit pressure, use the times the card uses under its own pressure:

```rust
// host.rs, next to committed_cache_idle_ms
/// The most a host texture stays idle when system commit is short: every
/// host texture's bytes are also commit (the card's memory is mirrored as
/// committed write-combined pages). None above 4 GiB left.
pub(crate) fn commit_idle_ms() -> u64 {
    const GIB: u64 = 1 << 30;
    match available_memory() {
        Some((_, left)) if left < 2 * GIB => 1_000,
        Some((_, left)) if left < 4 * GIB => 2_500,
        _ => u64::MAX,
    }
}

// resource.rs::let_go_idle
-    let idle_ms = crate::host::vram_idle_ms(crate::host::host().and_then(|h| h.video_memory()));
+    let idle_ms = crate::host::vram_idle_ms(crate::host::host().and_then(|h| h.video_memory()))
+        .min(crate::host::commit_idle_ms());
```

- **Risk:** it acts only when < 4 GB is left, which today is the world load. At those moments a texture out of view for
  2.5 s may be remade (the #1080 kind of flash). The sweep's other rules stay: no list holds it, no slot shows it, 4 frames.
- **Verify** (S, diag, the same route as `213438`):
  - Peak `memory: … MB private` ≤ ~20.5 GB (was 22.1 GB).
  - Minimum `left to commit` higher.
  - `host textures: N alive` at the peak lower.
  - Black flashes no worse in the world-load minute.

### R2. Let go sooner of host copies whose title memory is unmapped (code, ~8 lines; low risk)

**Saves:** 0.2–0.5 GB on average, up to 1.2–1.5 GB at moments (S), 0.5 GB (X).

This is FX #432's aim, done inside the sweep, with the sweep's guards kept.

```rust
// resource.rs::let_go_idle, the `idle` test
-            let idle = made.as_ref().is_some_and(|(host, _)| {
-                crate::host::long_ago(r.host.used.load(Relaxed), idle_ms, IDLE_FRAMES)
+            let idle = made.as_ref().is_some_and(|(host, _)| {
+                let used = r.host.used.load(Relaxed);
+                // Placed in memory the title has unmapped: nothing can sample it
+                // as it was; 1 s and 4 frames instead of VICTORY_VRAM_IDLE_MS.
+                (crate::host::long_ago(used, idle_ms, IDLE_FRAMES)
+                    || (r.host.placed.load(Relaxed)
+                        && crate::host::long_ago(used, 1_000, IDLE_FRAMES)
+                        && !crate::texture::committed(r.data().cast_const(), 1)))
                     && std::sync::Arc::strong_count(host) == 1
                     && crate::host::references(&host.texture) == 1
             });
```

- `texture::committed` answers from the runtime's own map, with no `VirtualQuery` (`VICTORY_COMMITTED_QUERY` unset), so
  it is cheap. It is asked only of placed textures idle ≥ 1 s.
- If the title maps the memory again, the next use makes the copy anew from title memory, as after any sweep.
- **Verify:** `host copies of placed textures whose title memory is not mapped any more (estimate): … MB` stays ≲ 100 MB
  (was 0–1,464 MB). There must be no new `skipping texture readbacks…` or texture-trace oddities. Faces and ground look
  the same.

### R3. Window grid switches (no code; moderate risk, untested)

Set `VICTORY_WINDOW_KB=256` and `VICTORY_WINDOW_TAILS=1`.

- **Saves:** ~0.8–1.1 GB of commit **and** ~0.8 GB of RAM (windows are ~85 % in RAM), all the time. The floor is the
  1,287–1,316 MB "between the lowest and highest address asked for", against 2.1–2.7 GB alive.
- **Risk:**
  - The same memory may then lie in two windows, so more refresh work. Watch `copies moved per frame` and the frame time.
  - A tail is another buffer than a shorter tail. That is correct by the code's account, but never run in a game.
  - Shaders write no windows (run 91), so copy-back is not involved.
- **Verify** (one S diag run, same route):
  - The memory line: `… windows outside buffers N MB` ≤ ~1.6 GB (was 2.3–2.5 GB).
  - `memory, what holds it: windows outside buffers (grid 256 KiB) …`.
  - The map's `windows of title memory and other 4 MiB allocations` falls. Most windows are no longer 4 MiB, so they move
    to "other private ≥1 MB". **Compare the sum.**
  - The picture: walls, interface, vertices of the first room and the boat. Frame time within ±5 %.

### R4. Probe, then in-place windows (no code; probe zero risk, INPLACE moderate–high)

**Run 1: `VICTORY_INPLACE_PROBE=1`** (diag). It logs `in place probe: …`:
- whether `OpenExistingHeapFromAddress1` works on this driver;
- whether the GPU reads the title's bytes;
- at 30 s and 150 s, `in place census, windows outside buffers: N of X MB` with
  `private, committed whole (a part can be opened): …`.

That last line says how much of the 2.3 GB of windows could go.

**If the private share is large**, do run 2 with `VICTORY_INPLACE=1`, short and in S.

- **Saves:** up to the private share of windows, ≤ ~2.3 GB of commit. RAM is unchanged or higher, because the pages get
  locked.
- **Watch:**
  - the `title memory in place: … windows … MB` line;
  - `refused by the host`;
  - the memory line's windows MB;
  - any `VirtualProtect`/guard failures, error 87;
  - the picture of the first room and the interface.
- Do not use `INPLACE=2` (title buffers) until 1 has passed.

### R5. Later and larger (code; high risk or high effort)

1. **Card copies without a full CPU side:**
   - Send changed ranges straight from title memory through the pooled upload scratch.
   - Rewrite `card_merge` to take the "old" bytes from a fetched card piece instead of `Card::staging`.
   - **Saves 0.66 GB (S) / 0.94 GB (X).** **Verify:** `host copies of title memory: … alive` minus windows falls by the
     card-copy MB; walls and water still right.
2. **Pipeline objects:**
   - Count alive host pipelines and measure the private growth per pipeline. The diag build has the `private bytes grew …`
     pattern for lists; add one for pipelines.
   - If the ~1.8 GB of non-Rust heap is mostly pipelines, let pipelines unused for minutes go and reload them
     **synchronously** from the mapped library (loads take ~0.3 ms). Never drop a draw for it.
3. **Title heaps committed on first touch:** 2.9/4.6 GB committed, ~0.9 GB in RAM.
   - Reserve, then commit in a vectored exception handler on first access.
   - Kernel reads (`NtReadVirtualMemory`), write-watch and in-place opening all need committed pages, and
     `XMemVirtualQuery` would report them reserved.
   - **Not recommended:** it changes what the title can observe.
4. **Heap slack:** a `HeapCompact(GetProcessHeap(), 0)` from the sweep when commit < 4 GB. Cheap, but the NT heap already
   decommits large free ranges. Expected tens to hundreds of MB. Log its return value first.

### Not recommended

| Change | Why not |
|---|---|
| `VICTORY_VRAM_IDLE_MS` back to 5000 | The #1080 flashes |
| `VICTORY_TEXTURE_ROOM_PERCENT` / `_BUDGET_MB` down | Textures wait |
| `VICTORY_CARD_BUFFERS=0` or `_MB` down | Frame time |
| `VICTORY_CARD_WINDOWS_MB`, FX #693, UP #2734 | Raise commit |
| FX #1082 | Not a memory fix |
| FX #606, #1007, #1068, #1066 | Lighting |

### Expected result (S)

| | Private | Peak private | Note |
|---|---|---|---|
| Today | 20.6 GB | 22.1 GB | |
| After R1 + R2 + R3 | ~19–19.5 GB | ~19.5–20 GB | |
| After R4, if windows are private | ~17 GB | | |
| After R5.1 | −0.7 GB more | | |

Together with R0, the commit-limit risk is gone in practice.

## 6. One-run verification recipe (diag exe, Series S, same route as `213438`)

Lines to compare, from the `213438` baseline values to the target:

| Line | Baseline (`213438`) | Target |
|---|---|---|
| `copystat: memory: N MB private (… left to commit)` | peak 22,082 / late 20,581; minimum left 500 MB | lower peak; higher minimum left |
| `memory map (…): … write-combined … MB` | 9.1–10.9 GB | R1/R2 lower it; it should track `host textures: … MB` + ~2.6 GB |
| `memory: … windows outside buffers N MB` | 2.3–2.8 GB | R3, R4 |
| `memory, more: … not mapped any more (estimate): N MB` | 0–447 MB | R2 |
| `memory of textures: … host copies the title fills: N alive M MB …, X let go Y MB and Z made again` | | "made again" must not jump; that is the flash/churn signal |
| `framelog: usual frame` and `fps` | | frame time ±5 % |

Also check the frames dumped by the auto run for faces, ground and walls.

## 7. Verified vs inferred

**[V] read from logs or code**
- All MB figures in §1, the memory-map kinds and groups, and the peaks.
- That private = `PagefileUsage` and that it equals the sum of the private kinds.
- The WC vs host-texture tracking, and the exact-size signatures.
- That sections are `SEC_RESERVE` and committed on map, never decommitted.
- Window use: copied, asked-span and unsized counts.
- The unmapped-placed estimate, the switch defaults, and which PRs are in the tree.

**[I] inferred**
- That the WC regions are WDDM's commit backing for the card's allocations. The data fit exactly; the driver's
  internals were not inspected.
- The split of the ~0.9 GB upload remainder.
- That the 32 MB WC and 32 MB non-WC chunks are the driver's sub-allocation.
- That the non-Rust ~1.8 GB of heap is mostly driver pipeline and list objects.
- The section commit of ~6.1 GiB on S and "more" on X, and that the 8 GiB host mapping is not ours.
- All savings estimates for R1–R5.

**Open:** whether the windows lie in private memory (R4's probe answers it), and the per-pipeline driver cost.
