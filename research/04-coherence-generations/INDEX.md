# Files in research/04-coherence-generations

Listing only (title = first heading of the note). Evidence status is summed up per topic in the root README;
inside each note its own labels apply (KIT / MEASURED / CODE / EXA / GUESS; H_Lim / I_Lim / U_Lim).

| file | source last changed | title | redactions |
|---|---|---|---|
| [GUARD-PARTS-REFUTE-A.md](GUARD-PARTS-REFUTE-A.md) | 2026-12-03 16:53 | GUARD-PARTS-REFUTE-A: independent refute of WRITER-HOOKS-DESIGN-2, lens = contract and DATA LOSS | - |
| [GUARD-PARTS-REFUTE-B.md](GUARD-PARTS-REFUTE-B.md) | 2026-12-03 16:52 | GUARD-PARTS-REFUTE-B: independent refute of WRITER-HOOKS-DESIGN-2 (cost, evidence, and whether the tests can fail) | - |
| [GUARD-WRITTEN-1.md](GUARD-WRITTEN-1.md) | 2026-12-03 00:22 | GUARD-WRITTEN-1: why the guarded path calls ~20.6 MB/frame of site 0x500000000 "written" (performance track, read-only) | - |
| [MAX-ALIASFAULT-1.md](MAX-ALIASFAULT-1.md) | 2026-11-30 09:03 | MAX-ALIASFAULT-1: aliased write faults and the guards' lock (stage: design) | kit-path=6,personal=1 |
| [MAX-ALIASPROTECT-1.md](MAX-ALIASPROTECT-1.md) | 2026-11-30 09:40 | MAX-ALIASPROTECT-1: aliased blocks change protection outside the guards' lock (#3760, ported by hand) | kit-path=3,personal=1 |
| [MAX-EPOCHS-1.md](MAX-EPOCHS-1.md) | 2026-11-30 14:38 | MAX-EPOCHS-1: lock-free WRITTEN_EPOCHS (port of trustno1-coder #3756) | kit-path=3 |
| [MAX-GDKX-TRACKING-1.md](MAX-GDKX-TRACKING-1.md) | 2026-11-30 00:00 | MAX-GDKX-TRACKING-1: which title writes need tracking at all (question B) | kit-quote=1,kit-path=30,personal=2 |
| [ONDEMAND-ALIAS-1.md](ONDEMAND-ALIAS-1.md) | 2026-12-01 18:30 | ONDEMAND-ALIAS-1: upstream #4526 alias-unmap hole vs ours (read only, 12-01) | - |
| [READ-CENSUS-1.md](READ-CENSUS-1.md) | 2026-12-02 12:57 | READ-CENSUS-1: a live census of our own title-memory readers (VICTORY_READ_CENSUS) | - |
| [READ-CENSUS-REVIEW-1.md](READ-CENSUS-REVIEW-1.md) | 2026-12-02 13:05 | READ-CENSUS-REVIEW-1: independent review of VICTORY_READ_CENSUS | - |
| [READCOUNT-1.md](READCOUNT-1.md) | 2026-12-01 10:10 | READCOUNT-1: who reads the write-combined private heap on the CPU (Opus, 2026-12-01, documents only) | - |
| [READCOUNT-REFUTE-A.md](READCOUNT-REFUTE-A.md) | 2026-12-01 10:15 | READCOUNT-REFUTE-A: refute of READCOUNT-1.md, lens CONTRACT AND DATA LOSS (Sonnet, 2026-12-01, paper only) | - |
| [READCOUNT-REFUTE-B.md](READCOUNT-REFUTE-B.md) | 2026-12-01 10:15 | READCOUNT-REFUTE-B: refute of READCOUNT-1.md, lens COST, EVIDENCE, CAN THE TESTS FAIL (Sonnet, 2026-12-01, paper only) | - |
| [REFRESH-CAUSE-1.md](REFRESH-CAUSE-1.md) | 2026-12-03 12:26 | REFRESH-CAUSE-1: why each refresh read was made, what each cause costs, and who owned memory the title wrote while held | personal=1 |
| [REFRESH-PATH-1.md](REFRESH-PATH-1.md) | 2026-12-03 08:46 | REFRESH-PATH-1: the stale-page boolean, and the refresh reads by outcome | - |
| [REFRESH-WHO-1.md](REFRESH-WHO-1.md) | 2026-12-03 11:52 | REFRESH-WHO-1: who made the 64 KiB-only marks behind the unchanged refresh reads | personal=1 |
| [REFRESH-WHY-1.md](REFRESH-WHY-1.md) | 2026-12-03 11:38 | REFRESH-WHY-1: why an unchanged refresh byte was read | personal=1 |
| [STEP1-COUNT-BY-BLOCK-DESIGN-1.md](STEP1-COUNT-BY-BLOCK-DESIGN-1.md) | 2026-12-03 01:06 | STEP1-COUNT-BY-BLOCK-DESIGN-1: the count-first stage, reconciled to the shared/copied framing | - |
| [STEP1-RECHECK-1.md](STEP1-RECHECK-1.md) | 2026-12-03 00:52 | STEP1-RECHECK-1: independent re-check of the count-by-block design, revision 2 (new mechanisms only) | - |
| [STEP1-REFUTE-A-1.md](STEP1-REFUTE-A-1.md) | 2026-12-03 00:28 | STEP1-REFUTE-A-1: independent refute of the step-1 count-by-block design | - |
| [STEP1-REFUTE-B-1.md](STEP1-REFUTE-B-1.md) | 2026-12-03 00:28 | STEP1-REFUTE-B-1: attribution, cost, ownership and the build order | - |
| [TEX-GEN-1.md](TEX-GEN-1.md) | 2026-12-03 14:32 | TEX-GEN-1: texture generations, so the hash turn stops re-reading textures nothing wrote | personal=1 |
| [TEXGEN-FIX-1.md](TEXGEN-FIX-1.md) | 2026-12-03 16:11 | TEXGEN-FIX-1: the review's four P1 and the P2 control and cost, fixed (build-texgen2, max/texgen2) | personal=1 |
| [TEXGEN-FIX-2.md](TEXGEN-FIX-2.md) | 2026-12-03 17:01 | TEXGEN-FIX-2: the re-review's P1-B and P1-A, fixed (build-texcam, max/texcam) | - |
| [TEXGEN-REVIEW-1.md](TEXGEN-REVIEW-1.md) | 2026-12-03 15:40 | TEXGEN-REVIEW-1: independent review of TEX-GEN (3b69c2261 + 3a910d25e, max/count-batch) | - |
| [TEXGEN-REVIEW-2.md](TEXGEN-REVIEW-2.md) | 2026-12-03 16:26 | TEXGEN-REVIEW-2: independent re-review of the TEX-GEN fixes (max/texgen2, 684102ee1..3a6a75e23) | - |
| [WRITER-HOOKS-1.md](WRITER-HOOKS-1.md) | 2026-12-03 14:49 | WRITER-HOOKS-1: who writes the guarded blocks (stage 0, count only), and the hook design (stage 1, not built) | personal=1 |
| [WRITER-HOOKS-DESIGN-2.md](WRITER-HOOKS-DESIGN-2.md) | 2026-12-03 16:42 | WRITER-HOOKS-DESIGN-2: 4 KiB knowledge of which part of a guarded 64 KiB block the title wrote (stage 1 design, paper only) | - |
