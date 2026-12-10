# STRETCH-FIX-1: STRETCH-REVIEW-1's P1-A..D fixed on VICTORY_STRETCH_BACK (2026-12-07)

Agent: Opus 5.5, acct 6 (code, tests, 15:38-16:11; died on an account limit), resumed and handed back by Opus 5.5, acct 2 (16:12-). No game launched, nothing pushed or posted.
Labels: CODE (source, file:line in `W\build-stretch-fix`), MEASURED (test runs through tools\lock), EXT (Larp's source), GUESS.

## Answer first
- **Branch `max/stretch-fix`** (worktree `W\build-stretch-fix`), = `max/stretch-back` 0e7d3e78b + ONE fix commit 1a5a3995d. Queued on the merge train at 16:14 as `max/stretch-fix` (owner STRETCH-FIX-1, switch `VICTORY_STRETCH_BACK=0|count|1`, launch, default 0).
  - Why not on `max/stretch-back` itself: that branch is checked out in `W\build-stretch-back` (STRETCH-BACK-1's worktree), and the harness refused my edits there (one owner per worktree) and refused a worktree from `build-integration` (train only). `max/stretch-fix` starts at 0e7d3e78b, so it is `max/stretch-back` plus this fix.
- **The user's four constraints, now:**

| constraint | kept? | how |
|---|---|---|
| writable aliases | YES for two copies of one address (test (a), unchanged). Another address of the same pages: NOT ROUTED, conservative (P2-2, I_Lim) | nothing changes a protection, guard, class or route; ranges are only added |
| newer CPU stores | YES | a write lock waits for the landing of the submission that CARRIES the object's latest copied-back write (P1-A), told after the bytes land (P1-B) |
| producer-fence ordering | YES for our wait; title-visible fences unchanged (LD-A2 KEPT) | number at submission (P1-A); tell after `hand_back` / merge on every path (P1-B, P2-3); every reader waits on `LANDED < back` (P1-C); `LANDED` Release/Acquire (P2-1) |
| unknown readers conservative | YES, reused memory included | an object goes when a creation allocates over it or the title releases its memory to its own heap (P1-D); a range outside every object is declared by the rules alone |

## Scope
| id | status | evidence / what is left |
|---|---|---|
| S1 | done | 1a5a3995d: `readers::writing` stamped from `Shadow::writing` (shadow.rs:7741) after `preparing(N)`; `declared()` no longer stamps `back_at`. MEASURED: `readback_write_waits_for_the_submission_that_carries_it` passes; the reviewer's `number` mutant (0) fails it and both landing tests; `declstamp` (the old stamp at translation) fails 7 tests |
| S2 | done | 1a5a3995d: `readers::landed` has exactly two callers in non-test code, `relay_landing` (host.rs:8223, after merge + `copy_back_done`) and `hand_back_told` (host.rs:8237, after `hand_back` + heap twin + `card_done`); called from `relay_land` (:11878), `settle` without the relay (:12775), `submit_inner` sync (:14161; no early return between the card's wait and it). MEASURED: `hostorder` mutant fails `relay_landing_tells_the_readers_after_the_bytes`; `hostsync` fails `hand_back_tells_the_readers_after_the_bytes` |
| S3 | done | 1a5a3995d: `classify` waits on `LANDED < back` alone; `back_mark` / `left_mark` pick the counter only. MEASURED: `mark` mutant (old Quiet-by-mark) fails `readers_every_read_before_the_landing_waits` |
| S4 | done | 1a5a3995d: (i) let_go on every successful allocating creation (`created`), (ii) third detour on `gbuf_release_parts` (rva 0x4FA_FE10, memory at +0x18; Larp, GPL-3.0-or-later, credited). MEASURED: `createletgo` fails `readers_creation_over_an_object_lets_it_go`; `release` fails `readers_release_lets_the_object_go`; hle `readers_hook` 2 of 2 pass (bytes refused on another build) |
| S5 | done | MEASURED (tools\lock, granted 16:07:55, released 16:11:46, exit 0): victory-gpu 23 passed 0 failed; victory-hle 2 passed; 15 mutants: `none` clean, all 14 others killed (the reviewer's 7 behaviour mutants, its 2 defect mutants `number` / `hostorder`, plus `declstamp`, `hostsync`, `mark`, `createletgo`, `release`). Each P2 answered below. Train: queued 16:14. STRETCH-BACK-1 section and WORKBOARD line written. Residual: the three call sites themselves (`relay_land`, `settle`, `submit_inner`) are not executed by a unit test, only the functions they call (I_Lim: needs a host fence and real flights; guarded structurally, `readers::landed` has no other caller) |

## What changed (CODE)
### S1 / P1-A: the carrying submission's number
- `readers::writing(a, b, number)` (readers.rs) stamps `back_at.fetch_max(number, Release)` on every object `[a, b)` meets.
- Called from `Shadow::writing` (shadow.rs, first lines after the in-place return), with `PREPARED`, i.e. after `crate::shadow::preparing(this_submission)` (host.rs:13479). Every declared range reaches `Shadow::writing` at submission (`HostList::run_deferred` host.rs ~16420, picked views host.rs ~13792), forced ranges included (they are declared like any other).
- `readers::declared` no longer stamps `back_at`. It still stamps `left_at` with `prepared()` (count only: what is left is never landed, nothing waits on it).
- Our own lists (`card_steps`, host/card_steps.rs:1860) declare through `defer_gpu_write`, so they also reach `writing()` after the number (CODE).

### S2 / P1-B (+ P2-3): told after the bytes land
- Two functions own the tell; nothing else in host.rs calls `readers::landed` (CODE: `grep readers:: host.rs`).
  - `relay_landing(flights, stage, card_back)` (host.rs ~8186): joins the PC copies' ranges, runs `card_back` (the card copies' fetch and merge, with the PC look beside it), `hand_back.merge()`, `copy_back_done` flight by flight, then `readers::landed(max number)`. `Host::relay_land` calls it with `relay_card_back` as `card_back` (same order as before).
  - `hand_back_told(back, through, after)` (host.rs ~8232): `hand_back`, then `after`, then `readers::landed(through)`.
    - Synchronous path (`submit_inner`): `after` = the heap twin's `landed_sync` + `card_done`. The old early call (before `FINISHED.store`) is gone.
    - `Host::settle` without the relay (P2-3): `hand_back_told(&back, max flight number, || {})`. It never told before.
- `LANDED` is a high-water mark, so landings must be told in order: a synchronous submission settles every flight in the air first (host.rs:13325 `settle(.., WHY_SYNC)` when not late; with the relay `settle` waits until nothing is in the air), CODE.

### S3 / P1-C: every reader waits
- `classify` (readers.rs): `back = back_at` (Acquire). If `back == 0 || LANDED >= back`: served (a write since the last read) or quiet. Else, with no landing ever told: unobserved. Else wait (`1`) / in air (`count`).
- Two marks, `back_mark` and `left_mark`, pick the counter only. The old single `read_mark` mixed a translation number (`left_at`) with a submission number (`back_at`), which no longer compare.
- `write_locked` loads Acquire; same decision as before on the right number.

### S4 / P1-D: objects go with their memory (Larp's two rules, both)
- (i) `readers::created`: every successful allocating creation, readback or not, lets go any object it overlaps (`LetGoByCreation`), before it is classified. Failed or borrowing creations say nothing about the memory and keep it. EXT: Larp `crates/larp-gpu/src/copyback/readbacks.rs` `created` (lets go what a new readback creation overlaps).
- (ii) a third detour, on `gbuf_release_parts` (victory-hle `readers_hook.rs`): rva 0x4FA_FE10, first bytes `56 48 83 EC 20` (push rsi; sub rsp, 0x20: whole instructions, nothing RIP-relative), from Larp's `crates/larp-game/src/hooks.rs` `WcHeapWrites::release`; the record's memory at +0x18 (0 when the buffer owns none), from Larp's `apps/larp/src/hooks.rs` `buffer_parts_released`. GPL-3.0-or-later, credit Larp. Our part runs BEFORE the title gives the memory back (as Larp), inside `catch_unwind`, and calls `readers::released(memory)`, which lets go the object holding it.
  - Bytes compared before writing (hash then bytes, `refusal`, must-fail test now over 3 sites). No other branch in integration detours this rva (git grep `4FA_FE10|release_parts` on `integration`: none). That no branch lands inside the 5 displaced bytes: not disassembled (U_Lim, as for the other two; Larp detours the same entry).
- The line now says `detours N of 3 placed` and `L let go (C by a creation over them, R by a release of their memory in X releases seen)`.

## P2 answers
| P2 | status | why |
|---|---|---|
| 1. Relaxed `LANDED` | FIXED | `fetch_max(.., Release)` in `landed`, Acquire loads in `classify`, `wait_landed`, `write_locked`, the line; `back_at` stamped Release, loaded Acquire. No test can fail a Relaxed mutant on this PC: x86-TSO keeps loads with loads and stores with stores in order, so the two compile to the same instructions (H_Lim of observability on x86, not of the fix; the fix is for the language's model and the compiler). |
| 2. physical aliases at another address | NOT FIXED: I_Lim | Objects are keyed by the creation's address. A view of the same pages at another address is not routed (the rules decide there: conservative), and not counted. Counting it needs the view table per declared range or lock (`inplace::shown_bytes`) on the hot path: cost and risk not taken in this fix. Whether the title ever maps a readback member twice: U_Lim (Larp's analysis shows one address per member). |
| 3. settle without the relay | FIXED | `hand_back_told` in `Host::settle`. The function is tested; the settle call site itself needs a host fence and flights (I_Lim for a unit test; the relay is on by default, shadow.rs:3076, so it is off the launch path). |
| 4 (i). WC line over-counts forced ranges | NOT FIXED: I_Lim | `wcnoback::left` counts the rule's decision before `=1` forces some of it back. Both numbers are on their lines (WC left; readers `forced back X KB`): left that stays = WC left − readers forced. Merging them would change the WC line with the switch off. |
| 4 (ii). mixed pages | COUNTED, safety U_Lim | `forced ... not page-aligned` on the readers line (`ForcedUnaligned`). Whether a part-landed, part-left page is safe here is not shown (WCNB-CONTRACT B2/B4's class). |
| 5. cost of the waits | MEASURED ON THE LINE, value U_Lim until the `=1` launch | `lock waits for a landing W a frame, T ms a frame waited, A ms each on average, longest L ms` (each wait timed, `WaitUs`, `LONGEST_WAIT_US`). Bound: `VICTORY_STRETCH_BACK_WAIT_MS` (20) per lock. |

## Contracts (docs/contracts, kit 10.0.26100.9661; own words)
| step | rule | |
|---|---|---|
| forcing left ranges inside objects back | MEM-A26 (CPU reads of WC memory return the GPU's bytes), LD-A1 (one copy) | KEEPS both where a leave rule broke them (unchanged from STRETCH-BACK-1) |
| a read lock waits for the carrying submission's landing | LD-A20 (SILENT: whether a frame event publishes the frame's GPU writes for a fence-less read) | our wait puts our landing before that read; on the console the bytes are in place at once (LD-A1). Stricter than the contract: we wait where the contract is silent. |
| told only after the copy-back | LD-A2 (a release's cache operations before its value) | KEEPS: the readers' release follows the copy-back as the fence's value follows the cache write-back; title-visible fences and bottom-of-pipe writes still come after (unchanged) |
| a write lock waits before the title stores | LD-A1 / LD-A15 (a byte both sides write) | the CPU store is the newer and stays: no older flight lands over it |
| letting objects go | none (a TITLE rule, Larp's) | SILENT: letting go only returns ranges to the rules (the conservative side) |

## Tests (MEASURED, through tools\lock)
- Run: `W\locks\stretch-fix-mut\run-tests.sh` (one lock job, `--kind test --owner STRETCH-FIX-1`), on head 1a5a3995d, tree restored after (clean). Logs: `W\locks\stretch-fix-mut\*.log`, mutants `mutate.py` / `mutants.diff`, `summary.txt`.
- `cargo test -p victory-hle --lib readers_hook`: 2 passed, 0 failed.
- `cargo test -p victory-gpu --lib -- readers readback_ relay_landing_tells hand_back_tells`: 23 passed, 0 failed, 3 ignored (unrelated: WARP and indirect).
- Mutants (chosen at runtime by `STRETCH_MUT`, one build):

| mutant | what it breaks | killed by |
|---|---|---|
| none | nothing | (23 pass) |
| readwait | read lock never waits | 5 tests incl. both landing tests |
| writewait | write lock never waits | `readers_write_lock_waits_for_the_flight_in_the_air` |
| alias | second alias not routed | `readback_route_keeps_aliases_writable_and_tracked` |
| fence | waits on any landing, not the carrying one | 7 tests |
| unknown | forces the whole range, not the gaps inside objects | `readers_stale_in_count_served_in_route`, `readback_objects_get_what_the_card_wrote_with_the_switch` |
| letgo | let_go does nothing | 3 tests |
| hook | forced ranges not declared | 2 shadow tests |
| **number** (reviewer's defect 1) | carrying number 0 | `readback_write_waits_for_the_submission_that_carries_it` + both landing tests |
| **hostorder** (reviewer's defect 2) | relay tells before the merge | `relay_landing_tells_the_readers_after_the_bytes` |
| declstamp | the old stamp at translation | 7 tests |
| hostsync | sync path tells before `hand_back` | `hand_back_tells_the_readers_after_the_bytes` |
| mark | the old Quiet-by-mark | `readers_every_read_before_the_landing_waits` |
| createletgo | no let-go on a creation over an object | `readers_creation_over_an_object_lets_it_go` |
| release | the release detour lets nothing go | `readers_release_lets_the_object_go` |

## Lines MAX reads in the `=1` launch
One line per meter interval, starting `title readback objects (VICTORY_STRETCH_BACK=1, STRETCH-BACK-1, after Larp):`. In order:
1. **Readers placed**: `detours 3 of 3 placed`. Anything else (`N of 3 placed (NOT ALL: ...)` or `detours NOT TRIED`) means every zero after it is NO OBSERVER: stop and read the hook's refusal.
2. **Accounting**: `creations seen C = held H + not readback ... + refused R [class, overlap O, full F, creation failed] + unaccounted 0 (must be 0)`. `unaccounted` must be 0. `overlap` > 0 or `full` > 0 means objects are not being let go.
3. **Lifetime (P1-D)**: `{held} held now, L let go (A by a creation over them, B by a release of their memory in X releases seen)`. `X releases seen` = 0 over a long run while `held now` grows = the release detour is not firing (U_Lim until seen). Held should stay bounded, well under 4096.
4. **Copy-back**: `declared GPU writes into them ... = copied back K KB + left on the card 0 KB ... (forced back, KB, U not page-aligned)`. At `=1` nothing inside an object is left on the card.
5. **Reads**: `read locks on them R a frame = served + waited for the landing + in air + STALE + quiet + unobserved`. At `=1`: **STALE 0** (nothing left inside objects), `unobserved` 0 once a landing has been told, `in air` = reads whose wait hit the 20 ms limit (should be ~0).
6. **Writes**: `write locks ... over a copied-back flight in the air W (not landed when the title stored T)`. **T must be 0** (a newer CPU store with a flight still to land on it).
7. **Cost (P2-5)**: `lock waits for a landing N a frame, M ms a frame waited, A ms each on average, longest L ms`. M is the title-thread time the switch costs; L near 20 means the limit was hit.
8. `landed through submission S` must keep rising (`(no landing told ...)` after it = the tell is not reached).
- `=count` (same line, `VICTORY_STRETCH_BACK=count`): STALE > 0 there is the measure of what `=1` fixes; its served / in-air split is now trustworthy (P1-A fixed).

## Sources used
- **graphify-code** (first session): `explain` on `Shadow::declare_gpu_writes`, `prepared`, `relay_land`, `hand_back`, `run_deferred`; the call sites were then confirmed in the worktree by grep (the src-current graph is a snapshot of integration and does not hold the new functions; a resume-session `get_neighbors landed` returned only an unrelated import, so the two callers of `readers::landed` were found by grep, listed in S2).
- **graphify-notes**: STRETCH / readback / landed query (resume session), led back to STRETCH-REVIEW-1, STRETCH-BACK-1 and the stretch history on the board.
- **Contracts** (`docs/contracts`, kit 10.0.26100.9661, own words): LD-A1, LD-A2, LD-A15, LD-A20, MEM-A26 (table above). Raw kit pages not opened: the contract rows state these rules with their kit sources.
- **Larp** (`ref\larp-20261207`, GPL-3.0-or-later, credited): `readbacks.rs` `created`, `hooks.rs` (table, `WcHeapWrites::release`), `apps/larp/src/hooks.rs` `buffer_parts_released`.
- **Exa**: not used. Every question was about our code or Larp's; the D3D12 readback-hazard question was already answered in STRETCH-BACK-1.

## Not mine, found on the way
- `W\build-stretch-back` (branch `max/stretch-back`, STRETCH-BACK-1's worktree) holds an UNCOMMITTED `crates/victory-gpu/src/readers.rs` (saved 15:46:55). It is the first STRETCH-FIX-1 session's own early draft of this fix, written before the harness refused edits in that worktree and the work moved to `build-stretch-fix`: a strict subset of the committed `readers.rs` (only the module doc and the line text differ, 37 diff lines). Not committed, not discarded: it is superseded by 1a5a3995d and safe to discard by the worktree's owner (`git -C W\build-stretch-back checkout -- crates/victory-gpu/src/readers.rs`).
