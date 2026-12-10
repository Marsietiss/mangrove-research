# STRETCH-PIECES-1: why characters stretch with Larp's pieces on, and the fix (Opus 5.5, 2026-12-07)

No game launched by this task.

## Answer first
- **Cause.** Under `VICTORY_LARP_PIECES=liveplus`, the compute graph's unordered-access alias (title `gbuf_uav_alias_slot_create_q`, R6) is made over its source buffer's +0x18, so it keeps the window-B address.
  - Its shaders write window B's card copy.
  - The source buffer's readers go through +0x38. +0x38 is the piece number now, so they read the piece.
  - Our making refuses the alias as a UAV and demotes the source's piece (`larp_pieces.rs:650-654` at f003819b8, `uav_over` at :1001).
  - A demoted piece is re-sent from title memory (`core.rs:633`, `take_with`). Title memory never holds what those shaders wrote while `VICTORY_UNIFIED_BACK=1` leaves the writes on the card.
  - So the readers get the bytes the CPU last wrote, not the card's results. That is two owners of one range.
  - Larp does not have this case. Its front end replaces R6 and makes the alias at the source's piece (`ref\larp-scout-20261207\apps\larp\src\pieces.rs:28-29, 329-344`; `crates\larp-gpu\src\pieces.rs:1114-1131` `alias_source`; its model doc, same file ~:30-32: "shaders may write (the compute graph's constants are written by programs)"). Ours keeps the title's R6 (`larp_title.rs:29-38`, "compared, NOT replaced").
- **Fix.** Live switch `VICTORY_LARP_PIECES_ALIAS=0|count|1` (`larp_pieces_alias`), default 0, which does exactly what it did before.
  - With `1`, a UAV creation that lies wholly inside one live piece and carries bind bit 0x08 (Larp's alias is bind 0x88) is made at that piece's number. This is Larp's `alias_source`.
  - The piece is marked the shaders' (F2 copy-back before any demotion), and it is not demoted.
  - A bind-0x80 readback object (STRETCH-BACK-1's 81) is never aliased.
  - Branch `max/stretch-pieces`, queued on the train (commit and queue lines on the board).
- **Also built: a count-only observer for LARP-MEM-1 sec. 2c's candidate** (old window copies beside pieces). It counts shader writes declared at window A/B over live pieces, the "two owners" clause. The run shows whether the two-owner writes are the alias's alone or also others, such as copies with a destination at B.
- **Launch line for MAX.** Add `VICTORY_LARP_PIECES_ALIAS=1` to `play-coolfox\profile-larpmem1.txt` (beside line 34, `VICTORY_LARP_PIECES=liveplus`). It must be on **at launch**: aliases are made a few times a run and live long, so turning it on live misses the ones already made.

## Status
| item | status | evidence / what is left |
|---|---|---|
| cause | done (cause CODE + MEASURED counts; the link "these writes are what the characters read" is GUESS until the run) | Chain and file:line above. MEASURED below: every stretch run has 2.8-4.2 UAV views a frame at window B exactly at a live object's start (O2) and UAV creations refused over pieces. The cause survives every resend mode, demote=all and Larp's whole memory model (run 225452), as only a writer the re-send cannot carry would. Other candidates ruled out below. |
| fix + must-fail test | done (code + module tests) | `crates/victory-gpu/src/larp_pieces.rs` (`LARP_PIECES_ALIAS`, `alias_over`, `alias_clause`, `window_written`, `give_back`, `not_rewritten_made`), `larp_pieces/core.rs` (`meets_live`), `shadow.rs` `gpu_writes` (the count call), `crates/victory-hle/src/larp_title.rs` (`after_create`: an alias gives nothing back). Tests and the must-fail result are below. |
| queue + launch line | done (queued, not run: agents never launch) | Branch queued on the train. Profile line and log lines below. |

## Cause detail
Labels: MEASURED (run log or eye), CODE (read in source), GUESS.

**The chain (CODE, file:line at f003819b8):**
1. `larp_title.rs:312` `after_create` calls `making_unasked(+0x18, bind & 0x80 != 0)`. A resource creation reaches `at_making` from `resource.rs:3550` with the UAV flag.
2. `larp_pieces.rs:650-654`: a UAV goes to `uav_over(number, len)` (demote the pieces under it) and is refused, so it gets no piece and +0x38 stays window B.
3. The alias's views are asked at window B. These are the O2 census asks at the "EXACT start" of a live object, the source. They are answered by the old path's window copy, and that copy is where the shaders write (`shadow.rs` `gpu_writes`, the non-slot path).
4. The source's readers ask at the number (`larp_pieces::answer`, `shadow.rs:13396`) and get the slot's copy. The demoted piece is re-sent from title memory (`core.rs:633`). Under UNIFIED_BACK=1 the shaders' writes in step 3 are left on the card and never reach title memory.

**MEASURED (victory.log, larp pieces line + census line, per frame averaged per window):**
| run | O2 buffer_uav at B EXACT over a live object | O3 at B EXACT | UAV creations refused over the windows (sum of per-frame rates over windows) | demoted by UAV (same) | eye |
|---|---|---|---|---|---|
| 215440 (pieces, STRETCH_BACK=0) | 3.9 | - | 0.28 | 0.28 | stretch |
| 220854 | 3.8 | - | 0.26 | 0.19 | stretch |
| 221603 (pieces + STRETCH_BACK=1) | 4.2 | - | 0.57 | 0.39 | stretch |
| 222628 (same, live resend/demote A/B) | 3.5 | 57 | 0.07 | 0.07 | stretch, also after asked-all and demote=all |
| 225452 (Larp's whole memory model, larpmem1) | 2.8 | 26.2 | 0.07 | 0.07 | "it still fucking stretched" (22:58) |

At ~35 frames a window, the sums are a few to ~20 alias creations a run. Each is long-lived and bound every frame (the ~3-4 B views a frame). The census counts book objects, not pieces, which is why the two-owner count was added.

**Why the re-send modes and demote=all could not help (CODE):** every re-send copies title memory, and the stale bytes are the ones title memory holds. Only making the writer and the readers name one copy fixes it, which is what Larp's R6 body does.

**Ruled out (earlier in this task):**
- (a) R3/R4 un-moved window-A addresses: MEASURED, no window-A asks at any census site.
- (b) Title CPU writes through numbers: MEASURED, mirror-guard faults 0 with about 60k armed.
- (c) Shader writes at numbers: MEASURED, declared writes into pieces 0 and F2 0. This is the other half of the same picture: the card's writes for these bytes arrive at B, not at the number.
- (d) Uncovered numbers: CODE, unwatched memory is copied whole by the old path.
- (e) Vertex-copy fills: MEASURED, fills 0.
- Heap twin, heapfeed, wcheap, declared copy-back and finals: MEASURED by run 225452, where the stretch stays with all of them in Larp's form.
- Stale CPU rewrites of undemoted pieces (the premise check finds 0.17 a frame in 225452): real, but caught and demoted. It cannot be what survives demote=all (GUESS-level weight; still open as a second, smaller source).

**LARP-MEM-1 sec. 2c candidate** (old +0x18 window copies still refreshed beside pieces): refreshing a window copy from title memory does not by itself change what a reader at a number sees. It matters only where something writes one copy and reads the other. The alias is that case for UAV writers. Copies or other writers with a destination at B over pieces would be another. The new count measures exactly this: "two owners: shader writes declared at window A/B over live pieces N/frame".

**Sources:**
- graphify-code: the src-current snapshot (10:37) has no nodes for larp_pieces, larp_title, shared_sites or readers_hook, so I read the files in the worktree at f003819b8.
- graphify-notes: STRETCH-BACK-1, PIECES-SHARE-1, LARP-PIECES-1, LARP-TRACE-1, LARP-STALL-1.
- The Larp donor at the file:line above.
- Exa: not needed (no driver or D3D question).

## Fix detail
- Switch: `VICTORY_LARP_PIECES_ALIAS` / live `larp_pieces_alias`, values `0` (default) | `count` | `1`, strict, read at each UAV creation, only with LARP_PIECES=live|liveplus. `0` does not look into the book and counts nothing. It is byte-identical in behaviour; the only line change is the new clause, which says "OFF".
- `count`: the old behaviour, plus counts of would-be aliases, UAVs over no single piece, and UAVs without bind 0x08.
- `1`: the alias route (above). Admission identity: candidates = made + **aliased onto a live piece** + refused, unaccounted 0.
- The two-owner count runs in every live variant: one load without pieces; with pieces, one book look per shader write declared outside a slot.
- **Title-visible / contract:** with `1`, an alias object's +0x38 holds a number instead of the window-B address. This is the same class of title-visible change as every piece's +0x38: the CP-A14 / LD-A1 exceptions of LARP-PIECES-1 sec. 3, under a switch only. It restores CP-A14's "one copy of graphics memory" for the alias and its source, which today's split breaks. The default does not change, so no sign-off is needed to merge; making it a default needs the user's sign-off.
- Larp counterpart: R6 replaced, `alias_source` (file:line above). Larp gives a past-the-end alias the piece's address anyway (counted). Ours refuses it as before (counted "over no single live piece"), to be conservative.

**Tests** (tools\lock, `cargo test -p victory-gpu --lib larp_pieces -- --test-threads=1`):
- 34 passed / 0 failed before the two-owner counter: the existing 31 plus `stretch_pieces_alias_is_made_at_the_source_piece`, `stretch_pieces_alias_off_keeps_the_old_refusal` and `stretch_pieces_alias_count_counts_only`.
- The final run with `stretch_pieces_window_writes_over_pieces_are_counted`: see the WORKBOARD line (result quoted there).
- Must-fail, PROVEN (lock 23:02-23:05): `STRETCH_PIECES_MUSTFAIL=1` runs the alias test with the switch at 0 (f003819b8's behaviour). Result: `stretch_pieces_alias_is_made_at_the_source_piece ... FAILED`, tests.rs:431, left 30064902272 (0x7_0002_0080, window B) against right 55834706048 (0xD_0002_0080, the number). On f003819b8 itself the test does not compile (no switch).
- victory-hle `larp_title` tests: 4 passed / 0 failed.

## MAX 23:04: "why is it not 3 ms like in Larp", and is the stretch the two-owner refresh?
- **MEASURED (run 225452, census line, per frame):** of ~117,000 asks, only ~370 land in windows A/B over live objects. They are: O2 5.8 (at B EXACT), O3 55.6 (at B EXACT, 227 MB named), O17r copy_mapped sources at A over live objects 166.8, and O19r stale scan at B 49.3.
  - Everything else is "outside" the windows: buffer_srv 23.5k, buffer_copy/cull_view 65.4k, copy_mapped 20.1k, root_srv_table 4.9k. "Outside" includes every piece number.
  - So the 36k refresh steps and the write-watch asks are **not** the old +0x18 window copies of piece bytes. Removing that path (PIECES-ONE-OWNER-1) can remove at most these ~370 asks a frame, not Larp's 3 ms.
  - Where the remaining preparing goes is outside this task: memory outside the pager windows (heap and others, the "outside" asks above).
- **The stretch is not the refresh of those copies either** (CODE): refreshing a window copy from title memory does not change what a reader at a number reads. It is the one two-owner case where a WRITER sits on the window copy, the R6 alias. So my change stays the alias route.
  - Two-owner writers other than the alias (if any) show up in the new count clause.
  - Files touched: `larp_pieces.rs` (+ tests and `core.rs` `meets_live`), `larp_title.rs` (an alias gives nothing back: needed), and one count call in `shadow.rs` `Shadow::gpu_writes` (3 lines after the slot branch). PIECES-ONE-OWNER-1 should rebase over that line, or drop it if it conflicts; the count is diagnostic.
- **The log lines for both questions in one launch:**
  - Stretch: the alias clause above, plus census O2 `EXACT start` falling to ~0.
  - ms: the preparing split line (prep_split: ask / copies / steps) and the census line's window columns (A/B over live objects). This switch moves ≤ ~370 asks a frame, so expect no visible ms change from it alone.

## The run MAX does
- Profile: add `VICTORY_LARP_PIECES_ALIAS=1` to `play-coolfox\profile-larpmem1.txt`, at launch. The rest is unchanged (Larp's whole memory model, STRETCH_BACK=1).
- Engaged, in the `larp pieces (LARP-PIECES-1 G2-5, ...)` line (target victory_gpu::host, once a window), clause `unordered-access creations over piece bytes (larp_pieces_alias=1): ... since the start aliased N`:
  - **N > 0** = engaged.
  - The positive control is the since-start total of UAV creations seen. While it is 0 the clause says `NOT EXERCISED` and a zero aliased proves nothing.
  - If it shows `without bind 0x08` > 0 and aliased 0, the title's alias uses another bind (GUESS 0x08 wrong): set `count` and report.
- Independent observers in the same run:
  - Census O2 `B: ... EXACT start` falls from 2.8-4.2 to ~0.
  - The `two owners: shader writes declared at window A/B over live pieces` clause falls with it. If it stays high, there are other two-owner writers (LARP-MEM-1 2c), and that is the next fix.
  - `demoted ... by unordered access` stays at 0.
- Picture: the user's eye plus the 30-frame sheet and A-B-A blink map of characters (start scene; the player in a fall).
- Not checked here: any game run; whether other kinds of two-owner writes exist (the count answers it); the R6 bind value in this build (GUESS 0x08 from Larp's 0x88).
