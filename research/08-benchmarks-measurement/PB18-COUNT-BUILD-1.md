# PB18-COUNT-BUILD-1: the rev5 count stage, built (count arm only)

Implementation sub-agent, 2026-12-03. Worktree `build-count-batch`, branch `max/count-batch`, from
58de6a6a8 (base 92670e84d). Design: PORT1-RECONCILED-DESIGN-5.md (F0-F16), refute PORT1-REFUTE-4.md.
No game launched, no push, no merge, no subagents. Every cargo through `tools\lock.cmd` (owner
PB18-COUNT). Nothing here prevents a write: the count observes and records, changes no protection
the watch would not change anyway, and blocks no title thread. Off by default; off = one switch
read per hook site, no allocation, no lock, no kernel call (checked by reading every hook: each
starts with `holdpages::on()` or a `Vec::new()`/`None` when off).

## Commits (one per stage)

| Stage | SHA | What |
|---|---|---|
| 1 key | c4bcb70fd | `holdkey::of(va)` -> Phys{section, era, page64, part} / Private{va4k} / Unresolved; section eras kept only with the count on; `of_ours` |
| 2 HOLDPAGES | 76a496cf0 | record at `Step::Refresh` (every list, no in-place filter), resolve at late/publish/sync signals, retire at relay (10684), settle (11428), sync (12477) with `fetch_max` and the signal-failed rule; ring book reports hooks installed |
| 3 time of write | 15bfa461b | open marks before writable at every opening path + `PROTECTED` clear backstop; armed marks after read-only (A1/A2/A3) with an epoch refusal; per-part armed/blind accrual by cause; S1 at the fault |
| 4 S4/S5 (+S2) | 2a89146a1 | our writes by role and the title's kernel writes, would-wait per part with bytes, landing-ahead-of-signal, untold store attribution; S2 write-watch upper bound |
| 5 injector | 5d0b7f78e | own thread, safe identity CAS (`victory_safe_cas`, failing exit), Poisson timing, modes held/neighbour/alias/ours/sequence, three-way + raced/dropped/aborted/lock-held, deciles; ARM OFF |
| 6 report | cb7744ddc | two lines, blind share first, verdict rules 1-6, NOT REACHED markers, self-probe; logged at `victory_gpu::host` |
| fix | 66ec9a5f1 | the count's switch read before the views registry's write lock (see the gate section) |

`check-groups.json`: new group `hostpoolcount` (filters `holdpages::`, `holdkey::`,
`watch::holdcount_tests`, single-threaded); 28 tests run in it (not NO TESTS RAN).

## The ring book finding (MAX's run 20261203-052059): established from code and the log

- The book is installed whenever `VICTORY_RING_BOOK=check`: `apps/victory/src/run.rs:312` calls
  `victory_hle::ringhook::install` for every run; it depends on no upload-ring switch (option (a)
  has no switch to name: none activates the ring, the title uses it on its own).
- Its lines are INFO at targets `victory_hle::ringhook` and `victory_gpu::ringbook`. The run's
  `VICTORY_LOG` (env.txt line 168, set by the launcher) is a whitelist (`warn` plus named targets)
  that names neither, so both the install line and the per-512-tells frame line were filtered. Hook
  failures are WARN (would pass): none appeared, so no hook was refused. So the silence is the
  filter, NOT evidence that nothing was booked; booking itself stays U_Lim until a line prints it.
- Chosen (smallest correct): keep the design's source (the book, live in the default arm) and make
  the count's own line, logged at `victory_gpu::host` (on the whitelist), carry the book's state:
  `book{mode, hooks_installed/6, booked_spans, readers_noted, give_backs, epoch_violations}` with
  `0 NOT REACHED`, and VOID the verdict in the ring scope when the book is off, not `check`, short of
  6 hooks, or booked nothing. A count over an inactive book can no longer read as a clean zero.
- Plus option (c) as a named fallback arm, not the default: `VICTORY_HOST_POOL_COUNT_SCOPE=refresh`
  holds every refreshed range up to 1 MiB at the same drain reader point with no book (larger ranges
  counted `skipped_large`). Use it only if the A1 line shows the book VOID; it then measures the
  whole refreshed set, not the ring alone, and says `scope=refresh` on line 1.

## Must-fail demonstrations (revert only that change, run, restore; all restored, tree clean)

Stage 1 (holdkey::tests):
- key by address (Phys branch returns Private{va}): alias_two_vas_one_key, alias_neighbour_part,
  generation_changes_on_reuse, ours_equals_title FAILED (4 of 5; unresolved stays ok).
- no era bump: generation_changes_on_reuse FAILED (1 of 5).
- Unresolved keyed by address: unresolved_is_blind_not_va FAILED.

Stage 2 (holdpages::tests):
- D2a unresolved counter removed: unresolved_hold_is_counted_not_clean FAILED ("a hold never resolved retires clean").
- D2b retire ignores failed signals: sync_signal_failure_not_released_early FAILED (released by its own store).
- D2c failed signal never covered: same test FAILED ("left held after a later signal covered it").
- D2d plain store instead of fetch_max: retire_monotonic FAILED (RETIRED lowered to 5).
- D2e no retire at the relay site: retire_by_site_relay_on FAILED (child: "relay retire: not reached
  in 20 s", counters show spans_held 1, retire_calls [0,0,0]). Positive: the relay-on child passes
  with relay() and late() true on the host device; it exits 3 = NOT EXERCISED and the parent FAILS
  if no device.

Stage 3 (watch::holdcount_tests):
- D3a/D3b/D3c no A1 / A3 / A2 armed mark: armed_marks_reached FAILED at the matching assert each time.
- D3d armed before the protection: armed_mark_follows_readonly FAILED ("marked armed before its
  read-only protection stands"; a test-only check that every armed mark finds its block
  PAGE_READONLY). First version of this test did NOT fail on this revert (the PROTECTED backstop
  cleared the early mark); the test was strengthened, then failed as required.
- D3e no epoch rule: armed_mark_follows_readonly FAILED ("an opening since the epoch is not seen").
- D3f no open mark in unguard: open_mark_precedes_writable FAILED (blocks writable while armed;
  paths fault 1, fault opened alone 1, writing 1, title_memory_written 1, remapped 1 changes looked at).
- D3g no open marks at all (rev4 record-time): blind_after_neighbour_open FAILED (armed_ns 20.6 ms,
  blind_ns all 0 after Q's real fault opened the block).
- D3h key by address: alias_write_counts_at_the_other_view FAILED (would_fire_byte 0).

Stage 4:
- D4a no hook in Written::write: s4_landing_write_on_held_page FAILED.
- D4b our_write does nothing (no S4/S5): drain_copy (real sync submission), landing, s5 FAILED (census ok).
- D4c untold store not told apart: s1_untold_our_store_attributed FAILED.
- D4d a new unlisted writer line in land.rs: s4_writer_census FAILED.

Stage 5:
- D5a no open marks: blind_after_neighbour_open_injected FAILED (P's store not CLASSIFIED-BLIND).
- D5b no lock check: injector_holds_no_lock_at_cas FAILED by the 2 s watchdog (deadlock: Timeout).
- D5c rev4 two-way (no fault = missed): injection_three_way FAILED.
- D5d the store is a read only (cmpxchg replaced by nop): identity_cas_is_a_write FAILED (no fault).

Stage 6:
- D6a no VOID when nothing held / D6b no VOID when nothing booked: zero_requires_observer_armed FAILED.
- D6c no UNANSWERABLE rule: zero_requires_observer_armed and blind_after_neighbour_open_injected FAILED.
- D6d S2 figure without the blind share: formatter_never_prints_wouldfire_without_blind FAILED.

28 single-change reverts in all, each failing its named test. All 28 tests of the group pass on cb7744ddc and 66ec9a5f1 (debug test build, this PC's card). The three-way classification is unit-tested at fixed moments (armed, then opened); the Poisson timing that places injections at random points of the hold window runs only in the injector thread on the road (A2), where line 1 prints the tenths.

## Regression gate (foreground, through the lock)

Quoted line:

- 06:53 CHECK build-count-batch 66ec9a5f1 vs base 92670e84d: hostpoolcount 28/0; unified_back 6/0; keep_left 0/0 (NO TESTS RAN); shadow 122/0; inplace 15/0; menu 150/1 (1 known); replan 23/0; lock 168/0; ladder 13/0; smoke 336/0; firstread 0/0 (NO TESTS RAN); foxcopyup 4/0; cpuonly_count 0/0 (NO TESTS RAN); heap_probe 0/0 (NO TESTS RAN); blockcount 63/0; readcensus 14/0; memclass 7/0; lowroom 0/0 (NO TESTS RAN); NO NEW FAILURES; log check-logs\20261203-065008-build-count-batch.log

The groups printing NO TESTS RAN are other branches' groups whose filters match nothing in this
tree (no observation, not a pass); this change's group ran 28 tests. The known menu failure
(every_victory_variable_read_is_declared) fails on the base too.

History, not hidden: the first full gate on cb7744ddc (06:39) printed `smoke 246/1 NEW:
modules::xmem::tests::copy_page_mappings_lets_a_title_map_run_between_ranges` ("on: behind one
range, 317.98ms", threshold 270 ms). Investigated: it passes alone 3/3; it is a timing test whose
wait is bimodal on the pre-stage head 58de6a6a8 too (0-9 ms outliers in 4 of 28 runs, no run above
270 ms there); on the stage commits 4 of about 45 runs went above 270 ms (299-469 ms); the base
92670e84d had 0 of 30. The only count code on that path with the count off is the switch read in
the views registry, which the first read of a process sends to the environment while the
registry's write lock was held; 66ec9a5f1 reads it before the lock. After it: 16 runs, none above
270 ms, and the full gate above is clean. Cause not proven (it may be load); flagged for the review.
## Switches for the first batch (all launch, all default off or unchanged)

MANGROVE_SETTINGS_FILE MUST be defined in the environment, or `Play-mangrove.cmd` ignores
my-settings.txt and none of these apply (tools/eye.py does not set it).

- A1 COUNT-DEFAULT: `VICTORY_HOST_POOL_COUNT=1`, `VICTORY_RING_BOOK=check`, nothing else
  (`VICTORY_HOST_POOL_COUNT_SCOPE` unset = ring, `VICTORY_HOST_POOL_COUNT_INJECT_MS` unset = 0,
  `VICTORY_HOST_POOL_COUNT_BLIND_MAX` unset = 0.20). Optional, for the book's own lines:
  add `victory_gpu::ringbook=info,victory_hle::ringhook=info` to VICTORY_LOG (not needed: line 2
  carries the book's state).
- A2 COUNT-DEFAULT injected: A1 + `VICTORY_HOST_POOL_COUNT_INJECT_MS=20`. NOT before an independent
  review of 5d0b7f78e and a MAX read (it stores into live title memory, identity values).
- A3 COUNT-LOWPRIVATE: A1 + `VICTORY_LOW_PRIVATE_WATCH=1`.
- Fallback only if A1 line 2 says VOID for the book: A1 + `VICTORY_HOST_POOL_COUNT_SCOPE=refresh`.

## The lines MAX reads (every frame line, totals since the start, target victory_gpu::host)

Line 1, read FIRST: `host-pool count 1/2, BLIND SHARE FIRST: arm=.. substrate=.. scope=.. share_time=..
threshold=0.20 at_record=.. held_part_ms=.. armed_part_ms=.. part_transitions=.. causes{never_guarded,
neighbour, held_write, our_write, alias_open, remap, unresolved, many_views, injector, never_asked,
watch_other (ms each)} key{phys private unresolved alias_hits many_views held_multi_view}
inject{detected classified_blind missed raced dropped aborted lock_held ours_detected ours_missed
sequence{done blind rearmed missed not_exercised} positions=[10] no_target} e2=.. agree=..`

Line 2: `host-pool count 2/2: verdict=<NOT ADMITTED|VOID|INSTRUMENT BROKEN|ACCOUNTING DISAGREES|
UNANSWERABLE|ANSWERED> (why) | S1 lower bound would_fire{byte_hit false_share while_marked_open} on
ARMED part-time, blind share x (faults looked at n) | S2 upper bound would_fire (blind share x; asks)
| S4 ours (no guard blindness) seen/would_wait/bytes{drain placed landing settle read_back merge
beside other injector} landing_wait_ahead_of_signal s1_our_untold | S5 title kernel writes would_fire
(blind share x) | resolved{late publish sync} retired_by_site{relay settle sync} (sweeps) unresolved_retired
signal_failed covered | book{mode hooks_installed/6 booked_spans readers_noted give_backs
epoch_violations} | count{readers_noted reads_recorded spans_held skipped_large overflow
recorded_after_retire} probe=<pass|FAILED>`

A sample (from the formatter test, a VOID case): `verdict=VOID (reads_recorded 0 (readers_noted 0);
resolved_late 0 (NOT REACHED); retired_by_site.relay 0 (NOT REACHED))`.

Read the S4 group even when line 1 is UNANSWERABLE: S4 has no guard blindness. `probe=pass` is
the runtime self-probe on the release binary (an identity store through the real guard and handler
on a view of ours, and a write-watch bit); without it the verdict is NOT ADMITTED.

## Deviations from the design (named; smallest correct variant taken)

1. Generation field named `era` (the 2024 edition reserves `gen`).
2. Private keys: design says the journal's private reservations; no such registry exists in this
   tree. Used: low private runs, else a non-resetting `GetWriteWatch` of the page (a region that is
   not write-watched refuses it). Count arm only.
3. New blind cause `watch_other` for openings no caller names (arming failures, reopen, the
   backstop): the backstop errs to open and needs a name.
4. Armed marks use an epoch taken before the read-only change and refused if any open mark moved it
   since (stronger than the design's "after protect"); open marks always move the epoch.
5. `contract_count_open_mark_precedes_writable` checks the state at every change to writable
   (`before_writable`, test builds only) instead of per-path slow hooks. Driven: fault under the
   lock, fault opened alone, writing, title_memory_written, remap. NOT EXERCISED by the test (marks
   placed by inspection): open_unlocked (shares open_alone_finish), open_aliased_note (needs the
   alias-unlocked switch), an arming's disturbed reopen, reopen_if_opening.
6. `contract_count_s4_landing_write_on_held_page` is a unit test (role and raw store as the landing
   loop does them), not a relay-on child: the landing items need a title fence object. The loop's
   role scope and signal hook are in the census.
7. Relay-on child asserts relay and sync retirements; settle is reported, not asserted (the relay
   thread and a settle race for the second flight).
8. The sync Signal Err path is exercised by calling `signal_failed` (test-side injection); the hook
   on the Err arm (host.rs, the `Err(e)` of the sync loop) is by inspection.
9. Not built (outside this brief or not needed by A1-A3): S3 (hooked writer spans), sec 6 expiry,
   sec 7 C-build guard/gate, `contract_route_default_is_late_unsplit`, `contract_pb09_holdpages_is_leaf`
   as a separate test (the lock-rank counter covers the injector; HOLDPAGES takes no other lock by
   construction: keys before it, the book's lock never nested).
10. The identity-CAS probe ran as a unit test on the debug test build; the release binary probes
    itself at runtime (line 2 `probe=`). A release `cargo test` of the probe was not run.

## U_Lim (carried, not settled here)

Whether the ring book books on the road at this title build (line 2 will say); the would-fire rate
and blind share on the road; writers of ours missing from the census that write an open block;
title kernel writes on the road (S5 has no road injection); held_multi_view on the road (alias path
road-exercised only then); a view mapped by the runtime before it tells us (a write through it
before `title_memory_view` is not attributed to the new view).

## Run recipe (fold-in of MAX's measured facts; fixed before the run)

1. Environment: `MANGROVE_SETTINGS_FILE` MUST be defined (Play-mangrove.cmd reads my-settings.txt
   only then; tools/eye.py does not set it). Confirm in the run's env.txt that every switch below
   is present.
2. Log: the launcher's `VICTORY_LOG` is a whitelist at `warn`. The count's two lines use the target
   `victory_gpu::host`, already on it (the block-count lines share it). Add
   `victory_gpu::ringbook=info,victory_hle::ringhook=info` if the book's own install and frame lines
   are wanted (line 2 carries the book's state either way). New targets used by this change: only
   `victory_gpu::host`.
3. Place: `VICTORY_CONTROL=1` and teleport to the shop front (-2029.14, -5326.99, 5.98, heading 0)
   BEFORE any counter is read. A run in the menu gives false NOT REACHED verdicts (MAX: 11
   draws/frame at 590 fps in the menu against 5401 draws at 31.1 fps in world). Read the frame
   line's draws per frame first: in-world scale (thousands) or the run is not read.
4. Fixed before launch (record a WORKBOARD line first if changed): BLIND_MAX 0.20
   (`VICTORY_HOST_POOL_COUNT_BLIND_MAX`), RACED_MAX 0.01, no tenth above 0.25, E2 needs 400
   three-way injections, agreement = E1 inside E2's Wilson 95 % interval, INJECT_MS 20 on A2.
5. Missing-line gate at 60 s in world: line 1 present with held_part_ms > 0; line 2 with
   `probe=pass`, `book{mode=check hooks_installed=6/6 booked_spans>0}`, `reads_recorded>0`,
   `resolved{late>0}`, `retired_by_site{relay>0}`; else STOP-RUN, VOID (and if only the book is
   VOID, the next run is the fallback scope=refresh arm, labelled so).
6. Order: A1 (60 s warm-up in world, 10 min), A2 only after the independent diff review and MAX's
   read, A3. Read line 1 FIRST each time; then line 2; S4 is read even when line 2 is UNANSWERABLE.
7. Baseline to beat (MAX, road): the ring book's own epoch counter saw readers_noted 23890 against
   reuses 585028, about 4 % coverage, so its epoch_violations 0 is UNANSWERABLE. This count prints
   its own blind share beside every zero; a zero above 0.20 prints UNANSWERABLE, never clean.

## The count changes no protection and blocks no title thread; off is unchanged

- With the count on and the injector off, the count never asks for a protection change of title
  memory: its marks are recorded at the watch's own opening and arming sites, after or before the
  watch's own changes. The one protection change it makes is its self-probe on a pagefile view of
  its own (guarded by the real guard, unmapped after; one fault on our own thread, counted in
  faults_seen).
- No title thread waits on the count: a title write fault runs the count's hook in the handler
  (a views read lock, as the handler already takes for the store-beside path, and the table's leaf
  lock for a lookup; for a fault outside every view one non-resetting GetWriteWatch of a page), then
  the handler as before. That is added handler time on a faulting title thread, not a wait on any
  other thread's work. The table's lock is a leaf: nothing is taken under it.
- The injector (A2 only) does store into title memory (identity values) and its faults open blocks
  as any title write would (cost in the design's sec 3.5): it is why A2 waits for review.
- Off: every hook is behind `holdpages::on()` (one OnceLock read) or `Vec::new()`; no allocation,
  lock or kernel call is added to the off path. Behaviour is identical; machine code is not
  byte-identical (the added branches exist). The views registry's section eras are kept only when on.