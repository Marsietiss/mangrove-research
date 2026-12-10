# MEM-REDUCE-1: where the host RAM goes, what can cut it, and what zero copy does for it (2026-12-03)

Research sub-agent MEM-REDUCE for MAX. Read-only: no cargo, no game, no commit, no code edit. Kit not quoted.
No xcl code read or quoted (XCL-AUDIT-1.md read; the one XCL item below is second-hand, ideas only).

Labels: **[M]** read from a log of ours (run named), **[C]** read in code (file:line at `build-count-batch`
fd2a8142a unless named), **[E]** estimate (basis given), **[S]** stated by someone else (source named).
Sources used: notes graph (graphify query, memory/residency), code graph (graphify explain `window_mapped_for`,
`list::recycle`), anchors (`docs/anchors/VICTORY_FLAGS.md`), then grep. Exa not used (no web question here).

Runs read: cause-off `20261203-124021` (exe ce2d6f27a, 256 lists, unified_back 1, release log),
substrate `20261203-001312` (last run with the full `memory in brief` / `what holds it` lines), 73 runs of
12-01..12-03 with `memory in brief` lines (32 vs 256 lists pairs), count-road `20261203-060128`
(VICTORY_BLOCK_COUNT=1); older diagnostics census MEMORY-CUT.md (11-25, memory-map walk) and MAX-MEMORY-1.md (11-30).

## 0. Corrections to the brief (read first)

1. **Pressure thresholds.** Every release launcher sets `VICTORY_PRESSURE_PHYSICAL=1` (cause-off env.txt [M]), so
   `next_pressure_for` takes the physical branch (residency.rs:633-639 [C]): pressure ON at <=1,536 MB free (or
   <=4 GB commit), OFF at >=2,560 MB free (and >=6 GB commit). The 3 GB / 5 GB pair is the other branch (:640-644).
   So the target for leaving pressure is **2.5 GB free**; the user's target of 5 GB is double that.
2. **Host texture idle 1.5 s is live today.** `host_texture_idle_for` gives 1.5 s whenever physical free < 1 GB
   (residency.rs:660), which was true in every in-world window today (0.42-0.53 GB free, 124021 [M]).
3. **Pipeline workers are NOT parked** in main-launcher runs: that needs `VICTORY_PIPELINE_PRESSURE=1`
   (residency.rs:769-776, :823 [C]), set only in Play-mangrove-16gb.cmd.
4. **`buffer_mirror_span_mib` is not the windows.** It is card copies + card-side windows + BAR windows
   (shadow.rs:652-656 [C]), i.e. mostly VRAM (976 MB = the 979 MB of card copies). The biggest RAM item we own,
   the windows (2.8 GB), is **missing from the pressure warning line** (residency.rs:700-710).
5. **Ballast is zero.** `ballast_once` only acts with `VICTORY_SIMULATE_RAM_BALLAST_MB` (residency.rs:460-481),
   `VICTORY_VRAM_BALLAST_MB` only with its own variable (host.rs:1393); neither is in the run env [M].
6. **Commit is not the limit on this PC.** System commit 61.7-72.6 of 97.2 GB (124021, 001312 [M]); physical RAM is.
   Levers that only cut commit (card WC mirrors, untouched title commit, page file) do not move pressure here.
7. The `memclass` check group counts shader writes by memory class, and `VICTORY_BLOCK_COUNT` counts askings,
   faults and copies per reservation (count-road 060128 [M]): **neither counts committed or resident bytes.**

## 1. Inventory (Series S, in world, 256 lists, 12-03 builds)

Whole process at the load-in spot, 124021 10:45 [M]: **private 18.7 GB, working set 19.4 GB, PC free 0.45 GB**,
commit 61.7/97.2 GB, card's own 5.66 GB, shared with the card 4.6 GB. At the menu (10:40:36): private 8.5 GB,
working set 11.3 GB, free 6.4 GB. 001312 (00:16) [M]: private 19.9 GB, working set **10.0 GB** (peak 14.0):
the OS was trimming the game hard (13.9k page faults/s), so the working set swings with pressure.

| # | Part | Size | RAM or not | Lbl | Source | Missing counter |
|---|---|---|---|---|---|---|
| 1 | Title private heaps (XMemVirtualAlloc / XMemAlloc; the write-watched 1.3 GB `1e1d4db` and 1.2 GB `1e1d186` are committed at reserve, xmem.rs:476-484) | ~2.9 GB committed, ~0.9 GB resident | title-owned RAM, needed by contract | M (11-25) | MEMORY-CUT §1 | committed + resident per reservation in release logs |
| 2 | Title physical pages: page pool, 4 pagefile sections `SEC_RESERVE`, 4,679 MB, committed per page on first map, never decommitted (xmem.rs:1053-1069) | up to 4.7 GB system commit (not private) | title-owned; resident share unknown | M (stage 0, 12-03) + C | contributor note; xmem.rs | resident bytes of the sections |
| 2a | The 16 GB CPU view, 16 GB GPU view, 3.9 GB pool view and the 1.8 GB WC block `5eb1fc2` | placeholders; pages are views of row 2 | **no extra RAM or commit**: one page, one cost (MapViewOfFile3 of the same section offset, xmem.rs:2430-2445) | C | | WS may count an aliased page once per view (U_Lim, see C1) |
| 3 | Title textures with no host copy yet | 7,895 textures over 6,952 MB of title memory | inside rows 1-2, not extra | M 001312 | `memory of textures` | |
| 4 | **Windows** (copies of title memory outside buffers, single-sided, PC memory shared with the card) | **2,812 MB, 665 alive**, over 2,524 MB of title memory; 1,870 MB ever copied; 660 shown by slots | **RAM, ~85 % resident** (MEMORY-CUT §1: 2,088 committed, 1,792 in RAM) → ~2.4 GB | M | 001312 `memory in brief`, `what holds it`, `windows` | not in the pressure line |
| 5 | CPU sides of card copies (`Card::staging`, shared) | 898 MB | RAM | M | 001312 | |
| 5a | Card sides of title buffers (3,400+ copies, CARD_BUFFERS_MIN_KB=64) | 979 MB | VRAM | M | 124021 | |
| 6 | Title stock (prewarmed 64 KiB buffers) | 199-224 MB | RAM | M | 001312, 124021 | |
| 7 | List scratch 137 MB (41-80 spare), texture staging 59-79 MB, upload pools 12 MB, spare scratch 110 MB | ~0.35 GB | RAM | M | 001312, pressure line | |
| 7a | Send spares (hard-coded ≤768 MiB on PC memory, send.rs:122) | 0-768 MB | RAM | C | | fill not in release logs (`VICTORY_WINDOW_AUDIT`) |
| 8 | Shared "other" (DXGI non-local minus the named parts) | 1,181 MB | RAM | M | 001312 | `VICTORY_OTHER_COUNT=1` names it (only the 16 GB launcher sets it) |
| 9 | Our Rust heap | 2,260 MB (1.41 M blocks; >1 MiB 1,041 MB in 233; ≤1 MiB 743; ≤64 KiB 271; <4 KiB 206), incl. shader containers + translations ~0.37 GB | RAM | M | 001312; MAX-MEMORY-1 §3 | |
| 10 | Host lists: 1,341 made (+1,037 preludes); each list = 2 allocators + 2 lists (list.rs:276-279) | **1.9-4 GB private** | RAM share unknown | E | foxhound probe [S]: allocator+list ≈0.8 MB empty, +1.8 MB per 20k commands, kept over resets; our 32 vs 256 pairs [M]: +79..+144 lists ↔ +0.13..+0.53 GB private in 5 of 6 pairs (one −0.26) | allocator bytes per list |
| 11 | D3D12 runtime + driver heap beyond row 10 | ~1.8 GB (non-Rust process heap) | RAM (mostly) | M total, E split | MEMORY-CUT §1 | |
| 12 | Host texture copies 1,462 MB + targets/written 1,149 MB | 2.6 GB | **VRAM**; mirrored as WC private commit, ~10 % in RAM | M | 001312; MEMORY-CUT §2 (9.7 GB WC, 0.93 GB in RAM) | |
| 13 | Pipeline library file | ~1 GB mapped, 4,043 MB trimmed so far | file-backed, reclaimable | M | `memory, more` | |
| 14 | Audio memory for the title | 251 MB (S) | RAM | M (11-25) | MEMORY-CUT §1 | |
| 15 | Ballast (RAM and VRAM) | 0 | — | M (env) + C | residency.rs:460-481, host.rs:1393 | |
| 16 | DLSS / Streamline / driver | unknown RAM; 96 GB of address reservations, no commit | — | S | contributor note | |
| 17 | **Other programs on this PC** | **~13.9 GB at the menu** (31.6 − 6.4 free − 11.3 WS), ~11.8 GB in world (trimmed) | RAM | M (arithmetic, 124021) | MAX 14:4x closed Chrome/Steam: +1.5 GB | free RAM at menu per run |

Reading: our own RAM owners are the windows (~2.4 GB resident), the list allocators (estimate 1.9-4 GB private),
the Rust heap (2.3 GB), driver heap (~1.8 GB), shared other + CPU sides + stock + pools (~2.6 GB). Title RAM is
rows 1-2 and is the title's budget. Textures are VRAM. The single largest item on the PC is row 17.

## 2. Levers

GB = host RAM freed, bounded; VRAM/commit side effects named. Contract ids from `docs/contracts/zero-copy.md`.

| # | Lever | Where | RAM saved | Risk | Speed | Contract | Status |
|---|---|---|---|---|---|---|---|
| L1 | Fewer other programs during runs; no cargo while a game runs | tools\lock config (2 builds allowed while an EYE game is up) | **2-6 GB** | none for the emulator | none | n/a | no code |
| L2 | **Windows in CPU-mapped card memory** `VICTORY_WINDOWS_BAR_MB=3072` | shadow.rs:953-998 (`window_mapped_for`, called from `loose()` :11590) | **2.0-2.4 GB** (2.8 GB × ~85 % resident), +2.8 GB VRAM (card 5.7 → 8.5 of 15.2; refuses past 80 %, :984-987) | an unbisected tester report of T-poses / black textures with a set that included it (SCOUT-INTEL l.589); any CPU reader of a window would crawl (the census path already skips mapped windows, :8707) | one sample neutral on dev.20 (WORKBOARD l.909); capture: card 29 → 26 ms (doc :960-962) | same as windows today: single-sided copy written before submit; PB-18 status unchanged (windows_own=0 is pre-existing, not new) | exists, off; never run on our current line |
| L3 | **Preludes from a shared pool** `VICTORY_PRELUDE_POOL=1` + live `prelude_shared_alloc=1` | prelude_pool.rs:4-20, host.rs:2171-2190 | **0.5-1.5 GB** [E] (~1,000 preludes → ≤128 idle + in flight; foxhound: ~1,100 → ~190 alive) | low: allocator reuse only after the flight's fence (design in host.rs:2177-2185) | neutral to positive | host D3D12 allocator rule only; nothing title-visible | exists, off, never judged (no WORKBOARD row) |
| L4 | Window grid `VICTORY_WINDOW_KB=256` + `VICTORY_WINDOW_TAILS=1` | shadow.rs:11217-11270 | **0.6-0.9 GB** (2.81 GB alive vs 1.87 GB ever copied); saves VRAM instead if L2 is on | moderate: never run in our tree; one page may sit in two windows | more refresh work | copy path unchanged | exists, off |
| L5 | Idle host-list trim (lists idle > N s down to a floor) | list.rs:283-296, :329-351; launcher `VICTORY_LIST_POOL_BIG=1` (512 idle lists, SPARE_BIG 512 MiB host.rs:2944) | 0.3-1.0 GB [E] | re-creating lists costs (104 made a frame = 21 ms, list.rs:276-288): trim only the idle tail | neutral if the floor fits steady state | none | new switch (idea: cool_fox B5-1) |
| L6 | Send spare cap `VICTORY_SEND_SPARE_MB` | send.rs:119-125 (768 MiB hard-coded) | 0-0.7 GB (fill unmeasured) | low | buffer re-creation | none | new switch (idea: cool_fox B5-3) |
| L7 | No full CPU side for card copies (merge from fetched card bytes) | shadow.rs card merge (MEMORY-CUT R5.1) | 0.9 GB | high (merge rewrite) | fetches | LD merge rules; card side stays the snapshot | design only |
| L8 | The 1.8 GB WC block `5eb1fc2` as a GPU_UPLOAD heap at the title VA (BAR pool) | absent; contributor `barpool.rs:1-22`; our PLACE_GARLIC (placegarlic.rs, max/ringbook) covers only fresh committed WC, not this placeholder block (PLACE-GARLIC-2 "Not touched") | 0-1.5 GB of **title** RAM (+ its section commit) | PB-18 (card reads title-written memory live: unproven, as HOST_POOLS); pages "mapped twice within itself" (24,281, an upper bound) would diverge if mappings become no-ops; error-87 lock on its pages | contributor: "runs well", no CPU reader (rbarreads1) | **PB-18 (a)/(b)/(c) not met**; needs sign-off | absent |
| L9 | Texture host copies let go sooner / unmapped / LRU | residency.rs:654-682, resource.rs:2255-2262 | ≤0.1-0.3 GB (they are VRAM) | white flashes (MAX-MEMORY-1 P3) | re-makes | none | **not for RAM** |
| L10 | Drop shader containers/translations once made | Rust heap | ≤0.2-0.4 GB | late variants | none | none | low value |
| L11 | Page file / commit levers | — | 0 RAM | — | — | — | commit not binding here |

Double-mapped pages (brief item): confirmed by code that a page shown at two or three addresses costs RAM and
commit once (views of one section offset, xmem.rs:2430-2445). The 16 GB views are placeholders (reservation,
no commit). Nothing to dedup in memory; the open question is only whether the working-set figure counts an
aliased page once per view (U_Lim: count C1).

## 3. Zero copy and RAM

A removed copy frees RAM only if the copy is its own host allocation that goes away, and only to the extent
PB-18 lets it go: a title-written source still needs a flight-private snapshot (rule (a)), so a live home
replaces the per-range copy by a snapshot ring sized by bytes in flight, not by bytes mapped.

Lowers host RAM:
- **Windows → in-place or one home** (row 4): up to ~2.4 GB resident, minus the PB-18 snapshot ring. In-place
  heaps (`OpenExistingHeapFromAddress1`) lock the title's own pages (error 87 measured on the 5080,
  WORKBOARD 07:1x): no new bytes, but those pages can no longer be trimmed. L2 (BAR) gets the same RAM without
  any live read: the window stays a copy, only its home moves to VRAM.
- **CPU sides of card copies → one home per byte** (row 5): 0.9 GB, if the merge no longer needs "what the card
  had" on the PC (L7).
- **Title pool / block in VRAM** (BAR pool, L8): the only zero-copy step that cuts **title** RAM (≤1.5 GB);
  PB-18 unproven.
- **Upload ring as a host pool** (HOST_POOLS=1e8649f): the ring's windows/copies (~0.2 GB) go; PB-18 unproven
  (the contributor's own note says keep it off).
- Smaller send/scratch/staging pools once L0 DMA or card steps carry the bytes: ≤0.1-0.8 GB, only if the pool
  caps are lowered with them (L6).

Lowers copy time only (no RAM): re-reads of unchanged bytes (53 MB/frame, REFRESH-WHY), write watch and guard
work, the texture hash turn (TEX-GEN), L0 DMA into a card side that already exists, detiling on the card
(staging holds the same bytes), card copies of the GPU view `1e1d03e` (their card sides are VRAM; only their
CPU sides are RAM, inside row 5). Copies into VRAM (row 5a, textures) save VRAM and commit, not RAM.

So: **zero copy is not bound to lower RAM by itself.** It lowers RAM where it deletes the windows or the CPU
sides; everything else it does is copy time. L2 reaches most of the windows' RAM today without zero copy.

Shader rewrites: textures already stay BC (BCPack decodes to BC streams, victory-formats bcpack.rs:1-13; the
WC size signatures in MEMORY-CUT §2 are BC1/BC7 sizes) and host copies live in VRAM; texture staging is
60-80 MB. GPU detiling (contributor gpudetile.rs) moves CPU time, not bytes. Sampling the title's tiled memory
in place would delete the 2.6 GB of host textures from **VRAM**, not RAM. No shader rewrite found is a RAM lever.

## 4. Archive findings

| Source | Claim | In our tree | Measured | RAM it could save | Licence / provenance |
|---|---|---|---|---|---|
| fluxer `files/MEMORY-CUT.md:9-21` | WINDOW_KB=1024 + TAILS=1: process −0.9 GB (windows 3.5 → 2.8 GB), picture matched | yes, off (shadow.rs:11217-11270) | [S] one PC, 5060 Ti / 32 GB, Series X | 0.6-0.9 GB | config only |
| fluxer `files/MEMORY-CUT.md:25-100` + TEXLRU01.patch | texture LRU cap: 5.2 GB freed in 5 min, 0.2 GB re-made; 2 GB cap gained nothing (block fragmentation) | absent | [S] | ≤0.3 GB RAM (VRAM item) | chat patch, provenance unclear: ideas only |
| foxhound `README.md:282-285`, `:514`; `examples/list_memory.rs:1-11` | preludes from a shared pool: ~190 lists alive instead of ~1,100; allocator+list ≈0.8 MB, +1.8 MB per 20k commands, kept over resets | **yes, off** (prelude_pool.rs:19, host.rs:2171) | [S] 4070 SUPER probe | 0.5-1.5 GB [E] | foxhound repo GPL-3.0 (AUDIT-FOXHOUND): compatible, credit |
| foxhound `README.md:286-289` | view-record leak, ~3 GB per 20 min | not seen: 8,455 views kept, 8 MB (001312 [M]) | [S] | 0 here | — |
| wt-memory-source `barpool.rs:1-22`, `memory-at-the-source.md:94-100, 999-1022` | BAR_POOLS=5eb1fc2 runs well, no CPU readers; HOST_POOLS=1e8649f 35 → 25 ms; ring in card memory 814 ms | absent (PLACE_GARLIC partial) | [S] their runs | ≤1.5 GB title RAM | wt_native LICENSE GPL-3.0; contributor marks HOST_POOLS / POOL_CARD_REFRESH PB-18 unproven |
| wt-memory-source `gpudetile.rs:1-28`, `pooldetile.rs:1-10` | detile on the card | absent | [S] exact vs CPU (unit test) | 0 (CPU time) | GPL-3.0 |
| fluxer `memory-report-r4.txt:100-106, 1173-1222` | UNMAP_EXACT −1.9/−2.1 GB private (VRAM-led, 8 GB textures re-made); 4 switches −3.0 GB; WINDOW_KEEP_S=10/30 −0.5..−1.5 GB at 2-4× window re-makes; WINDOW_UNMAP −0.2 GB; WINDOWS_BAR "rejected on this card model" (:1466) | absent (all four) | [S] 4080 SUPER, Series X 4K | windows parts 0.2-1.5 GB; unmap part mostly VRAM | another fork's lineage: ideas only |
| victoryhope `2026-12-02-opengrip-era4...audit.md:34`; `02-Memory-VRAM-and-UVM-Laws.md:19` | windows pinned after unmap (989/1,050, 4,160 MB): UNMAP_RECLAIM + LOOSE_UNMAPPED_EVICT + BY_ADDR_DECOMMIT + RAM_IDLE_MS=10000: −5.0 GB private, −5.0 GB shared, 16 GB PC | absent; ours: 660 of 665 windows held by slots/lists (001312 [M]) so little to evict here | [S] second-hand (gta-lab corpus) | ≤0.5 GB here [E] | provenance unclear: ideas only |
| fluxer `amd-prison-memory-and-texture-reuse.txt:23` | zero pages kept implicit: 12 CPU mirrors 768 → 321 MiB commit | absent | [S] | commit mostly | ideas only |
| fluxer `REPORT-1-windows-in-pc-memory.md:48-53` | 1.4 GB windows in BAR: no frame change, VRAM 86 → 93 %; in-place windows +12-17 ms card | L2 exists | [S] 4080 | (supports L2) | data |
| MAX-MEMORY-1.md:143 ([Vice-Tay #278](https://github.com/TaynanGT/Vice-Tay/pull/278)); WORKBOARD l.2067 (lxcky77, private) | WINDOWS_BAR: RAM −5.8 GB, free 0.7 → 3.6 GB, same fps (4070 Ti S, 32 GB); 4-6 GB → −5 GB shared RAM (4090) | L2 exists | [S] | supports 2-2.4 GB here | data; lxcky77 item not to publish |
| victoryhope `port-blueprints-batch5-coolfox-lowmem.md:13-20` | cool_fox: allocators ~9 GB, windows ~7 GB, staging ~4 GB of a 40 GB wall; list idle trim, window/staging idle ms, send-spare cap | partly (list pool, send spare hard-coded, WINDOW_IDLE_S declared perf.rs:1723) | [S] | L5/L6 | cool_fox lineage: verify licence before taking code; ideas only here |
| fluxer `Memory_Findings_-_Linux.md:80, 137` | staging held 1.5-1.9 GB fixed; 4 KiB small-texture placement −0.2-0.4 GB (guess) | ours staging 60-80 MB | [S] | 0 here | ideas only |
| XCL #3695 (via victoryhope `...opengrip-era4...audit.md:13`) | coherent window sized by peak live heaps: −0.3-1.5 GB resident | other architecture | [S] | n/a | post-relicense only, refresh first; ideas only |
| discord `whiplash-startup-memory.md:1-3` | Series S asks 1.3 GB less startup heap, 2.3 GB less streaming than X | already S | [S] | already applied | data |

handoff-zips, archive\2026-11-30-root, build-friend-handoff\friend notes and scout-applied: the memory items
there are the LOWRAM-* / MEMORY-CUT notes already folded in above (the friend copies are byte-identical); no
zip was opened (the listed names hold saves, tools and rendering handoffs, nothing memory-specific).

## 5. Ranked shortlist (GB per unit of risk)

1. **L1 other programs / no cargo during runs**: 2-6 GB, zero emulator risk. Alone it can end pressure.
2. **L2 WINDOWS_BAR_MB=3072**: 2.0-2.4 GB, exists, contract-neutral. Needs C4 first, then one run.
3. **L3 PRELUDE_POOL=1 + prelude_shared_alloc=1**: 0.5-1.5 GB [E], exists, low risk. Needs C3 to size it.
4. **L4 WINDOW_KB=256 + TAILS=1**: 0.6-0.9 GB (VRAM instead if L2 is on), exists, untested here.
5. **L5 + L6 idle list trim and send-spare cap**: 0.3-1.7 GB together [E], new small switches.
6. L7 (0.9 GB, big rewrite) and L8 (≤1.5 GB title RAM, PB-18 sign-off) after the counts.
7. Not for RAM: L9 textures, L10 pipelines, L11 page file, any shader rewrite.

Pressure on this PC: in world we sit at 0.45 GB free. Leaving pressure needs ≥2.5 GB free: L2 alone (+2.0-2.4)
is borderline; **L2 + L3 clear it**. The user's 5 GB needs about +4.5 GB: **L1 + L2**, or L2 + L3 + L4/L5/L6
together (3.4-5.5 GB). Caveat: while the OS trims the game (001312: WS 10 GB of 19.9 GB private), freed bytes
first show as fewer soft faults and a fuller working set; free RAM rises by less than the cut until trimming stops.

## 6. Proposed counts (count only, off by default, no behaviour change)

- **C1** In the `memory limits` line (host.rs, the 5 s memory line): `PrivateWorkingSetSize` and
  `SharedCommitUsage` (PROCESS_MEMORY_COUNTERS_EX2) and the PC's standby/modified pages. Answers whether the
  working set double-counts aliased section pages and how much is title section memory. One field each.
- **C2** One census run on a diagnostics build: `VICTORY_MEMORY_MAP=1` (copystat.rs:526-534, QueryWorkingSetEx
  walk) + `VICTORY_OTHER_COUNT=1` + `VICTORY_WINDOW_AUDIT=1`, at the load-in spot; extend the walk to count
  section pages once per (section, offset) with their resident bytes, and title private memory per reservation
  (committed / resident). **Name the log targets in my-settings** (copystat, othercount, host), or the launcher
  whitelist filters them out (WORKBOARD 07:0x).
- **C3** Host lists: alive by kind (title-side host lists, idle pool, preludes owned / pooled, thin, card steps),
  idle pool length, and the private + write-combined delta when the idle pool is dropped once (foxhound's
  list_memory method as the model). Sizes L3/L5.
- **C4** Before L2: CPU reads of window memory per frame (must be 0), windows' resident share, card headroom;
  then one run WINDOWS_BAR_MB=3072 against an OFF control in the same memory mode (bench refuses mixed modes),
  reading the shared `windows N MB`, PC free, card %, ms at matched draws, and the user's eye for T-poses.
- **C5** Before L8: for `5eb1fc2`, VA pairs that show the same page at the same time and whether the title reads
  through one what it wrote through the other; its pages' resident bytes.
- **C6** Every run: PC free RAM at the menu and processes over 500 MB, so arms are compared at the same
  starting RAM (today's windows were all in pressure mode from before the window).
