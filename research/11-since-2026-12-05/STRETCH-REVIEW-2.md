# STRETCH-REVIEW-2: independent review of max/stretch-fix 1a5a3995d (STRETCH-FIX-1 over 0e7d3e78b, VICTORY_STRETCH_BACK) (2026-12-07)

Reviewer: Opus 5.5, acct 2. Read only. I did not edit the branch, launch the game, push or post anything. I made no worktree and ran no cargo (reasons under "Not done"), so I have no target dir to delete.
Labels: CODE (read in `W\build-stretch-fix`, file:line at 1a5a3995d), MEASURED (the author's logs, which I re-read), EXT (Larp's source), GUESS.

## Verdict
- **S1: P1-A..D are fixed at the real sites.** I found no new P0 or P1. Six P2 findings are listed below. The worst is a cost, not a correctness defect: since the P1-C fix, every read waits, so one object can cost 20 ms per lock when a landing is late.
- **S2: RUN WITH CHANGES.** The only change needed is the exe. `Play-reflect62.cmd` / `Play-reflect63.cmd` (via `-base.cmd` line 296) still launch `victory-integration-84fefc132.exe`, which carries the UNFIXED 0e7d3e78b code. **DO NOT RUN either one on that exe.**
  - First run the train with `max/stretch-fix` (queued; `git merge-tree` against integration 84fefc132: clean).
  - Then point both launchers at the new exe and RUN 62, then 63.
  - No code change is required before these launches.

## Scope
| id | status | evidence / what is left |
|---|---|---|
| S1 | done | P1-A..D fixed at every non-test caller (table below; callers found by grep, because the graph snapshot predates readers.rs). The four constraints hold, with the residuals as labelled. Six P2 findings, each with its sequence and smallest fix. No P0/P1. The author's 15 mutant logs re-read: each failure is a named test failure, not a build error (`none` 23/0; the other 14 FAILED with 0 `error[` lines). |
| S2 | done | RUN WITH CHANGES = rebuild first. The rig exe is 84fefc132 (unfixed). After the train: RUN 62, then 63, with the watch and stop lines below. |

## S1: the four P1 findings at the real sites (CODE)
| P1 | fixed? | where |
|---|---|---|
| A: wrong submission number | YES | `readers::writing` runs from `Shadow::writing` (shadow.rs:7741), before the `pending.contains` dedup return. A range an earlier flight still holds is therefore stamped too, which is required. Non-test callers of `Shadow::writing`: host.rs:13792 (picked views) and :16422 (`run_deferred`, called at :13666). Both come after `preparing(this_submission)` at :13479. That is under the submission lock, and :13460 takes the number there. The other callers (:22370, :22787, :22849, :2536) are tests. `run_deferred`'s `taken(i)` skips only Copy/Fill steps, never GpuWrite. Relay flights carry `number: this_submission` (Sent, :13990), the same number. `declared()` no longer stamps `back_at`. Placed copies return before both the stamp and `declare_gpu_writes` (shadow.rs:7193, :7731), as they did in 0e7d3e78b: no regression. |
| B: told before the bytes | YES | `readers::landed` has exactly two non-test callers: `relay_landing` (host.rs:8223) and `hand_back_told` (:8237). The sync path calls `hand_back_told` at :14161, after `card_back` (:14158). The early call before `FINISHED.store` is gone. The relay's `merge` joins its landing pool before it returns (land.rs:313-360: "does not return before no helper is inside f"), so the Release in `landed` follows every store. High-water order: a sync submission first runs `wait_sent` (:13261), then `settle(WHY_SYNC)` (:13325; with the relay, `relay_wait` until the line is empty and not settling). Flights join the line only under the submission lock, so nothing numbered lower is in the air when the sync path tells N. |
| C: only the first read waits | YES | `classify`: a read waits when `back != 0 && LANDED < back`, whatever earlier reads saw. The marks only choose the counter. |
| D: objects never let go | YES | (i) `created()` lets go of anything a successful allocating creation overlaps, before it classifies. (ii) A third detour on `gbuf_release_parts`, checked against EXT Larp: rva 0x4FA_FE10, entry `56 48 83 EC 20`, memory at +0x18, one argument, rax ignored (crates/larp-game/src/hooks.rs:194, :1545; apps/larp/src/hooks.rs:1461, :1939). It runs before the original, as Larp's does. No other detour in integration uses this rva (`git grep` over the `rva:` tables of victory-hle: finals_hook, heap_hooks, readers_hook). Ours lets go of the object that CONTAINS `memory`; Larp requires an exact start. Ours is wider, which is the conservative direction. |

### The user's constraints (14:27), as the code stands
| constraint | kept? | why |
|---|---|---|
| writable aliases | YES for two copies of one address. Another address of the same pages: not routed and not counted (I_Lim, carried P2-2 of REVIEW-1) | Nothing changes a protection, guard, class or route; ranges are only added. |
| newer CPU stores | YES while the wait completes. When it runs out, a store can be landed over, and that case is COUNTED (`not landed when the title stored T`) | `write_locked` waits for the carrying submission's landing (P1-A + P1-B). |
| producer-fence ordering | YES on the launch path (relay) and the sync path. Title-visible fences and bottom-of-pipe writes still come after the tell (LD-A2 KEPT) | P2-4 below is the one ordering residual, and 62/63 cannot reach it. |
| unknown readers conservative | YES | Let go on creation and on release. Outside objects, the rules alone decide (`touches` is false, `declare_gpu_writes_by_rule`). |

Contracts (docs/contracts, kit 10.0.26100.9661, own words):
- MEM-A26 (CPU reads of WC memory return the GPU's bytes) and LD-A1 (one copy) are restored inside held objects.
- LD-A2 (a release's cache work comes before its value) is KEPT: the readers' tell follows the copy-back, and title fences follow it.
- LD-A20 is SILENT on whether a frame event publishes GPU writes for a fence-less read. Our wait is stricter than the contract: on the console the read never waits.
- LD-A15 is SILENT on a CPU store and a GPU store to the same byte in flight. The write-lock wait picks "CPU store last".

## New findings (P2; none blocks the launches)
1. **Cost: every reader now waits, so the worst case multiplies (from the P1-C fix).**
   - Sequence: object M is stamped N. Landing lag behind submission is greater than 20 ms. Plausible at 256 lists in the air with the card busy 27-34 ms a frame (board 695/706), but GUESS. The title read-locks M K times before N lands, and each lock waits the full 20 ms: K x 20 ms on a title thread. In 0e7d3e78b only the first lock waited.
   - EXT: Larp's read lock waits for nothing, so this wait is ours alone.
   - Smallest fix, if the line shows it: a per-object `gave_up: AtomicU64`. After a wait for `back` runs out, store `back` there. Later reads with `back <= gave_up` count InAir without waiting. That caps the cost at one timeout per object and submission, and the reads after it see stale bytes, as the console's fence-less read can.
   - The alternative is a smaller `VICTORY_STRETCH_BACK_WAIT_MS`. Either way it trades stale reads for frame time, so it is MAX's / the user's call after the line is seen.
   - Value: U_Lim until the =1 launch. The line measures it (`lock waits ... ms a frame waited, longest`).
2. **Cost: a lookup on the submission's hot path.**
   - `readers::writing` runs for every `Shadow::writing` call: an `OBJECTS` read lock plus a BTreeMap range for each call, before the dedup return, under the submission lock, in `count` and `1`. Thousands of calls per submission are possible (shadow.rs comment at :7747).
   - There is no prof zone around it, so a Tracy capture cannot tell it from the rest of `run_deferred`.
   - Smallest fix: a two-atomic bound `[lowest start, highest end)` of the held objects, kept in `hold` / `let_go` and tested before taking the lock. Or a `prof_zone!` around the call. Not measured (U_Lim).
3. **The real call sites are still executed by no test (I_Lim, as the author says).**
   - A mutant that calls `hand_back(&back)` directly at :14161, or adds a `readers::landed` anywhere else, passes every test.
   - Smallest fix: a source-text guard test in the style of liststeps.rs:657. It asserts that `readers::landed(` occurs only inside `relay_landing` / `hand_back_told`, and that `submit_inner` and `settle` call no bare `hand_back(`.
4. **The relay path and settle tell before the heap twin lands; the sync path tells after.**
   - Code: `relay_landing` tells at :8223, then `relay_land` runs `heap_twin::landed` and `card_done` (~:11894). `settle` passes `|| {}` to `hand_back_told` and lands the twin after it (:12778). The sync path puts both inside `after`.
   - It reaches title memory only with `VICTORY_TWIN_SYNC_EXACT=2` (TWIN-EXACT-2). That variable is unset in 62/63 (default 0), so the launches cannot reach this.
   - It also needs a readback object inside indirect-argument parts: U_Lim.
   - Fix before TWIN-EXACT-2/3 and STRETCH_BACK=1 ever run together: tell after `heap_twin::landed` on all three paths.
5. **The detours are not "all or none".** If a later site fails, the earlier ones stay placed (`readers 2 of 3 placed`). The line says so ("NOT ALL ... NO OBSERVER"). Without the release detour, P1-D (ii) is off and only (i) works. Covered by watch line 1.
6. **Counter details (count only).**
   - `back_mark` advances before a read that ends InAir, so the first read after the landing counts Quiet, not Served.
   - Objects inside placed copies are never stamped, so their reads count Quiet while nothing observed them. A Quiet count is therefore not "no write since"; this is the absence-of-evidence class.
   - Fix: advance `back_mark` only on Served/Waited, and count reads in placed copies on their own (`unobserved: placed`).

Carried from REVIEW-1 and still open as labelled:
- P2-2 aliases at another address: I_Lim.
- P2-4 (i) WC line over-count: I_Lim.
- P2-4 (ii) mixed pages: counted (`not page-aligned`); safety U_Lim.

### What I tried and could not break
- A stamp that is too small, through `pending.contains`, `batch_dedup`, `taken`, the picked views or the relay flights' numbers: all carry N, as shown above.
- A stamp that is too large (a worker stamping after the next `preparing`) only over-waits, bounded by 20 ms.
- A tell before the bytes:
  - relay: merge joins;
  - sync: after `card_back` + `hand_back` + twin + `card_done`;
  - LAZY_LAND=1 (in the profile): pages left "ahead" fault and land on first touch, so a read after the tell still sees the card's bytes (lazy.rs:1-25).
- Lower flights still in the air when the sync path tells: `wait_sent` and then `settle` exclude them.
- Deadlock:
  - The lock detour holds none of our locks while it waits. `object_at` returns an `Arc` and drops the read guard. The condvar releases `LANDED_LOCK`.
  - The relay and landing threads take neither the submission lock nor title locks (host.rs:8053, :7931).
  - An object stamped N means N is already inside `submit_inner`, so its landing needs no title thread. The exception is a GPU wait on a fence the waiting title thread would signal, and the 20 ms limit bounds that (no deadlock at the default).
- `let_go` racing a reader in flight: the reader holds its `Arc<Obj>` and its wait is on `LANDED`, unaffected. `let_go` racing `writing`: the stamp lands on a removed object, harmless.
- Lost wakeup: `landed` takes `LANDED_LOCK` after `fetch_max`, and the waiter re-checks under the lock.
- Release/Acquire: `LANDED` is stored Release and loaded Acquire in `classify`, `wait_landed`, `write_locked` and the line. `back_at` is Release/Acquire. This pairs with the joined landing stores.
- `=0`: `writing` returns on `!ANY`, `released` on `!ANY`, `install` at Off. Same as REVIEW-1.

## S2: launches
**Precondition (both): an exe built from integration with `max/stretch-fix` merged, and `-base.cmd` line 296 pointing at it.**

The profiles differ only in `UNIFIED_BACK` 1 / 0 and `WC_NO_BACK` (63 only); both have `STRETCH_BACK=1`, relay on, LATE_WAIT_LISTS=256, `HEAP_TWIN=1`, `LAZY_LAND=1`, `READBACK_POOL=1`, `SHADOW_BACK=2`.

- **Play-reflect62: RUN** (after the rebuild).
- **Play-reflect63: RUN** (after the rebuild; the user approved its wider risk at 15:20). REVIEW-1's "launch 2" list still applies: outside held objects, big WC copies keep shader writes on the card (WCNB B1-B6: stale CPU reads, lost card results on CPU stores and on copies that are let go). Judge the picture for that, not only the stretch.

**What MAX watches (the readers line, `title readback objects (VICTORY_STRETCH_BACK=1 ...`, plus the start print):**
1. At start, `readers 3 of 3 placed`, and on the line `detours 3 of 3 placed`. Anything else: **STOP**. Every zero after it is NO OBSERVER.
2. `unaccounted 0`. Not 0: **STOP**, it is a counting bug.
3. `X releases seen` > 0 within the first minutes, and `held now` bounded (far below 4096). `overlap` or `full` refusals growing: objects are not being let go (note it; STOP if `full` > 0).
4. `landed through submission S` rising, and no `(no landing told yet ...)` after the first minute. Otherwise the tell is not reached: **STOP**.
5. `STALE` = 0 at `=1`. Any STALE: the route is not working: **STOP**.
6. `not landed when the title stored T`: should be 0. Each one is a CPU store with a flight still to land on it (constraint b). Sustained > 0 a frame: **STOP** and record.
7. Cost (P2-1): `ms a frame waited` and `longest`. Stop if the waited ms a frame stays above ~2 ms, or `in air` > 0 every frame with `longest` ≈ 20 ms, or the frame time is clearly worse than reflect61's ledger number at the same spot. Record the line either way: it is the measurement P2-1 needs.
8. Eye: the stretch (faces and people at the shop front), the RT blink, and (63) any new missing or stale GPU results.

## Sources used
- **graphify-code** (`docs\graph\src-current`): `explain` on `shadow.rs::writing` (callers: `submit()` only, in the graph), `host.rs::relay_land` (`relay_worker` caller), `host.rs::run_deferred`. `readers.rs` symbols (`landed`, `classify`, `let_go`) are not in the snapshot ("No node matching"), so their callers and the new `relay_landing` / `hand_back_told` were found by `rg` in the worktree. Every line above was checked there.
- **graphify-notes**: query on readback lock wait / relay landing lag. It led to READBACK-MARK-1, READBACK-POOL-1 and RELAY-PROGRESS-1, with no measurement of read-lock latency, hence U_Lim on P2-1.
- **Contracts** (`docs\contracts\LD.md`, `MEM.md`): LD-A1, LD-A2, LD-A15, LD-A20, MEM-A26 rows read. I did not open raw kit pages: the rows state the rules with their sources, and no question here needed more.
- **Larp** (`ref\larp-20261207`): the release table entry, the record layout and the signature (cited above).
- **Exa**: not used. Every question was about our code or Larp's.

## Not done
- **No mutant or test run of my own: I_Lim.** The run gate is held until ~16:56 for the game batch. The author's 15 mutants, whose logs I re-read, already kill every function-level behaviour. My findings are structural (call sites, read in code) or costs that a unit test cannot measure. Mutant P2-3, the bypass at the site, passes all tests by construction, as no test reaches `submit_inner`.
- **P2-1 and P2-2 values: U_Lim** until the =1 launch, measured on the line and by Tracy.
