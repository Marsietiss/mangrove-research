# White-flash paths (read-only code study, tree build-rel045-dev2)

Labels: MEASURED = read in code (file:line, all under crates/victory-gpu/src). DESIGN = my inference. "not found" = looked, nothing there.
Release launcher values (play-coolfox/Play-mangrove.cmd, MEASURED): NEUTRAL_UNMAKE=1 (l.233), SHOW_AFTER=1 (142), UPLOAD_AHEAD=1 (146), TILE_LISTS=both (212), REFRESH_FROM_WRITERS=1 (72), TABLE_SAME=1 (250), UNIFIED_BACK=1 (264; 0 with `rt`/`copyall`; auto by coldsafe), JOIN_COPIES=1, RELAY_COPY=1, LATE_WAIT_LISTS=256, TEXTURE_NO_WAIT=1, SHOW_NEW_ONLY=0. KEEP_SHOWN, KEEP_VIEWS, TEXTURE_POOL, COPY_DEST_KEEP are not set there, so they sit at code defaults (below).

## 0. What the user's new clue changes
"Shading flashes, a middle streak in a shadow, comes back at once" (DESIGN): a streak that lasts a few frames points at a lighting INPUT (cascade tile list / counts / flags, shadow depth, a light or cluster buffer, a depth plane) that is wrong for one or a few submissions, not at a material texture. A material texture that is wrong would show as a coloured/grey blob that follows the texture, and the stand-in test (magenta never seen) already excluded the stand-in. Section A (lighting) is ranked above B (textures).

## 0.1 Direct answers
- What a new host texture holds before its first upload (MEASURED):
  - Pooled (title-filled, not target/depth/UAV, no clear value, not XOR swizzle): resource.rs:2920-2936 -> pool.rs:674 `CreatePlacedResource(heap, piece.start, ..., None clear)` in a 64 MiB block made with `D3D12_HEAP_FLAG_ALLOW_ONLY_NON_RT_DS_TEXTURES | CREATE_NOT_RESIDENT` (pool.rs:629-633, host.rs:314). No clear, no copy of zeros. A block is zeroed by the OS only when the block is made; a piece given back and cut again (pool.rs REST = 2500 ms, l.89) still holds the previous texture's bytes. resource.rs:2917-2919 comment says "every subresource is uploaded before anything reads it" (that is the code's assumption; DESIGN: nothing in the code enforces it).
  - Committed (everything else, resource.rs:2958): no NOT_ZEROED flag anywhere in production code (only a test, texture.rs:2453), so zero bytes. Render targets and depth: also zero (resource.rs:2958, no clear), the title clears them.
  - Reserved/on-demand (VICTORY_LEVELS_ON_DEMAND=1, off by default, tiles.rs:75-82): levels without tiles read zeros; levels with tiles hold "what their last owner left" until zeros are copied in (tiles.rs:27, 447-464 `claim`; unclaim at texture.rs:1066-1081 can lose the zeros "shortcut", tiles.rs:460).
  - Zero in a colour texture is BLACK (BC1/BC3/BC4/BC5/R8 all decode zero blocks to 0), never white (DESIGN). All-ones is nowhere produced by us (grep for fill(0xff), write_bytes 0xff, [1.0;4] clears: not found).
- Fill value for unmapped pages in a partial upload (MEASURED): ZERO everywhere. texture.rs:1540-1555 (partly mapped: `copy_mapped` then detile; "the copy ... stands unmapped pages (zeros)", l.1528), host.rs:14976 `to.write_bytes(0, n)` (read_sparse), host.rs:15051 `piece.fill(0)` (read_runs), texture.rs:1724 `linear.fill(0)` for levels "not the title's". One extra guard: texture.rs:1552 an all-zero read is not uploaded at all (`return false`), so the previous host content stays (pool leftover bytes if it is the first upload; see A-none, B2). If detile fails (texture.rs:1727-1733, warn "texture not detiled") the rest of the staging buffer is left as it was: the staging piece comes from a pool (pool::staging, texture.rs:2086), so stale bytes of another texture are uploaded (DESIGN: possible; look for that warn).
- The 1x1 stand-in (neutral.rs:12-13, host.rs:514-586): gray 0x80 RGBA, R8G8B8A8_UNORM, only for 2D / 2D-array views (host.rs:603-632); other dimensions get a null view = reads (0,0,0,0) (host.rs:5805-5828, `null_like`).

## A. Lighting / shadow input paths (ranked first)

A1. GPU-made cascade tile lists, counts and flags overwritten by title bytes (frame-old list)
- Where (MEASURED): tile_lists.rs:1-37 documents it: the card writes CS_ShadowUnifiedClearRaster/TileClassify/... records; title memory holds "a frame-old list, count or flag word: 16-pixel tiles of another frame's shading, which come and go with the load"; the 25 argument records share a 4 KiB page with a table the CPU rewrites every frame, so a page refresh or copy-back lands old bytes over them.
- Trigger (MEASURED): title page written (watch/guard) -> refresh puts title bytes into the shader-written host copy (tile_lists C::Asks/Copied/Under, l.215-239); with `keep`/`both` that is skipped only for ranges noted from the makers' binds (note_range tile_lists.rs:112-131; max 64 ranges, each <= 1 MiB, l.46-47) and dropped again on any free/unmap/remap overlapping (`let_go` l.152, counter LetGo). Fence part waits before each pass.
- Bytes read: old flags/counts/lists -> a tile class (e.g. "unshadowed" or "alpha cascade" tile) of an old frame, or an argument record x=0 (skipped tile) -> a 16x16 tile or a ROW of tiles (the 25 classes x 80x45 tile planes) not shadow-rendered that frame = lit, i.e. bright. White likely for a streak (DESIGN: a skipped shadow tile means the sun term is unshadowed, shadowed area appears sunlit).
- Counter/log (MEASURED): the per-frame line "GPU tile lists (VICTORY_TILE_LISTS=..., SHADOW-TILES-1), per frame: ... title bytes over tile data: N refreshes (M copied...), U put in under flights' writes, K left out ... ranges held (taken, let go)" (tile_lists.rs:269-298). Under `both`, "copied" and "put in under" should be ~0 for ranges held; non-zero = leak; "let go" growing = ranges dropped and re-taken later (a window where they are not held, DESIGN).
- Switch: `tile_lists` = VICTORY_TILE_LISTS off|keep|fence|both. LIVE (perf.rs:1435, in the mod menu list host/modmenu.rs:505). Launcher default both. A/B at a still camera: off vs both.

A2. Whole-page resend over shader-written bytes (unified_back, KEEP_STORES=0)
- Where (MEASURED): perf.rs:985-993 (doc of `unified_keep_stores`): with unified_back on, "a page the title wrote goes up whole, over what shaders left beside it" (default 0 = whole page; 1 = only changed dwords, which "loses a reset to a value the copy held before, a counter set to 0 again"). Launcher: UNIFIED_BACK=1, KEEP_STORES=0 (release_defaults.rs RELEASE table).
- Trigger (DESIGN): any lighting/cluster/light-list buffer on the card that shaders update and a CPU table shares the 4 KiB page with. Bytes read: an old light count / index list for one dispatch group row -> lit/unlit band.
- Counter: no dedicated counter found for "page sent over card bytes"; memclass lines (VICTORY_LOG memclass=info is already set, launcher l.270) list classes/copy-back decisions.
- Switches, all LIVE (perf.rs, modmenu.rs:539-543): `unified_keep_stores` 0|1|alt; `unified_back` 0|1|ro|alt (0 = copy everything back, the old path; note `auto` is a launch value and held at 0 with RT, perf.rs:977-981); `unified_alias`, `wc_pieces`, `unified_noncoherent`.

A3. Refresh under other copies' writes (refresh_from_writers = 1 is PR #7 mode, "2" is the fixed one)
- Where (MEASURED): host.rs:5244-5262 doc: the refresh copies title memory "as before (the bytes from before the writers' flights ran)" and a list of ours then copies the writer's declared bytes over it; refused when `NotOnCard::Texels/TitleWrote/two writers` (host.rs:5262-5280) then it waits or lands old bytes. Mode 2 adds "three-part cap-512 hold and front-refresh fix" (perf.rs:612-623; used host.rs:11360, 11384, 11481, shadow.rs:5749). Launcher uses mode 1 (Play-mangrove.cmd:72).
- Bytes: if the plan is invalid (host.rs:5420-5430 LINE_MOVES "a plan made in that window sees no move") or not on card, the buffer shows the pre-flight title bytes for the list(s) of that submission = one frame old light/shadow input. Streak-shaped when the buffer is a per-tile/per-row structure (DESIGN).
- Counter: the frame line's under-others counts (`under_others_counted`, host.rs:5436, 11127-11136); not read in detail (not verified which text it prints).
- Switch: `refresh_from_writers` 0|1|2 and `refresh_waits_writers` 0|1 are LIVE (modmenu.rs:445; perf.rs:618). Test: 1 -> 2, then 1 -> 0 with waits_writers=1.

A4. Depth-twin copies: shadow maps and depth planes read before their twin was copied in
- Where (MEASURED): host.rs:12261-12330 `twin_use`, 12375-12406 `twins_to_depth`, 12337-12350 `pass_plane`, 2410-2433 `record_twin_copy`.
  (a) The title's shadow maps are depth textures that shaders write through a colour twin (UAV). A list only copies twin -> depth when `twin_use` sees it name the texture, or at list close (`twins_to_depth`). The code itself says (host.rs:12376-12380): shaders that pick a view by a computed index from the heap "are not seen by `twin_use` and read the depth texture in lists that never name it". So a read of a shadow map by index in a list that is submitted BEFORE the writer list's close-time copy has landed, or in the SAME list that wrote it, reads the previous frame's map (DESIGN: frame-old cascade; a band if one cascade slice; the prelude copies the other side only for lists that name it).
  (b) A depth PLANE (depth+stencil texture) cannot be redrawn inside a list that still records title commands: `u.late` -> `PLANES[2]++` (host.rs:12315-12318); "This use sees the plane as it was; the pass runs when the list closes". Counter text: "times used before the pass".
  (c) record_twin_copy shortcut (host.rs:12422-12430): depth -> twin does not copy the plane; "twin then lacks what draws and clears wrote to the plane" (counter `PLANES[1]`, "times not given back to a twin"). The tiled lighting draws rectangles with depth test "equal" (host.rs:2101-2110 comment): a plane that is old or off by one 16-bit step fails "equal" and that material class is not drawn in those pixels -> a hole (DESIGN; colour of the hole = what is under it, can be bright/sky/unlit).
- Bytes: frame-old depth/shadow values, or the zero a committed depth/twin texture starts with (zero depth = near or far depending on the title's Z direction: not found which).
- Counters (MEASURED, host.rs:15799-15805, in the memory/frame line): "depth twins: N alive, M depth textures left without one; twin copies per frame: X into depth textures, Y into twins; depth planes: P drawn from their twins per frame, K times not given back to a twin, L times used before the pass". Nonzero K or L at the time of a flash = path A4 is live. These are cumulative counts: need per-flash timestamps (see diagnostic).
- Switch: none found for twins (no live switch, no env var in host.rs twin_use). `cascade_alpha` (below) removes only one pass.

A5. Cascade alpha pass and its tile blocks
- Where (MEASURED): pipeline.rs:498-553 (f133e35e compute pass), draw.rs:4180 and 5608 (skipped dispatch records nothing), tile_lists.rs:12-20 doc (this pass sets bit 14 of the tiles' flag word in plane 2, read next frame as history).
- Bytes: skipping it ("stair steps back, its tile blocks gone", modmenu.rs:34-36) removes alpha-tested shadow casters (foliage). Flash of the tile flag history (plane 2 of the flags, "old flags read back as history", tile_lists.rs:10-12) can leave blocks wrong for one frame (DESIGN).
- Counter: tile_lists line "runs of the alpha cascade pass f133e35e", and CASCADE_ALPHA_SKIPPED (pipeline.rs:510).
- Switch: `cascade_alpha` run|skip, LIVE (modmenu.rs:446). A diagnostic switch, not a fix: if the streak vanishes with skip, the flag history of that pass is the cause.

A6. table_same / copies in place / late-wait lists (ordering)
- table_same (perf.rs:874-881, launcher =1, LIVE): table entries "already brought up to date ... left as they are": a table entry that the title rewrote without a change this list notices keeps the old view/refresh (DESIGN: frame-old). Switch `table_same` 0|1|alt.
- late_wait_lists (VICTORY_LATE_WAIT_LISTS=256, modmenu.rs:430 choices 16/32/64/512): up to 256 lists in the air; more overlap means more windows for A1-A3 (DESIGN). LIVE (menu). `copyall` launcher word = 32 lists and unified_back=0.
- "copies_in_place": not found as a switch name (grep copies_in_place: no match). JOIN_COPIES / RELAY_COPY / INDIRECT_WINDOW / INDIRECT_BATCH are launch values; INDIRECT_BATCH and INDIRECT_WINDOW are live (modmenu.rs:443-444).

A7. Temporal resolve (not read in depth)
- DLSS Quality + VICTORY_RENDERER_TEMPORAL=1 are on in the launcher (l.92-94). A single bad input frame to a temporal upscaler produces a flash that "refreshes" over the next frames. Not read in code here. Live: `dlss_mode` off (streamline/plan.rs:164). DESIGN: cheap A/B, flash survives DLSS off => not the resolve.

## B. Material-texture paths (ranked below)

B1. Slot keeps showing ANOTHER texture's host copy (KEEP_SHOWN / KEEP_VIEWS)
- host.rs:4095-4125 (`mirror`), 2911-2928 (`show_later`), 5319-5469: a slot written with another texture of the "same description elsewhere" (Moved), "same shape other size" (Sized) or, with KEEP_SHOWN=2, any same-dimension one, goes on showing the OLD resource until the new one is made and uploaded. Default (unset) = 1 (Moved+Sized kept unconditionally, l.5384-5391). Bytes: the previous occupant of the slot, which may be an unrelated texture (code: "so a reused slot does not keep showing an unrelated texture (anti-rainbow faces)" only under `checked`, l.5413).
- Colour: whatever that texture is; a white/bright decal or lightmap-like texture can read white (possible). It "comes back" when the flip lands (texture_slots_flip, host.rs:3111).
- Counter: "slots that showed a texture and were written with another ... of which N kept what they showed" (host.rs:5489); KEPT_VIEWS (l.5306).
- Switch: VICTORY_KEEP_SHOWN 0|1|checked|2 (launch-only; also A/B in diagnostics builds via VICTORY_AB, l.5403); VICTORY_KEEP_VIEWS=0 (launch-only, l.5311).

B2. Pooled placed texture read before its upload landed / piece reused
- pool.rs:640-690 + resource.rs:2920-2936: no clear; contents = previous owner of the piece (2.5 s earlier). Used by a draw before the first upload only if the slot is shown before the upload: SHOW_AFTER guards it (host.rs:2953-2967 `mirror_after`: only when `pool::fresh`, i.e. made in the last 1000 ms, pool.rs:591, and not `ahead::there`). A texture older than 1 s but never uploaded, or whose upload is deferred/refused (`staging()` None texture.rs:2086-2095 "upload_refused"; `upload_from` early returns texture.rs:785-810) shows the piece leftovers (DESIGN). Bytes: another texture's texels. White possible only if the previous owner was white (an atlas/UI).
- Also `record_upload`'s aliasing barrier is recorded only when `!staging.uploaded` (texture.rs:963-977, pResourceBefore None = all): fine; DESIGN: no issue found.
- Counter: STAGED/`upload_refused` notes; "uploads of textures not all mapped" (user's 251) is the partial path (B3). No counter for "shown but never uploaded" (not found).
- Switch: VICTORY_TEXTURE_POOL=0 (launch-only): every host texture committed = zero. Cheapest no-code test for B2 (needs a relaunch).

B3. Partial upload (251 / 11 counters) and "uploaded in part"
- texture.rs:1525-1566: unmapped pages = zeros (black), upload of what is there, re-read at most every 30 frames (l.1530-1537: "a mip that streams in shows up to 30 frames late"). Unlikely white (zeros). BUT the all-zero guard (l.1552) skips upload so pooled leftover shows (B2 path again).
- A texture never reaches white through this path unless the texture content itself is white (DESIGN: unlikely).

B4. Re-upload while the title rewrites (the "refresh")
- texture.rs:1330-1620 `refresh_*`, 1399-1416 write-watch path, 1509-1519 `refresh_unlocked`, 1635 `fill`: a torn read is possible when `no_wait` and the runtime remaps ("a torn image would be remembered", comment l.1500). `expected`/`read_short` (l.1674-1679) re-ask. Bytes: half old/half new texels or zeros => a visible band; not white unless content is. Counters: UNLOCKED[0..5] (texture.rs:1503-1515, 1633-1640), the user's "28 warnings changed after its upload with nothing to tell" = writes the watch missed (DESIGN: the title writes through a second view; they are refreshed by hash only every 8th frame, texture.rs:1438-1440 `HASH_EVERY`: a stale texture for up to 8 frames, then "refresh").
- Switch: VICTORY_TEXTURE_NO_WAIT (launch; launcher 1), VICTORY_TEXTURE_GUARD=0 (launch), VICTORY_REFRESH_LOCKLESS (LIVE), VICTORY_TEXTURE_ONCE=0 (launch).

B5. Null view where the shader result 0 reads as white
- host.rs:5689-5738 (`null_for` -> `null_like` l.5805: R8G8B8A8 view, default mapping: reads (0,0,0,0)), used by make_at (3483-3497), mirror (4132-4150), unmake (3208-3227), make_null. With NEUTRAL_UNMAKE=1 (launcher) 2D/2D-array slots get gray instead (host.rs:596-640), others still read 0.
- Bytes (0,0,0,0): white only where the shader inverts or divides (ao, mask, 1-x) (DESIGN, unknown which). Counters: "206 made slots found unmapped and made null" (user), LATE[3] neutral count (host.rs:3176), pop_causes (host.rs:5542).
- Switch: VICTORY_NEUTRAL_UNMAKE (launch). VICTORY_TEXTURE_AWAY_MS (launch, default 3000, host.rs:2815-2820): a slot goes null only after 3 s away.

B6. A host texture a card copy wrote read as if uploaded / copy_dest_keep
- texture.rs:785-791 (a texture the card copied into keeps the card's contents, upload refused, counter `copykeep::refused`, the user's "(a) N uploads refused") and texture.rs:808-810 (`from_card`). If the card's copy has not run yet or the destination is read before the copy, the host copy holds the pool leftovers/zeros (DESIGN). Placed-over-copied warning: "HERO LEAD: a placed texture view lies in the memory of a texture the host copied into" (texture.rs:650, first 200 only).
- Switch: VICTORY_COPY_DEST_KEEP=0 (launch, default on, copykeep.rs:62-72); VICTORY_COPY_OVER_TITLE=0|title (list.rs:1262-1266, default 2: a destination the title copies into is zero-filled first, black not white).

B7. Wrong mip / format view
- host.rs:5124-5144 (levels on demand `show_from` only when LEVELS_ON_DEMAND=1: off), 5145-5148 `from_base`, 5115-5118 `fits` (view refused -> slot null). Wrong mip: stand-in is not involved; not found a path that picks a wrong level for a few frames except the Sized keep (B1). Unlikely.

## C. Ranked suspects (top 5) and the cheapest tests

1. A1/A2 shadow tile lists, counts, flags and card-written lighting buffers hit by a title page refresh or copy-back (cascade records share a page with a CPU table). Why first: documented in the code as the cause of "16-pixel tiles of another frame's shading", fits "streak in a shadow, back at once".
   Test, no new code, still camera, live switches: (a) `tile_lists` both -> off (flash should get MORE frequent); read the "GPU tile lists" line: copied/put-in-under must be 0 under both; (b) `unified_keep_stores` 0 -> 1; (c) `unified_back` 1 -> 0 (copy everything back; slower). If one of these removes it, that is the path.
2. A3 refresh_from_writers=1 (PR #7) planning old title bytes under other copies' writes. Test: live `refresh_from_writers` 1 -> 2; then 1 -> 0 with `refresh_waits_writers` 1 (stalls but exact).
3. A4 depth twin / shadow map / depth plane read before its twin was drawn in (stale cascade or depth "equal" hole). No switch found. Evidence available now: frame line counters "times not given back to a twin" and "times used before the pass" rising. Smallest diagnostic (below, D1).
4. B1 slot kept on ANOTHER texture's host copy (KEEP_SHOWN=1 default). Test: launch-only, VICTORY_KEEP_SHOWN=0 (black/stand-in instead, but then no WHITE: if the white flash turns into gray/other colour it is this path; with 0 a slot gets the stand-in gray (0x80) or null). Counter "N of them kept what they showed" delta at the flash.
5. B2 pooled placed texture (leftover bytes of the piece's previous owner) / A7 temporal resolve (dlss_mode off, LIVE). Tests: VICTORY_TEXTURE_POOL=0 (launch-only, committed = zeros), `dlss_mode` off (live, one click, still camera).

Cheap order for one still-camera session (all live, one launch): tile_lists off/both, unified_keep_stores 0/1, refresh_from_writers 1/2, dlss_mode quality/off, cascade_alpha run/skip, table_same 1/0. For a launch: TEXTURE_POOL=0 and KEEP_SHOWN=0 together are one relaunch.

## D. Smallest diagnostics to add (not done, no edits were made)

D1. Stamp the flash: log a line with frame number and wall ms when a risky event happens, to be matched against the user's flash time or `VICTORY_POP_WATCH=<from>-<to>` (existing, launch, popwatch.rs:1-20; with `VICTORY_POP_FOLDER` it saves the frames around a blip, the `pop_causes` counters then tell texture vs other). Lines:
   - host.rs:12315-12318 (twin_use, `u.late = true`): add `tracing::info!(frame = crate::frame::current(), "plane used before pass")` (rate-limit).
   - host.rs:12428-12430 (not given back): same.
   - tile_lists.rs add(C::Under, ..)/add(C::Copied, ..) call sites: one line with frame when non-zero (the counters are per 5 s now).
D2. Distinct fill per path (so the colour of the flash names the path); all format-agnostic bytes may decode to different colours for BC formats, so use on uncompressed first:
   - unmapped pages: host.rs:14976 (`to.write_bytes(0, n)`), host.rs:15051 (`piece.fill(0)`), texture.rs:1724 (`linear.fill(0)`) -> fill with an env byte (e.g. VICTORY_DIAG_UNMAPPED=0x55). If the flash colour changes, partial upload is the path; if not, it is not.
   - not-held levels: texture.rs:1724 separately (another env).
   - pooled-before-upload: no CPU way (placed, GPU memory). Use VICTORY_TEXTURE_POOL=0 instead, or after pool.rs:674 record a clear of the piece through a copy list (needs a list: not trivial). Cheaper: in `mirror_after` (host.rs:2953) when a texture is neither `fresh` nor uploaded, give it neutral_for (the magenta stand-in), as a test.
   - stale shadow map: host.rs:2126-2131 `PLANE_FLOATS` returns the twin; to name the plane path, make `record_plane_pass` (host.rs:2312) skipped on every 4th frame by env, and see whether the shading flash gets that period.
   - tile lists: in `note_range` outcomes, count `false` (more than 64 ranges or > 1 MiB) with a one-time warn: tile_lists.rs:112-131 (add a warn on `len > LARGEST` and on `!added`).
D3. A frame stamp in a screenshot loop is not needed: popwatch already reads every presented frame.

## E. Not found / not verified
- A live "twin" or "depth plane" switch: not found.
- `copies_in_place` as a switch name: not found (grep of the tree).
- Which exact shader reads the flashing surface and whether a zero input reads as white: not found; DESIGN only.
- The per-frame under-others log text of A3 was not read in full.
- tile_lists `keep` behaviour for the FIRST frames after a range is taken (before note_range): not read line by line.
- Whether the user's runs used the release launcher values above: not known; VICTORY_TILE_LISTS may have been off in those runs (check the log head).
