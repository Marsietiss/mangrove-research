# ARCH4-SCOUT + ARCH4-IMPL-1 common brief (user directive 2026-12-06). No game launch (MAX runs games). No sub-agents.
W = W. Read first: W\CLAUDE.md, W\AGENTS.md, W\CONDUCTOR.md whole
(especially: Cheapest valid route, Admission breakdown, Reachability and vacuous zero, Memory research divisions, Physical backing is the
identity, ARCH-5 sections, Revised research priorities, ARCH-2 funding rule), W\notes\process\RESTART-0830-COMMON.md (cargo only through
the lock, merge-train hand-back, labels, output format).

## The user's directive (verbatim)
"Launch a dedicated Fable agent for semantic memory opportunity discovery, working directly with the ARCH-4 agent.
The thesis is that ARCH-2 failed because discovering which bytes changed costs more than copying them. ARCH-4 may eliminate that discovery
cost by establishing which transfers are necessary through resource semantics, ownership and lifetime.
Discovery agent - ARCH4-SCOUT
- Identify the actual hot memory populations, allocation sites, resource consumers and submission boundaries responsible for expensive refreshes.
- Find places where title behaviour already provides sufficient information to avoid dirty tracking, version checks, protection operations or entire transfers.
- Investigate allocation, mapping, overwrite, discard, reuse, GPU ownership and synchronization semantics.
- Identify physical aliases so that multiple views of the same backing are not treated as independent resources.
- Rank opportunities by realistically removable CPU and GPU milliseconds, not just bytes.
- Provide the ARCH-4 agent with exact code locations, resource populations, contract guarantees and measured costs.
ARCH-4 agent - implementation
Consume the scout's findings and implement semantic routes for the highest-value populations. Coordinate with PHYS-RECORD rather than
introducing another independent tracking system.
Where semantic knowledge can replace ARCH-2's bookkeeping, investigate a lightweight selective-refresh route based on that knowledge. Do
not resurrect or tune the parked ARCH-2 implementation.
Coordinate with ARCH-5 so the remaining necessary transfers can use its accelerated copy engine.
The two agents SHALL communicate directly through a shared findings ledger, with discovery and implementation proceeding concurrently. Do
not wait for an exhaustive census before implementing a sufficiently supported opportunity.
Prioritize working code and measured frame-time improvements over additional architecture documents. Preserve the reference paths and
existing correctness gates. Do not displace native RT or native shader work.
The objective is to eliminate the need for expensive memory tracking wherever the title's semantics already tell us enough."

## Shared ledger: W\notes\current\ARCH4-LEDGER.md (format inside). It IS the communication channel: re-read it at the start of every work
step and before every hand-back; write questions in its section 2; do not wait for each other.

## State of the world (2026-12-06; exe = local branch `integration` in W\ext\VIctory, currently 658d2123e; benchmark pose = helipad,
W\tools-ab\pose-shop.json; reference plain FAST = 30.5 / 30.2 ms at ~5.15k draws; goal 16.67 ms, W\docs\contracts\FPS.md)
- ARCH-2 PARKED with numbers (W\notes\current\ARCH-PARKED-1.md, last sections): ON 36.1 vs OFF 32.4 ms at the helipad; its deferred reads
  removed 91% of whole-block reads and 20 MB/frame of copies and it was still slower: finding what changed cost more than copying it.
- Refresh cost, run 064336 (W\notes\current\UMA-POSITIVE-2.md sec. 1): summed CPU per frame in refresh jobs: taking the bytes 2.87 ms,
  refresh askings 10.74 ms, finding stale runs 1.65 ms, unattributed 14.08 ms; WALL 8.26 ms over 260 jobs / ~40 spreads.
- Census, run 20261206-110408 (W\rel045-dev2-check\cause-b1-rev\bvh-runs\; lines `semantic census` and `semantic census consumers`;
  notes ARCH4-SEMANTIC-1.md, ARCH4-CONSUMERS-1.md): refresh 16.5 MB/frame; classed cpu-only 12.4 MB = heap buffer views (aside pass) 7.6 +
  draw.rs:3036 4.3 + draw.rs:6744 0.5, of which 11.1 MB sits on physical pages ALSO mapped at a GPU-visible (noncoherent) address; copy kind
  "window"; only 3.9 MB from asks that reach the copy's end. buffer-no-uav 2.4, gpu-writable-no-buffer 1.8, uav-buffer 1.1 MB. Fresh XMem
  allocations per frame 0 (no per-frame discard boundary at this pose); map 40.7 / unmap 27.3 operations per frame.
- GUARD_HOT (UMA-HOT-GATE-1.md): 84 hot blocks (5.5 MB) eligible, 0 admitted, all excluded by alias re-arm (watch.rs ~5686-5717).
- COST COUNT under FAST (run 093656 off-count arm; ARCH2-V2-1.md): tens of thousands of version checks, ~9k protected pages, ~270 write
  faults, ~40 MB copied per frame.
- Sibling agents and their seams (read their notes when present; coordinate by ledger / WORKBOARD lines; never edit their worktrees):
  PHYS-RECORD-1 (W\build-phys-record, max/phys-record 5815ca5c6 queued: VICTORY_PHYS_RECORD=count; note PHYS-RECORD-1.md; brief
  notes\process\PHYS-RECORD-1-BRIEF.md) = the ONE physical-backing record (aliases, consumers, modification + ownership state, route).
  ARCH5-1 (W\build-arch5; note ARCH5-1.md) = the copy engine for the transfers that remain; batches by submission dependency + memory
  epoch. NATIVE-RANK-1.md = GPU-side ranking. HOST-RT-3 / RT-CUBES-1 / SHADER-XLATE-1 = native work, not to be displaced (runs and lock
  slots go to them first).
- Kit = GDKX 10.0.26100.9661 (graphify-kit MCP; own words only, never kit text in code / notes): what the console guarantees about
  allocation classes, GPU access flags, mapping, discard / overwrite, aliasing, synchronization. Contracts W\docs\contracts (MEM, WT, CP,
  LD, GX): name the rule kept / broken or SILENT (a SILENT rule needs the user's sign-off before title-visible behaviour changes).
- Judgement: wall / frame ms at the helipad against FAST, never MB avoided or summed CPU alone. Every mechanism: switch, default off =
  byte-identical; admission line (candidates = admitted + refusals by reason, unaccounted 0); a correctness observer with a positive
  control, or NOT OBSERVED said plainly; reference path kept.

## ARCH4-SCOUT (Fable 5.2; discovery; builds only count-only observers)
Work in passes, writing each opportunity into the ledger AS SOON AS it is supported (do not hold a batch):
1. From the runs and counters above, name the hot populations exactly (allocation site, class, size, refresh MB and askings per frame,
   which submission boundary forces the refresh) and their physical aliases. Start with the 12.4 MB "cpu-only under a noncoherent alias"
   population and the three ask sites; then buffer views; then textures / tiles; then copy-back.
2. For each, what the title ALREADY tells us that makes discovery unnecessary: e.g. a buffer the title only ever fills whole before a
   submit (overwrite semantics: transfer once per fill, no tracking); memory written once at load and never again (static: no guard at
   all); memory only the GPU writes (GPU-owned: no CPU->card refresh); ring / frame-temporary memory with a known lifetime (transfer
   exactly the range named by the draw); Map / Unmap or lock / unlock brackets that delimit writes (the unmap IS the dirty notice);
   title-side write-combined or no-read flags; reuse / discard calls. Prove each from our hooks' data (file:line) + the kit rule, and
   measure its share with an existing counter or a new count-only observer behind VICTORY_SEM_CENSUS (your own worktree:
   `git -C W\ext\VIctory worktree add W\build-arch4-scout -b max/arch4-scout integration`; own-module tests with a must-fail case; merge
   train: `python -I W\tools\merge_train.py add max/arch4-scout --owner ARCH4-SCOUT --switch "VICTORY_SEM_CENSUS (count only)" --worktree
   W\build-arch4-scout`).
3. Rank by removable ms (wall on the submitting thread, summed CPU, GPU), with labels; say what each removes (askings, version checks,
   protection flips, faults, transfers) in counts per frame.
Answer IMPL's questions in the ledger first at every pass. One WORKBOARD line per pass (not UTF-8: shell `>>` only). Final reply short:
the ranked list with ms and labels, what is NOT measured, which observers you added and what MAX's next run must read.

## ARCH4-IMPL-1 (Opus 5.5; implementation)
Worktree: `git -C W\ext\VIctory worktree add W\build-arch4-impl -b max/arch4-impl integration`. Loop:
1. Read the ledger; CLAIM the highest-value sufficiently supported opportunity (mark it). If the ledger is still empty when you start, do
   not wait: begin with the population already measured (12.4 MB/frame "cpu-only" refresh on pages with a GPU-visible alias, asked by the
   heap-buffer-view aside pass and draw.rs:3036 / :6744) and establish from code + kit what semantic route is valid for it; write your
   own finding into the ledger as an opportunity so SCOUT can check it.
2. Implement the semantic route behind `VICTORY_SEM_ROUTE=<list of route names>` (default off = byte-identical): the route decides from
   resource semantics / ownership / lifetime which transfers are necessary, with NO per-byte or per-part discovery. Where a selective
   refresh is still needed, drive it from the semantic event (unmap, fill, submit boundary), never from ARCH-2's part versions: do not
   resurrect or tune the parked ARCH-2 code. Take alias knowledge from PHYS-RECORD-1's record (read its note / branch; if what you need is
   not there yet, ask in the ledger and on WORKBOARD, and use the existing alias facilities meanwhile: no second tracking system). Leave
   the remaining transfers in a form ARCH5-1's engine can take (one request per necessary transfer with its backing, range, submission-
   dependency and epoch class): read ARCH5-1.md for its input shape.
3. Each route: admission line; correctness observer (sampled byte compare of the card copy against title memory at the submit boundary,
   with a planted-difference positive control) on by a check value of the switch; own-module tests with a must-fail case (the semantic
   assumption violated must be caught). Queue each solid route on the merge train (`python -I W\tools\merge_train.py add max/arch4-impl
   --owner ARCH4-IMPL-1 --switch "VICTORY_SEM_ROUTE=<name> (default off)" --worktree W\build-arch4-impl`) and log it in ledger section 3
   with what MAX's run must read; MAX runs it as a FAST arm at the helipad and writes the result into section 4. Then claim the next.
Working code and measured ms over documents: the ledger entry and a short note section (W\notes\current\ARCH4-IMPL-1.md) are enough.
One WORKBOARD line per route. Final reply short: routes built (switch, commit), expected ms with label, observers, what is NOT verified.
