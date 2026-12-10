# CARD-STEPS-LATE-1 (Opus): learned pages without the wait: every learned-page fill at the card's turn (MAX, 2026-12-06 23:45)

Task name: CARD-STEPS-LATE-1. One task, one hand-back, no background loops. You never launch the game. Cargo only through `tools\lock`, in the background.

W = `W`. Your own worktree (create it): `W\build-steps-late`, branch `max/steps-late` (`git -C W\ext\VIctory worktree add W\build-steps-late -b max/steps-late integration`; integration = 9c5ea1671 or newer).

## The user's words (2026-12-06 ~23:40)
"late fills should suffice right? if the card can not keep up at the moment it should be able to catch up"

## Measured (exe 9c5ea1671, Series X + host RT, shop pose; logs `W\rel045-dev2-check\cause-b1-rev\bvh-runs\<run>\victory.log`, never read env.txt there)
| run | switches (beside the base) | frame | waits |
|---|---|---|---|
| 20261206-204446 (base3) | none | 39.8 / 36.0 ms | 0.1 settles a frame, 0.5 ms waiting for the card; card ~84% busy |
| 20261206-205848 (base4) | CARD_STEPS_COUNT=1, CARD_STEPS_LEARN=1 | 82 ms | 3.0 settles, 42.0 ms ("title memory read 3.0: a fill of upload memory 3.0"); 1 page learned, 3.00 submissions refused for a learned page; card ~42% busy |
| 20261206-211252 (base5) | + LATE_FILLS=1 | slower still (user's eye; stopped early) | 1.8 settles, 60.8 ms; 6 pages learned; 1.75 submissions refused; 11.0 fills in 1.00 submissions done at the card's turn; card ~28% busy |
The count says the defect is real: 31-34 (base4) / 140 (base5) CPU fills a frame differ from title memory at landing (region 0xd40000000..0xd80000000), 0 on the card. That is the stretch / near-black near level of detail family (`W\notes\current\CAR-RENDER-1.md` sec. 2: read it in full).
NOT KNOWN (U_Lim): why a wait is 20-34 ms each while the card is mostly idle. GUESS (MAX): `settle` for "title memory read" waits for the flights to LAND (copy-back by the relay thread: its line says 32.6 ms landing a frame in base4 against 5.5 in base3), not for card work. Find out from the code and say it with the lines; do not take the guess.

## Build
In `crates\victory-gpu\src\host\card_steps\learn.rs` (+ its callers), behind the existing switches (unset = byte for byte today; `VICTORY_LATE_FILLS=1` keeps its meaning or gets a new value `2`: your call, say which should be the base):
1. A submission with a fill on a learned page never makes the submitting thread wait: its learned-page fills are done at the card's turn (the `put_off` path), for every kind the path refuses today. Name each refusal today (reads something a flight writes; done on the card; others you find) with its count from run 211252's lines, and for each give the route: e.g. a fill that reads bytes a flight writes is done after THAT flight's landing by the same worker (ordering by the flight's fence + its landing), a fill done on the card becomes a copy recorded at the head of the submission. Where a route is not valid, the fill keeps today's wait and is counted by reason.
2. The wait itself, where one remains: wait only for what the fill reads (the flights writing those bytes), not for every flight and not for landings it does not need.
3. Admission line per frame (target `victory_gpu::host::card_steps::learn`): submissions with learned-page fills = all fills put off + waited (by reason) + ...; unaccounted 0; ms the submitting thread waited; ms the card stood behind our fence.
4. Tests, each with a case that must fail: a learned-page fill that reads a flight's bytes sees them after the landing (fails if done before); the submitting thread does not block (a test hook counts settles: 0); the card's queue order is kept (no later submission runs before the put-off one); the worker always signals (panic path).
Contract: the header's map (CP-A25, CP-A2 / GX-A19 / LD-A16 SILENT on the moment of the read, LD-A1) already covers reading at the card's turn; say for each new route which rule it keeps. Deadlock argument for each new fence wait, as the header does.
Sources: code graph first (`graphify explain "crates/victory-gpu/src/host/card_steps/learn.rs::<symbol>" --graph W\docs\graph\src-current\graphify-out\graph.json`), the port's source named in the header (trustno1-coder/VIctory-NVIDIA: is there a later version of put-off there? `W\ref\` clones, read only), notes graph / grep `W\notes`, `W\WORKBOARD.md` for "LATE_FILLS", "learned page", "CARD_STEPS_LEARN", "settle". Related work running now: TWIN-EXACT-2 (copies recorded on the card's timeline for two-writer parts): do not touch `heap_twin.rs`.

## Hand-back
Branch queued on the merge train (`python -I tools\merge_train.py add max/steps-late --owner CARD-STEPS-LATE-1 --switch "..." --worktree W\build-steps-late`), `W\notes\current\CARD-STEPS-LATE-1.md` (cause of the long waits with lines, routes per fill kind, tests, the ONE arm MAX launches and the lines that judge it: settles a frame, ms waited, differing fills, frame ms against base3's 39.8 / 36.0; what is not verified), one WORKBOARD line (shell `>>` only; never an editor or sed -i on that file), final message in plain words, target dir deleted. Module tests only (`cargo test -p victory-gpu --lib card_steps::` through the lock).

## Read first (earlier work on the same wait: do not rediscover; say where you differ)
`W\notes\copies\SETTLE-WAIT-DESIGN-1.md`, `W\notes\copies\SETTLE-10MS-1.md`, `W\notes\copies\LATE-UPLOAD-RACE-DESIGN-1.md` (what a settle waits for and why; the late upload race), `W\notes\current\CAR-RENDER-1.md`.
