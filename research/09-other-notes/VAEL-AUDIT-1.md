# VAEL-AUDIT-1: full read-only audit of github.com/omonkeyz/Vael (2026-12-03)

Review sub-agent handback. Read-only. Nothing from the repository was executed, built or run.
No repository code is reproduced in this note: mechanisms are described in prose, with citations
to file:line. No kit text. Titles are called "the title"; people are not named.

## 0. Verdict in five lines

- WHAT: a renamed, history-squashed copy of a public NVIDIA-focused VIctory fork line (closest tree
  2026-11-27), plus about 27,400 lines of its own (83 files). Not an independent design.
- LICENSE: GPL-3.0-or-later, the same text as its base. Upstream attribution was removed from the README.
  No SDK text found. Two items carry exposure: an inherited tables file that the repo says its licence
  does not cover, and title-specific memory read/write ("mod menu") machinery.
- TAKE AS IDEAS (ranked): (1) reserve low address space at startup for view A; (2) reorder fresh
  section slices so the 32-bit reservation becomes one in-order stretch; (3) arm-then-compare after a
  direct landing, with a skip-reason ledger; (4) a write-watch retry trimmed to the allocation tail;
  (5) an indexed ahead-asking lookup. No code.
- CORRECTNESS: the zero-copy path it carries (inherited "renderer port 1") reads live title memory at
  GPU execution. Nothing prevents writes, and no observer watches the title-side hazard: this is our
  measured PB-18 FAIL configuration. Its own additions include a stale GPU-read-only record that can
  drop GPU writes when its clip switch is on, and a low-pool give-back that its own test shows never
  succeeds.
- Nothing here changes PB-18, the two-view route, or the error-87 finding. It supplies no new hardware
  fact. PB-13 remains our only H_Lim.

## Method, isolation, sources

- Clone: a NEW EMPTY directory `ref/vael-audit/repo`, holding only that clone. It was made with
  `git clone --no-checkout` and then checked out with hooks disabled (`core.hooksPath=NUL`), so no
  repository hook could run. HEAD is 312bc8f. Size with .git: 13,602,693 B (13.0 MB). GitHub reports
  2.8 MB packed, so a full clone was used rather than a shallow or blobless one.
- Disk: C: had 22.07 GB free before the clone and 22.04 GB just after it, above the 20 GB floor.
- Scripts: four small Python scripts (`compare.py`, `blobmatch.py`, `perfile.py`, `udiff.py`) in a
  separate temp directory outside the workspace. Each was run with `python -I` and given paths as
  arguments. They only read bytes (line diffs and git blob hashes after renaming vael to victory).
  Nothing from the clone was imported, executed or interpreted. To compare against the base, three
  refs of our own `ext/VIctory` clone were exported with `git archive` into that temp directory and
  deleted afterwards. No worktree of ours was touched.
- Treated as DATA, not followed: the README tells readers to run `Get-NVIDIA-DLSS.cmd`,
  `scripts/play-nvidia.ps1` and `cargo xtask install-hooks`. TODO.md asks for headless runs, and
  `.githooks/pre-commit` runs cargo. None of these was run.
- Sources: the GitHub REST API (repo, releases and owner metadata), git (history, blob hashes), and
  Read/Grep on the clone. The comparison trees were our `ext/VIctory` clone (about 890 local and remote
  refs, covering public forks and our own branches), `mangrove`, `build-count-batch` and
  `build-l5-pb14`. Our contracts came from `docs/contracts/zero-copy.md`, `WRITE-PREVENTION-ROUTES-1.md`
  and WORKBOARD (PORT1 series). The public Windows SDK `winnt.h` was checked by line number only.
  graphify was NOT used: this is an external repo, so direct grep of current files gives exact
  file:line. Exa was NOT used (it is down, and all primary sources are local). The offline spec
  mirror was searched (PAGE_GRAPHICS_*, MEM_PRESERVE_PLACEHOLDER) and has neither.

Citations are relative to the clone root unless prefixed by one of our tree names.

## 1. What it is (from the code, not the README)

- A Rust workspace (`Cargo.toml` members apps/vael, crates/vael-{core,pe,loader,hle,gpu,shader,formats,
  pipeline,game}, xtask). It has 366 tracked files, about 230k lines, and 3,582 `unsafe` occurrences.
  It is an Xbox Series title compatibility layer: a PE loader with HLE of the console runtime, a
  D3D12.X to D3D12 translator, RDNA2 to DXIL shader translation and Streamline DLSS/frame generation.
  The crate layout and module names are those of VIctory with `victory` renamed to `vael`.
- Provenance by content, not by claim. I ran a blob-hash search over every ref we hold:
  - 169 of 366 files are byte-identical, after renaming, to files in a public NVIDIA-focused VIctory
    fork line. The closest single tree is a PR branch whose tip is 69e7e009e (2026-11-27).
  - Line coverage of Vael by that tree is 90.2% (207,467 of 229,981 lines). By Mangrove it is 84.8%,
    by our `build-count-batch` 84.5%, and by the small public `ext/VIctory` main 48%.
  - 83 files (about 27,400 lines) have no counterpart path in any ref we hold. They are Vael-original
    or come from a line we do not have (U_Lim).
  - Main unique areas: a title "mod menu" and memory discovery (`crates/vael-gpu/src/modmenu*`,
    `crates/vael-hle/src/discover/*`, `game_dump.rs`, `scan.rs`); the barrier hazard planner
    (`list/waits.rs`, `list/waits/plan.rs`, `draw/hazard.rs`); texture placement into system memory
    (`ramtex.rs`); upload and texture block pools; a stats panel; benches; the low 32-bit pool
    (`crates/vael-hle/src/modules/xmem/low.rs`); and accounting (`cardbytes.rs`, `whole.rs`,
    `keepcard.rs`).
- History: 2 commits on one branch (9b58486 "Vael" and 312bc8f), both on 2026-11-30, by one author
  using a GitHub noreply address. The upstream history was squashed away.
- Activity and maturity: created 2026-11-30, last push 2026-11-30, 14 stars, 0 forks, 0 issues,
  ZERO releases. The owner account was created 2025-11-28. CI (`.github/workflows/ci.yml`) runs clippy
  and `cargo test` on windows-latest with read-only permissions and no GPU. TODO.md states work stopped
  on 2026-11-29.
- Maintainer: one anonymous account. No contributors, governance or security policy. Who it is: U_Lim.
- Its own claims (THEIRS, unreproduced): an RTX 5060 8 GB and i7-12700KF give about 29 fps in calm
  scenes and about 17 fps at 8,000 draws (README.md:3). Busy spot 57 ms; game shaders are 85% of card
  time (TODO.md:20-35). The README tells users to download `vael.exe` from Releases (README.md:9-11),
  but the API shows no releases.
- Rough shape vs ours: same crates and module names as our upstream. Default-on switch sites rose from
  107 in the base to 156 in Vael (sites matching `is_none_or(... != "0")`). There are 563 distinct
  `VAEL_*` names.

## 2. License and provenance

- License: LICENSE is the GPL v3 text, byte-identical to the base's. `Cargo.toml:11` declares
  `GPL-3.0-or-later`, and the GitHub API reports gpl-3.0. There is no relicensing history: the base was
  already GPL-3.0-or-later.
- Attribution: the base README carried a "fork of VIctory" line and a licence lineage paragraph. Vael's
  README drops both. `NOTICE.md` says only that it contains modified GPL v3 code, modified November
  2026, without naming the original. History is squashed under an anonymous author. This meets the
  "modified, with a date" notice in the weakest form and makes the origin opaque. I flag it as a
  provenance-opacity issue, not a proven violation: the base has few per-file notices, and the one I
  found (an AMD MIT notice in `crates/vael-formats/src/texture.rs:19`) is kept.
- Circularity: about 90% of it is our own upstream lineage. Taking anything back would be circular, and
  the provenance of the remaining 10% is unknown.
- Third-party or SDK-derived material:
  - No console SDK headers or text found. A grep for confidential markers, SDK names, private keys,
    tokens, emails and local user paths found nothing of concern; the only hit was a doc comment
    example.
  - `PAGE_GRAPHICS_*` constants (`crates/vael-hle/src/modules/xmem.rs:64-70`) are public: the same
    names and values are in the public Windows SDK `winnt.h` (10.0.26100.0, lines 15791-15793).
  - `crates/vael-formats/src/bcpack-tables.bin` (about 78 KB) is inherited byte-identical from the
    base. The repo's own policy says the tables "cannot be derived", are "not our work", and that
    "the repository's licence does not cover them" (`docs/asset-policy.md`). Their origin is U_Lim.
    This is the item with the highest licensing and DMCA exposure. NEVER take it.
  - Streamline is not vendored. It is downloaded at the user's choice (`scripts/get-nvidia-sdks.ps1:27`;
    embedded and launched by `apps/vael/src/play.rs:26,279-282` with ExecutionPolicy Bypass after a
    prompt). The download has no hash or signature check.
- Title-specific and DMCA-exposed material (theirs, not ours to carry):
  - The title's name appears in a script file name (`scripts/play-*-framegen.ps1`) and in comments
    (`crates/vael-hle/src/modules/xmem.rs:1234,1248`). The executable name appears in `port.rs:4`, the
    README and the launchers.
  - A scrub left an orphan comment fragment (`xmem.rs:231-232`).
  - `launch-opt.ps1` and `launch-fresh.ps1` handle the title's save folder by title id.
  - A mod menu writes title memory (`crates/vael-hle/src/discover/mod.rs:22-40` reads with
    ReadProcessMemory and writes through `modmenu::write_title`). It resolves title functions from an
    external name-to-RVA table (`crates/vael-gpu/src/modmenu/natives.rs:4-45`). This is cheat or
    trainer functionality with ToS/DMCA exposure. Nothing of it is relevant to us.
- Private data: none found (no logs, dumps, keys or personal paths). No `known-*.bin`. The only binary
  is the tables file above.
- Eligibility as code: NONE. The XCL code allowance is specific to post-relicense XCL upstream and does
  not extend here. Vael is reference material: ideas only, never copied or merged.

## 3. Techniques relevant to us

Each entry gives what it does, whether it is correct, whether the idea transfers, and the contract
rule involved. "INHERITED" means present byte-identical, or nearly so, in the public base line;
"VAEL" means no counterpart in any ref we hold.

### 3.1 Two-view in-place heap ("renderer port 1"), INHERITED, off by default
- `crates/vael-gpu/src/port.rs:1-51` (design note), `:78` (switch, off unless set to 1), `:172-226`
  (open_region), `:252-262` (forget), `:270-312` (counters, log). It also appears as an F1 menu item
  (`crates/vael-gpu/src/host/menu.rs:87`).
- Mechanism: the title's 32-bit graphics reservation is one stretch of one section. A second view of
  that section is mapped at an address of ours (`port.rs:195`) and opened with the by-address-part call
  (`port.rs:207`). Title buffers there become placed buffers, so the card reads and writes the title's
  bytes in place, and nothing is tracked, sent, fetched or compared (`port.rs:26-36`). It opens on our
  view because "a heap opened from an address holds the pages" (`port.rs:38-44`). This is the same
  fact as our MEASURED error-87 finding and the same two-view shape as our route 1.
- Already ours: this file is the 2026-11-25 public-lineage original (commits 86dc10972 / 188410d63 in
  our clone). It is the starting point of our PORT1 design series. Vael carries it unchanged and
  includes none of our PB-18 machinery.
- Correctness: see finding C1 (PB-18 live read with no prevention), C2 (reachability of the open) and
  C3 (view never unmapped).
- Transfer: nothing new. It confirms the two-view shape is buildable, which we already MEASURED on our
  card. Its stated assumption (`port.rs:46-51`) is exactly what PB-18 forbids.

### 3.2 Low 32-bit placeholder pool reserved at startup, VAEL, on by default
- `crates/vael-hle/src/modules/xmem/low.rs:11-74` reserves a placeholder (default 256 MiB, `VAEL_LOW_POOL_MB`)
  whose highest end is below 2 GiB (`low.rs:14,34-54`). It does this at process start for Play/Run
  (`apps/vael/src/main.rs:215-218`), before anything else fragments low address space.
- Every no-base XMemVirtualAlloc with the 32-bit flag is served from the pool FIRST
  (`crates/vael-hle/src/modules/xmem.rs:156,168-191`). Pieces are split with preserve-placeholder
  (`low.rs:81-108`) and replaced (`low.rs:147-164`).
- Their test fills the low 4 GiB and then shows a 185 MB 32-bit reservation refused with error 8, while
  the pool still serves it (`xmem.rs:3060-3110`). The test checks the outcome only and has no recorded
  run (THEIRS).
- Correct as an allocator in the paths tested. Defects: C5 (give-back dead on its tested path; MEM_RELEASE
  never returns VA to the pool) and C6 (inconsistent state on partial split failure).
- Transfer (IDEA 1): our route 1 has an open U_Lim: is there a free 185 MiB below 4 GiB for view A
  (WRITE-PREVENTION-ROUTES-1 sec 4)? Reserving view A's room at startup, before driver and host
  allocations fragment low address space, turns that U_Lim into a checked startup fact. Section 5 has
  the contract terms.

### 3.3 Fresh-slice reordering so the reservation is one stretch, INHERITED
- `crates/vael-hle/src/modules/xmem.rs:1233-1310` (`arrange`). Before pages are mapped into a known
  32-bit reservation whose pages all come from one section, the page numbers are given the section
  slices that match the reservation's address order. Only FRESH slices are swapped (never mapped,
  commit bit clear), so every page still reads as zeros. The title maps its five pieces out of address
  order, and without this the reservation is "Scattered" (`xmem.rs:1248-1252`).
- Ours: `build-l5-pb14` has no such step. It classifies the layout as `Cover::Scattered` and fails
  closed (`build-l5-pb14/crates/victory-gpu/src/inplace.rs:636,656`).
- Correctness: the fresh test reads the section's commit bitmap with Acquire under the page table write
  lock (`xmem.rs:1263,1282`). A kernel-path write (DirectStorage or a file read) into a slice through
  another view is not a commit-bit event unless that path pre-commits. U_Lim.
- Transfer (IDEA 2): view A must be ONE allocation (PB-6). A reservation that is one in-order stretch of
  one section lets view A be a single view opened as a single heap, instead of failing closed. Contract
  terms in section 5.

### 3.4 Arm-then-compare after a direct landing, VAEL, on by default
- `crates/vael-gpu/src/shadow.rs:5616-5697` (`held_after_direct`), `crates/vael-gpu/src/land.rs:131-134`
  (switch `VAEL_LAND_ASKED`, default on), `land.rs:736` (blocks landed directly are recorded).
- Mechanism: after GPU bytes are landed (CPU-copied) into title memory, the landing's own stores make
  those pages look title-written to the next refresh. For landed blocks inside a pending declared range,
  it first takes a write-watch asking number (`shadow.rs:5659`). It then reads the title bytes and
  compares them byte for byte with the card copy (`shadow.rs:5677-5680`). Equal blocks are stamped
  "copied at that asking" (`shadow.rs:5687-5693`), so the next refresh skips them. Unequal ones are
  left to the refresh.
- Correctness: the ordering is right. Detection is armed BEFORE the bytes are read, so a title store
  during or after the compare lands after the asking and is seen by the next refresh. The stamp is the
  asking number, never a later one, so no write is lost. When the journal answers from an older standing
  asking, the stamp is older still, which only causes redundant re-sends (the safe direction).
- Skip reasons are counted separately: guarded, unwatched, unknown, undeclared, untaken and unanswered
  (`land.rs:116-128,209-241`, `shadow.rs:5627-5667`). A zero in "same" can therefore be told apart from
  "never looked". That matches our reachability and vacuous-zero rule.
- Transfer (IDEA 3): our PB-13 refresh compares landed pages with title bytes. This adds a way to stop
  our own landings re-dirtying pages, keeps byte compare (not hash), and gives a skip ledger template.

### 3.5 Write-watch asking retried on the allocation tail, VAEL
- `crates/vael-gpu/src/watch.rs:379-404,429-448`. If a page-rounded asking fails because its last block
  runs past the end of a write-watched allocation into free address space, the asking is retried
  trimmed to the allocation's end. It returns None (still failing) if anything other than free space
  follows.
- There is a positive test with a 0x141_2000-byte allocation, which writes the last byte and asserts
  the tail page is seen (`watch.rs`, test `a_reservation_not_of_whole_pages_is_watched_to_its_last_byte`).
- Correct by inspection. Fails closed when the tail is not free.
- Transfer (IDEA 4): check whether our journal turns such a failure into "untracked, copy whole". If it
  does, this trimmed retry recovers coverage. PB-22 (asking coverage), PB-11 (fail closed otherwise).

### 3.6 Indexed "ahead" containment, VAEL, on by default
- `crates/vael-gpu/src/watch.rs:152-155,173-260`. It replaces a linear "is this range inside an asked
  range" scan with sorted starts and a prefix-max of ends (`holds_by`), plus a BTreeMap with longest
  length for ranges added later (`Lone::holds`).
- Randomized equivalence tests check it against the linear list (`watch.rs`, `ahead_tests`). Correct by
  the prefix-max argument.
- Transfer (IDEA 5): performance only. Semantics unchanged (PB-22).

### 3.7 Clipping declared GPU writes by the title's GPU-read-only protection, VAEL, off in code, on in a launcher
- `crates/vael-hle/src/modules/xmem.rs:64-90` (`note_gpu_protection`: an RO record from graphics-RO
  bits, a writable record from graphics-RW bits, and nothing when neither is present). Records are kept
  at `crates/vael-gpu/src/shadow.rs:2346-2469` (merged intervals) and used at `shadow.rs:3874-3921`
  (declared shader writes clipped to writable sub-ranges).
- The switch is `shadow.rs:2374-2377`, off unless set. `launch-opt.ps1:38` sets it to 1, while
  TODO.md:46 lists 0 as "best".
- Ours: we already leave GPU-RO pieces on the card (contract G, settled). NOT new. Correctness: finding C4.

### 3.8 Things we already have (no transfer)
- Private-data destruction observer for per-owner byte accounting (`crates/vael-gpu/src/cardbytes.rs:41-100`).
  Ours: `build-l5-pb14/crates/victory-gpu/src/book.rs:215`, `othercount.rs:208`.
- High residency priority for card copies (`crates/vael-gpu/src/keepcard.rs:33-57`). Ours:
  `build-l5-pb14/crates/victory-gpu/src/resource.rs:3036`.
- In-place read bench across VRAM, L0 write-back, in-place title memory, WC L0 and the GPU upload heap
  (`crates/vael-gpu/src/inplace/bench.rs:182-260`). Ours: HEAP-PROBE. See C10.

### 3.9 GPU barrier deferral and omission, VAEL, on by default (outside zero copy)
- `crates/vael-gpu/src/list/waits.rs:25-28` turns the old behaviour back on only with `VAEL_WAIT_OLD=1`.
  `:139-141,516-518` drop target-to-target and depth-to-depth waits as raster-ordered. `:525-528` defers
  a wait while only draws ran. `:369-389` drains on any unplanned access, unknown write or unknown
  read-after-write. `crates/vael-gpu/src/draw/hazard.rs:28-36` drains on a planned conflict.
- Conservative where its static plan is complete. The raster-order omission assumes a title wait with
  only target or depth access carries no other intent (U_Lim). It parses the public enhanced-barrier
  layouts (`waits.rs:147-176`). It concerns GPU-GPU order, not CPU/GPU chunk lifetime: no PB rule
  applies, so no transfer.

## 4. Correctness audit (reachability and vacuous-zero standard)

C1. PB-18 live read, no prevention, unobserved hazard (port.rs, INHERITED). I_Lim (design).
- `port.rs:46-51` states that our CPU steps at submission read what the title's CPU wrote, and that "in
  place nothing tells the flights' writes, so nothing waits for them".
- The card reads ring constants from live title memory at execution. There is no snapshot, no
  write-prevention guard on the title view and no held give-back: route (c) without (c)(1) or (c)(2).
  This is our MEASURED card-canary FAIL configuration for live L0.
- The only counters (`port.rs:270-284`) count OUR CPU fills and copies that touch ported memory. That is
  exposure on our side, not the title-side hazard (the title rewriting a slot before the card reads it).
  No observer exists for that hazard, so a run with no complaint is absence of observation, not absence
  of events. The log does print nothing when the switch is off (`port.rs:289-291`), which is correct.
- Reachable only with `VAEL_PORT_CONSTANTS=1` (`port.rs:78`; also offered in the F1 menu).

C2. Reachability of the port open is not established. U_Lim.
- `port.rs:195` maps our view with no address constraint, then opens it by address-part (`port.rs:207`).
  Our own code note says a by-view open above 4 GiB is refused (WRITE-PREVENTION-ROUTES-1 sec 4, citing
  inplace.rs open_section). If that holds on their card, the open fails with "refused by the host"
  (`port.rs:221-224`, STATS[5]) and the path falls back to copies. The mechanism would then not execute
  on the configuration it is claimed for.
- No run log is in the repo, and the bench runner it names is absent (C10).

C3. Leaked and pinned views (port.rs, INHERITED). I_Lim.
- Our view is "never unmapped" (`port.rs:217-219`), and `forget` only drops the region record
  (`port.rs:252-262`). After the title remaps, the old section pages stay mapped by us, and pinned while
  any placed buffer names the heap (up to 512 MB per region, `port.rs:67-69`).
- Pre-remap borrowers keeping the old backing is PB-8-legal. The unbounded accumulation of views is a
  leak with no counter of live views.

C4. A stale GPU-RO record can drop GPU writes (VAEL). I_Lim. Reachability on the title: U_Lim.
- `title_memory_gpu_readonly` merges touching and overlapping intervals (`shadow.rs:2386-2416`). A
  whole-allocation free (len 0) removes only a record whose START equals the freed base
  (`shadow.rs:2454-2469`, called from `xmem.rs:2833-2841` via `watch.rs:3045-3047`).
- Two adjacent GPU-RO allocations become one record. Freeing the second by base leaves its range marked
  RO. A later reallocation at that address with a fixed base, or a placeholder part, and no graphics
  bits clears nothing: `note_gpu_protection` is silent without graphics bits (`xmem.rs:73-90`), the
  placeholder-part branch only notes asked bits (`xmem.rs:139-145`), and only no-base allocations reset
  to writable (`xmem.rs:225-230`).
- With `VAEL_GPU_RO_SKIP=1`, which `launch-opt.ps1:38` sets, declared shader writes there are clipped
  (`shadow.rs:3883-3919`). The GPU's real writes are then never copied back: lost bytes (breaks PB-12
  and PB-13).
- Test gap: the only len-0 free test uses an unmerged record (`shadow.rs:7215`). The merge test frees
  with an explicit length (`shadow.rs:7237`).
- Also, `title_memory_gpu_writable` reads the bounds without the lock (`shadow.rs:2432-2435`), so a
  writable mark racing an RO insert on the same range can be skipped. That needs the title to race
  itself and is low priority.

C5. The give-back branch of the low pool never succeeds on its tested path (VAEL). I_Lim.
- `XMemFreeDefault` tries `low::give_back` for 32-bit allocations (`xmem.rs:449-461`; `low.rs:171-199`).
  The repo's own test frees a pool-served 32-bit block and then asserts the block is MEM_FREE AND the
  pool's free bytes are UNCHANGED (`xmem.rs:3103-3107`). So give_back returned false and the plain
  release ran: on the tested path the success branch does not execute, and pool address space leaks
  out to the OS.
- Memory the title releases through `title_virtual_free` (MEM_RELEASE) never returns to the pool either.
  Only `XMemFreeDefault` calls give_back.
- The pool shrinks monotonically. The fallback "asked of the host" warning (`xmem.rs:257-276`) is the
  only signal.

C6. Inconsistent pool state on partial split failure (VAEL). I_Lim.
- `low.rs:94-99`: if the first split succeeds and the second fails, `take` returns None but leaves the
  OS with two placeholders, while the free list still has one span.
- `low.rs:127-129`: the coalesce result is ignored, so the free list can claim a merged span that the OS
  holds as several placeholders. A later split across the seam then fails. This is fail-closed (falls
  back to the host) but silent.

C7. A switch that cannot change behaviour (VAEL), perf only.
- `VAEL_ASK_KEPT_FIRST` (`watch.rs:157-160`, used `:476-479`) moves an existing early return (`:493-495`)
  ahead of the filter and sort.
- `ask_once` always clears `kept` first (`watch.rs:698-705`), and the two other callers clear it by
  `ask_ahead_done`. Both settings therefore give the same journal.
- This is not a hazard, but a "both arms equal" switch, an instance of the vacuous-mechanism class.

C8. A title-visible change on by default (VAEL). SILENT by our labels.
- The low pool serves the title's 32-bit reservations first (`xmem.rs:168-191`), so the title's heap
  address moves from where the host would place it into the pool below 2 GiB. It is on by default for
  Play and Run (`main.rs:215-218`, `low.rs:13,25-32`).
- By our rules this needs a switch that is off by default, counting first, and sign-off.

C9. More default-on switches (VAEL), process.
- Default-on switch sites rose from 107 to 156 against the base. Examples: `VAEL_LAND_ASKED`,
  `VAEL_UPLOAD_POOL`, `VAEL_TEXTURE_RAM`, `VAEL_RESIDENCY_PRIORITY`, the waits planner, the low pool and
  `VAEL_ASK_KEPT_FIRST`.
- None is byte-identical to the old path with the switch absent. This is incompatible with our
  off-by-default rule, independent of whether each change is correct.

C10. The bench cannot run as shipped, and its epoch check is vacuous for PB-18 (VAEL).
- `crates/vael-gpu/src/inplace/bench.rs:182-184` is ignored "run through gpurun.ps1", and that script is
  not in the repo. No results are recorded in docs.
- Its only ordering check is "bytes written right before the submission are what the GPU read"
  (`bench.rs:234-238`). That tests a write BEFORE the call (always legal) and never a write AFTER the
  call but before the card reads (the PB-18 hazard). As a PB-18 witness it passes vacuously.

C11. Supply-chain notes (no malice found).
- The README points to a release binary that does not exist (README.md:9-11; API: 0 releases). That is
  an opening for an impostor binary.
- `get-nvidia-sdks.ps1` downloads with no integrity check.
- `crates/vael-gpu/src/streamline.rs:50` hard-codes a developer SDK path as a default search directory.
- Nothing downloads, persists or phones home on its own. CI is read-only.

Good discipline worth noting: fail-closed fallbacks throughout the port and pool paths; randomized
equivalence tests for the new index structures (`watch.rs` ahead_tests and blocks_all_tests); skip-reason
ledgers that separate "not looked at" from "looked, none" (`land.rs:116-128`, `whole.rs:21-35,64`
"unplaced" bucket so per-heap overflow is still counted).

## 5. What to take, as IDEAS ONLY, ranked

| # | Idea | Source | Contract it keeps | Contract it breaks or must respect | Must-fail to write |
|---|---|---|---|---|---|
| 1 | Reserve view A's low address room at process start, before driver and host allocations, so route 1's "185 MiB below 4 GiB" U_Lim becomes a startup check | 3.2 | PB-14 (whole span below 4 GiB; add the >= 16 MiB floor they lack), PB-6 (one allocation for view A) | If used for the TITLE's reservation: the title's heap address changes (SILENT, C8): off by default, count, sign-off. For view A alone it is not title-visible. Do NOT reproduce their give-back (C5) | a view A reservation that straddles 4 GiB or is under 16 MiB is refused; startup without room fails closed to copy, loudly |
| 2 | Reorder only fresh section slices at map time so the 32-bit reservation is one in-order stretch, letting view A be one heap | 3.3 | PB-1/PB-2 (identity becomes literally section offset), PB-6, PB-11 (falls back when not one section) | PB-4: a swap must never touch a slice that was mapped, written, or reached by a kernel-path write; "fresh" by commit bit alone is U_Lim | a slice written through another view or by a file-read path is never swapped; a non-fresh swap attempt is counted and refused |
| 3 | After a direct landing: take the write-watch asking first, then byte-compare title bytes against the card copy, and stamp equal blocks at THAT asking; count every skip reason | 3.4 | PB-13 (landed vs title bytes, byte compare), PB-12 (no loss: stamp never later than the asking), PB-18 snapshot-recheck order (arm before read) | Must stay byte compare (not hash). The stamp must be the asking number, never "now" | a title store injected between the asking and the compare is re-sent by the next refresh; a store injected before the asking with a different value is left to the refresh; road positive: the "same" counter is non-zero only when landings exist |
| 4 | Retry a failed write-watch asking trimmed to the allocation's tail when the rounded range runs into free space | 3.5 | PB-22 (asking coverage), PB-11 (otherwise fail closed) | none | an allocation not a multiple of 64 KiB has its last byte's write seen; a tail followed by another allocation still fails closed |
| 5 | Indexed containment for the standing asking (prefix-max of ends), with randomized equivalence tests | 3.6 | PB-22 semantics unchanged | none (performance only) | equivalence against the linear scan over random sets |

What we should NOT take, and why:
- ANY code, tables, scripts or text. Policy: reference material is ideas only. The XCL allowance is
  XCL-specific. Vael is 90% our own upstream lineage (circular), and its unique 10% has unknown origin
  under a squashed anonymous history.
- The live-read in-place model as shipped (`port.rs`). It is the PB-18 FAIL configuration and carries
  none of our (a)/(b)/(c) admission. Our PORT1 series already supersedes it.
- Clipping by GPU-RO records as maintained here (C4). If we ever key copy-back on GPU-RO, the record must
  be keyed by allocation identity and generation (PB-4), not by merged address intervals.
- The low pool's give-back and coalesce logic (C5, C6), and serving the title's own reservation from a
  pool by default (C8).
- Default-on switches (C9). Our rule is off by default with a byte-identical old path.
- Barrier deferral and raster-order omission (3.9). These change GPU sync semantics by static analysis,
  are outside zero copy, and would need their own contract.
- `bcpack-tables.bin`: the repo itself says its licence does not cover it, and its origin is U_Lim.
- The mod menu, memory discovery and dump machinery, the title-id save scripts, and the unverified
  download script: exposure with no relevance.

## 6. What I could not establish (U_Lim)

- U_Lim: who maintains Vael, and whether it is a re-upload of a fork we do not hold. 83 files and about
  27,400 lines have no counterpart in our refs. "VAEL" in this note means "not in any ref we hold", not
  proven original.
- U_Lim: the exact parent commit. 69e7e009e is the closest tree among our refs (169 identical files,
  90.2% line coverage), not a proven ancestor.
- U_Lim: whether the port open (C2) ever succeeded on their card. No run logs, and the bench runner is
  missing.
- U_Lim: why `give_back` fails on its tested path (C5). The offline spec mirror has no
  MEM_PRESERVE_PLACEHOLDER page.
- U_Lim: whether the host accepts MEM_WRITE_WATCH together with MEM_REPLACE_PLACEHOLDER for pool-served
  non-placeholder allocations (`low.rs:147-159`). Their test implies it does for one small case.
- U_Lim: reachability of C4 on the title (adjacent GPU-RO allocations, a whole-allocation free of the
  second, then a fixed-address reallocation without graphics bits).
- U_Lim: what the console means by a protection with no graphics bits (GPU-writable or unchanged). Not
  stated here without kit citation; our contract's GPU-RO meaning stands.
- U_Lim: whether `arrange`'s commit-bit freshness covers kernel-path writes into a slice through another
  view.
- U_Lim: the origin and licence of `bcpack-tables.bin`.
- U_Lim: every performance figure in README/TODO (THEIRS, RTX 5060 8 GB, i7-12700KF, own frame count).
  None is a prize on our RTX 5080 bar.
- U_Lim: whether their two-queue routing (`crates/vael-gpu/src/queue/route.rs:9-40`) keeps our own
  steps (copy-ups, landings) ordered before title reads on the other queue. TODO.md recommends the
  one-queue setting anyway.
- No H_Lim was found or claimed. PB-13 (GPU DMA sets no CPU dirty bit) remains our only H_Lim. Nothing
  above is declared impossible.
