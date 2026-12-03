# READ-CENSUS-1: a live census of our own title-memory readers (VICTORY_READ_CENSUS)

Branch max/ringbook in build-ringbook, one commit ab93ada59 on a8de06b58
(HOMES-2). check.py vs 4030004c9: NO NEW FAILURES; unified_back 6/0, keep_left
0/0, shadow 111/0, inplace 15/0, replan 23/0, lock 158/0, smoke 336/0,
foxcopyup 4/0; log check-logs\20261202-125302-build-ringbook.log.
Switch `VICTORY_READ_CENSUS=1`, launch only, diagnostic, default off (unset:
[`record`], [`cover`], [`uncover`] return before any lock, `asked` is None, and
the frame line is not printed: the old path, byte for byte).

Sources used first: graphify-code (host/read, copy_mapped, descriptor, texture,
land, shadow entry points), graphify-kit (GPU memory read/protection, silent on
host reads: this is a host limit, not a console rule), graphify-notes
(READCOUNT-1, HOMES-2, memory-at-the-source Way 1 step 3). Exa NOT connected;
nothing here needed it (host behaviour only).

## Why

HOMES-2 stage 2 places a CPU-writes/GPU-reads title buffer's host copy in card
memory the CPU maps, so the prepare thread's upload copy is gone. Its census
gate was the reader probe's learned file (`VICTORY_UNIFIED_READ_BLOCKS`) alone:
a snapshot of one run that says nothing of our own read paths (descriptor
translation, refresh copies, textures) and nothing of a site a later run
reserves. Without a live census most portions are `CensusBlind` and nothing is
placed. The reference doc (Way 1 step 3) asks for exactly this: a per-class
list of our code paths that read title memory, and proof of no CPU read per
portion.

## Entry points instrumented

Every call records the title range into the census ([`crate::readcensus::record`]):

- `host::read_into` (host.rs:16026): the kernel read of title memory. All its
  callers are covered: descriptor translation (descriptor.rs, descriptor/host.rs,
  deser.rs, pipeline.rs, resource.rs), draw and indirect constants, list and
  queue reads, book probes, shadow compares and land merges, texture reads
  through the kernel.
- `host::copy_mapped` (host.rs:15891) with the title as the source
  (`title_dst` false): refreshes of host copies, `texture::with_title` and
  `fill_plane`, inplace probes, memory probes, copykeep. With the title as the
  destination it writes title memory and reads ours, and marks nothing.
- `texture::Staging`'s in-place refresh (texture.rs:1585): the one direct slice
  of title memory in the texture path (the `VICTORY_TEXTURE_COPY` off path).
- `host::read_there` is covered through `read_into` for each run it reads.

`host::read` itself (the inner kernel call, host.rs:16093) is not instrumented:
copy_mapped with a title destination calls it to write title memory from our
buffers, so a blanket hook would mark our own memory. Its title-source callers
are the two entry points above.

## Semantics

- A read marks the 4 KiB pages it touches, but only the part of the range that
  lies in a watched title range. A read of our own memory (a descriptor heap of
  ours, a staging buffer) is not a title read and marks nothing.
- `cover(a, b)`: the census watches a title range from now on. `memclass` calls
  it for every fresh reservation (`title_memory_protection` with reserve true)
  while the census is on, and `uncover` when the reservation is released. This
  is the coverage window: the union of reservations the census saw from their
  creation, cut where a range is released or re-reserved.
- `census_read(a, b)` (and `asked`, which is None when off):
  - `Read`: any 4 KiB page of `[a, b)` is marked (a read wins over coverage);
  - `Clear`: every byte of `[a, b)` lies in the watched window and no page is
    marked;
  - `Blind`: anything else (not watched, or half outside).
- Combination in `memclass::read_census`: live Read wins; a learned read block
  wins; then the live answer (Clear or Blind, so a learned clean cannot stand
  in for live coverage); with the census off, the learned file alone answers as
  before.
- Home placement still asks `memclass::read_census`; nothing in its rule
  changed. A portion our readers touched is `CensusRead` and refused
  (fail closed); a watched unread portion is `CensusClear` and may be placed.

## Counters and frame line

`read census per frame (VICTORY_READ_CENSUS=...)`: reads of title memory by our
code a frame, MB, pages marked read a frame (and pages in the run), the home
portions asked of it (read, clean, blind), and the watched MB in how many
ranges. A separate line, after the home line; the home line's own fallbacks
(census read, census blind) stay as they were.

## Lock order

The census locks are leaves. `record` takes the watched ranges read lock, then
the pages lock when a page is new; it never takes another lock while holding
one. `census_read` takes the pages lock, releases it, then the watched ranges
lock. `cover`/`uncover` take the watched ranges write lock only. `cover` is
called after `memclass`'s records lock is dropped; `read_census` is called under
the buffers table lock (home::wanted), which is table -> pages/cover, the order
every other path already has. No new cycle.

## Cheapness

Off, one `OnceLock` look per read entry point. On, a read outside the watched
ranges costs one watched-range read lock; a read inside costs that plus a pages
read lock, and the pages write lock only when a page is new (a page already
marked allocates nothing). Counters are relaxed atomics. Diagnostic only: the
looks are not free, so a census run's frame time is not a performance measure.

## Tests (all single-threaded)

- readcensus 5/5: a read marks its pages and wins over coverage; coverage is
  needed for clear (half outside is blind, a released range is not watched);
  off records nothing; a read outside the watched ranges is not a title read;
  a live read overrides the learned clean and a learned clean cannot stand in
  for live coverage.
- home 5/5: the existing four plus `home_refuses_a_portion_the_live_census_read`
  (a watched unread portion is eligible, a portion a reader touched is
  `CensusRead`, MUST FAIL if the live census is not consulted).

## Residuals (which readers remain uninstrumented)

- `crate::lazy` page fill reads title pages with `safecopy::copy` directly
  (lazy.rs:552) in the mapping-change path; not instrumented (fault-path lock
  not taken on).
- `crate::inplace` byte compares read title memory directly (inplace.rs:956;
  2130 is a test).
- `crate::titlewrite` compares title bytes directly (titlewrite.rs:263, 282,
  300).
- `crate::memory` reads title words directly (memory.rs:766).
- DirectStorage (`victory-hle` dstorage) reads a title source by plain loads
  later in the decoder (READCOUNT-1 lists it); not instrumented.
- Shadow's `card_held` reads the copy's CPU side (ours), not title memory; the
  compare's title read goes through `read_into` and is covered. Land's fetch
  reads our mapped readback buffer, not title memory; its merge's title read is
  `read_into` and is covered. Descriptor host reads go through `read_into`; the
  one direct slice (descriptor/host.rs:3750) is test-only.

A reader that copies with plain loads outside these sites would not be seen; it
is the same limit READCOUNT-1 C4x names. For the home gate the fail-closed
direction is the learned file plus the live census; an uninstrumented reader
is a residual, not a licence.

## Not done

No game run, no exe, no push, no Coz A/B. A census run (with
`VICTORY_HOME_REBAR=1`) is the next step to see how many portions come out
clean.