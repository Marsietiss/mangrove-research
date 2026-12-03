# MAX-CONTRACT-1: closing the pipeline contract gaps (packet, 0x58/0x60, launch parameters)

Written 2026-11-30 ~03:30 PC clock by the MAX contract agent. No game, no exe, not pushed.
**F** = shown (kit text, code, log line or disassembly), **G** = inferred.
- **Kit:** GDKX 10.0.26100.9661 (2026.10), text unpack `[kit-dir:40811a48]`.
  - `H` = `[kit-ref:f5d79124]`.
  - `Dx` = `[kit-docs-root]/[kit-dir:9d9eb7af]\`.
  - All kit content below is in my own words.
- **Code:** branch `exp/max-contract` (worktree `work\build-max-contract`, own target dir), based on `exp/max-batch4` 9464a134c.
- **Switch:** `VICTORY_PIPELINE_PACKET` = unset/0 (default: old path, byte for byte), 1, or 2.
- **Gap list:** MAX-GDKX-BADSTATE-1 section 5.

## 1. The console contract (kit)
### 1a. The packet inside the pipeline object
- **F** H 18344-18377: the pipeline object holds `m_Packet` right after the IUnknown header (+0x10), 8 dwords.
  - It is a union of a `D3D12XBOX_DESCRIPTOR_PIPELINE_STATE` (H 13088-13107: 7 dwords named Header, ContextHash, Data2..Data6; Data6 is compute-only) with oword/qword/dword views.
  - The comment says the command-processor packet itself is 6 dwords, padded to 8 with NOPs (`D3D12XBOX_PACKET_NOP` = 0x80000000, H ~4465).
- **F** What the title reads from it, all inline (no call to us):
  - `IsWave32()` tests Dword[4] bit 0x100000 (`D3D12XBOX_COMPUTE_PSO_WAVE32_FLAG`, H 18361-18367). It is valid for compute only.
  - `UsesHardwareGSorHS()` tests ContextHash (Dword[1]) bits 0x1 (tessellation) and 0x2 (geometry) (H 18358-18377).
  - `GetDescriptorX()` copies the 7-dword descriptor out (H 18394-18398). H 13080-13087 says to always read the descriptor at run time, because it cannot be built offline. It also says ContextHash only matters for graphics (for sorting with ExecuteIndirect).
  - Inline `SetPipelineState` (H 19613-19634):
    - It ALWAYS copies all 32 bytes into the list's `m_GraphicsPSOShadow` (H 19281), even before the put-pointer check.
    - Only inside the check does it write 7 dwords into the command stream and set `m_cpuState.pso_wave32 = IsWave32()`.
  - Inline `Dispatch` (H 19480-19500): only inside the check does it OR `pso_wave32 << 2` into the `DISPATCH_NO_SHMEM` header (the "W32" bit the CP uses).
  - `AdjustRootDataHeader` (H 19370-19400) reads the shadow's GS/HS bits to pick broadcast root-data packets. It is only called inside the checks.
- **F** `DispatchX(x, y, z, flags)`: the flag `D3D12XBOX_DISPATCH_FLAG_W32` = 0x8000 (H 12889-12902, Dx `[kit-ref:14cc3f06]`). The doc says to set it exactly when the bound compute shader was compiled for wave 32.
- **Kit silent:**
  - the value of Header / Data2 / Data3 / Data5 (not documented anywhere I found);
  - what the hash bits of ContextHash are;
  - whether an NGG vertex shader sets the GEOMETRY flag. H 19383-19390 only says API vertex shaders "sometimes" run on the hardware GS stage.
  - `Dx [kit-ref:5773bb9b]` is empty ("TBD", GDKX-WAVE64).
- **F (our code, cross-check):** `victory-shader native.rs` reads the console's serialized compute packet (`FSPX` entry kind 0, 0x1c bytes):
  - group size at +0x0c (u16 x3), flags at +0x12 with wave32 = bit 4, `COMPUTE_PGM_RSRC1` at +0x14, `RSRC2` at +0x18.
  - Byte 0x12 bit 4 is exactly Dword[4] bit 20 = 0x100000. So the 28-byte FSPX packet IS this descriptor (G, strong). From that: Dword[3] = threads X | Y<<16, Dword[4] = threads Z | flags<<16, Dword[5] = RSRC1, Dword[6] = RSRC2 (= the compute-only Data6).

### 1b. Pipeline method slots
- **F** H 18289-18338, slots counted with a script over the function-table structs, IUnknown first:
  - GetCachedBlob 0x40, GetGraphicsDesc 0x48, GetComputeDesc 0x50, **GetInformationX 0x58**, **SetOptionX 0x60**, PatchShadersX 0x68.
- **F** GetInformationX (H 18235-18273, 18314-18318) takes (info, extra options, out blob):
  - info 0 returns one UINT, the scratch a wave needs in units of 256 dwords (0 = scratch off);
  - info 1 returns a `D3D12XBOX_SHADER_SYMBOL_LIST`: names, offsets, LDS/VGPR/SGPR/scratch per function, and the GPU base of the code. Compute only.
- **F** SetOptionX (H 18276-18285, 18321-18326, Dx `[kit-ref:66325c13]`) takes (type, extra flags, size, data). The types are:
  - 0 private scratch (compute only; the PSO must not be in use);
  - 1 VGPR count;
  - 2 LDS dwords per group;
  - 3 exception enables.
  - **Kit silent** on the error codes and on the data size of each type (I take one dword).

### 1c. Launch parameters
- **F** `SetComputeShaderLaunchParametersX(params)` is the last CommandList6 entry (H 27750).
  - Counted slot: **0x488**, between OMSetSampleMaskX 0x470 and the CommandList7 Barrier 0x490.
  - This matches our "newer" list layout: 0x470, 0x490 and 0x4a0 are already right there.
- **F** Struct (H 12985-13015, Dx `[kit-ref:0c2e264b]`, `[kit-ref:78107635]`, `[kit-ref:2ad90582]`):
  - dword 0 = flags (7 bits) | LDS size (9 bits, units of 128 dwords, at most 64 KB) | threads Z (16 bits); dword 1 = threads X | Y.
  - Flags: BULKY 1, BULKY_ENABLE 2, LDS_SIZE 4, NUM_THREADS 8, WGP_MODE 0x20, WGP_MODE_ENABLE 0x40.
  - The override holds until the next compute PSO is set (or a driver op that resets it).
  - The system values (dispatch thread id, group index) keep the compiled group size.
  - An indirect form exists: argument type `COMPUTE_SHADER_LAUNCH_PARAMETERSX` = **109** (H 17206-17231: PADDING = 100, +9).
  - **Kit silent** on a null pointer.

## 2. What the title actually does (logs + disassembly)
- **F, slot 0x58 = GetInformationX, not SetOptionX.**
  - Six runs logged the 0x58 call, all with the upscaler DLL loaded: `20261127-212604-mod8`, `-213617-mod12-combined`, `-215044-mod12-combined-pool`, `20261129-043421-0.2.0-dev.17`, `-044920-exp-deser`, `-050204-0.2.0-dev.17`.
  - Each logged `kind=0 size=<4081032352 | 1524603472 | 2055248832 ...>`: a "size" that changes every run like a pointer's low half.
  - Caller `+0x5870` is `amd_fidelityfx_upscaler_xbox.dll` (game folder):
    - `call [device+0x1f0]` (CreateComputePipelineStateX), then `call [pso+0x58]` with edx=0, r8d=0, r9=&local (zeroed first).
    - Then `test eax; js; mov rcx,[local]; test rcx; je skip`.
    - Else `call [blob+0x18]` (GetBufferPointer), read a dword, `shl 10` (units of 256 dwords to bytes), keep it per pipeline and as the max in its context (+0x10f8), `call [blob+0x10]` (Release).
  - **So it is GetInformationX(scratch size, 0, &blob).** Our old S_OK without a blob leaves it null and the upscaler skips, so its scratch stays 0.
  - The log prints only one line per run (Once), so the real number of calls is unknown. G: one per upscaler pipeline (29 pipelines).
- **F** `XboxBvhBuilder.dll` makes no call through +0x58/+0x60/+0x488. Its 4 `DispatchX` calls (`call [list+0x280]`) pass constant flags: **0x8020** (W32 | thread dimensions) at RVA 0x149ad and 0x1d03d, and **0x20** at 0x15250 and 0x153a6. It knows the wave size statically and does not read IsWave32.
- **F** No run in `bvh-runs\` has `slot=0x488`/`0x478`, an indirect signature with type 109, or a SetOptionX call (searched all 316 run logs). The title never called the launch parameters.
- **G** The title exe (`game_scarlett_master.exe`): a byte scan for the usual codegen of `IsWave32` (test/bt/shr of bit 20 of +0x20) found no site next to a dispatch. With our zero limits the inline paths that read it never run.
  - The one inline read that does run is the unconditional 32-byte shadow copy in SetPipelineState. list.rs already records that the title's state flush copies it to +0x544 and tests +0x548 = ContextHash.
  - **This is why the graphics flags sit at level 2 only.**

## 3. Our code before this branch
- `pipeline.rs:690/708`: `packet: [u32; 8]` at 0x10, always 0. `:1244`: `set_option` at 0x58 (S_OK, logs `kind`/`size`, which are really info/ppBlob). 0x60 and 0x68 are missing (they WARN).
- Wave size per shader (translator): `native.wave64` comes from the console record (FSSM flag bit 5, FSPX flag bit 4). On a 32-lane host, wave-64 compute is kept as console wave 64 in one of three ways: `WaveSize(64)`, the paired form, or the wave-local lowering (`emit/mod.rs:704-760`). So the console wave size is the program's own. Host waves are our business, and the title must see the console's.
- Dispatch: `list.rs dispatch_x` -> `State::dispatch` honours only `THREAD_DIMENSIONS` (0x20). W32 is ignored: correct, the translated program decides the host wave.
- No handler at list slot 0x488. Indirect: multi-argument signatures are dropped with a once-per-signature INFO line.

## 4. Changes (exp/max-contract, all behind VICTORY_PIPELINE_PACKET)
- New `crates/victory-gpu/src/pipeline/contract.rs`.
- **Packet** (level >= 1), filled in `hand_out`:
  - **Compute:** an FSPX container's own 28-byte packet is copied whole. Otherwise Dword[3]/[4] get the group size and Dword[6] gets `RSRC2` (the observed FSPX layout, G).
    - Dword[4] bit 0x100000 = the program's console wave 32 (`!native.wave64`), so `IsWave32()` reads it.
    - Dword[7] = NOP.
  - **Graphics:** Dword[6]/[7] = NOP. At **level 2** only, ContextHash |= 0x1 for a hull/domain stage or a hardware LS/HS program, and |= 0x2 for a geometry/mesh stage or a hardware ES/GS/MS program. The NGG and mesh part is G, since the kit is silent.
  - Header / Data2 / RSRC1 stay 0, except where FSPX gives them; the kit is silent.
  - Facts are read once per distinct container when it is first seen: compute only at level 1, all stages at level 2. They are kept on the `Shader`, so `VICTORY_MEM_TRIM` is safe.
- **Slots** (level >= 1): the pipeline gets the kit-order table.
  - **0x58 GetInformationX:** info 0 returns a real `ID3DBlob` (IUnknown + GetBufferPointer 0x18 + GetBufferSize 0x20) holding one dword **0**.
    - The host translation keeps its own scratch and never reads title scratch memory.
    - The upscaler then sizes its scratch at 0, as before: same behaviour, now through the documented path.
    - info 1 (symbol table) returns E_NOTIMPL and a null blob: the host has no console code addresses. Other values return E_INVALIDARG.
  - **0x60 SetOptionX:** records private scratch (compute only, else E_INVALIDARG), VGPRs, LDS dwords and exception enables (each a dword; size < 4 or null gives E_INVALIDARG). It logs the first call of each type.
  - 0x40/0x48/0x50/0x68 stay unwritten and log.
  - Level 0 keeps the old table (`set_option` at 0x58).
- **Launch parameters** (level >= 1): newer list slot **145 = 0x488** -> `launch_parameters`.
  - It unpacks the struct into `draw::State.launch`. The value is cleared on the next compute `SetPipelineState` and at reset. A null pointer clears it (our choice, the kit is silent).
  - At level 0 it only logs the old "method not implemented" WARN once (slot 0x488).
- **Dispatch check** (level >= 1, `State::check_contract` before each Dispatch/DispatchX -> `pipeline::check_dispatch`). It logs once per reason, counts in `contract::UNFOLLOWED` / `W32_DISAGREED`, and never changes the dispatch:
  - a launch LDS size above the compiled LDS (the host's groupshared is the compiled size; a smaller one is a subset, so nothing to do);
  - a launch group size other than the compiled one (the host group is the compiled `numthreads`; following it would need a translation variant per size);
  - bulky/WGP mode (scheduling only, no host form);
  - a SetOptionX LDS size above the compiled one;
  - a DispatchX W32 flag that disagrees with the program's wave size. The BVH builder's 0x8020/0x20 constants are checked against its programs this way.
- **Indirect:** with level >= 1, a signature containing type 109 logs a WARN. It is still dropped, as today: launch params + dispatch is a multi-argument signature.
- **Not done:** applying LDS / group-size overrides (needs a translation variant keyed by the sizes, and is pointless until a title calls it); PatchShadersX; GetCachedBlob/Get*Desc; launch params in `VICTORY_THIN` lists (with_state has no state there).

## 5. Tests
- Commit **373773e2c** on `exp/max-contract` (author Marsietiss, not pushed).
- The run (03:33-03:34, BUILD-HOLD taken and released, low priority, own target `build-max-contract	arget`):
  - command: `cargo test --locked -p victory-gpu --lib --features diagnostics -- pipeline::contract:: launch_parameters the_packet_switch pipelines_keep_their_shaders every_inline_command_falls_back`;
  - result: **13 passed, 0 failed**. No warning comes from the changed files.
- After the run I only added two `cfg_attr(not(test), allow(dead_code))` attributes (on `is_wave32` and `Options::excp`). They change nothing that the tests check.
- New tests:
  - `contract::tests` (8):
    - the level parse;
    - an FSPX container gives its own packet, with the kit's wave-32 bit where its flag sits;
    - a packet filled from the program (wave 32 / wave 64 / no container);
    - graphics flags only at level 2;
    - SetOptionX records all four types and refuses bad calls;
    - the GetInformationX blob (GetBufferPointer/Size/QueryInterface/Release, info 1 = E_NOTIMPL);
    - launch-parameter bitfields and the "not followed" reasons;
    - the W32 agreement rule.
  - `pipeline::tests::the_packet_switch_fills_is_wave32_and_takes_the_kit_slots`:
    - at level 1, a real `create_compute`: the dword at object +0x20 has 0x100000 exactly for wave 32; GetInformationX through slot 0x58 returns a blob holding 0 and symbols return E_NOTIMPL + null; SetOptionX through 0x60 records LDS;
    - at level 0: the packet is all zero and 0x58 is the old stub.
  - `list::tests::launch_parameters_take_the_kits_slot_in_newer_lists`: 0x488 is filled in newer lists only, beside 0x470/0x490; null is taken at both levels.
  - `draw::tests::launch_parameters_end_at_the_next_compute_pipeline`: a graphics bind keeps the override, a compute bind ends it.
- Kept passing: `pipelines_keep_their_shaders` (old 0x58 stub) and `every_inline_command_falls_back_to_the_table`.

## 6. Next
- Nothing here is expected to change a frame. Level 1 makes the console contract right for the title, and the old path is untouched.
- **G** Ride-along candidate for the next substantial batch run, not its own run: `VICTORY_PIPELINE_PACKET=1`. Things to check:
  - the INFO line `VICTORY_PIPELINE_PACKET (console pipeline packet...` at start;
  - no new WARN kinds;
  - with the upscaler in use (`amd_fidelityfx_upscaler_xbox.dll` loaded), `GetInformationX on a pipeline state info=0` once and the FSR passes unchanged;
  - with the BVH builder on, `a DispatchX W32 flag disagrees` must NOT appear. If it does, our wave reading of a builder program differs from the builder's constant: a translator lead.
- Level 2 only after a level-1 run is clean: the title's state flush tests ContextHash, so it is the one setting here that could change title behaviour.
