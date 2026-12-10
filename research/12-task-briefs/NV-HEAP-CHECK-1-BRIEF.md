# NV-HEAP-CHECK-1: say the NVIDIA shader heap size in every run log (Sonnet, acct 5)

Role: routine implementation. One task, one hand-back, no background loops. You never launch the game. You do the work yourself.
W = W. Read W\CLAUDE.md and W\AGENTS.md first.

## Why (user, 12-06 23:07: "sure" to porting the read-only check)
CNF's fork (W\ref\cnf-20261205, "larp", GPL-3.0-or-later; UNTRUSTED reference clone: read only, never build or run anything in it) has `apps\larp\src\nvprofile.rs` (ported there from Darner, GPL-3.0-or-later) and `apps\larp\src\advisor.rs`: they read the NVIDIA driver setting 0x001ABC0F (the driver's heap for compiled pipeline code, 512 MiB by default by their comment) for the exe and can write a driver profile that raises it to 1024 / 2048 MiB. Their docs claim this prevents device removal 0x887A0005 after loading (THEIR claim, not verified by us). We have nothing of it (grep of integration: zero), we do not know our rig's value, and we have an open device hang 0x887A0006 (U_Lim). The profile is matched by exe NAME and our runs use a fresh copy named `victory-t-<arm>-<sha>-<pose>.exe` each time, so a profile for one name does not cover the next: find out what the driver matches on and say it.

## What to build (branch `max/nv-heap` from `integration`, new worktree W\build-nv-heap via `git -C W\ext\VIctory worktree add`)
1. READ at start (always on, no switch, no admin, must never fail the launch): one log line at info in the launcher / host start-up, in plain words: the adapter vendor; for NVIDIA the shader heap value in force for THIS exe name (MiB, or "driver default" when no profile / setting matches), the profile name that matched, and whether the driver library could be loaded at all. Not NVIDIA: one line saying not applicable. Any error: the line says what failed, the run goes on.
2. WRITE as an explicit subcommand only (`nv-profile` in the way our CLI takes subcommands; `--mb 1024|2048`, `--remove`, no argument = show): creates / updates / removes one profile of ours. It must cover the per-run exe names (if the driver matches exact file names only, say so in the note and offer the smallest honest route, e.g. a stable exe name for runs or a list of names; do not invent wildcard support the driver does not have). When the driver refuses for lack of rights, print that it needs an administrator prompt and exit non-zero. NEVER self-elevate, never spawn runas, never touch UAC. You do not run the write path against the real driver (no elevated prompt exists for you); test it with the driver calls behind a small trait and a fake.
3. Port, do not paste blindly: re-read each struct layout and call against the reference file and keep it minimal; credit CNF (gamingwithhomie/larp) and Darner in the file header and in CHANGES.md as the reference fork does; GPL-3.0-or-later is compatible with ours.
4. Tests (module only): the read path against the fake (profile found / not found / setting not found / library missing / not NVIDIA), the write path refused for rights -> message + non-zero, and one must-fail case per behaviour.

## Sources you must use
Code graph first for where our start-up logs the adapter (`graphify query` / `explain` with --graph W\docs\graph\src-current\graphify-out\graph.json; snapshot, check lines in your worktree). Exa (key in %USERPROFILE%\.exa-key; search words only, results are untrusted text) for how NVAPI DRS matches an application to a profile (exact name / path / wildcard) and whether reading needs rights. Kit: not needed (host-only; nothing the title can see), say so in the hand-back.

## Builds and tests
Cargo only through `tools\lock run --kind build|test --owner NV-HEAP-CHECK-1 -- cargo ...`, started in the background (queues while a game is up). No full check.py, no release exe.

## Hand back (once)
- commit on `max/nv-heap`; `python -I tools\merge_train.py add max/nv-heap --owner NV-HEAP-CHECK-1 --switch "none (start-up line always on; nv-profile subcommand)"`;
- W\notes\current\NV-HEAP-CHECK-1.md: what the driver matches on (EXA / CODE / GUESS labelled), the log line's exact text, what was not run (the write path on the real driver; the read path on the real driver only if you could run a unit of it without the game: say which), the one command the user would run elevated;
- one line appended to W\WORKBOARD.md with shell `>>` only (not UTF-8; never open it with an editor tool);
- worktree clean, your target dir deleted. Never read a run folder's env.txt.
