# HANDOFF-ZEROCOPY: parallel dev track (MAX session, 30 Nov ~13:15)

For the devs helping in parallel (including lxcky77). **House rule: MAX runs the games and has priority. You do NOT launch the game.** You design, code, test (unit + GPU tests without the game) and hand back. MAX builds the exe and judges in game, with the user's eye for pictures.

Kit reference: GDKX 10.0.26100.9661 (kit-first: answer "what does the console do?" before designing; own words only, never copy kit text). Kit findings in our own words: branch `friend/max-gdkx-findings`, `docs/gdkx-findings/`.

## 1. Why zero-copy

Frame at cap 256 (RTX 5080 + 9950X3D, route ~35 ms, ~28.5 fps): preparing ~21-25 ms (copies 10-12 ms, ~55-60 MB a frame), **copying back ~9 ms** (fetch 2.8, merge 4.9, guard opens 1.1), card ~2-6 ms. Copies and copy-back are CPU-bound, so weaker CPUs suffer most. The NPC stretch at >32 lists is a late landing of frame N's GPU results overwriting the title's newer N+1 bytes (probe: 83 such hits a frame on 4 hot 64 KiB blocks: 0x47ff0000, 0x47780000, 0x477a0000, 0x47fc0000).

## UPDATE 30 Nov ~14:35 (stage 0 done, MAX-ZEROCOPY0.md): use MASKED STORES, not CAS

- On the 5080, GPU CAS on PC memory is NOT atomic against CPU stores (CAS + retry lost ~1% of racing CPU bytes; atomic AND+OR ~6%; plain store 41-65%). Storing only the card's changed bytes with masked 16-bit stores lost 0 in all 9 runs. Task A's merge must store only the changed bytes, never read-modify-write the title's bytes.
- Heaps open fine on our view parts, even on the SEC_RESERVE pool if the part covers only committed pages (POOL_COMMIT optional). View B protect/unmap/remap while a heap is open on view A: OK.
- The write watch does NOT report the GPU's own writes into private memory: in-place landings must be declared to our write tracking explicitly.
- Where prep goes (MAX-PREPSPLIT-RUN.md, cap 256): preparing ~23 ms = copies ~10.5 (almost all in the front-span refresh, ~55 MB) + non-copy ~12.5 (card_record 2.8, kernel asks 2.5, list steps 2.4, merge_under_writes 2.0). Helpers spend ~8.7 ms in refresh asking and ~5.9 ms in takes; title threads ~7.7 ms in write faults.

## 2. The design (full text: W\MAX-ZEROCOPY-1.md, design + independent refute, verdict BUILD from stage 0)

- **Not** "the GPU reads game memory directly": that is a measured loss here (in-place constants: card wait 38 -> 119 ms; imported-heap loads 18-39x slower). Shaders keep using fast card copies; textures, descriptors, indirect args and hot read data stay copied.
- **Land in place (stage 1):** after a flight, a GPU pass merges the card copy's changed dwords straight into the title's pages (a heap opened on our own whole-section view of those pages), before the flight's fence - instead of us fetching and merging on the CPU later. Must follow the title-wins rule: bytes the title wrote after the flight was put keep the title's value. Must merge each dword with InterlockedCompareExchange + retry (the title can store single bytes into the same dword meanwhile).
- **Pull in place (stage 2):** the copy engine pulls dirty CPU-written blocks straight from the title's pages into the card copies.
- Needs `VICTORY_POOL_COMMIT=1` (the page pool is SEC_RESERVE today, victory-hle xmem.rs ~1005, and no heap accepts reserved pages).
- Expected (estimates after the refute): stage 1 about -3 to -5 ms; stage 2 about -5 ms more. Effort: stage 0 ~half a day, stage 1 3-4 days, stage 2 3-5 days.

## 3. State right now

| Piece | Where | Status |
|---|---|---|
| title_wins / landing_yield (CPU-path title-wins rule) | `friend/max-titlewins` (0153d5750) | built, unit-proven (500/500 vs console model); **user eye test running now** |
| Stage 0 probes (CAS/UAV on heaps opened on our view pages, view-B protect/unmap/remap while open, byte-race CAS vs plain store, commit cost, naming the 4 hot blocks) | MAX agent on `exp/max-zerocopy0` -> W\MAX-ZEROCOPY0.md | running |
| Batch stack (alias protect, OWN_CPUS, written_at, table_same, friend's heaps, throttle levels, range_memo, parback, texback) | `friend/max-batch9`, `-9c`, `-9d`, `-parback`, `-texback` | measured; see WORKBOARD |

## 4. Tasks you can take now (no game needed)

Pick one, tell MAX in WORKBOARD (prefix with your name), work on your own branch from `friend/max-titlewins`, every new behaviour behind a switch default 0 = byte-identical.

A. **The GPU merge shader** (stage 1 core): compute shader that, for each changed dword of a card-copy piece, CAS-merges into the title page heap, honouring a per-64 KiB-block title write stamp (titlewins.rs keep_bytes is the CPU reference) - byte-granular via masked CAS. Tests: byte-identical with the CPU title_wins path over random interleavings; a race test with CPU byte stores during the pass.
B. **Opening title pages as GPU heaps:** inplace::open From::Part on our whole-section view (inplace.rs ~225/273), 2 MiB parts, mapping to GPU addresses through the views table so aliases of one physical page share one address; VICTORY_POOL_COMMIT launch switch; residency. Tests on the 5080 (ignored by default).
C. **Hook points:** record the pass in send_late (host.rs ~9987) next to the card compare shaders (host/flight.rs ~279-511); relay_land (host.rs ~9576) skips landed-in-place pieces; place the titlewins stamp table where the pass can read it; switch registration (perf.rs ~752/1516, modmenu.rs ~511).
D. **Stage 2 design** (pull in place): which dirty CPU-written blocks qualify, copy-engine pull from the title pages, interaction with write tracking.
E. **Measure-only tooling:** a counter that splits "copying back" into fetch / merge / guard-open per frame in lean builds (the land/texback log targets do part of this).

## 5. Rules

- No game launches; MAX holds GAME-LOCK. BUILD-HOLD (`play-coolfox\BUILD-HOLD`) only around cargo, `-j 8`; never delete a hold you did not create.
- Commits: scrubbed identity (Marsietiss noreply) on the user's PC; your own GitHub identity is fine on your own clone; no personal emails; no game/console/publisher/company names in commit messages; Credit: lines for anything ported.
- No kit text in code, commits or notes. No code from projectleonida/mandy (ideas only, never credited).
- Hand back: a short note (what, tests with counts, judge plan) + branch name. MAX merges, builds and judges.
