# COPYBACK-COUNT-1: the coherence-traffic COUNT stage (built, count only, off byte-identical)

Worktree `build-cbcount` on `max/cbcount`, commit `eb03fef6e`, from `604a25b00` (max/texcam =
texgen2 + camfix). One commit, 5 source files, 1213 insertions, 0 deletions (pure gated
additions: the OFF path is byte-identical, no production line changed).
Spec: `COPYBACK-SRE-1.md` sec 3 as corrected by `COPYBACK-SRE-REFUTE-A.md` and
`COPYBACK-SRE-REFUTE-B.md` (their fixes override the design), plus the user's mid-task spec
additions (C1 two populations + value-diff compare, C2 authoritative-source eligibility, C3
per-thread wait tagging). Input `COPYBACK-WHY-1.md`. No game run, no push. Every cargo through
`tools\lock` (owner CBCOUNT), `CARGO_INCREMENTAL=0`.

Sources used (CLAUDE.md holy-grail): graphify-code (`explain take_now / copy_now_one /
others_hold`, callers confirmed in the worktree, the graph snapshot `docs/graph/src-current`
is behind 604a25b00 so every site was re-read in the worktree); the COPYBACK-SRE / WHY / refute
notes read directly + WORKBOARD tail + topic grep (COPYBACK-SRE, keep_stores, [#3838](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/3838), one-home);
the contracts `docs/contracts/` LD +
MEM + CP (kit 10.0.26100.9661, checked paraphrases). Exa NOT used: every question is our own
code/log/contract, which the graph + worktree + contracts answer; no driver/D3D12 behaviour was
guessed (the one D3D12 fact, `CopyBufferRegion` between card resources, is already in the fetch
path host.rs:10507). Kit NOT re-opened (checked paraphrases). Labels: CODE = read in the
worktree; MEASURED = run 162631 (VOID for timing); DERIVED = arithmetic; GUESS = not established.
Limitation classes I_Lim / U_Lim; nothing declared hardware-impossible.

## The switch

`VICTORY_COPYBACK_COUNT` (launch_var, default `0`, read once at launch). OFF = the old path byte
for byte: one `OnceLock` read per hook, no clock, no allocation, no atomic add, no kernel call,
no lock, no `GetWriteWatch`, no change to any guard decision, refresh source, send or landing.
ON = CPU overhead only. **The C1b value-diff compare reads title memory a second time; its
self-cost is printed and THIS ARM'S ms ARE NOT CREDITABLE** (a count arm, never a timing
reference; memory: compare correct work against correct work). "Byte-identical" is about output
BYTES and decisions, not time. New module `crates/victory-gpu/src/cbcount.rs`; registered
`mod cbcount;` in lib.rs.

## Counters, sites (file:line in build-cbcount), and what each reading decides

### C1 — whole sends to card copies with writes left, by reason + TWO populations

- Reason funnel: every whole send goes through `copy_now_one` (the `card_whole_over_left` site,
  shadow.rs:8669 orig) or `resend` (shadow.rs:8767 orig). The C1 hook `Shadow::cbcount_whole`
  (shadow.rs:8816) is called BEFORE the refresh overwrites the CPU mirror R3:
  - copy_now_one funnel: shadow.rs:8666 (`self.cbcount_whole(from, to)`), reason from a
    thread-local tag set at the four outer sites:
    - RefreshWhole = take_now's keep_stores=0 else branch, shadow.rs:8546.
    - UpdateFreeWhole = update_free's write-watch-could-not-answer whole, shadow.rs:8227.
    - LandingUnnoted = take_landed_in's un-noted runs, shadow.rs:8414.
    - Resend = resend, shadow.rs:8798-8800 (offsets converted to title addresses).
  - `Untagged` MUST read 0: a whole send with no caller tag is a coverage hole (a bypassing
    path), not "other". The reason split sums to memclass LINE[7] (bytes) / LINE[6] (runs);
    the count line prints the total beside the split so a bypass is visible.
- (a) title-WROTE since the last send: `watch::cbcount_writes` (watch.rs:2122, a read of the
  journal alone, no kernel/note/mutation) gives the per-page last-write asking; compared against
  the copy's per-page last-copied asking (`Shadow::copied`, snapshotted under its lock then
  released before reading title memory). A page whose write asking is newer than its last copy
  counts its bytes. **Source stated: the write-watch journal + the copy's `copied` state.**
- (a) no-observation column: a range the journal does not track (not owned/published/asked-ahead)
  is counted `no-observation`, NOT silently no-write (the vacuous-zero rule). A zero (a) with a
  high no-observation share is partly no-observation.
- (b) value-DIFFERS from the card copy's CPU-side content: title memory vs R3-before (the CPU
  mirror), byte runs via `changed_runs`, summed. **R3 is NOT purely "what the last send
  uploaded"** (review Q4 / P2-4, corrected in Round 2): the landing's `merge_piece` /
  `card_merge_relay` write the card's bytes back into R3 too, so after a landing R3 holds the
  card-current bytes. The compare is title-now vs (last send advanced by landings), the right
  baseline for a changed-dword send, and NOT blind to title writes (title writes go to R1 =
  title memory, never R3). Printed as KB, as a % of the whole-send total, and the complement
  `avoidable (total-b)` KB so the line reads directly as avoidable traffic. A same-value store
  counts in (a) not (b); an X->Y->X write counts in (a) not (b); a changed value counts in
  both. The compare's own us is printed (self-cost).
- **What decides 2A (reset-safe changed-dword send):**
  - KILLED: (b) close to the whole-send total (a changed-dword send would still send nearly
    everything, no prize), OR (a) close to the total with the landing's changed bytes far above
    0.2 MB (the baseline cannot be made current cheaply).
  - ALIVE: (b) ~0 and (a) ~0 with coverage high (the whole send is value-redundant).
  - This replaces the INVALID "title-changed runs 0.0 means ~nothing" claim (refute A/B P0-1:
    that zero is no-observation, the compare never runs under keep_stores=0). C1b now measures
    the real value-diff volume in the DEFAULT config.

### C2 — alias overlap kind + layout match + authoritative source

- Hook `Shadow::cbcount_alias` (shadow.rs:8887) at the alias guard site (shadow.rs:6809, inside
  `unified_pieces` when `unified_shared` fired). The guard's DECISION is unchanged (`others_hold`
  and `unified_shared` untouched); the hook re-reads the tables count-only (ON) to find the other
  holder. Every state read is `try_lock`/`try_read` so the count never blocks the submission.
- Kind: OtherCarded (`other.card.is_some()`) / OtherHost / Busy (no holder found now or a table
  was busy = the `None`-equivalent the guard folds into "shared", refute A P2-1 preserved).
- Layout match = REPRESENTATION compatibility for a raw card-to-card `CopyBufferRegion`: both
  carded AND both `D3D12_RESOURCE_DIMENSION_BUFFER` (linear). A tiled/swizzled texture is not
  (refute A P1-3, LD-A23). **Layout match is NOT sync safety.**
- Authoritative source (THIS copy, whose card side holds the writes left): no newer title write
  (journal vs `copied`, flag 1), no in-flight GPU write it lacks (`pending`, title addresses,
  flag 2), no unsent CPU dirty (`card.dirty`, offsets, flag 4); a busy try_lock or untracked
  journal = flag 8 (no observation). **eligible = layout match AND authoritative.** The
  ineligible reasons are printed separately so the reader sees WHY.
  - HONESTY: authority is sampled at the alias-guard DECLARATION (submit, when the overlap is
    observed), a proxy for refresh-time authority. The in-flight flag (2) often holds there
    because the writes were just declared and land later. So a low `eligible` driven by
    in-flight is NOT a kill (read the breakdown); a refresh-time re-sample is a behaviour-stage
    concern. A low eligible driven by layout-mismatch or host/busy IS a kill.
- **What decides 2B/B1 (card-to-card):**
  - KILLED: layout-match ~0 among carded overlaps (tiled-vs-buffer, LD-A23), or host/busy
    dominates (B2 one-holder needed, parked behind the section-holder substrate), or eligible ~0
    with the ineligible breakdown NOT dominated by in-flight.
  - A busy-dominated reading is INCONCLUSIVE, not a vote for either design (refute B C2).
  - B1 already exists as `VICTORY_REFRESH_FROM_WRITERS` (off by default, ON in run 162631,
    refute B P0-2); this count gates extending THAT path, not building a second one. The count
    run must hold REFRESH_FROM_WRITERS at a known value and report it.

### C3 — alias-guarded fetch / put / compare + per-thread waits, retired at copy_back_done

- Side table in cbcount (`ALIAS_TABLE`, a LEAF Mutex, `try_lock` at populate): populated at the
  guard site `note_alias(self.id, a, b, prepared())` (shadow.rs:6810), keyed by copy id, each
  entry tagged with the declaring submission. Read at:
  - fetch + put: host.rs:10693/10695 (beside the blockcount fetch row), alias bytes = the UNION
    of intersections per piece (`alias_split`), so a joined piece only partly overlapping an
    alias range is counted in part, not whole (refute B P2). The relay fetch wait `us` and merge
    time are apportioned to the alias share by bytes (DERIVED).
  - compare: host.rs:10378 (the card-side compare, CARD_STATS[2] population), alias pieces/bytes.
- **Retired per flight at `copy_back_done`** (host.rs:10783, `retire(flight.number)`), NOT per
  frame, so a piece declared submission N and fetched late (N+1 preparing) is still attributed
  (refute A P1-5). The late share is printed (`late` MB) so a zero is interpretable.
- Per-THREAD wait tagging (user spec addition):
  - relay/helpers: the alias-guarded fetch wait + merge time (apportioned), host.rs:10693.
  - submitting: the settle wait for a coherence reason (`relay_wait`, host.rs:7179,
    `note_submit_wait(why, us)`, WHY_READ=6 / WHY_STALE=5) = the serialization point on the
    submission critical path. **Honest limitation: this is the TOTAL wait for that reason, not
    alias-specific** (the range is not known at the wait site without diagnostics, which a plain
    release build does not carry). It answers "does coherence create a submission-critical-path
    serialization point at all, and how big"; the alias-specific share is the relay bucket.
- Vacuous-zero controls: `declared` MB (the population the table holds) and `table-busy` MB (a
  populate that could not record) are printed; a zero attribution with a busy miss is
  no-observation. An armed frame with no events prints "ARMED, nothing counted ... observer
  armed", never a bare zero.
- **What decides lever 2's REAL prize:** if alias-guarded fetch/put/wait ~0 with declared > 0
  and table-busy ~0, lever 2 is declaration-only (no real prize), deprioritized below lever 1.
  The submitting settle column shows whether the prize is frame-critical or thread-summed.

### C4 — NOT in this stage (deferred)

The cpu-only reader probe (`probe/class.rs`) perturbs page protection (a title host call from
armed memory can fail for a second) and is structurally blind for much of the cpu-only population
(physical views / guarded blocks / non-RW pages excluded; refute A P1-6, refute B C4). It is NOT
a byte-identical counter and must run as its OWN perturbing arm, never stacked with C1-C3, with
the excluded share reported and an armed cpu-only positive control before any zero counts. Left
for a separate stage; the count line says "C4 cpu-only probe NOT in this stage (perturbing, own
arm)".

## Tests and must-fail evidence

In `cbcount.rs` (serialized by `TEST_LOCK`) and `shadow.rs`:
- `off_is_silent_and_on_prints_the_prefix`: OFF prints nothing (byte-identical output); ON prints
  the greppable prefix `copy-back count (VICTORY_COPYBACK_COUNT=1):` and "NOT creditable".
- `c1_title_written_and_value_diff_populations` (POSITIVE/NEGATIVE controls): a changed value
  counts in (a) AND (b); a same-value store counts in (a) NOT (b); an untouched, untracked range
  counts in neither and lands in no-observation. Asserts (b) = 33.3% of whole, avoidable = 8 KB.
- `c1_reasons_sum_to_total_and_untagged_is_visible`: the four reasons + an untagged whole send;
  the split sums to the total and `untagged` shows (a coverage hole is visible, never absorbed).
- `reason_guard_restores_and_off_touches_nothing`: the tag nests/restores; OFF touches no
  thread-local.
- `c2_kind_match_and_authority`: carded eligible / carded match-but-not-authoritative / carded
  layout-mismatch / host / busy; eligible = match AND authoritative; newer-title printed.
- `c3_alias_split_late_and_retire` (POSITIVE control + LATE landing): an alias-guarded piece
  appears in the split; a partial overlap counts only the intersection; a LATE landing (declared
  N, fetched N+1) is still attributed and counted late; retire at copy_back_done removes it so a
  later fetch is NOT alias-guarded (per-flight, not per-frame).
- `c3_zero_distinguishes_no_events_from_no_observer`: armed-zero line vs a busy miss.
- `c3_submit_wait_tagged_by_thread_and_reason`: WHY_READ/WHY_STALE recorded, WHY_SYNC not.
- `must_fail_a_dropped_counter_reads_zero`: a bypassed C1 hook reads armed-zero; firing it makes
  the figure non-zero (the mutation witness).
- `the_production_hooks_are_wired` (reachability PINS, include_str! of shadow.rs/host.rs, the
  texgen/refreshclass site-pin pattern): asserts each hook is present at its real site (C1 funnel
  + resend + 4 reason tags, C2 guard hook + C3 populate, C3 fetch/put/compare/retire/submit/line).
  A removed hook = a vacuous counter, caught here. C2's GetDesc and C3's relay fetch need a live
  device/relay, so they are pinned + logic-tested and their firing confirmed in the count RUN.
- `shadow::cbcount_c1_fires_on_the_whole_refresh_path_under_keep_stores_0` (reachability
  EXECUTION): under the shipping default (unified_back=1, keep_stores=0) drives the real
  `take -> take_now else -> copy_as -> copy_now_one` funnel on a carded copy with writes left and
  asserts C1 fired with reason RefreshWhole and PAGE bytes; then changes a title dword and asserts
  (b) >= 4 (the value-diff compare fires on the real path). MUST FAIL if the hook, the reason tag,
  or the (b) compare is removed.

Must-fail mutations to run before the count run (each restores after): drop the copy_now_one C1
hook -> the execution test + the pin fail; drop the (b) compare -> the execution test's `b >= 4`
fails; change `eligible = match && authoritative` to `match` only -> `c2_kind_match_and_authority`
fails (the not-authoritative carded overlap would count eligible); clear the C3 table per frame
instead of per flight -> `c3_alias_split_late_and_retire`'s late attribution fails; remove a
reason tag -> `c1_reasons_sum_to_total` shows untagged.

## Reachability under the shipping default

The shipping config is unified_back=1, keep_stores=0, wc_pieces=2, alias=1, relay on (default 2).
C1's funnel executes there (MEASURED 219.8-227.7 whole runs/frame in run 162631; the execution
test drives it). C2's guard fires there (MEASURED 39-42 MB alias). C3's relay fetch/put/compare
and copy_back_done retire are the relay path (default). MAP_DECOUPLE=3 / GUARD_OUTSIDE=1 affect
the watch/journal asking path, not the whole-send funnel or the alias guard; C1's (a) reads the
journal those switches populate, and the no-observation column reports when a range is untracked.
The plain release build does NOT carry `diagnostics`, so the submitting-thread wait is taken from
the non-diagnostics `relay_wait` counters (total for the reason), not the diagnostics `blamed`.

## What was NOT checked / not done

- No game run, no A/B, no ms prize banked. Every ms is a count or a DERIVED apportionment; the
  count run gives real bytes/waits, and only a matched-draws A/B with the picture gate gives
  frame ms. The count arm's own ms are NOT creditable (C1b compare).
- C2's GetDesc and C3's relay fetch/put/compare are pinned + logic-tested, not executed in a unit
  test (they need a live device/relay); their real firing is confirmed in the count RUN.
- The non-relay settle/card_back path (host.rs:10911 compare, 11050 put) is NOT hooked; the
  shipping default is relay, so the relay path is the real one. If a count run turns relay off,
  C3 would read armed-zero (the line says so) — hold relay at its default for the count run.
- C3's submitting wait is the TOTAL for the coherence reason, not alias-specific (labelled).
- C4 deferred (perturbing, own arm).
- The count run must be at the shop front (-2029.14,-5326.99,5.98,0) noon 256 lists data-9376
  (memory: measurement-spot), camera held, recorder on, GAME-LOCK, stop when answered, PLUS one
  character scene (the alias/#3838 population is character-dependent, refute B sec 4). Hold
  REFRESH_FROM_WRITERS at a known value and report it. Independent review of the diff, then MAX
  reads the diff, before the count run.

## Build / exe

Release exe (same recipe as texcam, `cargo build --release -p victory` through the lock, owner
CBCOUNT, CARGO_INCREMENTAL=0, finished 17:40, rebuilt after the `changed_runs` (offset,length)
fix below):
`W\cbcount-exe\victory.exe`, 15,575,552 B, SHA256
`DC45BDAC1415530FCEBF496D855C6A00C0B92850A316946E76CE4F267A399F5B`.
Strings checked inside the shipping binary: `VICTORY_COPYBACK_COUNT`, the line prefix
`copy-back count (VICTORY_COPYBACK_COUNT=1):`, and `THIS ARM'S ms ARE NOT CREDITABLE` (the count
arm is in the release exe, not only cfg(test)). Make a fresh byte copy for a run.

## The gate (check.py, quoted, run FOREGROUND on the committed tree)

```
- 17:47 CHECK build-cbcount eb03fef6e vs base 604a25b00: hostpoolcount 37/0; injector_admission 8/0; unified_back 7/0; keep_left 0/0 (NO TESTS RAN); shadow 156/0; replan 23/0; lock 178/0; ladder 13/0; cbcount 10/0; foxcopyup 4/0; cpuonly_count 0/0 (NO TESTS RAN); heap_probe 0/0 (NO TESTS RAN); blockcount 63/0; readcensus 14/0; refreshclass 82/0; coz 15/0; NO NEW FAILURES; log check-logs\20261203-174228-build-cbcount.log
```

cbcount 10/0 (the 9 counter/control tests + the production-hook site pin); unified_back 7/0
(includes the C1 real-path execution test and the reset canary); blockcount 63/0 (the count
infrastructure this stage sits beside is unchanged). A `cbcount` group was added to
`tools/check-groups.json` (filter `cbcount::`, single-threaded, path cbcount.rs) so the new
tests run; the C1 execution test runs under unified_back. keep_left/cpuonly_count/heap_probe
ran no tests (NO TESTS RAN = no observation, not a pass, per the vacuous-zero rule).

## Must-fail evidence (RUN, planted then restored)

Two mutations planted together, run via `check.py --groups cbcount,unified_back --no-base`
(17:38), both CAUGHT, then restored (the restored source is the 17:37 NO NEW FAILURES state):
- Mutation A: drop the C1b value-diff accumulation in `cbcount_whole` (`value_diff += 0`) ->
  `shadow::unified_back_tests::cbcount_c1_fires_on_the_whole_refresh_path_under_keep_stores_0`
  FAILED (its `b >= 4` positive control). Proves the (b) compare executes on the real path.
- Mutation B: drop the authoritative gate in `count_alias` (eligible = match only) ->
  `cbcount::tests::c2_kind_match_and_authority` FAILED (eligible read 3 MB not 1 MB). Proves
  eligible = match AND authoritative, not match alone.
```
- 17:38 CHECK ... cbcount 9/1 NEW: cbcount::tests::c2_kind_match_and_authority; unified_back 6/1 NEW: shadow::unified_back_tests::cbcount_c1_fires_on_the_whole_refresh_path_under_keep_stores_0; 2 NEW FAILURE(S)
```

## Fix made during the build (the first gate caught it)

The first check.py run (17:32) flagged the C1 execution test: `cbcount_whole` summed
`changed_runs` as `(b - a)`, but `changed_runs` yields `(offset, LENGTH)` (shadow.rs:4452,
`runs.push((first, i - first))`; callers use `for (at, n)`), so `b - a` underflowed
("attempt to subtract with overflow"). Fixed to sum the lengths (`for (_at, len) ... value_diff
+= len`). The cbcount unit tests passed either way (they call `count_whole` directly); only the
real-path execution test exercises `changed_runs`, which is exactly why the reachability
execution test (not only the site pin) is required. The release exe was rebuilt after the fix.

## Round 2 (COPYBACK-COUNT-REVIEW-1 fixes, build-cbcount max/cbcount, from eb03fef6e)

The independent review's verdict was DO NOT RUN AS BUILT (one P0, two P1, missing plants, a
label fix). All are fixed, one commit each, OFF still byte-identical (every new statement is
inside `if crate::cbcount::on()` or a hook that returns at its first line off; no production
statement changed order or short-circuit). Final commit **79ec54a9a**, tree clean.

- **P0 self-deadlock (c3f12e883).** `cbcount_whole` took `self.copied.lock()` (blocking) on a
  path where `update -> update_around -> update_free -> copy_stale` already holds `copied`
  across `take_all` (small runs same-thread, large runs via `wide_each` workers). Fix:
  `copy_stale` snapshots the exact per-page last-copied askings into `crate::cbcount` WHILE it
  holds the guard and BEFORE `stale_runs` notes the pages taken (`stale_runs` sets
  `pages[p] = now`, so reading `copied` afterwards made (a) a vacuous zero). The snapshot is
  keyed by copy id in a LEAF `try_lock` table (`TAKEN`), NOT a thread-local, so the `wide_each`
  workers (which do not inherit the parent's thread-locals) find it; `cbcount_whole` reads it
  or falls back to `try_lock` (the `resend` / update-free callers do not hold `copied`), and a
  busy or absent read is counted no-observation, never taken=0 and never blocking. Cleared
  when the refresh finishes. Two EXECUTION tests drive the REAL `update()` path
  (`cbcount_c1_update_path_small_no_deadlock`, 64 KiB; `..._large_fanout_no_deadlock`, 2 MiB
  through `wide_each`), each on a worker thread with a 15 s bounded wait. **Both TIMED OUT on
  eb03fef6e** ("update() deadlocked ... Timeout", 15.01 s / 15.02 s) and pass now. Reachability
  pins for the set/read/clear sites added to `the_production_hooks_are_wired`.
- **P1 C2 blocking submit-path read (2b003692b).** `cbcount_alias` called
  `watch::cbcount_writes` (blocking `OWNED.read` / `JOURNAL.read`) on the submission critical
  path. Added `watch::cbcount_writes_try` (`try_read` on OWNED and JOURNAL, `covered=false` =
  no-observation on WouldBlock) and used it from `cbcount_alias`; the C1 refresh path keeps the
  blocking read (off the submit critical path). Must-fail
  `watch::tests::cbcount_writes_try_does_not_block_on_a_held_journal` holds the journal write
  and drives the try variant on a worker thread with a bounded wait (lock 179/0, was 178).
- **P1 C1(a) under-count (57ee7c950).** The per-page taken used
  `pages[p].max(copied.ranged(from,to))`; `ranged` is the asking of a whole-taken range
  CONTAINING the page, newer than the page's own last copy, over-stating "last copied" so
  `write > taken` fails more often and (a) is under-counted (review P2-1). Now `pages[p]` alone
  (the exact per-page last-copied asking) in the snapshot, the `try_lock` fallback and the C2
  authority check. Real-path POSITIVE CONTROL
  `cbcount_c1_title_written_fires_through_update`: a known title write inside a whole-sent
  range counts as title-written (a) through `update()` (and the changed value in (b)),
  no-observation 0 for the tracked, observed range (unified_back 10/0, was 7).
- **C3 per-frame-clear plant (d48216208).** The note listed "clear the table per frame instead
  of per flight" but `c3_alias_split_late_and_retire` asserts its late attribution BEFORE
  `line()`, so it could not catch a per-frame clear. Added
  `c3_late_landing_survives_the_frame_line`: declare at N, print the frame line, fetch late
  (N+1 preparing, flight N not retired), assert the attribution survives. **Plant RUN:** a
  per-frame `ALIAS_TABLE.clear()` in `line()` -> cbcount 10/1 NEW:
  `c3_late_landing_survives_the_frame_line` (the old retire test still passed), then RESTORED.
- **Label C1(b) (79ec54a9a).** R3 is the card copy's CPU-side content (the last send advanced
  by landings, which also write R3 via `merge_piece` / `card_merge_relay`), NOT purely "what
  was last sent" (review Q4). The line now prints "(b) value-differs ... (title bytes vs the
  card copy's CPU-side content R3, which landings also write)"; module/hook docs and this note
  corrected. The compare is not blind to title writes (they go to R1, never R3). No behaviour
  change.

### Round 2 gate (check.py, quoted)

```
- 18:12 CHECK build-cbcount d48216208+dirty vs base 604a25b00: hostpoolcount 37/0; injector_admission 8/0; unified_back 10/0; keep_left 0/0 (NO TESTS RAN); shadow 156/0; replan 23/0; lock 179/0; ladder 13/0; cbcount 11/0; foxcopyup 4/0; cpuonly_count 0/0 (NO TESTS RAN); heap_probe 0/0 (NO TESTS RAN); blockcount 63/0; readcensus 14/0; refreshclass 82/0; coz 15/0; NO NEW FAILURES; log check-logs\20261203-180755-build-cbcount.log
```

(The gate ran on d48216208+dirty = the Label edit, committed next as 79ec54a9a; same source.
cbcount 11/0 = the 10 prior + the C3 frame-line witness; unified_back 10/0 = 7 + 2 P0 update()
tests + the C1(a) positive control; lock 179/0 = 178 + the C2 try_read witness.)

### Round 2 exe / bench re-pin

Release rebuilt AFTER the last commit from the clean tree (`cargo build --release -p victory`
through `tools\lock`, owner CBFIX, CARGO_INCREMENTAL=0, finished 18:14, 1m00s), so build.rs
stamps the final commit: the exe embeds **79ec54a9amax/cbcount** (the old 604a25b00max/cbcount
label is gone). `W\cbcount-exe\victory.exe`, **15,582,208 B**, SHA256
**9618DB57DE5C879A19CBD467567019E9FF4A4CA688F9B155A0D2AB3D1914A58F**. COPIED (not moved):
`build-cbcount\target\release\victory.exe` is left in place (the bench preflight requires it)
and fresh byte copies replaced `play-coolfox\victory.exe` in `rel045-dev2-check\cause-cbcount`
and `cause-cbcount-off`; all four hashes verified equal. `target\debug` deleted (C: 26 GB free).

Bench re-pinned: `tools\bench\recipes\s4-cbcount-eb03fef6e.json` ->
`s4-cbcount-79ec54a9a.json` (original kept as `.bak`), name + both arms' `commit` = 79ec54a9a
and `exe_sha256` = the new hash, question's KNOWN BLOCKER replaced with the resolved note.
`bench.py preflight ... --arm cbcount` (launches nothing): **check_exe PASSES** (commit-embedding
+ SHA256 + worktree-release, verified directly), and the only refusal is the machine RAM gate:

```
REFUSE: machine: free RAM 11.1 GB < 12 GB before launch (the game takes ~13 GB more; less = pressure mode and load stalls)
preflight REFUSED
```

That is a machine-state threshold (11.1 GB free, no builders running), not a defect in the
re-pin; the count run itself needs >= 12 GB free. The arm's ms are still NOT creditable (C1b
compare). NEXT: MAX reads the round-2 diff, then the count run at the shop front + one character
scene when RAM allows, hold REFRESH_FROM_WRITERS at a known value, recorder on, GAME-LOCK, stop
when answered.
