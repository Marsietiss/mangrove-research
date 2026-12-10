# GIMZZY-1: the "GIMZZY" leaderboard entry, CNF = larp, and what transfers to us

PRIVATE (research; no push, no posting). Written 2026-12-05 ~21:4x. Research only: nothing was built, run or executed (no cargo,
no game, no downloaded binary). Sources used: WebSearch, Exa (search words only), `gh` (public metadata only), curl of public
HTML pages, `gtahub.st`, `buildwatch.online`, the CNF repo read as text. Our side: `docs\graph\src-current\crates` (a
`git archive` of b4ea9748c; its `graph.json` is MISSING right now, only `.bak-*` files exist: see "Not checked"), `LARP-1.md`,
`docs\contracts`.
Labels: KIT / MEASURED / CODE / EXA (web page text) / GUESS. Limits: H_Lim (proven hardware), I_Lim (implementation), U_Lim (understanding).

## 1. What GIMZZY is (EXA)

| fact | value | source |
|---|---|---|
| Leaderboard | **BuildWatch VI**, `https://buildwatch.online/` ("THE RACE", heading text "Public Repositories Only", filters All 19 / NVIDIA 15 / AMD 5 / Low-end 4). Also re-shown by `https://gtahub.st/` ("BuildWatch VI leader 94.0%"). Made by "TLAFINAS AND TRAIZER AI"; "private uncopyrighted repositories ... provided and legally managed by NativeCompute" | EXA |
| GIMZZY entry | #1, 94%, NVIDIA, Windows, "Verified", status Playable. **`repo = null`, `github = null`, `mirror = null`, labelled "Private build".** Download: "Join the BuildWatch Discord ... #gimmzy-build channel" | EXA (gtahub.st data blob, buildwatch.online modal) |
| So: no public repository exists | the user's screenshot buttons (download / mirror) do not lead to source. Public GitHub search for the name finds only the unrelated account `Gimzzy` (7 repos; one VIctory fork `victory-nvidia-8gb`, GPL-3.0, **DMCA-blocked 2026-12-01**, HTTP 451). No evidence it is this build | EXA / gh |
| Text then vs now | screenshot: "28.56 Avg FPS"; live page (updated 2026-12-05 19:02Z): **"26 Avg FPS"**, 95% stability, 90% graphics, story N/A. The number moved down about 2.5 FPS between the screenshot and now | EXA |
| Rig (per its own test notes) | RTX 5060 Ti 16 GB, Ryzen 5 7600X, 32 GB DDR5; Xbox **Series X** profile; 2560x1440 output via DLSS (Preset M, HDR), **DLSS Frame Generation on**, 60 FPS cap; RT ON | EXA |
| Measurement | "52 periodic FPS readings over 4 min 20 s (`play(1).log`)": mean 26, median 27.2, max 44.8, p10 22.7, p90 36.1; "34.06 ms average per-window median frame time"; "zero frames dropped without a host pipeline"; cons: "Shaders often flicker", presentation spike up to 3,141 ms. One 4-minute session, one rig, scene not stated | EXA |
| Build facts (from its log, EXA) | D3D12, host ray-tracing tier 1.2, mesh shaders, **85 shader replacements** | EXA |
| "Stability 95%" / "Graphics 90%" | **No formula is published.** The scoring page says builds are tested "on the same Xbox Series X profile ... same prologue and open-world saves ... DLSS enabled, frame generation disabled ... most NVIDIA builds on an RTX 5050 8 GB / 16 GB RAM". GIMZZY's note says frame generation was ON and the rig is a 5060 Ti, so its row does NOT follow the page's own method. The 94% is a BuildWatch score ("how playable ... close to console"), not an FPS ratio | EXA |
| FPS counter meaning | CNF's overlay shows the title's frame rate and, "in brackets, the rate frame generation presents at" (CODE `larp-gpu/src/overlay/perf.rs`). Whether `play(1).log`'s "FPS readings" are title frames or presented frames is **U_Lim** (GUESS: title frames, since 34 ms ~ 29 FPS agrees with 26-29 FPS and is not a 2x number) | CODE / GUESS |

## 2. CNF = larp (EXA + CODE, MEASURED by diff)

* "CNF" is the Fluxer user who published `src.zip` ("larp", commit `1c2a608`). Our `ref\larp-20261205\src` (zip sha256 `d15e4c0b...`)
  **is that same tree**: `diff -r --strip-trailing-cr` of it against the CNF repo's import commit `85b5b41` shows only a `.gitignore`.
  So LARP-1.md already described CNF's base; nothing new needs reading there.
* Public mirrors: `https://github.com/gamingwithhomie/larp` ("larp (CNF Build)", "Community Enhanced Fork", **GPL-3.0-or-later**, 832 stars /
  124 forks on 12-05 19:11Z, 69 commits, branches `main`, `stock-original` (= the exact src.zip), `amd-test`, `linux-test`; releases
  `larp-v1.0.11-windows-nvidia.zip`, `larp-v1.1.0-windows-nvidia-FULL.zip` = prebuilt exes: never run here).
  Forgejo copy `https://git.gtahub.st/recklessfish/CNF-Larp` (2 commits, `bb2e2eb5a2c284bf8dc2841e99f71924a75e396b` init 11:09Z,
  `78a390b681` "add instructions" 12:47Z; "I am GTAHUB admin, not CNF"). PortWatch Lab lists CNF at 84.3 to 87.1% (RT on); BuildWatch lists CNF #2 at 92%.
* **Cloned read-only: `W\ref\cnf-20261205\`** (hooks disabled, never built). HEAD `f20975613ed3574707bf72653392b5b70da2801a`
  (2026-12-06 00:41 +05:30, merge of PR #115). Base import `85b5b41` (= `1c2a608`). 68 commits on top, 98 files changed, +22.8k lines.
  Zip-origin copy in `ref\larp-20261205\src` stays as is.
* **GIMZZY's source is NOT obtainable** (private, Discord-gated). We cannot diff it. All we know is "a fork of CNF" (their words).
  Everything below is about CNF `main`, which is the upper bound of what is publicly checkable. What GIMZZY changed on top is **U_Lim** (unknown).
* Licence: CNF `LICENSE` + README = GPL-3.0-or-later; credits VIctory (GPL-3.0-or-later) and XCL (GPL-2.0-only, "reference only").
  Taking CNF code into our GPL-3.0 tree is licence-compatible (the XCL rule in AGENTS.md concerns pre-relicense XCL snapshots; CNF's own
  README says XCL fixes were "written anew"). Per-commit author provenance is mixed (individual contributors, several PRs, two commits say
  "AI-assisted by GPT-6.2 Astra"); credit the author and "larp (CNF)" in any port. Private until the user clears it.

## 3. Architecture diff vs ours (b4ea9748c)

Base larp mechanisms are in LARP-1.md (CODE). Here only what the diff to CNF `main` adds and where we differ.

| area | CNF / larp (CODE) | ours (b4ea9748c, CODE unless noted) |
|---|---|---|
| **Ray tracing** | **Host DXR on by default** whenever the GPU supports it (`docs/faq.md` #2, `bvh.rs`, `rt.rs`, 4,945 lines). The console BVH DLL's prebuild/build/rehydrate/copy are NOT called: prebuild is answered with the host's sizes, builds are host `BuildRaytracingAccelerationStructure` calls, the title's structure memory is the layer's card buffers (tiled/reserved via `sparse.rs`), prebuilt structures are rebuilt from geometry. The title's RT shaders are replaced by **156 files in `shaders/replace` (HLSL, inline RayQuery)** + `.views` declarations | **No host DXR path.** `VICTORY_BVH_BUILDER=1` runs the console's own builder compute programs (53 pipelines) and ray-node tests; default is "no hit" (`bvh_no_hit`, `modmenu/wired.rs:76`); DXR API appears only in `replay/record.rs`. Measured on 11-27: RT on = about -30% fps, CPU-bound, prep +22% (RT-REVIVE.md, archive). `unified_back` is forced to 0 under RT (PROJECT.md) |
| Memory model | ownership by title hooks, finals / taken / readback objects / heapfeed / pieces (LARP-1) | write watch + guards + compares + copy-back; ARCH-2, heap twin, alias, unified back (FULL-ARCH-1) |
| Submission / pacing | same clock-tick frame events as ours (`frame.rs` header: "a clock started by the first interval set"; flip event wait before present); each submission's lists "run on the host GPU and are waited for, so fence signals complete at once" (`queue.rs` header). Adds **Reflex** (NVIDIA low latency, markers around the title's tick via a hooked tick function, `reflex.rs`) and `framewaits.rs` / `cardzones.rs` instruments | throttle level 0 default = clock ticks (throttle.rs:606, MAX-MORNING.md); PACE-COUNT (count only), GX21-HONEST-1 (honest pacing, built, never run). Streamline is in our tree (`streamline/`), Reflex via `streamline/abi.rs` exists in code; whether it is armed in the playable config: not checked |
| Stretched triangles | no stretch-specific code found. Plausible lever only through ownership (LARP-1 #1, corrected 21:0x: a plausible advantage, NOT a result). CNF `main` adds **no** new memory-model change (the 68 commits are input, audio, locale, FG, perf micro-fixes) | the generic copy-back lands stale bytes; stretch confirmed with `UNIFIED_BACK=0` (runs 201152, 201921) |
| Card sync (new in CNF `main`, c2821e4) | GPU-owned title buffers are created with the **enhanced-barrier API** (`CreatePlacedResource2` / `CreateCommittedResource3`, initial layout UNDEFINED); "Before a copy" barrier widened from SYNC_ALL_SHADING to SYNC_ALL, "After a copy" access now includes COPY_SOURCE. Reason given: a copy destination that becomes a source inside one `ExecuteCommandLists` | our owned/GPU buffers: `uav_buffer`-style legacy buffers; not compared in detail (see Unchecked) |
| Hitch / CPU (new in CNF `main`) | `LARP_PIPELINE_WAIT_MS` budgeted per-frame wait for pipelines (default off); "prewarm only used quad-mask variants" (6a288ae); shared-shader reuse while queuing the on-disk pipeline list (5e27f49); DirectStorage destination index so the pager stops walking all requests under allocator + scheduler locks (9a25ae9); disabled memory reports and debug-only draw counters taken off the present / record path (550d0bd, 1128299) | pipeline warm + golden library (RT-REVIVE); DS lanes in `dstorage`; counters not audited for hot-path atomics |
| PC memory classes (new in CNF `main`) | opt-in **NVAPI CPU-visible VRAM** heaps (`nvapi.rs`, `LARP_CVV`) as a fallback where D3D12 `GPU_UPLOAD` heaps are unavailable (RTX 20 / older Windows) | BAR windows + GPU upload heap are in FULL-ARCH-1 scope already (`BAR-WINDOWS-CHECK-1.md`); the RTX 5080 reports GPU upload heaps, so CVV adds nothing here (GUESS: not checked on our rig) |
| Title hooks | `KNOWN_BUILDS` is **filled in CNF `main`** (hash + checked offsets for the button-prompt hook); `hooks.rs` descriptors + `callhook.rs` detours; fix for the "view finish job spins" watchdog crash (cf2ef8f, issue #55/#66, boat mission): list entries the instance map lacks are left out of the job's list | we have no title function hook layer except mod-menu addresses (LARP-1 "cost of taking it") |
| Frame generation / HUD | DLSS-G and FSR FG, `LARP_FG_HUDLESS` (capture before UI composite), **MVFG** (motion-vector FG for any GPU, 580 lines Rust + 482 HLSL) | not in scope; ours: DLSS FG via Streamline |
| Darner ports | water mosaic (`first_thread_init`), direct mouse camera, map mouse, AMD DXIL size_view_handle | already ported on our side as b981b8c12 (water); input is not perf |

Net: **the one thing CNF has that we lack entirely, and that the leaderboard number depends on, is the native host RT path.** Everything
else in the leaderboard row (DLSS, FG, Series X profile at 1440p) is a presentation/config difference.

## 4. Mind the comparison (what 26 / 28.56 FPS does and does not say)

* Their number is **EXA** (self-reported through a third party, one 4-minute session, one rig: RTX 5060 Ti + 7600X, 1440p DLSS, FG on, scene unstated). Ours is **MEASURED** on RTX 5080 + 9950X3D, Series S, ~30 ms/frame COPY baseline at ~2.7-3.0k draws (12-05 evenings; REF-PERF 27.8 ms @ 3.3k draws).
  Different GPU, CPU, profile (Series X vs S), resolution, RT state (theirs ON, ours OFF), scene, and run length: **unmatched. No ratio can be drawn.**
* Hints, not conclusions (GUESS): (a) a 5060 Ti holds ~26 fps with RT on, while our 5080 is ~33 fps with RT off, so either their frame is cheaper per draw (Series X profile at lower internal res, or fewer draws) or the host RT path is much cheaper than our builder route; (b) the 34.06 ms "median frame time" is a per-window median, not a mean, so spikes (their own "up to 3,141 ms") are invisible in it; (c) FG on means the *presented* rate may be higher than the title rate: which one is in the headline is U_Lim.
* **What a matched comparison needs** (nothing here was run):
  1. Same exe family on the same PC: build CNF `main` @ f2097561 from `ref\cnf-20261205` in a private worktree via `tools\lock run --kind build` (user sign-off: it is a downloaded tree; build and then run need the user's word and an eye on GAME-LOCK), run it on the RTX 5080 rig under **its own Series S mode, FG off, DLSS same internal res, RT off first** (`LARP` has `series-s.cmd`), and our REF-PERF with the same save and camera spot.
  2. Matched draws: larp's frame line lacks our draws/frame field in the same form: use the shop-front scene and fit ms vs draws (ab.py method), or compare per-frame GPU time with `LARP_CARD_TIMES` zones.
  3. A **second pair with RT on**: only larp can do it natively today, ours would need `VICTORY_BVH_BUILDER=1` (-30%, known). This is the only pair where "28.56 with RT" has a counterpart.
  4. Positive controls: a known-bad config of each (CNF with `LARP_PIPELINE_WAIT_MS` unset hitches) so the zero is not vacuous; log which mechanisms *executed* (reachability rule, CONDUCTOR).
  Until that exists, the leaderboard figure is evidence for its own rig only (PROJECT.md FULL-ARCH-1).

## 5. Ranked transferable techniques (CNF main; GIMZZY's own delta is unknown)

Each: contract rule kept/broken or SILENT, estimated win, risk, label. "Win" estimates are GUESS unless stated.

| # | technique | where (CODE) | contract | est. win | risk / cost | class |
|---|---|---|---|---|---|---|
| 1 | **Host DXR ray tracing path**: answer BVH prebuild with host sizes, build host acceleration structures from the title's geometry descriptions, structure memory = card buffers (tiled), RT shaders replaced by RayQuery HLSL | `bvh.rs`, `rt.rs`, `passes.rs`, `sparse.rs`, `shader_replace.rs`, `larp-shader/emit/rayquery.rs`, `shaders/replace/*` (156 files) | **SILENT** (no ray-tracing axiom in CP/GX/LD/MEM/WT/DS/TX; only MEM-A11 notes the title's builder is the sole `XMemVirtualQuery` caller). It changes title-visible behaviour (structures no longer the console's) so needs the user's sign-off | Turns our known RT cost (-30%, CPU-bound builder emulation) into host RT cost; unknown size. Their "RT ON 26 FPS on a 5060 Ti" says it is at least playable. Also removes the `unified_back=0 under RT` constraint (GUESS: RT structures are no longer in the copy model; RT-HELP already said "RT structures out of copy model") | Large: ~7k lines + 156 shader files + title hook offsets (`KNOWN_BUILDS`, hooks) we do not have; builder DLL call hooks. Shader files are GPL, readable | I_Lim (we have no such layer; not hardware) |
| 2 | **Measure first: `cardzones` (`LARP_CARD_TIMES`) + `framewaits.rs`**: card time summed by kind of work | `cardzones.rs`, `framewaits.rs`, `submitzones.rs` | no console rule; measurement only (instrument must show non-zero in default config, per CONDUCTOR) | Answers "where do the ~22 ms of card time go" (our card is 70-77% busy; CPU can win at most 5-6 ms more). Directly sizes technique 1 and the user's "shaders reading memory not on the card" lead | Low; self-contained; already approved as CARDZONES-PORT-1 (max/cardzones) | U_Lim -> measurable |
| 3 | **Enhanced-barrier GPU-owned title buffers (c2821e4)** | `host.rs owned_title_buffer`, `barriers.rs Wait::CopyBefore/After`, `shadow.rs owned_copy` | keeps **GX-A10 / GX-A12** (fence ordering) and **CP-A25** semantics; strengthens ordering of a copy dest used as source in one submission. Contract-neutral, correctness-side | 0 ms expected; may remove a rare stale-read in card-side copies (candidate cause class for "stretch/flicker", GUESS, unproven) | Small port (3 files); must check our barrier model (legacy vs enhanced) first. SYNC_ALL widening could cost GPU time (unmeasured) | I_Lim |
| 4 | **Hitch/CPU micro-fixes**: pager DS destination index (no walk of all requests under two locks), disabled-report guards, debug draw counters off the record path, shared-shader reuse in pipeline-list queueing, prewarm only used variants, optional pipeline wait budget | commits 9a25ae9, 550d0bd, 1128299, 5e27f49, 6a288ae, 15cdc7f | **DS-A3 (completion order)** kept by the exact-overlap index claim (their text); others SILENT (no title-visible rule) | Each ~0.1-1 ms or hitch removal (GUESS); the DS index matters while streaming (our freezes: slow mapping calls, 457 ms holds) | Low per item, but our tree is different code: each needs a read, not a cherry-pick | I_Lim |
| 5 | **Reflex around the title's tick** | `reflex.rs` (+ hooked `ingame_tick`) | frame pacing is **SILENT**; user sign-off before any default (see MAX-MORNING 12-02) | latency, not FPS; may help pacing noise (GUESS) | needs the title's tick function address | I_Lim |
| 6 | **Ownership by title hooks** (finals / taken GPU-owned buffers / readback objects landed by declared range) | LARP-1 table; unchanged in CNF `main` | MEM-A26 (title rule, not console), LD-A1, WT-A1 (LARP-1 #2) | Removes whole subsystems (copy-back of declared-but-never-changing mass, 10-24 MB/frame in correctness arms) if the ownership assumptions hold; already SEMANTIC-OWN-1 | Hooks per build (CNF `main` now ships KNOWN_BUILDS entries = offsets for the retail build `b99f876b...`; GUESS: some may match our exe) | I_Lim / U_Lim |
| 7 | MVFG / HUDless FG, NVAPI CVV, DualSense, locale, mouse | | n/a | not perf for us | CVV not useful on 5080 | not taken |

## 6. What NOT to take

* **Any prebuilt exe / release zip / nvidiaProfileInspector steps** from the CNF repo or Discord (never executed; the README asks users to change a driver profile as admin: a driver setting on the user's PC, not ours to do).
* **Their "Verified 94%" as a performance target.** The BuildWatch score is a composite with an undisclosed formula, GIMZZY's row violates the site's own method (FG on), and 28.56 became 26 within the day.
* **MVFG / FG exclusions, locale, input, mods loader (Z-ROX hold, winmm proxy, `LARP_TRAINER`)**: out of scope; the mods/trainer path executes foreign DLLs.
* **NVAPI CVV**: only a fallback for cards without GPU upload heaps (we have them; BAR-WINDOWS-CHECK-1 covers our case).
* **Copying `KNOWN_BUILDS` hashes/offsets blindly**: offsets are per exe; treat as search seeds (GUESS), verify on our exe.
* GIMZZY itself: private, Discord-gated, source unavailable; chasing it is **U_Lim** (we cannot see it), not a hardware limit.

## 7. Top 3 picks for the next batch

1. **Finish and run CARDZONES-PORT-1 (technique 2)** at the next measured run (no new run: stack on the next ref run). It is the instrument that says whether RT work (pick 2) or ownership (6) is worth the layer cost; it fills the gap that every card-time claim in the board today lacks.
2. **Design note for the host RT path (technique 1) before any code**: contract map first (SILENT row; user sign-off), a one-day read of `rt.rs`/`bvh.rs`/`sparse.rs` into `GIMZZY-RT-1.md` (what hooks it needs, how many title offsets, what in `KNOWN_BUILDS` already covers them), and a **matched pair** plan (section 4): CNF main built privately on the 5080 vs our REF-PERF, RT off then on. This is the one technique that could change the RT row of our table rather than shave ms. Refute loop applies (two Sonnet lenses) before a build.
3. **Port c2821e4 (enhanced-barrier GPU-owned title buffers) as a switch, together with the pager DS destination index (9a25ae9)**: both are small, contract-neutral, one-commit stages, and the barrier one is a correctness candidate for the stale-read class our stretch work chases. Stack into the correctness-arm batch with LAND-CHANGED-1 / GX21-HONEST-1 (no run of its own).

## 8. Not checked / caveats (say so plainly)

* **GIMZZY's code was not read; it is not public.** Its diff to CNF is unknown. The 85 shader replacements and "RT tier 1.2" come from its own test note, not from a build we inspected.
* Nothing was built or run: all CNF statements are **CODE (read)** or **EXA (page text)**; no performance fact about CNF is MEASURED by us. In particular "CNF RT works well" and "ownership removes stretch" are unproven here.
* Our code graph: `docs\graph\src-current\graphify-out\graph.json` is absent (only `graph.json.bak-20261203-1844` and `graph.json.bak-20261205-2027`, both 12-03 content; `graphify query` refuses `.bak` paths), so `graphify-code` returned "graph.json not found" and our side was read by grep of the `src-current\crates` snapshot (b4ea9748c). The notes graph worked. Kit graph unused (no console rule interpreted beyond the contract table). Needs a rebuild (`tools\rebuild_code_graph.py`, FINDER-REFRESH-1 area), not done here.
* Exa: the Exa key worked for search; its results are third-party pages (untrusted). WebFetch-agent page reads were partly model-summarised (gta6pconline.com cut at ~180k of 595k chars); the GIMZZY facts above come from raw HTML I fetched myself (`gtahub.st`, `buildwatch.online`) and grepped.
* `doesleonidaboot.com/race`, `pcportrace.com/race`, `gta6pconline.com/port-race`, `gta6amd.com`, `frameticker.com`, `pcportdb.com`, `gtapcport.org`: no GIMZZY text in the raw HTML (grep 0). Only `gtahub.st` and `buildwatch.online` carry it. `viportlive.com/standings` returned 404 to the fetch agent.
* Barrier comparison for technique 3 and our hot-path counter audit for technique 4 were not done (read-only time-boxed).
* The BuildWatch page says "Public Repositories Only" yet lists private builds: the filter text is the site's, not a property of the GIMZZY row.

## 9. Sources
* https://buildwatch.online/ (BuildWatch VI; scoring and "difference from PortWatch" text); https://gtahub.st/ (GIMZZY row data, CNF links); https://portwatch-vi.xyz/ (PortWatch Lab, CNF 84.3-87.1%)
* https://github.com/gamingwithhomie/larp (CNF build; HEAD f20975613ed3574707bf72653392b5b70da2801a), https://git.gtahub.st/recklessfish/CNF-Larp (78a390b681)
* https://gta6pconline.com/port-race ("CNF (larp, 522 stars) debuts #1 at 84.3% RT on", site text)
* Local: `ref\cnf-20261205\` (HEAD f2097561...), `ref\larp-20261205\`, `LARP-1.md`, `docs\contracts\README.md` sec 5/6, `MAX-MORNING.md`, `archive\2026-11-30-root\RT-REVIVE.md`, WORKBOARD 12-05 tail.
