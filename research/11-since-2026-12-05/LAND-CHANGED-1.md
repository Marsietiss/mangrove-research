# LAND-CHANGED-1 (written by the reviewer from the commit; the author ran out of quota before writing this note)

Commit `e67df0d50` on `max/land-changed` (worktree `build-land-changed`), base `b4ea9748c`. Not pushed. Exe `rel045-dev2-check\cause-b1-rev\play-coolfox\victory-landc-8D675724.exe` (built after the commit). Check: `check-logs\20261205-204008-build-land-changed.log`, NO NEW FAILURES (arch2 71/1 known). Review: `LAND-CHANGED-REVIEW-1.md`.

## What it is for
The copy-back landing lands a whole 64 KiB piece when the card's compare flags it, and merges it against the CPU side (`held`): every dword where the card's bytes differ from `held`, outside the dirty/sent notes, is written into title memory. If the title stored into that piece after the card's hash point and the store was taken into `held` with no note, the card's older bytes go over it (put-back, contracts README sec 5 row 30; RING-PUTBACK-1.md; MAX's lead for the stretched NPCs of runs 201152 / 201921, `UNIFIED_BACK=0`). This commit lands only the 4 KiB pages the card's compare found changed.

## Switch
| `VICTORY_LAND_CHANGED` | what happens |
|---|---|
| unset / `0` (default) | off. Shader compiled with `LANDC 0` is byte-identical DXBC to the old one (reviewer compiled old and new, 4 builds: WIDE 0/1 x BATCH 0/1, identical); buffers the old sizes; no extra work on the landing. |
| `count` | the wide compare also keeps a hash per 4 KiB title page and writes a page mask; counters and the put-back probe run; landing as before (whole pieces). |
| `1` (or `on`) | as count, and the landing pushes only the runs of changed pages. |
Launch-only. Needs `VICTORY_COMPARE_WIDE=1` (Play-mangrove.cmd sets it) and the relay landing. Without wide, or with `VICTORY_FLIGHT_CAPTURE`, the masks trip off (said once, whole pieces land as before).

## Mechanism (CODE)
1. Shader (`CARD_COMPARE`, `#if LANDC`): each 16-byte load adds `page_mix(address, value)` to its title page's accumulator by xor (page = `((offset + skew) >> 12) & 15`, so by TITLE page). 16 page hashes (16 bytes each) per piece are kept in the hash buffer after the piece hashes, from byte `((size >> 16) + 2) * 16`, 256 bytes per piece. Same store rules as the piece hash: mode 0 stores, mode 1 compares only, mode 2 compares and stores. A page mask (bit per page) is written a dword per piece at the flag's dword + 1 MiB (the results buffer is twice as large).
2. `relay_card_back` (host.rs): for each flagged piece it reads the mask, unions the masks of all flights landed together (`landc_at`), falls back to the whole piece when the piece was not flagged by that flight (fetched for another reason), when the mask is empty inside the landed range, or when no mask exists. With `1` it then cuts each piece into runs of changed pages (`landchanged::split`) before the fetch; unchanged runs are not fetched (unless the fetch check is on, then the pieces come down whole and only the merge is cut).
3. Positive control: every 128th flown wide compare call plants one page (rotating) in group 0 of each dispatch: the piece is flagged and the page is in the mask with a marker (bit 31, bits 16-20). The host checks that every planted mask read holds its page.
4. Put-back probe: a sample of at most 32 unchanged pages per landing is compared with `held` outside the dirty/sent notes before the merge (`Shadow::card_putback_probe`): the bytes the old path would write over title memory.
5. Line: `LAND-CHANGED per frame (VICTORY_LAND_CHANGED=..., masks in use|TRIPPED)` on target `victory_gpu::host`, with the frame-rate line.

## Tests in the commit (all pass; reviewer re-ran 7 of 7)
`warp_landc_card_compare_masks_the_pages_the_card_changed` (WARP conformance of the masked shader: skew 0 and 0x1010, title-page bits, mode 1/2 hash points, page edges, change-back, plant marks; must-fail: no change gives an empty mask); `landc_keeps_title_stores_on_pages_the_card_did_not_change` (host-GPU canary, old whole piece loses the title store = witness, cut keeps it and still delivers the card write, probe counts that page); `landchanged::tests::*` (parse, page bits, split covers once, plant decode, all-pages mask). Author's mutations m1-m5 each fail a named test. NOT tested: the relay's gather/union/fallback wiring (reviewer's mutations of it survive).

## Cost as measured by the author (reviewer re-ran: confirmed)
`card_compare_costs` on the RTX 5080 (only with `VICTORY_BENCH_CS` set to a source with `#define WIDE 1` and `#define LANDC 1`; the in-tree default compiles the narrow shader): bandwidth-bound passes equal (4000 pieces 0.34-0.38 ms old, 0.36-0.37 new), about +0.4 us per small pass (80x5 passes: 0.39 -> 0.54 ms). Hash memory grows 17x (16 -> 272 bytes per 64 KiB of copy).

## What stays unproven (with its limitation label)
- That the put-back on pages the card did NOT change is the cause of the stretched NPCs: **U_Lim** (no run yet; the probe and the eye test decide).
- Put-back inside pages the card DID change (the merge still writes older card dwords over un-noted title dwords there) is not removed: **I_Lim** (a dword-level pre-image or noting of title stores would do it, at a cost).
- A card store of the pre-image's value onto a page the title wrote meanwhile is kept as the title's (LD-A15 SILENT): **U_Lim** whether any title relies on the other outcome.
- Net milliseconds (card, CPU, fetch) in a real frame: **U_Lim**, not measured; no timing in the line.
- No H_Lim is claimed or found.
