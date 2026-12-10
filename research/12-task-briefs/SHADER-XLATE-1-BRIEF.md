# SHADER-XLATE-1 brief (Sonnet 5.5, routine investigation + one small offline tool). No game launch. No sub-agents.
W = W. Read first: W\CLAUDE.md, W\AGENTS.md, W\CONDUCTOR.md
(end: "PRIMARY OBJECTIVE", "Revised research priorities"), W\notes\process\RESTART-0830-COMMON.md, then W\notes\current\NATIVE-RANK-1.md whole.

QUESTION. The card is busy ~26 ms a frame; ~21 ms is the title's own shader programs as OUR translator emits them (compute ~12, draws ~9;
MEASURED by card times). Budget 16.7 ms. NATIVE-RANK-1 could only GUESS (10-15 ms) how much is overhead our translation adds; not measured:
software page-directory / address translation per shader memory access, added bounds checks, emulated 64-lane wave operations, integer paths.
Per-program replacements (CNF's; owner RT-CUBES-1) remove it one program at a time; a translator-level fix removes it everywhere.
Establish, with numbers, how much of the hot programs' cost is translation overhead and which translator changes would remove the most.

TASK
1. How the translator (crates victory-shader, victory-pipeline; code graph first: graphify-code MCP or `graphify explain "<path>::<symbol>"
   --graph W\docs\graph\src-current\graphify-out\graph.json`; anchors W\docs\anchors\CODEBASE_MAP.md, VICTORY_FLAGS.md for SHADER_* switches)
   turns a console program into the host program: where it inserts address translation for buffer / memory accesses, bounds or clamp code,
   wave-op emulation, format conversions, loads of our own tables. Each construct: file:line, cost per use (instructions, memory loads,
   dependent fetches).
2. A small OFFLINE counter (test or bin in your own worktree: `git -C W\ext\VIctory worktree add W\build-shader-xlate -b max/shader-xlate
   integration`; nothing in the product path changes) that for a program hash runs the translator on the cached console program (cache /
   dump locations: W\docs\FIND.md, the rig's cache folders) and prints total instructions, memory accesses, and per inserted construct its
   count and share; where loops mislead static counts, say so and count the loop body. Run it for the top 10-15 programs by card ms in
   NATIVE-RANK-1.md (1f1fbd86759b3da2 first), and the trace-family programs if cheap.
3. Table per program: card ms, instructions total / ours, memory accesses total / through our address translation, wave emulation sites,
   ESTIMATED share of its card ms that is ours (GUESS + reasoning), and what would MEASURE it (e.g. one program patched to skip translation
   where the address is provably inside one buffer, as a card-times A/B behind a switch for MAX).
4. Rank translator-level changes by expected card ms over all hot programs (resolve address translation once per dispatch / buffer instead
   of per access; prove-in-range removal of bounds code; native wave ops where the lane count allows; hoisting table loads): what the title
   can observe (should be nothing: say why or name the risk), work size, limit class H_Lim / I_Lim / U_Lim with evidence (default I/U),
   judged history (grep W\WORKBOARD.md + W\archive\workboard\WORKBOARD-*.md for SHADER_OPT, peephole, THIN_PEEPHOLE, wave, any switch you
   propose). Do NOT build a translator change (a tiny safe one may be given as a patch in the note, not merged).
Kit (graphify-kit, GDKX 10.0.26100.9661) only for what the console guarantees about shader memory access, own words. Exa only for host
shader-compiler facts. Say which sources you used. Cargo only through the lock (it queues behind MAX's run gates).
Hand-back: note W\notes\current\SHADER-XLATE-1.md; one line appended to W\WORKBOARD.md (not UTF-8: shell `>>` only); tool committed on
max/shader-xlate, queued on the merge train only if it touches nothing in the product path. Final reply short: top rows of the table, the
overhead share with its label, top 3 translator changes with expected ms, the A/B that would measure it, what is NOT verified.
