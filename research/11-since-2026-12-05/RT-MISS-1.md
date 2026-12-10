# RT-MISS-1: "rays hit 100 %": the missing-instance counter, Larp's two pixel programs, the answered line, the pictures (Opus 5.5; no game run, nothing pushed)

Branch `max/rt-miss` (worktree W\build-rt-miss, from integration 94381084e). Evidence run: 20261207-071042 (Series X, Play-reflect5, exe 6bebf0d95, VICTORY_HOST_RT_POOL=1). Labels: MEASURED / CODE / KIT / EXA / GUESS.

## Answer to the user's 07:19 question "how much rays do we miss now?"
- The 1,383 figure (and the 3,586 at the end of the run) is **not a number of missed instances**. It is a counting artefact
  (MEASURED + CODE, below): the card's counts buffer comes from the HOST-RT-POOL-1 pool and was never cleared, so each read
  added up every earlier batch's counts on that buffer. The per-frame value grew steadily, about +144 every 120-frame window
  (135.6, 279.8, 436.0, 580.0, 724.0, 868.0 ... 3,586.1 a frame), whatever the scene. A real miss count follows the scene; it
  does not climb steadily.
- The real share in run 071042 cannot be read from its log exactly. GUESS from the slope: about +144 per window
  = about 1.2 x K misses a frame, where K is the number of counts buffers the pool rotates (unknown, likely 1-3). That gives
  about 1-4 of ~6,560 instances a frame, under 0.1 %. This agrees with the pre-pool 12-06 measurement of 2.0 of ~33
  (SHADOW-GHOST-1).
- Rays: **not countable** in host mode today (I_Lim: neither our host-mode programs nor Larp's replaced tracers have a per-ray
  counter; the ray-by-ray comparator `VICTORY_RT_SITES=compare` covers only our own six sites and was not on). Every ray of a
  frame traces the same host top levels, so an instance that is not answered is missed by every ray that would hit it.
  The new line gives the instance share as a number (S3). The next run gives the real figure.

## [S1] the counter
- What it counts (CODE): `hostrt/build.rs` `INSTANCES` shader (the `else` branch of the table search, ~l.570): an instance
  whose bottom-level title address is not an EXACT key in the run-order table (`fill_table`, written at the submission) gets
  mask 0 + null address and `counts[counter] += 1`. The counts are read back after the list ran (`drain_counts`, ~l.640),
  summed into `S::InstancesMissing`, and printed / frames as "naming no host structure".
- Cause (CODE + MEASURED): `card::record_builds` takes that counts buffer with `temp_buffer(.., Kind::Counts, ..)`. With
  `VICTORY_HOST_RT_POOL=1` it is a pooled buffer that still holds the last batch's sums. A fresh `CreateCommittedResource`
  buffer is zeroed (EXA: DirectX blog "More control over memory allocation", 2019: new committed resources are zeroed unless
  CREATE_NOT_ZEROED; reused memory is not). The pool module's doc says nothing about the contents. So every read was
  cumulative. The pool landed on 12-07 (HOST-RT-POOL-1), and the 12-06 figure (2.0 of 33) came before it.
- Not the cause, by the evidence: refused 0.00 for every reason; "no index copy" 0.00-0.03; top-level tables overflowed 0;
  "source differed" 0; stale 0 (MEASURED, every window). Missing bottom levels, stale addresses, Series X address space and
  serialized / copied / compacted structures (copies 0) would follow the scene; the steady climb does not (GUESS for each,
  ruled out only by shape).
- Larp resolves the same way (CODE, ref/larp-20261207 `rt.rs` INSTANCES, which our pass is ported from): an exact table
  lookup, so the semantics are the same; Larp does not pool its counts buffer.
- Fix (no new switch: a pure counter, and pool off stays byte for byte): a new pass `ZERO_COUNTS` (`card::Pass::zero_counts`
  plus a UAV barrier), recorded before the instance passes whenever the pool is on (`S::CountsZeroed`, printed).
- Must-fail test: `a_pooled_counts_buffer_is_zeroed_before_the_instance_pass_on_warp`. It runs two batches on one counts
  buffer on WARP: zeroed first, it reads [2 miss, 1 null, 1 answered]; without the zero pass it reads [4, 2, 2]
  (that is the artefact).
- Contract: host-only buffers the title never sees: SILENT; GX / MEM rules not touched. KIT: the kit graph was queried for
  instance descriptions, serialized-structure headers and copy modes. Nothing there bears on a host counter; the
  console-side meaning of an instance's address is unchanged by this work.

## [S2] Larp's pixel programs: field by field (MEASURED refusal details from run 071042 + parsed files)
| program | part | file (Larp, builds\larp-retarget) | ours (from the refusal sizes) | difference |
|---|---|---|---|---|
| c3f65a5e | ISG1 | 96 B: SV_Position0 (sv 1, f32, r0, xyzw), TEXCOORD3 (u32, r1, x) | 93 B: 2 rows | 93 = 8 + 2x32 + "SV_Position\0TEXCOORD\0" unpadded; the file's 96 is the same plus 3 bytes of padding. Row fields: NOT OBSERVED (GUESS: same) |
| c3f65a5e | OSG1 | 8 B (no outputs) | 8 B | same |
| 7c649c42 | ISG1 | 128 B: SV_Position0, TEXCOORD0 (f32, r1, xyzw), TEXCOORD1 (f32, r2, x); name TEXCOORD shared, padded | 134 B | our writer (`victory-shader emit/container.rs::signature`) writes one name per row (TEXCOORD twice) and no padding: 104 + 30 = 134 exactly |
| 7c649c42 | OSG1 | 52 B: SV_Target0 (sv 64, f32, r0, xyzw) | 50 B | 40 + "SV_Target\0" = 50 unpadded vs 52 padded |
- What stops each (CODE): `progreplace::why_against` requires the bytes to be identical. Both refusals fit a different
  **name-table layout** (another compiler) exactly by size. Whether the rows themselves are equal is not observed yet: U_Lim
  until the next run prints it. D3D12 links pixel inputs by semantic, register and mask, not by table bytes (EXA / spec
  knowledge; GUESS that no other field differs).
- Smallest change (made, behind a switch): `VICTORY_PROGRAM_REPLACE_SIG=rows` (launch switch, default `bytes` = as before).
  It compares row by row (name, index, system value, component type, register, mask, stream, precision; for outputs, the file
  must write every component ours writes). In both modes the refusal detail now names the first differing field
  ("row TEXCOORD1 register: file 3, ours 2"), so the next run shows field by field what stops it, if anything.
- Test: `a_pixel_signature_is_compared_row_by_row_when_asked`. It rebuilds the run's exact sizes (134/50 ours, 128/52
  Larp's). Byte mode refuses; row mode accepts. Must fail: register, mask, type, a missing row, or an unwritten output
  component.
- Label: I_Lim (our comparison was stricter than linking needs). If the next run prints a real row difference, the fix is to
  retarget Larp's HLSL to our register / mask (U_Lim until then). The 7c649c42 replacement changes the whole screen: judge
  it first with only that file in the folder.

## [S3] the line
Appended to the `victory_gpu::hostrt` shadow line: `instances the host tracer can answer (RT-MISS-1; rays not counted): of L
listed a frame answered A (a %) + not answered: no host structure M (m %) / inactive (the title's null) N; unaccounted U;
pooled counts zeroed first Z`.
- The card counts a third dword, `answered`, in the INSTANCES pass. `L` is the CPU sum of the read-back top levels'
  instance counts.
- Pass = U 0 and m about 0 % (the target is 0 instances a frame). Positive control: A > 0. If no instance is answered while
  top levels with instances were read, the line prints `POSITIVE CONTROL FAILED`. With no top level read it prints
  `NOT OBSERVED`, never 0.
- Covers Larp's programs: the replaced tracers trace the same host top levels this pass writes, so their instance coverage
  is this number. Their rays are not counted (I_Lim, see above).
- Test: `the_line_says_how_many_instances_the_host_tracer_answers` (it checks NOT OBSERVED, pass, control failed and
  unaccounted != 0).

## [S4] the pictures
- Blocky band across the glass door (R5-user-bubbly-0715.png): a horizontal strip at mid height with stair-stepped, tile-sized
  edges. Inside it the interior shows through and the reflection is missing or replaced. GUESS: it comes from the reflection
  resolve / tile classification (`VICTORY_RT_REFLECT_RESOLVE=1`, reflections traced at reduced resolution per screen tile,
  then upscaled by DLSS 1440p -> 4K). The steps are tile-shaped, which a missing object would not produce. It does NOT
  belong to S1: the S1 count is an artefact, and a missing instance makes an object vanish, not a stepped band. S2 may touch
  it only if 7c649c42 (the final full-screen pass) is involved: GUESS, it is our translation now. Next check: compare the
  band edge spacing with the resolve's tile size in a frame dump.
- Brighter round patch on the wall (R5-user-bright-spot-0716.png) and the blotchy ("bubbly") light: soft, round,
  low-frequency blobs with no source. GUESS: this is the denoiser / temporal accumulation of a low-sample diffuse or
  reflection signal (blobs the size of the spatial filter), not missed geometry. A missed occluder would leave a sharp
  shape. No measurement this session: it needs a frame dump with the denoiser on and off. "Aquarium" (blue cast,
  R5-user-aquarium-0714.png): GUESS, the same low-sample sky / miss signal.
- None of S4 is MEASURED in this session.

## Sources
- Code graph: `graphify explain` on `drain_counts` found no node (the snapshot is older than tonight's hostrt and pool
  code). The lines were read in the worktree.
- Kit (graphify-kit): queried for instance descriptions, serialized headers and copy modes. Nothing applies to host
  counters (SILENT).
- Exa: the zeroing rule for committed resources vs reused memory (DirectX dev blog 2019, Chromium/Dawn issue 42241724).
- Offline spec: `ref/api-docs/DirectX-Specs/d3d/D3D12WriteBufferImmediate.md` (it needs COPY_DEST, so a compute zero pass
  was chosen instead).

## Tests
`cargo test -p victory-gpu --lib -- hostrt::build progreplace --test-threads=1` through tools\lock (owner RT-MISS-1):
see the WORKBOARD line for the result.

## Scope
| id | status | evidence / blocker |
|---|---|---|
| S1 | done | The counter is a pooled counts buffer never cleared (+~144 a window steadily, MEASURED); fixed by ZERO_COUNTS when the pool is on; WARP must-fail test [2,1,1] vs [4,2,2]. Real share in 071042: GUESS about 1-4 of 6,560 a frame; the next run's S3 line measures it. |
| S2 | done (switch) | Both refused only by name-table layout as far as the sizes show; `VICTORY_PROGRAM_REPLACE_SIG=rows` takes them if the rows match; detail now field by field. Acceptance on the rig is unconfirmed until a run (U_Lim). |
| S3 | done | The answered clause on the hostrt line, positive control and NOT OBSERVED; rays not counted (I_Lim). |
| S4 | blocked | U_Lim: all three are GUESS (resolve tiles + upscale; denoiser blobs); needs a frame dump / A-B run, which agents may not launch. |
