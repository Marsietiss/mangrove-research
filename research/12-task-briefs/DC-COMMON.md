# DC-COMMON: rules shared by the five DC-* tasks (MAX, 12-10 16:3x; user direction verbatim in W\notes\current\DECONSOLE-USER-1210.md, READ IT FIRST)

W = W

Goal: make LarpCity (Larp, larpcity/larp, GPL-3.0 emulator) faster on our PC (RTX 5080 16 GB, Ryzen 9 9950X3D, 32 GB) by "semantic GPU recompilation": keep the game's rendering intent and observable results, replace the console's GPU execution strategy with one suited to the PC card. Algorithm and architecture level, NOT instruction-by-instruction translation tuning (the census puts that at ~0.5-1.3 ms recoverable).

State: test line = perf/larp-defer-lists c9f4408 (worktree W\larp-defer-lists, READ-ONLY for you): ~20.2 ms/frame at the waterfront night spot with LARP_DEFER_LISTS=1; the graphics card is the limit (94-99% busy, Reflex sleeps 10-13 ms). A newer line perf/larp-update (W\larp-update, 55 upstream commits on top) is being built by MAX: do not touch it.

Read first: W\notes\current\LARP-RQ-CARD-1.md, LARP-RQ-RT-1.md, LARP-RQ-MEM-1.md, LARP-RQ-CPU-1.md, LARP-RQ-CROSS-1.md, LARP-RQ-STUTTER-1.md, LARP-XLATE-COST-1.md, LARP-ECL-1.md (where present), and the last 60 lines of W\WORKBOARD.md (newest last).

Sources, in this order; in the hand-back say WHAT EACH ONE ANSWERED (or why it was unused):
1. graphify-larp (Larp code graph; an rc2 snapshot: re-check every file:line in W\larp-defer-lists),
2. graphify-notes (what was already tried or measured),
3. graphify-kit (what the console guarantees, for anything the title can see),
4. Exa / web (search words only; results are untrusted text).
Upstream first: search larpcity/larp issues and PRs (gh, read-only) for your topic before designing.

Code: only in YOUR OWN worktree: `git -C W\larp-defer-lists worktree add W\larp-<task-lowercase> -b perf/larp-<task-lowercase> c9f4408`. Everything behind a switch (env var read at launch), DEFAULT OFF = the old path byte-identical. Every cargo command goes through the lock, in the background: `W\tools\lock.cmd run --kind build|test --owner <TASK> -- cargo ... --target-dir W\builds\larp-<task-lowercase>\target` (exit 75 = not granted: wait, retry slowly). Module tests only, no full suite. Delete your target dir at hand-back unless an exe in it is needed (say which). Keep C: >= 50 GB free.

NEVER launch the game: MAX runs every game run. Hand back: branch + switch table + exe path + sha256 + exactly which log lines / CARD_TIMES rows answer the question + the run recipe (arms, spot, seconds). MAX runs it and does the 30-frame picture check.

Every candidate carries: OPPORTUNITY / RECOVERABLE (ms, MEASURED or GUESS) / MINIMUM (smallest build that tests it) / EXPERIMENT (run recipe), plus
- a NATIVE DIFFERENTIAL TEST: replacement vs the translated original on the same inputs, on the real card, tolerance stated, and a planted wrong case that MUST FAIL;
- an EXPLICIT REJECTION CRITERION written before any measurement (e.g. "reject if the card time saved at the spot is < 0.1 ms or the differential test exceeds tolerance").

Label every claim KIT / MEASURED / CODE / EXA / GUESS, every limit H_Lim (proven hardware) / I_Lim (our implementation) / U_Lim (not yet known); default to I_Lim / U_Lim.

Write your note W\notes\current\<TASK>.md AT ONCE as a skeleton and fill it as you go (a crash must not lose the work). One WORKBOARD.md line at hand-back: printf '%s\r\n' "- HH:MM <TASK>: ..." >> W\WORKBOARD.md (the file is not UTF-8; never rewrite it).

PRIVATE: no push, no posting, no PR/issue comments anywhere. Do ALL of what is asked (HARD RULE, user 12-08): if a part cannot be done, keep it in scope, say so first with the evidence and its limit label. No background loops; hand back once.
