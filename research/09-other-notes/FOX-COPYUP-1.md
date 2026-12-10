# FOX-COPYUP-1: copy-up stack from [foxhound #413](https://github.com/readmet3xt-lab/foxhound/issues/413) (patches 10, 08, 02, 04)

MAX-agent, 2026-12-02. Source: `readmet3xt-lab/foxhound#413` (procotos-art), MIT-0,
patches fetched from the gists named in `FOXHOUND-413.md` and kept (read only,
never built) in `ref/foxport-413/{ask_flush,soft_fast,steps_fast,soft_batch}/`.
Our tree: `exp/exp2-patches` e9129ed77. Worktree `W/build-fox-copyup`, branch
`max/fox-copyup`. No push. Nothing run in a game.

## Ported: three of the four mechanisms, each behind a launch switch, off

| patch | switch (launch, default) | what it does here | our state before |
|---|---|---|---|
| 10 ASK_FLUSH | `VICTORY_ASK_FLUSH=1` (0) | while a submission's asking stands, a flush asks the kernel **once** for all its copies (`watch::ask_more`) instead of one asking per copy on the refresh threads | `watch::ask_ahead` returned immediately when `journal.kept` (ask_once default ON), so uncovered copies each asked on their thread: 492-504 askings a frame in run CC1 |
| 02 STEPS_FAST | `VICTORY_STEPS_FAST=1` (0) | a title write forgets the `ahead` spans by an envelope test and a binary search (`Batch::ahead_forget_over`), not a walk over all of them | full `ahead.retain` per title write (thousands of spans in the world); the CHEAP_PREP block index exists but is a different switch and default off |
| 02 LISTED_TWINS=0 | already ours: `VICTORY_SKIP_UNREAD_TWINS=1` (0) | list views get no raw twin where nothing reads one | present since max/twins; declared in CHANGES.md. **No code added.** |
| 08 SOFT_FAST | `VICTORY_SOFT_FAST=1` (0) | fills are gathered even with `VICTORY_WIDE_FILLS=0` and drained in order by one flush: one QPC per flush instead of a timer per fill (~12,000/frame) | inline copy + `Instant::now()` per `Step::Fill` whenever wide fills were off |
| 04 SOFT_BATCH | — | **not ported**, see below | absent |

Everything off = the exp2 path, byte for byte: the three new branches are `if switch { new } else { old }`,
and the new state (`ahead_*` envelope fields, `ask_more`) is only touched when its switch is on.

### Not ported, and why (re-derived, not blind-applied)
- **04 SOFT_BATCH and 08's XMem half (`soft_read` / `FastHit::Single`).** Both act on the
  patch author's XMem `LAZY` map: a BTreeMap of title address → section slice that a
  `soft_read` answers from. **Our tree has no such layer.** XMem physical pages here are
  pagefile-backed sections mapped into the title's own address space (`crates/victory-hle/src/modules/xmem.rs`
  `Section`, `Physical::views`, `SHOWN`); title reads are ordinary reads of a real view, and our own
  writes go through `page_window` / `write_physical`. `graphify-code` over xmem.rs shows no
  soft-read node; `rg -n "soft_read|LAZY_AT|maybe_lazy|materialize_for" crates/` finds nothing.
  Porting SOFT_BATCH would mean inventing that layer, which is not a port and has no measured
  target here. The 4 MiB `LAZY_AT` bucketing likewise has nothing to bucket.
- 02's `with_written_aliases` / `range_title_write` / `ahead_intact` do not map: our
  write path is `inplace::has_alias` + `Batch::title_written_at`/`title_wrote`, and `Batch::add`
  already skips a refresh the `ahead` spans cover (the `ahead_intact` skip is that, done per range).
  The one portable piece, the O(log N) invalidation, is ported.
- 10's `snapped` bookkeeping has no counterpart (that is the patch's other patch series).

## Contract map (XGDK contracts in W/docs/contracts, kit 10.0.26100.9661)

| rule | what the design does | verdict | test that can fail |
|---|---|---|---|
| CP-A25 (write before submit is in the bytes the submission reads) | `ask_more` notes every page the kernel names under a new asking **before** any refresh thread runs; it extends `ahead`, never drops spans; our own prep writes stay told through `watch::wrote`/`owner_wrote`. A title write between two flushes is asked by the next flush (`ask_more` asks all the ranges handed to it, not only those not yet covered) | KEPT | `ask_flush_asks_a_flush_once_and_a_later_write_is_still_found` (control: an `ask_more` that skipped a covered range leaves the page unnoted and a copy takes the old asking) |
| WT-A19 (every write before the submit call is in the journal before the work reads it) | same; the asking that found pages is set as `ahead_asked` only after the notes are in, under the journal's write lock, as `ask_ahead` does | KEPT | same test: `noted > first` and `writes()` reports the page |
| WT-A7 (a title owns the dirty state of its write-watched ranges; resetting loses it) | the kernel's RESET is only ever done by an asking whose answer is noted (`note_found`/`note_any`); `ask_more` copies `ask_ahead`'s tail exactly. Ranges that are view memory (`published`) or owner-told (`owned`) are not asked, as before | KEPT | the existing `written_pages_are_reported_to_every_asker`; the new test's second flush |
| MEM-A16 (one physical page at many addresses shows the same bytes) | `ask_more` asks whole 64 KiB page ranges and changes nothing about aliasing; `title_written_at` keeps its `has_alias` full-flush fallback, so a fill reading an aliased page is still flushed before the write | KEPT (SILENT on the read moment, as the contracts say) | `soft_fast_gathered_fills_all_land_and_before_a_write_they_read`, plus the existing alias tests |
| CP-A2 (read moment SILENT) | no new assumption: the asking window is the one `ask_once` already documents; `ahead_asked` moving later only makes a copy re-copy, never skip | SILENT, unchanged | differential STEPS test (the same spans are forgotten) |

Design rules of ours that are stricter than the contract, kept: default off, off = byte-identical,
a must-fail control per claim, and no title-visible change measured before a run.

## Must-fail controls (unit, on this branch)
1. `watch::tests::ask_flush_asks_a_flush_once_and_a_later_write_is_still_found` — a write made
   between two flushes is found by the second `ask_more` and shows in `writes()`. Sabotage that
   must fail it: make `ask_more` return early when the range is already covered (the classic
   "it's in `ahead`, don't ask" bug) — the page stays unnoted.
2. `host::refresh_tests::steps_fast_forgets_the_same_ranges_as_the_walk` — 30 rounds × 300
   random inserts/writes/re-inserts, binary search vs the linear walk, same map each step, and
   at least 100 writes that actually forgot something (a test of writes that hit nothing proves
   nothing).
3. `host::refresh_tests::steps_fast_keeps_the_spans_a_write_only_touches` — boundaries: a write
   starting at a span's end forgets nothing; the span's first byte and its last byte each
   forget it. A `<=` where the walk uses `<` fails one of these.
4. `host::refresh_tests::soft_fast_gathered_fills_all_land_and_before_a_write_they_read` — every
   gathered fill is drained, and `title_written_at` on the bytes a gathered fill reads does the
   fill first (the fill must copy the title's old bytes). A drain that skipped a fill, or a
   check on fill *destinations* only, fails it.

## Adapted vs re-derived
- ASK_FLUSH: re-derived. Fox batches `ask_more` per `Batch::flush`/`due` against their
  `watch::ask_more(&ranges)` with `is_kept()`; our asking machinery is `ask_ahead`/`ask_rest`/
  `Journal.kept`/`Asking::hold_spans`, so `ask_more` is written in that idiom (same filters,
  same grouping `AHEAD_GAP`/`AHEAD_MAX`, same epoch handling) and called at our three flush
  points (front refresh, `flush_all`, the `due` textures in `flush`).
- STEPS_FAST: re-derived onto our single-range `title_wrote` and `title_written_at` (fox's is a
  multi-range `title_written_ranges`); same envelope + `partition_point(min_from)` + `<` tests.
  Their `ahead_intact`/`with_written_aliases`/`range_title_write` were dropped (see above).
- SOFT_FAST: directly adapted (`gather_fills(wide, soft)`; the drain condition
  `!wide_fills() || len < FEW`).
- LISTED_TWINS: not needed; our `VICTORY_SKIP_UNREAD_TWINS` is the same rule with a control.

## Their numbers (RTX 5080 + Ryzen 7 5700X 8C, [T], not ours)
10: 5 s FPS +12.0 %, ms/1k draws 24.20 → 20.18, `ww_ask` 22.20 → 18.30 ms, max_fms 326.8 → 85.1 ms.
02: frame_med 71.5 → 63.2 ms, prep 64.7 → 55.9 ms. 08: run_deferred 4.73 → 3.17 ms,
steps-refr 8.50 → 6.70 ms. Our rig is 16C 9950X3D; the asking profile here is 3.0 ms a frame
with 492-504 askings (COPYUP-COUNT-1.md), so the claim to test is not their FPS delta but
`split_write_watch_ms` / `preparing_ms` at matched draws.

## A/B, prepared and NOT run
`tools-ab/exp-foxcopyup-shop-256.json` and `tools-ab/exp-foxcopyup-heavy-256.json`: one launch
each, 256 lists, WC_NO_BACK=2 / UNIFIED_BACK=0 / CARD_STEPS=2, `VICTORY_WIDE_FILLS=0` (so the
SOFT_FAST arm has room), `VICTORY_AB=20,VICTORY_ASK_FLUSH,VICTORY_STEPS_FAST,VICTORY_SOFT_FAST`
(8 combinations, 20 s each, first window all off), recorder on, pinned save `bvh-runs\data-9376`.
Judge the `A/B phase` lines at matched draws, not ab.py's guard rows. VOID gates are in each file.
Needs: an exe staged in `rel045-dev2-check/fox-copyup/play-coolfox` built from this branch with
the diagnostics feature (the A/B switches go through `ab::pick` only there), and the MAX gate.

## State
- Branch `max/fox-copyup`: see the handback (commits below), check line, exe sha256.
- Not done: no game run, no review of this diff by another agent (review-ready), no push.
- The xmem halves (04, 08b) are a separate design if wanted; they are not a port.