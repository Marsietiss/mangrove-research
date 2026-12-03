# ZEROCOPY-SECTION-HOLDER: how the 41 % stops being copied back (2026-12-01)

Design only. No code, no build, no run, no commit, no post.

Labels: KIT (the console contract, by contract id from `W\docs\contracts\`, kit GDKX 10.0.26100.9661, our words),
MEASURED (our run or our code as read), THEIRS (not checked by us), DESIGN (the proposal), GUESS.

Code lines: `S\` = `W\build-ondemand\crates\victory-gpu\src\` (branch max/ondemand, head e5f94b442 = release line
d4d0f46df + the land-on-demand port). The code graph is a snapshot of the release line and does not hold the port
(`others_hold_any`, `section_page` are not in it); every line below was read in `S\`. Confirm again in the worktree
that is edited.

The row this is about (MEASURED, WORKBOARD 12-01 01:12, 02:34, 02:38): 10.8 MB, 10.4 ms, 622 pieces a frame land in
section pages; every such page is at 3 or more title addresses; the port of land on demand holds 0 blocks.

---

## 0. The answer in short

1. The port holds nothing because two of its tests exclude each other on any page shown at 2 or more addresses
   (section 1.4). It is a fault of the test, not a property of the title. All in-scope pages are such pages.
2. Recommended: option B, a **page holder**: the port's slot becomes one record per physical page (section,
   offset), with one owner copy; every other copy over the page is brought current from the owner before a
   submission uses it. Built in levels on the existing port.
3. Level 1 (test fixed, 64 addresses) reaches about 29-34 % of the row (GUESS from block counts). Level 3 (follow on
   the card by section page) up to about 72 %. Writer hand-over up to about 84 %. The rest needs 4 KiB units or
   option D.
4. One count run comes first. It prints pages against copies, uses through other copies, and CPU touches of
   would-be-held blocks. Nothing is held before its bars are met.
5. It does not fix the stretch at 256 by itself: the memory the stretch reports name is the private write-combined
   allocation, which this design does not cover (section 6).

---

## 1. The facts

### 1.1 How a host copy is keyed (MEASURED, code)

- A copy is a `Shadow`. Title buffers: `BUFFERS: BTreeMap<(start address, resource), Entry { end, shadow }>`
  (`S\shadow.rs:8601-8613`, filled by `register` `:8680`). Windows outside buffers: `LOOSE: BTreeMap<(start, len), Arc<Shadow>>`
  (`S\shadow.rs:9310`, cells of `WINDOW` = 4 MiB `:9011`).
- A lookup is by title address only: `lookup_with` walks back from the address among the 64 entries that start below
  (`S\shadow.rs:8828-8870`). No key holds a section or an offset.
- So the unit is "one copy per title buffer address range". Two title buffers over two addresses of one physical
  page are two copies, each with its own card buffer, CPU side and twin.

### 1.2 How the section page of a title address is found (MEASURED, code)

- `Views.views: BTreeMap<address, (len, section, offset)>` and `Views.pages: BTreeMap<(section, offset of the 64 KiB page), Vec<title address>>`
  (`S\inplace.rs:375-386`), filled by `title_memory_view` (`S\inplace.rs:430-441`), emptied by `views_gone` (`:464`).
- Address to page: `section_page` (`S\inplace.rs:454-459`). Page to all addresses: `pages_of` (`:539-549`),
  `shown_elsewhere` (`:516-535`, pages at 2 to 64 addresses only: `watch::MANY_VIEWS` = 64, `S\watch.rs:4316`).
- Our own unguarded view of a whole section: `beside` (`S\inplace.rs:671-699`). Our address of one page plus its
  title addresses: `beside_page` (`:707-728`). It returns `None` above 8 addresses (the array `[usize; 8]`, `:719-720`).
- Page-mapping copies are real views in our process: `map_alias` (`W\build-ondemand\crates\victory-hle\src\modules\xmem.rs:1769`),
  called for the title's batch call (`S\queue.rs:1312`). So their destination addresses are in `Views.pages` like any other.

### 1.3 What makes two copies "cover the same bytes" today (MEASURED, code)

Two different cases. The layer knows the first and has no record of the second.

- **Same address.** Two copies whose spans overlap in title addresses (a buffer and a window, two buffer objects).
  Found by `others_hold` (`S\shadow.rs:8716-8729`): any other copy among the 256 that start below, or a window.
  The card-to-card path knows this case: `under_others` (`S\host.rs:5093-5133`) cuts by title ranges, and
  `plan_from_writers` (`S\host.rs:10794-10870`, `VICTORY_REFRESH_FROM_WRITERS`, off by default) copies writer to
  reader on the card by title address.
- **Other address.** Two copies at two title addresses of one section page. Nothing links the copies. The only
  link is in the guards: `watch::elsewhere` (`S\watch.rs:1384-1389`) asks `shown_elsewhere`.

Where a landing of one copy makes the others refresh:

1. The eager landing merges a fetched piece into title memory, through our view when there is one:
   `land::piece_at` (`S\land.rs:704-815`).
2. At the end of the job `Notes::flush` (`S\land.rs:649-676`) calls `watch::landed_beside` (`S\watch.rs:3383-3415`).
3. `landed_beside` notes the block as written in the journal at its own address and, whole, at **every other address
   of the page** (`elsewhere`, `:3386`, `note_landed` `:3422-3447`), and tells placed textures there (`:3408-3413`).
4. The landing copy alone is noted up to date (`Shadow::landed`, `S\shadow.rs:7452-7465`). Every other copy over the
   page, at the same or another address, finds the journal note at its next refresh and copies the block up from
   title memory again (`Shadow::update`, busy list at `S\shadow.rs:6315-6335`).
5. A title store put in beside a guard does the same per address: `put_beside` sets `BESIDE` and clears `PUBLISHED`
   at every address of the page (`S\watch.rs:1917-1943`).

So each copy stays current only through title memory: land down from one, copy up into the others. DESIGN claim
"several host copies cover the same physical bytes and each needs the others' results landed" is right as far as the
code goes. KIT V7 (`W\ZEROCOPY-KIT-MINE-2.md:100`): such a round trip has no console counterpart (one memory, LD-A1).

### 1.4 Why the port holds nothing: the "written" row is an over-strict test (MEASURED, code)

`decide` (`S\ondemand.rs:839-908`), for a block of a section page, in this order:

- `:893-895` `beside_page` fails: "private" (no section, or more than 8 addresses).
- `:896-900` for every address of the page: another copy there (`others_hold_any`) gives "shared".
- `:883`, `:907` every address of the page must be `watch::untouched_since_asked`, else "written".

`untouched_since_asked` is `published` (`S\watch.rs:2274-2286`): the address's `PUBLISHED` bit set and no `BESIDE` bit.

- `PUBLISHED` is set only by an asking, for the blocks of the range it asked that are clean (`publish`,
  `S\watch.rs:2135-2147`, called at `:1526`).
- The other addresses of a guarded page are made read-only and are **not** noted clean (`protect_alias`,
  `S\watch.rs:4362-4410`, called from `cover` `:4336-4360`). They get no `PUBLISHED` bit.
- An address is asked only by a copy's refresh over it (or the texture pass, `arm_for_textures` `:2112`).

So for a page at 2 or more addresses: if a copy sits over another address, the block is "shared"; if none does,
nobody asks that address, it is never `PUBLISHED`, and the block is "written". The two tests leave nothing.
Every in-scope page is at 3 or more addresses (MEASURED), so 0 held follows from the code alone.
This matches MEASURED "every section block that is not shared is written (0 pass)" (02:38).

Verdict on the 22 % row: **an over-strict test**, not real writes. A second, smaller effect points the same way:
`put_beside` sets `BESIDE` at every address (`:1936-1938`) and only an asking of that address takes it (`:3788`), so
an unasked address keeps the bit for good. The real remainder is bounded by the census: 130 title write faults a
frame on many-address pages against about 1,700 blocks in the row, so under about 8 % of it (GUESS: assumes each
fault is on a different in-scope block; the count in section 4.4 gives the number).

What the test has to prove is "no title write through any address since the owner's last asking". The guards
already give that from the owner's own address (MEASURED, code; S1's tests must prove it):

- a block is clean at one address only while every other address is read-only (`cover`, `:4336-4360`);
- a write through any address opens all of them and clears `PUBLISHED` on all (`open`, `:4536-4545`, `:5234-5248`);
- bytes put in beside a guard set `BESIDE` at the owner's address too.

### 1.5 Distinct physical pages against host copies (which counter)

- Pages: 2,698 distinct in-scope section pages a second; by addresses 3: 274 / 4: 3 / 5-8: 2,005 / 9-64: 416.
  MEASURED by the census build (max/zerocopy-census 46232823d, exe C8D2EB93, the "who made the addresses" line).
- Blocks: 3,944 in-scope blocks a plan-frame (same build, the alias-rule line).
- (copy, block) pairs: about 7,900 decided a frame by the port's count mode (`NOT_LEFT`, `S\ondemand.rs:638`,
  line at `:1715`). This includes the private allocation and is per frame, so it cannot be divided by the page number.
- Copies per page: **no counter exists.** `shadow::spans()` (`S\shadow.rs:8769-8774`) lists copies by address;
  nothing counts them per section page. The port's "shared" does not split same-address from other-address.
- To add (stage S0): per section page with a declared shader write in the frame, the number of host copies whose
  span meets any title address of it (1 / 2 / 3+), split same address / other address, with the other copy's kind.

---

## 2. The options

Shares below are of the 10.8 MB row. They are computed from block counts of the 02:38 probe run and the page counts
of the 02:34 census. GUESS: bytes follow blocks. The count run replaces them with bytes.

Working numbers: decided section blocks at 8 addresses or fewer = shared 2,960 + written 1,706 + edge 380 = 5,046.
Pages above 8 addresses = 416 of 2,698 = 15.4 %. So the row is about 5,965 block decisions: shared 50 %, written
29 %, over 8 addresses 15 %, edge 6 %.

### A. One host copy per physical page range

- Removes: "shared" refusals, alias refresh round trips (section 1.3), twin and CPU-side memory per alias (twins
  488 MB, CPU sides 960 MB in the scene, MEASURED 01:12).
- What breaks: a title buffer is linear in title addresses, and a card buffer must be linear the same way for its
  bindings. The title's scatter mapping puts section pages at an address range in any order. So a copy keyed by
  section offset serves a buffer only where address to offset is one linear run.
- Buffers that overlap in part, or differ in size, need a page store with each buffer as a list of pages.
  A plain card buffer cannot be that. Textures placed in the pages are separate host objects and gain nothing.
- Done properly A is option D below. A cheap part of A exists: two copies whose whole spans are the same linear
  section run could share one `Shadow`. How many are such is not known (counter in S0).
- Cost: the lookup key of every copy changes (`S\shadow.rs:8793-8870`, 11,000 lines around it). No stage of it is
  small. Not a first step.

### B. Keep copies per address, hold a physical page once for all of them (recommended)

- One holder record per (section, offset). One copy is the owner: its card buffer holds the truth.
  All title addresses are closed. The first CPU touch at any address lands the block once, through our view.
- Other copies over the page: their refreshes leave the block alone; before a submission uses one of them on that
  block it is brought current, first by landing (level 2), then by a card copy from the owner (level 3).
- Removes: the copy-back of every held block, and the copy-up of every other copy after it (V7).
- Does not remove: twin memory; the per-frame compare of held blocks on the card (it still runs, `S\host.rs:9031-9050`).
- Reuses the port: closing, fault handler, read-back engine, guards compose, count mode (section 5).
- Reach, by level:
  - level 1 (test of 1.4 fixed, single-copy pages, 8 addresses): the "written" row, up to 29 % (3.1 MB), less what
    the title really touches;
  - with 64 addresses: plus single-copy pages above 8, about +5 points if they split like the rest (GUESS);
  - level 2 (other copies exist but are not used on the page): unknown until the count; between 0 and the shared 50 %;
  - level 3 (other copies read the page; all shader writers at one address): up to 77.1 % x 94 % = 72 % (7.8 MB);
  - writer hand-over between plans (writers at one address within a plan): up to 90.2 % x 94 % = 84 % (9.1 MB);
  - the last 16 %: two writer addresses inside one plan (9.8 %) and blocks not whole inside the owner (6 %).

### C. Open the section pages in place (the lease, REVISION 3/4)

- Card memory = the section's pages. Physically there is no alias problem: one page, every address shows it.
- Its blocker was bookkeeping: REVISION 3 never leased a block shown twice; REVISION 4 dropped that; REFUTE 4 P0
  found that the follow of other flights' writers matches by title address only, so it leases a block only while
  all declared writers sit at one address.
- What tonight's census changes:
  - the one-address rule passes 77.1 % of blocks, not "nearly all": 22.9 % stay outside unless the follow is
    keyed by section page (the same work as B's level 3);
  - the hope that the second address is GPU-only (V6) is wrong for this title: 18,357 addresses are the title's own
    CPU-writable physical-page mappings, 82 are page-mapping copies. The CPU side is the scatter views (130 write
    faults a frame); the physical-page views take 0.0 CPU writes on many-address pages;
  - 416 pages are at 9-64 addresses; the lease's alias marking was written for two.
- Still open and independent of the census: partly changed dwords (a third of changed dwords, store pass P0,
  01:25), and the store pass pays the bus for every changed dword every frame, touched or not.
- B pays nothing for a block the CPU never touches. THEIRS: 87 % of written-back pages are overwritten by the GPU
  before anything reads them (#3677); 63 % of watched memory is never touched (MrDenn). Where B holds, B is cheaper.
- C stays the route for the private allocation (one address per page, no side view). Not this document.

### D. Card memory shared through tile mappings (the end state, not now)

- DESIGN: one heap per section; each title buffer a reserved buffer whose 64 KiB tiles point at the heap pages of
  its section pages. The tile size equals the console page (MEM-A4). Aliases then share card memory as they share
  physical pages on the console (MEM-A16), and a page-mapping copy becomes a tile-mapping copy (MEM-A22).
- Removes everything A removes, including two writer addresses in one plan and partial overlaps.
- GUESS: that writes through one reserved buffer are read through another that shares its tiles, with which
  barrier, and at what cost a call. The tree uses reserved resources for textures only (`S\tiles.rs:16-19`, `:557`).
- Needs a card test before any design: two reserved buffers over one heap page, shader write through one, read
  through the other, 10^6 rounds; mapping-update cost at 2,700 pages a second.
- B's holder is still needed under D (title memory is still a second place). B is not thrown away by D.

### Recommendation

B. It is the only option whose first level is a change of two tests in existing code, it is measurable by a count
run before anything is held, and each later level is one mechanism. D is the structural end state; start its card
test only after B level 1 has a paired A/B.

---

## 3. The mechanism (option B)

Switches (DESIGN): `VICTORY_LAND_ON_DEMAND` = `0` / `count` / `1` as today. New `VICTORY_HOLD_PAGES` = `0` (the
port's rule as it is) / `1` / `2` / `3`. With `LAND_ON_DEMAND=0` the second switch is not read.

### 3.1 One block, step by step

1. **Refresh.** The submission refreshes the range of copy A it uses. The asking makes the block clean at A's
   address and read-only at every other address (1.4).
2. **Declared write.** `Plan::write` (`S\ondemand.rs:690-746`, called at `S\host.rs:13529-13533`) calls `decide`.
   New rule (replaces `:883`, `:896-907`):
   - the page is a section page at 64 addresses or fewer; A covers the whole block; not demoted; nothing pending;
   - A's own address is `PUBLISHED` and has no `BESIDE` bit (1.4);
   - level 1: no other copy over any address. Level 2: other copies, none used on this page in the last 600
     frames. Level 3: other copies used, all plain card copies that cover the block whole;
   - the page is not held for another owner (level 3 with hand-over: it may be, see step 7).
3. **Eager path left out.** `Plan::cut` (`:751-771`, used at `S\host.rs:11406-11409`) takes the block out of the
   declared ranges. Its compare still runs and stores hashes; nothing is fetched (`S\host.rs:9031-9050`).
4. **Close.** `Plan::send` (`:783-805`, called at `S\host.rs:11457`, `:11539`, `:11607`) calls `arm` (`:914-1010`)
   just before the lists go to the queue: one slot under every title address of the page, each address
   `PAGE_NOACCESS`, its meant protection kept in `STRIPES`. Changed in `arm`: the recheck at `:965` asks the owner's
   address only; the slot is also entered in a new table by (section, offset).
5. **Written again.** A later submission that writes it through A raises `newest` (`:918-925`). No protection call.
6. **Another copy B uses the page** (new; hook at the head of `Shadow::update`, before any exit by bits, and at the
   busy list `S\shadow.rs:6326-6330`):
   - level 2: the block lands first (`touching(.., Who::Copy)`, `:1399-1415`), is demoted, and B refreshes from
     title memory as today;
   - level 3: B's refresh leaves the block alone and the submission's prelude copies it on the card from A's buffer
     into B's (the pair list of `plan_from_writers`, `S\host.rs:10794-10870`, given a source and a destination
     offset). The copy is on the queue behind every earlier submission, so A's writers have run. B is noted
     current at the holder's version. If the copy is refused (`NotOnCard`), level 2's landing is done.
7. **B writes the page** in a later plan (level 3): step 6's copy first, then B becomes the owner and A is noted
   behind. Two copies writing one block in the same plan: not held, both land eagerly (reason "two writers").
8. **First CPU touch at any address.** `on_fault` (`:1348-1396`) finds the slot by the faulting address and calls
   `land` (`:1090-1157`):
   - no writer has finished on the card: the title gets title memory as it is; the block goes to `LATE` and lands
     in its submission's landing, before the title is told (`land_late`, `:1195-1244`);
   - else: bounded wait for `newest`, read the 64 KiB back on our copy queue, merge through our view
     (`read_merge`, `:1165-1187`), give every address its meant protection back (`give_back`, `:1014-1031`).
   The access is made again. A write then meets the guard, if one stands, as before.
9. **After the landing.** `tend` (`:1249-1263`) notes the landed pages beside the guards; `landed_beside` notes
   every other address (1.3), so every copy over the page takes the block again from title memory. The block is
   demoted (`:1136`): eager for the rest of the run.

### 3.2 Our readers and writers of a held page

| Who | Where | While held |
|---|---|---|
| Owner's refresh | `S\shadow.rs:6326-6330`, `:6676-6688` | leaves the block alone (`held_in`, `outside_held`): port, as is |
| Another copy's refresh | same; hook is new | level 2: lands first; level 3: card copy from the owner |
| Compare on the card | `S\host.rs:9031-9050` | runs for the owner, stores hashes, fetches nothing: port, as is |
| Eager landing of another piece into the page | `S\host.rs:15016`, `:15247` | lands the held block first, then its own piece: port, as is |
| Our reads of title memory | `S\host.rs:15199` (`read`) | land first: port, as is |
| Guards | `watch::set_protection` to `ondemand::protect` (`S\watch.rs:3885-3891`, `S\ondemand.rs:327-381`) | change the meant protection only; a guard opened while held lands the block at the next submission (`:354-360`, `:1269-1274`) |
| Kernel write for the title (file read) | `S\watch.rs:5582-5587`, `:5629-5632` | land first: port, as is |
| Kernel read for the title (file write, send) | no hook today | **gap**: the kernel's read fails, it does not fault. New hook `kernel_will_read` (S3) |
| Mapping change, new view, section gone | `S\watch.rs:6216`, `:6236`, `:6282`; `S\inplace.rs:412`, `:447` | land or release: port, as is |
| New copy over an address | `S\shadow.rs:4961-4963` | port lands first; level 2 and up: no landing, the copy joins the page's record |
| Write watch | none | section views are never kernel write-watched (`S\watch.rs:2264-2268`); nothing to do |
| Placed textures in the page | `descriptor::host::remapped` from `landed_beside` | read title memory through `read`; land first. To prove in S0's count (uses by the texture pass) |
| A fault of our own code | `S\ondemand.rs:1379-1389` | lands, counted, must be 0 |

### 3.3 What the title can observe, per address

- **Any address, before it is told the fence of a submission that wrote the block.** Title memory as it is: the
  bytes from before that submission. Legal: a GPU write is owed to the CPU only after a release that wrote the
  caches back and then stored the value (LD-A2); reading on less is a stale read by the title's own fault (LD-A3).
- **Any address, after it is told.** The access faults, the block lands, the access sees the card's bytes of every
  submission it was told of, and possibly newer ones. Legal: one memory, the GPU stores in place (LD-A1); what a
  running submission has stored so far is what the console would show too. KIT V5: nothing more is owed.
- **All addresses the same bytes** (MEM-A16). Kept: the landing writes the one section page through our view, so
  every title address shows it at once; addresses are opened one after another, and a touch of one still closed
  waits for the slot's lock and goes again.
- **A CPU write.** Lands first, then is made again; a partial write keeps the card's other bytes
  (port test `warp_a_partial_write_keeps_the_write_and_the_cards_other_bytes`). CPU and GPU writing one byte
  while work is in flight is not promised either way (LD-A15, SILENT).
- **Write-combined pages.** CPU reads are legal (MEM-A26), so skipping by class is not; landing at the first read is.
- **Page-mapping destinations.** On the console the copy changes GPU page tables only (MEM-A22, V6); the CPU is owed
  nothing new there. In our process they are views, so they are closed and opened like the rest: no new deviation.
- **Protection queries.** GUESS: the title's query call answers from the runtime's own records, not the host's
  page protection (MEM-A11; the exe imports no plain query, V3). S0 counts query calls into would-be-held ranges.

### 3.4 The completion signal

Rule (DESIGN, the port's, kept): the title is shown fence value F only when every block written by a submission up
to F is either landed, or closed at every title address with a slot that will land it on touch.

- Held blocks are closed before their lists are queued (`Plan::send`, step 4): closed long before F.
- Blocks that could not be closed, or were given early, or whose wait ran out, are in `LATE` and land in
  `land_late(F)` on the landing thread, after the eager landing and before the title is told
  (`S\host.rs:9929-9930`, `:10663-10664`, `:11713-11714`). This is LD-A7's duty: a value is shown only after its landing.
- A kernel access cannot fault into the handler, so it is hooked ahead (3.2).

---

## 4. Why it is safe

### 4.1 Invariants

- **I1 one truth.** For a physical page, the truth is in title memory or in one owner's card buffer. One record per
  (section, offset), changed under its slot lock.
- **I2 all addresses closed.** While held, every address in `Views.pages` for the page is `PAGE_NOACCESS`. A view
  added lands the block first; a view removed leaves the record; the section going releases it.
- **I3 no side write.** While held, nothing of ours writes the page in title memory, through any view, ours
  included, except the holder's own landing.
- **I4 no stale read of ours.** No code of ours reads a held page from title memory.
- **I5 current before use.** A copy other than the owner is used by a submission on a held block only after a
  landing (level 2) or a card copy from the owner in that submission's prelude (level 3).
- **I6 told after safe.** Section 3.4.
- **I7 no lost title write.** A block is held only if no title write came through any address since the owner's
  last asking; a write that faults on a held block is made again after the landing and seen by the guards.
- **I8 bounded.** No title thread waits longer than `VICTORY_LAND_ON_DEMAND_WAIT_MS` (100).
- **I9 level 0 identical.** With `VICTORY_LAND_ON_DEMAND=0` no table is made, no protection call is ours.

I5 is the one no fault can catch: the card reading a stale copy raises nothing. It rests on the use tracker and
is the reason level 2 comes before level 3.

### 4.2 Stop rules and their log lines

| Event | What happens | Line |
|---|---|---|
| A fault of our own code on a held block | block lands, demoted; 8 in a run: holder off for the run | existing `land on demand: a fault of our own code on a held block (at .., code ..)`; new `page holder: off for the run, 8 faults of our own code` |
| A wait for the card ran out | block given the card's bytes now, lands again late, demoted; 16 in a minute: off for the run | existing `land on demand: a wait for the card ran out (..)`; new `page holder: off for the run, waits ran out` |
| A landing through our view met a held page without landing it first (I3) | debug assertion; release: lands, counted, off for the run | new `page holder: a landing met a held page (at ..); off for the run` |
| Self-check in `tend`, 8 held pages a submission: an address of the page is not closed (I2) | block lands; off for the run | new `page holder: a title address of a held page is open (at ..); off for the run` |
| Card copy refused at level 3 | level 2's landing for that block | counted on the line (`follow refused`) |
| No copy queue, block not closable at the send | eager path for that block | existing lines (`S\ondemand.rs:602`, `:799`) |

"Off for the run": no new block is held; held blocks land as they are touched or by the idle sweep (`:1275-1305`).

### 4.3 The fallback and how a block returns to it

The fallback is today's eager copy. A block returns to it by `DEMOTED` (`S\ondemand.rs:291`, set at `:1136`) after
its first landing, whoever asked; by `LATE` for one submission; or by the run-wide latch above. A demoted block is
decided `Err(Demoted)` at `:870` and takes the eager path whole, with no state left in the holder.

### 4.4 Level 0, the count level, and the bars

- **Level 0** (`VICTORY_LAND_ON_DEMAND=0`, the default): every hook is behind `active()` (`:191`). Port test
  `with_the_switch_off_nothing_changes_a_protection` stays; add a test that the page table is never made.
- **Count** (`VICTORY_LAND_ON_DEMAND=count`): nothing is held; `Plan::write` gives every range to `writing` as
  before. The probe (1 block in 16 made inaccessible after its landing, `:92-99`) is the only protection change and
  exists today. It changes no byte.

Counters the count run must print before anything is held (one line, `page holder count:`), with the bar:

| # | Counter | Bar to go on |
|---|---|---|
| C1 | Pages with a declared shader write a frame, by addresses (1 / 2 / 3-8 / 9-64 / over 64) and by copies over them (1 / 2 / 3+; same address / other address; other copy's kind; identical linear run) | printed; decides whether level 2 or 3 is the next stage |
| C2 | "Written" split: owner's address not published / only another address not published / only `BESIDE` elsewhere | the last two together at least 80 % of the row |
| C3 | Would be held under the level 1 rule: blocks, and MB fetched and MB put by the eager path for them (`eager_piece`, `:1575`) | at least 2 MB put a frame |
| C4 | Probe: touched by the title, read and write apart; touched by ours; written again untouched | title touches of would-be-held blocks at most 20 a frame; ours 0 |
| C5 | Touches while the writer is in the air ("early") | under 1 % of touches (V5's bar) |
| C6 | Uses of a would-be-held page through another copy a frame: read / written in the same plan / written in another plan; by the texture pass | printed; over 5 % of pages means level 2 alone is not enough |
| C7 | Addresses per would-be-held block (protection calls at a first hold), and new against written-again | first holds under 200 a frame after the first 10 s |
| C8 | Kernel reads and writes, mapping changes, and query calls meeting a would-be-held block | printed; kernel reads over 0 make S3 a must before level 1 |
| C9 | MB copied up by other copies because of a landing at another address (V7) | printed: the saving beyond the row itself |

---

## 5. The stage list

One commit each. Branch from max/ondemand e5f94b442. Tests are in `S\ondemand\tests.rs` unless said.

| Stage | Commit (about lines) | Tests that fail without it | Log line that shows it | Model |
|---|---|---|---|---|
| S0 | Count only: page census C1, C2, C6, C8, C9 in a new `ondemand\pages.rs`, fed from `decide` and the refresh; no hold rule changes (350) | a page at 3 addresses under 2 copies counts 1 page, 2 copies, "other address"; a block refused as written is split by cause | `page holder count: ..` | Sonnet |
| S1 | The written test: `watch::untouched_through_any(owner address)`; `decide` `:883`, `:907` and `arm` `:965` use it; level `VICTORY_HOLD_PAGES=1` (200) | a block of a page at three addresses, asked at one, is held; a title write through the second address since the asking refuses it; bytes put beside a guard at the third address refuse it | `not held: written` falls; `blocks held` above 0 | Opus |
| S2 | Up to 64 addresses for the holder: a new `inplace::beside_page_all` (the 8-address `beside_page` stays for the eager path, so level 0 is unchanged); `FRESH` keeps a list (180) | a page at 20 addresses is held, all 20 closed; a touch at the 17th lands it once and opens all | `not held: private` falls by the 9-64 pages | Sonnet |
| S3 | `victory_gpu::kernel_will_read` and its call sites in the runtime's file-write and send paths (`victory-hle\src\modules\net.rs:456`, `:492`, the file write path) (150) | a file write from a held block writes the card's bytes and does not fail | `landed without a fault (.. kernel ..)` | Sonnet |
| S4 | The page record: slots also by (section, offset); use tracker; another copy's use lands first; a new copy joins instead of landing; level 2 (400) | a second copy at another address, published and clean there, is refreshed and gets the card's bytes, not stale title memory; a copy made over a held page does not land it | `page holder: .. pages held under 2+ copies, .. landed for another copy` | Opus |
| S5 | Follow on the card by section page: the pair list of `plan_from_writers` takes source and destination offsets; another copy's refresh of a held block plans the copy; refused falls back to S4; level 3 (400) | (card test) a reader copy at another address reads the owner's bytes with no read-back; a refused copy lands instead | `.. followed on the card, .. follow refused` | Opus |
| S6 | Writer hand-over between plans; two writers in one plan refused (300) | two copies write a block in turn, a touch returns the later one's bytes over the earlier's; the same in one plan is not held | `.. owner changed`, `not held: two writers` | Opus |
| S7 | Stop rules of 4.2: the latch, the self-check in `tend`, the assertion in `land::piece_at` (200) | 8 faults of ours latch the holder off; an address opened behind the holder's back is found | the four `page holder:` lines | Sonnet |
| S8 | Later, after an A/B: no wait in the handler (V5): a told watermark; a touch waits only for told writers (250) | a touch with a told writer and a running one returns at once and the running one lands late | `waiting for the card` falls to 0 | Opus |

Order of runs: S0, then one count run (it can ride with other count work). S1 + S2 + S3 + S7 together, then one
picture run (bar cutscene, indoor shadows: THEIRS trap of 01:30) and one paired A/B. S4, S5, S6 each need the count
numbers C1 and C6 to be worth building.

Reused from the port as it is (about 1,500 of its 1,800 lines):

- the bit tables `HELD`, `DEMOTED` (`:218-294`); `protect` and `STRIPES` (`:296-389`);
- the read-back engine (`:501-609`); `Plan` (`:654-805`); `give_back` (`:1014-1031`);
- `land`, `read_merge`, `land_late`, `tend` (`:1090-1305`); `on_fault` (`:1335-1396`);
- `touching`, `held_in`, `outside_held` (`:1399-1445`); `mapping_changed`, `view_added`, `section_gone` (`:1456-1545`);
- count mode and the line (`:1549-1796`); the test rig (`S\ondemand\tests.rs:10-150`).

Changed: `decide` (`:839-908`), `Entry` (`:394-414`), `FRESH` (`:650`), `arm` (`:914-1010`, the recheck and the
second index), `copy_made` (`:1448-1450`).

---

## 6. The stretch at 256 submissions sent ahead

The bug (MEASURED, 11-29 12:01, 11-30 16:43): a copy-back of frame N lands after frame N+1's data is in the memory.

Late landings that disappear:

- a held block nobody touches is never written into title memory, so it cannot land late;
- a held block touched after its writer was told lands inside the touch, before the title's access goes on. It can
  never land after a later CPU write.

Late landings that remain:

- every block not held: the private write-combined allocation (15.1 MB, 59 % of bytes), refused section blocks,
  texels;
- early touches: a touch while the writer is in the air sends the block back to the eager path for that
  submission (`:1108`, `:1142-1144`), and it lands when the submission does. With 256 sent ahead more writers are in
  the air, so more touches are early. C5 measures it;
- demoted blocks. A block the CPU touches once is eager for the rest of the run. The blocks the title's CPU writes
  every frame are exactly the ones a late landing can corrupt, and they end up eager.

Honest reading: THEIRS (#462) names the skinning output, write-combined, about 25 MB, as the memory of the stretch.
GUESS: here that is the private allocation, which this design does not hold. So the section holder is not expected
to make 256 clean by itself. To know: one counter in S0, landed MB a frame by backing (section / private) of pieces
that land after a title write to the same block since their submission.

---

## 7. What is not covered

- The private write-combined allocation (59 % of copy-back bytes, 45 % of the time): no side view, stays eager.
  Its route is the in-place lease or a section backing per 2 MiB piece (V4).
- Blocks not whole inside the owner copy (6 % of the row) and pages above 64 addresses.
- Two writer addresses inside one plan (9.8 % of blocks).
- Texels copied back, lazy compare, the GPU-uncached class (never deferred, V8).
- Twin and CPU-side memory per alias (option D only).
- Blocks the title's CPU touches often: they are demoted after one landing. No rule yet brings a block back from
  demotion.
- Submissions handed to the sending thread (`VICTORY_SUBMIT_SPLIT`): counted only (`Plan::begin(!publish)`, `S\host.rs:11242`).
- The copy-up half (49 MB, 9.6 ms a frame) apart from C9.

## 8. Open points for the refuter

1. Section 1.4's claim that the owner's address alone proves "no write through any address": every path that opens
   or writes another address must clear the owner's `PUBLISHED` or set its `BESIDE`. Paths to try: `open` with
   `open_one_view`, `title_memory_splitting` (`S\watch.rs:5781-5800`), `views_mapped` (`:5755-5773`), a failed `cover`.
2. Whether every shader use of a copy's range passes a refresh of that range before the lists are queued (I5's
   hook), and whether an exit by bits comes before the hook.
3. Hash and twin state of a copy that received a card copy and later becomes the owner.
4. Whether the texture pass reads title memory only through `read` (`S\host.rs:15193-15202`).
5. The shares in section 2 are block counts from two different runs, not bytes.

---

## REFUTE (independent), 2026-12-01

**Verdict: BUILD WITH CHANGES.** Only S0 (count) may be built now, with the changes in P1-1. Nothing may be held, at
any level, until P0-1 to P0-6 are answered in this text with a test each. P0-1, P0-2, P0-3 and P0-6 are open at level 1 and
also in the land-on-demand port as it stands; that port is harmless in the opening scene only because it holds nothing
there.

What I read. **E** = e5f94b442 (the commit this design cites). **H** = bae0aa673, committed on the same branch at 03:06
while I was reading ("review fixes"); every finding below was checked against H, and its lines are H's unless marked E.
The graph holds the release line only, so the port was read in the worktree. Labels as in the header; a timeline is an
interleaving the code permits, not one seen in a run. How often each happens is GUESS until counted.

### P0

**P0-1. A DirectStorage write to physical pages goes under a held page; the landing it triggers then puts the card's
older bytes over it.** (attacks 1, 4; level 1)
- KIT (KIT-MINE-2 V11): a request may name its destination as physical page numbers; the hardware writes by physical
  address, so no CPU address is touched and nothing faults.
- MEASURED: `into_pages` fills the pages through the section's own whole view (`Section::window`,
  victory-hle xmem.rs:660, a second unguarded view beside `beside`'s) and only AFTER that calls `pages_written`
  (dstorage.rs:2403-2405; also :2418-2426). That reaches `writing` and `ondemand::touching(.., Kernel)`
  (xmem.rs:1331-1337, watch.rs:5588-5592). So the hook lands the block after the new bytes are in. With
  `VICTORY_STREAM_NOTICE=0` it goes through `title_memory_written` -> `open` -> `OPENED` and lands at the next
  submission: after, too.
- Timeline: S_n writes P through A; held; nobody's CPU touches it. The title waits for S_n's fence and reuses the pages:
  a DirectStorage request with page numbers of P. The fill writes P. `pages_written` finds P held, `read_merge` writes
  every byte where the card differs from A's CPU side over the streamed bytes. The title is told the request is done.
  CPU and GPU read S_n's bytes inside the new data, for good. No line reports it: S7's assertion is in `land::piece_at` only.
- Eager mode is right: S_n landed before its fence was shown. So this is new with the holder. H's own comment names the
  hazard for `put_beside` (watch.rs:1919-1922) and fixes it there only. Table 3.2 ("kernel write ... land first") and I3 do not hold.
- Required: land by SECTION PAGE before the fill, and bar closing those pages until `pages_written` is done. Test: hold,
  DirectStorage to page numbers, the new bytes stand at every address.

**P0-2. Another copy's writes still in the air are not seen; the owner's card copy stays without them, and S7 inverts
the order of two landings.** (attack 2; level 1 through released copies, routine at levels 2 and 3)
- The hold rule asks the owner's own pending ranges and the copies in the tables now (decide 998, `shared_at` 952-958).
  The title's Release of a buffer takes it out of the tables with no wait for its flights (resource.rs:3261-3265,
  shadow.rs:8729); its copy lives on and its landing still comes.
- Nothing in the relay's landing lands a held block first: `land_card` -> `land::piece` -> `piece_at` (shadow.rs:7351,
  land.rs:704-817) writes through our view (`VICTORY_LAND_BESIDE`, on by default) with no `touching`. The rows
  `host.rs:15016` and `:15247` of table 3.2 are `copy_mapped` and `write_mapped`, which are other paths.
- Timeline at 256 ahead: S1 (fence 101) writes P through B at X2, eager. The title releases B. S2 (fence 102) writes P
  through A at X1; A was refreshed before S1 landed; P is held. S1 lands under the held page; `landed_beside` notes X1; A's
  refresh leaves the block alone while held. S3, S4, ... through A read the bytes from before S1 wherever S2 did not
  write. Eager heals when S2 has landed; the holder never does while P is rewritten. Silent.
- With S7 ("a landing met a held page: release: lands, counted"): the landing thread lands A's block first (card order:
  waits for 102, up to 2 s), then S1's piece goes over it. Where both wrote, the title, told of 102, reads S1's value; the
  block is demoted and not late, so nothing corrects it. S7's line reports the meeting, after the damage.
- Required: key "in the air" by section page over ALL copies, live and released, any address; refuse the hold while any has
  a declared write in the air. Order a piece that meets a held page by fence; no unconditional land-first. Tests: a
  released copy's flight at X2 refuses the hold at X1; an older piece never ends on top of a newer one.

**P0-3. While a block is held nothing tells the readers that work by notice; a placed texture over the page keeps old
texels with no bound.** (attack 2; level 1)
- MEASURED: what I found that makes a placed texture due is a notice: `remapped` (from `landed_beside`, watch.rs:3389 on,
  and `title_memory_changed`), `guard_told`, `page_written`, `streamed`, descriptor writes. `ondemand.rs` gives none
  (no match for any of them). Table 3.2's "reads through `read`; land first" is true only of a slot that is already due, and
  C6 counts uses that will not happen, so it would read 0 and hide this.
- Timeline: S_n's shaders write P through buffer A; P is held. A texture lies over P (same or other address; not a
  `Shadow`, so `shared_at` does not see it). S_m samples it: the host texture from before S_n. The idle sweep takes blocks not
  written for 600 frames, 2 per 64 submissions (146-148), so a block written every frame never qualifies.
- Console (KIT V7, LD-A1): S_m reads S_n's bytes. THEIRS' dark indoor shadow spots fit this class (GUESS).
- The tree already has the answer for the same problem: `lazy` notes a block left ahead as written so that textures,
  descriptors and other copies take it again and fault it in (`Notes::ahead`, land.rs:625-647). The port dropped it.
- Required: give that note at every address when a held block's writer is done, and note the owner as up to date
  (`landed_ahead`); or refuse pages with a placed slot (`placed.slots_in`). The note also closes the by-address arena
  (`memory.rs`, not traced). Test: a texture at a second address of a held page shows the new bytes.

**P0-4. Another copy's use is not seen by the hook; and where it is, level 2's "lands first, then B refreshes as today" gives
B the old bytes in that submission.** (attack 2)
- The landing's note is queued (`NOTES`, 1388) and told by `tend` at the start of the NEXT submission (1519-1533). B's
  refresh now asks the journal: X2 is guarded and not noted, so it takes nothing. S_k's draw through B reads the old
  bytes; S_k+1 is right.
- Deterministic variant: the landing caused by the title remapping the owner's address. `mapping_changed` lands P and notes
  X1 (watch.rs:6243); X1 then shows Q; `tend`'s `landed_beside(X1)` looks up Q's addresses, so P's X2 is never told. Every
  reader of P by notice (a copy at X2 at levels 2 and 3, a texture at level 1) stays old for good.
- And the hook is not reached at all in the usual case. The design puts it at the head of `Shadow::update`, "before any exit by
  bits"; the exit by bits is in the CALLERS: a refresh is dropped when `nothing_new` (host.rs:14316, 14430, 14731, 14798, 14949).
  Title memory has not changed at X2, so `nothing_new` is true, `update` is not called, nothing lands, no card copy is planned:
  B's draw reads the old bytes at level 2 and at level 3. H's test of it (`warp_another_copys_refresh_lands_a_held_block`) calls
  `update` by hand on a copy never refreshed, so it passes. (Open point 2: answered, yes.)
- `Who::Copy` waits on the submitting thread for the owner's newest writer, 2 s at most. At 256 ahead that drains the
  queue; after a time-out B takes title memory with writes missing.
- Required: carry (section, offset) in `NOTES` and tell by section page; tell before B's asking; or make level 2 a refusal
  and use only the card copy. Put the hook before `nothing_new` (or where a list binds the copy). Tests, through the batch and not
  by calling `update`: a published, clean second copy; landing and refresh in ONE submission; a remap of the owner's address.

**P0-5. The branch point e5f94b442 has silent holes, and "port, as is" keeps them.** (attacks 1, 4)
- No mapping lock in E's `arm`: a title thread maps X4 between `beside_page` (E:932) and the first HELD bit (E:971);
  `view_added` finds nothing held; P is held with X4 open. After the fence a read through X4 gives the bytes from before
  the write, no fault. The self-check looks at 8 pages a submission, afterwards. H takes the lock (1066-1080).
- One page at two places of ONE buffer (a constant page-mapping range does that, V6): E has no test, and 3.1's rule says
  "no OTHER copy". S_n writes the place of X1; S_n+1 reads the place of X2 in the same card buffer: old bytes, and A's
  refresh skips X2 too. H refuses it (955). The design must keep that refusal at every level (S1 to S6 do not mention it).
- `held_in` takes no copy (E:1418): any copy's refresh skips the block. `FRESH` skips the shared test (E:885-888) and E's
  `arm` does not ask again. No `pend_late`. H fixes these.
- Required: branch from H, re-read every "port, as is" row there. Section 3.1 step 8, I8, the "wait ran out" row and S8
  are out of date: in H a title touch never waits (1325-1328), so S8 is done.

**P0-6. The hold test proves that nobody wrote since an asking; it does not prove that the OWNER took the block.** (open
point 1, attack 3; level 1, and in E and H. The likeliest of the six: no race is needed.)
- MEASURED: an asking is about whole 64 KiB blocks and publishes them (watch.rs:1452 on, 2141-2153, `guard`: "all of a block's
  pages"). The copying is cut to the range refreshed: "a page only partly in the range is copied in part: it stays stale for the
  rest" and is then NOT noted in `copied` (shadow.rs:157-170). `decide` looks only at `PUBLISHED` (1008-1011). The declared write may be
  4 KiB; the whole block is held (816-847) and every refresh of A leaves the whole block alone (shadow.rs:6339-6351, whose comment
  says it: what the title wrote before "is still to be taken once they are given back").
- Timeline: the title writes the block at offset 32 KiB. S_n refreshes and declares [0, 4 KiB) of it through A: asked, published,
  4 KiB taken, the block held. S_n+1 reads [32, 36 KiB) through A: its refresh is cut. The card has zeros or last time's bytes there
  for as long as the block is held. Console: the title's bytes (CP-A25). Eager takes them. Title memory stays right, so no CPU check
  can see it.
- The same test also accepts an asking made by somebody else: `arm_for_textures` (watch.rs:2127) or another copy at X1. A refreshed at
  t0 from the submission's one asking; the title writes at t1; the other asking at t2 notes it and publishes X1; `decide` passes.
- S1's argument (1.4: "no title write through any address since the owner's last asking") is sound for the guards and still is not
  the condition needed.
- Required: the test `Shadow::landed` already makes (shadow.rs:7489): A took the WHOLE block, at or after the block's last note, and it is
  published. Or take the whole block at the hold. Test: refresh 4 KiB, hold, read another 4 KiB through the copy.

### P1

- **P1-1. S0 cannot produce its own bars.** C3, C4, C5 and C7 are asked "under the level 1 rule", but S0 changes no rule and
  today's passes 0 blocks, so no probe is armed. S0 must evaluate the level 1 rule as a shadow decision and probe by it. That
  IS a protection change in count mode, so P0-1, P1-3 apply to the probe too, and our faults must not feed the latch. Also
  lift the budget in the count build: `FRESH` keeps only passes, so refused blocks spend the 512 again every submission
  (run 02:30: 2,888 "later" a frame, about two in five). S1 must cache refusals, or those stay "later" and no share holds.
- **P1-2.** (moved into P0-6)
- **P1-3. The kernel's write races the closing.** `kernel_writing` looks at HELD (5635-5637), then opens the guards. If
  `arm` closes X3 between the two, the kernel's write fails and the title takes a short read for the file's content (the
  code says so itself, 5629-5634). The window is small with the per-view recheck and grows to the whole arming loop if
  S1 asks the owner's address once. S3's read hook has the same race, and S3 gives no way to keep the page open during the call. Fix: a
  range mark set before the look and tested by `arm` under the stripe. Test with two threads.
- **P1-4. S1's recheck.** "Asks the owner's address only" must mean before closing EACH view and once after the loop: a
  write through Xi clears X1's bit before Xi turns writable, so only a late look sees it. S1 must also require `view_guard()`
  and `light()`: with `VICTORY_VIEW_GUARD=0` no other address is read-only and the owner's bit proves nothing.
- **P1-5. After a title write, the whole 64 KiB block is in the air for the owner** (`pend_late(block, block + BLOCK)`,
  1276-1281), where eager keeps only the declared range. Timeline (attack 3): shaders wrote 4 KiB of the block, up to 256
  submissions in the air; the title's scatter write faults, the block is given back, the write goes on at OTHER bytes. A's
  refresh leaves all 64 KiB alone until the last writer has landed: submissions sent after the write read the old title bytes
  (CP-A25). Once per block (it is demoted), 130 candidates a frame at the start. Pend only what those writers declared.
  Flights already in the air are owed nothing; the rest of attack 3 holds (the write faults again into the guard and is noted).
- **P1-6. Late blocks, notes and demotion are keyed by the owner's address.** `mapping_changed` drops late entries of a
  remapped address (1867-1880) though the page still shows at X2 to Xn. A page-mapping copy is legal with no CPU wait
  (MEM-A22) and ours runs at the call: the running writer's bytes are then never landed. (Eager lands them at the wrong page
  there: pre-existing, not worse, but the holder knows the page.) Demotion by address lets S6 hold a demoted page again.
- **P1-7. `others_hold` looks at the 256 entries below** (shadow.rs:8768): a large buffer under 256 smaller ones is not
  found, and its copy then never learns of the write. Use an exhaustive query; count disagreements.
- **P1-8. S5/S6: the copy that received a card copy needs its CPU side and hashes set to those bytes** (open point 3), or
  its next compare lands the owner's older bytes at its own fence. Define before S5.
- **P1-9.** Beyond P0-4: I did not prove that every list that binds a copy registers a refresh of that range in that submission.
  Count binds without one in S0.
- **P1-10. GPU-uncached memory is not excluded** by `decide`; LD-A8 and V8 forbid deferring it. Refuse the class.

### P2

- **Shares** (attack 7). They are shares of DECISIONS. 622 pieces land a frame against about 5,965 section decisions, so
  about one decision in ten can land anything (INFERENCE, two different runs): 29 / 34 / 72 / 84 % are not shares of 10.8 MB and
  must not order the levels. "Edge 380" is decided before `beside_page`, so it contains private memory. The 15.4 % above 8
  addresses is a share of distinct pages a second applied to decisions a frame. The 8 % bound counts title WRITES; reads are in
  no census and become faults. Holding a block whose compare finds nothing saves 0 and carries every risk above:
  hold only blocks that landed bytes lately.
- **Cost** (attack 6). Level 0: unchanged if every new hook tests `active()` first, and S4's hook sits on every refresh, so a
  test must show no VIEWS lock and no table there. Count: C1 and C6 add a VIEWS read and up to 64 x 256 table entries per decision
  (about 7,900 a frame); S2 multiplies S1's cost on the submitting thread by up to 8. Do not read frame times from count runs.
- A new view of a held page is readable from the host's map until `view_added` (xmem.rs `map`: `show`, then `title_memory_view`).
  Only a thread reading an address under remapping sees it, but MEM-A14 asks for an atomic replacement: land before the map.
- "Page-mapping destinations are GPU only" is an over-reading. KIT (page opened through the kit graph): the call leaves
  the CPU's page tables as they were; it does not say the CPU cannot reach the destination (MEM-A22 as reworded by M8). Closing our
  views there is harmless.
- A DLL's VirtualProtect on a held page opens it behind our record (the exe has none, V9). Count it.

### Looked for, not found

Scatter and page-mapping addresses outside the record (all paths I read go through `title_memory_view`); pages above the cap
(refused); the early reader (title memory as it is: LD-A3) and the told reader (read-back of finished work: LD-A2) both get
a legal outcome, subject to GX-A21's existing violation; guards against the holder's protection changes (both under the
stripe lock); `resend_ahead` over a held block (cut by `busy`). Section 1.4's finding is right: the tests exclude each other at 2+ addresses.

### Required changes

1. P0-1 to P0-6 in the text, a failing test each. Base H.
2. New stage **S0a, hold preconditions**, before S1: section-page bookkeeping of writes in the air over all copies (P0-2),
   landing by section page before physical-page writes (P0-1), notes by section page with a note for held blocks (P0-3, P0-4),
   same-buffer alias refusal, exhaustive overlap, uncached refused (P1-7, P1-10).
3. S1: P0-6's test instead of "published at the owner's address", P1-4, refusal cache. S3: P1-3, and it moves BEFORE S1. S4: card copy or refusal only. S7: fence order instead of
   land-first. S8: drop (done in H). P1-5 and P1-6 before the first holding run.
4. Stage tests: S1, S2, S3, S5, S6, S7 fail without their stage as written; S0's needs the shadow rule; S4's test must go
   through the batch and check the same submission (P0-4).

### Counts a run must show before anything is held

Shadow level 1 rule, budget lifted, boot plus a drive plus a scene change, at 32 and at 256 lists ahead:

| # | Count | Bar |
|---|---|---|
| R1 | Physical-page (DirectStorage) writes meeting a would-be-held page | printed; over 0 makes P0-1 a must (it is one anyway) |
| R2 | Would-be-held pages with another copy's write in the air: live / released / missed by the 256 scan | 0 held |
| R3 | Eager pieces landing into a would-be-held page, older / newer than its writers | 0 older after the fix |
| R4 | Would-be-held pages under a placed texture slot, or read by the by-address arena | 0 held, or noted |
| R5 | Pages shown twice inside one buffer | 0 held |
| R6 | Level 1 passes whose owner did not take the whole block at or after its last note (P0-6) | 0 held after the fix; prints how much of the 22 % row is left |
| R7 | Title touches, read and write apart; with a running writer; at bytes outside the declared range (P1-5) | 20 a frame; under 1 % |
| R8 | Kernel accesses and foreign protection or query calls meeting a would-be-held page | 0 outside the hook |
| R9 | Remaps of an owner's address while held or late | printed |
| R10 | MB put a frame of would-be-held blocks, by addresses 3-8 / 9-64, and blocks that put nothing | at least 2 MB |

### Not checked

The texture pass's own repeated looks (fingerprints) and whether they bound P0-3; `memory.rs` (arena); `alias_protect_unlocked`
and the other arming paths outside the guards' lock, read only in part (S1's tests must run under each setting); all paths that
write a copy's card buffer; how title compute and DMA queues map onto the one direct queue (host.rs:1589); whether a released
buffer's flights are common on these pages; what the driver does for a copy queue reading a buffer the direct queue writes;
the census raw lines; H's 24 tests (not run). No build, no run.
