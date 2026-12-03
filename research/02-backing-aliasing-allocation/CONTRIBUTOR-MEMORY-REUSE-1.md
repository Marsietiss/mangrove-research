# CONTRIBUTOR-MEMORY-REUSE-1: independent hardware corroboration of the ordering defect (2026-12-02 22:1x)

A contributor (lxcky77, shared fork `chezzuss/friend/lxcky77-zerocopy-*`) is working the same
problem. Watch armed on those refs (Monitor, 60 s poll, new/changed heads reported). Their
status note, and what each part maps to on our side:

## Their finding (their words, paraphrased; label MEASURED for the hardware test)
1. Memory reuse is the main risk to rendering correctness.
2. A hardware test showed `CopyBufferRegion` reads the source data WHEN THE COMMAND EXECUTES.
3. If the game has already been told the operation is complete, it may overwrite the region
   before the GPU reads it; the GPU then reads the NEW bytes for the EARLIER command.
4. A control test using a separate CPU-side copy preserved the expected bytes.
5. The code has a strict check for `VICTORY_L0_EPOCH_CLASS`, but the check is OPTIONAL.
6. Still to determine: WHICH SIGNAL allows the game to reuse each region during gameplay.
7. In one session parts of the road surface showed stale data. Whether an overwrite caused that
   visual defect is UNCONFIRMED.

## Mapping to our verified Lean defects (LEAN-REFUTE-USER-1.md)
| their point | our item | label |
|---|---|---|
| 2, 3 | F2/F5: completion told before consumption is the hazard; `canaryTrace` / `doneBeforeReadTrace` already model it, but `legalWriteTrace` wrongly called the same ordering legal | MEASURED (their card test + our card canary agree) |
| 4 | F6: the snapshot route needs a CREATION mechanism. Their control is a real separate CPU-side copy; our Lean `snapshotTrace` sat on a zero-initialized backing with no creation event | MEASURED control, model gap I_Lim |
| 5 | F7: coverage cannot imply prevention without a mechanism. The mechanism exists in code (`VICTORY_L0_EPOCH_CLASS` strict check) but is OPTIONAL, so it is not enforced. That is exactly the missing dischargeable hypothesis | CODE, I_Lim |
| 6 | F8: `conjecture_relevant_done` was vacuous (`exists p : Prop, p`). Their question is the concrete content it should have had: which signal authorizes reuse of THIS region | U_Lim, OPEN |
| 7 | road stale data: cause UNCONFIRMED. Do not attribute it to overwrite | U_Lim |

## Two candidate causes for the road stale data, keep them separate
- Candidate A (theirs, unconfirmed): premature completion -> title reuse -> the card reads new
  bytes for an earlier command.
- Candidate B (ours, CONFIRMED BY CODE in RING-PUTBACK-1.md): with L0 on, the landing writes
  stale bytes back over newer title writes (0.02-0.06 MB/frame put back into a GPU-RO ring that
  should put back 0). This is a lost-title-write mechanism, not a read-too-early mechanism.
Neither is proven to be the cause of that session's road picture. Do not conflate them, and do
not claim either is confirmed as the visual cause.

## What this changes for the formalization
- The ordering requirement now has independent hardware corroboration, not just our canary.
  The core revision's `t_submit <= t_consume <= t_done` is the property their test exercises.
- F8's replacement must state the RELEVANT-DONE question concretely: a signal authorizes reuse
  of a given source only if it is caused by consumption of that source AND the title actually
  keys reuse on it. Which signal that is during gameplay remains U_Lim and OPEN.
- F7's mechanism hypothesis should name the optional strict check as the candidate mechanism,
  and note that OPTIONAL means not enforced, so coverage alone does not prevent reuse.
- The separate-CPU-copy control is evidence the snapshot route preserves bytes, but it is a
  CONTROL, not a proof that our snapshot creation is correct. F6 still stands.

## Verification level (LEAN-VERIFICATION-LEVELS-1.md)
Their hardware test is L6 evidence for the live-read assumption on the tested hardware. It does
not establish L5 (our Rust preserves the guarantees). Our formalization still establishes at
most L1-L4. No verified implementation is claimed.

## Rules kept
No port plans or technique details posted to any upstream issue. Nothing pushed. The watch is
read-only. Contributor ideas are re-implemented behind a switch, never merged; credit lxcky77
for `friend/*` work.
