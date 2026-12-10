# HEAP-HOOKS-1: Larp's heap-statement hooks, count mode (Opus 5.5, 2026-12-07, no game)

Branch `max/heap-hooks` (worktree `W\build-heap-hooks`, from integration 1b531a91d). Switch `VICTORY_HEAP_HOOKS=count` (launch; default 0 = no title byte touched, path byte-identical apart from one atomic load at each tap). Port of Larp (gamingwithhomie/larp, GPL-3.0-or-later; credit in code headers and CHANGES).
Labels: CODE (read / written), MEASURED, KIT, EXA, GUESS.

## Scope table (continuation 12-07 09:1x, after run 090020)
| id | status | evidence / what is left |
|---|---|---|
| S1 | done | as before: 17 of 17 placed in run 090020 (MEASURED, `heap hooks  17 of 17 placed`), no crash / device removal in ~2.5 min. |
| S2 | blocked (I_Lim) until the next launch shows `CONTROL [the rest] ... found seen only N` = planted N | Cause of the failed control FOUND (MEASURED, asm): the plant was `AtomicU64::fetch_or(0, SeqCst)`; at opt-level 3 LLVM lowers an idempotent seq-cst RMW to `lock or dword [rsp], 0` (a fence on OUR stack) and writes nothing at the page. Fixed on `max/heap-hooks` 1fcf817b6: `poke` = `lock or qword [p], 0` as inline asm, plus a find-only GetWriteWatch of the page right after (bit set / not set / refused counted in the line), plant on a quiet page the twin sync asked 3 frames running, alternating [the rest] / [descriptor heaps], counted per part. Tests: see "Tests (continuation)". The zero of run 090020's [the rest] SEEN ONLY stays UNTRUSTED (no working control in that run). |
| S3 | done (analysis) + one item measurable at the next launch | the 0x12860000 writer: GUESS strong = our own device entry points (`descriptor::copy_simple` / `record`) writing descriptors for the title, which no hook can see; now tapped (`named only by our device writes`) so the next launch says it. Recipe below. No mechanism trusts the hooks. |

## What was built (CODE)
- **detour** (`victory-loader::detour::detour`, `site_is`): Larp's relay + displaced copy + jump back, bytes compared before writing; RIP-relative fix-up. Only `detour` ported (not replace / call_site / patch: `callhook` has ours). Why not our `callhook::hook_entry`: it cannot move a RIP-relative prologue (`frameheap_flip` has one) and does not let the hook see the return.
- **heap_hooks** (victory-hle): Larp's 17 hooks, same range arithmetic, all through `victory_gpu::heap_events::reported`. Differences from Larp, each on purpose:
  - nothing fed (Larp copies to the card);
  - material bind does NOT wait for a setter in flight (Larp waits; title-visible timing) — counted as oddity 6;
  - view finish list NOT edited (Larp's `without_unheld` hang-fix — title-visible; not a heap statement);
  - no allocation in a hook: transient page marks = static table of 65,536; kept pages = fixed table of 512 contexts (full -> oddity 7); freed pages on the stack (512; more -> oddity 0). Locks: short `Mutex`es without allocation, never across a title call.
  - install refuses all if the hash is not b99f876b or ANY of the 17 sites differs (named, with the bytes found); a detour that fails to place is named; the line then says NOT COVERED.
- **heap_events** (victory-gpu): taps (one atomic load each with the switch off): `watch::kernel_written_in` (every kernel GetWriteWatch answer: range asked + pages found), the guard fault handler, the heap twin's sync (marks its askings as "twin sync"), `heap_twin::heap_reserved` (book made), `heap_twin::descriptor_heap` (descriptor pages), the host window line.

## The 17 hooks (CODE; sites MEASURED offline 17/17)
| # | title function (+rva) | reports (event) | site |
|---|---|---|---|
| 0 | frame_gpuqueue_enqueue_lists +0x2A42D0 | freed transient pages (released), retired pages still held, the kept page left (transient retired / released) | match |
| 1 | frame_gpuqueue_enqueue_batch +0x607530 | compute batches' freed pages (released) | match |
| 2 | frame_gpuqueue_discard_batch_items_q +0x1F6130 | nothing (forgets marks) | match |
| 3 | gctx_kick_q +0x57300 | notes the kick; kept page reported at the nested enqueue (transient kick) | match |
| 4 | gctx_end_phase_submit +0x60780 | as kick when the flag is 1 | match |
| 5 | cctx_kick_async_q +0x94460 | kept page from its cursor (transient kick) | match |
| 6 | frameheap_flip +0x26784B0 (RIP-relative prologue) | frame heaps 1-3 bottom-up ranges not written back (flip); ends the book's frame | match |
| 7 | xmem_cache_writeback_range +0x4E4B670 | the range written back (write-back) | match |
| 8 | gbuf_material_cb_instances_create_q +0x4F966A0 | every block + texture-index table (material) | match |
| 9 | gbuf_material_set_cb_param_q +0x4F96890 | the parameter's block | match |
| 10 | gbuf_material_copy_param_q +0x12808C0 | the block of a constant parameter | match |
| 11 | gbuf_material_set_texture_index_q +0x4F669B0 | the table | match |
| 12 | gbuf_material_rebuild_texture_indices_q +0x249A790 | the table | match |
| 13 | gbuf_material_bind_instances_q +0x4DA8BD0 | unstamped named blocks / table (once per draw, Larp's comment) | match |
| 14 | gpupool_record48_rebuild_q +0x4F3F640 | one 48-byte record (record pool) | match |
| 15 | drawpacket_build +0x35A3B80 | the 92-byte draw record (draw record) | match |
| 16 | frameheap_view_finish_fill_items +0x31890 | per-LOD instance lists of frame heap 5 (instance lists) | match |
(Larp's 18th, the hit-record builder, is diagnostics-only in Larp; not ported.)

## What the hooks do not cover (S3)
- **The shader-visible descriptor heaps the title places in the graphics heap** (HEAP-ONE-1: the first ~38 MB; all 45.7 kernel askings / 5.15 ms a frame are over them). None of the 17 hooks reports descriptor writes (CODE: no hook touches `desc_*`); Larp feeds descriptors by a separate group (`tablefill`, `global_tables`, `view_pool_free`), not by heapfeed. So for the cost HEAP-ONE-1 found, **these 17 hooks are expected to give nothing** (GUESS, strong; the launch's [descriptor heaps] part should show SEEN ONLY ≈ all seen there). Taking the descriptor askings away needs Larp's descriptor hook groups (a separate port; I_Lim).
- Writers outside regions R2-R4 of Larp's model: anything the title writes in the heap outside the transient pool, frame heaps 1-5, the gpupool region, the matcb pool and the record pool (Larp's heapfeed doc names only these). Heap 4 is card-only (no CPU writer by design).
- **Our own writes** into the heap (DirectStorage `physical_write`, O4 steps of ours, the control): never reported by a title hook; they show as seen only (the control is subtracted by count in the line).
- Writes on a page that a hook named in the same ±1 frames are hidden (page granularity of write watch: the OS answers per 4 KiB; finer would need a snapshot compare: I_Lim). "thinly reported" (< 512 B of the page named) is printed to bound this.
- Larp's own guard against misses is its diagnostics `LARP_HEAP_CHECK` model compare; not ported (our write watch is the observer here).

## Contracts
- Code bytes of 17 title functions rewritten in memory: SILENT (kit graph query on code-page integrity found no CP / LD / MEM rule; same class as our settings / prompt / frame-rate patches). Larp does the same.
- Count mode writes no title byte except the jumps and the control's `lock or qword,0` (value unchanged under any race; title-invisible: no rule broken, LD-A1 kept).
- A later `=1` (feed from hooks) would rest on a TITLE rule (every CPU write in R2-R4 is announced), not a console rule; this count is its evidence and must show SEEN ONLY ~0 in [the rest] with the control found.

## Cost (CODE; MEASURED numbers in "Tests" when the lock run lands)
Per hook call: one atomic add + the range arithmetic Larp has; per reported range: one fetch_or per 64 pages + one fetch_add per page (`report_cost` test prints ns). Judging at the flip: two passes over ~740 words a frame (heap 185 MB), printed in the line as "judging at the flip N us". Larp's own call count (theirs): material bind "once per draw" = 6-12k a frame at Larp's draw counts (LARP-REF-1).

## Launch recipe (first, SUPERSEDED by "Corrected recipe" below)
Exe from the train with `max/heap-hooks`. Profile = the current reference (Play-reflect2x, has `VICTORY_HEAP_TWIN=1`) + `VICTORY_HEAP_HOOKS=count`, and add `victory_gpu::heap_events=info` to VICTORY_LOG (book line at start). Needs VICTORY_HEAP_TWIN in count|ro|1 (else the line says NOT COVERED: no heap).
Which lines answer: at start `heap hooks  17 of 17 placed` (stdout, in victory.log) and `VICTORY_HEAP_HOOKS=count: the book covers the graphics heap`; then every window `heap hooks (VICTORY_HEAP_HOOKS=count): ... [descriptor heaps ...] ... [the rest] ... SEEN ONLY ...; CONTROL ... planted N, found seen only N ...; covered`. The answer: [the rest] SEEN ONLY per frame (and its runs' addresses) with CONTROL found = planted; 2-3 windows in play suffice (~30 s), then STOP-RUN.
Risk if a table value were wrong for our build: hooks read title structures (bounded walks, guards) — the same reads Larp ships; sites verified 17/17.

## Tests
MEASURED: `tools\lock run --kind test --owner HEAP-HOOKS-1 -- cargo test -p victory-loader -p victory-gpu -p victory-hle --lib -- detour heap_events heap_hooks --test-threads=1` granted 08:56:42, exit 0: 14 passed, 0 failed (heap_events 8 incl. the planted-write control on a real write-watched page, heap_hooks 3, detour 3 incl. the RIP-relative prologue). First attempt 08:51 failed to compile (`gen` is a reserved word in edition 2024): fixed, committed.
Cost (MEASURED, test profile = unoptimised, so an upper bound): report of 256 B 39 ns; report of 2 MB 5.4 us; judging one frame of a 64 MB book 138 us. Expected at our heap (185 MB, two passes) ~0.8 ms a title frame unoptimised on the title's update thread at the flip; release unmeasured (GUESS ~10x less); the live line prints it ("judging at the flip N us"). If too high, judging can move to our thread (I_Lim). Per-hook calls: Larp's own figure for the bind is "once per draw" (theirs), ~6-12k a frame at 39 ns + loads = well under 1 ms spread over the title's recording threads (GUESS until the line's per-hook calls are in).

## Sources
- Code graph: used for the tap site (`watch.rs::kernel_written_in`, snapshot line 841; worktree ~753). Kit graph: queried code-page integrity: nothing (SILENT). Notes: LARP-FORKS-SCOUT-1, LARP-REF-1, LARP-1, HOST-RT-1 (our tree places no title-offset detours for the BVH; only callhook entry hooks exist), HEAP-ONE-1 sec. 1 via MAX's notice. Exa: not used (detour mechanics are in Larp's file and our callhook tests).

## Run 090020 (MAX's run 20261207-090020, exe 97e226fc5, Series X + host RT, reference spot, VICTORY_HEAP_HOOKS=count; MEASURED from its victory.log)
- `heap hooks  17 of 17 placed`; book 0x11e00000 + 185 MB; descriptor heap at heap offset 0 (`parts="0x0+10240 KiB gpu-ro, 0xa00000+1024 KiB gpu-ro, 0xb00000+27648 KiB gpu-ro"`); no crash; judging at the flip 68-154 us a title frame.
- [the rest]: seen ~1,590-1,636 pages a frame, all reported and seen, SEEN ONLY 0.00 every window; reported 4,705 pages (19.3 MB) a frame, ~3,000 of them asked and found unchanged.
- [descriptor heaps, 39.8 MB]: seen 1,380-1,510, reported and seen ~1,336-1,404, SEEN ONLY 59-73 a frame (twin sync / other askings about half each), largest runs 0x12860000 x8 in 81 windows.
- Calls a frame: write-back 6,314, material bind 6,770-7,072, record48 4,019, draw record 2,075; oddities: material binds ended while a setter ran 751-842, bytes below the trimmed cursor at an end of phase's enqueue 128.
- CONTROL: planted 15, found seen only 0, never found 12, found but reported 1 (the rest pending at the end) = FAILED in every window that planted. By the vacuous-zero rule the 0.00 proves nothing.

### Why the control was never found (CODE + MEASURED)
1. MEASURED (rustc 1.x of this PC, `--emit asm`, scratchpad `orzero.rs`): `fetch_or(0, SeqCst)` on a pointer at opt-level 0 calls the real RMW (`lock or [p]`); at opt-level 3 it is `lock orl $0, (%rsp)` and `ret`: no access to the page at all, so its write-watch bit stays clear. The exe is optimised; the unit test ran unoptimised (dev profile) and also used its own inline copy of the write instead of the game's function: two differences, the first is the one that hid it.
2. The other suspects the brief named, checked by code: the page asked by nobody afterwards (possible with the old choice: any asking's page, e.g. a descriptor-step range asked once; now the choice needs twin-sync askings in each of the last 3 frames: the twin sync asks the placed parts whole every sync, 20 askings a frame in 090020); watch reset by another asking before ours (any resetting asking that finds it is recorded by the same tap, so it would still count as seen); guarded / GPU-only parts (the plant needs PAGE_READWRITE committed, else skipped and now counted "no quiet page"); `lock or` setting the bit: yes when it is emitted (test `an_idempotent_atomic_or_is_no_write_when_optimised` checks both forms).
3. What our ask does to title-visible state: the new check is a find-only GetWriteWatch (flags 0) of one 4 KiB page: it resets nothing, so no asking of ours or the title's own XMem write watch (KIT: the title has XMemGetWriteWatch / reset / resume; graph only) changes. The plant changes no byte (locked OR of 0). Contract: LD-A1 kept (no byte stored differs); write-watch state of host pages is ours (SILENT for the title).

### The 0x12860000 seen-only pages (item 3)
- Heap offset 0x12860000 - 0x11e00000 = 0xA60000 (10.375 MB): inside the descriptor heap's middle part `0xa00000+1024 KiB` (its own placement between the 10 MB part and the 27 MB part), at +0x60000 of it; 8 pages = 32 KiB = 1,024 descriptors of 32 B, the same run every frame (MEASURED: 81 windows).
- Writer: the title does not store descriptors there itself in any hook's function; descriptors reach title memory through the D3D12 device, which on our side is OUR code: `descriptor::record` (views / samplers: 12 B at the handle) and `descriptor::copy_simple` / `copy` (CopyDescriptors: `titlewrite::put`), device slots 0x88-0xc0 (`device.rs:436-448`). Larp's notes (CODE, `larp-gpu/src/tablefill.rs` header): the persistent tables of the title's global blocks are written only through the device's CopyDescriptorsSimple, rewritten on a frame's first bind of a block (`desc_global_table_bind_{gfx,compute}_q`, Larp's `global_tables` group). So: GUESS strong = the title's global blocks' persistent tables, rewritten each frame by CopyDescriptorsSimple from `desc_global_table_bind_*`, the store made by our `copy_simple`. The new tap names our device writes per frame, keeps them apart from the hooks ("named only by our device writes", own runs list) and the next launch says whether 0x12860000 moves there (then SEEN ONLY in [descriptor heaps] should fall to ~0).
- Which Larp group would report it: `global_tables` (2 detours: desc_global_table_bind_gfx_q / _compute_q; in Larp it serialises the rewrite, it reports nothing) and, for the tables' contents, Larp's device `copy_simple` itself (`larp-gpu/src/descriptor.rs:1704`, not a hook). `tablefill` (2 detours: descriptor_table_fill, cctx_descriptor_table_fill_impl) covers transient tables in the contexts' transient pages (already reported by our transient hooks: [descriptor heaps] reported-and-seen ~1,336-1,404 a frame comes from those reports + write-backs); `view_pool_free` (1 detour) frees view slots (a write of the slot's record by the title's pool push, plus Larp's hold-back). Size for a later task: 5 detours, ~400 lines in Larp (hooks.rs 1150-1260, 1920-1990; tablefill.rs 488 lines) — NOT ported here. With our device tap the global-table writes are ours already: no hook needed for them (I_Lim: needs the launch to confirm).

### What the line now says (new, for the next stage)
`NAMED BEFORE THE ASKING`: of the pages each class of asking found written, per title frame (twin sync [the rest], twin sync [descriptor heaps], other askings [the rest], other askings [descriptor heaps]), the share a hook named AFTER the last asking that found the page and BEFORE this asking began (per page counters, asking numbers taken just before the kernel call), and the share with our device writes too; then `askings touching the heap, twin sync: N a frame, X ms` and `other (descriptor step): N, Y ms` (kernel call + answer conversion). That is the number a later "ask only what was named" stage stands on: it may skip an asking's pages only where this share is ~100 % AND the control of that part is found.

## Corrected recipe (one launch, MAX)
Exe from the train with `max/heap-hooks` 1fcf817b6 or later; profile as run 090020 (Play-reflect28: reflect25 + `VICTORY_HEAP_HOOKS=count`, log targets `victory_gpu::heap_events=info,victory_hle::heap_hooks=info`), needs VICTORY_HEAP_TWIN=1. Plants come every 60 title frames, alternating parts (120 frames a part): ~1.5-2 min of play after the scene is up gives 4+ plants a part, then STOP-RUN.
Which line and which number decide, in order:
1. `CONTROL [the rest] ...: planted N, kernel bit set right after ... N / not set 0 / refused 0, found seen only N` — must be found seen only = planted (≥ 3). Not set > 0 = the write still does not reach the page (then S2 stays blocked, I_Lim). Never found > 0 with bit set = the asking path loses it (a real finding: the twin sync would lose a title write too).
2. Only then `[the rest] ... SEEN ONLY x` (minus the planted pages the line names): this x is the trusted number (090020: 0.00, untrusted).
3. `CONTROL [descriptor heaps] ...` the same; then `[descriptor heaps] ... named only by our device writes A + SEEN ONLY B` and `largest runs named only by our device writes`: 0x12860000 there = the writer is our device path (item 3 answered).
4. `NAMED BEFORE THE ASKING ... twin sync askings [the rest] found F, by a hook before H %` and `askings touching the heap, twin sync ... X ms`, `other (descriptor step) ... Y ms`: the gain bound for the next stage.

## Tests (continuation)
MEASURED, through tools\lock (owner HEAP-HOOKS-1), commit 1fcf817b6:
- `cargo test -p victory-loader -p victory-gpu -p victory-hle --lib -- detour heap_events heap_hooks --test-threads=1` (dev profile): granted 09:12, exit 0 at 09:14:46: heap_events 11 passed, heap_hooks 3, detour 3; 0 failed.
- `cargo test --release -p victory-gpu --lib -- heap_events --test-threads=1` (the game's code generation): exit 0 at 09:16:45: 11 passed.
- The witness test prints: dev profile `fetch_or(0) set the bit true, poke set it true`; release `fetch_or(0) set the bit false, poke set it true`. So under --release the old write fails `plant_at` (bit not set) and "seen only": the control test is no longer blind as long as it also runs with --release (that run is part of this hand-back; the merge train's dev-profile check alone would NOT catch a regression of this kind: say so to whoever owns check-groups).
- Cost, release: report of 256 B 10 ns, of 2 MB 2.0 us; judging a 64 MB book 8.3 us a frame (185 MB, two parts: ~50 us; 090020 measured 68-154 us live with the old code).
Target dir deleted at hand-back.
