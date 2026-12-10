# PIECES-SHARE-1: one shared detour so Larp's pieces and the stretch fix run together (Opus 5.5, 2026-12-07)

Branch `max/pieces-share` from integration c9350aab6, commit 0ecaca30b, worktree `W\build-pieces-share`.
No new switch: every consumer keeps its own (VICTORY_LARP_PIECES / VICTORY_PIECES, VICTORY_STRETCH_BACK, VICTORY_WCHEAP,
VICTORY_COPYBACK_DECLARED). Sources: graphify-code (query on the installers; the snapshot predates the pieces sites, so the
tables were read in the worktree), the Larp donor `ref\larp-scout-20261207\apps\larp\src\pieces.rs` (`create` / `lock`: one
function per site, each consumer behind its own flag; GPL-3.0-or-later, credit Larp). Kit: not used, no title-visible meaning
changes (SILENT, below).

## Cause
- MEASURED, run 20261207-215324: `readers 3 of 3 placed (VICTORY_STRETCH_BACK=Route ...)`, then `pieces NOT placed
  (VICTORY_LARP_PIECES=liveplus): ... gbuf_create_resource at title+0x6dc20 is [e9, fb, 24, f5, ff], not [41, 57, 41, 56, 56]`.
- MEASURED, run 20261207-215143: same with `heapfeed hooks for the feed: 17 of 17` and `heap hooks 20 of 20` placed.
  Heapfeed is NOT a party to the clash: the readers detour is what held 0x6DC20.
- MEASURED, run 20261207-215440 (STRETCH_BACK=0): `pieces 2 of 2 placed`, title side placed.
- CODE: of the 56 table sites in `crates/victory-hle/src` (heap_hooks incl. heapfeed's, finals, wcheap, readers, pieces,
  larp_title incl. its 13 loads, arena_free, phases), only two are named by two installers:
  `gbuf_create_resource` title+0x6DC20 (readers_hook, pieces_hook, larp_title R1 compare) and `tex_lock` title+0x5121690
  (readers_hook, larp_title R2 compare). `gbuf_release` 0x4FAFDB0 (pieces) and `gbuf_release_parts` 0x4FAFE10 (readers) do
  not overlap. subrender_hook finds its sites by search (`detour_found`), not by table: not in the scan (U_Lim; no overlap
  seen in any run).

## What changed [S1]
- `crates/victory-hle/src/shared_sites.rs`: `CREATE` and `LOCK`, one detour each. The first consumer that is on places it
  after comparing the table's entry (`victory_loader::detour::detour`); a later one rides (`Joined::Rode`) if its table's
  entry is the verified one, else is refused (named). `Site::entry_bytes` gives a held site's verified entry, so later
  comparisons (pieces_hook, readers_hook, larp_title::read_sites) pass instead of reading our jump.
- Order (by slot, not by install order): readers outermost, pieces innermost. Why: the pieces layer marks the creation
  (`larp_pieces::making_begin`) for the title's device method inside the call and rewrites +0x38 after it
  (`larp_title::after_create`); innermost, nothing of ours runs between its mark and the title. The readers layer reads
  +0x18 / size / +0x10, which the pieces layer does not write (CODE: after_create writes +0x38 only), so it sees the object
  as the title's caller will.
- Return value: `Site::run` calls the title's function exactly once and returns its rax unchanged; a layer that skips
  `next`, calls it twice or panics cannot change that (tested).
- `tex_lock` takes one argument; the shared hook has two and passes rdx on (volatile argument register, never read by the
  callee: CODE, MS x64 ABI).
- Default off: no consumer on = no `join` = no detour, no title byte touched (CODE: each install still returns first on its
  switch, unchanged).
- New startup lines (one per join; the last per site is complete):
  `shared  gbuf_create_resource at title+0x6dc20: one detour, 2 consumer(s) in call order (outermost first): readers, pieces`
  `shared  tex_lock at title+0x5121690: one detour, 1 consumer(s) in call order (outermost first): readers`
- Contract: SILENT (as heap_hooks / finals_hook): the entry becomes a jump and the function runs as it was. This change
  only lets one jump serve several observers. The pieces title side keeps its CP-A14 / LD-A1 exceptions (LARP-PIECES-1
  sec. 3), unchanged here.

## Tests [S2]
In `shared_sites::tests` (victory-hle, lib):
- `readers_then_pieces_then_title_side_all_place_on_the_shared_sites`: the must-fail. Stand-in functions with the title's
  exact entries on our code pages, the real tables and the real layers: readers places both; pieces' OLD raw comparison
  refuses (today's run failure), through the shared site it passes and rides; larp_title's refusal passes for R1 and R2
  (and refuses on the raw bytes); census names `readers, pieces`. Before this commit the API did not exist and
  pieces_hook compared raw bytes: the run lines above are the failing case.
- `shared_site_carries_every_consumer_once_in_slot_order`: on a real code page, inner joins first and places, outer rides;
  a second plain detour is refused (old way); the trace is outer-inner-title-inner-outer with the title once and rax
  unchanged; a table with other bytes cannot ride.
- `shared_chain_calls_the_title_once_whatever_a_layer_does` (skip, panic, none).
- `no_other_site_is_named_by_two_installers`: fails when any new table site is named by two modules outside the shared
  ones (covers heapfeed / heap_hooks, wcheap, finals, larp_title loads).
Result: see the table and the WORKBOARD line (lock run, `cargo test -p victory-hle --lib -- shared_sites pieces_hook
readers_hook larp_title wcheap heap_hooks`).

## For MAX: the launch [S3]
Profile: the user's `profile-prep1c.txt` (run 215440: LARP_PIECES=liveplus, _RESEND=tracked, _ASKS=cached, WC_PIECES=2,
STRETCH_BACK=0), changed in two lines:
- `VICTORY_STRETCH_BACK=1` (was 0)
- `VICTORY_HEAPFEED=check` (new; drop it if the user's play config must stay as it was)
Log lines that prove placement (all must be present):
1. `readers 3 of 3 placed (VICTORY_STRETCH_BACK=Route, ...)`
2. `shared  gbuf_create_resource at title+0x6dc20: one detour, 2 consumer(s) ...: readers, pieces`
3. `shared  tex_lock at title+0x5121690: one detour, 1 consumer(s) ...: readers`
4. `pieces  2 of 2 placed (VICTORY_LARP_PIECES=liveplus; ...)`
5. `larp pieces title side  placed (...)`
6. `heapfeed    hooks for the feed: 17 of 17 heap hooks placed (VICTORY_HEAPFEED=...)`
Any `NOT placed` line = the run answers "no"; stop it. Then the picture check (30-frame sheet + blink map) on characters
(the stretch) and the prep number (preparing 23-27.7 ms with pieces vs 38.6 without, MEASURED 215440 / 214601).
GUESS: cost of the shared chain is one extra indirect call and four atomic loads per creation / lock: not measured.

## Scope
| id | status | evidence / what is left |
|---|---|---|
| S1 | done | CODE: shared_sites.rs + readers_hook / pieces_hook / larp_title through it; commits 0ecaca30b, 947e38ae0. gbuf_release and gbuf_release_parts are not contested (different sites); heapfeed has no shared site |
| S2 | done | MEASURED test: lock run 22:08:59, `cargo test -p victory-hle --lib -- shared_sites pieces_hook readers_hook larp_title wcheap heap_hooks`: 18 passed, 0 failed |
| S3 | done | queued `max/pieces-share` 947e38ae0 (owner PIECES-SHARE-1); profile difference and the six placement lines above. The launch itself is MAX's (not run: agents never launch) |

## Also fixed (pre-existing, found here)
`larp_title::tests::larp_title_root_view_setters_store_as_given` crashed (0xc0000005): its context buffer was 0x1_3000 bytes
but `graphics_root_view` reads/writes +0x4_7A00 (GRAPHICS_PAGE_AT); heap garbage there was taken as a page and the title's
release called at base 0. Buffer now 0x4_8000 (commit 947e38ae0). CODE; whether it also crashed on c9350aab6 was not run
(layout-dependent; the read is out of bounds there too).
