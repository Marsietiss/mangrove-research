# ARCH3-1 brief (MAX, 2026-12-06). no PR/issue comment, no shared docs.

You are ARCH3-1 (role: architecture and difficult implementation).
W = W

Read first, in order: `W\notes\process\RESTART-0830-COMMON.md` (binding rules: cargo only through tools\lock, tests through
tools\check.py, no game launch (MAX runs games), no sub-agents, notes location, sources to use), `W\CLAUDE.md` (contracts base;
H_Lim / I_Lim / U_Lim labels: default I_Lim / U_Lim), `W\AGENTS.md`, `W\CONDUCTOR.md` (design-refute-build loop; reachability and
vacuous-zero rules; last section "Cheapest valid route"), `W\STATE.md`, then in `W\notes\current\`: ARCH-PARKED-1.md (last section),
ARCH1-LEASE-COST-1.md (measured cost of lease protection: VirtualProtect + TLB shootdowns + store stalls; the ARCH1_HOT answer),
UMA-POSITIVE-2.md (route table per memory population, in progress by another Fable), ARCH2-V2-1.md if present,
PB23-TITLE-SYNC-1.md and RING-PUTBACK-1.md (what went wrong with snapshots and stale put-backs on the ring), and `W\docs\contracts`
(CP, GX, LD, MEM, WT; especially CP-A2, CP-A25, LD-A1, MEM-A26, GX-A10/A12/A20-A25).

## The user's idea (2026-12-06, verbatim; "fable on this")
"ARCH-3 would be a fundamentally different approach to memory safety, rather than another optimization of ARCH-1's protection
machinery. ARCH-1 protects memory from modification while the GPU consumes it. What if, instead of preventing the CPU from
writing, we gave the CPU somewhere else to write when a genuine ownership conflict occurs? That's essentially fence-aware physical
backing versioning. ARCH-1 — Lock the warehouse. ARCH-3 — Redirect the warehouse. This is related to resource renaming,
copy-on-write and multiversion concurrency. Graphics APIs already use resource renaming and fence-managed ring buffers to prevent
CPU updates from interfering with outstanding GPU work. Mangrove's challenge would be implementing something similar transparently
beneath the title's existing memory model.

Potential routes:
| Memory behaviour | Handling |
|---|---|
| No outstanding GPU readers | Direct writes, no intervention |
| CPU and GPU access disjoint ranges | Concurrent access where supported |
| Proven full overwrite or discard | Allocate fresh backing |
| Conflicting partial overwrite | Preserve required bytes or wait |
| Cold, read-only memory | ARCH1_HOT |
| Unprofitable or ambiguous cases | Conventional copy |

The difficult part: You cannot blindly version memory at submission time. The Xbox contract may allow certain writes after
submission but before GPU consumption. Freezing an earlier version could therefore produce incorrect results. Other challenges:
every CPU alias must continue referring to the correct physical backing; previously submitted GPU commands must retain their
intended resource identity; partial writes may require copying untouched bytes; remapping could introduce the very TLB shootdown
costs you're trying to eliminate; GPU-written memory requires additional coherence handling. D3D12 supports changing physical
mappings beneath reserved GPU resources, but those changes themselves require synchronization with outstanding GPU accesses.

Worth investigating, particularly for frequently rewritten dynamic buffers where Mangrove can establish an explicit discard or
ownership-transfer boundary. I'd start with a small hardware feasibility experiment, not a universal replacement memory
architecture. Establish whether backing rotation can outperform both lease enforcement and bulk copying under late submission.
ARCH-1 prevents ownership conflicts. ARCH-2 tracks modifications. ARCH-3 could potentially eliminate certain ownership conflicts
through versioned backing."

Design principle (user, same day): every memory operation takes the cheapest semantically valid route; success is ms/frame,
never MB avoided.

## Your job, in this order. Hand back after STAGE 1 + 2 (do not wait for 3).

### STAGE 1: contract and prior art (paper; label every statement KIT / MEASURED / CODE / EXA / GUESS)
a. Contract question first (kit GDKX 10.0.26100.9661 via the graphify-kit MCP; `W\docs\contracts`): what does the console
   guarantee about title writes to memory a submitted command list reads, between submission and GPU consumption (CP-A25 and
   neighbours)? Which version must the card see: bytes at record time, at submit time, at execution time, or "any, the title must
   not race"? Where is the kit SILENT? This decides which of the user's routes are semantically valid at all; say it per route.
   Does the title's API give explicit discard / ownership-transfer boundaries we can observe (map-discard style flags, ring
   allocators with fence-gated reuse, XMem / placed-resource patterns, the per-frame dynamic buffer allocators in our logs)?
b. Prior art (Exa, key file %USERPROFILE%\.exa-key, search words only; `W\ref\api-docs` DirectX-Specs: reserved resources,
   UpdateTileMappings and its synchronization rule, heaps opened over CPU sections, D3D11 driver-side buffer renaming on
   MAP_WRITE_DISCARD, Vulkan sparse binding; Windows: CreateFileMapping2 / MapViewOfFile3 with placeholders
   (MEM_REPLACE_PLACEHOLDER, MEM_PRESERVE_PLACEHOLDER), AWE; whether swapping a view under a fixed virtual address triggers TLB
   shootdown IPIs like VirtualProtect does, and at what granularity). What other emulators do for the same problem.
c. What in our tree is already a form of this (heap twin, L0 ring, sections under ARCH-1, UNIFIED_BACK, extra-buffer aliasing):
   graphify-code first.

### STAGE 2: the small hardware feasibility experiment (the user's explicit first step)
A standalone micro-benchmark, NOT wired into the emulator's memory path: a new example / bin in the worktree (your call where)
that on this PC (Ryzen 9 9950X3D 32 threads, RTX 5080, Windows 11) measures per operation and per frame-equivalent, with N other
threads of the process busy (the shootdown cost depends on how many cores run the process: 1, 8, 16, 32 busy threads), for region
sizes 64 KiB, 1 MiB, 16 MiB, 256 MiB:
1. VirtualProtect RW->RO->RW flip (the ARCH-1 lease cost; reference measured in-game: 7 -> 21 us per call),
2. backing rotation at a fixed CPU virtual address: unmap + map a different section view into a placeholder (MapViewOfFile3 /
   UnmapViewOfFile2), with and without the old backing still mapped elsewhere for the "GPU",
3. first-touch cost of the fresh backing (soft faults per page, zeroing) versus a pre-faulted pool of rotating backings,
4. plain memcpy of the same bytes (the conventional copy; and a non-temporal copy into write-combined memory if a mapped upload
   heap is cheap to get),
5. the D3D12 side on the real card: can a buffer the card reads be created over / follow a rotated backing without a copy?
   Candidates: OpenExistingHeapFromAddress / OpenExistingHeapFromFileMapping (what our ARCH-1 import already uses: read our code);
   a reserved resource with UpdateTileMappings to a different heap per rotation (cost per call, and the rule about outstanding GPU
   access); placed resources over N pre-imported heaps chosen per submission (no remap on the GPU side at all: the command binds
   version k's resource). Measure what a small D3D12 test can; where a path cannot be built in the experiment, say so (I_Lim) and
   what it needs.
Output: ONE table, us per operation and ms per frame-equivalent at the populations' real sizes and rates from today's logs (FAST
copies ~33-36 MB/frame in ~8 ms; ARCH-1 candidates ~9-10 MiB/frame; 350 to 36.8k lookups/frame; run folders
`W\rel045-dev2-check\cause-b1-rev\bvh-runs\20261206-082826*`, `*074657*`, `*075255*`), and the break-even: for which buffer sizes
and rewrite rates rotation beats (a) lease flips and (b) bulk copy, if any. A negative result is a valid result: park the
implementation with numbers, never the concept.
Build and run it yourself through tools\lock (kind build / test; it launches no game and touches no rig file). Each measurement
needs a control that must differ (a deliberately expensive variant), so a flat table cannot be a broken timer.

### STAGE 3: only if stage 2 shows a break-even worth having
The design for ONE population (the user's suggestion: frequently rewritten dynamic buffers with an explicit discard /
ownership-transfer boundary) as a contract map (rule id -> what the design does -> kept / SILENT / unproven + its must-fail
test): the alias problem (every CPU alias of the physical page must follow the rotation: how our section mapping does or does not
allow that), resource identity for already-submitted lists, partial-overwrite handling, GPU-written memory, and the observer
that proves the title never sees stale or lost bytes. It goes to independent refute before any build; you do not build stage 3.

## Where and with whom
Worktree `W\build-arch3`, branch `max/arch3` (from local `integration` 36ed40990). Coordinate, do not duplicate: UMA-POSITIVE-2
owns the route table and ARCH-1 engagement, ARCH2-V2-1 owns change tracking, ARCH1_HOT is under review (ARCH1-HOT-REVIEW-1).
Your result becomes one more candidate route in UMA-POSITIVE-2's table: write your break-even in a form it can paste.
Note: `W\notes\current\ARCH3-1.md` (verdict and table at the top). One line appended to `W\WORKBOARD.md` at hand-back, starting
`- HH:MM ARCH3-1:`. Final reply (short): the contract answer per route, the measured table, break-even or negative verdict with
its label, commit of the experiment, what is not verified.
A predecessor on another account died on its limit seconds after starting: check the worktree and the note for anything it left
and continue from it; otherwise start.
