# SWEEP-FIRST-1: the heap pass goes to the first list SUBMITTED that picks (VICTORY_SWEEP_FIRST)

12-01. Branch max/sweep-first (worktree W\build-sweepfirst), base exp/exp2-patches e9129ed77. Commits: f7958d275, cc34a777b.
Labels: CODE (ours), READ (their diff, untrusted), KIT, EXA, GUESS, MEASURED (coordinator).
Idea: ReTerryDavis/ReVIctory b2a3e09a1 (zeex64, GPL-3.0). Written again for this tree (their pass is put among steps at submission; ours is put at the beginner's close), credit in CREDITS.md, CHANGES.md and the header of host/sweepfirst.rs. The same ordering fault was reported upstream as #3931 (Yoruiopz, VICTORY_HEAP_PASS_ORDERED, "first submitted recording consumes the pass, refreshes inserted at its first-use position before hazard planning"; the author showed it did not cure his own artifact: scout-applied 2026-11-30_1410 and 2026-12-01_0230).

## Sources used
- Code graph: explain on HostList::refreshes_coming, HostList::take_coming, State::heap_buffers (snapshot lines are older; re-read in the worktree).
- Notes graph (CLI, graph under docs/graph/notes): query "heap pass first list translated submitted aside refresh" found #3931 / VICTORY_HEAP_PASS_ORDERED, passframe.rs, thin.rs, MAX-PREPREWRITE-B. Grep of WORKBOARD / scout-applied for the switch: judged "WATCH, do not spend a run" on the visual (it was for #2185, a different artifact).
- Kit graph (MCP graphify-kit): query on ExecuteCommandLists order. Found only the ExecuteCommandLists pages (Xbox One family, Series); the page text says the call submits an array of lists to execute. KIT (own words): lists run in the order of the array/queue, not in the order the CPU recorded them; nothing in the kit says anything about our translation threads (host emulation). Kit: SILENT on which host list carries host refreshes.
- Exa: not used (no driver or D3D12 behaviour question; the kit and the code settle it). Reason stated per the rule.

## The map: where the pass is decided and who waits (CODE)
1. Decision who BEGINS: draw.rs heap_buffers (about 2780-2850): list.first_use(gpu|1) once per list, then passframe::heap_due (lane 1: Gate per host heap keyed by the list's own frame, 8 frames kept; lane 0: `last.swap(title)`). The first list TRANSLATED that asks wins. The pass is run by thread victory-aside (aside::begin, FIFO), its refreshes were put among the BEGINNER's steps at its close (HostList::take_coming, on the translating thread, which waits for the pass).
2. Where lists are translated: list/thin.rs Recording::run on the worker threads (VICTORY_THIN_THREADS), frame = presents when the title began recording (passframe::list_frame). One worker pops READY in the order the title's threads hand chunks over, not in submission order (coordinator fact, thin.rs 135-152, 333).
3. Where lists are SUBMITTED: queue/behind.rs Job::Lists waits until every recording of the entry is translated (Work::settle / met / hold) and only then unfolds into Job::Run (jobs_of -> list::detach). The single "victory-submit" thread takes entries in order per queue; with VICTORY_MERGE_SUBMISSIONS it gathers across queues in line order. Host::execute_parts (-> cut_or_plan / free_cut / send_late -> Host::submit) is where the final order of a submission is known; Host::execute (sync) and execute_sync_internal are the other entries.
4. Who uses refreshes after that: Step::Refresh steps are read by joinable/cut_or_plan/collect_front_spans/late_blocked, all after execute_parts begins, and the card_steps planner. So the change must happen before them.

## The change (CODE), off = nothing of it runs
- host/sweepfirst.rs: Registry of passes (bounded, 16): slot = (heap, key, gpu, Coming, beginner, beginner's note handle, taken). `register` at the beginner (HostList::refreshes_coming, only with the switch); `claim` by each list as it is submitted: the first list of the key to be submitted takes the pass (and any older untaken pass of the same heap); later lists find it taken (served). A list that never picks has no `picks` and claims nothing. A pass whose beginner was dropped stays untaken until a later list claims it. `give(runs)` is the first thing of Host::execute, Host::execute_sync_internal and Host::execute_parts, with no lock of ours held, before the submission lock, before any plan.
- HostList: `picks` (heap, key, place among steps at the first heap_buffers call), cleared at reset; take_given puts the refreshes at that place. take_coming with the switch only WAITS (the translating thread still waits for the pass, so the line rarely waits). Coming::wait now returns a shared Arc (both the close and the claimer read it); wait_until gives the bound.
- passframe::Note: `fired` is shared (Arc) so that a pass moved to another list is taken off its beginner's note and put on the receiver's: the existing counter "lists prepared before their frame's pass" and "got it twice" stay true.
- Not changed: heap_textures steps stay with the beginner (textures path), the gate (heap_due) decision, lane 0/1.
- draw.rs: 12 lines (key via passframe::pass_key, picks_from, pick_lost, refreshes_coming signature).

## Waits and deadlocks, and how each is excluded
- The only new wait: the line's thread (or the title's thread in Host::execute) waits for the aside thread to FIND a pass. Bounded: WAIT = 250 ms (Coming::wait_until); on timeout the pass goes back to the registry (counted "gave up") and the next list that asks takes it; the list runs without it (the old fault, one frame, counted) rather than hanging.
- Locks held while waiting: none (give is called before submit takes `submitted`; before before_sync's drain in execute? no: after it; the lane's state lock is NOT held: Lane::step calls go() after dropping it; unfold (which does hold the lane lock) was deliberately NOT used, because waiting there would stall title threads in LANE.push). The registry mutex is never held across a wait.
- The aside thread waits for nothing of the line's: heap_buffer_pass takes the host heap's buffer_sweep lock and the SHADER_HEAPS read lock; no lane / submit / mapping / settle / relay lock (read in descriptor.rs with_heap, draw.rs heap_buffer_pass). Residual: a writer waiting on SHADER_HEAPS while the title thread that needs the drain holds it: not seen anywhere in code, and the 250 ms bound turns it into a counted miss, not a hang.
- A list submitted earlier but not translated: cannot reach give; the line waits for the translation of all recordings of an entry first (existing).
- Race: a list translated after the gate said "taken" but before the beginner registers (microseconds): it claims nothing at its submit (bare), the pass goes to the next list that asks (late): counted, not waited for.
- Lists recorded across two frames: the key is the list's own recording frame (lane 1) or the title's count at translation (lane 0), the same as heap_due; two frames' passes are separate slots, each frame's first submitted list gets its own. Older untaken passes ride along.
- Abandoned / empty / reset lists: picks cleared at reset; an unclaimed pass stays for the next asker; dropped from the registry only past 16 passes (counted "dropped unclaimed").
- Multiple queues: the order is the order Host::execute_parts is entered, i.e. the line's; one claim at a time under the registry mutex.

## Contract map
| rule | what the change does | status |
|---|---|---|
| CP-A25 (bytes written before the submit call are what the submission reads) | the refreshes are among the steps of the FIRST list that reads, so every list of the frame reads bytes at least as new as the submit call; before: a list submitted before the carrier read the copy as of two frames ago | kept, and better (it closes a case where CP-A25 was broken by us) |
| CP-A2 (when the GPU reads the bytes: SILENT) | unchanged: our design reads at submission | SILENT, unchanged |
| LD-A1 (one memory, nothing is copied back or widened: every copy of ours is an artefact) | host copy refreshes are our artefact; which list carries them is host emulation | SILENT as to the carrier; kept as to the content |
| "title wins, told after every piece" (ours, stricter) | the same Step::Refresh steps, at the earlier list's place | kept |
| GX (queues run in order; a list reads when it runs) | the carrier is chosen by queue order | kept |

## Counters (frame line, every 5 s, with title frame and THIN thread count)
1. "first translated is not first submitted": N of M frames' first lists asking (given late K; lists translated before their pass was begun L), fields frame= threads=. N is the real test of the idea (coordinator: do not conclude from thread count alone). Compare runs with VICTORY_THIN_THREADS=1 and 8.
2. "the heap pass given to the first list submitted...": per frame lists asked, passes given to the first list asking (of which to a list that had not begun it), given late, older taken along, waits that gave up, lists that found the pass given (served), begun by none (bare), translated-before-pass, dropped unclaimed, waits for a pass not found yet (count, ms per frame, longest ms).
Also the existing passframe line: "lists prepared before their frame's pass" must fall to 0 with the switch.

## Tests (host/sweepfirst.rs; model with the real Gate and the real Registry; the production switch is not set in tests)
(a) MUST FAIL without the change: `off_the_list_translated_first_gets_the_pass_and_the_list_submitted_first_culls_old_data` (the fault is asserted: A stale), `on_the_list_submitted_first_gets_the_pass`, `one_worker_and_a_wrong_hand_over_order_still_gives_the_first_submitted_list_the_pass` (one worker, two recording threads handing over B then A; first_moved counted; same order: nothing moves).
(b) `a_first_submitted_list_that_never_picks_gets_nothing_and_the_next_picker_does`.
(c) `an_abandoned_beginner_and_empty_lists_do_not_keep_the_pass` (off: the pass is lost with the dropped beginner).
(d) `a_late_pass_is_not_skipped`, `older_passes_go_along_and_newer_ones_stay`, `a_pass_not_found_in_time_goes_back_for_the_next_list` (bound), `two_frames_at_once_each_get_their_pass`, `the_registry_is_bounded`, `the_beginners_note_gives_the_pass_up`.
(e) `off_the_decisions_are_the_bases`: the gate's decisions and carrier with off are the base's whatever the submission order, the registry is untouched, `on()` false, `give` a no-op. HONEST LIMIT: the tests are a model of the glue (Gate and Registry real, HostList not constructed: needs a device). Off is byte-identical by code: every new call is behind sweepfirst::on() except `picks`/`carried` field plumbing, the shared Arc in Note and Coming (same values, same order of splices: the old take_coming spliced a moved Vec, now clones the same tuples).

## Not checked / limits
- No game run; no measurement. Whether the tree vanish closes is unknown (their README: flashes continued; #3931's author: artifact reproduced in both arms). MEASURED (coordinator, run 175347): the vegetation vanish also happens with VICTORY_THIN_THREADS=1, 4-6 frames after a camera cut. That is neither a confirmation nor a refutation: one worker still translates in hand-over order. The counter 1 decides it.
- Refreshes found by a pass for a frame whose beginner and all pickers were dropped are lost as before (counted).
- Possible cost: the line waits for a pass begun by a later-submitted list (up to the pass time, 12-17 ms in the old note) where before only translating threads waited; counted in "waited for a pass not found yet". Because close still waits, expected rare.
- Step ordering: the gift is added after the line's join analysis (take_along / joinable look only at Copy/Run steps and written ranges, read; Refresh is none of them) and before cut_or_plan / free_cut / submit.

## Run
play-coolfox copy: W\rel045-dev2-check\sweepfirst\play-coolfox (my-settings.txt = cullcount's + VICTORY_SWEEP_FIRST=1). Compare 8 threads and VICTORY_THIN_THREADS=1.

## Results (12-01 18:36)
- Commits on max/sweep-first: f7958d275 (change), cc34a777b (frame line printed in builds without diagnostics; first version sat in a diagnostics-only function).
- `python -I tools/check.py build-sweepfirst --base 2f35691b6` (ran on f7958d275, queued behind a game and the RAM floor ~25 min): `- 18:35 CHECK build-sweepfirst f7958d275 vs base 2f35691b6: unified_back 6/0; keep_left 0/0; shadow 87/0; menu 150/1 NEW: switches::tests::every_victory_variable_read_is_declared; launcher 71/0; replan 23/0; lock 119/0; reuse 0/0; 1 NEW FAILURE(S)`. The one NEW failure is NOT from this change: it names VICTORY_DESC_MIRROR_CAP, VICTORY_SKIP_UNREAD_TWINS, VICTORY_THIN_PEEPHOLE, VICTORY_THIN_PEEPHOLE_COPIES (already in e9129ed77, never declared; base 2f35691b6 predates them). VICTORY_SWEEP_FIRST is declared (launch_var!). Not fixed here (other lines' variables).
- check.py has no group for host::sweepfirst: run by hand through the lock: `cargo test -p victory-gpu --lib -- sweepfirst passframe aside --test-threads=1`: 20 passed, 0 failed (13 sweepfirst, 5 passframe, 1 aside, 1 perf), log sweepfirst-logs	ests.log.
- Release exe (tools\lock build, 67 s): Wel045-dev2-check\sweepfirst\play-coolfoxictory.exe sha1 a6e59d649b62dbd149a53d36df9a3048a6a66a3a; my-settings.txt = cullcount's + VICTORY_SWEEP_FIRST=1 (VICTORY_CULL_COUNT lines are inert here: that instrument is not in this branch). Built from cc34a777b.
