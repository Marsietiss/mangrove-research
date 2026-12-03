# MAX-WCNOBACK-1: no copy-back into big write-combined buffers (#462) + texture spans (#3524 fc05a1b5) (2026-11-30)

Branch `exp/max-wcnoback`, worktree `build-max-wcnoback` (own `target\`), from exp/max-batch7ports 40e1e6bc3.
Commits: d6c497ddc (item 2), 118dd5616 (item 1), a12a061a3 (item 1 frame line logged under `victory_gpu::host`). Tip **a12a061a3**.
Not pushed, no game run, no release exe built (only `cargo test --no-run`, `cargo build -p victory-hle`, `cargo check --features diagnostics`).
Kit: GDKX 10.0.26100.9661, `[kit-dir:52e6d8ab]`, docs root `[kit-docs-root]/` (`KIT\` below). Paraphrased, nothing copied.

## 1. Kit answer (question 1)

**May the title read write-combined (WC, 0x400) memory? Yes. It is legal but slow, and the kit tells titles to avoid it. Nothing ever
copies GPU writes "back": there is one copy of each byte, so a CPU read after the title's fence sees the GPU's bytes.**

1. What WC is. The CPU does not cache it and combines its writes. The GPU caches it non-coherently ("garlic"). Before the GPU reads CPU writes,
   the CPU's combine buffers are flushed and the GPU's caches for the range are invalidated
   (`[kit-ref:0238014e]`, the three map types; `[kit-ref:2ab7229e]` and
   `[kit-ref:8404e421]`, the protection tables). The cache mode is fixed when the memory is reserved. A later
   commit asking for a different mode is silently ignored (`[kit-ref:0c95a724]`, remarks). One page cannot
   be mapped twice with different cache modes (`[kit-ref:d132d0a4]`).
2. CPU reads are allowed, just discouraged:
   - The GDK dropped the cached read-only alias of shader-visible descriptor heaps, so CPU reads of those heaps are now uncached reads of WC
     memory (`[kit-ref:2ab7229e]`, descriptor heap section). Titles do read WC memory, and it works.
   - Reading through the pointer `D3D12XboxGetWritePointer` returns is discouraged because that memory is WC
     (`[kit-ref:39f69e63]`).
   - `Map`: do not CPU-read upload or WC heaps (`[kit-ref:d6fd3e6f]`).
   - `CopyDescriptors`: the source must not be shader-visible, because WC is too slow to read (`[kit-ref:b185f50f]`).
   - None of these is a hardware or contract ban. They are about speed.
3. Nothing copies anything back. Memory is unified, so a shader's bytes are in title memory once the GPU's caches are written back (end of pipe /
   fence). The CPU reads exactly those bytes after the fence. MAX-STRETCH-1 §1.4 and the kit's fence rules
   (`[kit-ref:3f277511]`) say the same. The kit says nothing about host copies, because the console
   has none.
4. **So skipping the copy-back is not the console contract in general.** It matches the contract only for bytes the title's CPU neither reads
   nor rewrites after the GPU writes them. For a title CPU read of such memory to be correct, the GPU's bytes must already be in title memory when
   the title's fence says done. Our normal path guarantees that: fences signal after the landing. With `wc_no_back` on, a kept range never lands,
   so a CPU read of it sees the bytes from before the GPU's writes.

## 2. The old objection, and why this version is safer (but still not safe by contract)

The earlier idea was WORKBOARD 11-28, `attr_skip=2`, dev.17/dev.18. It skipped the card-copy **fetch** of every piece whose title address had the
WC kind (diagnostics builds only, no size limit, any copy including windows). It was closed for these reasons:
- 07:10: a read probe found 71 title read sites of WC pages the GPU wrote and the title never did. All were in one 1.3 GB allocation
  (0x4fd00000), plus a VCRUNTIME memcpy. "attr_skip=2 NOT safe as is."
- 07:50: 5089 title reads, all in that one allocation, in only 75 blocks of 64 KiB.
- 08:35: "attr_skip DEAD". The title CPU-wrote into skipped blocks 42.5 times per frame (515 blocks), and 16.2 MB per frame of the skipped bytes
  sat in title-written blocks. "The -3.4 ms came from skipping bytes the title uses (Fable's write hole is real)."
- The write hole is this. After a skipped fetch, the copy's CPU side keeps the old bytes. A title write into a page then sends the **whole page**
  up from title memory, which takes back what shaders wrote in the rest of that page. A same-value write is also invisible.

What is different here (`crate::wcnoback`, `Shadow::wc_card_only`):

| Old attr_skip | wc_no_back |
| --- | --- |
| Every WC piece, any size | Only copies of title buffers of at least `VICTORY_WC_NO_BACK_MIN_KB` (1024). The tester found that small WC results the title reads (exposure) turn cutscenes dark at MIN 0: 3,245 WC copies, median 4 KB, 82 of 1 MB or more. |
| Windows included (4 MiB whatever the buffer is, let go when idle, so the bytes are lost) | Only title-buffer copies in card memory. No windows, no PC-memory copies, none in place or mapped. |
| Refresh sends whole written pages over the GPU's bytes (the write hole) | The copy is switched to `keep_stores()`: only the dwords the title changed go up. Test `a_copy_left_on_the_card_sends_only_what_the_title_changed`. |
| Other host copies of the same bytes kept reading title memory | Refused if another copy holds part of the memory when it starts (`others_hold`). Spoiled (copied back again) when a later copy (`Shadow::new`) or a texture (`Staging::refresh_in`) meets it, or when the memory is freed or unmapped. Also refused for unwatched memory (a refresh would send it whole), physical-page views (another address may show the bytes) and lazy copies. |
| Fetch skipped, declare/compare kept | Nothing declared: no snapshot, hash, compare, fetch or landing. This also covers the landing path, so the lean exe benefits. |

**What still breaks it, and what happens then:**
- (a) **A title CPU read of a kept range ≥1 MiB.** We do not know whether the 75 read blocks of 11-28 lie in big title-buffer copies. If they
  do, those reads get stale bytes for as long as the switch is on. Symptom: wrong read-back-driven state (exposure or brightness,
  occlusion/visibility, streaming feedback), so dark or bright screens, popping or missing objects. No crash.
- (b) **A same-value title write over a GPU byte** (for example a counter reset to the value title memory still holds). It is lost, and the card
  keeps the GPU's value. The frame line's "runs the title changed" shows whether the title writes these ranges at all. ~0 is fine.
- (c) **A spoil.** A copy, texture or remap meets a kept range. GPU bytes written before the spoil and never rewritten stay on that card copy
  only. Per-frame outputs (skinning) heal within a frame. The counters say how often this happens. If spoils are frequent, our tree aliases these
  buffers and the port cannot be safe here without more work.
- (d) **Our own host reads of title memory under kept ranges** (a host step reading GPU output). We know none for indirect arguments, which are
  clamped on the GPU from the copy. Not counted.
- (e) **Switching 1 -> 0 live** leaves the GPU bytes written during the on-phase unlanded until the GPU rewrites them.

**Verdict: not contract-safe. Conditionally safe for big GPU-produced, CPU-ignored buffers (skinning output), which is the tester's case.
Default 0, TEST-FIRST.** In the judge run, the eye check (no dark or missing things) plus spoil ~0 and title-changed ~0 is the acceptance test.
If it passes and we want proof for (a), the next step is a diagnostics run with the read probe armed on the kept spans (the probe exists:
`crate::probe`, PROBE_CLASS=wc).

## 3. Design (item 1)

- `crates\victory-hle\src\modules\xmem.rs`:
  - `XMemVirtualAlloc` notes a reservation with 0x400 (`victory_gpu::title_memory_write_combined`). Commits are not noted, because the mode is
    fixed at reserve.
  - `title_virtual_free` with MEM_RELEASE (not a placeholder split or join) forgets it. A release inside a region forgets the whole region.
  - This runs in lean builds and does not depend on `allocclass`.
- `crates\victory-gpu\src\wcnoback.rs` (new): the region registry, `min_bytes`, the spans of kept copies (`SPANS`, with `ANY` as a one-load fast
  path), spoil, the counters and the frame line.
- `crates\victory-gpu\src\shadow.rs`:
  - `Shadow::gpu_writes`: after the in-place check, `wc_keeps()` returns early (counted). It is `WC_NO_BACK.on() && wc_card_only()`. With the
    switch off nothing is looked at, so the old path is byte-identical.
  - `wc_card_only` decides once per copy: NOT_WC / SMALL / REFUSED(kind, unwatched, views, shared) / CARD_ONLY. It stays undecided while the
    copy has not been refreshed or the tables are busy. On CARD_ONLY it calls `keep_stores()`, registers the span, and checks again for a copy
    that raced in.
  - `Shadow::new` calls `wcnoback::copy_made` (spoil). `take_now` counts title-changed runs in kept copies. New field `wcnb`.
- `texture.rs` (`refresh_in`) and `watch.rs` (`title_memory_unmapping`, `title_memory_freed`): spoil hooks, which cost one atomic load when no
  copy is kept.
- `perf.rs` / `modmenu.rs`: live switch `wc_no_back` (0, 1, alt) registered in ALL and SWITCHES.
- Frame line (logged under `victory_gpu::host`), for example:
  `write-combined copies per frame (wc_no_back=1, VICTORY_WC_NO_BACK_MIN_KB=1024): N ranges skipped, X MB not copied back, N ranges below
  MIN_KB copied back, N ranges refused copied back, N runs the title changed in them; since the start K copies left on the card (M MB),
  refused a kind / b unwatched / c views / d shared, spoiled by e copies / f textures / g memory changes`.
- The "kept" log line (start and length of each kept copy) needs `victory_gpu::wcnoback=info` in VICTORY_LOG.

## 4. Item 2 (#3524 fc05a1b5)

- `Batch::textures` (host.rs) is now `ByCopy<(from, to)>`, keyed by the staging address with the texture's title-memory span (`texture_due_at`,
  from `Staging::memory()`). This applies on both the Step::Texture path and the `refresh_front` / wide_textures path. `texture_due` (tests)
  uses the whole address space, so any write makes it due.
- `title_written_at` (written_at=1 only):
  - The refreshes flush only if one reads the written bytes, as before.
  - Otherwise the due textures are refreshed only if one reads them. Before, any due texture forced a full flush.
  - `textures.retain(non-overlapping)` replaces `clear()`.
  - Aliased or empty writes do everything, as before.
- `title_written` / `title_wrote` (written_at=0) are unchanged: they still clear.
- The note at host.rs:3470 is `HostList`'s per-list set, not the Batch. It is untouched.

## 5. Tests (targeted, `--test-threads=1`, all pass)

- `shadow::wc_no_back_tests::wc_no_back_keeps_only_big_write_combined_card_copies`:
  - Switch off: nothing is looked at, the state stays UNKNOWN and nothing is kept.
  - Switch on: a 2 MiB WC card copy is kept (CARD_ONLY + keep_stores).
  - 64 KiB WC is SMALL, non-WC is NOT_WC, a PC-memory copy is refused. All of these are declared as before.
  - A later copy, a texture, or the memory freed each spoil it. A released region is no longer WC.
- `shadow::wc_no_back_tests::a_copy_left_on_the_card_sends_only_what_the_title_changed`: a kept copy sends dirty (400, 404), while the old path
  sends the page whole.
- `wcnoback::tests::write_combined_regions_are_whole_and_go_on_release`.
- `host::batch::title_writes_at_range_only_invalidate_overlapping_textures`: a texture refreshed before a non-overlapping own write is not
  re-queued. An overlapping write re-queues only that texture. Empty writes and `title_written` re-queue all.
- `host::refresh_tests::written_at_does_first_whatever_reads_the_written_bytes` (the randomized no-lost-write test),
  `written_at_does_all_first_for_pages_shown_twice`, `narrow_title_write_*`, `host::batch::*`, `perf::tests::*` (registry: WC_NO_BACK first
  choice "0"), `host::modmenu::tests::perf_switches_match_their_module`.
- Also ran `shadow::` and `texture::` (79 pass). `cargo check -p victory-gpu --features diagnostics` passes.

## 6. Judge plan (one run, about 6 min, stop when answered)

- **Exe:** a release build of a12a061a3, or of it merged with exp/max-aliascard if that run is the next batch. Both items are switches or
  written_at-scoped and merge beside it. Expect trivial list conflicts in perf.rs ALL[] and modmenu SWITCHES[].
- **Launcher:** copy of `Play-max-batch7-flight.cmd` with these changes:
  - `VICTORY_LATE_WAIT_LISTS=256` + `UNLOCK=1` ("cap 256"), `VICTORY_WRITTEN_AT=1`, `VICTORY_WROTE_PARTS=1`, `VICTORY_FENCE_NARROW=1`.
    This is the 06:04 B stack: 36.9/37.8 ms at ~5.2k draws.
  - `VICTORY_WC_NO_BACK=0` at launch, `VICTORY_WC_NO_BACK_MIN_KB` unset (1024).
  - Add `victory_gpu::wcnoback=info` to VICTORY_LOG.
- **Phase S, stretch spot** (walking among NPCs; characters close, clock 12), live: `wc_no_back` 0 (40 s), then 1 (40 s), then 0, then 1.
  - Watch characters by eye for stretch spikes in each phase.
  - Watch for anything new while on: darker or brighter screen, missing or popping objects, UI.
  - Log lines to check:
    - "write-combined copies per frame": skipped > 0 and MB not copied back (the tester saw ~25 MB of skinning).
    - Spoils should be ~0 and stay flat.
    - Title-changed runs should be ~0.
    - "kept" lines name which buffers.
    - "compare passes" should drop under 1.
  - **Stop at once** (STOP-RUN) on dark, black or missing content in a 1-phase: that is (a) or (d). Record the kept spans.
- **Phase H, heavy spot** (FULL-STACK spot, walk ABAB): `wc_no_back alt`, matched-draw ms from the draws line (n >= 6, compared at ~5.2k).
  - Pass: at least 1.5 ms lower at matched draws, or the stretch gone in S with ms neutral.
  - Neutral and stretch unchanged: close the item (the stretch is not WC copy-back in our tree; MAX-STRETCH-1 already rated it low).
- **Item 2** has no switch of its own: it rides on written_at=1. Its check is the WRITTEN_AT line: "flushed the refreshes or textures they read"
  should drop against the written_at=1 numbers of batch7 (the tester saw 25-31 such flushes per frame left), with no new texture flicker.
