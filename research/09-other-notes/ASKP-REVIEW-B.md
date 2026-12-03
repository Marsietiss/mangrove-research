# ASKP-REVIEW-B: lens tests / evidence / cost (max/ask-cheap, build-askp, 06dad0804 + 5608523ed + 0a1dc1c8c on 4d97b1b0d)

VERDICT: OK TO RUN, singles first (ask4571, ask4653, ask4576), ask-all last, ms judged on the lean exe. No P0. Three P1 that the A/B must be read against; none is a data-loss path by reading.

Labels: CODE = read in build-askp diff; MEASURED = none (nothing ran; author's numbers are one idle PC); GUESS = marked.

## Sources
- Code graph (explain ask_ahead, ask_once): callers/callees match the diff. ask_once -> ask_ahead -> ask_run, then ask_rest; ask_ahead also from host.rs refresh_front (14564) and flush_all (14794): those keep the 8 MiB gap (ahead_gap(false)). Snapshot lines are older than build-askp (ask_ahead L798 is the same line, ask_once L1058 now ~1092), checked in the worktree.
- Notes graph: no node for the topic (query "ask askings write watch" empty). Used WORKBOARD grep instead (one pattern, one file): lines 1793, 2083, 2126, 2127, 2150. Judged history: none of the three switches was ever run in game; 13:52 scout says #4489 (SUBMIT_PIPE) "do not stack with #4395 / #4571, 6-core tester saw contention". CRIT2 (2127): the asking in front-chunked jobs ~2 ms of a frame at 32 lists = the cap on what any of this can win.
- Exa: MS docs and the MEM_WRITE_WATCH write-up: GetWriteWatch is a VAD bitmap read plus (with RESET) TLB flushes, working-set and page-table lock work. So cost = per call + per page walked; no public per-call figure. Not settled by Exa; only our own A/B can split it. A Wine report (#994) shows contention on the VM lock with the title's faults: a GUESS-level warning that parallel asking can lose on a busy lock.
- kit graph: not used (host-only change, no title-visible rule touched; brief says host-only needs no kit paragraph).
- Could not run tests: `tools\lock status` shows "gate: MAX until 15:09:12" (a measured run is reserved, now 14:09). I did not queue a build behind it or bypass it. Tests are READ, not RUN (see end).

## Q1. Would each test pass if the claim were false? (CODE)
- ask_once_gap
  - `ask_once_gap_off_is_the_old_gap`: real. It compares `join_spans` with a copy of the old loop for 5 shapes x 4 gaps (fails if join_spans drifts) and pins the switch's first choice. Good.
  - `count_ask_once_gap`: ONLY a count. Asserts new_mib <= old_mib && new_asks >= old_asks, true by construction for any gap smaller than another; no ms, no must-fail. It cannot show it is faster (see Q3).
  - `a_store_in_a_gap_not_asked...`: the real arm passes under the OLD gap too (old code walks the gap, notes the store). So it guards the new path, not the claim. The "naive" control is a hand-edit of the journal (`j.ahead = whole span; j.kept = true`), not a code path that exists; it proves the assertion can fail, not that production cannot do it. Acceptable but weak. Retry loop (200x ask_once_end) because the global journal is shared with parallel tests: flaky risk, not wrong results.
- heap_ask_lines
  - `a_known_line_is_answered_from_the_journal...`: real arm calls the production `writes_by_lines` and compares with `writes_with` of the whole range (pages and order), plus an "at(x) > at(x+1)" check: good. Naive control is an inline loop in the test (skips known runs), fails as intended.
  - `a_store_between_the_look_and_the_take...`: tests a replica loop of `writes_with` per planned run, NOT `writes_by_lines`; the store is made between the test's own `line_runs` and its own loop, so production's plan-then-ask window is never exercised. It proves `writes_with` re-reads the bits, which is the right premise, but a bug in `writes_by_lines` itself (e.g. using the plan's known flag) would pass. P2.
  - `count_heap_ask_lines`: count only (192 blocks, one line open); asserts 0 < unknown < 192. Not a cost figure.
- submit_parallel: strongest set. `parts_are_disjoint_and_cover_every_page_once` (exact page-set equality), `spans_asked_on_threads_find_what_one_thread_finds` (real kernel, address order, asked-twice = nothing new), `two_parts_never_ask_about_one_page...` (naive overlap tears: control computed with real GetWriteWatch, fails as intended), `stores_during_spread_askings_are_all_told` (writer thread, 200 askings, difference of stored vs told must be empty: this one can fail for a lost bit). Weak spots: `ask_rest_on_threads_asks_what_the_loop_asks` compares with kernel_written of whole ranges, fine; `submit_parallel_off_is_the_old_loop` has a retry loop on shared journal state.
- None of the tests times anything except `count_submit_parallel` (prints, asserts only found.len()==4; on an idle box).

## Q2. Is off byte-identical? (CODE)
- ask_ahead: now `ask_ahead_with(ranges, || ahead_gap(false), 0)`. Off path: same filter, same sort, same gap (`ask_tight()?0:AHEAD_GAP`), loop moved to `join_spans` (identical, test-pinned), one `threads < 2 ||` branch. Allocation count unchanged. Identical outcome.
- ask_once: extra `ahead_gap(true)` (one atomic load + a `match 8192`), `submit_parallel()` twice (once in ask_once, once in ask_rest), each = atomic load + `str::parse`. Per submission, not per range: negligible (ns).
- ask_rest: the loop body is the same code one block deeper; off runs it unchanged. Extra: `threads < 2` test.
- take (Tracked::take): `heap_ask_lines()` = atomic load + `== "1"` per take; negligible. Off calls `writes_with(from,to,true,standing)` as before.
- OLD_PATH list in release_defaults got heap_ask_lines and submit_parallel but NOT ask_once_gap (P2: a release carrying VICTORY_ASK_ONCE_GAP_KB=512 would not be caught).
- Hot-loop verdict: off = same work in ask_once/take/ask_rest. Not measured, but nothing per range was added.

## Q3. Cost: 257 small askings vs 35 big ones on our game (CODE + arithmetic; MEASURED: none on our PC)
- A smaller gap makes MORE kernel calls by design: unjoined pieces become single-piece runs; `ask_run` returns at `pieces.len() < 2`, so `ask_rest` asks each alone (one `kernel_written` per range). The author's own count says 35 -> 257 (7.3x) with 1315 -> 38 MiB walked. Whether that is faster depends on a per-call and a per-MiB price nobody has split.
- Our figures: 4.4 ms over 541 askings at 1,840 MB a frame = 8.1 us per asking and 2.4 us per MiB averaged. Two limits (GUESS): all per-call (8 us each): +222 calls = +1.8 ms, a LOSS; all per-MiB (2.4 us/MiB): -1277 MiB = -3 ms, a WIN of most of it. Break-even is about 1.4 us per MiB walked. Refused calls took 0.60 ms: the per-call floor of a failing call is therefore a fraction of 8 us, so a successful call costing 3-8 us is plausible; the answer is not obvious. The author's 0.14 vs 0.12 ms is one idle PC and the direction of the difference is smaller than any frame jitter.
- Extra cost that grows with the switch and is not in the count: `ask_rest` does `ahead = disjoint(ahead.into_iter().chain([(first,last)]).collect())` after EVERY lone range asked: a clone-sort of the whole growing list per range, O(n^2 log n) over n lone ranges per submission. With 7x more lone ranges this is the term most likely to eat the win (GUESS: 0.3-1 ms at a few hundred ranges; read it as part of `split_write_watch_finding_ms` / `preparing_ms`). Pre-existing code, but this switch multiplies how often it runs.
- Second hidden cost: pages in a gap that were walked before (journal answered later queries of them from the standing asking) now go to the kernel per `writes()` call by other readers. Visible only as more askings in the all-threads line.
- heap_ask_lines: unbounded number of runs: a heap whose lines alternate known/unknown makes up to (blocks/64) separate `writes_with` calls per take (each a journal lock + epochs + possibly a kernel/guard asking), versus 1. No cap, no fallback to whole(). The author's count uses a heap with one open line. GUESS: fine on a mostly-known heap, worse when fragmented.
- submit_parallel: parts >= number of runs (every run becomes at least one part even when tiny), so with 35 runs of ~37 MiB average all become parts and a batch wakes helpers; with many small runs (a sparse frame, or ask_once_gap=512) the batch overhead (turn mutex, condvar notify, helper wake ~tens of us each, join) is paid for parts of a few us each. `SPLIT_LEAST` only limits how a run is cut, not whether tiny runs go to threads. So ask_once_gap=512 + submit_parallel=8 (the ask-all arm) is the combination most likely to lose. GetWriteWatch+RESET from several threads contends on the VAD/page-table lock (#4489's complaint; our notes: 6-core tester saw contention): not measured here.

## Q4. The live A/B files (tools-ab\exp-ask4571*, ask4653*, ask4576*, ask-all*; all are `.json.held`, i.e. not queued; I read ask4571, ask4576-heavy, ask-all, ask4653-32 in full)
- Arms right: off = launch default (8192 / 0 / 0), on = 512 / 1 / 8; matched by `unified_back: "0"` set in both arms; same pinned save data-9376, same spot, clock 12, teleport + W before each phase, discard 6 s, warm-up 20 s. Launch env sets WC_NO_BACK=2, MIN_KB 256, UNIFIED_BACK 0, FRAMEGEN 0 (same for every arm).
- Order is ABABAB with ON always second: a drift (heat, memory, journal growth in the 30 s) hits ON always. Three pairs soften it but ABBAAB would be better. Suggest reading per pair, not just the pooled mean.
- Settings file: `rel045-dev2-check\askp\play-coolfox\my-settings.txt` holds only a comment line (read): nothing overrides the launch values or the live switches. No conflict.
- l256 in ask4571/ask-all/ask4576 (LATE_WAIT_LISTS=256 + arg l256) but ask4653 uses "32 lists" (no l256). Different base per exp; fine if each is judged inside itself, not across.
- Log filter: logging.rs uses VICTORY_LOG/RUST_LOG or a default level; none of the exp files sets it, and `split_line` is plain `tracing::info!` like the other frame lines, called from the same Meter in host.rs (line ~15561). It will print at the default level. It is NOT diagnostics-gated, so it also prints from the lean exe.
- What the new line has: spread askings per frame, parts per frame, submitting thread waited ms, asked ms itself, helpers' ms. Missing for judging: refused calls and total ms of the whole submission asking are in the existing diagnostics line ("asking about title memory per frame, all threads: N kernel askings over MB (ms, pages found, askings refused)") and host.rs 13633 ("preparing ... ms asking the write watch, submitting thread"). Both need the diagnostics exe (victory.exe). Careful: with submit_parallel the "all threads ms" is a SUM of CPU time over threads (not wall); judge the wall by the submitting-thread line and ms_per_frame.
- Metrics list has split_write_watch_ms / split_write_watch_finding_ms / preparing_ms: right ones, but they need the diagnostics exe, which itself costs time in the hot path (tallies, clocks). So the verdict needs a second pass on victory-lean.exe (the note says so).
- ask-all stacks all three: cannot attribute and #4489 notes say do not stack parallel asking with #4571 on a tester. Run singles first; ask-all only as confirmation.

## Q5. What the A/B cannot tell
- Which spot/lists generalise: one save (data-9376), one shop front, one heavy spot, noon: asking counts depend on how sparse the refreshes are. CRIT2's 2 ms asking was at 32 lists; at 256 lists other terms dominate.
- Whether a win is the gap, the thread spread or the lines when stacked (ask-all).
- Which of the 541 askings belong to ask_once, which to flush-local (keeps 8 MiB) or to heap rounds: the tally is one line for all; the per-submission count is not printed. Smallest add: count in `ask_ahead_with` / `ask_rest` how many askings and MiB each made, only in the diagnostics exe.
- Correctness in game: no test covers a real title store racing; the REFRESH_CHECK "stale" lines and the eye look are the only evidence. The heap_ask_lines naive/looks-again window (P2 above) is untested in production code.
- Another machine: nothing about 6-core or one-CCD parts (see Q6).

## Q6. Cores (CODE + GUESS)
- Pool `victory-split` is made with 1 thread and spawns helpers up to `threads.clamp(1,16)` on first use; `submit_parallel` is not clamped to available cores. With 8 on a 6-core tester: 7 helpers + game threads + the land/under/views/records pools, all runnable at once: oversubscription and kernel-lock contention (#4489's report). Smallest fix: clamp the count to `available_parallelism() - 2` (and fall to 0 below 6).
- Helpers call `keep_many_on_fast_cores` (stage >= 3 only). On the 9950X3D (two CCDs, same efficiency class) `fast_of` returns nothing to pin, so helpers float over both CCDs: a helper on the other CCD reads the same title pages (GetWriteWatch is kernel-side, so little cache-line sharing, but the answer buffer is thread-local, fine). Not a correctness issue; a possible jitter source and the result is not portable to a one-CCD part.
- Helpers sleep between batches (condvar); each batch costs a wake-up per helper. `wait_spin` (if enabled in `shadow`) makes the caller spin for them: unknown setting, check it is off in the A/B.
- Deadlock check (CODE): helpers use only `known_view` (atomic bits), `kernel_written` (thread-local buffer), `timeline::span`; the caller holds the ASKING span (`hold_spans`) but helpers never take it; `journal()`/`journal_mut()` guards are not held while a batch runs. No lock-order problem found. Pool `turn` serialises batches from different submitting threads.

## Findings
- P1-1 (cost, ask_once_gap): `ask_rest` re-sorts the whole `ahead` list after every lone range (`disjoint(chain)`); more lone ranges with a smaller gap makes it quadratic. Smallest fix: collect the new ranges into a Vec and `disjoint` once after the loop (order of asking unchanged; `covers` between iterations only needs ahead for dupes, which `ask_rest_split` already refuses as overlaps), OR keep a sorted insert. Not needed to run the A/B, but read `split_write_watch_finding_ms` and `preparing_ms`: if ON is worse by a few tenths of a ms with more askings, this is why.
- P1-2 (cost, heap_ask_lines): no bound on the runs a take splits into. Smallest fix: if `runs.len() > 8` (or more than blocks/256) return `whole()`.
- P1-3 (cost, submit_parallel): tiny runs become threaded parts (parts >= runs). Smallest fix: in `ask_spans_split` return false unless the summed run pages >= SPLIT_LEAST (as ask_rest_split already requires), or merge small runs' parts into one part per share.
- P2: `count_*` tests assert direction only; one of them should print ms (time `ask_ahead_with` at 8 MiB vs 512 KiB gap over real watched memory) so the A/B is not the first number.
- P2: a_store_between_the_look_and_the_take tests `writes_with`, not `writes_by_lines` (needs a hook or a concurrent writer to hit the real window).
- P2: ask_once_gap missing from OLD_PATH; "naive" controls are inline replicas/hand-edited journal, not production variants.
- P2: A/B order ABABAB (ON last in every pair); switch to ABBAAB; run the singles on the lean exe too; do not read the all-thread ms as wall.
- P2: submit_parallel not clamped to cores; helpers unpinned on a two-CCD part.

## What I could not check
- Tests were not run: lock gate "MAX until 15:09:12" (measured run). `cargo test -p victory-gpu ask_cheap_tests` through `tools\lock run --kind test --owner askrevB` after the gate: I did not claim any result. Whether the retry loops pass under parallel test threads is unknown.
- No frame numbers of any kind; the per-call vs per-MiB price of GetWriteWatch on this RTX 5080 / 9950X3D box is unknown (fit it from the diagnostics lines of the off/on phases before believing any story).
- `Pool::spawn` thread start cost and `shadow::wait_spin` value in the run; whether `victory.exe` in `askp\play-coolfox` really is the diagnostics build and the lean one exists (did not stat files).
- Kit graph not consulted; no title-visible rule changed by reading, but the 512 KiB gap changes what `writes()` answers from the journal for gap pages (moves a question from "journal" to "kernel now"): SILENT in the contracts as far as I know, not checked against docs\contracts.

## Tests to run in the next free slot (coordinator request; gate until ~15:09)
`python -I tools\lock.py run --kind test --owner askrevB -- cargo test -p victory-gpu ask_cheap_tests -- --test-threads=1 -j 8` (whole module, single-threaded so the shared journal does not make the retry loops flaky). If only 3 are wanted:
1. `ask_cheap_tests::stores_during_spread_askings_are_all_told` (real lost-bit test, can fail)
2. `ask_cheap_tests::a_known_line_is_answered_from_the_journal_and_the_naive_skip_loses_it` (calls production writes_by_lines; naive arm must fail)
3. `ask_cheap_tests::ask_once_gap_off_is_the_old_gap` (off path equals old runs)
Add `count_ask_once_gap` and `count_submit_parallel` with `--nocapture` for the printed COUNT lines (idle-PC figures only).
