# GDKX-FLICKER-DESCRIPTOR: console view layout vs D1 (words 12-15) and A1 (small UAV textures), for the TAA flicker

Kit: GDKX 10.0.26100.9661 (October 2026). Written 2026-11-29, about 17:40 PC clock. Read-only: nothing built, run or committed. BUILD-HOLD not touched.
Code: build-exp-batch25 at a5eda3719 (holds the dev.23 range 28810ce13..0d542aa56). Logs: bvh-runs\20261129-170813 (dev.23-best), 20261129-125736 (dev.21-keep), plus today's other runs for one count.
All kit content below is our own paraphrase. Nothing from the kit goes into code or commits.
FLICKER-REGRESS-3.md exists (bisect exe, live switches). I did not repeat its bisect. Run 172917 already showed A0 helps ("better i guess"). This note adds what the kit says about D1 and A1.

## Kit members read (extracted to [kit-dir:885dc32f], CRC-checked, from the inner [kit-dir] of [kit-dir])
- Header: [kit-ref:bde48fb1] (byte-equal to the kit's own Series copy, per GDKX-INDEX). Lines 12834-12853 give the hardware descriptor sizes. Lines 14824ff hold the image-format enum. Lines 16037-16060 hold the console SRV description, 16391-16407 the console UAV description, and 22283-22445 the device table order.
- [kit-ref:cb95bb78] (Series SRV description)
- [kit-ref:02894ba2] (Xbox One form: data format and number format instead of an image format)
- [kit-ref:a29591d5]
- [kit-ref:fab4a60c], [kit-ref:e2515d75], [kit-ref:f4383895], [kit-ref:c452eb57] (4 pages)
- [kit-ref:ee4f23a1]
- [kit-ref:c9514196], [kit-ref:6befbfd8], [kit-ref:d603052d], [kit-ref:cfeaa54c]
- [kit-ref:c4aab32d], [kit-ref:b0a9eec6]
- [kit-ref:3d926824] (DCC and texture-compatibility section), [kit-ref:9e5961b5], [kit-ref:bbd853d5]
- TAA/temporal search over all graphics, reference and console-tool pages. Hits: [kit-ref:df68e750], [kit-ref:43b0400f], [kit-ref:c694dc7e], [kit-ref:382200ae], [kit-ref:4f4e9ff9]. No page sets rules for history or velocity resources.

## 1. What "words 12-15" are (kit + our table)
- The first thing to clear up: words 12-15 are NOT words of the GPU's view descriptor. The header gives fixed sizes for the hardware descriptors: a texture or UAV descriptor is 8 dwords (32 bytes) and a buffer descriptor is 4 dwords ([kit-ref:bde48fb1]:12834-12849; [kit-ref:cfeaa54c] also says 8 dwords). So no hardware texture or buffer descriptor has a word 12. D1 cannot have removed DCC, metadata, mip, array or sample bits from a descriptor the GPU reads.
- The 16 words D1 touches are the title's input to device methods 0x230 and 0x238. Our table (device.rs:465-466) puts those slots right after 0x228, the debug-error filter. That matches the header order: SetDebugErrorFilterX, then CreatePlacedRawShaderResourceViewX, then CreatePlacedRawUnorderedAccessViewX ([kit-ref:bde48fb1]:22430-22445). Their arguments are (resource description, console view description, handle), which is exactly our signature (descriptor.rs:1668-1688). The view description is 64 bytes.
- **SRV layout (Series)** (header 16037-16060 + [kit-ref:cb95bb78]). Word 0 is the format, 1 the dimension and 2 the component mapping. Word 3 is padding: the union starts on 8 bytes because the buffer member has a 64-bit field. Words 4-9 are the union, which holds every mip, array and plane field. Words 10-11 are the memory address.
  - Word 12 = ImageFormat: the console's hardware image format, a combined data and number format. Zero = INVALID.
  - Word 13 = MemoryType: reserved, and the kit says it must be zero.
  - Word 14 = TextureWarnLevelOfDetail: a float, the LOD at which a debug warning fires. Marked as Xbox One only.
  - Word 15 = TexturePerfModulation: an int, a texture performance knob. Marked as Xbox One only.
- **UAV layout** (header 16391-16407 + [kit-ref:a29591d5]). Word 0 is the format and 1 the dimension. Words 2-9 are the union: for a buffer, first element in 2-3, count in 4, stride in 5, counter offset in 6-7, flags in 8, padding in 9. Words 10-11 are the memory address.
  - Words 12-13 = CounterResourceLocation: the GPU address of the append/consume counter.
  - Word 14 = MemoryType: reserved, must be zero.
  - Word 15 = struct tail padding.
  - So SRV and UAV give a different meaning to the same word numbers.
- The raw placed-view pages say four things: these views exist for low-overhead static placed content (surface textures) and for UAV inputs and outputs used only as UAVs; the address must be nonzero; with no resource object, copies and resource barriers are impossible; and the content is excluded from validation.

## 2. What zero means for each word, and what our code does with them
- On the console, zero is a legal value for every one of these words.
  - SRV word 12 = 0 means no hardware image format, so the format comes from word 0. The kit does not say which field wins when both are set. That is our inference.
  - SRV word 13 must be 0 anyway.
  - SRV words 14-15 are Xbox One debug and tuning fields. Series ignores them.
  - UAV words 12-13 = 0 means "no counter".
  - UAV words 14-15 must be 0 anyway, or are padding.
- None of these words carries history, velocity, compression, mip, array or sample information. Compression metadata belongs to the resource, not to the view. It comes from the DCC/CMask/FMask/HTile addresses in the component-placed resource struct ([kit-ref:bde48fb1]:15058-15091) and from the resource flags ([kit-ref:c4aab32d]).
- **Our code never read words 12-15, before D1 or after.**
  - Grep over crates/victory-gpu/src: the only uses of desc[12..] are shape_of (descriptor.rs:1172) and placed_of (descriptor.rs:1218), which carry the words through the shape table and back, plus the zeroing at descriptor.rs:1643.
  - Every consumer reads words 0-11 only: buffer_range/buffer_extent at host.rs:4145-4198, make at host.rs:5017-5060, placed_texture at host.rs:5450-5461, null_for at host.rs:5467-5490, and first_mip at resource.rs:1302.
  - The UAV counter is dropped everywhere: CounterOffsetInBytes is set to 0 at host.rs:3537, 4623 and 4660, and View::Unordered ignores its counter at host.rs:4945. That was already so before D1.
  - So D1 changes no host view description. Unit-test proof: descriptor.rs placed_views_ignore_console_words already shows the record is the same with any words 12-15. A host-side twin of that test is cheap: make the host descriptor through make() with noisy and with zeroed 12-15 and assert the same D3D12 desc. That proves "no decoding change" without a game run.
- Residual risks that exist before and after D1, outside the dev.23 range:
  - (a) If the title ever passes format 0 (UNKNOWN) and puts the real format only in ImageFormat, we build a wrong view. One counter can check it: a histogram of (word 0, word 12) for placed SRVs. Note that flamingo saw "stack values" in 12-15. If word 12 held real garbage, the console would have to be ignoring it. Values that are all below about 0x80 would mean real image formats.
  - (b) Placed raw UAV counters are not emulated. Words 12-13 are the only place the title can give a counter address for a raw placed UAV.

## 3. D1 beyond decoding: the identity change (FLICKER-3's point 2), checked against the kit
- Real effect (code): with 12-15 zeroed, a rewrite of a slot with the same words 0-11 now gives the same shape, so the same (i, generation) key. HostHeap::mirror then takes the quick path or skips the remake (host.rs:3826-3836 and 3869). Before D1, the stack noise made each rewrite a new key, and the slot was made again at the next draw (`later` for placed views, host.rs:3883). Log: 28,896 shapes kept in 170813 after about 3.5 min, versus 288k in flamingo's run without D1.
- Why this cannot leave a slot on another texture's copy: placed textures map to one internal object per (address, resource description without filler words), made on first use and kept (resource.rs:3567-3600, PLACED_TEXTURES). A rewrite that is the same in words 0-11 therefore resolves to the same object and host copy whether or not it is remade. The only things a remake did extra were stamp `used` (resource.rs:1757) and re-run want_level (host.rs:5460). want_level only matters when the first mip changes, and that changes word 4, so the key, so a remake still happens.
- Logs: 0 "placed texture view not mirrored" lines in all ten runs since 16:07. Every placed texture view found a texture object, and the title uses no placed raw UAV textures (those would be made null).
- Kit angle on history and velocity: raw placed views have no resource object, so no barrier, so no DCC eliminate or decompress and no cache transition through the API. On Series, most render targets use DCC (xfest2022-gr01). The gpu-overview page says DCC can also be turned on for UAV writes and read in place with texture compatibility. A history or velocity target the title renders, then reads next frame, needs its transitions. So it needs a resource object, which means a regular CreateShaderResourceView/UnorderedAccessView (our View::Shader/Unordered), not a placed raw view. D1 does not touch those kinds (create_srv and create_uav at device.rs:442-443 record View::Shader/Unordered with a 10-word desc).
- Side observation, NOT evidence for D1: the texture let-go sweep went from 0 let go in dev.21-keep run 125736 to 11,214 in dev.23 run 170813. Same env apart from log targets. But dev.23 run 161109 also had 0, and dev.20-sf2 121045 had 4,394. It varies by run and scene, so it is not a dev.23 signature.
- Verdict D1: LOW for TAA history/velocity. LOW-MED for anything at all: the only real effect is fewer slot remakes and `used` stamps on placed static textures. That could matter only through the let-go sweep, and slots that hold a copy keep it alive. The live switch view_words_kept (FLICKER-3) is still the right one-flip check.

## 4. A1 (#1183) against the kit: small UAV-only textures and shared SRV/UAV
- What the console expects (kit):
  - Metadata surfaces (CMask/FMask/DCC) are made only for resources flagged as render target (DCC also needs ALLOW_DCC). HTile is made for depth ([kit-ref:c4aab32d]).
  - Series can DCC-compress UAV writes and read DCC UAVs in shaders without a decompress ([kit-ref:3d926824], DCC section).
  - New metadata must be initialized before first use, by a discard barrier or a clear ([kit-ref:9e5961b5]).
  - An SRV and a UAV of one texture read and write the same memory. After a UAV-to-SRV barrier the reads see the writes, with no copy in between.
  - So for a texture with UAV and no RT/DS flag (A1's filter, resource.rs:1590-1597, flags & 7 == 4), the console keeps plain texels and no separate metadata (unless ALLOW_DCC is set, which A1 does not check). One memory serves both views.
- Our side:
  - A1 views are object views (View::Shader/Unordered with a resource), and wait_for is only reached for those (descriptor.rs:1388-1420). Each object has one host copy (resource.rs hosted, 1642ff), so the SRV and UAV of one texture share it. That matches the console.
  - These textures are not title-filled (`fills` false), so the let-go sweep never takes them (resource.rs:2375, `!fills` -> continue). Nothing drops their GPU-written content.
  - A1 makes the copy when the first view is written. That is before the first GPU write, which also matches the console. Before A1 the slot waited: it read null and its writes were dropped.
  - The 170813 log reached the n=256 line of the A1 counter. That counts view writes, not textures, so A1 is active on many slots.
- Size: A1 takes only textures of 1 MiB or less. A TAA history or velocity target is far larger: Series S 1080p RG16F is 8 MB, and RGBA16F at 2560x1440 is 28.8 MB. So A1 never touches the history or velocity textures themselves.
  - It can touch small TAA-side inputs: 1x1 exposure, sample/jitter tables, mask lookups. They now return real contents instead of zeros.
  - If such a table's writer never runs on the host (a refused compute: 6 still refused, all particle/weather hashes per GDKX-WAVE64; or a dispatch we drop), it now returns its seed bytes instead of 0. That is a change, but toward console behaviour.
- Verdict A1: LOW-MED for TAA. It can only change TAA through small side tables. It cannot change the history or velocity resources, and its sharing model matches the kit. A1 is the fix that pairs with A0, which is now partly confirmed (run 172917). Without A1, the ground repeats one tile.

## 5. Ranking: how likely each one makes TAA history/velocity ineffective
1. (Not in my topic; run 172917 confirms part of it.) A0 #996 mesh (X,1,1).
2. A1 #1183: LOW-MED. Small side inputs only. Never the history or velocity themselves. The kit backs its one-copy model.
3. D1 words 12-15: decoding effect NONE (kit layout + code grep). Identity effect LOW (one internal object per address and desc, so a skipped remake still shows the same copy; history and velocity are not placed raw views).
- Not found in the kit: rules for TAA history or velocity resources (the pages only say to use jitter and motion vectors, and that VRS with TAA should bias pixel centres with RSSetShadingRateX). Run 170813 shows no unimplemented-method lines besides the two pipeline slots, so the title never calls that list method on us.

## 6. Tests that can decide (no game needed for the first two)
- T1 (unit, victory-gpu descriptor/host): make a placed SRV and a placed UAV with words 12-15 = 0 and = noise. Assert the same host D3D12 desc and the same host resource. Proves D1 changes no decoding.
- T2 (unit, host.rs mirror tests): write a placed SRV, make the slot, write the same words again, and assert the slot shows the same host copy and that texture_at returns the same object. Proves the identity change cannot swap textures. Add the same with a changed first mip (word 4): the slot must be remade.
- T3 (counter, log only, if T1/T2 pass and D1 is still suspected): per frame, count placed-view rewrites that hit the same key, and count the let-go of textures last seen through a placed slot. Compare view_words_kept 0 and 1 in one session.
- T4 (counter for A1): for each texture A1 makes early, log desc, format and size, and whether any host dispatch or draw ever writes it (crate::texture::host_wrote). A texture that is read but never host-written now returns seed bytes. Those are the ones that could feed TAA wrong values.
- In-game proof stays FLICKER-3's live flips (view_words_kept, unordered_now_off, the latter only partial live).
