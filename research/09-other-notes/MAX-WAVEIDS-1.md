# MAX-WAVEIDS-1: split-wave thread IDs when the group is not a multiple of 32 (2026-11-30, read-only audit)

Kit: GDKX 10.0.26100.9661 ([kit-dir:52e6d8ab], docs read, own words, nothing copied). Tree: build-max-batch9d 453b55735. No code change, no build, no game.

## Verdict
| Question | Answer |
|---|---|
| Real in ours? | **Yes** (latent). `wave_base` hands out bases in arrival order and has no tail case: lower.rs:4917-4926 |
| Title programs where the order matters | **1** of 2,763 compute programs: `d5f011b145497918` terrainshadows:CS_ComputeTerrainVisibility, numthreads 6x6x1 = 36 |
| Seen in a run? | **Never**: 0 of 291 run logs (51 rig + 240 W\bvh-runs) translate it; not in tools-victory\live-hashes.txt |
| Explains an open picture bug? | **None** |
| Fix | Small: about 25 lines + switch + tests, half a day; no game run of its own |

## Compute programs with a group that is not a multiple of 32
Source: rig book `freezerun-20261129-213123\Mangrove-0.3.0-dev.1\bvh-runs\cache-max-batch5\pipelines\known-shaders.bin` (2,763 compute containers: 1,166 wave64, 1,597 wave32). Names: tools-victory\names.txt.

| Class | Count | On the counter path (`wave_base` emitted) |
|---|---|---|
| wave64, 1 thread (1x1x1) | 63 | not checked one by one; one thread = one wave, base 0 either way |
| wave64, 2-31 threads | 5 | 1: `49460c1d1b5fafa0` |
| wave64, over 32 threads | 3 | 1: `d5f011b145497918` |
| wave32 (console), not a multiple of 32 | 39 (9 over 32) | 0: never the counter (it needs a console wave64 program) |

| Hash | Program | numthreads | LDS | Host form (batch9d exe, host wave 32) | Affected |
|---|---|---|---|---|---|
| d5f011b145497918 | terrainshadows:CS_ComputeTerrainVisibility | 6x6x1 = 36 | 512 B | WaveSize 32, counter + exchange | **yes, by arrival order** (one full wave + a 4-lane tail) |
| 49460c1d1b5fafa0 | subsurfacescatter:CS_SSSTileClassification | 4x4x1 = 16 | 512 B | WaveSize 32, counter | no while the 16 threads are one host wave (order cannot matter); used in every run |
| 0deb101f3fa10764 | RiverSimPacket:CS_HighDetailDeltas_UnpackPatchCubics | 4x4x1 = 16 | 512 B | WaveSize 32, host thread IDs | no |
| 9991e29feaa26e3e | cascadeshadows_classify:CS_ShadowTileClassify | 8x6x1 = 48 | 0 | no wave size, host thread IDs | no |
| 7b2c3c1db2298f44 | cascadeshadows_classify:CS_ShadowTileBalanceRTCost | 8x6x1 = 48 | 0 | same | no |
| 1b665832ef2a0ca6 | cascadeshadows_classify:CS_CopyShadowTileCounts | 25x1x1 | 0 | same | no |
| a5b1c338a9607317 | sky_system:CS_DirectionalLightTransmittanceLUT | 16x1x1 | 0 | same | no |
| cdd3d1fbc03932e7 | ptx_prerender:ptfx_CS_LightModeData_Reset | 8x1x1 | 0 | same | no |

Console wave32 programs over 32 threads (f4f7181d 9x9x1; aab8d771, f29631e8 81x1x1; fc73d22e, 7b27b57e, 28e11e62 28x9x1; d8d7c595, 0dc79327, c72cd186 28x36x1; water tessellation and micro geometry): all translate with the host's own thread IDs (no lane index, no counter), so they are not affected either.

How it was measured: Python parse of the book (stage 5 records, FSSM compute record: wave32 flag, numthreads, LDS). The 17 containers above were then translated offline with a copy of `victory-batch9d.exe` (`translate --list`, VICTORY_HOST_WAVE=32, VICTORY_EMIT_DUMP in the session temp folder) and the DXIL read with the Windows SDK `dxc -dumpbin`. That ran for seconds on one core while GAME-LOCK was held by ab.py; it wrote no cache. The extracted containers and dumps were deleted afterwards. Not found on disk: WAVE64-WHY lines (stderr is not in victory.log).

## Contract (question first, own words)
- **IDs each lane must see:** a group's threads are numbered 0..N-1 (N = x*y*z of the compiled numthreads). The compiled program derives the group thread ID, group index and dispatch thread ID from that number and the compile-time group size, so every number must occur exactly once per group.
- **Wave size:** fixed per program at compile time: 64 by default, 32 by a compile define. The SM 6.6 wave-size attribute is not supported. A group is at most 32 waves.
- **Group not a multiple of the wave size:** the group gets as many waves as it takes to run all its threads, so the last wave is partly filled and its other lanes do nothing (a 1-thread group is one wave with the other lanes wasted).
- **Kit silent:** it never states that lane L of wave w holds thread w*W+L, nor which lanes of the tail are live. Both are implied by the 8x8 wave64 guidance (cross-lane sharing addressed from the thread index) and by our own decode (the thread ID arrives per lane). The host side needs an original test.
- Kit docs used ([kit-docs-root]/): d3d12_xs `...setcomputeshaderlaunchparametersx.md`, `[kit-ref:0c2e264b]`, dxcapi_x `[kit-ref:311ad529]`, shadercompiler `[kit-ref:2b61b6cb]`, xfest2022 `gr01` and `gr06`, xdd2024 `[kit-ref:43b0400f]`.

## 1. Our code
- **Where:** `halves` is set for a console wave64 compute program lowered to host waves of 32 (lower.rs:2156-2160; paired form 2019-2021). `wave_base` (4889-4927): every thread zeroes one LDS dword, group barrier, then lane 0 of each host wave does an atomic add of 32 and the wave takes the old value. Thread = base + host lane (4944-4946), then x = f % X, y = (f / X) % Y, z = f / (X*Y) (5489-5510).
- **Arrival order:** the base is whatever the counter held when the wave's lane 0 got there. D3D12 defines no order between the waves of a group after a barrier, so the order is not defined. Whether the 5080 driver happens to run the tail last is not measured.
- **Partial wave:** we do not detect one. Nothing reads the wave's lane count, and every wave adds 32.
- **Exact wrong condition:** counter path, N % 32 != 0, N > 32, and the host wave with fewer than 32 lanes reaches the add (lower.rs:4922) before a full wave. The tail then takes a base below 32*floor(N/32) and a full wave takes the last base, so 32 - N%32 lanes get IDs of N or more and as many IDs never occur.
- **For d5f011b1 (N = 36):** tail first gives IDs 0-3 and 32-63. The modulo wraps 36-63 onto 0-27, so texels 28-31 of each 6x6 tile are never sampled and the tile's wave-wide MIN is taken over 32 of 36 samples. Two threads write the tile's one result, with the same value. Effect: a slightly wrong terrain visibility value, no wrong address.
- **Also assumed, not checked anywhere:**
  - the host packs N threads as floor(N/32) full waves plus one tail (two partial waves would be wrong in any order);
  - lane 0 of every wave is live (it does the add);
  - the tail's live lanes are 0..r-1.
- **Not affected:** paired form (refuses groups that are not a multiple of 64, mod.rs:1146), wave-wide form (64 or 128 threads only, mod.rs:1036-1040), cascade split (host group 64), DispatchX thread counts (the host group stays full, lower.rs:2984).

## 3. Open picture bugs
| Bug | Could wrong IDs explain it? |
|---|---|
| hair colour, white tree flashes, black labels, green far tree tops, interior haze, one car's rear hatch, texture flicker, wrong skinning | **No.** The one order-dependent program is a terrain shadow visibility pass that no logged run has translated; no hair, vegetation, text, vehicle, skinning or texture program is on the counter path with such a group. |

49460c1d (skin SSS tile classification) would only go wrong if the 5080 split a 16-thread group into several waves, which is unmeasured and matches no open bug.

## 4. Fix design (own implementation, switch `VICTORY_WAVE_TAIL_IDS`, default off)
- **Lowering** (lower.rs `wave_base`, non-paired branch, only when the switch is on and N % 32 != 0):
  - full = the wave's entry ballot has all 32 bits (`waveActiveBallot`, already emitted elsewhere);
  - add = lane 0 and full ? 32 : 0, so the tail never touches the counter;
  - base = full ? counter value : constant 32*floor(N/32).
  - Groups that are a multiple of 32 keep today's code byte for byte; the paired branch is unchanged.
- **Cache:** add the switch name to the key list in shader_cache.rs:65-88. Any translator source change re-keys every shader, so the test build gets its own VICTORY_CACHE_DIR (for example cache-max-waveids) and is warmed before judging, as the wave64 track did.
- **Tests (victory-shader, on the 5080, in a gap with no queued runs):**
  - T0 probe (ignored): what the card does with WaveSize-32 groups of 36, 6x6, 48, 16, 4x4: lanes per wave, lane compactness, and how often the tail takes base 0 over many dispatches. It settles the three unchecked assumptions.
  - T1 reproducer, fails first: `native_of(body, true, 36)` with LDS, each thread adds 1 at uav[thread]. A test-only hook delays full waves before the add so the tail arrives first. Today words 4-31 stay 0; with the switch every word 0-35 equals the group count and 36-63 stay 0.
  - T2 census: `translate --list` over the book, switch off against on: only d5f011b145497918 and 49460c1d1b5fafa0 may differ; both must validate and make pipelines.
  - T3: existing wave64, permlane and sky-lds tests unchanged.
- **Judging in game:** no route we run dispatches the affected program, so no picture can improve. It is a parity check: switch 0 against 1 at the shop-front spot must look the same (skin SSS is the one used program whose translation changes), with frame time unchanged and the same "shader translated" compute set. Ride it in a batch that already re-keys shaders; do not spend a run on it alone. If a later log names d5f011b1, judge terrain shadows there.
