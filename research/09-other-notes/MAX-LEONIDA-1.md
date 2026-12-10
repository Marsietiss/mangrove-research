# MAX-LEONIDA-1: what projectleonida/mandy (d3d12/) does that we do not

Read-only study, 2026-11-30 (PC clock ~05:30). Source: blobless sparse clone of `d3d12/` + `docs/` at
1d22590b9 (2026-11-29 22:07 -0500), in the session scratchpad. Nothing of theirs was built or run. gh GET only.
Our tree: `W\build-max-batch6` (exp/max-batch6), grep/read only. Our numbers come from
`bvh-runs\20261130-003200-max-lean-diag-series-s-play\victory.log` (lean-diag, Series S, cap 32) and the
WORKBOARD lines for batch6.
Kit: GDKX 10.0.26100.9661 (2026.10), `KIT = [kit-docs-root]/`.

**Internal tracking note only. It never ships.** User rules for every port below: re-implement the idea in our
own code behind a live switch (default 0), checked against the kit, with a test. Do not merge, cherry-pick or copy
any file. Add **no** credit line, and do not name mandy or Leonida in code, commits or release notes. Their code is
not trusted. Each item rates the idea and their measurement, says where their implementation has a safety hole,
and designs ours to avoid it.

Tags: [T] = they measured it, method given. [A] = a claim with no method.

## 1. Kit contract (Q1 for everything below)

- **When CPU writes reach the GPU.** Title and GPU share one physical memory. A CPU store is in memory once it
  leaves write-combine buffers or the cache is written back (cached garlic). The GPU reads it at whatever point it
  executes, with no copy and no "refresh". Ordering exists only through fences, partial flushes and cache
  operations. Nothing is flushed implicitly at list boundaries.
  (`[kit-ref:3f277511]`, cache coherency and packets;
  `[kit-ref:2ab7229e]`, the class table and the cached-garlic rules.)
- **Memory the GPU still reads.** Before the title frees or reuses memory, it fences the GPU's access and waits
  for that fence. Titles double-buffer data they update often
  (`[kit-ref:f1533fe9]`, General;
  `[kit-ref:0238014e]`). So the title is correct only if *our*
  fences and events never say "done" before the work is done, and if nothing of ours puts older bytes over what
  the GPU wrote. A refresh that copies title memory over GPU-written bytes is ours. The console has no such step.
- **Descriptor heaps.** On the GDK, GPU-visible descriptor heaps are plain write-combined memory, written by CPU
  stores and read uncached. There is no cached read-only alias any more
  (`[kit-ref:2ab7229e]`, "[REDACTED: kit quote]"). Copies
  from any heap are allowed (`[kit-ref:f1533fe9]`, Descriptor heaps). Nothing tells the runtime which
  slots changed: the title just stores.
- **Aliases.** One physical page may be mapped at several addresses, and all mappings must use the same cache
  attributes (`[kit-ref:e9704767]`, Remarks). A write through one
  address is a write at every alias.
- **Faults and frame pacing.** Pages are resident at allocation, so a title store never faults on the console
  (MAX-GDKX-TRACKING-1 §1). Frame pacing comes from WaitFrameEventX/PresentX
  (`[kit-ref:f03dc5b6]`; see
  MAX-DRAIN-1 §1).
- **Kit silent:** shaders that store through views picked from the heap by a computed index (bindless UAV stores)
  have no separate rule. They are ordinary GPU writes to unified memory. Host sections, host thread counts and
  list-recording threads are also not covered by the kit; it only says title cores are the title's alone.

## 2. Per-draw cost comparison (does their lower us/draw hold?)

| | theirs (README + findings.md) | ours (batch6 / lean-diag 003200) |
|---|---|---|
| PC | Ryzen 5 7600X (6C/12T) + RTX 4060 Ti 16 GB, PCIe 4.0 x8 | Ryzen 9 9950X3D (16C/32T) + RTX 5080 |
| profile | Series X, 2560x1440 output, title DRS from 1080 | Series S, cap 32 lists in air |
| frame | 57-60 ms median at ~10,500 draws | 46-47 ms at ~6,400-7,000 draws |
| frame / draws | ~5.5 us | ~6.6-7.4 us |
| submitting thread "preparing" | 48 ms/frame (copies 17.6 ms, 65 MB) [T, findings.md:827-830] | 26.8 ms at 6,367 draws (copies 13.6 ms, 75 MB) |
| preparing / draw | ~3.7-4.6 us (10.5-13k draws) | ~4.2 us |
| list recording | 36k-47k calls, 230-340 ms over 8 threads (6 on the 7600X) | 47,013 calls in 197 ms over 8 threads |
| card | 56 ms timed, 92-96 % busy: **card-bound** [T, findings.md:817] | 13.7 ms "on the GPU"; 12-14 ms/frame waiting at the **cap of 32** |
| lists in air | 256 (`LATE_WAIT_LISTS` default, host.rs:3739-3752) | 32 (launcher), because 64 stretches NPCs |

**Verdict: their lower us/draw is not a CPU win.** Frame time divided by draws has no meaning for a card-bound
frame. Their own fits are about 47-57 ms fixed plus 2.0-3.8 us per extra draw (findings.md:652, 697-699). Series
X also means more cheap draws per frame. Their preparing per draw (~4 us) is about the same as ours, on a slower
CPU. Our real gap is the 12-14 ms we wait at cap 32, which they do not pay at 256. At cap 64 our own same-spot A/B
gave ~5.6 us/draw against 7.2 (WORKBOARD 04:13), which is their figure. So the perf lever is the same as the
stretch lever: whatever lets us leave cap 32 cleanly. CPU-prep items are second.

Where the comparison does not hold: Series X against Series S, so draws, LOD and buffer sizes differ. A 4060 Ti on
x8 is bus-starved; our card is not. A 6-core CPU makes thread-count findings non-transferable. Their DRS sat at
1080 lines. All their A/Bs are 4 s turns within one run (`LEONIDA_AB`), standing or walking, on their saves.

## 3. Candidates ranked

Format: their sha / file:line | what it does | numbers | kit | ours | judged by us? | effort | verdict.

### #1 Picked-writes declaration on: `PICKED_WRITES` stage 1 (stretch lead, then cap 64)
- **Theirs:** default switched to stage 1 on 2026-11-29 (`d3d12/crates/leonida-gpu/src/picked.rs:55-82`). They took
  it after aki-gta6/aki-runtime 975f161, whose fix was for "skinned characters' torn and flashing triangles (a
  refresh had put title memory's older bytes over what the skinning passes wrote)". They run 256 lists in air with
  it on.
- **Numbers:** [T] by 4 s turns standing, 87 phases in 19 views, 4060 Ti: frame -0.02 +-0.75 ms, card +0.06, submit
  +0.08, so it costs nothing. 60 of 575 heap-UAV buffers were found written through picked views; 507 MB/frame
  declared. A recorded 598-frame tour had no fault. They never measured "stretch" by name. aki's report is [A]
  for us.
- **Kit:** moves **toward** the contract. On the console a GPU write is final and nothing of the runtime ever
  puts older title bytes over it. Declaring these writes stops our refresh from doing exactly that. The kit has no
  rule on picked views as such.
- **Ours:** the **same mechanism is already in our tree, default off, and never set by any launcher**:
  `crates\victory-gpu\src\picked.rs:58-65` (stage from `VICTORY_PICKED_WRITES`, `_ => 0`), hooks at
  `draw.rs:1392-1420` (heap pass collects UAV views), `draw.rs:2293-2294` (`runs_in`), `host.rs:3230` (`found`),
  `host.rs:7944-7951` (`card_before` declares), and the log at `picked.rs:324`. MAX-STRETCH-1 #4 (heap pass for
  index-picked buffers, `draw.rs:2731-2741`) is the path it closes.
- **Judged?** No. `PICKED_WRITES` appears nowhere in WORKBOARD or the launchers. It is not one of the judged
  stretch fixes (refresh_from_writers 0/1/2, fill_on_card, card_fill_copy, resend_split, stretch_fix 1/2, flight
  capture, present drain 1/2, frame-event gate).
- **Run question:** at the stretch spot, cap 64, drain 0, flight 0: with `VICTORY_PICKED_WRITES=1` set *inside*
  the launcher (launchers wipe VICTORY_ vars, WORKBOARD 04:18), does the user still see stretch, and what are ms at
  matched draws? Answering log lines: `a shader stores through views it picks from the heap (VICTORY_PICKED_WRITES=1)`
  (once per shader) and `views picked from the heap, per frame ...: N MB declared ..., M of them found written`.
  Stretch was seen within 1-2 min of walking among NPCs.
- **Port design (S), only if we want it live:** keep `picked.rs` as is and turn `stage()` into a `perf::Live`
  switch (`picked_writes`, 0/1/2, default 0) read per submission. Keep the found set and the slice cursor alive
  across a switch to 0, so switching back on does not need 30 frames to find buffers again. Invariant: at stage
  >= 1 every buffer in the found set is declared by each submission that runs a picking shader (`runs_in`), before
  its refreshes (`Host::submit`). Test: a buffer found written through a picked view is declared and no refresh
  inside that flight touches its range; at stage 0 nothing is declared.
- **Safety:** their code adds nothing here. The risk is ours: stage 1 does not land. What a picked view writes
  once, before the buffer is found, stays on the card (`picked.rs:28-31`). That is the right failure: old title
  bytes are never sent over it.
- **Effort:** zero code to test (launch-time env); S to make it live. **Verdict: TEST-FIRST, top of the next
  batch.**

### #2 Alias-aware scoped forgetting + scoped flush after a title write (`COPY_SCOPED` 1d22590b9, merged with [trustno1 #3524](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/3524) (i))
- **Theirs:** `host.rs:9661`, `9707` (Step::Copy and Step::Placed call `title_written_at(dst,len)`),
  `host.rs:10501-10544` (`copy_scoped`, `written_places`), `host.rs:11280-11316` (`title_written_at`,
  `forget_ahead`), `inplace.rs:416-445` (`shown_anywhere_else`). With the switch on, a copy or placed write
  forgets only the refreshed-ahead copies whose range touches the written bytes, or any 64 KiB page at another
  address that shows one of the same physical pages. Above 256 such pages it forgets all. Step::Run still forgets
  all.
- **Numbers:** [T] RX 6800, new game, 4 s turns, 185 world phases: frame -2.2 +-1.0 ms median, -2.5 +-1.2 mean,
  -3.4 +-2.4 p90. About 13 scoped forgettings a frame kept ~1,600 copies.
- **Kit:** neutral to the contract (bookkeeping only). The alias rule is the kit's own: a write at A is a write at
  every alias of A (`[kit-ref:e9704767]`).
- **Ours: partial.** `host.rs:12956-12974` `title_wrote(dst,len,keep)` ([Vice-Tay #388](https://github.com/TaynanGT/Vice-Tay/issues/388), `VICTORY_KEEP_AHEAD`,
  live, default 0) already scopes forgetting for Step::Copy (`host.rs:12110`) and for Step::Placed only when `free`
  (`host.rs:12146`). Two differences matter:
  (a) it falls back to forget-all whenever `inplace::shown_bytes(dst,len).is_some()` (`inplace.rs:475-489`), which
  is true for **any** view-mapped memory, aliased or not. So it never scopes in the title's physical-page memory.
  Theirs falls back only for pages shown at two or more addresses, and then lists those addresses.
  (b) like theirs, it still calls `self.flush()` (`host.rs:13184`) unconditionally. That is the 46 flushes and
  11.5 ms/frame of refreshes in our preparing line. [trustno1 #3524](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/3524) (i) (scout 0515 item 3, [T] 5080 Laptop prep
  151-172 -> 33-42 ms) flushes only refreshes that overlap.
- **Judged?** Partly. KEEP_AHEAD got one pair on mod17 (WORKBOARD 05:48, "neutral/worse"). That pair is
  confounded by draws: on 48.5 ms at 7.1k draws is **6.8 us/draw**, off 41.7-44.1 at 5.5-6.1k is **7.2-7.6**.
  It kept 99.7 % of what it examined (mod17 log, `refresh ranges after narrow title writes`). The alias-aware
  fallback and the scoped flush were never run. The batch7ports agent already holds #3524 (i).
- **Port design (M), one live switch `scoped_title_write` 0/1, default 0, replacing the keep-path condition:**
  1. `inplace.rs`: add `alias_places(at, len, most) -> Option<Vec<(usize,usize)>>`. Return `[at, at+len)` joined
     with `[p, p+64K)` for every 64 KiB page p != own that shows the same `(section, offset)`, read from the
     existing `Views.pages` map (`inplace.rs:266-293`; `pages_twice == 0` means just the own range). Return `None`
     past `most` = 256 pages. Unlike `shown_elsewhere` (`inplace.rs:402`), do not skip pages shown in more than
     `MANY_VIEWS` places; give up (`None`) instead.
  2. `Batch::title_wrote` (`host.rs:12956`): when the switch is on, use `alias_places` instead of
     `shown_bytes(...).is_some()`. `None` means forget all, as now.
  3. Scoped flush: before the write, flush only when some pending refresh in `self.refreshes`/`self.index`
     touches the places. Otherwise leave the gathered batch pending. Invariant: a pending refresh whose range does
     not touch the places copies the same bytes before or after the write. So it may run later, provided it
     still runs before the first step that reads its copy, which the next forced flush (Step::Run, end of
     submission) guarantees. `self.textures.clear()` stays unconditional (cheap, and textures read title memory
     through their own checks).
  4. Placed: apply when `free || p.titles(air)` (theirs), not only `free`.
  5. Mapping epoch (the safety hole below): `inplace` keeps a `MAP_EPOCH: AtomicU64`, bumped under the views
     write lock on every view map and unmap. `Batch` stores the epoch at its start. If it has moved when
     `title_wrote` runs, forget all.
  Counters: kept, forgotten, forget-all by reason (`None`, epoch, Run). Tests: (i) a write in the middle of copy
  b's range keeps a and c; (ii) a page mapped at two addresses, written through one, forgets the copy at the
  other; (iii) a pending refresh not touching the write survives without a flush, and a touching one is flushed
  first; (iv) an epoch bump forces forget-all.
- **Safety hole in theirs:** `shown_anywhere_else` reads the `views()` snapshot without a mapping epoch. A view
  mapped between that check and a later refresh in the same submission is a new alias the forget never saw. Our
  step 5 closes it. Their switch also depends on `watch::once()` (one write-watch asking per submission). Ours has
  no such tie, because our keep path already notes writes through `watch::wrote` (`host.rs:12113`).
- **Verdict: TEST-FIRST.** Hand items 1, 2, 4 and 5 to the batch7ports agent next to #3524 (i), as one switch.
  Judge by live A/B at matched draws (us/draw), not ms.

### #3 Faulting title stores done beside the guard: `STORE_BESIDE=1` (zero code)
- **Theirs:** play-nvidia.ps1, `LEONIDA_STORE_BESIDE='1'`. A store that faults on a guarded block is done through
  our own view of the page, and the block stays read-only.
- **Numbers:** [T] 4060 Ti, 4 s turns: standing -0.56 +-0.30 ms (1440) and -2.36 +-0.32 (1080, where the CPU is
  more of the frame); walking -1.7 +-0.7 combined over three runs. 1.4-1.7 M stores/run done beside the guards, no
  "title memory not written", and frame scans no worse (findings.md:660). Follow-up [T]: rewriting the 11 hottest
  store sites at load (`WRITE_SITES`) removed 1,000 faults/frame but did not change the frame (findings.md:1124-1130).
- **Kit:** toward the contract. On the console a store never faults; fewer protection changes and lock waits.
- **Ours:** the same code path exists, off, and no launcher sets it: `titlewrite.rs:69-78` (`asked_for!`), with
  atomics and `lock`-prefixed forms decoded (`titlewrite/decode.rs:152`, `:404-406` via `fetch_update`). Our
  lean-diag line: guards' lock 603 waits, 33.5 ms of all threads' time per frame; 8.6 ms waiting for the guards
  and 6.0 ms changing protections in the asking line. That is title-thread time on the frame's chain, and the
  freeze surface.
- **Judged?** No (no WORKBOARD hit for STORE_BESIDE or COPY_BESIDE).
- **Run question:** guards' lock waits and ms per frame, and the frame at matched draws, with it on. Also: no
  `title memory not written`, no new flicker. Stack it in the same batch as #1; it is independent (CPU fault
  path, not refresh).
- **Port design (S), only for live A/B:** make `stores_on()` a `perf::Live` (`store_beside`, default 0) read at
  each fault. A switch flip cannot leave a block half-handled, because a store is decided at its own fault.
- **Safety, to check before the run:** (a) the emulated store must be the same width and atomicity as the
  original (ours uses `AtomicU*::from_ptr` on the alias for RMW; check that plain `mov` stores of 16 bytes and
  `movnti`/streaming stores open the block instead of being emulated); (b) a store that crosses a 64 KiB block
  boundary must open both blocks or be refused; (c) RIP advance and flags for RMW ops are covered by decode tests.
  Their code gives no evidence either way: re-read our `titlewrite.rs` store path with these three in mind.
- **Effort:** zero code to test. **Verdict: TEST-FIRST (zero code).**

### #4 Lists' scratch in GPU_UPLOAD (ReBAR) memory: `SCRATCH_CARD`
- **Theirs:** `host.rs:2414-2453` (`scratch_card`, separate `SPARE_CARD` pool capped at 256 MiB). On when the card
  budget is >= 9 GiB. Constant buffers of fresh tables, unaligned root CBVs, the batch job table and expanded
  vertices go to `D3D12_HEAP_TYPE_GPU_UPLOAD`, written by the CPU only.
- **Numbers:** [T] 4060 Ti on PCIe 4.0 x8, 4 s turns: moving card busy -1.70 +-0.41 ms; standing card -0.92,
  frame median -0.91 +-0.63, mean -1.47 +-0.65.
- **Kit:** toward. The console's command/constant memory is write-combined GPU-local memory (their
  XMemVirtualAlloc census: `0x8404` WC, GPU execute-read) that the CPU writes and the GPU reads at full speed.
- **Ours:** no. `take_chunk` (`host.rs:2653-2665`) uses `upload_buffer` in system memory. `mapped_card_memory()`
  (`host.rs:15206-15240`) already probes `D3D12_HEAP_TYPE_GPU_UPLOAD` support.
- **Judged?** No (only WINDOWS_BAR_MB, a different thing: neutral at 15:40).
- **Port design (M):** a live switch `scratch_card` 0/1 read when a chunk is taken. A second spare pool for card
  chunks (cap 256 MiB idle). Same chunk sizes, offsets and fence lifetime as the upload chunks: a chunk is reused
  only after its list's submission has landed, as now. **Never read** a card chunk on the CPU: all fills go through
  `safecopy`, so review every reader of `Chunk.data`. Fall back to upload memory if GPU_UPLOAD is not offered or
  creation fails. Test: a chunk from each pool gives the same bytes at the same GPU VA offsets; a switch flip only
  affects chunks taken afterwards.
- **Where it does not transfer:** our card is not on x8 and not bus-bound like theirs, so expect less.
- **Verdict: TEST-FIRST, after #1-#3.**

### #5 Per-thread memory of loose-window lookups: `QUICK_FIND_WINDOWS`
- **Theirs:** d27ba8b68, `shadow.rs:6005-6075`, `6207-6260` (`quick_windows`, `found_window`, `LOOSE_CHANGED`
  bumped in `loose_taking`). This is the window half of gmanka/fxceless 32be36d (FX #1237, SCOUT-INTEL:1420, [T]
  ~14 ms there).
- **Numbers:** [T] RX 6800, 4 s turns, two sessions: frame -2.4 +-1.5 and -0.9 +-1.0 ms median.
- **Kit:** silent (host bookkeeping).
- **Ours: partial.** The buffer half is in: `shadow.rs:7237-7290` (`BUFFERS_CHANGED`, `FOUND` 1,024 entries per
  thread, `found`/`remember`), used by `lookup_with` at `shadow.rs:7421-7445`. An ask outside every buffer goes
  to `loose(...)` under the windows' lock every time.
- **Port design (S):** add `LOOSE_CHANGED: AtomicU64`, bumped SeqCst right after **every** write-lock take of the
  loose-window table (insert, remove, replace), before any change. Theirs bumps only on removal; insertion of a
  window that replaces another must count too. Add a second thread-local table keyed by (address, len) holding
  (both counts at answer time, `Weak<Shadow>`). Lookup: read both counts, probe, `upgrade()`, SeqCst fence,
  re-read both counts; serve only if both are unchanged. Cache **positive answers only**, and only when `!fine()`
  (whole 4 MiB grid windows, no tails), since otherwise the answer depends on neighbouring windows. Live switch
  `quick_windows` 0/1. Tests: a window removed or replaced after an answer is never served from memory; a buffer
  registered over the range invalidates through `BUFFERS_CHANGED`.
- **Verdict: TEST-FIRST, low cost.** Our list threads have slack, so the gain is mostly on the submitting thread's
  heap pass.

### #6 Title physical pages in 16 MiB sections: `SECTION_MB=16`
- **Theirs:** `leonida-hle/src/modules/xmem.rs:690-735` (`section_pages`; their port of Op-lite e5e7120 /
  [trustno1 PR #44](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/44)).
- **Numbers:** [T] 4060 Ti, one 4-minute walking run each, from the same save: memory held for mapping changes
  43.2 -> 8.9 ms/frame, mapping thread 46.2 -> 20.7, mean frame 111.6 -> 94.4 (findings.md:647). 47 % of the
  mapping thread was `ZwUnmapViewOfSectionEx`.
- **Kit:** silent on host sections. Toward the contract in effect: mapping is cheap on the console.
- **Ours:** one pagefile section per allocation (`victory-hle\src\modules\xmem.rs:960-1000`, "the title asks for
  6.1 GiB at once").
- **Bears on:** streaming refresh latency (done->refresh p99 1.3 s), mapping-lock freezes, and low RAM (scout 0515
  #3650 part 1 found a commit leak in a related section path).
- **Port design (M-L):** split a physical allocation into sections of N MiB (live at allocation time only:
  launch-time switch, default 0 = one section). Every consumer that assumes one section per allocation (inplace
  views, `page_window`, DirectStorage writes over a section bound, `inplace::beside`) must accept a range that
  spans sections. A range over a bound gets no in-place window and is written run by run. Test: map, alias and
  unmap across a bound; a DirectStorage write spanning two sections lands whole.
- **Verdict: WATCH -> TEST-FIRST** once we have our own mapping-hold ms per frame (not checked here).

### #7 Descriptor stores mark their slots: renderer port #2, `PORT_DESCRIPTORS`
- **Theirs:** 2aea01bca, `port_descriptors.rs` (from Belobug d3cf70dc). The title's six descriptor-record stores
  (two functions, exe 1.0.2.1) are patched at load to set a byte per slot. `memcpy`/`memmove` imports are wrapped.
  `sync_heaps` reads only marked slots, and a write-watch fallback every few frames counts writers the patches
  missed (~1/frame).
- **Numbers:** [T] RX 6800, 106 phases: frame -3.4 +-1.4 median, -6.0 +-3.3 p90.
- **Kit:** neutral. Descriptor writes are plain stores into WC memory (§1); the marks are only tracking.
- **Ours:** the "before" design: `descriptor.rs:466-569` (write-watch pages, every slot read and compared). Lean-diag:
  319 pages, 222k slots looked at, 7.4 ms on its threads, 1.3 ms waited on the submitting thread plus 1.4 ms
  "heaps' records". So our ceiling is about 2.7 ms of preparing.
- **Safety/fragility:** a binary patch tied to one exe build; missed writers rely on a fallback that leaves a slot
  stale for a few frames. We would need our loader's site rewriter (`titlewrite.rs:273` `VICTORY_WRITE_SITES` exists).
- **Verdict: WATCH (L).** Worth it only after #1-#4.

### #8 Submitting-thread lean pack (VIctory-lap ideas): LIST_FRONTS, FRONTS_LEAN, SEND_TAKE_BESIDE, CLOSED_AHEAD, KEEP_BY_LIST, ENTRY_ONCE
- **Theirs:** `host.rs:10690-10782`, `host/send.rs:213`, `list.rs:276`, `descriptor/host.rs:2072`, `draw.rs:7137`.
- **Numbers:** [T] submitting thread -0.5 to -0.8 ms each; frame -0.3 to -1.3 each. Check modes compared 78k fronts
  and 21.9k takes with 0 differences (findings.md:961-969, 1082-1090).
- **Kit:** silent. **Ours:** none by name or function; we have none of these.
- **Verdict: WATCH (M as a set).** Each is small; take them after the cap question is settled.

### #9 Aliased-view copy texture-to-texture: `ALIAS_DIRECT` (card time)
- **Theirs:** `texture.rs:262-290`. An R32_UINT -> R9G9B9E5 alias copy goes in one CopyTextureRegion instead of via
  a buffer.
- **Numbers:** [T] timing run 3.6 -> 1.9 ms; 4 s turns: frame -2.6 +-0.9 of 78.
- **Kit:** toward (the console reads the alias in place, with no copy). **Ours:** through a buffer (`texture.rs:174`).
- **Port design (S):** gate on the D3D12 format-conversion copy capability at device creation; otherwise keep the
  buffer path. Live switch `alias_direct`. **Verdict: TEST-FIRST (card side; smaller on a 5080).**

### Skipped or watched
- **Six list threads (dc64c3685), SKIP.** [T] -0.83/-0.94 ms on a 6-core CPU where title threads waited for a
  core. Kit: title cores are the title's. On 16 cores our THIN_THREADS=12 was judged no gain (WORKBOARD 13:30). A
  launch-only `VICTORY_THIN_THREADS=6` is possible (`list\thin.rs:316`) but not worth a run alone.
- **AHEAD_SPLIT (b5cb6f588) and VIEW/RECORD_THREADS_WIDE (ff1874c6f), SKIP.** Their own [T] gave no frame gain.
  Our heap pass already runs beside recording, with 0.4 ms waited at list close (lean-diag "pass over the heap's
  views").
- **PLACED_UNDECLARED / PLACED_TITLE, SKIP.** [T] 88.5 -> 73.9 ms there, but our "waited for flights" is 0.8
  ms/frame already (CARD_STEPS=2).
- **PORT_GUARD (renderer port #6), WATCH.** Faults take the guards' lock shared. [T] -0.47 +-0.18. Ours uses
  `guard_lock_split=1` instead; revisit only if #3 leaves lock waits high.
- **ASK_GAP_KB=8 MiB, WATCH.** [T] card -1.1, frame -0.3/-0.7. Ours is `ASK_TIGHT` (touching only); our watch
  asking is 3.1-4.3 ms/frame.
- **INDIRECT_BATCH 4 against our 2, WATCH (visual).** Their 2 clamped culling arguments before they were written
  (the sea's surface missing for a frame); they chose 4 for that. Ours runs 2 (launcher:131). If we see one-frame
  sea or culling holes, this is the lead.
- **PAIRED_FOR list of 44 programs (visual), WATCH.** Approximate 32-lane forms shaded the player's cap black in
  sunlight. The five decal-heap defrag programs gave white blotches unpaired. `02384a60fda6f2d0` is refused in
  ours every frame (lean-diag drop line). We have `emit\paired.rs` but no forced-paired list.

## 4. Our open problems against theirs

- **NPC/mesh stretch above 32 lists:** they run 256 and report no stretch by that name (gh issue search: stretch,
  stretched, NPC, spiky: nothing relevant). They do have aki's "torn and flashing skinned triangles" fixed by
  picked-writes declaration. That is candidate #1, untested by us and zero code. If #1 does not clean stretch at
  64, the remaining untried design is ours (ALIAS_ON_CARD, design B), and we could tell them about stretch at more
  than 32 lists in air.
- **Refresh of title memory the GPU still reads:** their model is the same as ours (relay, declared flights,
  `LATE_WAIT_LISTS`). The difference is #1. Their `RELAY=2` matches our VICTORY_RELAY 2 path (`host.rs:3778`).
- **"Dropped without a pipeline (0 being made)":** their code has the same unimplemented device slot 0x218 and the
  same drop accounting (`drops.rs`). In our lean-diag run the per-reason lines are 75/frame "a stage of the
  ray-tracing structure builder, which is off", 1/frame `refused [compute 02384a60fda6f2d0]`, and separately 685
  RT-hit shading left out. So most of the 76-190 are **by design with RT off**, not missing pipelines. The car
  hatch is unlikely to be a pipeline drop. Better leads: scout 0515 item 4 (two-pass skinned meshlet culling holes),
  or a capture. Check batch6's per-reason lines at the hatch spot to confirm.
- **Streaming texture refresh latency:** #6 (sections) is their biggest mapping-side change. They also run
  `REMAP_SPANS` ([T] -1.3 ms walking): a texture refresh waits only for a remap that touches its own memory. We
  have no equivalent by name (not checked by function).
- **Low RAM:** no new idea beyond #6. Their `COMMIT_FLOOR` cost 2.5x uploads for 1.6 GB (findings.md:656, off).
  `ALLOCATOR_TRIM` was no gain.
- **Freezes:** their fault costs 84 us = guards' lock wait plus protection change *under* the lock (findings.md:654).
  Our fix (protection changed after the lock is released, `guard_lock_split`) is ahead of theirs. #3 cuts the
  number of protection changes further.

**What they do worse (to tell them later; do not post):** (1) protection changes inside the guards' lock (our
split); (2) `COPY_SCOPED` has no mapping epoch (alias race, §3 #2); (3) `QUICK_FIND_WINDOWS` invalidates only on
window removal, not insertion or replacement; (4) `PORT_DESCRIPTORS` is a binary patch bound to one exe build;
(5) cap 256 with no stretch check by name. If #1 does not cover it, our stretch finding is worth telling them.

## 5. License

- Theirs: `LICENSE` and `d3d12/LICENSE` are GNU GPL v3; `d3d12/Cargo.toml:11` `license = "GPL-3.0-or-later"`.
  Per-file: one file carries `SPDX-License-Identifier: MIT`; a few carry their own copyright lines
  (`leonida-formats/src/texture.rs`, `leonida-gpu/src/streamline.rs`, `leonida-shader/src/gfx10/opcodes.rs`).
  Code they took from others keeps its source's license (README "Third-party code keeps its own license").
- Ours: `build-max-batch6\LICENSE` GPL v3, `Cargo.toml` `GPL-3.0-or-later`. So the licenses are compatible.
  Copying code would be legal but would carry the GPL duties to keep copyright notices and mark changes.
- **Verdict: re-implement ideas only.** That needs no attribution under the GPL, because ideas are not covered. It
  matches the user's rules: no merge or copy, and no credit or mention of mandy/Leonida in code, commits or
  release notes. Keep their file text out of our trees and briefs; this note cites paths only.

## 6. Not checked

- Their C++/Vulkan "runtime" (most of the 788 open issues are about it, not about `d3d12/`).
- `REMAP_SPANS`, `RETIRE_QUEUES`, `PAGE_ASK`, `SMALL_BUFFER_POOL` against our functional equivalents (we lack them
  by name only; `VICTORY_UPLOAD_POOL=1` may overlap SMALL_BUFFER_POOL).
- Our own mapping-hold ms per frame (needed to rank #6), and batch6's per-reason drop lines at the hatch spot.
- Whether our `titlewrite` store path handles 16-byte stores, streaming stores and stores across blocks (#3 safety).
- Their docs/ tree beyond `d3d12/docs/findings.md` and `scripts/play-nvidia.ps1`. The 17k commits were not swept;
  only the four named, plus `picked.rs`, `port_descriptors.rs` and the quick-windows history.
- The format-conversion copy capability name for #9.
