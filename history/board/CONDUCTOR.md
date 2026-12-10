# CONDUCTOR: required read for whoever runs the project (user, 2026-12-01)

The refute step works; the user wants it used every time. It caught: six serious holes in the section-page design, the blind judge (N1) and two-holder hole (N3) in the private-heap design, the skipped-store and cached-load holes in REVISION 3, a fix-first verdict on land on demand whose own 24 tests passed, and wrong cost figures and missing must-fail controls in tonight's card tests.

## The loop (no build before step 3)
1. **Look first.** PROJECT.md, AGENTS.md, MAX-MORNING.md, the WORKBOARD tail, then the graphs (graphify-notes for the topic, graphify-code, graphify-kit) and Exa. Grep WORKBOARD.md and MAX-*.md for the switch or symptom before planning (check-judged-history).
2. **Design on paper, on the XGDK contracts** (user: the main thing): write the contract map first (rule id -> what the design does -> kept / SILENT / unproven + its test), with the console contract as question 1 (kit version recorded; say when the kit is silent). Label every statement KIT / MEASURED / CODE / EXA / GUESS.
3. **Refute, independently.** Two smaller models (Sonnet) with different lenses, in parallel, told neither the author's hope nor each other's work: (a) contract and data loss, (b) cost, evidence and whether the tests can fail. Each returns a verdict word (BUILD THE COUNT ONLY / BUILD WITH CHANGES / DO NOT BUILD), P0 / P1 / P2 findings with the concrete sequence and the smallest fix, and what it tried and could not break. Use a larger model only if the two disagree or one finds a P0 they cannot settle (user: two lower tiers first).
4. **Answer every P0 and P1 in the text**, with a named failing test each, before code. Repeat step 3 on a changed design.
5. **Build in one-commit stages**, behind a switch, off = byte-identical. One task per agent; the brief names the sources it must use; it hands back once and leaves no background loop (a resumed agent re-reads its whole history).
6. **Review the built diff independently** (not its author; agents' own "done" is not a review), then the MAX reads the diff before any run. Nothing that holds or stores game memory runs before this.
7. **Run**: GAME-LOCK on, recorder on, know which lines answer it, stop when answered. A test needs a case that **must fail**; a zero without one proves nothing.

## What the refuter must always be asked
- What state is the code in between these two steps, and who else can write it?
- Is the counter blind to what we fear (does it compare against something already changed)?
- Would the test pass if the claim were false? Where is the positive control?
- What is only measured in one scene, on one card, or on one driver?
- What is the cost in milliseconds against today's, not megabytes?
- **Does the claimed mechanism EXECUTE on the configuration the claim is about?** (reachability rule below)
- **Does a diagnostic zero mean no events, or no observation?** (vacuous-zero rule below)

## Reachability and vacuous zero (user, 2026-12-03): review standard, alongside both witnesses
The unifying principle, above every specific rule below (user, 2026-12-03):
**Absence of evidence must never be represented as evidence of absence.**
It has now been found at four layers: the formal model (invalid executions excluded by
construction), correctness instrumentation (an epoch-violation counter that could never
report a violation), performance instrumentation (fanout worker activity missing or
misclassified), and the regression gate itself (zero executed tests reported as clean).
The correctness case is the worst, because its zero reads as "no violations" and licenses
enabling a mechanism.

Three rounds of one design review exposed the same class, so it is a standard and not a
per-finding note. The design kept citing mechanisms that EXIST in the code but are not
EXECUTED in the configuration being evaluated. That is the architectural equivalent of a
vacuous Lean theorem: the statement is accepted because nothing ever exercises it.

The rule, in the user's words:
> Every claimed mechanism must demonstrate that it executes on the real configuration for
> which the claim is made. Every diagnostic zero must distinguish absence of events from
> absence of observation.

What this requires in practice:
- **For every cited mechanism**, name the exact site, WHICH configuration reaches it, and the
  DEFAULT value of every switch on that path. A cite without that is not evidence. Add a named
  test that fails if the site is unreachable in the default configuration.
- **For every counter that can read zero**, say whether zero means no events or no observer,
  and give a positive control that provably fires in the SHIPPING/DEFAULT configuration, not
  only under `cfg!(test)`.
- The dangerous case is a counter whose zero would be read as "safe to enable": a broken
  observer produces exactly the result you want to see. Zero would-fire events look like
  justification for turning the mechanism on, when the observer was never armed.
- Known instances of the class, as templates: a fence resolution cited at the publish site
  while the split switch defaults off so the default path assigns the fence elsewhere; a
  would-fire counter whose reader is set only under Live mode plus a guarded-all precondition
  the count arm does not meet; thread-local census state not inherited by fanout workers, so
  the instrument counts part of the workload and stays green.
- This applies to production instrumentation exactly as the both-witnesses rule applies to
  formal proof: a reachable satisfying witness AND a well-formed violator, and a run with no
  attempted violation is NOT EXERCISED, never a pass.

## After a verdict
Record it in the design file (verdict, P0/P1, fixes), one WORKBOARD line, correct anything already posted, and say plainly what was not checked.

## Agents at once (user, 2026-12-01 05:15): at most 9, split by model
- At most **1 Fable** and **3 Opus**; the rest **Sonnet**. So up to 9 Sonnet, or 1 Fable + 3 Opus + 5 Sonnet, or fewer.
- Contract work and refuting a design = Opus (within the 3). Fable = one rare large review or design whose miss would cost a subtle bug. Code, card tests, scouts, maps = Sonnet first; larger only after a smaller one failed.
- Agents already running when the split was set are left alone; new ones count against it. Say count and model when launching.

## Architectural advancement directive (user, 2026-12-03 18:1x): standing rule
The objective is architectural breakthroughs, not only optimizing the existing architecture.
- **Parking policy.** A failed implementation does not disprove the architectural objective. A correctness blocker creates a research obligation, not a reason to abandon the mechanism. An uncertain benefit earns a bounded prototype, not indefinite postponement. Savings estimated under the current architecture are NOT a ceiling for a different architecture.
- **Every refute that recommends parking** must classify the reason as one of: (1) fundamental hardware limitation, (2) implementation limitation, (3) insufficient measurement, (4) unfavourable economics under the current implementation, (5) actual architectural impossibility. For 2-4 it must name the smallest alternative implementation or experiment that could change the verdict. Reject the broken mechanism, not the research direction. (Maps onto H_Lim = 1/5 only when proven; I_Lim = 2/4; U_Lim = 3.)
- **Experimental freedom.** Experiments may be built on isolated branches, off by default, without every production admission gate first. Correctness gates stay mandatory for PRODUCTION admission; they must not block controlled experiments that are needed to establish correctness.
- **Research allocation.** About 25% of agent capacity goes to high-risk, high-reward architectural work (explore alternatives, build prototypes, challenge assumptions), independently of incremental wins; those agents are not expected to deliver production-ready wins.
- **Success criteria.** Credit, besides ms saved: elimination of whole categories of runtime work, removal of architectural constraints, demonstration of previously unestablished hardware capabilities, mechanisms that enable later optimizations. Prefer eliminating a subsystem's reason to exist over optimizing it indefinitely.

### Redundancy is not a ceiling (user, 2026-12-03 18:4x)
A census that shows redundancy (e.g. ~95% of ~1 GB/s copied is unchanged) establishes redundancy, not recoverable frame time, and never a ceiling. Keep three approaches apart: (a) compare-then-copy (still reads the bytes to decide; may genuinely save little), (b) writer-aware tracking (knows what changed without scanning), (c) canonical shared backing (no separate copies to synchronize). A small saving for (a) parks (a) only. Do not optimize the comparison; eliminate its necessity. Credit removed machinery (shadows, guards, compares, sends, merges), not only ms. Reject mechanisms where warranted; preserve the objective.

### Skunk Works workflow (user, 2026-12-03 ~19:1x)
Prototypes: hypothesis -> implementation -> experiment -> verdict. Four steps, not four departments. An experimental correctness check (off by default + a canary) answers 'is it worth pursuing'; production verification (refutes, reviews, Lean/Verus, contracts gates) answers 'is it safe to rely on' and applies only when a mechanism becomes a default. Never impose the second standard before the first question is answered. No design doc, refute round or census before a prototype's first build and run.

### Execution mode and exploratory benchmarking (user, 2026-12-03 ~19:0x, standing)
- Goal = measurable performance improvement. Every report carries measured frame times from completed experiments, or a specific blocker that needs the user. No explanations of why results cannot be obtained.
- No recursive reviews, redundant censuses, infrastructure expansion or coordination tasks. NOT a research freeze: ARCH prototypes (skunkworks) stay priority; build and test novel mechanisms instead of evaluating whether to build them. Do not let skunkworks become bureaucracy works.
- Simplest benchmark that gives comparable results; manual operation is fine. Do not wait for freecam, perfect camera control, automated trimming or a merged recipe. If the merged exe blocks, test the existing exes separately.
- STOP BENCHMARKING THE BASELINE. Reuse the current baseline across compatible experiments (now: 36.5 ms @ 6877 draws, split 20261203-185018, memory-pressured, provisional). Run each candidate ON once. Large difference -> pursue at once. Within noise -> repeat only if the mechanism is worth it. No automatic control retries; no additional controls unless the user asks. ABAB and repeated controls only for final production admission.
- Do not require ideal conditions for exploratory evidence; report results with their limitations.
- Memory pressure is part of the problem being solved: a change that lowers RAM use and so improves performance is a legitimate improvement, not a confound.
- Keep the correctness canary. Failed experiment = one board line, then the next executable experiment; no automatic new investigation.
- Agents: no polling loops; blocked agents hand back their work.

## (WITHDRAWN 2026-12-10, kept as history) CONFIDENTIALITY (user, 2026-12-03 ~22:3x, standing, overrides earlier publishing habits)
All architectural research is STRICTLY PRIVATE until the user explicitly clears a named item for publication.
Private = zero copy / L0 direct reads / read leases / ARCH-1 canonical backing / ARCH-2 parts / physical-backing coherence and write generations / ring work / copy-back elimination / BAR / formal contracts and Lean models / benchmark results / WORKBOARD, CONDUCTOR, MAX-*, HANDOFF-*, CODEX-*, agent notes / run logs.
- No push of research branches or docs to ANY public place (GitHub Marsietiss/Mangrove and its forks, the CodeFloe Mangrove mirror, releases, gists). Public Mangrove gets only user-cleared GPL feature/fix lines.
- No PR/issue comments, Discord pastes, shared docs or artifact links carrying research or numbers. (Overrides 'upstream reports welcome' and 'git replies at will'.)
- Private places only: Chezzuss/VIctory (private), CodeFloe Marsietiss/VIctory (private), local worktrees.
- Every agent brief says: PRIVATE, no push, no posting.
- Public GPL obligations stay: anything already released keeps its source and attribution.
