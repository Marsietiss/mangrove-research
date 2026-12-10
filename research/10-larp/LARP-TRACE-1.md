# LARP-TRACE-1: one refused streamed buffer, end to end (Opus 5.5, 2026-12-07 ~19:0x)

Feature LARP-PIECES-1, switch `VICTORY_LARP_PIECES=liveplus` (launch; default off). Branch `max/larp-pieces`, worktree `W\build-larp-pieces`.
Sources used: graphify-code (shadow find / existing / Shadow::gpu, the window and pieces nodes), graphify-notes (pager / windows / +0x18 notes: LARP-PIECES-1.md line 68), the run logs of 182345, 183101, 183924 and 184357, and Larp a8d0dee (`ref\larp-scout-20261207`). Kit (GDKX): not opened. The question is which of the title's two pager windows a field holds, which is the title's own layout (Larp's table plus our measured census), not a console allocator guarantee. Exa: not used, because no D3D12 placement question came up.

## 1. The established mismatch (CODE + MEASURED)

**A buffer object's +0x18 is the WINDOW-A (CPU) address of its bytes. The admission predicate measured it against WINDOW B.**

- CODE: `make_piece` (c16817a36..eb1b6f03e) computed `off = address - WINDOW_B; off >= size -> Refuse::Outside`, and `making_unasked` passed it +0x18 (`larp_title.rs:after_create`). The numbers themselves are defined from window A (`number_of`: `R + (system - A)`, larp_pieces.rs:146), and the range is opened "over window A". So admission and numbering used two different address spaces.
- MEASURED (notes\current\LARP-PIECES-1.md:68, run 20261207-133533): "+0x38 is +0x18 moved from window A (the CPU's) to window B (the GPU's)"; windows A 0x1_0000_0000, B 0x7_0000_0000, 0x6_0000_0000 bytes each. That is also the title's own move, as coded in `finals::Windows::bound` (finals.rs:376).
- MEASURED, run 20261207-183924 (exe 4b698d92d, c16817a36): every creation's +0x18 that the census book took lies in A ∪ B under the live windows (alive placed 41.5-42.6k, 507-564 MB). Every one of the 51-88 L+ candidates a frame (99.9% with no resource object, so the address is +0x18) was refused "outside window A". With A = 0x1_0000_0000 and B = 0x7_0000_0000, a window-A +0x18 minus B wraps, so `off >= size`. That is exactly 100% refused.
- **eb1b6f03e's A->B move was NEVER EXERCISED.** MEASURED, run 20261207-184357 (exe db57c90b9): 3 pieces lines in all, 0.01-0.49 creations a frame, census alive 0 objects. The run ended at boot with `XMemVirtualAlloc refused size=3433103360 kind=0x42000 flags=0x23 (os error 8)` and then an int3 at title+0x5eb1fcc. So "all still refused outside" in that run was a handful of boot-time buffers, none of them over the windows. It is no evidence about the move, either way. (That boot crash is a separate U_Lim, and it is not attributed to pieces: its cause is unknown, and an out-of-memory refusal of a 3.4 GB XMem reservation could also come from the 24 GiB R reservation. Watch for it in the next launch.)
- The window-B global is NOT constant across runs (B 0x7_0000_0000 in 182345, 183101 and 183924; 0xa5ce00000 in 184357, MEASURED from the census lines). Whether it changes within a run after the range opened is not measured yet; the trace prints "B at open" beside "B stored now". The fix no longer depends on it for +0x18.

## 2. Trace table (field, address space, who sets it, Larp's counterpart)

Values: run 183924 / 133533 windows (MEASURED). Per-buffer values come from the trace lines `larp trace creation over the windows #0..3` and `larp trace refused creation outside the windows #0..3` (target victory_gpu::host, which the arm's VICTORY_LOG keeps) once the conductor runs the arm in sec. 5. Until then the per-buffer column is OPEN.

| field | address space | value (run) | set by (file:line) | Larp a8d0dee counterpart |
|---|---|---|---|---|
| title allocation | title's allocator `xmem_alloc_gpu_memory(gpu_kind = mem_flags>>3&3, cpu_kind = mem_flags&3, size, 16)`, or memory the caller gives in `init+0x10` (a placed buffer, a pager chunk) | per buffer: trace | the title's `gbuf_create_resource` (title+0x6DC20), detoured at pieces_hook.rs:89; we never allocate | `apps/larp/src/pieces.rs:171-186` `create_buffer` does it itself (alloc_gpu_memory = title+0x2474690, `crates/larp-game/src/hooks.rs:1343`) |
| init pointer, init+0x10 | init: caller's record (title heap/stack). init+0x10: memory given, window A for streamed chunks | trace | read before the call at pieces_hook.rs (LARP-TRACE-1 block) | pieces.rs:171 `init == 0 \|\| init+0x10 == 0` -> allocate, else take init+0x10 |
| +0x10 mem_flags, +0xE bind, +0x8 count, +0xC stride | object header (not addresses) | trace | title, before the call (Larp reads them first) | pieces.rs:155-157, 172, 207 |
| **+0x18 memory (the raw memory field)** | **window A** (CPU view of the section pages), `[A, A+size)` = `[0x1_0000_0000, 0x7_0000_0000)` | 133533 MEASURED A; per buffer: trace | title's `gbuf_create_resource`; read by `buffer_range` finals_hook.rs:115 and `after_create` larp_title.rs:300 | pieces.rs:221 `put(+0x18, system)`: the system copy. In Larp A == B == the arena (`apps/larp/src/hooks.rs:723-757` `pager_init` publishes ONE reservation as both windows), so +0x18 needs no window choice there |
| CPU virtual address | = +0x18. The title runs in-process: its CPU VA is a host process VA, a view of a title-memory section (`inplace::title_memory_view` inplace.rs:472) | = +0x18 | XMem views (victory-hle xmem) | same |
| **guest GPU VA (+0x38)** | **window B**, `B + (+0x18 - A)` | 133533 MEASURED; per buffer: trace "the title's" +0x38 | the title's `gbuf_create_resource` (A -> B move, as `Windows::bound` finals.rs:376); rewritten to the number at larp_title.rs:317-321 | pieces.rs:222 `put(+0x38, gpu)` with gpu = the piece (`larp-gpu pieces.rs:668 make`) |
| +0x20 resource object | host pointer (D3D12 resource object of the title's device, method +0x428) or 0 | 183101 / 183924: 0 for 99.9% (no resource asked) | title via device +0x428 -> our `resource.rs create_at_address` -> `at_making` | pieces.rs:197-220 |
| host GPU VA | D3D12 GPU VA of the copy that holds the window-B address: `Shadow::gpu(at) = gpu + (at - start)` shadow.rs:6998; never made by the trace (`shadow::existing` shadow.rs:13226) | trace "host:" | `shadow::lookup` (every GPU-side ask; census O1-O17 asks are window-B EXACT starts, MEASURED 183924) | the piece's card buffer address (`sparse.rs` tiles) |
| backing identity + offset | (section handle, offset) of the 64 KiB page; the same page is shown at A + off AND B + off (`pages_twice`), and with L+ at R + off (`mirror_view`) | trace "backing" (`inplace::backing_of` inplace.rs:646) | `title_memory_view` inplace.rs:472-516 | the arena's committed pages (`larp-gpu pager.rs:280-284`) |
| expected piece window | number = R + off, R = 0x1f_0000_0000 (+0x6_0000_0000) in 183101 / 183924 / 184357; slot k = off / 1 GiB; card VA = slot buffer GPU VA + (number - (R + k GiB)) (card.rs:160-161) | trace "expected piece" | `range::open` at the first creation with windows known (larp_pieces.rs:213) | `larp-gpu pieces.rs:668 make`: first-fit in the reserved pieces range (`hooks.rs:740-747`) |
| **exact rejection predicate (before)** | `+0x18 - B_stored >= size` -> `Refuse::Outside` (c16817a36); eb1b6f03e first moved A -> B with B_stored | 183924: 100% of 51-88 a frame REFUSED | `make_piece`, removed now; kept as `old_predicates` larp_pieces.rs:435 (the trace prints both verdicts) | `pager::in_arena(system, len)` (`larp-gpu pager.rs:153`): ONE window, so no mismatch is possible |
| predicate (now) | `window_offset(at, A, B_now, size)`: the offset in A or in the window B of now, else Outside | test with the 183924 windows | larp_pieces.rs:106-123, used by `make_piece_on` larp_pieces.rs:621 | as above |

## 3. The fix (S4) and what was reverted (S3)

- `window_offset` / `offset_of`: admission takes the offset in whichever window the address lies in. For +0x18 (A) this needs no B at all. For a resource asked at a window-B address, B is the title's global as read at this creation.
- `Made` carries `off`. `after_create`'s +0x38 check compares window offsets (`offset_of(+0x38) == made.off`), not `window_b_of(+0x38) == from`. The bind & 4 raw-record check works the same way.
- Reverted: eb1b6f03e's A->B move (`making_unasked`) and `window_b_of`. They were never exercised (sec. 1) and are no longer needed: the number comes straight from the window-A offset, as `number_of` defines it.
- Kept from the uncommitted diff: the log target `victory_gpu::host`, and WINDOW_B read from the title's global at every creation. This is not a conversion. It reads the title's authority instead of a copy taken once. It now affects only B-addressed asks and the +0x38 check. The trace prints B at open beside B now, which settles whether it ever moves within a run.
- Trace (one-shot, `live` variants only): `larp trace: range opened ...` once. `larp trace creation over the windows #0..3` and `larp trace refused creation outside the windows #0..3` carry every S1 field, the three predicates' verdicts (c16817a36, eb1b6f03e, now) and the decision. The host part gives the copy at B, the host GPU VA, the offset, the backing section/offset with every view, and the piece's slot copy VA. `larp trace answer #0..3` is the GPU side reading through a number.
- Must-fail test `larp_trace_window_a_memory_gets_its_piece_and_plus38_names_it` (tests.rs): windows of run 183924, +0x18 in window A. With the c16817a36 predicate restored it FAILS (see sec. 4). It also checks that B moving (0xa5ce00000, run 184357) changes neither the admission nor the number.

## 4. Tests (all through tools\lock)

- Must-fail: with `make_piece` patched back to the c16817a36 predicate, `cargo test -p victory-gpu --lib larp_trace` gives exit 101 and FAILED at tests.rs:497 ("the logged +0x18 (window A) gets a piece"). The patch was then removed.
- With the fix: `cargo test -p victory-gpu --lib larp_pieces -- --test-threads=1` gives 19 passed, 0 failed (18 old + the new one). One old case changed: `at_making(0x3_0000_0000)` was asserted "not window B", but that address lies in window A and is admitted now by design. The case now uses 0x8000_0000, which is outside both windows.
- `cargo check -p victory-hle`: exit 0, with no new warnings in larp_title.rs or pieces_hook.rs.

## 5. S5: the activation check (for the conductor; agents may not launch)

The harness refused `supervisor.py diag` and the arm read for this role: "[GAME] agents never launch the game or a measured run. Hand back the switch and the arm; the conductor runs it." `merge_train.py add` also says "MAX runs it". So the branch is queued (a33958e9a), and nothing is built or launched by this task.

Steps for the conductor, in order:
1. `python -I tools\merge_train.py run --no-check`, with no game up.
2. `python -I notes\current\LARP-TRACE-1-make-arm.py <W> <exe name> <commit> <sha256>`. This writes `tools-ab\exp-arm-larptrace1.json`: exp-arm-larplive3 with the new exe, one 30 s phase, warmup 0, `purpose: diagnostic`, no pix profile, and `required_activation` = only larp_piece_made (`live now ([0-9]+) pieces`, min 1) and larp_piece_used (`asks answered ([0-9]+)`, min 1), each with a 30 s deadline.
3. `supervisor.py diag VICTORY_LARP_PIECES=liveplus --task LARP-TRACE-1 ...`.
4. `supervisor.py bench plan tools-ab\exp-arm-larptrace1.json --reference none --metric count --kind check ...`.
5. `ab.py ... --hold-wait 20` in the background.

Lines that answer it (all target victory_gpu::host):
- `larp trace: range opened` (windows at open);
- `larp trace creation over the windows #0` (S1, one buffer, every field, the old verdicts REFUSES / ADMITS beside the new);
- `larp trace refused creation outside the windows #0..3`;
- `larp trace answer #0` (consumption, with the host GPU VA);
- the pieces line: made > 0, +0x38 rewritten > 0, NOT rewritten 0, asks answered >= 1, uncovered numbers accounted.

End the run once those are in. Watch for 184357's boot crash (XMemVirtualAlloc refused 3.4 GB). If it repeats, that is the next thing to trace, not pieces.

Expected (GUESS, to be checked by the run): creation #0's +0x18 is in window A, and the c16817a36 verdict reads REFUSES while LARP-TRACE-1's reads ADMITS. After that, either made > 0, or a refusal by another named reason (NoCard / TooBig / Straddles) that the line counts.

After the run: put the logged +0x18 and windows into the test `larp_trace_window_a_memory_gets_its_piece_and_plus38_names_it` in place of 0x1_2345_6780 / the 183924 windows (its doc says "as the trace logged it"), then fill in the per-buffer column of sec. 2.

## 6. Scope

| id | status | evidence / blocker |
|---|---|---|
| S1 | blocked (I_Lim) | The address space of every field is established from code and the measured logs (sec. 1-2). The per-buffer runtime values need one launch of a33958e9a's trace, and agents may not launch (harness [GAME] rule). The conductor runs sec. 5. |
| S2 | done | Larp publishes ONE arena as both windows (`apps/larp/src/hooks.rs:723-757`). Its `create_buffer` sets +0x18 = system and +0x38 = piece (`pieces.rs:150-222`), and `make` admits by `pager::in_arena` (`larp-gpu pager.rs:153`). With one window, Larp cannot have the A/B mismatch. Ours keeps the title's two windows, so admission must name the window. |
| S3 | done | eb1b6f03e's A->B move and `window_b_of` are reverted (never exercised). Kept: the log target, and WINDOW_B read from the title's global at each creation (a read of the authority, not a conversion; the trace shows B at open beside B now). |
| S4 | done | a33958e9a: admission by window offset. The must-fail test fails with the c16817a36 predicate and passes with the fix; module tests 19/19; victory-hle check clean. |
| S5 | blocked (I_Lim) | Needs one activation check of at most 30 s (sec. 5). Agents may not launch; the branch is queued on the train, and MAX builds and runs it. |
| S6 | done | No benchmark launched. The only proposed launch is the at-most-30 s diagnostic activation check. |

Recommendation to the assigner (not an exclusion): S1's per-buffer values and S5 come from the same single launch. Close both from its log.
