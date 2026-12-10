# COPYBACK-WHY-1: what the copy-back figures are, and what could shrink them

Read-only research (no cargo, no game, no commit). Code: `build-texcam` HEAD 604a25b00 (lines read in
the worktree, not the graph snapshot e8b0eae95). Sources used: graphify-notes (copy-back / cpu-only
community), graphify-code sites confirmed by worktree reads, `docs/contracts/` MEM + LD (kit
10.0.26100.9661, own words), `zc-docs/docs/zero-copy-*`, WORKBOARD tail + grep, and the live log
`rel045-dev2-check\cause-split\bvh-runs\20261203-162631-mangrove-series-s-play\victory.log` (ANSI
stripped). Exa not used: every question is about our own code and our own log, which the graph,
the contracts and the worktree answer; no driver/D3D12 behaviour was guessed. Kit not re-opened:
the MEM/LD axioms below are the checked paraphrases in `docs/contracts/` (M8 review, 12-01).

Labels: MEASURED = a number from the live log; CODE = read in the worktree; DERIVED = arithmetic on
measured numbers; GUESS = not established. Limitation classes per CLAUDE.md: H_Lim / I_Lim / U_Lim.

## 0. Live anchor (MEASURED, run 20261203-162631, in world after 14:31Z)

| line (timestamp Z) | figures |
|---|---|
| frame 14:33:21.885660 | 37.6 ms/frame, 21.9 preparing (copies 11.0 ms 59.7 MB, textures 0.0 ms 22.9 MB), 1.5 GPU, **3.0 copying back 0.2 MB**, 6306 draws |
| frame 14:33:32.040700 | 41.0 ms/frame, 26.7 preparing (copies 13.2 ms 67.8 MB), 2.5 GPU, **3.4 copying back 0.2 MB**, 6734 draws |
| relay 14:33:32.040506 | 20.0 flights in 14.0 landings; **23.7 ms waiting for the card with nothing to land**, **2.0 ms fetches**, **6.3 ms landing in all** |
| unified 14:33:21.885507 | unified_back=1, keep_stores=0, noncoherent=0, wc_pieces=2, floor 1024 B, alias=1 below 1048576 B, read blocks none. declared wc 23625.99 MB, noncoherent 1154.22, gpu-ro 311.43, **cpu-only 236.41**. copied back **wc 41.87, coherent 0.54, cpu-only 236.41**. 1618 of 2419 ranges left whole. **another copy holds 41.84 MB**, title seen reading 0.00 MB. title-changed runs 0.0. PC-memory whole 0.00 MB. **219.8 runs, 28798 KB sent whole to card copies with writes left** |
| card copies 14:33:47.325429 | 3462 copies 978 MB; per frame **30.6 MB sent up in 280 ranges, 475 pieces compared on the card, 126 fetched (2.0 MB)**, 10.2 more waits (1.6 ms) |
| texback 14:33:47.325442 | 7.9 read-backs in 0.32 ms, 1.48 MB, dedupe 0, whole 0 |
| settles 14:33:47.325230 | 20.0 submissions in **0.1 settles**, **0.3 ms waiting for the card in them** |

Two facts frame everything below:
1. **The unified line is declaration accounting, not bytes moved.** Declared wc is 17-23 GB/frame
   while only 30.6 MB is sent up and 2.0 MB fetched. The same ranges are re-declared per dispatch
   (CODE: `gpu_writes` shadow.rs:6597 runs per unordered-access declaration; `unified_pieces`
   shadow.rs:6762 counts every piece every call; the snapshot dedupe at shadow.rs:6876 is downstream
   of the counters). Actual bytes put into title memory = **0.2 MB/frame** (frame line), fetched from
   card = **2.0 MB/frame**, texture read-backs = **1.48 MB/frame** (MEASURED).
2. **Copy-back is not frame-critical in this run.** The relay lands beside the submitting thread;
   settles = 0.1/frame, 0.3 ms (MEASURED). The frame is prep-bound (21.9-26.7 ms preparing, copies
   11-13 ms). So ms cut from the relay's landing are thread-summed, not automatically frame ms
   (zc-docs zero-copy-measured-2026-12-03.md:111 "hidden cost"; memory: Coz cannot speed card-bound
   waits; compare correct work against correct work).

## 1. "copied back as another copy holds them" (41.84 MB/frame)

**Counter (CODE).** `memclass::guarded(by_alias=true, bytes)` memclass.rs:859-861 adds LINE[2];
printed at memclass.rs:889/906. Called from `unified_pieces` shadow.rs:6794-6796 when a piece would
be left on the card (`!back`), is not GPU_RO, and `self.unified_shared(a,b)` is true.

**Decision (CODE).** `unified_shared` shadow.rs:6845-6854: with `unified_alias=1` (default,
perf.rs:1055) it is `self.len < alias_max() (1 MiB, memclass.rs:459-464) && others_hold(id,a,b) !=
Some(false)`. `others_hold` shadow.rs:10848-10861 scans BUFFERS (256 entries below end) and LOOSE for
another Shadow overlapping the range; a busy table returns None, and `!= Some(false)` treats None as
"shared" (conservative copy-back). So the 41.84 MB is wc pieces of copies under 1 MiB that overlap
another live copy (or whose overlap check could not read the tables).

**Why another copy forces a title-memory write (CODE + doc).** memclass.rs:42-44: "a piece another
host copy holds is copied back (that copy is refreshed from title memory; faces' skinning data went
stale without it, [#3838](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/3838))". The other copy's refresh (CP direction) reads **title memory** into its
CPU side and uploads to its card side (`take_now` shadow.rs:8506 / `copy_now_one` shadow.rs:8634,
`copy_mapped` from `start` = title address). If shader writes stay only on the first copy's card
resource (unified_back leaves them), title memory is stale, so the second copy's refresh uploads
stale bytes and its card side loses the shader writes. The guard forces the landing so title memory
is current before the second refresh. This is the [#3838](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/3838) faces-skinning fix.

**Card-to-card or aliasing (CODE + contract).** The fetch path already does GPU CopyBufferRegion
between card resources and a staging arena (host.rs:10507-10510). Serving the second copy card-to-card
is possible **only when the second copy is also carded** (has a D3D12 resource); a plain PC-memory
host copy cannot be written by the GPU unless its buffer is card-visible. Aliasing one card resource
works when the two copies are views of the same physical pages (MEM-A16), i.e. one holder per page
(the section-pages one-holder / EMUS-1 "one home per byte" direction). Both require changing the
refresh **source** for overlapping ranges from title memory to the card copy that holds the writes,
or unifying the holder. Neither is built.

**Contract class.** The title-memory round trip is **not** a console rule. LD-A1 freedom: "where the
card's bytes live meanwhile is ours, as long as an observer sees A2" (LD.md:55). The obligations are
MEM-A16 (every address of a page shows the same bytes at every observable moment, MEM.md:53/96) and
LD-A11/MEM-A26 (WC GPU-written pages may be read by the title; any postponement must keep fault-in or
land-before-read, LD.md:65, MEM.md:63/106). A card-to-card copy or one aliased holder keeps those if
the title's CPU reads are still served. So the mechanism is **SILENT** (LD-A1) and the round trip is
our **I_Lim**. Note unified_back=1 itself VIOLATES LD-A11 when on (LD.md:99, "not the console's
contract"); the alias guard narrows the violation surface, it does not make the class rule conforming.

**Data-loss risk of dropping the guard without changing the refresh source:** the exact [#3838](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/3838) stale
skinning (the other copy refreshes stale title bytes). HIGH if only the guard is removed.

## 2. "219.8 runs, 28798 KB sent whole to card copies with writes left"

**Counter (CODE).** `memclass::card_whole_over_left(bytes)` memclass.rs:842-845 adds LINE[6] (runs)
and LINE[7] (bytes); printed memclass.rs:891/910-911. Two call sites:
- `copy_now_one` shadow.rs:8665-8669: a **whole refresh** of a card copy (`card.is_some()`) that has
  shader writes left (`ub_left`), i.e. title memory's bytes are copied into the CPU side and marked
  to go up whole over what shaders left on the card.
- `resend` shadow.rs:8765-8767: marked ranges sent whole again (stretchroute RESEND).

**Why whole (CODE + doc).** `unified_keep_stores=0` (default, upstream's way). In `take_now`
shadow.rs:8516-8525 the changed-dword path (`word_runs`) is taken only when `changes_only ||
send_changed || (ub_left && UNIFIED_KEEP_STORES.on())`. With keep_stores=0 and ub_left, that is false,
so the whole `copy_as` path runs and counts here. memclass.rs:48-54: keep_stores=1 sends only the
dwords the title changed, which **loses a reset to a value the copy held before** (the growing mesh
dispatch bug, run 20261130-144357). Whole is the correctness-safe default; its cost is re-sending
~28.8 MB/frame of title bytes over the left shader writes. The live line shows **title-changed runs
0.0** (MEASURED): the compare found no title changes in those copies this frame, so a changed-dword
send would have sent ~nothing, but the reset loss is why it is not the default.

**Direction.** This is copy-UP (refresh), counted in the frame's "copies 11.0 ms 59.7 MB" and the
card-copies "30.6 MB sent up", not in "copying back 0.2 MB". It is caused by unified_back leaving
writes on the card. Contract: CP-A25 / LD-A16 (title bytes win; a landing/refresh must not undo title
writes), MEM-A27 for cached-garlic flush. The whole send is our **I_Lim** safe default; the
changed-dword alternative is a known correctness bug (judged broken picture, PROJECT.md "unified_back
with keep_stores 1 = broken picture").

## 3. cpu-only 236.41 MB "copied back": accounting, not moved bytes

**Where counted (CODE).** `memclass::declared(class, b-a, back)` memclass.rs:847-850 adds
BYTES[0][class] (declared) and BYTES[1][class] (back=true) or BYTES[2][class] (left). Called per piece
at shadow.rs:6799 inside `unified_pieces`. Printed as "copied back [...]" memclass.rs:888/902. It sums
**declared range lengths per declaration**, divided by frames. It is not a readback/fetch size.

**Why cpu-only is always back (CODE).** `leaves` memclass.rs:499-505: Mode::Set leaves a piece only if
`class != UNCACHED && (!keep[class] || class==WC && floor)`. `keep` = `kept_now()` memclass.rs:421-427
= parse of VICTORY_UNIFIED_BACK_CLASSES, default "wc,coherent,cpu-only,unknown" (memclass.rs:33,
parse_kept :430-443). keep[CPU_ONLY]=true → leaves=false → back=true. The class doc memclass.rs:25-26:
"no GPU bits: the GPU reaches the pages only through another mapping of them, and the CPU reads what
it wrote there." So it is a conservative **class rule**, not a measured read.

**What actually moves (MEASURED).** Put into title memory 0.2 MB/frame (COPY_BACK[1], host.rs:7455 /
10649, frame line host.rs:17226). Fetched from card 2.0 MB/frame (COPY_BACK_WAIT[1] host.rs:10555,
card-copies line host.rs:17206-17218). The merge functions compare and put only changed bytes:
`relay_merge` shadow.rs:7087-7139 (first/last_difference vs snapshot, merge_piece, put_changed),
`card_merge_relay` shadow.rs:9270-9323, `land_card` shadow.rs:9444-9508. Ranges are joined per shadow
before the scan (`relay_hand_back` host.rs:7380-7394, join_ranges), so the 236 MB of re-declarations
collapse to a much smaller unique span set; the stable 236.41 across lines (MEASURED) is the same
ranges re-declared each frame. **The 236.41 MB is not moved per frame.**

**Who reads it (MEASURED + U_Lim).** The unified line says "read blocks none" (no
VICTORY_UNIFIED_READ_BLOCKS file) and "as the title was seen reading there 0.00 MB" (LINE[3]=0, the
live `title_read` guard shadow.rs:6791 never fired). So there is **no read-census evidence** the title
reads these cpu-only ranges; the copy-back is purely class-based. CPUONLY-COUNT-RUN-1.md (run
20261203-001312, refresh direction) found the cpu-only site 0x500000000 is driven by SRV descriptor-table
binds (~4900 calls/frame), ~99.8% of sampled refresh bytes unchanged, 0 guard faults yet 20.6 MB
reported written (OPEN U_Lim: the written signal's source). That is the copy-UP side; the copy-back
read census for cpu-only is not established. Contract: cpu-only is not GPU_RO, so LD-A12/MEM-A29 do
**not** exempt it; skipping needs LD-A3 freedom ("landing may be never done for data nobody observes",
LD.md:57) backed by a read census, plus MEM-A16 for the alias the GPU actually writes. Class: **I_Lim**
until a read census proves the ranges unobserved; **U_Lim** on whether the title reads them.

## 4. The 3-4 ms "copying back" for 0.2 MB: what is inside

**What the number is (CODE).** Frame line back_ms/back_mb = COPY_BACK[0]/[1] (host.rs:16947-16949,
printed :17226). COPY_BACK[0] is added at host.rs:10743 (`bc_land_us = landing.elapsed()` from the
start of `relay_land` host.rs:10681) covering, in order:
- holdpages::card_done + timeline span "what is to be looked through" (10684-10685);
- GetDeviceRemovedReason query (10701);
- collect card plans, join the non-carded copies' declared ranges (10711-10721);
- `relay_hand_back` (10722, join_ranges + relay_compared host.rs:7380-7394);
- `relay_card_back` (10724): the **fetch** = build a CopyBufferRegion list per piece, ExecuteCommandLists,
  Signal, SetEventOnCompletion, WaitForSingleObject (host.rs:10500-10539); its wait is RELAY_STATS[3]
  (10546) and COPY_BACK_WAIT[0]/[1] (10554-10555) = the relay line's "fetches" 2.0 ms;
- `hand_back.merge()` (10731): scan for differing pieces (find_all, host.rs:7407) + land_back/relay_merge
  put (host.rs:7439/7449), locks before/dirty/sent/merging per copy (shadow.rs:9280/9293/9449/9453);
- `copy_back_done` per flight/range (10736-10739) + land::spent DONE (10741).

So back_ms (3.0-4.1) = fetch wait (1.6-2.6) + compare scans + per-copy locks + range bookkeeping +
the put of 0.2 MB. The byte movement itself is negligible (0.2 MB at ~10 GB/s ≈ 0.02 ms, DERIVED);
the time is **per-landing and per-piece fixed cost**: 14.0-14.8 landings/frame, 126 fetched pieces,
475 card-side compares, 10.2 extra card waits (MEASURED card-copies + relay lines).

**What it is NOT.** The relay line's "6.3 ms landing in all" = RELAY_STATS[4] (host.rs:10803), which
also covers the part after COPY_BACK[0] is added: read-backs, Late::Write, Late::Signal/fence::set
("telling the title", host.rs:10749-10803). That ~2.3-3.3 ms difference is telling, not merging. The
"23.7 ms waiting for the card with nothing to land" = RELAY_STATS[2] (host.rs:7361), the idle fence
wait in relay_worker when no flight is landable; it is **not** in back_ms and is card-bound (Coz cannot
speed it, memory). Texture read-backs (1.48 MB, 0.32 ms) are on their own line (host.rs:17271,
texback.rs:624-627), beside back_ms, not in it.

**prep_split context (MEASURED 14:33:47.325369).** The submitting thread's copies 11.10 ms split
(COPY-TIME): fan_wait 4.43, guards ask 0.87, rest ask 0.45, stale 0.76, copy reads 1.41, journal lock
0.66, guards lock 0.18, buffer copies/fills 1.82, tex hash 0.28, refresh bookkeeping 0.11. These are
the **copy-UP** direction (refresh), where the 28.8 MB whole sends (Q2) live, not the copy-back.

## 5. Ranked copy-back reductions

Caveat that governs the ranking: in this run copy-back is beside the submitting thread (settles
0.1/frame, 0.3 ms), so relay-side ms are thread-summed, not frame ms. The frame's biggest copy cost is
prep copies (11-13 ms, ~60 MB), of which the 28.8 MB whole sends (Q2) are ~half. MB figures from the
unified line are declarations; real moved bytes are fetch 2.0 MB / put 0.2 MB / texback 1.48 MB.
"Est. ms" are DERIVED upper bounds or GUESS, never a measured win. Judged-neutral or judged-broken
switches are not re-proposed (PROJECT.md: range_memo, parallel_copy_back, open_unlocked, land_free
neutral; unified_back+keep_stores=1 broken picture).

| # | lever | est. MB / ms (class of estimate) | contract | data-loss risk | cheapest confirming count |
|---|---|---|---|---|---|
| 1 | **Reset-safe changed-dword send** for card copies with writes left (replace keep_stores=0 whole sends, Q2). The existing keep_stores=1 switch is judged broken (loses resets); a third way must compare against the card-held bytes and detect resets, not just CPU-side diffs. | up to ~28.8 MB/frame of the 30.6 MB sent up; up to ~5 ms prep copies (DERIVED 11 ms x 28.8/60). Real frame-direction bytes. | CP-A25 / LD-A16 title-wins; MEM-A27. Mechanism I_Lim; the safe default is whole. | HIGH with the existing switch (known broken picture, growing mesh dispatches). A reset-safe design is unproven. | Already have: title-changed runs 0.0, 219.8 runs / 28798 KB (unified line). Add a reset canary (indirect mesh largest group count) under any prototype; do NOT re-run keep_stores=1. Needs design+refute, not a switch. |
| 2 | **Alias-guard served card-to-card or by one holder** (Q1): change the second copy's refresh source from title memory to the card copy holding the writes, or unify overlapping views into one card resource (MEM-A16). Removes the I_Lim title round trip for the 41.84 MB declared wc. | up to 41.84 MB declarations + their card compares/fetches removed; real fetch/put share UNCOUNTED. ms GUESS <=1 ms thread-summed (a share of the 1.6-2.6 ms fetch + merge). | MEM-A16 + LD-A11/MEM-A26 must hold at observation; mechanism SILENT (LD-A1 freedom) → I_Lim. unified_back=1 already VIOLATES LD-A11 (LD.md:99); this narrows it. | HIGH if the guard is dropped without changing the refresh source ([#3838](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/3838) stale skinning). Moderate if one holder serves every view and reads fault in. | Tag the alias-guarded pieces: one counter at shadow.rs:6795 splitting COPY_BACK[1], COPY_BACK_WAIT[1] and the card-compare count by whether unified_shared fired; count how many overlaps are card-to-card vs host. No fix built. |
| 3 | **cpu-only class gated by a read census** (Q3): move cpu-only out of the copied-back set only for ranges a reader probe shows unobserved, or serve them through the alias the GPU writes. 236.41 MB declared, stable, no read evidence. | up to 236.41 MB declarations + their joined scans removed; real put share UNCOUNTED (put total 0.2 MB). ms GUESS <=1 ms thread-summed (scan share). | Not GPU_RO, so LD-A12/MEM-A29 do not exempt. Needs LD-A3 freedom (never land unobserved) + MEM-A16 for the alias. I_Lim until proven; U_Lim on whether the title reads. | Stale cpu-only view if the title reads after a GPU write through an alias. Unknown until the census. | Reader probe by class on the cpu-only ranges (VICTORY_READ_CENSUS / probe/class.rs, LD Q5/Q7) + split put/fetch by class. CPUONLY_COUNT exists for refresh; extend to land. |
| 4 | **Landing fixed-cost trim** (Q4): fewer/larger fetch lists per frame (14 landings, 10.2 extra waits), or land-on-demand so untouched ranges never fetch. The 3-4 ms is mostly per-landing fence waits + scans + locks, not bytes. | ~0.2 MB put unchanged; fetch 2.0 MB could shrink. ms GUESS 1-2 ms thread-summed (fetch wait + merge overhead). | LD-A2/A3 ordering kept = free to batch; SILENT on batch size → I_Lim. Lazy needs LD-A11 fault-in. | Late landing → picture flashes if a read is not faulted (the known stretch/flicker). | Coz `land` region (VICTORY_COZ=land, COZ-PORT-1) or an intervene A/B on landing batch size. parallel_copy_back already judged neutral: do not re-run it. |
| 5 | **Skip unread texture read-backs** (texback 1.48 MB, 0.32 ms, 7.9/frame, dedupe 0). | ~1.48 MB, ~0.3 ms thread-summed (MEASURED size, GUESS saving). | LD-A23 (only written subresources; the by-kind shortcut is NO AXIOM, LD.md:106). | Missing a texture the title reads → stale. | VICTORY_READ_WATCH=1 (LD Q7) listing read textures by format vs the four default kinds. Small prize; last. |

Not a copy-back lever: the relay's 23.7 ms idle wait (RELAY_STATS[2]) is card-bound waiting with
nothing to land; Coz cannot speed it (memory), and it is not in back_ms. The 17-23 GB/frame declared
wc and 1.1-1.2 GB noncoherent left on the card are already skipped by unified_back=1 (the judged
-5.17 ms win, PROJECT.md); they are not a further reduction.

## 6. What was not checked

- The real fetch/put/compare share attributable to alias-guarded pieces and to cpu-only pieces is
  UNCOUNTED (the counters do not split by guard/class today). Every ms estimate for levers 2-4 is
  therefore an upper bound or GUESS, not a measured prize.
- Whether the second copy in each alias overlap is carded or PC-memory (decides card-to-card
  feasibility) is not counted; others_hold returns a bool, not the kind.
- No read census for the cpu-only copy-back direction exists; CPUONLY-COUNT-RUN-1 covers refresh only.
- The reset-safe changed-dword send (lever 1) is a design sketch, not refuted or built; the existing
  keep_stores=1 is judged broken and was not re-run.
- Card-to-card copy correctness under concurrent title writes / flights (LD-A15/A16/A17) was not
  analysed for lever 2; it needs the same merge_under_writes / skip discipline the landing uses.
- Nothing was built, run, committed or pushed. No game, no cargo.