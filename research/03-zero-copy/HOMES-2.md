# HOMES-2: memory at the source, stage 2 (VICTORY_HOME_REBAR)

Branch max/ringbook in build-ringbook, one commit on 606e4e3fe (ring-book stage 1).
Switch `VICTORY_HOME_REBAR=1`, launch only, default off (unset: the old path, byte
for byte: [`home::wanted`] returns before any lock or counter).

## What it does

A title buffer the CPU writes and the card only reads gets its host copy in card
memory the CPU maps (`D3D12_HEAP_TYPE_GPU_UPLOAD`, the Resizable BAR), through the
same buffer and caps as `VICTORY_WC_BAR=3` (`shadow::wc_mapped_for` /
`wc_mapped_buffer`). The copy has no CPU side and no card side: the refresh writes
the title's changed pages straight into the mapping, so the prepare thread's copy
up to a card side (and the compare, and the hash) is gone for that portion. One
bus copy replaces two.

## Placement rule (per buffer; every portion must qualify)

`crate::home::classify`, in order:

1. `!allow_uav`: the resource has no ALLOW_UNORDERED_ACCESS, so no shader byte can
   land in the copy (LD-A1; the WC_BAR gate, unchanged).
2. Every 4 KiB piece of the buffer is `WC` or `GPU_RO` in `memclass` (the title's
   `XMemVirtualAlloc` protection): memory the CPU writes and the GPU reads, never
   memory whose GPU writes the CPU is meant to see. Any other piece
   (`coherent`, `noncoherent`, `cpu-only`, `uncached`, `unknown`) refuses the
   whole buffer (fail closed; a copy cannot be split between homes).
3. The ring book (`VICTORY_RING_BOOK`) is on: it is the placement profile. With it
   off nothing is placed (the ring could not be told apart from anything else).
4. The read census is `Clear` for the whole buffer, and no chunk the ring book
   booked overlaps it (our list translation reads the upload ring's descriptor
   tables; the ring stays in the PC's memory, as the doc says).

Placement is counted only when the buffer is actually made; a copy abandoned
because the registration was replaced gives its room back with the WC_BAR path.

## The census gate (fail closed)

`VICTORY_UNIFIED_READ_BLOCKS` (the reader probe's learned file) now also reads its
site lines: `clean 1 <memtype> <len> <ordinal>` (probed, no read) and
`read 1 <memtype> <len> <ordinal>` (read somewhere). A fresh reservation whose key
a `clean` line names and whose block list is empty is noted in `CENSUS_CLEAN`;
`memclass::read_census(a, b)` returns:

- `Read`: a `blocks read` span overlaps `[a, b)` (a read block wins over coverage);
- `Clear`: every byte of `[a, b)` lies in a clean reservation;
- `Blind`: not covered (no file, no line for the site, part outside a clean
  reservation, or a `clean` line contradicted by blocks listed, which is taken as
  read).

A `clean`/`read` line with no `blocks read` list is not clear: only `clean` with no
blocks certifies. Without the file, every portion is `Blind` and nothing is placed.
This is the STOP condition of the brief: the census as available in this tree
cannot prove no CPU read without the probe's file, and the code never places blind.

## Counters (frame line, `home::line`)

`homes per frame (VICTORY_HOME_REBAR=...)`: portions placed and MB placed (their
host copy has no card side: the upload copy is gone), MB of title memory written
into them a frame (the bus copy that remains), and fallbacks: shader-writable,
other memory class, no ring-book profile, census read, census blind, our reader (a
booked ring chunk), no room (the card caps).

## Which portions qualify today

- A `GPU_RO` buffer (protection like 0x1404) in a reservation the probe found
  clean. This is the class `VICTORY_WC_BAR=3` does not cover.
- A `WC` buffer in such a reservation when `VICTORY_WC_BAR` is not 3 (with 3 on,
  the WC path takes it first, as before).
- Not the upload ring (booked chunk or its own census read), not the 1.3 GB
  private heap in today's census file (its site line says `read`), not anything in
  a reservation the probe never covered.

## Residuals

- Our own readers: only the ring book knows them here. The placement keeps the
  title's memory in place (only the copy moves), so our translation still reads
  title memory at PC speed; the ring is excluded anyway.
- The census is a learned file from the probe (contributor tree); ours has no live
  read probe, so a new scene/site needs a new file. Until then those portions fall
  back (counted as census blind).
- The refresh still reads the title's changed pages and writes them over the bus
  (about 40 MB/s class reads are avoided, bus writes are not). The removed copy is
  the card-side send and its compare/hash.
- `wc_mapped_for`'s cap stays `VICTORY_WC_BAR_MB` (1024) and a quarter of the card
  budget; home placement shares it.
- No game run, no exe, no Coz A/B in this stage: the prep_copy lever is only
  expected to move if the placed bytes are a real share of the copies.