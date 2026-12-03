# BACK-SPLIT-1: the D1 copy-back split count (MAX-agent, 2026-12-01)

Diagnostics only. Branch `max/back-split` off `exp/exp2-patches` (e9129ed77), worktree `build-back-split`. Nothing the title can see changes; with both switches unset no line is printed and no clock is taken. No game was launched by this agent; no exe was run.

## Why (DARK-MAGIC-1 section 4, read in full)

The frame line's "copying back" (13-25 ms a frame; 23.8 ms median in run 225710) has never been split, and every copy-back route's prize rests on which part of it is removed. Prior fork evidence (fever, RTX 5090 card512, board 11-29 02:20): fill/copy walk ~9-10 ms, under-others ~2-3 ms, other writer planning ~1.3 ms, 0.10 ms all off; the same run's frame line said ~23.8 ms while the relay landing thread waited 0.1 ms and landed 0-5.2 ms. This build attributes the gap.

## What was built

New module `crates/victory-gpu/src/backsplit.rs` (windows only), plus hooks:

| where | what |
|---|---|
| `host.rs` `relay_land` | the landing span clocked a second time; card wall (`relay_card_back`) and PC wall (`hand_back.merge`) timed apart; `landed()` beside `COPY_BACK[0]` |
| `host.rs` `settle` | same walls around `card_back` (per flight) and `hand_back`; `landed()` beside `COPY_BACK[0]` |
| `host.rs` synchronous `submit` | same walls around `card_back` + `hand_back`; `landed()` beside `COPY_BACK[0]` |
| `host.rs` relay fetch / `card_back` fetch | fetch pieces, bytes and wait (`COPY_BACK_WAIT`'s own span) |
| `host.rs` `hand_back` (wide) and `shadow.rs` `copy_back_with` | the 64 KiB compare's time and bytes |
| `land.rs` `spent()` | mirrored: SCAN_BESIDE, CARD_ALL/BACK_ALL (merge thread time), NOTES, LOCK, DONE |
| `land.rs` `piece_at` | pieces merged (coverage) |
| `shadow.rs` `land_card`, `land_back`, `card_merge`, `card_merge_relay`, `back_piece` | the log count pass, before any byte of the piece is merged |

## Switches

| name | values | default | effect |
|---|---|---|---|
| `VICTORY_BACK_SPLIT` | `1` (or `count`) | unset = off | one line a second (target `victory_gpu::host`) with the split, beside the frame line's own number; clocks only |
| `VICTORY_BACK_LOG` | `count` | unset = off | the log's histogram per frame and per class; a CPU pass over the pieces' bytes; also turns the split on (its line carries the counts) |

Both are launch vars (read once). Off = no line, no clock, no read (one branch on a `OnceLock` value).

## The line

```
back split per frame (VICTORY_BACK_SPLIT=1): the frame line's X ms copying back Y MB; landing X ms (B1 ok/MISSED);
 copies in the card's memory X ms (fetch X ms of Y MB in N pieces, scan beside X ms), copies in the PC's memory
 X ms (scan X ms of Y MB), ranges done with X ms, plan and other X ms; merges X ms on threads, notes X ms,
 waiting for the title's bytes X ms; B2 met/MISSED, B3 .., B4 ..
```

- `landing` is a second clock over exactly the three spans the frame line's `COPY_BACK[0]` clocks. A path nobody instrumented shows as B1 MISSED.
- `plan and other` = landing − card − PC − done. A large value means a phase is not named (this is the "unattributed" the fever numbers never had).
- The card's wall includes the fetch and the scan beside the fetch (the scan runs inside `relay_card_back` on the relay, in a closure beside it); they are printed as sub-amounts, not added twice.
- The merge (`safecopy::merge`) reads title memory and stores in one pass, so "title read" and "put_changed stores" cannot be named apart inside it; the line reports the merge's wall and thread time instead. On the non-land path (`VICTORY_LAND=0`) the read and the put are separate calls and the split still only names their host (`card_merge*` / `back_piece`).

### The log count line

```
back log count per frame (VICTORY_BACK_LOG=count): counted N pieces of M merged by the land path of K MB walked
 (K' MB a frame); differing dwords D in R runs (d a run), a log would carry L MB a frame; skipped where title
 memory differs S dwords (p %); by class: card copies .., buffers .., windows ..; the count pass took T ms
 (inside the frame line's copying back, kept out of the split's parts)
```

- A differing dword = a dword where any byte of the card's copy differs from the snapshot (as `put_changed` stores whole dwords and a log would name them). A run = consecutive differing dwords. Log bytes = runs × 8 (offset + length) + dwords × 4 — the assumed entry form, stated here because the log does not exist yet.
- The skip set = differing dwords where title memory as read differs from the snapshot (the apply's T == H rule, unchanged from `put_changed`).
- Classes: 0 copies in the card's memory, 1 title buffers' copies, 2 windows.
- **The count pass sits inside the landing's span**, so it inflates the frame line's "copying back" and the split's card/PC walls. Its own time is printed (`the count pass took T ms`) and it is kept out of the split's parts. Read the timings from a split-only arm (`VICTORY_BACK_LOG` unset).
- Coverage: on the land path every piece that `piece_at` merges is counted once (in `land_card`/`land_back` *before* `crate::lazy` takes its pages, so the count is the card's whole piece, not only the part applied). Pieces the land path never sees (non-land paths) still count, but "of M merged" then reads no M.

## Bars (DARK-MAGIC-1 section 4, pre-registered; printed, not judged here)

- **B1** the split's landing must sit within 10 % of the frame line's copy-back on every printed line.
- **B2** (fetch + scan + scan beside) ≥ 3.0 ms a frame at either spot, or D1 stops.
- **B3** a log ≤ 8 MB a frame and runs ≥ 4 dwords on average.
- **B4** skipped (title differs) ≤ 5 % of logged dwords at the shop front.
- Stop lines as in the design: any bar missed = D1 stops; B1 missed = the split is rebuilt before a run; copy-back under 5 ms at both spots closes the whole copy-back list.

## Controls (a zero without one proves nothing)

**In the build (unit tests, `cargo test -p victory-gpu --features diagnostics backsplit`), all five pass:**
1. a planted difference (4 dwords, one run) is counted with the right log bytes;
2. equal bytes count 0 — and the same walk with a byte planted counts 1 (the zero means something);
3. a planted title write since the snapshot is counted as a skip in exactly its dword, and the run breaks where the dwords do not touch;
4. a dword counts once however many of its bytes differ, and runs join only where they touch;
5. a tail shorter than a dword is still one logged dword.

**In a run:**
- menu frames before world entry print no split line, and an in-world line must read B1 ok (the frame line and the split agree);
- the same exe with `VICTORY_LAND=0` (other merge path: `card_merge_relay` + `back_piece`) must read B1 ok too; if either arm misses B1, a path is not instrumented and the split is wrong;
- with `VICTORY_BACK_SPLIT` unset the log has no such lines (nothing was drawn from a counter that never ran);
- the count line's coverage must read "counted X of X merged by the land path" on the default arm (100 %), else part of the walk is not counted.

Note on the design's control (a): "a frame with copy-back disabled (WC_NO_BACK=2) and require the split to sum to 0.0" does **not** hold on this tree: with `WC_NO_BACK=2` the ranges are still declared and still walked (run 20261201-181109, cullcount, WC_NO_BACK=2: frame line 7.4 ms copying back, relay landing 11.1 ms). The zero control for us is a spot with nothing declared (menu/loading), where the existing frame line itself prints 0.0.

## Built and tested (this agent, 2026-12-01 23:4x)

- Branch `max/back-split`, commit **5717ac1cf** (off `exp/exp2-patches` e9129ed77), worktree `build-back-split`.
- `cargo test --profile diag -p victory-gpu --features diagnostics backsplit`: **5 passed, 0 failed**.
- `python -I tools/check.py build-back-split`: unified_back 6/0; keep_left 0/0; shadow 87/0; inplace 9/0; firstread 0/0; **NO NEW FAILURES** (log `check-logs\20261201-233548-build-back-split.log`). (`--base` resolved to none; with no failing test the base is never consulted, so nothing is hidden behind it.)
- `cargo check --profile diag -p victory-gpu` (without the diagnostics feature): clean, no warning from the new module.
- Exe: `--profile diag -p victory` (release codegen + diagnostics), sha256 **9f46b9caff6e8302650dd8e53019e876f04b18940058cc2d219e21f2978409fb**, 19,982,336 B, `--version` → `victory 0.1.0`; contains `VICTORY_BACK_SPLIT` and the line text. Staged in `rel045-dev2-check\back-split\play-coolfox\victory.exe` (rig copied from the exp2 `cullcount` launchers; `my-settings.txt` comment-only, trap 4j; `bvh-runs` empty for a fresh save copy). **Not run.**

## What was NOT checked

- No game run by this agent: every number above is a reading of the code, not a measurement.
- The split names the card/PC walls, not their sub-passes on the merge side (fused `safecopy::merge`; the lazy path's own copy is outside `piece_at` for the pages it keeps ahead, and is counted in the piece whole).
- `card_merge`/`card_merge_relay` read title memory once for a stretched span; the count there counts that span only (nothing outside it differs).
- The log's entry size (8 + 4 × dwords) is the design's assumed form, not a measured one.
- The count pass's own cost on a real run (pieces' bytes are read twice more: C and H once more, and T where a block differs) is unmeasured; it is printed per frame.
- Exa not used: every question here is answered on our machine (card test or count), as DARK-MAGIC-1 section 7 says.

## Files

- `crates/victory-gpu/src/backsplit.rs` (new), `lib.rs`, `host.rs`, `land.rs`, `shadow.rs`.
- Run specs (prepared, not run): `tools-ab/exp-back-split-shop-256.json`, `-heavy-256.json`, `-shop-256-fullback.json`, `-shop-256-land0.json`.