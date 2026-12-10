# PROT-LAZY-REVIEW-3: independent review of PROT-LAZY-3 and its merge into `integration`

2026-12-06 09:1x. Reviewer: Opus 5.5, independent verification (not the author). Read-only: no code changed, no cargo, no game, no sub-agents.
Reviewed:
- `build-prot-lazy` `641e4078a..336123b36`: prot.rs +509/-34, watch.rs +17, files.rs +5.
- The merge `build-integration` `5806fb068` (parents 33111d9fa + 336123b36).

Note: the one-page rule (`changes <= 1` / `last_drops <= 1`) is already in the base 641e4078a (prot.rs:736 / :1402 there). It is not part of this diff, but I re-checked it because the table cites it.

Sources:
- code: the worktree files, read directly. The graphify-code snapshot has no prot.rs nodes (as both earlier reviews found), so callers come from grep in the worktree.
- kit: graphify-kit node `XMemVirtualQuery`, plus the page itself (`[kit-ref:70e4fcbd]`, `[kit-ref:d132d0a4]` §[section redacted] `[kit-dir:52e6d8ab]` (GDKX 10.0.26100.9661 per CLAUDE.md).
- contracts: WT-A1, A4, A20, A23, A26; MEM-A10, A11, A33; README rows 18, 24, 26; TEST-PLAN item 8.
- Exa: not used. No driver or web question here: VirtualProtect, OVERLAPPED and STATUS_PENDING semantics were checked in the earlier review (EXA there) and are the documented Win32 behaviour.

Labels: CODE (file:line), KIT, GUESS. Nothing here is MEASURED.

## Verdicts
- **(a) Level 3 as in FAST: RUN AS IS.** At level 3 this diff changes nothing except the failed give-back path and some counters. The merge is correct. But a FAST run cannot read any PROT_LAZY counter (P1-1). Judge it by ms/frame only, and do not quote `probe_miss` / `guard_vq_skipped` from it.
- **(b) Level 4 with the canary: RUN WITH THE CANARY ONLY.** It may run only when all of these hold:
  - the user has signed off on WT-A4 / MEM-A11 (Q6);
  - ARCH1_DIRECT and LOW_L0_DMA are on, so the line prints;
  - `VICTORY_LAZY_LAND` is unset (FAST sets it to 1);
  - the run uses an exe that contains 5806fb068 (see below);
  - the stop list below is watched.

Note on the queued run: the board's queued `arch1hot-36ed40990-shop` (PROT_LAZY=4) runs exe 36ed40990, which predates this merge. It has none of R3 / P2-f / P1-I(c) / P2-a. That is acceptable for an experiment with the canary, but it is not a run of this diff.

## P0
None found.

## P1
**P1-1. Every PROT_LAZY counter is unobservable in the shipping profiles** (reachability / vacuous-zero rule).
- `prot::cost()` (and with it `lazy_counters()`, the whole `prot_lazy[...]` block, and the once-a-second `sweep_pending_reads`) has exactly one caller: the ARCH1 SECTION line (arch1_section.rs:573).
- `say` returns at once unless `enabled()` = `arch1_direct() && low_l0_dma()` (arch1_section.rs:36, :531-533).
- REFERENCE, FAST and AUDIT all set `VICTORY_ARCH1_DIRECT=0` and `VICTORY_LOW_L0_DMA=0`. make_profiles' own note says "no runtime counter (config only): VICTORY_PROT_LAZY" (profile-*.txt identity 4/5, 8/8, 9/9).
- So the PROT-LAZY-3 note's "What a run must look at" cannot be read in the FAST config it names:
  - the positive controls `guard_vq_skipped`, `probed` and `kernel_pins`, and the safety zeros `probe_miss`, `idle_not_ro` and `give_back_not_ro`, are ABSENT, not zero;
  - an absent field is not a misleading zero, but it means no level-3 run so far could tell "the lever works" from "the lever is not reached".
- Kept R3 pins are then swept only at the next `kernel_pin`. That errs on the safe side (pages stay writable longer).
- Smallest fix: print `prot::cost()` on its own once-a-second line whenever `lazy_level() >= 1` (or from the host frame line), and add `prot_lazy[level=` with `guard_vq_skipped` > 0 to `required_activation` for profiles with PROT_LAZY >= 1.

**P1-2 (pre-existing at every level, not this diff; live in any run with the lease on). `kernel_writing` does not wait for or break leases** (WT-A20).
- `watch::writing` calls `arch1_lease::host_write` first (watch.rs:7368). `kernel_writing` (watch.rs:7437) does not: it pins, lands and opens guards only.
- The stage-B pin protects against IDLE pages only: `kernel_pinned` is consulted only in `release_piece_lazy` (prot.rs:1471). `hold`/`hold_lazy` never look at pins.
- Interleaving:
  1. Submission N leases 4 KiB page P of a section view, which makes P read-only (a GPU flight).
  2. A title thread calls `ReadFile`/`fread` (or DirectStorage `into_destination`, dstorage.rs:2362) into bytes of P. P can be another sub-allocation sharing the page, so this is legal by CP-A25.
  3. The kernel write meets read-only P and fails: no fault, `ERROR_NOACCESS`, warn line "ReadFile: the title's buffer could not be written" (files.rs:720ff). `fread` returns short with no warn. DirectStorage retries (warn "dstorage: a read of the file failed").
  4. Same result when the lease is taken while the read is in progress (also an overlapped read under R3).
- TEST-PLAN-LD-GX item 8 already names the must-fail ("the lease check left out of kernel_writing"). No such test exists.
- Smallest fix:
  - `crate::shadow::arch1_lease::host_write(at, len)` at the top of `kernel_writing` (before `kernel_pin`);
  - plus a lease hold that skips or demotes pages inside a `KERNEL` pin (CPU path for that run). That is a cost, not a hazard.
- For the level-4 run, put the ReadFile warn line and the dstorage warn on the stop list.

## P2
- **P2-1. `swept` is a structural zero.**
  - `SWEPT` increments only in `restore_base` and `self_check` (prot.rs:2070, :2097). Both have NO non-test caller (grep: only `#[test]` uses). The SECTION line prints `swept=` via `leak_fields` (arch1_lease.rs:1615), so it reads 0 always.
  - The doc comment "the self-healing check, run per frame" (prot.rs:2077-2079) is false.
  - So P2-a's `self_check` half (`the_self_check_sweep_clears_the_idle_mark`) fixes test-only code. Harmless, but its table row claims a shipping repair.
  - Fix: print `swept=not-run`, or call `self_check` (it costs a query per entry under each stripe: measure first).
- **P2-2. "At level 3 nothing is idle" (PROT-LAZY-3 note, "What a run must look at") is not exact.**
  - At levels 1 and 3, a records- or region-decided give-back that fails on a committed page marks it idle: `failed_give_back_stays_idle_if_read_only` from `release_piece_lazy` (prot.rs:1524), present before this diff as the P0-B rule.
  - So idle pages, idle reuse with no syscall (`hold_lazy` :815), `repair_idle` and `wake` exist at level 3 too, in the failure corner only.
  - After this diff they are marked idle only if the query says read-only, so the claim is true in the safe direction. The note should say "only after a failed give-back (counted give_back_failed)".
- **P2-3. Stage-B drop makes no check.**
  - A lease's records-decided last drop at stage B leaves the page idle with no VirtualProtect, so there is no old-value probe (prot.rs:1470-1483).
  - An untold change made under the hold (see the windows in Q1) is therefore invisible until a 1-in-64 reuse sample (`sample_idle`). For a guard taking an idle page (level 4) this diff adds that sample.
  - This is the stage-B design, not a regression. The only observers are `idle_not_ro` (sampled) and the canary.
  - Shipping positive control: none. Smallest one: a start-up self-test that makes one idle page writable untold, forces the sample, and expects `idle_not_ro` +1 (then subtracts it).
- **P2-4. `read_now` reads the title's OVERLAPPED after a VirtualQuery** (prot.rs:1237-1247). A decommit between the two is an AV inside our code (TOCTOU), at stage B with overlapped reads only.
  - Fix: read the word under SEH (`ReadProcessMemory` of 8 bytes, or `host::read`), with failure meaning `Gone`.
- **P2-5. The R3 test uses a synthetic status word** (the test writes 0x103 itself).
  - The real kernel32 behaviour (Internal = STATUS_PENDING before NtReadFile, the final status written after the data) is not exercised.
  - A real overlapped `ReadFile` on a temp file opened `FILE_FLAG_OVERLAPPED` would close the gap cheaply.
- **P2-6. Cost.**
  - With kept pins, `KERNEL_N != 0` for long periods. Every stage-B lease last drop then takes the `KERNEL` mutex per PAGE under the stripe lock and scans up to 256+ entries (prot.rs:1281-1283, :1471).
  - A saturated `fread` length pins almost the whole address space, and `wake_locked`'s long path takes all 1024 stripes per read (prot.rs:1115).
  - Count `kernel_pinned` calls if level 4 shows `held_ms` growth.
- **P2-7. Mod-menu write** (memory.rs:684-685, `VICTORY_CONTROL_WRITE=1` in all three profiles, not "off by default" as the note says): it is not pinned.
  - At stage B an idle target fails the `writable != len && !guarded` check and the write is refused with an error message, so there is no crash.
  - A lease taken between that check and `host::read` makes the kernel copy fail; the result is ignored (`let _`). The user sees "after == before". Developer path only; benign.
- **P2-8. Counting drift.** `IDLE_SAMPLE_TICK` now advances for guard takes too, so the lease sample density at level 4 is below 1/64. `idle_sampled` stays the true denominator, so this is cosmetic.

## 1. Every path that changes a page's real protection or its record
In the arbiter's lock and consistent (CODE):
- `hold`/`hold_lazy` (each 64 KiB group under its stripe; VirtualProtect under it).
- `drop_holds`/`drop_at`/`drop_owner` via `each_piece` + `release_piece(_lazy)`.
- `give_back_idle` (from `repair_in`, `wake_locked`, `outside_change`).
- `grant_rw_locked` (P1-E: look + change under one lock; the test now hooks `region`, so a revert is caught).
- `settle`, `last_look`, `forget_range`.
- `outside_change` (all stripes of the range, ascending, deduplicated; the title's bound VirtualProtect).
- The new `failed_give_back_stays_idle_if_read_only` (its query runs under the caller's stripe lock).

Record-only, no lock window: `touched` (marks unknown under each stripe).

Outside the arbiter. Protection is changed first and the arbiter is told AFTER (`touched`). Pre-existing, all levels. Each opens a window in which `known` trusts a stale record:
- `lazy::protect` (lazy.rs:472-475). **FAST sets LAZY_LAND=1.**
- `prepare_rw` (watch.rs:913-916; MEM_PRIVATE only; L0 path).
- XMem commit and recommit: `XMemVirtualAlloc` → `VirtualAlloc2`, then `title_memory_protection` → `touched` (xmem.rs:394, memclass.rs:140). A recommit over committed pages sets their protection.
- lowprivate's read-only/read-write pair (lowprivate.rs:288/314): after `title_memory_unmapping` (`forget`), so only entries re-created in the window are stale.
- The mod-menu VirtualProtect (memory.rs:724) is test-only.

Concrete interleaving (prepare_rw at level 2/4):
1. Page P of a private run is idle (read-only, ours).
2. `prepare_rw` makes P read-write (watch.rs:913).
3. Before `touched` (:916), a lease `hold_lazy` on P finds `idle && !unknown`, counts it read-only, makes no syscall, and records a hold.
4. `touched` marks P unknown. The lease now stands on a read-write page: a title store is not seen, so stale bytes reach the card.
5. The drop asks, finds read-write, and adopts it.

The window is microseconds. With `self_check` never run (P2-1), nothing re-imposes the read-only.

At level 0 the same window exists for pages a hold already covers. Stage B adds the idle pages, guard records (level 3) add base-RO pages.

Smallest fix (known since PROT-LAZY-2, I_Lim): route both sites through `prot::outside_change`.

Frees and re-allocation at the same address: `title_memory_freed`/`unmapping`/`remapped` → `forget` BEFORE the change (watch.rs:8054/8074/8118). An entry another thread re-creates between `forget` and the free/recommit (an asking hold) describes the old memory. This is a title race on memory it is freeing (GUESS: rare), pre-existing, all levels. `title_memory_allocated` does not `forget` (it does `views_forget` only), so a fresh allocation relies on the earlier free's `forget`.

The title's VirtualProtect is bound only if the exe imports it (`title_protect_bound`; README row 24 says the exe imports none). `timeline/hooks.rs:188` also hooks VirtualProtect: not checked whether both can be on together (U_Lim).

## 2. Kernel writes into title memory
| writer | site | stage-B idle | lease hold |
|---|---|---|---|
| ReadFile (sync) | files.rs:698 `kernel_writing` | pin + wake_locked, released at return: OK | NOT handled (P1-2) |
| ReadFile overlapped | files.rs:714 `goes_on` | pin kept until the OVERLAPPED says done or gone (R3): OK; full table → `refused` counted | NOT handled; the watch's guard window still closes at return (README row 26, pre-existing) |
| fread | files.rs:739 | pin: OK | NOT handled |
| DirectStorage virtual destination | dstorage.rs:2362 (sync GetOverlappedResult wait inside, :528) | pin: OK; retry :2342 is inside it | NOT handled |
| DirectStorage physical pages | xmem.rs:2089 notice AFTER the bytes (own view; title-VA protection irrelevant) | n/a | a lease by physical page sees bytes change under it (ARCH1 territory, pre-existing) |
| our copy_mapped | host.rs:16792 `pin_copy_destination` + `kernel_will_write` | pin: OK (R1) | `writing` → `host_write`: OK |
| mod-menu write | memory.rs:684 | no pin (P2-7) | `writing` → `host_write`: OK |

Partial ranges: pins and wakes are page-granular over `[at/PAGE, ceil((at+len)/PAGE))`: OK.

A page that goes idle between the check and the write: closed by the pin. A release either sees the pin, or idled the page before the pin's `wake_locked` takes that stripe. R2 is correct: the KERNEL mutex orders the push against the check, and the stripe lock orders the idle mark against the wake.

Other threads: the pin is global (KERNEL list, not thread-local), so a write issued on any thread is covered.

Not hooked (U_Lim): ReadFileEx / ReadFileScatter / NtReadFile / sockets (none in victory-hle by grep), and kernel completion writes of IOSB/OVERLAPPED into guarded or leased pages (pre-existing).

## 3. The one-page rule and `known`
- `hold_lazy` known (prot.rs:792-797): every page has an entry, none unknown, and at most one page is "not read-only now" (no hold, not idle, base not read-only). That one page is the only one changed, and its VirtualProtect old value is compared with its record (`probed`/`probe_miss`). P1-H/P1-I(a) are closed: the old value is no longer spread.
- `ours_known` (:1542-1557) on drops: at most one last-drop page, checked by the give-back's old value.
- **`known` can still be true over a stale record** for any page it trusts WITHOUT a syscall: a held page, an idle page, or a page with a read-only base and no hold. It is stale exactly in the windows of Q1 and for untold writers (U_Lim).
- `probe_miss` cannot see those pages: no call is made on them. The only observers are `idle_not_ro` (idle, 1/64) and the canary.
- The rule does not claim more, and the note's "risk left" paragraph says so.

## 4. Level 0 and level 3
- **Level 0: no behaviour change.**
  - `kernel_pin` returns 0 before the new sweep.
  - `keep_pin_until_done(0, ..)` returns false.
  - The P2-f helper is reached only from level >= 1 paths.
  - `FAIL_VP`, `AFTER_GRANT_LOOK` and the `region` hook are `cfg(test)`.
  - `lazy_counters` now swaps `GUARD_IDLE`/`PENDING_READ` before its level-0 early return (always zero there).
  - The merged tree adds the ARCH1_HOT FLIPS and costcount increments in `set_run_old` at every level. That is work, not behaviour (ARCH1-HOT-REVIEW-1 P2).
- **Level 3:**
  - R1, R2, R3, P1-I(c) and P2-a are inert (no stage B).
  - P2-f changes only the failed give-back path: one query, then idle only if the page is read-only, else unknown.
  - The `kernel_pin` sweep is one load.
  - The counters line gains fields (not printed in FAST: P1-1).
  - The one-page rule (base) is live and shrinks the guard VQ saving relative to 233416.

## 5. Counters
| counter | zero means | observer | shipping positive control |
|---|---|---|---|
| probe_miss | no mismatch on the ONE changed page per piece | `probed` | none (only tests make untold changes); blind to trusted pages (Q3) |
| idle_not_ro | sample saw read-only | `idle_sampled` (+ `idle_guard[,sampled]`) | none (P2-3); armed only if `idle_reused`/`idle_guard[taken]` > 0 |
| give_back_not_ro | no failed give-back found a non-read-only page | `give_back_failed` | none; zero with give_back_failed=0 = NOT EXERCISED |
| kernel_pins | no file read at level >= 1 | itself | natural: every title file read (the game reads files at load and when streaming) |
| pinned_not_idled | no lease last-drop met a pin | `kernel_pins` | natural at 2/4 only if leases and reads overlap: NOT EXERCISED otherwise |
| pending_reads[kept,..] | no overlapped read, or not stage B | the ReadFile "goes on after the call" log line | natural if that line appears |
| swept | always (P2-1) | none | structurally 0 |

None of these prints in FAST (P1-1).

The outcome-level observers that DO exist and are not vacuous:
- the canary (`judged_divergences` with `judged_samples` > 0);
- `broken_leases`;
- the ReadFile "could not be written" warn (files.rs, printed at powers of two);
- the dstorage "a read of the file failed" warn.

Would the tests pass if the claims were false? The author's 8 mutations (I did not re-run them) cover their own fixes. Gaps:
1. the lease wait in `kernel_writing` (P1-2);
2. a real overlapped ReadFile (P2-5);
3. whether the counters line is reached in the profile config (P1-1);
4. the `touched`-after windows (Q1);
5. the `read_now` AV (P2-4);
6. `self_check` reachability (P2-1).

I read M1 (P1-E via the `region` hook) and the tests for R1, R3, P2-f and P1-I(c). They assert the right thing and each has a control:
- R3 off stage B: the negative control (`an_overlapped_read_keeps_nothing_off_stage_b`).
- P2-f: the truly read-only control page stays idle.

## 6. Title-visible at stage B (WT-A4 / MEM-A11)
Calls that can see read-only on an idle page:
- **`XMemVirtualQuery`** (xmem.rs:655): forwards to `VirtualQueryEx`, raw host protection.
- **The stock `VirtualQuery`/`VirtualQueryEx` imports**: not hooked; README row 18 / WT-M2 say the exe imports the stock query.

What else the title might see, and why it does not see read-only:
- **VirtualProtect's `lpflOldProtect`**: at level >= 1, if bound, `outside_change` gives idle pages back first (prot.rs:1308), so the title sees the base. If it is not bound (`title_protect_bound=0`), the title makes no such call.
- **A title store**: it faults, `repair_idle` heals the page and the store retries. That is visible only in time (WT-A1 kept in effect, broken in time, as for leases today).
- **File and DirectStorage reads into idle pages**: pinned (Q2).

KIT:
- `XMemVirtualQuery` is "[REDACTED: kit quote]" and returns extra fields (page size, owner). The kit presents it as a diagnostics API ([kit-ref:d132d0a4] §[section redacted]; MEM-A11: reports the full CPU and GPU protection).
- The kit is silent on a runtime layer adding its own protection (WT-A26, SILENT) and on backing details (MEM-A33).

So stage B extends the existing WT-A4 duty violation from held pages (guards and leases, already visible at level 0) to idle pages, for as long as they stay idle (unbounded, unlike a hold). How many query calls the title makes is not counted: U_Lim; the counting fix is to tally calls in `XMemVirtualQuery` and hook the stock query. **Needs the user's sign-off before level 2/4 counts as anything but an experiment.**

## Merge 5806fb068 (ARCH1_HOT + PROT-LAZY-3)
**The resolution is right.** Checked by a full `diff` of prot.rs between build-prot-lazy@336123b36 and integration@5806fb068.

In `hold_lazy`'s known path:
- a lease idle take counts `IDLE_REUSED` + `FLIPS[3]`;
- a guard idle take counts `GUARD_IDLE[0]`;
- both go through `sample_idle(index, kind)`.

The ask path keeps ARCH1_HOT's `FLIPS[3]` (prot.rs int :946). It has no sample, correctly: it made a query.

Other ARCH1_HOT sites survive unchanged and do not conflict:
- `FLIPS[0..2]` in `set_run_old` (int :474-481): a failed call is counted too;
- `FLIPS[4]` at the idle keep (int :1532);
- the `Src::Idle` mark in `repair_in` (int :1117);
- `wake_locked` → `wake_pages` + the `Src::Kernel` mark (int :1153-1181). It is reached from `kernel_pin` at stage B too, so the R2 path marks kernel writes hot, as HOT intends.

Interactions:
- (i) HOT makes the no-syscall idle reuse the normal path every frame. Its only data observers are the 1/64 sample and the canary (P2-3), and the `touched`-after windows (Q1) are hit more often. Keep LAZY_LAND off in any level-2/4 + HOT run.
- (ii) An R3 kept pin or a copy pin turns would-be idle keeps into give-backs (`pinned_not_idled`). That means more `FLIPS[1]`, and no `Src::Kernel` mark for pages that were never idled: cost and attribution only.
- (iii) P2-f's query on a failed give-back runs under the stripe lock that HOT's `repair_in` mark is taken under. HOT is a leaf, so there is no cycle.
- (iv) P1-2 matters more under HOT + lease: leases are on every frame, so a file read into a leased page is likelier.

I found no bad interaction beyond these.

Not checked: that integration 5806fb068 compiles and passes `tools/check.py`; I saw no check line for it.

## Stop list for the level-4 run
Stop at once on any of:
- `broken_leases > 0`
- `judged_divergences > 0` (with `judged_samples > 0`)
- `idle_not_ro > 0`
- `give_back_not_ro > 0`
- `probe_miss > 0`
- `idle_touched` on section pages
- `give_back_failed` rising
- the ReadFile "could not be written" warn
- the dstorage "a read of the file failed" warn
- an "unclaimed read-only" ERROR
- `pending_reads_now` rising without bound

Before the run:
- confirm that the `prot_lazy[level=4` line prints (P1-1);
- confirm that `LAZY_LAND` is unset.

## What I tried and could not break
- The R2 ordering between `kernel_pin` and a concurrent idle release: the KERNEL mutex plus the stripe lock make it either see the pin or be woken.
- A grant interleaving after the look (P1-E, now under one lock; the hook placement catches a revert).
- A spread of the first page's old value across a records-decided run: the one-page rule plus `cut`.
- P2-f marking a non-read-only page idle.
- A pin leak through `goes_on` (the token's id is zeroed only when the pin is moved into the table; the table is a leaf; unpin happens after the lock is dropped).
- Level 0 behaviour change.
- A merge that drops a counter or the two-argument sample.
- A lock-order cycle among stripes / KERNEL / PENDING_READS / HOT.
