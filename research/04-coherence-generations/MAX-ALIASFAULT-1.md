# MAX-ALIASFAULT-1: aliased write faults and the guards' lock (stage: design)

Kit: **GDKX 10.0.26100.9661 (2026.10)**, `[kit-dir:52e6d8ab]`. Doc paths below are relative to `K = ...\full\[kit-docs-root]/`. I wrote everything in my own words; no kit text is copied.
Code: `W\build-max-batch8` at exp/max-batch8 `921269a71`, read only (no edits, no cargo, no game). Log: run `20261130-083009-max-batch8-series-s-play` (in `freezerun-20261129-213123\Mangrove-0.3.0-dev.1\bvh-runs\`), ANSI stripped, steady part after the first 60 lines of each kind. The diagnostics comparison is batch5 run `20261130-034824`.
Tags: **[KIT]** what the kit says, **[CODE]** what our code does, **[LOG]** what a log shows, **[INF]** my inference.

**Contract question (does anything here change what the console lets the title or the GPU see, or when?): no.** Every design below changes host bookkeeping only: which protection change runs under which lock, and which views get a trap. The bytes that every view and every refresh sees at each submission stay the same.

## 0. Correction to the brief's numbers (read first)
- The `map decouple=3` line is **per 1.0 s**, not per frame. The run's steady state was 24.1 frames/s (freeze counters).
- **Aliased write faults that open under the guards' lock run at a median of 5,485 per second, about 228 a frame** (p90 6,195/s). The median for faults being armed is 51/s.
- 5,845/s more (about 243 a frame) open outside the lock. That matches the host line's 260 a frame of "protection changes outside the lock".
- Faults on the alone path still take the guards' lock once, for the notes (`open_alone_note`). So **all faults take it**: about 470 a frame.
- `guards' lock per frame, all threads`: median **524 takes waited, 26.2 ms** (p90 31.6). So nearly every take finds the lock held, and the lock is close to saturated.
- The longest aliased open under the lock, per second: median 0.31 ms, p90 0.60, max 1.37.

## 1. Kit answer: one physical page at several title addresses
1. **[KIT] CPU through one alias, CPU through another: the write is seen at once, with no step in between.**
   - `[kit-ref:e9704767]` (Remarks): a physical page may be mapped at several addresses. Every mapping of it must have the same caching attributes. With no attribute it is cached and coherent; otherwise no-cache or write-combine.
   - The example on that page maps the same pages into a read-write 64K reservation and a read-only 2MB reservation, both `XMEM_CPU`. It fills the first view and then compares the second straight away, with no fence or flush between, and expects equal bytes.
   - **[INF]** That is the reason for the same-caching rule. With identical attributes the CPU's coherent, physically tagged caches make every alias the same memory. Mixing write-combine with cached mappings is what would break it.
2. **[KIT] CPU through alias A, GPU through alias B: the same rules as any CPU write; aliasing adds nothing.**
   - The GPU may count on a CPU write only at a point the title controls: a submission, or a GPU wait on a value the title writes.
   - Before that point the title must drain its side: a cache write-back for cached non-coherent memory, a store fence for write-combined memory.
   - Sources (already mined in MAX-GDKX-TRACKING-1 §1.3): `[kit-ref:2ab7229e]` ("Cached Garlic" rules) and `[kit-ref:0238014e]` (memory coherence and access flags).
   - The GPU reads physical bytes, whichever GPU address it uses, so no extra rule for aliases appears anywhere.
3. **[KIT, new here] GPU page-mapping copies make GPU-only aliases.**
   - `[kit-ref:bce6fe3c]` (Remarks) says:
     - these calls copy 64 KiB mappings from a source page pool into a destination range **in the GPU page tables only; the CPU page tables are not changed**;
     - the GPU pipeline is flushed before the update and the GPU TLBs after it;
     - the intended use is a pool reservation (graphics + mappable) filled with `XMemMapPhysicalPages`, and per-resource reservations (graphics + mappable) whose GPU mappings are copied from the pool at run time;
     - the pool must stay mapped while copied mappings are in use.
   - `[kit-ref:6bc794da]` is the batched form.
   - **[INF]** On the console the title cannot write the CPU side of a copy destination. That address has no CPU mapping from these calls, so a CPU store there would fault. Every CPU write to such a page goes through the pool address, or through another `XMemMapPhysicalPages` mapping.
4. **What the emulation must keep.** CPU-to-CPU coherence across aliases is free here: every host view maps the same section.
   - What we must keep is G2 below. It is a statement about the **next refresh**, not about the instant of the write.
   - **G2:** before the next submission (or GPU wait) that reads any view of a page, every host copy taken from any view of that page reflects every CPU write made through any view.
   - So the views that the write did not go through need only their **notes** changed (not clean, not published) before that refresh. They need no protection change at fault time.
   - Only a view the title can actually write through needs a trap. By (3), GPU-only copy destinations need none.
5. **Cheapest emulation that keeps G2 without a long global hold per fault.** That is §4 D1 (now) plus D2 (after a counter). A truly lock-free fault is D4, later.

## 2. Why aliased blocks take the locked path today
- **Alias detection** [CODE]:
  - `inplace.rs:425-440` `title_memory_view` records each view in `pages: (section, offset) -> Vec<address>` and counts `pages_twice`.
  - `inplace.rs:497-516` `shown_elsewhere` gives, per 64 KiB page, the other addresses. It covers only pages with 2..=`MANY_VIEWS` (64, `watch.rs:3630`) views; pages shown more widely are guarded one view at a time and are not "aliased".
  - `inplace.rs:520-530` `pages_of` lists every address of one page.
  - `watch.rs:1029-1034` `elsewhere` wraps `shown_elsewhere`.
  - A block becomes `Guards::aliased` (field at `watch.rs:2113-2117`) in `cover` (`watch.rs:3663`) and `protect_alias` (`3685`), when an asking guards it together with its other views.
- **Arming side, under the lock** [CODE]:
  - `guard_run` (`watch.rs:3417-3422`) sends any run with other views to `protect` (`3401-3410`), not to the outside-the-lock `Arming` of GUARD_OUTSIDE (the run had `VICTORY_GUARD_OUTSIDE=1`).
  - `protect` calls `protect_here` (a VirtualProtect of the run), then `cover` (`3650-3674`): for each page with other views, `protect_alias` (`3682-3722`) does one VirtualProtect, plus `lazy::keep_ahead`, per other view not yet read-only. All of this runs under the guards' lock.
  - In the batch5 diagnostics run, "blocks guarded with their other views" rose 16,485/s (8.40 M in 510 s), about 750 a frame.
- **Fault side** [CODE], `install::on_write`, `watch.rs:5353-5489`:
  - It takes the lock at `5425`.
  - Line `5436`: `alone = (guard_lock_split() || level >= 3) && open_alone_here(..) && open_alone_note(..)`.
  - `open_alone_here` (`4008-4010`) refuses `g.aliased` and `g.arming` blocks. Those go to `open` (`5449`), counted by `decouple_opened_under` (`2470`, line format `2544`).
  - `open` (`3814-3864`) works as follows:
    - for an aliased block it calls `pages_of` (the views' read lock, **taken under the guards' lock**);
    - with `VICTORY_OPEN_ONE_VIEW` (default **on**: `toggled!` at `2055-2057`, unset in the run), it clears `clean` and `PUBLISHED` of **every** view of the page (`3847-3851`) and removes only this block's `aliased` mark (`3844`);
    - it then calls `unguard` (`4383-4428`): the notes, then **one VirtualProtect of the faulting block to read-write plus `keep_ahead`, still under the lock** (`4410-4419`).
  - So with one-view opening on, the locked aliased path changes the protection of the faulting block only, exactly as the alone path does. The extra work is bit clears on the sibling views.
- **What the lock serializes here:**
  1. The guard sets (`protected`, `clean`, `aliased`, `arming`, `disturbed`, `opened`) must agree with the real protections.
  2. The alias rule stated at `views_mapped` (`watch.rs:4609-4612`): **no view of a page may be writable while another view of it is clean or published**, because the light refresh reads `PUBLISHED` with no lock.
- **Why the split left aliases out:**
  - Biskwit 7dfa5eb9 (a lock-free opening) lost a write on aliased pages. Its `open()` dropped the block's alias mark before it made the sibling views unclean, and `no_write_is_lost_between_askers_when_faults_open_alone` failed (CRITPATH-1 / SCOUT-INTEL).
  - Our level 3 keeps every note change under the lock, so that order problem cannot occur. Aliased blocks were still left on the old path as a precaution (`watch.rs:3883-3884`; MAX-LEVEL3-1 §5 "next step").

## 3. Where the aliased faults come from
1. **[LOG] Every view of every faulted page is texture memory.**
   - The `guards that tell the texture pass` line, 06:33:35 to 06:40:24 (409 s): 4,531,291 faults told at 8,898,621 addresses ("every view of their pages"). **All 8,898,621 lie under texture views (100.0%).**
   - That is 1.96 views per fault. With 48% of faults aliased, **an aliased page shows about 3.0 views**.
2. **[INF] So the title's CPU-only reservations are not where these aliases come from.**
   - `XMEM_CPU` memory (0x4: one 16 GB reserve and 9 small groups, MAX-GDKX-TRACKING-1 census) cannot be read by the GPU, so no placed texture can sit there.
   - If those views were among the other views, some told addresses would not be under textures.
   - The aliases are between **graphics mappable reservations**:
     - **(a) the pools**: 3,977 MB cached garlic and 1,795 MB write-combined. The title fills these with `XMemMapPhysicalPages` and CPU-writes texture bytes there.
     - **(b) the destinations of the title's GPU page-mapping copies**: tiled or placed texture reservations. `queue.rs:1292-1350` `copy_page_mappings` (title+0xf2c470 streams textures into pool pages and maps them into its tiled heap) goes to `xmem.rs:1758/1788` `map_alias(es)`, which maps the pool page **CPU-visible** at the destination with `MapViewOfFile3`, through `show` and `title_memory_view`.
     - Kind 1 ranges map one constant pool page at many destinations.
     - Possibly **(c)**: the title mapping one page into two graphics reservations itself. This is unmeasured, and no evidence for it was found.
   - The kit's usage scenario (§1.3) is exactly (a)+(b). About 3 views per page fits one pool view plus about two destination views.
3. **[LOG/INF] Most aliased faults hit hot resident pages, not new ones.**
   - In this run there were 748 title mapping calls/s (the M lines: median 619 calls/s of 1 page each) and 9 copy batches/s carrying a median of 118 ranges/s (p90 289).
   - Against 5,485 aliased faults/s, **at most about 15-25% can be first writes into newly mapped pages. Roughly 80% or more are repeat writes to pages that are already aliased**, re-armed by each asking after the 3 ms rest.
   - **[INF]** The title keeps CPU-writing a set of texture pages that sit in the pool and are also shown in about 2 texture reservations: streaming mips or tiles written over several frames, or CPU-updated textures.
   - **[INF]** The faulting view is the pool view. On the console the destinations have no CPU mapping (§1.3).
4. **Per-class split still unmeasured.** It is cached-garlic pool versus WC pool, and pool view versus destination view. The lean log has no per-fault address. Counter **C1'** (§5.5) settles it in the first minute of the next run.

## 4. Designs, ranked
| # | Design | What it removes from the lock | Risk | Size |
|---|---|---|---|---|
| **1** | **D1 `alias_open_alone`**: the level-3 split extended to aliased blocks, with one-view opening on. Notes for all views under the lock (bit clears); the one VirtualProtect + keep_ahead outside it, under the existing `OPENING` bit. | ~228 VirtualProtect+keep_ahead a frame, and their 0.3-1.4 ms tails. Makes the fault-side hold ~1 µs of bit work. | Low-medium: the Biskwit order is kept by construction (§5.1). The state machine and race tests exist. | ~60-90 lines + tests |
| 2 | **#3760 port** (trustno1/ScymicX, scout 0850 #1; port agent `exp/max-aliasprotect`, live `alias_protect_unlocked`, default 0, **in flight, not mine**): the primary and alias VirtualProtect of the **arming** side outside GUARDS, with PROTECT_GATE/PROTECTING marks. | The arming half: `protect_here` and `protect_alias` under the lock (about 750 aliased covers a frame). [T] 5070 Ti: 18.5 -> 2.8 ms a frame. | Medium, its own. | (port) |
| 3 | **D2 `gpu_only_views`**: copy destinations (§1.3) are guarded **by notes only**, with no VirtualProtect. They are marked aliased, protected and clean as notes. Opening a CPU view clears them, as D1 does. Our own writes through them go through `writing()`, which clears the siblings. | Most arming-side protection changes on aliased pages (about 2 of 3 views), and any fault on them. Can make #3760 moot for these pages. | Medium: wrong if the title ever CPU-writes a destination (the kit says it cannot). Gate: C1' must count 0 faults on destination views over 2 scenes first. Needs an origin bit from `map_alias` (hle -> gpu). | ~100 lines + hle hook |
| 4 | **D4 lock-free aliased fault**: open_unlocked's model applied to faults. Claim `OPENING`, clear `PUBLISHED` of all views with atomics, set `UNSETTLED` on all views, push (block, views) to a queue that every `guards()` take settles first; then VirtualProtect. No take per fault. | The ~470 fault takes a frame themselves. | High: exactly where Biskwit lost a write. Every lock taker must settle before reading `clean`. | Large |
| 5 | Per-physical-page or per-group locks in place of GUARDS | Contention spread out | High and costly: askings scan ~150k blocks a frame of global bitsets, so they would take thousands of locks or keep the global one. New lock order against VIEWS, PHYSICAL and holders. D1 gets the syscall out with no new lock. | Very large; **rejected** |
| 6 | No traps on aliased groups: always dirty or hot-stays-open, dirty-bit polling, or a clwb hook | Faults on hot pages | Polling is impossible: Windows cannot write-watch a `MEM_MAPPED` view. Always-dirty means about 3 views × 64 KiB re-hashed per hot block per asking; GUARD_REST=17000 was judged no gain. A clwb hook covers the cached pool only, needs title patching and misses streaming stores (TRACKING-1 check). | **Later**, gated on C1-C3 of TRACKING-1 |

**Order:** per standing rule 3, the next run carries the #3760 recipe whole (when its port lands) **with D1 stacked**, as an independent live switch, in the same batch. D2 follows once C1' (shipped with D1) shows 0 destination-view faults.

## 5. D1 in full: `alias_open_alone` (live, `VICTORY_ALIAS_OPEN_ALONE`, choices 0/1/alt, **default 0** = old path)
### 5.1 Change (watch.rs; only where `level >= 3`)
- `open_alone_here(g, block)`: as now, or `alias_open_alone() && open_one_view() && g.aliased.contains(block)`. Still refused for `g.arming`, and with #3760 for `PROTECTING`.
- `open_alone_note(g, block)` keeps today's order: `OPENING_N` +1, `SOLE.clear`, then `OPENING.claim`, which falls back if it fails. If the block is aliased, then under the lock and before anything else:
  1. for **each** address `v` in `inplace::pages_of(block*BLOCK)` (its own included): `g.clean.remove(v/BLOCK)`, `PUBLISHED.clear(v/BLOCK)`. This is `open`'s one-view loop `3847-3851`, moved here unchanged;
  2. then `g.aliased.remove(block)` (as `3844`). The siblings keep their mark;
  3. then today's `g.protected.remove`, `g.clean.remove`, `PUBLISHED.clear` of the block.
- Let go; `open_alone_finish(block)` unchanged: VirtualProtect RW, keep_ahead, then `PROTECTED.clear`, `OPENING.clear`.
- `tell_textures` is already outside the lock and already covers every view (`1720-1731`).
- With `open_one_view()` off (`VICTORY_OPEN_ONE_VIEW=0`, every view opened), D1 never applies. It counts as fell back.
- **Not in v1:** taking `pages_of` before the guards' lock. It would need a views generation number checked under the lock, because a view mapped and taken clean between the look and the note would be missed (a lost write). Today's path also calls `pages_of` under the lock, so v1 adds no new nesting.

### 5.2 Invariants (each with the code that holds it)
- **I1, Biskwit order.** Every sibling's `clean` and `PUBLISHED` is cleared **before** the block can be written. They are cleared under the lock, ahead of a VirtualProtect that runs only after release. The alias mark goes only after the siblings, inside the same hold, so no lock holder sees a half state. `PUBLISHED` clears need Release ordering at least; the syscall that follows is a full barrier anyway.
- **I2, the views_mapped rule (`4609-4612`).** From the note until the write, B is still read-only and no view is clean or published. After the write the siblings stay unclean until an asking covers them again.
- **I3, no re-arm mid-opening.** `busy(B)` (`4236`) is true while `OPENING` is set:
  - `guard` sees B neither clean nor rearmable, so it reports B written;
  - a sibling's `cover` reaches `protect_alias(B)`, which returns false on `busy` (`3691`), so the sibling stays unclean (`3668-3670`);
  - after the opening, `rests(B)` (3 ms) keeps the sibling unclean until B can be made read-only again.

  All of this is existing code, unchanged.
- **I4, waiters.**
  - A second fault on B waits in `wait_opening` (`5412`).
  - `writing` and kernel writes wait (`4451`).
  - A remap of B's range waits (`title_memory_changed`, level-3 tests).
  - A remap of a sibling's range needs no wait: its notes are already unclean.
- **I5, with #3760.** D1 refuses a block in `PROTECTING`, which takes the locked path. #3760's settle ("pending_clean re-verifies all alias partners") must find B unprotected or busy and leave the sibling unclean. **This needs a merge test** (§5.4 T6).
- **I6, with map_decouple=3.** D1 runs only at level 3 or above, so opening waits sleep after 20 ms (`3984-4003`), the holder is noted as "an opening", and `title_raise` already covers the faulting thread until the block is writable (`5420`). At levels 0-2 nothing changes.
- **I7, landing and refresh.**
  - Landing (`lazy::land_range`, `kernel_will_write`, take_landed, land_free) goes through `writing()`. It waits for an opening in its range and opens sibling blocks under the lock as now.
  - `keep_ahead` re-closes held-ahead pages after the RW change, as on the unaliased split.
  - written_at's `has_alias` fallback, the light refresh (`PUBLISHED`) and the texture pass are unchanged in what they read. They only see the notes earlier, never later.

### 5.3 Counters (lean; added to the level-3 part of the `map decouple=` line)
`; alias_open_alone=<0|1>: <a> aliased faults opened outside the lock (<s> sibling views noted), <f> fell back (one view off / being armed / protecting)`.
- With the switch on, the existing "(N aliased" figure should fall from about 5,485/s to about the fall-back count.

### 5.4 Tests: no write is lost across aliases (each `--exact` alone, 500 runs at level 3, plus 50 with `VICTORY_MAP_DECOUPLE=3` for the whole suite)
- **T1** `no_write_is_lost_between_askers_when_aliased_faults_open_alone`: `writes_to_views_are_not_lost::<3>(0)` and `::<3>(50)` and `::<2>(0)`, with the switch on at level 3. Assert that the aliased-alone counter rose. This is the Biskwit test, now on the new path. Today it only reaches the fall-back.
- **T2** `a_slow_aliased_opening_leaves_every_view_unclean_until_asked_again`: two views; `SLOW_OPEN_TEST` (`3917`) set to 300 ms on view one's block.
  - During the opening, `guard(two..)` reports the block written every time, `PUBLISHED` is clear at both views, and `guards()` takes under 50 ms.
  - After the opening, the byte written through view one is reported at view two's next asking.
- **T3** `the_siblings_are_unpublished_before_the_aliased_block_turns_writable` (Biskwit order): a test hook in `open_alone_finish`, just before its VirtualProtect, asserts that `PUBLISHED` and `clean` are clear for every address in `pages_of`.
- **T4** `an_aliased_opening_is_not_rearmed_by_a_sibling_cover`: `protect_alias` refuses the busy block, the sibling stays unclean, and the block is guarded again only after the rest.
- **T5** `unmapping_an_aliased_block_waits_for_its_opening` (the existing freeing/remap waits, run on an aliased block), and `a_sibling_unmapped_mid_opening_loses_nothing`.
- **T6** (after the #3760 merge) `alias_protect_outside_and_alias_open_alone_race_without_a_lost_write`: T1 with both switches on.
- **T7**: switch 0 and level < 3 are byte-identical. Run the existing level tests, `every_decouple_level_maps_the_same`, `an_aliased_block_opens_for_writing_under_the_lock` (`7166`) and the registry test (`choices[0] == "0"`).

### 5.5 C1' (counts only; same batch, to settle §3 and gate D2)
- **Change:** `map_alias` (`xmem.rs:1758`) and `map_aliases` mark the views they map as copy destinations, through a new `victory_gpu::title_memory_view_copied(at, len)` that sets an origin bit in the `inplace` views record.
- **Counted at each aliased fault** (one `pages_of` already in hand):
  - whether the faulting view is a destination;
  - whether all its other views are destinations.
- **Line:** `aliased faults by view: <p> through a pool or title mapping (<d> of them with only copy destinations beside), <x> through a copy destination`.
- **Use:** D2 is allowed only if x stays 0 over 2 scenes.

## 6. Expected gain and how a run shows it
- **D1 hold removed:** about 228 VirtualProtect+keep_ahead a frame. At the 5-10 µs each that this process shows (batch5: 4.1 ms of protection changes for ~420 re-arms plus opens a frame), that is **~1.1-2.3 ms of hold a frame**, plus the 0.3-1.4 ms tails that each stall every waiter.
  - With the lock this close to saturated (524 of ~600 takes wait), waits fall faster than holds.
  - **Estimate: all-thread waits 26 -> ~17-22 ms a frame with D1 alone.**
- **D1 + #3760:** about **26 -> 3-8 ms** (#3760 [T] cut ~85% on a 5070 Ti from the arming half alone).
- **Wall frame:** uncertain, **0 to -2 ms** at matched draws. Precedents point down:
  - Biskwit saw zero fps from a lock-free opening (the submitting thread was the wall);
  - GUARD_OUTSIDE was judged "no clear gain" (WORKBOARD P3-AB1).
  - The submit-side texture refresh spends only ~1.3 ms a frame asking the guards.
  - So the sure gain is title-thread time at faults, with wall time to be shown.
- **Run (no extra run: stack it in the batch with the #3760 port):**
  - **Setup:** heavy spot, clock 12, cap as the batch's baseline; launcher `VICTORY_ALIAS_OPEN_ALONE=0`.
  - **Phases:** flip live `set_switch alias_open_alone 1/0` ABAB, 30-60 s each, or `alt`, at matched draws (~5.2-5.8k).
  - **Read in the first 10 s of each phase:**
    - level-3 "still under it (N aliased" goes from ~5.5k/s to about the fall-back count;
    - the new "aliased faults opened outside the lock" is ~5.5k/s;
    - `guards' lock per frame ... takes waited <ms>` drops;
    - "waits for such an opening" rises, by up to ~+120 a frame, ~1 ms;
    - C1' (`x` must be 0).
  - **Then:** frame ms and µs per draw.
  - **Stop:** STOP-RUN once two ABAB pairs agree. Stop at once on any stale, flickering or mosaic texture in phase 1: every aliased page is texture memory, so a lost write shows as an old or mixed texture.
  - **Optional:** `VICTORY_GUARD_LOCK_PROFILE=1` (lean, launch-only) gives the hold split by site (`guard_run`/`protect`/`cover`/`protect_alias`/`open`). Its bookkeeping mutex adds cost to every take in both phases alike.

## 7. Risk
- **Lost writes on aliased texture pages** (stale or mixed textures). These are mitigated by:
  - I1-I3: every note change is under the lock, siblings are cleared first, and busy blocks are refused by the existing code;
  - T1-T4 at 500 runs;
  - default 0, live off.
- **Merge with #3760:** both edit the busy tests and `protect_alias`. Build D1 on top of `exp/max-aliasprotect`, not beside it, and run T6.
- **Gain may not reach the wall** (Biskwit precedent). The lock-wait line is the sure measure.
- **D2's premise** rests on the kit (no CPU mapping at copy destinations). It must be shown by C1' before any guard is dropped.

## Refute (independent)
**Verdict: BUILD** (D1, stacked on top of exp/max-aliasprotect once #3760 lands there; that branch has no commits past 921269a71 yet). Code read in `build-max-batch8` (watch.rs is the same at 921269a71 and the branch head 2a0e33c70). No kit text copied.

**Attacks that failed (no lost write found):**
- **Lost write across aliases:** every note change stays under the lock. In the old locked path (`open` 3814-3864, `unguard` 4383-4428) the sibling views are only bit-cleared, and only the faulting block gets a VirtualProtect. D1 moves just that VirtualProtect and keep_ahead out, the same mechanics `open_alone_finish` (4097-4120) already uses for unaliased blocks.
- **Re-arm while the block is opening:** no path re-arms the block during the opening.
  - `rearmable` (2139-2141) checks `busy`.
  - `protect_alias` (3691) refuses busy blocks, and cover leaves the sibling unclean (3666-3670).
  - `publish` (1754-1766) sets PUBLISHED only for blocks noted clean under the lock.
- **Light refresh, landing and kernel writes:**
  - The write cannot happen before the VirtualProtect, which runs after the lock is released. So a reader that checks PUBLISHED without the lock sees the cleared bits in time for the next submission.
  - `writing` (4434-4456) and `kernel_writing` (4499) wait for OPENING.
- **Map/unmap at map_decouple=3:**
  - `title_memory_changed` (5291-5320) waits for openings in its range.
  - A remap of a sibling's range does not need the block's bit.
  - Today a remap waits for the guards' lock held by the opener; with D1 it waits on a bit that sleeps after 20 ms. That is equal or better, so this brings back no freeze.
- **Overflow of the `opened` map (2149-2156):** the clear drops the rest, so a sibling cover can re-arm the block before the title retries its store. The result is a second fault, not a lost write. This is the same as the unaliased split today.

**Top problem: the gain is not shown and may be misattributed.**
- The locked aliased hold has more in it than the VirtualProtect. `pages_of` (inplace.rs:520-530) takes the views' read lock and clones a Vec, and `g.opened` updates a HashMap. D1 keeps both under the guards' lock.
- In the run, a mapping call held the views' lock for up to 0.49 ms (06:37:37 line). The "longest 0.33 ms" aliased opens may be waits for the views' lock rather than VirtualProtect tails. If so, D1 removes about 1-2 ms a frame of hold, and the 26 -> 17-22 ms estimate is too high.
- The wall-frame gain is about 0 by precedent (Biskwit, P3-AB1), and frame time comes first.
- Minor: T7 cites `every_decouple_level_maps_the_same`, which does not exist. The nearest test is `freed_memory_leaves_no_notes_at_every_decouple_level` (6278).

**Fix:**
- Build D1 as written, on top of the #3760 port, with T1-T6.
- Add two lean nanosecond sums to the level-3 line for aliased opens: the time in `pages_of` and the time in VirtualProtect plus keep_ahead.
- Judge D1 by "takes waited" ms in matched ABAB phases, not by fps.
- If `pages_of` time dominates, v1.1 looks up the views before taking the guards' lock, with the views generation check that §5.1 already describes.
