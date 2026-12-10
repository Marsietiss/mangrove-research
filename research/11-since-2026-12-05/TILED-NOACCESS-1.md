# TILED-NOACCESS-1: hold the tiled-heap views PAGE_NOACCESS (VICTORY_SEM_ROUTE=tilednoaccess)

2026-12-06, Opus 5.5 (difficult implementation). no game launched, no sub-agents.
Worktree `W\build-arch4-impl`, branch `max/tiled-noaccess` from `max/arch4-impl` 554f6e0fd. Ledger: `ARCH4-LEDGER.md` sec. 2-3.
Labels: KIT (GDKX 10.0.26100.9661, contracts MEM), CODE (this worktree, file:line), EXA, TEST, GUESS. Not MEASURED in a game.

## 0. REV. 2 (after run 20261206-125439: `tiledalias` did not engage). Read this first; sec. 1-5 below are rev. 1.
Run MEASURED (exe 8630ce11b, FAST + tiledalias + PREP_SPLIT, helipad): armings "not armed" 0.0 every second, "armed as before
[CPU-accessible or no record]" ~all; maps "others left guarded" 146 / 510 a frame in the first seconds, then 0; our writes into
CPU no-access views 1.6-2.1 a frame; `records demoted now 1`; frame 30.05 / 29.75 vs 30.5 / 30.2 (noise 2.6 ms) = no change.

### Cause (CODE, this worktree; two separate defects)
1. Wrong population at the arming hook. The census (run 122027) counted ~98 guard arms a frame of blocks in CPU no-access
   reservations at `watch::guard_hold`, i.e. every arm. Those arms are the tiled view's OWN copy's askings (the window refresh
   reads the tiled view B; `protect_here` / `Arming::arm` -> `guard_hold`). The route only hooked `protect_alias` / `alias_note`
   (another view's asking arming B as an alias). A B block reaches that hook only when it is not already protected, and its own
   askings keep it protected, so the hook saw only the pool / texture blocks that B's asking arms as ITS aliases: "looked at
   55-254, all CPU-accessible". The 0.0 was true and permanent by construction, not a classification bug of the record lookup
   (`memclass::record_at` admitted B views at their maps correctly: "others left guarded" 146 / 510).
   Consequence: `tiledalias` alone cannot take those arms off without losing its observer (B's own guard is what catches a
   title store through B); the hold (`tilednoaccess`) can: a held block's arm is the state alone (no VirtualProtect), and the
   hold faults on any access. I_Lim of the rev. 1 design, not H_Lim.
2. Whole-record demotion. `semroute::our_write` demoted `(s, e)` of the record = the title's single 16 GB tiled reservation,
   for good, at the first write of ours (copy-back landing / `copy_mapped` into title / read-back, ~2 a frame): from that second
   on every map was "demoted record" and no view could be held. The fault paths did the same (`store_faulted`, `na_demote_at`)
   and opened the other views of the whole record (`sem_open_others(s, e - s)` over 16 GB).

### Fix (rev. 2, both values `tiledalias` and `tilednoaccess`; `hotpool` stays a refused value, independently switchable)
- Per-range state (`semroute.rs`): a TITLE breach (store fault at a guarded B view; read/store at a held view) demotes only its
  64 KiB block, for good (until the reservation changes), and opens the other views of that block's pages. Our own writes demote
  NOTHING: the 64 KiB blocks of CPU no-access records they touch are IN FLIGHT from the told call (`watch::writing`,
  `kernel_will_write`, `landing`, `kernel_writing`) until the write is accounted for (`watch::written` / `kernel_wrote`, a
  `WrittenOnDrop` guard, or the `KernelWrite` token's drop); counts per block (overlapping writes), then admitted again. While in
  flight a block is treated as before: another view's asking arms it, so a late landing through B faults and reaches the pool's
  copy (test `a_late_landing_of_ours_through_the_tiled_view_is_seen`). Told-after writes (`title_memory_written`, DirectStorage /
  XMem stream notices) open the others and mark nothing.
  End sites wired: host `copy_mapped` (title destination), host `write_mapped` retry, `shadow::put_changed`, `land::piece_at`
  merge, mod-menu memory write, `KernelWrite` drop, hle dstorage retry loop + stream notice, hle xmem `pages_written`.
- Our own writers are told directly (CONDUCTOR, the user's condition (c)): the released block is LENT (`NA_LENT`), not demoted;
  at its next own arming (`guard_hold`, same moment and caller as the read-only it replaces) it is held NOACCESS again if the route
  admits it (not in flight, not demoted), counted "held again at its own asking"; and a lent block that an arming put read-only
  while the write was in flight is held again when the write is accounted for (`noaccess_settle_lent`, under the guards' lock;
  counted "lent blocks held again when our write was accounted for"). Needed because in the default one-view opening mode a pool
  store marks such a block not clean without unguarding it, so no new arming would come (found by the first test run).
- Hold safety: before each hold / re-hold the protection arbiter's idle read-only pages there are given back (`prot::wake`), so
  a later PROT-LAZY give-back cannot put read-write over a hold (a hole in rev. 1, CODE reading of prot.rs give_back_idle).
- Admission line, per frame (`semantic routes (... TILED-NOACCESS-1 rev. 2)`): `armings of blocks of CPU no-access views
  (candidates) N = not armed [another view's asking a, held NOACCESS (the hold is the guard) h, held again at its own asking r] +
  armed as before [its own copy's asking, no hold (the observer of tiledalias alone) o, our write in flight on its range i, demoted
  range (title breach) d] (unaccounted 0)`; then maps (admitted / CPU-accessible / demoted range / our write in flight, unaccounted
  0); `our writes into CPU no-access views: told before W (B blocks in flight; record demoted by our own write: never, range in
  flight only) + told after A; accounted for D; blocks in flight now F`; title stores at CPU no-access views (violations) vs
  elsewhere; `ranges demoted now (64 KiB, title breaches) R`; the `tilednoaccess` part as in sec. 2.
  Candidates are counted where the census counted (`guard_hold`) plus the other-view hook's admitted ones (which never reach
  `guard_hold`): each arming in exactly one class.

### Contract map (rev. 2 changes only)
MEM-A5 / A13 / A15 / A16 / A22 KEPT (premises, KIT, unchanged). WT-A19 / CP-A25 KEPT: every pool-view store guarded and covered
as before (user condition (a)); a store through a no-access view: held -> faults and is released first; unheld under tiledalias ->
B's own guard faults (observer) -> its block demoted + others opened (condition (b), now per block). Our writes (condition (c)):
told -> others opened + range in flight until accounted for; a late landing faults (test). Stricter rule of ours dropped: "every
release demotes the whole record" (it disabled the route); replaced by per-block demotion for title breaches only. SILENT: none used.

### Tests (rev. 2) and what each must-fail case is
`cargo test -p victory-gpu --lib -- semroute watch::tests::a_view_mapped watch::tests::a_write_told watch::tests::a_write_is_reported
--test-threads=1` through the lock: `test result: ok. 26 passed; 0 failed` (log W\logs\tiled-noaccess-1-rev2-tests3.log, commit
67c376800 tree). `cargo check -p victory-hle` (lock): exit 0 (tests2.log). First runs: 24/2 twice (tests.log, tests2.log): both were
re-hold assertions; the second showed a real gap (a lent block armed read-only in flight stayed read-only), fixed in 67c376800.
New / changed cases (each names its must-fail):
- semroute `on_real_records_...`: a title breach demotes its 64 KiB block only, the next block stays admitted; ONE WRITE OF OURS
  marks only its block in flight, the other blocks of the same record stay admitted, and it is admitted again when accounted for
  (MUST FAIL if one write demoted the whole record, as rev. 1 did; mutation M5); two overlapping writes need both ends.
- watch `our_write_at_the_tiled_view_is_told_to_the_pool_view_and_is_in_flight_until_done` (whole-record / for-good demotion fails it).
- watch `a_late_landing_of_ours_through_the_tiled_view_is_seen` (the race: no in-flight arm = the pool's copy keeps old bytes).
- watch `the_tiled_views_own_armings_are_counted_as_candidates` (the run's 0.0: own askings must be candidates, unaccounted 0).
- watch `a_title_store_through_the_tiled_view_demotes_its_record` (now: its block only) and the held variant (never held again).
- watch `our_writer_through_a_held_view_releases_first` (+ held again at accounting and at its own arming; release must not demote).
- watch `a_kernel_write_into_a_held_view_lands_once_told` (+ the token's drop ends the in-flight mark; held again at its arming).
- watch `a_lent_block_is_not_held_again_while_our_write_is_in_flight` (no re-hold in flight; held again at once when accounted for).
Mutations, each alone, `semroute` filter, through the lock (log W\logs\tiled-noaccess-1-rev2-mutations.log):
(baseline = unmutated, `semroute` filter, 23 tests; M1-M3 from the first agent, log tiled-noaccess-1-rev2-mutations.log; M4-M6 and the baseline from the finishing agent, logs tiled-noaccess-1-rev2b-*.log; every mutation reverted, worktree clean after each)
- `BASELINE: exit 0; test result: ok. 23 passed; 0 failed; 0 ignored; 0 measured; 1972 filtered out; finished in 0.03s; failing: []`
- `M1 written() does not end the in-flight mark: exit 101; test result: FAILED. 20 passed; 3 failed; 0 ignored; 0 measured; 1972 filtered out; finished in 0.01s; failing: ['watch::semroute_tests::a_lent_block_is_not_held_again_while_our_write_is_in_flight', 'watch::semroute_tests::our_write_at_the_tiled_view_is_told_to_the_pool_view_and_is_in_flight_until_done', 'watch::semroute_tests::our_writer_through_a_held_view_releases_first']`
- `M2 in-flight ignored by the verdict: exit 101; test result: FAILED. 18 passed; 5 failed; 0 ignored; 0 measured; 1972 filtered out; finished in 0.01s; failing: ['semroute::tests::on_real_records_a_placeholder_view_is_admitted_and_a_store_demotes_it', 'watch::semroute_tests::a_late_landing_of_ours_through_the_tiled_view_is_seen', 'watch::semroute_tests::a_lent_block_is_not_held_again_while_our_write_is_in_flight', 'watch::semroute_tests::our_write_at_the_tiled_view_is_told_to_the_pool_view_and_is_in_flight_until_done', 'watch::semroute_tests::our_writer_through_a_held_view_releases_first']`
- `M3 guard_hold does not classify the armings: exit 101; test result: FAILED. 19 passed; 4 failed; 0 ignored; 0 measured; 1972 filtered out; finished in 0.02s; failing: ['watch::semroute_tests::a_kernel_write_into_a_held_view_lands_once_told', 'watch::semroute_tests::a_lent_block_is_not_held_again_while_our_write_is_in_flight', 'watch::semroute_tests::our_writer_through_a_held_view_releases_first', 'watch::semroute_tests::the_tiled_views_own_armings_are_counted_as_candidates']`
- `M4 a release for our access demotes: exit 101; test result: FAILED. 20 passed; 3 failed; 0 ignored; 0 measured; 1972 filtered out; finished in 0.05s; failing: ['watch::semroute_tests::a_kernel_write_into_a_held_view_lands_once_told', 'watch::semroute_tests::a_lent_block_is_not_held_again_while_our_write_is_in_flight', 'watch::semroute_tests::our_writer_through_a_held_view_releases_first']`
- `M5 one write of ours demotes the whole record (rev. 1): exit 101; test result: FAILED. 18 passed; 5 failed; 0 ignored; 0 measured; 1972 filtered out; finished in 0.01s; failing: ['semroute::tests::on_real_records_a_placeholder_view_is_admitted_and_a_store_demotes_it', 'watch::semroute_tests::a_kernel_write_into_a_held_view_lands_once_told', 'watch::semroute_tests::a_lent_block_is_not_held_again_while_our_write_is_in_flight', 'watch::semroute_tests::our_write_at_the_tiled_view_is_told_to_the_pool_view_and_is_in_flight_until_done', 'watch::semroute_tests::our_writer_through_a_held_view_releases_first']`
- `M6 no re-hold when our write is accounted for: exit 101; test result: FAILED. 21 passed; 2 failed; 0 ignored; 0 measured; 1972 filtered out; finished in 0.01s; failing: ['watch::semroute_tests::a_lent_block_is_not_held_again_while_our_write_is_in_flight', 'watch::semroute_tests::our_writer_through_a_held_view_releases_first']`

### The run the conductor should do (one launch each, helipad, FAST, against FAST 30.5 / 30.2; launch noise 2.6 ms)
1. `VICTORY_SEM_ROUTE=tilednoaccess` (+ PREP_SPLIT=1 as before). This is the arm that can win: tiledalias alone keeps B's own
   arms by design (it is its observer). Read `semantic routes (... rev. 2)`:
   - ENGAGED = `held NOACCESS (the hold is the guard)` + `held again at its own asking` ~= the census's ~98 a frame (GUESS 60-100),
     `its own copy's asking, no hold` ~0, `(unaccounted 0)` twice + once in the tilednoaccess part, `live control FOUND`,
     `blocks held now` in the thousands and steady (0 = vacuous: stop), `ranges demoted now` small and not growing every second,
     `blocks in flight now` small (a number that only grows = an untold end site: name it from `told before` vs `accounted for`).
   - `our writes ... told before` ~2 a frame (expected, MEASURED in 125439) must now leave `armed as before: our write in flight`
     at a few a frame, not all; `title stores at CPU no-access views` 0 with `at other views` > 0.
   - Speed: PROT line vp/vq should fall by ~the held count; `aliased guards ... other views, X ms`; frame ms. Funding: beats FAST by
     more than 2.6 ms -> keep; within noise with the line clean -> detector at no cost (AUDIT value); slower -> park the per-map hold.
2. Only if the conductor wants the split: `tiledalias` alone again. Expected (CODE): armings `another view's asking` ~0 and `its
   own copy's asking, no hold` ~98 (the observer kept); its only saving is the maps ("others left guarded"), now no longer shut
   off by the first write. Not a speed candidate on its own (GUESS < 1 ms).
3. `hotpool`: still REFUSED (sec. 4), independently switchable; it waits on run 1's `our writes` / `ranges demoted` staying ~0.

### Not verified (rev. 2)
- No game run. Whole-workspace build not run (victory-gpu + victory-hle changed; the lib test build of victory-gpu compiles, hle:
  see the test log line). End sites: every `writing` / `kernel_will_write` / `landing` site found by grep is wired; a site added
  later without an end leaves its blocks "in flight" (conservative, visible as `blocks in flight now` growing), never unsafe.
- `record_changed` clears in-flight marks of a freed reservation; a later end of such a write decrements nothing (saturating per
  block), but an end landing on a block re-marked by another write in between would end that one early (U_Lim, rare: a free and
  a re-reserve of the same 64 KiB during one of our writes).
- The overlapped `ReadFile` that goes on after `KernelWrite` drops (its doc: a pre-existing gap at every level): its range leaves
  "in flight" at the drop, as the guard side's window already does.
- Cost of the per-arming record lookup (one memclass read lock per arming of any block while the route is on): NOT MEASURED.

## Question (user, CONDUCTOR.md last section)
Can `tiledalias` keep the console-inaccessible tiled views (B: views in the 0x801 placeholder reservation, filled by page-mapping
copies) at PAGE_NOACCESS for good, so no re-arm is ever needed there and ANY access through them faults (a live breach detector)?

## Verdict: FEASIBLE WITH REROUTING. Built as `tilednoaccess` (default off). `hotpool` = named, REFUSED value (sec. 4).
Reasons (each rests on the code or the kit, not on the route-off census zero; that zero is supporting evidence only):
- KIT: on the console B has no CPU access at all (MEM-A5 placeholder no-access, MEM-A15 a mapping takes the reservation's
  protection, MEM-A22 page-mapping copies change GPU page tables only, MEM-A13 the reservation is not mappable). Holding B
  NOACCESS makes our CPU view equal to the console's, KEPT. Every title store keeps going through the pool view A (MEM-A16),
  which is never held: its guards, faults and tracking are exactly as today (user condition (a)).
- CODE: the only things of ours that touch B's own address are listed in sec. 1; each is rerouted to our own never-guarded
  view of the section (`inplace::beside`, the same physical bytes) or gives the block back BEFORE it touches it. Nothing of
  ours needs that exact view (no H_Lim found).
- Anything not rerouted still faults (our code or the title's) and is caught by the handler, which restores coherent tracking
  first and then lets the access run. The only silent class is a kernel access we are NOT told of (sec. 1, row K?): U_Lim,
  named below.

## 1. Inventory: what of ours reads or writes through a tiled view's own address (worktree lines)
Reachability: B views are admitted only with `VICTORY_SEM_ROUTE=tilednoaccess` (route off: no hold, one load per hook).
Default FAST profile values are named where they gate a row.

| # | accessor | site | config reaching it | needs B itself? | under tilednoaccess |
|---|---|---|---|---|---|
| R1 | window-copy takes, refresh reads (`host::read`, `read_into`, `read_there`, `read_runs`) | host.rs:17181 `read` (all of them end here) | every config (safecopy on by default) | no: same bytes at `inplace::beside` | REROUTED per 64 KiB block to our section view (watch.rs:8109 `noaccess_read`); counted `our reads rerouted`; the hold stays. With `VICTORY_SAFE_COPY=0` not rerouted: the block is given back first (`reads not reroutable`). |
| R2 | `copy_mapped` (takes, texture uploads, title-to-title copies) | host.rs:16950 -> `read` | every config | no | via R1. Its fallback `read_sparse` (host.rs:17036) zero-filled any PAGE_NOACCESS region: now a held one is read through R1 (host.rs:17054), never zeroed |
| R3 | texture readers / detile | read title bytes through `copy_mapped` / `read_into` (shadow.rs 9004, 9339, 9501, 9622, 10223) | every config | no | via R1/R2 |
| R4 | `card_steps` mapped check (`mapped`, `mapped_cached`) | host/card_steps.rs:1105 / 1231 | FAST (MAPPED_CACHE) | no | `mapped` reads through `read_into` = R1 (true); `mapped_cached`'s VirtualQuery sees NOACCESS as not readable and falls to `mapped` (CODE comment "what it cannot settle goes to mapped"; NOT re-read line by line) |
| W1 | copy-back landings put back with `write_mapped` (shadow.rs:5229, 5263) | host.rs:17237 | UNIFIED_BACK=1 (FAST) when a declared range is at B (O-4: 4.55 MB/frame union declared at B, MEASURED 110408) | yes today (writes at B) | given back first (host.rs:17244, `our kernel writes`), demoted record; then written in place. I_Lim: a write through our section view + state opening would keep the hold (not built: each writer would need the new target) |
| W2 | told writers (`watch::writing`: landings, our zeros, lazy, `kernel_will_write`) | watch.rs:7810 | every config | yes (they write at B after the call) | given back first (`our told writes`), as above |
| W3 | texture read-backs (`texback`) | texback.rs:481 `copy_mapped(.., title_dst = true)` -> `kernel_will_write` -> W2 | texture read-back on | yes | via W2 |
| W4 | copy-back merge `safecopy::merge` (land.rs:770) and `put_changed` (shadow.rs:5238) | safecopy into title | UNIFIED_BACK / LAND_CHANGED (FAST) | yes | if told first: W2; if not: they FAULT (safecopy), the handler gives back (`our code faulting`) and the copy resumes. Coherent either way; counted |
| K1 | file reads into title memory (ReadFile, fread) | victory-hle files.rs:698 / 741 -> `kernel_writing` | every config | yes (the kernel writes B) | given back first (watch.rs:8218, `kernel file writes`). EXA: a kernel write into PAGE_NOACCESS FAILS with no fault (Wine kernel32 tests: WriteProcessMemory ERROR_NOACCESS, NtWriteVirtualMemory STATUS_PARTIAL_COPY; ReadFileEx ERROR_NOACCESS) |
| K2 | DirectStorage into title memory | dstorage.rs:2344 / 2364 / 2373 -> `kernel_will_write` / `kernel_writing` | every config | yes | via W2 / K1 |
| K3 | DirectStorage into physical pages (another address), told after with `title_memory_written(.., pages)` | xmem.rs:2317 / dstorage.rs:2375 | every config | no (bytes land through another view) | the told `open` of B is state-only (held), so B's copies take again: coherent, hold kept |
| K4 | a kernel access we are NOT told of (a title call the runtime passes straight to the host with a B buffer: WriteFile, send) | none known | U_Lim | (console: such a call with a no-access buffer fails too) | NOT caught (fails with an error, no fault). The console contract makes it a title error as well (MEM-A5); the same blind spot lazy.rs documents for its pages |
| G1 | GPU imports of title addresses (`OpenExistingHeapFromAddress`) | inplace.rs:247 / 305 | INPLACE / ARCH-1 | no | not reachable: imports take private memory committed whole (`private_whole`, MEM_PRIVATE) or a whole section view of ours; B is MEM_MAPPED |
| G2 | heap twin, unified back, BAR windows | heap_twin.rs, shadow/ | FAST | no | heap twin = 32-bit private heap (map_alias returns before mapping for it, xmem.rs:2808); BAR windows / unified back are GPU buffers filled by R1 takes |
| M1 | page-mapping copy handling | xmem.rs:2801 / 2858 -> `change` / `map` / `show` -> `title_memory_remapped` + `title_memory_view` | every config | maps/unmaps only, no bytes | the hold is made at `title_memory_view` (inplace.rs:507) AFTER the commit through the view (xmem.rs `commit_shown` uses the view address: done first); `remapped` / `unmapping` / `freed` forget the hold (watch.rs:7992) |
| P1 | the write watch's own guards (arming, opening) | `guard_hold` watch.rs:4248, `guard_open` watch.rs:4282 (all arm/open sites end there; ARCH-2 parts sites refused) | every config | changes B's protection today | state only for a held block: no protection call (NOACCESS is stricter than read-only; an "open" state is safe since any store faults into the release) |
| P2 | other protection owners: lazy landing, ARCH-1 lease, GPU_OWNED, reader probe | lazy.rs:465, arch1_lease, gpuowned.rs:658, probe.rs:79 | lazy: FAST; others off | lazy: no (private memory only, `title_memory_private`) | lazy unreachable on B (section views); lease / GPU_OWNED / probe: `tilednoaccess` REFUSED when on (line says why) |
| D1 | debug readers: mod-menu memory view, replay hook | host/modmenu/memory.rs:175, replay/hook.rs:82 | menu / replay (off in FAST) | no | they VirtualQuery and skip non-readable pages: they show a held view as unreadable (debug only, no tracking effect) |
| D2 | census readers (SEM_CENSUS, canaries) | through R1 | census on | no | via R1 |

ARCH-2: every route REFUSED (as before; its parts assume a store faults at its own view).

## 2. What was built (`VICTORY_SEM_ROUTE`, read once, default unset)
- `tiledalias` (as built, 554f6e0fd): unchanged.
- `tilednoaccess` = `tiledalias` + holds. At each admitted map (`inplace::title_memory_view`) the view is held PAGE_NOACCESS
  (`watch::noaccess_hold_view`: under the guards' lock, after armings / openings in flight settle; one VirtualProtect per map).
  Refused (counted, then treated as a writer as before: `views_mapped`): not whole 64 KiB blocks, protection call failed.
- The write watch keeps B's STATE (protected / clean / published / opened by A's stores) exactly as today; only the protection
  call is skipped for a held block (P1). So B's copies are told of A's stores as before (tracking of the writable alias kept).
- Release = the fallback (`watch::noaccess_release`), BEFORE the access proceeds: record demoted (no new holds; tiledalias arms
  its views as before), protection read-write, the block's state opened (its copies take it again), the other views of its pages
  opened (as a writer's mapping would have). Bytes: every view of a section page shows the same physical bytes, so no bringing up
  is needed (no copy stands between views). Then the faulting instruction runs again. Reads and writes both.
- Fault handler (watch.rs:9313, first in `on_write`): any read/write access violation at a held block -> release, counted as
  `title reads` / `title stores` (violations: console no access) or `our code faulting` (safecopy, or the instruction is in our
  own image).
- Kernel writes (no fault): released first at every told site (W2, K1, W1) = the "named, counted" treatment; K4 is U_Lim.
- `hotpool`: named, REFUSED with its reason printed (sec. 4).
- Admission line (appended to the `semantic routes` line): `tilednoaccess (TILED-NOACCESS-1): live control FOUND|MISSED ...;
  admitted views mapped N = held NOACCESS h + refused, treated as before [not whole 64 KiB blocks u, protection call failed f]
  (unaccounted 0); blocks held now H; blocks given back ... this report: title reads r + title stores s (violations ...; must be 0)
  | our code faulting o + our told writes w + kernel file writes k + our kernel writes q + reads not reroutable n; our reads
  rerouted to our view of the section P pieces M MB; held blocks whose view went G`. Each tiled view is in exactly one category:
  tiledalias's `views mapped` split (admitted / generic / demoted) + this split of the admitted ones (held / refused x2).
- Live positive control in the SHIPPING configuration: at the first report with the value on, a section page of ours is held
  through the same bits, read by our code, and must come back through the real handler with the planted byte (FOUND / MISSED).

Contract map: MEM-A5 / A13 / A15 / A16 / A22 KEPT (premises; B as the console has it). WT-A1 KEPT (no store waits; a fault-and-
release replaces a guard fault). WT-A19 / CP-A25 KEPT for every store a conforming title makes (through A, unchanged) and for a
nonconforming store through B (lands after the release, tracked). Title-visible behaviour: none for a conforming title; a
nonconforming access through B behaves as it does today (it lands), only counted. Stricter design rule of ours: every release
demotes the whole record and opens the other views. SILENT: nothing used.

## 3. Tests (targeted, through the lock; NOT check.py)
`cargo test -p victory-gpu --lib -- semroute watch::tests::a_view_mapped watch::tests::a_write_told watch::tests::a_write_is_reported
--test-threads=1`: RESULT_LINE (log `W\logs\tiled-noaccess-1-tests2.log`). New cases on two real views of one section (pool 0x404,
tiled 0x801, the tiled one mapped anew after the records, as the runtime does), each with its must-fail case:
- `the_tiled_view_is_held_noaccess_and_only_with_the_route_on` (an arming leaves the hold; route off = no hold);
- `a_title_store_through_a_held_view_lands_and_is_tracked` (counted as title, the byte lands at the pool view, both copies told, record demoted);
- `a_title_read_through_a_held_view_sees_the_current_bytes`;
- `our_writer_through_a_held_view_releases_first` (told = no fault; untold = a fault of ours, still lands);
- `a_kernel_write_into_a_held_view_lands_once_told` (control half: WriteProcessMemory fails on NOACCESS with no fault);
- `our_reader_is_rerouted_and_the_hold_stays` (`read_into` + `copy_mapped`: current bytes, no fault, hold kept);
- `the_live_control_is_found`, `the_admission_line_accounts_for_every_admitted_view`, and the parse / refusal case in semroute.
Mutations (each applied alone, one test filter, through the lock; log `W\logs\tiled-noaccess-1-mutations.log`): MUTATION_LINES

## 4. hotpool (O-2): REFUSED value, what it waits on
Not built. Waits on (1) one census run's `named by askings X MB/frame, taken Y MB/frame` for the rewritten-all-the-time tiled blocks
(the cost of copying what is asked) and (2) a tiledalias or tilednoaccess run whose `our writes into CPU no-access views` and `records
demoted now` stay ~0 (else B has no admission fact). `VICTORY_SEM_ROUTE=hotpool` prints this and runs nothing of it.

## 5. What MAX's runs must read (FAST, helipad, against FAST 30.5 / 30.2 ms; one launch per arm, no baseline arm)
- `tiledalias` alone (as in ARCH4-IMPL-1 sec. 3): `semantic routes` line, both `(unaccounted 0)`, armings "not armed" > 0, views
  mapped "others left guarded" ~tens/frame; `aliased guards ... other views, X ms` (today 155-189 views, 2.6-3.7 ms).
- `tilednoaccess` alone: the same plus the tilednoaccess part: `live control FOUND` (MISSED = the handler branch is not reached:
  stop); `held NOACCESS` ~= tiledalias's "others left guarded" per frame (GUESS ~88 maps/frame, SCOUT) with `(unaccounted 0)` and
  refused ~0; `blocks held now` in the thousands and steady (0 = vacuous: the population is not where the record says);
  `title reads + title stores` = 0 (a non-zero = a title access through B: the O-1 premise broken for that record; it is demoted
  and keeps working, but read the address); `our ...` columns: which writers of ours meet B per report (W1/W2 > 0 every report =
  the route goes quiet on those records: next step = write through our section view instead of releasing); `reads rerouted` MB
  ~ the 12.4 MB/frame "cpu-only" window refresh (if ~0: takes do not reach B through `host::read`: look). Beside it: PROT line
  vq/vp (should fall by B's own arm/open calls), `guards' lock` waits (the hold takes the lock once per map: watch it), frame ms.
- Both values are one switch value each; `tilednoaccess` includes `tiledalias` by construction (its admission is the fact), so
  "tilednoaccess minus tiledalias" = the hold's own cost/benefit. Funding: tilednoaccess beats tiledalias by more than the 2.6 ms
  launch noise -> keep; within noise and the breach line clean -> it is the detector at no cost, keep as AUDIT value; slower by
  > 2.6 ms (lock waits / VP per map) -> park the per-map VirtualProtect (I_Lim: map the view NOACCESS in xmem `show` instead).
- Expected (GUESS): cost +88 VirtualProtect/frame (~0.4-1.3 ms summed) + 88 guards-lock takes; saving = B's own-copy arm/open
  protection calls (part of PROT vq/vp ~418+439/frame, 4.3 ms summed in 110408) and the census need. Wall: NOT MEASURED.

## Not verified
- No game run. The whole-crate `cargo check` of the other crates: NOT run (only victory-gpu changed; its lib test build compiles).
- The cost of the hold per map and the extra guards-lock takes: NOT MEASURED.
- K4 (kernel accesses we are not told of): U_Lim, not observable by this route.
- `mapped_cached`'s fallback to `mapped` for a NOACCESS region: read in its comment, not traced line by line.
- `beside` is called without `title_memory_reading` held in R1: if B is remapped during the read, our section view still shows the
  bytes B showed until the remap (a direct read in that window would fail or see the new mapping; remap invalidates the copy anyway).

## Sources
graphify-code (inplace / watch nodes), graphify-notes (PAGE_NOACCESS history, section views), contracts MEM via the ledger and
ARCH4-IMPL-1 (kit rules MEM-A5/A13/A15/A16/A22; kit graph not re-queried: no new title-visible question), Exa (Microsoft memory
protection constants; Wine kernel32 virtual.c tests for kernel R/W at PAGE_NOACCESS and VirtualProtect NOACCESS on MEM_MAPPED views).
