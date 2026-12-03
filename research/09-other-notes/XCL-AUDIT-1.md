# XCL-AUDIT-1: full read-only audit of github.com/xcl-dev/xcl (2026-12-03)

Research sub-agent handback. Read-only. Nothing from the repository was executed, built or run.
No repository code is reproduced in this note (mechanisms in prose, citations to file:line or commit).

## Method, isolation, sources

- Clone: NEW EMPTY isolated dir `ref/xcl-audit-20261203/repo` (git clone of xcl-dev/xcl main, HEAD
  078358a0). Size 48,888,583 B (46.6 MB). No scripts were written into it; inspection used read-only
  git, Read, Grep and PowerShell Get-Content only. No Python was run against it. No interpreter or
  build tool was run from inside it.
- Our local clones `xcl` and `xcl-next` were NOT modified (read-only git show / log / ls-tree /
  cat-file / remote only). Their working trees are already emptied (whole tree staged-deleted) but
  git objects are intact; that predates this audit.
- Disk: C: free 21.76 GB before cloning, ~21.71 GB after (above the 20 GB floor). Nothing pruned.
- Sources used, per the standing rule: graphify-notes (topic search; found prior XCL coverage at
  SCOUT-INTEL.md:2561 and the zero-copy contract nodes). GitHub REST API (repo metadata for
  xcl-dev/xcl, ivall/xcl, Marsietiss/xcl-frontier; releases). git (history, commit overlap, license
  text and history, relicense diff). Read/Grep on the clone and on our `build-count-batch` worktree
  for the already-have comparison.
  - graphify-code NOT used: I grepped the current `build-count-batch` worktree directly for exact
    current line numbers; the code graph is a batch11 snapshot and would be stale for this comparison.
  - graphify-kit NOT used: this is an audit of an external repo's own code and docs, not a
    console-guarantee claim; our PB contracts (docs/contracts/zero-copy.md) already carry the kit cites.
  - Exa NOT used: primary sources (GitHub API, the repo itself, our local clones) answer identity,
    provenance and architecture directly; no external write-up was needed.
- The repository ships agent-instruction files (CLAUDE.md, AGENTS.md, TESTING.md, CONTRIBUTING.md).
  They were treated as UNTRUSTED DATA for this audit, not as instructions. None of their build/test/
  smoke/PR procedures were followed.

Citations below are relative to the clone root (`ref/xcl-audit-20261203/repo`) for their code, and
W-relative for ours. Commit SHAs are short forms in xcl-dev/xcl history.

## 1. Identity and provenance

What it is. XCL is an Xbox Series X|S (GDK, "Scarlett") to Windows compatibility layer in the spirit
of Wine/Proton: no CPU emulation, the title's x64 code runs natively, XCL supplies its own
implementations of the console system libraries (kernelx, XGameRuntime, d3d12_xs / D3D12.X, XAudio2
with XMA2, GameInput), and recompiled RDNA2 GPU code becomes PC shaders (README.md:26-31;
docs/specs/2026-11-20-xcl-design.md:7-12). It is an independent project, not affiliated with the
trademark owners (README.md:607-609). It is a SISTER project to VIctory (same problem, different
implementation), NOT a fork of VIctory.

License (explicit finding). Current main is GPL-3.0-or-later:
- LICENSE:1-2 is the GNU GPL Version 3 (29 June 2007) text.
- Cargo.toml:8 `license = "GPL-3.0-or-later"`; README.md:8 badge and :602; CONTRIBUTING.md
  "Licence and provenance" states XCL is GPL-3.0-or-later and forbids GPL-2.0-only dependencies.
- GitHub API reports license gpl-3.0.

License history (this matters for our snapshots):
- Initial commit 8fa7fa0f (2026-11-20) LICENSE is GPL Version 2 (June 1991). The design doc records
  the choice: "GPL-2.0-only (since 2026-11-20, the user's decision; previously LGPL-3.0-or-later).
  Reason: use of AnyPS5 code (GPL-2.0-only)" (docs/specs/2026-11-20-xcl-design.md:448-452;
  HANDOFF.md:23 records the user agreeing to GPL-2.0-only).
- Relicense to GPL-3.0-or-later: commits 06f90c19 / d1be8103 (2026-11-27, author ivall, PR #3002).
  The commit message says the move is "so that code can move between XCL and GPL-3.0 projects
  (VIctory and its forks) in both directions", asserts "No code change", rewords two AnyPS5 comments
  in recomp/emit.rs that said "ported 2026-11-20" to "reference only; no code taken", and updates the
  VIctory and FFmpeg port headers. The diff touches LICENSE, Cargo.toml, README, CONTRIBUTING,
  AGENTS, SECURITY, THIRD_PARTY and 4 code-file headers (emit.rs, bcpack/victory.rs, xma2/mod.rs,
  xma2/tables.rs), consistent with a docs+header relicense.

What GPL-3.0-or-later permits: copyleft use, modification and redistribution under the same license,
source availability; it is compatible with our GPL-3.0 line. BUT our standing user rule "GPL-3.0
only; never XCL code" (PROJECT.md:141; AGENTS.md) is a policy independent of license compatibility,
so compatibility does not lift the never-copy rule.

Provenance flags (honest, classified):
- BCPack was ported FROM VIctory's victory-formats (THIRD_PARTY.md:13). The port landed 8cad5179
  (2026-11-23) and 8add9a32 (2026-11-24, "BCPack provenance"), i.e. DURING the GPL-2.0-only era,
  before the 11-27 relicense. GPL-3.0-derived code in a GPL-2.0-only tree is a license-incompatible
  window in THEIR history. The relicense message acknowledges "headers of the VIctory ... ports no
  longer name GPL-2.0-only". This is their provenance issue; for us it means code from that era has
  unclear licensing, and the bcpack file is derived from our own upstream anyway (circular to take back).
- AnyPS5 (GPL-2.0-only) was originally "port of the logic with an origin annotation"
  (design doc:438). The relicense asserts reference-only and rewords the two "ported" comments
  (verified in the d1be8103 emit.rs diff). Whether AnyPS5-derived expression was ever present and
  removed, or always reference-only, cannot be established from the repo: U_Lim. Source comments
  cite AnyPS5 issue numbers as hardware-behaviour facts (e.g. recomp/emit.rs:2552, :3587;
  dxil/lower_mem.rs:1347), consistent with reference use, but the earlier "ported" wording is a
  documented ambiguity.
- No CLA or contributor-consent mechanism is present (grep of the .md docs found none). There are
  209 contributors. A maintainer-only relicense of a multi-contributor GPL-2.0-only project to
  GPL-3.0-or-later without a visible consent process leaves the rights from all copyright holders
  unestablished: U_Lim. Not an accusation, a gap in the evidence.
- Other third party (THIRD_PARTY.md): FFmpeg XMA1/XMA2 port LGPL-2.1+ annotated (:10, compatible);
  AMD machine-readable ISA MIT generated tables (:11); AMD addrlib MIT swizzle tables (:12); LLVM
  Apache-2.0-with-LLVM-exception test vectors (:14); WinDurango LGPL-3.0 reference only, no code
  (:15); libHttpClient MIT specification (:16); system XGameRuntime interoperability, not distributed
  (:17); DXC and opus.dll loaded from the user's system, not distributed (:20-21).
- No console SDK headers/binaries/keys, no game data, no DRM circumvention (README.md:31;
  .gitignore excludes *.rpf/*.xvc/*.exe/*.dll/*.dmp/MicrosoftGame.config etc.; CONTRIBUTING.md
  "Licence and provenance"; SECURITY.md).

Activity. Created 2026-11-20T20:03Z, pushed 2026-12-02T23:38Z. 2759 commits on main, 209
contributors (top: bmjask 462, ivall 407, theaustinayers 378, Ray 245, Prime1997 124, Kalmarv 109,
throny 93), 183 commits since 2026-11-30. 9051 stars, 1237 forks, 1811 open issues. ZERO releases,
ZERO tags. Branches include main, amd-dev, nvidia-dev, uma-dev, shader-prep, perf/*, capy/*,
review/*, testing-feed, discord-mirror-state. Governance: CONTRIBUTING/AGENTS/TESTING require
frontier-model-only PRs, ~400-line single-purpose PRs, a smoke regression gate (at least 80% of
main's frames, at most 125% of peak commit), a merge-check queue (#3041), duplicate tracker (#1607),
roadmap (#1833), and AI-use disclosure. SECURITY.md: only main supported, no releases, private
Discord reporting, explicit "not a sandbox".

Fork relationship (the brief's key question, established):
- GitHub API GET /repos/ivall/xcl resolves to full_name `xcl-dev/xcl` (fork=False, no parent, no
  source). GitHub redirects renamed/transferred repos, so ivall/xcl and xcl-dev/xcl are the SAME
  repository id: the project was TRANSFERRED/RENAMED from the user account ivall to the org xcl-dev.
  It is not a separate fork and not unrelated.
- Our local `xcl` and `xcl-next`: origin = ivall/xcl (now xcl-dev/xcl), frontier =
  Marsietiss/xcl-frontier. The frontier repo now returns API 404 (deleted or made private); its
  GitHub fork-parent is no longer retrievable.
- Local main = frontier line b256f31 (2026-11-24, "Merge branch 'recomp-audit' into xcl-frontier"),
  which does NOT exist in upstream. Of the last 400 local-main commits, 302 exist in xcl-dev/xcl;
  the newest shared is 4017f8ff (2026-11-23, PR #289). So the frontier line forked from upstream
  around 11-23 and added ~98 of its own commits (recompiler audit work).
- Local origin/main = 08294413 (2026-11-25) DOES exist upstream (a pre-relicense upstream snapshot).
- Upstream main has advanced to 078358a0 (2026-12-02), post-relicense.
- Conclusion: xcl-dev/xcl is the SAME PROJECT as our local origin, renamed/transferred to the org.
  Our local clones hold (i) a pre-relicense upstream snapshot (origin/main, 11-25, GPL-2.0-only era)
  and (ii) a diverged frontier fork line (main, b256f31, 11-24, GPL-2.0-only era). xcl-next is a
  second clone of the same snapshot (same remotes, same HEAD). The frontier remote is gone. Our
  local snapshots are therefore GPL-2.0-only era; current upstream is GPL-3.0-or-later.

## 2. Architecture

Process and workspace. A single process xcl.exe (launcher + PE loader + all HLE modules as static
libraries); the game is mapped into it and run natively (design doc:100-115). Cargo workspace
members: crates/xcl (runtime + CLI), tests/testtitle and tests/testgamedll (their own synthetic
console title for end-to-end tests) (Cargo.toml:3). This is ONE big crate, versus our multi-crate
split (victory-gpu / -hle / -shader / -formats / -loader / -pe / -pipeline).

Module layout (crates/xcl/src):
- Root: cli, config, disasm, eh (exception handling / VEH), hooks (retour inline hooks), host, insn
  (console-only instruction decode), inspect, launcher, lib, loader (PE), log, main, manifest,
  modules, pe, preflight, ram_budget, report, resolver (import policy), rpf, rpf_probe, shaders,
  source_hash, stall, state, stubs, tls, util, vfs, vfs_hooks.
- gpu/: adapter, agility, bvh, desc, dxbc, effects, fence, pack, rdna2 (decoder), rdna2_spec
  (generated, 752 KB), rdna2_xbox, shader, texture, tiling, tiling_tables, uma (unified memory),
  xbox (container format); gpu/dxil/ (direct RDNA2 to DXIL backend: bitstream, module, shader,
  container, validate, ssa, lanes, lower*, mask_exchange, opt, split); gpu/recomp/ (HLSL backend:
  emit 410 KB, lower 256 KB, dxc, pso, runner, partition, lane_masks, x64_masks, upper_lanes,
  mesh_wave, tests 783 KB).
- hle/: acphal, api_cost, bink, d3d12_layout, dstorage, dxcompiler, gameinput, kbm, kernelx (278 KB),
  mfplat, netoff, opus, playstation, user, xaudio2, xg; hle/bcpack/ (VIctory port), hle/d3d12x/ (the
  graphics runtime: device_x, real 799 KB, list_x 628 KB, console_list, bind 522 KB, present, frame,
  fence_x, queue_submit, sparse 644 KB, vram 354 KB, console_heap, alloc_pool, placements,
  texture_upload, title_textures 377 KB, pso_async 615 KB, watch, cpu_writes, guard, late_release,
  uma_driver, ...), hle/kernelx/ (lazy, placeholders), hle/xgameruntime/, hle/xma2/ (FFmpeg port).
- shaders/: milestone, pipeline_library, pso_corpus, warm_*; bin/bench_compare.

Execution model. Own PE loader (approach B, design doc:85-91): map the image, relocations, resolve
regular and delay-load imports through a data-driven resolver (aliases + ordinal/stub database
crates/xcl/data/stubdb.toml), automatic logging stubs for missing functions. Inline hooks via the
retour crate (hooks.rs:1-30) catch calls that do not go through the import table (CRT file APIs,
exception machinery, network, image visibility). A vectored exception handler emulates console-only
CPU instructions (insn.rs + eh.rs) and drives lazy commit (kernelx/lazy.rs). Static TLS via a
generated "TLS carrier" DLL; the launcher runs the game in a child xcl.exe process (design
doc:483-487).

Subsystem map against ours, and where designs genuinely differ:
- HLE: their hle/kernelx, xgameruntime, gameinput, xaudio2, xma2, acphal, bink, opus, netoff, vfs,
  dstorage, xg versus our victory-hle modules + victory-loader/-pe. Same approach (own
  implementations plus host pass-through). Difference: they forward unimplemented XGameRuntime to
  the system xgameruntime.dll (THIRD_PARTY.md:17); we HLE more of it offline.
- GPU command translation: their hle/d3d12x (console D3D12.X device/list/queue to PC D3D12) versus
  our victory-gpu (draw, list, descriptor, queue, fence, throttle, shadow, host, land, watch, xmem).
  Genuine difference: they keep console GPU addresses equal to host UMA-window addresses and the
  shader computes the window index (uma.rs:6-11); we translate GPU VA per-resource/per-heap at bind
  time. They own the UMA allocation; we import the title's sections.
- Shader translation: their gpu/recomp (RDNA2 to HLSL to DXC to DXIL) plus gpu/dxil (direct RDNA2 to
  DXIL, no HLSL/DXC), with HLSL fallback (README.md:225-228; docs/specs/2026-11-24-direct-dxil.md).
  Our victory-shader already emits DXIL directly via our own bitcode writer
  (build-count-batch/crates/victory-shader/src/emit/bitcode.rs, container.rs, validator.rs); DXC is
  only a differential-test oracle (emit/diff_tests.rs:5-6). Wave64 on wave32 hosts: both split a
  console wave into two host wave32s exchanging through LDS/groupshared (their
  docs/wave64-on-wave32.md, HANDOFF.md:1669-1699; our emit/lower.rs:348, emit/paired.rs,
  emit/bitcode/opt.rs:51).
- Memory: their gpu/uma + hle/d3d12x/{sparse,vram,alloc_pool,placements,console_heap,uma_driver} +
  hle/kernelx/{lazy,placeholders} versus our victory-gpu/{xmem,memory,pool,inplace,shared,watch,
  shadow,host,land,lazy}. Section 3 details the comparison.
- Presentation: their hle/d3d12x/{present,frame} (PresentX to DXGI flip, frame-event clock,
  XCL_FRAME_INTERVAL_US cap override README.md:347-350) versus our victory-gpu/{frame,dxgi,host/pace,
  streamline}.

Genuine design differences (summary): single crate vs our multi-crate; UMA window aperture with
shader-side window indexing vs our per-resource GPU VA translation; they own the backing allocation
(can recreate it as a driver heap) while we import the title's sections; dual shader backend (HLSL+
DXC fallback and direct DXIL) vs our direct DXIL; lazy COMMIT of physical pages (theirs) vs lazy
LANDING of GPU writes (ours); hash-based 64-byte chunk copy-up (theirs) vs byte-compare refresh (ours).

## 3. Memory and placement, against our PB-1..22

Their model (current main):
- UMA aperture (uma.rs:1-15, 27-47): base aligned to aperture size, 4 windows by default, growable
  to 8 or 16 (XCL_HEAP_WINDOWS=1 + XCL_UMA_WINDOWS). Each window < 4 GiB; MAX_SIZE = 4095 MiB
  (exactly 4 GiB is rejected by OpenExistingHeapFromAddress). Shaders compute window index from
  (address >> 32) - (base >> 32) and offset from the low 32 bits; allocations never straddle windows.
  WindowKind: Committed (coherent system RAM, VirtualAlloc MEM_COMMIT|MEM_WRITE_WATCH, opened with
  ID3D12Device3::OpenExistingHeapFromAddress), Sparse (reserved only; on the GPU a 4 GiB reserved
  buffer whose 64 KiB tiles map onto video-memory pool heaps as pages commit), View (PAGE_NOACCESS
  reservation, GPU-only views of the title's CPU memory through a tiled buffer). A 16-window layout
  gives 6 view windows (24 GiB), 3 sparse (12 GiB), 7 coherent (uma.rs:37-67).
- Coherent heap opening and fallback: OpenExistingHeapFromAddress needs a fully committed
  VirtualAlloc allocation, <= 4095 MiB (uma.rs:13-15; HANDOFF.md:142). If the GPU cannot open the
  window, set_shadowed marks it: the GPU holds copies, and GPU writes reach the CPU only after a
  readback (uma.rs:543-557). uma_driver.rs:1-24 recreates a window as a driver CUSTOM L0 heap
  (default on NVIDIA outside Wine), with D3D12_HEAP_FLAG_ALLOW_WRITE_WATCH so write tracking
  survives; a "mixed" mode uses GPU_UPLOAD segments (BAR memory, stays in video memory up to 2 GiB
  on NVIDIA, not write-watched because write-combined pages refuse the watch trap's read-only
  protection) plus CUSTOM write-back L0 heaps via UpdateTileMappings.
- Sparse copy-up (sparse.rs:8058 before_execute, :4553 upload_dirty, :2947 changed_chunks): before
  each ExecuteCommandLists, write-watch dirty pages are uploaded to the GPU tiles, but only the
  64-byte chunks whose hash differs from the last-sent hash (FxHash u64, sparse.rs:73, 2947-2957),
  so GPU writes on the same page are not overwritten; the title queue waits for the copy
  (native_queue_wait, sparse.rs:8042; HANDOFF.md:1617-1619). Change detection is hash-based, hence
  probabilistic (a collision skips a copy-up).
- Sparse copy-back and declared writes (list_x.rs:911-937): sparse_writes are ranges written by
  memory ops (Write32/64, Fill, CopyMemoryToMemoryX, timestamps) copied back after execution
  (sparse.rs:5174 readback_after_execute, :5274 settle_readbacks, :5291 settle_readbacks_within);
  sparse_imm are bottom-of-pipe immediates whose value XCL knows, applied without a copy-back;
  write64_signals create per-address GPU fences for cross-queue Wait64BitValueX; cpu_writes are
  bottom-of-pipe writes into memory the GPU does not see, done by the CPU after the queue finishes
  (cpu_writes.rs). Note: the old HANDOFF.md:1620 line "GPU writes are not copied back" is historical
  (11-22/23); the current code has declared sparse readback.
- Texture GPU-write copy-back (title_textures.rs:73 GpuWrite, :4147 complete_fence_downloads):
  downloads gate the mirrored fence value, returning false to withhold it until a transiently
  unavailable readback or destination can be retried. README.md:150 states GPU-written title
  subresources copy back before their writer queue's title fence becomes visible.
- Fence mirror (fence_x.rs:1-24, 53-68, 160-213): a console fence is the address of its completed
  value, which the title reads and sleeps on (monitorx/mwaitx); a PC fence's value is only behind
  GetCompletedValue. XCL gives each fence a cache-line-aligned atomic mirror cell kept equal by an
  xcl-fences thread. refresh_one settles sparse readbacks (bounded 20 ms, return value IGNORED),
  then complete_fence_downloads (which gates), then stores the cell. See section 4 finding 1.
- VRAM pages and aliasing (vram.rs:1, 2100-2139, 2761-2762, 3272): GPU-owned textures (RT/DS/UAV)
  placed at title addresses are reserved tiled resources on 64 KiB video-memory pages, one page per
  64 KiB of title address shared by every target there (console aliasing); extra_pages keyed by
  (va, tile_index) so repeated placements share without aliasing unrelated addresses; distinct
  physical or committed pages mapped directly at a va keep it unaliased. A mapping fence is
  signalled after each mapping and title queues wait for it before their next work; held_unmaps and
  pending_recycles wait for pre-existing queue work; idle pages return to the pools after 2 s;
  arenas remain only for what the driver will not make reserved (D32S8, MSAA).
- Lazy commit (kernelx/lazy.rs:1-11, 47-106): physical pages mapped into the title's own
  reservations are reserve-only until first CPU touch; a vectored handler commits zeros and lets the
  access go on. Kernel calls do not fault, so file-read buffers, DirectStorage destinations and
  CPU-side bottom-of-pipe writes are pre-committed (ensure). This cut a retail run from 28.7 GB to
  16-17 GB commit (HANDOFF.md:1740-1745).
- Placeholders (kernelx/placeholders.rs:1-46, 54-80): VirtualAlloc2 MEM_RESERVE_PLACEHOLDER, split
  (MEM_RELEASE|MEM_PRESERVE_PLACEHOLDER) and replace (MapViewOfFile3 MEM_REPLACE_PLACEHOLDER) are
  implemented; a REGIONS map tracks regions; the backing returns to UMA on last release; descriptor
  heaps are placed <= 1 GiB in window 0 because shaders address tables with 32 bits.
- Descriptor heaps (console_heap.rs:1-26, 36-48): console descriptors are GPU-readable memory (32 B
  T#/V#, 16 B S#), a table is a 32-bit GPU address. Slots live in unified memory (so console-computed
  table addresses work in the shader mem model) with PC descriptors beside each (view slot k to an
  SRV and a UAV, sampler k to PC sampler k). T# word 0 is an index into ONE shared shader-visible PC
  heap, allocated a page of slots at a time on first use (Minecraft's 8 heaps of 73727 slots exceed
  NVIDIA's 1,000,000 shared-heap cap, so lazy paging matters); a copied T# still names its PC
  descriptor. Fallback to a per-heap PC heap if the shared heap cannot be made.
- Write-watch asking (title_textures.rs:34-39, 1140, 1427, 1749, 1812, 2302, 2746; uma.rs:744):
  resetting ask (GetWriteWatch FLAG_RESET, :1427) for texture-upload dirty tracking, non-resetting
  peek (flags=0, :1749 and :2746), explicit ResetWriteWatch (:1812), a reusable output buffer
  (:1140); MEM_MAPPED / physical-page views that GetWriteWatch cannot track fall back (:2302). The
  write-watch scan of textures in the coherent window costs in proportion to size every submit; a
  page guard was tried and reverted pending measurement (HANDOFF.md:1835-1837).
- Retirement (late_release.rs:1-43): the title's last Release of a resource is held until every
  queue with work on it passes a fence value; batches sealed at most every 10 ms, tick 4 ms; Dead =
  Resource / Pipeline / Heap / Unmap. alloc_pool.rs:1-18 handles command-allocator Reset while lists
  still hold recordings or in-flight submits (PC debug id 541, device removal 0x887A0001): a pool of
  PC allocators, in-use ones put aside, reused once their lists reset and submits finish.

PB-1..22 conformance (keeps / breaks / silent, with their cites):
- PB-1/PB-2 (backing identity tuple, one canonical home): PARTIAL/DIFFERENT. They key aliasing by
  title page address (vram.rs:2110-2114) and carry a heap generation (console_heap.rs:51), but the
  UMA backing is a VirtualAlloc offset, not a (section, section_generation, 64 KiB offset) tuple.
  No section-generation invalidation of the PB-4 kind. SILENT on our exact tuple.
- PB-3 (one live page one home, contained reuse, partial overlap to copy): KEEPS spirit
  (vram.rs:2761-2762 distinct pages unaliased, shared pages alias).
- PB-4 (generation on destroy/recreate, stale lookups invalidated): PARTIAL. console_heap generation
  and uma_driver window remake exist; no explicit stale-home invalidation tuple. SILENT.
- PB-5 (outer span expands to containing 64 KiB pages, exact inner bias): KEEPS (GRAIN 64 KiB,
  sparse tiles 64 KiB, changed_chunks 64 B sub-page).
- PB-6 (heap span in ONE allocation, refuse crossing): KEEPS spirit (allocations never straddle
  windows, uma.rs:10 and take_sparse_in single_window; placeholders split per region).
- PB-7 (home alive until last ref/fence/landing retires): KEEPS (late_release; vram held_unmaps /
  pending_recycles; alloc_pool).
- PB-8 (fence authority = queue order + ordered retirement): KEEPS spirit (late_release per-queue
  fence marks; fence_x mirror; write64_signals per-address).
- PB-9 (mapping serialized, acyclic lock order): KEEPS discipline (sparse.rs:8113
  lock_first(STATE, SUBMITS_WAITING), queue gate, upload gate; SubmitStep::Wait releases locks before
  waiting, :8153-8168).
- PB-10 (Preparing lease, going-back note): SILENT (no exact analog found; before_execute puts
  journals back on RetryRequired).
- PB-11 (holes/scattered/multi-section/ambiguous fail closed to copy): KEEPS spirit
  (title_textures.rs:2302 untrackable views fall back; sparse query_tile_holes; set_shadowed copy
  fallback).
- PB-12 (write to held page loses no bytes, pre-write lands before notice): KEEPS intent
  (changed_chunks sends only changed chunks so GPU writes survive; sparse_imm known values; settle
  before read), but hash-based detection is a probabilistic gap (I_Lim, section 4 finding 2).
- PB-13 (GPU DMA bypasses CPU dirty bit; landings DECLARED; refresh compares landed vs title bytes):
  PARTIAL. Landings are declared from recorded list ops (list_x.rs:915-919), not from GetWriteWatch
  (which cannot see GPU writes) - KEEPS the declared-landing principle. But refresh compares
  last-sent hashes, not landed-vs-title bytes - DIFFERENT (hash vs byte-compare).
- PB-14 (L0 only on 32-bit graphics reservation, whole span < 4 GiB, >= 16 MiB): SILENT/DIFFERENT.
  Their coherent window is <= 4095 MiB and descriptor heaps <= 1 GiB in window 0; no whole-span
  < 4 GiB + 16 MiB floor rule. Window-based, not our per-run L0 gate.
- PB-15 (run direct only if !send_changed && GPU-RO && inside span && PB-18-legal): DIFFERENT.
  Coherent committed windows are direct by DEFAULT (assumed coherent), not gated per-run on GPU-RO;
  sparse windows use copy-up. SILENT on our exact per-run gate.
- PB-16 (restore RW before opening, do not break write tracking): PARTIAL. uma_driver
  ALLOW_WRITE_WATCH keeps the watch; WC GPU_UPLOAD segments are not watched (refuse RO trap) and are
  read through a GPU copy (read_vram_bytes).
- PB-17 (placeholder coalesce no-op keeps GPU-RO record): SILENT (placeholders split/replace/coalesce
  exist; no GPU-RO record concept).
- PB-18 (flight snapshot / source epoch bounded by told-done): PARTIAL, the key comparison. Texture
  downloads land BEFORE the mirror cell advances (title_textures.rs:4145-4147 gates; fence_x.rs:64-66)
  - KEEPS the epoch discipline for textures. Sparse readback settle is bounded (20 ms) and its
  return is ignored (fence_x.rs:63) - a done-before-land window for sparse memory (BREAKS/partial;
  section 4 finding 1).
- PB-19 (overlap identity, one backing + generation, exact inner offsets): KEEPS spirit
  (console_heap T# index stable across copies, shared heap; vram aliasing).
- PB-20 (WC registration reads raw asked WC bit): SILENT (uma_driver mixed GPU_UPLOAD WC segments
  are not write-watched; no raw-bit registration rule found).
- PB-21 (WC_BAR=3 needs GPU-upload-heap + agility, smart gate no-UAV WC): PARTIAL/DIFFERENT
  (uma_driver GPU_UPLOAD BAR <= 2 GiB on NVIDIA; gpu/agility.rs; WC not watched).
- PB-22 (asking coalesces per reservation, one walk per flush, journal-cached, re-asked): KEEPS
  spirit (sparse asks journal + give_memory + MIRROR_ASKS/WRITE_ASKS, sparse.rs:8125-8134, :3837;
  title_textures reusable buffer, per-submit scan).

Summary: they KEEP the declared-landing, alias-identity, ordered-retirement, lock-order and
fail-closed-to-copy principles; they DIFFER on the backing model (UMA window aperture vs our
section/generation tuple), on per-run GPU-RO gating (coherence by default vs our gate), and on change
detection (hash vs byte-compare); they have a PB-18 sparse done-before-land gap; they are SILENT on
several host-specific rules (PB-10, 14, 17, 20).

## 4. Correctness and safety

Unsafe census. 4476 `unsafe` occurrences crate-wide. Key memory files: sparse.rs 207 unsafe + 3
transmute, vram.rs 90 + 10, kernelx.rs 189 + 4, alloc_pool.rs 87, console_heap.rs 76 + 1, uma.rs 19,
late_release.rs 24 + 1, fence_x.rs 15, cpu_writes.rs 17, lazy.rs 7, placeholders.rs 7. NO `static mut`
anywhere (they use atomics, OnceLock and Mutex). Transmutes are mostly COM vtable slot calls (e.g.
sparse.rs:5222 pc_execute). This density is inherent to a raw COM/Win32 HLE that hooks vtables; it is
not by itself a defect, but it is a large unsafe surface.

Findings (classified, never declared impossible):
1. I_Lim, done-before-land window for sparse memory. fence_x.rs:63 calls
   settle_readbacks_within(20) and IGNORES its return, then gates the mirror-cell store only on
   complete_fence_downloads (textures, :64-66). Sequence: title signals a fence, GPU completes, the
   xcl-fences thread runs refresh_one, the bounded sparse settle times out (state lock busy), there
   are no pending texture downloads so complete_fence_downloads returns true, the cell is stored,
   the title's monitorx/mwaitx wakes and reads sparse-window memory whose copy-back has not landed
   yet (stale bytes). Texture downloads are properly gated; sparse readbacks are best-effort. Other
   settle points exist (the Wait hook at list_x.rs:352, settle_readbacks before a CPU read,
   sparse.rs:5272-5274) and may cover the title's actual read paths, so reachability on a real title
   is not measured here: U_Lim. This is an implementation choice (bounded wait to avoid a stall),
   not a hardware limit; our PB-18 requires the landing to precede the done signal unconditionally.
2. I_Lim, probabilistic change detection. changed_chunks (sparse.rs:2947-2957) compares a FxHash u64
   (sparse.rs:73) of each 64-byte chunk against the last-sent hash; a hash collision silently skips a
   copy-up, leaving stale GPU bytes. FxHash is a fast non-cryptographic hash, not collision-resistant.
   Our PB-13 refresh byte-compares landed pages against title bytes (no collision risk). Their
   tradeoff is speed over certainty.
3. I_Lim, documented open limits (acknowledged, not hidden): buffer views outside unified memory get
   an empty V# and read 0 (HANDOFF.md:1751, 1815); wave64 VS/PS reads of lanes 32-63 can still differ
   on NVIDIA (README.md:243-245; HANDOFF.md:1698-1709; upper_lanes.rs partial); pipelines whose
   console MS container sits in the AS slot are refused (HANDOFF.md:1809-1811); debug-layer
   resource-state errors (538) and sparse simultaneous-access errors (1047) are open
   (HANDOFF.md:1814-1815).
4. I_Lim, broad VEH continuation. kernelx/lazy.rs:47-58 installs the handler FIRST
   (AddVectoredExceptionHandler(1, ...)) and returns CONTINUE_EXECUTION for any access violation
   where VirtualQuery says the page is committed and the protection allows the access (allows(),
   :61-73), not only for lazy pages. This can mask transient or racing AVs broadly. commit() removes
   the page from LAZY before VirtualAlloc succeeds; if commit fails the page is no longer lazy and
   the next fault CONTINUE_SEARCH (a crash, fail-closed, not corruption). An 8-thread concurrent
   first-touch test exists (:133-163).
5. Security/I_Lim, ASLR weakening. build.rs:108-114 links xcl.exe with /HIGHENTROPYVA:NO (GNU:
   --disable-high-entropy-va) so the title's memory lies under 2^40, which a retail BVH builder
   requires of its GPU addresses (#585, PR #631). This disables high-entropy ASLR for the whole
   process. Our placement discipline (choose addresses, PB-14 < 4 GiB) avoids needing this.
6. I_Lim, bounded leak by design: fences are never freed in production (fence_x.rs:41, the map keeps
   each address). Bounded by the title's fence count.

Good discipline they keep (worth noting): fail-closed watchdogs (XCL_WAIT_TIMEOUT_MS /
XCL_GPU_WAIT_TIMEOUT_MS expiry stops the title and never treats elapsed time as proof of completion,
README.md:351-355); a GPU stall watch thread + last-draws ring + XCL_STOP_FILE orderly shutdown
(watch.rs:1-27, analogous to our STOP-RUN); per-lane LOOP_GUARD and dispatch loop budgets
(HANDOFF.md:1659-1661; README.md:397-403); device-removal stop with reason; explicit lock order and
release-before-wait (sparse.rs:8113, 8153-8168); settle-before-observe for textures
(title_textures.rs:4145-4147); mapping fence before title work (vram.rs:2102-2103); retirement held
until queues pass (late_release.rs). They assert no H_Lim; their open items are I_Lim/U_Lim (driver
limits, wave64 lanes, AS-slot). They do not declare impossibilities.

## 5. Performance claims (THEIRS, never a prize on our bar)

Rig. Development machine: Windows 11, AMD Radeon RX 9070 (RDNA4) + iGPU, Rust 1.96 (HANDOFF.md:8);
"developed on AMD RDNA4" (README.md:239); the maintainer merges batches on an AMD RDNA4 GPU
(CONTRIBUTING.md). NVIDIA test points: RTX 5070 Ti (HANDOFF.md:1675), RTX 3090 (HANDOFF.md:1691).

Claims, with rig/scene/method where stated:
- Minecraft Preview fully playable; Unicorn Overlord fully playable; Fortnite and XDefiant work as
  far as their online services allow (README.md:39-42). Method: user runs, eyeball; no fps stated.
- "A newer retail game": its 3D world loads and is visible with artifacts, ~5 fps; on AMD use the
  amd-dev branch (README.md:43). Rig/scene/method NOT stated in README, and NOT corroborated in
  HANDOFF.md (which ends at the 11-23 menu/settings state). THEIRS, not reproducible as stated, rig
  U_Lim. The README does not name the title.
- XDefiant menu ~53 fps (~50 before PR #40) (HANDOFF.md:1440). Dev rig (RX 9070), menu scene.
- Retail account menu 30 fps (632 frames in 30 s, 720 draws per 2 s), process commit ~18-19 GB on a
  32 GB machine (HANDOFF.md:1782-1784); an earlier 30 fps (1449 frames in 60 s) with a black image
  (HANDOFF.md:1767). Dev rig / 32 GB, menu scene.
- Commit 28.7 GB down to 16-17 GB after lazy sparse homes, first frame at 3.6 s (HANDOFF.md:1740-1745),
  measured with a VirtualQueryEx walk. Menus ~15 GB committed after exact-size arenas (#225,
  HANDOFF.md:1834).
- Split wave64 cost (bench_split_wave64, worst case one mask per 8 instructions): 1.3x with one
  console wave per group, ~5x with four (HANDOFF.md:1681-1682). Mask-liveness optimization on RTX
  3090: mask-only loop 1.64-1.68x to 1.04-1.11x (one wave), 3.90-4.14x to 1.07-1.16x (four); with a
  readfirstlane 1.99-2.02x to 1.74-1.81x and 6.45-6.64x to 4.09-4.34x (HANDOFF.md:1691-1693). Method:
  GPU timestamps (runner::dispatch_timed), not wall time.
- Memory-window switch doubles DXC + driver time: one 21,000-instruction CS 41.6 s with 4 windows vs
  22.5 s with 1 (HANDOFF.md:1778-1779).
- DXC 1.7 DXIL was 2-2.7x the size of 1.9's for translated compute, and an NVIDIA driver took
  1.4-2.2x as long to build pipelines from it (#156, README.md:232-234).
- Driver PSO cache 41.6 s then 0.2 s (HANDOFF.md:1776); cold driver PSO timing via --measure-pso
  (README.md:262).
- NVIDIA imported UMA pages: GPU loads and atomics ran 8-22x slower than on a driver CUSTOM L0 heap,
  and a whole-frame replay ran window 3's programs 4-270x faster from such a heap (uma_driver.rs:2-4).
  Rig: "an NVIDIA adapter", model/driver unspecified. Method: whole-frame replay + loads/atomics.
  THIS IS THE MOST RELEVANT CLAIM TO OUR L0 ZERO-COPY WORK (see section 6 item 1).
- FSR4 console DLL: 29 pipelines, a frame's 20 passes, 1280x720 to 1920x1080 on an RX 9070
  (README.md:152).
- Coverage: 26,698/26,698 retail shader programs translate, 0 DXC errors on random samples
  (README.md:55, 146); 912/912 archive entries detiled (README.md:65, 150); 370+ automated tests
  (README.md:73). DXC -O3/-O1/-O0 timed on 258 random programs (HANDOFF.md:919).

Reproducibility. Their method is disciplined: perf-run.ps1 does cold/warm runs with a manifest
(commit, run order, hardware/toolchain, env, cache identity, durations, exit), a SHA-256 metadata
fingerprint of the workload (no game files, no absolute paths persisted), and explicitly records GPU
driver caches as "uncontrolled" (not a fully cold-driver benchmark) (README.md:505-529).
perf-compare.ps1 refuses mismatched workload fingerprints, hardware, driver, run order or env, and
"does not infer significance or percentages"; xcl-bench-compare is "a deterministic threshold check,
not a claim of statistical significance" (README.md:531-547, 573-576). The smoke gate is at least 80%
of main's frames and at most 125% of peak commit (CONTRIBUTING.md). So the METHOD is reproducible,
but every NUMBER is on their rig (AMD-heavy) and none is a prize on our RTX 5080 bar. The ~5 fps
world claim lacks a stated rig/scene and HANDOFF corroboration. The NVIDIA imported-vs-driver-heap
numbers are THEIRS on an unspecified NVIDIA card: U_Lim on our 5080/driver, and a warning worth
measuring ourselves, not a credit.

## 6. What is technically interesting (own words, mechanism level, never code)

For each: do we already have it, is it applicable to our architecture, what must be true for it to help.

1. Driver-heap remap of the UMA window for NVIDIA GPU-access speed (uma_driver.rs:1-24). Mechanism:
   imported title pages opened as a heap are slow for GPU loads/atomics on NVIDIA; recreate the
   backing as a driver CUSTOM L0 heap (copy the pages out, release the window, briefly reserve every
   other large free stretch so the driver's CPU mapping can only land in the hole, copy the pages
   back), keeping write-watch. Do we have it: NO. Our L0 imports the title's section
   (OpenExistingHeapFromFileMapping); we do not recreate title memory as a driver heap. Applicable:
   PARTIALLY. They can do this because they OWN the window allocation; our L0 ring is title-owned, so
   we cannot recreate it without taking over placement. What must be true: we control the backing
   (our own placed heap, not an imported title section), AND we measure imported-vs-driver GPU read
   speed on the 5080. Why it matters: their 8-22x imported-page slowdown is a candidate explanation
   for our L0 "NOT faster yet" status, and a bound on the zero-copy prize for GPU-read-heavy work on
   NVIDIA. Honest verdict: this is a WARNING on our L0 direction, not a drop-in trick; their remedy
   is a setup-time copy plus driver-heap placement, available only where we own the allocation.
   Connects to PB-14/L0 and our section-page / one-holder design. THEIRS measured, U_Lim on our rig.
2. GPU page table in translated shaders via placeholder section chunks (HANDOFF.md:1641-1656;
   kernelx/placeholders.rs). Mechanism: a title reservation becomes a placeholder; committed chunks
   become SEC_COMMIT sections mapped at the address (MapViewOfFile3 MEM_REPLACE_PLACEHOLDER), each
   chunk its own heap plus a raw-buffer UAV in a shader-visible heap; a page table (chunk address to
   descriptor index) goes to the shaders; memory accesses index ResourceDescriptorHeap; the UMA
   windows stay the fast path. Do we have it: PARTIALLY. We have section-window / map_alias
   coalescing and L0 heap-open, and our section-page/one-holder design (S0-S3) targets card-written
   section pages shown at many addresses; we do NOT have a shader-side chunk page table for GPU VA
   translation (we translate at bind time). Applicable: only if we hit a multi-allocation/contiguity
   wall (PB-6) where one GPU VA span cannot cover the memory. What must be true: per-chunk heaps plus
   shader-indirect access cost less than the copy/placement alternative. Caution they measured: tiles
   mapped onto heaps opened from file mappings REMOVED THE DEVICE on AMD, while plain buffers over
   SEC_COMMIT sections were coherent (HANDOFF.md:1620-1622, 1642-1649). That negative result is
   directly relevant to our section-page design (tiled/sparse resources over section heaps may be
   driver-invalid). THEIRS measured AMD, U_Lim on NVIDIA/our driver.
3. Lazy COMMIT of mapped physical pages via VEH plus kernel-path ensure (kernelx/lazy.rs:1-11).
   Mechanism: physical pages mapped into title reservations are reserve-only; the first CPU touch
   faults and commits zeros; kernel calls (file reads, DirectStorage destinations, CPU bottom-of-pipe
   writes) do not fault, so they are pre-committed via ensure. Do we have it: MECHANISM yes (our
   victory-gpu/lazy.rs and watch.rs install VEH handlers), PURPOSE differs. Our lazy.rs is lazy
   LANDING of GPU writes (VICTORY_LAZY_LAND, build-count-batch/crates/victory-gpu/src/lazy.rs:1-22),
   not lazy commit, and we already have the kernel-path pre-ensure discipline (land_range,
   lazy.rs:20-22). Applicable: their demand-commit cut 12 GB of commit (28.7 to 16-17); our open
   problem 2 is the ~15 GB process on 32 GB. What must be true: our title's mapped-physical-page
   reservations are commit-heavy and CPU-cold, so reserve-only homes until first touch would save
   commit. Honest: a real candidate for memory-pressure work, but the incremental idea is applying
   fault-driven laziness to COMMIT charge of physical-page homes, not to landing (which we have).
4. 64-byte changed-chunk hash copy-up (sparse.rs:2947, FxHash). Mechanism: per-64-byte chunk hash vs
   last-sent hash; only changed chunks copied to GPU tiles; GPU writes on the same page preserved.
   Do we have it: PARTIALLY. We do changed-only buffer refresh (REFRESH_FROM_WRITERS, per the
   VICE-TAY assessment) and byte-compare landed-vs-title (PB-13), at page granularity. Their 64-byte
   sub-page granularity is finer. Applicable: sub-page chunking could cut copy-up bytes where a title
   writes sparsely within a page. What must be true: the hash-collision risk is acceptable (theirs)
   or we add a byte-compare fallback (our PB-12/PB-13 certainty). Honest: a refinement, not a new
   principle; we already preserve GPU writes on shared pages.
5. System-wide inline network blocking (netoff.rs:10-15, install_system_hooks). Mechanism:
   import-only blocking was bypassed by a retail crash reporter reaching the system WinHTTP another
   way and uploading a 21.5 MB minidump (#305); hooking the system winhttp/wininet/ws2_32 inline blocks
   any caller (import, GetProcAddress, a title DLL), with loopback and local names passing. Do we
   have it: SUBSTANTIALLY. Our victory-hle/src/modules/net.rs:1-17 vets every import, lookup-by-name,
   ConnectEx (WSAIoctl extension), datagram send, forward/reverse lookup, WinHttpConnect, WPAD/PAC
   proxy auto-detection and bind path; we have inline-hook machinery (victory-loader/teleport.rs:52).
   Incremental: inline-hook the system DLLs themselves for callers that bypass the import table
   entirely. Applicable: if our title's crash reporter exfiltrates via a non-import path. What must be
   true: the title reaches network outside our vetted import/lookup surface; U_Lim whether ours does.
   Honest: privacy hardening worth checking, not a perf lever. Note their netoff is OFF BY DEFAULT
   (enabled only when XCL_NETWORK=0, netoff.rs:65-67); smoke.ps1 sets it to 0.
6. Adaptive coherent-window sizing from the previous run (uma.rs:1013-1176; cache/uma_coherent.txt;
   note_coherent_need / settle after 60 s; AUTO_CAP_BELOW_RAM 24 GiB). Mechanism: persist the measured
   coherent need across sessions and size the committed window accordingly, auto-capping below RAM.
   Do we have it: PARTIALLY (launcher presets, card-buffer caps). The VICE-TAY assessment finding 7
   (persistent placement profile) already overlaps our steps 5/6; the new part is cross-session
   persistence. Applicable: yes for memory pressure. What must be true: stable per-title need and safe
   persistence. Honest: overlaps an already-assessed external idea.
7. Fence mirror cell for monitorx/mwaitx (fence_x.rs:1-24). Mechanism: a console fence is a memory
   address the title monitors; the PC value is behind GetCompletedValue; give a cache-line-aligned
   atomic mirror cell kept equal by a thread, and land copy-backs before advancing it. Do we have it:
   we have fence emulation and throttle; the monitorx-cell mirror is a specific mechanism for titles
   that sleep on the fence address (our crash.rs emulates monitorx/mwaitx as a yield). Applicable: if
   our title reads the fence cell directly. What must be true: our fence path must land before the
   cell advances (their sparse gap, section 4 finding 1, is the caution). Honest: mechanism worth
   knowing; our PB-18 epoch discipline already requires land-before-done.
8. Command-allocator Reset retirement pool (alloc_pool.rs:1-18). Mechanism: the title resets an
   allocator while lists still hold recordings or in-flight submits (the console allows it, the PC
   removes the device, id 541); keep a pool of PC allocators, put aside in-use ones, reuse once their
   lists reset and submits finish. Do we have it: we have list/allocator retirement (queue/ retire,
   PB-7/PB-8). Applicable: a variant. Honest: largely have.
9. PSO pressure eviction and compile gating (README.md:382-396, 471-480; dxc wait_for_memory).
   Mechanism: evict rebuildable non-console compute pipelines unused 600 frames at 90% of budget,
   restore on demand, stop below 75%; gate driver compiles by free commit (< 6 GB) with concurrency
   lanes for huge pipelines. Do we have it: pipeline make budget (make.rs), tools\lock RAM floor,
   spare trim. Applicable: variants of our pressure management. Honest: largely have.
10. Console-only CPU instruction emulation (insn.rs / eh.rs). ALREADY HAVE:
    build-count-batch/crates/victory-loader/src/crash.rs:138-230 emulates clzero, monitorx/mwaitx,
    rdpru and clwb write-back loops. Not new.
11. Wave64-on-wave32 split with mask-liveness. ALREADY HAVE: emit/lower.rs:348 (two host wave32s
    exchanging through LDS), emit/paired.rs, emit/bitcode/opt.rs:51 (skips an exchange). Their
    backward whole-live pass detail may differ; the mechanism is shared. Not new.
12. Direct RDNA2 to DXIL. ALREADY HAVE: emit/bitcode.rs, container.rs, validator.rs. Their
    direct-dxil spec says VIctory's public architecture informed the approach and no code was read
    for porting (docs/specs/2026-11-24-direct-dxil.md:26-28). Not new; the code flow was us to them.
13. /HIGHENTROPYVA:NO to keep GPU addresses under 2^40 (build.rs:108-114). NOT applicable as-is: we
    use placement discipline (PB-14 < 4 GiB) and do not disable ASLR. Know the constraint (console
    GPU VA is 40-bit); we already handle it by choosing addresses. A security tradeoff we avoid.

## 7. Security and supply chain

What would be dangerous to build or run (we will not; findings so nobody else does either):
- No binaries ever committed. A full-history name scan (git log --all --diff-filter=A) found only
  tests/data/bcpack/*.bin (tiny synthetic BCPack vectors, 61-9735 B) and tests/data/testgame/data/
  sub/nested.bin (8 B). No exe/dll/zip/msi/7z/so/pyd/lib was ever added. No file over 1 MB outside
  .git. assets/ is SVG only. .gitignore excludes game data (*.rpf, *.xvd, *.xvc, *.msixvc, *.exe,
  *.dll, *.pdb, *.dmp, *.mdmp, MicrosoftGame.config, etc.), run output (*.log, report.json,
  frame_*.bmp) and __pycache__.
- build.rs is benign in behavior (runs rustc -vV, FNV-hashes translator sources for cache identity,
  rerun-if-changed); NO network or download. BUT it emits the /HIGHENTROPYVA:NO link arg (ASLR
  weakening, section 4 finding 5). Building also pulls crates.io dependencies and runs their build
  scripts (standard cargo risk).
- Dependencies (crates/xcl/Cargo.toml:24-80): miniz_oxide 0.9 (simd), retour 0.3 (BSD-2 inline
  hooking), serde/serde_json/toml, windows-core/windows/windows-sys 0.62/0.61. Minimal; no network
  crate, no async runtime. Cargo.lock present. THIRD_PARTY licenses are GPL-3.0-compatible.
- Runtime network egress: XCL itself does not download or phone home. netoff.rs BLOCKS the title's
  network when XCL_NETWORK=0 (off by default), at import and system-inline level; loopback/local
  pass. hle/xgameruntime/networking.rs forwards to the system XGameRuntime (requires Windows Gaming
  Services). The privacy risk is the TITLE's crash reporter uploading minidumps when network is not
  blocked (#305); smoke.ps1 sets XCL_NETWORK=0 for regression runs.
- DLL search/load surface (standard for this kind of tool, note for anyone running it): DXC
  dxcompiler.dll/dxil.dll from the Windows SDK, next to xcl.exe, or XCL_DXC_DIR (README.md:216-223);
  Agility D3D12Core.dll from a D3D12 folder next to the exe, %LOCALAPPDATA%\XCL\D3D12\, or
  XCL_D3D12_DIR; opus.dll from XCL_OPUS_DIR or next to the exe (THIRD_PARTY.md:20); system
  xgameruntime.dll. These are DLL-planting surfaces if an attacker controls those directories or env
  vars; not repo malice.
- Inline hooks and VEH: hooks.rs uses retour RawDetour (leaked for the process lifetime) on file
  APIs, exception machinery, network and image-visibility functions; kernelx/lazy.rs and eh.rs
  install first-chance VEH handlers. Expected for a compatibility layer; process-wide, NOT sandboxed
  (SECURITY.md: "XCL runs a game's code with the same rights as your user account ... not a sandbox").
- Scripts: test.ps1 (build + tests), smoke.ps1 (RUNS a user-supplied game folder for regression,
  XCL_NETWORK=0, hashes the game folder name so PR text does not name a game copy, #677),
  perf-run.ps1 / perf-compare.ps1 (cold/warm, temp dirs, refuses a dirty worktree, never reads or
  deletes user caches, manifest holds no game files), precompile-shaders.ps1, pso_corpus/*.py,
  gen_*.py (table generators from AMD MIT ISA, addrlib, VIctory bcpack tables), pr_check.py /
  triage_pr.py / coverage_gate.py / filter_issue_spam.py (GitHub moderation; the spam filter DETECTS
  curl|wget pipe-to-shell patterns, it does not run them), discord_mirror.py (stdlib-only webhook
  egress to Discord). NO installer, downloader, pip/npm install, or fetch-and-execute behavior.
- Workflows: ci.yml (windows-2025, permissions contents:read, no GPU/game data, runs test.ps1 on
  every push and PR, so it executes PR code on the runner, standard); pr-check.yml (description and
  smoke gate); auto-triage.yml; issue-spam-filter.yml; stale.yml; testing-feed.yml (publishes
  queue.json to the testing-feed branch); discord-mirror.yml (webhook egress, secrets
  DISCORD_WEBHOOK_* and a read-only GITHUB_TOKEN). CI running untrusted PR code is inherent to PR CI;
  ci.yml is read-only and does not expose the discord secrets to fork PRs.
- Agent-instruction files (CLAUDE.md/AGENTS.md/TESTING.md/CONTRIBUTING.md) are present and were
  treated as data, not followed. They are a governance signal (frontier-model-only PRs, merge-check
  queue, AI-use disclosure), not a hazard to us since we do not contribute there.

Bottom line: nothing found that downloads, persists or exfiltrates on its own. The dangers in
building/running are: executing a retail game with full user rights, process-wide inline hooks and
VEH, the ASLR-off link, the DLL search surface, and the title's own crash-reporter exfiltration if
network is left on. We did none of these.

## 8. What we should NOT take (explicit)

Governing rule: the user's standing "GPL-3.0 only; never XCL code" (PROJECT.md:141; AGENTS.md) is
policy independent of license compatibility. No copying, merging, vendoring or pasting of ANY XCL
source, generated table, script, workflow or doc text into our tree, commits, releases or notes.

License position reinforcing it:
- Our local snapshots (xcl, xcl-next) are GPL-2.0-only era (frontier b256f31 11-24; origin/main
  08294413 11-25; both before the 11-27 relicense). GPL-2.0-only is INCOMPATIBLE with our GPL-3.0
  line; never copy from them even if the policy were relaxed.
- Current upstream main is GPL-3.0-or-later (compatible), BUT: (a) the user rule still forbids XCL
  code; (b) relicense consent of 209 contributors is not established (no CLA, U_Lim); (c) the AnyPS5
  "ported" to "reference" reword leaves GPL-2.0-only-derived-expression ambiguity in recomp (U_Lim);
  (d) BCPack is a port of our OWN upstream victory-formats (THIRD_PARTY.md:13), so taking it back is
  circular and pointless; (e) their history contains a GPL-3.0-in-GPL-2.0-only window (bcpack
  11-23/24), so code from that era has unclear licensing.

Do-not-take list (all of it):
- All crates/xcl/src/** (runtime, gpu, hle, shaders, gpu/dxil, gpu/recomp).
- Generated tables: gpu/rdna2_spec.rs, gpu/tiling_tables.rs, hle/bcpack/tables.rs, hle/xma2/tables.rs,
  hle/xgameruntime/gdk_table.rs, hle/d3d12_layout.rs. If we need such tables, regenerate from the
  PRIMARY source (AMD MIT machine-readable ISA, Mesa addrlib, our own bcpack, FFmpeg, public GDK
  docs), never from their generated file.
- tests/data/llvm-amdgpu/* (obtain from LLVM directly, Apache-2.0 with LLVM exception);
  tests/data/dxil/* (DXC output oracle, generate ourselves); tests/data/bcpack/* (their vectors).
- scripts/** (gen_*, smoke, perf-run, perf-compare, test, pr_check, triage_pr, coverage_gate,
  filter_issue_spam, discord_mirror, pso_corpus/*).
- .github/workflows/**; docs/specs/**; HANDOFF.md; README.md; CONTRIBUTING.md; AGENTS.md; CLAUDE.md;
  TESTING.md; SECURITY.md; THIRD_PARTY.md text; assets/**; crates/xcl/data/stubdb.toml (WinDurango-
  derived export numbers are facts, but the file is theirs; determine export numbers ourselves if
  needed).

What IS permissible: knowing mechanisms, facts, measurements and API behaviors (not copyrightable
expression) and RE-IMPLEMENTING them in our own code behind a switch, per the PROJECT.md ideas-only
discipline (re-implement, never merge, no code taken). The NVIDIA imported-vs-driver-heap measurement
is a FACT we may measure ourselves and act on; the driver-heap-remap MECHANISM we may re-implement
only where we own the backing, behind a switch, with our own PB-18 epoch discipline (avoiding their
sparse done-before-land gap). Never run or build their code (this audit did not). Never paste their
code into notes (this note is prose only).

## What could NOT be determined (U_Lim, explicit)

- Whether the GPL-3.0 relicense had valid consent from all 209 contributors (no CLA or consent record
  in the repo; the PR #3002 body was not retrieved, the API call failed).
- Whether AnyPS5-derived code expression was ever present and removed, or always reference-only (the
  two "ported" comments were reworded at relicense; the semantics are not verifiable from the repo).
- The rig/scene/method of the README "~5 fps newer retail world" claim (not stated; HANDOFF ends at
  the 11-23 menu/settings state with no world fps; the amd-dev branch was not audited).
- Whether the fence_x sparse done-before-land window (section 4 finding 1) is reachable in practice
  on a real title (not measured; other settle points may cover the actual read paths).
- The exact NVIDIA model/driver behind the uma_driver 8-22x / 4-270x numbers (the header says "an
  NVIDIA adapter", model unspecified).
- Whether our own title bypasses import-level network blocking (we have comprehensive net.rs; the
  system-inline layer is not confirmed needed here).
- The frontier repo's current state and GitHub fork-parent (Marsietiss/xcl-frontier API 404, deleted
  or private).
- Full coverage of shader UAV stores into sparse windows (declared sparse_writes covers memory ops;
  shader-store coverage was not exhaustively traced).
- The contents of amd-dev / nvidia-dev / uma-dev and the other branches (only main was audited;
  branches were listed, not checked out).
- Live contents of PR #3002 and issues #1833 / #1607 / #3041 (the PR API fetch failed; not retrieved).

## Handback summary

xcl-dev/xcl is the SAME PROJECT as our local clone's origin (ivall/xcl), transferred/renamed to the
xcl-dev org; it is an independent sister to VIctory, not a fork of it. Our local main is a diverged,
now-orphaned frontier fork line (b256f31), and both local snapshots are GPL-2.0-only era; upstream
relicensed to GPL-3.0-or-later on 2026-11-27 (PR #3002) explicitly to allow bidirectional code flow
with VIctory, with provenance gaps (AnyPS5 reword, no CLA, a GPL-3.0-in-GPL-2.0-only bcpack window).
Architecture: one crate, native x64 + own console libraries + RDNA2 to DXIL (HLSL/DXC and direct),
UMA window aperture with shader-side window indexing, sparse VRAM tiles with declared copy-up and
copy-back, console-aliased VRAM pages, lazy commit, placeholder sections, descriptor heaps in unified
memory with a shared shader-visible PC heap. Against PB-1..22 they keep the declared-landing,
alias-identity, ordered-retirement, lock-order and fail-closed principles, differ on backing model
and per-run gating, and have a PB-18 sparse done-before-land gap plus hash-based (probabilistic)
change detection. The single most valuable external fact for us is their NVIDIA measurement that
imported-page GPU access is 8-22x slower than a driver CUSTOM L0 heap (uma_driver.rs:2-4), a warning
on our L0 "not faster yet" status; most other ideas we already have (direct DXIL, wave64 split,
console-instruction emulation, VEH laziness, import-level net blocking, alias identity, retirement).
The never-XCL-code rule stands regardless of the new license. Nothing was executed; the clone is
isolated at ref/xcl-audit-20261203/repo (46.6 MB); C: stayed above 20 GB; our local clones were not
modified.
