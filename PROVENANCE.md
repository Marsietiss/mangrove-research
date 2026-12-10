# Provenance

Licences: research text CC BY 4.0 (attribution "Marsietiss and contributors"), code GPL-3.0-or-later
([LICENSE](LICENSE)). Public threads cited in the notes are linked in
[THIRD-PARTY-SOURCES.md](THIRD-PARTY-SOURCES.md).

This records what the notes and git history show. It is not a legal title search. "Independent" means developed in this
project's own work with no source found for the idea in the material read; it does not mean the code is free of VIctory:
**every implementation named here lives inside the VIctory code base and is GPL-3.0-or-later.** Upstream:
Marvisak/VIctory and its contributors.

Notes and many commits were produced by AI agents (Claude, Codex, other models) directed by the owner; commits mostly
carry the owner's account identity. Who holds copyright in that text and code is a question for counsel.

## Independent Mangrove research (ideas and analysis)

| component | origin | evidence | license |
|---|---|---|---|
| Per-consumer generation coherence; "dirty state follows the physical backing"; OPEN parts; close bump | Owner's model of 12-03, implemented by agents. Builds on VIctory's guard and watch code | board "21:1x / 21:2x / 21:3x"; 262946d03, f46c3199f; CODEX-ARCH2-EXPLODE-*, ARCH-2 | research text: CC BY 4.0; implementation: GPL |
| Direct-read lifetime and lease contract; fence-value let-go; retirement order | Owner's requirements 12-03, agents' implementation. The earlier idea of keeping heaps alive through the consuming flight is a contributor's (below) | board "21:4x / 21:5x / 22:0x"; 6bf276c59, 56ccff1a4 | text: CC BY 4.0; code: GPL |
| ARCH-1 canonical backing experiment | Own experiment on top of the L0 mechanism (which is not original, below) | ARCH-1; 6ca32e5f4..56ccff1a4 | text: CC BY 4.0; code: GPL |
| Card experiments (byte exactness, flight snapshot, store widths, races, part opens, write-combined costs) | Own tests and measurements. Some answer others' claims | CARD-CANARY-1, ZEROCOPY-C1, ZEROCOPY-PRIVATE-CARD, ZEROCOPY-WC, ZEROCOPY-GAP; c651a290e, c980b1ed0 | results: CC BY 4.0; test code: GPL |
| Zero-copy contract PB-1..22 and subsystem contracts | Own wording, written from platform documentation and the code. Mixed: some rules adopt others' priors (marked THEIRS) | contracts/; f3ba29f09 and later | see "Kit-derived" below |
| Lean models | Own formalisation | LEAN-*; 315d5d3c9, 1cad87cb7 | GPL-3.0-or-later (earlier revisions also went into a public GPL repository) |
| Verus verification of the L0 span gate | Own work on a function that is VIctory-derived code | L5-PB14-*; 8c2ad1e | GPL (harnesses in gpl/verus) |
| ARCH-1 B1 section-backed imports and the read-lease chain (import API choice, lease protection, overlap refcounts, per-view lookup, lease-before-record ordering) | Owner-directed agent work on top of the L0 mechanism (which is not original, below); reviews independent | ARCH1-B1-1, ARCH1-B1-LEASE-1, ARCH1-LEASEFIX-1, ARCH1-LEASE-LOOKUP-REVIEW, CODEX-B1-LEASE-1, CODEX-B1-REV-1; 4a7a9d50a..2a1859b7b, ca41eb564, 176eb3dc9; SYNC-2026-12-04 | text: CC BY 4.0; code: GPL |
| Central page-protection arbiter and direct prompt timing | Owner-directed implementation on the B1 lease line. The arbiter was exercised in gameplay. Prompt timing is an unbuilt follow-up. | `611cbbe04`, `ea55719cc`, CODEX-PROT-OWNER-HANDBACK-1, CODEX-B1-PROMPT-TIMING-1 | text: CC BY 4.0, code: GPL |
| FULL-ARCH-1 integration (12-05): title->mirror elimination (DNM), ARCH-2 ordering fixes, UMA levers, heap twin admission + Darner's sync timing (O1-O4), alias extra buffers, visual ports, OWN_CPUS default | Owner-directed agent work (Codex FA-INTEG, Opus agents) merged by MAX; Darner parts ported under GPL-3.0-or-later with credit | `95ed9599a` (patch), `548b5bba0`; CODEX-FULL-ARCH-2, DIRECT-NO-MIRROR-1, ARCH2-FIX-1, UMA-POSITIVE-1, TWIN-SYNC-1, GUARD-HOT-REVIEW-2; evidence/runs/FULL-ARCH-2026-12-05.md | text: CC BY 4.0, code: GPL |
| ARCH-2 version fast path (VERFAST) and its correctness-arm evaluator (positive judged count, NOT EXERCISED) | Agent work; reviews independent; the vacuous-pass fix verified and committed by MAX after the agent's usage limit | ARCH2-VERSION-FASTPATH-1, ARCH2-VERFAST-REVIEW, CODEX-VERFAST-1; 081003c0e, 44c883992, 846c753e5, 601b701b2 | text: CC BY 4.0; code: GPL |
| ALIAS extra-buffer A/B (pool view copies served without copying) | Parallel session, user-relayed; mechanism ours (view_home extra buffers); run id/commit not yet recorded | board 01:1x 12-04; ALIAS-EXTRABUF-AB-1 | results: CC BY 4.0; code: GPL |
| Measurement method (matched draws, must-fail controls, vacuous-zero rule, positive-judged-count rule of 12-04) | Owner and agents | CONDUCTOR, HOW-WE-MEASURE, CODEX-VERFAST-1, SYNC-2026-12-04 | CC BY 4.0 |

## Upstream-derived or third-party

| component | origin | evidence | license |
|---|---|---|---|
| VIctory runtime, all crates | Marvisak/VIctory and contributors | upstream history | GPL-3.0-or-later |
| `unified_back` copy-back by memory class | Hand port of trustno1-coder/VIctory-NVIDIA PR #3838 (x86); tester figures ColorC, Kassadd | MAX-UNIFIEDBACK-1; 8e609265c | GPL; theirs |
| L0 direct reads from an opened existing heap (eligibility seam, one ask per reservation, first-draw snapshot discipline) | procotos-art, foxhound #413; related patches by POMXARK / an anonymous "Contributor" header. Our per-run open and substrate wiring are our work on top | FOX-ZEROCOPY-1 (records foxhound material as MIT-0), issue-413-findings, [procotos-art's reply](https://github.com/readmet3xt-lab/foxhound/issues/413#issuecomment-7333168483), FOXHOUND-413*; board 11-30 23:56 records POMXARK saying posted diffs are free to reuse | theirs: MIT-0 / GPL-3.0-or-later / MIT / Apache-2.0 as recorded, not re-verified here; our code: GPL |
| Write-combined / mapped-card-memory modes | Upstream PR #4527; base modes from readmet3xt-lab (50c15a145, on the trustno1 line); POMXARK | WCBAR-1, FOX-ZEROCOPY-1 | GPL; theirs |
| Zero-copy stage 1-2 shaders, counters, designs | lxcky77 (branches friend/lxcky77-*, public pull request #10) | MAX-WAVE1-CHECK, ZEROCOPY-STATUS, ZEROCOPY-WC; bae627057, ece40e7d3 | theirs; not copied here except as noted |
| Guarded direct uploads from section memory, copy-back batching, upload censuses and measurements on an RTX 4090 | **lxcky77** (branch friend/lxcky77-uploads-stage1) | COPYUP-READ-1, COPYUP-PULL-1, LXCKY-TEST-PLAN, SKIPCARD-REVIEW-1; board 12-01 | theirs, included with credit (owner's decision, 2026-12-10); our reviews and tests of it: CC BY 4.0 / GPL |
| `gpl/patches/MAX-WAVE1-*` | Our scratch fix and logs against lxcky77's merge code | MAX-WAVE1-CHECK | GPL; derived from lxcky77's work |
| Keeping L0 heaps alive through the consuming flight; immutable sources for L0; public pull requests #14/#15 | Chezzuss | c8ed98c73, b9704be09, 6cd1a2a14 | GPL; theirs |
| Copy-card, retire and guard ports; stretch work; Mangrove pull request #7 | fever308 (victory-corgi) | board; CREDITS in the repository | GPL; theirs |
| Seven-step zero-copy master plan; placement design and "wt-memory-source" reference package; heap-type prior | A contributor, relayed by the owner (name not recorded) | cited in later notes, marked THEIRS | theirs; **terms unknown; the plan, the package and the notes mostly built from them are not included** |
| Ownership roadmap ("delete work, not move bytes") | Adopted from a reviewer / procotos-art suggestion | ZEROCOPY-OWNERSHIP-ROADMAP | idea: theirs and the owner's |
| POMXARK benchmark lab and patch analyses | POMXARK; our reviews of them | POMXARK-*, BENCH-LAB-AUDIT, ZEROCOPY-POMXARK | their material theirs; our analysis CC BY 4.0 |
| projectleonida/mandy comparison | Their code studied; project rule was "ideas only, re-implement, no credit" | MAX-LEONIDA-1 | **see uncertainties** |
| Other upstream and fork ports named in notes (cool_fox, fxceless, DexNom, Vice-Tay, avatarmanz, dkdknight and others) | their authors | MAX-BATCH*, *-PORTS-* | GPL; theirs |
| XCL (sister project) | its contributors | XCL-AUDIT-1 | pre-relicense snapshots GPL-2.0-only; nothing of theirs copied here |

## Quoted third-party text
Some notes reproduce or paraphrase other people's posts (FOXHOUND-413*; passages marked THEIRS; tester reports in
board lines; public handles). Their authors keep their rights. CC BY 4.0 covers such text only as far as this project
holds rights in it; for reuse, go to the source ([THIRD-PARTY-SOURCES.md](THIRD-PARTY-SOURCES.md)).

## Kit-derived
The contracts and many notes paraphrase a platform vendor's confidential development-kit documentation. Project rules
mention use of unofficial copies. **No right to use or redistribute that knowledge base is established by anything in
this repository.** Verbatim text that could be detected was redacted (REDACTIONS.md); paraphrase, API names and rule
structure remain. The owner decided on 2026-12-10 to publish these notes, which are in the project's own words.

## Ownership uncertainties (open at publication)
1. Kit-derived paraphrase and possibly unofficial kit copies (above).
2. Contracts, Lean files and zero-copy documents up to 4e2ba3e were earlier pushed to a public GPL repository;
   recipients keep that license for those versions.
3. The contributor's master plan and reference package have no recorded terms and are not included. Our own notes still
   cite single figures and mechanisms from them, marked THEIRS.
4. Relayed or mined third-party posts have no license beyond what is recorded.
5. projectleonida/mandy: some mechanisms may have been re-implemented from ideas read there, under a rule to give no
   credit. Which ones was not traced for this archive. Do not present them as independent without checking.
6. The foxhound / POMXARK license statements come from our notes, not from re-reading their license files.
7. Commits 9207eb32a and 76666320 carry the author name "unknown".
8. Chezzuss/VIctory, listed as a private place, is under another account; research pushed there is reachable by its
   owner and collaborators.
9. AI-produced text and code (above): how far CC BY or the GPL can attach to it is a question for counsel. Contributor
   terms for collaborators do not exist yet.
10. lxcky77's results were first shared on the condition that they not be published. The owner decided on 2026-12-10 to
    include them; no statement from lxcky77 is recorded here.
