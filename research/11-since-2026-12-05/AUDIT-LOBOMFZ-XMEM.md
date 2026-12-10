# AUDIT-LOBOMFZ-XMEM: what the donor fork changed, and what we can port

PRIVATE (research). Read-only audit, no build, no run, no push, no posting. Written 2026-12-06 07:29 by a routine-investigation agent (Haiku).

Scope: donor clone `W\ref\lobomfz-xmem`, branch `main` at `f7f0360` (2026-12-01). Ours: `W\build-playable` (`play/stack-merged`, HEAD `cfa65c215`, dirty tree owned by others; not touched).

## 0. Fork point and what the clone can and cannot say

- The clone's `main` has 80 commits. Every one of them is an ancestor of `origin/main` (remote `lobomfz/VIctory-xmem`, 564 commits, HEAD `8c4e663`, 2026-12-05). So git does not separate "fork-only" commits from upstream here: `git rev-list origin/main ^main` is 484 commits, `main ^origin/main` is 0.
- The root commit `3d99785 initial commit` (291 files, 215k lines, no parent) is the snapshot the fork starts from. Its upstream identity (README names `Marvisak/VIctory`) is not recoverable from this clone.
- Therefore the table below covers the 80 commits up to `f7f0360`. The 484 later commits on `origin/main` are NOT audited. The xmem code may have moved there.
- Licence: `LICENSE` is the GPL-3.0 text; README line 137 says "GPL-3.0-or-later". Individual contributors' grants are not documented in the repo. Per the unlicensed-upstream rule: port as code with credit, behind a switch, confirmed by our own A/B.

## 1. Every commit on the donor `main` (80), one line each

Grouped by theme. Subjects are the donor's; the line is my reading.

Base and early fork (Nov 27-28):
- `3d99785` initial commit: the 291-file snapshot the fork starts from.
- `4280e6f` name: a one-line rename.
- `47551da` faces fix: removes 68 lines of a face-handling workaround.
- `ca97da2` fps: GPU texture copies, prepared pipelines, texture streaming, mirror arena, keep-awake off (53 files).
- `9f573f8` fps: resident sweep, readback recycling, image fence, view shapes, mimalloc heap, shared read pool (18 files).
- `5a60834` ambient: filter garbage probe colours (VICTORY_AMBIENT_FILTER), ported from another project.

Mining and crash fixes (Nov 29):
- `2773fdf` some offline mining (230 files, mostly moves and deletes; not read).
- `0989c16` crash fix; `88c9c29` mimalloc fix; `109cdb5` detailed commit message (49 files, a large feature dump; not read in full).
- `fe13f18` port PRs for early depth (lucia), DRED once, fullscreen.
- `cd811c1` rt fix: shaders reach title memory below 4 GiB, whole committed spans in place from the start, capped WC pool to VRAM, loop-probe diagnostic (11 files).
- `7bfa6cd` panel: full HUD text, hardware line, F3 move/resize (HUD, not xmem).
- `6c1d053` warm: refused pipelines do not count as missing.
- `d9b983d` descriptor: remake a stand-in view instead of copying it from the shader-visible heap (VICTORY_STAND_IN_REMAKE).
- `0a4aadf` hle: skip Bink movies on request (VICTORY_SKIP_BINK, off by default).
- `245c4a7` shader: clamp record constant loads per dword.

Merges and hardware RT (Nov 29-30):
- `90338ca` hw rt (30 files; ray-tracing path, not read).
- `b0bc827`, `65a32a8`, `baf0468`, `b69806a`, `d2e59ca`, `4cce312`, `577b21b`, `a185b1e`, `37bb30f`: merges and small fixes (refused-pipeline tracking, bounds per dword, RDNA2 probe in its own process, DSP phone callers, Bink skip merge, HUD fit merge, phys-split merge).
- `4442ec5` residency: pages the card was shown and the CPU never touched are candidates to move up too.
- `9582439` residency: check those candidates only on wave ticks, in one view pass.
- `ca07890` View heap: take a 1,000,000-view heap where 2^21 does not fit (PORTABLE_VIEWS).
- `16b8452` env.sh: compare full object ids. `48e7767` Input: read PlayStation and generic HID pads (not xmem).

Dec 1 (the bulk of the fork's own xmem work):
- `de3193a` VICTORY_FSR_HOST: PC FSR 4 serves the title's upscaling (off by default). `953e0bb` 4K interface plane at 1080p by default. `02a3892` vkd3d: copy from descriptor sources without a cached tag. `06c5657` fsr output size. `80c6853` FSR output path patches the interface plane. `03fc4cc`, `0dcdd3e` setup scripts for Arch/Fedora/CachyOS.
- `d08da1a` radv: page-pool pages count in the driver's own memory tally. `518bc1b` um: the page mover no longer holds the title back while pages move (waves, VICTORY_PAGE_PASS_MS, VICTORY_PAGE_MOVE_MB). `ce61ce3` pool: tightest free range, resting pieces are not room; VICTORY_VRAM_BUDGET_MB overrides the reported budget.
- `8aec563` bvh: canonical 64-bit VA and lazy mapping for hardware BVH64. `51ada78` gpu: memory_ready and UAV barrier before BVH64 reads. `00fbdd8` mesa: image heap and bindless image lowering.
- `39a15b3` indirect mesh records run as (n,1,1) (VICTORY_MESH_ONE_DIM=0 keeps the old way). `1ccb580` ambient RT stays opt-in. `b3cc597` copy out-of-reach descriptor tables into an aside ring. `e949bdb`, `3f7cddd` 4K interface plane at 2560x1440 (VICTORY_UI_PLANE).
- `b73c5c5` BC7 dictionary reads 32 indices (VICTORY_BC7_DICTIONARY). `b76f277` AMD frame generation on host-upscaled frames (VICTORY_FIDELITYFX_FRAMEGEN).
- `dbd059f` texture: keep what a GPU copy wrote from uploads asked for before it (note_gpu_written). `914276d` a copy into a title texture also goes into placed views over it (VICTORY_PLACED_COPIED, off by default). `e6ac069` texture pool: VICTORY_POOL_MOVE moves textures in use out of blocks being emptied.
- `f68c5c9` residency: our reads of title memory on the card take its pages down; pages only shown go up on request (read_through). `82d0777` safecopy: read the card's memory by rep movsb or streaming loads, whichever calibrates faster. `e790442` pull: title memory on the card read back by a copy the card makes (pull.rs). `5cb6949` run.sh warns when the RAM cap is under 12 GiB.
- `2039e43` integrates AMD paging, BVH, texture and presentation changes (16 files). `d8fd34b` pipeline cache writes no longer wait on disk. `1704446` native pipeline variants per draw. `fd19a20` opt-in reuse of dominated raw SRV loads. `eb51227` compare recorded Victory presents with Xbox references (diagnostic).
- `046802d` pipeline: a stale frame number does not reset the wait budget. `3be78bb` loader: relocation targets past RVA space are skipped.
- `02a3892`-era and later: `48e7767` input pads; `0c918f1` warm leaves out only crashed/hung pipelines; `c82fb4a`..`f7f0360` merges of PRs #48-#101 (goldfishdev), including `b314f77` VICTORY_WARM=0 (opens the game without warming).

## 2. The memory changes, with their code, our equivalent, contract, evidence

Their file:line are in their tree at `f7f0360` (new-side line numbers from the hunk headers). "Ours" was searched by identifier in `W\build-playable\crates\victory-gpu\src` (switch names and fn names); not compared line by line.

| # | Commit | Their file:line | What it does | Ours | Contract | Evidence class |
|---|---|---|---|---|---|---|
| A | `e790442` | `crates/victory-gpu/src/pull.rs:1-20` (new), `host.rs:~6802` (`read` calls `pull::read` first) | Reads title memory on the card by a GPU copy from the mirror into a read-back buffer, then the CPU reads the buffer | NOT present (no `pull.rs`, no `pull::read`) | MEM-A26 (CPU reads of WC memory work: the read stays legal; the copy path keeps it). Speed SILENT. MEM-A16 (same pages at several addresses show the same bytes) is what makes the mirror a valid source. | Their measurement (87-103 MB/s BAR read vs 14-22 GB/s PC memory, RX 7900 XTX + i7-13700K, one machine); their claim for frame times (100-370 ms frames). Ours: none. |
| B | `82d0777` | `safecopy.rs:216-277` (`STREAMING` flag and `calibrate`, read path `read_wc` at `:213`) | Picks `rep movsb` or streaming loads for card reads by a timed calibration | NOT present (no `STREAMING`, no `calibrate` in our `safecopy.rs`) | MEM-A26 (reads legal); speed SILENT | Their measurement (one-thread 87 vs 59 MB/s; seven-thread 97 vs 24-28 MB/s, opposite winners). Small code. |
| C | `f68c5c9` | `um/residency.rs:19-23` (`DOWN_MOST`), `:334-350` (`read_through`), `host.rs:6806-6808` (call site) | Our reads of title pages on the card take those pages down to PC memory; they stay down for a while (`strike`) | NOT present (no `read_through`). Our residency is `residency.rs` but without this path. | MEM-A23 (pool pages of a page-mapping copy must stay mapped while in use): going down means unmapping under a live copy, so this is a risk to check. MEM-A14 (remap replaces old mapping) for the moves. Speed SILENT. | Their claim (13.4 GB read in 8 min, frames of 50-140 MB taking 1-3 s); their measurement is one run. Their own pull.rs comment says the pages went up again 45,761 times, so the mechanism thrashes. |
| D | `dbd059f` | `host.rs:2166-2170` (`copied_into` in `Deferred`), `host.rs:5795-5818` (`note_gpu_written`) | A GPU copy into a title texture tells its host copy, so later uploads do not overwrite the GPU's bytes with stale ones | NOT present (no `note_gpu_written`, no `keep_gpu_written`) | Touches LD (when a GPU write is visible; MEM-A28 points there, LD-A2/A3/A8/A9). Not checked deeper. | Their claim (commit text); no number in the commit. Correctness-level: it changes which bytes win. |
| E | `914276d` | `list.rs:997-998`, `list.rs:1225-1227` (calls), `list.rs:1235-1266` (`twin_copies`) | Copies into placed views' textures too (off by default, `VICTORY_PLACED_COPIED`) | Not found by switch name. We have placed/twin machinery (`heap_twin.rs`, `host/place.rs`), so the equivalent is UNVERIFIED. | MEM-A16 is the physical fact (same pages, same bytes) that makes a twin copy necessary when the host keeps separate copies. This is a host-side workaround, not a console rule. | Their claim (off by default; no numbers in the commit). |
| F | `e6ac069` | `descriptor/host.rs:281-288` (`MOVED`), `resource.rs:2243-2335` (move-out, `VICTORY_POOL_MOVE`) | Moves textures in use out of texture blocks being emptied | NOT present by switch name. Our `pool.rs` exists. | MEM-A23 again (a moved texture's old pages must not go while a copy uses them). | Their claim, off by default. |
| G | `cd811c1` | `memory.rs:161-190` (`WHOLE`, `whole()`), `draw.rs:4102-4104` (loop probe, diagnostics feature only) | Title memory committed whole is placed in-place from the first shader on; first-touch faults on it are "lost" accesses | Our equivalent is the in-place landing in `inplace.rs` (the names differ; not compared line by line). `whole()` by name: NOT present in our `memory`. | MEM-A1 (commit with graphics flag is in the GPU page tables at once: this is the fact the in-place path relies on), MEM-A7 (32-bit flag = low 4 GB). | Their claim (commit text: "a page first reached through its fault is a lost access"); no number. |
| H | `ca07890` | `descriptor/host.rs:1575-1582` (`PORTABLE_VIEWS`), `:1605-1622` (fallback) | Falls back to a 1,000,000-view heap if 2^21 does not fit | PRESENT (`descriptor/host.rs:2005`, fallback at `:2089`, `:2128`) | Not a MEM rule (descriptor heap size is outside MEM); SILENT. | Their claim (Navi 14, 256 MiB BAR). We already have it. |
| I | `4442ec5`, `9582439` | `um/lazy.rs:277-282`, `um/residency.rs:466-500`, `:587-592`, `:656-666` | Pages the card was shown and the CPU never touched are moved up too (`UP_SEEN`) | NOT present (no `seen_untouched`; our residency has no equivalent by that name) | SILENT (paging policy). MEM-A7 for the address range only. | Their claim (commit text); no number. |
| J | `518bc1b` | `um/residency.rs:17-47` (`WAVE`, `MOST`, `wave()`, `most()`) | Page-move wave interval and size via env (VICTORY_PAGE_PASS_MS, VICTORY_PAGE_MOVE_MB) | NOT present by name | SILENT | Their comment: 512 pages = 32 MiB a pass, "minutes to follow a scene cut" at 128 pages. Their reasoning; no table. |
| K | `ce61ce3` | `host.rs:7861-7880` (`vram_budget`, `VICTORY_VRAM_BUDGET_MB`), `host.rs:7920` (use), `pool.rs:141+` (tightest free range) | Overrides the VRAM budget the title's choices count on; tightest-fit free range | NOT present by switch name | SILENT (budget policy). | Their claim (comment explains the kernel moving buffers to PC memory above the budget). |
| L | `ca97da2` / `9f573f8` | `descriptor.rs:1257-1280` (`VICTORY_VIEW_SHAPES`, canonical view shapes); `copystat.rs` port heap; mimalloc | View shape canonicalisation (switch), port allocator | Not checked | DS/CP; not MEM. | Not measured by them in the commit text. |

Contract ids checked in `W\docs\contracts\MEM.md` (axioms table, lines 38-71): MEM-A1, A7, A8, A14, A16, A22, A23, A26, A28 (moved to LD), A29-A30 (GPU read-only writes; relevant if the donor's copies ever write RO memory, not checked). Sections 3-7 (must/may, code map, conformance tests, open questions) were not read.

Notes on the mechanisms:
- MEM-A22 (page-mapping copy changes GPU page tables only; the CPU sees whatever it saw before) is the console fact behind the card-to-readback copies. The donor's pull.rs does a normal GPU copy, not a page-mapping copy, so MEM-A22 does not directly apply to it; it is a general-copy path. Do not conflate the two when porting.
- MEM-A23 is the one contract rule that bites the donor's page-down and pool-move changes (C, F): an unmap under a live copy is the case the contract warns about. Any port of C or F needs a test that fails when a copy reads an unmapped page.

## 3. Ranked ports (at most five)

Ranked by expected gain for our perf work against risk. Each stays behind a switch, off by default, and gets our own paired A/B (upstream-filter-confirm rule). Evidence for every gain is theirs; ours is unmeasured.

1. **A. Card read-back by a copy (pull.rs, `e790442`)**: cost M, risk medium (needs fence/barrier discipline; MEM-A26 keeps the read legal; the copy source must be a mirror of the same bytes, MEM-A16). Highest claimed gain (their 100-370 ms frames). First check: do our texture refreshes read card memory by BAR at all (grep our read path for the `safecopy::read_wc` callers via the code graph before deciding).
2. **B. Calibrated read path (`82d0777`)**: cost S, risk low (a timed choice, no new state). Their numbers say the winner flips with thread count, so a fixed choice is wrong on one side; calibrate per machine. Small win, cheap to test.
3. **C. Our reads take their pages down (`f68c5c9`)**: cost M, risk HIGH (MEM-A23, and their own note says the pages thrash: 45,761 up and 37,894 down in 15 min). Port only with a must-fail test (unmapped page under a live copy) and a cap on moves. Lower rank because it can thrash.
4. **D. Host copy told of GPU writes (`dbd059f`)**: cost M, risk medium-high (correctness, LD ordering). Not a speed port; it is a correctness fix for stale uploads. Worth checking whether our build shows stale texture bytes before porting; if not, park.
5. **K. VRAM budget override (`ce61ce3`, VICTORY_VRAM_BUDGET_MB)**: cost S, risk low, but it changes the memory policy under the title's choices (SILENT in the contract; needs the user's sign-off if default changes). Useful only as an experiment knob.

Not ranked: H (PORTABLE_VIEWS, already in ours), E, F, I, J (policy churn, switch-off in their tree, no numbers).

## 4. What I did not read

- The 484 upstream commits on `origin/main` after `f7f0360`: not audited. A new audit is needed if the xmem line moved there.
- Full diffs of most of the 80 commits. I read compact hunks for `cd811c1`, `ca97da2`, `9f573f8`, `f68c5c9`, `e790442`, `82d0777`, `4442ec5`, `9582439`, `ce61ce3`, `518bc1b`, `ca07890`, `dbd059f`, `914276d`, `e6ac069`. Not read: `2773fdf` (230 files), `109cdb5` (49 files), `0989c16`, `88c9c29`, `90338ca` (hw rt), `2039e43`, `d8fd34b`, `d08da1a` (radv page pool: a key driver-side commit, not read), `8aec563`, `51ada78`, `00fbdd8`, the FSR and frame-generation commits, the merge commit bodies, and the `victory-hle` side of all of them.
- Full `pull.rs` (only its header and imports), `safecopy.rs` calibrate body, `um/residency.rs` beyond the hunks, `um/lazy.rs`.
- Contract MEM sections 3-7 and the open questions. Other contract files (LD, CP, GX, WT) were not read for these changes beyond the MEM-A28 pointer.
- Graph results: the `graphify-code` queries returned large truncated neighbourhoods (budget 700-900 tokens each); I used them only to confirm the absence/presence of our symbols. I did not get our full callers/callees for `safecopy::read_wc` or `residency`. Grep was used once, scoped to `build-playable\crates\victory-gpu\src`, for identifiers.
- Our dirty tree in `build-playable` (other owners' edits) was read only by identifier.
- Licence of individual contributions in the donor's history: not checked beyond the repo-level LICENSE and README.

## 5. What a game run must look at

None from this audit: no run is recommended on this evidence alone. If port 1 or 2 is built, the run needs: BAR read time per frame (ms) before and after the switch, and the count of card-to-PC read-back copies per frame. If port 3 is built: the count of up/down page moves per minute and a frame of the same scene at matched draws.
