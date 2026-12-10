# ARCH4-HOME-SCOUT-1: where title memory lives (its HOME), and the work the home makes unnecessary.

Scout: Fable 5.2, 2026-12-06. No game launched, nothing built, no push, no post. One document.
User's request (verbatim, via the conductor): "a fable scout for arch-4 once again, memory home detection, where the memory lives etc".
Continues ARCH4-LEDGER (O-1..O-7); this note does not repeat the ledger, it corrects two of its entries with today's runs and adds the
homes the ledger did not cover.

**No measured path to 16.67 ms (FPS-A1) exists yet.** Helipad FAST = 30.5 / 30.2 ms (MEASURED, ledgered). The frame is bound by the
submitting thread (`Host::submit` 25.9-28.6 ms MEASURED), with the card busy ~19 ms and idle 11-14 ms behind it. Every number below is
helipad only (no urban pose exists yet), and every "ms" is SUMMED CPU over threads unless it says "submitting thread" or "frame".
The findings here add up to a GUESS of 3-7 ms of submitting-thread and helper time, against a gap of ~13.6 ms.

Labels: KIT (GDKX 10.0.26100.9661, own words, through the contract rule ids of `W\docs\contracts\`), MEASURED (run named), CODE
(integration worktree `W\build-integration` at 2f08ee7f6; the brief named 8630ce11b, the worktree had moved on by train 16; the files
cited did not change between them except by merges of unrelated branches, NOT re-verified line by line), EXA, GUESS.
Limits: H_Lim / I_Lim / U_Lim.

Runs used (all exist, none launched by me): 20261206-122027 census3 (exe 2c0d45fe9, FAST + SEM_CENSUS=1; the camera moved, so it is a
count source, not a speed number), 20261206-120357 physcount (exe 5a84f93cd), 20261206-125439 tiledalias (exe 8630ce11b), the rank runs
of 12-06 on the board, run 081633's reservation census (MAX-GDKX-TRACKING-1), run 064336 (UMA-POSITIVE-2).

---

## 0. The two corrections first (they change what the next build should be)

**0.1 `tiledalias` cannot remove alias armings, demoted or not (MEASURED + CODE; I_Lim of the built route, not of O-1).**
Run 125439 line `semantic routes`: other-view armings looked at 190.4 / 224.2 per frame = not armed 0.0 + armed as before
[CPU-accessible or no record 190.4 / 224.2, **demoted record 0.0**]. The board's reading (12-06 13:15: "demotion of the one 16 GB record
by our own landings") explains the VIEWS-MAPPED half only (29.9 / 43.1 per frame in the demoted record). The arming half is zero for a
structural reason: the hook `semroute::alias_unarmed` sits in `watch::protect_alias` / `alias_note` (watch.rs:6412, 7436) and looks at
the OTHER view that an asking is about to arm. Refresh askings are made at the tiled-window addresses (B), because that is where the
title's GPU resources live; the other views are then the pool view (A) and the CPU-only views, all CPU-accessible, all `Generic`.
No asking is ever made at A with B as the other view (demoted record 0.0 with 190-224 candidates is that measurement; positive
control FOUND in the same line). And the route keeps B armed by B's own asking on purpose ("that is the observer", semroute.rs:25).
So with demotion fixed, the route would save the 30-43 openings a frame at mapping time and nothing else: below any noise floor.
(The hook sits after `protect_alias`'s early returns for blocks already protected, resting or busy, so "looked at" counts only
armings that would be MADE: a B view that is another B view's alias and already protected is not in it, and costs nothing.)
Prediction for the rework's first run (TILED-NOACCESS-1 sec. 5 expects armings "not armed" > 0): it reads ~0 again, for this reason.
What the title's home says is still right (O-1); the built route looks at the side where the home changes nothing.

**0.2 The cost is one cycle on ~60 backings, and it does not need the no-access fact at all (MEASURED).**
census3, one steady second: 57-64 blocks at B are taken in >= 9 of 10 frames, with <= 2.5 takes per block per frame. physcount: 184.8
backings touched per frame have 3-4 views. 60 blocks x ~1.1 takes x ~2.5 other views = the 150-224 other-view armings per frame
(GUESS for the product, MEASURED for each factor). The cycle: B's copy takes a stale block -> every view of the backing is armed ->
the title writes through its writable view next frame -> fault -> every view opened, B stale -> again. `VICTORY_GUARD_HOT` was built
to end exactly this cycle and admitted 0 of 84 (run 110408) because its unit is the written ADDRESS (the block at A) while the re-arm
arrives through another view's asking (CODE: watch.rs:6420 `hot::alias_rearm(block)`, "Counted only"). Keyed by BACKING, the same
bypass is: a hot backing has no view armed, and B's copy takes what each asking names. It keeps CP-A25 without any tracking (the
bytes are read at the asking), so it is valid whether or not B is CPU-inaccessible: the user's condition ("track writes through the
legitimate writable aliases") is met trivially for hot backings, because nothing is inferred from tracking there.
Cost of the route MEASURED: named 4.13-4.79 MB vs taken 3.46-4.19 MB per frame = +0.6 MB of copy (~0.15 ms at ~4 MB/ms).

---

## 1. (a) The home table

Columns: home | size | legal accessors on the console (rule id; SILENT where the kit says nothing) | host form | our per-frame work
today | cheapest valid route given the home | expected ms/frame | correctness observer + positive control.
"NM" = NOT MEASURED (no counter splits it by home today; see sec. 4).

### 1.1 Mappable homes (the title maps physical 64 KiB pages into them; one backing, many addresses)

| # | home | size | legal accessors (console) | host form (CODE) | our work per frame today | cheapest valid route | expected | observer / control |
|---|---|---|---|---|---|---|---|---|
| H1 | **Tiled window** (B): reservation protect 0x801, flags 0x3 (not mappable by the CPU call), filled only by page-mapping copies | 16 GB of addresses, ONE reservation; populated bytes NM | CPU: none (a placeholder has no CPU access MEM-A5; a page-mapping copy edits GPU page tables only MEM-A22, WT-A13). GPU: yes, through the copied mappings. Which GPU protection governs at the destination: SILENT (MEM-A22 names no reservation flags) | placeholder + pagefile-section views mapped PAGE_READWRITE (xmem.rs `show`); tracked by guards (VirtualProtect + fault) | page-mapping copies in 18.9-19.7 (1.2 MB); guard arms 78-94; refresh askings 124-132 calls naming 313-331 MB (107-114 of them >= 1 MB: unsized root views and the aside pass reaching the 4 MB window's end) to take ~11-12.5 MB (hot 3.5-4.2 + cold 7.5-8.5); our own writes into it 1.8-2.1; class "cpu-only" for unified_back (236 MB declared, all copied back); title stores 0 (OBSERVED) | (1) hot backings: no arm, copy what is asked (F1). (2) cold: no guard of its own; B's copies go stale from EVENTS already seen: a page-mapping copy into the window, and the backing's epoch (a fault / told write at a writer view). (3) our landings go through the writable alias (F5) | F1: frame GUESS 1-3; F2: GUESS 0.5-1.5 | a store faulting at a no-access view while it is guarded (control: 4,644-4,959 faults per report at other views, MEASURED). After F2 that observer is gone unless TILED-NOACCESS-1's PAGE_NOACCESS / READONLY view exists: NOT OBSERVED otherwise, say so |
| H2 | **Pool, cached garlic** (A): 0x2004 / 0x23 (CPU RW + GPU RW, cached, noncoherent, mappable) | 3,977 MB, one reservation; 57,430 backings carry a record (physcount) | CPU RW and GPU RW; flush around every access, one writer at a time, whole cache lines (MEM-A27, LIMIT); same bytes at every address (MEM-A16); one cache mode per page (MEM-A17) | section views, guards | write faults 122.6-134.0 (3.4-4.0 ms on TITLE threads); armed as "other view" 150-224 blocks (2.6-3.6 ms outside the lock) + notes 0.5 + changes 1.1 ms; guards' lock 135-205 takes waited 3.9-4.7 ms. Askings made AT pool addresses with a B alias: 0.0 (sec. 0.1) | the legitimate writer: stays tracked (user's condition). Hot backings: never armed (F1). Cold: armed once, stays armed until written (already so) | in F1 | F1's canary (below) |
| H3 | **Pool, garlic WC**: 0x2404 / 0x23 | 1,795 MB | CPU writes combined; CPU reads legal but slow (MEM-A26, GUARANTEE); GPU RW; WC fixed at reserve (MEM-A8) | section views, guards | unified_back: wc declared 14,869 MB, left on the card 12,949, copied back 1,920 (1,876 of it "as the title was seen reading there"); guard / asking traffic by pool NM | today's FAST route (leave on the card) is the cheap one and breaks MEM-A26 / LD-A1 knowingly; no cheaper valid route seen | 0 | read-blocks rule (learned file); its own control NM |
| H4 | **CPU-only mappable**: 0x4 / 0x21 (XMEM_CPU) | 16 GB reserve + 9 groups of 64 KiB-7 MB | CPU RW cached; no GPU protection of its own. By MEM-A17 these views can alias only cached pages, so only H2's pool, never H3's (INFERENCE from the rule; class disagreements "asked cpu-only / others noncoherent + cpu-only 12.31 MB" in physcount agree) | section views; guarded only when the page has a guarded alias | refresh asked there 0 MB (census3 consumers: every "cpu-only" refresh byte lies in the GPU-no-access graphics reservation = H1, none in an XMEM_CPU one); faults there NM (not split from H2) | a WRITER view of H2's backings, never a consumer: no copy, no asking of its own, ever. Belongs in the backing's writer list | 0 of its own; part of F1 | split of faults by reservation protection (sec. 4, U3) |

### 1.2 Private homes (one address per byte: WT-A11)

| # | home | size | legal accessors | host form | our work per frame | cheapest valid route | expected | observer |
|---|---|---|---|---|---|---|---|---|
| H5 | **Onion**: 0x22004 / 0x183 (coherent, cached) | 1,162 + 1,356 MB | CPU RW, GPU RW; a GPU write is visible to the CPU after the release event that carries the cache write-back (LD-A2); one copy, in place (LD-A1) | VirtualAlloc + MEM_WRITE_WATCH (xmem.rs:335) | coherent declared 0.56 MB, all copied back; refresh by home NM (buffer-no-uav 2.07 + uav-buffer 1.21 + gpu-writable-no-buffer 1.68 MB/frame are "not under a view", so private, but not split by reservation) | write-watch + selective copy = today's route; direct open (ARCH-1) measured 0.000 carried under late submission (parked implementation, I_Lim) | 0 | existing |
| H6 | **Garlic private** ("the 1.3 GB heap"): 0x2404 / 0x283 | 1,277 MB | CPU WC write, slow legal reads (MEM-A26), GPU RW | private + write watch | NM by home (part of the 248 + 245 + 335 kernel askings per frame, 8.5 ms summed; only the 32-bit heap's share is split out) | as H5 | 0 known | existing |
| H7 | **GPU-uncached** (fence / label write-back type): 0x42404 / 0x283 | small | GPU writes must be visible to the CPU at once (MEM-A25; LD-A2) | private + write watch | always copied back (class `uncached`) | plain copy-back is the only valid route (the title polls it) | 0 | existing |
| H8 | **32-bit graphics heap**: reservation protect 0x1, flags 0x7, 185 MB at 0x2a400000, split by the title into five parts with five protections | 185 MB (176 MB used by the twin) | per part, below. Descriptor heaps and pipeline-state memory are what the 32-bit attribute is for (MEM-A32); shader-visible descriptor heaps are WC memory written by plain stores (CP-A13) | under HEAP_TWIN: ONE private write-watched block (xmem.rs `twin_heap`, :462) + a GPU twin; page mappings into it answered without a host call | twin sync 15.0 per frame, 2,369 4-KiB parts (9.25 MB), 2.94 ms, write-watch askings 24.6; kernel askings touching the heap 50.2 (4.52 ms, about half of all kernel-asking time in 6 % of the calls); descriptor mirror 6.43 ms (2.30 asking, 0.55 reading, 2.37 making; 947 MiB of range asked per frame); twin lookups 30,038 | per part: sec. 1.3 and F3 / F4 | F3 + F4: GUESS 1-2.5 on the submitting thread's sweep (3.8-4.3 MEASURED) | twin canary (`VICTORY_TWIN_CANARY`, pre-copy differ = its control) |
| H9 | **XMemAlloc default, 32-bit** | NM | class not known to us: `title_memory_protection_unknown` (xmem.rs:911), class UNKNOWN, copied back | private + write watch (it goes through XMemVirtualAlloc) | NM | KIT: MEM-A32 names what such blocks hold (descriptor heaps, pipeline state); a census by caller would give the class | U_Lim | none today |
| H10 | **XMemAlloc default, large blocks** | NM | not graphics memory: no GPU protection, so not in the GPU's page tables (MEM-A1, MEM-A3) | host heap; not watched unless `VICTORY_WATCH_LARGE_XMEM=1`; one special case is section-backed (`alloc_guarded_unwatched`, the FidelityFX buffer) | NM; census category "no XMem call recorded" | if a refresh asking ever names such an address it is copied whole (no tracking): count it | U_Lim | sec. 4, U6 |
| H11 | **Stacks, image (.data / .rdata)** | NM | not graphics memory (MEM-A3): the GPU cannot name it; API calls copy from it at call time | host stacks / mapped image | none known (CODE: no hook); the title's ring globals (RING_START 0x75df138 etc., RING-ROUTE-DESIGN-1) live in the image | read-only use as a SIGNAL (ring cursor), never tracked | 0 | n/a |

### 1.3 The five parts of H8 (MEASURED at startup of run 122027; classes by `memclass::of_protection`)

| part | offset, size | protect | KIT reading | what lies on it (records of ours) | traffic per frame (census3 "heap twin sync by class") |
|---|---|---|---|---|---|
| a | 0x0, 10 MB | 0x1004 | GPU read-only, CPU cached | inside the 38 MB shader-visible descriptor heap placement | in "gpu-ro" |
| b | 0xa00000, 1 MB | 0x1404 | GPU read-only, WC | same placement | in "gpu-ro" |
| c | 0xb00000, 27 MB ("the ring") | 0x8404 | GPU EXECUTE-read, WC: the command-buffer memory type of MEM-A25 (execute protection), not plain read-only. memclass folds 0x4000 / 0x8000 into GPU_RO, which is right for copy-back (no GPU store: MEM-A29 / A30, LD-A12, CP-A23) and says nothing else | BOTH the last 27 MB of the descriptor heap placement (size = increment x count = 38,912 KiB exactly, descriptor.rs `create_heap`) AND the first 27 MB of the 174 MiB buffer the title registers at heap + 0xb00000 (RING-ROUTE-DESIGN-1) | gpu-ro: 3.61 MB in 168 runs (22 KiB a run), 924 part copies, 6,628 distinct parts in 24 frames (25.9 MB = the whole part), 0 parts copied in >= 9 of 10 frames = a ring that wraps about every 7 frames |
| d | 0x2600000, 47 MB | 0x2404 | garlic WC, GPU RW | registered buffer | wc: 0.15 MB, 38 part copies, 93 distinct, 7 every frame = nearly static |
| e | 0x5500000, 100 MB | 0x2004 | cached garlic, GPU RW | registered buffer | noncoherent: 5.36 MB in 52 runs (105 KiB a run), 1,371 part copies, 3,048 distinct (11.9 MB), 345 parts every frame (1.35 MB) = a set rewritten in turns |

Not homes of the title (ours; listed so nobody counts them twice): host copies and windows, upload rings, the GPU twin, descriptor
mirrors (`Memory::zeroed` for heaps that are not placed), texture copies (22-25 MB/frame, 4.0 ms all threads, 1.6 ms asking; O-7).

---

## 2. (b) Top five findings, ranked by ms toward 16.67 ms

Ranking rule: wall time on the submitting thread first (it bounds the frame while the card idles behind it), then helper time inside
the spreads (wall 7.0-8.6 ms for 26-34 ms of jobs: about a quarter of summed time shows as wall, MEASURED ratio, GUESS as a transfer
rule), then title-thread time (U_Lim how much of it reaches the frame).

### F1. Hot backings: bypass by BACKING, not by address (rank 1; GUESS 1-3 ms frame, MEASURED 6.5-9.3 ms summed in the cycle)
- Home fact: one backing, 3-4 views (B window, pool view, CPU-only view); the title writes it every frame through a writable view;
  the only CONSUMER address is B (sec. 0.1: no asking at A).
- Work the home makes unnecessary, per frame (MEASURED, runs 122027 / 125439): aliased write faults 116-130 (3.4-4.0 ms, title
  threads); other-view armings 150-224 (2.6-3.6 ms); alias notes + changes 1.7 ms; guards' lock waits 3.9-4.7 ms over 135-205 takes;
  PROT `vp_by hold_guard` 4.3k/s + `drop_guard` 3.5k/s. Share of these that belongs to the 57-64 hot backings: NM directly; the
  product in sec. 0.2 says most of the armings.
- Cost: +0.6 MB/frame of takes (MEASURED, named vs taken).
- Contract: CP-A25 KEPT (bytes read at the asking, inside the submit); WT-A1 KEPT and better (no fault, no wait); MEM-A16 is the
  premise; nothing title-visible except page protection (writable instead of read-only: SILENT, MEM-A33; same as GUARD_HOT today).
- Smallest proving build. Count stage, no behaviour change: `VICTORY_GUARD_HOT=1` (exists) with the hot table keyed by
  `inplace::backing_of(page)` instead of the block, printed as `hot by backing: hot backings N; alias re-arms on hot backings X of Y;
  faults on hot backings F of T; named MB / taken MB at their B blocks; unaccounted 0`. Read: X/Y and F/T (expected most of both;
  if under a third, F1 is small and F2 leads). Then the route, behind the name TILED-NOACCESS-1 reserves as a refused value on
  max/tiled-noaccess (not in integration): `VICTORY_SEM_ROUTE=hotpool`, independent of `tiledalias` as the user asked. Its sec. 4
  makes it wait on two things: (1) named vs taken MB: MEASURED now (above); (2) a run where `records demoted now` stays ~0 "else B
  has no admission fact": NOT NEEDED in the by-backing form, which infers nothing from who may write (every asking copies; no view
  of the backing is armed; every copy of the backing at any view is copy-always). At watch.rs:6420 a hot backing returns "covered,
  not armed", and B's block is never noted clean while hot. Line to read: `guards' lock ... aliased faults`, `aliased guards ...
  other views`, `PROT vp`, frame against 30.5 / 30.2.
- Observer: at each take of a bypassed B block, compare the bytes taken with the pool view's bytes (same backing: must be equal;
  it is a mapping check) AND keep GUARD_HOT's recheck (armed once every K frames; a fault proves still hot). Positive control: a
  planted write through the pool view between two askings must change what B's copy takes. NOT OBSERVED by this: a torn take
  (the title writing during our copy); same exposure as the console's own read at execution (CP-A2), state it.
- Limit class if it fails: I_Lim (the compare-mode explosion of 12-05, 147-182 MB/frame, came from bypassing every hot block of
  every home; here the named bytes are MEASURED at 4.1-4.8 MB).

### F2. The tiled window needs no guard state of its own; its staleness is two events we already see (rank 2; GUESS 0.5-1.5 ms)
- Home fact (KIT MEM-A5 / A15 / A22; MEASURED 0 stores, OBSERVED): no CPU store reaches B on the console. B changes only when
  (i) a page-mapping copy points the window at another page (18.9-19.7 per frame, the title's own call, already hooked), or
  (ii) the backing is written through a writer view (fault at A, a told write, our landing).
- Work the home makes unnecessary: B's own 78-94 arms per frame (at the clocked ~25 us an arm, GUESS 2.0-2.4 ms summed, helpers);
  the walk of 313-331 MB of named blocks per frame under the guards' lock to find ~11 MB stale (ms NM); 30-43 openings per frame
  of the other views when a window is mapped.
- Route: an asking at B answers from the backing's epoch against the copy's last epoch (PHYS-RECORD-1's record, sec. 3), plus the
  mapping event; no VirtualProtect at B at all. This is what TILED-NOACCESS-1 needs anyway if B is to be PAGE_NOACCESS or read-only.
- Smallest proving build (count only): clock refresh askings and their arms by reservation category in `semcensus/tiled.rs` (it
  already counts calls and MB by category; add ns): `refresh askings per frame [CPU no-access reservation: N calls, X MB named,
  Y ms asking, Z ms arming; CPU-accessible ...]`. Go if Y + Z >= 1.5 ms summed (PHYS-RECORD-1's own threshold). Route name:
  `VICTORY_SEM_ROUTE=tiledevents`.
- Observer: the route loses the "fault at a guarded B view" detector; it is valid as a default only with TILED-NOACCESS-1's
  detector (a store at B faults because the view is not writable). Without it: NOT OBSERVED, experiment only.
- Depends on F5 for our own writers. Limit class: I_Lim.

### F3. Part c of the 32-bit heap is claimed by two mechanisms; classify it once (rank 3; U_Lim, up to ~1 ms submitting thread or more on title threads)
- Home fact (MEASURED startup lines + CODE): the 27 MB ring part lies inside the title's 38 MB shader-visible descriptor heap
  placement AND inside its 174 MiB registered buffer. Both mechanisms then process its fresh bytes every frame: the twin copies
  3.61 MB (924 of its 2,369 part copies, 39 %) on the sync path (2.94 ms, submitting thread, inside sweep 3.8-4.3 ms); the
  descriptor mirror reads 3.9 MB of changed heap pages and compares them (6.43 ms on title threads; `heaps_wait` 0.7-2.9 ms on the
  submitting thread). The two byte counts are near equal; whether they are the SAME bytes is NOT MEASURED.
- Evidence each way: buffers there are read by the card (12-02 L0 run: opening the ring directly changed the picture, PB-23);
  descriptor records there: only ~21k records per frame are mirrored / tabled (0.7 MB at 32 bytes) of 3.9 MB read.
  The execute-read protection (KIT, MEM-A25) fits "memory the GPU fetches from", not either reading in particular: U_Lim.
- Smallest proving build (count only, two numbers on existing lines): split `descriptor records ... changed heap pages / MB read /
  slots looked at / mirrored` by heap part a / b / c, and split `lookups answered by the twin` by part. If the mirror finds no
  mirrored records in c: stop tracking and reading c as descriptors (`watch::track` over a + b only): removes 27 of every 38 MiB it
  asks about and most of the 3.9 MB it reads. If the twin answers no lookups in c: stop syncing c. If both are non-zero: nothing
  is unnecessary, close it with the two numbers.
- Limit class: U_Lim (what the part holds), not a design yet.

### F4. One home, one asking per submission, sized by part (rank 4; GUESS 0.5-1.5 ms, part of it on the submitting thread)
- Home fact: under HEAP_TWIN the whole 32-bit heap is ONE private write-watched block; every asker reads the same kernel journal.
- Work today (MEASURED, census3): 50.2 kernel askings per frame touch the heap, 4.52 ms; the twin makes 24.6 (15 syncs + the ahead
  thread) over the used 176 MB; the mirror makes one per round (21 rounds) over ~45 MiB; host submits are 21.3. So the heap is
  asked more than twice per submission, each time over ranges far larger than what changed (9.25 MB twin, 223.5 pages mirror).
- What the parts say: d is nearly static (0.15 MB/frame of 47 MB), c is a ring (its writes are one moving interval), e is rewritten
  in turns. An asking's cost follows the range it names (GUESS from 4.8 ms / 24.6 askings / 45k pages; EXA not used, see sec. 5).
- Route: one asking per submission for the heap, answered to both consumers from the journal (`watch::answer_ahead` and the
  journal numbers exist; `VICTORY_ASK_FLUSH=1` is the per-reservation form, off in FAST, and carries REVIEW-MERGE-1's open P1 at
  watch.rs `ask_more`: fix first). Not built: UMA-HOTSPOTS-1 sec. 6 names it; U_Lim on the mirror's "round begun after the submit"
  rule (`heap_ticket`).
- Smallest proving build (count only): on the line `heap twin sync by class` add per class `askings, MiB of range asked, ms
  asking, ms copying`; on the heap line add `askings by asker [twin sync, twin ahead, descriptor mirror, other]`. Read: ms asking
  per class against MB copied. Route switch afterwards: `VICTORY_TWIN_ASK=home`.
- Observer: the twin canary (title bytes against the twin before use; its pre-copy differ count is the control).
- Limit class: I_Lim.

### F5. Class and landing by backing for GPU-written ranges at B (rank 5; GUESS 0.1-0.5 ms card side, and it unblocks F2)
- Home fact: a range at B is pool memory (H2, noncoherent). `memclass::pieces` classes it by the WINDOW's protection 0x801 ->
  CPU_ONLY (no GPU bits), a class the console cannot have for bytes the GPU writes.
- Work today (MEASURED): cpu-only declared 236.41 MB per frame, all 236.41 on the copied-back route (union 4.55 MB over the
  report); hash 78 and compare 252 passes per frame on the card (0.8-0.9 ms card for all classes; this class's share NM); and
  1.8-2.1 writes of ours per frame INTO B, which is what demotes `tiledalias`'s record and what any non-writable B view must
  handle (TILED-NOACCESS-1 W1-W4).
- Route: class = the backing's (MEM-A17: the cache class belongs to the page); the landing address = the backing's writer view
  (the pool view), which is guarded and told as today. Then nothing of ours writes through B.
- Contract: with FAST's `unified_back 1`, noncoherent ranges are left on the card unless the title was seen reading them: the same
  known break of LD-A1 that FAST already makes for H2 / H3, now applied to the same pages under their other address. No new break
  class; still not the console contract, so not a default without the user's word.
- Smallest proving build (count only): in `memclass::declared`, for pieces whose record says CPU no-access, add the class of the
  backing: line `declared at GPU-no-access addresses: X MB, of which backing class [noncoherent A, wc B, none C]; would leave on
  the card D MB; landings into such addresses N per frame by site`. Route: `VICTORY_SEM_ROUTE=backclass`.
- Observer: LAND_CHANGED's control (PASS in census3) plus the read-blocks rule; a title read of such a block through the pool view
  must be seen (count `title_read` hits by view kind; NM today).
- Limit class: I_Lim.

Not in the five, with reason: descriptors' `desc_make` 12-22 ms on title threads (DESC-DEDUP-1 owns it; F3 touches its input only);
texture asking 1.6 ms (O-7, after F2); O-3 (the title's own cache write-back as the dirty notice: still the right long route for
H2's cold blocks, needs a title-code hook, U_Lim).

---

## 3. (c) Home detection: where the home is recorded, once, for every mechanism

No new division, no new table. Two records exist and every fact is already delivered to them; today each mechanism re-derives the
home from the address at use time (memclass by protection, watch by its `aliased` set, physrec by its own book, semroute by
`record_at` per arm, heap_twin by its part list, descriptor by `SHADER_HEAPS`).

**Record 1: the reservation (what the title SAID).** `memclass::RECORDS`, fed by the one allocation hook
`title_memory_protection(at, len, protect, flags, reserve, fresh)` (memclass.rs:134; callers xmem.rs:289, 313, 400, 474; `_unknown`
at :911; `_freed` at :3707). Today it keeps `(end, protect)`. Add one derived byte, computed in that hook and never again:

| home kind | derived from | CPU store possible | GPU store possible | change notice available | consumer addresses |
|---|---|---|---|---|---|
| Private(class) | not a placeholder (xmem.rs:334) | by CPU protect | by GPU bits | kernel write watch | itself |
| PoolWriter(class) | placeholder, mappable flag, CPU protect allows stores, GPU bits | yes | by GPU bits | guard fault | rarely itself (sec. 0.1) |
| CpuWriter | placeholder, mappable, CPU protect allows stores, no GPU bits (0x4 / 0x21) | yes | no (inherits nothing) | guard fault | never |
| GpuWindow | placeholder, CPU protect = no access (0x801) | NO (MEM-A5 / A15 / A22) | inherits the backing's | page-mapping copy + backing epoch | always |
| HeapPart(n, class) | `heap_twin::heap_part` | by CPU protect | by GPU bits | kernel write watch (one block) | itself |
| Unknown32 / HostHeap | `_unknown`, no call | yes | unknown | watch / none | U_Lim |

The cache mode is fixed at reserve (MEM-A8) and the title may change the GPU protection later (MEM-A10, WT-A12): the hook already
runs for both, and `memclass::GENERATION` already tells readers to look again (title protection calls: 0 per second in run 122027,
MEASURED, so the recompute is free in practice).

**Record 2: the backing (where the bytes ARE).** `inplace::Views.pages: (section, offset) -> Vec<address>` (inplace.rs:380), fed by
`title_memory_view(at, len, section, offset)` (inplace.rs:472) at every mapping, read by `backing_of` (:631). PHYS-RECORD-1 already
names its `Vec<usize>` as the place for the Backing record. At the mapping (one `record_at` per mapped VIEW, not per page: a
mapping call lies in one reservation, MEM-A18) store beside each address its home kind, so the backing knows without a lookup:
`writers` (views whose home allows CPU stores), `consumers` (GpuWindow views and views a copy has asked), `class` (the pool's: one
per page, MEM-A17), `epoch` (physrec's, bumped where physrec already hooks: `note_opened`, `guard_hold`, `kernel_written`,
`title_memory_written`), `hot` (F1's streak), `route` (selected mechanism: ARCH-4's one owner per population).

**Who reads which field (the address-keyed derivation it replaces):**

| mechanism | question | today | with the record |
|---|---|---|---|
| `watch::protect_alias` / `alias_note` | which views must be armed for this take | every other view; `semroute::alias_unarmed` -> `record_at` per block per arm | iterate `writers` only; skip all when `hot` |
| `inplace::title_memory_view` -> `views_mapped` | does this mapping add a writer | `view_not_a_writer` -> `record_at` | home kind of the mapped view |
| refresh asking (`watch::writes_with`) | which notice answers this range | PROTECTED bits / known_view / kernel, by address | home kind: kernel (Private, HeapPart), guards (PoolWriter), epoch (GpuWindow) |
| `memclass::pieces` (unified_back) | class of a declared GPU write | protection at the address | backing's class when the address is a GpuWindow |
| landings (`watch::writing`, land) | through which view do we write | the declared address | the backing's first writer view |
| `watch/hot.rs` | what is hot | the written block | the backing |
| `heap_twin` | which part, which class, is it twinned | its own part list | HeapPart(n, class) from record 1 (same data, one copy) |
| descriptor mirror | which heap bytes can hold records | the placement range | the placement cut by part (F3) |
| `semcensus`, `physrec` | report by home / by backing | their own maps (`SAID`, `Book`) | the two records |

**Order of work (count first, as PHYS-RECORD-1 says):** stage 0 = `VICTORY_HOME=count`: the two fields are computed and one line a
second prints, per home kind: bytes asked, bytes taken, arms, faults, asking ms, landings, with `unaccounted 0` and a planted
reservation of each kind as the positive control (FOUND / MISSED), plus the U1-U3 counters of sec. 4. Stage 1 = F1 reads `writers` /
`hot`. Stage 2 = F2 / F5 read the home kind. No stage moves a default. Budget from ARCH-PARKED-1: well under 0.2 us per tracked
item; the fields are read under locks the callers already hold (`Views` read lock, guards' lock), no new lock.

---

## 4. (d) What I could not determine, and the cheapest thing that settles each

| # | unknown | class | cheapest settle |
|---|---|---|---|
| U1 | ms of refresh asking and arming by home (only calls and MB are split) | U_Lim | F2's count: ns per category in `semcensus/tiled.rs`; one census run |
| U2 | share of faults / arms / lock waits that the 57-64 hot backings own | U_Lim | F1's count line (hot table by backing); same run |
| U3 | which writer view the title stores through: pool 0x2004 / 0x23 or CPU-only 0x4 / 0x21 | U_Lim | faults by reservation protection: one more category split in the same census line |
| U4 | what part c holds (descriptor tables, buffer data, both) | U_Lim | F3's two splits by heap part; same run |
| U5 | asking and copy ms of the twin per part; askings by asker | U_Lim | F4's count; same run |
| U6 | whether any refresh asking names memory with no XMem record (host-heap blocks, image, stacks) | U_Lim | print the census category "no XMem call recorded" for refresh askings (the category exists for mappings and arms; for askings it was not in the lines I read) |
| U7 | per-frame traffic of the private homes H5 / H6 by reservation | U_Lim | refresh MB and kernel-asking ms keyed by `record_at` start in the semantic census |
| U8 | populated bytes of the tiled window; which pool (H2 or H3) each window page comes from | U_Lim (H2 for the hot ones by MEM-A17 + the class-disagreement line) | count at the page-mapping copy hook: source reservation protect by MB |
| U9 | how much summed helper / title-thread time reaches the frame | U_Lim | only the route runs answer it; no count does |
| U10 | all of the above at an urban pose | U_Lim | the pose does not exist yet (FPS.md OPEN) |
| U11 | the ring's cursor as a dirty notice (title globals from RING-ROUTE-DESIGN-1) | I_Lim: `ringhook.rs` is not in integration (CODE: no such file at 2f08ee7f6) | only worth it if F4's count shows the ring's asking share above ~0.5 ms |

U1-U6 fit in ONE launch of one count build (FAST + SEM_CENSUS=1 + GUARD_HOT=1 + PHYS_RECORD=count), no arm of its own per question.

---

## 5. Sources used, per the brief

- Code graph (graphify, `docs\graph\src-current`): `title_memory_view` (36 callers, inplace.rs:457 in the snapshot) and
  `title_memory_protection` (memclass.rs:134) resolved; `physrec.rs`, `semroute.rs` and `inplace::backing_of` are NOT in the
  snapshot (the graph is older than trains 11-16), so those were read from the worktree directly. The graph needs a rebuild at
  2f08ee7f6 before the next agent uses it for ARCH-4 files.
- Kit 10.0.26100.9661 (kit graph, then three pages): page-pool registration on Series carries only a page-size flag, so a pool's
  access rules come from its reservation alone (KIT, own words; agrees with MEM-A15); the page-mapping copy page says nothing of
  the destination's CPU side beyond MEM-A22; the PC-differences page describes descriptor copies from any heap. No kit text copied.
- Contracts: MEM-A1, A3, A5, A8, A10, A13, A15-A18, A22, A25-A27, A29, A30, A32, A33; WT-A1, A11-A13; CP-A2, A13, A23, A25;
  LD-A1, A2, A12; FPS-A1. Rule ids as cited inline.
- Notes graph + notes: ARCH4-LEDGER, ARCH4-SEMANTIC-1, ARCH4-CONSUMERS-1, ARCH4-IMPL-1, TILED-NOACCESS-1, UMA-POSITIVE-2,
  UMA-HOTSPOTS-1, PHYS-RECORD-1, ARCH-PARKED-1, NATIVE-RANK-1, MAX-GDKX-TRACKING-1, RING-ROUTE-DESIGN-1; WORKBOARD grep for
  ASK_FLUSH, hotpool, TWIN_O3_RO (judged history).
- Exa: NOT used. Reason: no finding here rests on undocumented D3D12 or driver behaviour; the one host-side cost assumption
  (a write-watch asking costs in proportion to the range named) is labelled GUESS and F4's count measures it directly.

## 6. Hand-offs
- TILED-NOACCESS-1 (reworking the route now): sec. 0.1 (the arming half is structurally zero; do not expect it to move after the
  demotion fix) and F5 (landings through the writer view remove W1-W4's writes into B at the source).
- PHYS-RECORD-1 / the registry: sec. 3 is its Backing record with the home kind added at the two existing hooks.
- DESC-DEDUP-1: F3's split by heap part, before deduplicating records that may not be records.
