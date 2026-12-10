# MAX-FENCE-1: fence-correct versions for the cap-64 stretch (2026-11-29)

Scope: research and design only. No code changed, nothing built or run. Code: dev/0.3.0-dev.1 = 02257a00f, read with `git show` from
build-exp-freezecounters (that worktree is 1 commit ahead and does not touch host.rs/shadow.rs). Kit: GDKX 10.0.26100.9661 (Oct 2026),
unpack `[kit-docs-root]/`
(below: `KIT\`). Inputs: [Mangrove PR #7](https://github.com/Marsietiss/Mangrove/pull/7) comments up to 7260625927 (read-only), STRETCH-CAP-2.md, GDKX-OPEN-LIST.md s3, GDKX-MINE-6.md,
scout-applied\2026-11-29_2121_github-relay.md, launcher `release-0.3.0-dev.1-final3\...\Play-mangrove-16gb.cmd`.
Confidence tags: PROVEN (read in code / kit), INFER (follows from code, not observed), OPEN.

## 1. KIT: what the console promises (kit 10.0.26100.9661)
- No automatic CPU/GPU sync on graphics memory. The title learns that GPU work is done only from a fence value the GPU writes at end of
  pipe or end of shader. Waits are packets that poll memory. Copies run by the command processor's DMA can be sync or async to the
  engine that asked for them. Nothing orders two engines except such a fence. (`[kit-ref:3f277511]`,
  packet list and fence section. `[kit-ref:798aa357]`, "[REDACTED: kit quote]".) PROVEN.
- Memory classes: write-combined "garlic" memory is CPU uncached and GPU non-coherent. A CPU write must be followed by a write barrier,
  and the GPU cache range must be flushed, before the GPU uses it. "Onion" coherent memory is snooped by the GPU one way only. Fence
  write-back memory is the GPU-uncached class. (`[kit-ref:2ab7229e]` memory-type table;
  `[kit-ref:0238014e]`, memory access classes.) PROVEN. Already in GDKX-MINE-6 s3.
- Rewriting a buffer the GPU may still read: the legacy no-overwrite map does no sync check, and the synced map kinds stall while the
  GPU still uses the resource. The kit tells titles to double-buffer resources they update often (`[kit-ref:0238014e]`,
  "Default usage resources"). So the console never versions anything: a CPU write becomes visible to any list that runs later, and the
  title alone keeps writes off bytes in use. PROVEN.
- Frame contract (GDKX-OPEN-LIST s3, `[kit-ref:d9db9f60]`, `..._waitframeeventx.md`):
  with period P, origin N implies frame N-P has finished and flipped. Our log says period 3. fever308 measured a depth of 2 at caps 32 and
  64 (7258782856). **So the title's writes in the window are inside its contract. The stretch is a VIctory bug, not title reuse.** INFER, strong.
- What follows for us: (a) older flights may see bytes the title wrote later, as on the console. That is legal, but the title does not
  rely on it. (b) Reading a resource on another queue with no fence against later writes is not something the console allows either. A
  CP-DMA read beside later work is only ordered by a fence. Our relay fetch on the copy queue does exactly that (s2).

## 2. CODE: how bytes are picked for a copy several flights read
**Class.** The launcher sets `VICTORY_CARD_BUFFERS_MIN_KB=64` (Play-mangrove-16gb.cmd:135). So every title buffer of 64 KiB or more, up to the
2 GiB card budget on a 16 GB card (shadow.rs:183-208), is a **card copy**. Shaders read `Shadow::buffer` in VRAM. The CPU side
(`Card::staging`, mapped as `Shadow::data`) is the reference. fever308's buffers (ids 3631, 1502, 1523, 1537, 2269; 5.6-50 MB, bound Read)
are in this class. PROVEN for the 5080 launcher, INFER for theirs (their 5090 minimum is 1 MiB).

**Direction up (title -> card), fence-correct already. PROVEN.**
- The refresh happens at submission. `stale_under_flights` (host.rs:4428-4475) sends ranges under flights' declared writes to
  `Shadow::merge_under_writes` (shadow.rs:4633). That compares title memory with `held`, the CPU side for a card copy, page by page. It
  writes only the changed runs into `held` and pushes them to `card.dirty` (shadow.rs:4761-4795).
- `card_dirty(sent_as)` (shadow.rs:750) takes them. SEND_OWN (host/send.rs:1-20, on by default) copies them into memory owned by the
  submission and sends them **on the drawing queue ahead of that submission's lists**. Older flights' lists are earlier on the same
  queue. **So a draw of an older flight cannot read a newer frame's merged bytes.** fever308's correction (7260518965) holds: a versioned
  card side would duplicate SEND_OWN.
- The PC-memory branch (shadow.rs:4898-4904) writes straight into memory the card reads. It does not apply to these buffers. One-sided
  copies (<64 KiB) were measured clean: 0 changed bytes (7257774210).

**Direction down (card -> title): one version, read unordered. This is where it breaks. PROVEN mechanism, INFER as the cause.**
- With `VICTORY_RELAY_COPY=1` (launcher:115; host.rs:3690-3709), flight N's landing fetch runs **on the copy queue**. It waits only for N's
  fence and runs beside N+1..N+k. It reads the **live** card side, which later sends (including the merged title bytes) and later shaders
  keep changing.
- `Shadow::card_merge_relay` (shadow.rs:5744) then treats every byte of the fetch that differs from `held` as written by N's shaders.
  It puts those bytes into **title memory and `held` at once** (`put_changed`, shadow.rs:2825).
- The only guard is a skip list built from byte ranges: `card.dirty` plus `SentRuns::near(fetched_after)` (shadow.rs:722). It covers
  title bytes sent after `behind` (the newest `sent_as` of the landed plans, host.rs:8436-8451). It does **not** cover bytes from a later
  flight's shaders ("as before", host.rs:3704-3705). It does not cover pieces the compare did not hash either: lazy compare, `had` skips,
  pieces never compared (host/torn.rs `done`: found==0 is not counted).
- FETCH_CHECK (host/torn.rs; launcher:143, already on as the "relay race guard") hashes the fetch against the hash N's compare stored. On a
  mismatch it only marks the piece so that the **next** flight refetches it. Until then title memory and `held` hold a wrong version.
- How the damage reaches the screen: host/torn.rs:8-13 describes it. The wrong bytes go up with the next whole-page refresh of that
  64 KiB "over the right ones" (`update_free` -> `copy_stale`). They then stay until the title rewrites them.
- **Why the checkers see 0 (STALE-KB, compare-vs-title, life_check, DIFFERS):** they all compare title memory with the copy, and the bad
  write put the same bytes into both.
- **Why extra waits did not help:** full_wait and placed_refresh_wait order refreshes, not fetches.
- **Why cap 32 needs 5-10 s to clear** (unexplained in STRETCH-CAP-2): the bad bytes sit in title memory until the title rewrites them.
- **Why only animated NPCs:** the pieces lie under heap-wide declared writes of the skinning passes, which a refresh merges each frame.
- **Why gate 1/3 fixes it and gate 4 does not:** gates 1 and 3 stop later submissions from overlapping N's fetch; gate 4 does not.

**What would refute it (OPEN).** STRETCH-CAP-2 item 4 saw FETCH_CHECK flat (4-6) in modes 0/2 at 64 while it still stretched. The
launcher is mode 1 (`REFRESH_FROM_WRITERS=1`, launcher:69), where the meter does separate (0.7 clean vs 2.5-9.9 stretched, 7260510065).
The meter cannot see uncompared pieces, so a flat meter does not clear this path. A zero-code test below settles it.

**Why it grows above 32:** `SETTLE_ROOM=1` (launcher:96) doubles the cap, so 32 means 64 lists and 64 means 128. At 128 more
submissions overlap each copy-queue fetch. Open-flight merges go from 0 to 16-22 MB/s and "ranges changed between event N and completion
of N-1" from 1-2 to 53-63 (fever308 ring watch).

## 3. DESIGN: an end-of-flight capture, per flight and keyed by its fence (`VICTORY_FLIGHT_CAPTURE`, live perf switch, default 0 = old path)
Version only what is unversioned: **what the card side held at the end of flight N**, for pieces N's compare flagged, and only in
affected copies. Do not version the up direction (SEND_OWN has it). Do not version `held` (the skip lists stay right once the fetched
bytes are exact).
1. **Affected class (a sticky per-copy flag, `Shadow::capture_until`).** `merge_under_writes` sets it for 1 s (`moment` + 1000 ms) whenever
   it merges more than 0 runs while more than one flight declares the range (`flights` count, shadow.rs:1172). FETCH_CHECK suspects
   also set it. Expected: the 5-10 mid-size Read-bound buffers, not the 174 MB heap (its openB is 0).
2. **Capture in N's own list, in queue order.** The CARD_COMPARE pass (host.rs:2792) is recorded after N's lists. For plan ranges of
   flagged copies, the CPU sets a constant `capture=1`. A group whose piece differs takes a slot with `InterlockedAdd` on a counter in the
   arena header, copies its 64 KiB into `arena[slot]` (a second walk; L2 is warm) and writes `slot+1` into a dword next to `differs`
   (0 = no slot or overflow). Pieces of flagged copies are always compared there (no lazy skip), so nothing is fetched unhashed.
3. **Arena.** A VRAM buffer of 64 KiB pieces, `VICTORY_FLIGHT_CAPTURE_MB` (default 64, max 256). Each plan gets a range of capacity C
   (unused tail returned). A plan's range is released when its landing has merged. **The key is the fence: the landing waited for the
   copy-queue fetch, which waited for N's fence.** When the arena is full, capture is 0 for that plan, the old live fetch runs, and the
   overflow is counted.
4. **Fetch and merge.** In the gather (host.rs ~8380-8430), a flagged piece with a slot is copied on the copy queue from `arena[slot]`
   instead of the live card side. The bytes are N's end exactly, so `card_merge_relay` runs unchanged. torn::Check gets `same=true`
   by construction. Suspects for those pieces clear.
5. **Counters, in the frame line:** `flight capture per frame: plans P, pieces N (MB), overflow O, live-fetched-in-class L, arena peak A MB`.

**Memory.** openB is 16-22 MB/s, about 1 MB/frame at 15-20 fps, spread over pieces of 64 KiB: about 50-200 pieces (3-13 MB) a frame. In the
air, about 2 frames' landings, so 6-26 MB at peak. Default 64 MB VRAM, worst case 256 MB (the card budget already allows 2 GiB of copies
plus twins). RAM: 0 (the fetch buffer exists already).
**Cost.** About 13 MB a frame copied in VRAM is about 0.02-0.05 ms on the card, and the card is about 64% idle (fever308 Nsight). CPU: one
constant and one dword read per piece. **So almost all of the 6-8 ms is reachable if this is the cause. The stop rule (<30%) is not hit
on cost.**
**Size.** About 350-500 lines: about 60 in HLSL, about 150 arena and plan, about 80 gather and land, about 40 switch and counters, about 150 tests.

**Unit tests (CPU-side, no GPU needed except the last):**
- (a) Arena: allocate, release on landing, overflow returns 0 slots, no slot reused before its plan's release (fence order modelled with numbers).
- (b) Gather: with a slot the piece is read from the arena offset, without one from the live side. Mixed plans keep the order of `copies`.
- (c) Flag `capture_until`: set by an open-flight merge, set by a suspect, expires after 1 s, never set for the PC-memory branch.
- (d) `card_merge_relay` fed with an exact capture plus a later `sent` range: no title byte changed outside the shader-written bytes
  (regression of the skip logic).
- (e) Switch at 0: plans are built byte-identical to today (golden over `CardPlan` fields).
- (f) `#[ignore]` GPU test on WARP: the compare+capture shader copies only differing pieces and writes slot+1 / 0 correctly, overflow included.

## 4. Before building: a zero-code test that settles the cause (stack it into the next run, about 3 min)
- **Launch:** `VICTORY_RELAY_COPY=0` (launch-only), everything else as in the launcher.
- **What it changes:** the fetch then runs on the drawing queue, behind every later send and shader, and so reads exactly N's end. That is
  the version the design gives.
- **Phases** (stretch spot, camera on the shop front): cap 32 for 40 s, then cap 64 live for 60 s, then 32 again. Watch the eye verdict,
  the ms/frame and the landing waits. FETCH_CHECK is idle on this path, so judge by eye.
- **Clean at 64:** the cause is confirmed. Build the design. If 64 with RELAY_COPY=0 already beats 32 with RELAY_COPY=1 by 2 ms or more,
  that alone is a keepable win.
- **Stretches at 64: the landing path is not the cause. STOP.** The up direction is fence-correct by code (s2). What remains is outside
  this design (the open suspects in STRETCH-CAP-2 rows "UAV clear ring", "tabled_frames"), and the cap stays 32.

## 5. The one-run proof for the built design
- **Build:** cap and capture are live switches; exe as usual.
- **Spot:** (-2029.14, -5326.99, 5.98), camera held, about 6-7k draws.
- **Phases, 40 s each:**
  - A: 32, capture 0
  - B: 64, capture 0 (must stretch)
  - C: 64, capture 1
  - D: 64, capture 0 (must stretch again)
  - E: 64, capture 1
  - F: 32, capture 0
- **Pass:**
  - C and E clean by the user's eye.
  - "not what their flight ended with" at 0.1/frame or less in C and E (from 2.5-9.9 in B and D).
  - Overflow 0.
  - Lists in flight in C and E match B and D (mean and most).
  - ms/frame at matched draws: C and E at least 4 ms under A and F (2/3 of the 6-8 ms).
- **STOP-RUN:** once C and D have both given their verdict. Stop at once on black or garbage meshes.
- **Fail = clean but slow:** report the arena peak and overflow. Fail = stretch in C/E with overflow 0: the design is wrong. Write it up
  and keep cap 32.

## 6. Stop-rule verdict
- **No structural conflict:** the capture sits in the existing compare pass and the existing copy-queue fetch, and the cost is far below
  30% of the gain.
- **The one real risk is the cause itself (OPEN).** STRETCH-CAP-2 item 4 is evidence against it in modes 0/2. Section 4 resolves it for
  free before any code. If that test stretches, do not build.
