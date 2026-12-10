# NV-HEAP-CHECK-2: the shader heap setting must reach `victory.exe`

Branch `max/nv-heap2` (5a79022b9; code c77dfc00d), worktree `W\build-nv-heap2` from integration 55356895a, queued on the merge train (owner NV-HEAP-CHECK-2, switch "victory nv-profile (subcommand)"). Sonnet, acct 2. Host-only tool: no kit question (nothing the title can see).

## The problem (MEASURED 23:55 by MAX, and again by me with the new exe: show command, real driver, no rights)
`NVIDIA shader heap setting 0x001ABC0F for victory.exe: driver default (profile "The Culling" lists this exe by "victory.exe" and does not set it; driver library loaded)`.
The driver's own profile "The Culling" already lists `victory.exe`; the launcher always starts `play-coolfox\victory.exe`. NV-HEAP-CHECK-1 left such an exe alone ("NOT COVERED"), so its command could not take effect for a launcher run.

## What changed (`crates/victory-gpu/src/nvheap.rs`, `apps/victory/src/nv_profile.rs`, `main.rs`, CHANGES.md)
- `nv-profile --mb 1024|2048`: an exe that another profile lists gets 0x001ABC0F IN THAT profile (name printed). Exes nobody lists still go into our profile `VIctory (shader heap)`, which is now created only when some exe needs it.
- Before the change, the previous state of that ONE setting in that profile (absent, or its value) is written to `nv-heap-state.json` (default: beside the running exe, i.e. `play-coolfox\nv-heap-state.json` when run from there; `--state <file>` moves it). Order: state written, then driver saved; if the save fails the old state is put back; if the state cannot be written nothing is saved. A second set keeps the ORIGINAL previous state (unless someone else changed the value in between: then theirs is the new previous).
- The output says plainly: the setting now sits in a profile that is not ours and also applies to the other game that profile was made for. It then prints, per exe, the value read back from the driver.
- `--remove`: for every record, puts back the old value, or takes the setting out again when it was absent (`NvAPI_DRS_DeleteProfileSetting`, id 0xE4A26362; NVIDIA's text: "deletes a setting or sets it back to predefined value"; interface id from the public nvidiaProfileInspector wrapper, EXA). Then deletes our own profile if present. Never deletes or edits another profile, its exe list or its other settings; a record naming any other setting id is left alone and kept. Record whose profile is gone: said, nothing restored. If the live value is not the one we set, it says so and still restores the pre-change state.
- Driver refuses a foreign profile (any status except the rights one): `BLOCKED: ... (call, status N); nothing was changed. Smallest next step: the launcher starts a copy of the exe under a name no driver profile lists` (not built, launcher not touched, as briefed). Rights refusal (-137) keeps the administrator message. No elevation, no runas, no UAC.
- S3: the show command and the start-up log line are the same text: value, profile, `matched` name; when the profile is not ours the line adds "a driver profile, not ours: the value is shared with whatever else it lists". Show also prints the recorded override (profile, set value, before) and the state path.

CNF's own `larp nv-profile` (read only, never run): in this case it also sets the heap in the foreign profile, but keeps no record, and its own text says "remove will not undo that one". Ours differs only in the record + exact restore + the notice.

## Scope table (SCOPE-GATE-1)
| id | item | status | evidence |
|---|---|---|---|
| S1 | `nv-profile --mb 1024\|2048 --exe victory.exe` ends with the heap value in force for victory.exe | code done; real write NOT RUN: blocked on the user's administrator prompt, label U_Lim (whether this driver accepts a user override in the predefined profile "The Culling" is unknown until the user runs it; the brief and NVIDIA's docs say SetSetting adds/modifies a setting in a profile) | 26 module tests (cargo test -p victory-gpu --lib nvheap, exit 0, 00:0x): `install_sets_the_heap_in_the_foreign_profile_absent_case` (value in force read back = 2048 MiB in "The Culling", our profile not created), `foreign_refusal_is_reported_blocked_and_saves_nothing`, `write_refused_for_rights_says_administrator...`, `an_unwritable_state_file_stops_before_the_save`, `a_failed_save_puts_the_state_back`; `cargo build -p victory` exit 0 |
| S2 | `--remove` undoes exactly what the set did and nothing else | code done; real write NOT RUN: blocked on the user's administrator prompt, label U_Lim (same reason; and whether DeleteProfileSetting on a user-added setting in a predefined profile leaves the profile as before is also only documented, not measured) | tests: `remove_restores_the_absent_case_and_touches_nothing_else` (whole profile equal to the original, incl. other settings and exe list), `remove_restores_the_old_value`, `a_second_set_keeps_the_original_previous_state`, `mixed_run_and_remove_...`, `remove_without_a_record_leaves_foreign_profiles_alone`, `remove_never_touches_a_record_for_another_setting`, `remove_with_the_profile_gone_says_so`, rights refusal keeps the record |
| S3 | show command and start-up log line state the value in force and which profile carries it | done | real driver, show command of the built exe (read only, no rights): prints the line above with profile "The Culling"; same `line()` function feeds the start-up log; `install_sets_the_heap_in_the_foreign_profile_absent_case` checks the line after a set names the profile and "not ours"; the real driver also resolved all 13 interface ids including the new delete call (otherwise the line would say "library could not be loaded") |

No item was excluded or narrowed. I recommend none.

## NOT RUN
- The real write (set) and the real restore (remove): they need the user's administrator prompt; I never elevate. Untested against the real driver: `SetSetting` / `DeleteProfileSetting` / `SaveSettings` on "The Culling".
- The start-up log line inside a real game launch (no game launched; same function as the show command).
- Whether 1024/2048 MiB changes anything for 0x887A0005 / our 0x887A0006 hang: unknown (U_Lim), CNF's claim only.
- Restore precision (I_Lim, our implementation): if the profile's previous value was the driver's OWN predefined value, `--remove` writes that value back as a user setting instead of returning to "predefined". The effective value is the same; only the "predefined" flag differs. Not distinguished because the brief says "put the old value back".
- Not run: full check.py / merge train (MAX's).

## Commands for the user (after the merge train builds an integration exe that contains this; the current rig exe does not have the foreign-profile code)
Each is ONE line for PowerShell; set and remove need "Run as administrator". `$e` = the newest `victory-integration-*.exe` in the rig folder; the state file then lands in that folder as `nv-heap-state.json`.

Set 2048 MiB (admin; puts it into the profile that lists `victory.exe`, "The Culling" on this PC, and also covers the exe you run):
```
$d='W\rel045-dev2-check\cause-b1-rev\play-coolfox'; $e=(Get-ChildItem $d -Filter 'victory-integration-*.exe' | Where-Object Name -notlike '*tracy*' | Sort-Object LastWriteTime -Descending | Select-Object -First 1).FullName; & $e nv-profile --mb 2048 --exe victory.exe
```
Show (no admin; value, profile, recorded override):
```
$d='W\rel045-dev2-check\cause-b1-rev\play-coolfox'; $e=(Get-ChildItem $d -Filter 'victory-integration-*.exe' | Where-Object Name -notlike '*tracy*' | Sort-Object LastWriteTime -Descending | Select-Object -First 1).FullName; & $e nv-profile --exe victory.exe
```
Remove (admin; restores exactly what was recorded, then deletes our profile if it exists; run it with the same exe folder as the set):
```
$d='W\rel045-dev2-check\cause-b1-rev\play-coolfox'; $e=(Get-ChildItem $d -Filter 'victory-integration-*.exe' | Where-Object Name -notlike '*tracy*' | Sort-Object LastWriteTime -Descending | Select-Object -First 1).FullName; & $e nv-profile --remove
```
1024 instead of 2048 for the smaller size. Restart the game after setting (the driver reads the value when the process loads). The setting in "The Culling" also applies to that game. If the set prints `BLOCKED`, nothing was changed; the smallest next step is the launcher copying the exe under a name no profile lists (not built).
