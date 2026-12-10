# PROT-FIX-4 (Opus 5.5, difficult implementation; no game launched)

2026-12-06. Worktree `W\build-prot-fix`, branch `max/prot-fix` from local `integration` 5806fb068, then merged with
current `integration` b544d6a05 (clean merge). Handed to the merge train (`tools\merge_train.py add`, 09:57):
`max/prot-fix` @ **b09d625d1**. Per the hand-back rule (RESTART-0830-COMMON, "HAND-BACK = MERGE TRAIN") no full
check.py and no release exe from me; MAX's train builds, checks and makes the exe.

Labels: MEASURED (run log / test run), CODE (worktree file), GUESS.

## Commits
| commit | items | tests (each must fail on the old code) |
|---|---|---|
| df069d61e | 1 (P1-1 line) + 2 (P1-2 file reads vs leases) | `prot::tests::the_arbiter_line_prints_at_level_one_and_up_without_the_section_line`, `prot::tests::a_lease_hold_is_refused_under_a_kernel_write`, `shadow::arch1_lease::tests::a_file_read_into_a_leased_page_waits_for_the_lease_and_lands` (real ReadFile, levels 0 and 2 = TEST-PLAN-LD-GX item 8, synchronous half), `..::a_lease_is_not_taken_on_a_page_a_file_read_is_writing` |
| e75b17453 | 3 (ARCH1-HOT-REVIEW-1 P1-1/2/3) | `hot_the_admission_decision_refuses_a_marked_run`, `hot_a_kernel_write_that_wakes_an_idle_page_marks_it`, `hot_marks_no_gate_look_matched_are_counted_when_pruned` |
| 63740e80f | 4 (false "unclaimed read-only") | `a_lease_released_while_the_handler_looks_is_given_back_not_unclaimed` |
| b09d625d1 | merge of integration b544d6a05 | - |

Items 1 and 2 share one commit: the P1-2 counters live on the P1-1 line (one place), so the two cannot be built apart.

## Test results (MEASURED, through the lock; targeted tests, NOT check.py)
- Merged tip b09d625d1: `cargo test -p victory-gpu --lib -- prot:: shadow::arch1_lease --test-threads=1`:
  **90 passed, 0 failed** (`logs\protfix4-test2.log`). `cargo check -p victory-hle` (files.rs, dstorage.rs): OK
  (`logs\protfix4-hlecheck.log`). The group's third filter (`watch::tests::other_memory_at_a_guarded_address`) was not run.
- Mutations, one build, all applied together (`logs\protfix4-mut1.log`): **9 of 9 targeted tests FAIL with their own
  MUST FAIL message**, 81 others pass. M1 line absent without the section line; M2 `host_write` removed from
  `kernel_writing` -> ReadFile error 998 (ERROR_NOACCESS) at level 0; M3 `lease_pinned` disabled -> lease hold taken
  under a kernel write (also trips the reworked P1-D test's new assertion); M5 hot look removed from the admission
  gate; M6 `Src::Kernel` mark removed from `wake_locked`; M7 `looked` never set; M8 the old three looks with the
  release injected between them -> "the store's own idle page is not given back". Tree restored with `git checkout`.
- NOT run: M4 (the kernel-write check removed from `cpu_upload_gate` alone; the test asserts that gate's return first,
  CODE, not measured).
- One older test changed: `a_lease_released_during_a_kernel_write_does_not_leave_the_page_idle` took its lease INSIDE
  the kernel write, which P1-2 now forbids (the hold is refused). It now takes the lease before the write and releases
  it during it (the order `host_write` releases in) and asserts the refusal; its P1-D must-fail is unchanged.

## Item 1 (PROT-LAZY-REVIEW-3 P1-1): the arbiter line
- CODE: `prot::line(section_line)` (prot.rs), printed from the host's frame lines (host.rs, just before
  `arch1_section::say`, target `victory_gpu::host`, which every profile's `VICTORY_LOG` keeps) about once a second
  when `VICTORY_PROT_LAZY >= 1`, or when the read lease is on:
  `PROT LAZY per second (VICTORY_PROT_LAZY=N): exercised|NOT EXERCISED (...); file_reads_failed[readfile_noaccess,dstorage_retry]=[a, b] section_runs_to_cpu_under_kernel_write=n lease_holds_refused_under_kernel_write=n prot_cost[...] prot_lazy[level=N ...]`.
- NOT EXERCISED = no arbiter lock take and no kernel pin since the last line (absence of observation, never a pass).
- When the ARCH1 SECTION line is on it carries `prot_cost` as before; this line then says `prot_cost: on the ARCH1
  SECTION line` (no double swap). Level 0 with the lease off: no line (today's log exactly).
- **For MAX, `tools\make_profiles.py` (described, not made):**
  1. Add to `ACT` (all three profiles, they all set PROT_LAZY=3):
     `('prot_lazy_line', r'PROT LAZY per second \(VICTORY_PROT_LAZY=3\): exercised;.*?prot_cost\[takes=' + F, 1, 30, 'both', 'rfa', 'the arbiter line prints and the arbiter is taken (PROT-FIX-4)', '-')`
     The fields to read (not gate on): `guard_vq_skipped[hold,drop]`, `probed`, `probe_miss`, `kernel_pins`,
     `idle_not_ro`, `give_back_not_ro`, `file_reads_failed`.
  2. Remove `PROT_LAZY` from the NO_COUNTER row at make_profiles.py:146 (keep STRIPES / FORGET_BATCH there unless
     their fields are read off `prot_cost` / `vp_by[forget]`, which the line now carries too).
  3. The pattern exists only in exes with df069d61e (train exe); older exes would fail the activation.

## Item 2 (PROT-LAZY-REVIEW-3 P1-2, WT-A20): file reads into leased pages
- CODE, the order in `watch::kernel_writing`: (1) `prot::kernel_pin` registers the pin (also at level 0 when the lease
  is on; before, level 0 registered nothing); (2) `arch1_lease::host_write(at, len)` waits for (bounded, as a store)
  and releases every lease holding a page of it; (3) the guards' opening and the kernel's write.
  The review said host_write "before kernel_pin"; I put it AFTER, on purpose: a lease hold taken after (1) sees the pin
  under its page's lock (`prot::lease_pinned` in `hold` and `hold_lazy`) and is refused, and the leases released in (2)
  are given back, not left idle (stage B). With host_write first, a lease taken between (2) and (1) would re-protect
  the page under the write.
- Refused hold: the holds that call made go again; the lease is not established (broken, counted
  `lease_holds_refused_under_kernel_write`). That is the backstop for a lease that raced past admission.
- Admission first: `arch1_section::cpu_upload_gate` (the admission's gates in one place: UMAPOS, HOT, kernel write)
  sends a run over a page under a file read to the CPU upload (`section_runs_to_cpu_under_kernel_write`). Cost, not a
  hazard. The gate looks at the shadow's own view address only; another view of the same physical page is caught by
  the backstop.
- Counted on the line (every one, not only the warn's powers of two): `ReadFile: the title's buffer could not be
  written` (files.rs) and `dstorage: a read of the file failed` (dstorage.rs) -> `file_reads_failed[..]`.
- Contracts: WT-A20 kept (the kernel's write meets no read-only of ours). CP-A25 kept: a refused run takes the CPU
  path, whose refresh ran this frame. LD/MEM unchanged.
- Off: `VICTORY_ARCH1_LEASE` unset -> no pin at level 0, `host_write` returns on its first load, the gate's kernel
  check is one load. At level >= 1 with the lease off pins existed already; the only change is the refusal of lease
  holds, and with the lease off there are none.
- Left (labelled):
  - fread's length is size x count, saturated: its pin can cover the whole address space while it runs, so every
    section run is sent to the CPU upload and every lease is waited for during an fread. Cost only, I_Lim (a pin of the
    file's remaining length would be exact; not built). Not measured.
  - Overlapped ReadFile at level 0 / 3: the pin goes with the call's return (only stage B keeps it, R3), so a lease
    taken while the read is still in flight can re-protect the page. Pre-existing class (README row 26), I_Lim:
    `keep_pin_until_done` at every level with the lease on would close it. Not built.
  - DirectStorage by physical page (xmem.rs notice after the bytes): not a VA write, untouched (ARCH-1 territory).

## Item 3 (ARCH1-HOT-REVIEW-1)
- P1-1: `redo=0` is gone; the HOT line says `redo: not counted (by construction the faulting store re-executes once
  after the handler)`.
- P1-2: the two tests above, both with a mutation that fails (M5, M6). The admission test goes through
  `cpu_upload_gate`, which `admit` calls; deleting that call from `admit` itself is still not caught by a unit test
  (needs a device; I_Lim).
- P1-3: each hot entry records whether a gate look fell on it (`refused` marks the entries in its range); `prune`
  counts the entries that go with no look. Line: `marks pruned=N of them never under a gate look=M`. A high M/N in a
  run = the title writes through views the section runs are not read through (the alias miss), so the gate cannot
  learn those pages.
- What keying by (section handle, page offset) would take (not built):
  1. In `mark` / `mark_pages`, translate the faulting VA to (handle, offset) with `inplace::cover(at, 1)`
     (`Cover::Run(handle, offset)`), under the view table's read lock. That lock is taken inside the vectored handler
     (`repair_in` runs under a stripe lock): check the order against `REMAPPING` / the identity lock first.
  2. Key `HOT` by `(handle, offset / PAGE)`; in `refused`, translate the run once (admit already resolves
     `section_source` right after the gate: move the gate after it and pass the (handle, offset) it found).
  3. Forget a section's marks in `section_gone`.
  4. Test: a store through view A marks, a run read through view B of the same page is refused (must fail with VA keys).
  Cost: one cover lookup per mark (marks are per fault, few) and none per look if the gate moves after resolve.

## Item 4: the 17 "unclaimed read-only" ERRORs of run 20261206-090627 (DIAGNOSE)
**Verdict: a race in the lease handler's looks after its wait. The page was our own idle read-only (stage B), left
by a lease another thread was retiring at that moment. It was not a record/protection mismatch and not a path outside
the arbiter. The store was not lost: the write watch's last look gave the page back and the store retried. It was a
defect (a false ERROR on the stop list, and a needless pass to the watch). Fixed in 63740e80f.**

Evidence:
- MEASURED (log): all 17 ERRORs are `kind=262144` = MEM_MAPPED (section views), `state=4096` = MEM_COMMIT,
  `cover_run=true`. 15 say `holds=no hold`, 2 say `guard(7753)`. 10 say `protect=2` (PAGE_READONLY) and **7 say
  `protect=4` (PAGE_READWRITE)**: the page had already been given back between the handler's
  `is_readonly_commit` and the line's own query, microseconds apart.
- MEASURED: the TRACE lines on the same path (`holds gone, still read-only`) all have `lease_at_entry=true
  lease_now=false`. 79 of 81 have `ro_now=false`: the page was writable by the time they were logged. Same-microsecond
  faults on neighbouring addresses from different threads (e.g. 07:07:40.4963, threads 143/88/85/86 on
  0x1e3aa9e0..0x23fba6c0).
- MEASURED: the trace counters on a SECTION line read `foreign=0` and `gone=350`. So every unclaimed came from the wait
  loop's "holds gone" branch, never from `can_write`'s Foreign.
- **The counter does NOT disagree** (MEASURED): `unclaimed_ro` is non-zero on 153 of the 261 SECTION lines and sums to
  **440** over the run. It is swapped on each line, and the lines MAX sampled were zero seconds. The ERROR log is
  rate-limited (`note_unclaimed`: the first 16, then 1 in 256), so 17 lines = at least 257 events, consistent with 440.
- CODE (old `resolve`, arch1_lease.rs wait loop): after `fault(at)` it looked three times, each under its own lock
  take: `writable_now` (unlocked VirtualQuery), `prot::repair_idle` (stripe lock), `prot::holds_on` (stripe lock).
  `fault` returns `raced` when the lease is being retired on another thread (`Table::retiring`: holds dropped OUTSIDE
  the table lock). So the sequence was:
  1. the page is still held at `repair_idle`, so not idle, so false;
  2. the retiring thread's `release_piece_lazy` (stage B) leaves it idle;
  3. `holds_on` is empty, so `note_unclaimed` (RO, counted, logged) and the fault is passed on.
  `describe` prints "no hold" for an idle page, so the line cannot tell idle from foreign.
- What happened to the store (CODE + MEASURED): `resolve` returned false, so the next vectored handler (the write
  watch, `on_write`) ran. Its own spurious-check / `prot::settle` / `last_look` give our idle read-only back under the
  page's lock, and the store re-executes. No crash: the log runs on to 07:11:15, and the canary reported
  `judged_divergences=0`, `broken_leases=0`. It did not loop: each pass ends in a give-back. The 2 `ro_now=true` cases
  are the same idle pages, given back by the watch afterwards (GUESS for those two: no later line names them).
- Other candidates ruled out:
  - lazy.rs:472: `VICTORY_LAZY_LAND=0` in env.txt (MEASURED).
  - watch.rs:913: MEM_PRIVATE only, but these are MEM_MAPPED (CODE + MEASURED kind).
  - A record/protection mismatch would show `idle_not_ro` / `probe_miss` > 0. Both read 0 on the lines I read
    (`probed` was 0 too, so the probe observer was not armed: NOT EXERCISED, not a pass).
- Fix (63740e80f): one look under the page's lock after each wait round (`after_wait` -> `prot::last_look`: the query,
  the idle repair and the holds in one step), with four outcomes:
  - Writable / Repaired: retry. Our own read-only given back here is counted as `after_wait_repaired` on the SECTION
    line (`leak_fields`).
  - Leased: wait again.
  - Guarded: pass to the watch.
  - Foreign / NotMapped: `note_unclaimed` + pass on. From here on an `unclaimed read-only` ERROR means a read-only that
    nothing of ours explains (a true stop).
- `last_look` also repairs a MAPPED read-only page that has no hold, a writable base and no idle mark (a leftover).
  Before, the watch did that same repair right after the pass-on, so the outcome is unchanged; it just happens earlier.
- Contracts:
  - WT-A1 is kept in effect: the store retries once its page is writable. It is broken in time only, as for any
    lease stall.
  - WT-A4 / MEM-A11 are unchanged: idle pages at level 4 still report read-only to a query and still need the user's
    sign-off.

## Stop list for the next level-4 run (train exe with b09d625d1; canary on; LAZY_LAND unset; ARCH1_DIRECT + LOW_L0_DMA on)
Stop at once on any of:
- `broken_leases > 0`. When `lease_holds_refused_under_kernel_write > 0` in the same second, read it as the P1-2
  backstop (a lease that raced a file read) and name it, but stop all the same.
- `judged_divergences > 0` (with `judged_samples > 0`).
- `idle_not_ro > 0` or `give_back_not_ro > 0` or `probe_miss > 0`.
- `idle_touched` on section pages, or `give_back_failed` rising.
- `file_reads_failed[readfile_noaccess, dstorage_retry]` not `[0, 0]` (the warns are counted now: any is a stop).
- An `ARCH1 LEASE unclaimed read-only` ERROR (after this fix it is a true foreign read-only).
- `pending_reads_now` rising without bound.
Read, not stop:
- `after_wait_repaired`: expect hundreds over a run, where 090627 had 440 false unclaimed.
- `section_runs_to_cpu_under_kernel_write`: cost.
- HOT `marks pruned / never under a gate look`: the alias share.
- `PROT LAZY per second (VICTORY_PROT_LAZY=4): exercised` once a second.
Before the run: the line prints, and `prot_lazy[level=4` is in it.

## Not verified
- No game run (by brief). The line's text in a real log and every new counter in a live run are not seen.
- check.py, the release build and the exe: the train's.
- M4 was not run.
- The overlapped ReadFile half of TEST-PLAN item 8: not tested (I_Lim above).
- `admit` itself is not covered: its call of `cpu_upload_gate` needs a device.
- The two `ro_now=true` cases in item 4 are explained by GUESS.
- The kit was not re-read: there is no new title-visible behaviour beyond WT-A20, which `docs\contracts\WT.md` states.

## Sources
- Code: read in the worktree. The code graph was not queried: both reviews found no prot.rs / arch1_lease.rs nodes in
  the src-current snapshot, and every site here is in those files.
- Notes: the five notes named in the brief, read by path. The notes graph was not needed for them.
- Contracts: WT-A1, A4, A20; MEM-A10, A11; CP-A25; TEST-PLAN-LD-GX item 8 (docs\contracts).
- Kit and Exa: not used (no driver, D3D12 or new title-visible question; WT-A20 is already stated from the kit in
  WT.md).
- Run log: `rel045-dev2-check\cause-b1-rev\bvh-runs\20261206-090627-mangrove-series-s-play\victory.log` + env.txt.
