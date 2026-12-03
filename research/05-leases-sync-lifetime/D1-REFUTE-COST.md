# D1-REFUTE-COST: the card-side copy-back diff-log, read for cost, evidence and falsifiability (independent, 2026-12-02)

Read-only: no crate edit, no build, no cargo, no game, no card test, no post, no push. Not the author; the other refuter's work was not read.
Sources: `D1-DESIGN-1.md`, `DARK-MAGIC-1.md`, `BACK-SPLIT-1.md`, `ZEROCOPY-S5-VERDICT.md`; code at `build-back-split` **5717ac1cf** (worktree lines, checked myself); the shop run `20261201-234708` (`victory.log` read for split/count/relay/frame lines); **graphify-code** (`docs/graph/src-current`, snapshot — its line numbers are older, the worktree was checked); **graphify-notes** (confirmed no heavy-spot split exists on disk); the shop/heavy AB specs `tools-ab/exp-*.json`. **Exa/native web: not used** — every question here is a number on this machine (DARK-MAGIC-1 §7's rule), and no external fact is needed.
Labels: **MEASURED** (a log line quoted) / **DERIVED** (arithmetic on MEASURED) / **CODE** (read in the worktree) / **GUESS** / **INFERRED** (CODE + MEASURED).

---

## 0. Verdict and the honest prize

**BUILD THE COUNT ONLY.** Stage 1 (the log arm, output counted, apply off, `VICTORY_BACK_LOG=log`) is admissible once the P1 text fixes below are in the design. **Stage 2 (apply) is blocked by a P0**: the relay hands each piece to the landing once, so a piece declared by two flights loses the later flight's log for good (§2, P0-1).

**Prize, in ms, at the shop spot, same config (`WC_NO_BACK=2`, `UNIFIED_BACK=0`, 256 lists):**

| | value | basis |
|---|---|---|
| production "copying back" (no instrumentation) | **5.0-5.5 ms** at 5.5-5.8k draws | MEASURED, `beside2` run 232227 (same spot/spec as the D1 run); 5.9 ms at 5.4k in `cullcount` 231521 |
| of which fetch | **2.03-2.75 ms** of 21.0-21.7 MB in 452-473 pieces | MEASURED, 234708 |
| of which merge/landing wall (fetch out) | **DERIVED 3.5-4.6 ms** | landing 6.9-8.0 minus the count pass's wall (~1.4 ms, below) minus fetch |
| D1's own cost: log fetch | GUESS 0.2-0.4 ms | design |
| D1's own cost: apply (~1.06 MB runs) | GUESS 0.5-1.5 ms | design |
| D1's own cost: card pass | design GUESS **1.5-2.5 ms**; a same-file analogue measures the C-only compare at **~44 µs/dispatch, ~6 ms/frame** | CODE comment host.rs:3215-3222; 333-337 compare passes/frame MEASURED |
| **net prize** | **GUESS +1.5 to +4 ms** with a cheap card pass; **0 to +3 ms** if the card pass costs what the existing compare costs; it can hide only where the card-clock line says so | DERIVED |
| heavy spot | **unmeasured**; the only analogue (32 lists, `WC_NO_BACK=0`) reads 10.7-10.9 vs 9.3-9.5 ms, **+1.4 ms (+15 %)** | MEASURED 160709/161321 |

So: the prize is **real but smaller and less well-anchored than the design's 2-4.5 ms**, and the design's 7.6-8.0 ms base is the *instrumented* frame line. At matched config the production line is ~5-6 ms, not 7-8.

---

## 1. The five questions

### (1) Is the prize an artifact of the count pass? Half the brief's premise is wrong, and the other half is worse for D1.

The count pass's own counter reads 5.65-6.27 ms (MEASURED, 234708), but that is **thread time summed over the ~3.4 merge threads** (`copy-back merges spread … on 3.4 threads`, frame line), not wall. Same spot, same spec, same switches, **without** instrumentation:

```
234708 (split+count): 7.5 / 7.9 / 7.1 / 7.5 / 7.3 / 8.0 ms "copying back 1.0 MB" at 6424-6770 draws
232227 (beside2, none): 5.4 / 5.5 / 5.2 / 5.0 / 5.1 / 5.3 ms "copying back 1.0 MB" at 5508-5759 draws
```

Scaled to the D1 run's draws (DERIVED, GUESS that copy-back tracks draws) the production line is ~6.0-6.5 ms, so the instrumentation adds **~1.4-2.0 ms of wall**, not 6 ms. **The real fetch+walk today is ~5-6 ms, not 7-8.** Consequences:
- The design's §3.2 table ("frame line 7.66-7.97") overstates the base by ~1.5-2 ms and therefore its prize band.
- The **fetch is only 2.0-2.2 ms of the 5-6 ms**; the *merge/landing wall* is the larger part (DERIVED 3.5-4.6). That is what B2 does not measure (question 5).
- The design's claim "the count walked 8-9 MB to land ~1.0 MB differing" is CODE-true: `card_merge` merges the whole `[first, last]` difference span (`first_difference`/`last_difference`, shadow.rs:2063-2090; `card_merge` 7249), so the production merge already walks the wide span byte-by-byte. D1's runs do narrow that walk — I could not break this part.

### (2) The card pass: the design's 1.5-2.5 ms is not anchored to anything measurable, and the same file contains a 3-10× larger analogue.

The design computes the pass as bandwidth (21 MB at 45 GB/s = 0.47 ms; H at 20-25 GB/s = 0.85-1.05 ms). But the existing compare over the **same bytes of C only** is documented in `CARD_COMPARE`'s own comment as *dispatch-latency*-bound:

> "a pass waited for 64 loads one after another per piece (dkdknight: ~44 us a dispatch in the city, the card's most costly pipeline, ~6 ms a frame in ~133 dispatches; in-run A/B -4..5 ms …)" — host.rs:3215-3222 (CODE)

and the shader's header notes "the passes took 24.8 ms of a frame's 82 on the card (capture replay1, 405 of them), most of it waiting for those steps" (host.rs:3026-3040). This run dispatches **333-337 compare passes and 170-176 hash passes a frame** (MEASURED, log line 21:54:42). D1 adds a pass over flagged pieces that reads **C (VRAM) and H (system memory over PCIe)**; in the narrow 64-thread form the design sketches (§2.2: "one 64-thread group, as today", each thread walking a 1 KiB stripe, plus a groupshared atomic per run), it is the slow form the WIDE variant exists to replace (`VICTORY_COMPARE_WIDE`, default **0**, host.rs:3218-3238).

Honest reading: the card pass is **0.5-3 ms if implemented WIDE or fused into the existing compare dispatch; 6 ms or more if implemented narrow**. The design must pick one and say so; "GUESS 1.5-2.5" implies a form it does not specify. **Smallest fix:** specify the WIDE form (or fuse the H loads into the existing compare dispatch) and print the log arm's own dispatch count and card-clock ms in stage 1. The 3 ms kill bar is adequate, but only if it is attributed to the log arm, not to the whole compare.

Does it add more card time than the 2 ms fetch it removes? **Possibly, and it is on the wrong side of the fence**: the log pass runs inside the submission, *before* the signal the relay waits on (design §2.5), so its time delays the very fence the landing is gated by. Card idle during other work does not hide it from that path. The "it hides at 73 % busy" argument is a GUESS that stage 1 must test; the design should not present it as likely.

### (3) The relay share: nearly all of it, and the design's staging order is backwards.

MEASURED, 234708 relay line: "18.7 flights landed in 12.1 landings by the thread that copies back … waited 2.0 ms for fetches of card copies' pieces, and was 9.7 ms landing in all (the frame line's 'copying back' is its time)". The 2.0-2.2 ms fetch is **the relay's** fetch; PC copies 0.00; the synchronous path contributes ~nothing at this spot. So the share is **~100 % relay / ~0 % sync**. The design's stages do the opposite: stage 2 is `card_back` (sync), stage 3 is `relay_card_back` (host.rs:9717). If stage 2 is A/B'd as designed, it can show no prize for a reason that is not the design's cost. **Smallest fix:** swap stages 2 and 3, or make stage 2 cover both fetch sites and gate the A/B on the relay (the data says the relay is where the money is).

### (4) Can the tests fail? Four can pass with the claim false.

| test | passes while the claim is false? |
|---|---|
| 1 planted run applied | **No** for the apply model; it says nothing about the shader |
| 2 zero-difference frame, empty log, no fetch | **YES** — a compare that never flags anything also produces zero fetches and an empty log. There is no "the log arm ran at all" counter in the test |
| 3 title-conflict byte kept | **YES** if only the `dirty` half of the guard is dropped: the stated case is "inside a dirty range"; the relay's `SentRuns::near(fetched_after)` half (shadow.rs:7314-7345) is never exercised |
| 4 overflow falls back, counted | No |
| 5 no neighbour byte | No |
| 6 partial dword byte-exact | No |
| 7 every fetched piece marked landed | **Partly** — model-level; the real failure shape (piece handed once, second plan's log never applied) is not represented |
| 8 log bytes match the count | No (self-consistent) |
| 9 nothing before the fence value | Weak: model-level; the real `SetEventOnCompletion`/`WaitForSingleObject` path (host.rs:10330-10350) is not held |
| 10 WARP log arm | No — the only shader control (`warp_wide_card_compare_flags_as_the_narrow_one_and_hashes_as_torn`, indirect.rs:2015; the design's name drops `wide_`) |

Missing entirely: **any must-fail for apply order/coverage across plans** — the design's own §2.4 calls it "the design's main open correctness question" and no test covers it (§2, P0-1 gives the sequence). Also missing: an end-to-end equivalence control (real compare → log → apply → the title bytes must equal today's fetch+merge), which is the one test that would catch a systematic offset/format bug that model tests 1/5/6 cannot.

### (5) Can the go/no-go reject? It can, but it measures the wrong quantity, and its heavy arm is ~75 m from the shop.

- **B2 as written = fetch + scan ≥ 3.0 ms.** At the shop this is 2.03-2.24 ms → **MISSED**. But D1 removes the **whole landing wall**: fetch 2.0-2.2 **plus** a DERIVED 3.5-4.6 ms merge/landing wall. B2 cannot see the larger half. The design knows this ("the merge walk … would still be the prize") yet keeps the rule "if heavy also reads < 3.0 ms **D1 stops**". That rule will stop a design with a real 1.5-4 ms prize, or pass it only if the heavy spot happens to double the fetch.
- **The heavy spot is not a distinct workload.** `exp-back-split-shop-256.json` spot `[-2029.14, -5326.99, 5.98]`; `exp-back-split-heavy-256.json` spot `[-2058.0, -5257.83, 5.99]` — **74.9 world units apart** (DERIVED), the same street. The only same-day comparison at that pair (32 lists, `WC_NO_BACK=0`, 160709 vs 161321) reads copy-back **9.3-9.5 → 10.7-10.9 ms (+15 %)**, not a doubling. So B2 at heavy is likely to miss too, for a reason that says nothing about D1.
- **The heavy arm has never run.** `rel045-dev2-check/back-split/bvh-runs/` holds only 234708; `bgd09i6qr` was refused at 00:1x (build saturation). The decisive measurement for D1's continuation does not exist.
- **Smallest fix:** re-register the bar on what D1 removes — *landing wall at matched draws minus (log fetch + apply) ≥ 3.0 ms at the shop*, using the MEASURED production 5.0-5.5 ms, with the card pass ≤ 3 ms as its own gate and "frame must not grow at matched draws" as the third. Keep the heavy arm only if a genuinely different scene is named (different draw count, more copies), and print draws beside it.

---

## 2. Findings

### P0-1 — The relay hands each piece once, so a second plan's log is never applied; its bytes are lost for good (INFERRED: CODE + design).

Sequence (all CODE, 5717ac1cf):
1. Flight A and flight B both declare piece P of one copy (the relay lands 12.1 landings of 18.7 flights a frame, so several plans per landing is the normal case).
2. B's shaders write more bytes into P after A's compare. A's log holds the bytes at A's compare; B's log holds the bytes at B's compare.
3. `relay_card_back` collects the pieces of **all** plans with one `seen` set and pushes P **once**, from the first plan (`host.rs:9809-9827`: `if lo < hi && !seen.contains(&(copy, lo, hi))`).
4. `land::ordered` then re-sorts by title address, not flight order (`land.rs:476-505`).
5. `relay_land` calls `copy_back_done` for **every** flight's ranges (`host.rs:10150-10160`), so P is marked done for A and B.
6. Result: only A's log is fetched/applied; B's bytes never land and no later flight re-fetches. Today this is safe only because the fetch reads the **live** card side *after* B's write — the liveness is load-bearing, and the design's "the torn-piece hazard disappears" is the opposite of the truth here: the log removes the property that made the dedup safe.

This is also why the design's §2.4 "applies must run in flight order" is insufficient: the later log is *not applied at all*, so no ordering of what is applied can fix coverage.

**Smallest fix (CODE shows it already exists):** build D1 on `host::flight` — the flight-capture path (`host/flight.rs:1-30`) already stores flagged pieces per plan in an arena, has `Arena::reserve` with counted overflow, and `Sources::see(piece, plan.sent_as, seen)` / `flight::sourced` already picks the capture of the latest send for a piece. D1 is naturally "a slot holds runs instead of the piece"; reusing `Sources` gives per-plan, send-ordered coverage for free. The design's hook table (§2.7) does not mention `host/flight.rs` at all, and its cost/test sections ignore the machinery. **Failing test:** same piece, two plans, B's `sent_as` newer; the title must end on B's bytes and A's log must not overwrite them — fails with today's dedup.

### P1-1 — The card-pass cost has no supportable anchor, and the design's form is the measured-slow one.

See question (2). The design's 1.5-2.5 ms assumes bandwidth; the same file measures the C-only compare at ~44 µs/dispatch / ~6 ms/frame, and the run dispatches 333-337 times a frame. Fix: specify WIDE or fused; stage 1 prints the log arm's own card-clock ms; treat 3 ms as the gate on that arm, not on the compare as a whole.

### P1-2 — B2 measures the smaller half; the pre-registered stop rule will reject a true prize.

See question (5). Fix: bar on the landing wall (production 5.0-5.5 ms MEASURED at the same spot/config), minus the log fetch and apply. Do not re-tune after seeing heavy — re-register now, before any run.

### P1-3 — The "heavy" spot is a near-neighbour of the shop and has no 256-list/`WC_NO_BACK=2` data.

74.9 units apart; the only analogue is +15 %; heavy never ran (`bgd09i6qr` refused; no folder). Fix: name a genuinely heavier scene or drop the two-spot fiction in favour of the landing-wall bar.

### P1-4 — Test 3 does not exercise the sent-guard.

`card_merge_relay`'s skip set is `dirty` ∪ `SentRuns::near(fetched_after)` (shadow.rs:7314-7345). The stated test covers only the `dirty` half; a design that forgets `near` passes it and loses a title byte written after the take but before the fetch. Fix: a case whose only conflict is `near`.

### P1-5 — Test 2 can be green with a dead compare.

Add (a) a counter that the log arm dispatched (groups > 0) and (b) an end-to-end WARP control: planted C/H → compare+log → `apply_log` → the title bytes equal **today's** `card_merge` on the same inputs, with a zero and a planted-difference arm. This is the missing equivalence control.

### P1-6 — No must-fail for order/coverage across plans.

Per §2.4/§7 Q3 and P0-1. Add the two-plans-one-piece test in both orders.

### P1-7 — The count's coverage control cannot fail, and the run's 55 % was recorded as fine.

`count_piece`/`count_slices` call `counted()` only when a piece has differing bytes (backsplit.rs:330: `if bytes > 0 || out.dwords > 0`), so the run prints "counted 253 pieces of 456 merged by the land path" (MEASURED) — 55 %, while `BACK-SPLIT-1.md` requires "counted X of X merged … (100 %), else part of the walk is not counted". The log estimate is not wrong (a zero-difference piece logs nothing), but the pre-registered control cannot distinguish that from 45 % of pieces uncounted, and the board recorded B3/B4 as met without noting the mismatch. Fix: count merged pieces separately from logged pieces and require 100 % of merged; keep the zero-diff exclusion explicit.

### P2-1 — The prize base is the instrumented line (7.6-8.0), not production (5.0-5.5); state draws.

### P2-2 — "The count pass took 5.7-6.3 ms" is thread time over 3.4 threads; the wall delta is ~1.4-2.0 ms. The design text invites the misreading that ~6 ms of the frame is instrumentation.

### P2-3 — The design cites `warp_card_compare_flags_as_the_narrow_one_and_hashes_as_torn`; the test in this worktree is `warp_wide_…` (indirect.rs:2015). Tiny, but its hook table was not re-read against 5717ac1cf.

### P2-4 — Unpriced alternative: a finer hash piece (4-8 KiB) would cut the fetch from 21 MB to roughly the changed pages with **no H read, no log and no new shader arm**. Its cost is more groups over the same bytes (the compare is group-latency-bound: the comment's 24.8 ms/82 ms "waiting for those steps") and 16 B per 4 KiB of hashes. The design should say it was priced and rejected, or D1's own justification is only the merge-run narrowing (which the fine hash also gets, at 4 KiB pieces).

---

## 3. What I could not break

- **The hash-only compare.** `Card::before` is 16 bytes per 64 KiB piece (`card_hash_bytes`, shadow.rs:671-673) and the shader compares `any(h != hashes.Load4(piece*16))` (host.rs:3050-3060 region); there is no byte twin. The design's correction to the brief is right.
- **H is card-readable.** `Card::staging` is created `CUSTOM / WRITE_BACK / L0`, UAV-capable, and is what `Shadow::data` maps (shadow.rs:345, 7077, host.rs:17245-17268); `upcheck.rs:544-548` already binds it as an SRV. The *rate* is unproven; I could not show it is impossible.
- **WT-A1 untouched.** The GPU writes only our log buffer; the CPU stores title memory with `put_changed`. I found no path where the GPU writes title memory.
- **B3/B4 on the shop data.** Log 1.18-1.25 MB ≤ 8 MB; 12.2-12.6 dwords/run ≥ 4; skip 0.0-0.01 % ≤ 5 %. I could not break them (P1-7 is about the control's meaning, not the numbers).
- **The store rule.** `put_changed` (safecopy.rs:288-324) is byte-exact at the ends and whole-dword inside, which satisfies the design's LD-A13/A14 claims; no new store rule is introduced.
- **The wide merge is real.** `card_merge` merges the full `[first, last]` span, so the ~8-9 MB walk is production behaviour, and D1's runs do narrow it. I could not break the design's central mechanism — only its cost, coverage and tests.
- **The fence/read order** in §2.5 is today's `card_back` shape (host.rs:10330-10350); I could not show a new ordering bug there.

## 4. Not checked (and what would change the verdict)

1. Anything on the card: the log arm's real cost, H's PCIe read rate, whether the pass hides. Stage 1's card-clock line is the only authority.
2. The heavy split at 256 lists / `WC_NO_BACK=2`: **does not exist**. It would tell whether B2 can clear at all, but per P1-2 it should not be the bar that decides D1.
3. The apply's real ms; `apply_log`'s per-piece guard/lock cost against the merge's (the prize could be smaller if per-piece bookkeeping dominates the 8-9 MB walk).
4. The existing flight-capture path's behaviour under the same workload (`VICTORY_FLIGHT_CAPTURE=1`, default off): it is the natural host for D1 and was never A/B'd in these runs.
5. Whether a finer hash piece was priced (P2-4).

## 5. Measurement ledger (quoted, 2026-12-01, all `sed`-stripped)

```
234708 (shop, 256, WC_NO_BACK=2, split+count), 21:54:41-42:
  frame 7.66-7.97 ms "copying back 1.0 MB"; card 7.49-7.78 (fetch 2.03-2.24 of 21.0-21.7 MB in 452-473 pieces);
  merges 12.7-14.8 ms on threads; count pass 5.65-6.27 ms; log 1.18-1.25 MB, 12.2-12.6 dwords/run, 0.0 % skip;
  counted 253 pieces of 456 merged; 170-176 hash passes / 352-360 pieces + 333-337 compare passes a frame.
232227 (same spot/spec, no instrumentation): 5.0-5.3 ms "copying back 1.0 MB" at 5508-5759 draws.
231521 (cullcount): 5.9 ms "copying back 0.7 MB" at 5392 draws.
160709 (shop, 32 lists, WC_NO_BACK=0): 9.3-9.5 ms / 8.2 MB at 5724-5935 draws.
161321 (heavy spot, same config): 10.7-10.9 ms / 9.0-9.4 MB at 5634-5942 draws.
spots: shop (-2029.14, -5326.99, 5.98), heavy (-2058.0, -5257.83, 5.99): 74.9 units apart.
```

## 6. Handback

- Verdict: **BUILD THE COUNT ONLY** — stage 1 only; stage 2 blocked by P0-1; stage 1 gated on the P1 text fixes (WIDE or fused log arm; bar re-registered on the landing wall; relay path first; the coverage control fixed).
- P0-1 with its sequence and its fix (reuse `host::flight`).
- Prize: **GUESS +1.5 to +4 ms** at the shop with a cheap card pass (fetch 2.0-2.2 MEASURED + merge wall 3.5-4.6 DERIVED, minus log fetch/apply and the card pass); **0 to +3 ms** if the card pass costs what the existing compare costs. Heavy: unmeasured, likely +15 % by the only analogue.
- Could not break: hash-only compare, H readability, WT-A1, B3/B4, the wide-merge narrowing, the fence order.
- Not checked: card cost, heavy, apply ms, flight-capture A/B, finer-hash pricing.