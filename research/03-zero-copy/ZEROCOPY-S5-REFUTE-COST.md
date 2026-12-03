# ZEROCOPY-S5-REFUTE-COST: independent refute of the S5 store form (cost, evidence, falsifiability)

MAX-agent, 2026-12-01. Refuter, not author. Read-only: no edit to code, no build, no cargo, no card test, no game, no push. This note and one WORKBOARD line are the only writes.

Read first, per the hook: PROJECT.md, CLAUDE.md, AGENTS.md, CONDUCTOR.md, MAX-MORNING.md top, WORKBOARD tail. Then, in full: `ZEROCOPY-XGDK-PATH.md` (§0, §2, §4, §5), `ZEROCOPY-W4A-S4.md`, `DARK-MAGIC-1.md`, `FLUXER-CORPUS-1.md`. Pulled in because they hold the numbers the design spends: `ZEROCOPY-NEXT.md` (the two COUNT RUNS), `ZEROCOPY-STATUS.md` §4-5, `ZEROCOPY-Z1-STORES.md` §1-2 + its pre-registered G3/G4 bars, `BACK-SPLIT-1.md`.

Sources, in the order the rules require:
- **graphify-code** (src-current graph): `merge_piece`, `piece_at`, `land_card`, `copy_back_with`, `put_changed`, `landing`/`landed_beside` — the landing path's callers and callees; then checked line by line in `build-w4a-s4`.
- **graphify-kit / kit**: not re-read. This lens takes the design's own contract map (LD-A13/A14/A16, WT-A1, GX-A12, CP-A25) as given; the contract and data-loss lens owns it. Said here so nobody thinks it was checked twice.
- **graphify-notes**: the zero-copy cluster; this is where the two COUNT RUNS and the 9d copy-back split were found, i.e. the answer the design calls "unknown".
- **CODE**: `build-w4a-s4/.../host/inplace_land/store.rs` (header + the `partial` shader rule, L190/286-288/474), `shadow.rs::merge_piece` (L1595-1614), `land.rs::piece_at` (L704-744).
- **Exa**: tried once over HTTP with the key (the MCP is down): "PCIe GPU store into host memory byte enables write mask granularity" — three generic PCIe/MMIO pages, nothing on whether a GPU's store into host memory is byte-masked. Every number in this note is our own measurement or our own count run, so Exa could not have moved the verdict; the one question it might answer (the same-byte race) is answered better by T1/T4 on the card.

Labels: **MEASURED** (our run/log), **CODE**, **DESIGN** (ours, no contract), **GUESS**, **DERIVED** (arithmetic on MEASURED).

---

## 0. Verdict

**DO NOT BUILD** the S5 store (S8/S9) as the copy-back lane. Not because it is unsafe — on this lens it is safe — but because **the prize it is bought with does not exist at the size claimed, and the design has already measured the number that kills it.**

Four sentences:
1. The claim spent in `DARK-MAGIC-1` §0 ("nothing beats W4A, 13-25 ms") is the **whole copy-back frame line**, not W4A's share of it. W4A's share is the pieces it can retire whole, and two of our own count runs measured that share: **57 of 885 pieces (6.4 %)** and **39.6 of 770 (5.1 %)**. The rest carry at least one partly changed dword, and `merge_piece` merges a **whole 64 KiB piece** (CODE), so they are still fetched and still merged.
2. S5 therefore removes **~5 % of the copy-back's pieces**, i.e. **GUESS 1-2.5 ms** of a MEASURED 20-27 ms at 256 lists with `unified_back 0` — against an added card compare (MEASURED 0.43-0.49 ms/frame), a store pass (~0.64 ms DESIGN/DERIVED), 118 MB/frame of extra card-to-card copies (MEASURED) and **469 MB of VRAM twins** (MEASURED) on a card already at 13.5-14.9 of 16 GB. Net: **0 to +1.5 ms, with a real chance of negative** once VRAM pressure is priced.
3. The design's own falsifier, `T5`, is the **wrong statistic** (dword share) and would read "78 % whole → big prize" while the claim is false. The right statistic is pieces with no partial dword, and it is already printed by the count level (`pieces with no partial dword {C} ({CMB} MB)`).
4. The lane the numbers actually point at — D1's card diff-log — has its **count already built and never run** (`BACK-SPLIT-1`, `VICTORY_BACK_SPLIT` / `VICTORY_BACK_LOG=count`, bars B1-B4 pre-registered). That run decides both lanes in one launch. Do it before writing another line of S5.

Changes that would make S5 buildable are in §5 (P0-1, P0-2). The design's store form and contract map stand; only the case for building it now falls.

---

## 1. What a piece actually costs today (the denominator)

| Part | Value | Label | Source |
|---|---|---|---|
| copy-back, frame line, 9d line, 256 lists | ~9 ms for 7.8-7.9 MB: **fetch 2.8, merge 4.9, guard opens 1.1** | MEASURED | ZEROCOPY-STATUS §4 (quoted in Z1-STORES L427) |
| copy-back, 256 lists, `unified_back 0`, count-run spots | **20-27 ms for 26-34 MB** | MEASURED | count run 2 (WORKBOARD 23:00) |
| copy-back, 32 lists | 17.0-17.8 ms for 38.8 MB | MEASURED | Z1-STORES L1169 |
| copy-back with today's release default `unified_back 1` | ~3.7 ms | MEASURED (board 16:05) | ZEROCOPY-STATUS §4 |
| fever 5090, cap 32: "fill/copy" span inside copy-back | 9-10 ms (under-others 2-3, planning 1.3, 0.10 all off) | MEASURED, **other card, other line** | WORKBOARD 11-29 02:20, line 836 |
| the same line: does fill/copy turn into frame? | **"The FRAME gain from fill/copy alone is not shown."** | MEASURED (absence) | same line |

Three things follow, and the design never says them:
- The `9-10 ms` the brief calls "the WALK" is **fever's fill/copy span**, on a 5090 at cap 32, whose own author says the frame gain was not shown. It is not our copy-back, and it is not a prize.
- Our copy-back is **fetch + merge**, and **merge is the larger half** (4.9 vs 2.8). Anything that removes only bytes that must still be merged removes only the fetch.
- At the release default (`unified_back 1`) the whole line is ~3.7 ms; the 13-25 ms figure only exists in the `unified_back 0` configuration that W4A is designed to make safe.

---

## 2. THE PRIZE: what the unit rule removes, measured

The rule (§4.1) is: a fully changed 4-byte unit stores on the card; an aligned changed 16-bit half stores; **anything else is "no card store; the whole dword stays changed and lands by the CPU (today's eager merge)"**.

What "today's eager merge" is, in code: `shadow::merge_piece` (CODE, L1595-1614) walks the **whole piece** byte by byte over three buffers and writes every byte that differs. `land::piece_at` (CODE, L704) hands it the fetched piece. **There is no per-dword subset merge**: a piece holding one held-back byte crosses PCIe and is byte-compared in full. Z1-STORES says the same in its own words ("A piece over its cap is fetched and merged on the CPU", L190) and STEP 7 of ZEROCOPY-NEXT ("a piece of an in-place range counts as flagged only if its result has `left` set").

So the prize metric is **the share of fetched pieces whose every changed dword is whole**, and we measured it twice:

| Run | Spot / config | Flagged pieces | **No partial dword** | Whole dwords |
|---|---|---|---|---|
| COUNT RUN 1 (215509, 87d4c457) | in world | 885 | **57 = 6.4 %** (3.66 MB) | 78 % |
| COUNT RUN 2 (225710, 07101235) | 256 lists, `unified_back 0` | 770 in scope of 4,347 declared | **39.6 = 5.1 %** | 66.9 % |

MEASURED, both. The design's `T5` says "a third of changed dwords are partly changed, but the byte pattern is unknown" — run 2 measured **33 %** (66.9 % whole); run 1 measured 22 %. **`T5` is not unknown; it is measured, and it is not the number that matters.** 78 % of *dwords* whole sounds like a large saving. 5 % of *pieces* clean is the saving, because the piece is the unit of the fetch and the merge.

Arithmetic (DERIVED, labelled honestly):
- **At 256 lists, `unified_back 0`**: 5.1 % of the pieces, ~2.5 MB of 26-34 MB, against a 20-27 ms copy-back → **1.0-2.6 ms**; by pieces 5.1 % × ~21 ms of fetch+merge → **~1.1 ms**. Take **GUESS 1-2.5 ms**.
- **At the 9d spot** (7.8 MB at 9 ms): 5-6 % of 7.7 ms of fetch+merge → **~0.4-0.5 ms**.
- The design's own pre-registered bar for exactly this, `Z1-STORES` **G4 = "eligible share of fetched pieces × (fetch + merge ms) ≥ 2 ms a frame, else stop Z1 stores"**, is **straddled** by that range. That is the point: it must be **printed and applied**, not assumed. `ZEROCOPY-XGDK-PATH.md` does not carry G4 at all; `T5` replaced a bar with a histogram.

Two ways the prize gets bigger, both outside the design under review:
- **The 2d merge (`partial` on)**: stores partly changed dwords too, so the piece is never "left". It is what would buy the whole fetch+merge for in-scope pieces (~47 % of flagged pieces → 3-8 ms by the same scaling). It is forbidden by the sign-off (LD-A16, 1.3-3.9 title bytes lost per million, MEASURED). The design is right to refuse it, and the refusal is what caps the prize at ~1-2 ms. **S5's safe form and S5's prize are in direct conflict**; the design should say that in one sentence.
- **A left-dword list applied by CPU byte stores** (Z1-STORES §2 (ii), Z2's lone-byte list): no piece fetch at all. Z1-STORES priced it itself: ~1,440-1,900 partial dwords a piece × 12 B ≈ 17-23 KB against a 64 KiB fetch, breakeven ~5,400 partial dwords a piece. That is **a different design** (it needs the pass to emit a list and the CPU to apply it, plus a cap and a fallback), and it converges on D1. It must not be smuggled into S9's "today's eager merge".

---

## 3. Does in-place store remove the WALK? No — it removes the fetch of 5 % of pieces

| Cost line | Today | With S5 (safe form) |
|---|---|---|
| fetch (PCIe) | 2.8 ms / 7.8 MB (MEASURED) | −5-6 % of pieces; −1.0-2.5 ms at 256 lists (GUESS) |
| 64 KiB compare + merge (the walk, 0.63 ms/MB) | 4.9 ms / 7.8 MB (MEASURED) | −same 5-6 % of pieces; unchanged for 94-95 % |
| guard opens | 1.1 ms | ~unchanged (only fully landed pieces skip the bookkeeping) |
| title-memory reads inside the merge | inside the 4.9 | unchanged for left pieces |
| **new**: card compare against the twin | 0 | **0.43-0.49 ms** pass (MEASURED) |
| **new**: store dispatches | 0 | **~0.64 ms** (DESIGN/DERIVED: 245k lines × 2.6 ns) |
| **new**: twin fill + follow the sends | 0 | **75 MB + 43 MB a frame** of card-to-card copies (MEASURED, count run 1); twins **469 MB VRAM**, parts 230 MB PC (MEASURED, count run 2) |

Two consequences the design's §4.4 does not state:
- **The comparison is paid twice for 94-95 % of the pieces**: once on the card against the twin (to decide whole/partial), once on the CPU inside the merge (because the piece is still fetched). That is a pure added cost, paid on the card, to save nothing on the CPU for those pieces.
- **The card-side "it is hidden" premise is not established at our spot.** DARK-MAGIC D5 says "card 34-56 % busy" with no source in that file; `HACKS1-REFUTE-REPLAN` measured "card about 79 % busy (about 27 of 34 ms)" in a different scene. At 79 %, ~7 ms of headroom; 1.1 ms of pass plus 118 MB/frame of copy traffic fits — but the design must measure busy at the judge spot rather than inherit a number.

So the answer to "is S5 even the right lane": **for copy-back cost, no.** D1 (card diff-log) pays the same card compare, writes no title byte (no LD-A14/A15/A16 duty, no WT-A1 question), needs **no VRAM twin** (H is the side we already have), and removes the fetch **and most of the compare** for *all* pieces, not 5 % of them.

---

## 4. D1's own risk, said plainly (so the comparison is honest)

D1 is not free either:
- Its log must carry the values: a changed-dword total of 3.89 M whole + 1.11 M partial (MEASURED count run 1, inflated by overlapping declared ranges) is ~20 MB of payload, which **exceeds D1's own 8 MB kill bar** (B3). If the de-duplicated figure is still >8 MB, D1 stops. Nobody knows: it is a histogram, and the histogram is built.
- D1 keeps the fence wait and still reads title memory at logged dwords (the T==H rule).
- Its compare shader reads **H**, which must be readable from the card at a sane rate; if H lives in PC memory the compare pulls 25 MB over PCIe. Not checked here.

The point is not "D1 wins"; it is that **D1's decisive count is already built and unrun, and S5's decisive number is already measured and adverse**. Running a built count beats building a store.

---

## 5. Findings

### P0-1. The prize claim is the copy-back line, and the measured share is 5 %
`DARK-MAGIC-1` §0 ("nothing here beats W4A, 13-25 ms"), quoted in the brief and in the design's surroundings. W4A removes the fetch+merge of the pieces it can retire whole; two count runs put that at 5.1-6.4 % of flagged pieces. `ZEROCOPY-NEXT` §7's own estimate already says it: "if at least half of the view pieces land whole, copy-back drops by ~2-4 ms … If half and lone dwords dominate, the drop is ~0." We are in the second branch, by measurement.
**Smallest fix:** in `ZEROCOPY-XGDK-PATH.md` §0, restate the prize as "the fetch+merge of the pieces with no partial dword: 5.1-6.4 % of flagged pieces (MEASURED), GUESS 1-2.5 ms at 256 lists"; carry `Z1-STORES`' **G4 ≥ 2 ms/frame** bar into §4.3 as S9's first go/no-go, with its stop line; and delete the 13-25 ms attribution from DARK-MAGIC §0 or qualify it as the whole line.

### P0-2. Added cost ≥ prize, and the VRAM cost is on a card with no room
MEASURED count runs: twins 469 MB of VRAM (182 refused over budget at 1024 MB), parts 230 MB of PC memory, refills 75 MB + followed sends 43 MB a frame; compare pass 0.43-0.49 ms; store ~0.64 ms. Our runs already sit at 13.5-14.9 of 16 GB and a sibling's ReBAR case stalled at 15.5 GB (board 21:23). Against a 1-2.5 ms saving.
**Smallest fix:** S9's preconditions get a memory gate ("twins + parts for the chosen scope at the judge list count, measured in the count run, with the refusal count 0") and the frame line prints VRAM headroom in the S9 phase. A negative net here is a stop, not a tuning problem.

### P1-1. `T5` cannot reject the design
It asks for "unit alignment per changed dword". At 78 % whole dwords it reads like a win while the true share of pieces is 5 %. A test that passes when the claim is false is not a test.
**Smallest fix:** replace `T5` with the count level's existing line — `pieces with no partial dword {C} ({CMB} MB)` against `pieces flagged` — at the judge spot, and pre-register "C/flagged < 0.15 → S9 needs the list design (Z2) or stops".

### P1-2. S9's witness does not print the prize, so the run cannot say "no"
§4.3 S9.6 counts credited dwords and `wrong 0`. Nothing checks the thing the lane is bought for: that the fetched MB dropped by the landed MB. `ZEROCOPY-NEXT` §5 had exactly that cross-check ("Expected: L × 64 KiB ≈ the drop in the fetch"); S5 dropped it.
**Smallest fix:** add to S9's verdict: the frame line's fetched MB in the S9 phase must fall by ≥ the landed MB **and** the fetch+merge ms must fall by ≥ 2 ms (G4); otherwise the run reports the lane dead even if the stores are clean.

### P1-3. "A 3-changed-byte dword must not store" is not observable at S9 as written
At S9 the fourth byte equals title memory (no title write), so storing it is invisible; the witness's `wrong` only catches a wrong offset. The observable form is S8.3's canary neighbour byte under a racing title store (MEASURED class: MAX-ZEROCOPY0, 16-bit, 9 runs, 0 neighbour bytes).
**Smallest fix:** S9.4 cites S8.3's race as the gate (a stored unit whose unchanged byte is a CPU-written sentinel must show the sentinel intact over ≥9 runs), and adds the WARP-level test that the planner never emits a 4-byte unit whose mask ≠ 0xFFFFFFFF.

### P1-4. `partial` is a parameter, not a level refusal
CODE (`store.rs` L190, L286-288, L474): `partial` is a plan constant; the shader holds back partly changed dwords only when it is 0. The design says "`partial` must be refused at any storing level" — a promise. The count/gates levels never pass it, so nothing today tests the refusal.
**Smallest fix:** refuse `partial` in the level gate itself (the same shape as `count`'s refusal of `1`: launch refuses, menu refuses, one line), with a test that a storing plan with `partial = true` cannot be recorded; and the card case above.

### P2 items
- **G3 is borderline.** The pass bar is "≤ 1.0 ms a frame"; compare 0.49 + store 0.64 = ~1.1 ms before extra dispatches. Count both, and measure rather than derive the store half.
- **The two count runs disagree** (78 % / 66.9 % whole; 6.4 % / 5.1 % clean pieces). Same order, so the conclusion survives; but the judge-spot number must be taken **at the judge spot** and at the judge list count.
- **Changed-dword totals are inflated** by overlapping declared ranges (R3 in `ZEROCOPY-NEXT`: "counts double"). Any log/payload sizing must be de-duplicated first; that is B3's job.
- **`T6` (blend rate)** is the right kind of falsifier; keep it. `T9` (window) is owned by the S4 review's P1-C; not touched here.
- **Attribution in `DARK-MAGIC-1` D1**: "the card's changed pages at 3.7-4.6 MB, so 4-6 MB of log" contradicts the count's changed-dword total (~20 MB, inflated). Fix the note or the number will be quoted.

---

## 6. What I could NOT break

- **The unit rule's safety.** Storing only units whose every byte the card changed writes no byte the card did not change; every racing title write is the signed same-byte race. I tried to construct a case where a fully changed 4-byte unit loses a title byte other than that race and found none. `partial` off is the right refusal, and the loss rate quoted for it (1.3-3.9 per million) is the reason.
- **WT-A1 untouched.** The waits are on free/decommit/protect/remap, kernel reads and the null-event gate; nothing is on a title store. The S4 code places the hook at the head of the call with a `mapping_held` escape (CODE, `own_hook.rs` step 6; tests `a_free_hook_never_waits_with_the_mapping_lock` and its bad variant). I could not break this from the cost side.
- **The contract map** (§1 of the design): I did not re-verify it; the contract lens owns it, and nothing in it changes my numbers.
- **The store pass's own cost on the card** at the measured pattern (one run per line 98.4 % of changed lines, ~245k lines, 2.6 ns/line) — I looked for a gap-pattern kill and the count says the gaps are ~18k dwords, not a pattern that hits the 330 ns/line cliff.

---

## 7. Honest prize comparison (S5 in-place vs D1 diff-log)

| Lane | What it removes | Basis (MEASURED parts) | **ms/frame** |
|---|---|---|---|
| **S5 in-place, safe form, as written** (§4.1, `partial` off) | fetch+merge of pieces with no partial dword: 5.1-6.4 % of flagged | count runs 1/2; copy-back 20-27 ms / 26-34 MB, 256 lists; 9d split 2.8 fetch + 4.9 merge / 7.8 MB; minus 0.43-0.49 compare, ~0.64 store, 118 MB/frame of twin traffic, 469 MB VRAM | **GUESS 1-2.5**, net **0 to +1.5** |
| S5 + left-dword list (Z2 / Z1-STORES §2(ii)) — **not the design under review** | fetch for all in-scope pieces, minus the list (~17-23 KB/piece) | partial dwords 1,440-1,900/piece; breakeven 5,400 | **GUESS 2-4** (needs its own refute) |
| **D1 card diff-log** | the 64 KiB fetch and most of the byte-compare, all pieces; keeps fence wait and T==H reads | fetch 2.8 of 7.8 MB at 256 lists; fetch 0.35-0.5 ms per 8-10 MB; log size **unverified** and may breach B3's 8 MB | **GUESS 2-6** (DARK-MAGIC's, not mine) |
| "W4A = 13-25 ms" (DARK-MAGIC §0) / "2-4 ms if half land whole" (ZEROCOPY-NEXT §7) | the whole copy-back line | the line, not a share; fever's frame gain from fill/copy never shown | **REFUTED** as a W4A prize; **not met** (5 %, not 50 %, of pieces land whole) |

The two lanes are not exclusive: D1 cheapens the fallback (the 94-95 % of pieces S5 cannot own). If D1's count passes its bars, it is the lane and S5 becomes a stretch/contract experiment, not a perf one.

---

## 8. Not checked (and what would change this)

1. **No split has been measured on the current line.** The 2.8/4.9 split is the 9d line at 256; `BACK-SPLIT-1` is built and unrun. A split showing merge ≫ fetch makes every lane smaller; one showing fetch ≫ merge makes D1 larger and S5 still ~5 %.
2. **The 20-27 ms at 256 lists is two runs at two spots.** One scene, one card (5080), one driver (616.56), `unified_back 0`.
3. **Card busy at the judge spot** is not measured (34-56 % claimed in DARK-MAGIC without a source; 79 % in another scene).
4. **The log's real size** (D1's B3) is not measured; changed-dword totals are inflated by overlapping ranges.
5. **Whether H is card-readable** for D1's compare.
6. **`T6`/`T9`** (blend rate, window) — the signed loss rate and the window bounds; not this lens.
7. Nothing was built, run, or launched. No code outside `build-w4a-s4` was read line by line.

**What I would do next (one action):** run the already-built `VICTORY_BACK_SPLIT=1` + `VICTORY_BACK_LOG=count` count at the shop front, 256 lists, `unified_back 0` — one launch, no picture change — and read B1-B4 and the fetch/merge split. That single run decides whether S5's 5 % is 1 ms or 2.5 ms **and** whether D1's log is under 8 MB. Until it prints, neither lane is entitled to a build.