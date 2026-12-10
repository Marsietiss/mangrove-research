# GRAPEJUICE-PATCHES-1: GrapeJuice429/darner-controls-test v2026.12.04-controls.1

2026-12-05 ~21:5x, research sub-agent. no PR/issue comment. Nothing built, run or launched; no script, exe or `.py` of theirs was run (read as text only).
Sources used: code graph was being rebuilt, so Grep on `build-codex-full-arch` (b4ea9748c) and `build-play` (9498c7bc2); board grep; `docs\contracts\MEM.md`; `MEM-REDUCE-1.md`; Darner e6245bf in `ref\darner\repo` for the code the patches sit on. Exa/kit: not used (no web or console-behaviour question; kit text not needed for these hunks). Labels: CODE / MEASURED / GUESS.

## 0. Verdict (one screen)

| patch | verdict | one line |
|---|---|---|
| `startup-memory.patch` (12-03) | **SKIP as shipped; if wanted, PORT BEHIND A SWITCH, OFF BY DEFAULT, and never together with the ARCH-1 import** | It is a Wine-era feature (file-backed physical pages) opened up for native Windows. We have none of its base (no sparse page file, no `CARD_CPU_FILE`, no `use_page_files`). Its default gate (`free commit < 40 GiB`) is TRUE on our rig, and a file-backed section cannot be GPU-imported, so on our rig it would turn off the zero-copy import for every 256 MiB section. The problem it fixes (commit-limit exhaustion) is not our limit now. |
| `controls.patch` (12-04) | **PORT AS DEFAULT, defaults only (about 10 table lines + 1 test + README row)** | Our `controls.rs` already has everything the patch adds as a mechanism (rebindable layouts, right-stick and left-stick outputs, an F-menu page built from the same table). Only the default key table lacks I/J/K/L and the vehicle U/O pitch. No code from the patch applies. |
| `bindings.ini` | **SKIP** (we have no `bindings.ini`; we use `[controls]` in `victory.toml`) | its content is the model for the default-table edit above |

Licence: patches carry no per-file headers; the README says "The Darner modifications use GPL-3.0-or-later", LICENSE is the GPLv3 text. We may take GPL-3.0-or-later code with attribution. The "XCL decoder under GPL-2.0-only" and the "BCPack table outside its license" are in the Darner base revision (README line 63), NOT in these two patches (checked: the patches touch only `play.rs`, `run.rs`, `xmem.rs`, `menu.rs`, `gameinput.rs`, `mnk.rs`, `bindings.ini`). Taking only these hunks does not take them. Our port of either part is a rewrite in our own code anyway (section 2 and 3), with a credit line.

## 1. The kit (clone, read-only)

`W\ref\grapejuice-controls-20261205\` at tag `v2026.12.04-controls.1` (tag object 0727b682; commit c7107b1 "Publish reproducible Darner controls patches and Windows tester launcher", GrapeJuice429, 2026-12-04 17:31 -0800). Clean checkout, nothing run.

| file | bytes / lines | what | licence mark |
|---|---|---|---|
| `startup-memory.patch` | 8,038 B / 171 lines | 4 files: `apps/darner/src/play.rs`, `apps/darner/src/run.rs`, `crates/darner-hle/src/modules/xmem.rs` (6 hunks + 2 new tests), no other | none in file; README: GPL-3.0-or-later |
| `controls.patch` | 12,542 B / 264 lines | 5 files: `bindings.ini`, `darner-gpu/src/host/menu.rs`, `darner-hle/src/modules/gameinput.rs`, `modules/mnk.rs` (+ one 40-line test) | same |
| `bindings.ini` | 1,068 B / 36 lines | the patched template (end state of the patch's `bindings.ini` hunk) | same |
| `Build-Darner.ps1`, `Play-Darner.ps1`, `appcontainer_run.py` | 9,719 / 953 / 29,230 B | tester launchers; `appcontainer_run.py` derives from their own GPLv3 file | not read in detail, NOT run, not wanted |
| `LICENSE` | 35,149 B | GPLv3 text | |
| `README.md` | 6,321 B | base = Darner `e6245bf5...`; trees after patch 1 `ce1571cc`, after both `9e67f552`; played on RTX 4070 Ti SUPER; Story 3, café, fishing, motorboat | |

Darner e6245bf (12-02 23:30) is already local at `W\ref\darner\repo` and is the commit our `exp/darner-port` / `darner-visual` / twin work took from (board 12-04 16:25, 17:1x). Darner = the renamed VIctory tree (`darner-*` = `victory-*`; SCOUT-DARNER-1.md section 0), so hunks map by renaming, but our line has diverged: see below.

## 2. startup-memory.patch: hunk map and analysis

### 2.1 What it does (CODE, patch + `ref\darner\repo` xmem.rs 1125-1360)
On native Windows, only when `DARNER_CARD_CPU_FILE=1` (the call sits INSIDE that `if`; default off) and `DARNER_FILE_BACKED_PAGES` is not `0`: at startup read system commit headroom (`CommitLimit - CommitTotal`); if headroom `< 40 GiB` and the mirror folder's drive has `>= 16 GiB` free and one test sparse file can be made there, remember the folder. Then `XMemAllocatePhysicalPages` makes every physical-page section `>= 16 MiB` (size of the call) as a **real file mapping of a new sparse temp file** (`FILE_FLAG_DELETE_ON_CLOSE`, share mode 0, `FSCTL_SET_SPARSE`, `set_len`) instead of a pagefile-backed `SEC_RESERVE` section. A file mapping takes no commit charge. Their comment: the load "can consume over 30 GiB before the driver's cold PSOs are ready". Small (< 64 KiB..16 MiB) allocations and Wine behaviour are unchanged. One `WARN` line once.

### 2.2 Per hunk

| # | hunk | our equivalent | verdict |
|---|---|---|---|
| 1 | `play.rs`: `free_gb` made `pub(crate)` | none: `apps/victory/src` has no `play.rs`; no `GetDiskFreeSpaceExW` anywhere in our crates/apps | needs adaptation (write a 15-line `free_gb`; ours `config.rs:122 cache_subdir` exists for the folder) |
| 2 | `run.rs`: call `offer_native_pool_files(...)` inside the `CARD_CPU_FILE` block | none: no `CARD_CPU_FILE`, no `cpu_mirror_files`, no `prepare_page_files` / `use_page_files` in either tree (Grep, 2 trees). Entry point is `apps/victory/src/run.rs:43` | needs adaptation: the trigger itself does not exist in our line |
| 3 | `xmem.rs`: `NATIVE_POOL_FILES`, `page_pool_dir`, `offer_native_pool_files`, `native_pool_budget` | none | not applicable as a patch (new code on a base we lack); the logic is 25 lines to rewrite |
| 4 | `xmem.rs`: `sparse_page_file` helper (refactor of `Section::new`'s sparse-file block) | none: `Section` is `{handle, pages, arch1_committed, flags, window, committed}` (`xmem.rs:884`); no `backing: Option<File>`, no `page_file()` | needs adaptation: the refactor presumes Darner's `Section::new(size, pages, dir)`; ours creates the handle in `make_physical_section` (`xmem.rs:1307`, integration) or inline (`xmem.rs:1126-1171`, playable) |
| 5 | `xmem.rs`: `XMemAllocatePhysicalPages` takes `dir` from `page_pool_dir(...)` + a warn | integration: loop over bounded sections `per = 256 MiB / 64 KiB` when `arch1_section_enabled()` (`xmem.rs:1267-1279`); playable: single `CreateFileMappingW` | needs adaptation (two shapes) |
| 6 | `xmem.rs`: two new tests | n/a | the first needs `Section::new`+`native_gpu_importable`; port as our own tests |

Verdict: **not applicable as a patch; "needs adaptation" in the sense of a fresh implementation of ~120 lines plus the missing substrate.** Nothing is "already have", and nothing "applies as-is".

### 2.3 Do we hit the problem? (MEASURED / CODE)
- Exactly one commit-limit event in our records: `crashes.log` (saves `data-9376*\7952987A\crashes.log`, copied into every save backup): process 72156, 2026-11-25 15:13 UTC, "Windows commit limit reached while committing 4,170,186,752 bytes of physical pages ... (os error 1455). System commit: 63,399 MiB of 65,173 MiB". That is the old 64 GB commit limit; every later log reads the limit as ~97.2 GB.
- MEM-REDUCE-1 section 0.6 (MEASURED, runs 124021 / 001312): "Commit is not the limit on this PC": commit 61.7-72.6 of 97.2 GB; "levers that only cut commit ... do not move pressure here; physical RAM is." Board 12-05 04:2x: the lease-import shed came from a misread free-RAM heuristic, not commit. The title itself commits ~17 GB; upstream treats 22-27 GB commit on 32 GB PCs as normal (board 1810).
- Claude Code "low-memory reaps" on the board (09:43, 13:13, 23:37 on 12-02, etc.) are the harness killing the `ab.py` wrapper at low free RAM; they are NOT the game hitting the commit limit and are not what this patch addresses.
- Grep of the board and the runs (`victory.log`, `crashes.log`) for commit-limit / pagefile-too-small: no other hit.
=> We have hit the problem once, on a smaller pagefile, and it is fixed by the pagefile size (97 GB limit now). Other people's rigs (16-32 GB with a small pagefile) are who it is for. **Label: not our bottleneck; U_Lim for 16 GB users (we have not measured their machines).**

### 2.4 Cost (CODE; no run)
- The pool sections are the title's physical-page pool (4.7 GB across 4 sections in 12-03; the integration head splits into 256 MiB sections under ARCH-1). Every one is >= 16 MiB, so on a gated machine ALL title physical pages become file-backed.
- File-backed pages are written to the sparse temp file by the modified-page writer, and read back on re-touch. Under physical-RAM pressure (our rig: PC free 0.4-0.5 GB in world, MEM-REDUCE-1 section 1) this is the same paging we already have on the pagefile, but now: (a) the working set can be written back to a file on whichever drive holds the mirror folder, with sparse-file allocation on the first write of each cluster (fault time latency on the title's hot memory is unmeasured: **GUESS, needs one run**); (b) the first touch of each page allocates a cluster, so a full or slow drive stops the title in an in-page error (STATUS_IN_PAGE_ERROR / disk full) instead of failing a commit up front. Darner guards only "disk_gib >= 16" at the start.
- Kit note (GDKX-FREEZE-1, board 12-02 21:37): the console has no page file and a title never expects a page-in stall; hard faults on the title's memory were already the top-ranked cause of our cold-run freezes ("host paging of title memory"). More file-backed paging does not help that.
- The gate is TRUE on our rig: free commit = 97.2 - 62..73 = 24-35 GiB, under the patch's 40 GiB, and our drives have the room, so (even though it also requires `CARD_CPU_FILE=1`, which we do not have) the gate as written would trigger by default on a 5080/32 GB box. **The 40 GiB test is calibrated for a 32 GB / small-pagefile PC, not ours.**

### 2.5 Contract rules (MEM, WT, LD, zero-copy)
Console question first: the console commits title pages physically inside the call, takes no page file, and backs nothing with a file (MEM-A1, GDKX-FREEZE-1). So file backing is outside the console contract: a host-side choice, like our current `SEC_RESERVE` lazy commit already is. Per rule:

| rule | what a file-backed section changes | state |
|---|---|---|
| MEM-A1 (commit takes the physical pages inside the call) | stays as broken as it already is under `SEC_RESERVE` (commit on first map); file backing additionally lets those pages live on disk | SILENT-ish, same class as today; no new title-visible value |
| MEM-A4 / A12 / A19 (64 KB page numbers, alignment) | none: the section is still cut in 64 KiB slices, views still on 64 KiB offsets | kept (Darner's test `file_backed_pages_alias_data_...` checks the aliasing) |
| MEM-A16 (same pages at several addresses show the same bytes) | none for the CPU: all views of one file mapping are coherent | kept; needs our alias test run with a file-backed section as a positive control |
| MEM-A8 / A17 / A25 (cache attributes) | none: `MapViewOfFile3` of a file mapping takes PAGE_READWRITE like a pagefile section | kept (untested here) |
| MEM-A21 / A33 (what the title can learn about backing) | file-backed sections cannot report `native_gpu_importable`; the title sees nothing | SILENT, unchanged |
| WT-* (write tracking, dirty bits) / protections | guard pages (VirtualProtect on views) work on file views; the page-state commit in `Section::window`/`commit_shown` is skipped for them (Darner `reserved=false`). Ours skips on `arch1_committed`, so setting that for file-backed sections reuses the same bypass | needs a positive-control test (write-watch with a file-backed section); not measured |
| LD-A1 / zero copy: GPU imports of the section (`inplace::open`, `From::Part`, `commit_section` at `inplace.rs:796`, L0 ring, B1 lease) | **a file-backed section is NOT importable in Darner (`native_gpu_importable() == false`) and the author gives the reason: "a successful host API call is not proof that this backing preserves GPU-visible bytes".** Our import checks page state (`OpenExistingHeapFromAddress1` on a committed view, inplace.rs head comment); what the driver does with a file-backed view is unmeasured (**U_Lim**). `title_memory_section(handle, size, committed)` has no "not importable" input | **conflicts with ARCH-1 as it stands.** A port must register such sections as never-import (or run a measured probe first) |
| kept-section reuse (Darner `kept::`) | not present in ours | n/a |

### 2.6 Recommendation: SKIP for FULL-ARCH-1 now; if a user with a 16-24 GB commit-limited machine needs it, PORT BEHIND A SWITCH, OFF BY DEFAULT, EXCLUSIVE with the section import
Reason class (CONDUCTOR parking rule): **(4) unfavourable economics on our rig + (2) implementation gap (no substrate).** Not an impossibility. Smallest experiment that could change the verdict: one probe on the 5080 that makes ONE 256 MiB file-backed section, opens it with the address API, and runs the card canary (are GPU-written bytes visible through the file view?), plus a fault-latency count over a shop run. Until that exists, keep it off.

Port plan if it is ever approved (one agent, one commit, Sonnet is enough; tests only through `tools\lock` / `tools\check.py`):
1. `crates/victory-hle/src/modules/xmem.rs` (integration `make_physical_section` at 1307; playable inline 1126-1171): add `VICTORY_NATIVE_POOL_FILES` (`launch_var!`, default 0, values 0 / 1) and a `static NATIVE_POOL_FILES: OnceLock<PathBuf>`; `sparse_page_file(dir, size)` (own words: `File::options().create_new(true).share_mode(0).custom_flags(FILE_FLAG_DELETE_ON_CLOSE)` + `DeviceIoControl(FSCTL_SET_SPARSE)` + `set_len`); `Section` gains `backing: Option<File>`; `CreateFileMappingW(file_handle, ... PAGE_READWRITE)` with NO `SEC_*` flag when backed; set `arch1_committed = true` (or a new `file_backed`) to take the existing no-per-view-commit bypass in `window` and `commit_shown`.
2. `crates/victory-gpu/src/inplace.rs` (`title_memory_section` at 427, `commit_section` at 796): add a never-import flag for file-backed sections; the import population must exclude them; add the counter "sections not imported: file-backed" so a zero is distinguishable (CONDUCTOR vacuous-zero rule).
3. Gate: ours, not theirs. Not `free commit < 40 GiB`; use `VICTORY_NATIVE_POOL_FILES=1` explicit plus `free commit < N` where N is a launch variable, and disk >= 16 GiB on the chosen folder; log one line with the numbers.
4. Folder: `config.rs:122 cache_subdir("page-files")`; add `free_gb` (GetDiskFreeSpaceExW) in `apps/victory/src/run.rs` beside the call; call before the title starts (same place Darner calls it).
5. Tests: (a) `page_pool_dir`-style pure function: wine / native / small / large / unknown budget (their `native_pool_budget_keeps_the_normal_path_...` shape, with our own constants); (b) a file-backed section aliases two views and the last drop deletes the file; (c) must-fail control: with the switch off `make_physical_section` creates NO file; (d) positive control that the import population excludes the file-backed section. One run: shop front, probe above.
6. Credit: one line in the commit and `CREDITS.md`: "idea and gate shape from GrapeJuice429/darner-controls-test v2026.12.04-controls.1 (startup-memory.patch), Darner e6245bf, GPL-3.0-or-later".

## 3. controls.patch: hunk map and analysis

### 3.1 What it does (CODE)
Darner's mouse-and-keyboard input is `mnk.rs` + `bindings.ini` (the ItsMK1 "MnK" patches), plus `gameinput.rs` `fallback_for_seat`/`bound_only_pad` for `DARNER_BINDINGS_ONLY=1`. The patch: (1) adds six axes (`LookLeft/Right/Down/Up`, `DrivePitchBack/Forward`) to `AXES` (6 -> 12), default `I/J/K/L` = look, `U/O` = vehicle pitch; (2) `bound_only_pad` fills `right_x/right_y` from the look axes and, while driving, `left_y` from the pitch keys (W/S still the pedals); (3) `fallback_for_seat` takes `strict_pad` first when bindings-only is on (all keys resolved against one live snapshot); (4) `mnk::sample` takes key look over mouse stick when a key is down; (5) prompts list the right-stick keys when bound; (6) the F1 binding page gets 6 more rows; (7) `bindings.ini` defaults add alternates: `RT=Mouse1,C`, `LT=Mouse2,Z`, `X=Space,X`, `LS=Ctrl,G`, `RS=Mouse3,H`, `DpadRight=Right,E`.

### 3.2 What our line has (CODE, both trees alike)
`crates/victory-hle/src/modules/controls.rs` (1,141 lines) + `controls/menu.rs` (318) + `gameinput.rs`. There is NO `mnk.rs`, NO `bindings.ini`, NO `bound_only_pad`, NO `DARNER_BINDINGS_ONLY`, NO `VICTORY_PC_CONTROLS` in `build-codex-full-arch` or `build-play` (Grep on `crates`, `apps`). Ours is a different, already-complete design:
- `[controls]` in `victory.toml`: two layouts, `ON_FOOT` and `VEHICLE` (`controls.rs:243`, `:277`), picked by the seat (`auto_layout`) or the toggle key.
- `OUTPUTS` (`:76`) already has `LeftUp/Down/Left/Right`, `RightUp/Down/Left/Right`, `LT`, `RT`, all buttons, `Walk`, `ToggleVehicle`, `ReleaseCursor`; the F-menu controls page (`controls/menu.rs:24-27`) builds its rows from `OUTPUTS`, so every action, including right-stick directions, is already rebindable in the menu and saved to the file.
- Right stick: keys add to the mouse look and the sum is clamped (`kbm`, `:707-731`); the patch instead lets keys win when one is down.
- In a vehicle W/S are RT/LT and the left stick is free (`VEHICLE`: only `A`/`D` on the left stick), exactly the situation the `DrivePitch` rows exist for.
- With `[controls] enabled = false` the old fixed stand-in (`gameinput.rs:70` `FALLBACK_BUTTONS`, `fallback()` at `:129`) already has I/J/K/L on the right stick and Z/C as triggers.

### 3.3 Per hunk

| # | hunk | our equivalent | verdict |
|---|---|---|---|
| 1 | `bindings.ini` alternates (C, Z, X, G, H, E) | `ON_FOOT` / `VEHICLE` default tables | needs adaptation (edit defaults; see 3.4 for conflicts) |
| 2 | `menu.rs` `ROWS` 21 -> 27 (look + pitch rows) | rows come from `OUTPUTS`: already there (`RightUp...`, `LeftUp...`) | **already have** |
| 3 | `gameinput.rs` `bound_only_pad` + `fallback_for_seat` bindings-only rewrite | `controls.rs` `derive`/`kbm`; no bindings-only mode | not applicable (different design; behaviour exists) |
| 4 | `mnk.rs` `AXES` 6 -> 12 | `OUTPUTS` | already have |
| 5 | `mnk.rs` `bound_controls`/prompts: right-stick keys listed | our prompts use the same `OUTPUTS` table (not read in full; GUESS: follows) | likely already have; check in the port test |
| 6 | `mnk.rs` `strict_pad` (one snapshot) | live rebinding already one `Settings` snapshot under the `Controls` lock | already have |
| 7 | `mnk::sample` keys-over-mouse for look | ours sums and clamps (`kbm`) | not applicable; ours is a different, defensible choice (difference only while mouse and key look are used together) |
| 8 | the 40-line test (every pad control, no cross-talk) | `controls.rs` tests (`the_layout_follows_the_seat...`, `config_rebinds_...`) | adapt as a test for the new default entries |

### 3.4 Relation to PR #5 (SCOUT-INTEL.md line 757)
- That PR (`Chezzuss/VIctory` PR #5, `GrapeJuice429`, head `b7043967`, a Hermes-agent commit chain of 2026-11-26, "Cool Fox desktop keyboard + raw-mouse controls `VICTORY_PC_CONTROLS=1`", 11 files +1120/-128) sits on the **`rtx5080/rt` / Cool Fox line**. **It is NOT in our integration head or our playable branch** (`git merge-base --is-ancestor b7043967 b4ea9748c` / `9498c7bc2`: NO for both; no `VICTORY_PC_CONTROLS` or `gameinput/pc.rs` in either tree). Neither is the older MnK commit `4715a4286`. The brief says "what we merged from PR #5": I find nothing merged in these two lines; if it was merged into `rtx5080/rt` or another branch, that is not the line asked about. State this to MAX so nobody assumes PR #5's F6/F7 layout is in a build.
- This patch (Darner mnk.rs) neither supersedes nor conflicts with PR #5 code: different files and different design (Cool Fox `pc.rs` vs Darner `mnk.rs`). It overlaps in outcome (keyboard camera, raw mouse); our line already gets that from `controls.rs` + `gameinput.rs::host::raw_mouse` (`gameinput.rs:1760`).

### 3.5 Recommendation: PORT AS DEFAULT, defaults only (harmless)
Classification: behaviour already exists (I_Lim only in the default table). Edit `ON_FOOT`/`VEHICLE` in `controls.rs` (own words; the idea and key choice credited):
- `ON_FOOT`: `I`->`RightUp`, `K`->`RightDown`, `J`->`RightLeft`, `L`->`RightRight` (currently unbound on foot).
- `VEHICLE`: the same four, plus `U`->`LeftUp`, `O`->`LeftDown` (pitch; W/S stay RT/LT).
- Do NOT adopt the patch's other alternates blindly: ours has `C`->`RS`, `G`->`ToggleVehicle`, `E`->`DpadRight` (on foot) / `LS` (vehicle), `F`->`Y`+toggle, which differ from theirs (`C`=RT, `Z`=LT, `G`=LS, `H`=RS, `E`=DpadRight). Taking them would change what users already have and collide (`G`, `C`). `Z`->`LT` is free in ours and would be the one harmless extra; leave it out unless the user wants it.
Risks: (a) users with an existing `[controls]` block: binds are applied over the defaults per key, so a user who put I/J/K/L/U/O elsewhere keeps their choice (check `config_rebinds_unbinds_and_refuses_typos`); (b) no title text entry uses these keys through the pad path (keyboard device is separate, `KEYBOARD_KIND`); (c) `README`'s keyboard table and the `FALLBACK_BUTTONS` comment must be updated, one row.
Port plan (one agent, Sonnet, no game, behind no switch because the entries only bind keys that are unbound today):
1. `crates/victory-hle/src/modules/controls.rs` `ON_FOOT` (:243) and `VEHICLE` (:277): add the 4 + 6 entries.
2. Test in the same file: a held `I`/`J`/`K`/`L` gives the right stick on foot and in a vehicle; `U`/`O` give left_y only in the vehicle layout and nothing on foot; W+U in a vehicle gives RT and left_y at once (the cross-talk assertions of their 40-line test, rewritten for our `Controls::feed`/`kbm`). Must-fail control: with the entries removed the test fails.
3. README keyboard table row; `CREDITS.md` line: "default I/J/K/L look and U/O vehicle pitch keys after GrapeJuice429/darner-controls-test v2026.12.04-controls.1, GPL-3.0-or-later".
4. Run through `python -I tools\check.py <worktree> --base C`; quote its line. No eye test needed beyond the user's next session.
Both lines (`build-codex-full-arch`, `build-play`) have the same tables (checked): one commit cherry-picks cleanly to both.

## 4. What was not checked
- The graph (`graph.json`) was being rebuilt: all mapping is Grep + reading, line numbers are at b4ea9748c / 9498c7bc2 and can drift.
- Not built; patches not applied (they do not apply to our tree, sure by structure: no `darner-*` paths, base files differ). `git apply --check` was not run.
- File-backed section behaviour with the GPU import, write-watch and fault latency on the 5080: unmeasured (U_Lim).
- Prompts for key glyphs (`prompts::use_bound_keys` equivalent) in our tree not read.
- The Windows AppContainer launcher and the Build/Play scripts: not read in detail, not wanted (we have our own rig; running or adopting them would also take their sandbox choices).
- Whether anything from PR #5 lives in a third branch of ours.
