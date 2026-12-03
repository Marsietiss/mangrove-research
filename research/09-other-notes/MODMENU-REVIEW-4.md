# MODMENU-REVIEW-4: 0a1b28b11 (max/modmenu-3b) vs 165daaf70. Independent, read-only. Tests via tools\lock: `modmenu` filter, 85 passed.
Sources: code graph not needed (diff small, read whole); kit/Exa not used (host-only menu, no title-visible behaviour).

## Verdict: FIX FIRST (one P1: public label still leaves the commit; small fixes only). Slot generation and atlas fence are right.

## 1 Slot generation: OK
drawer.rs MadeCache::get bumps `rebuilds` on any change of view generation, mode or size (layout is a pure function of these three, so scale change is covered), stored as layout_generation and passed to painter.record (drawer.rs:151). Counter only grows (return to an earlier size gets a new number); starts at 1 so 0 = empty slot; format change drops the painter (slots None). Slot reuse still gated by FINISHED, so no slot in the air is rewritten. Test (tests.rs a_resize_or_scale_change...) tests MadeCache, not the wiring: if drawer.rs:151 went back to `generation` no test fails (P2, add nothing big; see below).
## 2 Atlas fence: OK
Retired under `newest` = max flown of all lists at that record (drawer.rs:150), pruned when FINISHED >= that (paint.rs:309). Every list that could read the old atlas was flown earlier, so <= newest. Nothing in the air: newest <= finished, goes next record. Device lost: GetDeviceRemovedReason -> go_quiet, FINISHED stops, retired kept until the painter drops with the presenter; nothing freed under a running list. Test prune_retired is a real control (old 256-count rule fails the 1000-loop).
## 3 Row fit
No value or label vanishes (value >= 1 char, label room.max(1); no-row-loses test passes, avail down to 4). BUT the shipped pictures (all 8, 45 columns at every size, identical layout) show "Frame generation s.." beside "not ready (the swap.." : the label is still cut to 20 chars and is ambiguous, which is the review-3 complaint. The new test uses the short label "Frame generation" so it passes. P2: frame.rs fit_row, raise LABEL_MIN to 24 (or cut the value to avail-label-2 down to VALUE_FLOOR). Non-ASCII: cut() counts chars, fine; glyph coverage of the atlas not checked (UNPROVEN).
The "whole value" test guarantee was loosened from 2/3 to min(avail/2, 8): "Borderless" (10) is now cut on a 16-col panel. Narrow only; P2 note.
## 4 Hints: OK
Two fixed lines, longest 44 chars <= 45 columns, gaps kept; "Backspace" became "Bksp". At cols < 44 (<~600 px wide, scale 1) cut with ".." (acceptable). Build string goes right of line 2 when it fits, else its own line.
## 5 VICTORY_BUILD_LABEL
- Unset or blank = identical strings (pick_label, tested). rerun-if-env-changed present in BOTH scripts; label reaches BOTH places: log branch (apps/victory) and menu build number (victory-gpu).
- P1 apps/victory/build.rs:46,51: VICTORY_BUILD_COMMIT is still the real commit and is printed (apps/victory/src/run.rs:478). Set = no branch, but the commit is still in the exe. Fix: `let commit = pick_label(label, &git(...))` or blank it when the label is set.
- P2 frame.rs plan() (hint loop, `cols as u32 - build.chars().count() as u32`): a label longer than the columns (45, 16 at tiny sizes; "build " + 40 chars, or 11+ chars at 640x360) underflows: panic in debug, wrapped x in release. Fix: cut the build string to `cols` (cut(&b, cols)) before use. Not cut anywhere today.
- Quotes: fine (env! string). Newline: cargo reads the directive to the line end, so the label is silently its first line; tail ignored. Harmless. A very long label: see above.
## 6 New tests vs old code
slot_generation: old code has no MadeCache (would not compile; semantically the old key = generation 5 twice, asserted different): real, but wiring untested. retired: real. hints: real (old HELP was one string wrapped; control asserts wrap loses gaps). fit_row: the final "control that must fail" line is arithmetic on constants (`43-(28+2) < 18 + 0 || ...`), a tautology that tests no code (P2: delete or call old formula). only-name: now feeds old header/badge items through banned_words, real. build label: tests pick_label and build_label()==env!(...) (the latter is a tautology: it is the function body); it does not test the scripts or rerun (P2).
I did not mutate by hand (time); reading suffices for the above.
## 7 Pictures (all 8 looked at)
Consistent: 45-column panel, build 165daaf70, two-line hints, "(testing)", passive variant, black/white backdrops, fg-off "60 fps". Only defect: "Frame generation s.." (see 3). The 3440x1440 and 1440p are the same as 1080p (layout is capped at COLUMNS), so there is no wide-screen overflow.
## 8 Per-frame cost
Added: one max() over <= MAX_SLOTS lists, one retain on a tiny vec, a MadeCache compare; no allocation unless the layout is rebuilt (rebuilds only on change). Negligible. (Pre-existing: current() clones the View each frame.)
