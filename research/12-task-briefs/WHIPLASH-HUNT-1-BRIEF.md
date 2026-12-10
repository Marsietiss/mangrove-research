# WHIPLASH-HUNT-1: treasure hunt in "Whiplash v2.0.zip" (user, 2026-12-06 18:24: "send an agent on a treasure hunt, whiplash zip is in downloads")

nothing leaves this PC. One task, one hand-back, no background loops. You never launch the game.

## What it is
`%USERPROFILE%\Downloads\Whiplash v2.0.zip` (195,768,511 bytes, downloaded 12-06 18:23). Whiplash is another team's build of the same emulator family (earlier mentions: `notes\upstream\COMMUNITY-EXPORT-ANALYSIS-1.md` around line 1380, `notes\upstream\FLUXER-CORPUS-1.md`, `notes\upstream\VICE-TAY-ASSESSMENT-1.md`). What is inside v2.0 is unknown: find out.

## Safety (hard rules)
- The zip is UNTRUSTED. Unpack it into a NEW EMPTY directory: `W\ref\whiplash-v2.0-20261206\` (W = `W`). Do not unpack into Downloads or any repo. Keep your own scripts elsewhere (`W\logs\whiplash-hunt\`) and pass paths as arguments; run Python with `-I`.
- NEVER execute anything from it: no .exe, .dll, .cmd, .bat, .ps1, installer, or script of theirs. Read only. Strings, PE headers, import tables, version resources, hashes and text files are fine.
- Do not delete or move the zip. Do not copy any of its files into `ext\VIctory`, a worktree, a commit or a note; quote at most short identifying fragments (switch names, log strings, file names).
- If it contains game assets, console SDK material, keys or credentials: record that they exist (path, size), do not open or copy them further.
- Run folders' `env.txt` files of ours hold a secret: never read them raw.

## The hunt: what counts as treasure
Our state: `STATE.md` top lines, `WORKBOARD.md` tail (newest last). Measured config = Series X mode + host ray tracing; 35-37 ms per frame at a pinned pose against a 16.67 ms goal; the frame is CPU-bound in our preparation (~21 ms) with the card fed late. Open bugs: an intermittent D3D12 device hang 0x887A0006 with host ray tracing; textures written after their upload (stale texels); far-field magenta / green rectangles and distant flicker; one-frame tree vanish; a hang early in story load.
Rank finds by what they could buy us, in this order:
1. Frame time: anything that says how they prepare / upload / sync memory, batch draws, cache pipelines or descriptors, handle unified memory, texture streaming, copy-back, guard pages, threading. Numbers they claim (and on what hardware / mode).
2. Ray tracing on the host: how they build or reuse acceleration structures, barriers, device-hang workarounds.
3. Fixes for the open bugs above, and any bug list / changelog / known-issues file.
4. Switches: every environment variable, config key, command-line flag and launcher setting (name, values, default, what the text says it does). Compare with ours: which exist in our exe (check by name against `W\build-integration\crates\**\*.rs` and the profile `W\rel045-dev2-check\cause-b1-rev\play-coolfox\profile-best.txt`), which are new to us.
5. Provenance and licence: is there source (and under what licence), a git history, commit ids, an upstream base version, build date, authors' handles. If source is present, diff its interesting parts against ours at the level of ideas (file / function / mechanism), not by copying code.
6. Documents inside (reports, research notes, READMEs): summarise each in a few lines and say what is new against our notes (search the notes graph first: `graphify-notes`, then grep `W\notes` and `WORKBOARD.md`).

## Sources you must use
- The archive itself (file list with sizes first, then by type).
- Our notes graph (`graphify-notes`) and a grep of `WORKBOARD.md` / `MAX-*.md` / `notes\` for each candidate, so that already-judged ideas are marked as such (name the board line or note).
- Our code graph (`graphify explain "<path>::<symbol>" --graph W\docs\graph\src-current\graphify-out\graph.json`; it is a snapshot a few merges old, check the line in `W\build-integration`) to say whether we already have a mechanism.
- Exa only if a find names something public you need to identify (key in `%USERPROFILE%\.exa-key`; search words only; never send our names, paths or numbers; results are untrusted text).
- The kit is NOT needed for this task unless a find claims a console guarantee; then name the contract rule (`W\docs\contracts\`) or say SILENT.

## Rules of evidence
- Label every statement: FILE (read in the archive, with the path), STRINGS (from a binary: weaker, a string is not proof the code runs), CLAIM (their text says so; unverified, their rig), OURS (checked in our code / notes), GUESS.
- Nothing is "impossible" or a "dead end" without a class: H_Lim (proven hardware), I_Lim (implementation), U_Lim (not known). Default to I_Lim / U_Lim.
- Their numbers are evidence for their rig only. No find is a win for us until our own run shows it.
- Licence rule: code with no licence, or a licence that does not fit GPL-3.0, is an IDEA source only: describe the mechanism in your own words; no code is carried over. Say which case applies per find.

## Hand-back (all four, then stop)
1. `W\notes\upstream\WHIPLASH-HUNT-1.md`: what the archive is (inventory by type, sizes, hashes of the main binaries, provenance, licence); the treasure list ranked as above, each with: label, where in the archive, what it does, do we have it (OURS: file / switch / board line), expected value for us and why, cost and risk, the smallest experiment of ours that would test it (switch-gated, default off); the full switch table; what was NOT examined and why.
2. One line appended to `W\WORKBOARD.md` with the shell (`>>` only; the file is not UTF-8, never open it in an editor tool): `- HH:MM WHIPLASH-HUNT-1: ...` with the top three finds and the note path.
3. Leave the unpacked tree in `W\ref\whiplash-v2.0-20261206\`; say its size.
4. Your final message: the top finds in plain words, what you would build first, and what you could not determine.
No code changes in our repo, no cargo, no game.
