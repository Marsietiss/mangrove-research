# HEAP-ONE-1: the heap twin as ONE buffer (Larp port 1) (Opus 5.5, 2026-12-07, no game)

Branch `max/heap-one` (worktree `W\build-heap-one`, from integration 1b531a91d). Switch **`VICTORY_HEAP_ONE`** (launch; `0` default = old path, `count`, `1`).
Labels: MEASURED (run log named) / CODE (file:line) / KIT / EXA / GUESS. Limits: H_Lim / I_Lim / U_Lim.

## Scope table
| id | status | evidence / what is left |
|---|---|---|
| S1 | done (code + tests); run NOT DONE | `VICTORY_HEAP_ONE=count`: per frame, every lookup by position (outside / one part / across parts / across the heap's edge / no part recorded) x what answered it (twin part / ONE buffer / copy placed in the twin / in place elsewhere / two-sided card copy / window / mapped / nothing), with MB and `unaccounted` (must be 0); every refresh of a copy (the copies' ms) by kind x outside / INSIDE / across the heap's edge, with MB and `unaccounted`. Tests: sec. 6. The GUESS (21 MB window refreshes inside the heap) is ALREADY contradicted by existing lines (sec. 1, MEASURED); the count line settles it directly |
| S2 | done (code + tests, stage 1 = lookups); run NOT DONE | `VICTORY_HEAP_ONE=1`: an ask across parts of the heap, all spanned parts of a taken class and joined, is answered by ONE placed buffer in the twin over exactly those parts (= Larp's buffer: the title's buffer from 11 MB in to the end under `VICTORY_HEAP_TWIN=All`). Asks inside one part keep their part. Off = old path (one load, `lookup_with_old`). Expected gain under All: ~0 ms (GUESS from MEASURED lines, sec. 1): the twin already serves those asks through the title buffer's own twin placement |
| S3 | done | launch recipe sec. 5 |

**Deviation for the assigner (not silent):** S2 asks for one buffer over the WHOLE heap (185 MB). Built: one buffer over the parts a lookup spans, which for the title's buffer is parts c+d+e = 174 MB = exactly Larp's fed buffer. Why: the whole heap would also cover parts a+b (11 MB, the descriptor heap's start), adding their CPU writes to every twin sync for no lookup that reads them. Changing it to the whole heap is one line (`whole_region` returning the heap's range). Recommend keeping the spanned-parts form; the assigner decides.

## 1. What is already measured (run 20261207-081201, exe 49ff6133f, Series X + host RT, `VICTORY_HEAP_TWIN=All`)
MEASURED, `victory.log` line 21823 (heap twin line, 06:15:13): `placed since the start 4 (348.0 MB)`; `lookups answered by the twin 31572.1`;
`not answered ... across a part's edge 788.0 (137105.56 MB)`; `refreshed from the heap 1 copies 0.00 MB`; `asked across the heap's edge 0.0`;
`twin used 176 MB`; `kernel askings touching the heap 45.7 (5.15 ms), of which over descriptor heaps 45.7 (5.15 ms)`; `4 KiB parts copied 2025
(7.91 MB) ... 4.08 ms (7.40 ms asking)`. Copy engine line 21825: refreshes by the copy's kind `window 322.7 21.792 MB`, `two-sided card copy 584.0 3.941`.
Startup lines 51-59: parts at +0 10 MiB gpu-ro, +10 MiB 1 MiB gpu-ro, +11 MiB 27 MiB gpu-ro (0x8404), +38 MiB 47 MiB wc, +85 MiB 100 MiB noncoherent.

Reading (CODE + MEASURED arithmetic, not yet a direct count):
- **348 MB placed = 27 + 47 + 100 (three parts) + 174 (the title's buffer over the heap, 11 MiB to the end).** The 788 "across a part's edge" asks
  (174 MB each) fall through `twin_part` to the buffer table (`shadow.rs` `lookup_rest`), whose entry for that buffer was placed IN THE TWIN by
  `buffer_placement` -> `heap_twin::place(window=false)` (`eligible` under All: every piece gpu-ro / wc / noncoherent). So they ARE served by the
  twin, by a copy placed in the same GPU upload heap, never refreshed. The miss counter's text "what these read comes from the old copies"
  (`heap_twin.rs` `missed`) is wrong under All: a zero-observer of the result, not a miss. `refreshed from the heap 0.00 MB` agrees.
- **The 21.8 MB of window refreshes are not in the heap**: `heap_twin::refreshed` (called in `Shadow::update_inner` for every refresh) counts
  only refreshes wholly inside the heap: 0.00 MB; a window straddling the heap's edge would have been asked of the twin first (`loose` ->
  `heap_twin::place(window=true)`), counted as `asked across the heap's edge`: 0.0. GUESS (strong) until the S1 line prints it directly
  (`REFRESHES ... INSIDE the heap`).
- **The 5.15 ms of kernel askings touching the heap are ALL over the shader-visible descriptor heap** (38 MB at the heap's start: parts a+b+c
  per the descriptor line 21818 `BY HEAP PART`), i.e. the descriptor records' raw-write tracking (`descriptor::sync_heaps`), not twin lookups.
  A one-buffer change does not touch them; a "ranges written" feed for the descriptor heap would (HEAP-HOOKS-1's population).

So the scout's (i) "our twin is per part, Larp's heap is ONE buffer" is, under All, a difference of BOOKKEEPING, not of copies: the bytes Larp
feeds as one buffer (its `0x4fc60000+0xae00000` = 174 MB = the title's buffer, `heapfeed.rs:4-7` "the heap's title buffer") are, with us, one
twin placement of the same 174 MB in one GPU upload heap. Our cost is (ii): how we learn what the CPU wrote (write watch, 7.40 ms asking in the
twin's sync + 5.15 ms descriptor-heap askings), plus the sync's 4.08 ms. That is HEAP-HOOKS-1's lever, and the descriptor heap's.

## 2. Both sides, CODE
| | ours (build-heap-one) | Larp (ref\larp-scout-20261207, a8d0dee) |
|---|---|---|
| memory meant | the title's whole 32-bit graphics reservation, 185 MB (`heap_twin::is_heap_request`; log `heap 0x5c00000+185 MB`), made private (one MEM_WRITE_WATCH block) | "the heap's title buffer" = the title's resource over its transient pool, frame heaps and pools, 174 MB (`heapfeed.rs:4-7`; MAX's log `0x4fc60000+0xae00000`) = our parts c+d+e |
| card side | ONE `D3D12_HEAP_TYPE_GPU_UPLOAD` heap over all 185 MB (`heap_twin.rs::make`), placed buffers at the same offsets: per part (`twin_part`), per title buffer (`buffer_placement`), per window (`loose`), per view (`place_view`) | ONE card buffer (`Shadow::fed_copy`, `shadow.rs:4632-4659`); every title buffer in the heap is given it (`Plan::Fed`, `shadow.rs:4510-4515`; `copy_holding`, draw.rs:613, descriptor/host.rs:2816) |
| view -> offset | `Placed.bias` = title address - placed buffer start (`heap_twin::place`, gpu = buffer GPU VA + bias); the same twin offset for every placement over a byte | `copy_holding(at, len)` -> the fed copy, offset = at - its start |
| CPU writes -> card | write watch per used 2 MiB chunk before each host submission (`sync` / `sync_run`), whole 4 KiB parts memcpy'd into the mapping | title hooks announce ranges (`heapfeed::written`, 12 sites in apps\larp\src\heap_events.rs), copied to upload memory at once and to the card on the copy queue before the next submission (`heapfeed.rs:1-20`) |
| card writes -> title | never (under All; B1 of TWIN-ALIAS-CONTRACT-1); `ro` has none (gpu-ro) | never ("nothing comes back", `heapfeed.rs:14-17`); frame heaps 4, 5 never a copy destination (`cards_own`, `heapfeed.rs:586`) |
| check | canary (gpu-ro sample), O3/O4 ordering | `LARP_HEAP_CHECK=1` model compare at flip / submission (`heapfeed.rs:26-50`) |

## 3. Contracts (docs/contracts, kit 10.0.26100.9661)
| rule | `count` | `1` |
|---|---|---|
| LD-A1 (one copy) | unchanged | with `ro`: KEPT (gpu-ro parts only). With `All`: the one buffer reads the same twin bytes the title buffer's twin placement read before: no NEW break; the inherited All break (B1: shader bytes never land, CPU 4 KiB parts overwrite them) stays, and so does the user's sign-off need for All |
| MEM-A26 (CPU reads of WC memory) | unchanged | as LD-A1: inherited from All, nothing new |
| MEM-A29 / CP-A23 (gpu-ro) | unchanged | unchanged |
| MEM-A16 (aliases) | unchanged | unchanged (aliases counted 0 by the twin line; one more placement over the same addresses) |
| CP-A25 / WT-A19 (writes before the submit are read) | unchanged | KEPT: `heap_twin::place` covers the buffer's span, resets its chunks' askings and fills what no earlier span covered (`cover`, `fill_uncovered`), exactly as any placement |
| CP-A2 (read moment, SILENT) | unchanged | unchanged (twin bytes as of the last sync, as today) |
| Larp's "nothing comes back" | - | NOT ported as a new rule: it equals our All (TITLE rule MEM-A26/LD-A1 deviation, already flagged); `cards_own` not ported (our All has no card-only ranges; the sync would overwrite them: inherited B1) |
Title-visible change of `1` vs `VICTORY_HEAP_TWIN=All` alone: none found (CODE). Kit (graphify-kit): placed resources at title addresses
(CreatePlacedResourceX pages); no new console question: the twin is host-only and the title sees the same bytes. Exa: not used (no D3D12 limit is
new: one GPU upload heap of 185 MB already exists and works, TWIN-UPLOAD-1 measured it).

## 4. Route table (cheapest valid route; per frame; run 081201)
| population | valid routes | cost | chosen |
|---|---|---|---|
| lookups across parts (788, 174 MB each), All | (a) title buffer's twin placement (today) (b) ONE buffer over the spanned parts (`1`) (c) refreshed card copy (`ro`) | (a)=(b): 0 refresh, sync covers the same 174 MB; (c) ~6.3 MB refresh/frame (HEAP-TWIN-1 sec. 11.3) | (a) or (b): equal (GUESS ~0 ms difference); (b) keeps it valid if the table path ever stops placing the buffer, and is the one object a hooks feed would fill |
| lookups across parts, `ro` | (c) only (`1` refuses: wc/noncoherent not taken, counted `a part not taken`) | ~6.3 MB | (c); All needs sign-off |
| window refreshes 21.8 MB | outside the heap (MEASURED by counters, GUESS until S1 line) | not a heap population | not this port |
| CPU-written heap bytes | write watch + 4 KiB memcpy (today, 7.40 ms asking + 4.08 ms sync) / title announcements (HEAP-HOOKS-1) | | HEAP-HOOKS-1 |
| descriptor heap raw writes | kernel askings 5.15 ms | | descriptor work / hooks, not this port |

## 5. Launch recipe for MAX (one launch; Series X + host RT; the current reflect profile with `VICTORY_HEAP_TWIN=All`)
Add: `VICTORY_HEAP_ONE=count` (S1 verdict, no behaviour change) **or** `VICTORY_HEAP_ONE=1` (S2 engaged; also prints the count). Recommended:
`count` first is not needed for safety; use **`1`** if only one launch: its line still splits refreshes by position, and the across-parts asks
show `ONE buffer` instead of `a copy placed in the twin`. VICTORY_LOG: add `victory_gpu::heap_one=info` (keep `victory_gpu::heap_twin=info`,
`victory_gpu::copyengine=info`). Exe check: the string `heap one (VICTORY_HEAP_ONE=` in the exe.
Lines:
- once (with `1`): `VICTORY_HEAP_ONE: one buffer in the heap twin over the parts a lookup spans` mb=174 (engaged). Absent with `1` = refused:
  the line's `ONE buffer not taken: ...` says why.
- every second: `heap one (VICTORY_HEAP_ONE=..., HEAP-ONE-1) per frame: LOOKUPS N = ...; unaccounted 0.0 (must be 0); across parts answered
  from the twin X of Y; ...; REFRESHES of copies R = outside the heap: ...; INSIDE the heap: ...; across the heap's edge: ...; unaccounted 0.0;
  observer: OBSERVED`.
- Judge: `INSIDE the heap` window MB (the scout's GUESS: ~21 MB; expected ~0); `across parts answered from the twin X of Y` (expected X = Y
  ~788 under All, in `count` as `a copy placed in the twin`).
ms it should move: preparing / copies / write-watch asking: **~0 expected (GUESS, from sec. 1)**. If `INSIDE the heap` window MB is large, the
gain is real and `1` should move copies by that share; if ~0, port 1 has no ms to give under All and the gap is HEAP-HOOKS-1's (asking 7.4 +
5.15 ms) and the descriptor heap's.
Canary: frame line + picture as the profile's last run; heap twin line `aliases 0`, `unanswered 0.0`; no new WARN `not placed in the twin`.
Stop as soon as ~3 heap-one lines at the pose are in.

## 6. Tests / commits
- Commits on `max/heap-one`: 49265b509 (the change: new `heap_one.rs`; `heap_twin.rs` read-only helpers; `shadow.rs` `lookup_with` split into
  `lookup_with` (HEAP-ONE) / `lookup_with_old` (the switch off: the old body) / `lookup_rest`, plus `twin_region`; `host.rs` refresh hook + line;
  `lib.rs`), 1ef9acc30 (CHANGES.md credit). Stage in the branch: count (S1) + one buffer for lookups (S2 stage 1). Not in it: views made by
  `place_view` and the host-RT `existing()` lookup still use parts / the table (unchanged; I_Lim, small).
- MEASURED, through tools\lock (owner HEAP-ONE-1): `cargo test -p victory-gpu --lib -- heap_one heap_twin::tests::an_ask_inside --test-threads=1`
  = **6 passed, 0 failed** (`W\logs\heap-one-1\test1.log`; lock released 08:46:20, exit 0).
- Must-fails (applied together, each aimed at a different test, `logs\heap-one-1\test-mut.log`; then `git checkout`, `git diff` empty):
  M1 across parts called one part -> `heap_one_positions_are_told_apart` FAILED; M2 region lets in a part of a class not taken ->
  `heap_one_region_is_the_spanned_taken_parts` FAILED ("ro: wc and noncoherent not taken"); M3 the line's sum drops a position ->
  `heap_one_line_accounts_every_lookup` FAILED. 3 of 3 caught.
- Off = old path: CODE (every hook returns at `one() == Off`, `lookup_with` calls `lookup_with_old` = the previous body unchanged) + test
  `heap_one_switch_parses_and_off_is_the_default` (`ask` returns None off). Not run: `cargo check -p victory` / `--features diagnostics` (the
  train's check covers it); no game.
- Not verified: anything on the card; whether `1`'s one buffer moves any ms (expected ~0, sec. 1).

## 7. Sources
- Code graph (graphify-code MCP, `query_graph lookup_with twin_part ...`): the snapshot has no heap_twin / lookup_with nodes (as TWIN-ALIAS-CONTRACT-1
  found), so the sites were read in the worktree.
- Kit graph (graphify-kit, one query on placed resources / aliasing): CreatePlacedResourceX pages located; no new rule needed beyond MEM / LD / CP rows.
- Notes: LARP-FORKS-SCOUT-1, LARP-REF-1, LARP-1, HEAP-TWIN-1, TWIN-ALIAS-CONTRACT-1, TWIN-EXACT-2, TWIN-UPLOAD-1, HYBRID-PLACE-1/2 (head), UMA-POSITIVE-2 (head).
- Larp source read only: heapfeed.rs 1-140, shadow.rs 4500-4660; GPL-3.0-or-later; no Larp code copied (the shape only: credit Larp in CHANGES.md if this lands).
- Exa: not used (sec. 3).
