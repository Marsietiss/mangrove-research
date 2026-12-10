# LARP-RC3-PLAY-1: Larp v1.3.1-rc.3-test1 + LARP_RT_COUNTS_VRAM on by default (Sonnet 5.5; no game launched)

Branch `perf/larp-play-rc3` in W\larp-rc3, commit **7e7a49b** on rc3-candidate d0b5a76. Exe: `W\builds\larp-rc3-play\bin\larp.exe` (+ `larp.pdb`, `larp.exe.sha256`).
exe sha256 = `b14f9c2ddf5d5f7045fa2c7e68f5818c240c655ac41ee475d4ec7fdcc158959e` (pdb `42c6b9fa68e191eee4711d13199f09c69e95fb04bd687409d9aa2bf55f3efbef`), 18,433,536 bytes, built 19:37.
Not delivered here (needs the game, MAX's EXPERIMENT): the launch in the rc.2 install, the log line, 6d7fe774 ~0.15 ms, the 30-frame sheet. Not run by me.

## What was picked
- Cherry-picked 3dba4cc (LARP_RT_COUNTS_VRAM) from perf/larp-mem-card. NOT taken: 2d5da90 (FEED_DIRECT), 77183e8 (COALESCE), 8123e69 and the other perf/larp-shader commits.
- Default flipped to ON: `crates/larp-gpu/src/memcard.rs` `on_by_default`: unset, empty, `1`, `on`, junk = on; `0`, `off`, `false`, `no` = old system-memory path. The doc comment on `CountsRoute` (rt.rs) and memcard.rs give the reason: MEASURED 6d7fe774 1.50 -> 0.147 ms/frame (-1.35 ms) on RTX 5080, Balanced, run b1910-memcard.
- Fallback kept: no GPU_UPLOAD heaps (no ReBAR) -> `counts_buffer` falls back to `shared_buffer` (L0), route `SystemFallback`, logged as `host ray tracing counts buffer (LARP_RT_COUNTS_VRAM)` with `route=`. Its test `switch_on_takes_card_memory_and_falls_back_to_system_memory` is kept and passes.
- docs/environment-variables.md: one row added for the switch (default on, `0` = old path).
- Warm manifest: `LARP_RT_COUNTS_VRAM` in RUNTIME_ONLY (list 15 -> 16) + test `memory_route_switches_are_runtime_only`.

## Conflicts and how resolved
One conflict, `crates/larp-gpu/src/rt.rs` near `BOTTOMS` (HEAD side empty). The commit was made on our older base, where `counts_clear`, `counts_dword`, `bottoms_changed` (the OMM micromap path: `crate::omm`, `OMM_AT_BYTES`) exist. rc3 has NONE of them (grep of d0b5a76: no omm module, no counts_dword/counts_clear/bottoms_changed). Resolution: take none of that block, and drop the commit's `COUNTS_IN_CARD` static (its only reader was `counts_clear`); the one fence in `make_ready` after the initial zeroing stays. Doc comments naming the missing readers were rewritten. Also trimmed vs the commit: memcard.rs holds only this one switch (FEED_DIRECT / COALESCE and `FeedDirect`/`level` removed), manifest list has only this name; `NAMES` is `#[cfg(test)]` (it warned as dead code in non-test builds).
graphify-larp (docs/graph/larp-rc2) knows no counts readers for this; it is an older snapshot (still lists the OMM-era layout). The rc3 tree was read by name instead.

## CPU readers of the counts buffer in rc3 (grep `counts_data`, rt.rs)
All of them are behind `#[cfg(feature = "diagnostics")]` (field `Ready::counts_data`, rt.rs:172); the upstream release build (no features) maps the buffer, zeroes it once, and never reads it afterwards.
1. `make_ready`: the initial `write_bytes` zeroing through the mapping + `fence(SeqCst)` for the write-combined route (always compiled). Works with GPU_UPLOAD (CPU writes, write-combined, fence before any list adds).
2. The report's counts snapshot (rt.rs ~4913): `slice::from_raw_parts(counts_data, COUNTS_DWORDS).to_vec()`, a plain read of the whole mapping (diagnostics build only). Works: GPU_UPLOAD is CPU-readable, but write-combined reads are uncached (slow per read, ~136 KB per report; fine for diagnostics, not used in the release exe).
3. `samples(counts_data, ...)` (rt.rs ~4393/5173): `read_volatile` of the site's sample area (diagnostics only). Works the same way.
4. `positions_report` reads the snapshot of (2) through `delta` (no direct map access).
No other crate reads `counts_data`; no CPU writer after startup in rc3. The older-base readers (counts_dword, counts_clear, OMM mailbox) are absent in rc3, so nothing to adapt; they will need the fence/route again if the OMM work is rebased onto rc3.
Checked with `cargo check -p larp-gpu --features diagnostics`: compiles, no warnings (check-diag3.log).

## Tests (all through tools\lock, background; each command text carries "# SEPARATE BUILD: Larp emulator repo rc3 play exe, not integration")
`cargo test -p larp-gpu --lib -- rt:: memcard:: pipeline::manifest` (test1.log): `test result: ok. 22 passed; 0 failed; 2 ignored; 0 measured; 501 filtered out` (the 2 ignored: the s1 device test and an unrelated microbenchmark).
`cargo test -p larp-gpu --lib -- --ignored --nocapture rt::counts_route_tests::card_mapped_counts_read_fresh_on_the_card` (test2.log, s1 device test on the RTX 5080): `test result: ok. 1 passed; 0 failed`.
After the NAMES cfg(test) fix, on the final source: `cargo test -p larp-gpu --lib -- --include-ignored rt::counts_route_tests memcard:: pipeline::manifest` (test3.log): `test result: ok. 17 passed; 0 failed; 0 ignored; 508 filtered out` (includes `card_mapped_counts_read_fresh_on_the_card`, `stale_counts_are_caught` = the must-fail case, `switch_off_never_asks_for_card_memory`, `unset_is_on_and_zero_or_off_is_the_old_path`).
Not run: the full `cargo test --workspace` (CI's) and the 523-test remainder of larp-gpu; the conductor's train does the full check.

## Release build
Upstream CI (.github/workflows/ci.yml "Build release binary") and README: `cargo build --release -p larp` (no features; profile.release = debug line-tables-only, thin LTO; rust-toolchain 1.98.1, x86_64-pc-windows-msvc). Run through the lock (--kind build), `Finished release profile [optimized + debuginfo] in 1m 25s` (build.log), exit 0. Target dir kept (W\larp-rc3\target; C: 70+ GB free). The exe contains the switch name (2 string hits).
Not included in builds\larp-rc3-play\bin: the shader-replace folder, dlss, fsr, D3D12 (the rc.2 FULL install already has them; copy only `larp.exe`).

## Switch table
| name | live/launch | values | default |
|---|---|---|---|
| LARP_RT_COUNTS_VRAM | launch | `0`/`off`/`false`/`no` = system memory (old); anything else = card memory the CPU maps (GPU_UPLOAD + UAV), falls back to system memory without GPU upload heaps | ON |
