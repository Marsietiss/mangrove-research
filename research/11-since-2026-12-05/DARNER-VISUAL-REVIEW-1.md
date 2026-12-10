# DARNER-VISUAL-REVIEW-1: independent review of 2ce1ceff0..a311492ad (exp/darner-visual)

Read-only review: no cargo, no game, no push, no posting. Not the author. 2026-12-04 17:2x.
Worktree `W\build-darner-visual`, clean at a311492ad. Rig read: `W\rel045-dev2-check\cause-b1-rev\play-coolfox`.
b60fc2cdd (the B1 crash fix) is not in this branch.

## Verdicts

| Switch | Verdict | Off path | In one line |
|---|---|---|---|
| VICTORY_DLSS_WINDOW_HOLD | **RUN OK** | same behaviour | no deadlock found; runs in the rig; needs the log filter |
| VICTORY_DLSS_PLANES_ORDER | **RUN OK** | same behaviour | wiring correct; whether DLSS SR uses near/far at all is U_Lim |
| VICTORY_TEARING | **RUN OK** | same calls | flags consistent; Alt+Enter turns it off for the rest of the run |
| VICTORY_SHARPEN / SHARPENER | **RUN OK** | one extra atomic store | state restored; short double sharpening possible at start |
| VICTORY_AMBIENT_ALPHA | **FIX FIRST** | same behaviour | safe, but a run cannot tell "no effect" from "never ran" |
| VICTORY_DESC_RECORD_PARTS | **FIX FIRST** | same behaviour | safe, probably a no-op on aligned heaps, and nothing counts it |

No P0 found. "Off path" is a source reading of the diff. The binaries are not byte-identical to the base's (code was added); no off-run was compared.

## Branch-level (do these first)

**P1-1. Eight new switch reads are undeclared, so a unit test should fail.**
Only VICTORY_AMBIENT_ALPHA has `victory_core::launch_var!` (ambient.rs:239). Missing: VICTORY_DLSS_WINDOW_HOLD (dlss_window.rs:48-50), VICTORY_DLSS_PLANES_ORDER (streamline.rs:1386), VICTORY_TEARING (host.rs:11810), VICTORY_SHARPEN, VICTORY_SHARPENER, VICTORY_SHARPEN_AT, VICTORY_SHARPEN_HDR (sharpen.rs:76-79, 161, 177), VICTORY_DESC_RECORD_PARTS (descriptor.rs:841). None is in `docs/switches-unregistered.txt`.
`every_victory_variable_read_is_declared` (switches/tests.rs:261) counts every whole `"VICTORY_*"` literal outside tests. check.py never selected the "menu" group for this diff (log `20261204-171241-build-darner-visual.log`), so "NO NEW FAILURES" does not cover it. This is a static finding; I ran no cargo. No runtime effect.
Smallest fix: one `launch_var!(name, default, description)` beside each read, then rerun check.py with the menu group.

**P1-2. The run recipe in the author's note does not work on this rig.**
- Play-mangrove.cmd line 10 clears every `VICTORY_*` environment variable. Switches must be lines in the settings file (CRLF, `VICTORY_NAME=value`), not `set` lines before the call.
- The settings files' `VICTORY_LOG` replaces the launcher's default and hides info lines from `dlss_window`, `sharpen`, `streamline`, `ambient`, `descriptor`. Append `,victory_gpu::dlss_window=info,victory_gpu::sharpen=info,victory_gpu::streamline=info,victory_gpu::ambient=info,victory_gpu::descriptor=info`.
- Base the run on `my-settings-darner-0.txt`, not `my-settings.txt` (which carries ARCH1/L0 lines from another line of work).
- The launcher runs `%~dp0victory.exe`. The preserved `victory-darner-visual-7b64be57.exe` has to be put in place as a fresh copy (or named by a launcher copy). Do not overwrite another session's exe without checking.

## Reachability in the rig's default config

Series S, `VICTORY_DLSS=1`, quality (scale 0.667), `VICTORY_STREAMLINE_PRESENT=1`, no FG without `fg`, no BVH builder without `rt`, `VICTORY_AMBIENT=0.8`, `AMBIENT_AIR=1.5`, `AMBIENT_HUE=1`. Latest log read (`bvh-runs\20261204-170454-...`): DLSS on, two planes composed, both R8G8B8A8_UNORM.

| Switch | Needs | Executes by default? |
|---|---|---|
| WINDOW_HOLD | DLSS + Streamline present | yes |
| PLANES_ORDER | DLSS upscaling | yes |
| TEARING | OS tearing support, windowed or borderless | expected yes; OS support not queried |
| SHARPEN | DLSS upscaling lately; two planes for the present path | yes (present path; NIS SDR, or CAS) |
| AMBIENT_ALPHA | VICTORY_AMBIENT estimate (not `constant:`), BVH builder off, a Radiance dispatch kept first, the title's alpha filter dispatched directly | **U_Lim** |
| DESC_RECORD_PARTS | heap sync on (default), a placed shader-visible heap whose start is not a multiple of the descriptor step | **U_Lim**, probably not |

## VICTORY_DLSS_WINDOW_HOLD: RUN OK

Off: `allocating()` is `on().then(read_gate)` (dlss_window.rs:40-42), a OnceLock read and no lock; `hold()` returns None.
On: all free runs of the title window are reserved from slSetD3DDevice to the end of `device_made` (streamline.rs:747), and given back on drop, early returns included. `device_made` runs inside the host's one-time init. I followed each path I found under the title's read gate (title-memory queries, memclass, allocclass, wtaudit, write watch bookkeeping): none calls `host()`. No deadlock and no recursive read found.

- P2, xmem.rs:257: only `base.is_null()` takes the gate. A reservation at a fixed base inside a free run during the hold would be refused (Darner has the same). Whether the title does that then is U_Lim. Fix: `base.is_null() || kind & MEM_RESERVE != 0`.
- P2, dlss_window.rs `reserve_free_runs` (:118): a run whose VirtualAlloc fails (something raced into it) is left wholly free, with no log. Fix: re-query that run, retry, warn.
- P2: the XMem gate is held across the bookkeeping after the allocation; it could be dropped right after VirtualAlloc2.
- P2, tests: they exercise `hold_now`, the gate and `free_runs` only. Deleting the call in `device_made`, or the XMem gate, leaves them green.
- Not covered: reservations by NVIDIA code before slSetD3DDevice (slInit) or at first feature creation (U_Lim). The benefit on this PC is not shown. The Series X startup reservation runs before the hold and only on Series X.

## VICTORY_DLSS_PLANES_ORDER: RUN OK

Off: `for_upscaling(false)` returns the camera unchanged (plan.rs:417-419); the upscaling record path (streamline.rs:1354) is otherwise the same.
On: `planes_in_order` (plan.rs:401) swaps near=10000 / far=0.15. Read through `projection` (plan.rs:480): before, an endless reverse-Z matrix starting at 10000; after, the intended finite one. The frame generation path already does this.

- P2 / U_Lim: that DLSS super resolution uses cameraNear/Far (or these matrices) to any visible effect is not established. Streamline requires the constants to be filled in; I did not read the plugin's source. "No visible change" would not show the switch did nothing.
- P2, test `upscaling_planes_in_order_only_when_asked` (plan.rs:690): covers the helper. Passing the wrong flag, or no flag, in the record path would still pass.
- Log line is under `victory_gpu::streamline` (see P1-2).

## VICTORY_TEARING: RUN OK

Off: swap chain flags 0, ResizeBuffers 0 (host.rs:11319), `Present(0, 0)`.
On: one Present site (host.rs:11650) and one ResizeBuffers site; creation, resize and present flags agree; sync interval is 0.

- P2: `DXGI_MWA_NO_ALT_ENTER` is set only in the frame generation proxy branch (host.rs:11755-11759). The rig's default goes through `present_hooked` (host.rs:11768-11771), so Alt+Enter can still enter exclusive fullscreen, where a tearing present is refused and tearing stays off for the rest of the run. Fix: set the association when tearing is on, or pass the present flag only while windowed.
- P2: any present error triggers the fallback and a second Present (host.rs:11651-11657), device removal included. Fix: only on DXGI_ERROR_INVALID_CALL.
- P2, test (host.rs:11843): covers `tearing()` and `chain_flags` only. A wrong ResizeBuffers or Present flag passes; on a system without tearing support the off assertion cannot fail.
- U_Lim: that Streamline's swap chain proxy passes the flag through unchanged. Check by the absence of the "refused" warn plus a measured present rate above refresh.
- The ~2 fps figure is Darner's. This changes timing: note it in any ms comparison.

## VICTORY_SHARPEN / VICTORY_SHARPENER: RUN OK

Off: nothing is recorded. One difference: streamline.rs:1150 stores `UPSCALED_AT_MS` on every upscaling regardless of the switch. Harmless; the comment "Off: one atomic load" is inexact (P2).
On: title list state is restored through the external-work replay; copy and shown textures are rebuilt on a size or format change with the old ones kept by the list; descriptor ring of 32; 3 shown textures; compose rebinds its heaps. With DLSS off, nothing runs.

- P2: at start, `after_dlss` (sharpen.rs:646-653) runs until the first sharpened present sets AT_PRESENT (sharpen.rs:944); the two pipelines compile separately, so some frames can be sharpened twice. Fix: skip `after_dlss` whenever presents have two planes and `at_present_on()`.
- P2: once AT_PRESENT is true, if the composer cannot be rebuilt after a resize (host.rs:11324, 11342), `at_present` is no longer called (host.rs:11397) and `after_dlss` stays off: no sharpening, silently from this module. Fix: clear AT_PRESENT where the composer is dropped.
- P2: success lines are info (hidden by the rig filter); failures warn. GPU cost not measured. Tests cover config, planning and shader compile, not the two hooks. No D3D12 debug layer run.

## VICTORY_AMBIENT_ALPHA: FIX FIRST

Off: `role()` short-circuits on `alpha() > 0.0`, and the other roles' arms are unchanged in effect.
On: reuses the clear-air shader with the multiple in `words[10]` (ambient.rs:726). Needs the dependencies in the table above.

- **P1: there is no positive observation.** The "a stand-in for the indirect light" line (ambient.rs:707-713) is info under `victory_gpu::ambient` and capped at the first 4 calls across all roles, so Alpha's would likely never print even with the filter fixed. The failure warnings (draw.rs:4650, 4657) use `once!`, one static per call site shared by all roles, so another role can use them up. A run with no visible change then proves nothing (reachability rule).
  Smallest fix: a separate one-time line for `Role::Alpha` when `after` runs for it, and separate one-time warnings for Alpha at both refusal sites. Better: a count on the frame line.
- U_Lim: that the title has this filter with its UAV at (1,24), 3D R11G11B10, and dispatches it directly. The only hook is the direct dispatch path (draw.rs:4479-4486).
- P2, tests (ambient.rs:911-940): value parsing and role-by-name with the switch off. A wrong ALPHA slot, role mapping or `words[10]` selection would pass.

## VICTORY_DESC_RECORD_PARTS: FIX FIRST

Off: `page_parts` (descriptor.rs:824) is the old loop, and the `whole_records` arithmetic matches the old inline code.
On: parts are runs of whole records inside one page, or one record that crosses a page; parts do not share records, so the "copied records change" bookkeeping stays safe across threads. It also covers the straddler when both pages were written. `from < start` is unreachable because the watch clamps its ranges.

- **P1: probably a no-op, and nobody would know.** Only placed shader-visible heaps are tracked (descriptor.rs:1975-1977). A record can cross a 64 KiB page only if `start % step != 0` (step 32 for views, 16 for samplers; the page is divisible by both). With an aligned heap both part functions read the same records. Whether the title ever places a heap unaligned is U_Lim; I found no kit statement (SILENT) and there is no counter.
  Smallest fix: one warn in `create_heap` for a placed heap with `start % step != 0` (start, step, count), ideally also in the off arm, plus a count of straddling records. If the warn never appears in a run where `create_heap` is seen to execute, park it as not reached in this title.
- Tests are good for the two functions (with a failing case). The `sync_heaps` wiring (:556) has no test.

## Licence and names

- NIS: MIT notice in `sharpen/LICENSE` (with upstream commit) and in both NIS HLSL files. CAS: AMD MIT notice in `cas.hlsl`. Present.
- GPL-3.0-or-later credit to Darner with commit ids in all six commit messages and in code comments; VIctory-xmem and foxhound PR 504 credited where used.
- No game titles and no Microsoft / Rockstar / Sony names in added lines or commit messages. "Series S" / "Series X" (console names) appear in sharpen.rs doc comments and in commit 8bbc47c01: reword before any publication. NVIDIA and AMD appear as technology and licence names; `CS_` shader entry names follow existing practice.
- P2, before any publication: CREDITS.md is not updated, and the MIT notices must travel with binaries (the shaders are `include_str!`'d).

## What the eye run can and cannot decide

- With the log filter fixed: window hold (held / given back lines, clean start), tearing (the on line; no refusal), sharpen and planes order (their lines, then the eye).
- AMBIENT_ALPHA and DESC_RECORD_PARTS: not decidable until their P1s are fixed. Leave them unset in this run, or read any "no change" as NOT EXERCISED.
- Several picture switches at once cannot be attributed by eye. Toggle sharpen and planes order in separate launches if the picture changes.

## Sources used

- graphify-code: `graphify explain` on `sync_heaps`, `ambient.rs::after`, `device_made`, `XMemVirtualAlloc`, `State::ambient` (done late in the review; the snapshot predates this branch, so lines were checked in the worktree). Most call paths were traced with grep.
- graphify-notes: one query, truncated and nothing on these switches beyond the board; WORKBOARD.md grepped.
- Kit: one graphify-kit query and a grep of the D3D12 kit docs for a descriptor heap placement alignment: none found. The other five switches are PC presentation or host-side matters the kit does not decide.
- Exa: two searches (DXGI tearing rules; DLSS constants). Also web search and `ref\api-docs\Streamline`. See [variable refresh rate displays](https://learn.microsoft.com/en-us/windows/win32/direct3ddxgi/variable-refresh-rate-displays), [DXGI_PRESENT](https://learn.microsoft.com/windows/win32/direct3ddxgi/dxgi-present), [Streamline DLSS guide](https://github.com/NVIDIA-RTX/Streamline/blob/main/docs/ProgrammingGuideDLSS.md).

## Not checked

- No cargo: the author's 25 tests, 7 mutations, xmem 28/0 and check.py result were not re-run. P1-1 is read from the scanner, not observed.
- No game run, no D3D12 debug layer, no GPU timing.
- Darner's source was compared only for the window hold; the other ports were reviewed on their own merits.
- The sl.dlss plugin source and Streamline's proxy Present/ResizeBuffers were not read.
- NIS register layout and alpha behaviour rest on the compile test.
- Exe 7b64be57 was not verified to be built from a311492ad.
