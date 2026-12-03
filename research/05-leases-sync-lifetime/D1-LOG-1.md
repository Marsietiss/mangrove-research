# D1-LOG-1: D1 stage 1, the card-side diff-log arm (count only; MAX-agent, 2026-12-02)

Stage 1 of D1 (`D1-VERDICT.md`: BUILD THE COUNT ONLY). The card byte-compares a flagged piece (C, the copy's bytes, against H, its CPU side) over the declared range, writes the differing dword runs into a log, and the CPU **counts** them after the fence. **Nothing is applied**: no title byte is written by this path; the CPU still fetches and merges as today. Off by default, off = byte-identical.

Branch `max/d1-log` off `max/back-split` (`5717ac1cf`), worktree `build-d1-log`. Design/refutes read first: `D1-DESIGN-1.md` (§2), `D1-REFUTE-COST.md`, `D1-REFUTE-CONTRACT.md`, `D1-VERDICT.md`, `BACK-SPLIT-1.md`, `DARK-MAGIC-1.md`.

## What was built

| where | what |
|---|---|
| `crates/victory-gpu/src/host.rs` | `CARD_COMPARE_LOG` (HLSL, `VICTORY_D1_LOG`): 256 threads over one piece, each a contiguous 256-byte stripe; reads the piece's `differs` bit (the hash compare's flag is the piece selector), compares `now` (C) with `stage` (`Card::staging`, H, an SRV) over the **declared** span, and writes runs (`u32 offset, u32 len, bytes`) at the piece's slot cursor; one `u32` a piece in a separate `meta` buffer: bit 0 overflow, bits 1..15 runs, bits 16..31 differing dwords |
| `host.rs` `CardWork` | `log: Option<LogWork>`: the log pass's pipeline, a device buffer for the runs (`VICTORY_D1_LOG_MB`, default 16 MiB), the mapped `meta` buffer (separate from `differs`, P1-3), the pass's query heap/read-back (GPU ms), and the slots taken. Made only when the switch is on |
| `host.rs` `card_record` | a slot per compared, landed range while the log has room (a piece past it is counted as no-slot; its runs still counted); a pair of GPU timestamps per plan; a second UAV barrier and the log dispatch after the compare's passes |
| `host.rs` `card_back`, `relay_card_back` (`CardWork::read_log`) | after the plan's fence: pieces compared/flagged (coverage), runs, dwords, log MB, overflowed/no-slot/empty, picked, and the pass's GPU ticks. A plan is read once |
| `host.rs` `lines` | `crate::d1log::line(frames, timestamp_frequency)` |
| `d1log.rs` (new) | the switch, the counters, the line, and the CPU reference of the run rule (tests) |
| `host/card_passes.rs` `LogBatch` | packs 5 spans a dispatch (52 root constants + the five root views' 10 = 62 <= the 64-DWORD root cost) |
| `indirect.rs` | WARP test `warp_d1_log_writes_the_runs_it_finds` |

### The line

```
d1 log per frame (VICTORY_D1_LOG=count): N pieces compared, F flagged (P %); differing dwords D in R runs (A a run),
a log would carry L MB a frame; the card pass X.XXX ms a frame (the card's own timestamps, T plans timed, K dispatches);
O flagged pieces overflowed their slot, S had no slot (Q %), E flagged pieces were empty; picked ranges M pieces
(compared, not landed)
```

`the card pass X.XXX ms a frame` is the key number (D1's unknown; the kill bar is 3 ms). It is the sum of each plan's GPU
timestamps around its log dispatches, over the frames of the second.

### Switch

| name | values | default | effect |
|---|---|---|---|
| `VICTORY_D1_LOG` | `count` (or `1`) | unset = off | the card byte compare + log + counts; off = no shader made, no buffer, no dispatch, no line |
| `VICTORY_D1_LOG_MB` | 1..256 | 16 | the log's device buffer; a piece past it is counted as no-slot (runs still counted) |

Off = byte-identical: every new path is behind `d1log::on()` (one `OnceLock` branch in `make_card_work` and `card_record`).

### Guards the brief named

- **Declared span only:** the shader clips `[max(lo, roundup4(decl_from)), min(hi, rounddown4(decl_to)))`; `[span.from, span.to)` is the declared range, which `Shadow::update`/`update_around` leaves alone while the flight is pending (the compare reads H there). Dword-granular inward clip: at most 3 bytes at each end of a range are not compared (never a byte outside it).
- **A piece in two plans:** each plan has its own `differs`/`meta`/log slice (`at`, `log_at`), so both plans' flagged dispatches accumulate; a group whose own flag is clear writes nothing (it never zeroes another range's entry). A piece in two ranges of one plan counts twice (the compare dispatches it twice too).
- **`log_meta` separate:** its own mapped buffer, indexed as `differs` is; never written by a clean group (P1-3).
- **WIDE:** 256 threads, contiguous stripes (16 uint4 loads a thread), not the narrow 64-thread/64-step form.
- **Capacity:** the log is `VICTORY_D1_LOG_MB` (default 16 MiB, 4096 slots of 4 KiB) shared across the plans in flight; a piece past it is counted as no-slot and its runs are still counted (only the small entry write is skipped, not the compare or the H read). The line prints the no-slot share; if it is large in the stage-1 run, rerun with a bigger `VICTORY_D1_LOG_MB` before quoting the card pass as complete.

## Must-fail, demonstrated (failing-before / passing-after)

The WARP test `warp_d1_log_writes_the_runs_it_finds` is the control: a planted run must be counted, a zero-difference piece (and a clean `differs` flag) must write nothing, a run outside the declared range must not be counted, and the batched form must find each span's own piece.

- **A planted run must be counted.** The shader's emission was removed (`return;` after the flag check): the test failed at `one run of two dwords: left (0, 0), right (1, 2)`. Restored: it passes.
- **The declared range must be the one compared.** The clip was dropped (`a0 = lo; b0 = hi;`): the test failed at `the run at 2048 is outside [4096, 8192): left (1, 2), right (0, 0)`. Restored: it passes.
- **The switch off must count nothing.** `nothing_is_counted_when_the_switch_is_off` calls `stamped`/`range` with `VICTORY_D1_LOG` unset and asserts the counters are unchanged; removing the `on()` guards in those functions makes it fail.
- **The card-clock.** The arithmetic is unit-tested (`the_card_clock_reads_positive_when_timed`); the pass's real >0 is the stage-1 run's to show (the line reads `no plan timed yet` if no timestamp arrives, so a missing clock is visible). Not claimed as proven on hardware here.

Two build defects were found and fixed by these tests (kept as evidence that they bite): the batched root signature first exceeded D3D12's root cost (60 constants + five root views = 70 > 64; now 52 + 10 = 62), and the group's `meta` store raced its atomics under `GroupMemoryBarrierWithGroupSync` (now `DeviceMemoryBarrierWithGroupSync`). Both were caught by the WARP test before any run.

## Built and tested

- Branch `max/d1-log`, commit **`aaaf0efff`**, base `max/back-split` **`5717ac1cf`**; worktree `build-d1-log` (clean). One commit.
- `cargo test --profile diag -p victory-gpu --features diagnostics d1`: **10 passed, 0 failed** (the 6 `d1log` unit tests and `warp_d1_log_writes_the_runs_it_finds`, including its batched arm).
- `cargo test ... card_passes`: **4 passed, 0 failed** (the `LogBatch` layout test).
- `cargo check --profile diag -p victory-gpu` (no diagnostics): **exit 0**.
- `python -I tools/check.py build-d1-log --base 5717ac1cf --groups unified_back,keep_left,shadow,inplace,replan`: **`- 00:57 CHECK build-d1-log aaaf0efff vs base 5717ac1cf: unified_back 6/0; keep_left 0/0; shadow 87/0; inplace 9/0; replan 23/0; NO NEW FAILURES; log check-logs\20261202-005211-build-d1-log.log`**.
- Exe: `cargo build --profile diag -p victory --features diagnostics`; sha256 **`1835f0d91e272d2d3a207f7a3dff1e5142ee267dbe790d69e8ab7a01bff2432f`**, 20,008,960 B; `--version` -> `victory 0.1.0`; staged at `rel045-dev2-check/d1-log/play-coolfox/victory.exe` (the rig copied from `back-split`, `my-settings.txt` comment-only, no `VICTORY_` line). The exe contains `VICTORY_D1_LOG` and the line's text (checked).
- Run spec **`tools-ab/exp-d1-log-heavy-256.json`** prepared, **NOT run**: 256 lists, `WC_NO_BACK=2`, `MIN_KB 256`, `UNIFIED_BACK 0`, `CARD_STEPS 2`, heavy spot `(-2058.0, -5257.83, 5.99)`, clock 12, `VICTORY_D1_LOG=count`, `VICTORY_BACK_SPLIT=1` (no CPU count pass), three 60 s phases, `max_minutes 20` so it runs to `exit.txt` (the prior heavy arm was cut ~100 s with no `exit.txt`).

## What was NOT checked

- No game run by this agent (MAX gate + one game at a time). The count itself is not run; the spec is prepared.
- The card pass's real ms, H's PCIe rate, and whether it hides: the stage-1 run reads them.
- The apply (stage 2) is not built: P0-1/2/3 of `D1-REFUTE-CONTRACT.md` stand. This stage avoids them by not applying.
- The shader counts runs at dword granularity (as `put_changed` stores and the CPU count counts); a run crossing a thread stripe counts as two (the line's run count is a little high; the CPU reference coalesces).