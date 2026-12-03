# LEAN-SWARM-1: the formalization runs the same loop as a design (user, 2026-12-02 21:4x)

User: "we need more than one lean writer you know, the same structure as we use with designing."
So the Lean work is no longer one writer. It mirrors CONDUCTOR.md steps 2-7.

## Model catalog note (environment fact, not a choice)
`sonnet` / `opus` / `fable` are NOT in this environment's delegate catalog. Launching with
`model: sonnet` failed three times with `InvalidParameter: Model not exist`. The only enabled
provider (claudeAgent) offers `qwen4-max` (capable tier, effort option) and
`deepseek-v4.1-flash-1017` (smaller tier). CONDUCTOR's tier rule is mapped onto those:
smaller tier for the two independent refuters first, capable tier for writers and for the
final independent review, escalation to the capable tier only if the refuters disagree or
find a P0 they cannot settle. Said plainly to the user, not switched silently.

## Partition (no two agents write the same file)
The shared core `W\lean\ZeroCopy.lean` is owned by the running ordering-revision delegate
(29043cde). It is READ-ONLY for the three new writers. Each writer got its own full copy of
the Lean project so their `lake build` runs cannot race on `.lake`:

| writer | own project | deliverable (one new file) | scope |
|---|---|---|---|
| W1 | `lean-w1` | `lean/ZeroCopy/Ordering.lean` | submit / consume / done as INDEPENDENTLY ordered events; prove `t_submit <= t_consume <= t_done` from named visibility / ownership / lifetime hypotheses; `ordering_not_from_bytes` independence counterexample; must-fail mutants (`t_consume < t_submit`, `t_done < t_consume`); a vacuity guard (a well-typed flight that VIOLATES the ordering) |
| W2 | `lean-w2` | `lean/ZeroCopy/Regression.lean` | concrete executions A, B, C: accept A and B, reject C EVEN THOUGH C's delivered bytes are correct (`regression_C_bytes_correct` + `regression_C_rejected`); positive controls (mutant of A/B that must be rejected, mutant of C that must be accepted); separation theorem both directions; four property families kept distinct (Visibility, Race-free outcome, Completion safety, Internal correctness) |
| W3 | `lean-w3` | `lean/ZeroCopy/Limits.lean` | axiom census STANDARD / H_LIM / OPEN; dependency firewall (core PB-18 results must not depend on `sorryAx` or `pb13_h_lim`); PB-13 H_Lim isolation; I_Lim modelled as a PARAMETERIZED HYPOTHESIS discharged by a concrete implementation term (never an axiom of impossibility); U_Lim as labelled `conjecture_*` with sorry; census canary controls (`audit_canary_open`, an H_LIM stub) so the audit itself can fail |

Every writer: machine-check (`lake build` + `lake env lean lean/ZeroCopy/<Name>.lean`, exit 0),
`#print axioms` at the end of the file, no cargo, no game, no background loop, hand back once,
no kit text, no game/console names, no em dashes, claims labelled KIT / MEASURED / CODE / EXA / GUESS.

## The loop after the writers hand back
1. Merge the three modules plus the revised core into ONE lake project (`W\lean`), wire imports.
2. Refute INDEPENDENTLY, two smaller-tier agents in parallel, different lenses, told neither
   the authors' hope nor each other's work:
   (a) contract and data loss: does the model actually encode revised PB-18, can a lost title
       write through, is byte equality substituting for ordering anywhere;
   (b) evidence and can-the-test-fail: are the regressions able to fail, where are the positive
       controls, is the ordering theorem vacuous by construction, does `sorry` / an axiom hide
       the hard part.
   Each returns a verdict word, P0/P1/P2 with the concrete sequence and the smallest fix, and
   what it tried and could not break.
3. Answer every P0 and P1 IN THE TEXT with a named failing test each, before more code.
   Re-refute a changed design.
4. Machine-check the merged project: `lake build`, `lake env lean Audit.lean`, exit 0, census
   shows every shipped theorem STANDARD except the single H_Lim axiom and labelled conjectures.
5. Independent review of the merged diff (not its author), then MAX reads it.
6. Ship to public Mangrove `zero-copy` (user already OK'd shipping the Lean).

## Status
W1 / W2 / W3 launched 21:4x on qwen4-max. Ordering-revision delegate 29043cde and settle-cure
delegate 9aea5522 still running. Nothing merged, nothing shipped yet from this swarm.
