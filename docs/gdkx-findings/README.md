# Console kit findings (GDKX 10.0.26100.9661)

What we learned from the October 2026 console development kit while making VIctory run a console title on a PC, and what we built from it. Every finding is written in our own words. The kit itself is not included and nothing from it is quoted: each finding carries a kit-reference marker that resolves against your own copy of the kit (see the path key below).

Kit version: **10.0.26100.9661 (2026.10)**. Our notes were written between 2026-11-29 and 2026-11-30.

## Path key
Kit citations are markers, not paths: `[kit-ref:xxxxxxxx]` names one kit file and `[kit-dir:xxxxxxxx]` a kit
directory. The 8 hex digits are the first 8 of SHA-1 over the lower-cased kit-relative path (`/` separators,
relative to the documentation root for doc pages), so someone with the kit can resolve them; the scheme is
the one [REDACTIONS.md](../../REDACTIONS.md) at the repository root describes. No kit text, file or path is
published here. Header line numbers, where given, are approximate and only help you find the place.
Paths like `crates/...` are our own code, on the code branch of this repository.

## Status words
- **Verified**: our own test, lane test, log census or in-game run decided it.
- **Used**: our code relies on it or a switch is built on it.
- **Unverified**: read in the kit only; no test of ours yet.
- **Refuted**: an idea that looked backed by the kit, but our own test went against it (kept so nobody repeats it).
- **Kit silent**: we searched and the kit does not answer it.

## Index

| Topic | File | Findings |
|---|---|---|
| Memory types, visibility, write tracking, budgets | [memory-and-write-tracking.md](memory-and-write-tracking.md) | MEM-1 to MEM-14 |
| Aliases, physical pages, remaps, page-mapping copies | [aliases-and-remaps.md](aliases-and-remaps.md) | AL-1 to AL-8 |
| Frame period, origin, present, tokens, statistics, upscalers | [frame-pacing-and-present.md](frame-pacing-and-present.md) | FP-1 to FP-11 |
| Fences, barriers, submission order, DMA, reuse | [gpu-sync-and-fences.md](gpu-sync-and-fences.md) | SY-1 to SY-12 |
| Pipelines, serialized sets, samplers, wave64, LDS | [pipelines-samplers-wave64.md](pipelines-samplers-wave64.md) | PL-1 to PL-9, SM-1, WV-1 to WV-4 |
| Cores, priorities, affinity | [threads-and-cores.md](threads-and-cores.md) | TH-1 to TH-8 |
| DirectStorage | [directstorage.md](directstorage.md) | DS-1 to DS-9 |
| Crashes, hangs, time-outs, null descriptors, missing slots | [crash-and-assertions.md](crash-and-assertions.md) | CR-1 to CR-6 |
| Command-list state, descriptors and views, mesh/indirect, XG | [command-lists-and-resources.md](command-lists-and-resources.md) | CL-1 to CL-4, DV-1 to DV-4, MI-1, MI-2, XG-1 |

93 findings in all.

## Checked by our own tests or runs
- Memory-type decode matches the header (MEM-1); CPU reads of write-combined memory are real for this title, so skipping their copy-back is wrong (MEM-2, refuted idea); the title has its own cache-line write-back routine (MEM-6); the title's budget cannot be faked smaller (MEM-9); working-set statistics are not called in play (MEM-10).
- The title has no read-only alias reservations (AL-6).
- The title's frame period is 3, it polls the origin with time-out 0 and token-on-timeout (FP-1, FP-3).
- Barrier narrowing gives nothing (SY-6, refuted); landing in parallel still publishes "done" after every piece (SY-3, unit test).
- Deserialize calls are identical on every launch and the normal create path covers what is drawn (PL-2); the title uses no post-creation pipeline calls (PL-5) and no extra stream subobjects (PL-9); static-sampler numbering was a host artefact, fixed (SM-1); wave64 lane tests on a 32-lane card (WV-1, WV-4).
- The title sets group affinity masks and reads the processor layout (TH-4).
- DirectStorage slots, X1 queues with manual submit, all queues real-time, no shuffle modes (DS-1, DS-3, DS-7).
- One crash was the title's own breakpoint (CR-1); neutral stand-in instead of null removed neon foliage (CR-5).
- Mesh records read as one-dimensional restored missing geometry (MI-1); our code never read words 12-15 of placed views (DV-2); VRS calls are ignored (CL-3).

## Read only (not yet tested by us)
- Indirect-argument memory read-only status (MEM-3), cache mode fixed at reserve in our classifier (MEM-4), streaming stores into cached non-coherent memory (MEM-6, kit silent), partial physical allocations (MEM-9), lazy landing (MEM-14).
- Scatter batching (AL-4), which pools CPU-only views alias (AL-6).
- Present flags (FP-4), frame-indexed reuse depth of this title (FP-7), dynamic resolution driven by our timestamp pairs (FP-8), upscaler mask and LOD bias (FP-9).
- Heap ticket alone (SY-10).
- Shader-hash join of the serialized set (PL-3), dynamic depth bias (PL-4), exact slot layout for the title's build (PL-6), launch-parameter overrides applied (PL-7), precompiled stages (PL-8).
- Time-sensitive threads, system component threads, PC CPU-set layout, constrained mode (TH-5 to TH-8).
- Auto-submit threshold, cancellation, storage core affinity (DS-4 to DS-6).
- Root-table and CBV alignment ideas (CL-4), typed-UAV family refusals (DV-4), mesh payload words (MI-1), XG link to flicker (XG-1).

## Rules we kept
- No kit file, header excerpt, struct, table or code is copied here. Claims are paraphrased, then checked by a script for any run of eight or more words shared with the kit text.
- Kit material stays outside this repository and our releases.
- The kit is the reference for what the console promises. Where it is silent we say so, and anything we inferred is marked as ours.
