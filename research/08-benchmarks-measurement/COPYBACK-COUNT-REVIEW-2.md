# COPYBACK-COUNT-REVIEW-2: independent review of round 2 (the P0/P1 fixes)

Review only: no edits, no commit, no game, no desktop. Cargo not run (reasoning below
rests on code reads plus the gate line the author quoted; the two P0 witnesses are shown
to enter the real path, not only `take`). Target: worktree `build-cbcount`, branch
`max/cbcount`, diff `eb03fef6e..79ec54a9a` (5 commits: c3f12e883, 2b003692b, 57ee7c950,
d48216208, 79ec54a9a). Read first: `COPYBACK-COUNT-REVIEW-1.md`, `COPYBACK-COUNT-1.md`
(Round 2 section), `COPYBACK-WHY-1.md`, the worktree files, `docs/anchors/LOCK_ORDER.md`,
`docs/contracts/{LD,MEM,CP,WT}.md`. Line numbers are the worktree's at `79ec54a9a`.

Labels: CODE = read in the worktree; MEASURED = a number in a cited run (the count run is
not run yet); DERIVED = arithmetic; GUESS = not established. Limitation classes per
CLAUDE.md: H_Lim / I_Lim / U_Lim. Nothing here is hardware-impossible; every finding is a
code or reporting defect.

## Verdict

**RUN WITH CHANGES.** The round-1 P0 (ON self-deadlock on `copied`) is genuinely fixed and
the fix is reached by the real refresh path, including the `wide_each` fanout. Both round-1
P1s are fixed (C2 try_read on the submit path; C1(a) exact per-page taken plus a real-path
positive control). OFF is byte-identical in output and decisions. I found no P0. One new
P1 (a vacuous-zero hole in the C3 armed-zero report) and several P2s, all local. Fix the
P1 (cheap), ideally the two P2 tagging/observation gaps, then run.

The P1 does not affect the C1/C2 figures that decide 2A/2B; it only makes the all-busy C3
case read as "no events". Because the count config is expected to show `declared > 0`
(alias guards fire: 39-42 MB measured in run 162631), the all-busy branch is unlikely on
this run, but the standard (CONDUCTOR vacuous-zero) says fix it, and its current test does
not actually cover it.

---

## Q1. Are the round-1 P0/P1 truly fixed; can any path block on `copied` or OWNED/JOURNAL while holding another lock?

**P0 (self-deadlock): fixed. CODE.**
`copy_stale` (shadow.rs:8296-8372) still holds `copied` across `take_all` (guard drops at
function end, after the last use at 8361). The fix does not touch `copied` from the hook:
- `copy_stale` snapshots the exact per-page last-copied askings under the guard and BEFORE
  `stale_runs` (shadow.rs:8322-8333, `set_taken`), so `stale_runs` setting `pages[p]=now`
  no longer makes (a) a vacuous zero.
- `cbcount_whole` reads that snapshot with `taken_for` (shadow.rs:8862) or, failing, takes
  `self.copied.try_lock()` (shadow.rs:8863). Neither blocks. A busy or absent read is
  no-observation (shadow.rs:8917), never `taken=0`.
- `clear_taken` runs after `take_all` returns (shadow.rs:8365-8367). `wide_each` returns
  only when every part is done (shadow.rs:8402-8410), so no worker outlives the snapshot.
- The snapshot is keyed by copy id in a leaf table (`TAKEN`, cbcount.rs:235-270), NOT a
  thread-local, so the `wide_each` workers find it (thread-locals are not inherited). This
  is the correct choice; the fanout test exercises it.

Reachability of the witness is real: the two tests drive `update()` (not `take`), so
`copy_stale` holds `copied` on the same thread (small, 64 KiB) and across `wide_each`
(large, 2 MiB). On `eb03fef6e` both would re-lock `copied` and hang; the note recorded the
15 s timeouts. The tests are on a worker thread with a bounded wait, so a regression fails
rather than hangs the suite. CODE.

**Snapshot keyed by copy id: safe against reuse. CODE.** `id` is "a number no other copy has
had" (shadow.rs:261-263), so a stale entry cannot be read by a different later copy. Two
residual P2s, neither a blocker:
- If `set_taken`'s `try_lock` fails (TAKEN busy), the current refresh has no snapshot; if a
  previous refresh of the same copy also failed `clear_taken`, an old entry could be read.
  Two consecutive leaf-lock misses are required; it can only mis-state taken, never hang.
- `TAKEN` is a `Mutex` with `try_lock` for readers. In a 2 MiB refresh the `wide_each`
  workers contend for it; a loser reads no-observation (reported), so it understates (a) /
  overstates the no-observation column in large fanout. See P2-3.

**Lock order: no cycle found, but a new ON-only edge exists. CODE.**
`cbcount_whole` now calls the blocking `watch::cbcount_writes` (shadow.rs:8853) while
`copy_stale` holds `copied`. `cbcount_writes` takes `OWNED.read` then `JOURNAL.read`
(watch.rs:2122-2129). So under the arm ON the order `copied -> OWNED/JOURNAL` exists. I
looked for the reverse edge (`JOURNAL.write` or `OWNED.write` held while acquiring a
Shadow's `copied`): the `journal_mut`/`OWNED.write` sections in watch.rs only mutate the
journal/owned set and never call into `shadow`; the only shadow references in watch.rs are
tests plus the leaf `low_l0_dma` (watch.rs:983). So there is no `JOURNAL -> copied` edge
today and no deadlock; the worst case is a short stall behind a journal writer. This is a
new ordering that is not in `docs/anchors/LOCK_ORDER.md` (it lists OWNED/JOURNAL as separate
primitives, line 497-498) and must be recorded, and watched if watch.rs ever grows a shadow
call (P2-2).

`cbcount_alias` uses only `try_read`/`try_lock` (BUFFERS/LOOSE, `copied`, `pending`,
`dirty`; `cbcount_writes_try`) and `GetDesc`, a plain descriptor query (shadow.rs:8944-9054).
It never blocks on our locks. The C2 submit path is clean (round-1 P1-1 fixed).

---

## Q2. Can the count arm perturb the measured behaviour; are busy rates reported so a mostly-busy count cannot read as zero?

**Locks taken (ON only):** a leaf `TAKEN.try_lock` per refresh (set/clear) and per part
(read); `copied.try_lock` fallback; a blocking `OWNED.read`/`JOURNAL.read` per whole send
(the C1 path, see P2-2); `BUFFERS`/`LOOSE`/`copied`/`pending`/`dirty` try-locks per
alias-guarded piece (C2); one `ALIAS_TABLE.try_lock` per guard (C3), per fetch/put/compare
and per retire. No lock is held by the arm across a title call. The one behaviour the arm
adds to the production path is an extra read of title memory (the C1b compare,
shadow.rs:8902), which is mapped (the refresh reads the same bytes just after) and is the
same call the refresh itself makes under `copied` (shadow.rs:8707), so it adds no new
fault class; its cost is printed and the arm's ms are not creditable. CODE / DERIVED.

**Allocations:** `set_taken` builds a `Vec` under `copied`; `cbcount_whole` builds
`taken`, `writes`, and a `SCRATCH` resize per whole send. All ON only; self-cost printed.

**Busy reporting:**
- C1(a): a busy `copied` or absent snapshot puts the whole range in `no-observation`, which
  the line prints (cbcount.rs:581). Good.
- C2: a busy table or untracked journal sets flag 8 (src-busy) and folds to "not
  authoritative / not eligible"; the line prints the ineligible breakdown and says
  "busy-dominated = INCONCLUSIVE" (cbcount.rs:584-585). Good. (Minor label: the "src-busy"
  column also absorbs "journal untracked", since both set flag 8, shadow.rs:8994/9031-9033;
  P2-5.)
- C3: busy populate is counted in `TABLE_BUSY` and printed in the normal line
  (cbcount.rs:590, 616). BUT the all-zero branch is wrong: `counted` (cbcount.rs:541-548)
  does not include `TABLE_BUSY`, and the armed-zero literal hardcodes "table-busy 0 MB:
  no events, observer armed" (cbcount.rs:550-555). So a frame in which every `note_alias`
  `try_lock` failed prints table-busy 0 and "no events". That is a busy count reading as a
  clean zero, exactly the vacuous-zero class. P1.

---

## Q3. Vacuous-zero rule: can each counter show a non-zero when the effect exists; a must-fail test per counter?

- **C1(a):** yes. `cbcount_c1_title_written_fires_through_update` (shadow.rs:13815-13860)
  makes a real title write inside a whole-sent range and asserts `a > 0` through `update()`.
  It fails if (a) stops firing (if the `write > taken` branch is removed, a=0). The
  ordering witness is genuine: if the snapshot were taken after `stale_runs`, the test
  would read a=0. Note: the (a)-branch mutation itself was not planted and run (unlike C3);
  the test is a structural must-fail but not a recorded mutant run (P2-6).
- **C1(b):** yes. The execution test asserts `b >= 4` on the real path; mutation A (drop the
  accumulation) caught it (round 1, restored).
- **C2:** positive control `c2_kind_match_and_authority` (cbcount.rs:772-790); mutation B
  (eligible = match only) caught it. The real path firing (`cbcount_alias` at the guard) is
  pinned, not unit-executed, and confirmed in the run. Acceptable for a count arm.
- **C3:** `c3_alias_split_late_and_retire`, `c3_late_landing_survives_the_frame_line` (the
  round-1 P2 plant, now with a failing witness: a per-frame `ALIAS_TABLE.clear()` in `line`
  turned it red), `c3_submit_wait_tagged_by_thread_and_reason`, and `note_fetch/put/compare`
  wiring pins. The read-side firing is confirmed in the run.
- **Gap:** `c3_zero_distinguishes_no_events_from_no_observer` (cbcount.rs:866-878) claims to
  cover the busy miss but does not: it calls `note_alias` on an unlocked table (a normal
  populate, DECLARED) and only asserts "declared 0.00 MB". It never forces `TABLE_BUSY` and
  never checks the armed-zero line. This is why the P1 above is not caught.

---

## Q4. OFF byte-identical

**Yes. CODE.** Every new statement is inside `if crate::cbcount::on()` or behind a hook
that returns at its first line off:
- `copy_stale` adds two `if crate::cbcount::on()` blocks (shadow.rs:8322, 8365); off they
  read a `OnceLock` and skip. No alloc, no lock.
- `cbcount_whole` returns at shadow.rs:8844 off; `cbcount_alias` at 8937; `line` returns
  `None` (cbcount.rs:500-502) so no line is emitted.
- `note_alias`/`retire`/`set_taken`/`clear_taken` all start with `on()` (cbcount.rs:239,
  249, 346, 417).
- `reason_scope` returns an inert guard touching no thread-local off (cbcount.rs:159-165).
No production statement changed order or short-circuit; the exe embeds `79ec54a9a` and the
count strings (checked in `cbcount-exe/victory.exe`, SHA256 9618...A58F, 15,582,208 B; the
same bytes in the worktree and both rig folders). The OFF arm of the recipe forbids the
count prefix and expects the COPY-TIME line, which is the right control.

---

## Q5. What log lines a run must show to be judged

ON (`cbcount`) arm, at the shop still:
1. `copy-back count (VICTORY_COPYBACK_COUNT=1):` every frame, target `victory_gpu::host`
   at info (host.rs:17086-17088). It must be the NON-zero form, not "ARMED, nothing
   counted": the shipping config sends whole on every write-watched refresh (219.8-227.7
   runs/frame, MEASURED run 162631), so a whole-window ARMED line is VOID (observer not
   firing), not a real zero.
2. In that line: the C1 reason split with `untagged` (expected 0; a nonzero is an
   attribution gap, see P2-4, not a silent zero), `(a) title-written` with its
   `no-observation` column, `(b) value-differs` percent and `avoidable (total-b)`, the C1b
   self-cost, the C2 kinds + layout-match + eligible + ineligible, the C3 fetch/put/compare
   + declared/table-busy/late, and the waits columns.
3. The memclass unified line (LINE[6]/LINE[7]) in the same window, to cross-check that the
   C1 reason total equals LINE[7].
4. `; copies split (COPY-TIME` (the prep-split line), to prove the refresh path was live.

OFF (`cbcount-off`) arm: the count prefix MUST NOT appear; the COPY-TIME line MUST appear
(and the memclass line for context). Same exe bytes, same settings minus the switch.

A run that shows only the ARMED line, or whose C1 total does not match LINE[7], or whose
`no-observation` column is a large share of the whole, does not answer 2A and must be
reported as such rather than read as a small (a).

---

## Findings

### P1-1. C3 armed-zero line hardcodes "table-busy 0 MB" and drops a real busy miss
cbcount.rs:541-548 (`counted` excludes `TABLE_BUSY`; `table_busy` was already `swap(0)`'d
at 535), cbcount.rs:549-556 (the literal "table-busy 0 MB: no events, observer armed").
A frame where every `note_alias` `try_lock` failed prints a clean "no events" zero. This
is the vacuous-zero class the CONDUCTOR rule forbids. Reachability on THIS run: low, because
the alias guard fires (declared > 0 is expected), but the rule is a standard and the test
that should cover it (cbcount.rs:866-878) does not. Fix: include `table_busy > 0` in
`counted`, and put the actual `table_busy` into the armed-zero branch (or drop the "0 MB").
Add a test that holds `ALIAS_TABLE` and drives `note_alias`, asserting the line reports the
busy miss and is not the "no events" line. Must-fail: the current line fails that test.

### P2-1. `alias_split` on a busy table returns (0,0) with no marker
cbcount.rs:366-376 (the `try_lock` failure returns `(0,0)`). A C3 fetch/put/compare whose
read could not take the table is indistinguishable from "not alias-guarded", so the C3
share can read low for observation reasons and the line does not say so. The populate side
has `TABLE_BUSY`; the read side has none. Fix: a `READ_BUSY` atomic, incremented on the
`Err` arm and printed beside `table-busy`.

### P2-2. New ON-only lock edge `copied -> OWNED/JOURNAL` not recorded; comment overstates
shadow.rs:8853 (`cbcount_writes` under `copied`), cbcount.rs 8860-8861 comment "The lock is
released before title memory is read (a fault there must not find it held)" is now
misleading: the local `try_lock` guard is released, but the outer `copy_stale` `copied`
guard is still held during the title read. Behaviourally this matches the production copy
(shadow.rs:8707 also reads title under `copied`), so no new hazard, but the comment is
false as written and the edge is absent from `docs/anchors/LOCK_ORDER.md`. No cycle found
(watch.rs's journal/owned writers never call shadow), so no deadlock. Fix: correct the
comment and record the order.

### P2-3. `TAKEN` `try_lock` contention under `wide_each` biases (a)
cbcount.rs:262-270 (`taken_for` `try_lock`), shadow.rs:8322 (snapshot under `copied`).
Concurrent workers reading `TAKEN` can lose the lock; the loser counts the whole part as
no-observation. Reported (no-observation column), so not a silent zero, but it understates
(a) on large fanout, the population 2A cares about. Fix (cheap): make `TAKEN` an `RwLock`
and use `read()` (a leaf read lock, safe: nothing holds it across another lock) so workers
share the snapshot, or clone the entry out once.

### P2-4. `resend_ahead` whole sends are untagged
shadow.rs:7604 (`taken.into_iter().map(|(a,e)| self.copy(a,e))`) calls `copy_now_one`
directly, not via `resend()`, so no `reason_scope(Reason::Resend)`. For a card copy with
`ub_left`, `cbcount_whole` counts these bytes under `untagged`. The line will show
`untagged > 0`, contradicting the design's "untagged MUST be 0" and the reason split's
attribution (the total still equals LINE[7], and (a)/(b) are unaffected, so this is
observable, not silent). Fix: wrap that map in `reason_scope(Reason::Resend)` (or a new
`Ahead` reason). Note for the run: if untagged appears, this is the cause, not a bypass.

### P2-5. "src-busy" also absorbs "journal untracked"
cbcount.rs:297 (`INELIGIBLE_NAMES[3] = "src-busy"`), shadow.rs:8994/9031-9033 (both a busy
journal and an untracked range set flag 8). Label only; the conservative direction is
correct. Fix: split into "untracked" and "src-busy" if the reading matters.

### P2-6. (a)-branch mutation not planted and run
The test is a structural witness, but the round-2 note records plant runs only for C3 (and
round 1 for A/B). Add the `write > taken` removal plant and its red run, like the others.

### P2-7. Bench recipe question string is corrupted
`tools/bench/recipes/s4-cbcount-79ec54a9a.json` question contains
`build-cbcount\target\release\u000bictory.exe` (a literal U+000B before "ictory"),
almost certainly a bad replace. Cosmetic (the question is text), but fix it so the record
reads correctly.

### Environmental (not a defect): RAM gate
`tools\bench\...preflight` refuses on free RAM 11.1 GB < 12 GB. That is the machine state,
not the re-pin. The run needs >= 12 GB free (the game takes ~13 GB more).

---

## What I tried to break and could not

- **P0 re-entry from another lock.** Traced every `copied` acquisition (shadow.rs:2381,
  6199, 7317, 7395, 7646, 7712, 7848, 8114, 8150, 9871, 9904) and every
  `journal_mut`/`OWNED.write` site (watch.rs:458, 514, 524, 557, 1186, 1262, 1273, 1309,
  1459, 1651, 1718, 1746, 1919, 1943, 4648, 14652). The journal/owned writers do not call
  shadow, so there is no `JOURNAL/OWNED -> copied` edge; no cycle. Could not break.
- **Snapshot range/index mismatch.** `set_taken` stores pages for absolute pages
  `from/PAGE..to.div_ceil(PAGE)` keyed by copy id; `taken_for` and the fallback rebuild the
  same indexing from the same base. A worker sub-range is inside `[from,to)`, so the index
  `p - s.from/PAGE` matches. Could not break (given `from >= start`, which `update` clamps).
- **Clear racing a worker.** `wide_each` joins before returning; `clear_taken` is after
  `take_all`. Could not break.
- **OFF output.** Every hook short-circuits on `on()`. Could not break.
- **C2 blocking.** `cbcount_writes_try` uses `try_read` on OWNED and JOURNAL (watch.rs:2138-
  2153) and the must-fail test holds the journal write on a worker with a bounded wait
  (watch.rs:8522). A regression to `journal()` hangs that thread and the test fails. Could
  not break.

## What I did not check

- No cargo, no game, no A/B, no commit; I did not run the tests. The gate line
  (`cbcount 11/0`, `unified_back 10/0`, `lock 179/0`, NO NEW FAILURES) is the author's,
  quoted in `COPYBACK-COUNT-1.md`; the exe/sha/embedding I verified directly.
- I did not prove `resend_ahead` fires with `ub_left` in the count config; P2-4 is stated
  as a reachable tagging gap, to confirm in the run's `untagged` column (reachability GUESS).
- I did not re-open the kit; contract classes are the checked paraphrases in
  `docs/contracts/` (LD-A1, LD-A11, LD-A16, LD-A23, MEM-A16, CP-A25). The count is
  read-only and changes no title byte, so it keeps no rule and breaks none; the mechanisms it
  gates carry their own ids in the design (LD-A23 for C2 layout, LD-A1 for lever 2, the
  unified_back LD-A11 caveat unchanged).
- I did not measure the fanout contention rate (P2-3) or the C3 read-busy rate (P2-1); both
  are reported in the run's columns once the markers exist.