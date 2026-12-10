# ARCH4-HOT-REVIEW-1: independent review of max/arch4-hot (63efdc3a2 count, ed78a9956 live; base 2f08ee7f6)

Reviewer: ARCH4-HOT-REVIEW-1 (Opus 5.5), 2026-12-06. I did not write this code and changed none of it. Worktree read: W\build-arch4-hot (clean, head ed78a9956). No game, no cargo run.
Labels: KIT / MEASURED / CODE / GUESS. Limits: H_Lim / I_Lim / U_Lim. Line numbers are from the worktree at ed78a9956.

## Verdict: RUN COUNT ONLY
- The count stage (`hotpoolcount`) changes nothing that is armed, opened or noted, so it can run now. It does add some work to the fault handler and to arming (P2-3), so its frame time is not a speed reference.
- The live stage (`hotpool`): I found no sequence that loses or tears a title write, and none that shows the card stale bytes, beyond what the old path already allows (CODE, sec. 2). It should still not run in a game until P1-1 is fixed. Its must-fail tests run only the locked cover and the locked fault opening. FAST runs other paths for the two transitions the safety argument depends on: arming outside the lock (`VICTORY_ALIAS_PROTECT_UNLOCKED=1`) and openings outside the lock (`VICTORY_MAP_DECOUPLE=3`). Under CONDUCTOR "Reachability", that claim is NOT EXERCISED, which is different from passed.
- After P1-1 and P2-1/P2-2 are fixed: RUN LIVE.

## Findings
### P1-1: the safety tests do not run in FAST's configuration (CODE)
- FAST (rig `profile-fast.identity.json`) has `VICTORY_ALIAS_PROTECT_UNLOCKED=1` and `VICTORY_MAP_DECOUPLE=3`. With these, the re-check's re-arm goes through `cover_armed` / `alias_note` with the protection change made after the lock is let go (watch.rs:5776, 7442-7467). The faults that make a backing hot open through `open_aliased_note` outside the guards' lock (watch.rs:7369-7437).
- All nine tests in `watch/hotback_tests.rs` (incl. `a_store_between_the_last_hot_copy_and_the_rearm_is_not_lost`, :102) run the locked `cover` and the locked open (no `Arming::new(true)`, no decouple toggle, grep: no DECOUPLE/UNLOCKED/outside/sharded in that file).
- Sequence that is not covered: the re-check frame in FAST.
  1. COOLING arms B's page through `alias_note`, so A is noted read-only and is in `g.arming`, but is not yet read-only.
  2. B is noted clean.
  3. The lock is let go.
  4. A title store at A lands before `arming.finish()`.
- I believe the old FAST machinery handles this, because it does so for every block every frame (GUESS). The route's argument ("hot -> cold is the old path") is proven only for the locked variant.
- Smallest fix:
  - Run the existing lost-store, re-check and cold-after-idle tests a second time with `Arming` aliases on (`later=true`) and with the decoupled open. The test knobs exist: `map_decouple_here`, `ONE_TAKE_IN_TEST`-style cells.
  - Add one must-fail case: a store between `alias_note` and `arming.finish()` on a re-checked hot backing is reported at the next asking.

### P2-1: the default path is not byte-identical in control flow (CODE)
- `else if g.rearmable(block, rest) && met.admitted(true)` (watch.rs:5800) is followed by `else if g.rearmable(block, rest)` (watch.rs:5811). With the switch unset, `rearmable` now runs twice for every open written block.
- `rests()` reads `Instant::elapsed` (watch.rs:4083), and `busy()` / `left_alone` are atomics. So the first call can say false and the second true: the block then takes the GUARD_HOT/Normal arm branch where base took the `else` (BUSY, unarmed) branch.
- This is benign (the same as an asking a few ns later) and costs a few extra HashMap lookups per block.
- When the route is on, the same flip leaves `met` unsettled. It is then counted `unaccounted` on Drop (hotback.rs:567-572): a false correctness alarm on the line.
- Fix: `let re = g.rearmable(block, rest);` once before the chain, then `else if re && met.admitted(true)` / `else if re`.

### P2-2: the line's `unaccounted` can read +-1 with nothing wrong (CODE)
- `line()` swaps the 11 `MET` counters one at a time (hotback.rs:829) while guard loops on other threads count. A block counted in `MET[FATES]` (meet, :597) whose fate lands between two swaps shows as +1 in this window and -1 in the next (:881). `hot - sum(by)` (:869) also compares `HOT_N` with the table's census taken at another moment.
- The author's run plan treats "either unaccounted not 0" as a correctness failure.
- Fix:
  - Print `met[UNACCOUNTED]` directly. Drop already counts it at the only place a fate is missing.
  - Take `hot` from `t.hot.len()` under the same table lock as `census()`.

### P2-3: count mode adds work to title threads and to arming (CODE; WT-A1 cost, not a break)
- With the route on (count or live), every guarded write fault runs `resolve()`, which takes the inplace views' read lock and clones that page's view-address list (`backing_of`, inplace.rs:631-640). It then takes the table mutex in the vectored handler on the title's thread (hotback.rs:614-632).
- While any backing is hot, `armed()` (:635-647) resolves EVERY block of every armed run, which can be thousands of blocks for a large heap run.
- Fix: gate `armed()` on `HOTVIEW.any(from, to)` and count only those blocks. In the handler, look at the table first by a lock-free `HOTVIEW` / streak hint, or accept the cost and say so on the line.
- This is cost only: the count run's ms are not a reference.

### P2-4: the observer can read 0 without observing the danger (CODE)
- `C_LOOKS > 0` does show that `observe()` ran, and the line says NOT OBSERVED at 0 looks (hotback.rs:839-845). Good.
- But a look at a backing that resolves to ONE view can never breach (`breach` needs a clean view and a writable view). `decide()` admits a `Key::Phys` with any number of views, 1 included (:373-405).
- So if `backing_of` lost an alias record, looks > 0 and breaches = 0 would be read as safe. The route stays safe there (an open single view is reported every asking), but the zero is vacuous.
- The shipping positive control (`self_check`, :780-814) plants only into a fresh `Table` and the pure predicate. It never goes through `meet` / `patrol` / the real guards.
- Fix: count "looks at >= 2 views" separately, and print NOT OBSERVED when that is 0. Patrol already filters `> 1` (:703); meet does not.

### P2-5: combinations (CODE / U_Lim)
- `hotpool` with `tiledalias` runs live with the observer NOT OBSERVED (:499, :839). Under the admission/reachability rule, refuse live (count only, named) while `semroute::tiled_on()` instead of only printing it.
- The `max/tiled-noaccess` merge conflict in `semroute::parse` (the author's note sec. 8) stands. The queue has max/arch4-hot first, but the train must drop their `HOTPOOL` arm and add the two RAW rows, or the registry test fails.

## Answers
### 1. Switch unset: every default-path hunk (CODE)
| hunk | default behaviour |
|---|---|
| host.rs:17775 `hotback_line` | `mode()==OFF` -> None; nothing printed |
| semroute.rs:67 | adds names to `parse` only; unset is unchanged; `tiledalias` is unchanged |
| shadow.rs:6975 `hotback_card_writes` | returns at `mode()==OFF` (hotback.rs:734) |
| shadow.rs:9068, 9620, 9693 `named` / `taken` | `bytes()` returns at OFF (:749) |
| watch.rs:4277 `armed` | returns at OFF (:636) |
| watch.rs:5478 `sweep` | returns at OFF (:652) |
| watch.rs:5683 `meet` | `Met::NONE` (done) at OFF (:579); every `exit` is a no-op; `admitted()` returns false (:554); Drop does nothing |
| watch.rs:5758 protected-branch `admitted(false)` | false; falls through to the old code |
| watch.rs:5800 open-branch | **double `rearmable`: P2-1** |
| watch.rs:8986 `forget` | returns at OFF |
| watch.rs:9125 fault hook | one relaxed load |
| watch.rs:9328 `preread` | reads 3 env vars at install; no behaviour |
| `told_in` made pub(super) | tests only |

Verdict on Q1: identical except P2-1, a timing-equivalent flip plus extra cost.

### 2. Title memory state in the live route, and who else writes it (CODE)
Steady hot state for a page shown at A (the title's view) and B (the tiled window):
- A: open (writable, not PROTECTED, not clean).
- B: read-only by our hand from before, not clean, not PUBLISHED.
- The `one` open path clears clean+PUBLISHED at every view (watch.rs:7408-7436). `publish` sets PUBLISHED only on clean blocks (:3539-3551).

Step by step:
1. **Fault 8 makes the backing hot** (hotback.rs:614, then the handler opens). Every view is not clean.
2. **Asking at B** (guard loop). `meet` -> ADMIT. Protected branch -> `admitted(false)`: no cover, no clean. Then `epoch::invalidate` and the texture tell. B is in the answer and the journal notes it (`note_found`, watch.rs:2180).
3. **Take** after the lock. The title may store at A meanwhile. The take may tear (the old path allows this too: the fault opens A at once). The block stays not clean, so the next asking reports it again.
4. **Asking at A**. Open branch, `admitted(true)`: left open.
5. **Re-check** (COOLING). Old path: cover/cover_armed, then B clean. A store after this faults; the handler opens and un-cleans, and the backing stays hot (`Table::written`, :342-348). With no store it cools at frame+2 (:418).
6. **Idle or refused**. Old path from the same not-clean state.

There is no path from hot to clean except cover/protect. Every grant site is in `guard()` / `guard_run`: grep of `cover(` / `protect(` outside tests gives only watch.rs:5776 and 5989; RAW "grant" rows agree.

Other writers:
- **Title threads.** Stores at A do not fault; they are reported at every asking.
- **Kernel / DirectStorage writes** (WT-A20/22). Not seen by faults either way; B is reported at every asking, which is better than base.
- **Copy-back landings and texture read-backs** (`writing` / `put_beside` / LAND_CHANGED). "Open" operations; `published()` is false for hot blocks, so the conservative branch.
- **Card-written buffer copies.** `declare_gpu_writes` is the door for UAV writes, card-steps copies, place.rs copies and memory.rs small buffers (all `gpu_writes` callers, checked), giving REF_CARD.
  - In-place (`place.is_some()`) returns before the door (shadow.rs:6953-6961). There the card writes title memory itself, and nothing copies over it.
  - Render targets / depth / UAV textures are "the host's own" and are never uploaded from title memory (draw.rs:4204-4208).
- **Late REF_CARD** (bypassed before the first declare). Its one take matches what the old path does on a page the title writes every frame. No extra loss found.
- **Heap twin** (FAST on): private write-watched memory; no backing record; never a candidate.
- **GUARD_HOT bypass and ARCH-2**: live is refused, and both are launch-only (arch2.rs:47).
- **tiledalias**: not in FAST; P2-5.

Concrete loss or tear sequence: **none found**. The re-check in FAST is P1-1 (not shown, not refuted).

### 3. Admission line (CODE)
- Fates: the loop's 5 `continue`s plus the fall-throughs all settle (watch.rs:5684-5856), and the source-pin test enforces it.
- Census: admitted + REF_CARD + REF_VIEWS + REF_NOREC + cooling = `hot.len()` by construction (:442-464).
- Not counted:
  - `guard()`'s early returns (not a view; all clean; :5515, :5553). They are not candidates by definition: those blocks were not found written.
  - Blocks `known`-filtered as absent or arming-skip. That is defined out, not silent.
- Counting holes: the double-`rearmable` flip (P2-1) and the window race (P2-2) produce false `unaccounted`. Neither hides a real one.

### 4. Observer in FAST (CODE / GUESS)
- It runs in FAST: tiledalias is off, `observe` is called at each meeting and in `patrol` once a frame.
- A zero is told apart from no looks ("NOT OBSERVED (no hot backing)").
- The positive control outside cfg(test) is `self_check`. It fires in shipping, but on a synthetic table and the predicate only, not on the real guards (P2-4).
- `VICTORY_LOG` in FAST keeps `victory_gpu::host=info`, so the line (emitted from host.rs) prints. The observer's `error!` and the REFUSED `warn!` print. hotback's own "on" `info!` is filtered out (target `victory_gpu::watch::hotback`).

### 5. Tests that cannot fail, or prove less than they claim (CODE)
- `the_positive_control_finds_every_planted_case`: pure table and predicate; it passes with every hook unwired.
- `every_hook_is_wired_at_its_site`: a source-text scan. It passes if the call text is present but unreachable in FAST.
- The registry tests (`every_function_that_touches...`, `every_file_that_asks...`) fail only on a NEW unlisted name. A listed consumer whose answer text is wrong passes.
- The 9 functional tests can fail (the author reports 13/13 mutations caught; I did not re-run them). But they exercise only the locked configuration (P1-1).
- None drives `Shadow::declare_gpu_writes` itself (the author says so too).

### 6. Contracts (docs/contracts)
| rule | status | why |
|---|---|---|
| CP-A25 (no bookkeeping of ours may lose a write before submit) | KEPT, CODE; FAST variant NOT EXERCISED (P1-1) | invariant sec. 2 |
| WT-A19 | KEPT (REF to CP-A25) | |
| CP-A2 (moment the GPU reads) | SILENT; NOT OBSERVED | torn take as in base |
| WT-A1 (title stores do not fault or wait) | KEPT and better live | count mode adds handler work (P2-3: cost, not a break) |
| MEM-A16 / WT-A9 | KEPT (premise) | |
| MEM-A17 | untouched | |
| MEM-A33 / WT-A26 (protection on title memory, vectored handler) | SILENT | live leaves A at the title's own protection more often: deviation reduced; B as before |
| WT-A20/22/23 (DirectStorage) | untouched | hot pages are reported at every asking anyway |
| LD-A1 | unchanged | card-written copies refused |

Our rule "title wins" is stricter than CP-A25 and is kept (a reported block is taken from title memory).

## Tried and could not break (CODE)
- Hot -> clean without cover.
- A stale PUBLISHED on a hot view: cleared at every opened view; `publish` only sets it on clean blocks.
- The journal/standing-asking (`answer_ahead`) skip: same as base, because faults do not note the journal.
- Texture pass staleness: each pass's `arm_for_textures` asks and is told, and `texture::unchanged` compares anyway. Tells are off in FAST.
- Card-written copies after a remap clears CARD.
- Views' lock taken under the guards' lock: the same order as the existing `cover -> elsewhere`. `title_memory_view` drops `views_mut` before calling watch.
- Table lock: a leaf. `resolve` runs before `table()` in the handler.
- `mode()` with ARCH-2 turned on later: ARCH-2 is launch-only.

## Not checked
- I did not run the tests or the mutations (no cargo: the author's results are quoted, not reproduced).
- Interaction with `VICTORY_REFRESH_FROM_WRITERS=1`, `LAZY_LAND=1`, `ALIAS_EXTRA_BUFFERS=1` beyond the declare door.
- Whether tiled-window mappings always reach `title_memory_view`. If not, the alias is unknown to base and route alike.
- Kit: not opened. The questions are host-only; the contracts already carry the rule ids.

## Sources
- graphify-code: one query on guard/cover/protect callers. Its 12-05 snapshot predates hotback/physrec, so every line was checked in the worktree by grep.
- docs/contracts: CP, MEM, WT read for the rule rows.
- Rig `profile-fast.*`: the FAST switches.
- Kit: unused (no title-visible question beyond the contracts' SILENT rows).
- Exa: unused (no driver/D3D12 question).
