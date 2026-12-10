# PHYS-RECORD-1 brief (ARCH-4 scope, not a new division; user 2026-12-06). No game launch.
Role: architecture and difficult implementation, Opus 5.5. One task. Do the work yourself: no sub-agents.
W = W. Read first: W\CLAUDE.md, W\AGENTS.md,
W\CONDUCTOR.md (whole; "Cheapest valid route", "Admission breakdown", "Memory research divisions", "PRIMARY OBJECTIVE"), then
W\notes\process\RESTART-0830-COMMON.md (lock for cargo, merge-train hand-back, labels, output).

## The user's directive (verbatim, 2026-12-06)
"Both mysteries have been solved in the same run, and they point to the same architectural weakness: tracking virtual addresses instead
of physical backing. [...] The canonical identity should be the physical page, not the address through which it happens to be accessed.
Rather than independently fixing GUARD_HOT's alias exclusion and ARCH-4's classification, establish a shared physical-backing record that
contains: every virtual alias of the backing; its known CPU and GPU consumers; its modification and ownership state; its selected memory
route. Both mechanisms could consume that information without independently reconstructing it. That doesn't mean Windows protection calls
disappear. Each relevant virtual mapping may still require protection changes. But the tracking, classification and routing decisions need
not be duplicated. I'd keep this scoped to the existing memory infrastructure, though. Do not spawn ARCH-5. Native RT remains the priority,
and this work should justify itself with measured savings."

## Evidence (run 20261206-110408, exe integration ca38679d9, FAST + SEM_CENSUS=1 + GUARD_HOT=c8, helipad pose; W\rel045-dev2-check\cause-b1-rev\bvh-runs\)
- `UMA-HOT-GATE-1 admission`: eligible_hot_blocks=84 = admitted 0 + excluded_by_other[alias_rearm=84], unaccounted 0, sum_check ok
  (gate: watch.rs ~5686-5717: OPEN_ONE_VIEW opens only view A; the copy asks view B, whose protected-branch asking re-arms A; hot::decide
  is reached only for the asked block). Note W\notes\current\UMA-HOT-GATE-1.md.
- `semantic census consumers`: refresh 16.46 MB/frame, 12.41 classed cpu-only; ask sites: heap buffer views (aside pass) 7.59,
  draw.rs:3036 4.33, draw.rs:6744 0.49; 11.12 MB of it "also shown at a noncoherent address" (a GPU-visible alias of the same physical
  page); copy kind window; only 3.90 MB from asks that reach the copy's end. Notes W\notes\current\ARCH4-CONSUMERS-1.md, ARCH4-SEMANTIC-1.
  Read the WHOLE run's lines (medians over the steady windows), not this one sample.
- Older work on the same idea, read before designing (do not redo): the section-pages / one-holder-per-physical-page design and its refutes
  (notes graph: "section holder", "one holder", skill names section-pages-one-holder / section-holder-s0-s3), holders.rs, shared.rs,
  alias_note / protect_alias in watch.rs, heap twin's part records, ARCH-1 canonical backing notes, W\notes\current\ARCH-PARKED-1.md
  (what was parked and why, with numbers), the contracts W\docs\contracts (MEM-A16 aliasing, MEM-A1/A3 pools, WT rules).

## Task
1. INVENTORY (code graph first): every structure today that keys memory state by VIRTUAL address or view (guards, write watch books,
   copies / windows / shadows, hot blocks, census classes, heap twin parts, ARCH-1/2 state), what each one reconstructs about aliases on
   its own, and where two of them disagree or duplicate work for one physical page. Name what already IS a physical-backing record and
   can be the base (do not invent a new subsystem beside an existing one).
2. COUNT STAGE FIRST (build it; switch VICTORY_PHYS_RECORD=count, default off, no behaviour change): per frame, by physical backing:
   distinct backings touched, aliases per backing, and the DUPLICATED work a shared record would remove, each as counts and measured ms
   where a clock already exists: askings / re-arms / protection flips caused only by an alias (GUARD_HOT's alias_rearm population),
   refresh bytes copied more than once for one backing in a frame (via different views), refresh bytes for a backing whose only change
   came through a view the consumer does not read, classification disagreements between aliases. Admission-breakdown rules apply
   (every candidate in exactly one category, unaccounted 0, positive control in the shipping configuration).
3. DESIGN (short, in the note): the shared record (aliases, CPU and GPU consumers, modification + ownership state, selected route) as an
   extension of the existing infrastructure; how GUARD_HOT's decide and the census / route selection would consume it; which protection
   calls remain per virtual mapping (the user: they do not disappear); contract map per rule id; route table with cost per frame in ms
   against plain COPY (the reference), not against MB avoided. Each limit labelled H_Lim / I_Lim / U_Lim.
4. Only if the count stage's numbers cannot be had without it, nothing more is built. The mechanism itself (record consumed by GUARD_HOT /
   routing) is built AFTER MAX has run the count stage and the saving is measured: say what number would justify it (ms/frame) and what
   would park it.
Worktree: `git -C W\ext\VIctory worktree add W\build-phys-record -b max/phys-record integration`. Tests: own module, with a must-fail case.
Hand-back: merge train (`python -I W\tools\merge_train.py add max/phys-record --owner PHYS-RECORD-1 --switch "VICTORY_PHYS_RECORD=count (default off)" --worktree W\build-phys-record`),
note W\notes\current\PHYS-RECORD-1.md, one line appended to W\WORKBOARD.md (not UTF-8: shell `>>` only). Final reply short: what exists
already, the counters built, what a run must read, the justification threshold, what is NOT verified.
