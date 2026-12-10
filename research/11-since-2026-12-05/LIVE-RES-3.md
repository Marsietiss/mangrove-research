# LIVE-RES-3: host RT row without the unified-back cost; console mode re-read; RT with unified_back (Opus 5.5, acct 6, 12-07)

Branch `max/live-res3` (worktree `W\build-live-res3`, from integration da5a175aa). No game launched. Everything built is CODE + module tests, NOT RUN in the game.
Labels: MEASURED (run logs), CODE (our source or the title image read with objdump, nothing executed), GUESS. Limits: I_Lim / U_Lim; no H_Lim claimed.
Sources: code graph (`graphify explain memclass.rs::held_off`, then the worktree); kit (graphify-kit + the device-type reference page: the query returns the console MODE, may run before runtime init; XSystem.h declares it, the code is linked into the title); Exa NOT used (no driver / DXR / web question left: every answer here is in our code or the title image). Contracts: see the table at the end.

## Scope table (user's items; none excluded or narrowed)

| id | status | evidence or what is left |
|---|---|---|
| [S1] host RT on / off live without the launch paying for it | done (built), NOT RUN; one I_Lim part | With `VICTORY_RT_LIVE=1` and the route `host`: (a) `unified_back` is free (follows the switch, as a plain host-RT launch) and held at 0 only from the frame the route is `console`; (b) the ~1,170 RT-resolve pipelines a plain host-RT launch leaves out are left out while `host` is asked and made at the first `console` ask (waited for with the twins). Kept (I_Lim): the console structure builder still runs on every title build while `host` (75-161 builder dispatches a frame, MEASURED 002849), because the console structures exist only if built from the title's first build on; next step = skip only top-level builds while host (rebuilt every frame by the title) if the run shows the builder's cost matters. Tests: `memclass::tests::the_hold_follows_the_live_rows_route`, `shadow::unified_back_tests::a_page_taken_by_address_while_host_gets_its_writes_back` (stale-bytes must-fail), `::the_builders_results_come_back_whole`, `pipeline::make::tests::rt_resolve_waits_for_the_console_route_only_with_the_row` |
| [S2] console mode S / X live has a visible effect | built behind `VICTORY_CONSOLE_LATCH=1` (default 0), NOT RUN; visible effect U_Lim | Exact reason found (CODE, title image): the title asks its device type through a function-local static (title+0x75140, guard +0x71b63b4) that keeps "Series S" in one byte (+0x71b63b0) and answers all 70 call sites from it; it never asks again (the 2 answers at start = this static + a report string at +0x55feaf6). Built: with the switch, a `console_mode` change writes that byte (after the static is initialised, build hash and both code sites verified). U_Lim: which of the 70 sites ask again while the title runs (per frame / settings reset) vs. chose once at start; the memory set-up (+0x1e1cf60, one-shot) stays the start's by design. Next step: the conductor's run with the switch (watch the live resolution lines), or a static classification of the 70 sites. Tests: `console_latch::tests` (3, two must-fail: drifted code bytes / other build refused) |
| [S3] ray-traced lighting runs with unified_back ON, console route too | built behind `VICTORY_UNIFIED_RT=1` (default 0), NOT RUN; one I_Lim / U_Lim residual | `memclass::held_off` no longer holds with the switch; instead the bytes the RT path reads from title memory are copied back: every 64 KiB page the builder or the walks take by address from title memory's own bytes (arena pages and small-buffer windows, `memory.rs`) is added to the read blocks (always copied back), and the builder's results in small title buffers (the sizes the title reads) are declared whole. Count line: appended to `unified memory per frame` (pages taken, pages taken after a write was left = may hold stale bytes, MB of builder results copied back whole). Residual: a page first taken AFTER a write there was left on the card holds the stale bytes until the GPU writes it again (counted, upper bound; I_Lim; next step = fill such a page from the shadow card copy instead of title memory). Also (MEASURED by MAX 00:56): on Series X the learned read blocks file does not apply (learned on Series S): title CPU reads outside the RT path stay unguarded on X (U_Lim: whether the blink upstream saw was such a read). Tests: `memclass::tests::unified_rt_frees_the_hold_on_both_routes` + the two S1 shadow tests (same guards) |

## Causes (S1), with evidence class

- MEASURED (run 20261207-002849 vs 002324, switches diff = BVH_BUILDER=1, RT_LIVE=1, UPSCALER_LIVE=1 and log targets only): no `unified memory per frame` line at all; frames 100-210 ms with copies 25-50 ms; 3,678 pipelines being made at the first frame vs 2,511 (plain host RT), still 883 after 3 min; the plain launch drained to 0 in ~30 s.
- CODE: `memclass::held_off` held `unified_back` at 0 for the run whenever `VICTORY_BVH_BUILDER=1` (the row needs it). `pipeline/make.rs::left_out` stops leaving out CS_RaytracingResolve (~1,000, the +1,167) whenever `VICTORY_BVH_BUILDER=1`. `upload.rs` reserves 3.2 GB of early low memory for the builder's arenas (reserve only; kept: the builder runs).
- Why the hold existed (CODE + upstream report in notes\gpu\RT-HELP-keys-i.md: DXR lighting blinked 28-62 / 1000 frames vs 14): the builder and the walks read title memory BY ADDRESS (`memory.rs`): a page wholly in a title buffer is that buffer's card copy (current under `unified_back`), but any other page is taken from title memory's own bytes, which `unified_back=1` leaves stale for writes it kept on the card; and the builder's size results come back through the normal declared-write path, which the class rule could leave on the card while the title's CPU reads them. Which of these caused upstream's blink: GUESS (not attributed by a run).
- At `host`: nobody walks the console structures, but the builder still reads by address, so the reason applies to the builder: hence guards, not a bare release.

## What is built (CODE)

- `memclass.rs`: `held_off()` = `held_off_of(ray_traced, unified_rt, live_row, console_now)`; `VICTORY_UNIFIED_RT` (launch_var, default 0); `by_address` / `by_address_guard` (read-block guard + counts), `whole_here` / `declared_whole` (builder results whole), `left_somewhere`, `route_part` (count line suffix, empty unless armed).
- `shadow.rs`: `unified_pieces` returns whole inside `whole_here`; notes the first left write.
- `memory.rs`: `map()` calls `memclass::by_address` for arena pages and small-buffer windows; `small()` declares the builder's results under `whole_here`.
- `pipeline/make.rs`: `Pending::until_console`, `out()` replaces every read of `left_out`; `LEFT_OUT_RT_RESOLVE_HOST` (counted as `LeftOutRtResolve`); `defer()` hands a refused one to `rtlive::twin_for` once.
- `rtlive.rs`: `console_asked()`; wait line / row text name the RT-resolve pipelines.
- `victory-hle/src/console_latch.rs` (new), `console.rs` `set_latch` (called on every change; without the switch the log says why nothing re-reads), `apps/victory/src/run.rs` install after game_settings.

Default path (none of `VICTORY_RT_LIVE`, `VICTORY_UNIFIED_RT`, `VICTORY_CONSOLE_LATCH`): same behaviour; added cost = one more OnceLock load in `held_off` only with the builder on, one OnceLock load per pipeline creation, one per by-address page map.

## Switches

| name | live / launch | values | default |
|---|---|---|---|
| `VICTORY_RT_LIVE` (existing) + row `host_rt` | launch + live row | host / console | 0 / host |
| `VICTORY_UNIFIED_RT` | launch | 0 / 1 | 0 |
| `VICTORY_CONSOLE_LATCH` + row `console_mode` | launch + live row | 0 / 1; x / s | 0 |

Merged is not cleared: `VICTORY_CONSOLE_LATCH` stores into title memory and `VICTORY_UNIFIED_RT` changes what reaches title memory: both stay off until the independent review (loop step 6).

## NOT RUN: the conductor's self-test (port commands and log lines)

S1 (Series X, base + `VICTORY_RT_LIVE=1 VICTORY_RT_SITES=host VICTORY_HOST_RT=shadow VICTORY_BVH_BUILDER=1 VICTORY_UNIFIED_BACK=1`):
- start: `unified_back follows the host_rt route (VICTORY_RT_LIVE=1): free while the route is host ...`
- PROOF unified_back is on while host: `unified memory per frame (unified_back=1, ...` lines every second WITH the suffix `; ray-traced lighting (unified_rt 0, host_rt route host; unified_back free): N by-address pages taken (guarded while host), M of them taken after a write was left ...`. Compare frame time / copies MB with run 002324 (~30-46 ms).
- `being made` at the first frame ~2,500 (not ~3,700). Drops counted as `LeftOutRtResolve` while host.
- `set_switch host_rt console`: `host_rt: console asked; still the host route until every walks twin (and RT resolve pipeline left out while host) is made` (pending can be in the hundreds; waits longer than in 002849), then `route taken ... walks (console structures) form`; from then the suffix reads `host_rt route console; unified_back held at 0` (or the frame line disappears as before). Picture: RT as the console route draws it; watch for blink. `set_switch host_rt host`: suffix back to `free`.
S3 (same + `VICTORY_UNIFIED_RT=1`, or base RT `rt` launch + `VICTORY_UNIFIED_BACK=1 VICTORY_UNIFIED_RT=1`): start `unified_back is free with ray-traced lighting (VICTORY_UNIFIED_RT=1) ...`; frame line with `unified_rt 1, host_rt route console|-; unified_back free`. Judge: blink count vs the held run (ABAB: `unified_back` 0 / 1 live is allowed, the guards stay armed), and the `taken after a write was left` count (0 = no stale page possible; >0 = the residual is live).
S2 (any launch + `VICTORY_CONSOLE_LATCH=1`): launch print `console latch  armed: ...` (else `NOT armed: <why>`). `set_switch console_mode s` -> `console mode (VICTORY_CONSOLE_LATCH=1): the title's cached Series S answer (title+0x71b63b0) 0 -> 1: ...`. Then watch the `live resolution:` lines and the picture for a change of sizes / presets within ~20 s; switch back `x`. A crash or a memory error after S -> X is the risk named above (pools sized for the start console).

## Contract map (docs/contracts; own words)

| step | rule | status |
|---|---|---|
| S1/S3 copy-back left on the card (`unified_back=1`) | MEM / CP copy-back of GPU writes the CPU may read | breaks it already (existing switch, not the console's contract, documented in memclass); the guards narrow it: every by-address-read page and every builder result is copied back as the contract wants. Default unchanged |
| S1 RT-resolve left out while host | SILENT (host-only route; HOST-RT-1 sec. 7a keeps the console route as reference: it is made on the first console ask) | counted (`LeftOutRtResolve`) |
| S2 rewriting the title's cached device-type answer | SILENT (no contract names the device type; kit: the mode is fixed while a title runs) | opt-in switch, user sign-off = requests of 12-06 20:30 / 23:14 / the row; stores into title memory: off until independent review |
