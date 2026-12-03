# MAX-FASTALLOC-1: mimalloc (feature) + copy_split_fine (live), batch 9f

Branch `exp/max-fastalloc` (worktree `build-max-fastalloc`, from exp/max-batch9d 453b55735), tip **5f6092099**. Not pushed. Identity Marsietiss noreply; commit carries Credit lines for FIocker (trustno1-coder/VIctory-NVIDIA#1487) and qlfu (#3889).

## Kit (GDKX 10.0.26100.9661, [kit-dir:52e6d8ab])
The kit says nothing about host allocators or our host-copy filtering. Both changes here are host-side only and must not change any byte the GPU or the title sees: same-output changes (proved by tests below for the copy part; the allocator only serves our Rust-side blocks).

## 1. mimalloc behind a cargo feature (default off)
- `apps/victory`: optional dep `mimalloc 0.1.52` (default-features off: no secure mode, no C heap override), feature `mimalloc = ["dep:mimalloc"]`; `#[global_allocator]` in main.rs under `cfg(all(feature = "mimalloc", not(feature = "diagnostics")))` (diagnostics builds keep copystat's counting allocator). Upstream #1487 put it unconditionally in victory-gpu; ours is opt-in, binary only.
- Cargo.lock: +mimalloc 0.1.52, +libmimalloc-sys 0.1.49 (checksums identical to #1487's lock), cc 1.11.3 already locked. Resolved offline from the local registry cache; builds are `--locked`.
- License: both crates MIT (C sources MIT, Microsoft / Daan Leijen): GPL-3.0 compatible; CREDITS.md updated.
- Windows MSVC: builds clean (cc compiles the C part; +131 KB exe). The plain exe has no mimalloc string; the -mi exe has.
- Evidence to expect: [T] JSa25 5090 copies 10.6-11.8 -> 8.3-8.6 ms, preparing 19.4-20.6 -> 18.0-18.3, frame 27.4 -> 23.5 ms. Older scout notes: Peppa #18 5080 open world -5.6 ms median, but an FX sweep on a 5080 saw ~0 ms. So: A/B in the city/open world, not boot/cutscene.

## 2. copy_split_fine (VICTORY_COPY_SPLIT_FINE, live, default 0 = old)
- 1 = `take_all` goes wide from 256 KiB in 64 KiB parts (0: from 1 MiB in 256 KiB parts) **and** `send_copied` upgrades only CARDED entries whose range touches the copy (CARDED now stores `(start, end, Weak)`; `carded_in`). The `send_copied` per-copy range check stays on both paths. card_dirty's walk (~1064) only got the tuple pattern; no filter there (it takes every touched copy, no range).
- Registered: perf::ALL (75), modmenu SWITCHES (95), registry test asserts choice 0 = "0".
- Same-output tests (`shadow::copy_split_fine_tests`, 3/3): random runs split old vs fine cover the same bytes with the same `known`, apart and in order; `take_all` old vs fine on 6 MiB of random title bytes leaves byte-identical copies and the same count (24 cases above/below both thresholds, wide path active); `carded_in` + the check hands the same copies in the same order as the old walk (2,000 random ranges, dead entries, len 0).
- Targeted tests (--test-threads=1): shadow:: 85 pass + the split test fixed and rerun alone (3/3 copy_split_fine_tests), 1 ignored, land:: 9, registry 1, perf:: 6, modmenu 48. (shadow:: takes ~3 min.)

## Exes (lean, `cargo build --locked --release -p victory`, -j 8, own target dirs target-plain / target-mi)
| exe | sha256 (first 8) | pdb |
|---|---|---|
| victory-batch9f.exe (no mimalloc) | 6EDBBB41 | FF0F3C6A |
| victory-batch9f-mi.exe (--features mimalloc) | 8CB2363D | B7A7C8E0 |

Copied to `W\play-coolfox\` and `W\freezerun-20261129-213123\Mangrove-0.3.0-dev.1\play-coolfox\`. Launchers `Play-max-batch9f.cmd` / `Play-max-batch9f-mi.cmd` from the freezerun Play-max-batch9d.cmd (LF endings kept as that file has; THROTTLE_PROBE=0; `VICTORY_COPY_SPLIT_FINE=0` added; run tags max-batch9f / max-batch9f-mi). Note: `W\play-coolfox\Play-max-batch9d.cmd` still had THROTTLE_PROBE=1 (the freezerun copy had the fix); not touched.

## Judge
- Allocator: 9f vs 9f-mi, same spot, copies / preparing / frame lines (warm cache). Same switches otherwise.
- copy_split_fine: live ABAB (set_switch copy_split_fine 0/1) at the heavy spot; watch "copying"/refresh ms and preparing. Output must be identical; only time can change.
