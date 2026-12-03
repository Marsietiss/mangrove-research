# READCOUNT-REFUTE-B: refute of READCOUNT-1.md, lens COST, EVIDENCE, CAN THE TESTS FAIL (Sonnet, 2026-12-01, paper only)

Not the author. Read: CONDUCTOR.md, READCOUNT-1.md whole, WORKBOARD lines 746, 1800 (the THEIRS census) and 1822 (port probe), EMUS-1.md head. Labels as in the design: DERIVED = my arithmetic on the design's own numbers.

## Verdict: BUILD WITH CHANGES (the count is cheap enough; its verdict words are not honest yet)

The count can give DEAD. It can never give LIVE. The text says "M16 >= 80 %: reads do not kill it". It should say "NOT DEAD BY READS; LIVE only after the price run 9.4". Two P0s below are about that.

## P0

**P0-1. The bar is a mean (ms a frame); the fear is a stall. A zero in the count cannot bound a stall.**
Sequence: the title parses a 1 MiB table (256 pages) in the moved set once every few seconds. Price 294 us a page = 75 ms stall each time (DERIVED from the design's price). Detection of one instant burst of k blocks = 1 - (1-f)^k, f = armed share of the heap: 1.25 % at free >= 1.5 GB (256 of 20,432 blocks), **0.31 % below 1.5 GB (64 blocks)**, and F7 says free is 414-2,942 MB, so the low duty is the common case. k = 16: 18 % / 4.9 %; k = 100: 72 % / 27 %. Zero bursts seen in the 12 on-minutes of spots 1 and 3 then allows (rule of three on bursts, DERIVED): up to 3/0.18 = 17 bursts (1.4 a minute) at high duty, 3/0.049 = 61 bursts (5 a minute) at low duty. Mean cost of that: 75 ms x 5/min = 6 ms/s = 0.2 ms a frame. **Passes the 0.5 ms bar while a 75 ms freeze comes every 12 s.** B7 says "a burst bar cannot be proven" but the verdict table still counts a pass.
Smallest fix: (a) rename the pass "NOT DEAD BY READS"; LIVE needs 9.4 (the price run), written in the verdict table; (b) add a second bar that the count can state honestly: the 95 % bound on a stall (pages of the moved set read inside one 33 ms frame x 294 us), printed beside the mean, with the duty and k it assumes; (c) a stall bar of <= 1 frame (about 110 pages = 0.45 MiB read at once) is not provable by this count: say so, do not hide it in the mean.

**P0-2. Blind exactly on the numerator: pages the title WRITES then reads back.**
M16 is the share of WRITTEN MB. Written pages are the moved set. A page is armed only if its write bit is clear (section 3), and the production asking resets the bits once a frame, so a page the title writes every frame is clear only in part of the frame and is armed less often than a cold page. And once a store has touched it, a later load of the same page is invisible unless the chase re-trims it and the fault log names the load (PC decode, HT5). The re-arm after a store needs a new baseline for the write bit (the bit is already set): the design does not say how, and from then on R vs W rests ONLY on decoding the PC of a record that may be lost. F3 said the old census was "blind exactly where it matters" (written memory under guards); this one is blind at the same place for a different reason. K4c measures store-then-load at 100 ns / 1 ms / 50 ms with a thread that I control: it does not measure the gap distribution of the real title (read-back of a just written struct is ns to us). So "B1 miss rate > 20 % = no LIVE" is decided by a synthetic number, i.e. by what the tester chose.
Smallest fix: (a) K4c must run inside the heap rotation with the production write-bit reset (the asking) going on, on a planted set that is written every frame; report recall per gap; (b) state in the verdict that every page in the numerator is "read-back unproven" until 9.4; (c) arm hot-written pages with an explicit "armed-at-bit-set" mode and test that mode alone with a must-fail (a planted reader after a store 2 ms later must be seen >= 80 %, and with the chase off it must be 0).

**P0-3. The 0.5 ms read budget is larger than the whole frame prize the project has measured.**
e1, the store-in-place ceiling, is -0.35 ms, CI [-1.10, +0.40], noise floor 0.75 (design 9.1, MEASURED). Section 9.2 then guesses 0.5 / 1.6 / 3.5 ms at 80 %, i.e. 1.5x to 10x the ceiling measured for the same idea. Section 9.2 itself subtracts 0.2-0.5 ms for title stores to write-combined memory. Net at the e1 ceiling: 0.35 - (0.2..0.5) - (0..0.5) = zero or negative, with the confidence interval straddling zero. A bar that lets the reads eat 0.5 ms passes a build that costs frames. The -5.17 ms class skip includes section memory and cannot be used for the heap (design says so). The e1 run was at 256 lists, the count runs at 32 (e1: "32 lists void"): not even the same config.
Smallest fix: derive the read bar from e1: price of the moved set's reads <= 0.1 ms (about a third of the ceiling) at the 95 % bound, and put the e1-based net next to it in the verdict. If the bar cannot be met at 0.1 the cheap answer is DEAD and the 2-3 agent days are saved. Also say what the prize is if it is not frame time (relay / helper thread ms: 11.6 + about 4 ms are thread time, not frame, e1 says the frame did not move).

## P1

**P1-1. Sampling window count per block is 1-2, so odd/even is noise.** Round = 256 blocks per 500 ms at high duty, 64 at low: the sweep of 20,432 blocks takes 40 s / 160 s. A 4-minute spot gives 6 / 1.5 sweeps = about 7 / 2 armed windows of 0.5 s per block. Odd/even halves it to 3-4 / 1. Detection of a block read every T s in one window = min(1, 0.5/T), over n windows 1-(1-p)^n (DERIVED): T = 1 s: 99 % (high duty, 7.5 windows) / 73 % (low, 1.9); T = 10 s: 32 % / 9 %; T = 60 s: 6 % / 1.6 %; once a scene: about 1 %. The estimator "reads first / armed time" is unbiased for independent reads (the duty cancels) but the variance with 1-2 windows is huge, and the held-out score uses the same sampler, so a blind spot shared by both halves is invisible to the cross-check. It also leaks in time: neighbouring 20 s passes see the same block roles. Fix: hold out by spot (choose on spot 1, score on spot 3), not by pass parity; report windows per block (median, min).

**P1-2. Controls run at 100 % duty, the estimator at 1.25 / 0.31 %.** K1, K2, K3, K7 arm their sets every round (planted sets, C6). They prove the detector, not the sampler. K7 passes if ">= 1 of 75" shows a read: would pass at any recall above 1 %. Fix: (a) K8 planted periodic readers on 100 blocks INSIDE the rotation at T = 1 / 10 / 60 s plus one burst of k = 16 and k = 100, recall printed per cell, void if recall at T = 1 s is < 90 %; (b) thin C6's full-duty timeline offline to the production schedule: this costs nothing and calibrates recall on the one real positive set; (c) K7 pass = >= 50 % of the 75 blocks seen at spot 1.

**P1-3. M16 is nearly geometric, so the 80 / 50 % bars barely discriminate.** F2: the 75 read blocks sit in 8 of 639 chunks and 16 runs hold 99.6 % of the addresses and 525 of 526 written blocks. A count that sees little returns M16 near 100 %. M16 falls only if the count sees reads spread over more than about 8 separate regions. So M16 >= 80 % is the likely outcome whether the count is sensitive or not; it does not show sensitivity. (Also: the text says 16 runs "that leave them out cover" the written MB, and the verdict row says "in at most 16 runs ... with the upper price"; which side is the moved set is stated two ways. One sentence.) Fix: make the price with recall (C8) the gating number; M16 secondary; print the observed read-block count and region count beside it.

**P1-4. The A/B cost pair does not contain the biggest unknown.** `read_count_arm=0` stops arming but "hooks stay" and the process-wide working-set watch stays on (`InitializeProcessForWsWatch`: one spin lock at every fault, 41-52k faults/s, "not measurable on paper", section 10). Off and on both pay it. The pair then under-measures the cost. Fix: the first off phase (30 s) runs before the watch is initialised, or a separate off launch; frame-time pair must be read against the 0.75 ms noise floor: four pairs cannot resolve a 0.3-0.8 ms expected cost, say so and rely on C9's direct numbers (thread ms, faults a second).

**P1-5. The price of a read page is unobservable, and the bar decides on its spread.** The fault log gives the first access to a page after the trim; later loads on the resident page are silent. One 8-byte load (1 us) and a 4 KiB memcpy (294 us) look the same: factor 294. C2's 128 code bytes show whether the PC is a loop, not how many iterations. With THEIRS at 3-4 pages a frame (whole-page upper price 0.9-1.2 ms) the upper bar fails by itself, so the verdict is whatever HT5's decoder says about scalar vs vector. Also F4's remainder (about 1 % of about 10,000 landed pages, about 100 pages a frame) is 25x THEIRS (3-4 pages of 7.5-9.5k = 0.04 %): the two old figures disagree and the design treats both as given. Fix: chase title reads too (re-trim after a title read, count re-touches per second per page = number of separate load bursts); state that bytes read are unknown and the bar is on touched pages; say in section 0 that F4 and F5 disagree 25x and the count must resolve it (K-pass: observed title-read pages per frame in the same order as one of them).

**P1-6. Stop bars end the runs this PC makes.** F7: free memory in play is 414-2,942 MB. Bars: < 800 MB no new rounds, < 500 MB ends the run. The runs would be paused or void in the time Windows trims most, so the data come from the quiet part of the scene (selection). Also not stated: what the verdict does with paused time. Fix: report armed time per spot and only the paused share; bars apply to the armed time; if > 30 % paused, spot is void.

**P1-7. Plan arithmetic.** Spot 1 "5 min": 30 s off / 60 s on x 4 + 60 s on = 7 min, spot 3 is 4 min on-time at best, spots total about 14 + load = 18 min, not 16. On-time at the verdict spots: 5 and 4 minutes (rule of three above). Fix: give on-time per spot in the plan; drop the 4th off phase.

## P2

- Neighbour fault-in (Exa, MS memory-management slides, textbook note): Windows clusters neighbours for hard faults (page-file read-ahead), not for a soft fault from the transition / modified list. At 414 MB free pages go to the page file, so clusters happen. Direction: a neighbour made resident without a log record = "unknown = read" = pushes to DEAD, not to LIVE. Safe direction. HT2 stays.
- Trimmed title pages are DIRTY: they go to the modified list and are written to the page file. 16 MiB a round x 2 = 32 MB/s of page-file writes (DERIVED) for the run, about 10 GB over 5 minutes, beside DirectStorage streaming, with 414 MB free. Not in section 10 or in the stop bars. Add: page-file write MB/s to C9 and a stop at the same level as hard faults.
- Windows' own trims (28-34k re-faults/s): a page can be touched, re-trimmed by Windows and look "not resident" at the 20 ms look; the fault log is the only witness (lost records inflate the read side: safe direction). Count of "armed pages that Windows had already trimmed" should be printed.
- Anything that reads the process from outside makes a touched page: the victory MCP `read_memory`/`scan_memory`, the recorder, any overlay. Add to the "must not be open" list.
- 9.4 measures write-combined HOST memory (365-370 MB/s). The target on the card is BAR at 13.3 MiB/s (27x slower). A pass of 9.4 is a pass at the wrong price for the loads the count leaves; it can see the cache mode and B1's 364-395 ns, not the card price. Say so.
- F2's 526 vs board's 515 written blocks "not explained"; the K7 offsets (75 blocks) are from a single scene at 125 ms frames. It is the basis for the "8 of 639 chunks" belief.
- `GetWsChangesEx` allows one consumer per process. If any hook of ours (AUTO_TRIM, other tool code) also calls it, one side is refused. HT3 should list callers in build-wcnb.
- Data loss under pressure (not my lens, but it is cost): HT1 is run without memory pressure. F6 says Windows already re-faults 28-34k pages a second, which is circumstantial evidence the write watch survives trim; a hard-fault round trip (page-file out and in) with writers running is not in HT1 and K5 only checks that the counter line fires.

## Does each test fail when the claim is false?

| Test | Fails if claim false? |
|---|---|
| K1 (64 pages, every round) | yes for the detector; says nothing about sampling |
| K2 (never touched = 0) | yes (neighbour fault-in, AV, scanner would show) |
| K3 (trim left out = 0) | yes, good control: shows residency noise |
| K4 / K4b (W, RMW) | yes |
| K4c (store then load) | no: a synthetic gap picked by the tester; the real gap distribution is unknown |
| K5 (hard faults) | checks the line only |
| K6 (C4 exact to the byte) | yes |
| K7 (>= 1 of 75) | **no**: passes at 1 % recall |
| HT1 control (answer discarded -> must report losses) | yes, good |
| M16 bars | **no**: a blind counter gives M16 near 100 % |
| 0.5 ms price bar | **no**: a count that sees no bursts passes it (P0-1) |

## What I tried and could not break

- The competing-risks estimator (reads first / armed time) is unbiased under random phase; the sampling duty alone does not bias the rate, it only widens it. Independent Poisson reads at 1/s or faster are caught at 99 % / 73 %.
- Unknown and lost records count as reads: every error of this kind pushes to DEAD. The design is honest about it and the void rules (unknown > 30 %, lost > 10 %) are sensible.
- Price 294 us a page from 13.3 MiB/s (MEASURED UMA-1) is the right order for 8-byte uncached reads on this PC; wider or non-temporal loads would be cheaper, never dearer. The upper price is conservative for sparse reads. (The 10 MB/s "THEIRS" figure is the same order.)
- Soft fault cost: Exa gave 175 us per MB (about 0.7 us a 4 KiB page, Dawson 2014, Win7, first touch) and MS docs that VirtualUnlock on unlocked pages drops them from the working set (matches the design's EXA). Design's 1-3 us for a brought-back fault is not contradicted. Section 10's total 0.3-0.8 ms is plausible; I could not break it on paper.
- Trimmed neighbours: direction safe (above).
- The on/off cost bars (1.0 / 3 ms) are generous against the 0.75 ms noise floor but they only gate stopping, not the verdict.

## Sources, per source

- Exa: soft versus hard faults, VirtualUnlock, working set trim (MS Learn pages), soft-fault cost per MB (Dawson), clustering of hard faults (MS 2007 slides). Gave no number for page-fault-log (GetWsChangesEx) buffer size or lost-record rate: HT4 stays the only answer.
- Code graph, notes graph, kit graph: NOT used (paper time; the questions were arithmetic on the design's own numbers). Judged history: WORKBOARD 746 (F4 70 %/22 %/7 %), 1800 (THEIRS 3-4 reads, 63 % never touched), 1822 (port probe: private heap 35 % refused). Nothing there contradicts the design; nothing there supports a LIVE.
- EMUS-1.md: other emulators page by 4 KiB and flush on read; none has a read-census in the count's sense. Nothing to compare the miss rates with.

## What I did not check

The tree build-wcnb at its hook points (line numbers in 4 of the hooks, C4 list, whether `kernel_written` resets bits at the asking as I assumed in P0-2); the lost-record rate of the fault log at 50,000 faults a second; whether the write bit survives a page-file round trip; the title's real read gap distribution after a store; whether the 75 blocks keep their offsets; whether the machine has a spare core; the 5080's price for 32-byte or non-temporal loads. All arithmetic in P0-1 and P1-1 assumes independent random phase of the rounds and a single instant burst, uniform over blocks; clustered placement in 2 MiB chunks (the same chunks the title reads) raises detection a little and drops it if the burst falls in the same chunk the sampler skips.
