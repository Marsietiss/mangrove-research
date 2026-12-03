# PB23-TITLE-SYNC-1: does the title wait before reusing an L0-read ring slot? (read-only, 12-02)

Labels: KIT / CODE / MEASURED / EXA / GUESS. Tree: build-substrate-wire c651a290e. Paths are under
build-substrate-wire/crates/victory-gpu/src unless noted.

## Verdict: (b) is the likely cause (CODE); (a) NOT found; (c) not excluded. Nothing here is MEASURED for this title.
- (a) no: every title-visible completion we make for a flight (fence value, bottom-of-pipe label write, queue Signal)
  is told only after the card has run that flight. No CPU-at-record or CPU-at-submit signal found on the default path.
- (b) yes, by default: the title's frame events (origin, flip) are clock ticks with no landing condition, so frame
  pacing can run ahead of what the console allows. That is the route the kit allows a title to use to reuse
  per-frame memory without a fence.
- (c) cannot be told apart from (b) without the count below; reuse with no signal at all would be (c).

## Evidence
1. CODE, labels and fences are told late (keeps SY-3, CP-A25; PB-6 spirit):
   - `list.rs:2628-2646` write32/write64 do not store: they call `defer_write` (`list.rs:2702`) -> `HostList::defer_write`
     (`host.rs:13578`, "stores once the list has run").
   - `queue.rs:777-800` `signal`: with flights in the air the value is pushed as `Late::Signal` behind them
     (`host.rs:6775-6791` `late_signal`); `fence::signal` runs at once only when the line is empty and nothing is
     settling (no flight in the air). `signal2_x` (`queue.rs:766`) and `signal_x` (`queue.rs:916`) take the same road.
   - Applied only at `host.rs:10504-10511` (`relay_land`) and `host.rs:11246-11247` (`settle`): after the card ran the
     flights (`relay_worker` takes only `landable` flights by `GetCompletedValue`, `host.rs:7174-7186`), after
     copy-backs, in line order. Doc at `host.rs:3985-4020`: told "when the card has really run the work ... never earlier".
   - On by default: `shadow.rs:2309-2317` (relay on unless VICTORY_RELAY=0); `host.rs:4027-4045` (late stage 3 under relay).
   - So a title that waits on its own fence or label before reusing a slot is safe under L0. KIT (via KIT-MINE items 3-4):
     a title must fence before it frees or reuses memory the GPU reads; a bottom-of-pipe label alone promises nothing about
     data, so we are later than the console, never earlier.
2. CODE, frame events are not tied to the card by default (SILENT as a rule id; KIT-MINE open question 5):
   - `frame.rs:335-400` `wait`: ORIGIN and FLIP sleep to the next clock tick; token is a counter. `throttle::frame_wait`
     (`throttle.rs:606-627`) returns at once at level 0 (`_ => return`).
   - `release_defaults.rs:108`: `frame_throttle` is among switches left off; `perf.rs:879-886`: default 0 = the clock.
   - MEASURED earlier (MAX-THROTTLE-1, run 20261129-123909): period 3, ORIGIN polled with time-out 0 and token on timeout,
     infinite FLIP wait, own fence after each Present. Its table (L69-70) records that our flip never waits for the card.
   - KIT (KIT-MINE item 2): with a faithful flip a title may rewrite frame N's slots once N is flipped; a flip of N implies
     N's GPU work finished. Ours returns on a tick, so if the card runs a flight later than a tick, the title reuses the
     slot before our L0 read. The L0 read happens at card execution (CARD-CANARY-1 L10-20; MEASURED there: the canary
     delivers newer-epoch bytes to the earlier flight).
3. CODE, depth in the air is capped by lists, not frames: `host.rs:4326-4356` `late_most` = 32 host lists (256 under the
   opt-in fast pair, `release_defaults.rs:76,177`). The kit gives no list limit, only frames (KIT-MINE open question 4).
   GUESS: usually under one frame. MEASURED earlier (MAX-THROTTLE-1 L82-83, exp/frame-origin build only): at most 1 frame in
   flight with the origin rule.
4. CODE, our own doc already says it (`host.rs:4015-4019`): memory the title rewrites between two submissions without
   waiting may be seen by the first's shaders, "as on the console". If the quilt comes from such a title, it is (c); the
   console would show it only if its GPU runs after the rewrite, and ours runs later. GUESS.

## Smallest count that measures it (switch-gated, off = byte-identical)
Switch `VICTORY_L0_REUSE_COUNT=1` (live `l0_reuse_count`, default 0; off = one relaxed load, nothing else). Diagnostics build.
- At L0 record: note per flight number F the ring range [lo,hi) it reads directly; state "pending" until the card ran F
  (cleared at `card_done`, `host.rs:9904`).
- Keep `told_flight` = highest flight whose Late::Signal / Late::Write was applied (`host.rs:10504-10511`, `11246-11247`),
  and, per FLIP/ORIGIN tick handed to the title (`frame.rs` after the `fetch_max`, ~L384), the flight number current then.
- At each title write that opens a guarded ring block (the write-fault path THROTTLE_PROBE already hooks,
  `throttle/probe.rs`): if a pending flight F reads an overlapping range, add to exactly one bucket:
  A  a fence/label for a flight >= F was already told before this write (our signal true too early: (a));
  B  no such fence/label, but a FLIP or origin tick was handed out after F's present was sent (frame event let it run on: (b));
  C  neither (title waited on nothing of ours: (c)).
  Log per frame and total; a STOP-RUN line when A > 0.
- Must-fail cases (unit tests, no game): (1) record F, apply Late::Signal for F, write into [lo,hi): A=1, B=C=0 (fails if
  told_flight is read from the wrong place). (2) F pending, tick handed out after F's present, no signal, write: B=1.
  (3) F pending, nothing told, write: C=1. (4) write outside every pending range: all 0. (5) F cleared by card_done
  before the write: all 0. (6) switch off: no counters, frame line identical.
- In-game confirm: one run at frame_throttle=0, one at `writer_n` (existing switch, `throttle.rs:36-39`). If (b) is right,
  B falls to 0 under writer_n and the quilt should go with it; B still > 0 means the title does not use the frame bound;
  C dominating means (c); any A > 0 means a hole in our signal order.

## Contract rules
- Keeps: SY-3, CP-A25 (completion told after the work, finding 1); PB-6 (our fence follows landing).
- SILENT: frame-event faithfulness has no rule id I found; making frame_throttle default changes title-visible timing,
  so it needs the user's sign-off (CLAUDE.md SILENT rule).
- PB-23 stands: a snapshot is the only fix that does not depend on the title's pacing; this note only says how the title can
  reach the hazard.

## What I could not check
- Sources: I did NOT run graphify (explain/query) or Exa. I read the worktree directly at the places KIT-MINE and the
  notes already named, because the question needed line-level reads. So callers of `late_signal`, `Late::Signal` and
  `defer_write` are not graph-cross-checked, and a hole (a signal set from a path I did not open: DirectStorage, query
  resolves, timestamps, CopyPageMappings) is possible.
- KIT: kit claims come from ZEROCOPY-KIT-MINE items 2-4 and MAX-THROTTLE-1, not re-read from the kit files; docs/contracts
  SY/GX rule text was not reopened.
- The real lag (in frames) between L0 record and card execution was never measured; no run was made.
- Whether the quilt ring is rewritten in-frame (ring wrap) or across frames: unknown; in-frame reuse points to (c).
- WaitX stub (`queue.rs:1418`) and Wait32BitValueX not read.

## VERDICT (MAX, 08:4x 2026-12-02, after PB23-COUNT-REFUTE-A + -B, both BUILD WITH CHANGES)
- COUNT AS PROPOSED = NOT BUILT. Both P0-1: the probe 'wrote' hook is on the guarded fault path; L0 heaps sit on unguarded write-watched private runs, so title stores there raise no fault -> A=B=C=0 would be a false zero (CODE; CARD-CANARY-1 MEASURED that only the write watch names them). The write watch is past tense (no time stamp; RESET would lose title writes, MEM-7/PB-10), so attribution misfires both ways.
- Ground truth both refutes ask for = diagnostic CPU snapshot of the L0 source at record, compared with the destination at that flight's own fence = the EPOCH-1 production canary (Codex's EPOCH-COUNT lane). No second copy of it here.
- PACING ROUTE DEAD ON COST (refute B P0-2, MEASURED board 12:00 11-30): writer_n does not wait for read-only L0 flights ('B falls to 0' by construction), and the gate hold measured ~43 ms/frame vs the ~0.45 ms L0 saves. A want=readers arm would serialize the card behind the title: same order of cost. Not pursued. Frame-pacing faithfulness (CP-A16 already broken at level 0) stays a separate, SILENT-by-contract question for the user.
- So PB-23 stands as written: snapshot (or exclude) mutable rings; L0's own value is ~0.45 ms; the prize is the trim on the proven GPU-RO ring (EPOCH-1 refute B). Branch max/l0-reuse-count removed unused.

## CORRECTION (MAX, 10:0x 2026-12-02)
The 'pacing route dead on cost (~43 ms hold)' line above misread the board: at 11-30 12:00 the gate's 'origin held ~43 ms/frame' is how long the origin waited (overlapping card work); the frame-time cost was ~8-9 ms (37-38 -> 45-47 ms), and the gate cleared the stretch by the user's eye. By contract (README rows 1 and 31, CP-A2, GX-A21) honest frame events make the direct read legal without a snapshot. A GX-A21-as-written level (origin N+P after frame N's flip, P = the title's period) is being designed: GX21-FAITHFUL-ORIGIN-1.md. The count itself stays closed (blind hook).
