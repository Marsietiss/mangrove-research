# DESC-SITES-1: descriptor store hooks instead of the per-round heap slot scan (design, CONDUCTOR step 2)

2026-12-02, MAX-agent (Opus), documents only: no code, build, run or subagent. Worktree read: `build-count-launch` (0f59631f1). Switch: `VICTORY_DESC_SITES` (off = byte-identical). Next: two independent Sonnet refutes (CONDUCTOR step 3).
Labels: KIT (GDKX 10.0.26100.9661, own words), MEASURED, CODE (our tree, file:line), EXA, GUESS, THEIRS (other trees, unverified here).
Sources, in the user's order: code graph (`graphify explain sync_heaps`: descriptor.rs L466, callers begin_sync_heaps L246 and two tests; lines rechecked in the worktree); kit graph (query "descriptor heap": d3d12x-differences-from-pc :: Descriptor heaps, graphics-memory-overview :: descriptor heap memory changes, both read); notes graph (port_descriptors / VICTORY_WRITE_SITES / HEAP_TICKET nodes); Exa once (x86 store ordering, sfence); then files by hand: ref trees, contracts, WORKBOARD.
Reference trees: `ref/lobomfz-xmem` (GPL-3.0: descriptor_sites.rs, port_descriptors.rs; "renderer port 2", via mskh/codec-d) and `ref/wt-memory-source-20261202` (GPL-3.0: heap_sites.rs, heap_marks.rs). Both may be ported with credit behind the switch. The site table is the title's offsets, so it is data, not their code.

## 0. Short answer
- The six stores are real in OUR image (MEASURED, section 2). Six alone are NOT enough (THEIRS): with them, lobomfz's fallback still found 150-300 records a frame on 16 of ~290 pages. They added the title's two `memcpy` table copiers, a 128-byte copy, and import hooks on memcpy/memmove/memset. wt's tree hooks 31+ more writers in the same memory (allocator lists, the persistent-slot pool). So stage 1 is a census and nothing more. The hooks replace the scan only when the census shows zero dangerous misses.
- The frame-time prize is not 13 ms. The 13 ms note (CODE descriptor.rs:209-213) describes the time before the scan moved to its own thread. Today `HEAP_SYNC_ASIDE` (default on) runs the scan on `victory-heap-sync`; the submitting thread pays only what it waits (`SYNCED[6]`, "ms waited for") plus contention. MEASURED 12-02 03:3x (WORKBOARD:2553): heap sync 13-14 ms a frame of that thread. What the submitting thread waits today is unknown: the count reports it.
- A cheaper sound lever comes before the hooks. The scan reads whole 64 KiB pages (CODE watch.rs:36 PAGE; 230 pages x 2048 slots = 471k, which matches the note's 470k). If the heap's dirty 4 KiB parts (WT-D1, PAGE_PARTS) are few, reading only those saves most of the read and compare with no title patch (stage 2a). The hooks additionally save the watch ask (stage 2b).

## 1. Contract map (rule -> what the design does -> status + test)
| Rule | Design | Status |
|---|---|---|
| CP-A25 LIMIT (ordering statement 1: bytes written before the submit call are what that submission reads) | Each stub stores the record, then the slot byte, then the chunk byte (program order). A round that covers a submission begins after `title_submitted` (queue.rs:587 -> descriptor.rs:371) and swaps the chunk byte before reading slots. Under x86 TSO with write-back memory, a mark seen means the record is seen (EXA). The title's own sync before submit makes its earlier marks visible to our thread (CP-A25 title duty). | kept on paper; unproven until T4 |
| WT-A19 duty (every write before the submit call is in the journal before the work reads) | The marks are a journal. That is only true if every writer notes. | UNPROVEN: count stage (changed-not-marked) and T3 |
| CP-A13 GUARANTEE (heaps written with plain stores, copies from any heap; KIT read) + section 3 "may not skip re-reading a slot without a stamp" | The marks are a stamp the console does not give. Skipping unmarked slots is a host rule STRICTER than the kit: it holds only if the census is complete. | host rule; needs the count + latch |
| CP-A7 LIMIT (title drains WC before the GPU reads) | On the PC the title's WC bit is dropped (CODE xmem.rs:103-105, HOST_PROTECTION 0x1ff). If a heap page is ever WC-mapped (WC_BAR placement), a WB mark may be seen before the WC record (EXA: WC stores are weakly ordered). So adopt() refuses a heap whose protection has 0x400/0x200 and logs it. | kept by refusal; T7 |
| CP-A2 SILENT (when the GPU reads a record) | Unchanged: host descriptors are still made before our Execute (host.rs:11854 begin_sync_heaps). | SILENT, no change |
| GX-A17 / CP-A1 (a list wait met by a later CPU store) | Records written after the submit, before a wait is met: the round after the wait (existing heap_ticket/floor path) takes their marks. Same as today. | kept as today |
| LD-A1 GUARANTEE (one copy; GPU stores change title bytes) | Our own writes into heap memory (landing, deferred title copies/fills at submit, Create*View/CopyDescriptors records) must mark_range: they are writers no stub sees. wt's tree marks the three fill/copy places (THEIRS host.rs:11917/11978/12033). | duty; T9 |
| MEM-A16 / WT-A9 (one physical page at several addresses) | A record stored through an alias address is outside [start, start+len) and is not marked. Today's scan, which watches by heap address, misses it too. Count: "changed on pages the watch did not report". | SILENT for us; counted |
| WT-A26 SILENT (vectored handlers, guards) | A heap page under guard faults inside OUR stub (rip outside the image). Our fault handler must not depend on rip being in the title image (titlewrite records rips). | UNPROVEN: T10 |
| Patched title code (our host rule "title sees identical results"; kit SILENT on patching) | Same bytes stored, every register restored, flags clobbered only where the next instructions (`movzx`, `cmp`) set them before use (MEASURED in our bytes, section 2). Pushes go below rsp (Windows x64 has no red zone: GUESS-ABI, ported test T6 checks registers and bytes). | kept; T6 |
No title-visible behaviour changes in a SILENT area, so no user sign-off is needed (the title's stores and results are unchanged). Skipping unmarked slots in stage 2b changes our host's freshness, not the title's view, if and only if the census holds.

## 2. Sites in OUR build (MEASURED offline, 12-02 19:0x)
Read from `bvh-runs/cache-rel-0.4.0/images/victory-image-b99f876b74d4a77f.dll` and `cache-mod8` (same sha256 baa00534db1a9af4..., 120,181,760 B), PE sections mapped (.text 0x1000..0x5f40966). Script: scratchpad ds/verify.py (offline byte compare, nothing run).
| Site (image offset of the window; store at +k) | Store | Result |
|---|---|---|
| S1 0x4d9f04f +10 / S2 0x4d9f10d +10 (graphics filler +0x4d9efd0) | `vmovups [rcx+rsi],ymm0` | MATCH both |
| S3 0x4d9f19c +12 | `vmovups [r9+rsi],ymm0` | MATCH |
| S4 0x4eec95d +11 / S5 0x4eeca08 +10 / S6 0x4eeca82 +11 (compute filler +0x4eec8e0) | [r9+r8] / [rdi+r8] / [r10+r8] | MATCH all |
| C1 0x4d9f37d call / C2 0x4d9f540 call (table copiers) | `call` -> 0x5f40560 (title memcpy) both | MATCH, target checked |
| C128 0x4d9f25f (+10, 9 bytes: last two of four 32-byte stores) | `vmovups [rbx+20h]/[rbx]` | MATCH |
Each window runs from the `and r,7FE0h` (slot offset, 32-byte records) to the `cmp` after the store.
CLASH (MEASURED, file compare): the contributor's `write-sites.txt` (VICTORY_WRITE_SITES, used in the 18:1x ALL arm) names 0x4d9f059 (S1 store), 0x4d9f117 (S2), 0x4eeca8d (S6) and 0x4d9f25f/264/269 (C128). Our write_sites.rs decodes whatever bytes it finds and does not compare them first (CODE write_sites.rs:226-281). Rule: DESC_SITES applies BEFORE write_sites (run.rs:283), and write_sites skips every offset inside a DESC window (an exclusion list passed in, one log line). The descriptor stubs leave out the compare-first; that is a later option.
At load: compare every window's bytes in the mapped image. All windows match, or none is patched (wt's rule): one log line per site (Done/Differs/Failed) and one summary. Also refuse if increment(view heap) != 32 or the heap start is not 32-byte aligned. tls::redirect does not touch these windows (THEIRS wt). The check is repeated at load, because a file hash is not the mapped image.

## 3. Writers of the heap: hooked, ours, fallback
- W1 stubs: S1-S6 (one slot each), C128 (four slots), C1/C2 to a `title_copy` wrapper (title memcpy, then mark_range over [to, to+n)).
- W2 import hooks: bind the title's VCRUNTIME memcpy/memmove/memset to wrappers that mark_range (THEIRS lobomfz victory-hle host.rs:86). Ours has no such binding yet (CODE: no "memcpy" in victory-hle); it would live in the loader's import binding.
- W3 our own writers call mark_range: descriptor.rs `mirror`/`mirror_run` (create_*/copy), land.rs writes into a heap range, host.rs deferred title copies and fills whose destination is in a shader heap (`in_shader_heap`, as in wt).
- W4 not hooked (known THEIRS): allocator lists and the persistent-slot pool links in the same memory (wt heap_sites OWN[31], pool_users). These are not records. The count classes them by word 0 (VIEW_TAG or not) and by `shows_none`.
- Marks only the first placed shader-visible VIEW heap (as lobomfz). Sampler heaps and any second heap keep today's scan. Marks past `mirrored_count` (DESC_MIRROR_CAP) are ignored, the same as the scan.

## 4. Marks, take, fallback
- Cells (repr(C), 32 B, read by the stubs): start, len (0 = off, stored last with Release), slot map pointer (1 byte per 32-byte slot), chunk map pointer. A chunk is 128 slots = 4 KiB = one watch part. Chunk bytes are padded one per 64-byte line (wt's LINE idea, THEIRS), so title threads filling different 4 KiB do not pass one line around. The maps are leaked, never freed (a stub may be marking while the heap goes; THEIRS).
- The stub sets the chunk byte UNCONDITIONALLY. Test-before-set (read the chunk byte, store only if 0) loses marks under TSO: the slot store may wait in the store buffer while the chunk load reads 1; the taker then clears the chunk, reads slot 0, and the late slot mark is stranded under a clear chunk. Must-fail model test T4b.
- take(heap): for each chunk byte != 0, swap it to 0 (locked, full fence), then swap each slot byte -> runs. lobomfz `take` shape, ported with credit.
- Stage 2b read: per marked chunk, one `read_into` of the 4 KiB (the kernel read survives an unmap, as today); compare ONLY the marked slots against last-seen (`Copied::changes` per run); then the existing classify/make path unchanged (tabled / wait / nothing / make).
- Fallback (stage 2b): (F1) W3 marks. (F2) The heap's watch is asked ONCE per frame, not per round: every dirty 4 KiB part is compared whole against last-seen; any changed view record there that no mark named counts `missed`. (F3) A rolling audit compares A=4 pages a round whole. If F2 or F3 ever finds a missed view record, a latch puts that heap back on today's full per-round scan for the rest of the run (fail closed), with one log line naming the page. Until the latch fires, that slot can be stale for up to one frame. That window is why stage 2b needs a clean census.
- Stage 2a (no title patch, sound by construction): keep the per-round watch ask, but read and compare only the dirty 4 KiB parts, not whole 64 KiB pages.

## 5. Threading and ordering (no lock on the title's store path)
- Title thread: record store; slot byte; chunk byte (plain stores, write-back memory). The stub takes no lock and makes no call. lobomfz's mark_range takes an RwLock read only in the copy wrappers (W1 C1/C2, W2), never in the six stubs.
- Taker (victory-heap-sync): a round that covers submission X begins after title_submitted(X) (ROUND_COVERS > enqueued, descriptor.rs:315-329). Every record the title wrote before X's submit call (CP-A25) happened-before that call through the title's own sync. x86 stores are multi-copy atomic, so the record's marks are visible to our round, which runs after the Mutex in title_submitted. A slot the title rewrites after our take is marked again and goes to the next round, as the scan's watch does today.
- Early rounds (sync_early, 4 ms) also clear marks. That is safe only with write-back memory (WC refused in section 1). A record of 32 bytes stored in two halves: the mark comes after both (program order), so it is still safe.
- Heap goes: len=0 first (Release), so a stub that loaded the old len writes into leaked maps only. adopt() stores the pointers and start before len. A stub that loads start before len may pair an old start (0) with the new len; the address then lies far above len and nothing is marked (GUESS-safe; T8).

## 6. Stages
- Stage 1, count (`VICTORY_DESC_SITES=count`): hooks W1 (+W3 marks; W2 behind `VICTORY_DESC_SITES_IMPORTS=1` so its share is seen apart). It STILL scans exactly as today and takes the marks at the same round. To avoid a race in the classification: a slot the scan finds changed but whose mark is absent from this take is re-checked against the next round's take (a late mark = `late`, not `missed`).
  One line per frame: `desc sites (count): S patched/9, marked M, scan changed C, marked&changed MC, changed-not-marked {view-made V, view-tabled T, view-waited W, nothing/none N} each split {in a marked 4K chunk, in a dirty unmarked 4K part, on a page the watch did not report}, late L, marked-unchanged U; scan ms: ask A, read+compare R, make K, waited-by-submit Wt; dirty 4K parts P of pages G; take ms Tk; first 8 missed pages (addr, word0)`.
  Must show to go on: V+W+T == 0 in every scene, AND N's pages are known non-record writers (W4). Scenes: shop, road, world load / teleport, a cutscene, ≥3 min each.
- Stage 2a (`VICTORY_HEAP_SYNC_PARTS=1`): build it if P/(16G) < 0.5. It needs no hook.
- Stage 2b (`VICTORY_DESC_SITES=1`): take marks, F1-F3, latch. Only after stage 1 is clean and section 7's rule holds. Keep 2a on as F2's reader.

## 7. Cost (ms, not MB)
- Today MEASURED: 13-14 ms a frame of the heap-sync thread (WORKBOARD:2553). The split ask/read/make is printed by sync_line, but no recent value is in the notes: the count gives it. THEIRS (mskh): 15-16 ms, 5-7 of it asking; with the hooks, ~90 -> ~1 ms (their whole sync + pass, other hardware).
- Hook cost on title threads (GUESS): about 12 extra instructions and 2 byte stores per record store; at 1e5-5e5 records a frame, 0.3-1.5 ms of title-thread time spread over the recording threads. The count measures it as prep ms, count vs off, at matched draws (shop, ABAB).
- Rule for stage 2b: projected saving = (A + R) - (Tk + chunk reads + F2 once a frame + F3), measured in the count run. Build 2b only if (i) the saving is ≥ 3 ms a frame of the heap-sync thread, AND (ii) Wt ≥ 1 ms a frame (or the frame line shows heap sync on the critical path), AND (iii) count-vs-off prep is ≤ +0.5 ms. If (ii) fails, the gain is CPU-core relief only: say so, and do not claim frame time.

## 8. Tests (each with a case that must fail)
- T1 `contract_wt_19_desc_unhooked_write_is_stale_without_fallback`: a test heap with marks-only take and F1-F3 off; a plain store (no stub) to a slot; the round MUST leave the host slot stale (asserted stale). Same with F2 on: made. Proves the fallback is the only thing that saves an unhooked writer.
- T2 `desc_site_with_other_bytes_patches_nothing`: one window byte changed -> Differs for all (all-or-none), image bytes unchanged, a log line (port lobomfz `other_bytes_are_left_alone`); outside the image -> Failed.
- T3 `desc_count_catches_changed_not_marked`: plain store -> V==1; stub store -> V==0. Control: if the detector compared against bytes already updated by the mark pass, V would be 0 for the plain store, so the test fails it.
- T4 `contract_cp_25_desc_marks_before_submit_are_taken`: N threads run the stub window in loops; a barrier stands for the submit; the taker's round after the barrier must name every slot written before it (stress, 1e6 iterations). T4b `test_before_set_chunk_loses_a_mark`: a deterministic interleaving model of the store buffer; the conditional chunk store MUST lose a mark there, and the unconditional one must not.
- T5 `write_sites_skip_desc_windows`: a list naming 0x4d9f059 leaves the DESC jump in place; without the exclusion the test must see write_sites decode `e9` and warn.
- T6 port lobomfz `a_hooked_site_stores_and_marks_its_slot` + `the_128_byte_copy_stores_and_marks_its_four_slots` (registers, bytes, in-heap / out-of-heap / straddling chunk 0-1).
- T7 `desc_refuses_wc_heap`; T8 `desc_marks_nothing_with_old_start_or_len_zero`; T9 `desc_our_writes_mark` (create_srv, copy, a deferred fill into the heap -> V==0; must fail with W3 off); T10 `desc_stub_store_to_guarded_page_resumes` (rip outside the image).
All through `python -I tools/check.py <worktree>`, never by hand.

## 9. Open questions (for the refuters)
1. Does the heap's `Tracked::take` already return 4 KiB parts? (470k = 230 x 2048 says the scan reads whole pages.) If parts are on, stage 2a is free.
2. Current Wt (submit-thread wait) and the A/R/K split: unknown until the count. Without them the 13 ms is not a frame-time claim.
3. Which writer fills the 150-300 records a frame lobomfz could not attribute after W1+W2? Our count's page list plus the titlewrite fault book (rip) should name it.
4. Is the view heap ever WC_BAR-placed under the zero-copy substrate (heap protection at adopt)? Section 1 refuses it; how often would that refusal fire?
5. Is the W2 import rebinding the title's memcpy itself a title-visible change (exception unwinding through a wrapper)? GUESS no (a leaf wrapper with a tail call); T6-style test needed.

## VERDICT (MAX, 19:14 2026-12-02): DO NOT BUILD on today's numbers (DESC-SITES-REFUTE-B)
- MEASURED run 20261202-190231 (shop, 385 one-second lines): heap sync = 4.0 ms/frame on its own aside thread (ask 1.73, read+compare 0.63, make 1.52); the submitting thread waits 0.63 ms (SYNCED[6]); worst second 16.5 ms thread / 10.2 ms waited. The '13 ms / 470k slots' figure predates the aside thread (descriptor.rs:209) and is stale: today ~33k slots scanned.
- P0: stage 2b ceiling ~2.4 ms (ask+read) < the design's own >= 3 ms go bar; the 0.63 ms wait < the >= 1 ms bar. Fails its own go rule.
- P1: stage 2a already in the tree (watch.rs take_with, VICTORY_TAKE_PARTS default on: 206 pages, 4.1 MB read, ~20 KB/page). THEIRS 90 -> 1 ms had no aside thread and no part reads: does not transfer. Hook cost on title threads (+0.3..1.5 ms GUESS) may exceed the win.
- Reopen only if a road / load / cutscene scene shows ask+read >= 4 ms AND submit wait >= 1 ms. Site bytes (9 windows) verified and the patch design held under refute: kept for that day.
- REFUTE-A (contract) stopped unfinished by MAX: a cost DO-NOT-BUILD does not depend on it.
