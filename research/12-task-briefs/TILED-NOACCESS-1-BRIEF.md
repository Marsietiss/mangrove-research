# TILED-NOACCESS-1 brief (ARCH-4, continues ARCH4-IMPL-1). No game launch.
Role: difficult implementation, Opus. One task. Do the work yourself: no sub-agents.
W = W. Read first: W\CLAUDE.md, W\AGENTS.md,
W\CONDUCTOR.md (whole; the LAST TWO sections are the user's binding conditions for this work, verbatim), W\notes\process\RESTART-0830-COMMON.md,
then W\notes\current\ARCH4-LEDGER.md (all), W\notes\current\ARCH4-IMPL-1.md, and the diff of max/arch4-impl 554f6e0fd (worktree W\build-arch4-impl).
Sources to use, in order: code graph (graphify), kit graph + MEM contracts (W\docs\contracts; MEM-A5/A13/A15/A16/A22, WT rules), Exa only for
Windows facts (placeholder / section view protection, what a GPU import or kernel write does at a PAGE_NOACCESS view). Name the rule each claim keeps.

## The question (user): can `tiledalias` keep the console-inaccessible tiled views at PAGE_NOACCESS for good,
instead of leaving them writable and unguarded? Then no re-arm is ever needed there, and ANY access (read or write) through
such a view faults = a live contract-breach detector that needs no census.

## Task
1. INVENTORY, with file:line and the configuration that reaches each (reachability rule): everything of OURS that reads or writes through
   a tiled-heap view's own address: refresh / window copies and takes, texture and tile readers, copy-back landings, texture read-backs,
   DirectStorage and other kernel writers (a kernel write to NOACCESS fails with an error, it does not fault: say how each is caught),
   GPU imports / heap twin / unified back / BAR windows that open or import that address range, page-mapping copy handling, debug and
   census readers. For each: can it use the pool (writable) alias or the section page instead (inplace::Views / the physical-backing
   record), at what cost; or does it need that exact view (then why: label I_Lim / U_Lim / H_Lim with evidence).
2. VERDICT in the note: feasible / feasible with rerouting (list) / not now (labelled, with the reopen budget). Do not rest any part of it
   on "zero stores observed in the route-off census": that is supporting evidence only (user).
3. If feasible, BUILD it as a separate switch value so each piece is judged alone: VICTORY_SEM_ROUTE=tiledalias (as built),
   `tilednoaccess` (tiled views held NOACCESS; our readers rerouted to a legitimate alias), and the hot-pool step (O-2) under its own
   value `hotpool`, independently switchable, default all off, off = byte-identical. Requirements:
   - legitimate writable aliases stay accessible AND tracked exactly as today;
   - the fault path for an unexpected access through a NOACCESS tiled view: count it as a contract breach, RESTORE COHERENT TRACKING FIRST
     (demote the record, bring the view's bytes up to date, guard / open as the old path would have), THEN let the access proceed; never
     silent, never a lost or stale byte; reads and writes both;
   - failed kernel writes (no fault) get the same treatment or a named, counted refusal;
   - admission line: every tiled view in exactly one category, unaccounted 0, positive control planted in the shipping configuration;
   - tests with must-fail cases on real section views: title store through a NOACCESS view (bytes land, tracking coherent after), title
     read through it (sees current bytes), our writer through it, a kernel-style write; mutations for each.
   If O-2 is not ready to build, leave `hotpool` as a named, refused value and say what it waits on.
4. Say what MAX's runs must read for each value alone and combined (lines, expected counts, the ms that would fund or park each).
Worktree: continue in W\build-arch4-impl on a new branch max/tiled-noaccess from max/arch4-impl. Cargo only through W\tools\lock.cmd.
Hand-back: merge train add (then run `merge_train.py status` and confirm your entry is listed), note W\notes\current\TILED-NOACCESS-1.md,
ledger sections 2-3, one line appended to W\WORKBOARD.md (not UTF-8: shell `>>` only). Final reply short, with what is NOT verified.
