# MAX-LOWPRIVATE-1: the 32-bit graphics reservation through write-watched private memory (`VICTORY_LOW_PRIVATE_WATCH`) (2026-11-30)

Branch `exp/max-lowprivate` (worktree `W\build-max-lowprivate`, own `target\`), from `exp/max-titlewins` 0153d5750.
Source: POMXARK `LOW_PRIVATE_WATCH`, [trustno1-coder/VIctory-NVIDIA discussion #3556](https://github.com/trustno1-coder/VIctory-NVIDIA/discussions/3556), patch POMXARK/victory-pc-opt 4e591de
(read with `gh api`, GET/query only). Ported by hand, and redesigned where the patch breaks the console contract (s2).
Kit: GDKX 10.0.26100.9661, `[kit-dir:52e6d8ab]`, docs root
`[kit-docs-root]/` (`KIT\` below).
Paraphrased in my own words; nothing copied. No game was run, nothing pushed.

## 1. Kit contract (question 1 first)

**Q1. What does the console promise about the title's 32-bit (~185 MiB) reservation: mapping, aliases, remaps, caching? And
does backing it with private memory plus the OS write watch (instead of a section we map and alias) keep every alias and remap
the title can make there correct?**

What the kit says (own words):
1. **The 32-bit graphics flag only places the range.** The flag value 7 (`XMEM_GRAPHICS_32BIT_ADDRESS`, the title's flags
   0x7) puts the address the system picks in the low 4 GB; what is committed there is GPU-reachable. No other rule is
   attached to it: it is ordinary graphics memory below 4 GB (`[kit-ref:0c95a724]`,
   flag table).
2. **Cache behaviour is fixed when the range is reserved.** The reservation must say protection and coherency; no-cache and
   write-combine cannot be changed by a later commit (same page, `MEM_RESERVE` row and remarks). Our host ignores the
   console bits for the CPU (all write-back), so nothing changes there with this switch.
3. **A placeholder can be cut anywhere and replaced exactly.** A placeholder reservation is 2 MB aligned, can be split at
   4K/64K/2MB, and a piece can be swapped for a private allocation of exactly that size, and freed back to a placeholder
   (same page, `MEM_RESERVE_PLACEHOLDER` / `MEM_REPLACE_PLACEHOLDER` rows). That is what makes a per-mapping choice
   (private here, views there) legal on the host.
4. **Physical pages may be shown at several addresses, and a remap is a page-table edit.** `XMemMapPhysicalPages` maps pages
   into a reserved range; a map over mapped pages unmaps them first; a null page list decommits; the same physical pages may
   be mapped any number of times as long as every mapping has the same cache attributes, and a write through one address is
   seen at the others (`[kit-ref:e9704767]`, remarks and example; our AL-1, AL-3).
   Commits are not zeroed (`[kit-ref:0c95a724]`, first remark): a page shows **whatever the physical page holds**.
5. **Write tracking on the console is the kernel's page-table bookkeeping**, queried with `XMemGetWriteWatch`; it can fail
   during a GPU capture and the answer is then "unknown" (`[kit-ref:e95bdd5d]`;
   our MEM-7). There is no guard/fault mechanism to mirror.
6. **Kit silent** on how a host backs the range (no host copy exists on the console), and on CPU-side page-mapping copies
   (`CopyPageMappings` changes GPU page tables only, AL-5).

**Answer.** The console guarantees one memory per physical page, at every address that shows it, through map, unmap, remap
and aliasing; and nothing forbids the title from aliasing or remapping pages of the 32-bit range. So **private memory alone is
not correct by contract**: private memory is one copy per address. It is correct only where (a) no other address shows the
page while it is private and (b) the page's bytes move with it on every map, unmap and remap. The patch as published does
neither in general (s2). Our port keeps both: a mapping call becomes private only if none of its pages is shown anywhere
else; its bytes are copied in from the pages; any later attempt to show such a page elsewhere (map, scatter, page-mapping
copy from it) or to unmap/remap part of the run first puts the run back to views of the sections (bytes copied out, the
run read-only for that moment so no title write is lost); an unmap copies the bytes out into the pages. Caching: unchanged
(host is write-back for both). Write watch on private memory is the same kernel mechanism the console uses for this.

## 2. Alias finding

- **Our run logs cannot answer it.** No run log has per-call mapping addresses: xmem logs at `warn` in every launcher, and
  there is no mapping trace. The only census is `bvh-runs\20261129-081633-exp-lowram7000-series-s-play\victory.log`
  (xmem at info): **one** 32-bit graphics reservation, asked once, 185 MB at 0x3b080000 (protection 0x1, host kind
  0x42000 = reserve + placeholder, flags 0x7). None of the freezerun `bvh-runs` (9b..9f) logs xmem.
- **POMXARK's runs [A]:** five mapping calls into it, 47 + 100 + 10 + 1 + 27 MiB (752 + 1600 + 160 + 16 + 432 = 2,960 pages
  = 185 MiB), once at boot; "0 aliasing observed". Its detector only fires when a page already private is later mapped
  elsewhere: pages shown elsewhere *before* the mapping, scatters and page-mapping copies from the range are not checked.
- **The patch's own risks (read, 4e591de):** (1) reservation becomes `MEM_RESERVE|MEM_WRITE_WATCH` private, so no view can
  ever be mapped there: an alias is logged as an error and then silently diverges; (2) commit gives **zero** pages instead of
  the pages' bytes (DirectStorage data put in before the mapping is lost); (3) unmap is a decommit: bytes are **dropped**, so
  a page mapped again elsewhere comes back zero; (4) a page-mapping copy from the range finds no view and fails;
  (5) its `page_window` path writes the section while the title reads the private copy (fixed only in its later 0001).
- **Code facts (ours):** `CopyPageMappings` sources resolve through `Physical::slice_at`, i.e. views; scatter and
  `map_alias` can target or source any title address. The title's pool for tiled heaps is not known to be in this range,
  but nothing rules it out.
- **Conclusion:** aliasing of this range is *not observed* (one external tester, own detector) and *not excluded* (contract
  allows it, our logs are blind). So the switch is built to be correct either way, and **counts and logs every fallback**:
  the judge run answers the question directly (s5: expect `goes back to views` = 0, `kept as views` = 0).

## 3. Design (`crates\victory-hle\src\modules\xmem\lowprivate.rs`)

- **Launch switch** `VICTORY_LOW_PRIVATE_WATCH` (read once; unset/0 = old path). Off: the reservation is never noted and every
  added branch is behind a check of an empty map or an atomic that stays false: byte-identical behaviour.
- **On:** `XMemVirtualAlloc` notes the 32-bit graphics placeholder reservation of 16..512 MiB. It **stays a placeholder**
  (unlike the patch), so splits, joins and views work exactly as before.
- **Make private** (`XMemMapPhysicalPages` into a noted range, after the old unmap of what was there): only if every page is
  known, no page is shown at any address (`SHOWN`) and none appears twice in the call, and no DirectStorage write into pages
  is in progress (`GATE.try_write`; never waits). Then: split the placeholder piece, replace it with
  `MEM_RESERVE|MEM_COMMIT|MEM_REPLACE_PLACEHOLDER|MEM_WRITE_WATCH` (probed on this PC first: works, `GetWriteWatch` reports
  4 KiB pages, and frees back to a placeholder), copy in the bytes of every page that has any, note the pages as shown at
  their private address (so `shown_at`/`pages_shown` and the alias checks see them), tell the GPU side
  `title_memory_remapped` + `title_memory_allocated` (no `title_memory_view`: it is not a view). The GPU side then finds
  the range write-watched and asks the kernel instead of guarding (its existing `GetWriteWatch`-first rule).
- **Back to views** (`clear`, before any mapping change): a private run that a call maps over or unmaps in part, whose
  page is about to be shown elsewhere (map, scatter), or that is the source of a page-mapping copy, goes back to views:
  change-of-mapping lock (`title_memory_remapping_in`) taken, GPU side told `title_memory_unmapping`, run made read-only (a
  title write then faults, waits for the change and is made again on the view: `watch::came_back`), bytes copied out into
  the sections, released to a placeholder, pages mapped there as views. From then on it is the old path. A run wholly
  unmapped or mapped over is let go (bytes copied out, placeholder left).
- **Same mapping again** at the same address: nothing changes (as `map_first`'s rule).
- **DirectStorage:** `write_physical` writes a private page at its address (under the page map's read lock, so a run cannot
  be let go mid-copy); `page_window` is not given for private pages (the buffered path is used); a window in progress holds
  `GATE` shared so no run is made private under it, and is dropped before the stream notice (dstorage.rs, `into_pages`).
- **`VirtualFree` by the title** over a private run is refused (error 87), as the host refuses it on a view.
- Logs (target `victory_hle::modules::xmem`, info/warn): reservation noted; each run made private (pages, MB, pages copied
  in); each fallback (`goes back to views`, with the reason); each let-go; mappings kept as views (shown elsewhere), host
  refusals (power-of-two counts).
- Not done: `XMemVirtualQuery` reports `MEM_PRIVATE` for those pages (its only caller, the BVH builder, reads flags and
  state). Commit: up to 185 MB more private commit; the section pages are only committed where something wrote them.
  In-place heaps (`VICTORY_INPLACE`, off) over a private run would make the fallback's protect/release fail (logged as an
  error, the run then stays private): zero-copy work must let them go first (`inplace::title_memory_freeing`).
- Risk to read in the judge run: our own landings into the range are now CPU writes the write watch sees (as in the title's
  other private heaps, handled by the existing landed/echo rules), where views got them "beside" the guards. If `copies`
  rise instead of fall in B, that echo is the first suspect.

## 4. Tests (all pass; debug test build, `--test-threads=1` unless said)

New, `crates\victory-hle\src\modules\xmem\lowprivate\tests.rs` (7; also 13 runs in parallel, all green):
- `every_cpu_write_in_a_private_run_is_reported`: two private runs (40 + 24 pages), 300 randomized rounds of 0..23 CPU
  writes: the kernel names exactly the written 4 KiB pages, no more, no fewer.
- `bytes_go_in_and_out_with_the_pages`: streaming bytes put in before the mapping are there (copy-in), a never-written page
  is zero, a streaming write after it lands at the private address and is seen by the write watch, `page_window` is refused
  there, `shown_at` names the private address, the same mapping again is a no-op, unmap + map elsewhere keeps every byte,
  `VirtualFree` over the run is refused.
- `an_alias_of_a_private_page_falls_back_to_views`: a private page mapped at a second address: the run goes back to views
  (counted); writes through either address are seen at the other.
- `pages_shown_elsewhere_stay_views`: pages already shown elsewhere, or twice in one call, are mapped as views.
- `page_mapping_copies_and_scatters_fall_back_too`: `map_alias` from a private run and a scatter over one: views first,
  bytes kept; private again after a full unmap.
- `a_title_thread_goes_on_using_the_rest_of_a_private_run`: 30 rounds, a thread counts in page 0 while pages 3, 2, 1 are
  unmapped and mapped (the first triggers the read-only fallback): no fault, no lost write.
- `off_keeps_the_old_views`: switch off: the reservation is not noted, pages are views.

New GPU test, `crates\victory-gpu\src\inplace.rs`: `warp_low_private_memory_opens_in_place_and_stays_watched` (in the suite)
and `card_low_private_memory_opens_in_place_and_stays_watched` (`#[ignore]`, opens the card). Placeholder piece ->
write-watched private memory -> `place_part` (`OpenExistingHeapFromAddress1`): the GPU reads the CPU's bytes; 200
randomized rounds of CPU writes with the heap standing: **3,163 pages written, 0 missed, 0 extra** (software adapter); the
GPU's write is at the address; back to a placeholder once the heap is gone. Card: see s4b.

Existing: victory-hle whole lib 233 pass / 2 ignored (xmem 34 and dstorage 38 among them); victory-gpu `watch::` 103 pass
(single thread, lock tests included), `inplace::` 10 pass, registry test
`perf::tests::the_registry_names_every_switch_once_with_its_old_behaviour_first` passes (the switch is launch-only, read at
the reservation, so it is not a live switch in `perf::ALL`, like `VICTORY_OWN_CPUS`; it shows in the run's `switches` line).
A host probe (python, scratch) first checked that `MEM_REPLACE_PLACEHOLDER|MEM_WRITE_WATCH` is accepted and reports writes,
and that freeing back to a placeholder needs the size (size 0 is refused: the first build had that bug; the tests caught it).
A second finding from the parallel runs: a try-once lock for streaming writes in flight left runs as views; now it waits up
to 50 ms (never blocks), and says so if it gives up.

Build: LEAN `cargo build --locked --release -j 8 -p victory` at **ed9098ead** (tip; 75f39ee9b + counters test-only).
`victory-batch9g.exe` SHA256 **c680cdf5b9d9b2aa81443d588cfbe225538b38e27ed0ca01ae93c4914977cec5** (+ pdb 5451b81a...),
in `W\play-coolfox` and `W\freezerun-20261129-213123\Mangrove-0.3.0-dev.1\play-coolfox`. Launchers `Play-max-batch9g.cmd`
(`VICTORY_LOW_PRIVATE_WATCH=1`, tag max-batch9g) and `Play-max-batch9g-off.cmd` (=0, tag max-batch9g-off), made from
`Play-max-batch9e.cmd` (CRLF kept, `file` checked; diff = run tag, the switch, `victory_hle::modules::xmem=info`, exe name).
Everything else as 9e (title_wins/landing_yield 0, OWN_CPUS auto, FG off, throttle probe 0).

### 4b. Card test: RUN 14:0x, RTX 5080, no game (passes)

`card_low_private_memory_opens_in_place_and_stays_watched`: the card opens a part of a placeholder-replaced write-watched
private allocation in place (`OpenExistingHeapFromAddress1`); the GPU reads the CPU's bytes; the write watch with the heap
standing: 3,163 pages written in 200 rounds, **0 missed, 0 named unwritten**; the GPU's own write is at the title's address
and **the write watch names 0 pages for it** (a card's writes are DMA, not seen by the kernel's watch: zero-copy landings
into this memory must be declared to the tracking, they will not show up by themselves); back to a placeholder once the heap
is gone. (The exe printed the old wording "0 is expected" of that line; same number.) Command, for a repeat:
`W\build-max-lowprivate\target\debug\deps\victory_gpu-6eb6e9d2a39465d2.exe --exact inplace::tests::card_low_private_memory_opens_in_place_and_stays_watched --ignored --nocapture --test-threads=1`.
It prints whether the 5080 opens that memory in place, the missed/extra counts of the write watch with the heap standing
(POMXARK [A]: 64/64, 0 missed), and how many pages the watch names for a GPU write (that number decides whether zero-copy
landings into this memory are visible to our tracking or must be declared).

## 5. Judge plan (two launches, one session; MAX runs them)

Question: does private + write watch on the 32-bit range cut guard work and copies on our route, with no alias fallback?
1. **Launch A** `Play-max-batch9g-off.cmd` (= 9e behaviour), **launch B** `Play-max-batch9g.cmd`; same spot, cap 256, the
   per-draw route script (us/draw: draws per spot differ by launch).
2. **Boot lines (B, first ~30-60 s, target `victory_hle::modules::xmem`):** one `VICTORY_LOW_PRIVATE_WATCH=1: pages mapped
   into this 32-bit graphics reservation ...` (~0x3b080000, 185 MB); then `pages shown through write-watched private memory`
   lines, about five expected (47/100/10/1/27 MB per POMXARK). **Alias answer:** the count of `goes back to views` (with its
   reason) and of `kept as views` lines; expected 0 and 0. A `could not be let go` error: stop the run.
3. **Per frame (both):** `guards' lock per frame` (takes waited ms, protection changes outside the lock, aliased faults);
   frame-line `copies` ms; route ms and us/draw. POMXARK [T]: VirtualProtect -87 %, guards wait -44 %, copies -26 %. Our
   guards line is lower already (2.65 ms waited in 9f), so expect less; a win = guard takes and protection changes clearly
   down and route us/draw down beyond the ~2 ms launch noise.
4. **Eyes:** the range holds constants, skinning and descriptor data: NPC skin/stretch, UI, faces. New corruption in B that A
   lacks = stop and report.
5. End each launch with `STOP-RUN` as soon as 2 and 3 are read.

## 6. First game result and the fix (batch 9g, second exe)

MAX's run 20261130-135943 (switch on): 5 runs made private (47/100/10/1/27 MB, all `copied=0`), **0 fall-backs** (alias
answer: none in that run). But route 247-251 ms (off: 35.7-36.6), copies 99-131 ms. The log says why:
`bytes of submissions' own sent up per frame (VICTORY_SEND_OWN)`: **3,097-3,129 MB in ~150 runs** (9f: 27 MB in ~550), and
`our passes over copies in the card's memory`: **~50,000 pieces** hashed (9f: 582). 50,000 x 64 KiB = 3.2 GB = the 174 MB
heap copy sent whole ~18 times a frame. Cause: that copy spans three private allocations (27 + 47 + 100 MB, each mapping call
its own) and a 2 MB placeholder hole; the kernel refuses one `GetWriteWatch` across allocations, and `watch::writes` reads a
refused asking as "not write-watched", so the copy was taken and sent whole at every refresh. Our own landings were not the
main term: they are ~15 MB of 4 KiB pages a frame (MAX-ZEROCOPY-1), and the refresh's landing compare (`land_echo`, on)
already keeps a page only a landing wrote from going up.

Fix, `exp/max-lowprivate` **7c6ddf4fe** (`crates\victory-gpu\src\watch\lowprivate.rs`): the runtime tells the GPU side the
reservation (`title_memory_low_private`); an asking that touches it is made allocation by allocation (free memory and
placeholder holes tell nothing; a view still refuses the whole, as before). Off, nothing is told and every asking is as
before.

About "our own writes must not count as title writes": not done by dropping what the watch names, on purpose. One asking
names 4 KiB pages; a landing and a title store in the same page are one bit, so a reset after our write, or a self-write
mask subtracted from the answer, loses the title's store whenever it lands in a page we wrote that frame (the stretch spot
is exactly such pages). What is kept: every named page is noted, and the refresh compares the pages a landing was noted in
(4 KiB, title memory vs. the CPU side) and sends only what differs. New counter, a frame line after the guards' line:
`write watch over the 32-bit private runs per frame (VICTORY_LOW_PRIVATE_WATCH): N askings made allocation by allocation
(A allocations asked, R refused ...), P 4 KiB pages named written: S landed by us this frame or the last (compared by the
refresh, only what differs is sent), T the title's`. If S is large and copies stay high, the next step is a cheaper compare
for those pages, never a dropped bit.

Tests added: `watch::lowprivate::tests::an_asking_across_the_private_runs_is_made_by_allocation` (layout of private/hole/
private/reserved-watched/hole; not told: refused as before; told: 200 randomized rounds, exactly the written pages; a view in
the hole refuses the whole); `a_landing_is_counted_as_ours_and_no_title_write_beside_it_is_lost` (a landing and a title store
in one page plus a title store elsewhere: both pages named, counted ours/title's, nothing named after);
`shadow::landing_tests::in_write_watched_memory_a_landing_is_named_but_only_the_title_s_bytes_go_up` (real write-watched
memory: pages 1-3 landed, title stores in page 2 and 5: the watch names 1,2,3,5; the refresh sends only pages 2 and 5).
Suites: `watch::` 105, `shadow::` 82 (1 ignored), `inplace::` 10, registry, victory-hle 233 + lowprivate 7 (x3) all pass.

**EXE (replaces the first 9g):** `victory-batch9g.exe` SHA256
**8d40eca2d58072060d14a3576f9900c58a761f175cd406151e3905ad0989f29c** (+ pdb e49b8895...), LEAN release at 7c6ddf4fe, both
play-coolfox folders; launchers unchanged (`Play-max-batch9g.cmd` =1, `Play-max-batch9g-off.cmd` =0). Judge as in s5, plus:
the `VICTORY_SEND_OWN` MB and card pieces back near the off run's (27 MB / ~600), and the new line's R = 0 and S vs T.

## 7. Second game result (7c6ddf4fe, run 141539) and the asking cost (third exe)

MAX: refusals 0; 72.8 askings/frame, 151.6 runs asked; 1,554-1,663 pages named (270-300 ours, ~1,300 the title's); copies
down (7.7-9.8 ms vs 10-12), guards' waits 1.86 ms, protection changes 168/frame (vs ~440). But route 74-77 ms (off ~36):
the submitting thread is the wall ("the card idle behind us" 33.7 ms vs 8.1 ms off), ~25-30 ms of new non-copy prep.

**Micro-benchmark on this PC** (python ctypes on a committed write-watched allocation, all pages resident; no game running;
full table in the scratch `wwtest\bench*.py`):

| range | idle, reset, ~1 % pages dirty | 12 busy threads beside, reset |
|---|---|---|
| 1 MB | 2.1 us | 14 us (p90 35) |
| 4 MB | 4.2 us | 39 us (p90 230) |
| 27 MB | 17 us | 154 us (p90 347) |
| 100 MB | 58 us (98 us with 1,024 dirty) | 477 us (p90 583) |
| `VirtualQuery` on such a region | 89 us | 127 us |

So an asking walks the range (about 0.5 us/MB idle, about 4.7 us/MB with the cores busy, as in the game), and
`VirtualQuery` walks it too. The second exe made 2-4 `VirtualQuery` calls per run asked (150/frame) plus a whole-run
walk each: that is the new prep time.

**Third exe, `exp/max-lowprivate` 7cef695f9:**
1. No `VirtualQuery` at all: the runtime tells the GPU side each run when it is made and before it goes
   (`title_memory_low_private_run`); an asking splits at those bounds; a hole holds nothing, unless the runtime told of a
   view there (refused, as before).
2. Each asking is already clipped to the caller's range; and inside the reservation a submission's ranges are now joined
   across gaps of at most 1 MiB (elsewhere 8 MiB as before), so what is walked is what is read.
3. Per-frame cache of the answers: **not done**, on purpose. The title writes between the submissions of one frame (the
   constants ring is the case), and each submission must see those writes; one walk per submission (`ask_once`) is the
   cache that keeps them. A frame-wide answer would lose them.
4. The frame line now says `... X ms in them, Y MB walked; ...`.

**Plainly:** the cost is about (MB walked) x 0.5-5 us/MB + ~15 us a call. Under 1-2 ms a frame needs well under ~400 MB
walked a frame in the game (about 20 MB per submission). If the submissions read the whole 174 MB heap copy every time,
that is ~3.5 GB walked a frame = roughly 2 ms idle-rate but ~16 ms at the busy rate: then this cannot beat the guards (a
clean guarded block costs nothing until written; a watched one costs a walk every submission), and the switch stays off.
One launch with the third exe answers it from the new line (`ms in them`, `MB walked`).

Tests (all pass): `watch::lowprivate` 3 (run-table split randomized 200 rounds + told-view refusal; landing/title count;
join gap inside/outside the reservation) + ignored `bench_asking_by_range`; `watch::` 106, `inplace::` 10, xmem 34,
dstorage 38, victory-hle 233, lowprivate 7 (x2), registry. Not rerun: the full `shadow::` suite (unchanged since its 82
passes; the new shadow test passes); Rust benchmark `watch::lowprivate::tests::bench_asking_by_range` (run after the game ended): idle 1/4/27/47/100 MB = 1.5/3.6/17.7/29.2/60.3 us; 12 busy threads 14.2/22.7/102/162/348 us (p90 374): about 3.5 us/MB under load.

**EXE (third 9g):** `victory-batch9g.exe` SHA256 **7430fa704c794f1cfd569cc5376a0886e5671e5f3f93501218d4ed263813036b**
(+ pdb 04a5fc6a...), both play-coolfox folders, same launchers.
