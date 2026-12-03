# ZEROCOPY-GAP: landing lines with gaps, measured (2026-11-30, 22:45)

What was done: test-only store variants and two `#[ignore]` card tests in `host/inplace_land/gap.rs`, on branch `max/zerocopy-gate`, worktree `W\build-zerocopy-gate`, commit **7fa7a34c0** (parent c7594d131). No game run, no push, no post. Nothing outside `cfg(test)` code changed.

Labels: MEASURED = printed by these tests on this PC. GUESS = my reading or an estimate, not tested.

## 1. Bottom line

- MEASURED, **where the slow path starts: at 2 runs per line.** In one pass a line costs 2.6 ns with 1 run, 22-27 ns with 2 runs, 117 ns with 3, 188-190 ns with 4, and 338 ns with 8 (64 MiB).
- MEASURED: where the gap sits makes no difference. Runs one per 32-byte half, a gap across the half boundary, and a gap inside a half all cost 22.5-26.5 ns per line. Run length makes no difference either (4 runs of 4 B or of 8 B: 188 vs 190 ns).
- MEASURED, **the fix: one dispatch per run index.** Dispatch j stores only the j-th run of each line. The cost becomes one one-run pass per run:
  - 2 runs: **5.35 ms per 64 MiB (2.0x the one-run price)**, against 25.7 ms (9.5x) in one pass;
  - 8 runs: **21.5 ms (8.0x)**, against 354.5 ms (131x).
- MEASURED, **best variant: G2**, the split without a barrier between the store dispatches, then a UAV barrier and one count dispatch (twin and counts).
  - At 64 MiB it ties B1: 2 runs 5.56 ms (2.1x), 8 runs 20.4 ms (7.6x).
  - At small landings it wins clearly: 8 runs at 64 KiB take 0.052 ms (2.8x), against 0.137 ms with barriers (7.4x) and 0.298 ms in one pass (16.1x).
  - Race: 0 CPU stores undone and 0 owned dwords missing (2,000 landings, 447 million CPU stores).
- MEASURED: B1 (a UAV barrier between the dispatches), C1, C2 and D also raced 0 undone / 0 missing.
- MEASURED: F (gap fill by a title load) undid **16,120 CPU stores per million** (1.6 %).
- MEASURED: E (a copy per run) costs 0.25-0.4 µs of CPU recording per copy and is no faster on the card. It is hopeless.
- GUESS, why: the cost follows how many separate writes reach the same 64-byte line close together in time. Issue order inside one dispatch does not remove it (C1, G1, G1b, E). A dispatch boundary does, even with no barrier (G2).

## 2. Setup (MEASURED)

- Card: RTX 5080, driver 616.56, PCIe gen 5 x16 (nvidia-smi). CPU: AMD Ryzen 9 9950X3D. Windows 11 26200. C: had 169 GB free.
- Same harness as ZEROCOPY-GATE §2:
  - title memory is a SEC_COMMIT section, opened with `crate::inplace::open(From::Part(..))`, with a buffer placed over it;
  - one heap per 64 MiB; the card side, the twin and the results are in card memory;
  - the count's records are written by the CPU; FXC cs_5_1.
- Variants are made the way the gate's store variant is made: by text substitution of `COUNT_PASS`.
  - Each thread still compares its own dword and does the count's per-dword rule.
  - Each line's owned dwords (all four bytes changed) and their values go to group memory. The store is made after the group's barrier, so every thread knows its line's runs.
  - Deviation from the brief, cheaper but equivalent: the run index comes from group memory (a line is 16 threads of one group), not from each thread reading its line's 16 card/twin dwords.
  - A landing may take several dispatches. The twin and the class counts change in the last only, so every dispatch sees the same owned dwords.
  - Only the chosen mode's code goes into each source. A non-card test checks that every variant compiles and that only F loads from title memory.
- Bus rows (`card_gap_bus_store_variants_into_title_memory`):
  - 2 landings to warm up, then 20 measured;
  - GPU ms is the median by timestamps, from the first dispatch to the last (across lists for B2/B3);
  - title memory is cleared before each row;
  - after the row, every owned dword is checked to hold the last landing's value ("stored right"), and every other dword is checked to still hold 0 ("untouched"). **All 161 rows, over 4 invocations: true / true.**
- Race (`card_gap_race_of_the_variants`): the gate's TEST 1 logic, one run of 2,000 landings, race layout (1 MiB of a 2 MiB part, three CPU writer threads).
- Each cargo command ran under `play-coolfox\BUILD-HOLD`, labelled "zerocopy gap tests (build-zerocopy-gate): ...". The holds ran at 22:31-22:31, 22:32-22:33, 22:33-22:35 and 22:36-22:37, each deleted after.
- No victory process before or after any run: checked by the hold wrapper, and by `tasklist` inside each test.
- Raw output: `%USERPROFILE%\AppData\Local\Temp\claude\09d84db95e645f93\b1267631-3763-419f-9bce-5800fe627a14\scratchpad\` (`gap-a.log.out`, `gap-bg.log.out`, `gap-g2.out`, `gap-small.out`, `gap-race.log.out`).

## 3. The table (64 MiB of title memory unless said; MEASURED)

"x vs one run" = GPU ms / the gate's pass storing dword 0 of each line at the same size (64 MiB: 2.69 ms, 2.6 ns per line). "ns per line" = GPU ms / 1,048,576 lines. Patterns are the dwords of each 64-byte line that the pass owns. "Stored" = owned dwords right and other dwords untouched after the row.

| variant | pattern | GPU ms per 64 MiB | ns per line | x vs one run | stored | race (2,000 landings, race layout) |
|---|---|---|---|---|---|---|
| A one pass (gate store) | every dword (1 run, 64 B) | 1.56 | 1.5 | 0.6 | ok | - |
| A one pass | dword 0 (1 run, 4 B) | **2.69** | 2.6 | 1.0 | ok | gate TEST 1: 0 / 0 |
| A one pass | dwords 0-7 (1 run, 32 B) | 2.69 | 2.6 | 1.0 | ok | - |
| A one pass | 0, 8 (2 runs, one per 32 B half) | 27.77 | 26.5 | 10.3 | ok | - |
| A one pass | 0-3, 8-11 (2 runs, one per half) | 23.64 | 22.5 | 8.8 | ok | - |
| A one pass | 0-5, 10-15 (2 runs, gap across the halves) | 25.60 | 24.4 | 9.5 | ok | - |
| A one pass | 0, 4 (2 runs, gap inside a half) | 24.26 | 23.1 | 9.0 | ok | - |
| A one pass | 0-1, 3-15 (2 runs, one dword not owned) | **25.69** | 24.5 | 9.5 | ok | - |
| A one pass | 0, 4, 8 (3 runs) | 122.12 | 116.5 | 45.3 | ok | - |
| A one pass | 0, 4, 8, 12 (4 runs of 4 B) | 196.87 | 187.8 | 73.0 | ok | - |
| A one pass | 0-1, 4-5, 8-9, 12-13 (4 runs of 8 B) | 199.15 | 189.9 | 73.9 | ok | - |
| A one pass | every other dword (8 runs) | **354.51** | 338.1 | 131.5 | ok | - |
| A one pass | race layout (2 lines in 4 with 8 runs) | 178.00 | 169.8 | 66.0 | ok | (gate: 0 / 0, 2.8 ms a landing) |
| B1 split, dispatch per run + UAV barrier | 1 run (dword 0) | 2.70 | 2.6 | 1.0 | ok | - |
| B1 | 2 runs (0-1, 3-15) | **5.35** | 5.1 | **2.0** | ok | - |
| B1 | 2 runs (0-3, 8-11) | 5.53 | 5.3 | 2.1 | ok | - |
| B1 | 8 runs | **21.53** | 20.5 | **8.0** | ok | **0 undone / 0 missing** (506 M CPU stores; 0.321 ms a landing) |
| B2 split, ExecuteCommandLists per run | 1 / 2 (0-1, 3-15) / 2 (0-3, 8-11) / 8 runs | 2.68 / 5.39 / 5.38 / 21.55 | 2.6 / 5.1 / 5.1 / 20.6 | 1.0 / 2.0 / 2.0 / 8.0 | ok | not raced |
| B3 split, ExecuteCommandLists + fence signal per run | 1 / 2 / 2 / 8 runs | 3.05 / 5.75 / 5.98 / 22.08 | 2.9 / 5.5 / 5.7 / 21.1 | 1.1 / 2.1 / 2.2 / 8.2 | ok | not raced |
| **G2 split, no barrier between runs, then barrier + count dispatch** | 1 run | 3.04 | 2.9 | 1.1 | ok | - |
| G2 | 2 runs (0-1, 3-15) | **5.56** | 5.3 | 2.1 | ok | - |
| G2 | 2 runs (0-3, 8-11) | 5.54 | 5.3 | 2.1 | ok | - |
| G2 | 8 runs | **20.40** | 19.5 | **7.6** | ok | **0 undone / 0 missing** (447 M CPU stores; 0.220 ms a landing) |
| C1 thread per line, address order | 1 / 2 (0-1, 3-15) / 2 (0-3, 8-11) / 8 runs | 2.80 / 39.65 / 30.11 / 202.31 | 2.7 / 37.8 / 28.7 / 192.9 | 1.0 / 14.8 / 11.2 / 75.3 | ok | 0 / 0 (1.14 G CPU stores; 1.750 ms a landing) |
| C2 thread per 4 KiB page, address order (+ count dispatch) | 1 / 2 / 2 / 8 runs | 3.06 / 41.99 / 16.35 / 53.92 | 2.9 / 40.0 / 15.6 / 51.4 | 1.1 / 15.6 / 6.1 / 20.1 | ok | 0 / 0 (646 M; 0.642 ms a landing) |
| D 16 dispatches by dword column + UAV barrier | 1 / 2 / 2 / 8 runs | 7.96 / 42.32 / 26.41 / 23.96 | 7.6 / 40.4 / 25.2 / 22.9 | 3.0 / 15.8 / 9.8 / 8.9 | ok | 0 / 0 (588 M; 0.650 ms a landing) |
| F thread per line: title load, whole-line store (unsafe) | 1 / 2 / 2 / 8 runs | 15.73 / 15.41 / 16.34 / 15.33 | 15.0 / 14.7 / 15.6 / 14.6 | 5.9 / 5.7 / 6.1 / 5.7 | ok | **16,120 undone per million CPU stores**, 0 missing (0.226 ms a landing) |
| G1 one dispatch, runs in turn, device barrier + group sync | 1 / 2 / 2 / 8 runs | 2.68 / 31.45 / 31.01 / 125.31 | 2.6 / 30.0 / 29.6 / 119.5 | 1.0 / 11.7 / 11.5 / 46.7 | ok | not raced |
| G1b the same, no barrier | 1 / 2 / 2 / 8 runs | 2.70 / 33.05 / 31.96 / 309.71 | 2.6 / 31.5 / 30.5 / 295.4 | 1.0 / 12.3 / 11.9 / 115.3 | ok | not raced |
| E CopyBufferRegion per run (8 MiB measured, x8) | 1 run / 2 runs (0-1, 3-15) / 8 runs | 11.4 / 101.5 / 432.7 (8 MiB: 1.43 / 12.69 / 54.09) | 10.9 / 96.8 / 412.7 | 4.0 / 35.7 / 152.3 | ok | not raced |

In the "1 / 2 / 2 / 8 runs" rows, the two 2-run patterns are 0-1, 3-15 then 0-3, 8-11.

8 MiB agrees with 64 MiB within about 10 % for every variant (raw log).

### 3a. Small landings (MEASURED, GPU ms; one-run reference 0.018 ms at 64 KiB, 0.056 ms at 1 MiB)

| variant | 64 KiB: 2 runs (0-1, 3-15) | 64 KiB: 8 runs | 1 MiB: 2 runs | 1 MiB: 8 runs |
|---|---|---|---|---|
| A one pass | 0.038 (2.0x) | 0.298 (16.1x) | 0.333 (6.0x) | 5.402 (97.1x) |
| B1 split + UAV barrier | 0.036 (1.9x) | 0.137 (7.4x) | 0.114 (2.0x) | 0.464 (8.3x) |
| **G2 split, no barrier + count dispatch** | 0.037 (2.0x) | **0.052 (2.8x)** | 0.118 (2.1x) | **0.365 (6.6x)** |

At 64 KiB the one-run price is mostly the dispatch floor, so the ratios there are compressed. One pass at 64 KiB: 3 runs 7.1x, 4 runs 8.4-10.5x.

### 3b. E: copies per run (MEASURED)

| size | pattern | copies | GPU ms | CPU ms to record |
|---|---|---|---|---|
| 1 MiB | 1 run | 16,384 | 0.182 | 6.2 |
| 1 MiB | 2 runs | 32,768 | 0.381 | 12.5 |
| 1 MiB | 8 runs | 131,072 | 5.645 | 33.2 |
| 8 MiB | 1 run | 131,072 | 1.429 | 32.5 |
| 8 MiB | 2 runs | 262,144 | 12.686 | 65.4 |
| 8 MiB | 8 runs | 1,048,576 | 54.090 | 265.8 |

- MEASURED: each copy costs 0.25-0.4 µs of CPU to record and about 11 ns on the card with one run per line, 4x the compute store's 2.6 ns.
- MEASURED: copies of runs in the same line are as slow as a gapped one-pass store (8 runs: 345-413 ns per line).
- **Hopeless.**

### 3c. F: how much the gap fill undoes (MEASURED, one run of 2,000 landings)

- CPU stores into dwords beside the pass's: **3,173,951 undone of 135,168,000 (23,482 per million)**.
- Byte stores into dwords changed only in part: **3,962,767 of 147,193,856 (26,922 per million)**.
- Lines of their own (which F does not touch): 0.
- Owned dwords missing: 0.
- GUESS, load-to-store window: each "beside" dword was stored by the CPU about every 0.87 ms (32,768 dwords, 37.5 M stores/s). It was undone in 4.8 % of landings, so the window is about 0.048 × 0.87 ms ≈ **42 µs**. The byte stores give about 48 µs.
- So a line's store reaches host memory tens of µs after its load, about a fifth of the 0.23 ms pass. GUESS: the stores queue behind the pass's other writes to host memory.

## 4. What the numbers say (A-G)

- **A (MEASURED).**
  - The slow path starts at 2 runs per line (9x). It does not depend on 32-byte halves or on run length.
  - It grows steeply from there: 3 runs 45x, 4 runs 73x, 8 runs 131x.
  - A whole line is cheaper than any part-written line (1.5 vs 2.6 ns).
- **B (MEASURED).**
  - Splitting by run index brings every pattern to about runs × the one-run price, plus about 0.35 ms per extra dispatch per 64 MiB.
  - That overhead was MEASURED from D's 1-run row: (7.96 - 2.69) / 15 extra dispatches.
  - A separate ExecuteCommandLists per run (B2) adds nothing at 64 MiB; a fence signal per run (B3) adds 3-13 %.
  - So the UAV barrier is not what helps. The separation in time by a dispatch boundary is (G2: no barrier, same result).
- **C (MEASURED).** Issue order within a thread changes the cost, but not to the one-run price.
  - One thread per line in address order (C1): better than one pass for 8 runs (75x vs 131x), worse for 2 runs (11-15x vs 9-10x).
  - One thread per page (C2): 6-20x.
  - GUESS: in C1, a thread's consecutive dword stores to the same run are merged on the way (0-3, 8-11 costs about the same as one pass's 2 runs). Each run still leaves as a separate write close in time to the line's other runs.
- **D (MEASURED).** Columns cost one one-run pass per owned column, plus 16 dispatches always: 3.0x at 1 run, 15.8x for 15 owned dwords in 2 runs, 8.9x for 8 runs. This is worse than B for every pattern.
- **E (MEASURED).** Hopeless (3b).
- **F (MEASURED).**
  - 5.7-6.1x flat whatever the pattern; it is bound by the line loads.
  - It undoes 1.6 % of CPU stores in the race. Not allowed.
  - GUESS, from the per-run price: even if it were allowed, B and G2 would beat it for up to about 5 runs per line.
- **G1 / G1b (MEASURED).**
  - Runs in turn inside one dispatch: with a device-memory barrier and group sync, 11.5-11.7x (2 runs) and 47x (8 runs); without the barrier, 12x and 115x.
  - The barrier makes each run "performed" before the next; it helps 8 runs (47x vs 131x) but not 2 runs. The gap is the time between the writes, not their order.
- **G2 (MEASURED).** B1 without barriers between the store dispatches; a UAV barrier and a count dispatch close the landing.
  - Equal to B1 at 8 and 64 MiB; much better at small landings (3a).
  - Correct in the race and in every bus row.
  - The count dispatch is needed: without a barrier, the last store dispatch could change the twin under an earlier one still running (GUESS, not tested since that build would be unsafe).
- Not built, by reasoning (GUESS):
  - **vector stores (Store2/Store4)** cannot skip dwords, so a gapped line still leaves as one write per run. C1 and G1 show it is the number of close writes per line that costs, not the instruction count.
  - **a staging buffer on the card copied line-wise** writes whole lines. That is F's gap fill with a copy (it undoes CPU writes), and E shows copies are not faster.
  - **write order hints** have no D3D12 or HLSL 5.1 form.

## 5. Why (GUESS, with the MEASURED facts it rests on)

- MEASURED facts:
  - the cost tracks the number of runs per line and not their placement or length;
  - it stays when the runs are issued as separate instructions (C1, G1b) or as separate copies (E);
  - it goes away when the runs of a line are separated by a dispatch boundary, with or without a barrier (B1, B2, G2);
  - a CPU store beside a run is never undone (gate TEST 1 and every race here), so nothing reads and rewrites the line.
- GUESS:
  - A line with n runs leaves the card as n PCIe memory writes. A write can only leave out bytes at its first and last dword, so one write cannot skip a gap (PCIe TLP byte-enable rule, from Exa search results, untrusted).
  - The host's root complex merges a part-line write into the cache line one after another: each needs the line's ownership and a merge. A second part-line write to a line whose first is still in flight waits for it.
  - Writes to different lines are pipelined (2.6 ns each); writes to the same line close together are serialized (tens to hundreds of ns).
  - Which side serializes (the card's host interface or this CPU's root complex) was not separated. It would need another host or a bus analyzer.

## 6. Recommendation for the store pass (ranked)

1. **MEASURED best: split by run index, G2 form.**
   - With k = the most runs a line has, record k store dispatches back to back with no barrier. Dispatch j stores the j-th run of each line, and none of them touches the twin.
   - Then a UAV barrier and one dispatch that writes the twin and the counts.
   - Measured cost: about **2.6 ns per (line, run) + about 0.35 ms per extra dispatch per 64 MiB listed**:
     - 2 runs: 2.0-2.1x the one-run price at every size;
     - 8 runs: 2.8x (64 KiB) to 7.6x (64 MiB), against 16-131x in one pass.
   - Race-clean.
   - With k = 1, use the gate's one pass as it is (no extra dispatch; G2 at 1 run costs 1.1x at 64 MiB and 1.8x at 64 KiB).
2. **B1** (a UAV barrier between the store dispatches; the twin in the last) is equal at 8-64 MiB and race-clean. It is the simpler fallback, but costs about 2.6x G2 for many runs at 64 KiB.
3. GUESS, how to get k on the card (not built):
   - the count pass already sees each line's owned dwords, so it can also record the most runs per piece (a group max of the line masks' run counts, then an atomic max per candidate);
   - the host can record a fixed K store dispatches (say 2-4, about 0.35 ms per 64 MiB each when empty) and give dispatch j only the pieces whose max ≥ j+1, or send lines over K runs to the CPU path;
   - one count-mode game run would show the real distribution of runs per line.
4. Not recommended (MEASURED):
   - separate lists or fences per run (B2/B3: no gain);
   - a thread per line or per page (C: 6-75x);
   - column dispatches (D: 3-16x, and 3x even at 1 run);
   - runs in turn inside one dispatch (G1/G1b: 12-115x);
   - copies per run (E: CPU-bound, no faster on the card);
   - gap fill by title load (F: undoes 1.6 % of CPU stores).

## 7. What was not measured

- Only this card, driver 616.56 and this CPU (AMD Zen 5 host). If the serializing side is the host's root complex (§5 GUESS), another CPU may behave differently.
- Whether the card's host interface or the CPU's root complex serializes same-line writes (§5).
- How long two writes to the same line must be apart to be cheap. Known only: within one group, even with a device barrier, is too close (G1); a dispatch boundary is enough (G2).
- B2, B3, G1 and G1b were not raced. Each pass was raced once (2,000 landings, 1 run), not three times as TEST 1 was.
- Real landings: every row here uses one pattern for every line, and the share of 2-run, 3-run and 8-run lines in real landings is unknown (needs the count pass extended and a game run).
- Choosing k on the card and listing pieces per dispatch (§6.3) is not built. Every test here dispatched over all pieces.
- E at 64 MiB was not run; its 64 MiB numbers are 8 MiB x 8.
- F's load-to-store window is derived from the race counts (§3c), not timed.
- Vector stores, a line-wise staging copy and order hints were not built (§4, by reasoning).
- 16-bit stores, private (XMemVirtualAlloc) memory, title memory as many 2 MiB parts, and the real indirect path (records from the compaction) were not covered, as in the gate.
- CPU load from other agents during the runs was not checked. No game ran.

## 8. How to rerun

From `W\build-zerocopy-gate`, under BUILD-HOLD, with no game on the card:

```
cargo test -p victory-gpu --lib host::inplace_land::gap::card_gap_bus -- --ignored --nocapture --test-threads=1
cargo test -p victory-gpu --lib host::inplace_land::gap::card_gap_race -- --ignored --nocapture --test-threads=1
cargo test -p victory-gpu --lib host::inplace_land::gap::the_gap -- --nocapture --test-threads=1   (non-card: compiles, run counting)
```

- `VICTORY_GAP_ONLY=one,split,split_lists,split_fenced,line,page,columns,copy,fill,runloop,runloop_free,split_free` picks the bus rows.
  - With every row, the bus test takes about 2.5 min.
  - With `one` only it takes 40 s; with `split_free` only, 4 s.
- `VICTORY_GAP_SIZES=64,1024` (KiB) sets the sizes of the A-G rows.
- `VICTORY_GAP_RACE=split,split_free,line,page,columns,fill` (the default) picks the raced ways. `VICTORY_GATE_LANDINGS` sets the landings (default 2,000). The race takes about 25 s.

## PARTS AND MIX (2026-11-30, 23:20)

What was done: a test-only module `host/inplace_land/mix.rs`, plus four helpers in `gate.rs` made `pub(super)` and one `#[cfg(test)] mod mix;` line. Commit **85cd997bc** on `max/zerocopy-gate` (parent 7fa7a34c0), worktree `W\build-zerocopy-gate`. No game run, no push. Nothing outside `cfg(test)` code changed.

Why: an independent check found that the G2 numbers above were not shown for the real pass. The rig had all 64 MiB behind one buffer, one root UAV and one ExecuteIndirect with records built by the CPU. This section measures G2 as the real pass would bind title memory, on sparse landings with mixed lines, with records built on the card, and in the race.

Labels: MEASURED = printed by these tests on this PC. DESIGN = a proposal, not built. GUESS = my reading or an estimate, not tested.

### P1. Bottom line

- MEASURED, **G2 holds for the real shape.** Title memory was cut into 32 or 256 separate 2 MiB parts, each its own heap opened in place with its own placed buffer. Bound through a slot table (b) or by address in the record (c), G2 costs what it costs on one 64 MiB heap:
  - 2 runs: 5.47-5.55 ms per 64 MiB, against 5.56-6.04 on one heap;
  - 8 runs: 20.1-21.7 ms, against 20.2-21.7.
- MEASURED, **the winner is (b), the design's slot table; (c) ties.**
  - (a), a root UAV rebound per part with one ExecuteIndirect per part, is no faster on the card.
  - (a) costs 0.4-1 µs of CPU to record each call: 0.88 ms per landing at 256 parts and 8 runs.
  - With 2,001 calls (256 parts, 8 runs), (a) also adds 2.0-2.1 ms on the card.
  - (a) cannot take its count from the compaction's one count buffer.
- MEASURED, **mixed lines** (1 piece in 8 changed: 8 MiB listed of 64 MiB; lines with 1/2/3/8 runs in the shares 70/20/8/2 %):
  - one pass: 3.2-3.5 ms;
  - G2 with k = 8: **0.61-0.65 ms** (5x faster), nothing left unstored;
  - fixed K = 2: 0.52 ms, but it leaves **4.6-5.2 % of owned dwords** unstored. With the mix drawn per line, that is in **every listed piece** (128 of 128).
- MEASURED: lists per dispatch (dispatch j takes only the pieces that have a line of more than j runs) gain nothing when the mix is per line. Every piece then has an 8-run line. They gain 14 % (0.55 against 0.64 ms) when all lines of a piece are alike.
- MEASURED: **records built on the card** (the real clear and compaction, with a count buffer, replayed for all k+1 dispatches) cost the same as records built by the CPU. Record order makes no difference either: sorted, shuffled and the compaction's order.
- MEASURED, **race: clean.** (b) over 8 parts, lines of 2, 3 and 8 runs, 3 runs of 5,000 landings each: 0 CPU stores undone, 0 owned dwords missing and 0 dwords left unstored in all 9 runs (10.3 billion CPU stores).
- MEASURED, **time between the store dispatches does not matter.** A dispatch boundary is all G2 needs.
- DESIGN, **store rule:** always record 8 store dispatches, because a 16-dword line has at most 8 runs. No whole dword ever goes to a fallback. The dispatches past the landing's most runs are dropped through counts written on the card (§P9).

### P2. Setup (MEASURED)

- Card RTX 5080, driver 616.56, PCIe gen 5 x16. CPU AMD Ryzen 9 9950X3D. C: had 156 GB free.
- Title memory: one SEC_COMMIT section per configuration, with the title's view (the CPU's stores and every check) and our whole view.
  - Each part is opened with `crate::inplace::open(From::Part(our view + offset, part))`, and a buffer is placed over it with `crate::inplace::place`, as `parts.rs` does.
  - Configurations:
    - 1 × 64 MiB: the old rig's shape;
    - 32 × 2 MiB: the 1024 card pieces in order;
    - 256 × 2 MiB: 512 MiB of title memory; the 1024 card pieces land at 1024 distinct places of the 8192, scattered with a fixed seed.
- Bindings:
  - (a) Root UAV per part. The part's placed buffer is bound as the root UAV, and one ExecuteIndirect runs per part per store dispatch over that part's records. The closing dispatch stores nothing, so it runs as one call.
  - (b) Slot table. A shader-visible heap of 2048 raw UAVs (the design's slot cap; unused slots are null), declared as `UAV(u0, space1)` × 2048. The record's 4th constant (unused in the count) is `slot << 21 | byte in the part`.
    - Deviation: FXC refuses an unbounded table by default, so the table is bounded at 2048.
  - (c) Address in the record. The record carries the part's address plus the piece's byte as a root UAV argument: 56-byte records, no descriptor heap.
- The store is G2 as in §3, made by text substitution of `COUNT_PASS`, as in `gap.rs`.
  - Store dispatch j stores run j of each line, with no barrier between store dispatches.
  - After a UAV barrier, the last dispatch writes the twin and the counts. It also adds the owned dwords of runs ≥ K that were not stored ("left", for a fallback) to a word per candidate, placed after the real totals.
  - Nothing loads from title memory: checked by the non-card test.
- Card side, twin, results and per-dword change masks are in card memory. The fill builds each landing from the masks.
- Records:
  - CPU-built: the count's 48-byte format (56 for c) at `RECORDS_AT`, as in the real arena. Order is by title address, or shuffled with a fixed seed.
  - Card-built: the real `PLAN_PASSES` clear and compaction with one change: the record's 4th constant comes from the candidate's unused dword. One candidate per card piece, one entry each, `differs` = 1 for changed pieces.
    - Deviation: `differs` is written by the CPU in the PC's memory; in the real pass the compare writes it.
    - ExecuteIndirect runs with the count buffer; MaxCommandCount = candidates. The clear and the compaction are inside the timed span.
- Timing:
  - 2 landings to warm up, then 20;
  - GPU ms: timestamps from before the first dispatch (before the clear when card-built) to after the last, median;
  - submit-to-fence: the fence watched in a spin, median;
  - CPU record ms: recording the landing's list, median.
- Checks on every row:
  - title memory is cleared before the row;
  - after it, every owned dword of a stored run holds the last landing's value;
  - every other dword of the whole section still holds 0, including the owned dwords of runs left unstored;
  - the pass's whole / half / lone / left counts and pieces left equal the layout's.
  - **All 121 rows over 5 invocations: true / true / true.**
- BUILD-HOLD: each cargo command ran under `play-coolfox\BUILD-HOLD`, labelled "zerocopy parts/mix tests (build-zerocopy-gate): ...", and the hold was deleted after.
  - Card holds: 23:09:31-23:09:56, 23:11:07-23:11:21, 23:12:07-23:13:28, 23:13:42-23:14:15 and 23:15:25-23:15:41.
  - Every card test had 0 victory processes before and after, by the wrapper and by `tasklist` inside each test.
  - A game ran during the builds and the non-card tests, which do not use the card. The card wrapper waited for it to end before taking the first card hold, and a game started again only after the last card run.
- Raw output in the scratchpad (`%USERPROFILE%\AppData\Local\Temp\claude\09d84db95e645f93\b1267631-3763-419f-9bce-5800fe627a14\scratchpad\`):
  - `mix-parts.log.out`, `mix-bus.log.out`, `mix-race.log.out`;
  - `mix-second.log.out` (both bus tests again);
  - `mix-gap.log.out` (row 5 with the 64 MiB unrelated dispatch).

### P3. Row 1, PARTS: 64 MiB of title memory, all 1024 pieces changed (MEASURED)

GPU ms, median of 20, first / second invocation. Patterns: 1 run = dword 0 of each line; 2 runs = dwords 0-1, 3-15; 8 runs = every other dword.

| title memory | binding | ExecuteIndirect calls a landing (one pass / G2 2 runs / G2 8 runs) | one pass, 1 run | G2, 1 run | G2, 2 runs | G2, 8 runs | submit to fence, G2 8 runs | CPU record ms, G2 8 runs |
|---|---|---|---|---|---|---|---|---|
| 1 × 64 MiB (old rig) | root UAV | 1 / 3 / 9 | 2.660 / 2.661 | 3.020 / 3.051 | 5.559 / 6.038 | 20.187 / 21.679 | 20.302 / 21.766 | 0.031 / 0.033 |
| 32 × 2 MiB | (a) root UAV per part | 32 / 65 / 257 | 2.506 / 2.775 | 2.895 / 2.918 | 5.389 / 5.376 | 20.450 / 20.192 | 20.658 / 20.394 | 0.273 / 0.162 |
| 32 × 2 MiB | **(b) slot table** | 1 / 3 / 9 | 2.678 / 2.685 | 3.047 / 3.013 | **5.522 / 5.548** | **21.641 / 20.189** | 21.724 / 20.286 | 0.032 / 0.026 |
| 32 × 2 MiB | (c) address in record | 1 / 3 / 9 | 2.665 / 2.642 | 3.063 / 3.028 | 5.505 / 5.527 | 21.710 / 20.139 | 21.811 / 20.224 | 0.046 / 0.025 |
| 256 × 2 MiB, scattered | (a) root UAV per part | 250 / 501 / 2001 | 2.612 / 2.597 | 2.928 / 2.972 | 5.612 / 5.591 | **22.260 / 22.171** | 22.813 / 22.739 | **0.884 / 0.877** |
| 256 × 2 MiB, scattered | **(b) slot table** | 1 / 3 / 9 | 3.016 / 2.674 | 3.012 / 3.004 | **5.493 / 5.472** | **20.115 / 20.135** | 20.219 / 20.221 | 0.028 / 0.027 |
| 256 × 2 MiB, scattered | (c) address in record | 1 / 3 / 9 | 2.665 / 2.662 | 2.999 / 2.972 | 5.472 / 5.467 | 20.412 / 20.112 | 20.515 / 20.271 | 0.037 / 0.025 |

- Submit-to-fence is the GPU time plus 0.06-0.12 ms in every row, except (a) at 256 parts: plus 0.18-0.20 ms with 2 runs and 0.55-0.57 ms with 8 runs.
- MEASURED: the same configuration varies by 5-8 % between rows and invocations (one heap, 2 runs: 5.56 against 6.04; (b) at 256 parts, one pass: 3.02 with a 2.63-3.44 spread, against 2.67). Differences smaller than that are not resolved.
- MEASURED, per (line, run) stored: 2.6 ns with 2 runs (5.47 ms / 2.1 M) and 2.4 ns with 8 runs (20.1 ms / 8.4 M), with 1, 32 or 256 parts.
- MEASURED, (a)'s extra cost:
  - on the card, it shows only with many calls: +2.0-2.1 ms at 2,001 calls (about 1 µs a call), +0.1 ms at 501 calls, nothing at 250;
  - on the CPU: 0.4-1 µs a call to record. Our crate is a debug build here; GUESS: the driver calls dominate.

### P4. Row 2, SPARSE AND MIXED: 32 × 2 MiB, binding (b) (MEASURED)

The layouts (fixed seeds; 128 of 1024 pieces changed, so 8 MiB listed; the other 896 pieces are unchanged and not listed, as the compaction would leave them out):

- **By line**: each line draws its runs. 131,072 lines: 1 run 69.93 %, 2 runs 20.10 %, 3 runs 7.98 %, 8 runs 1.99 %.
  - 841,558 owned dwords; 196,597 line-runs (1.500 a line).
  - Pieces with a line of more than j runs, for j = 0..7: 128 for every j.
  - K=2 leaves 43,893 owned dwords (5.22 %) in 128 pieces; K=3 leaves 13,833 (1.64 %) in 128 pieces.
- **By piece**: each piece draws once, and all its lines have that many runs, placed at random. Lines: 67.97 / 21.88 / 9.38 / 0.78 %.
  - 843,174 owned dwords; 191,488 line-runs.
  - Pieces with a line of more than j runs: 128, 41, 13, 1, 1, 1, 1, 1.
  - K=2 leaves 38,386 owned dwords (4.55 %) in 13 pieces; K=3 leaves 5,424 (0.64 %) in 1 piece.

GPU ms and submit-to-fence ms, first / second invocation:

| layout | way | dispatches | GPU ms | submit to fence ms | owned dwords left unstored a landing (pieces) |
|---|---|---|---|---|---|
| by line | one pass | 1 | 3.529 / 3.234 | 3.617 / 3.310 | 0 |
| by line | **G2 k=8** | 9 | **0.645 / 0.614** | 0.722 / 0.676 | 0 |
| by line | G2 k=8, a count per dispatch (records sorted by most runs) | 9 | 0.635 / 0.632 | 0.720 / 0.688 | 0 |
| by line | G2 fixed K=2 | 3 | 0.516 / 0.517 | 0.585 / 0.578 | **43,893 (128 of 128)** |
| by line | G2 fixed K=3 | 4 | 0.549 / 0.548 | 0.618 / 0.616 | 13,833 (128 of 128) |
| by piece | one pass | 1 | 3.271 / 3.297 | 3.388 / 3.599 | 0 |
| by piece | G2 k=8 | 9 | 0.634 / 0.640 | 0.701 / 0.703 | 0 |
| by piece | **G2 k=8, a count per dispatch** | 9 | **0.546 / 0.548** | 0.617 / 0.605 | 0 |
| by piece | G2 fixed K=2 | 3 | 0.521 / 0.529 | 0.575 / 0.607 | 38,386 (13) |
| by piece | G2 fixed K=3 | 4 | 0.543 / 0.550 | 0.597 / 0.600 | 5,424 (1) |

- The reference, one pass with 1 run over all 64 MiB with (b), took 3.062 / 2.667 ms (the first was noisy: 2.69-3.28).
- The counts of unstored dwords are what the pass itself counted, and they equal the layout's exactly in every row.
- MEASURED: on mixed lines the one pass costs 25-27 ns per listed line. G2 k=8 costs 3.1-3.3 ns per line-run, including every dispatch.
- MEASURED: a count per dispatch only helps when multi-run lines cluster in a few pieces. Drawn per line, every piece has an 8-run line (P(no 8-run line in 1024 lines) ≈ 0.98^1024 ≈ 10⁻⁹).
- DESIGN, what the card-built count per dispatch needs: the store dispatches come first, but the lists must be known before store dispatch 1.
  1. Store dispatch 0 (which covers every listed piece) also finds each piece's most runs: a group max, then `InterlockedMax` into the candidate's word. It already holds every line's owned mask in group memory.
  2. A UAV barrier, then a small bucket pass: a histogram of most runs, a prefix (one thread), and a scatter of the records in order of most runs, descending. It writes count_j = pieces with most > j into 7 count words.
  3. Store dispatches 1-7 each run one ExecuteIndirect from the reordered records, with count_j.
  - The simpler variant keeps only the landing's maximum: count_j = all listed pieces if the landing's most > j, else 0. It is one `InterlockedMax` and a one-thread pass, and it drops whole empty dispatches but no pieces.
  - Cost: a barrier after store dispatch 0 (MEASURED in §P7: +0.02 ms at 1 MiB, +0.15-0.2 ms at 64 MiB) and two or three tiny dispatches (GUESS: µs).

### P5. Row 3, CARD-BUILT RECORDS: 32 × 2 MiB, binding (b), G2 with k = the layout's most runs (MEASURED)

GPU ms, first / second invocation:

| layout | k | CPU-built, by title address | CPU-built, shuffled | card-built (real clear + compaction, count buffer) | what the compaction wrote |
|---|---|---|---|---|---|
| 2 runs (0-1, 3-15), 1024 pieces | 2 | 5.950 / 5.595 | 5.487 / 5.480 | 5.538 / 5.619 | 1024 records = the listed pieces; 1010 / 1010 of 1023 neighbours ascending |
| 8 runs, 1024 pieces | 8 | 22.522 / 20.384 | 20.631 / 20.098 | 20.317 / 20.334 | 1024 = listed; 1010 / 1007 of 1023 ascending |
| mixed by line, 128 pieces | 8 | 0.631 / 0.625 | 0.627 / 0.629 | 0.636 / 0.625 | 128 = listed; 114 / 117 of 127 ascending |

- Submit-to-fence is GPU + 0.06-0.13 ms in every row.
- MEASURED: the clear and compaction (2 more dispatches, 2 barriers, inside the timed span) and replaying the card-written records with a count buffer cost nothing separable from noise: at most about 0.01 ms on 0.63 ms.
- MEASURED: record order does not matter, whether by address, shuffled, or the compaction's own order (mostly ascending).

### P6. Row 4, RACE: binding (b), G2 with k = the layout's runs (MEASURED)

- Harness: the gate's race logic (TEST 1), re-made in `mix.rs` so it can take parts and layouts; it uses the gate's own CPU writers.
- Title memory: 16 pieces (1 MiB) scattered over 8 parts of 2 MiB of a 16 MiB committed section, each part its own heap and placed buffer on our view. The CPU stores through the title's view.
- Per 64 dwords:
  - lines 0 and 1 are mixed: 2 or 3 runs of the pass's dwords, with a CPU dword and a dword changed in part in the gaps. 8 runs is the gate's race layout itself;
  - line 2 is all the pass's;
  - line 3 is all the CPU's.
- Three CPU threads store all the while:
  - plain 32-bit stores into the dwords beside the pass's;
  - plain 32-bit stores into the CPU's own lines;
  - 8-bit stores into the bytes of the dwords changed in part.

| layout | run | dispatches | landings | CPU stores (beside + own lines + partial bytes) | undone | owned dwords missing | left unstored | counted whole / half / lone = expected | wall s | pass GPU ms a landing |
|---|---|---|---|---|---|---|---|---|---|---|
| 2-run lines | 1 / 2 / 3 | 3 | 5,000 each | 1,166,401,536 / 1,201,979,392 / 1,040,318,464 | **0 / 0 / 0** | **0 / 0 / 0** | 0 / 0 / 0 | 901,120,000 / 20,480,000 / 20,480,000, yes | 8.9 / 9.9 / 9.1 | 0.095 / 0.094 / 0.089 |
| 3-run lines | 1 / 2 / 3 | 4 | 5,000 each | 1,461,788,672 / 1,265,295,360 / 1,377,124,352 | **0 / 0 / 0** | **0 / 0 / 0** | 0 / 0 / 0 | 901,120,000 / 20,480,000 / 20,480,000, yes | 11.0 / 8.5 / 8.6 | 0.116 / 0.116 / 0.114 |
| 8-run lines | 1 / 2 / 3 | 9 | 5,000 each | 938,082,304 / 917,569,536 / 946,143,232 | **0 / 0 / 0** | **0 / 0 / 0** | 0 / 0 / 0 | 655,360,000 / 81,920,000 / 81,920,000, yes | 8.1 / 7.9 / 8.0 | 0.222 / 0.221 / 0.221 |

- In all: 45,000 landings and 10,314,702,848 CPU stores; 0 undone, 0 missing, 0 left.
- The contract point holds: the pass stores only dwords it owns (all four bytes changed). It never stores a dword the title's CPU also writes, and never a dword changed only in part.
- MEASURED: the pass ran for only 5-14 % of the wall time, against 64-68 % in gate TEST 1, because the per-landing CPU check (debug build) dominates.
- GUESS: so fewer CPU stores landed while the card was storing, still on the order of 50-130 M per run.

### P7. Row 5, does time between the store dispatches matter? 32 × 2 MiB, (b), G2 with 2 runs (MEASURED)

GPU ms. The three values are the first, second and third invocation.

| size | nothing between | UAV barrier | an unrelated dispatch, no barrier | the unrelated dispatch between two UAV barriers |
|---|---|---|---|---|
| 64 MiB | 6.124 / 5.524 / 5.599 | 6.306 / 5.743 / 5.764 | 5.706 / 5.687 / 5.669 | 6.250 / 5.883 / 5.833 |
| 1 MiB | 0.123 / 0.123 / 0.124 | 0.144 / 0.142 / 0.143 | 0.125 / 0.124 / **0.273** | 0.143 / 0.142 / **0.307** |

- The unrelated dispatch is a fill of card memory, landing-sized in the first two invocations and 64 MiB at every size in the third.
- Timed alone, it takes 0.25-0.27 ms at 64 MiB and 0.003 ms at 1 MiB.
- So only the third invocation puts real time between the store dispatches at 1 MiB.

**MEASURED, in one line: time between the store dispatches does not matter.** A dispatch boundary is enough. 0.27 ms of other work between them never lowers the stores' cost; at 1 MiB the stores run under it (0.273 ms, against 0.27 for the work alone). A UAV barrier only adds its drain: 0.02 ms at 1 MiB, 0.15-0.2 ms at 64 MiB.

### P8. Cost model, updated (MEASURED inputs; the fit is GUESS)

- **Per line-run stored: about 2.3-2.5 ns once the closing dispatch is taken out** ((5.47 - 0.35) ms / 2.1 M for 2 runs; 8 runs 2.3-2.5 ns). This holds with 1, 32 or 256 parts, bindings (a), (b) and (c), and any record order. The one-run price, everything included, is 2.4-2.9 ns per line at 64 MiB over 14 rows.
- **Per store dispatch after the first: about 0.05-0.1 µs per listed piece** when it stores few runs, so about 0.05-0.1 ms per 64 MiB listed.
  - From the mix: K=3 to k=8 adds 0.066-0.097 ms. Of that, 13,045 more line-runs explain 0.034 ms; the rest is 5 dispatches × 128 pieces.
  - The pieces dropped by counts per dispatch (by piece) give the same figure.
- **The closing dispatch** (UAV barrier, twin and counts): 0.33-0.39 ms per 64 MiB listed (G2 at 1 run minus the one pass), about 0.35 µs a piece.
- **Per part: 0** with (b) or (c), from 1 to 256 parts. With (a):
  - CPU: 0.4-1 µs a call, and calls = parts holding records × store dispatches;
  - card: about 1 µs a call at 2,001 calls, not seen at 501 or fewer.
- **Per landing:** the compaction (clear + compact) is not separable from noise (< 0.01 ms). A barrier between store dispatches costs 0.02 ms (1 MiB) to 0.2 ms (64 MiB); G2 needs none there.
- **Formula: T ≈ 2.5 ns × line-runs + 0.35 µs × listed pieces + 0.075 µs × (sum over store dispatches 1..k-1 of the pieces each takes).**
  - Mix by line, k=8: 0.49 + 0.045 + 0.067 = 0.60 ms; measured 0.61-0.65.
  - Mix by line, K=2: 0.43 + 0.045 + 0.010 = 0.48 ms; measured 0.52.
  - Mix by piece, counts per dispatch: 0.48 + 0.045 + 0.004 = 0.53 ms; measured 0.55.
  - One pass, for comparison, from §3's per-line prices (2.6 / 24 / 117 / 338 ns for 1 / 2 / 3 / 8 runs): 2.98 ms for the by-line mix; measured 3.2-3.5.

### P9. Recommended store rule for the real pass (DESIGN, from the MEASURED rows)

1. **Binding:** (b), the design's slot table: one raw UAV per part in a shader-visible heap (the 2048-slot cap; the shader declares the bound). The record's 4th constant is `slot << 21 | byte in the part`, and the compaction copies it from the candidate. One ExecuteIndirect per dispatch with the compaction's count buffer. Not (a): §P3.
2. **Split:** G2. Store dispatch j stores the j-th run of each line, with no barrier between the store dispatches and no title load. Then one UAV barrier and the closing dispatch, which writes the twin, counts and adds "left".
3. **How k is chosen: always 8 store dispatches.** A 16-dword line has at most 8 runs, so every owned dword is stored and none is left. The 8 dispatches are dropped down to what the landing needs by counts on the card:
   - first build: the landing's maximum (one `InterlockedMax` in store dispatch 0, a one-thread pass, a barrier after store dispatch 0), so dispatches past the landing's most runs get count 0;
   - then, if count-mode data show multi-run lines clustered in a few pieces, a per-piece count per dispatch (§P4 DESIGN). That saved 14 % on the by-piece mix and nothing on the by-line mix.
   - GUESS: without any counts, 8 dispatches over every listed piece add about 0.35-0.7 ms per 64 MiB to a landing whose lines all have 1 run (7 × 0.05-0.1 ms). That case was not run.
4. **What goes to a fallback:** no whole dword.
   - Dwords changed in part (half / lone) stay with the CPU merge, as designed.
   - A fixed K < 8 is not recommended. It saves 0.03-0.13 ms per 8 MiB listed but leaves 0.6-5.2 % of owned dwords. With lines mixed per line, that is every listed piece (128 of 128), and each such piece would need the CPU path (fetch + merge).
   - The pass's "left" count is exact (§P4) and stays as a check: it must read 0 with k = 8.
5. Record order does not matter, and the compaction's records are good as they are.
6. GUESS: the 1-run case loses about 0.35 ms per 64 MiB against the one pass, through the closing dispatch. Keep the gate's one pass only if the landing is known to hold no line with 2 or more runs. With the count from the first build, that is known only after store dispatch 0, so in practice it is always G2.

### P10. What is still not measured

- The counts per dispatch built on the card (the landing's maximum, or per piece), and the cost of an ExecuteIndirect whose count is 0.
- G2 with k = 8 on a landing whose lines all have 1 run (§P9.3 is estimated from the model).
- The real share of 1/2/3/8-run lines and how they cluster in pieces. The mixes here are made up with fixed seeds. This needs the count pass to record runs per line, and a count-mode game run.
- 2048 parts (the cap); 256 was the most here. Also untested:
  - 64 KiB page parts (a refused 2 MiB part), and a mix of both;
  - heaps over private (XMemVirtualAlloc) memory.
- (a) and (c) were not raced; only (b) was.
- The race's pass ran for 5-14 % of the wall time, not the gate's 64-68 %.
- The real compaction's inputs were simplified:
  - one entry per candidate;
  - `differs` written by the CPU;
  - its deduplication across several ranges per piece was not exercised.
- CPU record times are from a debug build of our crate.
- Not checked: other agents' CPU load. Only one card, driver and CPU were used.
- The row-to-row spread is 5-8 %, so smaller differences are not resolved.
- Exa was not needed. The kit was not read beyond the one contract point (a store writes only owned dwords), which the race checks.

### P11. How to rerun

From `W\build-zerocopy-gate`, under BUILD-HOLD, with no game on the card:

```
cargo test -p victory-gpu --lib host::inplace_land::mix::card_parts_bus -- --ignored --nocapture --test-threads=1    (row 1, about 25 s)
cargo test -p victory-gpu --lib host::inplace_land::mix::card_mix_bus -- --ignored --nocapture --test-threads=1      (rows 2, 3, 5, about 15 s)
cargo test -p victory-gpu --lib host::inplace_land::mix::card_parts_race -- --ignored --nocapture --test-threads=1   (row 4, about 80 s)
cargo test -p victory-gpu --lib host::inplace_land::mix::the_parts -- --nocapture --test-threads=1                   (non-card: compiles, mix shares, race layouts)
```

- `VICTORY_MIX_BINDS=root,table,record` sets the bindings of row 1 (all by default). `VICTORY_MIX_WIDE=0` leaves out the 256 parts.
- `VICTORY_MIX_BIND=table` sets the one binding of the mix bus and the race (`table` by default).
- `VICTORY_MIX_ONLY=mix,card,gap` sets the parts of the mix bus (all by default; card-built rows need `table`).
- `VICTORY_GATE_LANDINGS` sets the landings of each race run (5,000 by default; 3 runs per layout).
