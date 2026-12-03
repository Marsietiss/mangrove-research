# CENSUS-THREADLOCAL-SWEEP-1

Owner CENSUS-SWEEP. Worktree `build-count-batch`, branch `max/count-batch`, base `92670e84d`.
ONE commit **58de6a6a8** (parent e8231d893), 6 files. Count-only, no game, no push, no merge.

Classes swept: (1) thread-local state that gates or tags counting while the work runs on
fanout threads; (2, user scope extension) execution-path reachability: hooks only reached
under a non-default configuration, and zeros that cannot tell "no events" from "no observation".

Sources: graphify (`build-substrate-wire\graphify-out\graph.json` is the only graph on disk; it has
no node for readcensus, so every decisive line was read in the worktree); `rg` is not installed on
this PC, the harness grep was used. No kit text, no web.

## Gate

`python -I tools/check.py build-count-batch --base 92670e84d`:

> - 05:11 CHECK build-count-batch 58de6a6a8 vs base 92670e84d: unified_back 6/0; keep_left 0/0; shadow 122/0; inplace 15/0; replan 23/0; lock 159/0; ladder 13/0; firstread 0/0; foxcopyup 4/0; cpuonly_count 0/0; heap_probe 0/0; blockcount 63/0; readcensus 14/0; NO NEW FAILURES; log check-logs\20261203-050625-build-count-batch.log

New group `readcensus` added to `W\tools\check-groups.json` (filters `readcensus`,
`home_refuses_a_portion_the_live_census_read`, `the_gate_reads_by_kind_and_by_piece`; threads 1;
paths readcensus.rs, land.rs, shadow.rs, home.rs, memclass.rs, host.rs). ringbook is gated by the
existing `ladder` group, blockcount by `blockcount`.

## The fixes

| # | What | Where | OFF path |
|---|------|-------|----------|
| F1 | read census test arm process-wide (TEST_ON / TEST_SWITCHES had no global; fanout helpers in a test read the env = off) | readcensus.rs, cfg(test) only | not compiled in |
| F2a | wide pool (`shadow::wide_with`) hands the caller's reader kind to every job | shadow.rs | one `readcensus::on()` OnceLock read per pass, nothing wrapped |
| F2b | landing pools (`land::Pool::each_on`: each / each_under / each_view) hand the kind on | land.rs | same, `f` used as given |
| F3 | ring book `check` notes the chunk's reader (was only set in `live_pages`), plus a `readers_noted` witness | ringbook.rs | only under `checking()` (mode off: untouched) |
| F4 | block count: installed line says "armed", not "yes"; new per-line "hooks reached" line marks an arm with no hook call NOT REACHED | blockcount.rs | only when `on()` |
| F5 | block count reconciliation bars no longer pass on a frame figure of 0 | blockcount.rs | only when `on()` (line not printed off) |

`inherit()` hands on a kind only when census on AND kinds on AND the caller's kind is a producer
kind; `adopt()` restores the helper's own kind on drop. A job run on a helper is now tagged exactly
as it is when the calling thread runs it inline.

## Must-fail demonstrations (each fix reverted ALONE, suite `readcensus blockcount ringbook`, --test-threads=1)

Clean: 88 passed / 0 failed.

| Revert | Failing test(s) | Count | Evidence |
|--------|-----------------|-------|----------|
| F2a (wide_with hands nothing on) | `readcensus::tests::fill_fanout_helpers_inherit_the_send_kind` | 11/1 (readcensus-only run; 12 tests then) | (send, consumer) = (64, 960), want (1024, 0): helpers did 15/16 of the pass |
| F2b (land pool hands nothing on) | `readcensus::tests::land_pool_helpers_inherit_the_kind` | 11/1 | (copy-run, consumer) = (8, 40), want (48, 0) |
| F1 (test arm thread-local again) | `fill_fanout_helpers_see_the_process_arm` (its MUST FAIL: reads 64 of 1024) + the two kind tests on their stated PRECONDITION (64/1024, 8/48) | 9/3 | the kind tests cannot observe helpers without the arm: dependent by design, said in their precondition message |
| F3 (check_range notes no reader, witness kept) | `ringbook::tests::check_mode_notes_the_reader_so_an_early_give_back_counts` | 86/1 | epoch_violations 0, want 1; with the witness also reverted it fails one assert earlier (readers_noted 0) |
| F4 (note_ask not counted as reached) | `blockcount::tests::block_count_hooks_reached_tells_no_events_from_no_observation` | 86/1 | "asks 0 NOT REACHED" after a real ask |
| F5 (frame 0 passes the bar again) | `blockcount::tests::block_count_bar_is_not_passed_by_a_zero_frame_figure` | 87/1 | "attributed 2.10 MB ... (within 10% bar)" against frame 0 |

Hazard witnesses (a control that never ran the hazard proves nothing): the fanout tests loop until
`test_caller_threads() > 1`, a cfg(test) set of threads that CALLED `readcensus::record` on watched
memory, kept apart from what the census counted, and panic if no pass in 40 (20 for the pool) ran a
helper. The ring book test drives the REAL refresh (`Shadow::update` over MEM_WRITE_WATCH memory ->
`update_free` -> `check_range`), the reach test drives the REAL `watch::writes`, the bar test and the
fill tests drive the REAL `Batch::fill` wide drain.

## Every instance found (class 1: thread-local state vs fanout threads)

| State | Spawning path | Inherited? | Under-count | Status |
|-------|---------------|------------|-------------|--------|
| blockcount gathered/wide fill had no note_up (N1) | Batch::fill wide_each_at | n/a | all gathered fills | FIXED earlier (995ff4ca3) |
| blockcount TEST_ON thread-local | Batch::fill wide pool | was no | half the fills in tests | FIXED earlier (c26ab430c) |
| readcensus KIND (with_kind) | wide pool: Batch::fill Fills fanout (from `fill()` and from `run_deferred`'s Send scope), and Textures / Flush / Front / Ahead fanouts entered under run_deferred | was no | the helpers' share of every producer-tagged pass recorded as consumer: `send` under-counted, `consumer` over-counted, and with VICTORY_CENSUS_PRODUCER_EXEMPT the gate saw consumer reads that are producer reads (fail closed, wrong) | FIXED F2a |
| readcensus KIND | landing pools: card_steps PART chunks (CopyRun), send pairs `run_work` (Send), relay/copy-back merges | was no | LATENT today: PART chunks write descriptor slots (no title read), send pairs read our card side (outside COVER), merges set Land themselves. No measured loss now; a future read there would silently land as consumer | FIXED F2b (hardening) |
| readcensus TEST_ON / TEST_SWITCHES thread-local | any fanout in a test | was no | helpers counted nothing in tests (record returned at `on()`), class_on false on helpers | FIXED F1 (cfg(test)) |
| blockcount POP (asking population) | wide flush/front refreshes -> writes -> note_ask on helpers | n/a | none: no tagged scope encloses a fanout (watch.rs asks are inline); helpers re-tag via percopy_if_untagged; Untagged is printed and must read 0, so a miss is visible | not an instance |
| blockcount KERNEL_US, GUARD_TAGS, GUARD_SELF_US, PREV_ASK, LAST | kernel_written_in, lowprivate::by_allocation, guard() | same thread | none (no dispatch between set and read) | not an instance |
| prepsplit ROLE | wide_with | YES (job_begin(timed)) | none on the wide pool | not an instance; see D3 for land pools |
| submitwait DEPTH/SUBMITTER | wide_with | YES (helping() wrapper) | none | not an instance |
| passframe LIST_FRAME | list translation threads | YES (with_list_frame) | none | not an instance |
| replan IN_CHECK | plan_holds -> from_writers_stale | serial | none (no fanout inside a check) | not an instance |
| host/drain DRAINING | at_present -> execute | same thread | none found: settles are waits on the draining thread (code-derived) | not an instance |
| titlewrite REFUSED_HERE | none | test mirror of a global | none (REFUSED is process-wide) | not an instance |
| copystat MINE | bank shard | n/a | none (all banks summed) | not an instance |
| stretchroute TEST_ON | land pool (landing_piece) | no | tests only; production is the live process-wide switch | DEFERRED D1 |
| entry_burst HERE | resident()/mapped() callers | no | tests only | DEFERRED D2 |
| perf COPIES_HERE, copystat UNSENT | per-thread batches | n/a | residue <= 63 calls/thread/kind not yet added (lag, lost only at thread exit) | DEFERRED D4 (adjacent class) |
| victory-shader bitcode census WRITTEN | translation | not examined | - | U_Lim (not examined) |

## Class 2: reachability and vacuous zeros

| Site | Precondition | Defaults on the path | Default reaches it? | Status |
|------|--------------|---------------------|--------------------|--------|
| ringbook `epoch_violations` reads `chunk.reader`, set only in `live_pages` | Mode::Live AND guarded_all AND whole pages | VICTORY_RING_BOOK off; the count arm is `check` | NO in check: zero whatever happened (the template instance) | FIXED F3 + `readers_noted` witness (zero violations mean none only where it is not zero) |
| ringbook Live positive controls | `guarded = cfg!(test) \|\| guarded_all` | - | controls fire only under cfg!(test) | DEFERRED D5 |
| blockcount installed line "asks yes, guard-faults yes ... home yes" | static text | - | claimed, never shown | FIXED F4 |
| blockcount guard / bit-state / guard ms / write faults | guard() is reached only from writes_with after answer_ahead (VICTORY_ASK_ONCE default ON), owned(), published() (VICTORY_LIGHT_REFRESH default ON) all miss and kernel_written refuses (view memory); faults need VICTORY_VIEW_GUARD (default ON) to have armed a block | as listed | code-derived YES for unpublished view memory; NOT run-proven | F4's reach line will show it on the next count run (U_Lim until then) |
| blockcount copy-back fetch/landing | relay_card_back / relay_land (VICTORY_RELAY default ON in a release run) and card_back (non-relay) | `shadow.rs:2699` makes the default `!cfg!(test)`: tests run with the relay OFF | production: yes (both hooked); tests: only the non-relay path, and the copy-back controls are folds | DEFERRED D6 |
| blockcount copy-up / copy-back / fetch bars | `copy_mb <= 0.0 \|\| ...` | - | a frame figure of 0 passed every bar | FIXED F5 |
| blockcount home column | copied_buffer (every title buffer copy) | default | YES | no change; "unknown" for rows without a placement is already printed |
| readcensus "portions asked: read/clean/blind" | asked only by the placement gate (VICTORY_HOME_REBAR / VICTORY_WC_BAR=3) | both off | NO by default: those three zeros mean "not asked" | named, not fixed (true as printed, not a safe-to-enable signal) |
| readcensus raw loads (descriptor/ring derefs) | no record() call | - | NO | already named "read-census-raw-load not joined" |
| check.py groups at 0/0 (keep_left, firstread, cpuonly_count, heap_probe) | filters match no test in this tree | - | the gate reports NO NEW FAILURES over groups that ran nothing | DEFERRED D7 |

## Deferred, with reason

- D1 stretchroute TEST_ON (I_Lim): its tests set the arm "for their own thread only" on purpose
  and run in parallel; no stretch test drives the landing pool, so a must-fail cannot witness a
  change today. Production reads the live process-wide switch.
- D2 entry_burst HERE (I_Lim): same shape, test-only, no multi-thread test.
- D3 prepsplit ROLE on the landing pools (I_Lim): `land` helpers are attributed "others", not
  "helpers"; a misattribution between two printed roles, nothing lost.
- D4 perf COPIES_HERE / copystat UNSENT residue (U_Lim size): batched per-thread buffers, a lag not
  a gate; bounded per thread.
- D5 ringbook Live controls through `cfg!(test)` (I_Lim): Live is non-default behaviour; replacing
  the bypass needs controls over really guarded memory. The new check-mode control drives the real
  refresh path instead.
- D6 relay copy-back in tests (I_Lim): changing the test default of VICTORY_RELAY is outside a
  count-only commit; the reach line shows fetch/landing reached in a release run.
- D7 check.py 0/0 groups (I_Lim): shared tooling outside the brief; a 0/0 group is no observation
  and should be reported as such by the tool.

## What I could not establish

- No game run (forbidden): every "default reaches it" above is code-derived; the reach line (F4) is
  the instrument that will prove or refute it per arm on the next VICTORY_BLOCK_COUNT run.
- The fence-at-publish template (submit_split / late) was not re-derived here; it is not in a
  census module of this tree.
- Wall-time cost of F2 when ON was not measured (no game); OFF adds one OnceLock read per fanout
  pass, no lock, allocation or kernel call. No per-block or per-fill timer was added.
- C: was 20.3 GB at one point; I removed `build-count-batch\target\debug\incremental` (3.2 GB of
  regenerable incremental cache in this worktree, 04:32-04:37 artefacts; nothing shipped) before
  the base build. C: 23.8 GB at handback. Worktree target kept (warm for the reviewer).
