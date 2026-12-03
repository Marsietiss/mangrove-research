# Refute 1 of COPYUP-SECTION-1.md (sampled blocks), saved by MAX from the agent's hand-back (2026-12-01 ~09:09)

The agent said it wrote this file, but it was not on disk; this is its message, not checked again by MAX.

VERDICT: COUNT ONLY, and only a changed C0. C1 waits for it. b5 as written = DO NOT BUILD.

- P0-1 (CODE + MEASURED): merge_under_writes is missing from the design. It asks the guard and reads title memory live, 201-254 x 64 KiB pages a frame at both spots, with no copyup_count hook. ABA comes back there (v2 read and sent, v1 stored back, sample equal, card keeps v2). Fix: read the mirror, or demote at declaration. Fails first: T-U1.
- P0-2 (CODE host.rs 13384-13393, 11179-11222): "one sample per submission" is stale after a step of ours or a landing inside that submission. Fix: key on an asking generation; standing=false never reuses. T-U2.
- P0-3 (CODE): eligibility flips after promotion (declare, landing, lazy page) and nothing demotes; a same-value store after the tell is lost. Fix: demote before the declaration is visible. T-U3. The lazy lock order is a GUESS.
- P0-4 (CODE, watch.rs ask_rest / note_found): the number is drawn before the compare; a reader with a later number misses the note if it does not wait on the slot lock. Fix: draw it at the note; T3 needs that control.
- P1 arithmetic (DERIVED): D cancels, samples = events / f (2.3-5.8 ms for 70 %). D=12 is impossible (216 events; GUARD_REST 3 ms caps an address-block at about 9-13 a frame), so C0's top-24 >= 60 % is near unreachable by address. Read saving overstated (0.9-1.3, not 2.2-3.3), the T->M copy (0.4-0.9) is missing. Prepare-side net about -2.7..+2.6 ms before exclusions; frame about 0 (GUESS).
- P1 eligibility: 220-235 page-looks a frame under declared writers against 430-475 faults; the 174 MB heap is declared written whole; lists in the air peak 149.7; LAZY_LAND=1. B2 likely missed.
- P1 also: never-published blocks defeat nothing_new; alias state; remap during the compare; C1's "nobody told" is blind and racy.
- P2: the book keys by virtual block and pools 40 frames; its stated "armings not recorded" limit is wrong (watch.rs 4069).
- NOT BROKEN: 3-65 existing views, ABA when every reader takes M, late fault, kernel / DirectStorage by value (not traced), demotion order, 4 MiB mirror, the dead list, lxcky77's post-submit leak.
- NEXT, cheapest first: (1) existing logs: merge_under_writes pages against faults, stop if >= 40 %; (2) C0 with section + offset folding and an eligibility flag, per frame, LAZY_LAND=1; (3) C1 only if both pass.
COPYUP-SECTION-1.md: C0 MEASURED: DEAD (top 24 blocks 6-7 % of faults, needs 60 %).
