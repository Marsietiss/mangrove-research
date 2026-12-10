# UMA-HOT-GATE-1: why no hot block is bypassed under FAST + `VICTORY_GUARD_HOT=c8`, and the admission breakdown

2026-12-06, Opus 5.5, Continues two predecessors that stopped on rate limits (their uncommitted diff, the `alias_rearm` counter, was committed as WIP be618e81e). Branch `max/uma-hot-gate`, worktree `W\build-uma-hot-fix`, merged with local `integration` b95f76714 (6d9b849b3). The brief named `max/uma-hot-fix`, but that branch is already merged (53a80bc59), so the work stays on the predecessor's `max/uma-hot-gate`.
Labels: CODE (read in the worktree), MEASURED (run 20261206-100115 victory.log), TEST (through the lock), GUESS.

## 1. The gate (answer)

**The site:** `watch.rs:5686-5717` is `guard()`'s protected branch (`cover` / `cover_armed` -> `protect_alias` `watch.rs:6343` / `alias_note` `watch.rs:7359`). `hot::decide` (`watch.rs:5737`, `hot.rs:1456`) is the only door into the bypass, and it is reached only in the `g.rearmable` branch (`watch.rs:5729`). That branch handles a block that is itself in the asking's range, written, and unprotected.

**Mechanism (CODE):**
1. The title writes view A of an aliased page.
2. With `VICTORY_OPEN_ONE_VIEW` on (default on, not a FAST switch, `watch.rs:3921`), the write fault opens A only (`open_aliased_note` `watch.rs:7260`, or `open` `watch.rs:6569`). The run is counted under A (`hot::written`). The page's other views B stay PROTECTED and are marked not clean.
3. The consumers ask B. B is protected and not clean, so its asking takes the protected branch. `cover_armed` is used under FAST, because `ALIAS_PROTECT_UNLOCKED=1` sets `arming.aliases`. It re-arms A through `alias_note` / `protect_alias`.
4. A is never in any asking's range, so `decide` never sees it. B is never hot, because B never faults.
5. Result: the hot set fills with A blocks, and every one of them is re-armed through B.

**Category of the 193-224 blocks:** excluded by another mechanism, `alias_rearm`. Here "another mechanism" means page aliasing plus `OPEN_ONE_VIEW` plus covering at another view's asking. It is not "refused by consumer" (looks = 0) and not "temporarily ineligible".

**Evidence (MEASURED, run 100115, same log, `guards' lock per frame` line in steady state):**
- `alias_protect_unlocked=1: aliased faults 224.6 protected unlocked ... 0.2 under the lock`.
- `aliased guards 12.5 blocks armed outside the lock (244.7 other views, 4.102 ms)` per frame.
- Compare with `guard_cycles=256` and `hot_blocks_now=224` on the `guard hot` line of the same period: about 225 of the 256 openings a frame are aliased faults, and about 245 other views a frame are re-armed through 12.5 asked blocks.
- The breakdown in the code is consistent with this: `hot_cooled` = `cooled_idle` (so `guarded_again` is about 0: A is never asked itself), and `looks` / `detect` / `hot_excluded` / `refused_kept` are all 0 (so `decide` was never reached for a hot block).
- `guards that tell the texture pass: 4817274 addresses, every view of their pages; 4816680 of them under texture views`: the other views are almost all texture views of the same pages (placed texture views over title buffer pages).

**Not yet measured per block:** that these exact 224 blocks are the aliased faulting ones is DERIVED (the counts agree, but the old build had no per-block label). The new line's `excluded_by_other[alias_rearm=...]` measures it per block in the next run.

**User's hypothesis:** "one FAST mechanism excludes the population globally, as heap twin starved ARCH-1".
- CONFIRMED in shape: one mechanism takes the whole population.
- NOT heap twin: the heap twin line reports `write faults in the heap 0`, and the twin is write-watched rather than guarded.
- NOT a FAST-only switch: the exclusion comes from `OPEN_ONE_VIEW` (default on) together with the title's buffer pages being aliased by texture views. FAST's `ALIAS_PROTECT_UNLOCKED=1` only chooses which of the two equivalent cover paths runs (`cover_armed` instead of `cover`). Both re-arm A, and both are counted.

Contracts: SILENT. The route and its gate are our guard bookkeeping; no title-visible rule changes. WT-A19 / CP-A25 are kept, because A is armed, so the title's store into A faults and is told.

## 2. Admission breakdown (built, `VICTORY_GUARD_HOT=c<N>` / level >= 2 only)

Every hot block carries a `fate`, which is set at each exit between "hot" and "bypassed". At the line, every hot block now falls into exactly one category. The breakdown is appended to the `guard hot` line:

```
; UMA-HOT-GATE-1 admission of the hot blocks now: eligible_hot_blocks=N = admitted=a + refused_by_consumer[unlabelled= copy= copy_non_title= copy_other= texture= memory=] + excluded_by_other[alias_rearm= arch2_at_decide= compare_with_arch2= arch2_backing= arch2_parts= arch2_whole=] + temporarily_ineligible[open_not_asked= written_still_armed= recheck_armed= recheck_standing= unrearmable= port_skip=] + other_explicit=0 + unaccounted=U (unlabelled_arm= unset=; must be 0; unlabelled arms since the start K); sum_check=ok
```

### Exits walked (CODE) and their categories

| Exit | Category |
|---|---|
| `written_at` (a fault, or becoming hot) | `F_OPEN`: `open_not_asked`, or `written_still_armed` when PROTECTED is still set (a fault in progress, or a store beside the guard) |
| `decide` `Skip` | admitted (`bypassing`) |
| `decide` excluded | `arch2_at_decide` (the open_parts / backing / whole_history flag) or `compare_with_arch2` |
| `decide` refused-kept | `refused_by_consumer[kind]`. `refused` is now a `HashMap<block, kind>`; the kind comes from `decide` or from `refuse()`'s asker |
| `decide` refused-now | the block leaves the hot set (`unhot`), counted per window in `refused_for_good_per_frame[...]` as before |
| `decide` `armed.is_some()` | `recheck_standing` |
| `decide` `Recheck` | `recheck_armed` |
| `guard` ARCH-2 backing / parts / whole-history (`excluded(block, why)`) | `arch2_backing` / `arch2_parts` / `arch2_whole` |
| `guard` `skip` / not rearmable (`end_uncompared`) | `port_skip` / `unrearmable`. These are now set for any hot block, not only a bypassed one |
| `protect_alias` / `alias_note` (`alias_rearm`) | `alias_rearm` (the gate) |
| `guarded_again`, `sweep` cool, `forget`, `refuse` | the block leaves the hot set, so it is not in the population; each is counted as before |
| `decide` with no run, or not hot | the block is not in the population |

### Silent-path detector

- `hot::armed(from, to)` sits in `guard_hold` (`watch.rs:4240`), which is the one door of every guard arm of a title page. Its 3 production callers are `protect_alias`, `protect_here` and `Arming::arm`; `prot::hold(Kind::Guard)` is called elsewhere only in prot.rs tests.
- A hot block armed there whose fate is not one a labelled arming site set becomes `F_UNLABELLED_ARM` and is counted `unaccounted`. A new silent re-arm path therefore shows up as a non-zero.
- Precedence: `unlabelled_arm` is checked before `bypassing`, so a bypassed block re-armed silently counts as unaccounted, not as admitted.
- `unset` catches any fate value that is not in the table.
- `sum_check` prints `MISMATCH` if the categories do not sum to the hot blocks. That cannot happen by construction, but it is checked anyway.

### Limits

- The arbiter's own re-protections inside prot.rs (lease release, `PROT_LAZY` idle repair) do not go through `guard_hold`. A guard re-applied there is not seen by the detector (U_Lim: not swept).
- `refused_by_consumer` holds only the refused blocks that became hot again. The refusals themselves stay in the window counters.

### Off = old path

- Bypass off: `hot::armed`, `end_uncompared` and `set_fate` each return after one relaxed load. `excluded` only gained an argument.
- With `c<N>` on: one extra HOT-lock take per `guard_hold` call (about 256 a frame), and one in `end_uncompared` per unrearmable hot block. This is GUESS-small; not measured.

## 3. Route engagement: NOT built (more than a small change, I_Lim)

Making the route engage needs an alias bypass: leave hot A writable when an ASKER_COPY asks B, and report and compare B at every asking. This is a new shape, not a flag:
1. `protect_alias` / `alias_note` would decide per (A, asker kind): skip A only for an aware copy. A texture asking of another view C must still refuse and arm A. Most aliases are texture views (MEASURED above), so the refusal rate is the first unknown (U_Lim).
2. B is protected but its page is writable through A. Today that state is "not covered", meaning not clean and reported every asking, with no compare. Compare mode would need `hot_compared` in the protected branch, with a snapshot keyed by B. `take_hot` / `serve` / `source` would then serve B.
3. Cooling and the hot run are keyed by A (its faults), but the changes would be seen at B's compare. That needs a B -> A mapping (`pages_of`) to keep A hot, and `forget` / `excluded` / `end_uncompared` on both views.
4. The WT-A19 / CP-A25 argument (the invariant "served copy = current snapshot or a newer journal note") has to be redone across views. That means a new review in the GUARD-HOT-REVIEW-2 class.

Size: GUESS 250-400 lines across watch.rs / hot.rs / shadow.rs, 6-8 tests, and one independent review. That is above the brief's "small change", so it is NOT BUILT.

The cheaper alternative, `VICTORY_OPEN_ONE_VIEW=0` (open all views on a fault), does not reach `decide` either: B would be unprotected and pass through `decide(B)`, but B has no hot run, because only A faults. It also brings back the 586-faults / 880-opened-blocks cost recorded at `open_one_view`.

Label for "the route cannot engage under FAST as built": **I_Lim**. The implementation keys hot runs by the faulting view and offers the bypass only at that view's own asking. No hardware reason is involved.

## Tests (TEST, through the lock)
- `admission_a_hot_block_rearmed_through_another_view_is_counted_not_silent`: the game's sequence (write A, ask B, 4 frames, compare mode). Asserts hot = 1, admitted = 0, `alias_rearm` = 1, unaccounted = 0, and that the sum matches. MUST FAIL if the alias re-arm is left uncounted.
- `admission_the_bypass_is_reachable_from_the_games_arm_path`: the same sequence, asserting admitted = 1. It FAILS today, which is the gate. It is `#[ignore]` with a reason so the train stays green; run it with `--ignored`.
- `admission_a_silent_rearm_of_a_hot_block_is_unaccounted`: the block goes open (`open_not_asked` = 1), then admitted = 1, then a direct `guard_hold` re-arm. Asserts unaccounted = 1 and the line shows `unaccounted=1`. MUST FAIL if a silent path goes uncounted.
- Results (targeted tests through the lock; not check.py):
  - `cargo test -p victory-gpu --lib -- watch:: --test-threads=1`: 270 passed, 0 failed, 2 ignored (`logs\uma-hot-gate-1-watch.log`).
  - `watch::tests::admission --include-ignored`: 2 passed. The reachability test FAILED as intended on `admitted: 0, excluded: [1, ...], unaccounted: [0, 0]` (`logs\uma-hot-gate-1-ignored.log`). That run came after a test-only fix that moved the `is_hot` check before `drop_views`.
  - `--features diagnostics` was not built.
- Commit: fd0f4c009 on `max/uma-hot-gate`, queued on the merge train.

## What the next run (FAST + c8, same pose) must show
- The `guard hot` line ends with `UMA-HOT-GATE-1 admission ... sum_check=ok`.
- Expected (prediction from this analysis): `eligible_hot_blocks` about 190-230, `admitted=0`, `excluded_by_other[alias_rearm=` about equal to `eligible_hot_blocks` (within the open/armed churn at the line), `unaccounted=0`.
- `hot_rearmed_through_another_view` should be about 200+ a frame (the predecessor's per-frame field on the same line).
- If `unaccounted` > 0, there is a silent path: stop and read it.
- If `alias_rearm` is small and `open_not_asked` is large, the analysis is wrong for the majority: report it.
- Do not launch this as a perf run: as built, the route cannot save anything under FAST (see 3).

## Sources
- graphify-code: tried (`graphify explain ".../hot.rs::decide"`); no node matched in the snapshot, so the code was read directly in the worktree.
- graphify-notes: not used. The brief named the notes, and they were read directly.
- graphify-kit and Exa: not used. Nothing here is title-visible or driver behaviour; the whole question is our guard bookkeeping.
- Contracts: WT-A19 / CP-A25 kept (A stays armed); the route itself is SILENT.
