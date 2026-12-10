# TWINS-REVIEW-1: independent review of max/twins 2ff197814 (base 4d97b1b0d)

Read-only (Sonnet reviewer, 2026-12-01). No cargo, no build, no game. Worktree build-twins (HEAD 2ff197814, clean). Labels: READ IN CODE / KIT / EXA / GUESS.
Diff: 5 files, +235: descriptor.rs, descriptor/host.rs, watch.rs (test only), CHANGES.md, CREDITS.md.

## Verdicts
- VICTORY_SKIP_UNREAD_TWINS=1: RUN OK (P2 only).
- VICTORY_DESC_MIRROR_CAP=1: RUN OK (P2 only).
Neither can change what the title sees; both are expected to be small in ms. Owed before the run: a check.py line for this head (see Tests).

## Sources used
- Code graph (graphify-code query_graph on lazy landing; the rest by git grep with a path in build-twins, since the graph is a snapshot and the worktree decides): gave the node list for lazy.rs, nothing on the twins code (read directly).
- Kit graph (graphify-kit query_graph): gave the nodes "[REDACTED: kit quote]", CopyDescriptors, descriptor heap pages. Contract text read from docs/contracts/CP.md instead of the raw kit: CP-A13 (title writes descriptors with plain stores into write-combined heap memory; copies may take any heap), CP-A2/CP-A25 (bytes written before the submit call are what that submission reads). KIT: nothing about a host twin or a host poll range: both switches are host-only, SILENT in the kit, and change no title-visible rule.
- Exa (search words only): D3D12 spec text: descriptors may be changed by the CPU any time before submit (DESCRIPTORS_VOLATILE is the 1.0 behaviour), not while a submitted list may still read them; a shader-visible heap is write-only for the CPU. EXA: nothing makes a cap or a skipped twin unsafe; it matches CP-A25.

## Earlier review / owed
Grep of WORKBOARD.md and MAX-*.md: no earlier review of this branch. 08:16 (POMXARK-P124-1: port first/later), 08:26 (built, "76 descriptor tests + lock 119/0", parked), 11:24 ("never A/B'd", BATCH 4 queued), 16:07 ("review state to check"), 16:15 (this review started). Owed: this review, then the paired A/B with the frame line and heap line, which has never run.

## Q1 Off = byte-identical? YES (READ IN CODE)
- make_listed_in now calls make_listed_with(skip_unread_twins(), ...). Off: skip=false; stale = twins && made.twin && !made.twin_made, and twin_made = !skip = true for every entry made off, so stale is never true; `at` = map_or(2*len) is the old value for a new key; make_twinned gets Some(slot(at+1)) as before; the twin copy and clear_twin branches are untouched.
- sync_heaps: poll_end(false,..) = end, so the take range is the old one. `polled` is bookkeeping only.
- Differences when off are log text and counters only: TWINS 3->4 slots, SYNC_SPLIT 5->6, the frame line prints only if twins>0 || skipped>0 (same as before while skipped=0), the heap line has one more field. That string has a run of about ten spaces before "heap range" (cosmetic, P2).

## Q2 Can a skipped twin be read later? NOT FOUND
Rule: skip = twin && on && translator raw_views()==0 && this heap has no twin slot at that index.
- READ IN CODE: the only reader of a twin is a shader translated with raw_views()!=0 (lower.rs raw_twin: first==0 returns the in-place index). set_raw_views is called in one place, probe_view_limit inside a std::sync::Once, and probe_view_limit runs before any translation (pipeline.rs:357, shader_cache.rs:47) and before a view heap is made (host.rs:2116). The translator also keys its cache on raw_views (lower.rs:1717, emit/mod.rs:301), so a shader made with twins is not reused for raw_views==0. So "raw_twins decided before a pipeline that needs one is made": yes, for the process, in order.
- A heap's twin slots are sized from raw_views() at its creation (raw = raw_views(); twins = raw==0 ? 0 : count+extra). With raw_views fixed after the Once, "raw_views()==0" and "heap has no twins" are the same fact. So late descriptor copy, a shader table built later, a heap bound by a later list: none can want a twin that is missing. If the Once finds no host (early return), raw_views stays 0 for good and no heap has twins: consistent.
- Title rewriting a descriptor: list views are keyed by the record words and cleared per recording (views.recording changes -> made.clear()); a twin changes nothing there.
- Root descriptors, RT, compute: same translator, same raw_views; the raw twin is used only for raw/constant buffers picked from a heap or table. Constant views never reach make_listed (View::Constant returns None). The twin slot at+1 of the scratch ListViews is read only by the guarded copy `if made.twin && twins` (git grep: slot( is used only there).
- The `stale` re-make (a heap with twins asks for an entry made without one) is dead code in production (needs raw_views to change inside a process); only the test reaches it. Harmless; it keeps `at`.
- Sequence tried: heap A (no twins) makes entry E skipped; heap B (twins) asks E. Needs two view heaps with different raw; both are made after the Once from the same raw_views(): cannot differ. Not breakable.
- On a host that fits 2*2^21 views (AMD) raw_views!=0, so the switch does nothing there; gain is capped (NVIDIA) hosts only.

## Q3 Can the mirror cap miss a write? NO (READ IN CODE)
- mirrored_count = heap.desc.count.min(host.count()). Both are immutable per heap (HostHeap.count is a plain u32 set at creation; heap.host is a OnceLock; if host is not there yet the heap is skipped before any take, as before). So a slot that "becomes mirrored later" does not exist; the count never grows, so there is no state between growing it and the next poll.
- Baseline already discards slots at or past mirrored_count: changed_slots clips to mirrored_count, so a write there was taken, looked at and dropped (the host slot there is the null slot, "views past it read a null slot", a standing shortcut). The cap asks about fewer pages and loses nothing the old code kept. The cap end is start + step*mirrored_count, so the last mirrored record lies whole inside.
- Bindless slot above the cap that the GPU reads: reads the null slot with or without the cap (translator clamp; pre-existing). CP-A25: the poll runs per round before the submission reads; only mirrored slots matter and their pages are in the capped range. The ticket path (take_now) and the standing path (take) are used with the narrower range exactly as before.
- Who else writes it: heap.written has one reader (descriptor.rs:548). Tracked is a journal (seen: page -> last write counter); a page partly inside the asked range is not marked seen, so the part past the cap stays "changed" for a longer ask. The new watch test (capped poll, then a longer ask, plus an alias tracker) checks it with a control. Cost: the cap's own page is re-read at every poll after the title wrote into it (one 4 KiB page, compared with the last-seen copy, nothing remade): P2 note.
- KIT/EXA: CP-A13 and the D3D12 spec agree the title writes shader-visible descriptor memory with plain stores before submit; nothing here changes when a store to a mirrored slot is seen.

## Q4 Tests: must-fail cases
- skip_unread_twins_rule: both directions (off, raw views, heap with twins must not skip): can fail. OK.
- skipped_list_twins_are_made_when_a_heap_with_twins_asks: real heap; off makes the twin; on skips; a heap with twins makes it again and copies it. Fails if `stale` or `skip` is dropped. But it returns early (silent pass) with no host GPU or with heap.raw != 0: an early return counts as passed. P2: make the skip visible so a run shows it ran.
- a_capped_poll_keeps_the_writes_past_the_cap_for_a_longer_one (watch.rs): has the control (a whole ask then clipped loses the write) and exact poll_end asserts (cap = p + 1.5 pages; off = end; never past end), so an off-by-one in poll_end fails. OK. Gap: it tests Tracked and poll_end, not sync_heaps; nothing asserts capped and uncapped mirror the same slots. Smallest add (P2): a pure test over several (count, step, start, end) that changed_slots(.. poll_end(true) ..) equals changed_slots(.. end ..); mutate mirrored_count in poll_end and it must fail.

## Tests recorded for this head?
WORKBOARD 08:26: "twins + mirror cap built (max/twins 11a04976c + 2ff197814, exe 0cd6ccd5 ...; 76 descriptor tests + lock 119/0)". It names both commits (so the head), but it is hand-written, not a tools/check.py line, with no test names. I cannot tell whether the two new host tests ran or returned early, nor whether the watch test is in the 76. Not verified for the head. Owed: `python -I tools/check.py build-twins --base C` when no measured run is on, and quote its line.

## Findings
P0: none. P1: none.
- P2-1 No check.py line for 2ff197814. Fix: run it, quote it.
- P2-2 skipped_list_twins test can pass vacuously (no GPU / raw != 0). Fix: log or assert that it ran.
- P2-3 No test that capped == uncapped on mirrored slots. Fix: the property test above.
- P2-4 Cosmetic: ten spaces inside the heap-line string (descriptor.rs, "making;          heap range"). Fix: one space.
- P2-5 `stale` path is test-only; do not read its test as evidence for production.
Run advice: one paired A/B with both on, 32 lists. Frame line: twins skipped per frame (CHANGES says 12,000-18,500; RAWDESC-READ-1 says 19,033). Heap line: MiB asked (about 30.5 here per POMXARK-P124-1). Gain expected small (about 0.3 ms for the cap by that note); end the run once both lines are in.

## What I tried and could not break
Late descriptor copy, shader built after the heap, second heap with another raw setting, title rewriting a descriptor, constant/root/compute readers, count growth between polls, a record straddling the cap, a write in the cap's own page, ticket vs standing take, another reader of heap.written, off-path differences.

## Q5 SOFT_BATCH (POMXARK patch 4b)
- READ IN CODE: absent. git grep -i for SOFT_BATCH, soft_read, LAZY_AT, SOFT_VIEWS, maybe_lazy over apps, crates, xtask, tools in build-twins: 0 hits. POMXARK-P124-1.md is right. Their patch (discussion [#3556](https://github.com/trustno1-coder/VIctory-NVIDIA/discussions/3556), text UNTRUSTED): LAZY_AT 256 -> 4 MiB and up to 64 contiguous soft_read views under one LAZY.read(); THEIRS prep 61.3 -> 44.9 but frame only 70.9 -> 68.3.
- Our lazy landing is a different design (crates/victory-gpu/src/lazy.rs: per-slot RwLock, Slot::read at lazy.rs:190; callers land_range 701, keep_ahead 783, on_fault 933, Lander::land 485). WORKBOARD 17:29 11-30 (MOD35): our port lacks the soft-views parts; LAZY_LAND=1 is in tonight's baseline.
- Equivalent worth porting: GUESS, none proven. Nearest place is land_range (lazy.rs:701-730), which takes slot.read() then slot.write() per range per slot; a batch of contiguous ranges under one lock would go there. There is no measurement of our Slot lock waits, and their gain is mostly the 4 MiB window, which has no counterpart here. Do not port; measure Slot::read waits first if lazy landing shows in a profile.
