# D1-V2-REFUTE-COST: D1-DESIGN-2 read for cost, evidence and test falsifiability (independent, 2026-12-02)

Read-only: no crate edit, no build, no cargo, no game, no card test, no post, no push. Not the author; the other refuter's work was not read.
Sources: `D1-DESIGN-2.md`, `D1-LOG-1.md`, `D1-REFUTE-COST.md`, `BACK-SPLIT-1.md`, `D1-VERDICT.md`, `DARK-MAGIC-1.md`, `ZEROCOPY-NEXT.md`, `MAX-WAVE1-CHECK.md`; the run `rel045-dev2-check/d1-log/bvh-runs/20261202-005948-mangrove-series-s-play/victory.log` (`env.txt` + the six `d1 log` lines + every frame line, read whole); code at `aaaf0efff` worktree `build-d1-log` (`host.rs` `CARD_COMPARE_LOG` 3343-3512, `LogWork` 2982-3013, `read_log` 3058-3122, `card_record` 9688-9724, the log dispatch loop 9926-10021, `card_done` 10190-10220; `d1log.rs` whole; `host/card_passes.rs` `LogBatch` 46-96). `tools-ab/exp-d1-log-heavy-256.json`.
graphify-code: no index for this worktree exists (`docs/graph/src-current` predates `d1log.rs`); the worktree was read directly, which is the authority the graph defers to. graphify-notes: queried by text for the topic; nothing newer than D1-VERDICT on disk. Exa not used: every open question here is a number on this machine, as DARK-MAGIC-1 §7 rules.

Labels: **MEASURED** (a log line quoted) / **CODE** (read in the worktree) / **DERIVED** (arithmetic on MEASURED) / **GUESS**.

---

## 0. Verdict and the honest numbers

**BUILD WITH CHANGES** — stage 0a + a new stage 0b, then stage 1 count only; stages 2-4 (T4, apply, relay) blocked until the changes below are in the text and stage 0 has run.

The direction is sound and one part of it is stronger than the design claims: T1 removes real per-piece work (CODE: every compared piece, clean or not, does two global stores and a `DeviceMemoryBarrierWithGroupSync` — the design's "does nothing but read a flag and return" is false). But the premise is misattributed, the projection is not a derivation, the only measurement is from a 0.3-0.4 fps streaming stall (not the shop), and the prize bar can pass with zero frame-time gain.

| | design | this refute |
|---|---|---|
| card pass with T1-T3 | 1.5-1.9 ms | **1.1-2.3 ms, expected ~1.6; never measured at the shop** |
| card pass with T4 | 1.0-1.4 ms | drop it: its own arithmetic predicts ~5 % (see P1-5) |
| landing wall with D1 | 2.5-3.8 ms | 2.2-3.8 (their own rows) or 0.7-1.9 if the pass hides |
| net on the landing wall | "+2 to +4 ms" | **+1.2 to +3.0 (their own §8 rows); +3.1 to +4.8 only if the pass hides** |
| net on the frame | not registered | **unproven; 0 to +2.5 (transfer ≤ 100 %, evidence: a far larger copy-back cut bought −3 ms)** |

---

## 1. The evidence base is not what the design thinks it is

### P0-1 — the six `d1 log` lines come from a scene running at 0.3-0.4 fps, and no shop measurement of the log arm exists.

MEASURED, run 005948 (the same run the design quotes):

```
23:01:21  0.4 fps  2806.7 ms/frame  3936 draws
23:01:32  0.4 fps  2440.4 ms/frame  4360 draws
23:01:38  0.3 fps  3498.1 ms/frame  4537 draws
```

`env.txt` / `exp-d1-log-heavy-256.json`: spot `(-2058.0, -5257.83, 5.99)` — the "heavy" spot. Every in-world second of this run is a streaming/loading stall (2.4-3.5 s a frame), not a gameplay frame. The only D1 log spec that exists is this one (`ls tools-ab/*d1*` → `exp-d1-log-heavy-256.json`; no shop spec has ever been run).

Consequences the text does not carry:
- **B2's shop arm (≤ 2.0 ms) has no measurement.** The design compares "measured today 2.665-4.689" against 2.0 and calls it marginal; the 2.0 is a shop bar and the 2.665-4.689 is a heavy-stall number. That is a bar/measurement mismatch, and it is the one place the design's cost claim is anchored.
- **In this scene the pass cannot be on any critical path:** 2.7-4.7 ms in a 2440-3498 ms frame is 0.08-0.2 %. Whatever the timestamps read here, it says nothing about a 30-40 ms shop frame; GPU contention with the streaming work can also inflate the measured span.
- The "7.890 the first second after the teleport" is the load itself (39.9 ms → 2806 ms), not a transition effect in play.

**Smallest fix:** one shop count run of the existing arm (`VICTORY_D1_LOG=count`, shop spot, 256 lists, `WC_NO_BACK=2`, `UNIFIED_BACK=0`) before any T1 code. It is a count, holds nothing, and turns the only number the design has into a shop number. Print the frame's own ms and draws on the d1 line so a stall is visible in the line itself.

### P0-2 — the "dispatch-bound" diagnosis is contradicted by the design's own six lines.

MEASURED, the table in §0 of the design, with the per-dispatch column computed:

| frame | compared | flagged | dispatches | card pass ms | µs / dispatch |
|---|---|---|---|---|---|
| 1 | 2,521 | 722 | 226 | 7.890 | 34.9 |
| 2 | 5,956 | 522 | 322 | 4.689 | 14.6 |
| 3 | 6,071 | 383 | 331 | 4.549 | 13.7 |
| 4 | 6,072 | 371 | 332 | 3.556 | 10.7 |
| 5 | 6,076 | 449 | 336 | 2.665 | 7.9 |
| 6 | 5,290 | 386 | 324 | 3.318 | 10.2 |

- Across frames 2-6 the dispatch count varies **±4 %** (322-336) while the pass varies **1.76×** (2.665-4.689). A pass whose cost were per-dispatch would be flat. Whatever drives the variance is not the dispatch count.
- "7.9-10.5 µs a dispatch" **is** `2.665/336` and `4.689/322` — a division of the whole pass by the dispatch count, not a measured per-dispatch rate. Multiplying it by the removed dispatches (T1's saving) assumes every microsecond of the pass scales with the dispatch count, which is the premise under test.
- §8's parts cannot be added: 2.3-3.2 (dispatch) + 0.4-0.46 (C) + 0.82-1.03 (H) + 0.05-0.10 (table) = **3.57-4.79 ms**, against a measured 2.665 at frame 5. At that frame, 336 dispatches × 7.9 µs = 2.65 ms is the *entire* pass, leaving nothing for 41 MB of byte reads — so either the dispatch term is far smaller or the byte work is hidden behind it. The table states neither; it is not a DERIVED band.

**Smallest fix:** delete the additive §8 table as a derivation; keep only the two measured terms (pass ms, dispatches) and let stage 0/1 measure the split. The run's own six lines are a free instrument: if T1 were the whole story, frame 5 (2.665) and frame 2 (4.689) would be within 4 % of each other, and they are not.

### P0-3 — the no-slot diagnosis is wrong, and T2's slice rule can reproduce the bug.

MEASURED: frame 4 reads **31 %** no-slot at 6,072 compared pieces; frame 5 reads **0 %** at **6,076** (more pieces); frame 6 reads 6 % at 5,290. The design's §0 parenthetical attributes frame 5's 0 % to "5,290 × 4 KiB = 20.7 MiB" — that is frame 6's number, and 20.7 MiB does not fit a 16 MiB buffer anyway. Two frames with effectively equal piece counts differ by 31 points, so no-slot is not `pieces × slot` against the buffer.

CODE: the real mechanism is `work.log.taken` accumulating across plans and reset only when nothing of ours is out (`card_done`, 10190-10220: `if !relay() || work.out == 0 { work.taken = 0; … log.taken = 0 }`). With the relay, `out` rarely reaches 0, so a frame's reservation is charged against whatever the plans in flight left — that is luck, the opposite of §8's "arithmetic, not luck".

T2 as written (`slice = min(MB/16, capacity left)`, 1 MiB default) therefore still starves: the measured frame records **15-17 plans**, so 15-17 × 1 MiB slices against a 16 MiB buffer leaves the last plan with 0 — and its ~28 flagged pieces are 6 % of 449, i.e. B3's ≤ 0.1 % is missed. The 1.5-1.8 MiB in the design is the *used* bytes, not the reserved slices; the reservation is 15-17 MiB.

**Smallest fix:** size the slice by the plans in flight, not by a constant — `slice = capacity / (plans_out + 2)` (print `plans_out`), default `VICTORY_D1_LOG_MB` 32; or release a plan's slice at its landing instead of at `out == 0`. Then re-derive B3's ≤ 0.1 % from a measured reservation, not from used bytes.

---

## 2. What T1 actually removes, and the cheaper fix the design does not price (P1-2)

CODE (`CARD_COMPARE_LOG` 3446-3461), **every** compared piece, clean or flagged:

```
if (thread == 0) { if (has_slot) log.Store(f.log_at, 8); meta.Store(f.meta_at, 0); }
DeviceMemoryBarrierWithGroupSync();
if ((differs.Load(f.meta_at) & 1u) == 0u) return;   // clean: return HERE
```

So a clean group is not "read a flag and return": it does two global stores and a **device-wide memory barrier**, then reads the flag. Across a frame that is ~11,000 stores and ~6,000 device barriers. The design's §0 sentence ("5,600-5,700 groups do nothing but read a flag") describes the *new* design, not the measured one — and the difference matters, because the measured analogue says the group launch itself is nearly free:

MEASURED (WAVE1 §3, `MAX-WAVE1-CHECK.md`:78-86, "Nothing changed" column, 8 MiB, best of 5): 32,768 groups that launch and exit cost **0.018 ms** with the reference in the card's memory (0.158 ms with it in PC memory). 6,072 groups are ~0.003 ms. Launch is not the cost; the stores/barrier are.

Two consequences:
1. **T1's direction is right** — a fused list has no clean groups at all, so those stores and barriers go away. The design's win is real even though its account of it is wrong.
2. **A 6-line shader reorder may capture most of it for free:** load the flag first, return if clean; store meta/log and barrier only if flagged. `read_log` reads a piece's meta only when `differs` marks it flagged (host.rs 3083-3098), so a stale meta on a clean piece is never read — the clear is not needed for clean pieces. **This is the smallest fix in this refute and it has never been priced.** It needs no list, no `entries`, no `slots` table (73 kB of CPU stores and a copy per frame), no `ExecuteIndirect`, no per-plan arena.

**Ask:** stage 0b = the same count arm with the flag-first shader, one run. If it meets B2 (≤ 2.0 ms at the shop), T1/T2 are unnecessary; if it does not, the residual is the dispatches and T1 is justified by a measured delta rather than a division.

### Is 1.5-1.9 ms realistic? (question 1)

Honest band for T1-T3: **1.1-2.3 ms, expected ~1.6.** The floor is the byte work (41 MB: C in VRAM ~0.4-0.5 ms at 45-50 GB/s; H 20.6 MB — the only measured H row we have reads 8 MiB from PC memory in 0.158 ms ≈ 50 GB/s, `MAX-WAVE1-CHECK.md`:111, so ~0.4 ms, not the design's 0.8-1.0). The ceiling is if the per-dispatch residual is the 7-14 µs the six frames display rather than the 3-4 µs the arithmetic allows. The design's 1.5-1.9 sits inside that band, so it is not wrong — it is **unfounded**: nothing in the six lines, and nothing at the shop, supports choosing 1.5 over 2.3. B2 (≤ 2.0) is a coin flip, not "~0.3 ms of margin".

Note the one measured H row is 449 × 46 kB *scattered* spans in the real pass versus one contiguous 8 MiB in WAVE1; treat 50 GB/s as a best case, not a rate. This is what stage 0a's probe-vs-full division is for — see P1-4 (the counter it needs does not exist).

### Does the pass overlap, or does it add to the critical path? (question 2)

The design rests on "overlapped while the relay waits". The measured relay lines do not show that wait:

- MEASURED 005948: "that thread waited 0.1 ms for the card with nothing to land … was 5.4 ms landing in all" — the 0.1 ms is the no-work settle, not a wait the pass fills.
- MEASURED 234708 (shop, quoted by the v1 refute): the relay's 2.0 ms wait is **for fetches after the fence**, and it is 9.7 ms landing on its own thread.

So the pass (1.1-2.3 ms, before `Signal f`) can be absorbed only by **GPU slack** — and no one has measured GPU headroom at the shop. The relay's time is CPU-side, so "the card pass hides behind the relay's wait" is backwards: the relay waits on the card, not the other way round. The pass either hides in the GPU's frame budget or it delays every plan's fence. There is no measurement either way; this is honest GUESS in the design's §8 caveat 1, but it should not be carried into the "net" row as likely.

Add the design's own booking error: §8's landing-wall row is **2.5-3.8**, which against 5.0-5.5 is a net of **+1.2 to +3.0**, not the "+2 to +4" headline (that is the hidden case only).

---

## 3. T4 (question 3): the gate is a proxy whose own arithmetic fails, and the 16× cost is unpriced

- MEASURED: 20,644 runs over 449 flagged pieces = ~46 runs a piece; 12.2-13.4 dwords a run = ~48 B a run ⇒ ~2.2 kB changed inside a ~46 kB declared span (~5 %). Uniformly spread over 16 sub-pieces of 4 KiB, expected occupied ≈ 16(1 − (15/16)^46) ≈ **15.2 of 16**, i.e. a ~5 % saving — the design writes this itself in §T4. So "build T4 only if ≤ 8 of 16" is a gate that its own numbers predict will fail, and yet §8 carries "1.0-1.4 with T4" and §7's stop line uses T4 to carry the margin. Drop T4 from the projection until the histogram runs; if it runs and clusters, then price it.
- **Unpriced:** 16 sub-flags per piece is 16× the `differs` slots (≈ 97 k a plan, ≈ 388 kB), 16× the compact pass's input, 16× `entries` (32 B × 97 k ≈ 3.1 MB a frame written by the card), and a hash pass restructure — the "same 16 B loads" are the *stored hash* (CODE `card_hash_bytes`, 16 B a piece), not the bytes a 64 KiB piece must still read and reduce into 16 hashes. The saving being chased is ~0.4 ms of H; the bookkeeping added is in the same order.
- **The histogram's sample is biased (P1-6):** it rides `VICTORY_BACK_LOG=count`, which prints "counted 253 pieces of 456 merged" — 55 % — and whose coverage control cannot fail (D1-REFUTE-COST P1-7, not answered in v2). Fix: count merged and counted separately, require 100 % of the merged set, print the coverage on the histogram line.

The naive 16×-groups rejection does hold (T4 keeps the group geometry; one group per 4 KiB piece would be ~97 k groups and the design is right to refuse it).

---

## 4. Does stage 0 settle the split, H's rate and T4's gate before apply? (question 4)

Partly, and one of its three outputs does not exist in the build.

- **The split (0a):** yes in principle — the `probe` arm (return after the flag check) removes exactly the flagged byte loop and keeps the dispatch, the stores and the barrier, so `full − probe` is the byte work. But (a) the arms must be interleaved or at least the same spot with draws printed per arm — the flagged share drifts 6-29 % between the design's own frames, so two sequential phases can differ for reasons other than the arm; (b) the probe must be run at the **shop** (P0-1), and the line must print frame ms/draws (P0-1's fix).
- **The decision rule is inverted (P1-1).** §9.1: "if the delta is under 1.0 ms, stage 1 is skipped and stage 2 (T4) goes first." The delta is the *byte-work* share. If it is under 1.0 ms, the byte work is cheap and the surviving cost is the stores/barrier/dispatch — which is exactly what T1 removes, so stage 1 is the right move; if the delta is large, T1 leaves the byte work in place and T4 is the lever. The rule as written sends the build the wrong way in the common case. Fix: `delta < 1.0 → T1 first; delta ≥ 1.0 → price T4 before T1`.
- **H's PCIe rate: no counter exists (P1-4).** §9.2 says "the shader prints its own compared bytes". The line prints *log* bytes (`runs × 8 + dwords × 4`, `d1log.rs` 137-140) — it has no compared-bytes counter (`k::N = 11`, none for bytes; the run's lines confirm). B4 ("bytes compared from H ≤ 21.0-21.7 MB, the shader's own counter") is therefore unevaluable today. Fix: add a `COMPARED_BYTES` counter in `read_log` — it has `r.span`, `r.at`, `r.log_at` and the clip is computable (shader 3435-3444), so for each flagged piece add `b0 − a0`; it is exact and costs one pass over the plan's ranges the CPU already walks.
- **T4's gate:** the histogram is the right shape but rides a 55 % sample (P1-6). And the gate should be the *saving*, not the spread: `occupied/16` predicts the H-read cut only if the H read is the term being cut; print `occupied × 4 KiB` against the measured compared bytes.

So: stage 0 can settle the split (with the fixes), cannot settle H's rate as written, and settles T4's gate only after the coverage fix. None of the three needs the apply.

---

## 5. Is the prize pre-registered and able to reject? (question 5)

**B5 is on the landing wall, so it can pass with zero frame-time gain (P0-3 of my list — the design's own §7).**

- The landing wall is one thread's time (the relay's 9.7 ms landing in 234708). Dropping it by 3 ms is a real mechanism result, but the frame may not move at all if the relay has slack; "the frame does not grow" is a non-inferiority check, not a win bar. **A design that nets +0 frame ms but −4 ms of relay time passes B5.** That is not pre-registration that can reject the thing we care about.
- Evidence that the transfer is real but not 1:1: the split result (lists −5, skip −3, both −11, 43.0 → 32.3 ms). `WC_NO_BACK=2` removes essentially all copy-back bytes (~24.5 MB) and bought −3 ms; D1 removes ~3.5-4.6 ms of merge wall but keeps ~21 MB of reads, so it should not be assumed to buy its full landing saving.
- **Fix:** primary bar = **frame ms at matched draws** (ABAB ×4, first arm off, CI excludes 0, ≥ 2.0 ms at the shop); landing wall, fetch and card pass are mechanism diagnostics printed beside it; the heavy arm is dropped or renamed (see below) — with the pass at 0.08-0.2 % of a 2.4-3.5 s frame, "≤ 2.5 ms at heavy" cannot reject anything.

The rest of the pre-registration is sound in shape: B3 (log ≤ 8 MB, ≥ 4 dwords a run, ≤ 0.1 % no-slot) and B1 (split sums within 10 %) are measures with real history; B2's ≤ 3 dispatches a plan is the right *shape* of a fusion check.

Second booking error: "+2 to +4 ms net" is not what §8's rows give (+1.2 to +3.0), and the frame prize needs the ≤ 100 % transfer above. Quote the frame number, from the frame line.

---

## 6. Tests: which can be green while the claim is false

| test | green while false? |
|---|---|
| 1 compact lists each flagged piece once (WARP) | No — good control; the "appends unconditionally → 6" must-fail is right |
| 2 indirect count is the flagged count | **YES as written** — it is a model runner; a build that dispatches the compared count passes it. The cost must-fail must be the *real* count: the line's `dispatches` ≤ 3 a plan in a count run, with a positive control that the same line reads > 3 a plan with the indirect replaced by the per-span dispatch (P1-7) |
| 3 two ranges one piece two entries | No for the list; the story is model-level (the real failure was the relay's cross-plan `seen`, test 4) |
| 4 two flights one piece, both logs, order | **model-level only**, and it is tagged stage 4 while stage 3's gate is "unit tests 1-11" — say when it runs; the real site is `relay_card_back`'s dedupe (D1-REFUTE-COST P0-1) |
| 5 arena entry not reused before its fence | **YES today** — with the 1 MiB slice × 15-17 plans (P0-3), a plan legitimately gets 0 and the test does not model it. Add "17 plans in flight → every plan that needs a slot has one, or NO_SLOT is counted and the fallback lands the piece" |
| 6 overflow falls back, counted | No |
| 7 declared clip | No |
| 8 zero flagged → no compare dispatch, no fetch | No, but "no compare dispatch" ≠ "no fetch"; assert both and the fallback path |
| 9 nothing read before the value | model-level (as v1 said) |
| 10 H dirty only at card_merge | stage 4, contract lens |
| 11 nothing dispatched when off | No — good |
| 12 WARP reads staging, not the hash | No — good |

Missing entirely: the **cost control** — a frame-time A/B with `VICTORY_D1_LOG` unset vs `count` at the same spot and draws (the arm's true price, including the CPU table when T1 lands), and the **off-arm must-fail**: a build that dispatches the arm when the switch is off (remove the `on()` guard) must show a frame difference and a line. Without that pair, "the arm is cheap" and "the arm is free when off" are both unmeasured.

---

## 7. P0/P1/P2 and the smallest fix

**P0-1 — the measurement is a 0.3-0.4 fps streaming stall; no shop run of the log arm exists.** Fix: one shop count run of the existing exe before any T1 code; print frame ms and draws on the d1 line.

**P0-2 — the dispatch-bound premise is contradicted by the six lines it cites** (dispatch ±4 %, time ±76 %; per-dispatch µs is `total/336`); §8's parts exceed the measured total at the low end. Fix: no additive projection; measure the split (stage 0a + 0b).

**P0-3 — the prize bar is the landing wall, which can drop 3 ms with zero frame gain.** Fix: frame ms at matched draws is the bar; landing/fetch/card pass are diagnostics; drop the heavy arm (0.4 fps).

**P1-1 — the stage-0 decision rule is inverted** (§9.1). Fix: `delta < 1.0 → T1 first; delta ≥ 1.0 → price T4 first`.

**P1-2 — clean groups are not empty** (2 stores + a device barrier each); the probe keeps them, T1 removes them, and a 6-line flag-first reorder may capture most of the win with none of T1's machinery. Fix: stage 0b (flag-first shader) in the same run as 0a; if it meets B2, T1 is not built.

**P1-3 — no-slot is not arithmetic** (frame 4 31 % vs frame 5 0 % at equal pieces); the mechanism is `taken` reset only at `out == 0`, and T2's 1 MiB slice × 15-17 plans = 15-17 MiB against 16 MiB still starves the last plan (B3 ≤ 0.1 % missed). Fix: `slice = capacity/(plans_out+2)`, print `plans_out`, default 32 MB, or release per landing.

**P1-4 — B4's "shader's own counter" does not exist** in `aaaf0efff`. Fix: count flagged pieces' clipped bytes in `read_log` and print them.

**P1-5 — T4 is over-claimed and its 16× bookkeeping is unpriced** (own arithmetic ~5 %; 16× differs/entries/compact; the "same 16 B loads" are the stored hash). Fix: remove from §8 and §7's stop line until the histogram runs; then price it.

**P1-6 — the T4 histogram rides the 55 % coverage count pass** whose control cannot fail (v1 P1-7 unanswered). Fix: count merged vs counted separately, require 100 %, print coverage.

**P1-7 — test 2 can be green with the indirect ignored.** Fix: the real dispatch count in a count run as the must-fail, plus the frame-time off/on control in §6.

**P2-1 — the heavy spot is a stall, 74.9 units from the shop**; "≤ 2.5 ms at heavy" cannot reject (2.7-4.7 ms in a 2.4-3.5 s frame is 0.1 %). Drop it or name a real scene.

**P2-2 — "+2 to +4" is not §8's rows** (+1.2 to +3.0) and is the hidden case only; the frame transfer is ≤ 100 % (skip bought −3 ms for a much larger cut).

**P2-3 — "~32 dispatches" assumes one copy a plan**; the code iterates shadows inside a plan (host.rs 9941-10007, rebinding SRV1 per shadow), and the copies-per-plan count is not measured. Print distinct copies per plan in the line.

**P2-4 — "also fixes P0-1 by construction"** answers the *contract* refute's P0-1 (two ranges of one piece in one plan); the *cost* refute's P0-1 (the relay's cross-plan `seen` dedupe, host.rs 9809-9827) is only the stage-3 phrase "no cross-plan dedupe" and test 4 (tagged stage 4). Name which fix answers which P0.

**P2-5 — the 73 kB `slots` table's price is quoted as 10-20 µs of stores + 8 µs of copy**; that is plausible but it is on the submitting thread (CPU prep 22-25 ms a frame), and under T1 it is the only new CPU cost. Print it in the split line as the design says; also print the root-constant upload per dispatch (368 B × 336 today, 32 under T1) since that is the same account.

---

## 8. What I could not break

- **The T1 mechanism.** A GPU-built flagged list + one `ExecuteIndirect` per copy does remove ~5,600 groups' worth of stores and barriers and ~300 dispatches; the design's direction survives even though its arithmetic does not. `differs`/`slots`/`entries`/`list`/`args` are all ours, and the UAV → `ExecuteIndirect` barrier is the right (SPEC) ordering.
- **The 5-span / root-signature argument.** CODE `card_passes.rs` 46-96: 5 spans, 52 constants (12 + 5×4 + 5×4) + 5 root views × 2 DWORDs = 62 of 64; adding staging, a log cursor and 24 bytes of per-span declared ranges would exceed 64. Fusing into `CARD_COMPARE` really would force fewer spans and more dispatches. The "kept as an alternative if the compact pass costs > 0.2 ms" note is fair.
- **The dispatch-count mechanism.** 336 dispatches = ~1,680 spans / 5 (the batch closes at 5 spans, a skew change or 65,535 groups), so the count is span-driven, not copy-driven; T1 replaces it with ~2 per (plan, copy). Consistent.
- **The 4 KiB slot per flagged piece** (2.6-3.1 kB measured need; 1.15-1.26 MB a frame) and **T5's coalesced fetch arithmetic** (1.2 MB at 0.09-0.1 ms/MB = 0.12-0.15 ms).
- **The T3 clip** (dword-granular inward; at most 3 bytes at each end not compared) — safe, and it is what makes the compared bytes the declared ones.
- **The per-plan slices as a data-lifetime idea** — holding a slice until the plan is read is right; only the sizing rule (P1-3) is wrong.

## 9. Not checked

1. The shop's card pass: no measurement exists. 2. GPU headroom at the shop (whether the pass hides). 3. The compact pass, the `ExecuteIndirect` overhead, and the 73 kB table on the real submit path. 4. H's rate for 449 scattered spans (the only row is one contiguous 8 MiB). 5. The apply's ms and the entry-record readback. 6. The exact copies-per-plan count. 7. Contract/data-loss (the other refuter's lens); nothing here touches WT-A1 or the title's bytes.

---
Handback: **BUILD WITH CHANGES** — stage 0a + 0b and stage 1 count only; stages 2-4 blocked. P0-1/P0-2/P0-3 and P1-1..P1-7 above. Honest card pass 1.1-2.3 ms (expected ~1.6, never measured at the shop); honest net +1.2 to +3.0 on the landing wall by the design's own rows, frame prize unproven (0 to +2.5). Smallest high-value change: the flag-first shader arm — it may deliver most of T1 without T1.