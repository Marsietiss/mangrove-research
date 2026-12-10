# GDKX-OPEN-LIST: the rest of the open list, checked against the kit (2026-11-29, about 17:40 PC clock)

Kit: GDKX 10.0.26100.9661 (October 2026). Source: complete\[kit-dir], inner
`[kit-dir]` (already at [kit-dir:935bdcc1]...).
55 doc members extracted, all CRC OK, into [kit-dir:df7b46f9] (660 KB; C: had 31.7 GB free).
Headers used: the Series [kit-ref:bde48fb1] and [kit-ref:106796dc] copies. Text search script in scratchpad, outside every repo.
Code: build-exp-batch25 at a5eda3719 (read only). Logs: bvh-runs\20261129-165459-exp-batch25off-series-s-play\victory.log (run 165459),
170813 (dev.23-best). Everything below is in our own words. Nothing was built or run. No commits.
Tags: KIT = the kit says so; CODE = our code at file:line; LOG = seen in a run log; INFER = our reasoning.

## 0. Cross-topic, for FLICKER-3 (suspect A0 #996). This is the most useful kit result here
- Kit: `[kit-ref:a0a121ce]`, `[kit-ref:ba7f01ef]`,
  `[kit-ref:8f7f823d]`, `[kit-ref:5c011785]`,
  [kit-ref:bde48fb1] around line 17192.
- KIT: on Series, mesh dispatches are one-dimensional. The 3-count DispatchMesh argument struct is marked unsupported. Y and Z must be 1.
  An indirect mesh record is 16 bytes: group count X, then a reserved word that must be 0, then payload address bits 39-36, then payload
  address bits 35-4. The header comments say word 2 also stands in for base vertex (the parent group id) and word 3 for base instance
  (the address the mesh shader's GetPayload reads). An amplification pass writes these records. Its PSOs cannot themselves go through ExecuteIndirect.
- What this means for A0: the dev.21 code took words 1 and 2 as y and z and used min(y,1) and min(z,1). Word 1 is always 0 on the console,
  so dev.21 CANCELLED EVERY mesh-X indirect record. #996's (X,1,1) has the right group count: those draws are now drawn for the first time.
  CODE: indirect.rs:136-145 and indirect/batch.rs:96-108 write (X,1,1) into the host record. Words 2-3 (parent group id, payload address)
  are not passed on. list.rs:2176-2192 `dispatch_mesh_x` ignores `_payload` and drops indirect calls. victory-shader has no payload or
  base-instance input for the mesh stage (grep: no hit).
- INFER: if a mesh shader the title binds reads its payload or parent id, the newly drawn meshlets get wrong per-group data. Wrong
  depth or velocity from them would make the TAA throw its history away, which fits "like TAA isn't running". Run 170813 binds mesh
  pipelines 65f77591, 2eae3bf9, d4111a6e, b188c597, a97a5ee6, 83210228, 9c6c7fb3 (LOG, "first bind ... stage=mesh").
- Test: (a) no run: check the saved mesh shaders of those hashes for reads of the base-vertex/base-instance user SGPRs. That tells whether
  the lost words matter. (b) The A0 live switch on FLICKER-3's bisect exe answers the flicker by eye. (c) A lane test can prove that the
  host record keeps X and drops words 2-3. Only the game shows whether the title needs them.

## 1. Green far palm crowns (neon green impostors)
Kit read: `[kit-ref:9366ec29]` (and the UAV twin),
`[kit-ref:a6517c55]`, `[kit-ref:f1533fe9]`,
`[kit-ref:d40492d2]`, `[kit-ref:e7477d0a]`,
`[kit-ref:382200ae]`, [kit-ref:4f4e9ff9] and [kit-ref:af318c51] (the xfest2022 gr01 and gr06 talks), [kit-ref:106796dc]:237-313.
- KIT: a null descriptor behaves as in D3D11 on the console too: reads give 0, writes are dropped. A debug flag reports draws that read a
  null descriptor. The kit says this can be expected and harmless, so shipped titles may bind nulls in unused slots.
- KIT: there is no YCoCg guidance anywhere (full-text search of all 9,041 docs). BC5 shows up only as a data-format enum, as Series S
  memory advice, and as a DirectStorage "shuffle" mode. In that mode the platform rearranges BC4/BC5 streams in memory and the title runs
  a compute pass to restore the byte order.
- So a console read of a null descriptor would also be (0,0,0,0) and show green after the 0.5 chroma subtraction. The title never shows
  green on the console because it never samples null there: in unified memory a texture's bytes are always at its address, at worst
  stale or a lower mip. Our "waiting/unmade" null is something our emulator adds. A neutral 0x80 stand-in decodes to zero chroma and a
  flat normal, the closest we can get without the real bytes. The kit supports #1179 part 3.
- CODE: neutral_for at descriptor/host.rs:533, used by the mirror at 2722. Still null at unmake 3014, make_at 3280 and the waiting branch
  3927 (null_for 5467). The port behind VICTORY_NEUTRAL_UNMAKE=1 (exp/green-trees 711a53e53) covers all three. LOG 165459: the SHOW_AFTER
  path already shows the neutral texture in 13,069 of 15,000 slots, so the null paths that remain are the ones the port fixes.
- Ruled out by the kit plus our code: DirectStorage BC5 shuffle. dstorage.rs:1161-1167 refuses swizzle bits 5-20 with a warning
  (1863-1864). Runs 165459 and 170813 have 0 "dstorage: request failed" lines, so the title does not use the shuffle modes.
- Test: no new run. The queued scoutapply1/greentrees run (NEUTRAL_UNMAKE=1) is the test: neon crowns should turn gray, then real.
  Unit test: already exists (a_texture_not_there_yet_has_a_neutral_stand_in). One more is easy to add: with the switch on, the
  waiting branch hands out neutral, never null.

## 2. Intermittent light staircasing around player/objects under heavy load
Kit read: `[kit-ref:382200ae]` (DRS, VRS, FSR sections), `[kit-ref:51d021ec]`,
`[kit-ref:fead771f]`, `[kit-ref:be08e135]`, `[kit-ref:80b8024c]`, `[kit-ref:4b7cd168]`,
`[kit-ref:c3fe13b7]`, `[kit-ref:43b0400f]`.
- KIT: on Series S the kit recommends dynamic resolution scaling and VRS, paired with FSR. It names VRS's visible "squares" as a known
  artifact that FSR reduces. The DRS paper has the title compare GPU time from its own timestamps with the frame budget, then lower or
  raise resolution.
- Hardware VRS can be ruled out: CODE list.rs:2706 (slot 0x3e0, newer 0x3f0) goes to `ignored_state` (list.rs:1998). We always shade at
  full rate, so we cannot make VRS squares.
- Lead backed by the kit: the title's GPU timestamps drive DRS. CODE queue.rs:973-995: the title asks for 4 GPU timestamps a frame, in
  start/end pairs. We write them when the frame's submissions land, so a pair normally reads about 0 ms and the title thinks the GPU is
  idle. Under heavy load the start and end can land with different submissions, milliseconds apart. spans.rs:148-170 already counts
  these ("groups written at one time"). The title would then see GPU-time spikes and its DRS (or a load-scaled lighting pass) would
  drop resolution for a few frames. That matches "intermittent, heavy load, around the player". The game folder ships
  amd_fidelityfx_upscaler_xbox.dll, so a DRS-plus-upscale path is plausible. INFER, not proven: no run has ever had VICTORY_CARD_SPANS=1
  (0 of 287 run logs have "a viewport of the title" or "GPU timestamps the title asked").
- Test (no build): add VICTORY_CARD_SPANS=1 to the queued green/light capture launcher. In heavy moments look for "groups written at one
  time" above 1 a frame together with new "a viewport of the title" sizes. Then a 2-minute launch with VICTORY_GPU_LOAD_MS=40 (start only:
  OnceLock, queue.rs:979-985). This tells the title every frame is heavy. If the light staircasing then shows all the time, calm scenes
  included, it is the title's load-adaptive path reacting to our timestamps. Fix candidate (unit-testable): write each pair with a fixed
  gap at the end write (rewrite the start word too), so how landings are timed never reaches the title.

## 3. Stretched animated NPCs above 32 lists in flight (title ring reuse paced by frame events)
Kit read: `[kit-ref:d9db9f60]`, `[kit-ref:f03dc5b6]`,
`[kit-ref:c5a8bfb3]`, `[kit-ref:bfd48dce]`, `[kit-ref:eddba78c]`,
`[kit-ref:a34da578]`, `[kit-ref:1651ecd0]`,
`[kit-ref:9abd9f6e]`,
`[kit-ref:4b9ffd3f]`, `[kit-ref:280507b5]`,
`[kit-ref:1a1188b2]`, `[kit-ref:dd45ffc9]`; [kit-ref:bde48fb1] 22511 (statistics signature).
- NEW LOG FACT (GENERAL-FINDINGS 4.1 said it was never recorded): run 165459, 14:55:01 and four later calls: `frame interval title=16.667ms period=3 flags=0`.
- KIT: with period P the CPU may be up to P-1 frames ahead of display. If a frame misses its deadline (the end of the interval P-1 after
  its origin), the next origin is held until that frame has flipped. A new origin is signalled only when earlier frames have finished
  and reached the display, or their deadlines are still ahead. With P=3, when origin N returns, every frame up to N-3 has finished on
  the GPU and flipped. A title can therefore reuse per-frame ring slots with no fence of its own, as long as it keeps at least 3 slots.
  The token is opaque, made at origin, and passed to PresentX and the statistics. The command-queue ring sizes in the device parameters
  are the platform's own rings, not the title's.
- CODE: our origin is clock-only. frame.rs:335-397 never looks at landed work. frame.rs:120-123 logs the period and does not use it.
  ExecuteCommandLists2X drops the frame token (queue.rs:754). GetFrameStatisticsX returns count 0 (frame.rs:501-512); its signature
  matches the header. The only back-pressure is the present gate (behind.rs:904-909, "frame before is sent", not landed) and the
  late-wait list cap.
- Verdict: the kit contract is "origin N implies frame N-3 done". We break it in principle, but only if landing lags 3 or more title
  frames. STRETCH-CAP-2 and run 163349 measured depth 33-40 lists at caps 32/64, about 0.15-0.2 frame at about 213 lists a frame (INFER
  on units). That is far below 3 frames, so fever308's pacing class is UNLIKELY unless the title keeps fewer ring slots than its period.
  Stretch stays DROPPED at 32; this only matters if the cap-64 gain is wanted.
- Test (only if main wants cap 64): log at each origin the title frame N minus the frame of the last landed present (max per 5 s). Use the
  ECL2X token so each submission maps to its frame exactly. If the max stays at 2 or less at cap 64 while NPCs stretch, the pacing class
  is out. If it reaches 3 or more, add a switch that holds origin N until the present of N-period has landed (the kit rule). A unit test
  can prove the gate's logic (frame.rs tests: waits_end_on_ticks_and_count_frames). Only a run can say whether the title relies on it.

## 4. Low-RAM OOM on 16 GB PCs: what the title assumes about memory
Kit read: `[kit-ref:345b9b62]` (budget table), `[kit-ref:543a145e]`, `[kit-ref:8404e421]`, `[kit-ref:d132d0a4]`,
`[kit-ref:1c3fa798]`, `[kit-ref:ef5416f1], [kit-ref:5d0cef23], [kit-ref:bce4b619]`,
`[kit-ref:382200ae]`, `[kit-ref:a96955ae], [kit-ref:c864fa84], [kit-ref:3b6e88f5], [kit-ref:edf8f017], [kit-ref:4e36b633]`, `[kit-ref:0a4c2c6d]`, `[kit-ref:1736f258]`.
- KIT: title memory is a fixed budget picked by the console and the title's config. Series S: Standard 7,998 MiB (7,904 GPU-optimal + 94
  standard), Advanced 8,572 MiB (8,032 + 540). Series X: Standard 10,208 MiB, Advanced 13,312 MiB (about 10 GiB fast + 3 GiB standard).
  XMemVirtualAlloc with 64 KB or 2 MB pages hands back uninitialized memory with every physical page assigned at allocation time,
  nothing deferred to first touch. So the title expects its whole budget to be resident and usable at once.
- TITLE CONFIG (read, not kit): [game folder]\MicrosoftGame.Config sets XboxLockhartTitleMemory=Advanced and
  XboxAnacondaTitleMemory=Advanced. Our runs are series-s, so the title's world is 8,572 MiB.
- CODE: console.rs:22-27 reports Series S as (0 GPU-optimal, 7,776 MiB) and Series X as (10 GiB, 3.5 GiB). The kit says S Advanced =
  (8,032, 540) MiB and X Advanced = (10,240, 3,072) MiB. dxgi.rs:154-163 hands the same split to the adapter description, so on Series S
  dedicated video memory reads 0. xmem.rs:2177-2190 sets the working-set limit from it. I found no title-budget check in XMemVirtualAlloc
  (xmem.rs:133-250) or XMemAllocatePhysicalPages (867-940): over budget, the title never gets a failure. Earlier notes say the title does
  not call the statistics in game, so the wrong figures are a correctness fix with no proven effect.
- LOG 165459: private 7.5-7.9 GB at 14:55 (about the title's budget). 20.2 GB private at 14:58:46: host copies of title memory 3.7 GB,
  host textures 3.4 GB, 18,613 shared buffers made (7.9 GB made, not alive). INFER: about 8.4 GB of a 16 GB PC belongs to the title and
  the kit says it cannot shrink, because the title sizes to its budget and keeps it resident. Every saving has to come from our
  duplicates, which the console does not have in unified memory: host copies and host textures. Faking a smaller budget does not work
  (exp/lowram TITLE_LIMIT_MB already proved that).
- Test (log only, unit-testable): add the title's own bytes (title_used(), xmem.rs:65-73) and the kit budget to the 5 s memory line.
  "Ours" = private - title_used then shows exactly what to cut on 16 GB. Also correct console.rs to the Advanced figures above (unit test:
  the S/X splits add up to 8,572 / 13,312 MiB). Do NOT make allocations under the budget fail.

## 5. Kit areas still unmined that look most useful for this project
1. Mesh/amplification shader console ABI (d3d12_xs DispatchMeshX, MESH_X records, ExecuteIndirect console tokens in [kit-ref:bde48fb1] around 17192-17230; `[kit-dir:24246bc7]/*` for how payload and parent id reach the mesh shader). Directly decides whether A0's new draws need words 2-3 (section 0).
2. DCC/HTILE compression states: `[kit-ref:bbd853d5]`, `[kit-ref:2c5104f8]`, `[kit-ref:f3a01c36], [kit-ref:c07bd7a9]`, `[kit-ref:a4d1c033]` (title slot 99 per MINE-1). Relevant to TAA history and velocity buffers.
3. Sampler feedback and min-mip SRVs: `[kit-dir:1a30d08c]/*`, `[kit-ref:69127e1b]`, `[kit-ref:bdda411f]`, `[kit-ref:aed174b6], [kit-ref:6d1e887b]`. Streaming and mip clamps behind far-texture problems. Our code has no min-mip view path (grep).
4. Console raytracing: the XDXR traversal shader includes and readme (Series headers), `[kit-dir:f1617385]/*`. Behind CS_RaytracingResolve and probe shimmer (trustno1 #554 family) and reflections.
5. GPU sync and custom fences: `[kit-ref:3f277511]` (local copy), `[kit-ref:d3ef3bbf]`, `[kit-ref:a34da578]`, `[kit-ref:c2bf6b0d]`. Settles the landing/fence and frame-origin contract (section 3) without a run.
