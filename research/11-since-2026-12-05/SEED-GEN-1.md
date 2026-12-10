# SEED-GEN-1: first-use order and early seed: what their absence does, and a local pair (2026-12-07)

Sonnet 5.5. No game launched, no Rust change, no cargo, rig files only read.

## Scope

| id | status | evidence |
|---|---|---|
| S1 | done | Section 1 (code, file:line), section 2 (logs), section 3 (30 Nov content still valid). The files' effect on a **cold** start with them present is NOT MEASURED (section 2). |
| S2 | done | Local pair in `notes\current\seed-gen-1\`, made by the two existing generators through `rig-scripts\seed-gen-local.py`. Compared in section 4, install advice in section 5. Not run in the game. |

## 1. What a missing file changes (CODE, integration 38e5db415)

**`VICTORY_EARLY_SEED` missing** (`pipeline/known.rs:664-687`): one WARN, the seed is empty.
- `library.rs:1350-1380`: the early list is the cache's own `early-pipelines.txt` only. `seed_used` adds nothing.
- `library.rs:1311-1323, 1382-1387`: the slow list is the cache's own only.
- Pipelines not on the early list are not started at the title's creation (`make.rs:869`) or by the prefetch. They are made at their first draw (`make.rs:827-833`).
- On a cache with history (this rig) this costs almost nothing: the seed only adds keys the cache never drew. On a **fresh cache** it is the whole early list: nothing but scene inputs would start early.

**`VICTORY_PREFETCH_ORDER` missing** (`make.rs:1878-1900`): one WARN, the order is empty.
- `make.rs:2023-2066`: every early-list pipeline the books describe is one tier, in book order, all queued at once. With an order, tier 0 (first scene) goes first and tiers 1-3 wait until tier 0's quick ones are taken, at most 300 s (`make.rs:2089-2100`). A title creation of a held-back pipeline also waits (`make.rs:863-867`). A draw that needs one still starts it.
- `make.rs:1433-1434`: no `slow_later` lane.
- **`VICTORY_GATE_UNTIL_SCENE=1` is silently dead.** No tiers means the first-scene count stays 0, so `scene_made_all()` (`make.rs:1988-1991`) is never true. The world-entry gate always runs its full 60 s (`make.rs:1052-1057`): draws keep waiting up to 250 ms a frame for a missing pipeline instead of returning to normal once the first scene is made.
- The "first-scene set all made" line never prints.

## 2. Measured from the rig logs

Today's profile logs `victory_gpu::pipeline::*` at **warn**, so runs 190247, 193454 and 193929 print no seed, order or prefetch info lines. For those three only the frame lines compare.

| run (files, exe) | first frame line: being made | queue first 0 | world entry: being made / dropped |
|---|---|---|---|
| 190247 (missing, 6f21e8f5) | 3926 | +34 s | 0 / 4139 |
| 193454 (present, 38e5db41) | 1462, later peak 2204 | +113 s | 2047 / 196 |
| 193929 (present, 38e5db41, DROP_REASONS) | 1366, later peak 2891 | +42 s | 0 / 145 |

- MEASURED: the smaller first figure with the files is the ordering at work (tier 0 first, the rest fed later: the "later peak").
- MEASURED: 193454's queue at world entry is **not** evidence that the files hurt or help. Of 108 runs today without the files that reached the world, 20 also entered with a queue (up to 3610). GUESS: 193454 is partly the one-time make of the pipelines the seed added.
- MEASURED: 190247's 4139 drops at entry belong to a run with 3 s frames (LARP-STALL-1). Do not read them as the files.
- MEASURED (MAX, 193929 reason lines): pending 0. Today's ~100-190 drops a frame are not compilation.
- MEASURED, 71 no-file runs with pipeline info lines that entered the world with fewer than 10 queued: median 5 draws dropped for a pending pipeline per run (max 17,376), median 261 ms of hole waits. 9 no-file runs that entered with a queue: median 7,190 pending drops, 127 s of hole waits summed.
- MEASURED: all 9 "world-entry gate closed" lines today say "its seconds" (as section 1 predicts).
- MEASURED: the rig's early list went from 5,351 keys (190247, LARP-HOLD-1) to 6,295 on disk after the files were copied in. All 5,755 seed keys are in it now.
- NOT MEASURED: a cold start with the files present and pipeline info lines on.

Answer: on this warm rig the missing pair did no measured harm in a typical run. It removed first-scene ordering for cold starts (after a translator change) and disabled `GATE_UNTIL_SCENE`. How many ms the order saves on a cold start is U_Lim: no run measures it.

## 3. Is the 30 Nov content still valid? Yes, with dead entries

- CODE: the key is blake3 over stages, shader hashes and `GraphicsState::describe()` (`make.rs:178-184`, `pipeline/host.rs:367-396`). `git log -L` shows the key lines unchanged since the 28 Nov import, and no commit to `describe()` after 75653e91d (12-01 00:21).
- MEASURED: all 86 prefetch lines in today's info-level runs have `other_key=0`.
- MEASURED: 4,893 seed entries with shader hashes are in today's book, all with identical shader lists, 0 different. The file format (`VSEED` 1) decodes to its end.
- MEASURED: 723 of 5,755 seed keys (12.6%) are not in this rig's book of 93,729 created pipelines. All are key-only in the seed. The prefetch cannot describe them: inert here (88 are in the 30 Nov tier 0).
- MEASURED: the order was built from other scenes. On two held-out runs it has 68% of the first-minute keys in tier 0 and 11% in tier 3 or absent (held back to the last batch).

## 4. The local pair

Folder `notes\current\seed-gen-1\` (keys, hashes and numbers only):

| file | sha256 (first 16) | content |
|---|---|---|
| `early-seed-local.bin` | 0efb766cd4b01bd6 | 4,699 entries (2,381 slow, 1,286 compute, 74 key-only) |
| `first-use-local.txt` | 941136827d54a98f | same 4,699 keys: tier 0 3,188, tier 1 214, tier 2 1,177, tier 3 120 |
| `early-pipelines-ours.txt` | | the seed's input: the rig early list without the foreign keys never bound here |
| `generate-output.txt` | | the generator's printout |

How: seed = `victory early-seed` (`apps/victory/src/warm.rs:146`) from a copy of exe 38e5db415. Order = `rig-scripts\first-use-order.py`. Wrapper = `rig-scripts\seed-gen-local.py ... --new-last 5` (command in its header; it reads the rig and writes only to `--out` and `--work`).
- Inputs: the rig's `cache-0.4.5` book, early and slow lists, and 87 run logs with first binds and a world entry (12-04 to 12-07 18:02). First-scene set = first 60 s after world entry in the newest 5 of them (all Series X, today); the others only rank later tiers.
- The rig early list was already merged with the 30 Nov keys at 19:34, so those are kept only where a log shows this rig binding them, and 431 slow times still equal to the 30 Nov values were left out. A bind is matched by shader set, so state variants count together (it can keep a few too many).
- The names `--new` / tier 0 in the generator say "new game"; here they mean this rig's save start.

Against the 30 Nov pair: seed 4,159 in common, 540 new, 1,596 gone (723 not in the rig book, 873 in the book but never bound here).

Held-out score (runs 175956 and 180254 left out of the inputs, first 60 s, 2,915 / 3,075 keys; the same figures against the rig's whole early list):

| order | in tier 0 | tier 3 or absent | share of tier 0 that was needed |
|---|---|---|---|
| local (newest 5) | 99.2% / 97.2% | 0% / 0% | 93% / 96% |
| 30 Nov | 68.5% / 67.6% | 11.4% / 11.3% | 83% / 86% |

Taking all 82 of today's runs as first-scene sources was tried and rejected: tier 0 held 4,197 of 4,690 keys, little ordering left. Caveat: the held-out runs are the same save and scenes as the inputs. For a place no run has visited neither order knows anything.

## 5. Which pair to install: the local pair, on this rig only

1. With no game up, back up the rig's two files in `rel045-dev2-check\cause-b1-rev\play-coolfox`, then copy `early-seed-local.bin` over `early-seed-0.4.5.bin` and `first-use-local.txt` over `first-use-0.4.5.txt`. Reason: the order matches what this rig draws first. On this cache the local seed adds nothing (all its keys are already listed); it stops the 30 Nov keys being re-added and serves a rebuilt cache.
2. Optional, MAX's call: also replace `bvh-runs\cache-0.4.5\pipelines\early-pipelines.txt` with `early-pipelines-ours.txt` (back it up first). Without this the 1,596 foreign keys stay: 873 of them are still made or loaded every launch, in the last tier. Risk: a key this rig drew only in a run without bind lines would be dropped once and re-listed at its next draw.
3. Keep the 30 Nov pair for releases. The local pair is one rig, one console mode, one save.
4. To see whether it works, a run needs `victory_gpu::pipeline=info` in `VICTORY_LOG` (or the next cold run will be silent again). Lines: `early list seed read`, `prefetch order read ... first_scene=3188`, `first-scene set all made ... after_world_entry_s=`, `world-entry gate closed ... first-scene set made`. No extra run is asked for: read them off the next run.

Sources: graphify-notes and graphify-code first, then files and run logs. Kit and Exa not used (host-side pipeline scheduling only; the brief says kit not needed, and no driver question came up).
