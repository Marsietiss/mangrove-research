# ZEROCOPY-GATE: the storing step's card gate, measured (2026-11-30, 22:10)

What was done: two `#[ignore]` card tests and a test-only store variant of the count pass, on branch `max/zerocopy-gate` (from `max/zerocopy-z1`), worktree `W\build-zerocopy-gate`, commit **c7594d131**. No game run, no push, no post. Nothing outside tests changed: the host never builds the store variant.

Labels: MEASURED = printed by these tests on this PC. GUESS = my reading or an estimate, not tested.

## 1. Bottom line

- MEASURED, **TEST 1 (race gate, REFUTE R9 / "Must change" 6): PASS.** Plain 32-bit stores of whole changed dwords, in the count pass's layout, into title memory opened in place undid **0 CPU stores** and left **0 pass dwords missing** in 3 of 3 runs. The test was run twice, so 6 runs of 5,000 landings each, with 2.8 to 4.0 billion CPU stores per run.
- MEASURED, **TEST 2 (bus speed):** stores into title memory are fast only when a 64-byte line is written whole, or in one run of bytes.
  - Every dword: **43-45 GB/s** at 64 MiB.
  - 1 dword in 16: **1.5 GB/s**.
  - The first 32 bytes of each line: **12.5 GB/s**.
  - Every other dword: **0.1 GB/s**, about 330 ns per line, about 130 times slower per line than a line written in one run.
- MEASURED: **Both outside numbers are right, for different patterns.** About 50 GB/s is dense in-order stores (this card: 45). About 2 GB/s is one dword per line (this card: 1.5). A third case neither number names is lines with gaps between the stored dwords: 0.1-0.2 GB/s.
- MEASURED: reading the card side from title memory runs at **45 GB/s** (64 MiB) whatever changed, because every dword is read.
- GUESS, design consequence: the gate does not block the storing step, but the cost does. Changed dwords with gaps between them in a line cost about 0.33 µs per line on the card, in front of the fence: 1 MB of such lines is about 5 ms. The count pass does not measure this today; it counts whole, half and lone dwords, not runs per line.

## 2. Setup (MEASURED)

- Card: NVIDIA GeForce RTX 5080, driver 616.56, PCIe link gen 5 x16 (nvidia-smi). Windows 11 26200.
- No victory.exe ran before, during or after any test. `tasklist` ran inside each test at its start and end, and in the BUILD-HOLD wrapper around each cargo command. So TEST 2 is not skewed by a game. Other agents' CPU load during the runs was not checked.
- Each cargo command ran under `play-coolfox\BUILD-HOLD` ("zerocopy gate tests (build-zerocopy-gate): ..."), deleted afterwards. The worktree's own `target\` was used, as in build-zerocopy (no target-dir setting). Test profile: our crate unoptimised, dependencies at opt 2. C: had 171 GB free.
- Layout, as the count pass has it:
  - one thread per dword, 64 a group, 256 groups per 64 KiB piece;
  - one indirect record per piece, in the count's record format (4 constants, card side as root SRV, twin as root UAV, dispatch);
  - the per-dword rule of COUNT_PASS: the twin takes the card's dword, and the class atomics go to the results in card memory.
  - The one change: `if (k == 0u) title.Store(title_lo + d * 4u, c);` (the 4th constant, unused in the count, is the piece's offset in title memory).
  - FXC cs_5_1. The variant is made by text substitution of `COUNT_PASS`, so it follows the real pass. A non-card test checks the substitution and that nothing loads from `title`.
- Title memory: a SEC_COMMIT section, with the title's view and our whole view. The part is opened with `crate::inplace::open(From::Part(our view + offset))` (OpenExistingHeapFromAddress1), and a buffer placed over it with `crate::inplace::place` (ALLOW_CROSS_ADAPTER + UAV), as `inplace_land::parts` does. The CPU reads and writes through the title's view.
- Not in the tests: the clear, compaction and sum passes (they never touch title memory). The records are written once by the CPU, not built on the card by the compaction.

## 3. TEST 1: race gate (MEASURED)

Test: `host::inplace_land::gate::card_race_plain_stores_into_title_memory_undo_no_cpu_store`.

- Destination: 1 MiB (16 pieces) of a 2 MiB part at offset 2 MiB of a 4 MiB section; heap on our view.
- Per 64 dwords (four 64-byte lines):
  - lines 0 and 1: dwords 0 and 2 of every 4 are the pass's; dword 1 is the CPU's; dword 3 changes in part on the card (one low half, one high half, one lone byte, one pair of lone bytes per line), so the pass must leave it;
  - line 2: all the pass's;
  - line 3: all the CPU's.
  - So per 64 dwords: 32 stored by the pass, 8 CPU dwords beside them in the same lines, 16 CPU dwords in lines of their own in the same pages, and 8 partial dwords whose 4 bytes each the CPU stores with byte stores.
- Each landing:
  - a fill pass writes the card side for landing n, then the store pass runs (twin = landing n-1);
  - the main thread waits for the fence and checks every dword the pass was to store ("shader dwords missing").
- Three CPU threads, all the while, one per kind:
  - plain 32-bit stores into the "beside" dwords, plain 32-bit stores into the "own lines" dwords, 8-bit stores into the partial-dword bytes;
  - each stores a rising count;
  - before each store it checks that its previous store is still there ("undone"), and it checks once more after the last landing.
- Criterion: undone = 0 and missing = 0 in all 3 runs. Also checked: the store variant's class counts equal the layout's exactly.

Second invocation (the committed binary):

| run | landings | CPU stores: beside / own lines / partial-dword bytes | CPU stores undone | shader dwords missing | counted whole / half / lone (= expected) | wall s | pass GPU time (share of wall) |
|---|---|---|---|---|---|---|---|
| 1 | 5,000 | 1,052,737,536 / 1,100,414,976 / 1,143,734,272 (3.30 billion) | **0 / 0 / 0** | **0** | 655,360,000 / 81,920,000 / 81,920,000 | 21.7 | 14.0 s (64.7 %) |
| 2 | 5,000 | 1,270,153,216 / 1,276,248,064 / 1,382,809,600 (3.93 billion) | **0 / 0 / 0** | **0** | same | 20.6 | 14.0 s (67.9 %) |
| 3 | 5,000 | 1,144,455,168 / 1,194,590,208 / 1,252,524,032 (3.59 billion) | **0 / 0 / 0** | **0** | same | 21.1 | 14.0 s (66.2 %) |

First invocation (same test before two patterns were added to TEST 2; the race code was unchanged): 2.83 / 3.08 / 4.04 billion CPU stores, **0 / 0 / 0 undone, 0 missing**, pass 63.8-65.6 % of the wall time.

- MEASURED: the pass took about 2.8 ms of GPU time per 1 MiB landing with the CPU threads running. TEST 2 shows the same layout with no CPU thread at 2.67-2.80 ms. So the time comes from the layout (lines with gaps, section 4), not from the CPU stores; they add at most about 5 %.
- GUESS, sensitivity: the card was storing into these very lines for about 2/3 of the wall time. If the CPU store rate was even, about 2 billion CPU stores per run were made while the pass was writing the same pages. A gapped line took about 330 ns on the card, so a line-wide read-modify-write by the card would have had a wide window to undo stores. The CAS pass in the same kind of harness lost about 100,000 per run (MAX-WAVE1-CHECK §2). A loss of that kind would have shown here.

## 4. TEST 2: bus speed (MEASURED)

Test: `host::inplace_land::gate::card_bus_speed_of_the_store_pass_card_and_title_memory`.

- Per row: 2 warm-up landings, then 20.
  - "ms per landing" is submit to fence (the fence watched in a spin), median of 20 (min-max in the raw output).
  - "GPU ms" is the timestamps around the ExecuteIndirect, median of 20.
  - The card side is refilled for each landing in a separate, untimed submission.
  - Every row checked afterwards that every stored dword holds the last landing's value: all **true**.
- "Size" is the card side the pass looks at. "Stored MB" is what it writes: dense = size, sparse = size / 16. GB/s is stored bytes / time. The read row's last GB/s is the bytes read from host memory (= size) / GPU time.
- Title memory = one heap per 64 MiB section (one part, not 2 MiB parts). The twin and the results are in card memory, as designed.

### 4a. The table asked for (second run; the first run agrees within about 10 %)

| case | size | changed | stored MB | ms per landing, submit to fence | GPU ms | GB/s stored (submit to fence) | GB/s stored (GPU) | GB/s read from host (GPU) |
|---|---|---|---|---|---|---|---|---|
| store -> card memory | 64 KiB | every dword | 0.066 | 0.069 | 0.016 | 1.0 | 4.0 | - |
| store -> title memory | 64 KiB | every dword | 0.066 | 0.073 | 0.018 | 0.9 | 3.6 | - |
| read from title memory, store -> card | 64 KiB | every dword | 0.066 | 0.072 | 0.018 | 0.9 | 3.7 | 3.7 |
| store -> card memory | 64 KiB | 1 in 16 | 0.004 | 0.074 | 0.016 | 0.1 | 0.3 | - |
| store -> title memory | 64 KiB | 1 in 16 | 0.004 | 0.076 | 0.018 | 0.1 | 0.2 | - |
| read from title memory, store -> card | 64 KiB | 1 in 16 | 0.004 | 0.070 | 0.018 | 0.1 | 0.2 | 3.7 |
| store -> card memory | 1 MiB | every dword | 1.049 | 0.069 | 0.020 | 15.2 | 51.5 | - |
| store -> title memory | 1 MiB | every dword | 1.049 | 0.107 | 0.039 | 9.8 | 26.6 | - |
| read from title memory, store -> card | 1 MiB | every dword | 1.049 | 0.104 | 0.044 | 10.1 | 23.7 | 23.7 |
| store -> card memory | 1 MiB | 1 in 16 | 0.066 | 0.078 | 0.020 | 0.8 | 3.3 | - |
| store -> title memory | 1 MiB | 1 in 16 | 0.066 | 0.124 | 0.059 | 0.5 | 1.1 | - |
| read from title memory, store -> card | 1 MiB | 1 in 16 | 0.066 | 0.118 | 0.039 | 0.6 | 1.7 | 27.0 |
| store -> card memory | 8 MiB | every dword | 8.389 | 0.101 | 0.051 | 82.7 | 164.8 | - |
| store -> title memory | 8 MiB | every dword | 8.389 | 0.264 | 0.208 | 31.7 | 40.4 | - |
| read from title memory, store -> card | 8 MiB | every dword | 8.389 | 0.260 | 0.206 | 32.3 | 40.7 | 40.7 |
| store -> card memory | 8 MiB | 1 in 16 | 0.524 | 0.105 | 0.049 | 5.0 | 10.8 | - |
| store -> title memory | 8 MiB | 1 in 16 | 0.524 | 0.445 | 0.366 | 1.2 | 1.4 | - |
| read from title memory, store -> card | 8 MiB | 1 in 16 | 0.524 | 0.263 | 0.206 | 2.0 | 2.5 | 40.7 |
| store -> card memory | 64 MiB | every dword | 67.109 | 0.506 | 0.438 | 132.7 | 153.1 | - |
| **store -> title memory** | **64 MiB** | **every dword** | 67.109 | **1.556** | 1.497 | **43.1** | **44.8** | - |
| read from title memory, store -> card | 64 MiB | every dword | 67.109 | 1.554 | 1.486 | 43.2 | 45.2 | **45.2** |
| store -> card memory | 64 MiB | 1 in 16 | 4.194 | 0.479 | 0.425 | 8.7 | 9.9 | - |
| **store -> title memory** | **64 MiB** | **1 in 16** | 4.194 | **2.740** | 2.659 | **1.5** | **1.6** | - |
| read from title memory, store -> card | 64 MiB | 1 in 16 | 4.194 | 1.553 | 1.490 | 2.7 | 2.8 | 45.0 |

### 4b. Added patterns: what makes a store into title memory slow (64 MiB, title memory, GPU ms)

| changed | stored MB | GPU ms | GB/s stored | per 64-byte line |
|---|---|---|---|---|
| every dword (1 run of 64 B per line) | 67.1 | 1.497 | 44.8 | 1.4 ns |
| first 32 B of each line (1 run of 32 B) | 33.6 | 2.671 | 12.6 | 2.5 ns |
| 1 dword in 16 (1 run of 4 B) | 4.2 | 2.659 | 1.6 | 2.5 ns |
| every other dword (8 runs of 4 B per line) | 33.6 | 344.6 | 0.1 | 329 ns |
| race layout (2 lines in 4 like the row above, 1 whole, 1 none) | 33.6 | 175.0 | 0.2 | 334 ns per gapped line |

- MEASURED: into card memory the same five patterns take 0.40-0.47 ms. The read-from-title-memory case takes 1.48-1.49 ms for every pattern. Only stores into title memory depend on the pattern.
- MEASURED: 1 MiB and 8 MiB scale the same way: every other dword 5.36 ms per 1 MiB and 43.9 ms per 8 MiB; race layout 2.67-2.80 ms per 1 MiB and 23.0 ms per 8 MiB.
- GUESS: a line costs about the same with one written run of any length, and about 130 times more with gaps between written dwords. A 64-byte PCIe write can carry byte enables only at its first and last dword, so the card has to split a gapped line, and that path is slow. Whether 2 runs per line already hit it was not tested; only 1 and 8 were.
- MEASURED, against older numbers: one-run lines at about 395 M lines a second match stage 0's "scattered ~430 M/s". 8 MiB dense into title memory (0.20 ms) is in the same order as MAX-WAVE1-CHECK §3 (0.16-0.44 ms).

## 5. What this means for the storing step (GUESS)

1. R9's gate is met for plain whole-dword stores on this card and driver. The race result does not cover 16-bit stores (Z2) or a second store into the CPU side (R1 forbids it anyway).
2. Landing cost is set by how changed dwords sit in 64-byte lines, not by how many bytes changed. Dense or one-run lines: about 45 GB/s or about 2.5 ns per line. Gapped lines: about 0.33 µs each. Storing the unchanged dwords in between to close the gaps is not allowed, because it would undo title CPU writes, which is exactly what TEST 1 guards.
3. Before stores go in, the count pass could also count "lines with gaps between whole changed dwords" per piece (a card-side count, no stores). One count-mode game run would then say whether real landings are dense, one-run or gapped. If gapped lines dominate, those lines should be left to the CPU path (counted), or the step will add milliseconds before the fence.
4. Reading from title memory (Z3's pull side) is bandwidth-bound at about 45 GB/s and pattern-free.

## 6. How to rerun

From `W\build-zerocopy-gate`, under BUILD-HOLD (one at a time, no game on the card):

```
cargo test -p victory-gpu --lib host::inplace_land::gate::card_race -- --ignored --nocapture --test-threads=1
cargo test -p victory-gpu --lib host::inplace_land::gate::card_bus -- --ignored --nocapture --test-threads=1
cargo test -p victory-gpu --lib host::inplace_land::gate -- --nocapture --test-threads=1   (the non-card check only)
```

- `VICTORY_GATE_LANDINGS=N` (at least 2,000; default 5,000) sets the race's landings per run.
- TEST 1 takes about 65 s, TEST 2 about 20 s; the build takes about 1 min from the worktree's own target.
- Each test prints whether victory.exe ran, at its start and end.

## 7. What was not measured

- Only driver 616.56 and this one card.
- Only section views (view memory). Heaps over private XMemVirtualAlloc memory were not raced or timed.
- Title memory as many 2 MiB parts (one heap and one descriptor per part, as the storing step would bind them): TEST 1 uses one 2 MiB part; TEST 2 uses one 64 MiB part per case. GUESS: no difference per byte, but untested.
- The real indirect path end to end. The records here are written by the CPU; on the card the compaction writes them, after a clear.
- 16-bit stores (half-changed dwords): FXC cannot make them; not built.
- How many written runs per line start the slow path (only 1 and 8 were measured), and whether gaps between 32-byte sectors count the same as gaps inside one.
- The share of gapped lines in real landings: needs the count pass extended and a game run.
- CPU load from other agents during the runs. No game ran, so TEST 2 is not skewed by one. Submit-to-fence has a floor of about 0.065 ms here, so the 64 KiB and 1 MiB wall numbers are mostly that floor; use the GPU column there.
