# ALIAS extra-buffer A/B: pool view copies served without copying (measured win, 2026-12-04)

Authored for the 2026-12-04 research sync from the
WORKBOARD line "01:1x MAX: ALIAS EXTRA-BUFFER A/B = MEASURED WIN (user-relayed, parallel session)".
No workspace note, run id, commit or switch name for this A/B was recorded at sync time; the numbers
below are the relayed board figures, not a re-measurement. Labels: MEASURED (relayed A/B), mechanism
CODE as described on the board. One PC, one card (RTX 5080), one scene; nothing here generalises.

## The problem it removes

Pool view copies: structured views with strides 1580 B / 76 B / 100 B / 28 B, 415-540 MB/s, about
20 MB/frame, all copied and synced per view (the view_home / shadow::exact route; raw views measured
0.0 MB/s). Context in this archive: the two-copy hypothesis mined from the community corpus
(FLUXER-CORPUS-1, a view that cannot start 16-aligned gets its own exact copy) and the TREE-TWOCOPY-1
count stage. This A/B is the fix side of that thread for pool views.

## The mechanism (as relayed)

Extra buffers over the SAME pool heap, each starting a multiple of 64 KiB in, with the offset chosen so
the view begins on an element boundary: the alignment/stride modular-arithmetic insight (the buffer
start satisfies the allocation alignment and the element-boundary congruence at once). Nothing is copied
or synced for those views. `view_home` uses an extra buffer instead of `shadow::exact`, behind a
default-off switch (name not recorded on the board line). Reads are as safe as other pool in-place reads
(RING_HOLD=2 context). A shader-offset translator variant (view at the aligned-down address, shader adds
the offset) would cover raw views too, but raw views measured 0.0 MB/s, so it was not needed.

## The A/B (44 frames/side, x4 alternating launches)

| arm | frame ms | preparing ms | CPU copies ms | card ms | idle ms |
|---|---|---|---|---|---|
| aliases-on | 36.9 | 20.9 | 8.2 | 28.8 | 9.4 |
| aliases-off | 37.7 | 22.8 | 10.4 | 28.3 | 10.4 |

Deltas: CPU copies **-2.2 ms**, preparing **-1.9 ms**, frame **-0.8 ms**; card time UNCHANGED. Most of
the CPU saving becomes card idle (-0.7 ms) because the card at ~28 ms is the limit. Cost: 8-16 extra
buffers per run, 0.4 ms to make, ~120000 views served, **0 fallbacks**.

## How to read it

- This is the CPU-credit half of zero-copy realized: a whole copy category (pool view copies, ~20 MB a
  frame) stops being copied and synced. The frame gain is small because the arm is card-bound, matching
  the prediction; it is not a card-time win and must not be quoted as one.
- Consistent with the standing cautions: redundancy is not a ceiling, and a CPU-side saving on a
  card-bound frame shows up mostly as idle. Credit the removed machinery (the per-view exact copies and
  their sync), not only the -0.8 ms.
- The A/B is a measured win as relayed (alternating launches, matched frame counts per side), but the
  archive holds no run id, excerpt, commit or switch name for it yet. Until the parallel session hands
  back, treat the figures as board-relayed, not independently re-verified here.

## Open

- Record the run id, commit, branch and switch name; add the excerpt to evidence/runs when available.
- Whether the extra-buffer route composes with the ARCH-1 section route and the read lease (untested).
- Raw views stay on the old route (0.0 MB/s measured, so no prize there now).

Class: no limitation claim is made by this note; no new H_Lim. The only H_Lim in the archive remains
PB-13 (see SYNC-2026-12-04.md, section 5).
