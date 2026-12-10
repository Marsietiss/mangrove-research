# DESC-MARKS-3 (Opus): name and hook the writer of the ~120 view records per frame that no mark covers (MAX, 2026-12-06 19:57)

Task name: DESC-MARKS-3. One task, one hand-back, no background loops. nothing leaves this PC. You never launch the game.

Read first, in full: `W\notes\process\WHIPLASH-PORTS-BRIEF.md` (everything above the task sections applies to you: where, sources, rules for the code, hand-back), then `W\notes\current\DESC-MARKS-1.md` and `DESC-MARKS-2.md`. W = `W`. Integration is now at 729103f48 (it contains max/desc-marks2). Your worktree: `git -C W\ext\VIctory worktree add W\build-desc-marks3 -b max/desc-marks3 integration`.

## What the run showed (MEASURED, run `W\rel045-dev2-check\cause-b1-rev\bvh-runs\20261206-194434-mangrove-series-x-play\victory.log`, exe 729103f48, `VICTORY_DESC_MARKS=count+plant`, Series X + host RT; never read that folder's env.txt raw)
- Observer ARMED 6/6, copies hooked memcpy+memmove+memset; per frame 5.1-5.2k title copies into the marked heap writing ~2.1k view records and ~23k not views.
- MISSED view records still 112-134 per frame (before the copy hooks: 121-231). About 98% lie on a 64 KiB block a title copy wrote in that same frame. Both `unaccounted` 0, missed planted 159 (the control fires).
- 39 `DESC-MARKS-2: a view record changed ...` warning lines. The first ones (17:45:24 in the log) show ONE missed slot per frame at a stride of exactly 4096 slots (slots 364115, 368211, 372307, 376403; handles +0x20000), record `76564945 e0c99x08 00130080 0...0 ffffffff`, neighbours `xTTT*xx..` (three title-store marks just before the missed slot, changed-unmarked slots after it), same thread each time. Later samples have other record shapes (second word small with third word `01000000`, or third word `...80`) on four other threads.

## The question
Which title code writes these records, and can it be marked like the six stores? Working guess (GUESS, mine): a seventh store site or an inlined copy next to the six patched stores (the missed slot follows three store-marked slots), and/or a copy whose destination record is assembled in place by plain stores after the `memcpy` wrote a not-view (so the copy hook classified it FILLED or not at all).

## Build (still `VICTORY_DESC_MARKS=count` only; no live mode)
1. Find the writer(s) by reading the title image around the six sites and the callers of the descriptor-record helpers (how DESC-MARKS-1 located the sites: its note; Whiplash-AMD's source and CNF's hook table in `W\ref\whiplash-v2.0-20261206\`, UNTRUSTED, read only). The stride-4096 pattern and the record shape should single out one function. Say for each candidate: address, bytes, why it writes a view record.
2. If reading does not settle it: add, behind the same switch value `count+trap` (new, off by default, diagnostics), a bounded writer capture: for at most N (default 64) missed slots per run, protect the 4 KiB page of the NEXT slot in the observed stride once, take the first write fault, record the faulting instruction address (module + offset) and thread, restore the protection at once and let the store proceed; print each distinct instruction address once with a count. Name the contract rules this touches (fault paths the title can observe: CP / MEM; say SILENT where they are) and keep it out of every path when the value is not set. If you judge the capture unsafe on these pages (write-watched, aliased), say why with the label and stop at step 1.
3. Hook what you find the same way as the six stores (verify bytes, all-or-none per group, refuse with a clear line), or as an extra import if it is a library call. The line gains a class for it; MISSED must then be explained per writer.
4. Must-fail test for each new mark path, module tests only through the lock.

## The ONE run arm you hand back
Switches + the exact lines that answer "is MISSED now ~0, and which writer was it". Also say what a live compare-at-store stage still needs once MISSED is 0 (from DESC-MARKS-2 sec. 3), in five lines at most.

Hand-back as in the common brief: branch queued on the merge train (`--owner DESC-MARKS-3`), `W\notes\current\DESC-MARKS-3.md`, one WORKBOARD line (shell `>>` only), final message in plain words, target dir deleted.
