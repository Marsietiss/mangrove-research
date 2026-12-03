# MAX-THROTTLE-2: frame throttle `writer` / `writer_n` and the throttle probe (2026-11-30)

Branch `exp/max-batch9b`, worktree `W\build-max-batch9b`. Commits on d81fdcd2c: `de5e94e4c` (merge of exp/max-rangememo 014ea0d5b;
switch arrays kept whole, `perf::ALL` 71 and `SWITCHES` 91), then `aa56a2df6` (the writer throttle and the probe: **the exe**) and `c136650bb` (writer flights by kind on the throttle line; tested, not in the exe). Tip **c136650bb** (not pushed).
No game run. Kit: GDKX 10.0.26100.9661, `[kit-dir:52e6d8ab]`; docs root
`...\Microsoft [kit-docs-root]/` (`KIT\`). Kit points are in my own words.
S = `build-max-batch9b\crates\victory-gpu\src`.

Decided in game before this (batch9b run 20261130-115655, user's eye, stretch spot): cap 64 stretches with throttle 0, with
pass_frame 1 and with throttle flip. Throttle **gate** is clean at caps 64 and 256, but costs the 256 gain: 45.0-45.7 ms at 6.75k
draws (~6.7 us/draw against ~5.8 without it), origin held ~43 ms a frame. pass_frame's wrong-frame fires were 0.

## 1. Kit answer (question 1)

**What the title may assume when it starts frame N+1's CPU work.**
- **Nothing about frame N's card work being finished.** The title polls the origin with time-out 0 and token-on-time-out, at period 3.
  The CPU may run up to P-1 frames ahead. An early token is held only at that frame's PresentX
  (`[kit-ref:f03dc5b6]`, Remarks;
  `[kit-ref:280507b5]`, "High-level workflow"). The deadline rule
  (`[kit-ref:d9db9f60]`, Remarks) holds frame N+1 until N has flipped, but with token-on-time-out it holds only
  PresentX(N+1), not the CPU work (MAX-THROTTLE-1 s1 and refute #2).
- **The GPU results it reads must sit behind a sync point it has seen pass.** Two rules combine:
  - For the CPU to read what the GPU wrote, the producer's caches must be written back at the end of the pipe, and the CPU must then
    see a value the GPU wrote after that (`[kit-ref:798aa357]`: the
    producer/consumer steps, where "CPU" is one of the parties, and the end-of-pipe fence part).
  - The title-visible signals are:
    - a fence value (`[kit-dir:a8e1e155]...`);
    - a bottom-of-pipe value write with the L2 write-back flags
      (`[kit-ref:5a6750bb]`);
    - a flip, which means the frame's work is done (MAX-THROTTLE-1 s1, my inference).
  - Everything the title reads back (query results, read-back buffers, compute output in its own memory) lies in queue order before
    one of these signals.
- **Memory the GPU may still read or write is the title's to keep its hands off.** The title fences the end of GPU access before it
  reuses or frees memory, and it double-buffers frequently updated data (`[kit-ref:f1533fe9]`,
  the resource-destroy bullet; `[kit-ref:0238014e]`).

**So:**
- **Must have landed in title-visible memory when the title looks:** every GPU write into title memory that lies before a fence or
  bottom-of-pipe value the title has seen. That covers read-backs, query resolves, compute output in title buffers, copies into
  title memory and the bottom-of-pipe values themselves. On the console these writes are in memory as soon as the GPU makes them
  (one copy, nothing versioned). Nothing about the frame boundary makes them land; only the title's sync objects order them.
- **May still be running:** everything else of frame N. That means render-target and depth work, post-processing into textures, the
  present's copy, and any pass that only reads title memory.
  - The console reads title memory as the list runs. The title promises (by fencing) not to change memory a running pass still reads.
  - It does not promise to have waited for those passes before it starts N+1. P=3 with token-on-time-out says the opposite.

**What differs in ours (why a landing gate is needed at all).**
- The card writes the host's copies. Those writes reach title memory only when the flight **lands** (copy-back, fetch and merge,
  read-backs, bottom-of-pipe writes: `S\host.rs` `relay_land`, 9565-9726), not while the GPU runs.
- Reads are the reverse. Title bytes are **taken when a flight is prepared** (refreshes, fills, copies), so a pass that only reads
  does not depend on the title's later CPU writes.
- So frame N's flights that write title memory are the only ones whose landing changes what the title sees. Read-only flights cannot
  change title memory. The title cannot observe them except through a fence, which lands in line order behind them.
- The judged result (gate clean, flip and pass_frame not) says the title's N+1 work, or our N+1 preparation, meets bytes that one
  of frame N's writer flights had not landed yet. This is consistent with MAX-THROTTLE-1 s3.
- **Holding the origin until frame N's last writer flight has landed** gives the title every title-memory effect of frame N before it
  starts N+1, which is stronger than the console for those bytes. Frame N's read-only tail keeps flying, which the console allows
  too. This is the cheapest wait that still covers the hazard that the gate covers, if the hazard is in title memory.
  - Not a kit rule: the kit has no landing. It is the kit's "the title sees GPU writes it has synchronised on" mapped onto our
    landing, plus the observed fact that the title does not synchronise as tightly as our late landing needs.

## 2. Design

`VICTORY_FRAME_THROTTLE` / live `frame_throttle`: `0 | flip | gate | writer | writer_n`, **default 0** (unchanged path)
(`S\perf.rs:825`, `:849`; menu `S\host\modmenu.rs:520`). The hook is unchanged: `S\frame.rs:350` -> `S\throttle.rs` `frame_wait`
(:577; levels 3/4 at :586).

**writer** (`S\throttle.rs` `origin_wait_for` :368 with `Want::Writers`, back 1):
- The origin handing out token T finds the frame of the present whose plane token was T-1, the same way the gate does: by token;
  on the presenting thread, the newest present; otherwise it waits (bounded) for the present call.
- It then waits until that frame's present has been **handed to the card** (A4, `sent`). After that every flight of the frame is in
  the line, except another queue's late ones, which A6 counts.
- It then waits for the **writer mark**: the highest landing mark of the writer flights of that frame **and every older frame**
  (`Book::look_for` :233). Landings go in line order (I6), so this covers every flight before the mark.
- With no writer flight, it returns as soon as the present was handed to the card.
- It is bounded by `MOST` = 250 ms, and give-ups are counted (also apart while holding or loading, A5).

**writer_n**: the same for the frame of token T-2 (one frame more slack). On the presenting-thread fallback it uses the newest present
less one.

**What counts as a writer flight.** `S\host.rs:4335` `writes_title`. It returns the kind bits from `S\throttle.rs` `WRITES_*`. A
flight is a writer if any of these holds:
- `back` has a range (shader writes declared into host copies, copied back), or its `card` plan has a range that is not `picked`
  (pieces of copies in the card's memory fetched and merged, including the pieces `lazy` left pending): **copy-backs**;
- `texture_back_ranges` is non-empty, or one of its lists has `backs` or `texture_backs` (`read_backs` :8074, `crate::texback`):
  **read-backs** (texels, buffers, queries);
- `own` copied into title memory on the card (`card_steps::Taken::copies_any`, `S\host\card_steps.rs:1451`): **copies on the card**;
- it has bottom-of-pipe writes (`Late::Write`): **bottom-of-pipe**.

This is the same set that `card_steps::writers` (`S\host\card_steps.rs:375`) names, plus the card plan's fetches.

**Not writers:**
- fence signals (`Late::Signal`): whoever reads a fence waits for it, and it lands in line order;
- work that only writes the card's own memory: render targets, host textures, the present's copy.

**Where flights are marked.**
- `send_late` (`S\host.rs:9961`; writer flag :9985, mark and `throttle::flight` :10012).
- `execute_own_marked` (:10161; only a writer is marked, :10193; the present's copy writes nothing).
- Frame = `passframe::entry_frame()` (A6).

**Counters, on the frame throttle line** (`S\throttle.rs` `line` :601; always on, lean exe too):
- origin held ms each and **per frame**;
- per origin wait, of the frame it waited for:
  - its flights;
  - of them, the writers;
  - **those still in the air at the return** (mean, most);
  - whether its present was still in the air;
- (c136650bb, not in the 9c exe) flights sent ahead per frame, writers per frame, by kind: copy-backs, read-backs, copies on
  the card, bottom-of-pipe, and **bottom-of-pipe only**.

**Probe** (`S\throttle\probe.rs`, `VICTORY_THROTTLE_PROBE=1`, default off; one `OnceLock` load per call when off):
- **What it counts.** Every title write that opens a guarded block or is put in beside its guard (`S\watch.rs:5857`, `:5976`, in the
  fault handler) is checked against the flights still in the air.
- **What each flight is checked by.** Its 64 KiB blocks of two kinds:
  - read when prepared (`prepared_ranges`, `S\host.rs:4349`: refreshes, fills, the title's buffer copies, textures, planes, copies at
    their place, host steps);
  - written when it lands (`card_steps::writers`).
- **Line:** `throttle probe per frame` gives the hits of the **previous** frame's flights, split into "it writes that block when it
  lands" and "only read it when prepared". It also gives hits of older frames and of the title's own frame, writes not looked at,
  and the four blocks hit most.
- The handler only `try_lock`s, so it never waits. Pruning follows `relay_land`'s landed count (`S\host.rs:9686`).
- Kernel write-watch writes (no fault) are not seen.

**Invariants.**
- W1: with `writer`, an origin return that did not give up means every writer flight of frame T-1 and of older frames has landed.
  That holds for every writer recorded before T-1's present was handed to the card.
- W2: it never waits for a flight that does not write title memory, beyond the line order.
- W3: `writer_n` is W1 for T-2.
- I3/I5 of MAX-THROTTLE-1 still hold: no lock of ours is held while waiting, and level 0 is unchanged.

## 3. Tests (5080 PC, no game; BUILD-HOLD around cargo only; `-j 8`; test exe `--test-threads=1`)

**New, `throttle::tests`:**
- `writer_returns_after_the_last_writer_and_before_the_read_only_tail`: the frame is W R W R R P.
  - The origin returns only after the second W lands (≥ 20 ms).
  - Landed count 3 of 6 at the return: R R P still in the air.
  - Counters: flights 5, writers 2, in the air 2, present in the air.
  - The gate on the same book gives up at 6.
- `writer_covers_older_frames_writers_and_needs_no_landing_without_writers`: an older frame's unlanded writer holds it. With no
  writer anywhere it returns at once (mark 0).
- `writer_waits_for_the_present_to_be_handed_to_the_card_first` (A4 for writers).
- `writer_n_waits_for_the_frame_before_the_previous`: covers token T-2, with T-1's writer still in the air, token 2 gives nothing,
  and the newest-less-one fallback.
- `random_writer_timelines_never_return_before_the_writers_landed`:
  - **2,000 random fake-GPU timelines with `writer` and 1,000 with `writer_n`**. Each has 0-5 flights per frame, half of them
    writers, late other-queue flights, lane lag 0-3, random landing delays, and a stall every 100th timeline.
  - At every return: the frame is the one 1 or 2 tokens before; the mark covers every writer of that frame and older ones; the card
    has landed it; no give-up without a stall; give-ups counted in stalled ones.
  - Returns with the frame's read-only tail or present still in the air are counted and must be > 0.
  - **Result:**
    - `writer`: 32,364 waits, 0 early, 0 give-ups outside the stalls (71 inside), **7,940 returns with the frame's read-only tail in the air**;
    - `writer_n`: 16,232 waits, 0 early, 35 give-ups in the stalls, 29 returns with the tail in the air;
    - the gate's own random test still passes: 32,364 waits, 79 give-ups in the stalls.
- `writer_kinds_are_counted`; `the_writer_levels_are_registered` (perf choices and the mod menu entry).
- Existing: the throttle tests unchanged, and `random_timelines_never_return_early` (gate, 2,000) passes with random writer flags.

**New, `throttle::probe::tests` (3):**
- writes are told apart by the frame and kind of the flight they hit; landed flights drop out;
- a write while the lock is held elsewhere is counted as busy and not waited for;
- block joining.

**Results:**
- `throttle::` 17/17 first run (50.7 s), then 18/18 with the kinds counter (56 s). **Run `--exact` alone: 29/29** (throttle 15, probe 3, drain 3, frame 8).
- perf 5, host::modmenu 48 (registry), passframe 5, drain 3, frame 8, queue 17: all pass.
- range_memo after the merge:
  - `shadow::memo_tests` 5/5 (158 s);
  - `watch::tests::a_memoized_range_is_taken_again_after_a_write_through_another_view` passes;
  - `watch::many_askers_tests` 12/12.
- `cargo check -p victory --features diagnostics` passes. No new warnings in touched files.

## 4. Build

- **LEAN exe:** `cargo build --locked --release -p victory` (no diagnostics).
- **Copies:** `victory-batch9c.exe` (+pdb) in `W\play-coolfox\` and `W\freezerun-20261129-213123\Mangrove-0.3.0-dev.1\play-coolfox\`.
  SHA256 `1A30657AD2A11E5527767C92BE2C522A6495B93C4A97E7CB483992DBDE87BE27`, built from aa56a2df6.
  - The c136650bb build (`build-max-batch9b	arget
eleaseictory.exe`, SHA256 2EF1CF49...) is not copied.
  - A 9c run from the freezerun copy started at 12:29, so neither copy was replaced.
  - Its only addition is the "writers by kind" part of the throttle line.
- **Launcher:** `Play-max-batch9c.cmd` in both folders, a copy of Play-max-batch9b.cmd (CRLF kept, `file` says CRLF), with:
  - run tag `max-batch9c`;
  - `EXE=victory-batch9c.exe`;
  - `VICTORY_RANGE_MEMO=0`;
  - `VICTORY_THROTTLE_PROBE=1`;
  - pass_frame, frame_throttle and table_same at 0 (flipped live);
  - OWN_CPUS unset, as 9b run A.

## 5. Judge plan (one session, stretch spot, user's eye; ~5 min)

**Setup.**
- Play-max-batch9c.cmd, free-roam save, warm cache.
- Stretch spot (-2029.14, -5326.99, 5.98), camera on the shop front.
- **Cap 256**, set exactly as in the 256 phases of run 115655.
- Settle 8 s after each switch. FG off if the route A/B says so (12:14), and the same for all phases.
- ms at matched draws with the walk sampler. Use us/draw if draws differ by more than 5%.

**Phases (live `set_switch frame_throttle`):**

| | frame_throttle | Question | Expect |
|---|---|---|---|
| A | 0 | control: must stretch at 256 | ~5.8 us/draw |
| B | **writer** | clean? ms | between A and D; the line's "still in the air at its return" > 0 is the speed kept |
| C | **writer_n** | clean? ms (if B clean, the cheaper point) | nearer A |
| D | gate | control: clean, ~6.7 us/draw (45-45.7 ms at 6.75k) | as 115655 |

**Read per phase:**
- user verdict;
- ms / us per draw, P95, the share of frames over 50 ms;
- throttle line:
  - origin held ms per frame;
  - flights, writers, still in the air at the return (if this is ~0 and the present is always in the air, writer = gate: the
    last flight is a writer);
  - writers by kind (needs the c136650bb build) (if **bottom-of-pipe only** is the frame's tail, a variant that leaves pure bottom-of-pipe flights out is the
    next step: they are sync values the title polls itself);
  - give-ups 0 outside holds;
- probe line:
  - at A, hits on blocks the previous frame's in-air flights **write** (the suspected conflict) vs **only read**, and the top blocks;
  - at B and C the "writes" hits should fall to ~0 if writer is the right cut. Hits that remain on read-only blocks at a clean phase
    say those are harmless.

**Readings.**
- **B clean:** keep `writer` (C if also clean and faster). The speed kept is its ms against D at matched draws.
- **B stretches, D clean:** the hazard is not in title memory alone. It also needs the read-only tail landed: host textures, or our
  N+1 preparation meeting card-side state. The probe's top blocks at A and B name the memory for the next cut.
- **STOP-RUN** once B, C and D each have a verdict and a ms number. Stop at once on give-ups above 0 outside holds for more than one
  line, a hang over 1 s, black or garbage meshes, or a crash.
