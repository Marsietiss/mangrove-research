# mangrove-research

Research on a runtime that translates a console title's memory and GPU model onto a PC
(Rust, Direct3D 12, built on the GPL-3.0 project VIctory). The thread running through it: the title's memory and the
card's copies of it are several representations kept coherent by copying. The research asks which of those copies,
and the machinery around them, can be removed, and what contract must then hold.

This repository holds notes, measurements, models and code history. It ships **no game files, no executables and no
platform development-kit material**. The owner's earlier confidentiality rule was lifted on 2026-12-10
([CONFIDENTIALITY.md](CONFIDENTIALITY.md)).

## Licence

- **Research text**: [Creative Commons Attribution 4.0](LICENSE) (CC BY 4.0). Attribute it to
  "Marsietiss and contributors".
- **Code**: **GPL-3.0-or-later**, not CC BY. That is [gpl/](gpl/NOTICE.md), the source files and scripts elsewhere
  (such as the Lean files), code excerpts quoted in notes, and the branch `code/exp-codex-full-arch`.
- **Other people's work** stays theirs and is credited: [PROVENANCE.md](PROVENANCE.md), with links to the public
  threads in [THIRD-PARTY-SOURCES.md](THIRD-PARTY-SOURCES.md). Results by **lxcky77** are included with credit.

**[Research update, December 13](SYNC-2026-12-13.md)** covers RT shadow correctness, pipeline warmup, GPU traces, shader comparisons and open performance tests.

**Update 2026-12-10**: everything researched from 12-05 evening to 12-10 is added: the move to a second runtime, Larp
([research/10-larp](research/10-larp/INDEX.md)), the native-GPU, memory, ray-tracing and picture work
([research/11-since-2026-12-05](research/11-since-2026-12-05/INDEX.md)), the task briefs
([research/12-task-briefs](research/12-task-briefs/INDEX.md)) and the board. The kit-derived findings notes
(what the console development kit documents, in our own words) are in [docs/gdkx-findings](docs/gdkx-findings/README.md):
the consolidated 93-finding set of 11-30 and the early mining notes of 11-29 ([early/](docs/gdkx-findings/early/README.md)).
They carry no kit text, files or paths; kit citations are markers that resolve against your own copy of the kit
([REDACTIONS.md](REDACTIONS.md)). What was added and what was left out:
[SYNC-2026-12-10.md](SYNC-2026-12-10.md). The topic summaries below describe the state of 12-03 to 12-05 and have **not**
been rewritten; where they disagree with a later note or board line, the later one wins.

Snapshot: 2026-12-03, late evening (PC clock about 22:25; some board lines carry later approximate times). The work was still moving when it was taken; sources were copied, never
moved. `MANIFEST.tsv` gives each file's source, source time, source SHA-256 and redaction counts.
**Update 2026-12-04 ~04:15**: the B1 section-lease chain, the VERFAST correctness arm and the alias
extra-buffer A/B are synced in [SYNC-2026-12-04.md](SYNC-2026-12-04.md) (nine note copies, six run
excerpts, one authored A/B summary). Where this README and the sync note disagree, the sync note wins.

## How to read the evidence

- **DEMONSTRATED**: measured, with a run id (excerpts in [evidence/runs](evidence/runs/RUNS.md)) or a card-test note and log.
- **HYPOTHESIS**: everything else. Read in code (CODE), covered only by unit tests, designed on paper, or guessed.
- **Limitations** keep the labels as written: `H_Lim` proven hardware or architecture limit; `I_Lim` limit of the current
  implementation; `U_Lim` not yet understood. Only PB-13 is claimed as `H_Lim`. A "do not build" verdict is cost or
  risk (`I_Lim`), not impossibility.
- **NOT EXERCISED**: a must-fail with no attempted violation is never a pass; every diagnostic zero must distinguish
  no events from no observation (the unifying principle, [SYNC-2026-12-04.md](SYNC-2026-12-04.md) section 4).
- Notes are historical. A later note or board line can overturn an earlier one; the newest wins.
- One card (RTX 5080), one PC (Ryzen 9 9950X3D, 32 GB), mostly one scene. Nothing here is shown to generalise.

## Research index

### 1. Virtual unified memory architecture
Files: [research/01-virtual-unified-memory](research/01-virtual-unified-memory/INDEX.md), [contracts](contracts/INDEX.md).
Idea: one canonical backing with many views; mappings are access paths; consumers track what they have seen.
- **DEMONSTRATED**: redundancy exists. Run 20261203-162631: about 219.8 runs and 28.8 MB a frame re-sent whole to card
  copies; declared copy-back figures are declaration accounting, not bytes moved (30.6 MB sent up, 2.0 MB fetched a
  frame). That run's timing arm was void; these are its counters. Redundancy is not recoverable frame time.
- **HYPOTHESIS**: that canonical shared backing removes whole categories of work (shadows, guards, compares, sends,
  merges) and that this is worth more than the transfer time. No end-to-end measurement supports it yet.
- Third-party input: a contributor's zero-copy master plan shaped this topic. It has no recorded terms and is not
  included; later notes cite single figures from it, marked THEIRS ([REDACTIONS.md](REDACTIONS.md), "Withheld").

### 2. Physical backing, aliasing and allocation models
Files: [research/02-backing-aliasing-allocation](research/02-backing-aliasing-allocation/INDEX.md).
- **DEMONSTRATED** (card tests, [ZEROCOPY-PRIVATE-CARD](research/02-backing-aliasing-allocation/ZEROCOPY-PRIVATE-CARD.md), logs in
  [evidence/card-tests](evidence/card-tests)): private title-like memory opens in place as host heaps; part start must be
  64 KiB aligned; length any multiple of 4 KiB inside the allocation; 638 parts of 2 MiB and 20,432 parts of 64 KiB open
  at once over 1,277 MiB with no limit found; some memory calls fail or later return title-visible errors while a part is open.
- **DEMONSTRATED**: run 20261203-221730: the hot whole-send traffic (about 20.6 MB a frame) belongs to card copies whose
  title memory is a mapped view (section-backed), which the private-memory open cannot take.
- **DEMONSTRATED** (user-relayed A/B, board 12-04 01:1x; no run id recorded yet): pool view copies (~20 MB a frame,
  structured strides) served by extra buffers over the same pool heap, nothing copied or synced: CPU copies -2.2 ms,
  preparing -1.9 ms, frame -0.8 ms, card time unchanged (card-bound). 8-16 extra buffers, 0 fallbacks.
  [ALIAS-EXTRABUF-AB-1](research/02-backing-aliasing-allocation/ALIAS-EXTRABUF-AB-1.md).
- **HYPOTHESIS**: dirty state keyed per physical page across all views closes the aliasing defects systematically
  (design rule adopted 12-03; see topic 4). A section-backed direct-read substrate is not built.
- Negative: never-unmap persistent views, DO NOT BUILD (I_Lim; PERSISTENT-VIEWS-1).

### 3. Zero copy: L0 direct reads, GPU-read-only ring, BAR and write-combined placement
Files: [research/03-zero-copy](research/03-zero-copy/INDEX.md), card tests in [evidence/card-tests](evidence/card-tests).
- **DEMONSTRATED**
  - L0 direct reads ran in a game: run 20261202-070512, one heap on the 27 MiB GPU-read-only ring, 3.9 MB a frame direct.
  - Sub-span copy is byte exact on the card; an L0 copy is **not** a flight snapshot: bytes rewritten between record and
    execute reach the destination, and two flights on one ring slot cross-contaminate
    (CARD-CANARY-1, test commit c651a290e). The picture in the live run was wrong (road patchwork).
  - 16-bit and 32-bit GPU stores are byte exact; there is no 8-bit store; a same-byte CPU/GPU race ended on one of the two
    values, never a third (ZEROCOPY-C1, c980b1ed0, with must-fail controls).
  - A write-combined destination does not remove the gap cost of partial-line stores here, and CPU reads through a
    write-combined view are about 60 times slower than write-back (ZEROCOPY-WC).
  - CPU stores into GPU-upload-heap memory reach the card byte for byte (GPU-UPLOAD-CANARY-1).
  - Windows-in-BAR arm: 33.9-34.1 ms against a 36.5 ms baseline, run 20261203-190517. **One run, exploratory, the
    baseline was memory-pressured, draws differ.** Provisional only.
- **HYPOTHESIS**
  - With L0 on, the landing writes stale bytes over newer title writes (RING-PUTBACK-1: mechanism CONFIRMED by CODE; the
    nonzero put-back of 0.02-0.06 MB a frame is measured, loss byte by byte is inferred).
  - Ownership proof over the ring lets GPU-write machinery be deleted (ZEROCOPY-OWNERSHIP-ROADMAP). Run 20261202-085042
    bounds the trim prize at about 0.3-0.6 ms fetch wait plus up to 1.2 ms landing CPU (upper bounds); the trim was parked.
  - Run 20261202-095849 ("ready" configuration, 4.23 against 5.36 us/draw) is **not** evidence of a zero-copy gain: the same
    day's check found the direct send routed nothing there, and the comparison is cross-run at different draws.
- Limitations: PB-13 GPU DMA writes bypass the CPU dirty bit (`H_Lim`, measured). PB-18 wrong-epoch live read (`I_Lim` +
  `U_Lim`). VirtualProtect / VirtualFree fail (error 87) inside an open-from-address heap (`I_Lim`, probe).

### 4. Per-consumer generation-based coherence (model of 12-03)
Model: physical backing owns per-part write generations; each consumer tracks the generation it consumed; an OPEN part is
dirty for everyone; closing it bumps the generation after protection; mappings are access paths only.
Files: [research/04-coherence-generations](research/04-coherence-generations/INDEX.md),
[research/07-arch-experiments](research/07-arch-experiments/INDEX.md); model wording in
[history/board/WORKBOARD.md](history/board/WORKBOARD.md) (lines "21:2x MAX: USER MODEL", "21:3x MAX: USER refinements").
- **DEMONSTRATED**
  - Writer-aware 4 KiB parts engage: run 20261203-192804 (11119e449), 237-247 MB/s no longer copied.
  - First version lost title writes: canary diverged in about every sample; run 20261203-201834, the user saw lines shoot
    to screen centre as a car passed.
  - Generation version (f46c3199f), canary on, run 20261203-221000: 941 divergences in 153,406 samples (0.6 %), **not
    zero**; 31,967 parts unjudged.
  - Same build, canary off, run 20261203-221247: 305-458 MB/s no longer copied but **57.6-68.6 ms a frame against about
    34 ms: a net loss**. Title write faults about 61.6 ms a frame summed (`I_Lim`: fault and re-protect economics).
- **Built, not timed (12-04)**: VERFAST, a lock-free per-Key version check for clean shared blocks
  (`081003c0e` BATCH, `44c883992`, `846c753e5`, `601b701b2`). The review deleted the `still_closed` fast branch
  (its ordering claim is false at three sites) and added a 1-in-N locked re-check with the canary on; the correctness
  evaluator now requires a positive judged count (a 16-check/16-raced/0-judged frame is NOT EXERCISED). No timing run
  yet; the fault economics of run 221247 are untouched by it. [SYNC-2026-12-04.md](SYNC-2026-12-04.md) section 2.
- **HYPOTHESIS**
  - The model is correct by construction (9 assertions fail on the earlier commit, 25/0 after; unit level only).
    Runtime correctness is not demonstrated.
  - Choosing a strategy per measured write behaviour (rare: fine parts; frequent: open and conservatively dirty;
    expensive to track: whole block) can beat the 34 ms arm with a clean canary. Target set 12-03; not built.
- Generations decide what must be synchronised, not whether a GPU read is safe against a concurrent CPU write (topic 5).

### 5. Read leases, synchronisation and resource-lifetime contracts
Files: [research/05-leases-sync-lifetime](research/05-leases-sync-lifetime/INDEX.md), [contracts](contracts/INDEX.md),
reviews in [research/07-arch-experiments](research/07-arch-experiments/INDEX.md).
Layers as stated 12-03: shared backing identity; write detection (faults and told writers); OPEN parts for unobserved
writes; per-consumer generations; direct-read allocation lifetime confirmed by fence **value**; direct-read content
stability by read lease; aliases as access paths.
- Heap retirement order: stop new GPU references, drain the GPU (fence value), release the backing, then let the title's
  free proceed; on timeout the heap stays and the free fails loudly.
- **DEMONSTRATED**: run 20261203-221730 (56ccff1a4): reached gameplay with no failed or blocked frees (4 succeeded at
  load). Run 20261203-214922 showed the earlier "heap blocks the free" stop was a false alarm: no heap was open.
- **HYPOTHESIS**
  - The retirement path is complete and correct: CODE and unit tests; the title free overlapping a live heap has not
    been exercised in a game as far as the notes show.
  - Read lease: **built on section views** (12-04, `exp/arch1-canonical` -> `exp/codex-b1-lease` -> `exp/codex-b1-rev`,
    default off). The error-87 blocker applies to private address heaps, not to section heaps: heap and title view are
    distinct mappings and VirtualProtect on the title views succeeds (measured). Measured overlap run 20261204-014635:
    direct ~6.4 MiB/frame, judged 68 / 4 divergent, stalls/broken/orphans 0, then a lookup crash (fixed in code,
    gameplay re-verification owed). The 4 divergences have a code-confirmed cause (the canary reference was sampled
    before lease acquisition; fixed by publishing leases before recording, `176eb3dc9`); per-sample attribution, alias
    coverage, identity lifetime and fail-closed submission remain open. [SYNC-2026-12-04.md](SYNC-2026-12-04.md)
    section 1; notes ARCH1-B1-*, ARCH1-LEASEFIX-1, ARCH1-LEASE-LOOKUP-REVIEW, CODEX-B1-* in research/07.
  - The later `611cbbe04` arbiter produced clean all-section gameplay. The historical lease revision above remains a
    separate baseline. [One arbiter handback](research/07-arch-experiments/CODEX-PROT-OWNER-HANDBACK-1.md)
  - **12-05, FULL-ARCH-1 (integration)**: one branch exp/codex-full-arch (`95ed9599a`, patch in gpl/patches). COPY baseline
    28.5-30.5 ms @ ~2670 draws. Title->mirror elimination EXERCISED + CORRECT (24 MB/frame CPU copy removed, poison control
    7988/7988) at PARITY with COPY; B1 loses to COPY (37.8 ms); alias extra buffers not exercised (all fall back);
    focus slowdown traced to OWN_CPUS=auto and fixed. [Run summary](evidence/runs/FULL-ARCH-2026-12-05.md),
    [six-state ledger](research/07-arch-experiments/CODEX-FULL-ARCH-2.md)
  - **12-05 evening**: twin + alias + 256 lists beat matched COPY on prep (-5 ms) but frame only -0.7 ms (card ~75% busy);
    correctness arm (UNIFIED_BACK=0, LAZY_LAND=0) +3 ms; pace count shows no early tokens, face stretch seen anyway.
    [Run summary](evidence/runs/FULL-ARCH-2026-12-05-evening.md), patch gpl/patches/b4ea9748c-full-arch-stack.patch
  - PB-23 (ring slot reuse before an L0 read): likely cause is that frame events are clock ticks so the title runs ahead
    (CODE; not measured for this title). Pacing, PresentX hold, epoch classes and a ring book were designed; the reuse
    count was not built because its hook would have been blind (false zero).
- The nine contract files (CP, GX, LD, MEM, WT, DS, TX, README, test plan) are our paraphrases of platform documentation.
  Citations are replaced by hashes here (see [REDACTIONS.md](REDACTIONS.md)). The zero-copy contract PB-1..22 is in two
  versions: `contracts/zero-copy.workspace-copy.md` and `contracts/zero-copy.repo-4e2ba3e.md`.

### 6. Formal models and proofs (Lean, Verus)
Files: [research/06-formal-verification](research/06-formal-verification/INDEX.md), [formal/lean-snapshots](formal/lean-snapshots),
[history/repo-docs-4e2ba3e](history/repo-docs-4e2ba3e), [gpl/verus](gpl/verus).
- **DEMONSTRATED** (machine-checked, as recorded in the notes; not re-run for this archive)
  - Lean 4 (v4.36.0) core model, revision 2: `lake build` and the axiom audit exit 0, with two intentional `sorry`
    conjectures and one isolated hardware axiom (PB-13). Submodules repaired afterwards (LEAN-MODULE-REPAIR-1).
  - Verus: one production function, the L0 span gate (PB-14), verified in place at 8c2ad1e (max/l5-pb14); an independent
    review reports all seven acceptance criteria pass.
- **Negative result**: source inspection by the owner found eight confirmed defects (F1..F8) in the first model; its
  acceptance predicate was byte equality, not the contract (LEAN-REFUTE-USER-1).
- **HYPOTHESIS / not established**: refinement of the Lean model to production code beyond that one function. The census
  states at most levels L1-L4; L5 for the model and L6 (hardware canaries) are open.

### 7. ARCH-1 and ARCH-2 experiments
Files: [research/07-arch-experiments](research/07-arch-experiments/INDEX.md), recipes in [evidence/recipes](evidence/recipes).
- ARCH-1 (card reads title memory directly for the whole-send population; `exp/arch1-canonical`)
  - **DEMONSTRATED**: run 192016 inert (0 runs); run 194715 engaged but 0.12-0.13 MB a frame; run 201516 opened 3,179
    candidates, canary 23 runs 0 mismatched, still 0.13 MB a frame; run 210324 located about 18 MB a frame in copies with
    no opened heap; run 214922 stopped at load (false alarm, topic 5); run 221730 identified them as mapped views.
    **No frame-time gain has been demonstrated.**
  - **DEMONSTRATED (12-04, B1 chain)**: section-backed imports run in a game. Stage 1 (run 225957, `4a7a9d50a`):
    9.3-12.9 MiB/frame direct, 176/1084 unleased canary divergences, ~+4 GB working set. The lease chain
    (`5d9b56142` -> `7dc3d010a` -> `eab28613d` -> `53b97effd` -> `2a1859b7b` -> `ca41eb564` -> `176eb3dc9`) fixed the
    SEC_RESERVE file-mapping refusal (address-API import), three crash causes and the canary-before-lease ordering.
    The historical overlap run (014635) delivered ~6.4 MiB/frame direct, with 4 divergences in 68 judged samples and a lookup crash.
  - **DEMONSTRATED (12-04, protection arbiter)**. The `611cbbe04` baseline keeps the all-section lease working in gameplay.
    The recorded windows for runs 081502 and 082900 judged 5,956 and 4,945 samples with zero divergences or lease failures.
    The lease still carries a frame-time cost, and lease linger was reverted after a correctness regression.
    [One arbiter handback](research/07-arch-experiments/CODEX-PROT-OWNER-HANDBACK-1.md)
- ARCH-2: see topic 4.
- ARCH-PARKED-1 re-labels every item parked on 12-03 and names the smallest experiment that could change each verdict.
  The read-lease item moved on 12-04: built on section views (topic 5), where the error-87 blocker does not apply.

### 8. Benchmarks, measurement method, failed approaches
Files: [research/08-benchmarks-measurement](research/08-benchmarks-measurement/INDEX.md), [evidence](evidence), ledger in
[evidence/ledger](evidence/ledger).
- **DEMONSTRATED**: copy-back by memory class (`unified_back=1`, `keep_stores=0`) won at matched draws, 34.82 to 29.65 ms,
  CI [-6.33, -3.92] (ledger and board, 11-30, batch 11). It is a **port of a third party's change** and is not
  contract-safe.
- Method cautions kept on record: the idle cinematic camera voids windows; memory pressure moves results; the test gate
  once skipped the first changed file and reported "no new failures" (vacuous, found 12-03); the VERFAST correctness
  evaluator accepted a 16-check/16-raced/0-judged frame (vacuous pass, found 12-04, fixed `601b701b2`: carry the original
  hit stamp, require a positive judged count, zero judged = NOT EXERCISED).
- Negative and parked results are kept in place: W4A store path, S2 prompt capture, S6 copy-on-write rename, D1 apply
  ("do not build as written"), PB-23 reuse count, persistent views, ARCH-2 as built.

### 9. Other notes, boards and handoffs
[research/09-other-notes](research/09-other-notes/INDEX.md) (the remaining MAX, CODEX, review and design notes, many not
about this research), [history/board](history/board/INDEX.md) (WORKBOARD and CONDUCTOR as historical records),
[history/handoffs](history/handoffs/INDEX.md), [history/archive-2026-11-30](history/archive-2026-11-30/INDEX.md),
[history/repo-docs-4e2ba3e](history/repo-docs-4e2ba3e) (documents as they stood on the formerly public branch).

### 10. Possible general-purpose uses
[hypothesis/RUNTIME-APPLICATIONS.md](hypothesis/RUNTIME-APPLICATIONS.md): **HYPOTHESIS only**.

## Layout

| path | what |
|---|---|
| `research/` | notes by topic, with a listing per folder |
| `contracts/` | contract files |
| `formal/` | Lean snapshots (several working copies, kept as they were) |
| `evidence/` | run-log excerpts, card-test logs, ledger rows, experiment recipes |
| `refs/` | commit and branch references (no code) |
| `gpl/` | everything holding VIctory-derived code: patches, a scratch source file, Verus harnesses |
| `history/` | board, conductor, handoffs, older notes, published repo documents |
| `hypothesis/` | forward-looking note |

## Redactions, provenance, runs
[REDACTIONS.md](REDACTIONS.md) (what was removed or withheld, limits, missing material), [PROVENANCE.md](PROVENANCE.md)
(whose work is whose), [THIRD-PARTY-SOURCES.md](THIRD-PARTY-SOURCES.md) (other people's public threads),
[ACCESS-REGISTER.md](ACCESS-REGISTER.md) (historical: who saw what while it was private),
[TIMELINE.md](TIMELINE.md), [evidence/runs/RUNS.md](evidence/runs/RUNS.md).

Commit ids quoted in notes refer to the project's working repositories. The code history published here was rewritten to
remove personal data, so ids on its branches differ from the ids in the notes.

## Not in this archive
Platform SDK or kit files and text; game binaries, saves, shader and pipeline caches, extracted game data; executables;
credentials and `env.txt`; full run logs (cited by path); `ledger/runs.jsonl`, `runs.sqlite` and `launchsets.jsonl`;
recordings and screenshots; other people's documents, patches, gists and reference packages, including a contributor's
plan and the notes that are mostly built from it; scout drops and community chat exports; release notes and tester
reports; the code and notes graphs; session transcripts.

Code: branch `code/exp-codex-full-arch` holds the source history of the VIctory-derived line as of 2026-12-05
(`exp/codex-full-arch`), under the GPL. Later code is cited by commit id in the notes and is not in this repository.
