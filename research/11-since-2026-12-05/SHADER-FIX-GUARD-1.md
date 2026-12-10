# SHADER-FIX-GUARD-1: our shader fixes win over every fork replacement, in code (Sonnet 5.5; no game run, nothing pushed)

User 12-07 20:48 (standing rule): "our shader fixes are our shader fixes no other fork can touch it".
Branch `max/fix-guard` (from integration 34e465920), one module: `crates/victory-gpu/src/progreplace.rs`. Not in `victory-shader` on purpose
(a change there re-keys every cached translation); the guard only calls its public functions.

## Scope table

| id | status | evidence |
|---|---|---|
| S1 | done | guard + census + start line in progreplace.rs (da262b0ba); module tests 18 passed, 0 failed (lock run, owner SHADER-FIX-GUARD-1) |
| S2 | done | 3 new tests + extended line test pass; must-fail against 1ab68d7e7 is by construction (no guard there: apply always replaced), not run against the old code |
| S3 | done | read-only, CODE / GUESS labelled in section S3 |

## S1: what is covered (the per-hash fix switches found), with file:line

`covering(hash, settings)` names, per listed program, every fix of ours that changes how THAT program is translated (default guarded; escape below):

| fix | what names the hashes | where |
|---|---|---|
| `VICTORY_WAVE_PAIRS_ONLY` (pairs; its unset default = the water's two tiled volumetrics 5dc3b259 / 6f225b64; `tester` = 28 hashes; `none`/`0` = none; else hash prefixes; `VICTORY_WAVE_PAIRS_FP32` is its guest-mode half) | `victory_shader::emit::wave_pairs_only(hash).0` (called live: the guard asks the translator's own answer, so the two never disagree) | crates/victory-shader/src/emit/mod.rs:728 (water default), :741 (tester list), :761 (the parse) |
| `VICTORY_WAVE_WIDE_ONLY` (hash prefixes; the launcher's list is 6871d6e4 926c46ba a10179ab 369cbe90 2cc4c197, `Play-mangrove.cmd`) | prefixes parsed as the translator does (`wave_wide_listed`) | emit/mod.rs:577 (reads), :701 (`wave_wide_listed`) |
| `VICTORY_TREE_CULL_WIDE=1` (tree / prop instance culls 55679a05 89d08e56 17af15c4 fdd56d97) | `TREE_CULL_WIDE_HASHES` | emit/mod.rs:696 |
| `VICTORY_RT_WAVE_WIDE=1/all` (Larp-rule lighting wave-wide: a53a7977 be14e72d d3e5b737; `all` + 11 more) and `chain` / `dependent` (the 5-program chain) | `rt_wave_wide_listed`, `rtchain::listed_in` | emit/mod.rs:605-649; crates/victory-gpu/src/rtchain.rs:40, :61 |
| built-in water tile allocator rewrite (1aa247ed3653b616; fingerprint-checked in the translator; ON unless `VICTORY_WATER_TILE_APPEND=0`; 32-lane hosts) | the guard's `WATER_TILE_APPEND_HASH` (= the container the rewrite checks, `water_tile_append.rs:17`) | emit/water_tile_append.rs:1-26, emit/mod.rs:503 (`rewrite_known`) |
| SKY-LDS (`VICTORY_LDS_BOUNDS` / `VICTORY_LDS_LOOP_ATOMICS` with `VICTORY_LDS_ONLY`, default a1bf269d5b19f025) - only while a SKY-LDS switch is on | `lds_switch_key().is_some()` and `lds_only().takes(hash)` | emit/lower.rs:1252, :1267, :1284; emit/mod.rs:473 |

Important finding: **1aa247ed (the water the user saw) is not in `VICTORY_WAVE_PAIRS_ONLY` at all** in run 202813 (profile list = 5dc3b259, 6f225b64, be6ce5d8, 922e1d0e). Its "11-27 fix" is the built-in rewrite `water_tile_append` (hash-gated in the translator, no env list), so a guard that read only the two list switches would have kept it replaced. The built-in is covered explicitly. (CODE, `water_tile_append.rs` header: "Only for this one program ... `VICTORY_WATER_TILE_APPEND=0` turns it off".)

NOT covered, deliberately (decisions for MAX, listed so nothing is silent):
- `emit/resolve_rules.rs` TABLE (9 resolve programs, Larp's rules ported; only under `VICTORY_RT_REFLECT`) and `sites::substituted` (RT-CUBES-2 host-query substitution of f607780a 0873f80d 32ed072b 36f04a4e 3592426e b58eb3ca f22a76fc, `VICTORY_RT_SITES=host`): these are our host-RT feature, and HOST-RT-REFLECT-3 S5 ("use Larp's", user 12-07 02:10) replaces most of them on purpose; MAX's 76-list still replaces six of the seven. If the user's rule is meant to reach them, it is one more `if` in `covering`.
- `VICTORY_WAVE_WIDE` / `VICTORY_CASCADE_SPLIT_WAVE` / `VICTORY_WAVE_LOCAL` / `VICTORY_FIRST_HALF` / `VICTORY_WAVE_DEEP_SKIPS` / `VICTORY_WAVE_OWN_BITS` / `VICTORY_XLATE_FAST`: whole-translator forms, not per-hash lists (every program takes them; a "fix for hash X" cannot be named). Under 'all' they are moot for any program Larp's copy replaces; not guardable per hash.
- `VICTORY_RT_WAVE_WIDE=dependent`: its extra programs come from `wavedep` at translation time, not a list known at launch; only the chain part is covered.
- Order: the guard looks at the run's settings at the first listed program's translation (one read, like `list()`); a `set_switch` live later does not change it (these switches are launch-only).

Escape: `VICTORY_PROGRAM_REPLACE_OVER_FIXES=1` (launch var, default 0, `progreplace.rs`): `kept()` becomes empty and ONE `warn` names every hash (and its fix) a replacement may now run over. Without it nothing can lift the guard.

Census: `Status::KeptOurs` is its own slot (index 4; refusals moved to 5+), so the per-frame line reads `... + not translated yet X + kept ours (our fix) Y; unaccounted 0` (both the dispatch and the draw line), the by-program list shows `1aa247ed:1.00[kept ours]`, and the folder line says `listed N = files usable + refused + no file + kept ours (our fix)`. Kept programs read no replacement file (`files()` skips them).
Start line (once, at the first draw / dispatch that asks): `program replace (SHADER-FIX-GUARD-1, user 12-07 20:48): N listed programs are covered by our own shader fixes and run OUR translation ... programs=<hash (switch)>,...`.

MAX's next launch with `VICTORY_PROGRAM_REPLACE=all`: that start line must name (with the run-202813 settings) 1aa247ed (built-in water allocator), 6871d6e4 926c46ba a10179ab (WAVE_WIDE_ONLY), 5dc3b259 6f225b64 be6ce5d8 922e1d0e if listed (WAVE_PAIRS_ONLY, only those the folder has). It will NOT name the 6 shadow tracers (S3).

## S2 / Tests

- `a_program_our_fix_covers_never_takes_a_replacement`: 'all' lists 1aa247ed, 6871d6e4, 926c46ba, a10179ab beside 1f1fbd86 (no fix) and a shadow-tracer-like hash (no fix of ours names it): the four stay ours (`replacement_allowed` false), the two others still take theirs (positive controls), the empty map (= the escape) allows all. Must-fail form: with `replacement_allowed` answering `true` (the integration 1ab68d7e7 code: `apply` had no guard at all) the first assert fails on 1aa247ed. The test names the switch per program (`VICTORY_WAVE_WIDE_ONLY`, the water allocator).
- `each_fix_switch_covers_what_it_names`: one assert per switch above (a `VICTORY_WAVE_PAIRS_ONLY` that names 1aa247ed covers it twice over; a list that does not name 926c46ba leaves it free; each switch off = not covered; built-in off = only the list covers it).
- `kept_ours_is_its_own_term_in_the_line`: `kept ours` counted, `unaccounted 0`; one extra candidate = `unaccounted 1`.
- Existing `line_accounts_and_names_zeros` extended with `KeptOurs` (N-1 distinct slots).
- Run: `python -I tools\lock.py run --kind test --owner SHADER-FIX-GUARD-1 -- cargo test -p victory-gpu --lib progreplace` (module only). RESULT: see the line at the end of this note (queued behind memory: the user was playing, 0.4-1.1 GB free).

## S3: do Larp's 6 shadow tracers drop foliage cut-outs on our host structures? (read-only; CODE / GUESS)

Sources: Larp's HLSL `ref\larp-20261207\shaders\replace\<hash>.compute.hlsl` (same files as our retargeted `play-coolfox\program-replace\portable\<hash>.compute.dxil`; only the root layout differs), our `hostrt/build.rs`, `rtsites`, `tile_lists.rs`. Hashes: 559d9f0184e15fe3, 32ed072b9f845048, 17829ac71aab4e8d, a1b20bc47e3c9597, afeea48bbb9913ad, e8c962358d862e3f.

| program | Larp's query (CODE) | foliage cut-out on host structures |
|---|---|---|
| 559d9f01 (scene shadow, checkerboard) | `RAY_FLAG_FORCE_OPAQUE | ACCEPT_FIRST_HIT | CULL_BACK_FACING`, mask 0xC0, `while (Proceed()) {}`, no body (HLSL l.1811-1833: "FORCE_OPAQUE: the triangle path reads no opacity") | **YES, no cut-out**: FORCE_OPAQUE commits every triangle of an instance that passes the mask, whatever its alpha. A leaf card in such an instance is a hard square. CODE for the flag; GUESS that the leaf cards sit in instances the mask 0xC0 selects on our host structures (host keeps the title's mask byte: `hostrt/build.rs:446-452`, only +55 flags cut to 4 bits) |
| 32ed072b (laser-light shadow) | `FORCE_OPAQUE | CULL_BACK`, 17u, no body (l.62, 121) | same: no cut-out (CODE). Ours: RT-CUBES-2's site table does the same for it (closest hit, force opaque, no body; RT-CUBES-1.md l.74), so ours = Larp's here |
| 17829ac7, a1b20bc4 | `ACCEPT_FIRST_HIT | CULL_BACK`, mask 0xA0, NO opacity flag: "the opaque test is live (triangle +48 bit 0 | instance flags bits 2-3) ... the host decides from the geometry's and the instance's flags" (l.456-462); a non-opaque candidate runs the console's body (projected alpha test) then `CommitNonOpaqueTriangleHit()` (l.564, 769) | **cut-out only where the host calls the geometry non-opaque**: our host BLAS takes the title's geometry flags verbatim (`g.flags & 3`, `hostrt/build.rs:2441`, `hostrt.rs:918`) and instance flags (+55 & 0x0F). Any foliage geometry the title builds with D3D12 flag OPAQUE (or the instance FORCE_OPAQUE bit) never reaches the body: hard squares. Whether the title does that = GUESS (the console reads the opaque bit from its own node format, `triangle +48 bit 0`, which a host build cannot see) |
| afeea48b, e8c96235 | rq1: `ACCEPT_FIRST_HIT | CULL_NON_OPAQUE`, mask 0x10 (opaque-only first pass), rq2 as 17829ac7 (mask 0xA0, live opaque test, body) | same as above for rq2; rq1 is opaque-only by flag, so a foliage card the host calls opaque is a hit already in the first pass |

Which of our fixes cover them (so fall under S1): **none of our per-hash fix lists names any of the six.** `TESTER_WAVE_PAIRS_HASHES` holds other `CS_ShadowRenderTiled*` programs (191ecaed ... fa0bd10a) but not these; `tile_lists.rs:522-525` lists 17829ac7 / a1b20bc4 / e8c96235 / afeea48b among the cascade tile passes (SHADOW-TILES-1 bookkeeping, `VICTORY_TILE_LISTS`: not a translation change). 32ed072b is on our site table (host-RT feature, not a shader fix). So the guard (S1) does NOT hold them on ours; the 76-list MAX made by hand is what keeps them off today. (CODE.) The user's 20:48 words "our shader fixes" do not obviously reach them: they are not fixes of ours but a missing capability of Larp's copies on our structures.

Follow-up fix task for MAX (not built here): "ALPHA-CUTOUT-SHADOW-1": make the six replaced tracers (or their translation) respect foliage cut-outs on host structures. Two routes: (a) before trusting 559d9f01 / 32ed072b's FORCE_OPAQUE, check from `rt_dump` which instance masks / geometry flags the foliage BLAS carry (one run's dump answers the GUESS: foliage geometry with the OPAQUE flag or in a 0xC0-mask instance); (b) per-geometry non-opaque flags for alpha-tested materials at BLAS build (`hostrt/build.rs:2441`, cleared OPAQUE where the title's own node format has the opaque bit clear) so the 4 distant tracers' live opaque test runs the console's alpha body. Until then keeping the six on ours (the current hand list) is the safe state; if the user wants that enforced in code too, a hold-list switch (`VICTORY_PROGRAM_REPLACE_KEEP=<hashes>`, default = these six) is a 10-line addition on top of this guard: awaiting MAX's decision (scope: this task did not add it).

## Hand-back

Branch `max/fix-guard` (one commit), queued with `python -I tools\merge_train.py add max/fix-guard --owner SHADER-FIX-GUARD-1 --switch "guard default on (user rule 20:48); VICTORY_PROGRAM_REPLACE_OVER_FIXES=1 escape"`. Default behaviour with `VICTORY_PROGRAM_REPLACE` unset: byte-identical (`on()` false: nothing runs). With a list or `all`: the covered programs now run ours.

## Status at hand-back
The queued lock test run finished: `cargo test -p victory-gpu --lib progreplace` = 18 passed, 0 failed (compiled, so da262b0ba builds). Target dir deleted.
