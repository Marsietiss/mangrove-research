# COPYBACK-SRE-1: one canonical backing, many views (the coherence-traffic redesign)

Design on paper (no cargo, no game, no commit). Input: `COPYBACK-WHY-1.md` (read-only, build-texcam
HEAD 604a25b00, live run 20261203-162631). Code lines below were re-read in `build-texcam`
(the graph snapshot `docs/graph/src-current` is behind that HEAD; every site was confirmed in the
worktree). User framing (WORKBOARD 16:5x): the 70.6 MB/frame is INTERNAL COHERENCE TRAFFIC between
our own redundant representations of title memory, not title-requested readback. Target: one
canonical backing with many views (one room, several doors), instead of several backings kept in step.

Sources used (per CLAUDE.md holy-grail rule): graphify-code (`explain unified_pieces`, callers/callees
confirmed in worktree), graphify-notes (copy-back / [#3838](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/3838) / one-home community: MAX-UNIFIEDBACK-1 sec 6,
the 11-30 first-reader ONE-HOME count, the 04:4x user one-home-per-page confirmation), the contracts
`docs/contracts/` LD + MEM + CP (kit 10.0.26100.9661, own words, M8 review 12-01), `zc-docs/docs/zero-copy-*`
(measured-2026-12-03, open-problems, graveyard), WORKBOARD tail + topic grep, MAX-MORNING handoff.
Exa NOT used: every question here is about our own code, our own log and the console contract, which
the graph, the contracts and the worktree answer; no driver/D3D12 behaviour was guessed (the one
D3D12 fact used, CopyBufferRegion between card resources, is already in our fetch path, host.rs:10507).
Kit NOT re-opened: the LD/MEM/CP axioms cited are the checked paraphrases in `docs/contracts/`.

Labels: KIT = a contract axiom (kit-cited); MEASURED = a number from run 162631; CODE = read in the
worktree; DERIVED = arithmetic on measured numbers; GUESS = not established. Limitation classes per
CLAUDE.md: H_Lim (proven hardware), I_Lim (our implementation), U_Lim (not yet understood). Default
I_Lim/U_Lim; nothing here is declared hardware-impossible.

---

## 0. The correction that governs every verdict (MEASURED + CODE)

The "unified memory per frame" line is DECLARATION accounting, not bytes moved (COPYBACK-WHY-1 sec 0):
declared wc 17-23 GB/frame, cpu-only 236.41 MB, alias 41.84 MB are ranges re-declared per dispatch
(`gpu_writes` shadow.rs:6597 per unordered-access declaration; `unified_pieces` shadow.rs:6762 counts
every piece every call; dedupe at `writing` shadow.rs:6876 is downstream of the counters). Real bytes:
**30.6 MB sent up** (28.8 MB whole sends to card copies with writes left), **2.0 MB fetched**,
**0.2 MB put** into title memory, 1.48 MB texture read-back. Copy-back is NOT frame-critical in that run
(settles 0.1/frame, 0.3 ms; relay lands beside prep; frame is prep-bound 21.9-26.7 ms). So:

- The real targets are the **whole sends (PC->card, copy-UP)** and the **alias guard's second card copy
  refreshed from title memory**, not the 0.2 MB put.
- A MB cut on the relay's landing is thread-summed, not automatically frame ms (measured-2026-12-03:111
  "hidden cost"; memory: Coz cannot speed card-bound waits; compare correct work against correct work).
- No ms/FPS extrapolation from run 162631 (idle cinematic camera drift + memory pressure; board 16:4x VOID).

Two canonical backings exist today, by direction (CODE):
- **CPU-observable bytes:** title memory is canonical (the console's one copy, LD-A1). Our card copies
  refresh FROM it (copy_now_one shadow.rs:8634, `copy_mapped` from `start` = title address).
- **GPU-written bytes left on the card (unified_back=1):** the card resource is canonical; title memory
  is stale until a landing. The alias guard forces a landing to make title memory current again before
  the second copy refreshes from it (memclass.rs:42-44, [#3838](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/3838)).

The redundancy is that we keep BOTH backings in step by moving bytes, instead of making them views of
one backing. Every verdict below names which backing a representation serves and whether the console
requires it or only our architecture does.

---

## 1. Inventory of representations of a title range

Verdict: SHARE (consumers use one physical backing via views) / RETAIN (genuinely distinct, sync made
selective) / ELIMINATE (representation removed). Label: CONSOLE (name the rule) vs OURS (I_Lim) vs
UNKNOWN (U_Lim + the count that settles it). "Bytes/frame" is MEASURED real movement unless marked decl.

| # | Representation | Where (code) | Who writes | Who reads | Bytes/frame | Verdict | Console vs ours |
|---|---|---|---|---|---|---|---|
| R1 | **Title memory** (the title's CPU bytes; host section/VirtualAlloc2 views) | xmem.rs:133/2275; memclass class record | title CPU; our landings (put 0.2 MB) | title CPU; our refresh reads (copy-UP source) | 0.2 MB put (MEASURED) | **SHARE** (canonical for CPU-observable bytes; the goal is GPU stores land here in place, LD-A1) | **CONSOLE** LD-A1 (one copy, in place), MEM-A16 (all addresses same bytes) |
| R2 | **Card side of a card copy** (`card.staging`, D3D12 resource) | shadow.rs:9023 card_sides; cards() | upload from R3; shader stores | shaders; fetch CopyBufferRegion (host.rs:10507); card compare | part of 30.6 MB sent up | **SHARE** (canonical for GPU-written bytes under unified_back; alias views should point here, not at a second backing) | **OURS I_Lim** as a SEPARATE backing from R1 (console: same pages, LD-A1). A D3D12 resource is required by our host API (I_Lim, not console) |
| R3 | **CPU-side mirror of a card copy** (`Shadow.data`, PC memory; `card_held`) | shadow.rs:8999 card_data, 9005 card_held | refresh from R1 (copy_now_one:8655 / take_now:8544) | upload to R2; the changed-dword compare `word_runs` (take_now:8551); upcheck | staging for 30.6 MB up | **RETAIN as upload staging; ELIMINATE as the changed-dword compare baseline** (it is stale vs R2, the reset bug) | **OURS I_Lim** (console has one copy; the mirror exists because our card copies upload from PC memory). Its role as compare baseline is the I_Lim that loses resets |
| R4 | **Aliased second host copy** overlapping the range (the alias guard's "another copy holds them") | others_hold shadow.rs:10848 (BUFFERS/LOOSE); unified_shared:6845 | its own refresh FROM R1 (copy_now_one) | its own card side / CPU readers | 41.84 MB decl (MEASURED); real fetch/put share UNCOUNTED | **SHARE** (one holder per physical page, MEM-A16; the second copy becomes a view of R2, or card-to-card) | overlap **CONSOLE** MEM-A16 (title maps pages at many addresses); the SEPARATE BACKING + refresh-from-R1 round trip **OURS I_Lim** |
| R5 | **Flight "before" snapshot / hash** (card copies: GPU hash buffer `card.before`; PC copies: `Shadow.before`/pending) | shadow.rs:6864 writing, 9042 card_make_before; host/flight.rs capture | captured before the flight's lists run | card compare (after vs before) to find shader writes; landing merge | hash bytes (compact), not a full copy | **RETAIN** (temporal snapshot, genuinely distinct from a spatial redundant copy; sync already selective: only declared ranges) | **OURS I_Lim** (console one copy, no snapshot; this is how we detect shader writes without in-place GPU stores). LD-A17 flight-end capture is the exact form |
| R6 | **Landing / fetch staging arena** (`RelayFetch` buffer, CopyBufferRegion destination) | host.rs:10507-10510 relay_card_back | card->arena DMA | merge into R1 (relay_merge / land) | 2.0 MB fetched (MEASURED) | **RETAIN** (transient DMA staging, not a persistent redundant representation; ELIMINATE only via in-place L0 landing, the separate zero-copy substrate) | **OURS I_Lim** (our fetch path; console lands in place, LD-A1) |
| R7 | **cpu-only range + its GPU-writable alias** (class CPU_ONLY: no GPU bits, GPU reaches via another mapping) | memclass.rs:25-26, of_protection:87; leaves:499 (always back) | GPU writes through the alias; CPU writes through the cpu-only address | title CPU reads what it wrote; our copy-back | 236.41 MB decl (MEASURED); real put share UNCOUNTED; title reads 0.00 observed | **SHARE** (one holder per physical page: GPU writes the alias, CPU reads the cpu-only address, same bytes MEM-A16); copy-back gated by a read census | same-bytes **CONSOLE** MEM-A16; the class-rule copy-back **OURS I_Lim**, whether the title reads it **U_Lim** (C4 settles) |
| R8 | **Texture read-back staging** (texback) | texback.rs:405 land, host.rs:8309 read_backs_but | card->staging untiling | merge into R1 | 1.48 MB (MEASURED), 0.32 ms | **RETAIN** (transient; skip unread kinds only with a read watch, LD-A23) | **OURS I_Lim** (console texture writes are in place); layout CONSOLE LD-A23 |
| R9 | **In-place / L0 ring** (card writes title memory directly, the SHARE target already partly built) | inplace.rs; send.rs l0_runs | GPU stores in place | title CPU directly | 3.9 MB/frame direct (MEASURED run 070512) | **SHARE** (this IS one canonical backing; extend it, do not duplicate) | **CONSOLE** LD-A1. Correctness open: PB-23 flight snapshot / RING-PUTBACK-1 lost writes (U_Lim/I_Lim, separate substrate work) |

Notes on the verdicts:
- R3 is the pivot of the whole-send problem: it is a legitimate upload staging buffer, but using its
  stale bytes as the changed-dword compare baseline is what loses resets (sec 2A). ELIMINATE that ROLE,
  not the buffer.
- R4/R7 are the same physical-page aliasing problem (MEM-A16): the title legitimately maps one page at
  many addresses; our architecture gives each address its own backing and keeps them in step by copying.
  SHARE = one holder per page. The 11-30 first-reader count judged "ONE HOME dead in its first form" for
  SKIPPING landing (refusals were echo 42% / overwritten-unread 50%, other-copy only 1%); that is a
  different question from UNIFYING THE BACKING (the 04:4x user-confirmed one-home-per-page direction,
  ZEROCOPY-SECTION-HOLDER-2). Do not conflate them: skipping a landing needs a read census; unifying a
  backing needs MEM-A16 views + write tracking across views.
- R5/R6/R8 are RETAIN: they are temporal snapshots or transient DMA staging, not redundant spatial
  backings. Making their sync selective is already largely done (declared ranges only). They are not
  the coherence-traffic target.

---

## 2. The top two SHARE designs

### 2A. Whole sends (28.8 MB/frame, copy-UP) -> reset-safe changed-dword send

**Today (CODE).** `take_now` shadow.rs:8516-8519 takes the changed-dword path (`word_runs`) only when
`changes_only || send_changed() || (ub_left && UNIFIED_KEEP_STORES.on())`. With keep_stores=0 (default)
and ub_left, that is false, so `copy_as` -> `copy_now_one` copies title memory whole into R3 and marks
it to go up whole over what shaders left on R2, counted `card_whole_over_left` (shadow.rs:8669,
memclass.rs:842). `resend` (shadow.rs:8767) also sends whole. MEASURED: 219.8 runs, 28798 KB; title-changed
runs 0.0 (the compare found no title changes in those copies this frame).

**Why whole is the safe default (CODE + KIT + MEASURED).** keep_stores=1 compares title bytes against
R3 (`word_runs(at, held, title)`, held = R3 = `Shadow.data`). R3 is stale vs R2: under unified_back the
shader's write stays on R2 and is never landed into R3 or R1. When the title RESETS a dword to a value
R3 already holds (a counter set to 0 again, the value before the shader incremented it on R2),
`word_runs` finds no diff, nothing is sent, and R2 keeps the shader's value. The GPU appends on top of
last frame's count: the growing mesh dispatches (run 20261130-144357, MAX-UNIFIEDBACK-1 sec 6.1/6.3).
Objective signature: indirect mesh largest group count rises within each keep_stores=1 phase
(10k-32k) and drops at 0 (<=425). The canary already exists: `INDIRECT_LARGEST` memclass.rs:834,
printed on the unified line. This is a CONSOLE-semantics failure: CP-A25 / LD-A16 (title bytes win; a
refresh must not undo a title write), MEM-A27 for cached-garlic. The whole send is our I_Lim safe
default; the changed-dword alternative as written is a known correctness bug (judged broken picture).

**The SHARE design (make R2 the compare baseline, not R3).** The reset is lost only because the compare
baseline (R3) is stale. Make the baseline current with the card's bytes, then changed-dword is reset-safe:

- **A1 (narrow fetch of written pages, recommended count-first candidate).** For every page the title
  wrote in a card copy with writes left, fetch R2's current bytes for that page's LEFT pieces into R3
  (the CPU mirror) BEFORE the refresh, then `word_runs(title vs R3-now-card-current)` detects the reset
  (title 0 vs card 5 -> diff -> send 0). This is MAX-UNIFIEDBACK-1 sec 6.6(c). It reuses the existing
  fetch (host.rs:10507 CopyBufferRegion card->arena) and merge. Crucially the fetch lands into R3, NOT
  into R1 (title memory), so it does not create the RING-PUTBACK-1 lost-write (stale card bytes over
  newer title writes). Since title-changed runs were 0.0 (MEASURED), the fetch is ~0 bytes most frames:
  the prize is removing the 28.8 MB whole send, replaced by a near-zero changed-dword send plus a tiny
  written-page fetch.
  - Contract map: CP-A25/LD-A16 title-wins KEPT (the reset now reaches R2); LD-A1 freedom (where bytes
    live is ours) SILENT on the mechanism = I_Lim; LD-A11/MEM-A26 (WC CPU reads) kept because R1 is not
    touched by the fetch (no new stale title bytes); LD-A17 (fetch ordered only by its flight's fence)
    is the hazard to keep (see data-loss). MEM-A16 not engaged (R3 is our mirror, not a title address).
  - Cost: a per-written-page fetch + compare. DERIVED upper bound ~5 ms prep copies (11 ms x 28.8/60),
    but the real prize is the whole-send bytes removed; the fetch adds back a small declared copy-back.
    Net ms UNMEASURED (GUESS), needs a matched-draws A/B with the picture gate.
- **A2 (GPU-side selective send, alternative).** Upload title bytes to staging, GPU-compare against R2,
  copy only differing dwords card-side. Keeps R3 stale but R2 correct. No CPU fetch. Contract CP-A20
  (GPU-timeline copy in queue order). More complex (a compare/copy pass), ordering vs shaders is the
  hazard. Park behind A1 unless A1's fetch proves costly.

**Data-loss sequences to fear (each with a must-fail):**
1. **keep_stores=1 lost reset** (the growing mesh): title resets to a value R3 holds -> never sent.
   Must-fail: `a_counter_reset_reaches_the_card_only_without_keep_stores` (exists, MAX-UNIFIEDBACK-1
   sec 7) extended to the A1 baseline: with A1 the reset MUST reach R2; positive control = the old
   keep_stores=1 path MUST lose it (count 3 after 3 frames vs 1). Game canary: INDIRECT_LARGEST <= ~425
   under A1, tens of thousands under keep_stores=1.
2. **RING-PUTBACK-1 lost title write:** if the A1 fetch lands into R1 instead of R3, stale card bytes
   overwrite newer title writes (MEM-7/PB-23). Must-fail: a title write made after the flight's submit
   survives the fetch (the fetch touches R3 only; assert R1 unchanged).
3. **LD-A17 fetch under flights:** fetching the LIVE R2 reads later flights' bytes; landing them under
   flight N's fence is wrong. Must-fail: with N+1 in flight, N's fetch never stores a byte only N+1 wrote
   (use the flight-end capture or order the fetch behind N's fence; `a_landing_fetches_the_newest_end_it_has`
   host/flight.rs:672 family).
4. **Title-wins overreach:** the send must not overwrite a dword the CARD changed but the title did not.
   Must-fail: a shader-written dword with no title change stays on R2 (the changed-dword send touches
   only title-changed dwords; `the_merge_stores_only_what_the_card_changed` shadow.rs:1683 family,
   opposite direction).

**Reachability / vacuous-zero (CONDUCTOR).** A1's mechanism must EXECUTE on the shipping config
(unified_back=1, keep_stores=0, wc_pieces=2, alias=1). The count C1 proves the whole-send paths are all
counted (no bypass); the reset canary is a TEST that fires in the default config, not only under
cfg!(test). A "title-changed runs 0.0" zero must distinguish no-changes from no-observation: C1's
positive control injects a known title change and asserts it is counted.

### 2B. Alias guard's second card copy (41.84 MB decl) -> card-to-card or one holder

**Today (CODE).** `unified_pieces` shadow.rs:6790-6798: a piece left on the card (`!back`), not GPU_RO,
is forced back if `title_read(a,b)` (LINE[3]) or `unified_shared(a,b)` (LINE[2], the alias guard).
`unified_shared` shadow.rs:6845-6854 with alias_rule=1 (default) = `self.len < alias_max() (1 MiB) &&
others_hold(id,a,b) != Some(false)`. `others_hold` shadow.rs:10848-10861 scans BUFFERS (256 entries) and
LOOSE for another Shadow overlapping the range; a busy table returns None, and `!= Some(false)` treats
None as shared (conservative copy-back). So the 41.84 MB is wc pieces of copies under 1 MiB overlapping
another live copy (or whose overlap check could not read the tables).

**Why another copy forces a title-memory write (CODE + doc).** memclass.rs:42-44: "a piece another host
copy holds is copied back (that copy is refreshed from title memory; faces' skinning data went stale
without it, [#3838](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/3838))". The second copy's refresh (copy_now_one shadow.rs:8634, `copy_mapped` from `start`
= title address) reads R1. If shader writes stay only on the first copy's R2 (unified_back leaves them),
R1 is stale, so the second copy uploads stale bytes and its card side loses the shader writes. The guard
forces the landing so R1 is current before the second refresh. This is the [#3838](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/3838) faces-skinning fix.

**The SHARE design.** Remove the R1 round trip by serving the second copy from the backing that holds
the writes:
- **B1 (card-to-card, if the second copy is carded).** Refresh the second copy's R2 from the FIRST
  copy's R2 (CopyBufferRegion card->card) instead of from R1. The fetch path already does card->arena
  (host.rs:10507); card->card is the same primitive. Contract: MEM-A16 (every address shows the same
  bytes at every observable moment) KEPT if the title's CPU reads are still served; LD-A1 freedom
  (where bytes live is ours) SILENT on the mechanism = I_Lim. Feasibility depends on the second copy
  being carded: a plain PC-memory host copy cannot be written by the GPU unless its buffer is
  card-visible. C2 counts how many overlaps are card-to-card vs host.
- **B2 (one holder per physical page, the section-holder direction).** Unify overlapping views into one
  card resource with placed/aliased views (MEM-A16); the second "copy" becomes a view of the first's
  backing, no second refresh at all. Contract: MEM-A16/A17 (one cache mode per page), MEM-A22
  (page-mapping copy), MEM-A15 (view protection follows the reservation; today VIOLATES, xmem.rs:2275
  maps every view read-write). This is the 04:4x user-confirmed one-home-per-page direction
  (ZEROCOPY-SECTION-HOLDER-2). Heavier: needs write tracking across views (WT-A9) and the host-view
  protection fix.

**Data-loss sequences to fear (each with a must-fail):**
1. **[#3838](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/3838) stale skinning** (drop the guard without changing the refresh source): the second copy
   refreshes stale R1 bytes, its card side loses the first's shader writes. Must-fail: a shader write on
   copy1's R2, then copy2 refreshes; copy2's R2 MUST show the write. Positive control: with the guard
   dropped and the refresh source UNCHANGED, this test MUST fail (the skinning reproducer).
2. **MEM-A16 violation:** two addresses of one page show different bytes at an observable moment.
   Must-fail: a write through one address reads through every other (`physical_pages_map_alias_and_unmap`
   xmem.rs:2892, `pages_mapped_again_hold_what_they_held` :3375 family) under B1/B2.
3. **LD-A11 / MEM-A26 WC CPU read:** the title reads the second copy's WC range after a GPU write; B1/B2
   leave R1 stale, so a CPU read must fault-in or land-before-read. Must-fail: a title CPU read of a
   left WC piece sees the card's bytes (`a_lazy_landing_is_put_in_title_memory_when_the_cpu_reads_it`
   shadow.rs:8271 family). Note unified_back=1 itself VIOLATES LD-A11 when on (LD.md:99); the alias guard
   narrows the violation surface, B1/B2 must not widen it.
4. **G-11 fallback releases without copying out:** any B2 fallback that releases a unified sub-region
   must copy live bytes out first (the in-tree let-go/copy-out/release-with-preserve/re-map sequence).
   Must-fail: a release with live guest bytes loses them.
5. **LD-A17 card-to-card under flights:** B1's card->card copy reads the first R2 ordered only by its
   fence; later flights' bytes must not land under a wrong fence. Same must-fail as 2A.3.

**Reachability / vacuous-zero.** B1's mechanism executes only when the second copy is carded; C2 must
show that population is non-zero in the DEFAULT config (alias=1, unified_back=1), else B1 is inert
(G-9's lesson: a serve path that never matches is inert as written). The alias-guard fetch/put split C3
must distinguish "alias-guarded pieces fetched 0" (no events) from "the side-table was never populated"
(no observer): positive control forces an alias-guarded piece and asserts it appears in the fetch split.

---

## 3. The COUNT stage to build first (count only, off byte-identical, one commit)

Reuse the existing count infrastructure, do not reinvent it:
- `blockcount.rs` (VICTORY_BLOCK_COUNT, count-only, off default) ALREADY does copy-back at FETCH
  granularity per block AND class (header lines 26-29), copy-up across six PREPARING sites, and joins
  COPY_BACK / COPY_BACK_WAIT. So lever 3's "split put/fetch by class" is largely BUILT.
- `memclass.rs` LINE[0..7] / BYTES[3][7] counters + the unified line (875-913), INDIRECT_LARGEST canary (834).
- `probe/class.rs` (VICTORY_READER_PROBE_CLASS, test-only) counts TITLE CPU reads by class (wc,gpu_ro
  today); `readcensus.rs` counts OUR reads (not the title's), so it does NOT answer lever 3's U_Lim.

New switch `VICTORY_COHERENCE_COUNT` (launch_var, default 0, off = one OnceLock read per hook, no clock,
no alloc, no atomic, no kernel call, no lock; ON = CPU overhead only, self-cost printed and subtracted,
output BYTES byte-identical). Alternatively extend VICTORY_BLOCK_COUNT=3 to keep one count arm. Four
counters, each with a positive control and a must-fail, each naming the log line that answers a verdict:

**C1. Whole-send bytes by reason (lever 1 prize + coverage).**
- What: split `card_whole_over_left` (memclass.rs:842, LINE[6]/[7]) into reasons {RefreshWhole,
  Resend, LandingUnnoted, UpdateFreeWhole}. The funnel is `copy_now_one` shadow.rs:8669, reached by:
  normal refresh (take_now:8524 copy_as), `update_free` whole (shadow.rs:8211 copy_as), `take_landed_in`
  un-noted runs (shadow.rs:8416/8427 copy_as); plus `resend` shadow.rs:8767 (direct). Count the reason at
  the OUTER sites (pass a reason tag into copy_now_one's counter call, or count at update_free:8211 /
  take_landed_in:8416/8427 / resend:8767 and the refresh caller) so each whole-send path is attributed.
- Where: memclass.rs:842 (add reason param + LINE[8..11]); shadow.rs:8669/8767/8211/8416/8427.
- Coverage control (must-fail): sum of reasons == LINE[7] total; inject a whole send through each path
  and assert it is counted. A bypassing path = a coverage hole (the 6.2 gap that build 2 closed; prove
  it stays closed).
- Log line: "unified memory per frame" tail (memclass.rs:891/910) extended: "whole sends by reason:
  refresh R, resend S, landing-unnoted L, update-free U KB".
- Answers: lever 1's prize is the RefreshWhole bucket (the keep_stores=0 whole refresh, ~28.8 MB);
  confirms title-changed runs 0.0 means a reset-safe changed-dword send would send ~nothing. Decides
  whether 2A is worth building.

**C2. Alias overlap kind (lever 2 feasibility, B1 vs B2).**
- What: extend `others_hold` (shadow.rs:10848) to report the other holder's kind: OtherCarded
  (`s.carded()`), OtherHost (PC-memory), Busy (None). Count-only at the guard site shadow.rs:6795:
  new memclass counters alias_carded_bytes/runs, alias_host_bytes/runs, alias_busy_bytes/runs.
- Where: shadow.rs:10848-10861 (return kind), 6795 (count); memclass.rs new LINE slots + print.
- Positive control (must-fail): a forced overlap with a carded second copy increments alias_carded; a
  PC-memory second copy increments alias_host; a busy table increments alias_busy. A zero alias_carded
  must distinguish no-carded-overlaps from the kind never being read.
- Log line: "unified memory per frame" alias split (memclass.rs:889/906): "another copy holds 41.84 MB:
  carded C, host H, busy B".
- Answers: B1 (card-to-card) is feasible iff C dominates; B2 (one holder) is needed iff H dominates.
  This is the count COPYBACK-WHY-1 sec 6 said was missing ("others_hold returns a bool, not the kind").

**C3. Alias-guarded fetch/put/compare share (lever 2 REAL prize vs declaration).**
- What: a per-shadow alias-guarded range side-table in blockcount (count-only state behind the switch,
  cleared per frame), populated at `unified_pieces` shadow.rs:6795 when `unified_shared` fires: record
  (shadow_ptr, a, b). At fetch (host.rs:10549 CARD_STATS[3]/[4] loop over pieces), put (host.rs:10649
  COPY_BACK[1]), and compare (host.rs:10360 CARD_STATS[2]), check the piece's range against the
  side-table -> split alias-guarded vs not. No production struct change (Step/flight/CardPlan untouched);
  all attribution lives in blockcount.
- Where: shadow.rs:6795 (populate); host.rs:10549/10649/10360 (read); blockcount.rs (table + split rows).
- Ordering/reachability: declaration (submit) precedes the flight's landing (fetch), so the table is
  populated before it is read; ranges are joined per shadow but the intersection check survives joining.
  Concurrency: the table is behind blockcount's existing Mutex (FETCH_ROWS pattern); the submitting
  thread writes, the relay/landing thread reads.
- Positive control (must-fail): force an alias-guarded piece, assert it appears in the fetch/put split;
  a zero alias-guarded fetch must distinguish no-events from an unpopulated table (the vacuous-zero rule).
- Log line: "block-count per frame" (blockcount.rs:1054) extended: "fetch/put/compare alias-guarded:
  F MB / P MB / C pieces of total".
- Answers: the REAL ms prize of lever 2 (a share of the 1.6-2.6 ms fetch + merge), vs the 41.84 MB
  declaration. If alias-guarded fetch/put ~0, lever 2 is declaration-only (no real prize) and is
  deprioritized below lever 1. Settles COPYBACK-WHY-1 sec 6 "real fetch/put share UNCOUNTED".

**C4. cpu-only reader probe by class (lever 3 U_Lim).**
- What: extend `probe/class.rs` VICTORY_READER_PROBE_CLASS to `cpu_only` (today wc,gpu_ro). It makes
  pages inaccessible for a second and counts TITLE CPU reads (Origin::Title) of never-written pages,
  distinguishing the title's own reads from our readers. Pair with blockcount's existing per-class
  fetch/put to give the real cpu-only put share.
- Where: probe/class.rs (class filter + cpu_only kind); blockcount per-class rows (already exist).
- Positive control (must-fail): a known-read wc page MUST fire the probe (prove the observer is armed);
  a cpu-only zero-read result must distinguish no-reads from no-observation (the probe armed and the
  pages committed/plain-RW/not-guard-protected, per its header). Run over two scenes + driving, not the
  menu (the first census sat in the menu, 11 draws/frame, measured-2026-12-03 sec 5).
- Log line: probe summary (target `victory_gpu::probe`, name it in VICTORY_LOG or the whitelist discards
  it, measured-2026-12-03 sec 5) "cpu-only: title reads R of N pages"; block-count "cpu-only fetch F / put P MB".
- Answers: if the title reads cpu-only ranges (R>0) -> RETAIN copy-back (LD-A11/MEM-A26, not GPU_RO so
  LD-A12/MEM-A29 do not exempt); if R=0 over two scenes + driving with the probe armed -> SHARE/skip
  candidate under LD-A3 freedom (never land unobserved) + MEM-A16 for the alias. U_Lim until then.

**Count-stage rules (CONDUCTOR).** One commit, behind VICTORY_COHERENCE_COUNT (or BLOCK_COUNT=3), off =
byte-identical old path. Each counter has a positive control that fires in the SHIPPING/DEFAULT config
(unified_back=1, keep_stores=0, alias=1), not only cfg!(test). Each zero distinguishes no-events from
no-observer. No behaviour change: no guard removal, no refresh-source change, no send change, no
GetWriteWatch call added. Do NOT re-run keep_stores=1 (judged broken picture); the reset canary is a unit
test, not a game arm. The count run is at the shop front (-2029.14,-5326.99,5.98,0) noon 256 lists
data-9376 (memory: measurement-spot), with the camera held (the 162631 idle-cinematic drift VOIDed that
arm), recorder on, GAME-LOCK, stop when answered. Independent review of the diff before any run; MAX
reads the diff before the count run.

---

## 4. What this design does NOT claim

- No ms/FPS prize is banked. Every ms figure is DERIVED upper bound or GUESS; the count run gives real
  bytes, and only a matched-draws A/B with the picture gate (both arms correctly rendered) gives frame ms.
- Nothing is declared hardware-impossible. The whole-send round trip and the alias refresh-from-title
  are I_Lim (our architecture); whether the title reads cpu-only ranges is U_Lim (C4 settles); the
  reset-safe send and card-to-card/one-holder are unproven designs (I_Lim mechanisms, not H_Lim walls).
- R9 (in-place L0) correctness (PB-23 flight snapshot, RING-PUTBACK-1 lost writes) is the separate
  zero-copy substrate work; this design does not depend on it and does not reopen it.
- The SHARE designs (2A/2B) are NOT built and NOT refuted yet. Per CONDUCTOR they need two independent
  Sonnet refutes (contract/data-loss lens; cost/evidence/must-fail lens) before any behaviour stage.
  Only the COUNT stage (sec 3) is proposed to build first.

## 5. Sources / what was not checked

- Used: graphify-code (explain unified_pieces; callers submit/gpu_writes/what_another_copy_holds_comes_back),
  graphify-notes ([#3838](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/3838) / one-home / keep_stores community), contracts LD/MEM/CP (kit 10.0.26100.9661),
  zc-docs measured/open-problems/graveyard, WORKBOARD tail + grep, MAX-MORNING, build-texcam worktree reads.
- Exa not used (own code/log/contract questions only). Kit not re-opened (checked paraphrases in docs/contracts).
- Not checked: the real fetch/put/compare share of alias-guarded and cpu-only pieces (C3/C4 build it);
  whether each alias second copy is carded or host (C2 builds it); reset-safe send correctness under
  concurrent title writes / flights (2A must-fail tests, not yet run); card-to-card correctness under
  flights (2B.5); the cpu-only read census (C4). Nothing built, run, committed or pushed.