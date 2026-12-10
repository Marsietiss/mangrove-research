# FOX-ZEROCOPY-1: port of [foxhound #413](https://github.com/readmet3xt-lab/foxhound/issues/413)'s zero-copy DMA/ReBAR pair (2026-12-02)

Source: readmet3xt-lab/foxhound#413 (procotos-art), **MIT-0**, same card (RTX 5080). Patch 03 = gist
`7d6e170d…`; the WC_BAR mechanism = the issue body + gist `fa5d926e…` (launch flags, silicon laws) +
upstream PR #4527's description as recorded in `WCBAR-1.md` (the PR itself is no longer reachable:
"Could not resolve to a repository"). Our own WC_BAR base (modes 1/2) is in this repo's history
(`50c15a145`, `35252c857`, on trustno1/main), read and re-derived, not blind-applied.

Branch `max/fox-zerocopy` (worktree `W\build-fox-zerocopy`) off `exp/exp2-patches` `e9129ed77`.
Nothing pushed. No game run (MAX's gate); A/B specs prepared, not run.

## Switch table (all launch-time, unset = the old path byte for byte)

| switch | values | default | what it does |
|---|---|---|---|
| `VICTORY_WC_BAR` | unset/0, 3 | off | 3: a title buffer whole in write-combined memory whose D3D12 resource is **not** shader-writable (`ALLOW_UNORDERED_ACCESS` absent) gets one host copy in `D3D12_HEAP_TYPE_GPU_UPLOAD` that the CPU maps; refreshes write the title's changed pages into it, nothing is sent, no compare and no card copy. `1`/`2` (upstream's place-by-size modes) are **refused with a warning**: 2 places buffers shaders write (LD-A1). |
| `VICTORY_WC_BAR_MB` | MiB | 1024, and never past ¼ of the card's budget | the most card memory placed copies take (our `BAR1` budget). |
| `VICTORY_LOW_L0_DMA` | 1 | off | dirty runs ≥ 512 B of a card copy go `CopyBufferRegion` straight from a heap opened on the title's own memory (`OpenExistingHeapFromAddress1`) to the card's side; no CPU copy into the submission's memory. |

## What was ported, and what was not

**WC_BAR=3 — ported.** `Shadow::lookup_with` now asks, before the in-place and ticket paths,
`wc_bar_wants(start, end, allow_uav)` and makes a mapped card buffer (`wc_mapped_for`) instead of a
CPU side + card side. `register()` carries the resource's `ALLOW_UNORDERED_ACCESS` bit from
`resource.rs` (the D3D12 flag `desc.flags & 4`). Accounting is in `CARD_BYTES[0]` (the card copies'
cap) and a new `WC_MAPPED_BYTES` cap (BAR1). Declared shader writes on such a copy would take the
normal snapshot + landing path (whose snapshot reads the mapping): never reached by the gate, and
kept correct if it were.

**LOW_L0_DMA — the GPU half is ported; the xmem half is deliberately not.** The send plan routes
each dirty run either to the submission's upload memory (as before) or, when
`Shadow::card_l0_dma_allows(from, to)` and the run is ≥ 512 B, to a direct `CopyBufferRegion` from
`Card::l0_dma`'s heap (a second resource over the title memory, opened at the copy's creation).
The switch's own header line, `stats`, and an ignored-on-default line report MB/runs and how many
buffers opened a heap.

The patch's other half turns the title's 185 MiB 32-bit graphics reservation into
`MEM_PRIVATE | MEM_WRITE_WATCH` so that `OpenExistingHeapFromAddress1` can open it. **It is not
ported here**, because we already built and judged that substrate: `exp/max-lowprivate`
(`MAX-LOWPRIVATE-1.md`, `VICTORY_LOW_PRIVATE_WATCH`) does it contract-correctly (private only where
no page is shown elsewhere; alias/scatter/page-copy falls back to views with bytes copied in/out;
streaming writes land at the private address), card-tested, and **parked**: run 142909 measured
3.74 ms/frame of `GetWriteWatch` askings over 3.4 GB walked, against ~2 ms of guard waits it
replaces (WORKBOARD 14:29; a second rig, tikD1337, reported no frame-time gain either — WORKBOARD
1564). Porting it again under this switch would re-run a judged loss, and its code is a month of
xmem drift behind (`exp/max-lowprivate` is not an ancestor of `exp2`). The consequence is stated
plainly: **on the default route L0_DMA opens on almost nothing** — title memory under our write
guards is not private memory committed whole (`inplace::private_whole`), so it is refused and the
CPU side goes up as before. The mechanism is here for the day a cheaper write-watched substrate
returns; the count line answers "how much qualifies" without a game-changing claim.

## Contract map (kit 10.0.26100.9661, own words; labels KIT/CODE/MEASURED/GUESS)

| rule | what the design does | status | test with a case that must fail |
|---|---|---|---|
| **LD-A1** (a card byte the title did not store stays; one copy) | WC_BAR is only for `!allow_uav` buffers: shaders cannot store there, so the mapping never diverges from title memory. Refreshes write title bytes in. | **KEPT** by construction (CODE) | `wc_bar_places_only_read_only_write_combined_buffers` — the `allow_uav=true` case must fail if the UAV gate is dropped. |
| **LD-A16** (never overwrite a title byte) | No landing exists for a placed buffer. If a write were declared anyway (impossible through the gate), the ordinary snapshot/landing handles it; no new merge path. | **KEPT** (no new path) | same gate test; plus the ordinary landing tests still run. |
| **MEM-A26 / LD-A11** (CPU reads of WC memory are legal and see GPU-written bytes) | The title's CPU reads its own memory (never the mapping); a `!allow_uav` buffer has no GPU-written bytes. `VICTORY_LOW_PRIVATE_WATCH` (which would own this question) is not enabled. | **KEPT** for the placed class; **SILENT** for the title's reads of a UAV buffer (never placed) | gate test; the WC_BAR A/B must include a picture/read-back check (see below). |
| **WT-A1** (a title store never waits, never faults) | Nothing protects or remaps title memory; the title writes its own private memory. The mapped buffer is only written by refresh (`ReadProcessMemory` into the mapping). | **KEPT** (CODE) | no protection added: the existing watch tests cover title stores; the A/B checks for hitches. |
| **CP-A25** (bytes written before the submit call are what the submission reads; after only if the title held it) | **UNPROVEN for a placed copy under `VICTORY_RELAY`.** A two-sided copy's sends are snapshotted per submission (`SEND_OWN`); a placed copy has no snapshot, so a refresh at submission N+1 writes the same mapping N's shaders may still be reading (README row 2's WAR). The same exposure exists today for `VICTORY_WINDOWS_BAR_MB` (judged neutral; windows have no shader writes). | **UNPROVEN** — must be judged in the A/B (glitches under relay), or gated later by a per-flight ring / a refresh wait on the last flight that read it | no device-free must-fail exists; the A/B's picture check is the control. Stated, not hidden. |
| **L0_DMA: a shader-written buffer must not use the read-only DMA path** | `try_open_low_l0_dma` refuses `allow_uav` outright (no heap opened); `card_l0_dma_allows` re-checks `!allow_uav`, `!changes_only`, `!send_changed`, `!written`, bounds. | **KEPT** (CODE) | `l0_dma_refuses_anything_a_shader_writes` — `allow_uav`, `changes_only`, `send_changed`, `written` each must fail if the gate is dropped. |
| **BAR1 (small BAR caution, `NATIVE-ARCH-LESSONS.md`)** | Placement takes `min(1 GiB, budget/4)` (own cap) and the existing card-copy cap and the "keep a fifth of the budget free" rule; a failed allocation falls back to the two-sided copy. | **KEPT** (CODE) | `wc_bar_falls_back_over_the_caps` — one byte over either cap must fall back; `wc_room_ok` has no overflow. |
| **L0_DMA CP-A25** (the direct copy reads title memory when the submission runs, not at prepare) | Weaker than `SEND_OWN`: a title store after the submit call reaches that submission for a DMA'd run. Off by default; the header says so. | **KNOWN WEAKNESS**, reasons in the code header | A/B picture check; no device-free must-fail. |

## Must-fail controls (shown, `cargo test` via the lock; see the check line in the WORKBOARD)

- `shadow::fox_zerocopy_tests::wc_bar_places_only_read_only_write_combined_buffers` —
  `allow_uav=true` / mode 1 / mode 2 / outside write-combined memory → unplaced. Fails if the UAV
  or class gate is removed.
- `shadow::fox_zerocopy_tests::wc_bar_falls_back_over_the_caps` — one byte over `BAR1` or over the
  card copies' cap → fall back; `u64::MAX` does not wrap into room.
- `shadow::fox_zerocopy_tests::l0_dma_refuses_anything_a_shader_writes` — each of the four
  conditions alone refuses.
- `host::send::tests::l0_runs_take_no_upload_room_and_refused_runs_do_not` — with the gate yes, a
  long run takes no upload room and is not a pair; with the gate no, every run goes through the
  upload buffer; short runs stay pairs either way. Fails if a refused run is sent straight.

## Prepared A/B (not run; MAX's gate)

Three ab.py experiments in `tools-ab/`, same spot/settings, one launch each, launched A→B→A→B
(ABAB) by MAX, all at 256 lists and the heavy spot as a second pair; the first phase of every launch
is the switch off:

- `exp-fox-wcbar-off-shop.json` — `VICTORY_WC_BAR=0`
- `exp-fox-wcbar3-shop.json` — `VICTORY_WC_BAR=3`
- `exp-fox-l0-off-shop.json` / `exp-fox-l0-shop.json` — `VICTORY_LOW_L0_DMA=1`

Read the frame line's `card copies`, `preparing`, the new `L0_DMA per frame` line (MB/runs and the
buffers opened), and the log lines `VICTORY_WC_BAR=3: … mapped on the card`. The L0 arm is expected
to show **0 MB and 0 buffers opened on the default route** (see above); if it does, the arm is a
no-op and says why. Pictures: faces, hair, glass/exposure, and the 32-list stretch spot — a
glitch that A lacks ends the arm.

## Checks run

Quote the tool's line in the WORKBOARD; `python -I tools/check.py build-fox-zerocopy --base e9129ed77`.

## What was not done

- No game run, no eye, no exe measured; the A/B is prepared only.
- No xmem `MEM_PRIVATE|MEM_WRITE_WATCH` conversion (see above), so L0_DMA is not expected to light
  up; no card-level test of the direct `CopyBufferRegion` path was possible without a run.
- The placed copy's WAR under relay (CP-A25) is unproven and needs either the A/B's picture check or
  the per-flight ring before default-on.
- `wc_mapped_for`'s `BAR1` cap is a budget, not a query: the driver's upload-heap size is not
  exposed by DXGI; a small-BAR driver refuses the allocation and we fall back (logged).