# READBACK-POOL-1: read-back buffers counted, then kept and reused (Whiplash find F2)

Sonnet 5.5, 12-06 18:5x-19:0x. Branch `max/readback-pool` bc987910d (from integration 14d43b85a), worktree `W\build-readback-pool`, queued on the merge train.
Idea source: Whiplash-AMD v2.0 `host\backpool.rs` (GPL-3.0; idea only, re-implemented in our structure; credit in the commit message). Their numbers (hundreds of creations a second, 100 ms single stalls) are CLAIMS for their rig.
Sources used: WHIPLASH-HUNT-1 F2 and the common brief (read in full); READBACK-MARK-1.md and MIP-FOOTPRINT-1.md (same path, behaviour kept: see below); code read by hand in the worktree (host.rs, list.rs, texback.rs). Code graph: NOT used (the live graph.json is missing per the hunt note; questions were "who calls / who holds this buffer", answered by grep and reading). Notes graph: not queried (grep of the three notes above). Kit/Exa: not needed (host-only staging buffers; no console guarantee asked, no D3D12 behaviour in doubt beyond what the code already relies on).

## Today (CODE, integration 14d43b85a)
- `Host::read_back_buffer(size)` (host.rs, `CreateCommittedResource`, READBACK heap, state COPY_DEST, one extra try after 5 ms with `fetchmem`) is called by many sites. The two that put a buffer in a host list's deferred read-backs: `list.rs` `read_back` (the title's own texture to buffer copy; into `Deferred.backs`) and `texback::record_current` (shader-written textures; into `Deferred.texture_backs` as `Back.buffer`). Both buffers are dropped at `Deferred::clear_keep_capacity` (HostList::reset) or `Drop for Deferred`.
- Not done before this branch: count of creations per frame, time inside the call, any reuse. UNKNOWN (U_Lim) how many per frame there are: that is what `count` answers.

## What is built
| name | kind | values | default |
|---|---|---|---|
| `VICTORY_READBACK_POOL` | launch | `count` / `1` / else off | off = old path (only extra: `read_back_buffer` forwards to an inner function; `created()` runs only with the switch set) |
| `VICTORY_READBACK_POOL_MB` | launch | MB of idle buffers kept | 256 |

- `count`: every `read_back_buffer` call is counted by site (list.rs / texback.rs / other, from `#[track_caller]`), time inside the call (sum a frame, largest in the period, largest since start), calls that needed the second try, failures, MB asked, sizes in six classes. Nothing the title or card can see changes.
- `1` (includes the counting): `list.rs` read_back and `texback::record_current` ask `read_back_buffer_pooled`: a pooled buffer of the size's class (power of two 64 KiB..16 MiB) or a new one of the CLASS size (so it can come back). `Deferred::give_back_read_backs` (reset and drop) offers every read-back buffer of the list to the pool. Idle bytes are capped (`_MB`); over the cap the oldest idle of any class is evicted, and evicted buffers go to `host::retire_resource` (never dropped under a submission). A buffer refused (still referenced elsewhere, width not a class, larger than the cap) is dropped as before.
- New file `crates\victory-gpu\src\rbpool.rs` (pool model, counters, line, tests); small edits in host.rs, list.rs, texback.rs (`Back::into_buffer`), lib.rs.

## Lifetime rule (CODE) - the one the must-fail test pins
A buffer is a GPU copy target in the submission(s) of the list that holds it, and the CPU reads it in that list's landing. Give-back happens at the list's reset (the existing doc: after its last submission finished). The pool does NOT rely on that alone: the entry carries the ticket `host::next_flight_ticket()` (submissions begun + queued at that moment, so at least the number of the last submission that can name the buffer) and `take` hands it out only when `host::submissions().1` (FINISHED, stored after the submission's landing) has reached the ticket. Early = a miss counted as `not finished`, never a handout. READBACK buffers stay in COPY_DEST for life, so reuse needs no state change. Same family as `shadow.rs` ExactPool (ticket + landed) but with the raw FINISHED (no bury lag): nothing is freed here, only reused; the lag would only cost hits.
Extra guard: `references(&buffer) == 1` at give-back (a diagnostics clone holding it = refused, counted `shared`).

## Contract map
LD-A2/A3 (landed before told) and READBACK-MARK-1's landing order: unchanged, the landing reads the same rows at the same footprint offsets from a buffer that can only be larger than asked. MIP-FOOTPRINT-1 (`VICTORY_MIP_FOOTPRINT`): footprints and offsets are computed before the buffer is asked for; the pooled buffer only changes the buffer's width, so its footprint checks (`differing`, `native_blocks`) see the same values; `texback::record_current` still returns None on a failed ask (counted as PREP_FAILED when MARK is on). TEXBACK_MARK: `Back` is moved out by value at reset only; held/landed-late logic runs before reset. Everything else about what the title can see: SILENT (host staging memory).

## Admission line (every frame-line period, `victory_gpu::host` target, beside "host buffers:")
`read-back buffers (READBACK-POOL-1, observer on, VICTORY_READBACK_POOL=count|1): N creations a frame (list.rs a, texback.rs b, other c) in X ms a frame, largest one Y ms (since the start Z ms), r needed the second try, f failed, M MB asked; sizes <=64K .. bigger`; with `1` also `; pool: takes T = hits H + misses (none idle, not finished, over 16 MiB) + unaccounted 0; offered O = admitted A + refused (shared, not a class size, over the cap) + unaccounted 0; evicted E, held B MB in K idle (cap C MB)`. `unaccounted` is computed from separate entry and outcome counters; nonzero warns once per line. Positive control: the first creation seen prints once ("a read-back buffer creation seen: the observer reaches it"); a zero count with `observer on` means no creations, not no observer.

## Tests (module only, through tools\lock, 19:0x): `cargo test -p victory-gpu --lib rbpool`: 9 passed, 0 failed
- `early_reuse_is_the_must_fail_case`: a model card where list A's copy is in submission 5 and the card has finished 4; the pool without the ticket check hands the buffer to B (corruption shown), with it a miss. FAILS without the rule.
- `a_buffer_is_taken_again_only_once_the_card_has_finished_it`, `over_the_cap_the_oldest_idle_go_first`, `shared_and_odd_sized_buffers_are_refused`, `size_classes_...`, `the_mode_starts_off_and_the_cap_is_256_mb`.
- `random_use_never_hands_out_a_buffer_in_the_air`: 20,000 random takes, gives and card progress; asserts no buffer is handed out before its ticket, cap never exceeded, hits > 100.
- `the_line_balances_and_says_the_observer_is_on`: unaccounted shows when an offered buffer has no outcome.
Not tested: any D3D12 path (no card in the test run; the pool model is generic). The whole `victory-gpu` lib compiled with the host.rs changes. No full check.py, no exe (merge train).

## The ONE run arm (MAX's call; not run)
Series X + host RT (current default config), `VICTORY_READBACK_POOL=1` (it counts too), with `victory_gpu::host=info` in VICTORY_LOG (the line is under that target; `victory_gpu::texback=info` to see which frames landed read-backs). Stack with the rest of the train batch. Drive a minute on the busy road / ocean (boats, water read-backs).
Answer lines, in order:
1. `read-back buffers (READBACK-POOL-1, observer on, ...`: creations a frame and the ms a frame, largest one. (A) creations ~0 and ms ~0: the pool is not where frame time goes (U_Lim answered). (B) creations in the tens a frame with a largest of tens of ms: stalls are real here.
2. `pool: takes T = hits H + ...`: hit rate H/T (expect low in the first seconds, high after warm-up); `not finished` > 0 with hits low = the ticket rule is holding buffers longer than the frame (then a lag-free ticket per submission is the next step, I_Lim).
3. `unaccounted 0` twice. Any nonzero = bug (also warns).
4. `held ... MB ... (cap 256 MB)` and `evicted`: whether 256 MB is enough or churns.
5. Judge by `creations a frame`, `ms a frame` and the largest creation (1 % lows), not by mean frame ms (noise 2.6 ms). No picture judgement needed. A count-only phase A is the same exe with `VICTORY_READBACK_POOL=count` (no baseline run is asked for: compare with the line's own creations and the ledgered number).

## Not verified
- Nothing ran in the game. How many creations a frame there are and their time: UNKNOWN (U_Lim) until the line is read.
- Whether a pool hit is cheaper than a creation on this driver (a committed READBACK allocation may be fast most of the time and spike rarely; the pool buys the spikes, CLAIM from Whiplash, not measured here).
- Other `read_back_buffer` callers (spans, card_steps, native_* tests/probes) are counted but not pooled: their buffers are not given back by a list. I_Lim (cost), not a hardware limit.
- Class-sized buffers waste memory up to 2x the ask (power-of-two); bounded by the cap and by the number of lists in flight.
