# PLACE-GARLIC-2: class 2 in the card's memory, the CPU mapping at the title's address (2026-12-02)

Branch `max/ringbook` in `build-ringbook`, one commit on 4161445d4 (PLACE-ONION stage 1).
Switch `VICTORY_PLACE_GARLIC` (launch only; unset = 0 = the old path byte for byte).
No game run, no exe, no push (the brief's gate).

## What it does

For a fresh, write-combined class-2 reservation or commit (console protection 0x2404, at an
address of our choosing), the HLE answers with a `D3D12_HEAP_TYPE_GPU_UPLOAD` buffer's CPU
mapping, and the address it returns to the title IS that mapping's address. So the title's VA
is the mapping, by construction: this is the contributor's line "the HLE chooses the class
base addresses, so it answers class 2 with a GPU_UPLOAD heap's CPU mapping" (`ref/fluxer-
messages/files/20-memory-placement.md` section 5, measured on a 5090 with `d3d12-rebar-probe`).
The title's WC stores go over PCIe into VRAM; the card reads and writes that same memory; the
shadow path serves the region from the placed buffer (`Shadow::placed_card`), so nothing is
sent, compared or landed for it and no per-frame upload copy stands in for it. A later commit
inside the placed reservation is served by the same memory (`garlic_holds`).

The placement book records each home as `home garlic-rebar-at-va` (address, bytes, site RVA,
class) and every refusal with its reason.

## The VA-block rule

`install_va_block` reserves every FREE VA range from the title's window top (128 GiB, 2^37) to
the top of the user address space, once, before the process's first host-visible heap and
before the device, and never for a moment around either. It runs at the first class-2
reservation the census found clean (`garlic_reservation`), which the log puts about 0.7 s
before the title's own device; with nothing clean in the file it does not run at all. Why: the
driver chooses a GPU upload buffer's CPU mapping, its arena is pinned where the first
host-visible heap makes it, and the measured arenas were at 1.0, 1.06 and 2.3 TiB, above the
title's window. Blocked above, the arena has nowhere above to go. The block starts at 128 GiB,
not the contributor's 1 TiB: OUR title's window is 2^37 (the shaders' by-address directory ends
there and title memory above reads as zero, #218), so 1 TiB would leave a driver mapping
between 128 GiB and 1 TiB unusable.

MEASURED on the 5080 (the ignored card canary, three runs, 2026-12-02):

| block | driver's mapping | adoption |
|---|---|---|
| 1 TiB..8 TiB | outside the window (refused, address not then printed) | NotAtVa |
| 128 GiB..8 TiB | 0x800850b0000 (8.0005 TiB), just above the block | NotAtVa |
| 128 GiB..top (27 ranges, 127.9 TiB) | **0x1f44440000 (125.07 GiB)** | **PLACED** |

With the full block the canary adopted the mapping as the title's address and every byte of a
1 MiB CPU store through it reached the card (0 of 1,048,576 differ, read back through a copy on
a queue and a fence). The at-VA claim of the design holds on this driver, but only with the
block reaching the top: the driver follows the block, it does not fall below it.

Top of the block = the top of the user address space, and it must be: measured below, an 8 TiB
top merely moved the driver to 8.0005 TiB. The price is that the thread stacks the system makes
afterwards come from below 128 GiB (unvalidated for the title's own threads across a boot).
The adoption check does the rest: a mapping that still lands outside the title's window (last
valid byte = the window's `highest`, 2^37 - 1 for the title's request, because the shader
by-address directory reaches 128 GiB) is refused as `not at VA` and the copy path of today
stands, counted.

## The read-census gate (fail closed, and measured)

Placement is REFUSED unless the reader probe's learned file names the site clean
(`crate::memclass::learned_site_before`, keyed by the site the upcoming
`title_memory_protection` will get: memtype = flags & 0xff, length, next ordinal). A site the
file names `read` is refused and counted; a site the file does not name is refused as blind
(nothing is known of who reads it).

This is not timidity. The contributor's package (`W\ref\wt-memory-source-20261202`, their
`memory-at-the-source.md`) and MAX's cross-session note of 2026-12-02 measured the title's WC
upload ring (site RVA 0x1e8649f, ~185 MB, class 0x2404) in PC memory at 35 -> 25 ms frames, and
the same ring in CPU-mapped card memory at 814 ms frames: OUR list translation reads the ring on
the CPU, and CPU-mapped card-memory reads crawl at about 40 MB/s. The 1.3 GB WC region
1e1d4db (shader-written many times a frame, no CPU reader pattern of the safe kind) likewise
stays on the copy path. On today's learned file (`attr-learned-6.txt`: one site, memtype 0x83,
length 0x4fd00000, ordinal 0, status `read`), the big 1277 MB class-2 reservation is refused as
`census read`, and the ring and 1e1d4db as `census blind`; nothing is placed in this rig's game
until the reader probe yields a clean line for a CPU-write-only pool. That is the correct,
fail-closed outcome for this measured design; the ring's real win is the host-open path
(placeonion/ring sites), which is the peer's integration, not this switch.

## Counters (placement book, every 10 s with VICTORY_PLACEMENT_BOOK=1)

homes and bytes, per-home address/site/class, then refusals: not the class, census read, census
blind, device/driver refused, not at VA (outside the window or off a 64 KiB line), over
`VICTORY_PLACE_GARLIC_MB` (default 4096); commits served, asks served, let go; VA block ranges,
MB and refusals.

## Tests (victory-gpu lib)

- `only_a_mapping_in_the_title_window_on_a_page_line_is_adopted`: the adoption rule, pure;
  MUST FAIL a build that drops the window or alignment check (the window's last byte is 128 GiB
  - 1; a wrapping end is refused too).
- `a_placed_region_serves_its_asks_and_lets_go`: the book serves in-range asks at their offset,
  a commit inside the placement is served, an ask before or past the end falls back, and a free
  removes the home; MUST FAIL on out-of-range serving or a kept home after free.
- `the_onion_class_is_turned_down_here`, `only_the_write_combined_class_is_asked_for`: the class
  gate and its counting.
- `a_site_the_census_did_not_find_clean_is_refused`: the census is asked before the device and
  its refusal is counted; MUST FAIL a build that places without it.
- `with_the_switch_off_nothing_is_done`: default off, no counter, no book, no host.
- `card_the_mapping_lands_in_the_title_window_and_reaches_the_card` (`#[ignore]`, real adapter,
  run alone): the VA block is installed, the driver's mapping is adopted as the title's address,
  the book serves at the title VA, every byte of a 1 MiB CPU store through the mapping reaches
  the card (read back through a copy on a queue and a fence), and the book holds only WC homes
  (onion unaffected). MUST FAIL if the mapping is outside the window or any byte does not reach
  the card. RUN on the 5080 2026-12-02: PASS with the full block (see the table above); the
  first two runs printed `GARLIC CANARY SKIP: ... NotAtVa` with the refused address and passed
  nothing, which is the fallback, not a failure.

## Residuals and their labels

- The device is made at the first class-2 fresh commit the census found clean (about 0.7 s
  before the title's own device call, per the 11-29 log). Unvalidated in a game: a driver
  refusal or a create-time call back into the host would show on the first run. `U_Lim` (not
  measured), and no run was permitted here.
- The block forces the driver's arena under 128 GiB (measured on the 5080 above), and the HLE
  then adopts the mapping's address as the title's; a driver that ignores the block or refuses
  falls back and is counted. `I_Lim` (a different driver or the Vulkan placed mapping could do
  it another way; this driver is measured).
- The block reaches the top of the user address space (it must, measured above), so the thread
  stacks the system makes afterwards come from below 128 GiB. The canary creates the device,
  the driver's threads included, after the block and runs; the title's own threads through a
  boot with the switch placing are unvalidated. `U_Lim`, and the reason the switch stays off by
  default.
- The block's own cost: the canary spent 8.4 s in the block, device, 1 MiB store and readback
  together (a refused mapping skipped all of it in 0.21 s); the block's share is unmeasured and
  is boot-time only. `U_Lim`.
- A driver that maps its arena at a fixed address, or refuses when the top is blocked, falls
  back to the copy path (the block is installed only when a site is actually placed, so a run
  with nothing clean never blocks). `I_Lim`.
- WC store ordering to VRAM before the submission that reads it: the 5090 canary proved it for
  this driver in the small (CPU store, then a queue signal and wait, 0 of 1 MiB differ); the
  in-game ordering at frame scale is unvalidated. `U_Lim`.
- The runtime's zero initialization is relied on (no CREATE_NOT_ZEROED flag), as VirtualAlloc
  zeroes; unvalidated in a game. `U_Lim`.
- While the mapping stands, the title cannot decommit, free or protect those pages (error 87),
  as with an onion heap opened in place. The class-2 heaps are made once at boot in what we
  know. `I_Lim`.
- The census gate means no placement at all on a file with no clean line. That is deliberate;
  the alternative (placing blind) is the measured 814 ms regression. `I_Lim` (needs the reader
  probe on the intended CPU-write-only pools).
- The site key is peeked before `title_memory_protection` records it, so two fresh WC
  reservations of the same (memtype, length) made concurrently see the same ordinal and the
  same line. Fail-closed while the line is read or absent (both refuse); with a clean line,
  both siblings would be placed under it. The title's boot allocations are effectively serial
  in what we have seen; `I_Lim`, and it only bites once a clean line exists.
- The block is installed inside the first placable reservation; a host-visible heap made
  concurrently by another thread before it would pin the arena first (then NotAtVa, counted).
  `U_Lim`.

## Verify (on the commit)

    python -I tools/check.py build-ringbook --base 4030004c9

- 17:51 CHECK build-ringbook 3377c07db vs base 4030004c9: unified_back 6/0; keep_left 0/0; shadow 121/0; inplace 15/0; replan 23/0; lock 159/0; smoke 336/0; card_steps 24/0; foxcopyup 4/0; NO NEW FAILURES; log check-logs\20261202-174836-build-ringbook.log

The placegarlic unit tests are not in any check.py group's filter; run them alone:

    cargo test -p victory-gpu --lib -- --test-threads=1 placegarlic::tests

6 passed, 0 failed, 1 ignored (the card canary, run alone as above). Suggest a `placegarlic` group in tools/check-groups.json (paths `crates/victory-gpu/src/placegarlic.rs`, filters `placegarlic::tests`) so the next check covers them.

## Not touched

Onion stage 1, the stream pool and textures (the garlic hook fires only for a fresh 0x2404
commit at an address of our choosing; the 1790 MB 64 KiB-page placeholder has no MEM_COMMIT and
falls through as before). No kit text; no XCL code.