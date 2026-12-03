# MODMENU-REVIEW-3: max/modmenu-3b 165daaf70 vs max/modmenu 891938c19 (independent, read-only; tests via tools\lock)

Sources: code graph (graphify query on streamline/present: only noisy node lists, no answer; code read by hand), notes graph, kit graph and Exa NOT used (no kit-visible title behaviour changed: the host owns the swap chain, the title never sees this list). Verdict below is from the code read + tests.

## Verdict: EYE RUN OK (with P1 fix wanted before the next one; none blocks a first look)

## Q1 switch off
- Per frame: one `OnceLock<bool>` load (frame.rs `asked()` inside `shown()`, host.rs:16195); `frame::line` returns at once (host.rs:15581); streamline.rs:2713 one load per second; `Drawer::new()` is const, no allocation, no card object (test off_is_the_old_path). At start: one launch_var entry, one `asked()` in window.rs run(). Nothing on the card.
- Not byte-identical: the 9-hex commit is embedded in every exe (`env!`, frame.rs build_label). Exe a09fb2b3 holds "165daaf70" (correct). A hash only; no path or name from the GPU crate. The picture says 0a6ff4275 only because tests hard-code that sample (frame_view.rs:89, tests.rs:11/183/210, warp.rs:41/313): the pictures are not of the real string.
- Leak seen in the exe, NOT new: apps/victory/build.rs embeds VICTORY_BUILD_BRANCH ("max/modmenu-3b" found beside the commit). A public build must blank it. Also the GPU build.rs asks git of whatever repo is above the crate (a tarball inside another repo gets the wrong hash); dirty tree not marked.
## Q2 on (by reading; never run on the card)
- Back buffer: PRESENT -> RENDER_TARGET -> PRESENT in paint.rs, matches the copy list's end state (host.rs composed and plain paths both leave COPY_DEST->PRESENT). OK.
- Own list, own root signature, PSO, SRV heap, RTV heap: title lists and title heaps untouched. Same direct queue as the copy list, run right behind it; sent-ahead path: mark moves to the menu flight so Present waits for it (host.rs:16198-16212); waited path: executed inside the drain closure. No new fence wait. Slot reuse is gated by FINISHED.
- Device lost: GetDeviceRemovedReason each drawn frame, then quiet for the run.
- Formats: swap_format allows R8G8B8A8, B8G8R8A8, R10G10B10A2 (SDR, no SetColorSpace1 in host), R16G16B16A16_FLOAT. Colours are sRGB values written raw: right for 8/10-bit SDR; on an FP16 chain they would be read as linear (darker). No HDR10 path exists, so none broken. P2.
- Frame generation: panel is in the back buffer, not in the UI-tag plane. With hudless on, FG should see it as the difference UI; in the two-plane path (ui_convert) only the interface plane is tagged, so the panel may ghost on interpolated frames. UNPROVEN: eye check with FG on; the 3b-1080p-fg-off picture is the software warp, not the card. P2 (look).
- Atlas retire after 256 records instead of a fence (paint.rs record); painter dropped on format change relies on the resize settle. P2.
## Q3 fault paths
Shader compile, PSO, root signature, list, slot buffer, atlas, font: every `?` ends in `go_quiet` (warn once, never again, title frames untouched, no panic). 0-size / tiny windows: layout uses saturating math and a 16-column floor (tests at 640x360); viewport 0 draws nothing. OK. No test makes the card paths fail.
## Q4 threads
Menu thread writes VIEW (Mutex) and MODE (atomic); streamline RATES is a Mutex written by the meter thread, read by the menu thread; stats text is built on the menu thread (`super::stats()`, the old window's call) and kept in a thread-local. Presenter only reads. No data race found.
## Q5 input
3a/3b add no input code: set_mode_in_frame calls the same `input::publish` and `controls::cancel` on leaving interactive; keys come from the title's poll (KEY_MESSAGE) as in 891938c19. No key state is held by the menu, so nothing is left stuck. New: with the window never shown there are no pointer clicks (click_row unreachable); interactive is keyboard-only (P2, matches INPUT=1 as accepted). F8/F6 are still seen only while the title is the foreground (unchanged).
## Q6 tests (filter `menu`, --lib -p victory-gpu, debug, no features)
- 0a6ff4275: 73 passed (with filter `modmenu`: 70). 165daaf70: 83 passed (`modmenu`: 80). The 102 for 3a is not reproduced with either filter; likely a wider filter, unknown.
- Re-blessed goldens (3 files, +470/-50): the whole look changed on purpose; they pin layout only, so they cannot show a card regression. They would catch an accidental layout change from here on. Nothing in them looks like a hidden regression (panel 380 wide, build string 0a6ff4275 hard-coded).
- Must-fail controls: no_row_loses_its_value (plain cut loses the value: real control) and the quads/layout tests are real. The "only name" control is weak: it asserts a constant string contains MOD8 (tautology) and never feeds the old title through the drawer. The WARP draw is a software copy of the shader: nothing tests the card path, barriers or resize.
## Findings
P1
- paint.rs record (`slot_ref.generation != generation`) + drawer.rs `stale`: a resize or scale change makes new quads under the SAME generation; slots keep the old quads until the next publish (the stats timer republishes within about a second). Wrong panel for up to ~1 s after a resize. Smallest fix: a counter bumped by every `Made` rebuild, passed to the painter as the slot's generation. Add a test: same view, new size, slot rewritten.
- The card path has had no run and no D3D debug-layer pass (the author says so). First run must be short, FG off, with the debug layer on if available; watch for the "mod menu in the frame: stopped" warning and the frame line (target 0.3 ms).
P2
- Hint line cramped: wrap() uses split_whitespace, so "Up Down  Move  Enter  Select" loses its double spaces (frame.rs wrap, HELP_* strings). Fix: two fixed lines (keys one line, F8/F6 the next), or " · " between pairs.
- Text cut: fit_row gives the value up to 2/3 of the room, so "Frame generation" becomes "Frame gener.." beside a long value; "Texture streaming budget (testing o.." has no room. Fix: cap the value at avail/2 and keep at least 18 label characters; shorten the testing-only suffix in the label.
- Page name not smaller (same cell size as "Mangrove"): needs a second small atlas; colour is already muted. Leave it; say so to the user.
- The pictures show "build 0a6ff4275" from tests, the exe shows 165daaf70: say so.
- Build branch name in a public exe (see Q1), FP16 colours, atlas retire heuristic, no pointer in interactive.
## SPEC differences ranked (what matters)
1 text cut (value hides the label, user cannot tell the row); 2 cramped hints; 3 page name size; 4 build string only in tests vs exe. 
## Could not break
Barrier pairing and end state, same-queue ordering and the sent-ahead mark, slot reuse by FINISHED, quiet-on-failure for every creation step, off path cost, input hand-back, thread sharing (all by reading), and the 83 tests (all pass on 3b, 73 on 3a).
