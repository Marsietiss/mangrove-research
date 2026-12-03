# COUNT-BATCH-BUILD-1: the step-1 count batch, built (count-only)

Implementation sub-agent (COUNT BATCH BUILDER), 2026-12-03. Built to
STEP1-COUNT-BY-BLOCK-DESIGN-1.md REVISION 3 (sec 2 counter spec, 4.1 item 1, 7.7
closure fixes), after STEP1-REFUTE-A-1 / REFUTE-B-1 / RECHECK-1 cleared it.
Count-only: no behaviour change, default OFF, byte-identical old path. No game
run, no push, no merge, no subagents.

## Commit

- Branch `max/count-batch`, worktree `build-count-batch`, base `92670e84d`.
- Commit **b43c8556c504b4b9a2a1a645e3c7c13b25999ba4** (b43c8556c), neutral
  subject, Co-Authored-By: Claude Code. NOT pushed, NOT merged.
- Switch: `VICTORY_BLOCK_COUNT` (launch_var, default "0" off), declared beside
  its read in blockcount.rs (every_declaration_is_in_the_index passes).

## Diff summary (every changed file, with its reason)

| file | reason |
|---|---|
| crates/victory-gpu/src/blockcount.rs (NEW) | the count arm: populations + tagging, generation-keyed class_of cache, per-reservation rows, guard classify/fault-edge exclusion, copy-up kinds + six-site ledger, copy-back fetch rows + DERIVED apportionment, home column, coverage word, three-answers fold, MS BAR net fold, the line + installed/crosswalk notes, test hooks |
| crates/victory-gpu/src/blockcount/tests.rs (NEW) | the 49 named must-fail/must-pass tests + positive controls |
| crates/victory-gpu/src/lib.rs | `mod blockcount;` |
| crates/victory-gpu/src/memclass.rs | `class_of(addr)` + `class_span(addr)`: non-allocating single-record read-locked reservation+class lookup (the count path; `pieces` unchanged for the copy paths) |
| crates/victory-gpu/src/watch.rs | GetWriteWatch-only clock + note_ask in kernel_written; population tags at every caller (writes/ask_run/ask_rest/ask_ahead/ask_once/ask_more/ask_also/ask_uncovered/reservation_walk_pages/walk_reservation/ask_early); guard_begin + bit-state classification + guard_accumulate outside the C::GuardUs span; faults(all) at the TOP of the write-fault branch, faults-opened, open-page, handler timer, opened eviction count; a cfg(test) kernel-call counter for the observer control |
| crates/victory-gpu/src/host.rs | copy-up per-step (Copy/Fill/Placed) + Batch::update refresh join + the six PREPARING[0] site net deltas; copy-back fetch rows (relay_card_back, card_back), put-back at the COPY_BACK[1] sites, landing at the COPY_BACK[0] sites; the block-count line beside the frame line |
| crates/victory-gpu/src/shadow.rs | `title_start()` accessor; the home: note at the copied_buffer placement decision site (card_for / try_open_low_l0_dma) |

5 modified files: 240 insertions, 11 deletions. The 11 deletions are all
arithmetic-preserving refactors (a fetch_add/fetch_sub inline elapsed captured
into a local so the same value feeds both the production counter and the count
hook; kernel_written's early return folded into an if-else with the same
result). No unrelated change. No production behaviour altered.

## Counter list (what each measures, and its positive control)

- ASKS per reservation, split by population (per-copy / per-range /
  per-submission / per-flush / per-reservation / early / untagged), thread-sum
  us + per-thread max, kernel-walk us from the GetWriteWatch-only clock.
  Control: block_count_ask_live (a real injected dirty page counted),
  ask_split_separates_populations, ask_untagged_lane_zero, ask_population_per_caller.
- GUARD faults(all) (top of the write-fault branch, before the store-beside
  return), faults that opened a block, open-page faults, VEH handler us.
  Control: block_count_fault_live (a real guarded-page write faults and is
  counted), faults_all_includes_store_beside, fault_opened_tally.
- GUARD bit-state "reported written WITHOUT a fault", eight tallies (seven
  disjoint states: beside / in-air / foreign / left-alone / protected-not-clean
  / unarmable / arming-skip(PS_LEFT), + the repeat bit), with the g.opened
  fault-edge exclusion (fault-origin blocks counted only in the fault tally)
  and the eviction count printed beside the row. Control:
  guard_written_without_fault, guard_bit_state_eight_classes (incl. viii),
  bit_state_excludes_fault_opened, opened_eviction_count_printed.
- GUARD ms per reservation (the guard() span, NET of the in-span classification
  self-cost; the tally accumulates OUTSIDE the C::GuardUs span). Control:
  guard_ms_per_reservation, guard_tally_outside_guardus_span.
- COPY-UP bytes/ms/calls per block by kind (copy/fill/placed/refresh; plane is
  texture-side, counted apart) across the six PREPARING[0] sites, the refresh
  lane joined from Batch::update, reconciled to the frame copies MB (10% bar).
  Control: copies_reconcile_with_frame_line, small_copies_by_kind,
  refresh_per_reservation_joins_census.
- COPY-BACK at FETCH granularity: one row per fetch (block set, per-block
  scanned bytes, "fetch span (submit plus wait)", merge span), per-block ms
  DERIVED from SCANNED bytes (basis named, residual zero by construction),
  put-back bytes, moving = landing - fetch span; reconciled to
  COPY_BACK[0]/COPY_BACK_WAIT[0]. Control: back_wait_not_multiplied,
  back_single_block_fetch_exact, back_reconciles_to_frame_line,
  derived_basis_scanned_named, back_split_wait_vs_move.
- The three step-6 answers fold (a card-keeps / b shared-card / c reader-fetch)
  from class + consumer reads + GPU-written. Control:
  back_three_answers_observable (a descriptor read flips b->c). The consumer
  read column needs the read-census raw-load fix (not joined, named).
- home: column (copy-path / lowprivate) from the placement site, ONE per
  reservation. Control: one_home_per_reservation, home_column_from_placement_site.
- coverage word per row (tracked / known-clean / not-tracked; not-tracked prints
  n/a never 0). Control: not_tracked_prints_na, coverage_word_per_row.
- MS BAR terms NET of in-span self-cost (asking + guard + compare - self >
  1.5 ms; compare is S1's, not joined). Control: ms_bar_net_of_self_cost,
  ms_bar_guard_compare_zero_no_go, self_cost_per_site_subtracted,
  ms_bar_terms_named_per_line.
- installed: line per run (a run lacking it is VOID). Control:
  installed_line_required, injected_event_per_counter_in_exe.

## Build and check output (quoted)

cargo check -p victory-gpu: exit 0 (after fixing a reserved-keyword `gen`, a
non-const HashSet static, and two dead-code warnings; the remaining warnings
are pre-existing deprecated fetch_update in titlewrite/decode.rs).

blockcount tests (cargo test -p victory-gpu --lib blockcount::tests::,
--test-threads=1):
  test result: ok. 49 passed; 0 failed; 0 ignored; 0 measured; 1353 filtered out

check.py (the required gate):
  - 01:46 CHECK build-count-batch 92670e84d+dirty vs base 92670e84d: unified_back 6/0; keep_left 0/0; shadow 122/0; lock 159/0; foxcopyup 4/0; cpuonly_count 0/0; NO NEW FAILURES; log check-logs\20261203-014223-build-count-batch.log

menu group (run explicitly because the new launch_var touches the switch index;
not auto-selected by changed paths):
  - 01:48 CHECK build-count-batch 92670e84d+dirty vs base 92670e84d: menu 150/1 (1 known); NO NEW FAILURES; log check-logs\20261203-014715-build-count-batch.log
  known menu: switches::tests::every_victory_variable_read_is_declared (fails on
  the base too: pre-existing undeclared reads VICTORY_AB_MIN_DRAWS /
  DESC_MIRROR_CAP / GUARD_SHARDED / LOCK_TRIM / PLACEMENT_BOOK / PLACE_GARLIC,
  NOT VICTORY_BLOCK_COUNT, which is declared). every_declaration_is_in_the_index
  passes with the new launch_var.

## Byte-identical OFF evidence

Every hook is gated by `on()` (one OnceLock read): off, no clock, no allocation,
no atomic add, no lock, no kernel call. The population tag guard is inactive
off (no thread-local touched). Two controls:
- off_path_byte_identical: off, a real watch::writes makes exactly the
  production kernel call (1), no rows/calls/line are produced, and note_fault_all
  / note_up / note_home count nothing.
- block_count_observer_no_resetting_call: a real asking with the arm ON makes
  the SAME number of GetWriteWatch calls as OFF (the arm adds none), and the
  written PAGE SET is byte-identical on/off. The batch adds no GetWriteWatch
  call of any kind (the writes_peek flags=0 walk belongs to the blocked LATE arm).

## Arms printed blocked / not joined

- LATE: "not joined (arm blocked)" (its code joins once the flags=0 injected
  control witnesses the late population; U_Lim until then).
- ALLOC: "not joined (arm blocked)".
- settle-intersection, critical-path columns: "not joined (switch off)"
  (stage-2 SETTLE_COUNT / BACK_SPLIT instruments, other integrations).
- read-census-raw-load: "not joined (switch off)" (the read_desc wrapper at the
  descriptor/list/draw raw-load sites is a separate integration; the
  three-answers fold is built and tested with injected reads, the descriptor
  blind spot named).
- The OP-9 pool home never prints (unbuilt); the pool+lowprivate mutual-exclusion
  test is an OP-9-stage mock gate, and the two ownership process rules are
  MAX-review gates (not cargo tests here), per RECHECK F4.

## Keying / labelling correction (EXPORT-LISTS-ANALYSIS-1, mid-build message)

The five block labels (1e1d03e/1e1d186/1e1d28d/1e1d36e/1e1d4db) are CALL SITES of
ONE allocator FUN_141e1cf60 (RVA 0x1e1cf60), not five independent allocators.
The line prints a once-per-run crosswalk note saying so plainly, with each
call-site RVA + offset and the shared parent, plus the ring (FUN_141e86440) and
5eb1fc2 (FUN_145eb1fa0) parents. Rows keep the design's guest-reservation key
(base+len+class), joined to the call-site labels by base+len (primary). Runtime
guest caller-RVA capture is the design's fallback (a NEW capture); it was NOT
added, per the brief's no-new-hook constraint. This is a count-only labelling
correction; no behaviour change, no new hook. (I_Lim: RVA capture is
implementable but not added here; the crosswalk reconciles by base+len.)

## UNKNOWN / not done (labelled)

- No game run: the per-block numbers at the shop are unmeasured (count-only
  build; MAX runs the phases). U_Lim until run.
- The flags=0 concurrent-store witness on this driver (LATE arm): U_Lim until
  witnessed; arm blocked.
- The read-census raw-load blind spot: the three-answers consumer-read column is
  blind to raw descriptor/ring loads until that integration joins (named, the
  fold is proven with injected reads). I_Lim.
- The crosswalk base+len join to the THEIRS run card: the run card is not
  received (exchange deliverable). U_Lim.
- The MS BAR compare term: S1 POOL_COUNT not joined; the bar prints "compare
  absent: not a go". The asking/guard net terms are produced.
- The settle intersection / removable-vs-necessary split: stage-2 instruments,
  not joined.
- Plane (Step::Plane) copy-up is texture-side (PREPARING[2/3]), counted apart
  from the copies MB; its per-block destination is not named at the step (the
  fill closure writes it), so it is not attributed per reservation here.

## DISK FLAG (needs MAX attention)

C: fell from 26 GB free at session start to 16 GB after the required check.py
--base gate built the base into the shared check-logs/base-target cache (3.5 GB)
plus the test builds. I removed my OWN scratch target dir (target-count-batch,
2.1 GB) per PROJECT.md's "delete your target dir when your branch is handed
back", restoring C: to 18 GB. That is STILL BELOW the 20 GB floor. The remaining
large artifact is check.py's shared base-target cache (3.5 GB, regenerable, used
by other sessions), which I did NOT prune per the brief's "do not prune
anything". MAX should free that cache or another scratch to restore >20 GB
before the next build. No shipped/rel/exp target or worktree was touched.

## Next

Independent review of the diff (not its author), then MAX reads it before any
run (CONDUCTOR step 6). The integrator joins the other count stages (S1,
instruction-book, DESC stage 1, settle/back-split, and the LATE/ALLOC arms once
their writes_peek correction is witnessed) into one exe; the phases run inside
one launch. Nothing here runs the game.