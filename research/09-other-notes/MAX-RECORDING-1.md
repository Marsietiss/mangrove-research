# MAX-RECORDING-1: recording the runs with OBS Studio (2026-11-30)

Kit: GDKX 10.0.26100.9661 has nothing on host-side capture; nothing here is from the kit. Nothing title-visible changes:
the recorder works on the host process only. Whether it changes frame times or presentation is to be MEASURED with the
game (section 7); it has not been run against the game yet (no game launch in this task).

W = this work folder. No game was launched, no cargo, nothing pushed, no build-* worktree, exe or launcher touched.

## 1. What was installed

- **OBS Studio 33.0.3** (obs-websocket 5.7.6 built in), official `OBS-Studio-33.0.3-Windows-x64.zip` from the project's
  GitHub release, sha256 `18a68c325adbda6f6082d5281021a8d1e35a6432842800618e8690b71925c107` (matches the release's digest);
  `obs64.exe` signed by "OBS Project, LLC" (signature valid).
- Where: `%USERPROFILE%\AppData\Local\Programs\obs-victory\` (588 MB), **portable mode**: all OBS settings live in that
  folder (`config\obs-studio\`), not in `%APPDATA%`.
- Why the zip and not `winget install OBSProject.OBSStudio` (same version, same binaries): this session is not elevated and
  the installer needs administrator rights (a UAC prompt); the installer also registers a Vulkan layer machine-wide and a
  virtual camera. The zip needs no rights, has no Start-menu entry, no service, no auto-start, and uninstalls by deleting
  the folder. Only this one tool was installed.
- What OBS itself puts outside its folder when it runs (found by looking after the first start):
  - `C:\ProgramData\obs-studio-hook\` (copies of its hook DLLs, 4 files, < 1 MB);
  - two values under `HKCU\SOFTWARE\Khronos\Vulkan\ImplicitLayers` (its Vulkan capture layer, loaded by every Vulkan
    program of this user while listed). Our game is D3D12 and does not need it: `rec.py` removes these two values every
    time it closes OBS (checked: the key is empty after `rec.py quit`). They exist only while OBS runs.

## 2. Settings (profile and scene collection "victory-runs", written by `rec.py setup`)

| What | Value |
|---|---|
| Capture | one **Game Capture** source ("game") in scene "run", mode "capture specific window", matched by executable (`victory.exe` / `victory-<name>.exe`); it copies the game's swap chain at Present, so only the game's frames, also when the window has no focus or is covered. Limit capture framerate on, cursor off, third-party overlays off. |
| Window choice | `rec.py start` finds the game's window itself (the visible top-level window of the victory process, not the mod menu / frame-time popups) and gives OBS its exact title:class:exe with "match executable". No window yet + `--exe`: that exe name. No window and no name: any window of class `VIctory`. |
| Canvas | set before every recording to the captured size (swap chain size as OBS reports it; 1920x1080 for our runs), base = output, **no rescale**; the source sits 1:1 at 0,0. |
| Encoder | NVENC **HEVC** on the RTX 5080 (`obs_nvenc_hevc_tex`), **CQP 20** (quality-based), preset P5, tuning High Quality, single pass, no look-ahead, no adaptive quantization, 0 B-frames, keyframe every 2 s, profile main, 60 fps, NV12 Rec.709 limited. Tier "quality"; tiers "lite" and "min" in section 7. |
| Container | **MKV** (readable up to the last written second after a crash). File = `W\recordings\<run-id>.mkv`. |
| Audio | **no desktop audio, no microphone** (no global audio device exists in the scene collection). Game audio only: Game Capture's own per-application capture (Windows process loopback of the captured process), 1 AAC track 160 kb/s. `--no-audio` turns it off. |
| Websocket | on, port 4459, password required (43 random characters), stored in `W\recordings\.obs-ws` (and in OBS's own `plugin_config\obs-websocket\config.json`); never printed or logged. See section 4 for "localhost only". |
| Start | `--portable --minimize-to-tray --disable-updater --disable-missing-files-check --only-bundled-plugins --multi`, window state "minimized, not activated"; preview off; no first-run wizard (`FirstRun=true`), auto-update off, no exit/stop confirmations; the "crash detected" dialog cannot come up (its sentinel is removed before a start). Smoke test: the foreground window was the same before and after OBS started. |
| When OBS runs | only while recording: `start` launches it (8.9 s cold in the smoke test), `stop` closes it. `stop --keep-obs` leaves it idle in the tray with the capture switched off. |
| GPU | OBS runs on adapter 0 = RTX 5080 (same card as the game, required by Game Capture). OBS could not raise its GPU priority (not admin) - good, the game is not put behind it. |

AV1 (`obs_nvenc_av1_tex`) is available on this card ("AV1 supported: true"); HEVC was chosen because every tool here
reads and seeks it (ffmpeg 9.1 is on the PC) and both run on the same encoder hardware.

## 3. Where files go, retention

- `W\recordings\<run-id>.mkv`, beside it `<run-id>.rec.json` (exe, window, canvas, tier, start/stop time, seconds, bytes,
  OBS's skipped-frame counters). The same run id again gives `<run-id>-2.mkv`, never an overwrite.
- **Retention: the newest 10 recordings without a `.keep` marker stay; older ones are deleted. A recording with
  `<run-id>.keep` ("needs verifying") is never deleted and does not count toward the 10.** `prune` runs after every
  `stop` and prints each file it deletes; `prune --dry-run` only names them. The file being recorded is never deleted.
  Only `*.mkv` directly in `W\recordings\` (and the sidecar of a deleted one) are ever removed.
- Disk: `start` refuses below 25 GB free on the drive (the standing rule is 20 GB; exit code 5). Size is not capped by
  the encoder (constant quality); expect a few GB for a 10-minute 1080p60 run - check the first real recordings with
  `rec.py list`.
- Other files there: `.obs-ws` (password), `.rec-state.json` (while recording), `.rec-config.json` (tier), `.rec.log`
  (one line per command, no password), `.rec-lock`.

## 4. Privacy guarantees and how they are enforced

Checked by `rec.py` over the websocket **before every recording** (function `ensure`), not assumed from the config:

| Guarantee | How it is enforced |
|---|---|
| Never the desktop or a display | The scene collection is owned by `rec.py`: every input that is not our one capture source is removed before recording (Display Capture, any Window Capture that is not ours, cameras, browser, images...). If one stays, the configuration is rewritten from scratch and OBS restarted once; if it still stays: **no recording, exit 4**. |
| Only the game's own window / swap chain | The capture must be in "specific window" mode (never "any fullscreen application", never hotkey), must match by executable or class (never by title alone), and its executable must match `victory.exe` / `victory-<name>.exe`; `--exe chrome.exe` and the like are refused. The settings are read back from OBS and checked again after they are set. |
| No microphone, no desktop audio | All six global audio slots (desktop 1-2, mic 1-4) must be empty; if one is set: rewrite + restart once, then refusal. Audio comes only from the captured process (per-application loopback), or not at all with `--no-audio`. |
| Never uploaded | No stream service is configured; if a stream is running in this OBS it is stopped and the recording refused. The updater is off. The record folder is read back and must be `W\recordings\`. Nothing in `rec.py` opens a network connection other than 127.0.0.1. (OBS itself may fetch its public list of streaming services at start; it sends nothing of ours.) |
| Websocket only local | **Not fully true yet - needs one administrator action, see below.** |

Verified in the self-test with a fake OBS (display capture + microphone removed; desktop audio that cannot be removed ->
refused, no StartRecord sent; a running stream -> stopped and refused; a wrong record folder -> put back) and with the
real OBS (smoke test: special inputs all empty, only input = game capture, no stream, record folder right).

**Websocket and the network (open point).** obs-websocket has no bind-address setting: it listens on every interface
(log: "Not locked to IPv4 bindings"). What keeps it local is Windows Firewall, which blocks inbound connections to a
program unless a rule allows it. At OBS's first start Windows showed its "allow access?" prompt, and it was answered
with Allow: there are now two inbound **Allow** rules for our `obs64.exe` on the **Public** profile (the Wi-Fi is
Public). So while OBS runs (= while recording), port 4459 is reachable from the Wi-Fi network; it asks for the 43-character
password before anything and has no request that sends a recording file (with the password a client could
start/stop recordings and ask for still images of the capture), but it is not "localhost only".
- `rec.py firewall` shows the state (now: "OPEN on Public"); `rec.py doctor` fails on it; `start` warns each time.
- To close it, once, as administrator (a block rule wins over the allow rules; loopback is never filtered):
  `python -I tools-rec\rec.py firewall --apply` (raises a UAC prompt - tell the user first), or in an elevated PowerShell:
  `New-NetFirewallRule -DisplayName 'obs-victory websocket stays local' -Direction Inbound -Program '%USERPROFILE%\AppData\Local\Programs\obs-victory\bin\64bit\obs64.exe' -Action Block -Profile Any`
- I did not raise the UAC prompt myself. Recording works either way.

## 5. Commands

`python -I W\tools-rec\rec.py [--json] <command>` (stdlib only; `--json` = one JSON object on the last line).

| Command | Does |
|---|---|
| `start --run <run-id> [--exe victory-x.exe]` | Starts OBS if needed (hidden, no focus), checks the configuration (section 4), points the capture at the game, sets the canvas (1920x1080 when the game window is not there yet), records to `W\recordings\<run-id>.mkv`. Options: `--method game\|wgc`, `--tier quality\|lite\|min`, `--no-audio`, `--hook-wait S` (default 6: waits for the capture's first frames), `--wait-window S`. Prints whether the capture has frames. |
| `stop [--keep-obs] [--no-prune]` | Stops, waits for the file, switches the capture off, writes the sidecar, prunes, closes OBS. |
| `status` | Recording or not, run id, seconds, bytes, whether the capture has frames and their size, OBS's skipped frames, count/size of recordings, free disk, tier. |
| `keep <run-id> [reason]` / `unkeep <run-id>` | Sets / removes the `.keep` marker. |
| `prune [--dry-run] [--keep N]` | Retention by hand. |
| `list` | Recordings, newest first, with size, length, KEEP reason. |
| `tier [quality\|lite\|min]` | Shows / sets the encoder tier for the next recordings. |
| `quit` | Closes our OBS (refuses while recording). |
| `setup [--force]` | Writes the OBS configuration again (profile, scene collection, websocket, tray settings). |
| `doctor`, `firewall [--apply]` | Checks; firewall state / the block rule. |
| `self-test [--real [--window]]` | Controller logic against a fake websocket (61 checks); `--real`: smoke test with OBS; `--window`: also records a stand-in game window. |

Exit codes: 0 done, 1 error, 2 usage, 3 refused (state: already recording / not recording), 4 refused (privacy),
5 refused (disk). Run ids: letters, digits, `. _ -` (no paths).

## 6. How the A/B runner and the MCP server should call it

`rec.py` is a standalone command; nothing needs to hold the websocket. Rule for both: **a recorder failure never fails
or delays a run** - call with a timeout, log non-zero, go on.

- **ab.py**: after the control port answers and `start_state == "reached"` (before the warm-up, which absorbs OBS's
  start): `subprocess.run([sys.executable, "-I", W/"tools-rec"/"rec.py", "--json", "start", "--run", <run folder name>,
  "--exe", <name of the exe copy, e.g. victory-t-<name>.exe>], timeout=90)`; keep `run_id` and `file` from the JSON for
  the ledger row. In the `finally` that closes the game (also on STOP-RUN, the stop rule, a crash): `rec.py --json stop`
  (timeout 120) **before** closing the game. When a verdict needs eyes: `rec.py keep <run-id> <reason>`.
- Use the run folder name (`20261130-152300-max-...-play`) as run id: recording, log and ledger row then share one name.
- **Recording must be the same in every phase of one A/B** (all on or all off), otherwise its cost lands in one arm.
  Only the cost check (section 7) switches it per phase; for that give phases a `record: on|off` key and call
  `start`/`stop` at the phase boundary, before the discard window (discard >= 12 s after a `start`).
- **MCP server**: thin tools over the CLI - `record_start(run_id, exe)`, `record_stop()`, `record_status()`,
  `record_keep(run_id, reason)`, `record_list()`; `launch_session(record=true)` may call start once the session is up and
  `stop_session` must call stop first. Return the JSON as is (it has `warnings`).
- **VICTORY_WINDOW=background runs cannot be recorded as they are** (section 8, finding 1): `start` says so in
  `warnings` and the file is black. Record visible runs until the window style is changed.

## 7. Measure plan: what does recording cost

Three states exist, and the plan must separate them:
- **S0 clean**: OBS not running and never attached to this game process.
- **S1 recording**: `rec.py start` done; OBS's hook DLL is in the game process, copies the back buffer at Present (through
  a D3D11-on-12 device on the game's queue, at most 60 times a second) and OBS encodes on the same GPU.
- **S2 idle hook**: after `rec.py stop`: the DLL stays loaded in the game until it exits, capture off, OBS closed.

One run, same exe, same spot and start state as the usual A/B (shop front, on foot, gameplay camera), nothing else
switched:

| Phase | State | How | Sample |
|---|---|---|---|
| warm-up | S0 | launch with OBS not running (`rec.py status` says "OBS not running") | 30 s, discarded |
| P1 off | S0 | - | 45 s |
| P2 on | S1 | `rec.py start --run cost-1 --exe <exe>`, then discard 12 s | 45 s |
| P3 off | S2 | `rec.py stop`, discard 5 s | 45 s |
| P4 on | S1 | `rec.py start --run cost-2 --exe <exe>`, discard 12 s | 45 s |
| P5 off | S2 | `rec.py stop`, discard 5 s | 45 s |

About 4.5 minutes. Read from the ledger rows / frame lines: **ms_per_frame** (mean, median, p95), **us_per_draw** (of
means), **gpu_wait_ms**, and preparing_ms, copy_back_ms. From `rec.py stop --json`: `stats.outputSkippedFrames`
(encoder behind) and `renderSkippedFrames` (OBS's compositor behind) of the two recordings.

- Cost of recording = mean(P2, P4) / mean(P1, P3, P5) - 1, per metric. Accept at **<= ~1 %** and inside the spread of the
  three off phases (if the off phases differ by more than 1 % among themselves, lengthen the phases, do not conclude).
- Cost of the idle hook = mean(P3, P5) / P1 - 1. Expected 0. If it is not, perf A/B runs must be launched without
  recording at all.
- Presentation: the swap chain line must be the same as always (`presenting to a window buffers=3 width=1920 height=1080
  format=28`); compare the present/frame-time spread (p95, p99, worst) on vs off, and the fps cap behaviour. The hook
  does not change swap chain flags or sync interval; this check is what proves it here. (PresentMon is not installed and
  I did not install it; if it is ever on the PC, the PresentMode column must read the same on and off.)
- Where the cost shows tells what to drop:
  - **gpu_wait_ms up**, us/draw flat: the GPU is shared with OBS's compositing/encode -> `rec.py tier lite`
    (P3, CQP 23, single pass), then `tier min` (P1, low-latency tuning, CQP 26, **30 fps**).
  - **us_per_draw / preparing_ms up**, gpu_wait flat: the copy inside the game at Present -> `tier min` (30 fps halves
    the copies), then `--method wgc` (Window Capture through Windows Graphics Capture: nothing is loaded into the game,
    the compositor hands OBS the window; visible runs only; re-check presentation, it goes through the compositor).
  - `--no-audio` once, to rule the audio tap out (expected nil).
  - Still above ~1 % with `min`: record only the runs judged by eye, keep perf A/B runs unrecorded (S0).

| Tier | Encoder settings | fps |
|---|---|---|
| quality (default) | HEVC CQP 20, P5, High Quality tuning, single pass, no look-ahead, no AQ, 0 B-frames | 60 |
| lite | HEVC CQP 23, P3, same otherwise | 60 |
| min | HEVC CQP 26, P1, Low Latency tuning, same otherwise | 30 |

Tiers are applied per recording (the encoder file is rewritten before each start; OBS's log confirmed
`rate_control: CQP, cqp: 20, preset: p5` in the smoke test).

## 8. Findings and open points

1. **Background-mode runs are not capturable today.** OBS's window search leaves out windows with `WS_EX_TOOLWINDOW`,
   and `VICTORY_WINDOW=background` gives the title's window exactly that style (victory-hle lifecycle.rs, `place`:
   `WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW`). Tested here with a stand-in (a process named `victory-rectest.exe` with a
   D3D11 flip swap chain): ordinary window -> hooked 2.0 s after the source was switched on, and recorded; the same
   window with `WS_EX_TOOLWINDOW` -> OBS never tried to hook it in 10 s (its log has no "attempting to hook" line), file
   black. `rec.py start` sees the style and says so in `warnings`.
   Fix on our side, for the window agent: in background mode keep `WS_EX_NOACTIVATE` + cloak but not `WS_EX_TOOLWINDOW`
   (hide the taskbar button another way, e.g. `ITaskbarList::DeleteTab`). Game Capture does not need focus or an
   uncovered window; whether it attaches to a cloaked window is not tested here - check it on the first such run
   (`start` prints "capture has frames"). Until then: record visible runs.
2. **The mod menu is not in the recording today**: it is a separate popup window (`VIctoryModMenu`), not drawn into the
   presented frame; Game Capture records the swap chain only. It will be once the menu is drawn in the frame (WORKBOARD
   15:01, modmenu design agent). The frame-time overlay popup likewise.
3. **Firewall allow rule** (section 4): one administrator command closes it.
4. **Not yet seen with the game**: the D3D12 path of the hook (our host is D3D12 with Streamline's present hook; OBS
   hooks the real DXGI Present and the command queue). First recorded run: check `start` prints "capture has frames"
   within its 6 s, `status` shows `source_size` 1920x1080, and look at the file. If it does not attach on a visible
   run: `--method wgc`.
5. The title's own window class is the title's, not `VIctory` (the host only makes a `VIctory` window when the title
   made none); `rec.py` therefore finds the window by process, not by class.

## 9. Tests

- `python -I tools-rec\rec.py self-test`: **61/61** (websocket framing + password, argument refusals, privacy refusals,
  start/stop/status, same run id twice, no-window and `--exe` cases, wgc method, tiers, retention incl. markers, dry run,
  the file being recorded, sidecars, firewall logic, password never in log or output).
- `self-test --real` (15:23 and 15:31): **passed** - OBS 33.0.3 started hidden in 8.9 s, focus unchanged, recorded 4.0 s to
  `W\recordings\selftest-...mkv` (HEVC 1920x1080 60 fps + AAC, 25,695 bytes of black), status correct, stopped, OBS
  closed, test file removed. Adapter RTX 5080.
- `self-test --real --window` (15:31, no game running, no GAME-LOCK): **passed, 27/27 real checks**. Stand-in game = a
  copy of python.exe named `victory-rectest.exe` (window class `VIctory`, 640x360 D3D11 FLIP_DISCARD swap chain,
  R8G8B8A8, colour frames). Game Capture hooked it (OBS log: "attempting to hook process: victory-rectest.exe",
  "d3d11 shared texture capture successful"), the canvas followed to 640x360, the file holds its frames (HEVC 640x360,
  mean luma 159, 0 skipped of 256 encoded frames), the per-application audio capture initialised on that process and did
  not show up as an input; after `stop` OBS logged "capture stopped" and the source size went to 0; `--method wgc`
  recorded the same window (mean luma 148); the tool-window variant was not hooked. OBS warm start 3.1 s (cold 8.9 s).
- Command line by hand with the real OBS: start, `--json status`, a second start (refused, 3), keep, list, `--json stop`,
  stop again (3), `prune --dry-run`, unkeep. All test recordings removed; `W\recordings\` holds no recording now.
- **Not tested: anything with the real game** (the D3D12 hook path, the cost, the title's audio).

## 10. Uninstall

1. `python -I W\tools-rec\rec.py quit` (closes OBS, removes its two HKCU Vulkan-layer values).
2. Delete `%USERPROFILE%\AppData\Local\Programs\obs-victory\` and `C:\ProgramData\obs-studio-hook\`.
3. Elevated, optional: `Get-NetFirewallApplicationFilter -Program '%USERPROFILE%\AppData\Local\Programs\obs-victory\bin\64bit\obs64.exe' | Get-NetFirewallRule | Remove-NetFirewallRule`
   (the two "obs64.exe" allow rules, and the block rule if it was added).
4. `W\recordings\` (recordings, `.obs-ws`) and `W\tools-rec\` as wished. Nothing else was installed: no registry
   entries besides the two above, no service, no scheduled task, no Start-menu entry.
