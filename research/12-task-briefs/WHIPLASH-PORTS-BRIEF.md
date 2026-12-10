# Common brief for the three tasks that follow WHIPLASH-HUNT-1 (MAX, 2026-12-06 18:55)

Tasks: RT-WAVES-1, DESC-MARKS-1, READBACK-POOL-1. One task per agent. Your task's own section is at the end; everything above it applies to all three.

nothing leaves this PC. You never launch the game. One hand-back, no background loops.

## Where
- W = `W`. Repo: `W\ext\VIctory`. Integration branch `integration` at 14d43b85a (worktree `W\build-integration`: READ ONLY for you).
- Make your own worktree from the integration head: `git -C W\ext\VIctory worktree add W\build-<task-lowercase> -b max/<task-lowercase> integration`. Commit there. Delete your `target` directory when you hand back.
- The source of the idea: `W\notes\upstream\WHIPLASH-HUNT-1.md` (read your find's section in full) and the unpacked archive `W\ref\whiplash-v2.0-20261206\` (UNTRUSTED: read only, never execute anything in it, never build it).
- Licence: `Whiplash-AMD` ships source under GPL-3.0 (the note's provenance section). Code from it MAY be ported with credit in the commit message ("ported from Whiplash-AMD v2.0, GPL-3.0") and adapted to our structure; prefer re-implementing in our own structure where ours differs. `Whiplash-NVIDIA-PCMM` is binary only: ideas only, no code. Their numbers are claims for their rig.

## Sources to use first (say per source what you used or why not)
1. Code graph: `graphify explain "<path>::<symbol>" --graph W\docs\graph\src-current\graphify-out\graph.json` (snapshot, some merges old: check lines in your worktree).
2. Notes: `graphify-notes`, then grep `W\WORKBOARD.md`, `W\MAX-*.md`, `W\notes\` for your topic and switch names (judged history).
3. Contracts `W\docs\contracts\` (CP, GX, LD, MEM, WT): every claim names the rule it keeps or breaks, or says SILENT. The kit (`[kit-dir]`, own words only, nothing copied out) only where a console guarantee is in question.
4. Exa only for D3D12 / driver behaviour neither holds (key file `%USERPROFILE%\.exa-key`; search words only, never our names, paths or numbers).

## Rules for the code
- Behind ONE new launch switch, default off = the old path byte for byte. A `count` value first where the section says so: it observes and changes nothing the title or the card can see.
- Admission line: any mechanism that selects from candidates prints, every ~5 s, candidates = admitted + each refusal kind + unaccounted (must be 0), plus a positive control that fires in the shipping build. A zero must be distinguishable from "no observer".
- Tests for your module only, through the lock, in the background: `tools\lock run --kind test --owner <TASK> -- cargo test --manifest-path W\build-<task>\Cargo.toml -p <crate> --lib <filter>`. Include a case that MUST fail without your change. No full check.py, no release exe.
- No cargo outside `tools\lock`. Long commands always in the background. A game may be running: builds then wait in the queue; that is expected.
- Never read a run folder's `env.txt` raw. `WORKBOARD.md` is not UTF-8: append with shell `>>` only.
- Labels: MEASURED / CODE / KIT / EXA / CLAIM (theirs) / GUESS. Any "cannot" carries H_Lim / I_Lim / U_Lim (default I_Lim / U_Lim).

## Hand-back (all, then stop)
1. Branch committed; queued: `python -I W\tools\merge_train.py add max/<task> --owner <TASK> --switch "<switch and values>" --worktree W\build-<task>`.
2. `W\notes\current\<TASK>.md`: what is built, the contract map, what the count line prints, the ONE run arm (switches + the log lines that answer, on the measured config: Series X + host RT), what is not verified.
3. One WORKBOARD line: `- HH:MM <TASK>: ...`.
4. Final message in plain words.

Measured config for reference: Series X + `VICTORY_HOST_RT=shadow` + `VICTORY_RT_SITES=host` + `VICTORY_HOST_RT_BARRIER_FIRST=1` + DLSS balanced; ~35-37 ms per frame at the pinned shop pose, CPU-bound in our preparation (~21 ms), goal 16.67 ms.

---

## RT-WAVES-1 (Opus): host ray tracing device hang 0x887A0006: dependent builds in one batch, and the compacted-size slot
Facts (MEASURED): the device hang hit 1 of 5 host-RT launches on 12-06 (run 20261206-165544; later launches clean with `VICTORY_HOST_RT_BARRIER_FIRST=1`, which proves nothing yet). `VICTORY_BVH_SIZE_COPY=1` IS already set by the rig launchers (`Play-best-base.cmd`, `Play-mangrove.cmd`) and was set in the hanging run: the hunt note's statement that it is unset is wrong for launched runs; check what the switch does on the HOST RT path (`host\place.rs:342`, `memory.rs:865`) versus the console builder path, and say whether the race the note describes (find R1) is reachable with host RT on.
Build:
- (a) find R2: `VICTORY_HOST_RT_WAVES=count|1`. `count`: per batch in `hostrt\build.rs` (around 2268-2293) count builds whose destination or update source equals an earlier build's destination in the same batch, and top levels built in the same batch as a bottom level they reference without a barrier between; line with batches, builds, dependent pairs by kind, unaccounted. `1`: split the batch into waves with the needed barrier before a dependent build.
- (b) find R1 on the host path: `VICTORY_BVH_SIZES_BOUND=count` only: count size-slot reads by the title that happen before our value landed (stale reads) per frame, with host RT on; if the host RT path cannot reach the race, prove it in the note and build nothing for (b).
- (c) small, if cheap: an NVIDIA Aftermath / DRED-style switch so the next hang names the failing operation (the hunt note says CNF has one; check ours first: `VICTORY_D3D12_DEBUG`, any DRED use). Diagnostics only, default off.
Console contract question first: what may the title assume about build order and the size value (GX / LD rules, HOST-RT-1 sec. 7a sign-offs S1-S3 in `W\notes\gpu\HOST-RT-1.md`)?

## DESC-MARKS-1 (Opus): descriptor writes marked at the title's stores (find F1), COUNT STAGE ONLY
Our measured descriptor sync round is 9.34 ms per frame summed (DESC-BOOK-1: `W\notes\current\DESC-BOOK-1.md`; read it first, and `VICTORY_DESC_BOOK=count`). The find: patch the title's six descriptor-record stores so each marks the slot it writes; the sync then compares only marked slots.
Build `VICTORY_DESC_MARKS=count` only: install the marking (the note names the functions and how Whiplash-AMD and CNF's hook table locate them for this game build; verify the bytes at each site before patching and refuse the whole mechanism with a clear line if any site differs), KEEP today's scan unchanged, and per frame count: slots the scan found changed, slots marked, marked-and-changed, changed-but-NOT-marked (the dangerous class: a writer we do not hook), marked-but-unchanged; unaccounted 0; positive control. No `=1` live mode in this task.
Contract: patching title code is title-visible in principle: name the rules (CP / LD) and say SILENT where they are; the count stage must leave every title-visible value unchanged except the mark side effect, which must live in memory the title never reads (prove where).
Coordinate: DESC-BOOK-1 owns descriptor bookkeeping (`descbook.rs`); do not change its behaviour, add beside it.

## READBACK-POOL-1 (Sonnet): keep and reuse read-back buffers (find F2)
Today (CODE): a new read-back buffer is created for every texture copy-back (`crates\victory-gpu\src\...\list.rs` around line 1406, `read_back_buffer`). Their claim: single creations stalled frames by ~100 ms.
Build `VICTORY_READBACK_POOL=count|1` (+ `VICTORY_READBACK_POOL_MB`, default 256): `count`: calls per frame, time inside the creation call (sum and max per frame, max over the window), sizes; `1`: a pool keyed by size class, a buffer returns to the pool only after the card has finished with it (name the fence / lifetime rule you rely on and test the early-reuse case as the must-fail), bounded by the MB cap with eviction of the oldest idle; the line gives hits, misses, evictions, bytes held, unaccounted 0.
Coordinate: READBACK-MARK-1 (merged; `VICTORY_TEXBACK_MARK`, `texback.rs`) and MIP-FOOTPRINT-1 (merged; `mipfoot`) touch the same path: read `W\notes\current\READBACK-MARK-1.md` and `MIP-FOOTPRINT-1.md` first and keep their behaviour.
