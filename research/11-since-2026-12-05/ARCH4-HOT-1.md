# ARCH4-HOT-1: hot backings, bypassed by physical backing (ARCH4-HOME-SCOUT-1 F1)

Agent: ARCH4-HOT-1 (architecture + difficult implementation, Fable 5.2), 2026-12-06.
Worktree `build-arch4-hot`, branch `max/arch4-hot` (from `integration` 2f08ee7f6). No push, no game launched by me.
Labels: KIT / MEASURED / CODE / GUESS; limits H_Lim / I_Lim / U_Lim.

## 0. One paragraph
The title rewrites ~60 pool pages every frame through a writable view (A); the card reads them through another view
of the same physical page (B, the tiled window). Each such page ran one cycle a frame: take at B, every view made
read-only, the title's store faults, views opened, B stale again. `VICTORY_GUARD_HOT` admitted 0 of 84 because its
unit is the written address (A) while the re-arm comes through B's asking. Here the unit is the physical page
(`physrec::Key::Phys(section, offset)` from `inplace::backing_of`; no second alias table). A page with a write fault
at ANY of its views in N frames in a row is hot. While hot, an asking that finds one of its blocks written reports
it (as before) and then neither arms any view of the page nor notes the block clean. So nothing of it is armed,
nothing faults, and every asking reports it: a plain copy at every asking (cheapest valid route: it was taken 9
frames of 10 anyway).

## 1. Switch (one, default off)
`VICTORY_SEM_ROUTE` gains two names, read by `watch/hotback.rs` (not route bits of `semroute`):

| value | what | default |
|---|---|---|
| unset / anything else | nothing looked at: one relaxed load per hook, every path as before | yes |
| `hotpoolcount` | count stage: finds the hot backings and prints the admission line; arms, opens and tells nothing of its own | |
| `hotpool` | live: hot backings left unarmed and reported at every asking | |

Launch switch (read once), I_Lim: not a live switch. Tunables (launch): `VICTORY_HOT_BACKING_N` (frames in a row,
default 8, 2..64), `VICTORY_HOT_BACKING_RECHECK` (frames between re-arms, default 64).
`hotpool` runs as a count (the line says `hotpool REFUSED: <why>`) when ARCH-2 is on (its parts assume every store
of a guarded block faults) or `VICTORY_GUARD_HOT`'s bypass is on (value other than unset / 0 / 1).
It combines with `tiledalias` (comma separated), but then the observer prints NOT OBSERVED (that route leaves views
unarmed by design).

## 2. Design
### 2.1 The one invariant (why no store is lost)
The watch's own rule, unchanged: a block is noted clean only after `cover` / `protect_here` made EVERY view of its
page read-only. The route never notes anything clean, never sets `PUBLISHED`, never changes a protection: it only
declines to arm. A hot backing's blocks are in the state every block is in between a write fault and the next asking
(open or stale, not clean, not published), for longer. So the hot state may be wrong in either direction:
- hot but no longer written: copied at every asking for nothing until the re-check cools it (cost only);
- cold again: the next asking takes the old path from that same state: reports the block, arms every view, and only
  then does the caller read it. A store between the last hot copy and that re-arm landed in a block that was not
  clean: that asking reports it, and the copy made after the re-arm holds it. A store after the re-arm faults.
Hot -> cold therefore needs no separate "re-arm before the frame" step that could be forgotten: there is no path
from hot to clean except the old one. (CODE; tests sec. 5.)

### 2.2 State (per backing, in `hotback::Table`, a leaf lock)
`written(key, frame)` from the fault handler (beside `hot::written`): streak of consecutive frames; N in a row = hot.
`decide(key, frame, views, card_written)` at `guard()`'s loop for each block of the answer: not hot / ADMIT / refused
(sticky per record) / COOLING. `sweep(frame)` at the first asking of a frame.
Leaving hot: (a) re-check: every RECHECK frames one asking takes the old path (armed once); a fault after it keeps
the backing hot, none within a whole frame and it is cold; (b) idle: no asking met it for 16 frames; (c) refused.
In count mode and for refused backings (old path: every write faults) the run simply ends when a frame has no fault.

### 2.3 The consumer for whom "written" is not harmless (found while building; not in the scout note)
A false "written" is free for a consumer holding title bytes alone. It is not free for a copy the CARD writes
(shader stores): stores left on the card (`unified_back`, `wc_no_back`) are overwritten by a take of the whole page
(`unified_keep_stores 0`), and stores being copied back are raced by a take made before their landing. Today that
happens when the title really wrote the page; a take at every asking would do it at every asking (several per
frame), e.g. between a compute pass's store and the draw that reads it. So a backing shown where the card writes a
copy is REFUSED: `Shadow::declare_gpu_writes` (the one door of every declared shader write outside placed heaps)
notes the range, `decide` refuses a backing any view of which is noted; the note goes when the mapping there changes.
A backing bypassed BEFORE the card first wrote there is refused from the next asking, which still reports it once
(counted: `refused after being bypassed`).
RISK for the prize (U_Lim, the count run answers it): run 122027's unified line says 236 MB/frame of shader writes
are declared in "cpu-only" class memory (= the tiled window per the scout) and all copied back. If those declared
ranges cover the hot blocks, most candidates are refused and the live stage has little to do. Declared ranges are
broad (unsized views to the window's end). Narrowing, if the count shows it (I_Lim, not built): refuse by the bytes
that actually land (`landed_beside` / `put_beside` ranges) or by sized declarations only.

### 2.4 Route table (cheapest valid route)
| population | valid routes | cost per frame | chosen |
|---|---|---|---|
| backing written every frame, read by the card through another view, no card-written copy | guard + fault + re-arm every view (today); plain copy at every asking (this); ARCH-2 parts | today: 6.5-9.3 ms summed thread time in the cycle (MEASURED, scout); this: +0.6-0.75 MB/frame = ~0.15-0.2 ms (MEASURED bytes run 122027: named 5.00-5.13, taken 4.34-4.38 MB/frame; 4 MB/ms) | plain copy |
| same, with a copy the card writes | guard path only (a take at every asking can overwrite card stores) | as today | guard path (REFUSED) |
| backing shown at more than 64 views, or with no view record | guard path | as today | guard path (refused, named) |
| everything else (written less often) | guard path | as today | not a candidate |

## 3. Contract map (docs/contracts; kit GDKX 10.0.26100.9661 via the contracts, own words)
| rule | what the route does | status |
|---|---|---|
| MEM-A16 (one page, same bytes at every address) | the premise: the unit is the page, not the address | KEPT (premise) |
| CP-A25 / WT-A19 (the bytes the card reads are those at the submit's asking) | taken at every asking, inside the submit | KEPT |
| WT-A1 (title stores do not fault or wait visibly) | fewer faults and waits on title threads | KEPT, better |
| MEM-A33 (page protection the title set) | host protection stays writable where it was read-only by our hand; same class as `VICTORY_GUARD_HOT` | SILENT (host-only, nothing title-visible measured or expected) |
| CP-A2 (the moment the GPU reads) | a take torn by a concurrent title store is the title's own race, as today | SILENT, NOT OBSERVED |
| MEM-A17 (one cache mode per page) | untouched | KEPT |
| LD-A1 (landing order) | FAST's known break, unchanged; card-written copies are refused so the route adds no take that races a landing | unchanged |
| FPS-A1 (16.67 ms) | BROKEN before and after (helipad 30.5 / 30.2 ms); this is a 1-3 ms GUESS | BROKEN |
Our design rule "title wins" is stricter than the contract and is kept: a reported block is taken from title memory.

## 4. Consumers of guard / write-watch state: how a hot backing answers each
Registry in code: `hotback::RAW` (47 functions of `watch.rs` touching `PROTECTED` / `PUBLISHED` / `Guards::clean`),
`hotback::RAW_SUB` (4 in `watch/*.rs`), `hotback::CONSUMERS` (30 `(question, file)` pairs outside the watch). Tests
fail when a new one appears without a row (sec. 5). In short:

| consumer | site | answer while hot |
|---|---|---|
| refresh askings (`writes`, `writes_now`, `track`, `asked`, `parts_written`, `journal_read`) | shadow.rs `update_free_legacy` 9059, memory.rs, texture.rs, descriptor.rs | block is in the answer and noted in the journal at EVERY asking: "written" |
| `nothing_new` / `taken_holds` | shadow.rs | never published; the journal holds a number above the copy's take from each asking |
| `published` / `block_published` (copy-back landing: `Shadow::landed`, land.rs `taken()`, LAND_CHANGED) | shadow.rs 11050, land.rs | false: never "unchanged since", the conservative branch |
| `written_since_taken` (`fill_is_titles`, VICTORY_FILL_TITLE, default off) | host.rs 5237 | true at an open view, "not known" at a view still read-only: the state after any fault |
| texture pass (`arm_for_textures`, `tells_textures`, `tell_textures`) | draw.rs 4231, watch.rs | told at every admitted block (the tell the fault would have made); its look two frames on asks again |
| heap twin, descriptor mirror (`track` / `writes_now` on private write-watched memory) | heap_twin.rs, descriptor.rs | not view memory: no backing record, never a candidate |
| landings and told writers (`put_beside`, `landed_beside`, `guards_any`, `writing`, `kernel_writing`, `title_memory_written`) | titlewrite.rs, land.rs, watch.rs | they only open / un-clean (hot blocks already are); beside a view still read-only the put goes beside the guard as before; backings with card-written copies are refused anyway |
| hints on `PROTECTED` (`guarded`, `guarded_any`, `guard_armed`, `guarded_or_bypassed`, `last_look`, probe `guards_any`) | descriptor.rs, lazy.rs, physrec.rs, shadow.rs 9081, arch1_lease.rs, probe/class.rs | an open view reads "not guarded": cost only (a copy's `watched` note stays GUARDED once set; a range of open views only costs one refused kernel asking; askings AT pool views: 0.0 a frame MEASURED) |
| epoch snapshots (`epoch::invalidate`) | watch.rs guard loop | invalidated at every admitted block |
| ARCH-2 parts / backing / journal stamp, `VICTORY_GUARD_HOT` bypass + compare | arch2, watch/backing.rs, watch/hot.rs | live refused while either is on (named on the line) |
| copies the card writes | shadow.rs `declare_gpu_writes` | REFUSED (sec. 2.3) |

Our own writers into a hot backing, explicitly: copy-back landings and texture read-backs go through `put_beside` /
`writing`; both are "open" operations (they take cleanness away, never grant it), and the block is in every answer
anyway. The kernel's writes (`kernel_writing`) the same. None of them needs the block to have been armed.

## 5. Tests (targeted: `cargo test -p victory-gpu --lib -- hotback --test-threads=1`, through tools\lock)
RESULT (through tools\lock, 12-06 14:11-15:09): `test result: ok. 26 passed; 0 failed; 0 ignored; 0 measured; 1982
filtered out` on the live-stage head; the count-stage commit alone: 17 passed (its own run, see the board line).
SWITCH REGISTRY (`-- switches::`, 15:12, on this branch's base 2f08ee7f6): `test result: FAILED. 19 passed; 1 failed`
= `every_victory_variable_read_is_declared` names VICTORY_FREECAM_CONSISTENT, VICTORY_SEM_ROUTE and
VICTORY_STALL_STACKS: all three are undeclared on the BASE (semroute.rs:83 reads SEM_ROUTE there already); none is a
name this branch adds (VICTORY_HOT_BACKING_N and _RECHECK are declared with launch_var! and not named).
`integration` declares VICTORY_SEM_ROUTE in semroute.rs since d95f6a1dc, so the merged tree has it declared
(NOT RUN on the merged tree: no merge was built here). Its text there names only `tiledalias`: add `hotpoolcount`,
`hotpool` to that sentence at the merge.
MUTATIONS: 13 of 13 made their named test fail (one cargo run each, same filter): M1 bypass notes the block clean
(-> lost-store test + 6 more), M2 the re-check does not re-arm (-> lost-store test), M3 card-write note ignored,
M4 no texture tell at the skip, M5 counting leaves views unarmed, M6 a loop exit without a fate, M7 observer blind,
M8 keyed by address instead of by backing (-> the route's own test: never admitted), M9 cools before a whole frame,
M10 the card-write hook removed from `declare_gpu_writes` (-> wiring test), M11 a new function reading `PUBLISHED`
in watch.rs (-> registry), M12 a new `watch::guarded` caller in another file (-> registry), M13 a fault does not
keep a re-checked backing hot. Baseline and restored source: 26 passed. (The script's own verdict column was wrong,
it counted cargo's "error: test failed" line as a compile error; judged from the failed-test lists in its log.)
`watch/hotback.rs` (17, the table, the registry and the wiring):
- `every_hook_is_wired_at_its_site` (reachability: each hook's call is at its one site; the card-write note inside
  `declare_gpu_writes`; the fault hook in the handler's guarded-store branch);
- names parse; the planted positive control (7 cases) is found; N frames in a row and not fewer; a fault at any view
  counts for the backing (control: alternating addresses make no run, GUARD_HOT's 0 of 84);
- card-written refusal sticky, counted when it comes after a bypass; too many views / no record refused by name;
- re-check arms once and a fault keeps it hot; no fault cools it, never before a whole frame; idle cools; count mode
  decides as live and never re-checks; observer predicate; one fate per met block, a path without a fate is
  `unaccounted`; line off by default;
- REGISTRY (must fail on a new consumer): `every_function_that_touches_the_guards_state_has_an_answer` (source scan
  of watch.rs and watch/*.rs against RAW / RAW_SUB, with a planted new reader), `every_file_that_asks_the_watch_
  about_writes_has_an_answer` (scan of the crate against CONSUMERS), `every_exit_of_the_askings_loop_names_a_fate`
  (the loop's 5 `continue`s and 8 fate calls between the HOTBACK-LOOP marks are pinned).
`watch/hotback_tests.rs` (9, the real guard and fault handler over two views of one section):
- hot backing left unarmed, no fault, reported at EVERY asking (control: counting arms as before);
- LOST-STORE MUST-FAIL: `a_store_between_the_last_hot_copy_and_the_rearm_is_not_lost` (store through the open view
  after the last hot copy, before the re-check's re-arm: reported, the title's view armed before the copy);
- re-check with no write cools, faults track it again; cold after idle still reports the store made meanwhile;
- card-written backing refused (noted before hot: never bypassed; noted while bypassed: armed at the next asking);
- counting answers every asking as with the route off (and live differs: the sequence can tell);
- texture pass told at an admitted block; observer finds a planted clean view beside a writable one (at a meeting and
  by the once-a-frame look); a mapping change forgets the card note of its addresses.

## 6. The two runs (conductor; I launch nothing)
Pose helipad, FAST, exe = integration with this branch merged. Reference 30.5 / 30.2 ms (ledgered), launch noise 2.6 ms.
The log line (one per report) starts: `hot backings (VICTORY_SEM_ROUTE=...`.

Run 1, COUNT: FAST + `VICTORY_SEM_ROUTE=hotpoolcount` (add `VICTORY_SEM_CENSUS=1` for the cross-check lines).
Read on the line:
- `positive control FOUND (planted 7, found 7)`; `(unaccounted 0)` twice;
- `candidates now N = admitted a + refused by consumer [a copy the card writes c] + too large + no record + cooling`:
  expectation N ~ 57-66 (GUESS: the census counted "taken in >= 9 of 10 frames at B", this counts "a fault in 8
  frames in a row at any view");
- `guard arms at candidates' views X of Y` (Y ~ 210 MEASURED) and `write faults at candidates' views F of T`
  (T ~ 125-134 MEASURED): the armings and faults it would avoid, minus the refused ones' share;
- `named ... taken ... (count: it would take M MB more)`: expectation 0.6-0.75;
- `observer ... 0 (must be 0)`: calibration, nothing is changed in this run, so anything else is the observer's or
  the watch's fault before the route is on.
Go live if `admitted` holds most candidates. If `a copy the card writes` holds most: do not run live; the refusal
needs narrowing first (sec. 2.3).

Run 2, LIVE: FAST + `VICTORY_SEM_ROUTE=hotpool`.
- Engaged: `admitted > 0`, `left unarmed and reported (admitted) > 0`, `armings avoided > 0`, `write faults at
  candidates' views` near 0 and the total T down by about run 1's F; with SEM_CENSUS the tiled line's arms and
  faults per frame fall by the same.
- Correctness failure: observer > 0; either `unaccounted` not 0; positive control MISSED. `refused after being
  bypassed > 0` is not a failure by itself but each is one take that may have overwritten card-written bytes: look
  at the picture. Picture (flicker of geometry / textures at the pose): not judged by me.
- Expected: frame GUESS 1-3 ms (scout), on the side "card fed late": title threads (faults 3.4-4.0 ms summed
  MEASURED) and the submitting / helper threads (other-view armings 2.6-3.6, notes and changes 1.6, a share of the
  guards' lock waits 3.9-4.7); card busy (19 ms) is not expected to move. Cost: the extra MB above (~0.15-0.2 ms),
  texture tells (on the line), one once-a-frame look under the guards' lock (bit reads of ~60 x 3-4 views).
  A 1-3 ms effect is at the launch noise (2.6 ms): one launch cannot settle it (I_Lim: no live flip, sec. 7).
- Optional audit arm (never a speed number): `VICTORY_REFRESH_CHECK=1` samples copy bytes against title bytes; its
  warning also fires for pages the title rewrites while it looks, so compare its count with a reference launch.

## 7. Not verified / limits
- NOT RUN in the game (count or live). All numbers above are the scout's or from run 122027's lines, which I re-read:
  they agree with the scout (64-66 blocks, named 5.00-5.13 / taken 4.34-4.38 MB, arms 59-60 + 151-153, faults
  125-129 per frame). Nothing in them refutes F1. Run 125439 (tiledalias) not used.
- U_Lim: how many candidates the card-written refusal takes (sec. 2.3). U_Lim: frame ms (GUESS until run 2).
- I_Lim: launch switch only. Making it live is safe by sec. 2.1 (the state may be wrong either way) and is one
  small commit (a `perf::Live` row flipping count / live); worth it because the expected effect is at launch noise.
- I_Lim: an asking made AT an open view of a hot backing asks Windows whether it is a view (`is_view`, as any
  unguarded range): 0.0 such askings a frame MEASURED; if a scene has them, add a lock-free bit as GUARD_HOT's.
- I_Lim: a refused record stays refused until the backing has a frame without a fault, even if the card-written copy
  is gone (over-refusal, cost only).
- NOT OBSERVED: a take torn by a concurrent title store (CP-A2 SILENT); copy bytes vs title bytes (no planted
  control; REFRESH_CHECK is the only sampler). The built observer is structural (a view noted clean beside a writable
  view of one page), looked at for every hot backing once a frame and at each meeting, with its planted control in
  the shipping build (the predicate) and in the tests (the real guards' state). Its views are resolved before the
  guards' lock is taken, so a view remapped in between could give one false count (GUESS: rare; run 1 calibrates).
- The card-write refusal has a wiring test (source scan) and a watch-level test through `hotback_card_writes`, but
  NO test that drives `Shadow::declare_gpu_writes` itself (I_Lim: a functional test through a real copy).
- Independent review of the diff (CONDUCTOR step 6) not done: the route holds no game memory but changes what is
  armed, so it wants that review before the live run.
- Full check.py not run (targeted tests only, per the brief).

## 8. Merge note (TILED-NOACCESS-1, `max/tiled-noaccess`)
Shared-file edits are additive: watch.rs (module + 3 wrappers, 8 fate calls and two admitted branches in `guard()`'s
loop, 5 one-line hooks, `told_in` made `pub(super)`, the test include), shadow.rs (3 count hooks + 1 in
`declare_gpu_writes`), host.rs (the line), semroute.rs (one `parse` arm: `"hotpool" | "hotpoolcount" => {}`).
Commits: 63efdc3a2 (count stage; `hotpool` runs as a count there), ed78a9956 (live stage). Queued on the train 15:09.
DRY MERGES (git merge-tree, 12-06 15:1x; scans of the merged trees by a script replica of the registry tests):
- with `integration` 7d817252e: no textual conflict; registry, loop pins and hook sites unchanged (tests would pass).
- with `max/tiled-noaccess` 67c376800: no textual conflict, but TWO things to do by hand at that merge:
  1. semroute.rs `parse` then has both `"hotpool" => bits |= HOTPOOL` (theirs, first, so it wins) and
     `"hotpool" | "hotpoolcount" => {}` (mine): their line would print hotpool as REFUSED "not built" while
     `watch::hotback` runs it. Drop their `HOTPOOL` arm (and `REFUSED_HOTPOOL` / `HOTPOOL_WAITS`): the name is built
     now and is not a route bit of `semroute`. The route itself is not affected either way (it parses the variable
     on its own).
  2. `every_function_that_touches_the_guards_state_has_an_answer` FAILS, by design: that branch adds
     `noaccess_hold_view` and `noaccess_settle_lent` (both read `PROTECTED` and turn a tiled view's read-only into
     PAGE_NOACCESS under the guards' lock; neither notes a block clean). Add to `hotback::RAW`, in name order:
     `("noaccess_hold_view", "read")`, `("noaccess_settle_lent", "read")`.
  The loop pins (5 `continue`, 8 fates) and the hook sites are unchanged in that merged tree.
  NOT VERIFIED: `hotpool` together with `tiledalias` / the no-access hold (a hot backing's tiled view held
  PAGE_NOACCESS while its pool view is left open). Each has its own tests; nothing tests them together, and with
  `tiledalias` on this route's observer prints NOT OBSERVED. Run them in separate launches first (the user's
  condition: independently switchable).
If a later branch adds an exit to `guard()`'s loop, `every_exit_of_the_askings_loop_names_a_fate` fails: give it a
fate.

## 9. Sources used
Code graph (graphify-code) for `guard` / `cover` / callers at the start; it predates physrec.rs and semroute.rs,
read in the worktree. Notes graph + WORKBOARD / notes grep for GUARD_HOT, UMA-HOT-GATE-1, tiledalias. Contracts
(docs/contracts MEM / WT / CP / LD) for the rule ids. Kit: not opened directly (nothing title-visible changes beyond
the SILENT MEM-A33 item the contracts already record). Exa: not used (host-only mechanism in our own guard code; no
driver or D3D12 behaviour question).

## 10. ARCH4-HOT-FIX-1 (2026-12-06, Opus 5.5): the review's findings fixed (commit 58b5a6d74 on max/arch4-hot)
Answers W\notes\current\ARCH4-HOT-REVIEW-1.md. Labels: MEASURED (test output) / CODE / GUESS. No game, no exe.
- **P1-1 (MEASURED).** The lost-store, re-check and cold-after-idle tests now run on three paths (`hotback_tests.rs` `PATHS`): the switch defaults (as before); FAST's (`ALIAS_PROTECT_UNLOCKED=1`, `MAP_DECOUPLE=3`: an aliased fault opens outside the lock via `open_aliased_note`); and both sides outside the lock (`+ VICTORY_GUARD_OUTSIDE=1`: the asking arms through `cover_armed` / `alias_note`). Each path asserts it ran (`ALIAS_STATS` faults-out > 0; runs-out > 0 only on the outside path). New must-fail case `a_store_in_the_window_before_the_rechecks_arming_is_done_is_not_lost`: a test hook (`BEFORE_FINISH`, cfg(test)) stores at the title's view between the lock let go and `Arming::finish` of the re-check; on the outside path the review's exact state is checked reached (title view in `arming`, copy's view noted clean, title view still writable). Result: **no lost store; the mechanism needed no change.** The store in that window lands before the caller's copy (the copy is taken after `guard` returns, which is after `finish`), and the next store faults and is reported.
- **Correction to the review (CODE):** FAST does NOT set `VICTORY_GUARD_OUTSIDE` (rig `profile-fast.identity.json`), and `Arming::new(later && ...)` needs it (or `GUARD_SHARDED`), so in FAST the re-check's arming runs UNDER the lock; only the fault side is unlocked. The review's window exists only with `GUARD_OUTSIDE=1`; it is tested anyway.
- **Mutations (each alone, run, reverted; worktree clean after):** M1 `Arming::arm` never makes the other views read-only -> 4 failed (the three path-parametrized tests + the window test; the unparametrized locked tests passed, so the catch comes from the new paths). M2 `open_aliased_note` leaves views noted clean -> the same 4 failed. Both are caught in `make_hot`'s first asking on the unlocked paths, before the window step: no mutation was made that breaks only the window (NOT EXERCISED as a distinct catch).
- **P2-1:** `rearmable` asked once (nested `if met.admitted(true)` inside the one `else if g.rearmable`). Test `the_route_off_asks_rearmable_once_for_an_open_written_block` (test counter `REARMABLE_ASKED`).
- **P2-2:** the line prints `met[UNACCOUNTED]` (counted at `Met`'s drop) and takes `hot` as `t.hot.len()` in the same table take as `census()`. Test `the_lines_unaccounted_reads_only_a_block_left_with_no_fate`.
- **P2-3:** a write fault at a view with no `HOTVIEW` bit is booked lock-free (`Book`, 16384 slots, `block<<32|frame`) and read into the table at the frame's sweep; full book = counted drop (`dropped` on the line), which only makes a backing hot later (the old path). `Table::written` ignores a booking older than the record's last fault. `armed()` returns at no `HOTVIEW` bit in the run and resolves only `HOTVIEW` blocks. Consequence: a backing becomes hot at the next asking's sweep, not at the fault (tests adjusted: `make_hot` checks after the asking). Tests `a_fault_at_a_cold_view_takes_no_lock_and_an_arming_looks_up_only_hot_views`, `the_fault_book_reads_each_entry_once_in_frame_order`. `HOTVIEW` is now a decision input for WHERE a fault is counted (never for leaving a view unarmed); doc updated.
- **P2-4:** `C_LOOKS_MULTI` (looks at backings with >= 2 views); the observer prints NOT OBSERVED when it is 0. Test `looks_at_backings_of_one_view_alone_are_not_observed`.
- **P2-5:** live `hotpool` refused while `semroute::tiled_on()` (refusal 3, named on the line, counting only). Test `live_is_refused_while_tiledalias_is_on`. The `max/tiled-noaccess` parse conflict (sec. 8) still stands for the train.
- **Failed before (MEASURED):** with P2-1/2/4/5 reverted in one build, exactly their 4 tests failed (29 passed); with P2-3 reverted, its test failed plus 9 others at `make_hot`'s new "not before the frame's sweep" check (23 passed).
- **Tests:** `cargo test -p victory-gpu --lib -- hotback --test-threads=1` through tools\lock: `33 passed; 0 failed; 1982 filtered out`.
- **NOT OBSERVED:** a game run of either stage; `declare_gpu_writes` driven directly (as before); the book's drop rate and the sweep's resolve cost in a game (the line prints booked/dropped); the window store in a game.
- Sources: worktree code and rig profile by grep (the code graph's 12-05 snapshot predates this code); docs/contracts CP-A25 / WT-A19 / WT-A1 (KEPT; WT-A1 cost on the title's thread reduced by P2-3). Kit and Exa not used: no title-visible question.
