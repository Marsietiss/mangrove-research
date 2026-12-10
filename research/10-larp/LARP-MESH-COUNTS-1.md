# LARP-MESH-COUNTS-1: LARP_MESH_REAL_COUNTS, mesh output counts from the program's allocation request (Opus 5.5; no push, no game run)

HAND-BACK 12-10 11:1x. Branch perf/larp-mesh-counts, commit **3622523** (on 53253e4), worktree W\larp-mesh-counts.
Exe: W\builds\larp-mesh-counts\bin\larp.exe sha256 13d2ce8849eae0835b4d0afb4c78adc4ed2a94dba9fb549fd9937be81c1f39c6,
larp.pdb f620592fbdb08d07cf29e2818b62dcc2551d537166f2ad9352fc4d6423fba472 (SHA256SUMS.txt beside them).

**OPEN (in scope, not done): r49 (377b1b52) is not compared on the device.** Off (the existing translation, no counts code)
hangs the GPU (TDR 0x887A0005) on seeds 3, 17 and 18. Seed 17 is confirmed by a control on the LARP_MESH_LOOP harness with
LARP_MESH_REAL_COUNTS unset. Seeds 0-2, 16 and the fill pattern draw no live primitive, so they cannot show a count that is
too low. U_Lim: we do not know why off hangs there. The next step would be a GetDeviceRemovedReason / DRED capture of off on
seed 3, or a seed range that both draws and does not hang. Assigner: keep open, or accept 18 of 19?

## Switch table
| switch | kind | values | default |
|---|---|---|---|
| LARP_MESH_REAL_COUNTS | launch (read once, shader translation) | 0 / unset = byte-identical to 53253e4; 1 = the request's counts | off |
In the shader cache key and the pipeline manifest identity only when set (`larp_shader::SWITCHES_WHEN_SET`). One INFO line
per mesh translation, target `larp_shader::mesh_counts` ("the request's counts" / "kept the maxima (why)"). Counters:
`xcost::real_counts_counts()`.

## What it does (lower.rs `plan_real_counts`, `counts_at_exit`, `counts_asked`)
- **Where the request sits:** the console's GS_ALLOC_REQ runs in a block that only wave 0 / lane 0 enters (e.g. df4b2c77
  b171). Its counts come from the meshlet header load, through a join, and are forced to (1,1) when out of range. So the
  brief's rule "the request's block dominates every export" took **0** of the hot programs: every one refused with "an export
  the request's block does not dominate" (round 1 listing).
- **Where the call goes now:** `SetMeshOutputCounts(min(v,maxv), v ? min(p,maxp) : 0)` goes at the end of the block the
  request's block is entered from (b170 there). That block meets four conditions:
  - every thread runs it exactly once (it dominates every end, no loop through it);
  - it dominates every export and holds none itself;
  - M0's makers inside the request's block are scalar ops without lane masks;
  - every other value is available at that block's end.
- **What follows the call:** the pre-culls of the prologue follow it, held to p. Vertex and primitive writes are held to the
  counts, and indices at or past v are culled.
- **Thread semantics:** each thread makes M0 itself, `WaveReadLaneFirst` within its host wave. D3D12 uses the first active
  thread's values (mesh shader spec, SetMeshOutputCounts restriction 4), i.e. thread 0, which is the console's sender. There
  is no group barrier. A barrier version hung the GPU on r31, because a thread ended by Larp's loop limit never arrived, and
  it also changed r13/r18 output. It was removed.
- **Fallback:** programs that do not meet these conditions keep the maxima in the entry, as before.
- **MESH_LOOP interaction (checked):** `bitcode::mesh_loop` now refuses a count call whose operands are not constants
  ("output counts the program computes"). Otherwise it would lift the call above the loop and leave its inputs inside. Over the
  book, under both switches: looped 0, left 1567 + 2 (shared memory). So with both on, these programs are not looped; MAX's run
  decides which pair is faster.

## Which hot programs qualify
All of them: every hot program of LARP-SHADER-1/-2 takes the request's counts (listing `mesh_counts_listing`: r11 a657e35d,
r13 adc5c689, r15 df4b2c77, r16 89a62261, r18 ff2afa5e, r25 9b330a4c, r27 b7a81f5b, r28 903776ba, r29 cf43bdbf, r30/r37
0a2ea81c, r31 fe660f2d, r35 56a84ca7, r36 ba8d52f4, r41 cf7742eb, r43 c89489af, r44 a6a6702e, r46 5bd95fde, r49 377b1b52:
`form (Ok(()), Some(Ok(())))`). Primitives the card receives in the probe (off / on): r11 32768 / 15789, r15 32768 / 20642,
r27 32768 / 16074, r35 32768 / 32768 (full meshlets).

## Tests as printed (final round, logs W\builds\larp-mesh-counts\logs\)
- unit: `test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 142 filtered out` (real_counts_taken_behind_the_branch,
  real_counts_refused_where_they_are_not_the_groups, mesh_counts_listing, mesh_counts_over_the_book).
- book: `mesh real counts over the book: 1569 mesh programs (1569 of 8576 containers): request's counts 1569, kept the maxima 0 {},
  unaccounted 0, not translated 0; off differs from no switch in 0; invalid on 0 []; under LARP_MESH_LOOP looped 0 left {"output
  counts set twice or not in the entry block": 1567, "thread-group shared memory": 2}, invalid 0 []`.
  Also printed: `refused by the validator on and off alike (not the switch's): 3` (443890ea, 2745491a, f5267481: "Program Output
  Signature does not match"), which is pre-existing.
- off byte-identity: `BOOK IDENTITY: same (8576 programs)` (book_dump of the branch with the switch unset vs a source export of
  53253e4; digests in builds\larp-mesh-counts\digest-*.txt).
- device (RTX 5080, one job per process, LARP_OCC_SEEDS=24, LARP_OCC_MAGIC=00CDFFFF): 18 of 19 jobs, each
  `1 counted ..., 1 same as off, planted caught in 1`.
  - Per job: `on differs from off by record dword {}; off differs from off run again in 0 dwords, targets 0`.
  - A job counts only where off draws a primitive that is not culled, e.g. df4b2c77 `primitives off draws (written, not culled):
    off 9784, on 9784, planted 533`.
  - The planted form halves the counts, i.e. too low.
  - r49: see OPEN above.
- `cargo test -p larp-shader --test sources`: ok. `cargo test -p larp-gpu --lib runtime_knobs_never_name_a_description_input`: ok.
- Picture: the probe draws blank pictures (pixels 0 off and on), so the comparison is per output dword, not per picture. The
  in-game 30-frame sheet is MAX's run (the EXPERIMENT line of the brief).

## Limits (labelled)
- I_Lim: a program whose request sits behind more than one branch keeps the maxima. So does one whose M0 is made in the
  request's block by a vector op (none in this book).
- U_Lim: if console waves of one group asked for different counts, the host takes thread 0's, which is the console's sender.
  Larp's mesh lowering already holds scalars one lane at a time.
- U_Lim: r49's off hang (above).

## Sources
- graphify-larp: `.mesh_prologue()` lower.rs, GS_ALLOC_REQ. graphify-notes: LARP-1 / COUNTS-CRASH-1 hits only. The earlier
  tries came from the dead thread and this note.
- Exa: the D3D12 mesh shader spec on SetMeshOutputCounts (once, before and dominating all output writes, first active thread's
  values); the Xbox mesh shader API page (non-divergent context, threadgroup-constant values).
- Kit (2026.10 / 261000 docs on disk, not 10.0.26100.9661): the title's HLSL calls `SetMeshOutputCounts(m.VertCount,
  m.PrimCount)` (ms-meshlet-culling), so the host now uses the title's own counts. Contracts: SILENT (host-internal; the title
  sees nothing).
- XEL native_mesh.rs 935-974, read as text: XEL stages outputs and sets counts in an epilogue. Larp writes in place, hence the
  placement above.
- The VIctory profiler capture does not apply (a Larp shader change, no VIctory run).

## MAX run verdict (12-10 11:4x, run m1135)
- Exe larp-mesh.exe 13d2ce88 (3622523), Desktop\Larp test copy, waterfront night spawn, LARP_FRAME_RATE=60 + CARD_TIMES(_ALL); one launch per arm; first launch of each arm rebuilt its shaders (the switch is in the cache key).
- ma (off): frame median 24.30 ms @ 7,607 draws, prep 5.3; card 21.49 ms; mesh df4b2c77+d9fcb8a4 0.158 ms, 89a62261+6539386a 0.224 ms; mesh rows in the heaviest list 4.25 ms.
- mb (LARP_MESH_REAL_COUNTS=1, engaged: 2,810 programs logged "the request's counts"): frame 23.55 ms @ 7,668, prep 4.8; card 21.76 ms; df4b2c77 0.156, 89a62261 0.232; mesh rows 4.43 ms.
- MEASURED: no card gain (+0.27 ms card, mesh rows unchanged); frame -0.75 ms is within one-launch noise. Halving the primitives handed to the rasteriser does not shorten these mesh draws at this scene: they are not bound by primitive count (why: U_Lim; next measure would be an Nsight capture of df4b2c77 with the switch on/off).
- Picture: 30-frame sheets + crop + blink for both (W\recordings\night\ma-*/mb-*.png): normal; blink shows only idle sway and fireflies. 0 ERROR, no device removal.
- Verdict: NEUTRAL, switch stays default off; parked for cost at this scene (I_Lim), not for correctness. r49 (377b1b52) stays OPEN.
