# PIECES-SEND-LARP-1: Larp's send on make / fill for the larp pieces (Opus 5.5, acct 2, 2026-12-08 01:15-; no game launched)

Branch `max/pieces-send` (worktree `W\build-pieces-send`, from integration 12ea2cdd4; deleted at hand-back). Commit 5cbf9e087. Labels: MEASURED (log line named), CODE (file:line at the commit), EXT (Larp source), GUESS.
Sources: graphify-code asked first (the `larp_pieces` module is not in the code snapshot, as LARP-STALL-1 / ONE-OWNER-PIECES-1 found; files read by hand). graphify-notes: not needed past the brief's notes (ASK-KERNEL-1, LARP-SEND-1, LARP-STALL-1, LARP-MEM-1, ONE-OWNER-PIECES-1, STRETCH-4 read). Kit: not opened (host bookkeeping of our own upload copies; the title-visible rule touched is CP-A25 below, from the contracts). Exa: not used (Larp source is on disk).
Donor: Larp `W\ref\larp-scout-20261207` @ a8d0dee, `crates/larp-gpu/src/pieces.rs` (and `streamed.rs:187` `filled`, `apps/larp/src/hooks.rs` the three vertex-copy fill detours).

## Answer first
- **Built**: `VICTORY_LARP_PIECES_RESEND=larp` (live `larp_pieces_resend`, strict; default `asked` = today's path unchanged; only with `VICTORY_LARP_PIECES=live|liveplus`). Under it a piece's bytes go up **only** at its making and at each fill of its vertex copy, read on the event's thread (Larp's `make` -> `go_up`, `filled` -> `go_up`); **no demoted piece is ever sent again, the submission's lists are not asked what they read, and no piece asks the write watch** (the `Watched` signal is never built under `larp`; the lean send is not entered).
- **Already existing Larp-like mode?** Partly: `VICTORY_LARP_PIECES_DEMOTE=0` ("count only, Larp's behaviour") stops demotion, so nothing enters the resend set and the tracked resend asks nothing. It was not used in larpmem3 (profile-larpmem1/3: DEMOTE default 1, RESEND=tracked) because LARP-MEM-1 chose `tracked` as "the closest to Larp's 'never refreshed' that keeps a demoted piece correct" (LARP-MEM-1 sec. 1). It also reads every up at the send (not at the event) and drops a fill of a demoted piece. `larp` is the send path itself, independent of DEMOTE.
- **Must-fail (title rewrites piece bytes with no make / fill event)**: under Larp's model the card keeps the older bytes until the next making or fill of that piece. Larp relies on the three vertex-copy fill functions (`gbuf_vertex_copy_fill_q`, `_from_editor_q`, `_b_q`) for every rewrite; **ours has the same three hooks** (`victory_hle::finals_hook.rs:208` -> `larp_pieces::filled`). An unannounced rewrite (premise check CHANGED) has no event in either: LARP-SEND-1 MEASURED (run 20261207-193454) all 649 demotions were by the premise check and **fills 0.00 a frame**. So under `larp` those pieces stay at the making's bytes on the card; that is Larp's behaviour and the open correctness question for MAX's eye (U_Lim: why our fill hook counted 0 in that run, not placed or no fills in the window; the pieces line's `fills` and the new `ups of events (... fills ...)` answer it).

## Switch table
| switch | kind | values | default | what |
|---|---|---|---|---|
| `VICTORY_LARP_PIECES_RESEND` / `larp_pieces_resend` | live, strict | asked, asked-all, every, compare, tracked, **larp** | asked | `larp` = this task |

Profile line for the next larpmem run (replaces `VICTORY_LARP_PIECES_RESEND=tracked`): `VICTORY_LARP_PIECES_RESEND=larp`. Live, so an ABAB in one launch is `larp_pieces_resend` tracked <-> larp.

## Ported functions (each has a header comment naming Larp + donor path + line)
| ours | Larp a8d0dee `crates/larp-gpu/src/pieces.rs` | interface adapted |
|---|---|---|
| `larp_pieces/events.rs` `go_up_with` / `go_up` | `go_up` :793 | Larp reads into upload memory cut on the event thread; ours into a staging copy (upload memory and lists belong to the send under the submission lock), copied into upload memory at the send |
| `events.rs` `wait_for_room` | `wait_for_room` :831 (`MOST` :142 = 256 MiB, 1 s wait) | same bound, counted waits / timeouts |
| `events.rs` `take` | `take` :857 | returns staged bytes by piece id; the send matches them to its orders' ups |
| `larp_pieces.rs` `make_piece_old` (the `go_up(.., 0)` after `Core::make`) | `make` :668, its `go_up(address, id, system, len, 0)` :754 | bytes of `len` (Larp: `len`, not the 256-rounded `plen`; STRETCH-4 ports the rounding) |
| `larp_pieces.rs` `filled` (the `go_up` per part) + `Core::fill_parts` | `filled` :883 (parts `from..to` of each piece, offset `at`) | pieces by number, not by system address |
| `larp_pieces/core.rs` `take_with` events-only branch | no resend in Larp (no `Demote`, no resend set) | the resend loop is not entered; every demoted piece waiting is counted "kept by reason (larp: events only)"; an event up of a `Demote::Yes` piece goes (Larp has no demotion), a landing one still waits |
| `larp_pieces/card.rs` `send_events` | `take` + the copies handed to `Host::pieces_send` | parts written at number + offset; an up with no staged event (our own write, `Core::ours_wrote`; a making before the switch was set) is read at the send (counted); a STRETCH-3 cut part (`larp_pieces_one_copy=1`) is read at its own numbers and the staged whole bytes are dropped (counted), so a making never writes over a shader's store |

Kept (observers, not Larp's, not the write watch): the premise check (8 pieces a send), the fill-hash positive control, the undeclared-store probe (every 16th send under `larp`, as under `compare|tracked`). The book's hash is taken of a whole last part at the send (feeds the premise check).

## Admission clause (in the `larp pieces` line, after STRETCH-3's clause)
`send by event (PIECES-SEND-LARP-1, larp_pieces_resend=larp: Larp a8d0dee pieces.rs make 668 / go_up 793 / filled 883): ups of events E (made M, fills F, of demoted pieces D), staged at the event S (x MB, waiting now y MB), read at the send A, staged dropped X, waits for room W (timed out T), unreadable U; demoted waiting at sends N = re-sent 0.00 + not asked 0.00 + kept by reason (larp: events only, never re-sent) N + skipped (landing / gone) 0.00 + unaccounted 0; write-watch questions of the send 0.00`
- **Engaged** = `larp_pieces_resend=larp` in the clause, `re-sent 0.00`, `kept by reason ... N` = `demoted waiting N`, `unaccounted 0`, `staged at the event S > 0` with `made M > 0`, and `write-watch questions of the send 0.00`. Positive control for the watch counter: the same line under `tracked` shows questions > 0 (it counts every `Watched::arm` / `unchanged`). The old `write watch (tracked): left out unread` reads 0.0 under `larp`.

## Tests (tools\lock, `cargo test -p victory-gpu --lib larp -- --test-threads=1`)
Commit **5cbf9e087** on `max/pieces-send`. `cargo test -p victory-gpu --lib larp -- --test-threads=1`: **77 passed, 0 failed** (`W\logs\pieces-send-test2.log`). Must-fail `PIECES_SEND_MUSTFAIL=1` (asserts Larp's model delivers a rewrite with no event): **FAILED at tests.rs:1684, exit 101**, as required (`W\logs\pieces-send-mustfail.log`).
New tests: `pieces_send_larp_sends_on_make_and_fill_only` (making's bytes as at the making; demoted piece not re-sent though asked; kept-by-reason accounting, unaccounted 0; a fill's part at its offset; a fill of a demoted piece goes up), `pieces_send_larp_rewrite_without_event_stays_stale` (positive control: `asked` delivers the rewrite; `larp` keeps the making's bytes), `pieces_send_larp_plan_parts` (order of parts, read at send, STRETCH-3 cut parts, dropped staged bytes, hash only of a whole last part), `pieces_send_default_is_todays_resend` (default `asked` unchanged).
Not exercised by a test: the card side (`card::send_events`, D3D12) and the real write-watch counter (`Watched`, needs the runtime); the line's `write-watch questions of the send` under `tracked` is its positive control in a run.

## Expected (GUESS)
- Removes the tracked resend's 3,296 write-watch checks a frame (ASK-KERNEL-1, larpmem3) and its 52 byte checks, the asked-ranges walk (12k ranges, 0.42 ms in run 225452), and every demoted-piece re-read. GUESS 1-4 ms/frame off the submitting thread's pre-prep ('others' at PREP_SPLIT_WHOLE=0); the kernel share was never split (ASK-KERNEL-1 U_Lim), so the low end may be under 1 ms.
- Adds a staging copy per making / fill on the event thread (Larp's cost, there too): makings MEASURED ~0.36 ms/frame of up bytes in recent lines; GUESS +0.1-0.3 ms spread over making threads.
- Correctness risk (GUESS, to be judged by a 30-frame sheet): pieces the title rewrites with no event keep stale bytes on the card (the premise check counts them: `CHANGED unannounced`). If the sheet shows it, the route is the event we lack, not a resend.

## Merge with STRETCH-4 (max/stretch4; MAX merges both)
- Counters: mine are 103..=115 (COUNTERS 116); 92..=102 are STRETCH-4's, left free here.
- `Piece::used` (STRETCH-4, Larp `Piece::used`): `core.rs` `used_of` is the one line to change to `p.used` at merge (Larp `filled` pieces.rs:902 clips a fill to `p.system + p.used`), else a fill sends the 256-rounded bytes of the next object.
- With `VICTORY_LARP_PIECES_SIZE=1` the orders' up length is the rounded `len` while the making's staged bytes are the object's `len` (Larp's `go_up(.., len, 0)` too): `events::plan` then hashes no whole part (the book keeps no hash for it, so the premise check leaves it) and an up with no staged event is read at the rounded length. STRETCH-4 owns the length rule ("use p.used for any up"); if it changes the up's length to `used`, plan's whole-part hash comes back by itself.
