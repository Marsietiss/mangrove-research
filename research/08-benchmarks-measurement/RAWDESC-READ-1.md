# RAWDESC-READ-1: full audit of axknxla/nvidia-raw-descriptor-research (2026-12-01, read-only, documents only)

Package commit `1321eaa9b` (3 commits, all 2026-12-01 04:41-05:04Z). 57 of its 58 files read as data through gh GET (the GPL text was not fetched). Nothing was cloned, built or run.
Labels: MEASURED (by them) / MEASURED-US (our logs) / CODE (read by me) / PUBLIC (a vendor or Microsoft page) / INFERRED / UNVERIFIED / GUESS. Our line numbers are `build-wcnb` 4d97b1b0d, under `crates\victory-gpu\src`.

## 0. Short answer
**NOT FOR US as a speed lever and not as a patch. WATCH as knowledge.** Four facts decide it:
1. **It is not a speed change.** It answers a correctness question from #2248: unaligned raw twins left null on NVIDIA. The patch still calls `Create*View` and then reads, checks and rewrites 32 bytes. Per descriptor it adds work; it removes none (CODE, patch hunk at host.rs 4602-4857).
2. **On our card no shader reads what it edits.** Our view heap is capped at 1,000,000, so `raw_twins=false`: 38 of 38 logs under `rel045-dev2-check` (last one 2026-12-01 05:12Z) and 37 of 37 lines under `bvh-runs` (MEASURED-US). Then `raw_views()` is 0 and `raw_twin` in lower.rs:8394 returns the title's own slot. Their tests assert the same default (`raw_views() == 0`) and make a *test-only* twin region to have something to consume (`nvidia_test_enable_twins`).
3. **The bytes they measured are Turing's. NVIDIA publishes a different header for our chip.** See 1.3.
4. **The find worth having is next to it: upstream #3807 / PR #3833.** On `raw_twins=false` hosts the list views still make a raw twin per buffer view that nothing reads: 19,033 a frame in our own newest run (MEASURED-US). Skipping them is API-legal, small, and not ported here (grep of WORKBOARD, MAX-*, SCOUT-INTEL, scout-applied, archive: no hit for 3833 or 3807).

## Sources, and what each gave
- **Our notes** (grep): NULL-TWINS-1.md (11-29) already concluded that `move_raw` is a no-op on the 5080; WORKBOARD 980-981 PARKED the NVIDIA layout because no visible bug is tied to it. PERDRAW-DESCRIPTOR-DESIGN.md (in `archive\2026-11-30-root`, not in W) and MAX-PREPREWRITE-PLAN.md gave the costs. `PERDRAW` does **not** contain 14.4 us; that number is MAX-PREPREWRITE-PLAN lines 33, 97, 120.
- **Code graph** (src-ondemand): `move_raw` (callers buffer_srv 4843, buffer_uav 4968, test indirect.rs:2238), `make_twinned` (callers mirror 4212, make_listed_in 3630, make_at 3561). `path` from `tables` to `make_twinned` was useless (through a shared helper); I read draw.rs instead.
- **Kit graph**: only pointed at the page `d3d12x-differences-from-pc :: Descriptor heaps`; two broad queries returned mostly noise. `docs\contracts` CP-A13, CP-A2, GX-A30 carry the facts. There is no DV file or DV id in `docs\contracts` (the brief names DV; MAX-PREPREWRITE-B cites a DV-1 that is not defined there).
- **Notes graph**: a broad answer, pointed at nothing new.
- **Exa**: Microsoft's resource-binding spec and descriptor-heap page (do not dereference handles; a shader-visible heap must not be read), NVIDIA's descriptor advice (keep descriptors, avoid making or copying them in the frame), vkd3d-proton's author (Create*View about 50-100x a copy on native drivers; his profile, undated hardware), a 2025 talk on descriptor hardware. No vendor page gives a native byte format as a contract. No prior public Windows-D3D12 byte table for NVIDIA was found by two searches (absence is weak).
- **NVIDIA open-gpu-doc / open-gpu-kernel-modules** (gh GET): the decisive source, not cited by the package.

## 1. What the package really establishes
### 1.1 Scope
Only **raw buffer SRV** and **raw buffer UAV without counter**, 32-byte CPU-only `CBV_SRV_UAV` slots, moved by 4/8/12 bytes from a 16-aligned start. **Not** covered: typed or structured buffers, CBVs, textures, samplers, RTV/DSV, acceleration structures, descriptors built from nothing, descriptors written straight into a shader-visible heap. The brief's "raw writes into the heap" is **not** what it does: it edits a CPU-only slot the driver already filled and publishes with `CopyDescriptors*`.

### 1.2 Claims
| Claim | Mark | Why |
|---|---|---|
| Windows word table w0..w7 for aligned raw SRV/UAV | MEASURED | discovery 19 + holdouts 14, all internally consistent; I recomputed none on hardware |
| "Prediction passed for N=1..65,537" | **INFERRED as a range** | distinct N in the files: SRV 63,64,65,257,4097,65533,65535,65536,65537; UAV those + 32. N=1 is nowhere. The gate accepts 1..65537 from 10 points |
| "by={4,8,12}" under *prediction* | **INFERRED** | the API cannot make an unaligned raw view, so there is no fresh descriptor to compare with; holdouts use offsets 64/80/96/128 only. For unaligned edits only consumption counts |
| Windows SRV consumption | MEASURED | 4 cases (N,by) = (64,4),(4097,8),(65537,12),(64 high,8): first dword, last, first out of bounds = 0, GetDimensions |
| Windows UAV scalar store + atomics | MEASURED | same 4 cases, whole-backing compare, 0 mismatches |
| Address high words {0,2} consumed, {0,2,4} predicted | MEASURED, thin | one 64 KiB tile of one reserved 8 GiB resource for high=2 |
| `w2 = flags \| A[48:32]` width, `w7 = A[63:32]` | INFERRED | only bits 1..2 were ever non-zero; 17 bits against 32 bits is not told apart |
| Which field the hardware uses: w1/w2 or the w6/w7 mirror; w3:w4 or w5 | **UNVERIFIED** | always edited together, no one-field-at-a-time control |
| SRV `Load4` at unaligned effective address | MEASURED | one case, by 8 |
| `Store4` unaligned **fails** | MEASURED (negative) | wrote 4 dwords to the 16-aligned place below (20..23, not 21..24): silent corruption of neighbours, no error. Aligned `Store4` passes |
| `Store2`/`Store3`, `Load2`/`Load3`, `min16`, UAV typed | UNVERIFIED | not run. Our translator emits multi-component raw loads and stores (lower.rs:4040-4069) |
| Staged and list-view publication | MEASURED for SRV (3 + 4 cases + 2 reuse) ; UAV staged 1 case ; **UAV list: only booleans in the file** | list-uav.json holds no per-case values |
| Windows evidence covers "D3D12 descriptor heaps as our code uses them" | **PARTLY** | it drives our own `buffer_srv`, `put_twin`, `make_listed`, but with a fake twin region on a capped heap, one thread, one list, a fence after every dispatch |
| Proton layout, tagged handle, UAV metadata plane | MEASURED booleans only | log has `match=1`, no bytes and no addresses |
| "Shader-visible to CPU diagnostic crashed" | UNVERIFIED | no evidence file |
| Driver 621.24, Windows 11 Pro, Proton/Vulkan/kernel versions | UNVERIFIED from the files | no JSON carries a driver field. The only trace is the code gate `32.0.16.2124` |

### 1.3 What the bytes are, and why the 5080 differs (my own reading, PUBLIC)
NVIDIA publishes the Turing header (`open-gpu-doc classes/3d/clc597tex.h`, MIT, 2022-08-05), state "Texture Header State One-D Buffer". Decoding their constants with it: `w0 0x6014920f` = components R32, all data types unsigned int, X = red, Y/Z = zero, W = integer one; `w2` bits 89..92 = coherency hash "unaliased" (0xF: the `0x1e000000`); bits 85..87 = header version One-D buffer (0); `w3`/`w4.low16` = width-minus-one split 31..16 / 15..0; `w4` bits 151..154 = texture type One-D buffer (6: the `0x03000000`); the extra `0x80000000` and all of w5..w7 lie in fields NVIDIA marks **reserved**, so they are driver-private (length and an address mirror). That explains the table and shows which half is hardware and which half is driver. The package cites none of this, so "no reviewed source supplied the same mapping" (PRIOR_ART) is true only for the sources it reviewed: the hardware half was public four years earlier.
**RTX 5080 = GB203 = BLACKWELL_B (0xCE97)** (PUBLIC: open-gpu-kernel-modules class list). Its header file (`clce97tex.h`, 2025-07-15) contains **only** the V2 formats and no Turing One-D state (0 hits). V2 "One-D Raw Typed": w0/w1 = 64-bit address, w2 = 32-bit width-minus-one, w3 = swizzle/type/components/header version 5; w4..w7 reserved. It also has a separate structured-buffer header with a stride. So the published template **cannot be the hardware half on our card**.
Side note (INFERRED): on Blackwell words 0-1 would be the plain address, so our AMD check `word0|word1<<32 == start` may pass its first half and stop at `word2 == bytes` (width-1 is not bytes). It fails closed, as our logs show, but closer than "a wholly different format".

## 2. Does it matter for our cost?
### 2.1 The hot path (CODE)
| Where | Per what | What |
|---|---|---|
| draw.rs:4989 `tables`, 5091 `RecordHash` | per table per draw | hashes n 32-byte title slots |
| draw.rs:5206 `make_listed_in` -> host.rs:3630 `make_twinned` | per new view per recording | `Create*View` of the view **and** of a raw twin (host.rs:4806, 4828-4846; UAV 4940, 4952-4971) |
| host.rs:3642-3650 | per slot | copy of the view; the twin copy only `if made.twin && twins` |
| draw.rs 5200-5230 `readable` | per entry | resource tracking |
| ListCopies (host.rs ~7370) / `copy_to` / `copy_from` | batch | `CopyDescriptors*` |
| host.rs:3891 `constant_at` | per fresh CBV | CBV create; its raw twin only if `twin(index)` is Some (none here) |

### 2.2 Measured numbers
- Copies: 0.78-0.85 ms/frame listed + 0.44-0.49 made = ~1.3 of ~148 ms list-thread time (PERDRAW, 6.4-6.7k draws); 0.79 ms in MAX-PREPREWRITE. MEASURED-US.
- 14.40 us/draw `tables` (about 94 ms CPU/frame, summed over list threads, prep_split **level 2, counters on**): it contains RecordHash, lookup, `readable()`, allocation, view makes and copies. The split inside it has **never been measured** (MAX-PREPREWRITE-PLAN line 188 asks for it). So 14.4 us is not the price of descriptor writes.
- List threads are ~50 % idle and the submit thread does not wait for them (PERDRAW section 3): cutting this does not shorten our frame directly; weak CPUs may gain.
- Twins made: 18.6-21.8k/frame; unaligned 523-680, all null.

### 2.3 Ceiling of raw writes (GUESS, arithmetic shown)
Unit cost of one `Create*View` on our driver is **not measured here**. Nearest public pair: #3833's RTX 3070 Ti run removed 7,708 twins/frame, list time 112.8 -> 111.6 ms = 0.16 us each, **inside its run-to-run noise**. Take 0.16-0.5 us.
- Copies replaced by raw writes: ≤1.3 ms / 6.5k = **≤0.2 us/draw**, and a raw write is itself a 32-byte store, so most of it stays.
- View makes (about 17k main + 19k twins = 36k/frame): 36k x 0.16-0.5 = 6-18 ms thread time = **0.9-2.8 us/draw (6-19 % of 14.4)** if every make became free.
- Of that, the twin half (19k x 0.16-0.5 = 3-9.5 ms, **0.5-1.5 us/draw**) goes away by **not making them** (no private bytes). The rest mostly by `list_views_keep` (PERDRAW 4.1), also API-legal.
- What only raw writes could add after those two: GUESS ≤0.5 us/draw on list threads, ~0 ms of frame here.
- The package's own patch: **negative** (Create + guarded `read_into` + checks + 32-byte write, plus `nvidia_raw_srv_layout_v1()` uncached: `GetDesc1` and `CheckInterfaceSupport` for each of ~550 unaligned twins a frame).

## 3. Safety
| Case | What happens |
|---|---|
| RTX 5080 / 616.56, their patch | device id gate 0x1e84 + exact driver: never runs. Gate removed: template fails, falls back to null. Harmless and useless |
| RTX 5080, a layout of our own | driver-private half (reserved words) unknown; a driver may read lengths or mirrors there in compiled shader code (bindless 64-bit paths). A wrong length = reads past the view (wrong data) or a fault and device loss |
| Next driver | reserved words may change in any release; hardware half is stable per class. Exact-driver gating = the feature silently turns off for users after every driver update |
| Debug layer / GPU validation | the layer records descriptors from API calls; edits are invisible to it, so its range checks describe the old view (false reports or missed ones). INFERRED |
| PIX / RenderDoc | captures replay `Create*View` + copies: the edit is lost or handles are wrapped, so a capture shows a different picture from the run. INFERRED |
| AMD | our `move_raw` is measured on RX 9070 XT (#2248); on an RX 6800 the handles were host pointers and it never applied (#3807's reading of mandy 1bb188c) |
| Intel | other descriptor size and layout; template fails if the size check is first. UNVERIFIED |
| Proton | tagged handle: dereferencing it untranslated is a wrong address. Their separate path keys on `wine_get_version` + tag 18 |
| Tooling that rewrites handles (overlay, Streamline) | UNVERIFIED |

**Self-test** (device create; keyed by adapter LUID + driver version + descriptor size + heap kind; redo each start, off on any mismatch): make aligned views by API, derive the edit, dispatch, read back address/last/out-of-bounds/dimensions, SRV and UAV separately, 4/8/12, with must-fail controls. It can make a *known layout* refuse to run on a changed one. It **cannot** catch: fields correct for the tested N and address but not for others (high address bits, >64K elements, carry); different compiled access paths (Load vs Load4, atomics, Store2/3, wave sizes, ray tracing local roots, async compute); unaligned vector stores (they corrupt silently; the mover cannot see the shader); descriptor caching and versioning under churn; residency (a correct edit of a buffer that is evicted); texture tile modes and compression (nothing about textures is known here); a mid-run driver reset; debug and capture tools.

**Microsoft's own rule** (PUBLIC): handles must not be dereferenced and their heap data must not be examined or manipulated outside the API; result undefined. Our `move_raw` already does so on AMD. That is a standing exception, not a licence for more.

**Console contract, exact**: the title never sees host descriptors; its own records are our 12-byte tags in its heap. Kept: CP-A13 (it writes slots with plain stores and may read them; we must re-read a slot without a stamp: a raw writer may not skip that). SILENT: when a record is read (CP-A2) and what descriptor contents carry from list to list (GX-A30: only the PC rules apply). No rule speaks of the *host* format; on the host side the rule broken is Microsoft's, not the kit's. Title-visible danger is indirect: a wrong host view shows wrong bytes, and an unaligned vector store damages bytes the title or a later shader reads, which breaks the plain meaning of a view (no rule id in the five contracts states view bounds; the contract gap is worth a line). Today's null UAV drops the store instead: wrong, but contained.

## 4. Licence
- Our tree: workspace `license = "GPL-3.0-or-later"` (Cargo.toml:11), README says GPL-3.0, our house rule says GPL-3.0 only. Upstream Marvisak's Cargo.toml: GPL-3.0-or-later. **The three disagree in words; they are compatible in effect.** "GPL-3.0-only" for our own additions is allowed by or-later upstream, but CLAUDE/AGENTS and Cargo.toml should say the same thing.
- Their patch and probes: GPL-3.0-or-later, usable inside a GPL-3.0(-or-later) tree. The base commit `0c4b658024b7` **is ours**: Marsietiss/Mangrove, public, tag `v0.4.0-dev.1` and branch `dev/0.4.0-dev.1`, 2026-11-30, 66 files (+16,074/-646). It is in our local history.
- GitHub shows licence "Other/NOASSERTION" (a mixed map in LICENSE.md). Prose: no grant, all rights reserved. Evidence JSON: "factual data, subject to rights in the generating code".
- **May use**: facts (field positions, the `Store4` negative), ideas, and, with attribution (axknxla, NOTICE dates) and GPL-3.0, code. **Must not**: copy report prose, tables as written, or comments; present their findings as ours; ship the patch by merge. For our probe: own derivation from NVIDIA's MIT headers + our own dump; credit axknxla for the question and the negative; RB-404 for `move_raw`.
- vkd3d-proton is cited, not copied (checked: no such source in the patch; the Proton layout is described in their own words and code).

## 5. Minimal experiment of ours (no game, not their code)
E0 comes first: it decides whether anything here can pay.
- **E0, cost microbench (API-legal)**: 100k raw `CreateShaderResourceView` into a CPU-only heap, 100k `CopyDescriptorsSimple`, 100k `memcpy` of 32 bytes into our own array; ns each, warm, 1 and 8 threads, 5 repeats. Must-fail control: a deliberately doubled loop must report 2x. ~120 lines, 1 h, 5 s of run. Proves our real unit costs on 616.56; not the game's contention.
- **E1, one raw SRV on the 5080**: own crate or `#[ignore]` test, one file ~300 lines, 2-3 h (Sonnet), run <10 s, only when no measured run is up.
  1. Dump: API raw SRVs over address steps 16, 32, 256, 64 KiB, >4 GiB and N = 1, 2, 63..65, 4096, 65535..65537, 2^20; print 8 words; diff against the V2 One-D Raw Typed fields (hypothesis written down **before** the dump).
  2. Predict 8 unseen (address, N) pairs, then compare with fresh API descriptors.
  3. Edit address +4/8/12 and width, publish by copy, dispatch, read: first, last, first out of bounds, dimensions, then `Load2/3/4`.
  4. **Must fail**: (a) wrong-length word (+1 dword: the out-of-bounds read must stop returning 0; -1: last must become 0); (b) the unedited descriptor with the same shader must give the *old* first dword; (c) edit only the reserved words: if results change, they are live; (d) edit only the hardware words; (e) WARP: the template must be refused; (f) one byte of w3 flipped must be refused by the guard before any dispatch.
  5. Output: JSON with adapter, driver, build, every word, every observed value (no booleans alone).
- Pass = all of 2 and 3 exact, all of (a)-(f) fail as stated, on 3 process starts. It **proves**: Blackwell raw-SRV layout on this card and driver for those cases. It does **not** prove: UAVs, structured/typed views, other drivers, concurrency, any game effect (nothing reads twins at `raw_twins=false`). Rather than E1, do E0 and the twin skip.

## 6. Verdict
**NOT FOR US** (speed: no; picture: no reader on our card). **WATCH** the layout knowledge. **TEST-FIRST, separately and first: own skip of list-view twins when `raw_views()==0`** (idea: #3807 Robotniq, #3833 andrewpozdnakov7-jpg; re-implement behind a switch with a must-fail count test; the list-view cache is keyed by record and not by heap, so use the global `raw_views()`). It costs no undefined behaviour, and upstream saw no measurable frame change, so expect a list-thread saving only.
**Strongest argument against this verdict (for a test)**: on 12-24 GB NVIDIA hosts with a future larger heap cap (`raw_twins=true`) ~550-680 unaligned views a frame would be null for real, the tree-fading class; a layout-aware mover would then be a correctness fix. And if E0 showed `Create*View` at >1 us here, twin skip + raw edit could be worth up to about 3 us a draw on weak CPUs. **Strongest argument against using it at all**: private bytes of an undocumented, driver-owned struct, on one Turing card, to fill slots our shaders do not read.

## 7. Claim-by-claim audit
**REPORT.md / SPEC_WINDOWS.md numbers without a file behind them**: OS build, GPU marketing name, driver 621.24 / 620.73.04, Vulkan 1.4.357, GE-Proton11-16 version details beyond the api string, vkd3d-proton commit, "descriptor_heap 32/32 mode"; N=1; every N between the sampled ones; Proton high words `{0,0xdb,0xdd}` (the log has no addresses; the only Proton address in the files is 0x0D2D_0000, high word 0); Proton "consumption through N'=1,048,576" as a number (only `a_1048577_by4 pass=1`); UAV "through N'=65,534" (case name only); "native list UAV four chronology" as a sequence (only totals 4/4, 4, 2); the crash of the optional diagnostic; the frozen-before-measuring claim (a seed string, no time stamp or commit).
**Traces fine**: Windows N and address samples, by cases, all four mutations, `Load4`, the Store4 negative (20..23 vs 21..24 is case `a_64_by4`; other cases differ), list-SRV dispatch 6, staged 3, atomics 64/0x12345678, 5 metadata copies (as booleans).
**Weak spots**: Proton staged-uav expects `[248,0,0,0,64]`: the loads are replaced by 0 on that path, so three of five words prove nothing (disclosed as "UAV loads not run"). `published_matches_prediction=true` on Proton is the default of an *unrun* check (disclosed). On Windows that check reads a **shader-visible** heap through `slot_bytes` (host.rs:3714: copy from a shader-visible source, forbidden by the D3D12 rule), so byte equality there rests on undefined behaviour; the dispatch beside it does not. Publication tests check that JSON *says* pass; they re-measure nothing.
**VERIFICATION / MANIFEST**: 57 manifest entries, 56 recomputed OK here (the 57th, the GPL text, I did not fetch); the manifest does not hash itself. "57 files before this record was added" does not add up with 57 now; small. Hashes show the files are the ones published, **not** that any measurement happened. VERIFICATION says plainly that no GPU run was repeated.
**INDEPENDENT_REVIEW**: one AI model reading the author's packet, 925 bytes, no re-run. Not an independent replication. The package itself says the research used AI tools.
**PRIOR_ART**: fair on #2248 and vkd3d-proton, omits NVIDIA open-gpu-doc (1.3). Who found what: RB-404 (`1c07606b`, #2248) the list-slot move, AMD only; `move_raw` itself is older upstream code; waldyss the AMD per-kind A/B; DoubleD17 (RTX 5070, 11-30) that it never fires on NVIDIA; our NULL-TWINS-1 said the same for the 5080 a day earlier (11-29); Robotniq #3807 that those twins are unread on capped heaps; mandy 1bb188c the shader bias alternative; axknxla the measured Turing bytes and the `Store4` negative. PRIOR_ART's line on #3807 ("unused-twin behavior") understates that it makes the native Windows integration moot by default.
**BACKEND_MATRIX**: same as the specs, so same marks; "consumed endpoint SRV/UAV through 65,537" is loose (the consumed *result* is 65,534 dwords; 65,537 is the source).
**SECURITY_AND_PRIVACY_AUDIT**: consistent with what I read (no binaries, no keys, LUID removed). It is a scan of names, not a code audit; run-id GUIDs stay. Nothing in the files addressed instructions to a reader's agent. No hidden network or file access in the offline scripts I read (verify.sh runs python, clang, git only). **Scripts not executed.**

## 8. The patch against its base
- Base exists and is ours (section 4). 5 files, 3,070 added lines, mostly `#[cfg(test)]` (indirect.rs alone 2,678).
- Production lines: three movers + gates in descriptor\host.rs, `||` additions at the two twin sites, `nvidia_raw_srv_layout_v1` in host.rs, `buffer_srv`/`buffer_uav` made `pub(crate)`. **Default off: CONFIRMED** (six env switches, each `== "1"`; `VICTORY_LIST_TWIN_MOVE` needed for list slots). Off is *not* byte-identical code: every unaligned twin runs two (UAV) or three (SRV) more failing checks; the Proton one touches `staged()` and thread-local state *before* its switch (a few ns, ~550 a frame).
- Touches our hot path: yes, textually (the two twin sites). Effect: none with switches off; none on any card but 0x1e84 + one driver on Windows.
- Merge today: expected conflicts (host.rs and shadow.rs moved by +181 and +2,614 lines since the base; diff stat 4 files, +4,812/-317 for the paths it touches). Our `host.rs` `driver()` is now line 1646. I did not try a merge.
- Not covered by their tests: switches off (byte identity), list churn over 8,192 slots, more than one thread, re-recording, device lost, the debug layer, `by` with 16-bit odd starts (their typed cases start at 4-byte steps; a 16-bit view at an odd element gives by=2/6/..., which the movers reject, so it stays null), real heaps with twins, any game, any timing. `.expect` on a hard-coded `high_va >> 32 == 2` makes the replication abort on another allocator (5080: likely).

## 9. Method
- **Does it prove consumption by the shader, not a cached API copy?** For Windows SRV/UAV: **yes, for the edited bytes**. The shader reads through a slot that was filled by `CopyDescriptorsSimple` *from the edited CPU slot*; the first dword read equals pattern at start+by, which the unedited bytes cannot give; the output buffer is pre-filled 0x5a and read after the fence. What it does not prove: that the driver would not *re-derive* a descriptor from its own side data on some other path (other copy overloads, queues, heap switches).
- **Controls**: a legal +16 reference view in the same shader (positive), out-of-bounds 0 (bound), backing compare (UAV), wrong-template rejection (`native_rejected=1`), and an honest negative (`Store4`). **Missing must-fail cases**: edited descriptor with a wrong length; same shader on the *unedited* descriptor; one field at a time; a wrong address one page off; a second process; a software device that must reject; a wrong-driver gate test; a "hold back" run where the publication copy is skipped.
- **Synthetic to game**: does not transfer. One thread, at most 2 recycled batches, a fence after each dispatch, 1-4 descriptors; the game makes ~19k views a frame on 8 list threads into recycled slots while other submissions read the heap. Descriptor cache and versioning effects are exactly what is not exercised. Also no shader of the title, no Store2/3, no wave ops, no ray tracing.
- The same author (with one model) chose the template, wrote the predictor *and* the production mover from the same formula; the holdout differs in N and offset, not in formula.

## 10. Replicating on an RTX 5080
Needs: a clean checkout of `0c4b65802` (our own tag), the patch, about 10 GB of target folder, 1 build (tools\lock), 8 exact tests run one by one with two env vars each, `WARP` + NVIDIA. The `high_va >> 32 == 2` assertion will likely abort; the mutation tests call the *template* predictor, which will return "not edited" (Blackwell), so the expected result is **FAIL by template, not by device loss**. A pass of *their* tests on the 5080 would be a surprise and worth a stop; a pass for *us* is section 5 E1 only. Effort: half a day, value low; recommend not doing it, replying only with our dump (section 5 step 1) if the user wants to help upstream.

## 11. Risk register (if we ever shipped a mover)
| Risk | Severity | Note |
|---|---|---|
| Silent wrong writes through unaligned vector stores | **HIGH** | measured negative; our shaders emit them |
| Device loss or hang from a bad length/address | **HIGH** | hard to attribute, looks like our game bugs |
| Driver update changes reserved words | HIGH | needs exact-driver allow-list; constant upkeep |
| Architecture split (Turing/Ampere/Ada ~ one header; Blackwell V2) | HIGH | at least 2 layouts, 3 with Proton; Ampere/Ada UNVERIFIED |
| UB by Microsoft's rule; debug layer, PIX, RenderDoc lie | MEDIUM | costs us our own debugging tools |
| Overlays / anti-tamper reading handles | LOW | UNVERIFIED |
| Licence: code GPL-3.0-or-later, prose none, NOASSERTION badge | LOW | fine if credited and re-derived; do not paste prose |
| Support burden (users with other cards asking why no effect) | MEDIUM | zero effect while `raw_twins=false` |
| Reputation: a one-day-old repo, AI-written and AI-reviewed, posted into #2248 and [Mangrove #9](https://github.com/Marsietiss/Mangrove/pull/9) | MEDIUM | shipping it under our name ties us to its claims; a wrong write would be *our* bug |
| Anti-feature: hides that twins are unread on our hosts | MEDIUM | makes a null-count line look fixed while nothing on screen changes |

## Not checked
No hardware run, no build, no merge attempt; 50-series layout from headers (hardware half only); Ampere (c797): three 1D field positions match Turing, Ada (c997): no V2 state, neither compared field by field; the Proton C sources and the Python analyzer were skimmed for names and calls, not line by line; kit pages read through our contracts, not reopened; `list_views_keep` etc. status not re-verified; the second agent's report not read.
