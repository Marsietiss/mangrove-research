# TEX-GEN-1: texture generations, so the hash turn stops re-reading textures nothing wrote

Worktree `build-count-batch`, branch `max/count-batch`, on top of COPY-TIME (3391a11b1). No game run, no push, no merge. Every cargo went through `tools\lock.cmd` (owner TEX-GEN), one at a time, after checking that no game ran and no GAME-LOCK / BUILD-HOLD existed.

## Commit

| SHA | subject |
|---|---|
| `3a910d25e` | refresh: the writer census pin lists the texture generation tests' calls of the told writers |
| `3b69c2261` | texture: a texture generation bumped by every writer of title memory we know of (our writes, file and streaming completions, shader writes put back, remaps and reuse) beside the journal's marks; the live switch texture_gen passes a guarded texture's hash turn over when its generation did not change and it is not exposed (1), or hashes as before and counts every change the generation missed (check); off by default |

Gate on the commit, quoted:

```
- 14:31 CHECK build-count-batch 3a910d25e vs base 92670e84d: hostpoolcount 37/0; injector_admission 8/0; unified_back 6/0; keep_left 0/0 (NO TESTS RAN); shadow 156/0; inplace 15/0; menu 150/1 (1 known); replan 23/0; lock 176/0; ladder 13/0; smoke 336/0; firstread 0/0 (NO TESTS RAN); foxcopyup 4/0; cpuonly_count 0/0 (NO TESTS RAN); heap_probe 0/0 (NO TESTS RAN); blockcount 63/0; readcensus 14/0; memclass 7/0; lowroom 0/0 (NO TESTS RAN); refreshclass 68/0; NO NEW FAILURES; log check-logs\20261203-142649-build-count-batch.log
```

The first gate on 3b69c2261 (14:26) had 1 NEW failure: `holdpages::tests::contract_count_s4_writer_census`, a source pin that lists every call of the told writers. The TEX-GEN tests call five of them. They are now listed (3a910d25e), and the gate above is on that head. The menu failure is the known base failure (its list does not contain `VICTORY_TEXTURE_GEN`). `tools/check-groups.json`: the `refreshclass` group also selects on texgen.rs, texgen/tests.rs and perf.rs.

Release exe (tree clean, built 14:32 through the lock, `cargo build --release -p victory`):
`W\texgen-exe\victory.exe` (a copy of build-count-batch\target\release\victory.exe at 3a910d25e, kept aside), 15,502,336 B, SHA256 `FE0F8D3061CF32F5BB6FAFDBAEE73961A261825F65E478AA45D5A4C69574F739`. Make a fresh byte copy for the run.

## The switch

How switches are declared (checked first): launch-only variables use `victory_core::launch_var!` beside their read; live switches are `perf::Live` statics, which `build.rs` indexes into `switches::PORT`/`LAUNCH` and the menu (`switches/tests.rs` checks every `VICTORY_*` read is declared and every `Live::new(` is in `perf::ALL`). TEX-GEN is a **live switch**, so it can be flipped from the menu or the port mid-run:

- name `texture_gen`, variable `VICTORY_TEXTURE_GEN`, values `0` (default), `check`, `1` (perf.rs, beside `PREP_SPLIT_CHOICES`).
- `0`: as before. Each hook site does one atomic load of the switch and nothing else: no lock, no allocation, no clock, no kernel call.
- `check`: everything is read and hashed as before. Each hash turn is judged as `1` would judge it, and a hash that changed while the generation did not is counted (a missed writer). **MAX runs this first.**
- `1`: on the hash turn, a guarded texture is passed over (not read, not hashed, not detiled) when the journal saw no write, its generation did not change since its last read, it is not exposed, and it was hashed before.

The menu test group passes with only the known base failure (`every_victory_variable_read_is_declared`, whose list does not contain `VICTORY_TEXTURE_GEN`).

## What it does (crates/victory-gpu/src/texgen.rs, texture.rs)

The hash turn was: texture.rs `refresh_timed` (~:1488, `HASH_EVERY = 8`), for a guarded texture the journal said was unwritten, still reads and hashes it whole every eighth frame, and at every check while it is hot (`HOT_FRAMES`). In MAX's run that was 21.0 MB a frame, 1.22 ms summed, **0.00 changed over 88 frames**.

The generation is a page map (4 KiB pages → number of the latest bump over them, `texgen::BUMPED`) plus a global counter. A texture keeps `gen_seen` (texture.rs `Last`, ~:125): the counter at its last guarded asking. At the turn (texture.rs ~:1506-1518) the texture is looked at only when the journal says unwritten:

- `changed = texgen::since(start, size, gen_seen)`: was any page of it bumped after that number.
- `exposed = texgen::exposed(start, size)`: see below.
- `texgen::decide(...)`: Skip only with `1`, on a turn, unwritten, unchanged, not exposed, hashed before.
- `texgen::judged(...)`: counts the turn. With `check`, the next hash on this thread (`count_hashed`, ~:1705, which every hash path goes through) tells `texgen::hashed(changed)`.

A texture the journal saw written is read as before; the generation only replaces the safety-net hash, not the journal.

## Who bumps (every writer we know of)

| writer | site | kind in the log |
|---|---|---|
| our writes into title memory | watch.rs `writing` (~:551), `wrote` (~:1937), `owner_wrote` (~:6931); host.rs `copy_mapped` with a title destination (~:16226) | `our writes` |
| our uploads / copy-back | the same `writing`/`copy_mapped` path | `our writes` |
| GPU writes routed back beside the guard | watch.rs `landed_beside` (~:4509), every span | `shader writes put back` |
| file reads by the kernel | watch.rs `kernel_writing` at the start (~:6985) and again when it is done (`KernelWrite::drop`, ~:7026) | `file and streaming` |
| streaming / other completions the guards cannot see | watch.rs `title_memory_written` (~:7087) | `file and streaming` |
| alias remaps (new views of a page) | watch.rs `views_mapped` generation site (~:7141) | `remaps and reuse` |
| allocation, re-creation, free/reuse, unmapping, remapping, splitting | watch.rs `title_memory_allocated` (~:3154), the free/reuse site (~:7677), `title_memory_unmapping`, `title_memory_remapped`, `title_memory_splitting` (~:7171, :7610, :7627) | `remaps and reuse` |
| title CPU writes | NOT a bump: the guard faults and the journal marks the block; such a texture is "written" and read as before | n/a |

## Writers that cannot bump: these textures keep the hash turn, or only `check` can see them

- **Exposed textures keep the turn** (`texgen::exposed`): a texture with any 64 KiB block not read-only by our hand right now (`watch::guarded_all` false: resting after a fault, left alone while the kernel writes, being armed, never guarded) or with a page shown in more than `watch::MANY_VIEWS` views (those views are guarded one at a time). Counted as `kept for exposed textures`.
- **Writes through a view we were never told of.** A store through an unknown mapping of the same physical page does not fault our guarded view and bumps nothing. No local test can rule this out: `check` counts it as a missed writer.
- **Writers of ours that do not call the watch** (a copy into title memory that bypasses `writing`/`copy_mapped`/`wrote`), and kernel writes not wrapped in `kernel_writing`. Same: only `check` can catch them.
- GPU writes that are never put back into title memory do not change title memory, so there is nothing to miss. Those put back go through `landed_beside` or `writing` and bump.

## Log (target `victory_gpu::host`, info, once a second beside the census line)

```
texture generations (texture_gen=check): per frame X hash turns judged, Y kept for exposed textures, Z with the generation unchanged; missed writers: none among N turns with the generation unchanged; passed over 0.0 (0.00 MB); bumps per frame: our writes A, file and streaming B, shader writes put back C, remaps and reuse D
```

The `missed writers:` text is one of:
- `missed writers: NOT REACHED (no turn with the generation unchanged, of N judged)`
- `missed writers: none among N turns with the generation unchanged`
- `missed writers: K hashes changed while the generation did not (M MB), of N turns with the generation unchanged`
- with `1`: `missed writers: NOT REACHED (only `check` hashes what `1` passes over)`

Nothing is printed with the switch at 0 (and nothing counted).

## Tile-level partial detile (not built: design with file:line)

Today a changed texture is detiled whole: texture.rs `detile_now` (~:1824) loops over every subresource (`footprints`/`rows`, ~:1850-1875) and calls `layout.detile(tiled, mip, slice, linear, pitch, ..)` (~:1868), then the upload copies every subresource (~:1042-1052). The module doc says it (texture.rs:12, "a change detiles the whole texture, not the pages written").

Design:
1. **Which pages.** On the read path (texture.rs ~:1463/1566/1639/1662/1692/1755/1797, the `self.detile(..)` callers), keep the journal's answer `written` from `watch::writes(start, start + size, true)` (~:1486). It already gives the written blocks with their asking. With page parts on it can give 4 KiB parts (the same parts `shadow::by_parts` uses). Turn them into a set of byte ranges of the tiled memory.
2. **Which subresources.** Give the layout a per-subresource tiled byte range (the inverse of what `layout.detile` walks for `(mip, slice)`). Intersect it with the written ranges and detile only the subresources that overlap. Keep a bitmask of subresources detiled since the last upload, beside `detiled` (~:89, today levels-on-demand only), so the upload copies only those (the `SubresourceIndex` loop at ~:1042).
3. **Which tiles.** Inside a subresource, map each written 4 KiB / 64 KiB tile back to its texel rectangle (tile mode, `layout`). Detile only those rectangles into `linear`, and upload the subresource with a box (`CopyTextureRegion` `pSrcBox`) covering their union.
4. **Safety.** Partial detile is only correct when the rest of the staging buffer still holds the last detile of unchanged memory. So fall back to whole (as today) on a first read, a re-creation / generation bump of kind `remaps and reuse`, a hash turn under `check`, a levels-on-demand judgement change (~:1833-1838), or any written range that does not map cleanly.
5. **Switch.** A second value of `texture_gen` or its own live switch, off by default. `check` compares a partial detile against a whole detile into a scratch buffer and counts differences.

Expected effect: the hash-turn read goes with TEX-GEN `1`. Partial detile reduces the cost of textures that really change (the frame line's texture MB); the hash turn's 21 MB has no detile cost when unchanged.

## Must-fail (each single-change plant failed the named test; tree restored after each and checked clean)

| plant | failed |
|---|---|
| G1 passed over with the generation moved | `texgen::tests::refreshclass_texgen_the_decision` |
| G2 exposure not looked at | `..the_decision` |
| G3 `check` passes over too | `..the_decision` |
| G4 a miss counted for a moved generation | `..check_counts_missed_writers` |
| G5 a bump kept with the switch off | `..a_bump_and_what_saw_it` |
| G6 a bump seen outside its range | `..a_bump_and_what_saw_it` |
| G7 `writing` does not bump | `..every_writer_bumps` |
| G8 streaming does not bump | `..every_writer_bumps` |
| G9 shader writes put back do not bump | `..every_writer_bumps` |
| G10 a remap does not bump | `..every_writer_bumps` |
| G11 the kernel's file read does not bump at its start | `..every_writer_bumps` (first run: survived, because the bump when the write is done covered it; the test now also checks the bump while the write is in progress) |
| G12 the texture site does not judge | `..the_texture_site_is_wired` |

Tests (all in the refreshclass group, `texgen/tests.rs`):
- `a_bump_and_what_saw_it`: page ranges, cutting, and nothing kept off.
- `the_decision`: every condition.
- `check_counts_missed_writers`: the line's NOT REACHED / none-among-N / K-missed texts, and the bytes.
- `every_writer_bumps`: through the real entry points on real memory.
- `exposure`: a private allocation is exposed; a section view guarded whole by a real asking is not.
- `the_texture_site_is_wired`: a source pin, because there is no device texture in tests.

Not driven: `refresh_timed` itself (needs a device texture).

## What the run will and will not tell

- **`check` will tell:** per frame, how many hash turns would be passed over (`with the generation unchanged`), how many are kept for exposure, and whether any changed hash went unbumped (`missed writers`). If missed writers is **none among N** over a long run in the heavy spot, `1` is safe for that content. Any K > 0 means a writer is missing: do not use `1`.
- **`1` will tell:** turns passed over and their MB, and a matched-draws ms/frame A/B against `0`.
- **Will not tell:** writes through views we were never told of, if the content does not change in the run window (`check` only sees changes that happen). Nor does `1` save anything for textures the journal sees written: those are read as before. The cost of the bumps on very busy writers is not timed. It is one leaf lock per bump, and only with the switch on.
