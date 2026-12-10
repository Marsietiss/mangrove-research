# WRITE-WATCH-1: what the write-watch asking costs, and what need not be asked

Opus, 2026-12-07 (PC clock 12-06 21:4x). Branch `max/write-watch` in W\build-twin-upload (from integration 9c5ea1671 + max/twin-upload).
- Part 1 = commit 08cb31a98 (census, count only), plus commit 0bb1b87b1 with three timeline / Tracy spans (section 2b). Head 0bb1b87b1.
- Part 2 = the ranked design in section 4. **No cut is built yet**; section 4 says why.
- Evidence labels: MEASURED (a log or card test, cited), CODE (read at file:line in this tree), GUESS.
- User 01:40 (12-07), recorded 21:38: "The Tracy capture is arguably the more important experiment for performance right now [...]
  exactly what consumes those 6.65 ms of write-watch work and whether it is genuinely on the critical path." The arm in section 5
  is therefore the census AND a Tracy capture in one launch.

## 0. Verdict in plain words

- **The 6.65 ms on the twin's line is not what the kernel costs.**
  - The twin times the whole `watch::writes_now` entry (heap_twin.rs `sync_run`, `AskUs`).
  - The kernel calls that touch the heap averaged **107 us** in base3: 48.8 a frame in 5.23 ms (MEASURED, run 20261206-204446,
    twin line "kernel askings touching the heap 48.8 (5.23 ms)").
  - The twin's 25.4 entries a frame took 6.53 ms, **257 us each**.
  - So roughly 150 us of each entry is outside `GetWriteWatch` (GUESS until the census splits it: the 48.8 kernel calls are not
    all the twin's).
- **CODE: the likeliest home of that ~150 us is the range hold.**
  - With `VICTORY_ASK_FINE` off (base3: off), `ask_ahead` / `ask_rest` hold **everything** (`Asking::hold_spans` takes
    `(0, usize::MAX)`, watch.rs ~L625).
  - A twin entry then waits in `Asking::hold` (watch.rs L614) until the submission's whole asking is noted.
  - The census's entry split (kernel + "waits to hold the range" + rest) and the Tracy zones settle it in one run.
- **The kernel itself is near its floor.**
  - Part A of TWIN-UPLOAD-1: one resetting asking over 176 MB with 2,432 pages written = 0.166 ms, about linear in range
    (44 MB 0.043 ms, 11 MB 0.014 ms).
  - The game's ~107 us per heap asking is below that.
  - So asking less often, or a smaller range, wins only against the ~107 us. The rest of the 257 us goes away only if the
    waiting does.
- **All the layer's askings per frame by thread** (MEASURED, base3 prep_split `kernel_asks`, 21 of 21 submissions timed, three
  windows):

  | thread | calls | ms |
  |---|---|---|
  | submitting | 283-292 | 1.94-2.12 |
  | helpers | 242-243 | 0.68-0.77 |
  | others | 323-329 | 6.34-6.85 |

  Only the submitting thread's ms are surely on the frame's critical path. "Others" includes the twin's ahead thread
  (`victory-heap-twin`: 10.4 syncs a frame, 4.42 ms), which runs beside the frame.
- **Best case for the FPS-A1 gap** (base3 39.8 / 36.0 ms against 16.67 ms; a gap of 19-23 ms). GUESS, an upper bound, and only if
  the submitting thread is the critical path:
  - the submitting thread's kernel asking: ~2.0 ms;
  - plus the host syncs' entry overhead (15 a frame, 3.83 ms with copy): <= ~2.3 ms;
  - together **<= ~4 ms of ~21 ms, about 20% of the gap at best**.

  Cutting the ahead thread's 4.42 ms gains wall time only through contention: each resetting asking sends an IPI to every core
  (askfast.rs header: 3.3 us idle, 70-105 us busy). Not measured. Whether any of it is on the critical path is the Tracy
  capture's question.

## 1. Decomposition (what base3 already says; the census completes it)

| population (who asks) | per frame | ms | thread | source |
|---|---|---|---|---|
| twin syncs, host (`heap_twin::sync` -> `sync_run` -> `writes_now`) | 15 syncs | 3.83 (whole sync, incl. copy) | submitting | MEASURED twin sync line |
| twin syncs, ahead thread | 10.4 syncs | 4.42 (whole sync) | others (`victory-heap-twin`) | MEASURED |
| twin entries, all | 25.4 | 6.53 entry wall | both | MEASURED (`AskUs`) |
| kernel calls touching the heap | 48.8 | 5.23 kernel | all | MEASURED (`kernel_asking` / `kernel_asked`); all of them over the 38 MB descriptor heap |
| all kernel calls of the layer | ~850 | ~9.3 | 290 submitting / 242 helpers / 325 others | MEASURED prep_split |
| the submission's own asking (`ask_once` -> `ask_ahead` + `ask_rest`) | 21 submissions | in "submitting" | submitting | CODE watch.rs ~L1807 |

Unknown until the census runs:
- the split of the 48.8 heap calls between the twin's pieces and other callers over the descriptor heap;
- REPEATs per title-submit epoch;
- EMPTY calls;
- OVERLAP between callers;
- the never-written bytes asked.

## 2. Part 1: the census (built, commit 08cb31a98)

`VICTORY_WATCH_CENSUS=1` (launch time, default 0, count only). It prints the line `write-watch census per frame (...)` once every ~5 s.

**Where it counts.**
- Every resetting asking goes through ONE site, `watch::kernel_written_in` (watch.rs ~L717; the lowprivate split calls it per
  allocation).
- The three find-only probes are noted at their call (`census::probed`): `arch2_divergence_detail`, `write_watch_parts`,
  `inplace::write_watch_probe`.
- Not covered:
  - the inplace.rs probes at startup (our own memory, once);
  - test code;
  - the title's own GetWriteWatch, hooked in timeline/hooks.rs. Those are the title's calls, not ours: NOT OBSERVED.

**Caller** (the outermost labelled entry point on the thread):
- `ask_ahead`, `ask_rest`, `ask_more`, reservation walks, the fast-ask helper's `ask_run`;
- point askings, by calling file, through `#[track_caller]` on `watch::writes` / `writes_now`: heap_twin, shadow, texture, memory,
  other;
- the probes;
- UNLABELLED: its own row, never hidden.

**Per caller:**
- calls (resetting), MB asked, pages returned;
- kernel ms: sum, longest, histogram (<20 / <100 / <300 / <1000 us / more);
- refused;
- **EMPTY**: calls that returned 0 pages;
- **REPEAT**: every byte already asked since the last title submit by anyone; also REPEAT-and-empty, and bytes already asked this
  epoch;
- **OVERLAP**: bytes another caller asked this frame;
- calls made while another asking was in the kernel (contention), with their ms;
- calls and ms by thread: in a submission / submission helper / submitter outside a submission / twin ahead thread / other. The
  marks come from `watch/submitwait.rs`, now also armed by the census (marks only).

**Per point entry:** entries; entries answered with no kernel call (from the journal); entries with no answer. Wall ms =
kernel + **waits to hold the range** + rest (journal, guards, noting). This answers "why 257 us".

**By ARCH-6 population** (needs `VICTORY_TWIN_HOME=ranges+offsets`, which changes no behaviour): per 64 KiB block, using the roles of
the twin's current window, MB asked and ms apportioned by bytes. The populations:
- B CPU-writer only;
- C card-writer only;
- two writers;
- read only this window (written before);
- never CPU-written since the book began (card writes before this window are NOT OBSERVED);
- heap with no role;
- roles not armed;
- outside the heap.

**Checks on the census itself.**
- Admission: calls = sum by caller + unaccounted (must be 0).
- Observer: GetWriteWatch calls counted at the call itself (a second counter) must equal the calls noted. A window with no asking
  reads NOT EXERCISED.
- Independent cross-check: the census's "askings touching the twin heap / frame" against the twin's own "kernel askings touching the
  heap" in the same log.
- Epoch: bumped at each title submit (queue.rs, beside `heap_twin::title_submitted`). Under CP-A25 an asking after the submit serves
  every consumer of that snapshot, so a REPEAT is an asking the journal could in principle have answered.

**Off:** one relaxed load per asking, per point entry and per hold. Nothing is allocated and no decision changes.
`submitwait::submitting()` / `in_submission()` stay off as before.

**heap_twin.rs functions changed:** none of the existing ones. Two are new: `heap_span` and `block_roles`. Nothing in the twin's
sync, exact mode or hand-back code was touched.

**Tests:**
- MEASURED, logs\write-watch-1\test1.log: `watch::census::tests` 5 of 5 pass. Each test's doc names its must-fail case:
  - REPEAT only within an epoch, and only when whole;
  - the line adds up with unaccounted 0, ms are apportioned by bytes, and bytes outside the heap never land in a block;
  - MISMATCH and NOT EXERCISED are shown;
  - the entry split never goes negative;
  - labels nest with the outermost winning, and are off by default.
- Also in test1.log: `heap_twin::offset_census_tests` and `submitwait` pass (53 of 53 in the filter).
- `cargo check -p victory-gpu --release`: exit 0 (check2.log).
- Wider run, `watch::` + `queue::` (test2.log): 351 passed, 5 failed.
  - The same 5 on the base sources (0c2c8f9a9, without this branch; base3.log): **4 fail there too**:
    - verfast `canary_counts_a_stale_fast_hit`;
    - verfast `two_views_of_one_backing`;
    - hotback RAW list (it names `noaccess_hold_view` / `noaccess_settle_lent`, not mine);
    - semroute `a_title_store_through_a_held_view_lands_and_is_tracked`.
  - The fifth, `what_is_not_done_beside_the_guards_is_counted`, PASSED on base in the narrow filter and failed on the branch only
    inside the wide run.
  - The same narrow filter on the branch, spans included (branch4.log, MEASURED): **23 passed, the same 4 failed, and the fifth
    passes**. So its wide-run failure depends on test order (shared guard state) and is not caused by this branch. No new failure.

### 2b. Tracy / timeline spans (commit 0bb1b87b1)
Three spans, each one load when nothing records. They become Tracy zones in the `tracy` exe (PROFILER-WIRE-1: timeline spans are
zones) and Chrome-trace spans with `VICTORY_TIMELINE`:
- `write watch: GetWriteWatch`: the kernel call alone, ended right after it;
- `write watch: waiting to hold the range`: `Asking::hold` in `writes_with`;
- `write watch: asking now (writes_now)` / `write watch: point asking (writes)`: the whole entry.

The existing span `submit: asking the write watch, beside` already marks the submission's own asking. Together with the twin's
`lock wait:` zones (PROFILER-WIRE-1), the capture shows:
- which holder each twin entry waited on;
- whether the submitting thread or the ahead thread paid;
- whether a present waited behind it (critical path).

### Why 257 us and not 0.166 ms (measured, not guessed)
MEASURED now: kernel ~107 us per heap asking (5.23 / 48.8) against 257 us per entry (6.53 / 25.4), so about 60% of the entry is
outside the kernel. The census splits that into kernel, hold waits and journal / noting.

What the counters cannot settle:
- **Why one kernel call is long:** an IPI / TLB round of the reset, or preemption. The census has a contention column and a
  histogram. Telling them apart needs:
  - a **WPR capture with CPU sampling + context switches (CSwitch / ReadyThread)** on the asking thread; or
  - **`tools\stacksample.py`** (`prof.py stacks`) stacks landing in the kernel's write-watch / TLB-flush routines.
- **Where the hold waits come from, and whether a frame waits for them:** the **Tracy** zones above, on a timeline.

## 3. Contract frame
- **CP-A25** (the title's CPU writes before a submit are visible to that submission's GPU work). Every cut keeps it: an asking, or
  a proof that nothing was written, after each submit and before the work that reads the bytes runs.
- **MEM-A29 / A30, LD-A1:** the title's view of its memory is unchanged by any cut here. Askings only read and reset dirty bits.
- **SILENT:** how often the console's own path learns of CPU writes (the console has no write watch; the GPU reads the same
  memory). Coalescing askings changes nothing title-visible while CP-A25 holds.

## 4. Part 2: the cuts, ranked (design; none built yet)

**Why none is built.** The brief says to build only what part 1's code reading proves valid AND profitable. The CODE reading proves
several cuts valid, but their profit depends on numbers only the census gives:
- REPEAT and OVERLAP, for (a);
- never-written / read-only MB, for (b);
- the hold-wait share, for (d1);
- the twin's share of the 48.8 heap calls.

Building blind would repeat what the user called optimizing the wrong part. The 01:40 decision also puts the capture first. Each cut
below is a small commit once the census line is in.

All cuts are values of one switch, `VICTORY_WATCH_ROUTE=` (none yet; default 0).

| rank | cut | valid by (CODE) | rule kept | must-fail test (a store the cut would miss) | expected ms / frame against base3 | thread |
|---|---|---|---|---|---|---|
| 1 | **d1 `hold`: finer holds.** Existing `VICTORY_ASK_FINE=1` ([trustno1 #207](https://github.com/trustno1-coder/VIctory-NVIDIA/issues/207), ported; never judged on base3) makes `ask_ahead` / `ask_rest` hold only their spans, so a twin entry over other ranges does not wait for the whole submission's asking. If the twin overlaps the submission's spans (the descriptor heap lies in the twin's range), it still waits: then d2 or a. | `hold_spans` takes all spans at once (no deadlock); an asking's answer is still noted under its hold | CP-A25 (each range is asked after the submit, under its own hold) | the existing hold tests; add one: a store between two overlapping holders' askings is noted by the second | up to the hold-wait share of 6.53 ms (GUESS 2-3.5 ms all threads); on the submitting thread, the host syncs' share (<= ~2 ms) | submitting + ahead |
| 2 | **a `journal`: one shared asking per boundary for the twin.** Today each host sync that is not covered (15 a frame) asks its pieces itself (`writes_now`, never from a standing asking). A host sync made after this submission's `ask_once` may take the journal's answer where the submission's asking covers the piece and was made after this submission's title submit. Per-consumer cursors already exist (the twin's `after` numbers). Never across a boundary: an answer from an asking older than the submit is refused. That is why `writes_now` exists (watch.rs doc: "may be older than a write made since"). | journal numbers (`note_found`), `answer_ahead` plus an epoch check against the title submits seen in `queue` | CP-A25 | asking, then a title store, then the title submit, then the twin sync: the sync must ask again (the asking is older than the submit); a canary sync every Nth time asks anyway and compares | the REPEAT ms of the twin rows (census). GUESS: 0 if the submission's spans do not cover the twin's pieces; up to ~1.6 ms submitting (15 x 107 us) if they do | submitting |
| 3 | **b `owned`: ask less address space.** The twin asks its used chunks (176 MB). Never-CPU-written and read-only blocks go to a cheaper detector: `PAGE_READONLY` on those 64 KiB blocks (the guards machinery, `watch::guard`). The first store faults, re-arms asking for that block and is noted as written. Admission per block: asked / guarded / owned / skipped, unaccounted 0. | the guards exist and report a write by fault; kernel cost is about linear in range (part A) | CP-A25 (a guarded block that faulted is asked before the submit; one that did not fault was not written) | a store into a guarded, never-written block between two syncs must be copied at the next sync | kernel ms x (never-written + read-only MB / asked MB). GUESS: if 80% of 176 MB is never written, ~80 of each 107 us: ~2 ms all threads, ~1.2 ms submitting, minus faults (~10-30 us each) on blocks that wake | submitting + ahead |
| 4 | **c `seen`: semantic elimination.** Bytes whose writer we already see need no asking: our own kernel-side writes (`watch::wrote`), copy-back landings, DStorage landings, title stores we intercept (`titlewrite`). `owned()` already answers memory of ours (`writes_with`). The candidate is the twin heap's descriptor heap, but only if every descriptor write passes our hooks. NOT proven: the title writes descriptors as plain memory, so probably not. Each population needs its proof and a canary that asks every Nth frame, with a positive control (a planted store must be found). | valid only where a hook sees every writer | CP-A25 | a planted plain-memory store into the population; the canary must report it LOST if the hook missed it | unknown until the census names who writes the descriptor-heap pages; GUESS 0-1 ms | any |
| 5 | **d2 `ahead-only`: the host sync never asks.** The ahead thread already syncs at each title submit. A host sync would wait for an ahead sync begun after its stamp instead of asking itself. Today only 6 of 21 are covered (twin line: 15 made, 6 covered). | the cover rule (heap_twin `covered_now`) is the twin's own code: **not mine to change here** (twin owner / TWIN-EXACT-2) | CP-A25 (the ahead sync began after the title submit) | the existing cover tests | up to ~3.8 ms off the submitting thread, but it adds a wait for the ahead thread | submitting |

Not proposed: `VICTORY_ASK_FAST` (find without reset, reset behind). MEASURED ~+3 ms a frame on its own arm; it stays present and off.

## 5. The ONE arm MAX launches (census + capture)
- **Arm:**
  - base3's settings, on the integration exe with this branch merged; for the capture, the `-tracy` exe from `prof.py build`;
  - plus `VICTORY_WATCH_CENSUS=1` and `VICTORY_TWIN_HOME=ranges+offsets` (no behaviour change; arms the population split);
  - count only: one launch, freecam pose, ~2 min after load;
  - `prof.py tracy` for ~10 s at the pose; `prof.py stacks` if WPR is not available;
  - no baseline arm (base3's ledger numbers stand).
- **Lines that judge it**, from two consecutive windows after load:
  1. `write-watch census per frame`:
     - FIRST check `unaccounted 0` and `OBSERVED (GetWriteWatch calls counted at the call N = noted N`. If either fails, the census
       is broken and nothing below counts.
     - the rows `point: heap_twin`, `submission ask_rest`, `submission ask_ahead`, `point: shadow.rs`, with calls, MB, ms and
       threads;
     - the heap_twin row's `entries ... = kernel X + waits to hold the range Y + the rest Z` (why 257 us);
     - REPEAT / EMPTY / OVERLAP per row;
     - the population list (never-written MB and ms).
  2. The twin's line `kernel askings touching the heap` against the census's `askings touching the twin heap` (independent
     cross-check).
  3. The Tracy capture:
     - the zones `write watch: waiting to hold the range` and `write watch: GetWriteWatch` on the submitting thread;
     - whether the frame mark (present) waits behind them;
     - the ahead thread's zones beside the frame.
  4. prep_split `kernel_asks` (unchanged, for continuity).
- **The census's own cost:** NOT measured.
  - interval bookkeeping under one mutex per asking (~850 a frame);
  - each heap asking also walks its 64 KiB blocks (at most 2,816).
  - GUESS: well under 1 ms a frame, and outside the kernel timing.

  This arm's frame ms are not a perf verdict.

## 6. Then (after the census line and the capture)
- **If the hold waits are large:** cut 1 is an existing switch, so first a paired ABAB in one launch, `VICTORY_ASK_FINE` 0/1, with
  the census on.
- **If REPEAT is large on the twin rows:** build (a).
- **If never-written MB is large:** build (b).

Each build comes with its must-fail test, the census's admission line and a capture for the verdict.

## 7. Not verified
- Every number marked GUESS in sections 0 and 4. No census run or capture has been made.
- Whether the twin's pieces overlap the submission's asked spans; this decides d1 against d2 / a.
- The census's own overhead.
- The spans under the `tracy` profile: `cargo check -p victory-gpu --release --features diagnostics` passes (check5.log, exit 0),
  but the `tracy` profile build is not done here; that is the train's `prof.py build`.

## Sources used
- Code graph: `graphify explain watch.rs::kernel_written` for every caller.
- Code: read at the sites named above.
- Logs:
  - run 20261206-204446 (base3): twin, twin-sync and prep_split lines;
  - TWIN-UPLOAD-1 part A (tileproof-twin.txt);
  - PROFILER-WIRE-1 note (spans are zones).
- Kit: not opened. The question is our own askings of Windows, which the title cannot see. The contract rules are cited from
  docs/contracts (CP-A25, MEM-A29/A30, LD-A1).
- Exa: not used. The IPI cost of a resetting GetWriteWatch is already measured in this tree (askfast.rs header), and no web source
  gives this game's split.

---

## Part 2 built (branch `max/write-watch2`, rebased on integration 4adce7609; 2026-12-07 ~02:3x)

### The census that set it (MEASURED, run 20261206-214554)
Arm: census, exe 7d34f58bb, base3 config, shop pose. I read the clean line at 19:48:34 UTC (116 frames), which is earlier than the
19:49:44 line that overlapped the stack sampling window. The numbers agree within a few %.

| row | calls/frame | MB/frame | kernel ms | EMPTY | REPEAT | thread |
|---|---|---|---|---|---|---|
| point: heap_twin | 25.0 | 4,381 (the whole heap each) | 4.53 (avg 181 us) | 14.3 | 17.3 (13.1 of them empty) | submitting 15.0 (2.11 ms) + twin ahead thread 10.1 (2.42 ms) |
| submission ask_ahead | 139.8 | 1,298 | 1.92 | 92.0 | 70.2 | submitting |
| submission ask_rest | 114.4 | 236 | 0.44 | 93.8 | 77.4 | submitting |

The heap_twin entries add up as wall 7.65 ms = kernel 4.53 + hold 0.68 + rest 2.44.

Stack profile (census-20261206-214916, 2,244 samples of `victory-submit`, shares, not ms):
- NtGetWriteWatch is the leaf of 12.2%:
  - twin sync, heap_twin.rs:3650 -> `writes_now`: 6.3%;
  - `ask_once` -> `ask_ahead` -> `ask_run`: 4.3%;
  - the rest: ~1.6%.
- `journal_now`'s list for the twin's whole heap: 2.8% more (2.1% of it in Vec growth).

So the twin's host syncs and the submission's own askings are on the submitting thread.

**Does the submitting thread wait for the twin's ahead thread?** Yes, a little (MEASURED, stack shares under `heap_twin::sync` on
`victory-submit`):
- 1.0% of samples in `Mutex::lock_contended` at heap_twin.rs:2928 (`SYNC_LOCK`, held by the ahead thread's sync);
- 1.1% in `Asking::hold` (watch.rs:617);
- against 6.5% in its own kernel asking and 2.8% in `journal_now`.

So the twin's cost on the submitting thread is mostly its own asking, not waiting for the ahead thread. Shares, not ms.

### The cut: `VICTORY_WATCH_SHARE` (launch time; `0` default = today; `1` share; `check` = correctness arm)
One kernel asking per write epoch serves every consumer of a submission. Site: `watch.rs::kernel_written` (~L714, the funnel of every
resetting asking; the old body is now `kernel_written_asked`). Before asking, `share::before(first, last)` decides:
- **Shared** (no kernel call; the caller gets "nothing new" and answers from the journal, exactly as for an empty kernel answer). This
  needs all three of:
  1. the thread prepares a host submission whose title submit stamp is known and not held by a title wait;
  2. every 64 KiB page of the range was asked, with reset and with its answer noted, by an asking that BEGAN after that stamp;
  3. no write of ours to title memory came after that asking began.
- Otherwise the kernel is asked, as today. The asking then records its begin time over its pages (`share::asked`), only when its
  answer is `Some`, which its caller notes under the range's hold.

**The epoch, in our code (file:line in this branch):**
- Stamp: `queue/behind.rs::put` L~191, `crate::descriptor::sync_clock()` when the title put the lists in the line (its
  ExecuteCommandLists, after its stores).
- Set on the preparing thread: `queue/behind.rs` L510 (`share::preparing(if held { 0 } else { stamp })`) beside
  `heap_twin::preparing_needs`; reset to 0 at L517.
- Joined entries take the max stamp, which is stricter.
- Every other thread has need 0 and never shares: the twin's ahead thread, helpers, title threads.
- The submitting thread runs behind the title. Title threads keep storing while we prepare, and those stores are AFTER the stamp:
  CP-A25's freedom says submission k need not see them. They stay dirty in the kernel (nobody reset them) and the next asking that
  is not shared finds them. A share for a later submission k+1 needs an asking begun after stamp k+1. Title stores before stamp k+1
  were either reset-and-noted by such an asking, or that asking does not exist and the range is asked.

**Where the journal is the only holder of a dirty bit.** Every resetting asking (`kernel_written_in` with `How::Reset` / `Both`)
clears the bits it reports. From then until its caller's note (under `Asking::hold`), the answer lives only in the caller's Vec.
After the note, it lives only in `Journal::written` / `EPOCHS`: one number per 64 KiB page, never trimmed, only moved between map
and table by `epochs_follow`.

The share reads the journal from inside `kernel_written`, whose caller holds the range. So every asking that recorded cover over
these pages has finished noting.

**Rules kept (each with a test that must fail when broken; `watch::share::tests`):**

| rule | contract | test (must fail if broken) |
|---|---|---|
| (a) a title store between two askings is never lost | CP-A25 duty, WT-A19 | `an_asking_before_the_stamp_shares_nothing` (began <= stamp refused, strict); `two_consumers_share_one_asking_and_a_later_store_is_found` (real write-watched memory: a store after the shared asking, then a new stamp, must be asked again and found) |
| (b) every title-controlled boundary keeps its asking | CP-A25, WT-A19 (asking after the submit begins), GX-A17 / CP-A2 (a list held by a title wait: the asking belongs after the wait) | `held_or_not_preparing_never_shares`; the real-memory test's last step (need 0 refuses). Map / Unmap: SILENT for this title memory (no Map on the console for its own heaps); not a boundary we see; counted under "not preparing" |
| (c) an empty answer is never carried forward | CP-A25 | `an_earlier_answer_is_not_carried_forward`: the asking that served stamp S refuses S2 later than its begin, empty or not. Nothing stores "empty"; only begin times are kept |
| (d) a page another consumer's reset took reaches every consumer | WT (journal order) | the real-memory test: consumer A's asking resets page 1; consumer B, shared, still gets page 1 from the journal |
| our own writes | CP-A25, LD (our landings are title-visible writes) | `a_write_of_ours_since_the_asking_refuses`; real-memory test step `ours_now` -> Refuse::Ours. Hooks: `copyengine::ours_writing` at the start and at the drop of every route (copyengine.rs L862, L849; every title-memory write of ours goes through it, the `unnamed` catch at the two primitives included), and `watch::wrote` when the journal did not note (watch.rs L2202) |
| no gap | WT-A19 | `every_page_must_be_covered` |

Admission line, once every ~5 s: `write-watch share per frame (...)`:
- `kernel_written N = shared + asked: not preparing / held, a page not asked since the stamp, a write of ours since, check (would
  share) + unaccounted 0`;
- shared MB / frame;
- shares by caller (census labels);
- **positive control:** coverage records / frame (must be > 0 while askings are made).

**Check mode (`VICTORY_WATCH_SHARE=check`):** the same decisions, but the kernel is asked anyway and its answer used, so behaviour is
as today. The observer:
- At one title submit in four (`queue/behind.rs::push`, before the line's lock and before the stamp), a find-only GetWriteWatch over
  the 64 largest covered ranges records the dirty pages, with the asking number before it.
- At each would-share for a submission stamped after a record, each recorded page in the range must have a journal note above that
  number; one without is MISSED (must be 0).
- Must-fail: `the_observer_counts_a_page_no_later_asking_noted`, a seeded page noted before the record.
- The line also gives: would-shares without a record (unobserved), and pages the made-anyway asking found beyond the journal (writes
  after the stamp, allowed, not a miss).
- Not exact everywhere (U_Lim): a write between the record and the stamp is outside the record, and ranges beyond the 64 largest
  are not recorded. Both show as `unobserved`, never as 0 misses.

### Predicted saving per census row (GUESS, the arithmetic shown; the share rate is what the arm measures)
- heap_twin host syncs: 15.0 calls x 140 us = 2.11 ms kernel on the submitting thread. Share needs an ahead-thread asking begun after
  the stamp: likely, since the host runs ~a dozen title submits behind and the ahead thread asks ~10x a frame. It also needs no write
  of ours since: this is the risk, as steps of ours write title memory each submission. GUESS share rate 30-70%: **0.6-1.5 ms**, plus
  the noting avoided (~half of the 98 us "rest" per entry: up to 0.7 ms).
- ask_ahead: 139.8 calls, 1.92 ms. REPEAT 70.2 against the NEWEST title submit; the share needs only the submission's own, older stamp.
  GUESS 50-80% shared: **1.0-1.5 ms**, under the same "ours" risk.
- ask_rest: 114.4 calls, 0.44 ms; REPEAT 77.4: **0.2-0.3 ms**.
- Sum on the submitting thread: **~1.8-4.0 ms a frame** (GUESS). The upper end only if writes of ours rarely fall between the shared
  asking and the next submission.
- Against base3 39.8 / 36.0 ms: up to ~4 ms if the submitting thread is the critical path. The stack profile shows it is busy (only
  28.5% of its samples are waits), but no capture says the present waits on it.
- Not reduced: the twin's ahead thread (it is the source of the shared askings), helpers' point askings (no need stamp on helpers),
  and the twin's `journal_now` list of the whole heap per sync.

### Ranked, not built (with reasons)
1. **(4) the 808 journal-answered refresh entries (11.6 ms "rest" a frame, 14 us each).**
   - Code: `writes_with` -> `answer_ahead` is a journal read lock + `covers` (binary search) + a `range().collect()`.
   - 14 us points at lock contention (the journal RwLock against noting writers, or `EPOCHS` waits), not at the logic.
   - Thread split now in the census (`entries by thread`, this branch).
   - Not built: which lock it is needs the Tracy zones on a capture, and the refresh jobs are REFRESH-WAIT-1's (`wide_with`). I
     touched no line of shadow.rs.
2. **(2) the twin asks only what it will send** (its declared reads, not the whole heap). It needs the twin's spans per submission;
   that is heap_twin hand-back territory (TWIN-EXACT-2 is repairing it). Share (1) removes the same askings with no twin change.
3. **(3) one call for ask_ahead + ask_rest + the twin:** subsumed by the share (later askings in the same submission share the
   first's cover). Merging the call sites would also move the twin's asking ahead of its ordering waits: refused for now (I_Lim).
4. **`VICTORY_ASK_FAST`:** MEASURED ~+3 ms; not repeated.

### The ONE arm MAX launches
- base3 settings on the integration exe with `max/write-watch2` merged, plus:
  - `VICTORY_WATCH_SHARE=check` with `VICTORY_WATCH_CENSUS=1`, ~2 min at the shop pose; correctness first: MISSED must be 0, with
    the observer EXERCISED;
  - then, in the same launch if the live line allows, or the next one, `VICTORY_WATCH_SHARE=1` with the census and a Tracy capture
    for the ms.
- If only one launch is possible: `=1` + census + `VICTORY_TWIN_CANARY=1` (the twin's byte-level observer: LOST must be 0).
- Lines that judge it:
  1. `write-watch share per frame`: unaccounted 0; positive control > 0; shared / frame by caller; the refusal split (how much "a
     write of ours since" costs).
  2. In check: `MISSED 0`, records > 0, judged pages > 0.
  3. Census rows heap_twin / ask_ahead / ask_rest: calls and kernel ms on the submitting thread against 15.0 / 2.11, 139.8 / 1.92,
     114.4 / 0.44.
  4. Twin canary `LOST 0.00`.
  5. Frame ms against base3 only with a capture (profiler rule).

### Address-space calls beside the asking (MAX 02:2x, the contributor Zeo's R1 lead; external claim, not ours)
- **Question:** do our other address-space calls run while a GetWriteWatch is in the kernel, and does the asking slow down then?
  The calls are VirtualQuery / NtQueryVirtualMemory / VirtualProtect / NtProtectVirtualMemory on the same allocations; helpers show
  them as leaves in late2-20261206-215505.stacks.txt.
- **What the existing data can say:** nothing about simultaneity. The stack files are aggregated per thread: each pass suspends all
  threads, but the file keeps no per-pass co-occurrence (U_Lim of the file format, not of the sampler).
- **Built (cheap): a census column.** Each asking row now has "while an address-space call of ours was N calls X ms (avg A us
  against B us for the rest)".
  - Fed by the timeline's import hooks (`timeline/hooks.rs::measured`: VirtualProtect / VirtualQuery / VirtualAlloc / VirtualFree;
    every crate of the exe binds its imports there), flagged at the asking's start or end.
  - It needs `VICTORY_TIMELINE` armed (diagnostics exe). Otherwise the line says "seen by the timeline hooks 0 (NOT OBSERVED ...)",
    never a clean zero (test `the_address_space_column_says_when_it_saw_nothing`).
  - Calls outside our import table are not counted: ntdll's Nt* called directly, and the title's own calls.
- **Built (MAX 22:29 request, commit 6b876c887): the guards' own calls, with the census alone.** prot.rs `region()` (VirtualQuery,
  the ~540 a frame of guard hold/drop) and `protect()` (VirtualProtect) call `census::guard_call` around the kernel call. Each
  asking row adds "while a guard VirtualQuery/VirtualProtect (prot.rs) was N calls X ms (avg A us against B us for the rest; of
  them on the same allocation M calls Y ms)".
  - "Same allocation" = the guard call's address is inside the asked range, or both lie in the twin heap's one reservation. A guard
    call in another part of the same non-heap allocation counts as "other": an undercount of "same" (I_Lim: that would need an
    AllocationBase per asking; say so if it matters).
  - Only the latest-begun guard address is kept: with two guard calls in the kernel at once, the other's allocation is not judged
    (I_Lim, cheap to keep that way).
  - Positive control: "guard VirtualQuery/VirtualProtect calls seen (prot.rs, positive control) N"; 0 prints NOT OBSERVED.
  - Tests: `the_address_space_column_says_when_it_saw_nothing` (extended), `a_guard_call_counts_as_same_allocation_only_when_it_is`
    (must-fail cases: outside the range with no heap, outside the heap, asking outside the heap).
  - Not part of the share build (`VICTORY_WATCH_SHARE` unchanged). Cost when the census is off: one load per guard call.
  - The two answers the column gives: (1) how often our askings overlap our own guard calls; (2) whether those askings are slower
    (avg against the rest). Both MEASURED only after the census arm; nothing measured yet on our rig.
- **R1 itself:** not built, per the brief. AMERICAS-REVIEW-1 locates its target in our tree.
- **Zeo's A1 negative** (a prior clean observation is invalidated by CPU writes and by ordered deferred copies) is the same as hard
  rule (c) here. The share never keeps "clean": it keeps an asking's begin time only, judged against each submission's stamp.

### Tests (part 2, through tools\lock; logs W\logs\write-watch-1\)
- test9.log (`watch:: heap_twin copyengine queue::`, single-threaded, release): 457 passed, 7 failed.
  - Four are the base failures of base3.log: verfast x2, hotback, semroute.
  - `heap_twin_admission_obeys_effective_late_submission` is the known stale base failure (WORKBOARD 20:30 / 21:18 / 21:26).
  - `what_is_not_done_beside_the_guards_is_counted` is order-dependent; it passes when run narrow (part 1).
  - `lowprivate::per_copy_askings_in_a_reservation_answer_from_the_flushs_one_walk` is order-dependent too. It passes alone and with
    its whole module (test10.log: 1/1 and 12/12). It fails only in the wide set, where other tests' journal entries sit at reused
    addresses. The share is Off in tests, so `kernel_written` takes the old body.
- check9.log: `cargo check --features diagnostics` exits 0.
- Queued: max/write-watch2 6b876c887 (merges cleanly into integration c8e6f3821; merge-tree).

### Not verified (part 2)
- Every share rate and saving: GUESS until the arm.
- Whether every title-memory write of ours passes `copyengine::ours_writing`. The comment there says the two primitives catch
  `unnamed`. Not checked route by route (U_Lim); the check mode and the twin canary are the observers.
- The observer's cost in check mode: up to 64 find-only askings per 4th title submit (GUESS 0.5-2 ms a frame). It is a
  correctness arm, not a perf one.
- Refresh-helper waiting: REFRESH-WAIT-1's; not touched.

Sources: census lines and stack file above (stackagg), code graph (`kernel_written` callers), contracts CP-A25 / CP-A2 (CP.md), WT-A19
/ A7 (WT.md), GX-A17 (cited there). Kit not opened (host-only askings; rules from docs/contracts). Exa not used: the dirty-bit
semantics are the host's own and already measured here.
