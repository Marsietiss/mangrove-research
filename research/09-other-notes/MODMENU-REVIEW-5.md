# MODMENU-REVIEW-5: max/modmenu-4 (f55225810, d63c51c74) over 0a1b28b11. Independent, read-only.
Sources: code read, pictures; [kit-dir] not used (host-only menu, no title-visible behaviour).

## Verdict: EYE RUN OK (the P1s are small; none blocks a first look with FG off)
check.py line: `menu 140 passed, 0 failed, 0 new` (not 113/132). Full `-p victory-gpu --lib` at -j 8 showed 6 failures outside the menu (host::split_tests::published_submissions_reach_the_card_in_their_order, prepsplit::a_frames_probes_cost_under_one_percent, shadow::unified_back_tests::the_class_rule_never_skips_a_copy_back_the_title_can_read, watch::epochs_tests x3). The diff touches none of those files; the claim "theirs, fixed" is NOT confirmed (not compared with base).

## 1 Off path: OK
host.rs:16202 one shown() (OnceLock + atomic) per present; line() and publish_dropped one asked() per second; lists_in_air only from the menu thread. window.rs: refresh() and on_key() add one frame::active() check; the removed trailing publish() was a no-op when off. status(): active() || cfg!(test). Start: panel::begin and the stored plate only if active(). Resize: nothing. dwrite.dll is loaded by name at the first atlas (font.rs factory), not imported. Exe differs only by the commit/label string.

## 2 Fonts: OK with notes
System DirectWrite at runtime (font.rs factory/build). Chain: Segoe UI Variable Text, Segoe UI, Tahoma, Arial / Cascadia Mono, Consolas, Lucida Console, Courier New. None found, or any glyph draw failing: build() Err cached for that scale, go_quiet, title untouched. DPI: size from screen height, em in pixels, DPI unused. Locale: FindFamilyName matches any locale name. Glyph cover: ASCII + Latin-1 (wide faces) + 13 signs; mono/Tiny/Caps faces ASCII + 4 signs; anything else draws '?' (stand_in; tested). Licence: no font file, no include_bytes / ttf / otf in the tree (grep): none embedded.

## 3 Atlas thread
font::get returns None while building: drawer.rs record returns None, nothing drawn, no stall; the 98 ms is off the present thread. Fence retire as in review 4. The upload of both sheets (R8 up to 2048x4096 + art) and texture creation happen on the present thread in the first drawn frame (paint.rs make_atlas / pending copy): small hitch, not measured (only the thread's made_in_ms is logged).
P2: a panic inside the atlas thread never stores a result: pending forever, the menu silently never shows (catch_unwind). P2: a resize into a new quarter-scale blanks the menu ~100 ms (no old atlas kept) and each scale's Baked stays in MADE for the run.

## 4 Model and file
panel.rs:265 mod-menu-panel.txt beside settings_path (exe folder, or sibling of VICTORY_MOD_SETTINGS). Kept::parse: `key=value` lines, unknown keys ignored, dedup, hud words else Off: a broken file gives defaults, no panic. Injection: ids are internal names or Debug of Action, only compared, never run. Write: temp file + persist; failure is said ("Not saved"), read-only folder survives. P2: read_to_string has no size cap (huge file = memory spike at start). P2: VICTORY_MOD_SETTINGS with a bare name has an empty parent, store fails (said). P2: non-switch favourites keyed by `{action:?}` can drift between builds. Plate at launch: run() starts Passive when the kept hud is not Off (intended "as left"; tell the user). Writes to the game only through set_switch / run_action, the same rows as the window.

## 5 Input
F6 in frame (window.rs f6_in_frame): Hidden/Interactive -> Full; Passive Full -> Minimal -> Off; kept and stored; hints match. Passive: title keeps all input. Interactive: title reads rest, keys arrive only as KEY_MESSAGE, so typing in search cannot reach the game. Close (Esc, F8, pad Start): set_mode_in_frame cancels the prompt, hands input back, menu holds no key state: nothing stuck. VICTORY_MENU_INPUT 0: window stays, warning (frame.rs active()).
P1 (small): on_key_in_frame tells pad from keyboard by GetAsyncKeyState(vk) != 0 at handling time. A very short tap already released counts as pad: hints flip to pad glyphs, and in search a "pad" Backspace clears the whole search (panel.rs VK_BACK if pad). Fix: pass the source from input::keys, or keep the last device until a different kind of key arrives.
P2: the query survives close/reopen.

## 6 Numbers (hud.rs)
Sources: frame-line atomics (age < 10 s else all None), streamline::rates() (own 10 s rule), pace Summary (needs fresh frame line and frames > 0; two last seconds; expire 10 s), prep_line pairs, DROPPED (u64::MAX = none), pipeline::counts, lists_in_air (try_lock, expires), VRAM/RAM from stats() (budget > 0, ram > 0), frame gen / DLSS texts ("not ..." dropped). Missing = line left out; test per line (missing_data_is_left_out_not_shown_as_0) with a measured 0 kept. Hole: PREP starts as 0.0 bits, so copies up / copy-back could show "0.0 ms 0.00 MB" before the first frame line; gated only by "frame fresh". Accept.
Render thread: Mutex + Arc clone per frame; layout()/quads() allocate on the present thread whenever the view changes (about twice a second; test the_cost_of_a_changed_picture prints us). Watch the frame line (target 0.3 ms).

## 7 Room
Labels and the build string are fitted by pixels (look.rs hints, pen.fit): the review-4 underflow is gone. Counts "n / total"; search "n of total". No text outside its box at 720p, 2160p, HUD. 3440x1440 equals 1080p layout (COLUMNS cap). P2: in search the category chip squeezes labels to ~20 chars ("Lists in front of the first on...") and a match can sit in the cut part: drop the chip when the label would lose a third.
P2 picture: 4-side-search-2160p shows "8 of 109" over 7 rows (samples.rs:162 hard-coded); every picture shows the sample build "0a1b28b11", not the exe's.

## 8 Tests
Goldens: the three tests/golden/modmenu-frame files are DELETED, not re-blessed (470 deletions, no replacement); nothing pins the layout except tests.rs, so no golden has a must-fail. New tests with a real control: a_labelled_build_names_neither_commit_nor_branch (bare() on the old line), hud missing-data. Weak: panel/tests.rs:91 only asserts dev_build() is true in tests; no test shows Dev hidden when labelled (P1 small: make Cat::shown take the flag and test false).

## 9 P1/P2 of reviews 3 and 4
Commit and branch: apps/victory/build.rs (commit and branch both via pick_label), run.rs:478-479 only reads them, victory-gpu build.rs labelled: ANSWERED. Underflow: ANSWERED (pixel fit). Label room / whole value: ANSWERED (pictures show "Frame generation off"). Slot generation, fence: OK as in review 4. The wiring test for drawer.rs record (review 4 P2): not found, not answered.

## 10 Labelled public build
Dev (Page::Dev: Export launcher settings, pause stats, frame dump, frame-time overlay) leaves Cat::shown(), and so search, Favourites and Changed (all()). Diagnostics feature keeps it. Hints show "build <label>". The plate's seat and position lines show player coordinates: confirm intended.

## 11 Against the mock, worst first
1 Hints take two rows (mock one), build at the right of row 2, panel taller: closable no without cutting key names; user decision.
2 No "Ready" green-square message in our pictures (sample has no message): yes.
3 Search chip steals label room: yes.
4 MENU badge and "Mod menu" gone: the user's own change.
5 Dusk strip: less ridge/sun detail than the mock: partly.
6 Values whole (better than mock's "Frame generatio..."): ours better.
7 Hover/mouse/fades: not present: no.

## Findings
P0: none.
P1: (a) pad/keyboard guess; (b) Dev-hidden has no must-fail test; (c) six non-menu lib failures at -j 8, "fixed" unverified: compare with base.
P2: atlas thread panic silent; scale-change blank; first-frame upload unmeasured; Kept file uncapped; favourite ids by Debug; search chip squeeze; goldens dropped; sample picture inconsistencies; FP16 colours and FG ghosting (review 3) still UNPROVEN until an eye run with FG on.
