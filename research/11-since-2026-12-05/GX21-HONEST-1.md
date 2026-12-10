# GX21-HONEST-1: honest frame-done signals (origin, PresentX, flip) behind VICTORY_HONEST_PACING (2026-12-05)

Author: implementation sub-agent (Opus), task GX21-HONEST-1 (user order 12-05 20:1x). Worktree `build-gx21-honest`,
branch `max/gx21-honest` off b4ea9748c. Kit GDKX 10.0.26100.9661 (own words only). Labels: KIT / MEASURED / CODE / GUESS.
No refute round (brief). Builds on GX21-FAITHFUL-ORIGIN-1, GX21-REFUTE-A/B, PRESENTX-HOLD-1 + REFUTE-A/B, PACE-COUNT-1/REVIEW-1.

Sources used: (1) graphify-notes: found PRESENTX-HOLD-1 + its refutes (the earlier paper design of part (a)); (2) graphify-code:
`frame_wait`, `origin_wait_for`, `flip_wait`, Book, `present` (queue.rs) located, lines then re-read in the worktree (graph is a
snapshot); (3) kit: WaitFrameEventX page re-read in `[kit-dir]` (return value + remarks); SetFrameIntervalX /
PresentX through GX.md rows GX-A21..A26 (not re-read). (4) Exa: not used: no driver or D3D12 question here, all facts are kit + code.

## 0. What the switch does (one line each)
`VICTORY_HONEST_PACING` (live `honest_pacing`): `0` (default, old path) | `present` | `origin` | `all`. Levels stack.
- `present` (a, GX-A23): PresentX of token T returns only once frame T-P has landed (its present and every flight of it and of older
  frames in our line: GPU fence passed AND landed), T = newest plane token over all planes, P = the title's period. Unconditional:
  for a token the console would have given S_OK (T-P done) it is a no-op; for an early token (or a clock S_OK at level 0) it is the
  console's block. Placed at the END of present (the present is already on the card; only the title's return is late).
- `origin` (b, GX-A21): the origin about to hand token T returns S_OK only if frame T-P has landed (and our clock tick passed, as
  today); else S_FALSE, with the token only if the title asked token-on-timeout (as the console). Poll (time-out 0): a look, no wait
  (card count read with try_lock: a busy look = "not known landed" = S_FALSE, counted). Finite time-out: waits for T-P up to the
  time-out, then the clock gets only what is left (one deadline: REFUTE-A P1-2). Infinite: waits up to MOST (250 ms), then S_OK
  with a counted give-up (deadlock guard, an early hand-out: STOP line).
- `all` (c, GX-A25): the flip wait returns once the oldest presented frame not landed yet has landed (= today's `frame_throttle=flip`
  wait, `flip_wait`), then the clock with what is left of the time-out. Skipped when `frame_throttle=flip` already ran it.

## 1. Contract map (rule -> code today -> this change -> status + test)
| Rule | Today (CODE) | `honest_pacing` | Status, test |
|---|---|---|---|
| GX-A21 (G) origin S_OK => frame T-P done | clock tick (frame.rs:357 `next_tick`; throttle level 0 pinned throttle.rs:920) = README row 1 | `origin`: S_OK only if T-P landed in our line | KEPT at `origin`/`all` (stricter: "landed" = GPU fence + our landing, all queues). Test `contract_gx_21_honest_origin_ok_only_after_t_minus_p_landed` (must-fail: the clock verdict) |
| GX-A22 (G) period P 1-4; new P at the next flip | logged only (frame.rs:125) = row 3 | P from `set_interval`; lowering at once, raising once the first frame presented after the ask has landed; 0 / >4 refused + counted; never asked: 3 (MEASURED title value), printed "assumed" | KEPT, stricter-first. Test `contract_gx_22_raised_period_waits_for_the_next_landed_present` (must-fail: raise at the call) |
| GX-A23 (G) early token's PresentX blocks until the real origin | returns at once (queue.rs:1034) = row 4 | `present`: blocks until T-P landed (the memory half of "the origin"; our clock half is NOT waited: pacing only, looser on latency, named) | KEPT for T-P. Tests `contract_gx_23_present_waits_for_t_minus_p` (must-fail: no-op hold, and back=P-1 / P+1 mutations), `..._uses_the_newest_plane_token`, `..._covers_late_flights` |
| GX-A23 (G) S_OK token not held | n/a | a token whose T-P had landed finds it landed (landing only grows): no wait | KEPT. Same test (landed-at-once case, 0 sleeps) |
| GX-A24 (G) one present per token, order, per-plane tokens | unchanged | hold only delays the return; newest token over all planes (72-byte retail stride, safe read) | KEPT |
| GX-A24 flags (row 5) | DO_NOT_WAIT / IMMEDIATE ignored | ignored; the hold blocks regardless | SILENT combination, counted nowhere (named open) |
| GX-A25 (G) flip | clock tick | `all`: the next landing of a presented frame (existing `flip_wait`) | KEPT at `all`. Test `honest_flip_waits_for_the_oldest_unlanded_frame` (reuses flip_wait; must-fail: level below `all` returns at once) |
| GX-A26 (S) present behind its frame's lists | n/a | "T-P landed" = Book mark: present + every flight of frames <= T-P (A6 late flights raise it) | SILENT; ours STRICTER. Late flights counted (`Book.late`) |
| GX-A31(b) (S) reuse on frame events | n/a | no new licence; we only stop saying "done" early | SILENT kept |
| CP-A2 / CP-A25 | late (L0) read legal only while no "done" told | at `origin`/`all`: no frame event says T-P done before it landed | KEPT at `all`; at `present` only the present door (origin still a clock: row 1 residual counted as "held S_OK tokens") |
| GX-A16 / ours: bounded waits, no lock of ours held | n/a | every wait <= MOST, condvars on BOOK / LINE; no caller lock held (end of present; frame.rs wait) | KEPT. Test `honest_waits_give_up_at_the_bound` (30 s watchdog) |
| Title-visible | — | origin may return S_FALSE where it said S_OK; PresentX / FLIP may block | console behaviour, but a DEFAULT change needs the user's sign-off. Off by default |

Where we are STRICTER than the contract: "done" = GPU fence passed AND landed in our line, every queue. LOOSER: the clock half of the
early present's origin (pacing), P assumed 3 if never asked (looser for a P=1/2 title: counted "assumed"), the infinite-wait give-up.

## 2. What it closes (README sec 5)
- `present`: row 4 (GX-A23). Row 31's present door. Row 1 stays (origin is a clock; residual counted as `held S_OK`).
- `origin`: rows 1 (origin half), 3, 4. Row 31 for every frame event but the flip. SILENT row 3 (GX-A31) still a guess, but no
  longer resting on a clock tick for the origin.
- `all`: rows 1 (both halves), 3, 4, 31 (as far as frame events go). Open: row 2 (reader half of refresh: CP-A17 host rule), row 5
  (flags), in-frame reuse (the title's own race, CP-A25), SILENT row 15 (GX-A26, we are stricter).

## 3. Not decided by this build (U_Lim)
Whether the face stretch moves: earlier MEASURED data (drain 2 depth 1 stretched; `flip` stretched at cap 64; `gate` clean at +8-9 ms)
predict NOT (GUESS ~75 %): the PresentX hold at depth P=3 binds less than `gate` (depth 1). The run answers it with the eye.

## 4. Built (2026-12-05 20:3x)
Commit 16d07cc09 on `max/gx21-honest` (parent b4ea9748c), author MAX, one stage. Files: `throttle/honest.rs` (new), hooks in
`frame.rs` (origin/flip verdict before the clock; one deadline), `queue.rs` (hold at both present returns, after the present is in
the line; `newest_plane_token`), `perf.rs` (live switch), `throttle.rs` (module, line, tests).
Exe: `rel045-dev2-check\cause-b1-rev\play-coolfox\victory-gx21-9353742C.exe` (sha256 9353742c23b1...ac765).
Tests: 11 new (throttle.rs 10, queue.rs 1), all pass; throttle::/queue::/frame:: modules 102 passed. Source mutations (hold target
T-P+1; origin always "landed") fail 5 of them. check.py vs b4ea9748c: NO NEW FAILURES (menu 150/1 known on base; hostpoolcount,
ladder, refreshclass, coz matched by path but ran NO tests: no observation, not a pass).
MEASURED context (MAX run 20261205-201152, level 0, pace count): early tokens 0, depth never > 1, P assumed 3 (title never asked):
the hold and the honest origin should never bind on this rig, expected cost ~0 ms (GUESS until a run). Stretch seen in that run with
no early frame events: not this mechanism (LAND-CHANGED-1 owns the landing).
