# DESERIALIZE-GFX-1: DeserializeGraphicsPipelineStateX (device slot 0x1c8) (Sonnet 5.5; 2026-12-07; no game run, nothing pushed)

Branch `max/deser-gfx` (worktree build-deser-gfx, from integration e0d328bbd). Scope per the supervisor D3 and the user (12-07 20:0x): "the unknown 0x184-byte graphics packet and estimated 500-line implementation are not sufficient grounds for stopping the graphics implementation."

## Scope table

| id | what | status | evidence |
|---|---|---|---|
| S1 | dump the descriptions whole, in one load | **done** (code + tests + arm; the dump itself needs MAX's one launch) | `deserdump.rs`; `VICTORY_DESERIALIZE_DUMP=<dir>` (launch, off by default); arm `tools-ab\exp-arm-deserdump1.json` |
| S2 | the packet layout from evidence | **blocked** (U_Lim, data; partial: description layout decoded; 2 of the packet's groups placed; bit decoders for 6 more groups; positions of the rest wait for the S1 dump) | `packetdec.rs`; table below. Blocker for the rest: DATA, not understanding: no packet bytes exist on disk, the only source is the S1 dump, and agents never launch the game (U_Lim now, becomes decodable on the dump; I_Lim of the process, not H_Lim) |
| S3 | build behind `VICTORY_DESERIALIZE_GRAPHICS=1` | **blocked** (I_Lim; needs S2; not started in code) | see "What S3 needs": the translator needs per-stage native records the blob does not carry. Opus recommended for M3 |
| S4 | MAX's one run | **blocked** (needs S3; arm lines for the dump run exist; the S3 run needs S3) | |

## 1. What the call is (KIT, own words)

- KIT: `D3D12XBOX_DESERIALIZE_GRAPHICS_PIPELINE_STATE` = a root signature pointer, the packet (pointer, size), the metadata (pointer, size), then seven shader slots in the order PS, VS, GS, ES, HS, LS, FS, each a GPU-code block and its metadata (pointer, size, pointer, size).
- KIT: the packet carries the command-processor info and the hardware state for blend, raster, depth-stencil, render and depth targets, vertex/index processing (tessellation, stream out) and each hardware stage. The metadata carries a hash, a version, validation data, a compact form of the pipeline creation arguments, and the input layout / stream-out setup. The shader metadata carries a version, compiler metadata and PIX info.
- KIT: serialization is an offline step; blobs are not re-serializable once deserialized; a newer runtime may refuse an old blob with an error (so a refusal is a documented outcome: the title must have a fallback; DROP-TRUTH-1 S3 observer shows whether it uses it).
- KIT: the driver patches the export instructions of the pixel code for the render-target formats and blend at pipeline creation, so a deserialized pixel program is FINAL (exports already converted: 16-bit packed / UNORM etc.), unlike the normal path's container that carries unpatched code + a patch table. See S3.
- Contract: no `docs/contracts/` rule covers deserialize; GX pipeline-object rules (the object `out` names is what the title draws with) are kept by returning a real pipeline or a failure with `out` null; the packet's inline 32-byte hardware packet (GX/CP, `VICTORY_PIPELINE_PACKET`) is SILENT here: a pipeline made from a blob must carry the same 8-dword packet as one made by Create (`hand_out` does this from the shaders).

## 2. The description (S2, decoded)

| word | field | evidence |
|---|---|---|
| 0 | root signature object | KIT + MEASURED (run 193929 lines 70-74: our own root signature pointer, 0x23f8f6a0100 / 0x23f8f6a00d0 / 0x23f8f6a02e0) |
| 1-2 | packet pointer, size | KIT + MEASURED: size 0x184 (calls 1, 2, 4, 8) or 0x17c (call 3) |
| 3-4 | metadata pointer, size | KIT + MEASURED: size 0xbc in all four; pointer = packet pointer + packet size (CODE: `deserdump` test `the_measured_description_reads_as_packet_metadata_and_two_stages`) |
| 5.. | per slot `{code ptr, code size, meta ptr, meta size}`, 7 slots PS VS GS ES HS LS FS | KIT + MEASURED: call 1 has PS (0x200 B, meta 0xd0) and VS (0x200 B, meta 0xb0); call 3 has only VS (0x140 B, meta 0x30) = a depth-only pipeline; each stage's metadata follows the previous one in memory, code blocks lie elsewhere, 0x40-multiple sizes (zero padded) |
| size of the header | 8 * (5 + 4 * 7) = 264 bytes | KIT; the log shows 128 bytes only (16 words): words 17..32 = the GS..FS slots are zero in every logged call (MEASURED for 4 calls; the dump settles the rest) |

Packet sizes seen: 0x184 (97 dwords), 0x17c, 0x18c (Darner, 281 dumps: MEASURED). A different size = a different register set; the decoders below are placed for 0x184 only.

## 3. The packet (S2, partial)

Placed (MEASURED by Darner, `docs/loose-pipelines.md`, 281 dumps, GPL-3.0-or-later, credit tyr0nsur): dwords 52..=59 = `CB_BLEND0..7_CONTROL` (value 0x80000000 = blending off), dwords 64..=71 = `SX_MRT0..7_BLEND_OPT` (0x06000600 = blend disabled). That the packet is a list of GFX10 context-register VALUES is therefore MEASURED (these are register defaults, not a private encoding). The order of the registers is NOT the register address order (CB_BLEND sits before SX_MRT here, after it in the register file): GUESS that it is the driver's own grouping; dwords 60..=63 (4 dwords between the groups) unknown.

Bit decoders written and tested (`packetdec.rs`; field layouts from the public GFX10 register definitions, recalled from the open Mesa headers: PUBLIC-RECALLED, to be checked against the title's own pipelines by `tools\deser_unpack.py join` on the dump before any is trusted for a pipeline):

| group | decoder | tests (incl. must-fail) |
|---|---|---|
| CB_BLENDn_CONTROL -> D3D12 blend terms | `cb_blend_control`, `blend_factor`, `blend_op` | off words; alpha blending; separate alpha; must fail: factors 11/12 and the constant-alpha factors are refused, not approximated |
| SX_MRTn_BLEND_OPT | `sx_blend_opt_disabled` | agrees with CB_BLEND "off"; must fail: an "add" word is not "disabled" |
| DB_DEPTH_CONTROL | `db_depth_control` | z enable/write/func; stencil and back-face function fallback |
| DB_STENCIL_CONTROL | `db_stencil_control` | op mapping; must fail: ONES has no D3D12 stencil op |
| PA_SU_SC_MODE_CNTL | `pa_su_sc_mode_cntl` | cull, winding, fill; must fail: cull both / point polygons |
| CB_TARGET_MASK | `cb_target_mask` | four bits per target |

Test status (run 20:48 through tools\lock, `cargo test -p victory-gpu --lib -- deserdump packetdec switches`, log `W\scratch-deser-test2.log`): the 8 `deserdump` and 8 `packetdec` tests PASS. In the `switches` filter 46 passed and 1 failed: `every_victory_variable_read_is_declared`, for names that are not mine and are on `integration` already (VICTORY_CARD_STEPS_COUNT / _LEARN, VICTORY_CODE_SPLICE, VICTORY_LATE_FILLS, VICTORY_LEARN_FORGET, VICTORY_RT_DUMP_DEPTH / _DIR / _HASHES: read with no declaration); neither of my two switches (VICTORY_DESERIALIZE_DUMP, VICTORY_DESERIALIZE_DUMP_MAX) is named, they are declared. Not caused by this branch; the conductor's train check will show it on the base too. The target dir was deleted after the run.

NOT placed (positions unknown, so `place()` answers None and the build must refuse the packet, counted by group name): DB_DEPTH_CONTROL, DB_STENCIL_CONTROL, PA_SU_SC_MODE_CNTL, CB_TARGET_MASK, CB_SHADER_MASK, SPI_SHADER_COL_FORMAT / Z_FORMAT / POS_FORMAT, SPI_PS_INPUT_ADDR / ENA, DB_SHADER_CONTROL, DB_RENDER_CONTROL, PA_CL_VS_OUT_CNTL, SPI_VS_OUT_CONFIG, VGT_* (topology, tessellation), render-target and depth formats (probably not in the packet as registers: they may be in the metadata's "compact form of the creation arguments", KIT), sample count.

Evidence still to gather (all from the one S1 dump; the join tool does it):
1. `python -I tools\deser_unpack.py vary <dir>`: which of the 97 dwords vary and how often (Darner: 35).
2. `... join <dir>`: each description joined to the normal-path pipeline made with the same GPU code (key = code hash without trailing zero padding, whole and without the 0x20-byte head); per dword, per state field, how pure the mapping is. Fields with purity ~1.0 are placed; each decoder above is then tested on real pairs (a mismatch = the bit layout is wrong, not the data).
3. The metadata (0xbc bytes: input-layout names with offsets, "compact form of the creation arguments"): decoded against the same pairs' input elements and target formats.

## 4. What S3 needs (why it is the large part)

The host pipeline of a title pipeline is made from (a) its shaders as translated native programs and (b) the host state (`pipeline::host::GraphicsState`). For the normal path both come from the title's containers and the stream. The deserialize blob gives raw GPU code and metadata only:
- (b) host state: blend, raster, depth, topology, formats from the packet / metadata (S2).
- (a) the translator reads per stage a native record (`victory_shader::native`, FSSM layout): vertex inputs with the VGPR of each and outputs with their export parameters; pixel inputs with the interpolation attribute, `SPI_PS_INPUT_ADDR`, `DB_SHADER_CONTROL`, the export patch table. The blob's stage metadata is the FSPX resource records (what the compute twin uses: user-data layout, resources), not these. They must be DERIVED: pixel inputs / outputs from the code's `v_interp` and `exp` instructions plus packet registers, vertex inputs from the input layout + fetch code, and the pixel exports are already patched for the target format (KIT above), so the translator needs an "already patched" export form. This is new translator work (victory-shader), not only a decoder.

Hence S3 is not started in code: the plumbing (read description, reuse `deserialize_compute` structure) is small, but without S2's placed groups and the stage-record derivation a build would refuse every packet. When S2 holds the build refuses what it cannot place, counted by group (never a silent guess). Opus recommended for M3 (translator input derivation).

## 5. S1: what is built

- `VICTORY_DESERIALIZE_DUMP=<dir>` (launch; unset = no read, no write; the calls fail as before; SILENT contract). `gfx.pack` / `compute.pack`: one record per DISTINCT description (by its parts' content, not pointers), parts read through the kernel (`host::read_into`), at most `VICTORY_DESERIALIZE_DUMP_MAX` (default 40,000; the load burst has 25,450 + 2,689 calls, 21,509 distinct code blocks) records. One pack file per slot, not Darner's folder per description: tens of thousands of small files would stretch the ~1.3 s load burst. `tools\deser_unpack.py unpack <dir> <out>` writes Darner's folders (credit tyr0nsur; Darner is GPL-3.0-or-later, ours GPL-3.0: compatible, the method and part names are re-implemented here, no code copied).
- `created.jsonl` (same switch): per normal-path graphics pipeline made from a stream, each native program's stage, code length, code keys, and the state the title asked for (blend, raster, depth, targets, topology, input elements) via `GraphicsState::to_json`. This is the pairing the brief's S2 asks for ("pipelines the title also creates the normal way with the same shader code").
- Log line to read: `deserialize dump (DESERIALIZE-GFX-1 S1)` (graphics_saved, compute_saved, bytes; at 1 and each power of two).
- Observer limits: the dump covers calls until `VICTORY_DESERIALIZE_DUMP_MAX` distinct descriptions; `created.jsonl` stops at 4x that many lines; a zero in the log is NOT OBSERVED unless the line printed.
- Tests: `deserdump` module (description parse with the measured words, pack round trip, must-fail cut / foreign pack, dedup key, code keys, FNV vectors, JSON line).

## 6. Arm (S4 / S1 run)

`tools-ab\exp-arm-deserdump1.json` (from exp-arm-firstuse1.json): one 60 s phase, FAST profile, `VICTORY_DESERIALIZE_DUMP=<rig>\deserdump1`, `VICTORY_DROP_REASONS=1` kept. Fill exe / commit / identity from the merge-train exe that contains `max/deser-gfx`. No title-visible change, no picture sheet for this arm. Answer lines in the arm's notes. Then no run is needed for S2: `deser_unpack.py vary|join`.
The S3 run (later): `VICTORY_DESERIALIZE_GRAPHICS=1 VICTORY_DROP_REASONS=1`, 30-frame sheet (title-visible).
