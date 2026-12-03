# TX: textures, tiling, streaming and residency (contract draft 1, 2026-12-01)

Source of axioms: the documentation set the other contracts cite (page paths below are relative to its markdown root; version recorded in `PROJECT.md`). Every statement is our own wording, never a quotation. Code refs are the release line (`build-rel045-dev2`, commit cd665af9c): `crates/victory-gpu/src/{texture,tiles,residency}.rs`, `crates/victory-formats/src/texture.rs`, `crates/victory-gpu/src/queue.rs`, and `crates/victory-hle/src/modules/xg.rs`; lines were read in that worktree. Owner: TX (streaming team). Leads from the project's findings file (its findings branch) were checked; no texture- or sampler-feedback-specific finding exists there, so every row below was built from the pages. This is the first TX file; `COPYUP-PULL-1.md` and the tree work cite LD-A23 and MEM-A22 for texture facts and now have TX ids for the tile and layout half.

Page short names used in citations:

| Short | Page |
|---|---|
| LAY | [kit-ref:65584ff1] |
| DIFF | [kit-ref:f1533fe9] |
| SFSG | [kit-ref:18ad32e1] |
| SFSA | [kit-ref:d9549c0c] |
| SFSU | [kit-ref:82f0cb77] |
| DSTIL | [kit-ref:15fd6574] |
| TIER | [kit-ref:90eb99af] |
| CRES | [kit-ref:c96aee65] |
| UTM | [kit-ref:f34cd08b] |
| CTM | [kit-ref:f6a21c7f] |
| CTILES | [kit-ref:cf7ef9b8] |
| TMF | [kit-ref:ed49c259] |
| GRT | [kit-ref:ec9c2e03] |
| PMI | [kit-ref:4ce7e568] |
| RES | [kit-ref:d583a35b] |
| EVICT | [kit-ref:e0461e01] |
| RESPRI | [kit-ref:3d05c958] |
| QRR | [kit-ref:b72d5573] |
| CCRX | [kit-ref:a3a56df3] |

Tags: GUARANTEE (G), LIMIT (L), SILENT (S), REF (stated in another contract; pointer only, not counted). Generation: the tiled-resource, residency and sampler-feedback pages are PC API pages shipped in the documentation set or console pages that name Series consoles as supported; where a page's body keeps PC wording (eviction to disk) the console consequence is tagged SILENT, never assumed.

---

## 1. Scope

TX is everything the console promises a title about the memory of a texture: how its mip levels and texels are laid out (swizzle modes, block sizes, mip tails, array and volume order), the 64 KB tile as the unit of streaming, reserved resources and tile mappings, what an unmapped tile reads and writes, tile copies and tile-mapping copies, the size and tile information a title can ask for, the residency calls (evict, make resident, priority, query), and sampler feedback (feedback maps, MinMip maps and the MinMip filter). Borders: **MEM** owns page allocation, mappability, several views of one page and the page-mapping copy that edits GPU page tables (MEM-A12, MEM-A16, MEM-A22); **LD** owns what a CPU reader sees of a GPU-written texture (LD-A23) and the landing of texture reads (LD-A1, A13, A14); **CP** owns getting title-authored texels to the card (staging, upload, detiling is here only as far as it reads title memory); **GX** owns lists, queues, fences and resource lifetime (GX-A10, GX-A31); **DS** owns storage reads that fill streamed tiles (DS-A10, A22); **PL** owns samplers as pipeline state except the MinMip filter's descriptor fields; **PR** owns presentation. Not TX: the title's content pipeline and compression tool, the host driver's own tiling of our copies (a host fact, not a console promise).

---

## 2. Axioms

| Id | Tag | Statement (own words) | Citation (page :: section) |
|---|---|---|---|
| TX-A1 | G | **Layout.** On this console a texture's mip levels run from the smallest at the base of the texture to mip 0 at the highest offset; in the 4 KB and 64 KB block modes the levels smaller than one block share a mip tail at offset 0, and the array form is a chain of mip chains placed end to end (not a chain of arrays). A block size is chosen by the swizzle mode: linear, 256 bytes, 4 KB, 64 KB, or a hardware-variable size (512 KB on the larger console model, 128 KB on the smaller). Mip levels are padded to the block, so their offsets are block-aligned; in the 4 KB and 64 KB modes the sub-block mips are packed in one block-sized tail whose levels are 256-byte aligned; in the linear and 256-byte modes every level is 256-byte aligned. Volume mips may be split across depth slabs and so need not be contiguous; their ranges are computed per slab. The library that computes all of this (layout, offsets, texel addresses) is part of the kit and runs offline and at runtime. Owner of this fact for LD-A23 (what a CPU reader of a GPU-written texture sees) and for PL's copies. | LAY :: [section redacted] |
| TX-A2 | G | **The tile is 64 KB.** Graphics resources use 64 KB pages on this console, which is also the most common native swizzle block; a texture can be streamed in units of 64 KB, any integer multiple of 64 KB being a legal smallest load/discard unit, and each 64 KB page of a texture is independent of the others. The mip tail (the levels smaller than a tile, packed into one tile per slice) is loaded and mapped as a unit, and A9 keeps it whole. | DSTIL :: [section redacted] ; SFSU :: [section redacted] ; LAY :: [section redacted] |
| TX-A3 | G | **Reserved resources and tile mappings.** A reserved resource has virtual memory and no backing store; it can be created only on a device with tiled-resource support, and it starts with every tile unmapped. `UpdateTileMappings` maps regions of that resource's tiles to tiles of one or more heaps: the mapping need not be in order; several regions may be given in one call and are applied first to last, so a later region overwrites an overlapping earlier one; a range may map sequential heap tiles, map many resource tiles to one shared heap tile, skip tiles (leave their mapping as it was), or map them to NULL. The total tile count on both sides must match. A reserved resource follows the same aliasing, initialisation and data-inheritance rules as a placed resource. | CRES :: [section redacted] ; UTM :: [section redacted] ; TIER :: [section redacted] |
| TX-A4 | G | **Unmapped tiles.** At tiled-resource tier 2 and above (every device of feature level 12_0 or higher is at least tier 2), a read from an unmapped tile gives zero and a write to one is discarded. At tier 1 those accesses are undefined. Our layer asks the device for its tier when it first needs the tiled path and uses this rule only when the answer is 2 or more (`tiles.rs`); the tier the console reports is Q2's count. | TIER :: [section redacted] ; CTILES :: [section redacted] |
| TX-A5 | G | **Tile copies.** `CopyTiles` moves tiles between a tiled resource and a buffer. On the buffer side a tile is linear in memory; [REDACTED: kit text], so the buffer holds no tiled layout of its own. Reads from NULL-mapped tiles are handled and writes to them dropped (tier 2). If several resource tiles that are copied to share one heap tile, the result is non-deterministic and non-repeatable: the hardware's order decides. Tiles that contain packed mips may not be copied this way; the result is undefined and the ordinary texture-copy calls must be used for them. | CTILES :: [section redacted] |
| TX-A6 | G | **Tile-mapping copies.** `CopyTileMappings` copies mappings from one reserved resource to another. Overlapping source and destination regions behave as if the source were first saved to a temporary place. Both regions must fit entirely in their resources; otherwise the result is undefined (the debug layer reports it). | CTM :: [section redacted] |
| TX-A7 | S | **When a tile-mapping update takes effect** relative to lists and draws on the queue. The call is a command-queue method and the page describes the mapping it edits, not the moment the GPU applies it; no page states that a draw submitted after the call sees the new mapping, or that one already in flight keeps the old. Our own use assumes a mapping recorded in an earlier submission-time step is ahead of the list that reads the tiles. | (absence; UTM :: [section redacted] ; CRES :: [section redacted] |
| TX-A8 | G | **What a title can ask about tiling.** The tiling query returns the number of tiles for the whole resource, the packed-mip description (how many standard and packed mips, how many tiles the packed set takes, and where it starts), the standard tile shape in texels for the non-packed mips, and a per-subresource tiling record (width, height, depth, first tile) — with a marker for a subresource that lies in the packed set, whose record is then meaningless and whose layout is given by the packed-mip description. The size of a texture for heap planning comes from the allocation-info call, not from this one. | GRT :: [section redacted] ; PMI :: [section redacted] |
| TX-A9 | L (vendor-specific, undefined) | **Packed mips may not be partially mapped.** If only some of the tiles of the packed-mip set are mapped, what a read or write of that set does is specific to the hardware and not promised. A title maps the whole packed set or none of it. | PMI :: [section redacted] ; TIER :: [section redacted] |
| TX-A10 | G | **Residency at creation.** A committed resource and its implicit heap are made resident for GPU access before the creation call returns; the resource's GPU virtual-address mapping cannot be changed afterwards (remapping is what reserved resources are for). The residency calls exist on this console: a title may evict and re-make-resident committed resources, heaps, descriptor heaps and query heaps; objects are resident at creation; the make-resident count is a reference count, so as many evicts as makes are needed for the eviction to take; an evicted object keeps its virtual address and its descriptors. | CCRX :: [section redacted] ; RES :: [section redacted] ; EVICT :: [section redacted] |
| TX-A11 | L (the title's duty; the failure is not named) | **Fence around residency changes.** Make-resident must return before the GPU executes a list that references the object, and evict must be called only after the GPU has finished executing every list that references it. A title that touches an object while it is not resident has no promised result. | RES :: [section redacted] ; EVICT :: [section redacted] ; QRR :: [section redacted] |
| TX-A12 | S | **What eviction does on this console, and what the residency statuses mean here.** The make-resident and evict pages keep PC wording: the operation pages data to disk and back, and works against a residency budget. A console with one fixed pool, where every committed resource is resident at creation (A10), has no such budget; what evict frees, whether the bytes survive, and what a query reports after it are not stated. Set-residency-priority is accepted on this console, and what it changes with no eviction pressure is not stated. | RES :: [section redacted] ; EVICT :: [section redacted] ; RESPRI :: [section redacted] ; QRR :: [section redacted] |
| TX-A13 | G | **The residency query.** A Series console exposes the residency-status query for an array of resources; it returns one status value per resource. The values are the PC enumeration's (the console page adopts it by reference); what a status means for a title resource on this console is part of A12's silence. | QRR :: [section redacted] |
| TX-A14 | G | **A committed resource does not move.** Its GPU virtual address and mapping are fixed from creation; the only console way to change which memory a texture's address range shows is a reserved resource with tile mappings (A3) or a page-mapping copy (MEM-A22). | CCRX :: [section redacted] ; TIER :: [section redacted] |
| TX-A15 | G | **Sampler feedback hardware.** Sampling can write a feedback map that records the sampling pattern. Two representations exist: a MinMip map (one texel per region, an 8-bit 5.3 fixed value holding the largest — lowest-value — sampled mip in that region, written with an atomic MIN) and a MipRegionUsed map (a flag per region and mip, written with an atomic OR). Both are R8_UINT; feedback maps must be initialised before use (the maximum value for MinMip, zero for MipRegionUsed); the map's dimensions must be [REDACTED: kit text], with the same dimensionality. The texture and map are paired in one linked-resource descriptor, so one descriptor reaches both. The hardware does not support non-zero integer texel offsets, multisampled 2D images, unnormalised coordinates, or gather sampling. | SFSG :: [section redacted] ; SFSA :: [section redacted] |
| TX-A16 | G | **The MinMip clamp.** A MinMip map, sampled with the MinMip filter at the texture coordinates, yields a minimum-LOD clamp per region, which is then applied when the tiled texture is sampled. The console GPU has a dedicated modified bilinear filter with a MIN step, a configurable slope (one of eight values) and offset (one of six), chosen in the sampler; the map must have [REDACTED: kit text] texture's, R8_UINT format and one mip, and is recommended to use the smallest swizzle mode. | SFSG :: [section redacted] ; SFSA :: [section redacted] |
| TX-A17 | G | **Feedback read-back.** Feedback data is copied between a feedback resource and an ordinary R8_UINT texture by the resolve call with the encode and decode feedback modes, in either direction; a feedback UAV is write-only in a shader, and the sampled-texture argument of a feedback write is ignored on this GPU (the linked descriptor carries the pairing). | SFSA :: [section redacted] |
| TX-A18 | S | **Sampling at a residency edge.** What a shader sees when it samples a texture that is only partially resident, beyond the tier-2 rule for an unmapped tile (A4) and the MinMip clamp (A16): the filtering across a boundary between a mapped and an unmapped tile, and the LOD chosen there, are not promised. The kit's engine example clamps with the MinMip map and treats the clamp as the whole answer. | (absence; TIER :: [section redacted] ; SFSG :: [section redacted] ; SFSU :: [section redacted] |
| TX-A19 | L (unsupported flag) | **No no-hazard tile mapping.** The tile-mapping flag that would skip the hazard wait before a mapping change is unsupported on this console and must not be used; a mapping update is given no flag. | TMF :: [section redacted] |
| TX-A20 | REF | A shader-written texel lies in the title's memory in the texture's tiled layout; a CPU reader sees exactly those bytes in that layout, and a byte nobody wrote keeps the title's value. Stated in LD; TX-A1 says what the layout is. | see LD-A23, LD-A1 |
| TX-A21 | S | **Heap lifetime under tile mappings.** Whether a tile mapping keeps its heap alive, and what a draw reads through a mapping whose heap was freed, is not stated. The nearest written rule is for page-mapping copies, where the pool's pages must stay mapped while the copied mappings are in use (MEM-A23). A layer should keep the heap at least until every flight that can read the mapped tiles has run. | (absence; UTM :: [section redacted] ; CTM :: [section redacted] ; see MEM-A23) |
| TX-A22 | G | **Alignment.** The row pitch of a texture copy is aligned to 1024 bytes on this console (not the PC's 512); the PC's 64 KB/4 MB buffer alignment requirement does not apply, though validation code may still report it; the default constant-buffer alignment is 16 bytes instead of the PC's 256. | DIFF :: [section redacted] |
| TX-A23 | REF | A page-mapping copy edits the GPU page tables of a resource's address range; it is not a tile mapping and does not touch a reserved resource's tiles. Stated in MEM. | see MEM-A22, MEM-A24 |
| TX-A24 | REF | The title fences before it frees or reuses a resource the GPU may still read; raw-memory reuse is the silent half. Stated in GX. | see GX-A10, GX-A31 |
| TX-A25 | S | **What a title can learn about live tile residency.** No call in the set reports which tiles of a reserved resource are mapped now: the tiling query is static, and the residency query is per resource. The title is expected to track its own mapping calls; a layer that maps or unmaps tiles for its own copies must keep that record itself. | (absence; GRT :: [section redacted] ; QRR :: [section redacted] ; UTM :: [section redacted] |

Counts: GUARANTEE 14 (A1, A2, A3, A4, A5, A6, A8, A10, A13, A14, A15, A16, A17, A22), LIMIT 3 (A9, A11, A19), SILENT 5 (A7, A12, A18, A21, A25), REF 3 (A20, A23, A24). Total 25 ids.

What the title actually does (measured and code, not documentation): its streamed textures are not D3D12 reserved resources in our path. The queue module records that the title streams texels into pool pages and maps those pages into its own tiled address range with the page-mapping batch call (`queue.rs:1301 copy_page_mappings`, whose comment names the title's call site), and its texture layouts are answered through the XG texture-computer object the kit defines (`xg.rs:470 tiling`, `XGTextureAddressComputer`), from our own layout implementation. So for this title TX-A3 to A9 are guarantees about tools it does not use; the path it does use is MEM-A22 (page-mapping copies) plus TX-A1/A2 (layout and tile unit). Our own `tiles.rs` uses the reserved-resource tools for our host copies, and then TX-A7 is our assumption. A layer count of which path the title uses is Q1.

---

## 3. What the layer may do, and must do

| Id | Freedom or duty |
|---|---|
| A1 | Duty: compute a texture's layout from its description and swizzle mode, never from a PC assumption; present a GPU-written texture's bytes to a CPU reader in that layout (LD-A23), and address every mip and slice as the layout says. Freedom: the layout of our own host copies (a host texture may use any tiling the driver accepts) as long as the texels a shader reads are the console's texels. |
| A2 | Duty: where the layer tiles a texture, use 64 KB units, and treat the mip tail as one unit; never assume a level smaller than a tile is independently streamable. Freedom: our default host copies are whole committed textures; the levels-on-demand mode is the tiled form. |
| A3 | Duty: a reserved resource starts all-NULL; every tile a view can reach must be mapped before the view shows it; a mapping call's regions and ranges must add up; use only the no-flag form (A19). Freedom: any number of heaps, any run layout, a level mapped from several runs. |
| A4 | Duty: rely on the tier-2 zero/discard behaviour only after reading the device's tier at startup (our `wanted()` does); never show a view whose first level has no tiles where a non-zero texel matters (our views start at the first held, tiled level). Freedom: NULL mappings as a black filler. |
| A5 | Duty: never use tile copies on packed mips; never rely on the order of writes to a shared tile. Freedom: ordinary texture copies for packed mips; CopyTiles is unused by us today. |
| A6 | Duty: keep both regions inside their resources; overlapping is allowed and behaves as through a temporary. Freedom: use it to duplicate a mapping. |
| A7 | Duty (the guess): if we record a mapping update in a submission-time step, we assume it is ahead of that list on the queue; the count/test named in section 5 must keep that honest, and a mapping that must precede a draw should be submitted before it, not merely recorded. |
| A8 | Duty: a tiling query must answer for the console layout, not the host driver's; the XG path does this for 2D 64 KB modes (3D fails as the console does). Freedom: answer from our own layout record. |
| A9 | Duty: map the whole packed set when any of its levels is shown; never partially map it. Freedom: write zeros to the not-held levels of the packed set before a copy, as our claim/zero pass does. |
| A10 | Duty: a committed resource needs no make-resident on the console, but our host copies do (a host requirement, not a console one); an evicted object keeps its address and descriptors. Freedom: our layer never evicts title resources. |
| A11 | Duty: if we ever evict a host resource, fence it: make resident before the list that uses it, evict after the last list that used it. The host's own make-resident count is ours to match. |
| A12 | Duty (the guess): treat eviction as unused for title resources; count any call before relying on it. |
| A13 | Duty: answer a residency query truthfully from our own records; never report a usable title resource as not resident. |
| A14 | Duty: a committed resource's address is stable for its life; a host copy made of one keeps its address. |
| A15 | Duty: initialise a feedback map before a frame that writes it (maximum for MinMip, zero for MipRegionUsed); pair it with the right texture and mip region; honour the four hardware restrictions when translating feedback writes. Freedom: suballocate many feedback maps in one array, as the kit's sample does. |
| A16 | Duty: create the MinMip map with matching dimensions, R8_UINT and one mip; carry the title's slope/offset into the sampler. Freedom: our layer does not choose the values. |
| A17 | Duty: translate the resolve encode/decode modes; a feedback UAV is write-only. |
| A18 | Duty (the guess): an unmapped tile reads zero at tier 2; do not claim more than that across a residency boundary; the title's own clamp is the tool. |
| A19 | Duty: never pass the no-hazard flag. |
| A20 | (REF) Duty: never store a byte into a texture the title's CPU also reads outside the documented tiled layout; see LD-A23 and LD-A1. |
| A21 | Duty (the guess): keep a heap at least until every flight that can read its mapped tiles has run; our pool returns runs only when the host copy is dropped, which waits on the card (GX-A10). |
| A22 | Duty: use the console's 1024-byte pitch for copies and the 16-byte constant-buffer alignment; the driver validates, but a host copy that assumed the PC's 512 would be wrong at the console boundary. |
| A23 | (REF) Freedom: page-mapping copies and tile mappings are different tools; never use one to do the other's job. Our page-mapping path is MEM's row 23. |
| A24 | (REF) Duty: fence before freeing a texture or a heap a flight can read. |
| A25 | Duty: keep our own record of which tiles we mapped; no query will tell us. |

---

## 4. Code map

`G` = `crates/victory-gpu/src/`; `F` = `crates/victory-formats/src/`; `H` = `crates/victory-hle/src/modules/`. Marks: OK, ASSUMES, VIOLATES, GAP (axiom has no code), HOST (no console counterpart).

| Axiom | Where today | Mark |
|---|---|---|
| A1 | `F:texture.rs:163 Layout`, `:177 first_tail_mip`, `:178 mips`; module header F:texture.rs:1-30 (mip tail at 0, mip 0 last, block sizes, alignment; implemented from the open address library, not from kit text). Consumers: G:texture.rs `layout.mips` (detile/upload), G:tiles.rs `held_levels` :1277, H:xg.rs `tiling` :470. Tests: `layouts_match_addrlib` F:texture.rs:1582; `element_offsets_follow_the_layout` H:xg.rs:682; `size_alignment_and_mip_offsets_are_wide` :696. | OK. |
| A2 | G:tiles.rs `TILE` :60 (64 KiB), `HEAP_TILES` :64 (a 64 MiB heap of 1024 tiles); packed levels tracked as one `packed` bit (:534-537). Our default host copy is a whole committed texture, not tiled: the tile path is `VICTORY_LEVELS_ON_DEMAND=1` (G:tiles.rs:74-78). | OK (the tiled path); HOST for the default whole-copy choice. |
| A3 | G:tiles.rs `Tiled::make` :281 creates a reserved resource (`CreateReservedResource` :994 in the test rig; the description uses `D3D12_TEXTURE_LAYOUT_64KB_UNDEFINED_SWIZZLE` :973-989); `take` :154 takes heap tiles; `give_locked` :510 records one region per subresource with the runs taken (`UpdateTileMappings` :557, flags `NONE`); a level may come from several runs (test `a_level_on_several_ranges` :1245). | OK. |
| A4 | `wanted()` :78 and the rig's tier check :831-834 require tier 2; views start at the first level that is both held and tiled (`first_shown` :596, `show_from` :653, `descriptor/host.rs` `make`); levels without tiles read as zeros (tests `levels_arrive` :1133, `card_wrote_failure_does_not_poison_card_mask` :1530). | OK (card tests). |
| A5 | No `CopyTiles` call anywhere in the tree (grep). Uploads use the ordinary texture copy (`G:texture.rs:698 upload`, `record_upload` :951). | GAP (unused); the hazard rule is not exercised. |
| A6 | No `CopyTileMappings` call (grep). | GAP (unused). |
| A7 | G:tiles.rs header :19-27 and the doc of `give_locked` :500-510: the call is made "from a submission-time step of a list that writes every level of `may` ... the call is ahead of that list on `queue`". The card test `a_card_copy_lands_after_the_give` :1164 asserts the card copy sees the tiles after the give. | ASSUMES (SILENT); the test is a card test of our assumption, not of the console. |
| A8 | H:xg.rs:470 `tiling` answers from `F:texture.rs Layout`, for 2D 64 KiB plane-0 modes only; 3D fails on purpose (:479-481, the comment says the console's library behaves the same). The D3D12 `GetResourceTiling` is not hooked: a title calling it would reach the host device. The title uses the XG path (H:xg.rs is its texture computer; measured only as "no host-call count", Q2). Heap sizing uses `GetResourceAllocationInfo` in our own code (`book.rs:324`, `pool.rs:641`, `host.rs:570`). | OK for the XG path; ASSUMES the title never calls the D3D12 query. |
| A9 | G:tiles.rs `claim` :450, `give_locked` :534-537 (all packed levels are mapped together when any is named); `a_reused_tile_reads_as_written` :1216. | OK. |
| A10 | Host side: `resource.rs` creates committed host textures; our own committed resources need a host make-resident before use (`host.rs:534`, `:16587`, `host/title_stock.rs:171`; `bufferheaps.rs:10` calls each committed one "a MakeResident and a mapping wait of its own"). No `Evict` call in the tree. | OK for our host side; GAP for eviction (unused). |
| A11 | No `Evict`, no residency fence of our own; make-resident is called before the buffer is used (host.rs:534 and the staged path). | GAP (unused); the duty would bind any future eviction. |
| A12 | Nothing. | GAP; SILENT is the honest reading (Q3). |
| A13 | `IDXGIDevice::QueryResourceResidency` is not hooked; the host's answer would be returned. | GAP. |
| A14 | Committed resources keep their address; reserved ones only in `tiles.rs`; a host copy is never re-placed at another address. | OK. |
| A15, A16, A17 | No sampler-feedback code in the active path: `CreateSamplerFeedbackUnorderedAccessView`, `CreateMinMip...`, the feedback resolve modes and the MinMip sampler fields appear only in the replay recorder's device table (`replay/record.rs:988-1001`) and are never implemented; the title has not been seen to use them (no missing-slot warning, Q2). | GAP; the title does not use it (unmeasured beyond warnings). |
| A18 | Views expose only held, tiled levels; unmapped levels read zero. The boundary filtering is the title's clamp. | ASSUMES (the guess) on the card tests above. |
| A19 | Flags `D3D12_TILE_MAPPING_FLAG_NONE` at G:tiles.rs:557. | OK. |
| A20 | (REF) See LD. `texture.rs` reads title memory and detiles it into a host copy (`upload` :698, `fill` :1652, `detile` :1685); the host copy is never written back into title memory by TX. | OK (border). |
| A21 | G:tiles.rs `Tiled::drop` :631 returns the runs to `POOL`; the reserved texture is dropped with the host copy. No unmap is issued before that; the heap outlives the mapping by construction, and the host copy is retired after the card is done with it (GX-A10). | ASSUMES (SILENT) on the retirement order. |
| A22 | Copies through `D3D12_PLACED_SUBRESOURCE_FOOTPRINT` from the layout (`Laid` :770, `footprints` :1004); no explicit 1024-byte check of ours; the driver validates. | ASSUMES the driver; the constant-buffer default is the host's. |
| A23 | (REF) The title's streaming path is `queue.rs:1301 copy_page_mappings` (page-mapping copy into its tiled range), which is MEM's row 23 and its known violation; TX only cites it. | border. |
| A24 | (REF) See GX; the tile pool's `drop` is the only free path here. | border. |
| A25 | `Given` in G:tiles.rs :241-260 (levels, packed bit, runs) is the only record of what is mapped; nothing asks the card. | OK (the record exists). |

Code with no axiom behind it (host guesses): levels on demand as a whole (G:tiles.rs:1-52: the reserved host copy, the 64 MiB pool, the 1 MB floor, no reclaim while the host copy lives); the hot-hash policy for guarded textures (`texture.rs:118-145`, `HOT_FRAMES`), whole-texture detiling (`texture.rs:12 shortcut`), the alias copy through a staging buffer (`texture.rs:171 through`), the host staging pool (`texture.rs:2030 staging`), and `residency.rs` entirely (host RAM pressure and shedding: it has no console counterpart; the console never asks a title to give host copies back). None of these may change the texels a shader reads or the bytes a CPU reader sees.

---

## 5. Conformance tests

Existing tests:

| Axiom | Test (file) |
|---|---|
| A1 | `layouts_match_addrlib` (`victory-formats/src/texture.rs:1582`); `smaller_mips_need_only_the_start_of_the_texture` (:1666); `depth_stencil_is_two_planes` (:1692); `deep_volumes_keep_their_chain_in_each_slabs_tail` (:1548); XG path: `element_offsets_follow_the_layout` (`victory-hle/src/modules/xg.rs:682`), `size_alignment_and_mip_offsets_are_wide` (:696), `layout_and_copies_through_the_object` (:727), `bad_descriptions_fail` (:827) |
| A2, A3, A4 (card) | `levels_on_demand_on_the_card` (`tiles.rs:1441`), `levels_arrive` (:1133), `a_card_copy_lands_after_the_give` (:1164), `a_reused_tile_reads_as_written` (:1216), `a_level_on_several_ranges` (:1245), `the_view_starts_at_the_first_level_with_tiles` (:1270), `a_full_card_keeps_new_levels_waiting` (:1368), `a_claim_given_up_is_made_again` (:1420) |
| A4 | `card_wrote_failure_does_not_poison_card_mask` (`tiles.rs:1530`); `an_uncommitted_tail_reads_as_zeros` (`texture.rs:2163`) |
| A19 | any test that reaches `give_locked`; the flag is a constant (`tiles.rs:557`) |
| A22 | `texture_copies_reject_overflowing_pitches` (`victory-formats/src/texture.rs:1713`); `depth_pitch_*` (:1737-1819) |

("Card" tests need a device; see `TEST-PLAN-LD-GX.md` for the rig words.)

Missing tests, one assertion each, with the case that must fail (names follow `contract_tx_<nn>_`):

| Id | Assertion, and the must-fail control |
|---|---|
| contract_tx_01 | For a set of descriptions (2D, array, cube, volume; linear to 64 KB swizzles), the layout's mip offsets, tail membership and slice size equal the console library's answers. Must fail if the layout is computed with mip 0 first (the PC habit). |
| contract_tx_02 | A texture streamed in 64 KB units shows a held tile and not the others; the mip tail is one unit (a write to one tail level does not leak into another's texels). Must fail if a level smaller than a tile is treated as independent. |
| contract_tx_03 | A reserved texture is all-NULL at creation: every texel reads zero until its tiles are mapped. Must fail if creation maps anything. |
| contract_tx_04 | At tier 2, a read from an unmapped tile is zero and a write to one is dropped; the same test must refuse to run (not pass) on a device reporting tier 1. |
| contract_tx_05 | `CopyTiles` of a packed-mip tile is refused by us, and a multi-mapped tile copy is never asserted deterministic. Must fail if the layer uses CopyTiles on packed mips. |
| contract_tx_06 | Overlapping copy-tile-mapping regions give the "through a temporary" result; a region one tile outside the resource is refused. Must fail if the overlap is copied in place. |
| contract_tx_07 | A mapping recorded in a submission-time step is applied before the list's draw reads the tiles (card): the draw samples the new tiles. Must fail if the step is recorded after the draw's copy, or if the mapping is issued on another queue without a fence. |
| contract_tx_08 | A 2D 64 KB-mode texture's tiling answer (tile count, packed info, shape, per-subresource records) matches the layout; a 3D texture fails as the console does. Must fail if the query answers from the host device. |
| contract_tx_09 | The packed set is mapped whole or not at all: a partial mapping is refused. Must fail if a level in the packed set is mapped alone. |
| contract_tx_10 | A committed resource is usable at creation with no make-resident from us; an evicted object keeps its descriptor and address. Must fail if the layer re-creates or re-addresses it after eviction. |
| contract_tx_11 | If eviction is ever added: a list referencing an evicted object is not executed before make-resident returned, and evict is not called while a flight can read it. Must fail if the order is reversed. |
| contract_tx_13 | A residency query answers from our records and never reports a usable title resource as evicted. Must fail if it passes the host's answer through unchanged. |
| contract_tx_14 | A committed texture's address is the same before and after any number of frames; a reserved texture's address is stable while its mappings change. Must fail if a host copy is re-placed at a new address mid-life. |
| contract_tx_15 | A feedback map initialised to the maximum (MinMip) or zero (MipRegionUsed) and written by a frame of sampling has the expected pattern; an uninitialised map does not. Must fail if the init is skipped. |
| contract_tx_16 | A MinMip map of one mip and the texture's fractional dimensions clamps the sampled LOD; a wrong-sized or two-mip map is refused. Must fail if the clamp is ignored. |
| contract_tx_17 | The encode and decode resolve modes round-trip feedback data between the feedback resource and an R8_UINT texture. Must fail if the modes are swapped. |
| contract_tx_19 | Every mapping call our layer issues carries the no-flag value; a call with the no-hazard flag is refused before it reaches the device. Must fail if a flag other than NONE is passed. |
| contract_tx_21 | A heap whose tiles are mapped is not freed or reused while a flight that can read the mapping is in the air. Must fail if the pool returns the runs at the texture's drop before the card is done. |
| contract_tx_22 | A copy with a row pitch not a multiple of 1024 is refused or padded; a copy with a 512-byte assumption is wrong. Must fail if our footprint maths uses the PC pitch. |
| contract_tx_25 | The layer's record of mapped tiles equals the mappings it issued after a random sequence of gives and drops. Must fail if a give is issued without the record, or the record is not cleared on drop. |

---

## 6. Open questions and the cheapest measurement

| # | Question | Cheapest measurement |
|---|---|---|
| Q1 | Which streaming path does the title use: page-mapping copies into its tiled range, or D3D12 reserved-resource tile mappings? (The code says the former; TX-A3 to A9 then describe tools it does not use.) | Count the title's `CopyPageMappingsBatchX` calls and any `UpdateTileMappings`/`CreateReservedResource` calls on its device (the queue already logs its first calls); one load plus two scenes. |
| Q2 | Does the title call the D3D12 tiling query, the residency calls, or any sampler-feedback entry point? | Missing-slot warnings and first-call logs; the XG path logs through `xg.rs`. Today: no sampler-feedback call seen; the XG computer is used. |
| Q3 | What would eviction do to a title resource on this console (TX-A12)? | Not measurable on this PC without a console; count the title's calls (Q2). Until then treat eviction as unused. |
| Q4 | When does an `UpdateTileMappings` call take effect relative to a draw (TX-A7)? | A card test: record the mapping in a submission-time step and draw with the tiles; the same with the mapping issued after the draw. Our test `a_card_copy_lands_after_the_give` is the positive half; the must-fail half is not written. |
| Q5 | Does a title ever read a texture's bytes through the tiled layout on the CPU (LD-A23), and which formats? | The read-watch run (`VICTORY_READ_WATCH=1`) by format and size; compare with the default read-back kinds. |
| Q6 | What does a shader see across a residency boundary (TX-A18)? | Only a console or a card test with a deliberately partial mapping; a WARP test proves zero reads, not filtering. |
| Q7 | Are packed mips ever partially mapped by us? | `claim`/`give_locked` already map the packed set together; a count of `packed` gives against texels read in the packed range proves it in a run. |

---

## 7. Judge's review and method (author, 2026-12-01)

No independent refuter has read this file; it is the author's own review. Every axiom's page was re-opened through the kit graph and, for the long pages, read whole (the graph's section output caps at 8000 characters; the layout, sampler-feedback and tiling pages were read from the files). The project's findings file has no texture-specific rows, so nothing was inherited unverified.

Decisions:

- **Line between TX and the existing contracts.** LD-A23 already states that a CPU reader of a GPU-written texture sees the swizzled layout; TX-A1 now owns what that layout is, and TX-A20 points back. MEM-A22 already owns the page-mapping copy; TX-A23 points there and does not restate it. GX owns resource lifetime (TX-A24).
- **The title's actual path is named.** The code and its comments say the title streams through pool pages mapped by the page-mapping batch call, not through D3D12 reserved-resource tile mappings. The contract keeps both, labels the tile-mapping rows as tools the title does not use, and points at MEM's row for the path it does use. This matters to the copy-up work: its streaming reads are that path, not TX-A3's.
- **Residency.** The make-resident/evict pages name Series consoles as supported and are therefore axioms of the API's existence, but their bodies keep PC wording. TX-A10 takes only what the console pages also say (committed resources resident at creation, fixed VA, the ref-count and descriptor rules); what an eviction does to bytes is TX-A12 SILENT, not assumed.
- **Sampler feedback** is fully specified by the pages (two map types, atomics, initialisation, power-of-two regions, R8_UINT, linked resources, four hardware restrictions, the MinMip filter's 8 slopes and 6 offsets, encode/decode resolve). It is a GAP in our code and unused by the title in every log seen; both facts are stated.
- **Packed mips.** The one dangerous partial-mapping rule is stated twice (the packed-mip description and the tier rules) and is TX-A9; our `tiles.rs` already maps them together, with a test.
- **What is silent:** the moment a mapping update takes effect (A7), what eviction does here (A12), filtering across a residency boundary (A18), heap lifetime under mappings (A21), and live tile residency as a queryable fact (A25). None is licensed by the silence; A21 and A7 get counts/tests before any code leans on them.

Code-map entries re-read in the worktree (`build-rel045-dev2`, cd665af9c):

| Entry | Checked | Verdict |
|---|---|---|
| `F:texture.rs:163 Layout` | body and header | right: tail at 0, mip 0 last, block sizes, `first_tail_mip` |
| `G:tiles.rs:281 make`, `:154 take`, `:510 give_locked`, `:557 UpdateTileMappings` | bodies | right: reserved resource, heap tiles, one region per subresource, `NONE` flags |
| `G:tiles.rs:78 wanted`, `:831-834` tier check | bodies | right: requires tier 2 |
| `G:tiles.rs:1277 held_levels`, `:596 first_shown`, `:653 show_from` | bodies | right: only held, tiled levels are shown |
| `H:xg.rs:470 tiling` | body | right: 2D 64 KiB plane 0 only, 3D fails |
| `G:texture.rs:698 upload`, `:1652 fill`, `:1685 detile` | bodies | right: whole-texture detile, staging into the host copy |
| `G:queue.rs:1301 copy_page_mappings` | body and comment | right: the title's streaming path, done at the call (MEM's violation, not TX's) |
| `G:host.rs:534 MakeResident`, `:16587`, `host/title_stock.rs:171` | bodies | right: host resources are made resident before use |
| `replay/record.rs:988-1001` | table | right: feedback and reserved-resource methods are recorded but not implemented |

Where the graph failed: `tiles.rs` and `texture.rs` are behind `pub(crate)` and the graph answered node names but not bodies, so every line above was read in the file; the graph's snapshot also predates `tiles.rs` in some call edges, so callers were confirmed by grep.

### Struck

- "A texture's mip levels run from mip 0 upwards": the console's order is the other way (A1). This is the one place a PC habit would pass a test that only checked sizes.
- "Eviction pages data to disk on the console": PC wording on a page that names Series as supported; it is SILENT here (A12), not a guarantee.
- "A tile mapping keeps its heap alive": not written (A21).
- "The tile-mapping update is ordered with the queue": not written (A7).
- "Sampler feedback is a supported feature of the title's build": the API exists (A15 to A17), our code does not implement it, and the title has not called it in any log seen; it is a GAP, not a used path.

## 8. Contracts still missing

The subsystem table in `README.md` lists four more subsystems with no contract file: **PL** (pipelines and shader cache; `pipeline/`, `victory-shader`, `victory-pipeline`; expected few axioms and many host guesses), **TH** (threads, scheduling and affinity; `affinity.rs`, `kernel.rs`, `xasync.rs`, `cores.rs`; owes GX-A11 and the priority work), **PR** (present, pacing and frame generation; `frame.rs`, `dxgi.rs`, `host/pace.rs`, `streamline.rs`; owes GX-A21 to A26), and **HLE** (the other OS services; `victory-loader`, `victory-pe`; owes MEM-A11, MEM-A33, WT-A20 to WT-A25). PL is the next largest body of behaviour behind GX; PR is the one whose missing rows (frame events and present) the README already names as the first violations.