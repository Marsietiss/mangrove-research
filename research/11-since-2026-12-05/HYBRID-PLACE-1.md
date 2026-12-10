# HYBRID-PLACE-1: a route per 64 KiB backing range of the heap twin

Opus 5.5, 2026-12-06. Worktree `W\build-hybrid-place`, branch `max/hybrid-place` from `integration` f07c947d4. No game launched.
Directive: CONDUCTOR.md "Hybrid placement per physical backing range" (user 12-06 ~16:40). Labels: CODE (file in the worktree),
MEASURED (run named), EXA (untrusted web text), GUESS. Limits: H_Lim / I_Lim / U_Lim.

## 0. What is placed today, and the boundary this inherits (CODE)
- The twin places **buffers**, not pages: `heap_twin::place` (a title buffer, a loose window, or, through `shadow::twin_part`, a
  whole heap PART of a class the mode takes: one placement per part, e.g. the 27 MB GPU read-only part) and `place_view`
  (structured views for `alias_extra`). Every placement starts and ends on 64 KiB (`K64`). So 64 KiB is the book's grain, and an
  ALIAS GROUP (placements that share a byte) is the unit that can take a route: one resource = one heap.
- Consequence (I_Lim): a whole part placed as one resource goes in place only if ALL of it qualifies. The count line therefore
  also prints "in place if groups were cut at 64 KiB: +X MB more": the prize of splitting parts into per-range resources (next
  step, section 5), measured before it is built.

## 1. Count stage: `VICTORY_TWIN_HOME=ranges` (launch switch; needs `VICTORY_HEAP_TWIN=ro|1`; behaviour = the old twin)
Book per 64 KiB range of the heap (`heap_twin.rs`, block "HYBRID-PLACE-1"):
| column | source (CODE) | per |
|---|---|---|
| vertex / index | `draw.rs` after the vertex / index buffer's host copy is found | draw |
| root constant / root structured | `draw.rs` root CBV / SRV binds (title address, tabled or not) | draw / dispatch |
| root unordered | `draw.rs` root UAV binds | draw / dispatch |
| indirect args | `draw.rs` after the argument buffer is found (batched and plain) | indirect call |
| texture / constant / structured / unordered views made | `descriptor/host.rs` (texture: `texture::title_span`; CBV; buffer SRV; buffer UAV) | descriptor MADE, not per draw |
| CPU bytes, frames written | `sync_run`: the 4 KiB parts the twin's sync copied (write-watch; upper bound of the title's bytes) | sync |
| aliases | `PLACEMENTS` (every placement's 64 KiB span and route) -> `alias_groups` | placement |
A bind is counted on the range it STARTS in (a vertex buffer over several ranges counts once, on its first). Every 5 s one line:
`heap twin ranges per frame (VICTORY_TWIN_HOME=Ranges, HYBRID-PLACE-1, N frames): rule ...; route table: VRAM twin g groups M MB
(p placements), in place ..., DMA ...; in place if groups were cut at 64 KiB: +X MB more; placements P = in the groups P +
unaccounted 0; GPU binds in the heap B/frame = on placed groups + on heap memory no placement holds + unaccounted 0 [by kind];
CPU bytes ... = placed + not placed + unaccounted 0; observer ...; NOT OBSERVED: ...; top groups: +off..+end (MB, placements) ->
Route: binds/frame [...]; CPU KB/frame in x% of frames`.
- Rule (`VICTORY_TWIN_RANGES_RULE=share,uses`, default `0.9,4`, GUESS thresholds; the run sets them): any unordered use
  (GPU-generated) -> VRAM twin; CPU-written in >= share of frames and <= uses binds/frame -> in place; CPU-written in < 25% of
  frames and > uses binds/frame -> DMA (PROPOSED only, not built: the twin serves it in `hybrid`); else VRAM twin.
- Observer (vacuous-zero rule): NOT ARMED (no placement) / BLIND? (placements but no bind of them seen: hooks not reached) /
  GPU OBSERVED, CPU BLIND? (no sync copy into a twin range) / OBSERVED. Positive control that must fire: binds on placed groups
  > 0 (every twin placement is made at a bind's ask, so a frame that draws from the twin fires it) and CPU bytes on placed
  groups > 0 (UMA-PRIME-1: the title writes served bytes every frame).
- With `VICTORY_TWIN_HYBRID_MAP=<file>` the in-place groups of the last window are written there (offsets from the heap start),
  the input of the live stage.
- NOT OBSERVED (said on the line): which descriptor-table entries a draw reads (views are counted when made); reads by address
  through the ray-tracing memory directory (`memory.rs`, SLOT_MEMORY); copy commands reading the heap; CPU writes to ranges
  that no twin placement covers (the sync does not ask them).

## 2. Live stage: `VICTORY_TWIN_HOME=hybrid` + `VICTORY_TWIN_HYBRID_MAP=<file or 0xOFF+0xLEN,...>`
- `make`: the twin (GPU upload heap) as before, AND the heap's own memory opened (`inplace::open(From::Region)`) as `title_heap`;
  a refusal is said and every placement goes to the twin.
- `place` / `place_view`: `hybrid_route` decides under `ROUTE_LOCK` from the map and each range's route so far (`decide`):
  in place iff the opened heap exists, the map lists every byte, and no range of it is in the twin already; a placement over a
  range already in place that would be a twin one is REFUSED (the caller's old copy path; counted). Ranges are marked at the
  decision, cleared if the creation fails.
- In-place placements: made with `inplace::place` in `title_heap`; kept in `in_place_spans`, NOT in the twin's `spans`: no sync,
  no fill, no write-through, no write-watch asking for them. The host's ordering waits (`Host::twin_order`, O3 / O4) use
  `heap_twin::ordered()` = twin spans + in-place spans (identical to `served()` outside `hybrid`). The UMA-PRIME-1 flight-window
  sampler samples the in-place spans (`hybrid` samples; `ranges` does not).
- Admission (on the same 5 s line, ` LIVE (hybrid, since start): ...`): placements asked = in place (+MB) + twin (not mapped,
  mapped in part, no opened heap, a range in the twin already) + refused (alias, creation failed) + unaccounted (must be 0).

## 3. Contracts (docs/contracts; kit 10.0.26100.9661 via the CP/LD/MEM/WT tables; kit not re-read)
| rule | `ranges` | `hybrid` (in-place ranges; twin ranges unchanged) |
|---|---|---|
| CP-A25 / WT-A19 (every CPU write before the submit is in what the list reads) | unchanged | KEPT: the card reads title memory at execution; no sync can miss a write (there is none) |
| CP-A2 (read moment) | unchanged | **SILENT, changed**: at execution, not at the last sync. Off by default; experiments approved (user 12-06); **sign-off before any default** |
| LD-A1 (one copy; the card reads what its shaders wrote) | unchanged | KEPT: one route per alias group (a twin placement over an in-place range is refused); the rule sends every group with an unordered use to the twin; a by-address store into an in-place range lands in title memory (as the console) |
| MEM-A26 (CPU reads of WC memory legal) | unchanged | KEPT for in-place ranges (the title reads what shaders wrote) |
| MEM-A29 / MEM-A30 | unchanged | unchanged |
| GX-A21/A23/A25 (honest pacing) | unchanged | relied on, as UMA-PRIME-1 `title` (FAST has HONEST_PACING=all) |
| ours: title VirtualProtect / free inside an opened heap fails (error 87) | n/a | relied on as for `title` (0 calls measured, ARCH4-HOME-SCOUT-1) |
Design rule of ours stricter than the contract: one route per alias group (the contract has no "twin"; we keep LD-A1 by construction).

## 4. Arms for the conductor (FAST + named switches; reference fastref 29-31 ms, launch noise 2.6 ms; one gate for both)
Train exe containing `max/hybrid-place` (check: the string `heap twin ranges per frame` in the exe). FAST's VICTORY_LOG already has
`victory_gpu::heap_twin=info`.
| arm | switches on top of FAST | pose | line that answers it | stop / vacuous |
|---|---|---|---|---|
| **rangesshop** | `VICTORY_TWIN_HOME=ranges`, `VICTORY_TWIN_HYBRID_MAP=<rig>\play-coolfox\hybrid-map.txt` | pose-shop (the 163348 pose) | `heap twin ranges per frame`, after ~3 lines at the pose: observer OBSERVED; three `unaccounted` 0; route table (MB in place / twin / DMA); "+X MB more" if cut; top groups. Frame line ~= fastref (GUESS: one atomic per bind, a few thousand a frame) | NOT ARMED / BLIND? = vacuous, stop; unaccounted != 0 = stop |
| **hybridshop** | `VICTORY_TWIN_HOME=hybrid`, `VICTORY_TWIN_HYBRID_MAP=<the file rangesshop wrote>` | pose-shop | startup `VICTORY_TWIN_HOME=hybrid: the heap's own memory is opened ... beside the twin` and `the in-place map` (entries > 0); the ` LIVE (hybrid ...)` part: in place > 0, unaccounted 0, refused alias ~0; `heap twin home per frame` sampler observer OBSERVED, CHANGED share; frame line vs fastref and vs 69-75 ms (`title`) | `refused` open, map entries 0 (vacuous: everything in the twin), DEVICE_REMOVED, picture wrong |
Run hybridshop only if rangesshop puts > 0 MB in place. If the route table says "in place 0 MB but +X MB if cut", the next build is
section 5, not this arm.

## 5. NOT built (the exact next design, I_Lim)
- Cutting parts: in `hybrid`, `twin_part` would place, instead of the whole part, the map group / the twin-route run that holds
  the ask (two resources per part); an ask across a cut would miss (old copy path) unless joined. Built only if rangesshop's
  "+X MB more" is large and the in-place routes it adds are cheap.
- DMA route (copy engine RAM -> VRAM for rarely-written, heavily read ranges): proposed by the table only; belongs to ARCH5-2.
- EXA (untrusted; KyleS98/VIctory-Neo #134, RTX 2080 Ti synthetic): memory opened in place is NOT cached by the card: a small
  region read over and over is 2-150x slower than a driver CUSTOM write-back L0 heap in PC memory, equal when nothing is reused;
  xcl reports 8-24x on a 5070 Ti and moved to a CUSTOM/L0 driver heap at the title's address (xcl 8d36887). This fits the
  `title` arm's 69-75 ms (U_Lim until a run splits it by range) and is why the rule keeps "few binds a frame" for in place. A
  fourth route (driver L0 heap at the heap's address, cached by the card) is I_Lim: xmem builds the heap from placeholders; not
  built here.

## 6. Build, tests, commit
- Commits on max/hybrid-place (worktree W\build-hybrid-place, from integration f07c947d4): 5bfb0f310 (the change: heap_twin.rs, draw.rs
  hooks, descriptor/host.rs hooks, host.rs `twin_order` -> `heap_twin::ordered()`), d56fc4e7e (a test assertion). Queued on the merge
  train 17:3x, switch "VICTORY_TWIN_HOME=ranges|hybrid" (default 0; needs VICTORY_HEAP_TWIN=ro|1). `git merge-tree`: clean against
  f07c947d4 and against the queued max/counts-crash.
- Tests (tools\lock, `cargo test -p victory-gpu --lib -- heap_twin --test-threads=1`, log `logs\hybrid-place-1-test3.log`): 51 passed,
  1 failed = `heap_twin_admission_obeys_effective_late_submission`, the known base failure (UMA-PRIME-1 sec. F). New module
  `heap_twin::hybrid_place_tests`, 9 tests, each with its must-fail case: switch parse / only ranges|hybrid book; off = hooks count
  nothing; alias groups join shared bytes only; the rule (an unordered use never in place); `decide` (twin over in place refused);
  live admission (each outcome slot in the sum); map parse / partly mapped is not mapped; book per range; report admissions at 0 and
  the observer (BLIND? with placements and no bind).
- Fixed on the way: `uma_prime_tests::an_in_place_twin_fills_nothing_and_the_old_twin_still_does` built a `Twin` without the `sent`
  field TREE-VANISH-3 added (did not compile on integration); it passes now.
- NOT DONE / NOT VERIFIED: no mutation runs (build slots were 0 while the user played; the must-fail cases are in the tests);
  no `cargo check` of the non-test build or with the `diagnostics` feature (the hooks are plain calls, same code in both cfgs); no game
  run; "off = byte-identical" by code reading: every hook is one `home()` OnceLock load (`gpu_use`, `book_cpu`, `book_placed`,
  `ranges_line`), `hybrid_route` returns None off, `VIEW_BUFFERS` key `(at, false)` off, `ordered()` == `served()` with no in-place
  span; the texture hook calls `texture::title_span` only when the book is on. The per-bind cost with `ranges` on (a few thousand
  atomics a frame) is GUESS until rangesshop's frame line.

## 7. Sources
- graphify-code: the MCP's graph.json was missing (a rebuild started 16:16 was still running at 16:4x); used the CLI on the
  16:16 backup (`graph.json.bak-20261206-1616`, integration f07c947d4) for `heap_twin.rs::sync` callers; the rest read in the worktree.
- graphify-notes: one query (placement, in place, routes): PLACE-ONION-1, HOMES-2, HEAP-PROBE-FIX-1, TWINS-REVIEW-1 located; nothing
  changes the design.
- docs/contracts: CP.md (CP-A2, CP-A25), LD/MEM/WT rows as cited by UMA-PRIME-1.
- Kit: not used: no new title-visible question beyond the contract rows already distilled in docs/contracts (CP-A2 is SILENT there).
- Exa: two calls (search + contents): section 5.
