# TREE-VANISH-1: one-frame loss of near foliage + shadows (exp/exp2-patches e9129ed77)

Labels: READ = read in code, MEASURED = a log line / recording, GUESS. Kit: SILENT on everything host-side here
(the ExecuteIndirect page in the kit is a PIX page; says only that argument buffers may be GPU-made; the buffer SRV struct page
has the raw flag, no alignment text; contracts CP/GX/LD/MEM have no rule for host view alignment or host indirect sync).
Exa: Microsoft's own GPU-culling sample puts the cull dispatch, a transition UAV -> INDIRECT_ARGUMENT, then ExecuteIndirect;
the barrier page says a UAV barrier is needed between dependent UAV accesses. General support only; nothing shown for ours.

## Answers

(1) TWIN_EXACT does NOT apply here. MEASURED: log line 83 of run 164350: "host view heaps hold 1000000 views ... raw_twins=false"
(NVIDIA cap, descriptor/host.rs probe_view_limit, needs 2^22). So buffer_srv/buffer_uav get twin=None, no null raw twin exists,
`TWINS` is never hit. READ: the cull's list is read through the primary view: table entry -> make_at -> buffer_srv
(host.rs ~4797) -> view_home (1813) -> raw_window (4592) only if start%16==0, else a structured view at FirstElement += offset/stride.
- structured/typed 4-byte list off 16 but on 4: off_elements false -> NO home copy, a view at the element: fine, never null.
- raw (ByteAddressBuffer) list off 16: off_elements true -> shadow::exact(start,len) home copy (key = address,len, made fresh when
  the ring position is new; refreshed by the same refresh(list,address,len) because readable() calls buffer_copy which calls view_home too:
  READ, same Arc both times, so view and refresh agree).
- null paths (READ): no host copy for the memory; raw/structured "not on an element" (once! line); buffer_view_ok refusal
  (MEASURED: counter "buffer views left null as the host would refuse them" = 0 in every frame line of 164350); exact() returns
  None (len 0, len > 64 MB, address not on 4) -> plain copy -> "not on an element" -> null.
- A one-frame late home copy: a NEW (address,len) makes a new Shadow with all pages unseen, so its first refresh copies everything:
  not stale by construction (READ). Cost indicator MEASURED: "copies made of views off their buffer's elements" 1,173 -> 2,891 -> 5,495
  over 4 min (about 10-20 a second): the cull lists are mostly NOT going through exact().
- Evidence on what the cull binds (MEASURED, older recording TAY1 frame-5250 ops, other save): s1+0 list 204/224/8/24 elements,
  addresses 0x...580/f00/380/180 = all on 16 here; s0+200 a 608,000-element static view at 0x3cb0a9b8 (off 8!, same address each
  dispatch); outputs: s1+8/16/24 UAVs plus a write through ONE view of the whole 174 MB title heap (182452224 bytes). So the
  off-16 theory is not shown by any recording we have; the new count answers it directly (off 16 / home / home missing per frame).

(2) The second dispatch's list moves per frame (ring); its home copy is keyed by (address,len) so a new place = a new copy, an old
place = the kept copy whose refresh uses the write journal (watch::writes, per-page "taken" ticks, multi-reader). Two homes over
the same bytes do not disagree about title memory (each refreshes from title memory); they DO disagree about card-side writes: a copy
shaders write is not told to the other copies ("shortcut", shadow.rs gpu_writes). Not shown to matter for the cull's SRV list.

(3) The steady 586-960 dropped indirect a frame: READ draw.rs:4153 + MEASURED recording: the ray-tracing structure builder stages are
dropped BY DESIGN while the builder is off ("DROPPED a stage of the ray-tracing structure builder, which is off": 808 of them in
TAY1 frame 5250, 121 in frame 3400), indirect kind 2 (stride 12, [2,..]) among them; plus 6 refused wave64 compute programs
(02384a60fda6f2d0 6b82bc7d22016cb5 5e3dd99e0f067aee 57f1b81de55c2842 ae0deeafe219c15c 407eca669212d400: WARN lines 390-4668 of 164350).
The cull 55679a0547649d0b was MADE (log 455) and first bound at frame 33064 (line 10609), so it is not a refused program.
GUESS (70%): the steady drops are the builder; they draw nothing of foliage. Proof needs one run with VICTORY_DROP_REASONS=1 (existing
switch; prints op + reason per second), or the new count (it names the reason for cull dispatches only).

(4) Folded / paired: our tree has no WAVE_FOLDED switch (grep of crates = 0). Pairing of wave64 on 32 lanes is lower.rs:2012 ("paired",
[Vice-Tay #208](https://github.com/TaynanGT/Vice-Tay/issues/208) form) and is chosen per program; whether 55679a05 is wave64-paired in our build is NOT established (needs the translated
header or a log of paired hashes). The count does not tell; add it to the next read.

(5) Other ways the cull's output / inputs are lost for one frame (all READ, none measured):
 a. REFRESH LEFT OUT UNDER IN-FLIGHT WRITES (best candidate, see ranking): the cull writes through ONE UAV over the title's whole 174 MB
    heap (card_steps.rs doc, "no bound of what they write"), so readable() declares gpu_writes over the whole heap; Shadow::update_around
    (shadow.rs ~6452) does NOT refresh ranges in `pending` (flights' declared writes), `held_in`, or `kept`, it copies only the gaps.
    The batch list / job records / constants live in the same heap. A list CPU-written into a range that an earlier flight still has
    declared as GPU-written is not refreshed -> the card reads the old bytes (previous frame's, or zeros) -> list of zeros -> its trees
    not drawn that frame. More lists in flight = more pending ranges; 32 lists less but not zero. (`stale_under_flights` settles in
    some paths; which ones apply to table views is not shown.)
 b. No barrier UAV -> indirect argument between cull dispatch and ExecuteIndirect: the host clamps args first (indirect::bound_with)
    through its own compute and copies into a scratch buffer; ordering there not read in full. GUESS low (would be every frame).
 c. Late copy-back landing / unified_back keep: output bytes the card keeps vs bytes copied back; a later list reading the plain
    copy while the writer wrote a home copy (see 2).
 d. execute_indirect "window" / batch reuse (draw.rs 5760-5830): records clamped ahead in a window; a record read from a window clamped
    before the cull wrote it. Counter shown "records ran empty for budget" = 0 in 164350 (MEASURED), so the budget clamp is excluded.
 e. fresh_tables / list_views "nothing changed in the list since" skips (draw.rs ~5100): never taken for tables with a UAV (has_uav),
    and the cull tables have UAVs, so not for these (READ).
 f. heap pass once per frame (passframe): slots tabled in the last 240 frames are left to the draw (copied_tabled_in); a slot first
    seen between passes is made by the draw (READ).
 g. wc_no_back=2 / alias copy / keep-left: only change who holds the bytes; same hazard as (a)/(c).
 h. counter-reset buffer: not used by this program's table (no counter UAV: s1+16 has 0 elements).

## Ranked causes (my judgement, all GUESS until the count runs)
1. (5a) refresh skipped around in-flight GPU-write ranges for the batch list inside the 174 MB heap: 40%. Fits: bursts of 1-3 frames,
   foliage only (the cull's lists), "once the whole picture dark red" (another cull-fed pass losing its data), both 32 and 256 lists,
   CARD_STEPS=0 irrelevant. The count prints "left out for shaders' writes N bytes of M views" per frame.
2. A cull dispatch not run / refused for a frame (drop reason): 15%. Count prints "dropped n [reason]" or a frame with no dispatch.
3. A list view null / off 16 / home missing (the AMD mechanism in another dress): 15% (raw twins excluded; off 16 not seen in any recording).
4. Card-side hazards between cull output and indirect args (5b/5c/5d): 20%.
5. Wave64 pairing wrong in some frames: 10%.
Excluded by evidence: CARD_STEPS (user run cs0), indirect budget clamp (0), refused-view counter (0), TWIN_EXACT (no twins).

## Instrument: VICTORY_CULL_COUNT=1 (off by default; branch max/cull-count, worktree W\build-cullcount)
Built into crates/victory-gpu/src/cullcount.rs + hooks (list.rs dispatch/indirect wrappers, draw.rs cull_begin/cull_note, dropwhy
thread-local reason, descriptor/host.rs cull_view + null reasons, shadow.rs update/update_around). Hashes: tree cull, tree imposter,
grass cull + imposter, prop cull + imposter, CS_DrawBatch (f8f50ab85e7b10bb); VICTORY_CULL_COUNT_HASHES=a,b replaces the list.
Line to look for (victory.log, info): `cull count #N at HH:MM:SS.mmmZ title frame F (K identical frames since the last line): | 55679a05
CS_Tree_BatchCull: ran D direct + I indirect, dropped X {reason: n}; V views: h home, m home missing, c no copy, v no view, o off 16,
q off 4, s slots made null (why); refresh gave B bytes (a views asked, u not asked), left out for shaders' writes L bytes of Z views;
groups [..]; args in title memory at record time [..]`. A frame with no dispatch of any counted program prints "no dispatch of any
counted program was recorded in this frame". Lines only when a frame's counts differ from the one before; times in UTC (log stamps
are UTC too), matched to the recording by the flash's seconds.
NOT done: card-side group counts / argument read-back (no cheap existing path in a non-diagnostics build; title-memory args are
printed instead and may be last frame's); root-descriptor views (counted as "Root", not classified).

## State of the build (honest)
- Code written and committed on max/cull-count; NOT YET COMPILED. tools\lock queue: `cargo check -p victory-gpu --tests` request
  (owner CULLCOUNT, token 825fcb56) waits since 17:07 behind two older checks; the lock grants nothing because only 0.6 GB RAM is
  free (floor 2 GB; the user's game is up). Its output goes to W\cullcount-logs\check1.log.
- Unit tests are in cullcount.rs (7, incl. must-fail-if-ignored cases: a frame differing only in a null / home-missing / off-16 / dropped
  view must give a line; busy ranges counted once). Not run.
- Still to do when RAM allows: read check1.log and fix compile errors; `python -I tools/check.py build-cullcount --base 2f35691b6`;
  `tools\lock run --kind build --owner CULLCOUNT -- cargo build --release -p victory -j 8` (2 slots max with a game up); copy
  victory.exe to W\rel045-dev2-check\cullcount\play-coolfox (layout of ...\exp2-patches\play-coolfox; my-settings.txt needs the line
  VICTORY_CULL_COUNT=1). No exe exists yet.
