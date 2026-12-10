# NV-HEAP-CHECK-1: the NVIDIA shader heap (setting 0x001ABC0F) in every run log

Branch `max/nv-heap` (worktree `W\build-nv-heap`), from integration 95a2e17f2. Resumed session; the first agent's uncommitted work was kept, committed (59727c3ea) and finished. Switch: none (the start-up line is always on, read only; `victory nv-profile` is an explicit subcommand). Kit: not needed (host only, nothing the title can see).

## What it is
- READ, every launch: `crates/victory-gpu/src/nvheap.rs` `log()`, called from `host.rs` `create()` right after the adapter is found. One `info` line. No admin, no switch; a missing driver library, a driver error, a non-NVIDIA card, no adapter, even a panic only changes the text of the line (the panic is caught); the run goes on.
- WRITE, only `victory nv-profile` (`apps/victory/src/nv_profile.rs`): no argument = show; `--mb 1024|2048` = create/update our profile `VIctory (shader heap)` and list exe names in it; `--remove` = delete our profile; `--exe <name>` (repeatable) and `--dir <folder>` (every `victory*.exe` in it) widen the list; the running exe's own name is always in the list. When the driver refuses for rights (`NVAPI_INVALID_USER_PRIVILEGE`, -137) it prints "the driver refused the change: it needs an administrator prompt (open PowerShell with Run as administrator and run the command again); nothing was changed" and exits non-zero. It never elevates, never spawns runas, never touches UAC. An exe already listed in another profile is left alone and reported `NOT COVERED` (exit non-zero).
- The driver calls (NvAPI DRS through `nvapi64.dll`, interface ids, struct layouts) are a port of CNF's `nvprofile.rs` (which ported Darner's); re-read against it, minimal (12 calls), struct sizes asserted at compile time. They sit behind the `Drs` trait; the logic is tested on a fake. Credit: CNF (gamingwithhomie/larp) and Darner, both GPL-3.0-or-later, in the module header, CHANGES.md and CREDITS.md.

## The log line (exact text, grep `NVIDIA shader heap`)
- value set: `NVIDIA shader heap setting 0x001ABC0F for victory.exe: 2048 MiB (0x80000000; profile "VIctory (shader heap)" lists this exe by "victory.exe"; driver library loaded)`
- no profile (measured on this PC by the unit test, exe name nobody lists): `NVIDIA shader heap setting 0x001ABC0F for <exe>: driver default (no driver profile lists this exe name; driver library loaded; the global base profile is not read)`
- profile without the setting: `... driver default (profile "<name>" lists this exe by "<matched>" and does not set it; driver library loaded)`
- library missing / driver error: `... not read, the driver library could not be loaded (<why>)` / `... not read, the driver query failed (<why>)`
- not NVIDIA: `NVIDIA shader heap setting 0x001ABC0F: not applicable (adapter "<name>", vendor 0x1002, is not NVIDIA)`
- "driver default" means: no app profile gave a value. It does NOT say 512 MiB: that number is CNF's comment (their claim, not measured by us), and the global base profile is not read (a base-profile value would apply too; the line says so). So the log states what the exe's own profile holds, never an invented number.

## What the driver matches on
- EXA (NVAPI reference, docs.nvidia.com/nvapi, `NvAPI_DRS_FindApplicationByName`): given a fully qualified path, it always returns the profile the driver will apply for that path; a bare name may return `EXECUTABLE_PATH_IS_AMBIGUOUS` if several profiles match. `GetApplicationInfo` needs the name to match exactly what the profile stored. The programming guide: one exe belongs to one profile in the whole system; the driver reads its settings only when the process loads the NVIDIA DLL, so a change needs a restart of the game, and a save is needed before the next process starts.
- EXA (same guide): reading and browsing needs only a session + LoadSettings; the rights check is on the change (SaveSettings), CODE (CNF nvprofile.rs:297 maps -137 on save to "run from an administrator prompt"). The unit test `real_driver_read_is_harmless` ran the read path on this PC's real driver as a normal (non-admin) process: it returned "driver default ... driver library loaded", so the read works without rights here (MEASURED, no game).
- Entries are file names (as the NVIDIA control panel stores them). No wildcard: NvAPI has none that we know of, none is invented here (a `*` stays a literal character; test `exe_names_are_bare_exact_and_unique`). GUESS (high, standard NVIDIA profile behaviour, not measured by us): a bare-name entry such as `victory.exe` applies to that file name from any folder; the read asks the full path first (the documented, unambiguous call), then the bare name.
- Consequence for our rig: a profile covers the exact names listed. The launcher (`Play-mangrove.cmd`) always starts `play-coolfox\victory.exe` (a fresh copy of the chosen exe is made as `victory.exe` each launch), so ONE entry `victory.exe` covers every launcher run, whatever exe it was copied from. The A/B and profile runs that copy to `victory-t-<arm>-<sha8>-<pose>.exe` get a new name each time and are NOT covered until that name is listed (`--exe <name>`, or `--dir <folder>` for the ones that exist); the smallest honest route is to launch through `victory.exe`, or to run `nv-profile` again after the names exist. The log line of each run says whether it was covered.

## Tests (module only; through tools\lock, no full check, no exe)
`cargo check -p victory-gpu` and `cargo test -p victory-gpu nvheap` passed (15 tests, 23:25): read: profile found / exe not listed (must-fail: no value reported) / profile without the setting (must-fail) / library missing / driver error not shown as a value (must-fail) / open failure / not NVIDIA and no adapter / path-then-name lookup; write: create + list, run twice (no duplicates), another profile left alone and `NOT COVERED` (must-fail: no silent claim), refused for rights = administrator message and nothing saved, sizes other than 1024/2048 refused, remove deletes only ours. `cargo check -p victory` (the subcommand): see the board line.

## NOT run
- The write path on the real driver (no administrator prompt for me; by design). The write code of `Nvapi` (CreateProfile / CreateApplication / SetSetting / SaveSettings / DeleteProfile) is therefore untested against the real driver: only the trait logic is tested on the fake. First real use is the user's command below; `nv-profile` without arguments afterwards shows the result, and `--remove` undoes it.
- The start-up line inside a real game launch (no game launched). The same code ran in the unit test.
- Whether a bigger heap changes anything for 0x887A0005 / our 0x887A0006 hang: unknown (U_Lim); CNF's claim only.

## Commands for the user (after the merge train builds the next integration exe, which contains `nv-profile`; the current rig exe 95a2e17f2 does not)
`$d` is the rig folder. Each is ONE line for PowerShell; the first and third need "Run as administrator".

Set 2048 MiB (admin; covers `victory.exe`, the exe named here, and nothing else):
```
$d='W\rel045-dev2-check\cause-b1-rev\play-coolfox'; $e=(Get-ChildItem $d -Filter 'victory-integration-*.exe' | Where-Object Name -notlike '*tracy*' | Sort-Object LastWriteTime -Descending | Select-Object -First 1).FullName; & $e nv-profile --mb 2048 --exe victory.exe
```
Show the value (no admin; prints what the driver holds for the newest integration exe and `victory.exe`):
```
$d='W\rel045-dev2-check\cause-b1-rev\play-coolfox'; $e=(Get-ChildItem $d -Filter 'victory-integration-*.exe' | Where-Object Name -notlike '*tracy*' | Sort-Object LastWriteTime -Descending | Select-Object -First 1).FullName; & $e nv-profile --exe victory.exe
```
Remove our profile (admin):
```
$d='W\rel045-dev2-check\cause-b1-rev\play-coolfox'; $e=(Get-ChildItem $d -Filter 'victory-integration-*.exe' | Where-Object Name -notlike '*tracy*' | Sort-Object LastWriteTime -Descending | Select-Object -First 1).FullName; & $e nv-profile --remove
```
Use 1024 instead of 2048 for the smaller size. To cover every exe already in the folder add `--dir $d` (89 names at 12-06). Never run CNF's own `larp nv-profile` (CNF-MATCH-1 lines 38, 128). Restart the game after setting: the driver reads the value when the process loads. This changes the driver for every program named in the profile; `--remove` takes it all away.

## Scope table (SCOPE-GATE-1; every item, with the status the record holds)
| id | item | status | evidence |
|---|---|---|---|
| S1 | read at start, always on: one log line (adapter vendor; NVIDIA: heap value for this exe name, matching profile, library loaded) | done | `nvheap::log` called from `host.rs` create(); 15 module tests incl. real-driver read on this PC (23:25); not seen inside a real launch (no game run by me) |
| S2 | `nv-profile` subcommand (show, --mb 1024/2048, --remove, per-run names, admin message, no self-elevation) | done (write path untested on the real driver by design) | `cargo check -p victory` exit 0 (23:36); write logic tested on the fake (rights refusal -> administrator message, nothing saved) |
| S3 | note: what the driver matches on, EXA/CODE/GUESS | done | section "What the driver matches on" |
| S4 | credit CNF + Darner in header, CHANGES.md (and CREDITS.md); tests with a must-fail case per behaviour | done | nvheap.rs header, CHANGES.md, CREDITS.md; must-fail tests named in the Tests section |

Not done / open: the write path against the real driver and the start-up line inside a real launch (both need the user: admin prompt / a game run). No item was excluded.
