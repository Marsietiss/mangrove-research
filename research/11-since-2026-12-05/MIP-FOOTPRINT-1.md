# MIP-FOOTPRINT-1: per-mip copy footprints (lead 8, group C), 2026-12-06 18:1x

Branch `max/mip-footprint` de157e9ba (from integration 20db6b328), queued on the merge train.
Switch: `VICTORY_MIP_FOOTPRINT=1`, launch, default off = old paths byte-identical (only new log lines).
Lead 8 is an external, unverified description; nothing below rests on it as evidence.

Sources used: code graph (texback / tiling / footprint nodes), grep of WORKBOARD (no prior judged work on footprint, texback or reverse tiling; only the 17:56 launch line), notes graph not needed beyond that, kit (`scarlett-tex-layouts`: BC blocks are one element; mips are laid out in elements, smallest first; D3D12_SUBRESOURCE_FOOTPRINT page), contracts (LD-A23, TX-A1), Exa (D3D12 rules, below), the offline spec mirror (no direct hit).

## Paths and what they do today (file:line in the worktree)
| path | footprint query, offset | GPU copy dims | reverse tiling dims |
|---|---|---|---|
| texture read-back of shader-written textures, `texback.rs` `record` ~:306 | one query per subresource, offset = running total rounded to 512 (`D3D12_TEXTURE_DATA_PLACEMENT_ALIGNMENT`) | whole subresource by index, no box: D3D12's native (block-rounded) size | `tile_all` -> `Layout::walk` (victory-formats texture.rs:~912): the title layout's mip in elements, `dim()` = texels halved, then rounded up to blocks (logical) |
| texture upload, `texture.rs` ~:2274 | multi-subresource query at base 0 (D3D12 places each at 512) + pool base, which `pool.rs:510` rounds to 512 | whole subresources | detile, layout mip (logical) |
| zeros / card_writes / copykeep / alias copy / depth twins | multi query at base 0, or one subresource in its own buffer at offset 0 | whole subresources | none |
| title's footprint query (`resource.rs` `copyable_footprints`) | placement 512 by default (`VICTORY_FOOTPRINT_PLACEMENT=256` = console's) | width/height rounded to blocks (`subresource()` ~:765) | n/a |
| title copy buffer -> texture, `list.rs` `copy_texture_region` ~:1205 | title's footprint, our buffer at offset 0 | **title's footprint Width/Height as given** | n/a (GPU) |
| title copy texture -> buffer, `list.rs` `read_back` ~:1391 | our read-back buffer at 0 | **title's footprint Width/Height as given** (`host_rows` keeps them) | n/a |
| XG CopyInto/FromSubresource (victory-hle xg.rs:375/411) | n/a | n/a | layout mip, logical elements |

Preparation-failure text before this branch: texback `could not be tiled` printed only `?e, mip, slice` (no field); the other texback refusals (`names a subresource the host texture lacks`, `no address equation`) name counts, not the differing field.
Fence rejection (texback tickets: `skipping texture readbacks whose title allocation changed`, `land_with`): kept unchanged.

## Verdicts
1. **Footprint offset not 512-aligned: NOT PRESENT.** Code: every host query above places at 512 (texback rounds explicitly; the rest ask D3D12 at base 0 or use 512-aligned pool offsets). Pinned by test `footprint_offsets_are_placed_at_512` (with a control showing 256 placement does give non-512 offsets).
2. **BC mip smaller than a block copied with logical instead of block dims:**
   - texback: NOT PRESENT (copies whole subresources by index, so D3D12 picks the native size). Also: BC formats cannot be UAV targets in D3D12, so a BC texture never gets here.
   - title copies (`list.rs`, both directions): **EXISTS in code** (no rounding); **reached: UNKNOWN.** D3D12 requires a BC footprint Width/Height in multiples of 4: Exa found a public SDL issue (libsdl-org/SDL #15348) quoting debug-layer error #867 COPYTEXTUREREGION_INVALIDSRCDIMENSIONS ("Width is 2, and must be a multiple of 4"), after which the list fails to Close with E_INVALIDARG. Our own `copyable_footprints` answers in whole blocks, so a title that uses it never trips this; a title using its own numbers or XG could. The debug layer is off in our runs, and our `HostList::close` treats a failed Close as fatal (`fail`). We have had no such crash, but whether the runtime checks this without the debug layer is UNKNOWN.
   - reverse tiling with block instead of logical dims: NOT PRESENT (tiler uses the layout's logical mip in elements, which equals D3D12's block-rounded size counted in blocks; test `native_host_footprints_agree_with_logical_title_mips`, 19 BC + 3 plain formats x 9 sizes incl. 4097x3, 250x130, 1x1 x arrays 1/3, every mip, >1000 subresources).
3. **A defect the lead does not name, found on the way: texback numbers host subresources from the title's level 0** (`slice * host_mips + title_mip`), but a host copy can start at a later title level (`HostTexture::base`, `held_only` / `base_level`; host desc = `mip_tail(base)`). Then title mip m gets host level m (= title level m+base): LD-A23 broken (the wrong level lands, or the tiler refuses it as TooSmall and nothing lands). **EXISTS in code; reached: UNKNOWN** (base > 0 needs a 2D single-slice mipped texture first viewed from a level > 0; texback's default kinds are UAV-written water maps).
4. **Failure message hides the differing field: EXISTS** (texback `could not be tiled`). Fixed unconditionally (log text only).

## What is built (de157e9ba)
- `crates/victory-gpu/src/mipfoot.rs` (new): switch, `differing(layout, mip, host)` naming `block`, `elements_across`, `rows`, `depth`, `element_bytes`, `row_pitch_below_row`, `mip`; `native()` / `part_blocks()`; observers.
- texback `record`: switch on -> host index from `base` (title levels below base are skipped: the host copy has no such level), footprint compared with the layout's mip, a mismatch refuses the read-back before anything is recorded (warn `a texture readback was not prepared: a host footprint is not the title layout's mip`, with `differing=`). `Subresource.host_index` carries the index; off = `slice * mips + mip` as before.
- list `copy_texture_region` (buffer->texture) and `read_back` (texture->buffer): switch on -> `PlacedFootprint::native_blocks()` (same rows and bytes; test `rounded_footprints_span_the_same_bytes`).
- Always on, log only: `a texture readback of a host copy that starts past the title's level 0` (powers of two), `a title copy names a block-compressed footprint in part blocks` (powers of two, by direction), and the fuller `could not be tiled` line.
Tests: `cargo test -p victory-gpu --lib -- mipfoot texback resource::tests`: 37 passed, 0 failed (via tools\lock, 18:11). The cases that must fail: old numbering with base 2 (`a_host_copy_past_level_0_is_caught_unless_mapped`, `mip_0_of_a_based_copy_names_its_differing_fields`), logical BC sizes 2x2/1x1/3x5/6x1 (`small_bc_footprints_round_to_whole_blocks`). No full check.py (merge train does it).

## Contracts
LD-A23 (read-back lands the console layout, only the subresources written): the base mapping keeps it where the old path breaks it. TX-A1 (layout): tiler unchanged. Rounding a host copy footprint is host-only; the title sees the same bytes: SILENT, no title-visible change.

## On-screen symptom (shot-far1.png, run 171710, magenta + green rectangle on a distant field, upper right): UNKNOWN, more likely DOES NOT FIT
- No footprint/tiling/detiling warning in runs 171710 or 173655, although WARNs do print (294 / 163 WARN lines). So no logged texback/upload failure in those runs. The texback info lines are filtered out by `VICTORY_LOG=warn,...`, so whether texback ran at all is not observed.
- A refused BC title copy (verdict 2) would leave a level unwritten, not paint magenta. Our code has no magenta placeholder. ambient.rs documents the same colour pair ("magenta and green on distant foliage", probe memory garbage), and group A's stale-texture warning ("changed after its upload") is the most frequent WARN in run 171710. Both fit better, but that is a lead, not a finding.

## The arm to run and the lines that answer it
One launch, Series X + host RT (current default), `VICTORY_MIP_FOOTPRINT=1`, together with anything else in the train batch. Add `victory_gpu::texback=info,victory_gpu::mipfoot=info` to VICTORY_LOG so the positive controls show:
- `mip footprints: ... (VICTORY_MIP_FOOTPRINT=1)`: switch read.
- `texture readback landed`: texback ran (control; zero lines = not exercised, not "fine").
- `a texture readback of a host copy that starts past the title's level 0`: verdict 3 reached (any count > 0).
- `a texture readback was not prepared ... differing=`: a mismatch refused (expect 0 once mapped).
- `a title copy names a block-compressed footprint in part blocks`: verdict 2 reached; with the switch on, it was rounded.
These five lines also print with the switch off (except the first), so any run with the new exe and that log filter answers reachability. Stop once a minute of driving has passed with the lines counted. No eye judgement needed.

## Not verified
Reachability of verdicts 2 and 3 (no run yet). Whether the D3D12 runtime without the debug layer drops or passes a part-block BC copy. `copyable_footprints` rounding an unaligned title BaseOffset up for the first subresource (PC behaviour for an unaligned base not checked; not changed). The source box of a title read-back is passed as given (D3D12 also wants block-aligned boxes for BC); not changed, but the part-block observer does not cover boxes.
