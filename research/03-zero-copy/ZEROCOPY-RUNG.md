# ZEROCOPY-RUNG: run G, the S5 count at `gates` (test agent, 2026-12-02)

Test agent for MAX. Branch `max/s5-fix` `71341ab7a` in `W\build-s5-fix`; one exe built release + diagnostics; run
via `tools-ab\exp-s5-g-count.json` (only its `folder` field was changed: `s5fix` -> `s5-g`; the pre-registered stop
lines are untouched). 32 lists, shop front, clock 12, 3 x 60 s, recorder on. **Nothing stores.** Kit 10.0.26100.9661.
Labels MEASURED / CODE / GUESS.

## Exe and run

- Build through `tools\lock.py run --kind build --owner s5-g -- cargo build --locked --release -p victory --features diagnostics`:
  exit 0 in 1 m 14 s (warnings only: victory-gpu 24, victory-hle 1). Fresh target (the old one was deleted).
- Exe sha256 `2774532caa17ee9248f3c946c0f93714c87ecc9e80ff2f1639348039d9f5f527`, 20,728,832 B; `victory.exe --version`
  = `victory 0.1.0`.
- Staged `rel045-dev2-check\s5-g\play-coolfox\victory.exe`; rig = the beside2 `Play-mangrove.cmd` with a comment-only
  `my-settings.txt` (trap 4j), `early-seed-0.4.5.bin`, `first-use-0.4.5.txt`. `ab.py --dry-run`: one EXE line, all
  `VICTORY_START_*` lines present.
- Run folder: `rel045-dev2-check\s5-g\bvh-runs\20261202-010855-mangrove-series-s-play` (`env.txt`, `victory.log`,
  `ab-launcher.cmd`, `memory-write-allow.txt`; **no `exit.txt`** - ab.py closes the game itself, so the exe's exit line
  was not written).
- Start state reached in 48.3 s; 3 phases, 59 samples each, 198.5 s; ab.py exit 0; **0 ERROR lines** in the whole log
  (57 WARN, all other subsystems). GAME-LOCK released. ms means 80.4 / 63.7 / 64.8 (drift -33.6 %, FLAGGED): this is
  a count build and the run is not a speed measurement - no ms claim is made.
- Recording kept: `recordings\20261202-010855-mangrove-series-s-play.mkv` (232.7 MB), `rec.py keep` with the reason
  "run G S5 count: kept for S5/S8 evidence".
- Launch values as the exe saw them (`env.txt`): `INPLACE_PRIVATE=gates`, `INPLACE_LAND=count`, `LATE=1`,
  `LATE_WAIT_LISTS=32`, `RELAY=1`, `RELAY_COPY=1`, `WC_NO_BACK=0`, `UNIFIED_BACK=0` - **and, from the rig and not from
  the config: `SETTLE_ROOM=1`, `LAZY_LAND=1`** (see the verdict).

## Counters vs their bars (the 5 s line; final line 23:15:12.138Z)

| counter | measured | bar | standing |
|---|---|---|---|
| made / closed / open | 45,023 / 45,021 / **2** | made > 0; open back to 0 after entry | made met; open: 0 at the first world lines and at the 23:11:03-04 stall, then exactly 2 at every sample (see below) |
| dropped / drained | 0 / 0 (no) | 0 | met |
| hook waits (free / decommit / protect / remap) | **0 total, longest 0.0 ms** | 0 waits | met - and not blind: the hooks ran **306,330** times (`passed 0, outside 306,330`) |
| ceiling hits / mapping-held | **0 / 0** | 0 | met |
| `inplace ERROR` lines | **0** (whole log) | 0 | met |
| kernel reads with a ticket open | 193,820 reads, **0 would wait** | 0 | met |
| changed dwords neither stored nor landed | **0** | MUST be 0 | met |
| changed dwords outside the declared slices | **0** | 0 (S9 VOID otherwise) | met |
| stop lines | **0** | 0 | met |
| canary precondition | `inplace_private: refused: needs VICTORY_RELAY_EXACT` | `all met` | **NOT met** (see verdict) |
| window refusals | 668 by tokens, 104 by ms; cap hits 0 | informational | - |
| age at landing | 43,127 at 0 tokens, 1,894 at 1, most 286 ms; 0 at 2+ | informational | - |
| would-blend (page-level upper bound) | **443 of 328,134** partial dwords a frame = **1,350 per million** (0.135%; 3.1 of 299.6 pages) | informational (nothing stores) | this is the size of the blend question S9 faces |
| G1 / G2 | G1 282,513 strikes with a ticket open (max 3 open seen); G2 unknown 0 | informational | - |
| blocks yes / no | 526,389 / 772 [not eligible 7,017,758, struck 4, out 703,031, eager 18,465, stalled 954, window 772] | informational | - |
| store no-ops | 526,388 blocks in 19,993 plans (marker: stub) | expected (nothing stores) | - |

A Monitor over the log for `inplace ERROR`, `ceiling hits >0`, `mapping-held >0`, `neither >0`, `outside >0`,
`stop lines >0` ran for 7 min and delivered **no events**; the whole-log grep agrees.

## The two open tickets: the in-flight pair, not a leak

`open` is 2 at every 1 s sample from 23:11:07 to the end, and made - closed is exactly 2 the whole time (43,394
tickets made after that point). Evidence that they are the current frame's in-flight pair, not two stuck tickets:

- `open` was 0 on the first world lines (23:10:17-27) and **returned to 0 during the 23:11:03-04 stall** (made +47,
  closed +49), so closure works and nothing was stuck at that point.
- The free / decommit / protect / remap hooks ran **306,330** times and waited **0** times. A ticket stuck open would
  make every later hook wait for it; none did. (The ticket line's `hook waits` and this hook line are independent
  counters, both 0.)
- Landed tickets all land at token 0 or 1 (most 286 ms); none at 2+.

Caveat, said plainly: the counter set cannot *prove* the age of the open pair - `age_ms_max` is recorded at landing
only, so a stuck ticket is invisible to it. The strict "open is 0" reading is therefore not met in the last four
minutes (the sample shows 2). The cheap close: add a "current oldest open age" counter (not at landing) before the
next run; with it, open = 2 old or open = 2 fresh is one number.

## Verdict: VOID for the S8 decision - the canary precondition is not "all met"

The line's first unmet precondition is `needs VICTORY_RELAY_EXACT`. There are **four** independent blockers, and every
one of them is in the prepared config, the rig, or the tree - not in this run:

1. **`VICTORY_RELAY=1` makes `relay_exact` false.** CODE: `host.rs` 3989-3994, `relay_exact()` is true only when
   `VICTORY_RELAY` is unset or `2`. The S4 review's "`VICTORY_RELAY=1` (the precondition shape)" (P1-B) and the S5
   note's run-G description are wrong on this point. Unset is the default stage 2 and is the precondition shape.
2. **`VICTORY_SETTLE_ROOM=1`** (beside2 launcher; the config does not override it): precondition needs 0.
3. **`VICTORY_LAZY_LAND=1`** (beside2 launcher): precondition needs lazy landing off.
4. **`replan_ask` / `replan_take` are hard-coded false** in `own_precondition` (`host.rs` 4230): this tree has no
   re-plan fix (S0 was to take it in).

So no launch of this config can ever print `all met`: at `RELAY=2` the line would next say settle room, then lazy
landing, then the re-plan ask/take. **S8 (canary) must not proceed on this run.** A corrected run G needs
`RELAY` unset-or-2, `SETTLE_ROOM=0`, `LAZY_LAND=0`, and a branch that carries the re-plan ask/take.

Second consequence: because settle room and lazy landing were on, the landing / relay path measured is **not** the
path the S8 decision config would use. The mechanical zeros above are the gates tickets under a non-S8 shape; they
show the ticket machinery does not lose or wait, not that the S8 shape does.

## What the clean counters do say

- The tickets work at ~13 a frame: 45,023 made, 45,021 closed, 0 dropped, 0 drained; 526,389 YES / 772 NO blocks;
  cap hits 0.
- The per-flight close at the next `Late::Run` (S5 P1-2) did not starve the hooks: 306,330 hook calls, 0 waits,
  0 mapping-held, 0 ceiling.
- No loss anywhere: neither 0, outside 0; the `store landing` stop blocks were exercised and stayed 0.
- The blend question S9 will meet: 1,350 partial dwords per million a frame at page level (upper bound).

## What was not checked

- No storing level (nothing stores), so C1's byte-exactness and the 2-byte unit are not exercised here.
- One scene (shop, clock 12), one card and driver, 198.5 s; no drive, no scene change.
- Relay stage 2 (`RELAY=2` / unset) was not run: the note says it can draw walls, and this was a count run on the
  known-good stage 1.
- The exe's own exit line (`exit.txt`) is absent (ab.py closed the game); the last 5 s line is 22 s before the close.
- The `open` age question above (current old-age counter absent).

## Sources

- graphify-notes (queries on run G / tickets / precondition; the ZEROCOPY-Z1-STORES, ZEROCOPY-GAP, ZEROCOPY-GATE
  rows), graphify-code (`own_wire::line`, tickets; the snapshot is the older src-current, every line quoted above was
  re-read in `build-s5-fix`), graphify-kit not needed (no console question in a count run). Exa not used - no web
  question.
- Files read: PROJECT, CLAUDE, AGENTS, CONDUCTOR, MAX-MORNING, the WORKBOARD tail; ZEROCOPY-S5-FIX, ZEROCOPY-W4A-S4,
  ZEROCOPY-C1, ZEROCOPY-S5-VERDICT, ZEROCOPY-W4A-S4-REVIEW (P1-B); `tools-ab\exp-s5-g-count.json`;
  `host.rs` 3989-3994 / 4214-4236, `supported.rs` 169-220, `own_state.rs` (close/withdraw/open), `own_wire.rs`
  (line / stop blocks), `own_hook.rs` (line and `outside`).