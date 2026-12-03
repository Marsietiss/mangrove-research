# MAX-RANGEMEMO-1: a memo of ranges copies took whole (port of #3818, live switch)

Kit: **GDKX 10.0.26100.9661 (2026.10)**, text unpack `[kit-dir:52e6d8ab]`. Doc paths are relative to
`K = ...\full\[kit-docs-root]/`.
No kit text is copied here. Everything is in my own words, with a path for each claim. This builds on MAX-GDKX-TRACKING-1 and does not redo it.
Written 2026-11-30 (PC clock). Branch `exp/max-rangememo` in `work\build-max-rangememo`, from `exp/max-batch9` 3c72b69ef. No game, no push.
Source: trustno1-coder/VIctory-NVIDIA#3818 (stasadance), head 7ada6b27. Tester [A, 4090 Linux, not an isolated A/B]: copies went from 42-46 ms / 85-90 MB a frame to 19-23 ms / 45-63 MB.

Tags: **[KIT]** what the kit says · **[CODE]** what our code does · **[INF]** my inference · **[TEST]** shown by a test in this branch.

## 0. Short answer
- **Question 1:** what must hold so that "this range was copied, or compared, and is unchanged" never gives the GPU stale bytes?
- **Answer:** the memo makes **no new kind of claim**. It keeps the claim our two `ranged` slots already make ("all of `[from, to)` is in the copy as of asking `t`") for more ranges and for longer. So it is safe exactly when the slots and the per-page notes are safe. That rests on six conditions, M1-M6 in section 1. The kit gives the two that matter most:
  - **[KIT]** the GPU is owed only the CPU writes made before a submission, or before a GPU wait on a value the title writes;
  - **[KIT]** one physical page may sit at several addresses.
  - So a memo entry dies at the first write the tracking notes on any page it touches, through any address, at the asking that stands for the submission.
- **New versus ours:** only the memo itself, plus its counter.
  - We already had the "last and longest" slots that #3818 starts from (`CopiedState::ranged`, under the copy's mutex rather than upstream's lock-free SeqLock).
  - LAZY_COMPARE_MB and LAZY_NARROW, written_at, and the fc05a1b5 texture spans are other paths, so there is no overlap (section 2).
- **Built:** live switch `range_memo` / `VICTORY_RANGE_MEMO` = `0 | 1 | alt`, **default 0**, so the old path decides byte for byte as before (shown by a test). Upstream has it on by default.
  - The frame line gains `; copies served by the memo (VICTORY_RANGE_MEMO): N ranges M MB a frame` at its **end**. The existing parsers (`prep.py`, `memtab.py`, `parse_runs.py`) still match. With the switch at 0 and nothing served, the line is unchanged.

## 1. Kit answer: the contract, and what the memo needs from it
**[KIT] What the console promises the GPU, and when**
- `[kit-ref:0238014e]` ("[REDACTED: kit quote]") and `[kit-ref:2ab7229e]` ("Cached Garlic" rules):
  - the GPU sees a CPU write only after the title has drained it: a store fence for write-combined memory, a cache write-back for cached non-coherent memory;
  - then a submission, or a GPU wait, orders it;
  - the driver flushes nothing on Map or Unmap.
- `[kit-ref:2e0f7eb3]`: the GPU can be made to wait for a value the CPU writes. This is the only path for a write made after submission (GDKX-MINE-5).
- `[kit-ref:9e5961b5]`: there is no flush at an `ExecuteCommandLists` boundary (GDKX-FRAMETIME-2).
- **[INF]** So a write the title makes after a submission is not owed to that submission. It is owed to the next submission, or to the wait.

**[KIT] What change tracking looks like on the console**
- `[kit-ref:e95bdd5d]`:
  - tracking is per page;
  - it is reset by the same call that reads it, when the reset flag is given;
  - during a PIX capture it is **suspended** and the call fails. A failed call means "unknown", never "clean".
- `[kit-ref:e9704767]` (remarks and example): one physical page can be mapped at several addresses, and every mapping must use the same caching.

**What must hold** (M1-M6). Each is [CODE]-checked in our tree at 3c72b69ef, and [TEST] where noted.
- **M1, read after ask.** A note `(range, t)` is written only after the range's bytes were read from title memory **after** asking `t`.
  - `copy_stale` runs under the copy's lock, after `watch::writes` returned `now`.
  - A slower thread with an older `now` can only write a lower stamp, which is conservative.
- **M2, every write is noted at the point that stands.** Every write to any page of the range, made before the submission that consults the memo, must be in the journal with a stamp above `t`. The journal is `watch::Journal`, which keeps each page's last write. This covers:
  - the title's own writes: kernel write-watch, or a guard fault;
  - writes **through any other address of the same pages**: the guards arm and open every view of a page (`protect_alias`, `OPEN_ONE_VIEW` clears the other views' clean bits) [TEST, real section views];
  - our own writes: `watch::wrote` runs **after** the bytes are in, in every caller (host.rs submission copies, place.rs, modmenu memory);
  - blocks left open or resting: a block that is not "clean" is reported as written at every asking (`guard()`).
  - A write after the asking that stands is the next asking's to note. That is the kit's submission rule. [TEST: writes injected between a refresh's decision and its copy.]
- **M3, containment and page granularity.**
  - A memo slot answers only for a range it holds whole (`a <= from && to <= b`).
  - A slot taken over by another range just forgets, so the range is copied as before.
  - Any write to a page invalidates every range that touches the page, even a write to the part of the page outside the range. [TEST]
- **M4, notes only rise, and the copy holds only title bytes or GPU bytes the copy owns.**
  - Every site that changes `copied.pages` raises it: `copy_stale`, the under-writes merge, `landed`, `landed_ahead`.
  - The memo lives in the `Shadow`. A window that is let go and made again is a new `Shadow`, so it starts with an empty memo.
  - Ranges that shaders write (`pending`, `held_in`, tile-list `kept`) are cut out before `update_free`, so no memo note covers them.
- **M5, unknown means no memo.** If tracking cannot answer (`writes` gives `None`, which makes the copy `NOT_WATCHED`), the range is copied whole, and `nothing_new` returns false before it looks at any note. This is the counterpart of the kit's "suspended" case.
- **M6, the switch can change while the title runs.**
  - The memo is read once per refresh, so the decision and the note agree.
  - Off: memo slots are ignored, and the memo is dropped at the copy's next note.
  - On again: any entry left over is still true by M2 and M4. [TEST: on and off every 37 submissions under random writes.]
- **Kit silence, unchanged from TRACKING-1:**
  - streaming (non-temporal) stores into cached non-coherent memory;
  - whether console write-watch covers mappable views.
  - DirectStorage writes into guarded blocks with `VICTORY_PAGE_WRITES` set to "counted only" would break M2 for slots and memo alike. That is an existing hole and not this switch's. Watch the "writes behind the guards" line.

## 2. Overlap: #3818 against what we already have
| #3818 part | Ours at 3c72b69ef | Ported? |
|---|---|---|
| "last" and "longest" ranges taken whole (`ranged`) | yes: `CopiedState::ranged`, set in `copy_stale` under the `copied` mutex (upstream: SeqLock lock-free read) | already have |
| **Memo: 64 slots by the hash of the range's ends, a range answers if a slot holds it whole** | no | **ported, by hand**: lazily allocated, so nothing is spent while off; dropped when a note is made with it off |
| memo consulted by `nothing_new` (and `nothing_new_with`/`single`) | our `nothing_new` and the journal-batch `nothing_new_snap` | ported to both |
| `memo_kept` accounting in the refresh | — | ported, into `MEMO_SERVED` |
| separate "ranges of copies known as taken whole by the memo alone" line | — | **changed**: the counter is appended to the end of the frame line, as asked, and is not diagnostics-only |
| upstream default on | — | **ours is default 0** (live, `alt` works) |

What we have that touches the same numbers but is **not** this:
- **LAZY_COMPARE_MB / LAZY_NARROW (`host/lazy.rs`)** run in the other direction. They compare the declared **shader-written** pieces of big card copies after a submission (card side to CPU side). The memo cuts the **title-to-copy** refresh reads ("copies ... MB"). They compose. A lazy copy that is ahead of title memory (`ahead_in`) is refused by `nothing_new` before the memo is asked.
- **written_at (#3524 a8ef506) and the fc05a1b5 texture spans** decide which fills, refreshes and texture spans our **own** writes into title memory must flush first. They do not decide whether a copy's range is fresh. Our writes reach the memo only through `watch::wrote` → journal (M2), as before.
- **Upstream's lock-free SeqLock** for `ranged` is not ported. Ours reads under the copy's mutex, as before.

## 3. Design (code)
- `shadow.rs`:
  - `CopiedState` gains `memo: Vec<(from, to, asking)>` (64 slots once the first note is made, only for copies over 4 KiB, as upstream), and `memo_slot` (upstream's hash).
  - New methods: `ranged_parts` / `ranged_with` (the slots, plus the memo when on) and `took_whole` (slots as before; the memo when on; the memo dropped when off).
  - `stale_runs` is `copy_stale`'s old page loop, moved out unchanged so it can be tested, plus the memo-kept bytes.
  - `copy_stale` reads `range_memo()` once.
  - `nothing_new` and `nothing_new_snap` consult the memo. `CopySnap::Check` gains `memo_alone` for the count.
- `MEMO_SERVED [ranges, bytes]` counts:
  - (a) looks that copied nothing thanks to the memo alone (exact path: the slots alone would have said "refresh"; batch path: a page the slots alone would have had never taken);
  - (b) refreshes the memo kept pages of, with the bytes it kept from being read.
- `watch.rs`: `taken_holds` is `nothing_new`'s last test, moved out unchanged so that the tests ask the real check.
- `perf.rs`: `RANGE_MEMO` live switch (`0 | 1 | alt`), in `ALL`, with a default test. The mod-menu `SWITCHES` list has it too.
- `host.rs`: the frame line ends with the memo counter when the switch is on or something was served.
- Cost when on: 1.5 KB per copy that is refreshed with the switch on (upstream: about 7 MB for 4,565 copies, allocated at creation). Each look costs one more slot compare under the lock it already holds.

## 4. Tests
Tip **014ea0d5b** (`exp/max-rangememo`). Debug build of the victory-gpu lib, `--test-threads=1`. BUILD-HOLD was taken only around cargo.
- **New, `shadow::memo_tests` (5, all pass, 163 s in debug):**
  - `the_memo_never_serves_stale_bytes_under_random_title_writes`:
    - setup: 4 seeds × 2,500 submissions over a model of title memory, its copy and the journal. The copy starts and ends inside pages, and there are 192 ranges for 64 slots, from sub-page to 3 pages.
    - writes: random title writes before each asking, plus 10 % "late" writes landing between a refresh's decision and its copy.
    - the check asked is the real one (`watch::taken_holds`, `CopiedState::stale_runs`/`took_whole`).
    - result: no stale byte after any look or refresh. It also checks that the memo served something on each seed.
  - `switching_the_memo_while_the_title_runs_serves_no_stale_bytes`: the same model, with the memo flipped every 37 submissions.
  - `with_the_memo_off_the_refresh_decides_as_before`: the old page loop is copied verbatim into the test. With the switch off, the same runs, pages noted and slots result, every refresh.
  - `any_write_in_a_memoized_range_has_it_taken_again`: a range pushed out of both slots is known by the memo alone (no byte read again). Then one byte is written at each of 7 places: both ends, a page boundary, and the parts of its pages outside it. The range is then taken again.
  - `a_memo_slot_answers_only_for_ranges_it_holds`: containment, takeover, drop when off, no memo for copies of 4 KiB or less.
- **New, `watch::tests::a_memoized_range_is_taken_again_after_a_write_through_another_view`:**
  - setup: real pagefile section, two views, real guards and the fault handler; run with `--exact`, alone;
  - a range of copy A, known by the memo alone, is taken again after the title writes a byte through view B, and the other way round;
  - the memo knows it again once nothing has been written.
- **Teeth (mutation check, reverted):** I made the memo stamp one asking too new (an M1 violation). 4 of the 5 memo tests and the aliasing test failed with "stale byte" or "taken again". The off test passed, as it should.
- **Existing tests, all pass:**
  - lazy 10;
  - written_at 3;
  - `copied_state_ranged...` 1;
  - `perf::` 5 (registry and default 0);
  - modmenu 48;
  - `shadow::` 76 (+1 ignored);
  - `watch::many_askers_tests` 12;
  - `a_write_through_another_view_is_reported_at_the_guarded_one` (`--exact`).
- **Builds:**
  - `cargo check --features diagnostics` passes;
  - clippy adds no warning in the touched code. `ranged_with` is test-only.
- **Not run:** the full victory-gpu suite and victory-shader. They wait for a gap with no queued runs. There was no exe build.

## 5. Judge plan (one run, rides with the next batch; no dedicated run if a batch is queued)
- **Setup:** the batch9 baseline launcher at **cap 256**, and the heavy spot walk used for the batch9 ABAB, with `VICTORY_RANGE_MEMO=alt` (20 s halves; `perf::line` on the frame line says which half), or `set_switch range_memo 0/1` by hand for A, B, A, B of about 60 s each.
- **Read, per frame line, by half:**
  - `copies X ms Y MB` (the target: Y down by the memo's MB, X down with it);
  - the new `copies served by the memo: N ranges M MB a frame` (0 in the off halves);
  - **µs/draw at matched draws/frame**: compare only frame lines whose draws/frame lie within ±5 %;
  - prep ms.
- **Expect (INF):**
  - MB per frame down by about the memo's M. Our copies are now 44-96 MB a frame, against upstream's 85-90 before.
  - About 3-8 ms less in copies on the heavy walk if the upstream shape holds (most of it partial-page heap ranges).
  - Small or none on a light scene.
- **Stop at once on:**
  - stretched or torn meshes, flicker, wrong or old textures, or dark patches in the "on" halves only;
  - any `stale after its refresh` warning (optionally `VICTORY_REFRESH_CHECK=1` for a short memo=1 stretch at the end: it samples 256 bytes per block after each refresh and costs time, so not in the timed halves);
  - any new warning or error.
- **Answer arrives:** within 2-3 minutes of steady walking, which is four 20 s halves twice. End the run then (STOP-RUN).
- **Verdict:**
  - keep it (default stays 0 until two runs agree) if MB per frame drops ≥ 15 % and µs/draw does not rise at matched draws, with no picture fault;
  - drop it if MB per frame drops but ms does not, which would mean the copies are read-bound elsewhere.
