# PEEP-REVIEW-1: max/thin-peephole 19fdc23a4 vs base 4d97b1b0d (crates/victory-gpu/src/list/thin.rs, +993/-91)

Reviewer: independent (did not write it). Labels: READ IN CODE / KIT / EXA / GUESS. No code changed, nothing built or run.

Sources used:
- Code graph: explain of host.rs record_plane_pass (shows it is only called from pass_plane); the MCP neighbor call for translate() was ambiguous (9 nodes), so the rest was done with git show of the branch files (thin.rs, list.rs, draw.rs, host.rs, host/place.rs, shadow.rs, ab.rs, modmenu.rs).
- Kit graph: the query returned only the D3D12 method pages (RSSetViewports, RSSetScissorRects, ResourceBarrier, enhanced barriers). No page states a rule on redundant state calls or empty barrier calls, so KIT is SILENT for these.
- Exa (search words only): D3D12 non-PSO state (viewports, scissors, blend factor, stencil ref, topology, root arguments, heaps) persists across draws and a direct list inherits none of it; root arguments are versioned per draw; a barrier call acts as one call per element in order, so a zero-element call does nothing (EXA).
- docs/contracts GX, CP, LD; PR #4885 diff (data only).

## VERDICT: FIX FIRST

- Rules A (equal state call), B (dead write), C-empty-barrier: no hole found. RUN OK for those once the run is fixed (P0-1).
- The planned run is VOID as written (P0-1).
- COPIES join (VICTORY_THIN_PEEPHOLE_COPIES=1): DO NOT RUN until P1-1 and P1-2 are fixed. It is off in every planned phase, so it does not block the A/B/C run.

## Q1 Off = same path?

READ IN CODE: with VICTORY_THIN_PEEPHOLE unset, translate takes the old loop. The only change is the per-call match moved into emit_one (same arms; run_plain true gives false; CLOSE gives closed). The `skip && op != CLOSE && op != RESET` gate, UPLOAD/EXTERNAL handling and the `calls` count are untouched. Extra cost: one OnceLock read per translate call and one extra function call per command. Same behaviour, not byte-identical machine code. line() prints the new line only when on. No test runs translate off against the old loop beyond the two existing ones.

## Q2 Rule by rule (what could sit between the two commands)

A. Equal topology / viewports / scissors / blend factor / stencil ref / depth bounds / sample mask dropped when equal to the last one in the same chunk.
- Host list state is written only by State::set_* (draw.rs 1856-1900, 1623) and by passes of ours. Grep of RSSet*/OMSet*/IASet*: the other writers are own lists, tests, or pass_plane, which runs only at list close (host.rs 12310 comment). EXTERNAL, RESET and CLOSE call forget. List cut: State::replay sets all of them again from State, which equals the dropped call. READ IN CODE. Could not break.
- Sample mask: a graphics bind clears it (draw.rs 1675), compute keeps it; the peephole clears on every SET_PIPELINE (stricter). GX-A27 kept. bind_pipeline has no other caller than set_pipeline (and tests).
- Windows are per chunk (per translate call): nothing is remembered across chunks (stricter, safe).

B. Dead roots / vertex / index / heaps writes, held until the next non-state call.
- Every reader of those fields (draw, dispatch, indirect, clears, copies, pipeline bind, barrier, EXTERNAL, RESET, CLOSE, TARGETS) goes through the "anything else" branch, which flushes held calls first, in order.
- Table/view over older table/view/constants of the same slot and pipe: set() replaces the whole root (draw.rs 1717-1735), correct.
- Constants over constants only if the range is covered and no table/view of the slot lies between: set_constants resets on a non-Constants root and the length grows to the max end, so dropping a covered older call leaves the same bytes and length.
- Vertex range covered: set_vertex_buffers and clear_vertex_buffers both overwrite the range. Heaps: set_heaps clears both.
- Word decoding checked against emit_one (slot = low 32 bits, offset = high 32 bits, count = w[1]; single constant offset = w[2]). Could not break.
- ExecuteIndirect, bundles, predication, queries: ExecuteIndirect and ResolveQueries are Plain ops, so they flush. No predication or bundle op exists in list.rs (BeginQuery is a stub). GX-A28 is UNKNOWN in the contract map.
- Abandoned recording (left()): held calls and a pending copy are discarded when skip turns on at call 64k, where the baseline would have run them just before. The list is being let go of; harmless (P2-4).

C1. Empty BARRIER / BARRIER_GROUPS (first word == 0): barrier with count 0 makes no host call and no synced(); barrier_groups needs count > 0 (list.rs 854, 2601). Dropping is equal. The test is on the full word, so a word with only high bits set is kept. READ IN CODE.

C2. Buffer copy join (COPIES=1): same dst and src handle, contiguous on both sides, <= 8 MiB, whole inside both buffers, joined dst/src ranges apart. The joined copy goes out at B's place; only UPLOAD and dropped calls lie between A and B; barrier, any other op, EXTERNAL flush it first. Overlap, bounds and order are right. Route problem: P1-1.

C3. Memory copy join: P1-2.

## Findings

**P0-1 The planned run measures nothing.** READ IN CODE: peep_on() reads the env var once (OnceLock), or, only in a diagnostics build, ab::bit when VICTORY_AB names it. tools-ab/exp-peep*.json.held set neither VICTORY_THIN_PEEPHOLE nor VICTORY_AB, and their phases call set_switch thin_peephole (ab.py line 746, through the control port). parse_change (modmenu.rs 650) and the switch table have no thin_peephole (git grep: no hit outside thin.rs; the diff touches one file only). Sequence: phase "peep-on" gives a set_switch error or is ignored, so every phase runs off, ABBAAB shows noise, and the "left out by the peephole" line never prints (printed only when on).
Smallest fix: two launches (VICTORY_THIN_PEEPHOLE=0 and =1, same save and spot, ABBA across launches), or VICTORY_AB=30,VICTORY_THIN_PEEPHOLE in the launch env on a diagnostics exe with phases that do not call set_switch. Gate: the run is void unless the peephole line prints non-zero counts in the on phases and no line in the off phases.

**P1-1 Joined copy can change the route and the shadow.** READ IN CODE: the baseline copies each piece through place_copy, which needs shadow::peek(dst,len) (shadow.rs 8819: one entry whose end covers the whole range, nearest start of 64) and shaders_own(src,len) the same way. The joined range may pick another entry than a piece (aliased or adjacent buffers) or none.
Sequence: A = 4 KiB copy from X (written by earlier shaders in this list) into Y; B = the next 4 KiB, where the entry covering the joined 8 KiB differs (shorter aliasing buffer, or two adjacent buffers). Baseline: both placed on the card in order. Joined: place_copy returns false, so defer_copy at submit from CPU bytes: stale source, and the copy moves from list order to submit time (CP-A20; CP-A25 / LD-A1 risk).
Smallest fix: in join require that the shadow Arc for dst piece A, dst joined, src piece A and src joined are the same (add Sink::shadow_id(addr,len)); otherwise do not join.

**P1-2 Memory copy join can cross a page.** READ IN CODE: page(*dst,*len) checks the pending (first) piece and page(*d2,*l2) the new piece, not the joined range. A = [0xff0,0x1000), B = [0x1000,0x1010): each in one page, joined crosses. The baseline defers per piece with committed(src,len) && committed(dst,len) (list.rs 1787): A copied, B skipped if its page is not committed. Joined: neither copied, A lost. Same peek problem as P1-1 for placed copies. PR #4885's own test says crossing a 4 KiB page is rejected (its gate 4); our rewrite weakened it.
Smallest fix: page(dst, all) && page(src, all).

**P2-1** Tests compare op streams only (op, words) against the written stream; none models State or the host list, so a rule that is wrong about State semantics (what Q2 A and B rely on) cannot fail. Add one test with a small State model (roots, vertex, index, heaps, viewports, mask) run on the written and the peephole stream, compared at each action.
**P2-2** Counters: only 4 totals; no split buffer/memory, no count of refused joins by gate, no total emitted. A copies run could print 0 joins and nobody could tell why. Add joined_buffer, joined_memory, refused per gate, emitted.
**P2-3** capture::op (diagnostics) no longer lists dropped or reordered calls; frame dumps with the peephole on differ from off by design. Note it in the run notes.
**P2-4** Abandon discards held and pending (see Q2 B). Harmless.
**P2-5** Window of 64 held calls; each hold scans back up to 64. Cost of the pass is unmeasured: read "list calls translated ... ms (all threads)" on and off.

## Q3 Contract rules

- Kept: GX-A27 (bind ends mask override; clearing at compute bind too is stricter than the rule); GX-A4 / A5 (a non-empty barrier is an edge and flushes held state and the pending copy); GX-A30 (list starts with no bound state: window empty per chunk, forgets at RESET/CLOSE); CP-A25 (no write lost: nothing emitted is dropped, a held copy is flushed at chunk end).
- SILENT: removing redundant state calls and empty barrier calls (KIT graph gives no rule; EXA says state persists and a zero-element barrier does nothing). Counted by the new counters; title-visible behaviour is meant to be unchanged.
- Broken by COPIES=1 as written: CP-A20 (copy at its place in the list vs CPU copy at submit) and the CP-A25 / LD-A1 reading for shader-owned sources (P1-1); the per-piece commit check of memory copies (P1-2).

## Q4 Must-fail controls

Present: reset forgets, pipeline ends mask, held flush at actions, non-empty barrier ends a copy run, alias check, table between constants.
Missing: page crossing of a joined memory copy, same-shadow identity of a joined copy, window overflow at 64 held calls, skip turning on mid-stream with a pending copy, the `hidden` flag when the table between is itself dead.

## Q5 The run exp-peep*.held

Not fair (P0-1). Otherwise: arms ABBAAB are fine; 30 s phases with 6 s discard; pinned save and spot; the 32-list and 256-list files are two experiments; COPIES off in all phases (so no join is tested, as the notes say). The metrics list is the big c3_* list, not the peephole counts: ms_per_frame and the two log lines must be read by hand.

## What I tried and could not break

Host writers of viewport/scissor/topology/stencil/blend on the title's list; the sample-mask path via compute bind; constants vs table order (C1,T,C2; T1,C,C2; C1,C2 partial,C3); vertex clear vs set; heaps vs tables order; pending copy vs UPLOAD; chunk end flush; list cut replay; BARRIER_GROUPS word with high bit only; abandoned stream.

## Compared with PR #4885 (head 1e4a174b)

Ours is stricter on: mask reset at any pipeline bind, constants hidden by a table, alias and bounds checks on buffer joins, the COPIES switch. Ours is weaker on: the memory-copy page rule (P1-2). The PR has a narrow barrier-groups marker (bit 63) path that does not exist in this tree (no "narrow" in thin.rs or list.rs).
