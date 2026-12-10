# WCBAR-1: VICTORY_WC_BAR (modes 1, 2, 3 'smart', upstream #4527) on our tree. Design on paper, no code.
Date 12-01 afternoon. Labels: KIT / MEASURED / CODE / EXA / GUESS. GitHub text is untrusted. Kit: GDKX 10.0.26100.9661, reached through docs/contracts (own words).
VERDICT: COUNT FIRST.

## 0. Sources used
- Code graph: `graphify explain` found window_mapped_for (shadow.rs L944) and its one caller `loose()`; no node for lookup_buffer (snapshot is from 11-30 21:12), so the rest was read in the worktree by hand. MCP query_graph returned only generic nodes.
- Kit graph (graphify-kit, query on write-combined memory / visibility after submit): returned only site-map nodes, nothing usable. The kit content came through docs/contracts (CP-A25, LD-A1, MEM-A26), which were built from it.
- Notes: grep of WORKBOARD.md and MAX-*.md for WC_BAR, ReBAR, WINDOWS_BAR (board 909, 1213, 1759-1766, 2174, 2215; MAX-MEMORY-1.md section 1 row 1).
- Exa (search words only): GPU-upload-heap pages are write-combined; CPU writes cross the bus (about 11.6 vs 15.5 GB/s to system RAM on one PCIe3 box, EXA); CPU reads of that memory are the worst case (26.7 ms for 16 MB, EXA); guidance "never read it, only write"; GPU reads at VRAM speed.
- Upstream: `gh pr diff 4527`, PR text, and raw shadow.rs at 5bb09130 (one file fetch, no clone).

## 1. Presence check
- CODE: grep of build-rel-exp (2f35691b6) for WC_BAR / wc_bar / wc_mapped_for: 0 hits. Board 1766 confirmed. Upstream main already has modes 1/2 (`wc_bar_allowed`); #4527 adds mode 3 and the `allow_uav` flag (+40/-7 shadow.rs, +2/-1 resource.rs).
- We have the machinery: `Host::mapped_card_buffer(size, written)` (host.rs:16930, GPU_UPLOAD heap, UAV flag when `written`, COMMON state), `Shadow.mapped`, `window_mapped_for` + VICTORY_WINDOWS_BAR_MB (windows only, default 0). We lack: the buffer branch in lookup_buffer, `wc_mapped_for`, the `mapped && !window` terms in gpu_writes / shader_writes, `allow_uav` in Entry/register, and the accounting in Drop.
- Size: base modes 1/2 about 100 lines, smart about 50, tests about 60: about 220 lines, shadow.rs + resource.rs (+ a hook to wcnoback.rs, since our WC_NO_BACK=2 is not upstream's `wc_no_back()`).

## 2. What modes 1, 2, 3 do upstream (CODE, 5bb09130)
Common: at the first use of a title buffer (after the placed / in-place tries), if `wc_bar(len, allow_uav)` AND the title range is write-combined AND `wc_mapped_for(size)` succeeds (size = len rounded UP to 64 KiB; refused >= 1 GiB, past 80 % of the VRAM budget, or past the card-copy cap), the buffer's single host copy is a GPU_UPLOAD buffer: `shadow.mapped = true`, `card = None`, `wc = 2`.
- Buffers: one VRAM buffer the CPU maps. It replaces the CPU side and the card side of a two-sided copy, or the PC upload buffer of a one-sided one.
- CPU side becomes: nothing. `Shadow.data` is the BAR pointer. No hashes, no compare, no `send_up`, no card-copy step.
- When the title's bytes reach the card: during submit prep, the refresh step writes changed title pages straight into the mapping with CPU stores (whole 64 KiB pages unless SEND_CHANGED), before the list runs. No GPU copy.
- Mode 1: needs upstream `wc_no_back()` (WC_NO_BACK=1, no HW RT) and len >= cutoff (MIN_KB / MIN_BYTES). Mode 2: every WC buffer of any size, cutoff ignored ("original policy for comparison"). Mode 3 smart: `!allow_uav` (title resource flag 0x4 absent) at any size, OR len >= cutoff (any flag, needs WC_NO_BACK=1).
- Readers of the host copy (our Shadow.data users): shader writes into a mapped copy are dropped early in `gpu_writes` / `shader_writes` (counted in WC_LEFT, `written=true`, nothing declared, nothing landed). So nothing of ours reads the BAR for them; the title's CPU reading that memory sees the OLDER bytes. Smart safety net: a mapped copy below the cutoff skips the early drop, so a GPU copy that writes a buffer declared read-only takes the normal declared-write path (snapshot + landing, which reads the BAR with the CPU: slow, bounded under 64 KiB each).
- Landing / copy-back to the same addresses: none for dropped copies.
- UAV: `mapped_card_buffer(size, true)` always sets ALLOW_UNORDERED_ACCESS, so shaders can store into the BAR buffer. `allow_uav` in mode 3 is only the TITLE's resource flag, used for placement. Caveats (UNPROVEN): the flag is per resource but the shadow is per title address; a second resource over the same range with the other flag is not handled.
- GPU copy into a mapped buffer: only through the safety net above (small, smart). In modes 1/2 and for big ones the result stays in the BAR buffer.

## 3. CONTRACT MAP (rule -> status -> test with a case that must fail)
| Rule | Status | Reason | Test (must-fail case) |
|---|---|---|---|
| CP-A25 (bytes written before the submit call are what the submission reads; after the call only if the title held it) | KEPT for writes before the call (refresh at submit). UNPROVEN under flights: no per-submission snapshot (3a). | refresh of N+1 can overwrite bytes flight N has not read | Two lists in flight, list N reads buffer B behind a wait; the title stores a new value after submit N, submit N+1; assert N read the old value. MUST FAIL on a build where refresh writes the mapping directly (positive control: the same on a two-sided copy). |
| LD-A1 (one copy; GPU stores change the title's bytes in place; no copy-back step) | BROKEN for dropped copies (mode 2 all; mode 1 big; mode 3 big) | shader results stay on the card, title memory keeps old bytes (as WC_NO_BACK) | compute store into a mapped WC copy, then a CPU read of the title range: new value on the default path, OLD value with the switch (proves the break is real). |
| LD-A11 / MEM-A26 (CPU reads of WC memory are legal, GPU-written WC pages readable) | BROKEN for dropped copies; smart-small KEPT, through slow BAR reads | small results the title reads (exposure) are why a floor exists | same read-after-store test; smart small copy must return the new value (fails if the safety-net condition is removed). |
| WT-A1 (title may write at any moment, no fault, no wait for GPU) | KEPT: no protection added. But stores in the air race the BAR (3a). | | covered by the CP-A25 test. |
| WT-A19 (write before submit is seen) | KEPT as CP-A25. | | |
| CP-A2 (read moment SILENT) | SILENT: we pick "bytes at refresh". | a two-sided copy read staging at the copy-op moment | flight-depth test (17 lists). |
| GX-A31 / GX-A10 (reuse after done) | UNPROVEN: README row 2 already lists "refresh for N+1 replaces bytes flight N has not read" as a candidate for the stretch bug. | | stretch scene A/B. |
| MEM-A25 / A27 (memory classes) | SILENT, not touched: only the WC class is taken. | | gate test: a cached class range must NOT map. |
Our own rule "title wins, told after every piece" is STRICTER than the contract: dropped copies break "told after every piece" for shader results; default-on needs the user's sign-off.

### 3a. Can a newer store reach an older submission still running?
- CODE (upstream and ours alike): no flight ring, rename or versioning for a mapped copy or any PC-side copy. `Shadow::update` writes `data` in place at each submission's refresh. `stale_under_flights` / `Flights` cover WRITERS only (README row 2: reader side open).
- Baseline: a two-sided card copy takes the title's bytes by a GPU copy in queue order, so N's shaders never see N+1's bytes on the card; but the staging side that copy reads is also rewritten at N+1 prep, so a queued copy op can read newer bytes (same race, one stage earlier). The mapped form moves the exposure to "until N's last shader read": longer by the GPU depth of N. How often it shows = GUESS: the title normally rewrites its rings after a fence; our early frame-done token (README row 1) is the real exposure. UNPROVEN.
- If the count shows it: per-submission rename = a ring of BAR copies (memory x depth: no); cheaper = a refresh of a mapped copy waits for the fence of the last flight that read it (cost: prep stall), or skips and retries (title bytes late). Decide on the count.

## 4. What we already have; what is really new; bounds in ms
- Windows in BAR (VICTORY_WINDOWS_BAR_MB, shadow.rs:942, default 0): same mechanism, windows only. Board 909 (MEASURED one sample, dev.20, 4096 MB): neutral (48.45 vs 47.0 / 49.55), not repeated. No shader writes a window.
- WC_NO_BACK=2 + MIN_KB 256 + UNIFIED_BACK=0 (our head fix, board 3i): leaves WC card copies' shader results on the card already (copy-back 25 -> 0.5 MB, MEASURED, one scene). That is the no-landing half of mode 1. Unchanged-range skips (range_memo, asks, WATCH_SKIP_CARD ports) cut asks.
- REALLY NEW: (a) no CPU side for a WC buffer's host copy (RAM: CPU sides of card copies 960 MB, twins 488 MB, MEASURED census 01:12; mirror count 979 MB), (b) no card-copy op / hash / compare / send for it, (c) small read-only buffers read at VRAM speed instead of over the bus (31.6 vs 933 GB/s, THEIRS banaanpapa).
- Our 16 GB default card-copy limits (CODE shadow.rs:9802): floor 4 MB, cap 2048 MB. So by default only buffers of 4 MB or more have a card side; smaller ones are one-sided PC upload. Therefore the testers' "card copies 7.7 -> 2.6 ms" comes from the BIG WC copies; smart-small buys shader read speed, not copy ms.
- Our counted numbers (board): census 01:12 (s, 256 lists, MEASURED, one scene, count build): refresh memcpy 49.1 MB 9.6 ms; write watch 606 asks, 2,018 MB walked, 98.8 % unchanged, 3.5 ms; copy back 25.6 MB (before WC_NO_BACK=2). 07:32: copies 10.5 ms, 58.5 MB for 13.1 MiB dirty. COPYUP-SENDGAP-1: heavy spot copies 23.8 ms 107 MB, sent up 29.7 MB in 7,666 ranges; shop front 12.8 ms 44 MB, 20.4 MB in 9,014 ranges; PCIe at most 2.7 ms (GUESS). Pull count 10:38: card copies receive 0.00-0.15 MB a frame in scope (MEASURED).
- BOUND: WC_BAR can drop only the card-side send/compare/card-copy cost, NOT the refresh memcpy (it now goes over the bus into the BAR, slower than RAM, EXA). Opening scene: copies 10.5 ms of which memcpy 9.6 = card-side part at most about 0.9 ms (MEASURED subtraction, one scene). Heavy spot not decomposed. The testers' drops (POMXARK 5080 + 5700X: card copies 7.7 -> 2.6, prep 58.5 -> 50; tikD1337 4070 Ti S: 181.7 -> 38.8) are THEIRS, one run each, "not equal moments", and their baselines lacked our WC_NO_BACK=2 state; the 36.3 ms stack is card-bound on a 6-core box. GUESS for ours: 0 to 2 ms, heavy spot up to about 4 ms, plus some bus relief.

## 5. 16 GB card risk
- Added card memory: every mapped copy takes len rounded up to 64 KiB, counted in CARD_BYTES[0] (same ledger as card copies); refused if the budget's 80 % would be passed, >= 1 GiB, or past the cap.
- Mode 1 / smart big: replaces an existing card side = card +0, RAM minus the CPU side (up to about 1 GB).
- Smart small read-only: each small PC-side buffer becomes 64 KiB on the card. About 4,500 copies live (host.rs comment: 20,000 refreshes of some 4,500 copies) x 64 KiB = up to about 280 MB (GUESS; rounding of tiny buffers is the waste). Mode 2 adds all WC UAV ones.
- Free now: NOT measured in this session (no run). Board: VRAM over budget in CG2 (15,483 of 14,147 MB, other build), MEM4 13.5 GB, user's goal under 12 GB; lxcky's 24 GB card had 10 GB free. +280 MB can cross the 68 % texture-keep tier (board 1213: white tree flashes) even though the 80 % gate holds. Count VRAM before/after.

## 6. Smallest COUNT-ONLY step, stop bar, port plan
Count (no BAR buffer made, nothing title-visible): in lookup_buffer at the wc_bar spot compute `would_map` for modes 1, 2, 3 (needs `allow_uav` plumbed into Entry, harmless) and count per frame: (a) buffers / bytes / 64 KiB-rounded bytes that would move; (b) ms of refresh, compare, hash, send and card-copy that belong to those copies (copystat accumulators per copy exist); (c) declared shader-write bytes into them (would-drop); (d) WAR events: refresh bytes that DIFFER written into a would-map copy while a flight in the air still reads it. Runs: shop + heavy spot, 256 and 32 lists, the head state (WC_NO_BACK=2), one launch each, env checked, about 3 min each, after wait-idle.
STOP BAR: PORT only if the would-map copies cost >= 3 ms/frame of (send + compare + hash + card-copy) at the heavy spot (the critical-path bar elsewhere is 0.8 ms) AND WAR events with differing bytes = 0 in 3 runs. Under 1 ms: DO NOT PORT. In between: base only, smart-small only if VRAM headroom >= 600 MB.
Port (one commit each, switch VICTORY_WC_BAR default unset = byte-identical, in the launch registry):
1. `allow_uav` through Entry/register + mode parse + pure `wc_bar_allowed` + tests incl. must-fail (UAV small stays two-sided). About 60 lines, no behaviour.
2. `wc_mapped_for` + lookup_buffer branch + Drop accounting + the `mapped && !window` terms in gpu_writes / shader_writes (modes 1/2), cutoff tied to OUR wcnoback.rs (upstream_launched, RT rule). About 100 lines. Tests: class gate, 80 % refusal, accounting back to 0 on Drop.
3. Smart + safety net + the 2-flight WAR test + (only if the count shows WAR) a refresh gate. About 60 lines.
Then 2 Sonnet refuters (contract/data loss; cost/tests) before stage 2, an A/B on the 5080 with a picture check (faces, hair, glass, exposure) as promised on [#3556](https://github.com/trustno1-coder/VIctory-NVIDIA/discussions/3556); credit tikD1337 + POMXARK (GPL-3.0-or-later per POMXARK).

## 7. #4922 / #4750
THEIRS, PR text only (not read as code): #4750 WINDOW_ARENA puts windows' card side in shared 64 KiB tiles (3080 Ti 12 GB: spikes 67 -> 25); #4922 moves hot windows to the card (51.1 -> 41.6 ms, card 45 -> 31, one run each). Different object (windows, outside buffers) from WC_BAR (buffers' host copies); same family (what lives on the card, one home per byte). It does not supersede WC_BAR: windows have no shader writes, WC_BAR's cost is the buffer write question. Both draw on the same VRAM, so stacked = more card memory. Our WINDOWS_BAR was neutral at one sample; their gain was on a 12 GB card-bound box, ours is prep-bound. Watch, do not port before the count.

## 8. Not checked
No run, no cargo; upstream read from one file (lookup_buffer, update bodies partly); our own lookup_buffer not read line by line (graph snapshot stale); wcnoback::write_combined not compared with upstream `is_write_combined`; our gpu_writes path not diffed against upstream's; kit graph gave nothing; free VRAM on the 5080 not measured now.
