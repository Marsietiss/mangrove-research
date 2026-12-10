# MAX-TITLEWINS-1: the title's later write wins over an older flight's landing (`title_wins`, `landing_yield`) (2026-11-30)

Branch `exp/max-titlewins`, worktree `W\build-max-titlewins`, from `exp/max-batch9b` aa56a2df6 (= the 9c exe). Own target dir.
Tip **0153d5750** (not pushed). No game run. S = `build-max-titlewins\crates\victory-gpu\src`.
Kit: GDKX 10.0.26100.9661, `[kit-dir:52e6d8ab]`; docs root
`...\Microsoft [kit-docs-root]/` (`KIT\`). Kit points are paraphrased; nothing copied.
Already mined and reused: MAX-THROTTLE-1/-2 s1, MAX-ALIASCARD-2 (case (h), fix L, refute Y1 and its "L false title changed" risk),
MAX-GDKX-TRACKING-1.

## 1. Kit answer (question 1)

**What the console does.**
- One memory. CPU and GPU share unified memory (`[kit-ref:0238014e]`, the opening
  memory section and "Memory coherence and access flags"). A shader write reaches that memory once the producer's caches are
  written back at the end of the pipe (`[kit-ref:798aa357]`, the producer/consumer steps).
  There is no second copy and nothing lands later.
- So for one byte, whichever store reaches memory last is the value. The title orders its own stores against the GPU's with
  fences, bottom-of-pipe values and its frame depth (MAX-THROTTLE-2 s1). Memory the GPU may still write is the title's to keep its
  hands off (`[kit-ref:f1533fe9]`, the resource-destroy bullet). A title CPU store for
  frame N+1 into bytes that frame N's GPU work writes is therefore made, by the title's own protocol, after that GPU write:
  **the title's store is the later write and stays.**

**What the landing must do so that order holds.** In ours a flight's shader writes reach title memory only when it lands, which
can be after the title's newer store. For each byte the landing would change, it has to decide which write is the later one
on the console:
1. If the title did **not** change the byte since the flight took title memory (title byte == the copy's reference), the card's
   byte is the only write: land it (as now).
2. If the title changed it **and its write came after the flight was put in the line** by the title (the title's submit call),
   the title's store is the later write: **keep the title's byte**, and move the copy's reference to the card's byte, so that no
   later landing takes the same card byte for new.
3. If the title changed it but **before** the flight was put (the copy lags: a store no refresh had brought in yet,
   MAX-ALIASCARD-2 refute Y1), the shader's write is the later one: land the card's byte (as now).
- Cases 2 and 3 look the same to a byte compare (title != reference). Only the time of the title's write tells them apart, so
  the rule needs a **title write stamp**, never the lagging reference alone.
- Alternatively, as on the console, the title's store must not happen before the landing: hold the title's write until the
  flights of older frames that write that block have landed (`landing_yield`). That is a targeted form of the whole-frame gate.

## 2. Design

**(L) `title_wins` / `VICTORY_TITLE_WINS`** (live, `0 | 1 | alt`, default 0 = old path; S\perf.rs, menu S\host\modmenu.rs, code
S\titlewins.rs).
- **Title write stamps.** The fault handler (S\watch.rs `on_write`) notes the time ([`descriptor::sync_clock`] in µs) of each title
  write that opens a guarded 64 KiB block, and of each store put in beside its guard (`titlewrite::store`). The stamps live in a
  fixed table of 2^18 atomics (block number -> 24-bit key + 40-bit µs). The handler never allocates or locks (the table is made
  on the submit thread first). A slot taken by another block reads as "not known", which falls back to the old path.
- **Flight put time.** Each `Flight` (S\host.rs) carries `put`: when the title put its submission in the line
  (`descriptor::preparing_put`, the behind-queue's `stamp`, taken along as the max of the merged entries). Off the preparing
  thread it is "now". This is the title's submit time, not our preparation, which runs up to 64 submissions behind (refute Y2).
- **Landing.** `relay_land` keeps, for every declared range of every flight in the batch, the flight's `put`. Each joined span
  gets the **latest** `put` of the flights whose ranges meet it (`titlewins::latest_put`): a title write counts as "after" only
  if it came after every flight that may have written those bytes.
  - land path (`Shadow::land_back` -> `land::piece`): `titlewins::keep_title` runs first on the piece (one 64 KiB block).
  - relay path without `land` (`Shadow::relay_merge` -> `merge_piece`): `titlewins::keep_title_read` on the bytes already read.
  - Both: if the block (or the same pages at another address, `inplace::shown_elsewhere`) has a title stamp later than `after`,
    every byte with `card != reference` **and** `title != reference` keeps the title's value, and the reference takes the card's
    byte (`keep_bytes`). The unchanged merge then puts every other card byte in. A GPU write the title did not touch always lands.
- **Precision.** Per byte for "who changed it" (byte compare), per 64 KiB block for "when the title wrote" (the guard's unit).
  Known limits, all falling back to the old path (card wins):
  - title writes to a block whose guard is already open (no fault until a copy takes and re-guards it), and kernel write-watch
    memory (no faults);
  - a title store that puts back the reference's exact byte;
  - copies in the card's memory (`relay_card_back`, two-sided) and the synchronous path. The synchronous `back_piece` already keeps
    the title's byte where it changed (S\shadow.rs, `(h != o) & (t == o)`).
  - Within one block: a byte the title changed before the put, but which no refresh brought in, is kept if the title also wrote
    the block after the put (the Y1 risk at block granularity). The test of case 3 covers the per-block stamp.

**(T) `landing_yield` / `VICTORY_LANDING_YIELD`** (live, `0 | 1 | alt`, default 0).
- A book of the flights in the air that write title memory (S\titlewins.rs `Book`): frame (`passframe::entry_frame`), line mark,
  and the 64 KiB blocks they write (`card_steps::writers` spans, the probe's set). It is fed in `send_late` /
  `execute_own_marked` only while the switch is on (writers only), and pruned by `relay_land`'s landed count.
- In the fault handler, before the block is opened or the store put beside it, for a title write (not one of our copies, not the
  landing thread) on a guarded block: if a flight of an **older frame** (`frame < queue::issued() + 1`) still in the air writes that
  block, wait until the line has landed past its mark. This is a condvar in 1 ms slices, bounded by **50 ms** (counted as a
  give-up). Then go on as before. No lock of ours is held while waiting. The book lock is only tried: busy means no wait, counted.

**Counters** (S\titlewins.rs `line`, printed after the frame throttle line while a switch is on or anything was counted):
`title wins per frame (VICTORY_TITLE_WINS=.., VICTORY_LANDING_YIELD=..): landed pieces on a block the title wrote after the flight
was put X, of them the title kept its bytes Y (Z bytes); title writes that waited for an older frame's landing W, M ms per frame
(most ..), given up G (at 50 ms), book busy B`. Logged under `victory_gpu::titlewins`. The launcher's log list needs
`victory_gpu::titlewins=info` (added in Play-max-batch9e.cmd).

**THROTTLE_PROBE**: left as is, off by default (`VICTORY_THROTTLE_PROBE` unset = one load per call). Play-max-batch9e.cmd sets it to
0 because it cost ~20-50 ms a frame in game. Its cost is `prepared_ranges` (every refresh, fill and copy of each flight) under the
line lock, plus the handler's book walk. `landing_yield` needs only the writers' spans, so it does not pay that.

## 3. Reproducer, old/new

`titlewins::tests::reproducer_a_landing_of_an_older_flight_keeps_the_titles_newer_store` (relay path, `merge_piece`) and
`land::tests::title_wins_through_the_land_path_and_another_view` (land path, real title view memory, `keep_title` then
`land::piece`). Both run the old path (switch off) and the new path (on) in the same test:
- Setup: block B, copy reference = title = o. Frame N's flight is put at time p. Its card memory writes k := g and j := g2.
  After p the title stores t at k (fault stamp > p; in the land test the store and its stamp are at **view A**, the landing at
  **view B** of the same pages). Then the flight lands.
- Console: B[k] = t (the title's later store), B[j] = g2.
- **Old path: B[k] = g** (the card's stale byte over the title's newer store; MAX-ALIASCARD-2 case (h)). B[j] = g2.
- **title_wins: B[k] = t, B[j] = g2**, reference[k] = g (so the next landing does not take g for new; asserted: a second landing
  changes nothing).
- Refute Y1 (`a_title_store_before_the_put_is_not_taken_for_a_later_one`): title store at k **before** p, not refreshed into the
  copy. Even with the switch on, the card's byte lands, because the stamp is older than the put. With no stamp, or `after` 0, the
  old path runs.
- (T) `landing_yield_never_lets_the_title_write_before_the_landing`: frame 4's flight writes block 10 (mark 3), and the title
  (frame 5) stores into block 10 while a lander lands 20 ms later. **No wait: memory = the card's byte (stale). With the wait:
  the title waited until mark 3 landed (>= 10 ms), so memory = the title's byte.**

## 4. Tests

5080 PC, no game. BUILD-HOLD only around cargo. `-j 8`. Test exe `--test-threads=1`.
- **New `titlewins::tests` (9):** reproducer (old/new), refute Y1 + unknown stamp, `keep_bytes` rule, `latest_put`, stamp slot
  keys, **500 random interleavings** (1-4 flights each, title stores before the put and while in the air, shader writes; the console
  model is one memory with the shader writes at the put). Result: title_wins ends equal to the console in **all 500 / every flight**,
  the old path differs in **102 of 500**, and 134 bytes were kept. landing_yield ordering; landing_yield only for older frames'
  writers, bounded (30 ms give-up, counted), busy book not waited for; registry (perf + menu, 0 by default).
- **New `land::tests::title_wins_through_the_land_path_and_another_view`**: real memory, two views (aliasing), old/new.
- **Existing, in one run:** land:: (incl. landings beside the title), host::modmenu (registry, SWITCHES 93, perf::ALL 73), perf::,
  throttle:: (+ probe), shadow::relay_tests, passframe, drain: **101 passed, 0 failed** (52.6 s).
- **--exact alone:** both landing_yield tests, the probe's lock test, the reproducer and the land/alias test: 5/5 pass.
- `cargo check -p victory --features diagnostics` passes. No new warnings in the touched files.
- Not run (they take several minutes): the whole victory-gpu suite, watch:: and the victory-shader suite. The fault handler change
  is a single live check that reads 0 by default.

## 5. Exe

- LEAN: `cargo build --locked --release -j 8 -p victory` from 0153d5750 (same source, built before the commit).
- `victory-batch9e.exe` (+pdb) in `W\play-coolfox\` and `W\freezerun-20261129-213123\Mangrove-0.3.0-dev.1\play-coolfox\`.
  SHA256 **9D3E2B759B4246329BB4EC24DE2DDFA129025B15859A337C5C837338F35DC4C3**.
- `Play-max-batch9e.cmd` in both folders, made from Play-max-batch9c.cmd (CRLF kept, `file` says CRLF). Changes: run tag
  `max-batch9e`, `EXE=victory-batch9e.exe`, `VICTORY_THROTTLE_PROBE=0`, `VICTORY_TITLE_WINS=0`, `VICTORY_LANDING_YIELD=0`,
  `VICTORY_OWN_CPUS=auto`, `VICTORY_FRAMEGEN=0`, and the log target `victory_gpu::titlewins=info`.
- Note: 9e is 9c + this, **not** 9d's parback/texback (the brief asked for a base of aa56a2df6).

## 6. Judge plan (user's eye; stretch spot; one session, ~6 min)

Setup: Play-max-batch9e.cmd (THROTTLE_PROBE 0, TITLE_WINS 0, LANDING_YIELD 0, OWN_CPUS auto, FRAMEGEN 0), free-roam save, warm
cache, stretch spot (-2029.14, -5326.99, 5.98), camera on the shop front, **cap 256** (late_wait_lists, as the 256 phases of
115655/122926). frame_throttle 0 all through. Settle 8 s after each switch. ms at matched draws (walk sampler; us/draw if draws
differ > 5 %).

| | title_wins | landing_yield | Question | Expect |
|---|---|---|---|---|
| A | 0 | 0 | control: must stretch at 256 | stretch; `title wins` line absent |
| B | **1** | 0 | does keeping the title's newer bytes alone clean the stretch? | clean if the carrier is the relay/land merge; line: kept pieces > 0 |
| C | 0 | **1** | does the targeted wait clean it? ms vs A | clean; yields ~80/frame (probe's 83), give-ups ~0; ms between A and gate |
| D | **1** | **1** | both | clean; cheapest clean config wins |

- Read the `title wins per frame` line in each phase: B's "kept" says how often case (h) happens. C's yields/ms say what the
  wait costs, and its give-ups (stalls) say whether it deadlocks against a held title lock.
- **Stop at once**: a crash, garbage meshes or a freeze in C/D (yield waits stacking up).
- **Answers:**
  - B clean: the landing order is the carrier, and title_wins is the full-speed fix. Bake it after one repeat.
  - B stretches, C clean: the carrier is a byte the stamp misses (open guard, card copies). Keep landing_yield, and widen the stamp
    to re-guard on landing.
  - both stretch: not the landing order of guarded blocks. Back to the gate / MAX-ALIASCARD-2 Q.
- STOP-RUN when answered.

---

# v2: the title's stores into OPEN blocks (`title_wins_arm`) (2026-11-30, after the 13:13 batch9e run)

Kit: GDKX 10.0.26100.9661 (as s1; nothing new mined, nothing copied). The s1 answer stands: one memory, the title's later
store wins. v2 only widens what our side can see of "later".

**Game result (13:13, batch9e, cap 256, user's eye):** title_wins 1 and landing_yield 1 both still STRETCH. The counter showed
0 landed pieces on blocks with a post-put title stamp and 0 yields, while the probe still counted ~83 title writes/frame into
blocks a previous-frame flight writes (hot 0x47ff0000, 0x47780000, 0x477a0000, 0x47fc0000). Cause: those blocks are **already
open** (a write fault opened them since a copy took them; with `VICTORY_GUARD_REST` on by default, 3 ms, a refresh leaves a
just-written block open). Stores into an open block do not fault: no stamp, no yield. That was s2's first "known limit".

## v2 design (S = `build-max-titlewins\crates\victory-gpu\src`)

**`title_wins_arm` / `VICTORY_TITLE_WINS_ARM`** (live, `0 | 1 | alt`, default 0; S\perf.rs, menu S\host\modmenu.rs; SWITCHES 94,
perf::ALL 74). Works with `title_wins` and `landing_yield`, both of which stay as they were.
- **(1) Arm at put.** In `send_late` and `execute_own_marked` (S\host.rs), for a flight with `writes_title`: the
  `card_steps::writers` spans are taken under the line lock (only while the switch is on), and with the line let go, before the
  flight is published, `titlewins::arm_at_put` gives their 64 KiB blocks (at most 4096 a put, the rest counted) to
  `watch::arm_for_title` (S\watch.rs). That one:
  - keeps only blocks not `PROTECTED` (atomic bits, no lock), then under the guards' lock those a title write fault opened
    (`Guards::opened`), then with no lock `is_view` (one VirtualQuery each, a few a flight);
  - under the lock again: not protected, not foreign, absent, left alone (kernel / mapping change), being armed or opened
    (`busy`): **found open**; then noted read-only **and not clean** (`PROTECTED`, `protected`, `arming`), as
    `alias_protect_unlocked`'s other views (`alias_note`), counted in `ALIAS_ARMINGS` so a change of mapping or a free of the range
    waits for it;
  - `Arming::finish` changes the protection with the lock let go (a failure or an opening meanwhile is undone as for other
    views; not counted in the alias line).
  - Not clean: no copy took the block, so the next asking still tells it as written and takes it (as `protect_alias`'s blocks).
    The title's next store faults: `open` opens it as any guarded block (or `titlewrite::store` puts it beside), the handler stamps
    it (`title_wrote`, now also with the arm switch on alone), and with `landing_yield` it waits for the older frame's landing
    (the handler's check now goes through `titlewins::landing_yield`).
- **(2) Fallback at landing.** Every block found open is noted with the time of the look (a second stamp table, `opens`). Our
  preparation runs behind the title's put (up to 64 submissions), so a block found open at our look was open, with no fault to
  tell, from the put until the arm (or for good, if it could not be armed). `titlewins::rule`: a stamp after the latest put
  (title_wins, as s2), **or** with the arm switch a look that found the block open after the latest put: the landing keeps the
  title's byte wherever card != reference and title != reference (`keep_bytes`, per byte; the reference takes the card's byte).
  Both the land path (`keep_title`) and the relay path (`keep_title_read`). `relay_land` gathers the puts when either switch is on.
- **Why the fallback is right for the hot blocks:** a resting block that the flight refreshed was read into the copy at the
  flight's preparation (after its put), so title != reference there means the title wrote after the put. Risk Y1 remains (per
  byte) for a block the flight writes but did not refresh while the title had changed it before the put: then the title's older
  byte is kept. Same limits as s2 otherwise (card copies `relay_card_back`, synchronous path, other views not looked at for the
  fallback).
- **Cost:** only blocks the flight writes, and only open ones that a fault opened: expected 4-20 blocks/frame (the probe's hot
  set), one protection change each outside the lock, and one extra fault each when the title writes them again.

**Counters** (second line under `victory_gpu::titlewins`, printed while the arm switch is on or anything was counted):
`title wins arm per frame (VICTORY_TITLE_WINS_ARM=..): puts looked at, blocks found open, armed, left out (over 4096 a put);
landed pieces on a block found open since the put, of them the title kept its bytes (bytes)`. With arm on, the first line's
"landed pieces on a block the title wrote after the flight was put" and "title writes that waited" should now go above 0.

## v2 reproducer, old/new (real view memory, real fault handler)

`titlewins::tests::reproducer_v2_a_title_store_into_an_open_block_after_the_put`: a section view; a copy takes block B (guarded);
the title writes it (fault, B open). Flight put at p (reference = memory then; card writes k := 0x22, j := 0x33). After p the
title stores 0x44 at k. Landing: rule, then `land::piece`.
- **title_wins 1 alone (arm 0): B[k] = 0x22, the card's stale byte** (the store did not fault: no stamp after p). This is the
  13:13 game result in a test.
- **title_wins_arm 1: arm_at_put found 1 open and armed 1, B guarded again; the store faulted and was stamped; B[k] = 0x44.**
- **title_wins_arm 1, store between the put and our arm (no fault): B[k] = 0x44 by the fallback.** B[j] = 0x33 in all three,
  and the reference takes the card's bytes.
- `reproducer_v2_landing_yield_waits_on_an_armed_block`: frame 0's flight writes B (book mark m); the lander writes the card's byte
  20 ms later and lands m. **Arm 0: the title's store does not fault and does not wait (0 ns); final byte = the card's (stale).
  Arm 1: the store faults and waits 20.3 ms; final byte = the title's.**

## v2 tests (5080 PC, no game; BUILD-HOLD only around cargo; -j 8; test exe --test-threads=1)

- `titlewins::` 13/13 (4 new: the fallback rule alone; both v2 reproducers; **500 random interleavings with open blocks**: the
  refresh at the put guards the block or leaves it resting, stores into a guarded block fault and open it, into an open one do
  not, our arm comes after the put with stores on both sides: **title_wins + arm ends as the console in 500/500**, title_wins
  alone differs in 71, the old path in 139; 1071 blocks found open at a put). The s2 interleavings: still 102 differ / 134 kept.
- Existing, one run: land::, host::modmenu (registry), perf::, throttle:: (+ probe), shadow::relay_tests, passframe, drain,
  titlewins:: **111 passed, 0 failed, 1 ignored** (52.5 s). watch:: alias/arming tests (Arming changed): **10/10**.
- `--exact` alone: the probe's lock test, both landing_yield tests, both v2 reproducers, the s2 reproducer, the land/alias test,
  the registry test: **8/8**.
- `cargo check -p victory --features diagnostics` passes; no new warnings in the release build (the two s2 `_with` helpers are
  now test-only).
- Not run: the whole victory-gpu suite, the rest of watch::, the victory-shader suite.

## v2 exe

- LEAN `cargo build --locked --release -j 8 -p victory` from the v2 tree (on 0153d5750). **Not committed:** the commit on
  exp/max-titlewins was refused by this session's permission check; the change is in the worktree as uncommitted edits to
  host.rs, host/modmenu.rs, perf.rs, titlewins.rs, titlewins/tests.rs, watch.rs (message drafted).
- `victory-batch9h.exe` (+pdb) in `W\play-coolfox\` and `W\freezerun-20261129-213123\Mangrove-0.3.0-dev.1\play-coolfox\`.
  SHA256 **BC2AD9B729448500FC3A523C003D816EE5C77C64CCD1DCA82F34AE8F946C56B7**.
- `Play-max-batch9h.cmd` in both folders from Play-max-batch9e.cmd (CRLF kept, `file`: CRLF): run tag `max-batch9h`,
  `EXE=victory-batch9h.exe`, plus `VICTORY_TITLE_WINS_ARM=0`; TITLE_WINS 0, LANDING_YIELD 0, THROTTLE_PROBE 0 as 9e.

## v2 judge plan (user's eye; stretch spot, cap 256, as s6; ~6 min)

| | title_wins | landing_yield | title_wins_arm | Expect |
|---|---|---|---|---|
| A | 0 | 0 | 0 | control: stretch |
| B | 1 | 0 | **1** | arm line: found open/armed ~4-20, kept bytes > 0; first line's landed-after-put > 0. Clean = the landing order of open blocks was the carrier |
| C | 0 | 1 | **1** | yields > 0 now, give-ups ~0; clean? ms vs A |
| D | 1 | 1 | 1 | cheapest clean config wins |

- Stop at once on a crash, garbage, or a freeze in C/D. If B and C still stretch with armed > 0 and kept/yields > 0: not the
  landing order of title-written blocks; back to the gate / MAX-ALIASCARD-2 Q. If armed stays 0: the hot blocks are not
  fault-opened views (check `left out` and the probe's blocks against the guard line).

---

# v3: the frame-start gate per 64 KiB block (`block_gate`) (2026-11-30, after the batch9h runs)

Kit: GDKX 10.0.26100.9661 (as s1 and MAX-THROTTLE-2 s1; nothing new mined, nothing copied). Uncommitted in
`W\build-max-titlewins` on 0153d5750, on top of the uncommitted v2 edits; review patch (v2 + v3 against 0153d5750):
**`W\TITLEWINS-V3.patch`** (8 files, +2024/-32). No game run. S = `build-max-titlewins\crates\victory-gpu\src`.

**Game facts this answers (user's eye, cap 256):** clean only with frame_throttle=gate. title_wins+arm: 0 interventions;
landing_yield+arm: 7.3 waits/frame (35 ms) but still stretch. Probe (9c): 466 title writes/frame open guarded blocks, 83 on blocks an
older in-air flight WRITES, 132 on blocks it only READS. v1/v2 covered only the write set, only blocks a write fault had opened,
only the address the flight named (no other views), and never kernel writes: the read set (132) and the rest slipped through.

## v3.1 Kit answer (question 1): the narrowest per-block guarantee

- The frame-start gate gives, for ALL memory at once: when the title starts frame N+1, every GPU access of frames <= N is over
  (writes at the end of the pipe and written back, reads done). Its per-memory form, which the kit asks of the title anyway for
  memory the GPU may still touch (fence the end of GPU access before reusing it; double-buffer what changes every frame:
  `[kit-ref:f1533fe9]`, resource-destroy bullet; `[kit-ref:0238014e]`;
  sync points as in MAX-THROTTLE-2 s1), is:
- **For each 64 KiB block B: a CPU write into B (at ANY address that shows B's pages, and including the kernel's writes on the
  title's behalf) made by the title after it started frame N+1 takes effect only after every GPU job of frames <= N that WRITES B
  has landed and every one that READS B has consumed its bytes.** Blocks no older-frame job touches are not held at all.
- Both sets matter: the write set (else the older landing lands over the newer store: v1/v2's case) and the read set (else the older
  job reads frame N+1's bytes: here a younger flight's refresh copies them into the copy the older one still reads, or the copy is
  read on the card when it runs). On the console both are the title's own protocol; here our landing and our copies are late, so we
  must hold the title instead. In ours "consumed" = the flight has landed (the same mark).

## v3.2 Design (`block_gate` / `VICTORY_BLOCK_GATE`, live `0 | 1 | alt`, default 0: nothing looked at)

S\perf.rs `BLOCK_GATE` (ALL 75), menu S\host\modmenu.rs (SWITCHES 95), code S\titlewins.rs (v3 section), S\watch.rs `arm_for_gate`.
- **The gate** (`titlewins::Gate`): per flight in the air: frame (`passframe::entry_frame`), line mark, time, and three sets of
  64 KiB blocks (joined runs): **write set** = `card_steps::writers` spans (what it lands), **read set** = `prepared_ranges` (every
  refresh, fill, copy, texture staging and host step it prepared: what it read), **views** = every other address of those pages
  (`inplace::shown_elsewhere`). Pruned by the landed count (`titlewins::landed`, the relay's `landed_items`).
- **At put** (`send_late`, `execute_own_marked`, S\host.rs; with the line let go, before publishing): `gate_at_put` puts the entry
  in the gate FIRST, then makes read-only (`watch::arm_for_gate`) every block of the entry **and every block of every other flight
  still in the air that is open now**: clean, guarded, fault-opened, resting, never guarded, opened by a landing: all of them
  (view memory only; at most 16384 a put, rest counted). Noted not clean (an asking takes them as written), protection changed
  outside the guards' lock with the alias-protect `Arming` (counted in ALIAS_ARMINGS: mapping changes and frees wait for it). Every
  block of a page shown at several addresses is noted aliased, so a fault through any view opens all views and none stays clean
  over a write through another (as `cover`).
- **Fault** (S\watch.rs handler, before `titlewrite::store` and the opening): a title write (not our copy, not the landing
  thread) on a read-only block in the gate: `Gate::wait` looks up every flight of a frame older than the title's
  (`queue::issued()+1`) that touches the block in ANY set, and waits until the line has landed past the highest such mark (1 ms
  slices, **100 ms bound**, counted as a give-up). The gate's lock is waited for, never passed (v2 passed a busy book). Then the
  block opens as before. A per-block mark table makes the common "no flight touches it" case lock-free.
- **Kernel writes** for the title (`kernel_will_write`, `kernel_writing`: file reads into its memory, no fault): each block waits at
  the gate the same way first.
- **Our landings keep the gate closed:** the land path already writes beside the guards (`VICTORY_LAND_BESIDE`, default on). With
  the switch, the relay merges' `shadow::put_changed` (relay_merge, card_merge, card_merge_relay) also go in beside the guards
  (our own view of the pages, `landed_beside` notes) for blocks in the gate, instead of opening them. A land piece that still had to
  open (no view of ours / mapping change) re-arms its gated blocks at once (`gate_after_open`). After each landing pass the relay
  thread re-arms what is open of the flights still in the air (`gate_rearm`).
- Not held (all counted): memory that is no view (write-watched private memory: no faults at all), blocks over 16384 a put,
  blocks being opened/armed by another at that instant, and the window between the title's put and our preparation (we arm at
  our put, which runs behind the title's by up to 64 submissions): a store there is in the flight's bytes already or is an escape.

## v3.3 Counters (always on with the switch; `victory_gpu::titlewins`, line before the v1/v2 lines)

`block gate per frame (VICTORY_BLOCK_GATE=..): puts; blocks gated: write-set, read-set, other views; made read-only (already, left
out, over 16384 a put), again after landings, landings put beside; title faults looked at (kernel writes), caught (write-set,
read-set, views), waited, ms per frame (most), given up (at 100 ms), lock waited; ESCAPES (title bytes changed in a block of an
older flight in the air without a wait): at landings pieces (bytes, also the card's), at refreshes blocks (bytes); write-set, read-set,
views; after a give-up, after a fault let through; dropped; placed copies over a range in the air (bytes), while a reader held the
side, line busy`.
- **Escape detection** compares against the snapshot: at a landing (`keep_title`/`keep_title_read` -> `gate_landing`: title vs the
  copy's reference, per byte; "also the card's" = a real conflict) and at a refresh (`Shadow::take_now`, `take_landed_in`, and the
  plain-copy path before `copy` for bytes the copy held: title vs what the copy held). A changed byte in a block that a flight of an
  older frame still in the air touches = a title write that did not wait. Split: after a give-up there (stamp after the arm), after a
  fault the gate let through (stamped fault after the arm: no older flight at that moment, e.g. a same-frame flight), else ESCAPE
  (did not fault at all). Caveat: a copy that never took the bytes before (a range of the block the flight did not refresh) can show
  an older title write as an escape: over-counts, never under-counts.
- **Scout item ([trustno1 PR #2433](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/2433), coordinator's ask):** in our tree `Shadow::placed_copy` rewrites a card copy's CPU side under
  `merging` only, while the relay thread's `card_merge_relay` reads and writes that side under `before` only, against a fetch of an
  OLDER flight: so yes, an async reader can be in flight (or still to come for an older flight) when a later submission's placed copy
  rewrites the side; placed bytes are not in the `dirty`/`sent` skip lists. (`send::take` itself is joined before placed_copy in
  `submit`, also with SEND_OVERLAP: not that case.) Counted only, with the switch, at the placed copy (S\host.rs submit): `placed
  copies over a range in the air` (the range meets `Line::written` of flights in the air: their relay merge will compare against the
  rewritten side) and `while a reader held the side` (`before` held right now). No behaviour change.

## v3.4 Reproducer, old/new (real view memory, real fault handler; `titlewins::tests::reproducer_v3_the_gate_holds_every_case`)

Frame 0's flight is put (gate armed), lands 20 ms later; the title stores t=0x44 at k right after the put. Console: the flight's
write/read first. Lines: store time / what the card read / memory after.
| case | gate 0 (old) | gate 1 |
|---|---|---|
| (a) block the flight WRITES (guarded, clean: faults) | 0.12 ms, memory 0x22 = card's stale byte over the title's store | waited 20.2 ms, memory 0x44, read 0x11 |
| (b) block it READS (open) | 0 ns, **the card read 0x44 (frame N+1's byte)** | waited 22.9 ms, the card read 0x11 (its own frame's) |
| (c) OTHER VIEW of a block it writes (both views open) | 0 ns, memory 0x22 | waited 20.2 ms, memory 0x44 |
| (d) block it writes, already open | 0 ns, memory 0x22 | waited 20.3 ms, memory 0x44 |
Escapes counted with the gate: 0 in all four.

## v3.5 Tests (5080 PC, no game; BUILD-HOLD only around cargo; -j 8; test exe --test-threads=1)

- New (4): the reproducer above; `the_gate_waits_for_older_flights_of_every_set_and_is_bounded` (older frames only, write/read/view
  set each, 30 ms give-up, a held gate lock is waited for); `the_escape_count_sees_a_store_that_did_not_wait` (a store before our put
  is counted once at a landing (write set) and at a refresh (read set), not once landed, and as a give-up after one);
  **`random_interleavings_v3_nothing_escapes`**: two views of 4 pages + a lone view of 2, real handler; 1-4 older-frame flights a
  case writing/reading random pages at random views, put on the title's thread between its stores; a lander lands them in order
  after random delays, half through `land::piece` (beside) and half through `shadow::put_changed`, then re-arms; title stores at
  random pages/views/times into blocks guarded, fault-opened, or opened by our writes. **Gate on, 500 cases: differ 0, reads of a
  later frame's byte 0, escapes 0, give-ups 0 (2243 stores, ~560 waited). Gate off, 100 cases: differ 38, wrong reads 66.** Stable
  over 5 runs (a first version, whose test lander opened blocks and re-armed only after `landed`, let one store through 1 run in 2:
  that is why gated landings now go in beside the guards).
- Registry test extended (block_gate in perf + menu, 0 by default).
- One run: titlewins:: land:: host::modmenu perf:: throttle:: shadow::relay_tests passframe drain: **115 passed, 0 failed, 1
  ignored** (55 s). **watch:: whole: 103/103** (4.9 s). **shadow:: whole: 81 passed, 1 ignored** (131 s).
- `--exact` alone, 14/14: the probe's lock test, the 4 v3 tests, both landing_yield tests, both v2 reproducers, registry, the land
  alias test, the watch alias races (outside the lock), the mapping-change/free-waits-for-arming test, no-write-lost with aliased
  blocks unlocked.
- `cargo check -p victory --features diagnostics` passes; release: no new warnings.
- Not run: the whole victory-gpu suite, the victory-shader suite.

## v3.6 Exe

- LEAN `cargo build --locked --release -j 8 -p victory` from the working tree (0153d5750 + v2 + v3, uncommitted).
- `victory-batch9i.exe` (+pdb) in `W\play-coolfox\` and `W\freezerun-20261129-213123\Mangrove-0.3.0-dev.1\play-coolfox\`.
  SHA256 **85E0185ED7CF82AEC01A2551A1DEA8BC11761312FC520F3938CC0F581D3EC2B7**.
- `Play-max-batch9i.cmd` in both folders from Play-max-batch9h.cmd (CRLF kept, `file`: CRLF): run tag `max-batch9i`,
  `EXE=victory-batch9i.exe`, `VICTORY_BLOCK_GATE=0` (TITLE_WINS, LANDING_YIELD, TITLE_WINS_ARM, THROTTLE_PROBE 0 as 9h).

## v3.7 Judge plan (user's eye; stretch spot, cap 256, frame_throttle 0, as s6; ~6 min)

| | block_gate | Question | Expect / read |
|---|---|---|---|
| A | 0 | control | stretch; no `block gate` line |
| B | **1** | does the per-block gate clean it? | clean. Line: caught > 0 (read-set ~130, write-set ~80 as the probe), ESCAPES ~0, give-ups ~0; ms vs A and vs frame_throttle=gate (45 ms at 6.75k draws) |
| C | 0 then frame_throttle gate | cost reference, only if B is clean | gate's ms at matched draws |
- Stop at once: crash, garbage, or a freeze (give-ups climbing: waits stacking at 100 ms).
- B clean, ms below gate: the per-block gate is the fix; bake after one repeat. B stretch with ESCAPES > 0: the escape split
  names the hole (write/read/views; at landing or refresh; pre-arm window) - widen that. B stretch with escapes 0 and give-ups 0:
  not a title-write order bug -> MAX-STRETCH-ATTRIB-1's routes (given-before-landing; placed copies: the new `placed copies over a
  range in the air` count).
## v3b: modes, incremental arming, 20 ms bound (2026-11-30, after the 14:11 self-check)

**Game self-check 20261130-141122 (shop front, cap 256, the first v3 exe 85E0185E...):** gate 0 34.5-37.4 ms; **gate 1 STALLS
(frames 0.3-7.9 s)**. Per frame: 18 puts; write-set ~12.4k, read-set ~100k, views ~100k blocks; made read-only ~80, already ~79k,
left out ~50k, over 16384 ~132k; faults looked at 520-650, caught 1-7 (mostly read-set), 374 ms waiting (most 101), 3 give-ups;
escapes 0 at landings, 2 blocks (365 bytes) at refreshes; placed-copy counts 0. Cause: the read set from `prepared_ranges` is whole
copies (~6.5 GB of blocks), and every put walked every flight's blocks again (`open_blocks`), asked the kernel about ~50k non-view
blocks (one VirtualQuery each, every put) and changed protections block by block.

Changes (still uncommitted in `W\build-max-titlewins`; `W\TITLEWINS-V3.patch` rewritten, v2+v3 against 0153d5750):
- **`block_gate` takes a mode** (`0 | 1 | 2 | 3`, perf `GATE_MODES`, menu the same; default 0):
  - **1** = the write set (`card_steps::writers`) + every other view of it. No read set.
  - **2** = 1 + the **narrow read set**: only spans a draw or dispatch reads through a bound view, noted where the view is bound
    (`HostList::note_read`, S\host.rs; called in S\draw.rs for vertex views, the index view, buffer views of descriptors
    (`readable`), root constant buffers (64 KiB), indirect arguments and their count word). Never whole copies: root SRVs and
    descriptor-table views ("all that is left of the buffer"), the heap pass, `memory.rs`'s whole-copy refreshes, fills, CPU copies and
    textures are left out. Only for copies the card reads as later refreshes leave them (in the PC's memory, in place, or in the
    card's memory without its own sends, `send::own` off): a card copy with its own send per submission is a snapshot already.
    Cut to **128 blocks (8 MiB) a put** (`GATE_READS_MOST`), the rest counted.
  - **3** = v3's first form (all `prepared_ranges`).
- **Incremental arming:** the gate keeps the count of flights in the air at each block (`Gate::reg`). At a put only the new
  flight's blocks are looked at: counted in (new to the gate counted), and only those writable now go to the arming; a block other
  flights keep read-only costs a look at its bit. Landed flights leave the count at the next put or landing look. After each
  landing the relay thread looks at the counted blocks only (bits) and arms what is writable again. No more walk of every flight.
- **Non-view blocks are remembered** (asked once, forgotten each second), not asked again at every put.
- **Protection changes by run:** `arm_for_gate` puts consecutive blocks with no other view into one run (`Arming::runs`, one
  VirtualProtect a run; a failed run falls back to blocks), aliased blocks one by one as before.
- **Waits bounded at 20 ms** (`GATE_MOST`), give-ups counted (was 100 ms).
- **CPU time in the line:** `CPU x ms bookkeeping + y ms protection changes + z ms gathering read sets` per frame, then read-set
  over the cap, new to the gate, no view (known).

Tests (5080 PC, no game; BUILD-HOLD only around cargo, waited for the other holders; -j 8; --test-threads=1):
- New (2): `gate_modes_hold_what_they_say` (mode 1: a store into a block the flight only reads does not wait and the card reads it;
  modes 2/3: it waits ~12 ms and the card reads its own frame's byte; the mode-2 cut keeps the first 128 blocks) and
  `a_block_is_armed_once_while_flights_touch_it` (a second flight on an armed block: 0 new, 0 armed, 1 already; the count falls
  per landing; a block our write opened is read-only again at the next landing look while a flight still touches it).
- The v3 tests now run in mode 2 (the reproducer's lander at 12 ms, under the 20 ms bound): reproducer (a)-(d) old path stale /
  frame-N+1 read, gate ~12.3 ms waits and ends as the console; **500 interleavings: differ 0, wrong reads 0, escapes 0, give-ups 0;
  gate off 100: differ 38-40, wrong reads 64-66.**
- One run: titlewins:: land:: host::modmenu perf:: throttle:: shadow::relay_tests passframe drain watch:: **220 passed, 0 failed,
  1 ignored** (61 s). titlewins:: alone again after the last change: 19/19.
- `--exact` alone 16/16 (the 14 of v3.5 + the 2 new).
- `cargo check -p victory --features diagnostics` passes (the read note is `HostList::gate_read`: `note_read` is a diagnostics
  name already); release: no new warnings.

Exe: LEAN `cargo build --locked --release -j 8 -p victory` from the working tree. `victory-batch9i.exe` (+pdb) replaced in both
play-coolfox folders: SHA256 **8022FD714372EBC3CDF6311D4648C2264324C1B508DC8A9FC4D104E15BD68259** (the 14:11 exe 85E0185E... is
gone). Launcher unchanged (`Play-max-batch9i.cmd`, `VICTORY_BLOCK_GATE=0`; flip live to 1 / 2 / 3).

Judge (cap 256, shop front, as the self-check): A gate 0 (control) -> B **gate 1** (write set: no stall expected; CPU ms in the
line; caught ~write-set faults; escapes) -> C **gate 2** (the one to get right: read-set caught > 0, refresh escapes ~0) -> D gate 3
only if 2 stretches with refresh escapes > 0 and its CPU line says it can run. Stop at once on stalls (give-ups at 20 ms climbing).

## v3c: mode 4 = the LEARNED set; no kernel call for what our tables know (2026-11-30, after run 20261130-143452)

**Game (v3b, shop front, cap 256):** gate 0 38-41 ms; gate 1 0.3-1.2 s/frame; gate 2 1.2-2.6 s/frame. Line, mode 1: 6.49 ms bookkeeping +
**1328.9 ms "protection changes"**; write set 12734, views 26115, new to the gate 35214 a frame; made read-only 0, read-only already
35572, left out 2093, no view (known) 866; caught 0, escapes 0. Mode 2: 7.63 + 1667 ms; read set 1036 (over 128: 2230). Reading
(coordinator): the declared write set is ~800 MB/frame where landings change ~8 MB; the arming cost went to the OS.
Why it cost: "read-only already" was only a bit look, but every landing's re-arm look found the ~2-3k blocks that are not ours to
arm (left out / no view: writable for good) and asked the kernel about each (VirtualQuery in `is_view`) and took the guards' lock
for them, at every landing (and every land piece that had to open).

Changes (uncommitted; `W\TITLEWINS-V3.patch` rewritten: v2+v3+v3b+v3c against 0153d5750, 9 files, +2648/-32):
- **All modes: no kernel question for what our tables know.** `watch::arm_for_gate`: read-only by our hand = the `PROTECTED` bit;
  title view or not = the runtime's record of the views (`inplace::pages_of`), not VirtualQuery; the rest from the guards' table,
  only if its lock is free now (`try_guards`; held = nothing done now, counted "guards busy", the next look does it). The kernel is
  called only to change the protection of blocks armed now (in runs). Every block found not ours to arm (no view, absent, foreign,
  left alone, being opened) is remembered for 1 s and skipped by every put and landing look.
- **Mode 4 (`VICTORY_BLOCK_GATE=4`) = the LEARNED set.** Gated: of the flight's write set and narrow read set, only blocks where
  - a landing put changed bytes into title memory in the last **8 frames** (`learn_landed`, fed by `land::piece` when it stored
    dwords and by `shadow::put_changed`, i.e. every relay / card merge that changed bytes), or
  - the escape count saw a title write slip past in the last **64 frames** (`learn_escape`: self-tuning, read side and write side).
  Frames = the title's presents. Views of the learned blocks gated as before.
- **The escape count watches more than is gated:** each flight keeps its whole write set and whole narrow read set as "watched"
  (modes 1, 2, 4; mode 1 gathers the narrow read set for watching only). A title byte change at a watched block an older flight in
  the air touches, which is not gated, is counted as **"escapes at blocks watched but not gated"** (what mode 4 / the mode-2 cut
  miss) and learned. (The watched sets are bound views and declared writes; whole-copy ranges are not watched.)
- Line adds: `LEARNED set N blocks (added by landings, by escapes); escapes at blocks watched but not gated (bytes); watched blocks;
  guards busy`.
- Choices `0 | 1 | 2 | 3 | 4` (perf `GATE_MODES`, menu). Modes 1-3 as v3b otherwise.

Tests (no game; BUILD-HOLD only around cargo, waited for the other holders; -j 8; --test-threads=1):
- New `mode_4_gates_learned_blocks_and_learns_from_escapes_and_landings`: an unlearned block is watched but not gated (left open, the
  store does not wait); the landing's escape count counts one miss and learns it; the next flight's put gates it (read-only) and
  the store waits ~12 ms, the landing sees its own frame's byte; `learn_landed` learns a block.
- titlewins:: 20/20 twice (500 interleavings in mode 2: differ 0, wrong reads 0, escapes 0, give-ups 0; gate off: differ 39, wrong
  reads 66-67). One run with land:: host::modmenu perf:: throttle:: shadow::relay_tests passframe drain watch::: **221 passed, 0
  failed, 1 ignored**. `--exact` alone 17/17. `cargo check -p victory --features diagnostics` passes; release: no new warnings.

Exe: `victory-batch9i.exe` (+pdb) replaced again in both play-coolfox folders, SHA256
**272E57474B0ED756EDFC82E812332A5659A7AC102832E7BB928CA07573262E7E**; launcher unchanged (`BLOCK_GATE=0`).
Judge (256, shop front): 0 (control) -> **4** (expect: learned set a few hundred blocks, CPU protection changes < 0.5 ms; read
"escapes ... not gated" for what it misses; the set grows by escapes) -> 1 again only to confirm the stall is gone (bookkeeping +
protection ms small). Stop on stalls (give-ups at 20 ms climbing).