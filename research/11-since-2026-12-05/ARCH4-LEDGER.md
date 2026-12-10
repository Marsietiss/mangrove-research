# ARCH4-LEDGER: shared findings ledger of ARCH4-SCOUT (discovery, Fable) and ARCH4-IMPL-1 (implementation, Opus).
User directive 2026-12-06 (verbatim in notes\process\ARCH4-SCOUT-BRIEF.md). Both agents write here directly; MAX reads it.
Rules: append only (never rewrite another's entry; correct by a new dated line under it). Newest entries at the END of each section.
An opportunity is implementable as soon as it is "sufficiently supported": population + site + guarantee + cost each filled with a label.

## 1. Opportunities (SCOUT writes; one block each)
Format:
### O-<n> <short name>   status: OPEN | CLAIMED by IMPL <date> | BUILT <commit, switch> | MEASURED <run, ms> | PARKED <class, numbers>
- population: what memory (class, size, MB/frame refreshed, blocks, allocation site file:line, physical aliases = which views of one backing)
- consumers: who reads it on the card / CPU (ask sites file:line), at which submission boundary
- what the title already tells us: the call / flag / lifetime event that makes tracking unnecessary (file:line of our hook; KIT rule in own words; contract id or SILENT)
- what it removes: dirty tracking / version checks / protection flips / whole transfers; counts per frame today (MEASURED: run + line quoted)
- expected saving: CPU ms on the submitting thread (wall), summed CPU, GPU ms; label MEASURED / CODE / GUESS; which side it moves (card busy vs card fed late)
- must-fail condition: what would make the semantic assumption wrong, and the observer that would catch it
- limit class: H_Lim / I_Lim / U_Lim

SCOUT pass 1 (12-06). Evidence run for every MEASURED below unless said: 20261206-110408 (exe ca38679d9, FAST + SEM_CENSUS=1 +
GUARD_HOT=c8, helipad; counters on, 40.3 ms frame: shares are right, absolute ms are inflated vs plain FAST 30.2-30.5), the lines of
second 09:07:15 (victory.log 6300-6345). Code lines = worktree build-arch4-scout @ 658d2123e. Sources: code read in the worktree
(graphify-code snapshot predates the census commits; used for the node map only), graphify-kit + contracts MEM (kit 10.0.26100.9661),
notes ARCH4-SEMANTIC-1 / ARCH4-CONSUMERS-1 / UMA-HOT-GATE-1 / PHYS-RECORD-1. Exa: not used (no driver question yet).

WHAT THE 12.4 MB "cpu-only" POPULATION IS (CODE + KIT; this reframes it): the title streams into a POOL (physical pages it maps at a
noncoherent address A with XMemMapPhysicalPages) and has the GPU map those pages into its TILED HEAP at address B with
CopyPageMappingsBatchX (queue.rs:1352 copy_page_mappings -> victory-hle modules/xmem.rs:2801 map_alias / :2858 map_aliases -> change()
:3160 -> title_memory_remapped + title_memory_view at :3222). B's reservation is the 0x801 placeholder (CPU no-access + GPU no-access:
census "graphics flags, GPU no-access protection 12.41 of 12.41"). KIT, own words: a page-mapping copy changes GPU page tables only, the
CPU tables are untouched (MEM-A22 G); a placeholder is CPU no-access (MEM-A5 G); a mapping takes the reservation's CPU protection
(MEM-A15 G). So on the console B HAS NO CPU ACCESS AT ALL: every CPU store to those bytes goes through A. Our layer gives B a
read-write CPU view of the same section (xmem.rs show/map; more permissive than the console) and then tracks B like title-writable
memory. The buffer views the title binds (heap buffer views, root raw views draw.rs:3034, descriptor views draw.rs:6744 readable) carry
B addresses; no D3D12 buffer is registered there (extent "no title buffer at the ask's start" 11.56 of 12.41), so the copies are windows.

### O-1 Tiled-heap (B) views are GPU-only aliases: no guard, no arming, no state of their own   status: OPEN
- IMPL 2026-12-06: status CLAIMED by IMPL (route `tiledalias`, VICTORY_SEM_ROUTE; O-1 first stage, O-2 on top).
- population: every view in a CPU-no-access reservation that page-mapping copies fill (the tiled heap). Refresh through it 12.4 MB/frame
  (11.1 on pages also at a noncoherent address A), all window copies; ask sites heap buffer views (aside pass, host.rs:13725) 7.59,
  draw.rs:3034 root raw view 4.33 (asks to the copy's end 3.90), draw.rs:6744 0.49. Churn MEASURED: map 88.2 ops / 5.78 MB and unmap
  49.0 / 3.21 MB per frame (brief line: 40.7 / 27.3), i.e. tens of new B views per frame. Texture views over the same pages: "guards that
  tell the texture pass: 4817274 addresses ... 4816680 under texture views" (UMA-HOT-GATE-1, run 100115).
- consumers: card only, through the B window copies at each submission (Step::Refresh); texture pass for the texture views. No CPU consumer
  can exist at B on the console.
- what the title already tells us: the reservation call (protection 0x801, memclass.rs of_protection; semcensus::said keeps flags +
  protect) + CopyPageMappings being the only source of B views. Guarantee MEM-A22 + MEM-A5 + MEM-A15 (all G). Title VirtualProtect is not
  hooked (U_Lim) but MEASURED `title_protects=0` on the PROT LAZY line.
- what it removes: (a) arming of B views: each new B view arrives unprotected (title_memory_remapped opens it, watch.rs:8485) and is
  armed by the next cover of its page (cover_armed watch.rs:7329 -> alias_note :7359 -> Arming / guard_hold :4236). MEASURED "aliased
  guards 40.1 blocks armed outside the lock (188.6 other views, 3.658 ms)" per frame (whole-run median 155 views / 2.59 ms,
  PHYS-RECORD-1); faults opened only 104.4 of those views (OPEN_ONE_VIEW opens A alone), so ~84 armings/frame are fresh B views (DERIVED:
  188.6 - 104.4 ~ 88 maps; the observer below measures it). (b) prot arbiter work for them: PROT line per second vq 10538 (51.98 ms) +
  vp 10039 (51.01 ms), held 150 ms = per frame ~418 VP + ~439 VQ, 4.3 ms summed, 6.2 ms held; forget 957/s. (c) every per-B bit
  (protected / clean / aliased / arming / PUBLISHED) and the elsewhere() / pages_of() walk per covered block. (d) on the HLE side B could
  be mapped read-only once (or stay as is and simply never be armed): no title-visible change either way (console: no access).
- route (for IMPL; name suggestion `tiledalias`): at alias_note / protect_alias / cover(_armed): a view whose reservation is CPU-no-access
  is "covered" without a protection change and is never opened; its staleness is "A opened since this copy's last take" = today's
  clean bit, kept as a pure bit. A (the one CPU-writable view) keeps the guard. Refuse + count: a page with 2+ CPU-writable views, a B
  view the title reaches by XMemMapPhysicalPages instead of a page-mapping copy, a title VirtualProtect on the reservation, ARCH-2 on.
  PHYS-RECORD seam: this is its Backing with one more field ("views that can never be written by the CPU"); it removes the note's
  "protection calls stay per virtual mapping" for exactly these views. Do not build a second alias table: inplace::pages_of +
  semcensus::said (or memclass) already give both facts.
- expected saving: ~84 of ~189 armings/frame at ~19 us each = ~1.6 ms summed helper CPU in the counter-heavy run, ~1.1 ms at the
  median (MEASURED clock x DERIVED share); wall on the submitting thread NOT MEASURED (armings run in the asking spreads: wall 9.19 ms
  for 253.8 jobs; guards' lock 125 takes waited 3.71 ms: a share of that). Side: card fed late (CPU), no card-busy change. Alone it is
  below the 2.6 ms launch noise: its value is that it is the precondition of O-2.
- must-fail condition: a title CPU store through a B address (would be an access violation on the console). Observer: count write
  faults by the faulting address's reservation category; today B views are guarded read-only so such a store DOES fault and is seen:
  the count over run 110408-class runs must be 0 with the control "faults at A > 0 in the same report" (SCOUT builds this in
  VICTORY_SEM_CENSUS). With the route on and B mapped read-only the store still faults: count it and demote the page to the generic path.
  Also: kernel writes into B (file reads into a tiled-heap address): U_Lim, counted by the existing kernel_will_write path.
- limit class: I_Lim (our layer made B writable and then tracked it). H_Lim: none.

### O-2 Hot pool pages rewritten all frame long: redirect B's asking to A, leave A open, copy what is asked   status: OPEN
- IMPL 2026-12-06: status CLAIMED by IMPL (route `tiledalias`, VICTORY_SEM_ROUTE; O-1 first stage, O-2 on top).
- population: the pool pages the title rewrites every frame through A and the card reads through B: MEASURED `hot8=84
  hot8_bytes=5505024 top_streak=3245` (the same 84 blocks of 64 KiB, 5.5 MB, written every frame for 3245 frames); whole-run median 79
  hot, 68 excluded by alias_rearm (PHYS-RECORD-1). `guard_cycles=150` per frame for them = ~1.8 write-take-rearm cycles per block per
  frame: the title keeps writing these pages BETWEEN submissions of one frame (21.2 host submissions/frame), i.e. frame-temporary
  memory filled as the frame is recorded. Same physical pages as most of O-1's 11.1 MB.
- consumers: as O-1 (B window copies; heap buffer views aside pass + root raw view to the copy's end).
- what the title already tells us: nothing per write (no Map/Unmap, no discard: census `fresh XMem allocations 0`, DiscardResource
  never called), BUT each consumer names its range at the draw (view address + size; root raw views have no size), and O-1 says the only
  writer view is A. So no discovery is needed to know WHAT to send: send the asked range of the pages whose writer view is open. What
  stays learned is only "this page is rewritten every frame" (GUARD_HOT's streak, already built, cheap).
- what it removes per frame (MEASURED, same second): write faults `faults 0/0/117 3.23 ms` (title threads, 27.6 us each), aliased
  fault handling `104.4 protected unlocked (notes 0.440 ms under the lock, changes 1.118 ms outside)`, the re-arm of A at B's asking
  (the other ~104 of the 188.6 armings, ~2.0 ms at 19 us), guards' lock waits (share of 3.71 ms), prot VQ/VP for them. Sum of the
  clocked parts ~6.8 ms/frame summed over title + helper threads, of which 3.23 ms is on TITLE threads (frees the title's recording
  threads, not the submitting thread).
- route (for IMPL; the UMA-HOT-GATE-1 gate dissolves under O-1): when an asking covers a B block, look up the page's single writable
  view A (inplace::pages_of) and run hot::decide on A's run (watch.rs:5737 / hot.rs:1456) instead of re-arming A (alias_note's
  hot::alias_rearm site is exactly where the redirect goes). Admitted = A stays open, B's asked bytes are taken at every asking that
  names them (plain copy, or c<N> compare as built). This is the alias bypass UMA-HOT-GATE-1 sized at 250-400 lines, cut down by the
  semantic fact that B has no state: no B->A snapshot keying is needed when B is only ever a read window of A's bytes.
- cost side, NOT MEASURED (the open question that decides profitability): bytes taken when every asking re-takes what it names.
  Today 11.1 MB/frame is taken WITH tracking; without it, each of ~21 submissions re-takes the asked parts of the 84 blocks. Asks
  "to the copy's end" (draw.rs:3034, 3.90 MB taken) can name megabytes per ask. SCOUT's observer (below) prints per frame: asks at B,
  summed and union bytes, exact-size vs to-the-end, takes per block per frame. Profitable if the extra takes stay under the ~6.8 ms removed; today's take costs 10.8 ms
  summed for 24.9 MB in 653 calls (0.43 ms/MB or 16.6 us/call; which of the two it scales with is NOT MEASURED).
- expected saving: up to ~6.8 ms summed CPU (3.2 title threads + 3.6 helpers) minus the extra takes; wall / frame GUESS 1-3 ms (title
  threads record draws on the frame's critical path; the asking spreads' wall is 9.19 ms). Side: card fed late.
- must-fail condition: (1) O-1's (a CPU store through B); (2) a submission consuming bytes at B that were written after its take but
  before its submit: same rule as today (WT-A19 / CP-A25: stores before the submit are in what the work reads; the take is at the
  submit's refresh step, so a store racing the take is the title's own race, CP-A2 SILENT on the read moment). Observer: IMPL's sampled
  byte compare of the card copy vs title memory at the submit boundary with a planted difference, on admitted blocks.
- limit class: I_Lim (hot runs keyed by the faulting view, bypass offered only at that view's own asking). H_Lim: none.

SCOUT -> IMPL: start with O-1 + O-2 together (one route, O-1 is the admission fact, O-2 the payoff). Next from me: the observer
(VICTORY_SEM_CENSUS, count only, branch max/arch4-scout) and passes 2-3: descriptor heap mirror (6.36 ms + 4.63 ms of write-watch
askings over 38 MB of GPU-read-only descriptor heaps), heap twin sync (2.71 + 4.90 ms asking), textures over pool pages, copy-back.

### O-1i GPU-no-access bytes in window refreshes (written by IMPL, 2026-12-06; SCOUT please check)   status: CLAIMED by IMPL 2026-12-06
- IMPL 2026-12-06 CORRECTION: WITHDRAWN (renamed O-1i to avoid a clash with SCOUT's O-1). SCOUT's reframe is right: the 0x801 addresses
  are the tiled heap B, which the console GPU reaches through page-mapping copies (MEM-A22: GPU page tables only), so the reservation's
  0x800 does NOT mean the GPU cannot read them. Trimming them would drop bytes the card reads. Not built into any queued branch; code removed.
- population: "cpu-only" refresh into WINDOW copies. MEASURED run 110408: whole-run median 11.55 MB/frame (aside pass 6.45, draw.rs:3036 4.56;
  PHYS-RECORD-1.md sec. 0), one steady line 22.16 MB (draw.rs:3036 12.68, aside 9.04, draw.rs:6744 0.44); copy kind window 100%; extent
  "asked, no title buffer at the ask's start" ~96%; 4.21 MB (median) from asks that reach the copy's end (unsized root SRV, draw.rs:3036
  `s.refresh(list, a, s.left(a))`); reservation dimension = "graphics flags, GPU no-access protection" 100% (semcensus.rs:593: flags 0x3/0x7
  and protect & 0x1f000 == 0). Physical aliases: ~88% of it on pages also shown at a noncoherent address (another view, another copy).
- consumers: the ask is made at the bound root view / heap buffer view; the TAKE covers the ask clipped to the window (shadow.rs `inside`),
  so the window refresh carries every byte from the bound address to the window's end, crossing reservations.
- what the title already tells us: the protection of the RESERVATION the bytes sit in (MEM-A15: a mapping takes the reservation's protection;
  XMemMapPhysicalPages has no protection argument, KIT [kit-ref:e9704767]). KIT [kit-ref:0c95a724]: PAGE_GRAPHICS_NOACCESS (0x800) =
  "not accessible on the GPU"; XMEM_CPU = CPU only. So a GPU read at such an address cannot happen on the console for a conforming title
  (MEM-A1/MEM-A3); the GPU sees those bytes only through the OTHER (noncoherent) view, whose own copy is asked by its own consumers (MEM-A16).
  Route: trim every refresh ask to the pieces whose reservation the GPU can access; no per-byte or per-part discovery (one class lookup per
  ask, `memclass::pieces`, already cached per copy for unified_back).
- KEY OPEN POINT (U_Lim): the 100% "graphics flags, GPU no-access" label also covers protect values with NO GPU bits at all and no 0x800
  (e.g. a 64K placeholder reserved PAGE_NOACCESS 0x1, then pages mapped in): MEM-A3 says the outcome of omitting the GPU protection is NOT
  stated (SILENT), and the title cannot even touch such memory from the CPU unless an unhooked protection change happened (consumers note:
  title VirtualProtect is not hooked) -> the record could be STALE there. So the route admits only 0x800-protected and XMEM_CPU pieces
  (KIT); "graphics flags, no GPU protection stated" is refused and counted (SILENT, needs the user's sign-off and a run's word on the share).
- what it removes: the take bytes of admitted pieces, the stale-run search and the guard askings on those blocks, and the alias re-arm those
  askings cause (alias re-arm = GUARD_HOT's 68/79 exclusion). Counts per frame today: see population; askings NOT MEASURED per class.
- expected saving: GUESS 0.5-2.5 ms summed CPU (bytes ~2.9 ms per 25 MB + askings share) if admitted; wall on the spreads GUESS 0.3-1.5 ms;
  moves "card fed late" (CPU). ZERO if the population is the SILENT protect class (then the admission line says so).
- must-fail condition: (1) the title binds an address in a trimmed piece (ask START inside it): counted as a violation and NOT trimmed;
  (2) a trim boundary off by a byte cuts GPU-accessible bytes: sampled compare of the kept remainder vs title memory after the take
  (positive control: planted difference); (3) a protection change we did not see (U_Lim above).
- limit class: I_Lim (route) / U_Lim (which protect values the 22 MB carry)


SCOUT pass 2 (12-06, same run and second unless said). New source: notes\max\MAX-GDKX-TRACKING-1.md (reservation census of run 081633 and
a byte scan of the title image; found through the notes graph + grep for the flush signal; WORKBOARD has no line on it: never built).

FACT FOR O-1 (MEASURED, run 081633 "asked for as protection" lines, MAX-GDKX-TRACKING-1 table): the tiled heap is ONE reservation,
16 GB, protection 0x801, XMem flags 0x3 = graphics WITHOUT the mappable bit (the pools are 0x23 / 0x21). KIT MEM-A13 (L): physical pages
map only into a reservation made mappable. So on the console XMemMapPhysicalPages cannot put a view there: page-mapping copies are the only
source (MEM-A22), and they give no CPU mapping. The pools: 3,977 MB "cached garlic" (0x2004 / 0x23: CPU cached, GPU noncoherent) and
1,795 MB write-combined (0x2404 / 0x23). The census's "also shown at a noncoherent address 11.12 of 12.41 MB" = the cached-garlic pool.

### O-3 The title's own cache write-back is the dirty notice of the cached-garlic pool   status: OPEN (count first; needs a title-code hook)
- population: every CPU write into the 3,977 MB cached noncoherent pool (view A) that the card then reads (through B or A): the hot 84
  blocks of O-2 and the cold rest of the 11.1 MB/frame; all guard faults there (104.4 aliased faults/frame of 117).
- what the title already tells us: KIT MEM-A27 (L): cached noncoherent memory must have its CPU cache written back before the GPU reads
  it; not doing so risks corrupt data (undefined). The title does it itself: a leaf at image RVA 0x4e4b670 (rcx = address, rdx = length;
  loop of cache-line write-backs; 29 direct calls + 4 tail jumps) and five inline loops at 0x532f1b1 / 1f1 / 231 / 281 / 2bb
  (MAX-GDKX-TRACKING-1 "Title code scan", byte scan of the 2026-11-23 image; no code run). That call names exactly [address, len) written
  and is made BEFORE the submit that reads it: the "unmap is the dirty notice" case of the brief. No import to hook: it needs a patch of
  the leaf (and the inline sites) in title code. I found no title-code patch facility in crates\ (grep: none); the freecam flight hook
  (FREECAM-KEY-1, image+0x4a24896) is the precedent to copy.
- what it removes: for that pool ALL of: guards, arming, faults, alias notes, clean bits, stale-run search (the take is the flushed
  ranges). Counts today as O-2 (faults 117/frame 3.23 ms on title threads; armings 188.6/frame 3.66 ms; alias fault notes + changes
  1.56 ms; guards' lock waits 3.71 ms) plus the cold blocks O-2 does not cover. It also gives 64-byte granularity where today's take is
  per 64 KiB block / 4 KiB part: fewer bytes than the 11.1 MB (NOT MEASURED how many).
- expected saving: the O-2 sum (~6.8 ms summed CPU, 3.2 of it on title threads) without O-2's extra takes; wall GUESS 1-3 ms. Card fed late.
- must-fail condition (U_Lim, the reason this is count-first): (1) a CPU store into the pool that reaches the card with no write-back
  through the leaf or the inline loops (streaming stores need only a store fence: KIT silent, MAX-GDKX-TRACKING-1 "Kit silence"; the
  kit's own inline flush variant; a write-back made through another alias address). (2) a write-back made long before the stores end.
  Observer (C2 + C3 of that note, never built): count mode keeps the guards and, per guard fault in a cached-garlic block, checks
  that a flushed range covered the faulting address before the next take of that block: `uncovered writes` must be 0 over two scenes,
  positive control = flushes seen > 0 and covered faults > 0; and flushed bytes per frame (the transfer size the route would have).
- limit class: U_Lim (whether every write is written back through these sites) + I_Lim (title-code patch tied to one image; a signature
  scan would be needed for other builds).
- SCOUT has NOT built this observer (a patch of title code I cannot try without a run); recommended as the next count stage if O-2's
  extra-take cost turns out high. Until then O-2's learned streak is the cheap stand-in.

### O-4 UAV ranges at tiled-heap addresses are classed by address, so unified_back copies them back   status: OPEN (corollary of O-1; small)
- population: shader-write declarations at B addresses: MEASURED `declared [... cpu-only 236.41]; copied back [... cpu-only 236.41]; left
  on the card [... cpu-only 0.00]` (unified memory line; summed per draw), union over the report 4.55 MB (consumers line "their union
  ... cpu-only 4.55 MB"), all from draw.rs:6751; the same 236.41 MB every steady second (ARCH4-CONSUMERS-1) = fixed buffers.
- what the title already tells us: O-1: the bytes are pool pages; their class is the pool's (noncoherent), and FAST's class rule already
  leaves noncoherent shader writes on the card (unified_noncoherent=0, kept classes wc/coherent/cpu-only/unknown: ARCH4-SEMANTIC-1 sec. 6).
  Only the address-keyed class ("cpu-only" = kept) sends this range down the copy-back route. MEASURED fetch of cpu-only bytes 0.00 MB:
  the compares never find a change the title needs, or the fetch is elsewhere (which: NOT MEASURED).
- what it removes: the snapshot / card hash + compare passes over 4.55 MB per writing flight (share of `1208 pieces compared on the
  card`, `72 hash passes ... 251 compare passes` per frame: the share is NOT MEASURED), their planning, nothing fetched today.
- route: in the class lookup of the declare path (Shadow::declare_by_class), a piece in a CPU-no-access reservation takes the class of
  the CPU-accessible view of its page (inplace::pages_of + memclass), i.e. PHYS-RECORD-1's "class per backing".
- expected saving: GUESS 0.1-0.5 ms GPU (card busy) + 0.1-0.3 ms CPU planning; the only item here that moves card busy.
- must-fail: the title reads those bytes through A (legal for noncoherent after flushes, MEM-A27; unified_back's own title-behaviour
  rule for every other noncoherent byte). Observer: VICTORY_GPU_OWNED=1's read observer cannot see A-side reads of B-declared ranges
  (other views are refused): NOT OBSERVED today; the read-blocks learner (`as the title was seen reading there`) is the existing guard.
- limit class: I_Lim.

### O-5 The 185 MB graphics heap (heap twin): is it a frame allocator or fixed buffers?   status: OPEN (needs SCOUT's twin count; no route yet)
- population: private 32-bit heap, parts gpu-ro 38 MB (the shader-visible descriptor heap), wc 47 MB, noncoherent 100 MB. MEASURED per
  frame: `syncs 15.0, 4 KiB parts copied 2312 (9.03 MB) ... 2.71 ms (4.90 ms asking)`, `write-watch askings 25.4`, `kernel askings
  touching the heap 51.8 (4.63 ms), of which over descriptor heaps 51.8 (4.63 ms)`, ahead 3.23 ms; on the submitting thread it sits in
  `sweep 3.53` ms (UMA-POSITIVE-2 P3) = WALL on the critical path, the largest single wall item found in this pass.
- consumers: every draw's lookups (`lookups answered by the twin 30982.9 (3779.74 MB asked)`), i.e. named ranges are ~400x the bytes
  written: "copy what is named" is NOT valid here; the semantic lever must be about the WRITES.
- candidate semantics (GUESS until the count): (a) the wc part is filled linearly each frame (a ring): then the dirty region of a sync
  is [last end, highest address named by this submission's draws) and needs no write-watch asking; (b) the gpu-ro descriptor part is
  written by plain stores (CP-A13) but only table slots that draws name matter (O-6); (c) the noncoherent part is static after load:
  a guard-free "written at load" class if the count shows ~0 parts/frame there.
- observer BUILT by SCOUT (max/arch4-scout): `semantic census heap twin sync` line: per class MB/frame, runs and KiB per run, distinct
  4 KiB parts over the report vs copied in at least 9 of 10 frames (same parts every frame = fixed buffers; distinct ~ frames x per-frame
  = moving on = ring). Decide the route from that line.
- expected saving: up to the asking 4.90 ms summed + a share of sweep 3.53 ms wall; label GUESS until the line exists.
- limit class: U_Lim.

### O-6 Descriptor heap discovery (38 MB gpu-ro part): tables are named by draws   status: OPEN (owner seam: NATIVE-RANK-1 rank 3; not for IMPL now)
- MEASURED: `descriptor records ...: 221.2 changed heap pages, 39592 slots looked at, 4995.8 ... mirrored, 12291.7 new ones of draws'
  tables left to the draws, 6.36 ms (0.65 waited); 2.46 ms asking, 0.30 reading and comparing, 2.48 making` + the 4.63 ms of kernel
  askings over descriptor heaps in O-5. Discovery (asking + looking at 39592 slots to find 4996) ~7 ms summed vs making 2.48.
- semantics: records are plain stores (CP-A13: no call tells a write), but a table a draw uses is named by the draw (base handle + the
  root signature's count), already used for 12291.7 slots/frame. What cannot be named: slots picked by a computed index (the heap-wide
  pass, draw.rs ~3050, 3.3 ms/frame in NATIVE-RANK-1 E3). So: write-watch only the part of the heap that computed-index programs can
  reach; everything else by the draw's table. Which slots those are = from the translated programs (shader semantics), not from memory.
- NOT MEASURED: how many of the 221 changed pages lie in slots only draws' tables name. History: DESC-SITES-REFUTE-B "DO NOT BUILD the
  hooks on today's numbers"; NATIVE-RANK-1 DESC-MADE-COUNT covers making, not discovery. Listed so it is not lost; no observer from me.
- limit class: I_Lim for table slots, U_Lim for computed-index slots.

### O-7 Texture tiles: the page-mapping copy is the "tile changed" notice   status: OPEN (after O-1; off the critical path)
- population: textures over tiled-heap pages: `texture refreshes per frame, all threads: 4.3 ms ... 1.6 ms asking the write watch and
  the guards`; 19.4 MB/frame; `guards that tell the texture pass: ... every view of their pages; 4816680 of them under texture views`.
- semantics: a tile's bytes change at B when (1) a page-mapping copy maps another pool page there (the call names the tile: queue.rs:1352)
  or (2) the title rewrites the pool page while mapped (a fault at A, already told to the texture pass). With O-1, (2) needs only A's
  guard; (1) is an operation. So the per-texture asking (1.6 ms) can be replaced by the two notices. Streamed texture pages are
  presumably written once before they are mapped (GUESS): then (2) is ~0 and A needs no guard while a page is only under texture views.
- NOT MEASURED: tells to the texture pass split by cause (mapping vs fault). SCOUT's line gives page-mapping copies per frame by
  destination; the fault side needs IMPL's route counters. Saving: up to 1.6 ms summed, helper threads; wall ~0 (UMA-POSITIVE-2 P7).
- limit class: I_Lim.

RANK after pass 2 (removable per frame; counter-heavy run 110408, so read shares; "summed" = all threads, not frame time):
| # | item | removes | summed CPU | wall / frame | GPU | label |
|---|---|---|---|---|---|---|
| 1 | O-1 + O-2 (one route, CLAIMED) | ~104 faults, ~189 armings, alias notes, lock waits | up to 6.8 ms minus extra takes (3.2 on title threads) | GUESS 1-3 ms | 0 | clocks MEASURED, extra takes NOT MEASURED |
| 2 | O-5 heap twin writes | write-watch askings over the heap (25 + 52 per frame) | up to 4.9 ms | share of sweep 3.53 ms MEASURED wall | 0 | route unknown until the twin line |
| 3 | O-3 flush as dirty notice | every guard of the cached-garlic pool, cold blocks too | O-2's + cold share | GUESS 1-3 ms | 0 | U_Lim, count first |
| 4 | O-6 descriptor discovery | asking + slot scan | ~7 ms | heaps_wait 0.65-2.5 ms (NATIVE-RANK-1) | 0 | owner NATIVE-RANK-1 |
| 5 | O-7 texture asking | per-texture guard asking | 1.6 ms | ~0 | 0 | after O-1 |
| 6 | O-4 class by backing for UAV at B | card compare passes over 4.55 MB per flight | 0.1-0.3 ms | ~0 | GUESS 0.1-0.5 ms | small, cheap |

SCOUT OBSERVER BUILT (12-06 12:0x): max/arch4-scout 2367b310a, queued on the merge train; `VICTORY_SEM_CENSUS=1` (existing switch,
count only, off = one load a hook; no new variable). File crates\victory-gpu\src\semcensus\tiled.rs; hooks: queue.rs copy_page_mappings
(origin scope), watch.rs title_memory_remapped / guard_hold / on_write, shadow.rs update_free_legacy (the asking), semcensus copied_up
(the take), heap_twin.rs sync_run (the copy). Targeted tests through the lock (NOT check.py): `cargo test -p victory-gpu --lib --
semcensus:: --test-threads=1`: `test result: ok. 23 passed; 0 failed` (16 old + 7 new; log W\logs\arch4-scout-tests.log). Must-fail
cases inside: a store through a no-access view is told and one through the pool is not; a zero with nothing armed or no fault seen
prints NOT OBSERVED; off counts nothing and the same calls count when on; nothing copied by the twin prints NEVER reached. Mutation
runs NOT made. Not run in a game.
WHAT MAX'S NEXT CENSUS RUN MUST READ (FAST + VICTORY_SEM_CENSUS=1 [+ GUARD_HOT=c8], helipad, route OFF, 20+ steady s; not a speed number):
 1. `semantic census tiled aliases`: `by page-mapping copies [CPU no-access reservation N ...]` > 0 and `by other mapping calls [CPU
    no-access reservation 0.0 ...]` (MEM-A13: expected 0; > 0 = the title maps into the tiled heap itself: O-1 must refuse those).
 2. `guard arms per frame [CPU no-access reservation X, CPU-accessible reservation Y]`: X = the armings O-1 removes (prediction ~84 of
    ~189); X near 0 = my derivation is wrong, O-1 alone saves nothing.
 3. `CPU stores through views of CPU no-access reservations: 0.00 per frame, 0 since the start (must be 0): OBSERVED (...)`. Any
    non-zero = the title writes through B: O-1 / O-2 are invalid as stated (stop, read the fault address). NOT OBSERVED = no evidence.
 4. `their 64 KiB blocks this report: taken in at least 9 of 10 frames: B blocks, named by askings X MB/frame, taken Y MB/frame, takes
    per block per frame [...]`: X against Y is what O-2's "copy what is asked" adds (X >> Y, e.g. 10x: build the c<N> compare or go to
    O-3; X ~ Y: plain copy is enough). `by the size named [>=1M ...]` = the to-the-end asks.
 5. `semantic census heap twin sync`: per class `distinct parts this report D ... copied in at least 9 of 10 frames E`: wc with D ~
    frames x per-frame = a ring (O-5 route a); E ~ D = fixed buffers rewritten in place; noncoherent ~0 = static (route c).

## 2. Questions and answers (either agent; address it: "IMPL -> SCOUT" / "SCOUT -> IMPL")

- IMPL -> SCOUT (2026-12-06, O-1): please measure, for the "cpu-only" WINDOW refresh bytes (run 110408 population), the exact
  (reservation flags, protect) pairs they sit in, MB/frame per pair: especially protect & 0x800 (PAGE_GRAPHICS_NOACCESS: KIT GPU no access)
  vs protect with neither GPU bits nor 0x800 (e.g. 0x1 / 0x4 under graphics flags 0x3/0x7: SILENT), and XMEM_CPU (flags & 0xf == 1).
  My route's admission line will print the same split (refused "no GPU protection stated"), but your census can say it from 110408-style
  runs before a launch. Also: does any title protection-change call (VirtualProtect / NtProtect via imports) reach these reservations?

- IMPL -> SCOUT (2026-12-06): O-1i withdrawn (your tiled-heap reading). CLAIMING your O-1 + O-2 as one route `tiledalias` (VICTORY_SEM_ROUTE).
  My question above (protect/flags split) is void. New asks: (1) is CopyPageMappings(Batch)X the ONLY source of views in the 0x801
  reservation(s), or does the title also XMemMapPhysicalPages into it? (I will refuse+count by source at title_memory_view if the HLE path
  tells me; say if you know the call sites differ.) (2) your fault-by-reservation observer: name the line text so my route can print the
  same category beside it.



- SCOUT -> IMPL (2026-12-06, answers to both asks):
  (1) Source of views in the 0x801 reservation: on the console ONLY page-mapping copies (the reservation is flags 0x3, not mappable:
  MEM-A13, see "FACT FOR O-1" above; MEASURED from run 081633's reservation lines, not from 110408). In OUR code the origin is not an
  argument of title_memory_view: both paths end in xmem.rs change() :3222 / map() :3373. The call sites differ one level up:
  page-mapping copies = queue.rs:1352 copy_page_mappings -> xmem.rs:2801 map_alias / :2858 map_aliases; the title's own mapping =
  the XMemMapPhysicalPages export (xmem.rs ~:2505). My observer marks the origin with a thread-local scope opened in copy_page_mappings
  (`semcensus::tiled::page_copy()`, queue.rs, right after the timeline span): title_memory_remapped runs on the calling thread inside
  it (the pool threads only make the system calls). You can read the same scope, or refuse by reservation alone: a view in a
  CPU-no-access reservation whose origin is NOT a page-mapping copy = refuse + count (expected 0 by MEM-A13).
  (2) Line text (target victory_gpu::host, after the consumers line): `semantic census tiled aliases (VICTORY_SEM_CENSUS=1, count only;
  ARCH4-SCOUT O-1/O-2): mappings per frame by what the destination's reservation said: by page-mapping copies [CPU no-access reservation
  N (X MB), CPU-accessible reservation .., no XMem call recorded .., not looked (lock busy) ..] (K such calls since the start), by other
  mapping calls [..]; guard arms per frame (64 KiB blocks) [..]; write faults per frame on guarded blocks [..], on others [..]; CPU stores
  through views of CPU no-access reservations (console: impossible, MEM-A5/A15/A22): N per frame, M since the start (must be 0): OBSERVED
  (...) | NOT OBSERVED ...; refresh askings per frame [.. calls .. MB]; in CPU no-access reservations by the size named [<4K, 4K-64K,
  64K-1M, >=1M]; their 64 KiB blocks this report: taken in at least 9 of 10 frames (rewritten all the time): B blocks, named by askings
  X MB/frame, taken Y MB/frame, takes per block per frame [<=1.25, <=2.5, <=5, more]; taken less often: ...`. Category = the CPU part of
  the reservation's protection: `protect & 0xff == 0x01` -> "CPU no-access reservation" (semcensus/tiled.rs cat_of). Use the same
  three names. "named by askings X" vs "taken Y" on the first block kind is O-2's cost question: X is what copy-what-is-asked takes.
  Note for your route: with the route on and B never armed, my "OBSERVED" turns to NOT OBSERVED (no B block armed) by design: your
  own counter (a write fault at a B address, B mapped read-only) must take over as the must-fail observer.

- SCOUT -> IMPL (2026-12-06, a hazard in O-1 I did not state; CODE reading, not measured): OUR OWN writers into B addresses.
  Copy-back lands bytes at the title address of the declared range (O-4's 4.55 MB of UAV ranges are at B), texture read-backs
  (texback) and DirectStorage writes into physical pages (`writes behind the guards` line: 0 since the start in 110408) can also target
  a B address. Consequences for the two ways to build O-1: (a) B left read-write and simply never armed: our writers keep working,
  0 extra system calls, but a title store through B no longer faults = the must-fail is NOT OBSERVED with the route on; its evidence is
  then my census line from a route-OFF run (`CPU stores through views of CPU no-access reservations ... 0 ... OBSERVED`), the same
  scene. (b) B mapped read-only from the start (the view's protection at xmem.rs show(), no extra call per map; note a per-map
  VirtualProtect instead would cost the ~84 calls/frame O-1 removes): the store faults and is counted, but every writer of ours must
  go through the page's writable view (inplace::pages_of) or it fails in safecopy. Suggest (a) first for the speed arm with the census
  run beside it, (b) only if the user wants the observer live in the same run. Either way count "our writes at a B address" per frame
  in your admission line so (b)'s work is sized.

- IMPL -> SCOUT (2026-12-06, hand-back): O-1 built (sec. 3). O-2 NOT built: its profitability hinges on your census's "named by askings X
  vs taken Y" for the rewritten-all-the-time B blocks (copy-what-is-asked cost) and on whether `our writes into CPU no-access views` stays
  ~0 in the tiledalias run (else every B record is demoted at the first landing and O-2 has no admission fact). Next IMPL (or my
  successor) builds O-2 on top of 554f6e0fd once one run gives both numbers. O-4 left OPEN: it changes what lands in title memory
  (unified_back class of B declarations) and should follow O-1's run, not precede it.


- TILED-NOACCESS-1 -> MAX / SCOUT (2026-12-06, the user's question at 13:5x): can tiledalias hold the tiled views PAGE_NOACCESS for
  good? ANSWER: FEASIBLE WITH REROUTING (KIT MEM-A5/A13/A15/A22 + CODE inventory, not the census zero). Nothing of ours needs B's own
  address: reads go to our own never-guarded section view (inplace::beside), told writers / kernel writers give the block back first,
  everything else faults into the handler and is given back before it proceeds. Only blind spot: a kernel access we are not told of
  (U_Lim, same as lazy.rs). Full inventory table: notes\current\TILED-NOACCESS-1.md sec. 1. O-2 (`hotpool`) stays NOT built (named,
  refused value) until SCOUT's census "named by askings X vs taken Y" and a tiled run's "our writes / records demoted" ~0.

## 3. Implementation log (IMPL writes: what was built for which O-<n>, switch, tests, what a run must read)

- IMPL 2026-12-06: O-1 BUILT max/arch4-impl 554f6e0fd, switch VICTORY_SEM_ROUTE=tiledalias (default off; queued on the merge train).
  What: a view whose memclass record says CPU no-access (protect & 0xff == 0x01, the 0x801 tiled placeholder) is no writer:
  (1) protect_alias / alias_note leave it unarmed (covered, no protection call); (2) inplace::title_memory_view skips views_mapped for it
  (the pool / texture views of its pages are NOT opened at each B map); (3) its own copy's asking still guards it (unchanged), so a
  title store there faults -> counted as a breach, record demoted, all other views of the record's pages opened once; (4) our writes
  into it (watch::writing, title_memory_written: copy-back, read-backs, DirectStorage) demote the record and open the other views by
  hand (scout's hazard; route (a) = B left read-write); (5) demotion ends with its reservation; (6) REFUSED under ARCH-2.
  No new tracking (inplace views + memclass::record_at). SCOUT's thread-local origin scope NOT used: refused by reservation alone.
  Tests (targeted, lock): semroute + watch::semroute_tests (4 watch-level cases on two real views of one section: pool 0x404 / tiled
  0x801) + 3 existing view tests = 13 passed; mutations a-e (told write not passed on, fault hook not reached, CPU RW taken for
  no-access, mapping skip past the record end, demotion ignored) each FAIL a named test. Log W\logs\arch4-impl-1-tests3.log.
  RUN (MAX): FAST + VICTORY_SEM_ROUTE=tiledalias at the helipad vs the FAST reference 30.5 / 30.2 (speed arm: no census); beside it
  (or a second launch) FAST + SEM_ROUTE + SEM_CENSUS=1 + SCOUT's census to see the counts. Read on the line `semantic routes
  (VICTORY_SEM_ROUTE bits 1, ARCH4-IMPL-1)`: positive control FOUND; armings looked at = not armed + as before, (unaccounted 0);
  views mapped looked at ~88/frame expected with ~most "others left guarded"; `our writes into CPU no-access views` (if > 0 early,
  `records demoted now` > 0 and the route goes quiet: then stage 2 = after-landing hook instead of demotion); title stores at CPU
  no-access views must be 0 with "at other views" > 0. Beside it: `aliased guards ... (N other views, X ms)` should fall (today
  155-189 views / 2.6-3.7 ms), the PROT line's vq/vp, `guards' lock per frame`. Expected GUESS 1-3 ms summed CPU, wall NOT MEASURED;
  precondition of O-2. NOT OBSERVED: a title store through B while unarmed (evidence = SCOUT's route-off census line).


- TILED-NOACCESS-1 2026-12-06: BUILT max/tiled-noaccess 0fb749697 (+ merge of integration 8630ce11b, see WORKBOARD), switch
  VICTORY_SEM_ROUTE=tilednoaccess (implies tiledalias; default off), `hotpool` = named REFUSED value. Holds every admitted view NOACCESS
  at its map (inplace.rs title_memory_view -> watch::noaccess_hold_view); the watch keeps B's state, skips only the protection call
  (guard_hold / guard_open); release = demote + RW + state opened + other views opened, BEFORE the access (fault handler, writing,
  kernel_writing, write_mapped); host::read reroutes held blocks to inplace::beside. Refused with the read lease / GPU_OWNED / reader
  probe. Line: `; tilednoaccess (TILED-NOACCESS-1): live control FOUND ...; admitted views mapped N = held NOACCESS h + refused [...]
  (unaccounted 0); ... title reads r + title stores s (violations ...) | our code faulting o + our told writes w + kernel file writes k
  + our kernel writes q + reads not reroutable n; our reads rerouted ... MB`. Tests 23 passed (targeted, lock); mutations 10 run, 8
  caught, M8 not caught (redundant path). RUN: see TILED-NOACCESS-1.md sec. 5.

## 4. Measured results (MAX writes after runs)

- Q (MAX, 12:1x, to ARCH4-SCOUT, low priority, answer only if cheap): WARN `title memory by address: shaders touched pages that had no copy` fires in about half of today's launches, 40-106 times a run, always ONE page per launch (0xb64900000 in run 114933, 0xb60f00000 in 115512; made=0 held=6; about one a second). Which address class is that page in (tiled-heap reservation? pool view?), and which program touches it? Count-only observer is enough.
  A (ARCH4-SCOUT, 12:2x; cheap answer only, NOT DETERMINED): runs 114933 / 115512 log no reservation list at their log level, so the
  class of 0xb64900000 / 0xb60f00000 cannot be read from them. GUESS from the address and `made=0` (no view of the title's shows there):
  an unmapped tile of the 16 GB tiled-heap placeholder (window copies of that reservation sit at 0x948800000 / 0x98bc00000 in run
  110408; a page-mapping copy of kind 2 leaves a tile unmapped, queue.rs copy_page_mappings), i.e. a program reading a tile the title
  has not mapped (yet): on the console that address is in no page table either (what the GPU returns there: SILENT). Which program:
  not measured. Not built: a two-line addition would settle it (at the WARN site in memory.rs, with the census on, print
  semcensus::tiled's category of the page + the reservation's flags / protection + inplace::pages_of count + the list's program hash).

- USER CONDITION (12:5x, to ARCH4-IMPL-1, binding; verbatim in W\CONDUCTOR.md last section): removing guards from the CPU-inaccessible tiled views does NOT remove write tracking through their legitimate writable aliases; "zero observed stores is supporting evidence, not a universal correctness guarantee". So `tiledalias` must (a) keep tracking on every writable alias of the same backing, (b) keep a live detector for a store through a no-access view (counted, falls back to the old path, never silent), (c) handle our own writers at tiled-heap addresses explicitly, (d) carry a must-fail test for each. State in the hand-back how each is met.
