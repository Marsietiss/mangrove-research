# COPY-REGRESS-REVIEW-1: independent review of max/copy-regress ea291ee14 (Opus 5.5, acct 2, 2026-12-08 00:28-00:5x)

No game launched. Nothing committed to the branch under review.
Scope: `git diff c9cdfc51f ea291ee14` (12 files), judged for the larpmem3 launch together with larpmem2's switches, VICTORY_LARP_PIECES_ONE_COPY=1 (max/stretch3 7c2c7b1de) and, per MAX's 00:4x line, LARP_READ_RESET=1 and TEX_EVENTS=1. ea291ee14 is already merged in integration 422eab4f8 (`git merge-base --is-ancestor`). Its merge with 7c2c7b1de is clean (`git merge-tree`, no conflicts).
Labels: MEASURED (a log line or a test run, named), CODE (file:line at ea291ee14), GUESS.
Sources:
- graphify-code: asked for `pieces_hook` / `install`. No node; the snapshot predates the module. After that, files were read by path in the scratch worktree.
- graphify-notes: not asked. The brief named the notes, and they were read by path.
- Kit: through `docs/contracts` (CP-A25, CP-A14, LD-A1) only. No kit file was opened, because nothing title-visible is new beyond those rules.
- Exa: not used. No driver or D3D12 question came up.
- Larp: `ref\larp-scout-20261207\crates\larp-gpu\src\bufobj.rs` 1-50 and `wcheap.rs` 380-470.
- Scratch tests: run through tools\lock in `W\build-copy-regress-review`. Logs: `logs\copy-regress-review-test1.log` and `-test2.log`.

## Verdicts
| switch | verdict | why (short) |
|---|---|---|
| `VICTORY_FINALS_PARTLY=journal` | **RUN** | A skip needs a final part this copy took in its generation (the same rule as `1`). Its check (1 in 16) stays armed. Everything else is the old path. Findings: P2 only (F3, F4). |
| `VICTORY_UPLOADED_TAKE=journal` | **RUN** | A take is the old path. A range left out of this submission's asking can never be answered "nothing new" by the journal (watch.rs:2720 `covers(&j.ahead)`). I could not break it. |
| `VICTORY_UPLOADED_BORROWED=1` | **RUN WITH CHANGES** | F1 (P1, proven by a failing test): a borrowed creation over a still-booked borrowed object leaves the old object's generation, so the copy keeps SKIPPING while the title rewrote the bytes. Fix: 5 lines, tested (patch below). F2 (P1, process): it widens the class that holds per-draw constants and bone matrices in the same launch that judges STRETCH-3. |
| `VICTORY_HEAP_NO_STEPS_CARD2=hull` | **RUN** | A twin placement is in place, so its refresh copied nothing before either (shadow.rs `update_inner`: `place.is_some()` returns 0). The only card-plan readers of those steps (`copied_read`, `elsewhere`) ignore position and now read a superset. The `usize::MAX` index reaches only `.get()` and `contains`. P2: no observer that the plan read a hull (F5). |

## 1. Stale or wrong bytes?
### FINALS_PARTLY=journal (CODE shadow.rs 9484-9545 `update_window_journal`)
- **The skip is limited to what was taken.** Only `PartKind::Taken` is skipped. `finals::plan` gives Taken only when this copy's takers hold the part in the range's current generation (finals.rs `plan_with`, 398-421). Every other part, with adjacent parts joined, goes through `update_old`, which is the old path. A part becomes Taken in one of two ways:
  - (a) V_FIRST through the old path (finals.rs `refreshed`, 738-743, unchanged);
  - (b) this route's `note_taken` after `update_old` went over the part (shadow.rs 9515, 9531-9537).
  So "taken" means "went through the old path once in that generation". That is FINALS=1's definition (F3 is its caveat).
- **Busy cases.** Busy copies (shader writes, pending ranges, ahead marks, card-left bytes, held ranges: `window_busy`, shadow.rs 9361-9368) never reach the route. These are the same conditions `update_around` leaves out, so the route never notes a part that the old path skipped as busy.
- **Pre-checks.** `window_unasked` stays false: it is `window_live()` only (pagerwin.rs 179-182). So window copies keep the submission's asking and the journal pre-check, as in larpmem1.

### UPLOADED_TAKE=journal (CODE shadow.rs 9149-9195, 9203, 9220-9258; uploaded.rs 688, 695-730)
- **A take is the old path.** The copy goes through `update_old` / `update_finals` over the refreshed range. The copy is noted as holding only that range (`covered`). A later skip needs both the generation and `covered ⊇ refresh` (uploaded.rs 688), which is stricter than `whole`.
- **The race I tried: the verdict changes between the asking and the pre-check.**
  1. At ask time the verdict is a skip, so `uploaded_spares_ask` leaves the range out of the asking.
  2. A title lock closes, the verdict becomes a take, and `uploaded_pre` returns None.
  3. The pre-check falls through to `watch::nothing_new`, which returns false for any range the current asking does not cover (watch.rs 2720), unless guard bits know the range.
  4. The refresh then runs `update_free_legacy`, whose own `watch::writes` asks the kernel.
  Not broken (CODE).
- **Unwatched copies** keep the whole take, as the old path would (shadow.rs 9203).

### UPLOADED_BORROWED=1
- **Reachability: MEASURED.**
  - In larpmem2 (run 235955), `victory.log` line 49 reads `pieces 2 of 2 placed (VICTORY_LARP_PIECES=liveplus ...)`. So `pieces_hook::install` runs: `pieces::booking()` = PIECES or LARP_PIECES >= census (apps/victory/src/run.rs 547; pieces.rs 125).
  - The release detour is index 1 and is placed first (pieces_hook.rs `install`), so `borrowed_releases_seen()` fires before any title thread runs.
  - Creation and release key the book the same way: `finals_hook::buffer_range`, +0x18. The creation reads it in `readers_hook.rs` 147; the release in `pieces_hook::released`.
  - The line names the state (`gbuf_release detour placed / NOT placed`).
- **The ways a buffer can end without gbuf_release:**
  - `gbuf_release_parts` does not end a borrowed object (uploaded.rs `released`), as in Larp.
  - A fresh allocation over it removes it (uploaded.rs 440-447, "stale over a fresh allocation").
  - A remap or unmap removes it (existing events).
  - **NOT covered: a borrowed creation over it. That is F1.**
- **F1 (P1): a borrowed creation over a live borrowed object.** The proof is below.

### HEAP_NO_STEPS_CARD2=hull (CODE)
- **Who keeps the card copy current.**
  - The twin placement is `in_place()`, with `place` set to the twin heap. Its refresh step never copied: `update_inner` returns 0 at `place.is_some()` (shadow.rs, first lines of `update_inner`). When the step ran, it only did `batch.add` and `stretch_refresh`, and the latter also returns at `place.is_some()`.
  - The twin heap's bytes are kept by `crate::heap_twin`'s own sync (`watch::writes_now`), not by the step. The hull does not change that path.
  - The hull keeps the `Arc` alive until the list is reset (`Deferred.kept_reads`, cleared beside `copies`).
- **What else read those steps, and where that is handled:**

| reader | handling |
|---|---|
| `card_steps::copied_read` | reads the hull through `kept_read_meets` (card_steps.rs 498) |
| `card_steps::elsewhere` | the hull is pushed as `Does::Refresh` (card_steps.rs 1026-1027) |
| `refreshes_of`, `effective_refreshes_with` (writer waits) | skip `in_place()` copies already (host.rs 7184, 7213) |
| `prepared_ranges` | the throttle probe only |
| other `Step::Refresh` readers | were already absent under HEAP_NO_STEPS=1 without CARD_STEPS=2 (ONE-OWNER-REVIEW-2: RUN) |

- **The plan.** It ignores Refresh everywhere except `elsewhere`. The `plan` / `remaining_cpu_reader` arms fall through `_`, so the hull's position at the list's end changes nothing. A hull is a superset of the steps' ranges, so the plan can only refuse more.

## 2. Admission lines and positive controls
- **pager windows** (journal): one `routed` per candidate (R_SKIP or R_JOURNAL; ROUTES = 6, names = 6), so the identity holds.
  - Reachable: `[window] candidates` were 644-708 a frame in 235955 (author's table, MEASURED). Journal returns them to about 83, which are the non-pre-checked ones; NOT EXERCISED if 0.
  - The positive control is inflated (F4).
  - `TAKEN WHOLE WITH NO ASKING` is fed only on the Live path, so it is 0 by construction under journal. It shows only that journal was in force, not that nothing was taken whole.
- **uploaded:** CREATIONS identity: every branch adds exactly one `C_OUT + out` (OUTS = 8, names = 8).
  - `TAKES journal n + whole n` is fed only on the live owned non-skip path. Reachable: 18.8 takes a frame in 235955 (MEASURED).
  - Borrowed controls: `IN CLASS ... of them on borrowed b` > 0 and `borrowed released at gbuf_release r` > 0. Also check that `book alive` stays flat over the run. A growing book with r much less than b means releases are missed: stale entries, the F1 class.
  - VIOLATIONS are not split by borrowed vs allocated (F2).
- **one owner heap:** `s_sum` includes S_CARD2_HULL. SLOTS = 48, which is more than index 38 (one_owner_heap.rs 78), so there is no out-of-bounds write.
  - Reachable: 32,803 `kept: VICTORY_CARD_STEPS=2` a frame in 235955 (MEASURED) become the hull count.
  - The hull's reader has no counter (F5).

## 3. Off path (defaults) byte-identical: yes (CODE)
- **FINALS_PARTLY default 0.** It parses to Off; the journal branch needs `window_on`. `COPY_MAPPED_DIRECT=journal` maps to Off, which it already parsed to.
- **UPLOADED_TAKE default whole.**
  - `take_uploaded` runs as before. `took_covering(.., span)` equals `took`.
  - The new `covered` test in `judge` always holds for whole takes, because `holding()` puts the refresh inside the object and `update_inner` clips it to the copy, so it lies inside the span.
- **BORROWED default 0.** `as_allocated = allocates`. No borrowed entries exist, so `released()` removes as before.
  - Perf only, with UPLOADED on: `created` now takes the book write lock for every creation (about 24 a frame), and `pieces_hook::released` reads the header and calls `buffer_releasing`, which returns early.
  - With UPLOADED=0: one load.
- **CARD2 default keep.** `step_route` maps exactly as `no_step` did; `kept_reads` stays empty, so `kept_read_meets` is false and `does_of` adds nothing.

## 4. GPU hang, crash, picture (this launch)
- **Crash: none found (CODE).**
  - The `usize::MAX` step index is used only through `copies.get(n)` / `steps.contains` (card_steps.rs 1325, 1349, 1522, 1528, 1981).
  - Lock order in `uploaded::created`: wcheap's TAKEN read first, then the book. Nothing takes them in the other order.
  - `pieces_hook::released` runs inside `quietly` before the original.
- **Hang: none.** Nothing new waits.
- **Picture: F1 and F2.**
- **VICTORY_LARP_PIECES_ONE_COPY: no code overlap.** STRETCH-3 touches larp_pieces/core and one count call in `gpu_writes`. Slot copies are in place, so `update_inner` returns before uploaded and finals. ONE_COPY only changes which asks reach window copies; the journal route handles whichever remain.

## Findings
### F1 (P1, BORROWED): a borrowed creation over a still-booked borrowed object keeps the old object's skip
**Sequence (CODE uploaded.rs 452-461, 688):**
1. The title creates B on its own memory M. It is in the class.
2. The copy takes B in generation g. Refreshes are SKIP.
3. The title rewrites M through its own pointer. That is legal, since it is the title's memory, and it holds no lock on B.
4. The title creates B2 on M, before B's `gbuf_release` (a deferred release, e.g. release after the GPU fence while the ring slot is reused).
5. B2 is refused `BorrowedOver`. B keeps generation g.
6. The next refresh of the copy over M is judged against B: SKIP, and the GPU reads the old bytes.

This breaks CP-A25: bytes the title wrote before the submit do not reach the list. Larp has the same refusal, but it also refuses borrowed memory over ANY registered buffer (`shadow::meets_registered`, wcheap.rs 418), not only over class objects.
- **MEASURED** (scratch test `review_borrowed_creation_over_a_live_borrowed_object_must_not_leave_a_skip`, `logs\copy-regress-review-test1.log`): FAILED at ea291ee14: `assertion left != right failed: a creation over the object's memory must end the copy's generation`.
- **Reachability: GUESS.** It needs a borrowed creation over a live borrowed object. The run's `borrowed memory over a live object or taken buffer` count bounds it (> 0 = the precondition occurred).
- **Smallest fix (MEASURED, `logs\copy-regress-review-test2.log`):** on a borrowed creation, bump the generation of every book object it meets (and refuse it BorrowedOver as now). With this fix, `uploaded` + `copy_regress` gave 15 passed, 0 failed (the author's 4 borrowed/journal tests included).
  - Patch: `notes\current\COPY-REGRESS-REVIEW-1\f1-borrowed-over-live.patch` (uploaded.rs +13/-1, test +26). It is gated on `borrowed`, so the default path is unchanged.

### F2 (P1, process: a confounded judgement in this launch)
- STRETCH-3's own table (its line 36) puts per-draw constants and bone matrices in the uploaded / write-combined classes.
- larpmem2 measured 22.7 of 23.8 creations a frame on borrowed memory. BORROWED=1 moves about 95% of creations into a skip class, in the SAME launch that judges ONE_COPY against the stretching.
- All four switches are launch-only: no ABAB.
- If the stretch persists or new flicker appears, the run cannot say whether ONE_COPY failed or a borrowed constant went stale.
- Smallest fix (pick one):
  - (a) Land F1, and split the uploaded `VIOLATIONS` / `checked` by borrowed vs allocated. Judge the stretch only with borrowed VIOLATIONS 0 and borrowed checked > 0. VICTORY_UPLOADED_CHECK_EVERY=8 samples them already.
  - (b) Keep BORROWED=0 in the launch that judges STRETCH-3.
- The 30-frame sheet plus blink map (CLAUDE.md first rule) is required either way, with a crop on a skinned character.

### F3 (P2, FINALS_PARTLY=journal; pre-existing in FINALS=1's V_FIRST, now also on window copies)
- A final part is noted "taken in generation g" after an `update_old` whose `watch::writes(.., standing = true)` may be answered from a submission asking that predates writes made before g began (watch.rs `writes` doc). If the loader writes a chunk and the pager finalises it between the asking and the refresh, the copy is noted for g without those bytes and skipped for the whole generation.
- Under `1`, final parts were taken whole (`self.copy`), so this did not arise on windows.
- GUESS: rare. It needs a list that reads the chunk submitted before its load finished.
- Observer: the 1-in-16 Taken check (`window_holds`, armed by default) counts it as pager-windows VIOLATIONS and repairs the part.
- Smallest fix if VIOLATIONS > 0: note finals only after a `writes_now` asking over the final part (not a standing one).

### F4 (P2, journal control and labels)
- `final parts taken with bytes` fires for every final part of a refresh whenever the refresh copied any byte, gap bytes included (shadow.rs 9531-9533). It reads > 0 even when no final part moved a byte. Fix: count per final part from that part's own `update_old` bytes (or drop the claim).
- Under journal, R_SKIP's name says "no asking", but the window was asked. Label it.

### F5 (P2, hull: vacuous-zero risk)
- No counter shows the card plan READ a hull: `kept_read_meets` true, or `elsewhere` hitting a hull. If the hull were never read, nothing on the line would show it. That is harmless for bytes, but it is the reachability standard.
- Smallest fix: one counter "card plan met a twin hull (refused / elsewhere)".
- Watch the card-steps refusal counts against larpmem2: a hull joins min..max of a big placement and can refuse more (perf, not bytes).

### F6 (P2, BORROWED: wider than Larp)
Ours admits borrowed memory whose pages are all `memclass` WC or COHERENT (uploaded.rs `heap_of`), and refuses it only over class objects or WCHEAP-taken buffers. Larp's narrower rule takes only memory starting in the two named heaps, and refuses it over any registered buffer, or when an API resource was made inside the creation (wcheap.rs 400-418: `in_wc_heap` / `in_coherent` at 410, `meets_registered` at 418). Two consequences:
- Pager-window or other WC memory may join the class.
- `uploaded::ours` bumps only the written address (watch.rs 8784/8839), not a window-B alias, as finals does.

GUESS: which memory class the pager windows have is not checked. Smallest fix: add an out reason "borrowed memory in the pager windows" (`finals::windows()`), counted, or require Larp's regions.

## Contracts
- **FINALS_PARTLY=journal:** CP-A25 kept by the old path for every part except Taken ones (the TITLE rule of FINALS: SILENT, counted by VIOLATIONS). F3 is where CP-A25 could be broken if the title's statement holds but our asking is older than the write.
- **UPLOADED_TAKE=journal:** CP-A25 kept (the old path plus a stricter skip). Nothing new is trusted.
- **BORROWED:** SILENT (the title rule: writes only inside lock windows, now relied on for memory the title holds a pointer to). F1 breaks CP-A25 when a creation is the only event.
- **hull:** nothing title-visible: SILENT; CP-A14 and LD-A1 unaffected (no byte is copied either way).

## Scratch cleanup
`W\build-copy-regress-review` (worktree and target) removed after the test runs. The patch is kept in `notes\current\COPY-REGRESS-REVIEW-1\`.
