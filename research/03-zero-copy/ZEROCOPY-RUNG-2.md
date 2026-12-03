# ZEROCOPY-RUNG-2: corrected run G2 (S8-shape S5 count) - still VOID, new blockers (2026-12-02)

Test agent for MAX. Worktree `W\build-s5-fix`, branch `max/s5-fix` + `max/replan-fix`, merge commit
`ba5f0872e`. One exe, release + diagnostics. Nothing stores (`VICTORY_INPLACE_PRIVATE=gates`).
Labels MEASURED / CODE / GUESS.

## What changed from run G (the four blockers of ZEROCOPY-RUNG.md)

| blocker in run G | this run | evidence |
|---|---|---|
| `VICTORY_RELAY=1` made `relay_exact` false | `VICTORY_RELAY=2` | env.txt, and the precondition line advanced past it |
| `VICTORY_SETTLE_ROOM=1` from the rig | `0` in the launch block (it sits after the rig's own sets) | env.txt |
| `VICTORY_LAZY_LAND=1` from the rig | `0` | env.txt |
| `replan_ask`/`take` hard-coded false | branch merged: `own_precondition` reads the live `VICTORY_REPLAN_ASK`/`VICTORY_REPLAN_TAKE`; both `1` | host.rs own_precondition; env.txt |

Merge: `max/replan-fix` c1244b1ac into 71341ab7a -> `ba5f0872e`. Conflicts: perf.rs keeps the generated
switch table and the three replan declarations (registry test keeps both assertion sets); modmenu.rs keeps
the generated table; wcnoback.rs/CHANGES.md/CREDITS.md keep this line's newer text (the incoming
wc_no_back=2 is already in it; shadow.rs had the two wc_no_back helpers twice and the duplicate was
removed). The hard-code at host.rs:4230 was separate from the branch and is fixed here:
`replan_ask: crate::replan::ask(), replan_take: crate::replan::take_left_out()`.

Checks (not the full check.py): `cargo check --release -p victory --features diagnostics` clean (warnings
only); `replan::` 8/0; `perf::tests::` 10/0; `release_defaults` 4/0; `switches::` 19/0.

## Exe, rig, run

- Exe sha256 `4b13eef9686448f48f97d72cb1070a3b0d9921fcdc38c80bb11b27720a19bd4a`, 20,751,360 B,
  `victory.exe --version` = `victory 0.1.0`; built through `tools\lock.py run --kind build --owner s5-g2`
  (exit 0, 57 s).
- Rig `rel045-dev2-check\s5-g2\play-coolfox` (copy of the beside2 rig, comment-only my-settings).
- Config `tools-ab\exp-s5-g2-count.json`. 32 lists, shop front, clock 12, 3 x 60 s, recorder on.
- Run folder `rel045-dev2-check\s5-g2\bvh-runs\20261202-015327-mangrove-series-s-play`; 199.3 s of
  phases, 58/59/58 samples; start state in 53.1 s; **no exit.txt** (ab.py closes the game itself; last
  5 s line 00:00:05.970Z, close 00:00:28).
- Recording kept: `recordings\20261202-015327-mangrove-series-s-play.mkv` (196.8 MB, 230 s), `rec.py keep`.
- Launch values as the exe saw them (env.txt): `INPLACE_PRIVATE=gates`, `INPLACE_LAND=count`, `LATE=1`,
  `LATE_WAIT_LISTS=32`, `RELAY=2`, `RELAY_COPY=1`, `SETTLE_ROOM=0`, `LAZY_LAND=0`, `REPLAN_ASK=1`,
  `REPLAN_TAKE=1`, `WC_NO_BACK=0`, `UNIFIED_BACK=0`.

## The canary precondition is NOT met: the RAM floor, then a window stop

The line's last field, every 5 s (311 lines): **95 say `all met`, 216 say
`inplace_private: refused: 2 GB of RAM or less free`**. Every other precondition (late, relay,
relay_exact, relay_copy, late_most, settle room, lazy landing, wc_no_back, unified back, flight capture,
re-plan ask/take, detached part, period) passed - the config fix worked, and the next unmet one is the
RAM floor.

Timeline (MEASURED, log timestamps UTC):

- 23:53:34-23:55:06 `all met`, but **made = 0**: no ticket existed, so this window proves nothing.
- 23:55:07 first tickets made (made 14) and the RAM refusal begins (the memory line then says
  "the PC has 579 MB free and 22609 MB left to commit"; free RAM over the run 0.17-4.74 GB).
- **23:55:11.573 `stop lines 1` (the window stop): made 40, yes 35, and they never rise again**
  (final: made 39,811, yes 35). `drained 0 (Window)`, and the block reasons become
  `drained 7,408,525`. From this line on the ticket machinery is drained/stopped (own_state: a YES
  ticket that lands `>= stop_tokens (2)` or `> stop_ms (38)` after its take sets drained=Window,
  stopped=true); the rest of the run's tickets are all NO(Drained).
- Age at that line: `age tokens 38/2/0/0+ most 326 ms` - one YES ticket landed 326 ms after its take,
  8.6x the 38 ms stop window. GUESS: the landing was stalled by the memory pressure that began 4 s
  earlier (free RAM 579 MB); the frame time was 76-85 ms.

So the only seconds where tickets were exercised under `all met` are 23:55:07-23:55:11, and they end in
a window break. The later `all met` windows (23:58:21-23:58:54, and the last line 00:00:05) have the
machinery already drained: tickets made, none YES. Under the pre-registered bar (VOID if the precondition
is anything but `all met`) this run is **VOID for S8**, for two new reasons that are not the four config
switches: the RAM floor is not sustainable, and the S8 shape tripped the window stop in its first 4 s of
ticketing.

## Two instrument holes found (CODE)

1. `own_state.rs` puts every stop into `g.errors` ("inplace ERROR: ... window broken"), but no production
   path logs `errors()` (only tests read it). The S4/S5 instruction "grep the log for `inplace ERROR`" is
   therefore blind: this run had 0 such lines while the machinery was stopped for 4.5 minutes.
2. The line's `drained N` is `counters.drains`, which the window path does not increment
   (`drained.get_or_insert` only); the honest witnesses are `stop lines N` (window_stops) and the
   `(Window)` drain cause. Reading `drained 0` as "no drain" is wrong (the prior run's note did).

## Counters vs the bars (final 5 s line, 00:00:05.970Z)

| counter | measured | bar | standing |
|---|---|---|---|
| canary precondition | `all met` in 95/311 lines, `2 GB of RAM or less free` in 216 | all met | **NOT met** |
| stop lines (window stops) | **1** (23:55:11) | 0 | **NOT met** - the run's own stop |
| made / closed / open | 39,811 / 39,811 / 0 (max open 1 while running; 617 samples at 0, 5 at 1) | open back to 0 | met |
| dropped / drained | 0 / 0 | 0 | met (but see hole 2) |
| hook waits | 0 total, longest 0.0 ms (313,081 hook calls: passed 0, outside all) | 0 | met |
| ceiling hits / mapping-held | 0 / 0 | 0 | met |
| changed dwords neither stored nor landed | 0 | 0 | met |
| changed dwords outside the declared slices | 0 | 0 | met (S9 VOID otherwise) |
| kernel reads with a ticket open | 192,031, would wait 0 | 0 | met |
| G2 unknown | 0 | 0 | met |
| G1 | 141,815 (ticket open 0) | informational | - |
| yes / no blocks | 35 / 9, then all Drained (7,408,525 refused as drained) | - | the machinery stopped 4 s in |
| window refusals | 0 by tokens, 9 by ms | informational | - |
| would-blend (page-level upper bound) | **44 of 401,063 partial dwords a frame** (3.8 of 359.6 pages, ~110/million) | informational | vs run G 443/328,134 (~1,350/million); see caveat |

Blend caveat: the blend counter comes from the `VICTORY_INPLACE_LAND=count` machinery, which kept
running, but the ticket plan decisions were drained for most of the run, so the two runs' shapes differ;
do not read the 12x drop as a replan effect from this alone.

ms (count build, no speed claim): phase means 85.4 / 80.2 / 75.9 ms; 12.8 us/draw; drift -20.2 %
FLAGGED; matched at 6258 draws 80.34 ms [75.14, 87.18].

## Verdict and what S8 needs

- The corrected config is right: all four run-G blockers are gone (env and precondition order witness it).
- S8 must not proceed. New blockers: (a) the 2 GB free-RAM floor is not met for most of a run on this
  32 GB PC with the title (0.58 GB free at the first ticketed frame); (b) the S8 shape
  (RELAY=2, settle room 0, lazy landing off, re-plan on) broke the landing window within 4 s
  (326 ms landing), and the machinery then stops for the run.
- Questions for MAX: is the 2 GB floor a design bar or a rig assumption (this PC cannot hold it while
  the title streams)? Is the 2-token / 38 ms window stop meant to bound a 76-85 ms frame at all - run G
  (RELAY=1, settle room, lazy landing) had 0 window stops in 198 s, this shape had one in the first
  4 s of ticketing.
- Owed: a run where the precondition is `all met` while the title actually submits (the early all-met
  window had made=0); the window stop's cause isolated from memory pressure (a run on a PC with
  headroom); the `inplace ERROR` logging hole.

## What was not checked

No storing level (nothing stores); one scene (shop, clock 12); RELAY=2's picture (the note says it can
draw walls) not eye-judged; the RAM holder beyond the game's own commit not attributed; ab.py closed the
game (no exit.txt); `check.py` full groups not rerun (targeted groups only).

Process note, said plainly: the stop line was read only after the run. My mid-run checks looked at the
precondition text and cut the line before `stop lines`, so the pre-registered STOP-RUN was not issued at
23:55:11. The remaining 4.5 min made no new YES decisions (all tickets NO/Drained), so it adds no
evidence and cost only time.

## Sources

graphify-notes (run G / tickets / precondition), graphify-code (own_precondition, relay_exact; the
snapshot is src-current and every quoted line was re-read in the worktree), graphify-kit not needed (no
console question in a count run), Exa not used (no web question). Files read: PROJECT, CLAUDE, AGENTS,
CONDUCTOR, MAX-MORNING, the WORKBOARD tail; ZEROCOPY-RUNG, ZEROCOPY-S5-FIX, ZEROCOPY-W4A-S4-REVIEW;
host.rs own_precondition / relay_exact; supported.rs precondition; own_state.rs landed/drain/may;
own_wire.rs line_of / land; tools-ab\ab.py; the run's env.txt and victory.log.