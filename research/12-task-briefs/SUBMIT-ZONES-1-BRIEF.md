# SUBMIT-ZONES-1: zones for the 19.5 ms of unzoned time inside submit_inner (Sonnet, acct 5)

Role: routine implementation. One task, one hand-back, no background loops. You never launch the game.
W = W. Read W\CLAUDE.md and W\AGENTS.md first.

## Why (MEASURED)
First Tracy capture of the base config (W\logs\prof\basep-20261206-220743.txt, 446 frames, 45 ms a frame): the submitting thread is busy 43.2 ms a frame. The zone "submit: the submission lock" (crates/victory-gpu/src/host.rs, about line 12769; it covers the whole of `submit_inner`) has 19.5 ms a frame of SELF time, i.e. time in no child zone. Until that is split we do not know what the largest single cost of the frame is. User rule: decompose a cost by step before optimizing it.
Outside stack samples of the same thread (W\logs\prof\census-20261206-214916.stacks.txt; aggregate with `python -I tools/stackagg.py <file> --anchor submit_inner --thread victory-submit --top 30 --depth 2`) name candidates: `wide_each_from_at` (18%, mostly parked at shadow.rs about 4026), `heap_twin::sync` (11%), `watch::ask_once` (8%), descriptor drop (5%), `record_own_prelude` (4%). Use them to choose where zones go; they are samples, not the answer.

## What to build
Branch `max/submit-zones` from `integration` (now c8e6f3821) in a new worktree W\build-submit-zones (`git -C W\ext\VIctory worktree add`).
1. Tracy zones (the existing macro / helper the code already uses for zones; feature `tracy` only, nothing in a normal build) so that the self time of the submission-lock zone falls under 2 ms a frame: one zone per step of `submit_inner` in source order, and inside any step that the stack samples show above 3% a zone per sub-step (waits apart from work: a park / condvar wait / fence wait gets its own zone named as a wait, with what it waits for).
2. Zone names in the house style: plain words, what the step does (see the existing names in the capture summary).
3. No behaviour change. No new switches. No log lines. Do not touch files other agents are editing: `host/heap_twin*` internals beyond adding zones at call sites are WRITE-WATCH-1's (W\build-twin-upload), `hostrt/sites.rs` is HOST-RT-REFLECT-1's.

## Sources you must use
Code graph first: `graphify explain "crates/victory-gpu/src/host.rs::submit_inner" --graph W\docs\graph\src-current\graphify-out\graph.json` (snapshot: lines are behind, check them in your worktree). Kit and Exa: not needed (host-only instrumentation); say so in the hand-back.

## Builds and tests
Every cargo call through `tools\lock run --kind build|test --owner SUBMIT-ZONES-1 -- cargo ...`, started in the background (it queues while a game is up). Check both `cargo check -p victory-gpu` and `cargo check -p victory-gpu --features tracy` (see tools\prof.py for the exact feature / profile the tracy exe is built with). No full check.py, no release exe.

## Hand back (once)
- commit on `max/submit-zones`; `python -I tools\merge_train.py add max/submit-zones --owner SUBMIT-ZONES-1 --switch "none (tracy feature only)"`;
- W\notes\current\SUBMIT-ZONES-1.md: the list of zones added (name -> file:line -> what it covers), which steps you could not zone and why, and what the stack samples already suggest is inside the 19.5 ms (label MEASURED / CODE / GUESS; a limit is I_Lim or U_Lim unless a hardware limit is proven);
- one line appended to W\WORKBOARD.md with shell `>>` only (the file is not UTF-8; never open it with an editor tool);
- worktree clean, your target dir deleted.
Never read a run folder's env.txt (it holds a secret); use `python -I tools\session_start.py --env "<run folder>"` if you need one.
