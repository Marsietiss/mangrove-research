# ARCH4-IMPL-1: semantic routes (VICTORY_SEM_ROUTE)

2026-12-06, Opus 5.5 (architecture and difficult implementation). no game launched, no sub-agents.
Worktree `W\build-arch4-impl`, branch `max/arch4-impl` from local `integration` 658d2123e. Ledger: `notes\current\ARCH4-LEDGER.md`.
Labels: KIT (GDKX 10.0.26100.9661), CODE, MEASURED (run 20261206-110408), TEST, GUESS.

## 0. Withdrawn first idea (O-1i): trimming "GPU no-access" window bytes
The 12.4-22 MB/frame "cpu-only" window refresh sits in 0x801 reservations. I first read 0x800 (PAGE_GRAPHICS_NOACCESS) as "the GPU never reads
these addresses" and wrote a trim of refresh asks. ARCH4-SCOUT showed these are the title's TILED HEAP views, which the console GPU reaches
through page-mapping copies (MEM-A22 changes GPU page tables only). The trim would have dropped bytes the card reads. Withdrawn before any
hand-back; the code was removed. Lesson for any route keyed on a reservation's GPU bits: page-mapping copies override them for the GPU.

## 1. Route `tiledalias` (ledger O-1 by ARCH4-SCOUT; first stage of O-2): BUILT 554f6e0fd, queued on the merge train
Fact (KIT, own words): a 64 KiB placeholder reservation has no CPU access (MEM-A5); a mapping takes the reservation's CPU protection
(MEM-A15); a page-mapping copy changes only GPU page tables (MEM-A22). So on the console no CPU store can go through a view in a reservation
whose CPU protection is PAGE_NOACCESS; every store reaches those pages through the pool view (MEM-A16). Our layer shows them read-write and
tracked them as writers.

With `VICTORY_SEM_ROUTE=tiledalias` a view whose memclass record says CPU no-access (`protect & 0xff == 0x01`) is no writer:
- another view's asking does not arm it (`watch::protect_alias`, `watch::alias_note`: covered, no protection change);
- mapping it does not open the guarded views of the same pages (`inplace::title_memory_view` skips `watch::views_mapped`);
- its own copy's asking still guards it as before, so a title store there still faults (observer, below).
Safety for our own writers (copy-back, texture read-back, kernel / runtime writes) into such a view: `watch::writing` and
`title_memory_written` demote the record for good and open the other views of the written pages under the guards' lock
(conservative: the view may be unarmed, and the write is announced before its bytes land).
Demotion by a title store: the fault handler counts a store at a guarded CPU-no-access view as a contract breach, demotes the record and
opens every other view of its pages once.
A demotion ends when its reservation is released or re-reserved.
ARCH-2 on: the route refuses to run (its parts assume every store faults at its view); the line says REFUSED.
No new tracking: identity = `inplace` views (`elsewhere` / `pages_of`), the title's word = `memclass` records (new `record_at`).
PHYS-RECORD seam: this is its Backing's "views the CPU can never write" field; when that record lands, `semroute::verdict_at` reads it.
ARCH-5 seam: no transfer shape changes (refresh steps stay `Step::Refresh` per range).

Contract map: MEM-A5 / A15 / A16 / A22 KEPT (premises). WT-A1 KEPT (no store waits). WT-A19 / CP-A25 KEPT for every store a conforming
title can make (through a CPU-accessible view, still guarded and covered). Our own writes: stricter than needed (demote + open).
Title-visible behaviour: none for a conforming title. SILENT: nothing used.

### Admission line (per report, `victory_gpu::host`, after the census consumers line)
`semantic routes (VICTORY_SEM_ROUTE bits 1, ARCH4-IMPL-1) per frame: tiledalias: positive control FOUND; other-view armings looked at N =
not armed (CPU no-access view) a + armed as before [CPU-accessible or no record b, demoted record c] (unaccounted 0); views mapped looked
at M = others left guarded (CPU no-access view) d + others opened as before [...] (unaccounted 0); our writes into CPU no-access views w
(each demotes its record; other-view blocks opened by hand o); title stores faulted at CPU no-access views v (must be 0) vs at other views
f (control: must be > 0); records demoted since start r`.

### Expected saving (GUESS, labelled)
Armings of B views by other views' askings: ~84/frame x ~19 us = ~1.1-1.6 ms summed helper CPU (SCOUT, MEASURED clock x DERIVED share).
`views_mapped` openings at each B map (88 maps/frame MEASURED by SCOUT): each one today unguards the pool and texture views of the pages,
whose copies then re-take and re-arm: NOT MEASURED, GUESS 0.5-2 ms summed. Wall on the submitting thread NOT MEASURED; side: card fed late.
Alone likely under the 2.6 ms launch noise: it is the precondition of O-2 (hot pool pages: leave A open, copy what B asks).

### What is NOT observed
A title store through a B view while it is not guarded (console: access violation for a conforming title). Evidence for "never happens"
= SCOUT's census line from a route-OFF run (`CPU stores through views of CPU no-access reservations ... must be 0 ... OBSERVED`).
If copy-back lands into B often, the record is demoted at the first landing and the route goes quiet (line: `our writes` > 0, `records
demoted` > 0); then stage 2 = an after-landing hook instead of demotion.

## 2. Tests (targeted, through the lock; NOT check.py)
`cargo test -p victory-gpu --lib -- semroute watch::tests::a_view_mapped watch::tests::a_write_told watch::tests::a_write_is_reported
--test-threads=1`: `test result: ok. 13 passed; 0 failed` (log W\logsrch4-impl-1-tests3.log). Watch-level cases on two real views of
one section (pool 0x404, tiled 0x801): a tiled view mapped anew leaves the pool view guarded (route on) and makes it check again (route off,
the control half); a store through the pool view still reaches the tiled copy; our told write at the tiled view reaches the pool view and
demotes; a title store through the guarded tiled view demotes and opens the pool view. Mutations, each failing a named test: a told write
not passed on; fault hook not reached; CPU read-write taken for no-access; mapping skip past the record end; demotion ignored.
Not tested: the hooks' cost with the route on (one memclass read lock per looked-at arming / mapping / told write); the whole game.

## 3. What MAX's run must read
FAST + `VICTORY_SEM_ROUTE=tiledalias`, helipad, against FAST 30.5 / 30.2 ms. Line `semantic routes (VICTORY_SEM_ROUTE bits 1, ARCH4-IMPL-1)`:
positive control FOUND; both `(unaccounted 0)`; armings "not armed" > 0 and views mapped "others left guarded" ~tens per frame (0 = the
population is not where the record says: route vacuous); `our writes into CPU no-access views` and `records demoted now` (both > 0 =
route went quiet: stage 2); title stores at CPU no-access views 0 with "at other views" > 0. Beside it: `aliased guards ... other views,
X ms` (today 155-189 views, 2.6-3.7 ms), guards' lock waits, PROT vq/vp.

## Sources used
graphify-code (refresh / window / shadow nodes), graphify-notes (refresh cause, window, alias notes), graphify-kit + kit pages
(xmemmapphysicalpages, xmemvirtualalloc protection table) and the contracts MEM; ARCH4-SCOUT's ledger entries. Exa: not used (no
driver or D3D12 question: the matter is the console memory contract and our guards).
