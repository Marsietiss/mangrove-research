# MAX-PERF3500-1: [trustno1 #3500](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/3500) (SackDipo) ported behind switches, test-first (2026-11-30)

Source: [trustno1-coder/VIctory-NVIDIA PR #3500](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/3500), author SackDipo, 3 commits on v2026.11.29.05 (bb87b6f4b, 8ccb86d20, 04dd7bc42), read-only
(gh api + `git fetch ... pull/3500/head`). Scout: scout-applied\2026-11-30_0312_scout.md item 2.
Base: exp/max-batch4 9464a134c (worktree build-max-batch4, untouched). Port: branch **exp/max-perf3500**, worktree **build-max-perf3500**, own target dir.
No game launched, nothing pushed, no exe built.
Our history shares no commit with the fork (Mangrove line), so each change was ported by hand, not picked.

## 0. PR claim vs our numbers (read before judging)
- PR [A, author logs, RTX 4060 8 GB, 6 cores, .01/.02, not re-measured on .05]: submitting thread waiting for the submission lock 33.4 -> 0.0 ms/frame,
  free roam ~108 -> 50-66 ms. Most of that is FENCE_NARROW on a tree where a blocking fence wait settled every flight under the lock.
- **Ours, read from our own logs at the heavy spot (runs 20261130-002325, -002801, -003200, -021007, max-lean / max-stretch):**
  - waiting for the card in settles because of "a blocking fence wait": **0.0-0.3 ms/frame**. Settles for that reason: **0.0-0.2 a frame**.
  - submitting thread "waiting for the submission lock": **0.0-0.5 ms/frame**. Lane thread (copystat): **~2.2 ms/frame**.
  - The big settle wait is "lists in the air" (the 32-list cap, `VICTORY_LATE_WAIT_LISTS=32`): **14-17 ms/frame**. No part of #3500 touches it.
- **So the PR's headline (33 -> 0 ms) does not transfer.** Our title hardly ever blocks on a fence with a null event in free roam, and when it does,
  the settle costs under 0.3 ms. The ceiling for FENCE_NARROW here is about 0.3 ms/frame, which is under our noise (~1 ms). WROTE_PARTS is the
  only one of the three with a plausible CPU-prep effect here (refreshes ~12 ms/frame of the ~25-30 ms prep). LIST_BELOW_SUBMIT is a no-op on our tree (s2.2).

## 1. Kit check (GDKX 10.0.26100.9661; KIT = `[kit-docs-root]/`)
What the console promises (paraphrased; see also GDKX-GENERAL-FINDINGS 1.1/1.4/1.5 and MAX-FENCE-1 s1):
- A blocking fence wait (SetEventOnCompletion with a null handle) only promises to return once **that fence** has reached the value.
  Nothing about other queues or other flights. (`[kit-ref:c858d1b6]`, Remarks.)
- A queue signal sets the fence when the queue reaches it; Signal2X's bottom-of-pipe params choose cache flushes, top-of-pipe params are ignored.
  (`[kit-ref:01c00101]`.)
- Ordering between GPU work exists only through fences/waits (end-of-pipe/end-of-shader writes, wait packets that poll memory). A release
  that flushes caches before the fence write is what makes data visible at the fence. (`[kit-ref:3f277511]`, fences and RELEASE_MEM sections.)
- Fence write-back memory is GPU-uncached so end-of-pipe writes are visible to the CPU at once. (`[kit-ref:2ab7229e]`, memory-type table and PAGE_GRAPHICS_NOCACHE note.)
- CPU writes to graphics memory are not versioned: the GPU reads memory when it runs, so a CPU write is seen by work that runs later; the
  title alone keeps writes off bytes in use. (`[kit-ref:0238014e]`, as in MAX-FENCE-1 s1.)
- Submission order: lists on a queue run in the order executed; no flush at ExecuteCommandLists boundaries (GDKX-GENERAL-FINDINGS 1.1/1.5;
  `[kit-ref:a0fa9fb2]`, Remarks: asynchronous execution keeps later queue work behind an open list).
- Native graphics page size is 64 KB (also 2 MB); 4 KB is the CPU/kernel page (`[kit-ref:2ab7229e]`, page-size lines). The kit says nothing about a host's write tracking granularity.

Per change:
| Change | Keeps the contract? | Why | Kit path |
|---|---|---|---|
| FENCE_NARROW | **yes** | The wait returns exactly when the fence reaches its value, which is the whole promise. With the relay, our landing thread sets a queue's fence only after it has merged every flight before that signal into title memory (`host.rs` relay_land: card copies, PC copies, then "read-backs, telling the title" in line order; signals go behind flights via `late_signal`). `fence::set` stores with release order and wakes waiters, so a woken waiter sees the merged bytes. The old settle also waited for flights *after* the signal; the console never promises that. Queued work still goes to the card first (`queue::before_sync` kept). If the value is not reached in 250 ms the old settle runs, then the old 250 ms wait. | seteventoncompletion_public.md; signal2x.md; [kit-ref:3f277511] |
| LIST_BELOW_SUBMIT | **yes (silent)** | Thread priority of our translators. Translation results are joined in submission order regardless of which thread ran first; the kit has nothing on host threads. | silent (executecommandlists.md covers queue order only) |
| WROTE_PARTS | **yes** | Our own writes of title memory (the title's buffer copies done at submission) must be seen by later lists, whole. Each 4 KiB part a write touches is named (tested for every byte, s3), so the refresh that follows copies all written bytes again; parts the write did not touch keep their earlier due state. Granularity is ours (the kernel's 4 KiB answers already use the same parts, `VICTORY_PAGE_PARTS`, on by default). | [kit-ref:0238014e] (no versioning); [kit-ref:2ab7229e] (pages); silent on tracking |

## 2. What was ported (exp/max-perf3500)
Credit in code comments and commits: "After trustno1-coder/VIctory-NVIDIA#3500 (SackDipo)".

### 2.1 FENCE_NARROW: live switch `fence_narrow` (`VICTORY_FENCE_NARROW`, choices 0/1/alt, **default 0 = old path**)
- PR: launch-only, on with the relay. Ours: **made live** (crate::perf, F8 menu, control port `set_switch fence_narrow 1|0|alt`) so one session
  can A/B it; the env var still sets it at launch. Deviation from "live only if the PR makes it live", chosen because a live A/B costs one launch.
- `fence.rs`: the null-event path of `set_event_on_completion` now calls `block_until(fence, value, narrow, 250 ms, settle_for_fence, fence_waited)`.
  narrow = `host::relay() && perf::fence_narrow()`. Off: settle, then up to 250 ms (byte-identical behaviour). On: up to 250 ms for the value, no
  settle; if not met, the old settle and the old 250 ms; so it never fails sooner than before. Time stood is added to
  "a blocking fence wait" in the waits line (`host::fence_waited`), as the PR does.
- **Already in our tree:** the PR's `fence::written` wake (WakeByAddressAll for blocking waiters): every fence move in our tree goes through
  `fence::set`, which already wakes them. Not needed. Also related, not the same: `settle_unlocked` (#1802, live, off in the launcher) makes
  the settle wait without the submission lock; FENCE_NARROW skips the settle altogether.
- No structural conflict with our submit lane (before_sync drains it first, as before), relay, map_decouple 3 or guard split (none are on this path).

### 2.2 LIST_BELOW_SUBMIT: `VICTORY_LIST_BELOW_SUBMIT=1` (launch-only, as in the PR: priority is set at thread start; **default 0 = old path**; the PR's default is on)
- `cores.rs`: `SUBMIT_PRIORITY` (above normal, now also what `queue::behind` sets for `victory-submit`), `below_submit` (the PR's rule), and
  `keep_list_worker` used by `list/thin.rs` translators: their CPU sets as before and, with the switch, a priority one below the submitting thread unless already below.
- **Already in our tree, by construction:** our translators set no priority (normal) and `victory-submit` runs above normal. The PR's problem
  case (`VICTORY_HELPER_PRIORITY=1` raising translators to the submitting thread's level) has no counterpart here; we have no
  `VICTORY_HELPER_PRIORITY` / `VICTORY_LIST_PRIORITY`. With the switch on, the log says `was=0 now=0 submit=1` and nothing changes. It is a
  guard for a future change to either priority. Expected effect: none. Not ported from the same commit: `VICTORY_THIN_THREADS=auto`, SWEEP_ASIDE, REFRESH_INLINE, planning split (not asked).

### 2.3 WROTE_PARTS: live switch `wrote_parts` (`VICTORY_WROTE_PARTS`, 0/1/alt, **default 0 = old path**; the PR's default is on)
- PR: OnceLock env. Ours: live (it is read per call), same reason as 2.1.
- `watch.rs`: `wrote` marks `parts_met(page, at, len)` (the 4 KiB parts the write met) instead of `WHOLE`, on its own pages and on the same
  pages shown at other addresses (`elsewhere`, whole 64 KiB views at both ends). `parts_met` is the PR's function.
- Our tree already had everything around it (journal parts, `parts_written`, `VICTORY_PAGE_PARTS` default on); the only difference was this one
  call site. With `VICTORY_PAGE_PARTS=0` the journal ignores parts, so WROTE_PARTS is then a no-op.
- Related, not the same: `keep_ahead` ([Vice-Tay #388](https://github.com/TaynanGT/Vice-Tay/issues/388)) keeps pending refreshes beside a write; WROTE_PARTS changes what the next refresh copies.

## 3. Tests (targeted, in build-max-perf3500, BUILD-HOLD around each cargo, low priority)
Commits (author Marsietiss, on 9464a134c): **136bb48d0** LIST_BELOW_SUBMIT, **f65bf222b** WROTE_PARTS, **879f81bbd** FENCE_NARROW (head).
`cargo test --locked -p victory-gpu --lib`, debug, CARGO_TARGET_DIR = build-max-perf3500\target, `start /low`, BUILD-HOLD 03:29-03:30 and 03:34. Logs:
build-max-perf3500\perf3500-test-1.log (first try: SWITCHES array size not bumped, fixed) and perf3500-test.log.
- Non-timing set (`watch::parts_tests cores::tests perf::tests host::modmenu` + the two old fence tests): **64 passed, 0 failed**. New among them:
  - `watch::parts_tests::a_write_of_ours_meets_only_its_parts` (the PR's cases).
  - `watch::parts_tests::every_byte_a_write_of_ours_touched_is_in_a_named_part` (4,000 random writes across 3 pages: each touched 4 KiB part named, no untouched part named = no lost writes, no extra copies).
  - `watch::parts_tests::a_partial_note_keeps_earlier_parts_due` (a partial note after a kernel answer or a whole-page note keeps the earlier parts due).
  - `cores::tests::translators_are_put_below_the_submitting_thread` (the PR's cases; never at or above submit for submit -1..2; ours unchanged).
  - `perf_switches_match_their_module`, registry test: the two new live switches registered with 0 first.
- Timing tests, each alone with `--exact`, all **ok**: `fence::tests::a_wide_fence_wait_settles_first` (switch off = one settle first, as before),
  `a_narrow_fence_wait_waits_for_its_value_alone` (no settle; woken by the set; the setter's write before the set is seen),
  `a_narrow_fence_wait_settles_once_it_has_stood` (fallback settle exactly once; gives up no sooner than the old path),
  `a_narrow_fence_wait_is_met_by_an_earlier_value_in_order` (ordering kept for values set in order).
- Not run: the full victory-gpu suite (left for a gap with no queued runs), the middle commit on its own (it compiles by construction: it has
  only the wrote_parts registry lines), no exe.

## 4. Judge (one session, lean build preferred; needs an exe from a later batch build)
- Spot (-2058.00, -5257.83, 5.99), heading 0, hold 120; clock 12 right before sampling; walk-before-sample sampler (J/L tap + 2.5 s, `sample3.py`);
  matched draws (us/draw if draws differ >5%). Launcher = batch launcher + `VICTORY_LIST_BELOW_SUBMIT=1` (only to see its one log line).
- Phases (live, 8 s settle after each flip, >=4 samples each, 3 cycles): A wrote_parts 0, B wrote_parts 1, A, B, A, B; then fence_narrow 0/1/0/1 with wrote_parts at the better value.
- Per state record: ms/frame (median), preparing ms, `split_refreshes_ms`, refreshes ms and "flushes" from the "preparing per frame" line,
  "waiting for the submission lock" (submitting thread) and the lane's copystat lock wait, "a blocking fence wait" (settles/frame and ms/frame).
- Answers and when they come: wrote_parts shows in the refreshes ms of the "preparing per frame" line within the first 5 s line after the flip.
  fence_narrow: in the OFF phases read "settled for ... a blocking fence wait" first: **if it is <=0.3 a frame (as in all four logs read), the
  frame time cannot show it; judge it by the counter only (settles for fences -> 0, ms stood the same) and keep it off unless a scene with many
  blocking waits (loading, cutscenes) shows a gain.** STOP-RUN once 3 cycles of wrote_parts are in and the fence counter is read.
- Keep rule: both ON samples beat both OFF by >=1 ms at matched draws, and no stale-picture symptom (copies/write tracking: the user checks
  stretched people/cars and flicker; WROTE_PARTS touches write tracking, so it needs the user's eyes before any push).
- Expected: wrote_parts 0-2 ms of prep (the PR gives no separate number for it); fence_narrow <=0.3 ms; list_below_submit 0.
