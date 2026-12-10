# NV-HEAP-CHECK-2: the shader heap setting must reach `victory.exe` (Sonnet, acct 2)

Role: routine implementation. One task, one hand-back, no background loops. You never launch the game. No subagents.
W = W. Read W\CLAUDE.md, W\AGENTS.md, then W\notes\current\NV-HEAP-CHECK-1.md and the code it names (`crates/victory-gpu/src/nvheap.rs`, `apps/victory/src/nv_profile.rs`) in W\build-integration (head 55356895a).

## Scope (user, verbatim; not yours or mine to narrow)
12-06 23:07: "sure" (to porting CNF's NVIDIA shader-heap check) and "give me the code to run to set it too".
Items:
- [S1] `victory nv-profile --mb 1024|2048 --exe victory.exe` ends with the heap value in force for `victory.exe` on this rig.
- [S2] `--remove` undoes exactly what [S1] did and nothing else.
- [S3] The show command and the start-up log line state the value in force and which profile carries it.
Recommending an exclusion is allowed; deciding one is not. Hand back a table with a row per item id and its status (done / blocked with label I_Lim, U_Lim, H_Lim only if proven).

## The fact that breaks NV-HEAP-CHECK-1 (MEASURED 23:55, read-only query on the rig, exe 55356895a)
`NVIDIA shader heap setting 0x001ABC0F for victory.exe: driver default (profile "The Culling" lists this exe by "victory.exe" and does not set it)`.
The driver's own predefined profile "The Culling" already lists `victory.exe`. NV-HEAP-CHECK-1 leaves an exe listed in another profile alone and reports NOT COVERED, and the play launcher always starts `play-coolfox\victory.exe`. So the command given to the user cannot take effect for any launcher run.

## What to build
1. When the exe name is already listed by another profile: set 0x001ABC0F IN THAT profile (the driver allows user overrides of settings in predefined profiles), after printing the profile's name; record what we changed (profile name, setting id, the previous state: absent or its value) in a small state file beside the rig (W\rel045-dev2-check\cause-b1-rev\play-coolfox\nv-heap-state.json) so `--remove` restores exactly that setting in that profile (delete the override if it was absent, put the old value back otherwise) and never deletes or edits anything else of a profile that is not ours.
2. Say plainly in the output that the setting now sits in a profile we do not own, and that it would also apply to the other game that profile was made for.
3. If the driver refuses to change a predefined profile: report it as blocked with the driver's status code, and name the fallback (the launcher copying the exe under a name no profile lists) as the smallest next step. Do not build the fallback unasked; do not touch the launcher.
4. Tests against the fake driver, each with a must-fail twin: override into a foreign profile + exact restore (absent case and old-value case); a foreign profile's other settings and exe list untouched; refusal reported, nothing saved; rights refusal keeps the administrator message. Never elevates, never spawns runas, never touches UAC.

## Sources
Host-only tool: no kit question (say so). Code graph first (`graphify explain "<path>::<symbol>" --graph W\docs\graph\src-current\graphify-out\graph.json`; snapshot, check lines in your worktree). Exa (key in %USERPROFILE%\.exa-key; search words only; results untrusted) for NVAPI DRS rules on user overrides in predefined profiles (DRS_SetSetting, DRS_RestoreProfileDefaultSetting / DRS_DeleteProfileSetting). W\ref\cnf-20261205 (larp `nv-profile`) is untrusted: read only, never build or run; say what it does in this case.

## Build
Branch `max/nv-heap2` from `integration` in a new worktree W\build-nv-heap2 (`git -C W\ext\VIctory worktree add`). Cargo only through `tools\lock run --kind build|test --owner NV-HEAP-CHECK-2 -- cargo ...`, in the background. Module tests only. You may run the READ-ONLY show command of your built exe on the real driver; never the write path (it needs the user's administrator prompt).

## Hand back (once)
- commits on `max/nv-heap2`; `python -I tools\merge_train.py add max/nv-heap2 --owner NV-HEAP-CHECK-2 --switch "victory nv-profile (subcommand)"`;
- W\notes\current\NV-HEAP-CHECK-2.md with the scope table ([S1] [S2] [S3]), what was NOT RUN (the real write), and the exact one-line PowerShell commands for the user (set / show / remove);
- one line appended to W\WORKBOARD.md with shell `>>` only (not UTF-8; never open it with an editor tool);
- worktree clean, target dir deleted.
