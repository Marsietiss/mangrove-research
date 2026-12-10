# STRETCH-4: Larp's answer and piece size for asks past a piece's end (Opus 5.5, acct 2, 2026-12-08)

No game launched. Labels: MEASURED, CODE, EXT (Larp), GUESS.

## Status first
- Done: Larp's `answer` for tail-past asks (`VICTORY_LARP_PIECES_TAIL`, faff9110c), and Larp's piece size: `plen` 256 rounding, `used`, the 1 MiB TAIL (`VICTORY_LARP_PIECES_SIZE`, 84e0da9c5). The premise hash, re-sends, fills, copy-backs, probe and ups are made right with it. Branch `max/stretch4` 84e0da9c5 is queued.
- Done (given 01:23 by the supervisor): bone matrices and per-draw constants. The buffer table, an observer (Larp's `Follow`, ported into our heapfeed check) and a fix (Larp's `setters_done`, `VICTORY_HEAP_SETTERS_WAIT`) are in the section "Bones and per-draw constants" below. Branch `max/stretch4` (head in the WORKBOARD line), queued.
- OPEN, kept in scope, asked of the assigner: whatever the Follow observer run finds beyond the setters (stale heap constants read by a draw: announced late or never). It needs MAX's observer run (agents never launch). U_Lim until that run: which of the rows below hands the stretched draw its bytes is not measured, only bounded.
- Coordination: PIECES-SEND-LARP-1 was told (harness notice 01:2x) that its `fill_parts` must clip with `p.used` (Larp `filled` :902), not `p.len`. It left counters 92..=102 for this branch.

## Ported from Larp (gamingwithhomie/larp a8d0dee, donor `ref\larp-scout-20261207\crates\larp-gpu\src\pieces.rs`)
| ours | Larp source | what |
|---|---|---|
| `larp_pieces.rs` `tail_to_slot` + branch in `uncovered` | `answer` :933-948 | an ask starting inside a live piece goes to the slot's buffer whatever its length |
| `larp_pieces.rs` `size_len`, `UNIT` | `make` :690 `plen`, `UNIT` :126 | a piece holds its bytes rounded up to 256 |
| `core.rs` `Piece::used`, `meets` | `Piece::used`, `Piece::meets` :241-243 | the object's bytes: what goes up and what events meet |
| `core.rs` make / filled / ours_wrote / demote / landed / take_with / sample / probe / premise / uploaded / fill_hashes / ended | `go_up(.., len, ..)` in `make`, `filled` :902 `p.system + p.used` | byte movers on `used` (Larp has no premise check, re-send or copy-back; ours use `used` for the same reason Larp's ups do) |
| `card.rs` `slot` Width `+ TAIL`, `larp_pieces.rs` `TAIL` | `TAIL` :124, own buffers `len + TAIL` :475 | each slot's buffer gets 1 MiB past its numbers (never mapped: reads 0); a read rounded past the slot's last piece stays inside the buffer |
- Interfaces adapted: our numbers are the title's (linear), so a rounding that would cross the slot's end is cut there, and the rest lies in the TAIL (counted).

## Switches (MAX's profile)
- `VICTORY_LARP_PIECES_SIZE=1`: launch, strict, default 0. Off: `used == len` everywhere and slot buffers as before (byte-identical).
- `VICTORY_LARP_PIECES_TAIL=1`: live, default 0.
- Both only with `VICTORY_LARP_PIECES=liveplus`. Put them beside `VICTORY_LARP_PIECES_ONE_COPY=1`.

## Clauses (engaged proof, `larp pieces` line)
- `piece size (STRETCH-4, larp_pieces_size=1, Larp plen/TAIL): made M = rounded up to 256 A (+X MB held, not sent; cut at a slot's end C) + already on 256 B + unaccounted 0; slot-answered asks into a slot buffer's 1 MiB tail T`
- `tail asks (STRETCH-4, larp_pieces_tail=1, Larp answer): ... start inside a live piece Y [answered by the slot ...; past the slot's buffer ...; no slot copy ...; unaccounted 0] + start in no live piece Z + under L W + unaccounted 0`
- Expect: with SIZE=1 most of the 593.5 asks become covered (`asks answered` up, `uncovered numbers` down). The rest go to the slot with TAIL=1.

## Tests (MEASURED)
- `locks\stretch4-test-2.log`: `58 passed; 0 failed`. That is all larp_pieces tests, including P1-B / P1-C and the 5 STRETCH-4 tests.
- `locks\stretch4-test-mustfail-2.log` (`STRETCH4_MUSTFAIL=1`): `3 passed; 2 failed`, the two required:
  - `stretch4_size_a_view_rounded_to_256_reads_the_shaders_bytes` (tests.rs:1688)
  - `stretch4_tail_past_the_piece_reads_the_shaders_bytes_not_stale_title_bytes` (tests.rs:1594)

## The 593 asks (question 1)
- MEASURED (run 20261208-005802, last `larp pieces` line, per frame): asks not wholly inside one piece 593.67 = start inside a live piece 593.50 (**a written one 0.00**; answered by the slot 0.00; tail past every live piece 593.50) + start in no live piece 0.17. Shader writes at numbers through a copy not the slot's 0.00.
- So none of the 593 asks starts in a piece that shaders wrote. For an unwritten piece, the old path's copy at the number (title memory, L+ mirror) and the slot hold the same piece bytes (premise CHANGED 0.00 in that line). Past the piece, the old path has the true title bytes, and the slot has whatever its tile holds.
  - CODE: on this run, route C cannot give a reader wrong piece bytes. Larp's slot answer changes only what the tail bytes are.
- What the asks are: run 005802's log has no per-ask trace, so it cannot say. RESTART 01:47 (supervisor): the per-ask split is now built (section "The ask split" below), so the next run tells the brief's candidate causes apart. EXT + CODE: Larp makes a piece `len` rounded up to 256 (`plen`, pieces.rs:690) and keeps a buffer's last 1 MiB free (`TAIL`, :124, header :28-36), "so a read rounded up past a piece at the end (a constant view's size to 256, the packed indices' estimate) stays inside the buffer". Ours makes a piece the object's exact `count*stride` bytes (core.rs `make`: `len`; traces in 005802 show 0x1cd2c, 0xac10, 0x6548, 0x1bf0, none on 256). GUESS: the 593 are views of our pieces rounded up to 256 (constant views) or past the end of the vertices, into arena bytes after the object that no live piece holds (every one hit a gap: union answered 0).
- Without LARP_PIECES (from the board): run 164732 (STRETCH_BACK=1, no pieces) had MAX's eye on stills, clean. 21:26 rtstripe (no pieces, SENT_OVER_BACK=1) showed a different shape (roof slab). Every character stretch the user reported since 22:16 had LARP_PIECES=liveplus. This is not established without pieces on this integration (U_Lim: no 30-frame sheet of a no-pieces run on 12ea2cdd4).

## What Larp does, brought in (question 2)
- EXT `crates/larp-gpu/src/pieces.rs` `answer` :933-948 (donor `ref\larp-scout-20261207` @ a8d0dee): any address in the range goes to its slot's buffer, whatever the length.
- Ported as `tail_to_slot` plus a branch in `uncovered` (larp_pieces.rs), under live switch `VICTORY_LARP_PIECES_TAIL=0|1` (`larp_pieces_tail`, strict, default 0):
  - `0`: one load; same answers and orders (CODE: the `m != 0 || tail` gate; with tail off the block is the STRETCH-3 code unchanged).
  - `1` (L+ only): an ask that starts inside a live piece is answered by the slot's copy whatever its length.
  - Interfaces adapted:
    - Our slot buffer has no free tail, so an ask that would leave the slot's buffer or the range keeps the old path (counted). Larp's TAIL makes that case impossible there.
    - An ask starting in no live piece keeps the old path under L+ (Larp would answer it from the slot; ours has the true title bytes there).
- (Superseded 01:2x: Larp's 256-rounding `plen` IS ported, `VICTORY_LARP_PIECES_SIZE`, with `used` for every byte mover; see the table above.)
- Attribution: the header comment on `tail_to_slot` names Larp, the donor path and commit, and the source lines. The commit message names Larp.
- The trade, stated (CODE): with `1`, the tail bytes past the piece are whatever the slot's tile holds (0s, or a recycled tile's bytes of another number), as in Larp. STRETCH-3-REVIEW P1-C refused exactly that for `one_copy=1`. This switch accepts it on the user's word ("take Larp's code"). P1-C's test still guards `one_copy=1` with `tail=0`.

## Clause (engaged proof), appended to the `larp pieces` line
`tail asks (STRETCH-4, larp_pieces_tail=1, Larp answer): asks not wholly inside one piece X = start inside a live piece Y [answered by the slot Y1; kept on the old path: past the slot's buffer Y2, no slot copy Y3; unaccounted 0] + start in no live piece (old path) Z + under L (the slot, as before) W + unaccounted 0`. Expect Y1 about 593 and Y2/Y3 about 0. With `0` it reads `OFF, not looked at (as before)`.

## Profile line (MAX runs; agents never launch)
`VICTORY_LARP_PIECES_TAIL=1` beside `VICTORY_LARP_PIECES_ONE_COPY=1` in the larpmem profile (live: flip in game for A/B).

## Picture (recording larpmem3-0058.mkv, 250 s)
- Sheets in `notes\current\STRETCH-4\`: `larpmem3-t150-30.png` (30 consecutive frames, whole frame) and `larpmem3-t150-crop30.png` (crop on the player).
- MEASURED: whole-screen exposure swings, as in MAX's sheet: about 10 of 30 frames black, the rest blown white. Dark spiked or slab geometry shows near the player in the white frames.
- Does the shape fit this route? GUESS: the dark spiked geometry fits "some vertices at a wrong place". CODE says this route cannot produce it on this run: the 593 asks start in unwritten pieces, where both copies hold the same bytes. The tail-past answer is Larp's code as asked; I do not expect it to end the stretch. Better suspects (GUESS): the exposure swings (TEX_EVENTS=1 fallbacks, MAX's suspect) and the per-draw constants (heap / TABLES_FED in flight, F-H2).

## Tests (tools\lock, `cargo test -p victory-gpu --lib larp_pieces -- --test-threads=1`)
- See the end of this note for the logs.
- New tests:
  - `stretch4_tail_past_the_piece_reads_the_shaders_bytes_not_stale_title_bytes` (must-fail with `STRETCH4_MUSTFAIL=1`)
  - `stretch4_kept_routes_are_counted_and_off_is_as_before`
- P1-B and P1-C tests (`stretch3_review_*`) and all earlier larp_pieces tests are run unchanged.

## Sources
- graphify-code: asked about larp_pieces / covered_by_union. The src-current snapshot has no larp_pieces nodes (as STRETCH-3 found), so the named files were read.
- graphify-notes: asked about "stretch"; WORKBOARD grep for the history.
- Kit: opened (restart 02:00). See "Contract map (kit-checked)" at the end. (The first hand-back cited STRETCH-3's rows without opening the kit; that line is superseded.)
- Exa: not needed.

## Test results (MEASURED)
- `locks\stretch4-test-1.log`: `test result: ok. 55 passed; 0 failed` (all larp_pieces tests, P1-B / P1-C review tests included, plus the 2 new ones).
- `locks\stretch4-test-mustfail.log` (`STRETCH4_MUSTFAIL=1`, switch forced off): `1 passed; 1 failed`. The failure is `stretch4_tail_past_the_piece_reads_the_shaders_bytes_not_stale_title_bytes` (tests.rs:1594: the reader got stale title bytes), as required.
- Branch `max/stretch4` faff9110c (from integration 12ea2cdd4), queued on the merge train (owner STRETCH-4). cargo check of the whole exe is the train's.

## Bones and per-draw constants (supervisor 01:23: STRETCH-3's open part)
Every buffer a skinned character's (or a vehicle's: they are boned too) draw reads, who writes it, our route in larpmem3 (run 005802, exe 12ea2cdd4), Larp's route, and which one can hand the draw a stale or half-updated version.

| buffer | writer | our route (larpmem3) | Larp's route | stale / half-updated? (label) | observer | fix |
|---|---|---|---|---|---|---|
| vertex streams (positions, weights, bone indices) | title CPU at load / streaming | Larp pieces (liveplus): inside one piece = slot copy; an ask past the piece's end = old path title copy (593.5/frame) | pieces made 256-rounded, `answer` = slot whatever the length | not on 005802: every tail-past ask starts in an unwritten piece, both copies equal (MEASURED 'a written one 0.00', premise CHANGED 0.00) | `tail asks` / `piece size` clauses | TAIL + SIZE (this branch, above) |
| skinning palette / GPU-written per-frame constants in upload memory (11-30 mem8: 32,304 B = 673 x 48 B at 0x9939eaa00, written by a GPU pass, read the same frame) | a shader pass (declared shader writes over it) | pieces written by shaders (55/frame in larpmem2); before ONE_COPY: a second copy at the number (old path) + copy-back landing | one slot copy, no copy-back of pieces | yes, possible (CODE: STRETCH-3 routes C/D, P1-B); 11-30 MEASURED 'held at submission' D=320 places, 'card read before the writer's flight landed'. GUESS: 32,304 is not on 256, so a constant view of it rounded to 256 (32,512) reads past an exact-length piece = a tail-past ask | `one copy per number` + `tail asks` + `piece size` clauses | ONE_COPY=1 (STRETCH-3) + SIZE=1 + TAIL=1 |
| per-draw constants in the fed graphics heap (draw instance blocks, draw records, frame-heap write-back, transient pool) | title CPU, announced by the 17 hooks (005802 per frame: write-back 2,531 = 15.5 MB, draw instance block 816 = 0.56 MB, draw record 816, transient released 74 = 9.7 MB) | `VICTORY_HEAPFEED=1`: the twin (what the card reads) is fed ONLY from announcements; TABLES_FED/ALIGN windows; KEEP=wait | the same feed, same 17 hooks (Larp has no other caller of `heapfeed::written`: EXT grep a8d0dee, only apps/larp/src/heap_events.rs) | stale where the title writes without announcing: MEASURED 215143 (check mode) VIOLATIONS 230-2,356 B/frame at the flip, 'elsewhere in the fed range', floats 0 -> +-1.0 in 4-byte steps; whether a draw READS them: NOT OBSERVED (the submission compare needs `VICTORY_HEAP_HOOKS=check`, 0 in every run so far); in flight (F-H2) 227/frame announced over tables a sent list reads | Larp's `Follow` (this branch) | depends on the run: OPEN (U_Lim) |
| material constant blocks + texture-index tables (per-material constants) | title CPU setters `set_cb_param` / `set_texture_index` / `rebuild_texture_indices`, announced at their return; the bind announces the handles it stamps | the bind never waits; MEASURED 175956: 198 binds ended while a setter ran (oddity 6, since start) | `setters_done`: a bind of a material whose setter is in flight waits for that setter's announcement | half-updated, yes (CODE + EXT: Larp's doc 840-866: the setter stores the new handle before it fills the instance; a bind in between feeds a half-written instance, and the list can run before the setter's announcement) | `material setters` clause | `VICTORY_HEAP_SETTERS_WAIT=1` (this branch) |
| descriptor tables (which views the draw's slots point at) | title table fills + view frees | heap twin; take-style answers | tablefill / slotfree | MIRROR-1's task (in-sync blink cause there) | MIRROR-1 | MIRROR-1 |

### Observer: Larp's Follow (ported)
- Ported from Larp (gamingwithhomie/larp, GPL-3.0-or-later, a8d0dee, `crates/larp-gpu/src/heapfeed.rs`): `Stated` / `Run` / `Followed` 1017-1066, `outcome` 1107-1121, `SETTLED` 1127-1133, `Follow::new/add/stated/flipped` 1141-1272, the run loop of `compare` 1311-1330, constants 1000-1015. New file `victory-gpu/src/heapfeed/follow.rs`, header names each source. Interfaces adapted: no asker in our read sets (key = the heap's part); landed = our FINISHED >= the submission's number (`host.rs` passes STARTED + 1 at the call, the number taken on the same thread right after); announcement kind = our heapfeed kind; Larp's per-range warning lines are not taken (counts only, no logging under the feed's lock).
- What it answers: each range a list read whose title bytes differ from what the card holds (twin = model under `1check`) at the submission, followed to the next announcements over it: stated before its list landed (the card may still read the new bytes), after it landed (the draw ran with stale bytes), by flip 3, or NEVER (a write no hook announces: the twin stays stale). Same bytes = the title had finished and our feed heard it late; OTHER bytes = still being rewritten at the submission (half-updated).
- Positive control (ours): the first compared range of each submission with reads has one model byte changed before the compare and restored after; planted = found, else `CONTROL MISSED`. Without reads: counted 'without reads (NOT OBSERVED)'.
- Clause (heapfeed line, CHECK part): `control at submissions ... planted P found F; FOLLOWED (STRETCH-4, Larp's Follow, to flip 3): this window differing ranges followed A + not followed U (cap 4096), settled S = [outcomes] by part [...]; since the start followed T = settled + followed now (unaccounted 0), not followed`.
- Profile for MAX's observer arm (one launch; agents never launch): larpmem3 with `VICTORY_HEAPFEED=1check` (in place of 1: feed AND model, the model equals the twin) + `VICTORY_HEAP_HOOKS=check` (records the lists' heap reads; count only, nothing trusts them) + `VICTORY_HEAP_SETTERS_WAIT=count`. Answer lines: the heapfeed line's `AT SUBMISSIONS` + `FOLLOWED` + `material setters`. Then flip `VICTORY_HEAP_SETTERS_WAIT=1` live and take the 30-frame sheet on the player and the vehicle behind them.

### Fix: Larp's setters_done (ported)
- Ported from Larp (a8d0dee, `apps/larp/src/heap_events.rs`): `Setters` / `SETTERS` / `SETTING` 840-878, `Setting::new` / `Drop` 880-907, `setters_done` 909-922, the bind's end 1107-1110. New file `victory-gpu/src/material_setters.rs` (header names each source); `victory-hle/src/heap_hooks.rs` calls `setting(material)` in the three setters (was a count-only `Setting`) and `bind_done(material)` after the bind's full fence (was the oddity-6 count, still counted).
- Switch `VICTORY_HEAP_SETTERS_WAIT=0|count|1` (live, strict, default 0). `0`: as before (setters counted, nothing listed, the bind counts oddity 6 and returns). `count`: setters' materials listed, a bind that would wait counted, nothing waits. `1`: Larp's wait, only while the twin is fed (`VICTORY_HEAPFEED=1|1check`, Larp's `heapfeed::on()`).
- Contract: title-visible timing only (a title thread returns later from the bind); SILENT; restores the console's order (CP-A14). Not a default without the user's sign-off. Hang risk (EXT, Larp's own analysis 856-866): setters take only the pool's free-list lock and never call a bind, so a waiting bind cannot hold up what it waits for. Same title build (b99f876b table), so the analysis carries over (CODE: our three setter detours wrap the same functions).
- Clause (end of the heapfeed line): `material setters (STRETCH-4, Larp's setters_done, VICTORY_HEAP_SETTERS_WAIT=v): setters entered N; binds ended while a setter ran W = switch 0 a + another material's setter b + a setter of the bound material [waited c (ms, longest) + would wait (count) d + not waited, the twin not fed e] + unaccounted 0`. 'NOT EXERCISED' when no setter entered.

### What explains the stretch shape (supervisor: say it plainly)
- MEASURED (sheet t=150, this note): what changes frame to frame is (1) whole-screen exposure (about 10 of 30 frames black) and (2) the silhouette of the vehicle parked behind the player (spiked, changing each frame). The player's own body is intact in those frames.
- A vehicle's silhouette changing per frame while it stands still = its vertices placed by different bytes each frame: its bone palette or its per-draw constants, or the vertex shader's reads of them (CODE reasoning, the shape is GUESS until a run attributes it).
- Ranked suspects (all GUESS until the observer run): (a) per-draw constants stale or half-written on the card (rows 3-4: the observer and the setters fix here); (b) the GPU-written palette with two copies of one number (row 2: ONE_COPY + SIZE + TAIL); (c) TABLES_ALIGN=1's retranslated constant reads (cold translation was running at t=150). Against (c) alone: larpmem1 and larpmem2 stretched without TABLES_ALIGN. Against the tail-past route alone: 005802 'a written one 0.00'.
- The exposure swings are a separate symptom (TEX_EVENTS=1 fallbacks, MAX's suspect; larpmem3b ran TEX_EVENTS=count).

### Tests of the bones / constants part (MEASURED, tools\lock)
- `logs\stretch4-test3.log` (`cargo test -p victory-gpu --lib -- heapfeed material_setters stretch4 one_owner larp_pieces --test-threads=1`): `88 passed; 0 failed`. New: `stretch4_follow_a_stale_bone_read_is_settled_late_or_never`, `stretch4_follow_late_same_bytes_and_the_submission_control`, `stretch4_setters_a_bind_during_a_setter_of_its_material_waits_for_its_announcement`, `stretch4_setters_other_material_count_and_off_never_wait_and_add_up`; every earlier heapfeed / one_owner / larp_pieces test unchanged.
- `logs\stretch4-mustfail3.log` (`STRETCH4_MUSTFAIL=1`): `5 passed; 4 failed`, the four required: the Follow left out (stale bone read never settled), the setter wait off (the bind ended before the setter's announcement: half-written instance), and the two piece tests.
- `logs\stretch4-hlecheck.log`: `cargo check -p victory-hle` exit 0 (the hook edits compile).
- Branch `max/stretch4` 97fe54c52 queued on the train (01:4x). Target dir deleted.

## The ask split (restart 01:47: what the 593 asks are, told apart on the next run)
- Built (count only, answers unchanged): every ask no one live piece holds whole that starts inside a live piece is counted under ONE cause (first match, in this order), by how far past the piece it runs, and the first 8 of each window are said with their piece. Looked at whenever `larp_pieces_one_copy` is count|1 or `larp_pieces_tail=1` (the larpmem profiles have ONE_COPY=1); otherwise the clause says 'not looked at'.
  | cause (clause word) | the brief's candidate | how it is told (CODE, `core.rs` `ask_cause`) |
  |---|---|---|
  | union | two adjacent pieces, no gap | live pieces together hold every byte (`covered_by_union`) |
  | gap | two adjacent pieces with a gap | a live piece starts past this piece's end inside the ask, but the bytes between are held by none |
  | buffer | a piece made shorter than the title's buffer | the ask ends inside the title buffer's width at the making (`width` in `make_piece_old`, now kept on the piece as `Piece::width`; the piece holds the title object's own length `m.len` when it has one) |
  | rounded | the ask rounded up | the ask ends within the piece's end rounded up to 256, or is a multiple of 256 and runs under 256 bytes past |
  | larger | object larger than its piece | the ask starts at the piece's first byte and runs past it by 256 bytes or more |
  | other | (none of these) | a view from inside the piece running past it |
- Clause (end of the `larp pieces` line): `asks past a piece by cause (STRETCH-4 split, count only): asks starting inside a live piece and running past it N = union a + gap b + buffer c + rounded d + larger e + other f + unaccounted 0; past the piece's end by <=16 B, <=256 B, <=4 KiB, <=64 KiB, more (unaccounted 0); first [cause address+len in piece number+held (bytes used, buffer width), ...]`.
- Which run answers it: the next larpmem launch with `VICTORY_LARP_PIECES_SIZE=0` (launch switch; with 1 the rounded asks are no longer uncovered and drop out of N) and `VICTORY_LARP_PIECES_ONE_COPY=1` (or count). One window of the line after 60 s at the start spot answers it: N should be about 593 a frame, and the split says which cause holds them. Then SIZE=1 in the next launch shows how many of them Larp's sizing removes (uncovered asks down by about `rounded`).
- Test (must fail): `stretch4_ask_split_tells_the_causes_of_asks_past_a_piece_apart` (larp_pieces/tests.rs): one ask of each cause, each counted under its own cause, the buckets, the first-asks list with the piece's bytes and its buffer's width, unaccounted 0; with STRETCH4_MUSTFAIL=1 the split is not looked at and the test fails.
- Tests (MEASURED, tools\lock): `logs\stretch4-test5.log` larp_pieces + heapfeed + material_setters `74 passed; 0 failed` (the split test's first run, `logs\stretch4-test4.log`, failed only on my bucket arithmetic: 0x180 past is the <=4 KiB bucket; every cause counted right). Must-fail `logs\stretch4-mustfail4.log` (`STRETCH4_MUSTFAIL=1`): `5 passed; 5 failed`, the five required (split, follow, setters, size, tail). Branch `max/stretch4` 50ecbf9a7 queued (01:5x).
- OPEN (U_Lim, needs MAX's launch; asked of the assigner): the answer itself = one `asks past a piece by cause` window from larpmem3 with `VICTORY_LARP_PIECES_SIZE=0` + `VICTORY_LARP_PIECES_ONE_COPY=1`.

## Contract map (kit-checked, restart 02:00)
Kit GDKX 10.0.26100.9661 (`[kit-dir]`). graphify-kit asked first (command list execute / CPU writes / constant buffers; graphics memory overview), then the two source pages were read: the Series X|S graphics memory overview, Introduction (the unified CPU/GPU virtual address space for graphics memory: LD-A1's source), and the PC API page for `ID3D12Resource::Map`, persistent-map paragraph (the title finishes its CPU writes before the GPU executes the list: CP-A25's source). Both say what the rows in `W\docs\contracts\` say; no row changes. Own words only.

| rule (kind) | what the kit gives (own words) | STRETCH-4 mechanism | kept / broken / SILENT | test |
|---|---|---|---|---|
| LD-A1 (GUARANTEE; CP-A14 is its REF) | one address space, so one copy of graphics memory: a GPU store changes the title's bytes in place, unstored bytes keep the CPU's | TAIL=1: an ask past a piece reads the slot (the copy its shaders wrote), not a second copy at the number | KEPT for the piece's bytes (one copy per number, where STRETCH-3's old path broke it); BROKEN for bytes past the piece in the slot (0s or a recycled tile, not the title's), as in Larp | `stretch4_tail_past_the_piece_reads_the_shaders_bytes_not_stale_title_bytes` (must fail off) |
| LD-A1 | as above | SIZE=1: a piece holds its bytes rounded to 256; only `used` go up | KEPT for `used` (and a view rounded to 256 now reads the shaders' copy, not a second one); BROKEN for the up-to-255 rounding bytes past `used` (never sent: tile bytes), as in Larp | `stretch4_size_a_view_rounded_to_256_reads_the_shaders_bytes` (must fail off); `..._byte_movers_use_the_object_bytes...` |
| CP-A14 (REF -> LD-A1; duty: never write a title byte neither the title nor a shader stored) | (via LD-A1) | SIZE=1: copy-backs, re-sends, fills and premise hash on `used` | KEPT: nothing writes the rounding bytes into title memory (copy-back is `used` only) | `stretch4_size_byte_movers_use_the_object_bytes_and_off_is_as_before` |
| CP-A25 (LIMIT; ordering statement 1; layer duty: no bookkeeping of ours may lose a write the title made before its submit call) | the title finishes CPU writes before the GPU executes the list | setters wait (`VICTORY_HEAP_SETTERS_WAIT=1`): a setter can finish its stores before the title's submit while our announcement (the only feed of the twin) comes after; the bind waits for it, so the list cannot be submitted before | KEPT by 1 (closes a duty gap of the feed); with 0 the gap stays (as before). The wait itself is title-visible TIMING: no rule speaks to a title function's duration (SILENT) -> user sign-off before a default | `stretch4_setters_a_bind_during_a_setter_of_its_material_waits_for_its_announcement` (must fail off) |
| CP-A25 duty, LD-A1 | as above | Follow observer (`VICTORY_HEAPFEED=check|1check`) | OBSERVES breaks: 'stated after its list landed, same bytes' = a write the title made before the submit that we fed late (duty broken); 'NEVER stated' = a write no hook announces, the card copy stays stale (duty + one copy broken); 'OTHER bytes' = still being written at the submit (the title's own race under CP-A25, or half-updated). Count only | `stretch4_follow_a_stale_bone_read_is_settled_late_or_never` (must fail off), `stretch4_follow_late_same_bytes_and_the_submission_control` |
| CP-A2 (SILENT: when the GPU reads) | not given as a rule; reads happen at execution in the hardware description | Follow's "before its list landed" outcome | a late announcement before the list landed MAY still be read (SILENT), so it is reported apart, never counted as safe | as above |
| none (host only) | - | ask split | SILENT, count only: no answer, no title byte, no timing changes | `stretch4_ask_split_tells_the_causes_of_asks_past_a_piece_apart` (must fail off) |

Stricter than the contract (our design rule, stated): TAIL / SIZE accept Larp's LD-A1 break past the object's bytes on the user's word ("take Larp's code"); the contract would want title bytes there. Not a default without the run's 30-frame sheet.
