# ARCH1-HOT-REVIEW-1: independent review of `VICTORY_ARCH1_HOT`

Reviewer: Opus 5.5, independent verification. Read-only: no code changed, no cargo, no game.
Diff: `build-arch1-lease` `6a9bccb8b..7ebb03e2d` (e5cc6c6c5 + 7ebb03e2d, branch max/arch1-lease).
Sources used: code graph (graphify-code: `admit` resolves to arch1_section.rs; the snapshot has no arch1_lease nodes, so call sites were read in the worktree), kit graph (graphify-kit: node `XMemVirtualQuery`, [kit-ref:70e4fcbd], GDKX 10.0.26100.9661), contracts CP/LD/MEM/WT. Exa: not used (no driver or web question here; the questions are all about our code and the kit).
Labels: CODE (worktree file:line), KIT, GUESS. Nothing here is MEASURED.
My findings were formed before I read the author's note (ARCH1-LEASE-COST-1.md); section 9 checks its claims.

## Verdict: RUN WITH THE CANARY ONLY

No P0. The gate only ever REFUSES a run. A refused run takes the existing CPU path. An admitted run is leased exactly as before. So the diff cannot lose, delay or redo a title store that today's lease would not.

What actually guards the data in this arm is the arbiter's stage-B idle reuse with no syscall (PROT-LAZY-2, already in the code, not this diff). HOT makes that path the normal case every frame, so its observers (`idle_not_ro`, `idle_touched`, `give_back_failed`) must be on the stop list.

Before the run:
- fix P1-1 (a one-line edit);
- preferably add the P1-3 counter.

P1-2 (the tests) must be done before any merge or default change.

The PROT_LAZY 2/4 arm needs the user's sign-off on WT-A4 / MEM-A11 (Q6) whatever this diff does.

## P0
None found.

## P1
**P1-1. The line prints a hard-coded `redo=0` as if it were a measured zero** (arch1_hot.rs `say`, the format string ends `redo=0 (a racing store is blocked ... never redone)`).
- Nothing counts redo. This is the vacuous-zero class named in CONDUCTOR.md: a zero with no observer, shown on the line a reader uses to judge safety.
- Fix: remove it, or print `redo: not counted (by construction: the faulting store re-executes once)`.

**P1-2. Neither the gate's wiring nor the kernel mark is covered by a test** (reachability rule).
- Deleting `super::arch1_hot::refused(...)` from `admit` (arch1_section.rs:377) passes both new tests: they call `hotgate::refused` directly, never `admit`.
- Deleting the `Src::Kernel` mark in `wake_locked` (prot.rs:1080) also passes both tests.
- The author's mutation list (a-d) contains neither.
- Fix: add two tests.
  - Mark a page, then go through admit's decision (or a thin `admit_gate` helper that admit calls) and assert that the run is refused and counted.
  - `kernel_pin` / `wake` over an idle page, then assert `hot()` and `counts()[7] > 0`.
  - Each needs a must-fail mutation run.

**P1-3. Hot marks are keyed by the faulting VIRTUAL address, the lease by the PHYSICAL page.**
- Marks: arch1_lease.rs:1393 `mark(at, ...)` and prot.rs `repair_in(page)` use the view the title stored through. The gate looks at `shadow.start + from` (arch1_section.rs:377).
- The lease protects every view of the section page (handle, offset).
- If the title writes through a different view than the one the shadow copies, the mark never matches a gate look. The page is then leased, flipped and stalled every window. Each stall marks the wrong address again.
- This costs time only, not data, but the arm would then misread: it would show `hot MiB` near 0 and stalls that do not fall.
- The author lists this under limits. How often it happens is U_Lim (no data).
- Smallest fix:
  - count `marks never looked at` (a mark whose page no gate look fell in before it was pruned), so the run can tell;
  - the real fix is to key the mark by (section handle, page offset), translating the faulting VA through the xmem view table.

## P2
- **Off is not byte-identical in work.** `FLIPS[0..4]` are counted unconditionally:
  - prot.rs:432-438 (`set_run_old`), :786 and :876 (`hold_lazy` idle reuse), :1369 (`release_piece_lazy`);
  - every `on()` call site is a OnceLock plus a load (the first call reads the environment).

  Behaviour and protection are unchanged; there are no locks and no lines. The note's "no look, no count" is wrong for these counters. Fix: gate them on `arch1_hot::on()`, or correct the note.
- **The first `on()` call may run inside the vectored handler** (`repair_in` -> `mark_pages` -> `std::env::var`, plus a `tracing::warn` when HOT=1 and the lease is off). `lazy_level()` already does the same, so the risk is small. Fix: resolve `on()` when the lease is enabled.
- **Comment and code disagree** (arch1_hot.rs `mark_pages`). The comment says "Still refused: ... the window stands", but `until = now + window` is written for every branch, so the window slides. Harmless; fix one or the other.
- **Source attribution.**
  - A store that stalls marks `Stall` and then, after the fence, `repair_idle` marks it `Idle` as well (counted twice).
  - `Src::Kernel` also counts OUR writes: landing and copy-back go through `watch::writing` -> `prot::wake` (watch.rs:7372).
  - Rename the field `kernel_or_ours`, or count the two separately.
- **Cost of the kernel mark.**
  - Once any page is woken, `wake_locked` marks the WHOLE range up to 16 MiB: up to 4096 BTreeMap inserts under the global `HOT` mutex.
  - `prune` walks the table under the same mutex once a second.
  - Fault handlers take `HOT` while they hold a stripe lock (`repair_in`), so a long hold of `HOT` lengthens the stripe-lock waits that are already the largest measured cost (478 ms/s).
  - Fix: mark only the pages that were given back (`give_back_idle` knows them), or store ranges.
- **Tests.**
  - Test 2 depends on timing: a 200 ms sleep against windows of 150 / 300 ms, so a loaded machine could flake.
  - Its `!off_refuses` check is vacuous: `set_test(None)` clears the table before the check. The `off_counts == [0; 9]` check is the real one.
  - Test 1 is sound: every non-test `VirtualProtect` in prot.rs goes through `set_run_old` (prot.rs:423, the only one), so `MY_VP` sees any flip; the idle sample is a query, not a protect.
- **Already in the code, not this diff, but HOT makes it hotter.** Two sites change protection outside the arbiter and only tell it AFTERWARDS (`touched`):
  - watch.rs:913 (MEM_PRIVATE pages only, so section views (MEM_MAPPED) never take it);
  - lazy.rs:465-476 (only with `VICTORY_LAZY_LAND=1`, default 0).

  In the gap between the call and `touched`, a lease can take an "idle" page with no syscall although it is now writable. Keep LAZY_LAND off in this arm. The lasting fix is to make lazy.rs an arbiter client (`outside_change`).

## Q1. Who can write idle pages, and is every writer either faulted or routed?
- **Title threads.** A store into an idle (read-only) page faults: `resolve` -> `repair_idle` (arch1_lease.rs:1374, prot.rs:1053). The idle run goes back under the stripe lock, the mark is made, and the store retries.
- **The title's own `VirtualProtect`.** Bound to the arbiter at level >= 1 (`bind_title_protect`, prot.rs:1219) -> `outside_change`, which gives the page back and marks it unknown under every stripe lock the range covers.
- **The title's map, unmap and free.** `title_memory_remapped`, `title_memory_unmapping` and `title_memory_freed` -> `prot::forget` (watch.rs:8040/8060/8104). The records go, so no idle entry survives a remap.
- **Kernel writes (file reads, DirectStorage).** `kernel_writing` -> `kernel_pin` (watch.rs:7428): a pin plus a wake, so no page is left idle under the write.
- **Our writes (landing, copy-back).** `watch::writing` (watch.rs:7363):
  - first `arch1_lease::host_write` (waits for leases, bounded);
  - then `prot::wake`.

  The beside-view landing waits for leases too (the test at arch1_lease.rs:2539).
- **Guards.** They use the arbiter (`prot::hold` / `drop_at`, Kind::Guard).
- **Other mappings that bypass the protection.**
  - Our own beside view: waits for leases first.
  - The two direct `VirtualProtect` sites in P2: section pages never reach watch.rs:913; lazy.rs needs LAZY_LAND=1.
  - The GPU's own writes: they never fault (GPU-vs-GPU ordering, out of scope).
- **Not checked by me** (U_Lim):
  - any kernel-writing syscall that is not hooked through `kernel_writing` / `writing` (any such write into an idle page fails with an error the title sees, WT-A20; PROT-LAZY-2 lists the known gaps);
  - title DLLs that call `VirtualProtect` without going through the bound import.

Whatever the case, the diff adds no writer and no new mapping.

## Q2. Admission against an in-flight store; stale gate state
- Every mark comes BEFORE its write:
  - `repair_in` marks under the stripe lock before the handler returns, and the store then retries;
  - `Stall` is marked before the wait;
  - `Kernel` is marked after the wake but before the kernel's write.
- A run admitted without the mark is leased. The lease takes the stripe lock:
  - if the page is still idle, it takes it read-only (the store has not retried yet), and the retry faults into the lease path and stalls;
  - if the page was already given back, the hold flips it read-only (a syscall) after the store, so the card reads the new bytes.
- Missing or stale `HOT` state therefore errs only on the side of cost.
- The direction that could be unsafe is refusal. A refused run returns `None` and goes to the CPU path:
  - send.rs:1059-1069 -> `runs`;
  - `split_moves` (send.rs:822) sends stale-mirror pieces straight from title memory (DIRECT-NO-MIRROR), and `fill_direct_fallback` (send.rs:853) does the same for reserved fallbacks.

  So the refusal is as safe as today's UMAPOS refusal, the same `return None` one line earlier (CP-A2 / CP-A25 as for any non-section run).
- Lock order: `HOT` is a leaf. It is taken under a stripe lock in `repair_in`, with nothing held in `wake_locked` / `resolve` / `admit`, and nothing is taken under `HOT`. I found no cycle.

## Q3. A store into a leased page
- The wait is bounded: `2 * lease_ms + 10` ms, with `lease_ms` 50 by default, so 110 ms (arch1_lease.rs:88-104, :1398).
- Past it, the lease is forced off and counted broken (the canary FAILs) and the store goes on.
- The store is applied exactly once: the handler returns true and the CPU re-executes the faulting instruction. There is no emulation, so the store is neither dropped nor done twice.
- A thread that must itself submit the fence (a store on the submitting thread before the list goes) waits the full bound and then breaks the lease. That is a stall plus a counted break, not a deadlock. This behaviour exists already; the diff only adds a mark before the wait, and does not hold `HOT` during the wait.

## Q4. Off = byte-identical
- In behaviour: yes.
- In work: no. The always-on FLIPS counters (P2) and the `on()` loads remain.
- No lock, no line, no table entry when off. `say` and `refused` return at once, and `admitted` is a load.

## Q5. Counters, "exercised" and positive controls
- `exercised` means `looks > 0`: the gate ran. It is not a positive control for the marks.
- If the marks read 0, three causes cannot be told apart:
  - no title stores;
  - stage B off (`prot_lazy` is printed: good);
  - the alias miss (P1-3).
- Positive control in the shipping configuration: `marks.lease_stall` should follow the SECTION line's `lease_stalls`. Print both on one line, or compare them by hand in the run.
- `redo=0`: no observer (P1-1).
- Would the tests pass if the claim were false?
  - "No syscall on idle reuse", "store blocked until the fence" and "a stall is learned": NO, those cases fail as they should.
  - "The gate refuses inside admit" and "kernel writes are learned": YES, they would pass (P1-2).

## Q6. What the title can see (PROT_LAZY 2/4)
- **KIT:** `XMemVirtualQuery` reports the full CPU and GPU protection (MEM-A11, kit `[kit-ref:70e4fcbd]`). The kit presents it as a diagnostic call (WT-A6). The kit is SILENT on a layer adding its own protection (WT-A26).
- **CODE:** xmem.rs:301 answers with the host's `VirtualQueryEx`, so an idle page reads PAGE_READONLY.
  - WT-A4's duty ("arming must stay invisible to the query") is already VIOLATED for guards (WT code table, A4).
  - Stage B widens the violation to every idle page, for as long as it is idle.
- HOT adds no new kind of protection. Hot pages are refused and stay writable, so it slightly narrows what the title sees.
- The known callers are few: the BVH builder (MEM A11 code row), and the exe imports `VirtualQueryEx` (WT-M2).
- A title that checks protection could take an idle page for read-only and skip a write, or take another path. How often this happens is U_Lim (not counted).
- WT-A1 (a store to writable memory does not wait) is kept in effect but broken in time by stalls. This already happens today; HOT reduces how often.
- This needs the user's sign-off for the PROT_LAZY 2/4 arm (a SILENT-or-VIOLATES change to title-visible behaviour).

## Q7. Interactions
- **HEAP_TWIN=1:**
  - the heap becomes private memory, so no section runs reach `admit`;
  - `looks` stays 0 and the line says NOT EXERCISED, which is correct: `looks` is counted only in `refused`, and `admit` is its only caller (code graph: one caller, send.rs:1059).

  So the arm needs TWIN=0, as the author says. Whether the twin or ARCH-1 owns the heap is MAX's decision (I_Lim).
- **UNIFIED_BACK=1:** GPU-read-only runs are refused as `Class` (arch1_section.rs:366) before the gate looks. The two do not interact.
- **LAND_CHANGED / landing:** landed pages are marked `Kernel` through `watch::writing` -> `wake`. They are then refused for a window. That costs CPU-upload bytes, not data. The landing waits for leases first (`host_write`).
- **Late submission, several lists in the air:**
  - a lease ends at the fence of its own submission (`Target`, unchanged);
  - deeper queues give longer stalls, up to the 110 ms bound, and then a counted break;
  - HOT shortens how long a written page keeps being stalled again;
  - refusing later runs while an earlier lease is still held is safe.

## What I tried and could not break
- A lost or doubled store through the gate.
- A refused run sending stale mirror bytes under DIRECT-NO-MIRROR.
- A lock-order cycle through `HOT`.
- A remap leaving a stale idle entry (`forget`).
- The title's `VirtualProtect` racing a no-syscall reuse (`outside_change` holds every stripe).
- watch.rs:913 on section views (MEM_PRIVATE only).
- Test 1 being blind to a flip that goes around `set_run_old` (it is the only production protect).

## Run conditions (for MAX)
- One launch, canary on (`VICTORY_L0_PROMPT_CANARY=1`), `VICTORY_LAZY_LAND` unset.
- Stop at once on any of:
  - `broken_leases>0`
  - `judged_divergences>0`
  - `idle_not_ro>0` (sampled 1 in 64)
  - `idle_touched>0` on section pages
  - `give_back_failed` rising
  - an `unclaimed read-only` ERROR
- Read `marks.lease_stall` against `lease_stalls`.
- GUESS, not verified by me: PROT-LAZY-2's review asked for "4 only after a canary run of 3". Level 2 gives stage B without guard records, which is enough for HOT.

## 9. The author's note against the code
| claim | verdict |
|---|---|
| "Default off = no look, no count, no line" | Partly wrong: the FLIPS counters always count (P2). |
| "only path change outside the switch is wake_locked -> wake_pages" | Incomplete: also the 5 FLIPS increments and the `on()` loads (no behaviour change). |
| "a refused run takes the CPU path ... refreshed this frame" | Confirmed (send.rs:1059-1069, 822, 853). |
| "A missed or stale mark costs a flip or a stall, never a lost write" | Confirmed (Q2), given the stage-B records are true (Q1 residual). |
| "redo=0 ... never redone" in the line | The mechanism is right (Q3), but printing it as a counter is vacuous (P1-1). |
| HEAP_TWIN explains ARCH-1 = 0 | Consistent with the code (the gate's only caller is under prepare). I did not re-parse the logs. |
| "Mutations a-d each fail their named test" | Not re-run by me. The mutations that matter (gate wiring, kernel mark) are absent (P1-2). |
| Alias views: "costs a stall, not a lost write" | True. It can also hide the whole effect from the arm (P1-3). |
| WT-A4 / MEM-A11 widened, sign-off needed | Agree. Also note WT-A4 is already VIOLATED for guards. |

Not checked: game behaviour; the mutation runs; check.py's arch2 failure claim; unhooked kernel-writing syscalls (U_Lim).
