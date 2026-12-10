# DESC-MARKS-2: the missed view records, the other data, and what a live mode would cost (COUNT STAGE ONLY)

2026-12-06, Opus 5.5. No game launched. Continues `notes\current\DESC-MARKS-1.md`; brief in MAX's message (task DESC-MARKS-2) and `notes\process\WHIPLASH-PORTS-BRIEF.md`.
Branch `max/desc-marks2` (worktree `W\build-desc-marks2`) from integration a48f2047c. Switch unchanged: `VICTORY_DESC_MARKS` (launch; `0` default = nothing patched, nothing bound; `count`, `count+plant`). Still no live mode (`=1` parses as off).
Labels: MEASURED / CODE / CLAIM (Whiplash-AMD's or CNF's text) / GUESS. Limits: H_Lim / I_Lim / U_Lim.

## 0. Short answer
1. Missed view records (121-231 a frame, MEASURED): the best-supported writer is the **title's imported `memcpy` / `memmove`** (title code calling the runtime's copy; not one of the six stores, not a call of ours). CLAIM, Whiplash-AMD `port_descriptors.rs` `import` doc: their own fallback found "~250 view records a frame on 16 pages that the six stores had not told of, the last writers of their blocks the runtime's `memcpy` among them", and they bound `memcpy` / `memmove` to mark what they copy. Our count matches that size (median 180, MEASURED). DESC-MARKS-1 did not port that part. **Built**: with `count`, the title's `memcpy`, `memmove` and `memset` imports are bound to code that marks the slots they write (view records as views, the rest as not-view "fills") and then calls what the import was bound to before. The next run shows MISSED view records with and without that writer, and logs any that remain with their bytes, neighbours and block's last copy.
2. Missed not-views (4.0k-7.8k a frame; median 5.5k): the frame allocator's other data (constants, list nodes) on the same 64 KiB pages as the tables, plus slots of the title's view pool freed by `desc_view_pool_free` (which writes the free-list link over the record's first dword: CLAIM, CNF hooks.rs). Shaders never read these slots as descriptors through a table the title filled. A live mode can skip them for what shaders read, but it still needs a slow, counted page scan for **host lifetime** (a slot whose view was overwritten keeps its host view, and that view's resource, alive). They share pages with the tables, so no page can be handed back to today's path alone (I_Lim). Sec. 2.
3. Marked and unchanged (median 54.8k a frame against 9.4k marked and changed) makes a live mode that compares every marked slot **no cheaper than today** (GUESS from MEASURED rates: ~7.5 ms against 6.6 ms of asking + reading/comparing). **Compare-at-store** (the stub compares the 32 bytes it is about to store with what is there and marks only on a difference) cuts the marks to about the changed ones: GUESS 9.05-10.8 ms → about 4-6 ms of the sync thread a frame. Worth building as the live stage, after this count shows MISSED view records ≈ 0. Sec. 3.
4. Built (sec. 4), count only, behind the same switch: the copy hook; a FILLED class in the admission line; MISSED split by "a title copy wrote its block lately"; rate-limited evidence lines for every remaining missed view record. Tests: sec. 6.

## 1. The missed view records: candidates
Run of record (MEASURED, `rel045-dev2-check\cause-b1-rev\bvh-runs\20261206-190628-mangrove-series-x-play\victory.log`, 209 lines with > 1,000 changed slots): changed slots median 18.5k (2.2k-47.2k), of which views 12.7k; marked and changed 9.4k; EARLY 2.4k; MISSED view records median 180 (8-605); MISSED not views 5.5k (1.3k-15.3k); marked 64.6k (title stores 59.9k, ours only 4.4k), marked and unchanged 54.8k; classifying 2.56 ms (0.25-10.3). The heap's pages are not guarded: the sync line says "0.0 of the pages guarded views" on every line (MEASURED), so the heap is write-watched and **no fault tells which instruction wrote a page** (I_Lim: Whiplash recorded the faulting RIP per block, which only works under guards; we would have to guard the heap, which changes the path being measured).

| # | candidate | whose code | evidence | status |
|---|---|---|---|---|
| A | the title's imported `memcpy` / `memmove` copying records (e.g. from a CPU-only staging heap) into the shader-visible heap | title (a runtime import, bound by our loader: `victory-hle\src\host.rs` `resolve`) | CLAIM Whiplash-AMD (`port_descriptors.rs` doc of `import`, ~250 a frame on their rig); size matches ours (MEASURED 121-231, median 180) | BUILT: marked with `count` (sec. 4) |
| B | the title's global tables (`g_desc_global_tables`): "the first bind of a block in a frame runs the block's setter and rewrites every entry of its table" | title | CLAIM CNF `larp-game/src/hooks.rs` `GlobalTables` doc (build b99f876b); how the setter writes the entries is not said: through a `CopyDescriptors` call of ours (marked), `memcpy` (now marked), or inline stores (missed) | U_Lim: the evidence lines name it (a run of `x` neighbours in a table pattern, no title copy on the block) |
| C | other title code writing 32-byte records inline (an `rep movs` or AVX copy outside the six windows) | title | none yet | U_Lim: evidence lines (`copy_block=false`, record with the view tag) |
| D | ours: `Create*View` (`record` → `mirror` → `mirror_in` → `mark_ours`), `CopyDescriptors*` (`copy_simple` → `titlewrite::put` → `mirror_run` → `mirror_in`) | ours | CODE: every path that writes a view record into a placed heap ends in `mirror_in`, which marks before it returns. Graph: `mirror_in` callers = `mirror`, `mirror_run` only (DESC-MARKS-1 sec. 1); `record` and `copy_simple` are the only writers of records (grep of `write_unaligned` / `copy_nonoverlapping` in `descriptor.rs`: the others are tests) | covered |
| E | ours: the heap twin (`VICTORY_HEAP_TWIN`) and copy-backs | ours | CODE: the twin copies title → card only (`heap_twin.rs` doc); copy-backs write title memory but not through the title's import | not expected; if it happens it shows as C with `copy_block=false` |
| F | a race: a record stored by a hooked store whose mark a take cleared before the page read | ours (classifier) | CODE: covered by EARLY / LATE (DESC-MARKS-1 classes); LATE ~1 a frame (MEASURED) | not a miss |

A, B and C are all the title's code. Only D and E are ours, and D is marked.

## 2. The missed not-views (the other data)
- What (CODE + CLAIM): the marked heap is the memory of the title's frame allocator (CLAIM Whiplash-AMD: image +0x4d9f400). It hands out the draws' descriptor tables, constants, list nodes and more from the same pages. A changed slot whose new 32 bytes do not start with the view tag is one of these. Two more sources (CLAIM CNF hooks.rs): `desc_view_pool_free` writes the free list's link over the first dword of a pool slot's record (a title store, not hooked), and the pool's init. The new line separates the part the title's copies or fills wrote (FILLED, and MISSED not views "on a block a title copy wrote lately").
- What today's path does with them (CODE, `descriptor.rs` sync part loop): a not-view in a slot that showed none is "nothing" (no work); in a slot that showed a view, the host slot is made null ("no views" of the mirrored, 926-3,978 a frame, MEASURED sync line).
- Must a live mode still scan them? Not for what shaders read: a draw reads only slots its table names, the tables are filled by the six stores and copies (marked), and a slot the title overwrote with other data is not named by any table it fills afterwards (a title that did so would read garbage on the console too). Yes for **host lifetime**: an overwritten slot that once showed a view keeps the host view, and the reference to its resource, until something looks at the slot. So: a live mode drops the per-frame scan of these pages and keeps a sampled, counted scan (Whiplash-AMD's fallback: 16 pages every 8 frames), and every view the sample finds that no mark told of is made and counted (the admission's MISSED in the live stage). They lie on the same pages as the tables (the allocator interleaves), so no page can be handed to today's path by itself (I_Lim: a split would need the allocator's layout, which is title knowledge).
- Contract: CP-A13 is kept by the sampled scan only for not-views. For view records the marks are the stamp CP.md L94 says is missing, so this count is the evidence the stamp is complete. The host keeping a resource alive longer is not title-visible (SILENT; MEM rules cover the title's memory, not our host objects).

## 3. What a live mode would cost (per frame, median of run 190628, sync thread)
MEASURED (sync line, same run, 214 lines): sync round 10.83 ms = asking 2.15 + reading and comparing 4.43 + making 2.89 + ~1.4 other; 40.8k slots looked at; heaps_wait (waited) 4.24 ms. Reading and comparing per looked slot: 4.43 ms / 40.8k = **109 ns** (MEASURED ratio; it includes the page-sized reads).

| route | slots compared | asking | take of marks | compare | sum vs today's 6.58 (asking + compare) | on title threads | label |
|---|---|---|---|---|---|---|---|
| today | 40.8k looked | 2.15 | 0 | 4.43 | 6.58 | 0 | MEASURED |
| live, every marked slot (the marks as built) | 64.6k marked (+ copies) | 0 | ~0.3-0.8 (9.7k chunk bytes + 64.6k slot swaps; part of the 2.56 ms classifying, which also sorts and searches) | 64.6k × 109 ns ≈ 7.0 | ≈ 7.3-7.8: **no gain** | 60k stub runs × ~2-4 ns ≈ 0.1-0.25 | GUESS on MEASURED counts |
| live, compare-at-store (stub marks only when the 32 bytes differ) | ~9.4k changed-and-marked + ~2.4k early + ~4.4k ours ≈ 16k | 0 | ~0.1-0.2 | 16k × 109 ns ≈ 1.8 (fewer if a per-slot read is cheaper than the page read: U_Lim) | ≈ 2.0: **saves ~4.5 ms** of the sync thread | + a 32-byte compare per store, ~1-2 ns × 60k ≈ 0.1 | GUESS |
| + not-views left to a sampled scan | - | - | - | - | making −0.5-1 (no nulls for overwritten slots each frame) | - | GUESS |
| content tag (a hash per record kept by the stub) | as compare-at-store | | | | no better than compare-at-store and costs a hash per store | | GUESS: not worth it |

Reading: the 5.8x of marked-and-unchanged means the stores mostly rewrite the same records (tables refilled each draw from a ring that comes round to the same addresses with the same contents; GUESS). Marking every store helps only if a mark costs much less to compare than a page slot, and it does not: the compare per slot is the same. Compare-at-store moves the "unchanged" test into the title's store, where the old 32 bytes are one load away. Correctness of compare-at-store needs the same thing as any live mode: every writer marks (on a change). That is exactly what this count is for. One more condition: the stub compares against memory, not against what the host saw last, which is the same once every writer marks (CODE argument; to be tested in the live stage with a must-fail case of an unhooked writer). Ceiling on frame time: heaps_wait 4.24 ms (MEASURED median); the sync thread's saving shows in frame time only as far as the submitting thread waits for it (I_Lim, DESC-BOOK-1 sec. 6).

## 4. What is built (`max/desc-marks2`)
| file | what |
|---|---|
| `crates\victory-gpu\src\descmarks.rs` | `import(name, address)`: with `count`, `memcpy`/`memmove`/`memset` bind to `copy`/`shift`/`set`. Each forwards to what the import was bound to before (the runtime's, or `titlewrite`'s when `VICTORY_COPY_BESIDE=1`) with the same arguments and returns its result. Around the call, `written` marks the slots of the marked heap it touches: before the call, slots whose source tag is a view's get `BY_COPY` (so a page read meanwhile finds the mark); after it, slots whose own tag is a view's get `BY_COPY` and the rest get `BY_FILL`. One acquire load when nothing is marked or the call writes elsewhere. Per 64 KiB block: the frame and thread of the last title copy (`Blocks`). Classifier (`Book::round`): fill-only marks are kept apart from view marks; a changed slot with only a fill mark is FILLED; the plant also drops copy marks; MISSED split by `copy_block`; evidence (bytes, neighbours' marks ±4) kept for up to 8 newly deferred view records a round (2 once 88 were logged); every MISSED view record among the first 24, then each power of two, is logged as a WARN line. The line gains: copies hooked (which imports, i.e. the copy hook's own control), copies/fills into the heap and the slots they wrote, FILLED, marked by the title's copies only, fill marks taken, the missed split, logged count. |
| `crates\victory-gpu\src\descriptor.rs` | `VIEW_TAG` made `pub(crate)` (read by the hook). |
| `crates\victory-hle\src\host.rs` | `resolve`: `descmarks::import` after `titlewrite::import` (chained; off: unchanged). |

Off path (`VICTORY_DESC_MARKS` unset / `0`): `import` returns the address it was given, so nothing is bound and nothing is patched (CODE). Two exceptions to "byte for byte": `VIEW_TAG` visibility, and the `on()` check at import binding.

Not changed: the six-store patch (`desc_sites.rs`, all-or-none byte check), the scan, DESC-BOOK. No new patched site, so no new byte verification was needed. The copy hook binds imports and patches no code.

### Contract map (additions to DESC-MARKS-1 sec. 3)
| rule | kept / broken / SILENT | why |
|---|---|---|
| CP-A13 | KEPT | the scan is unchanged; the marks are only compared |
| MEM-A32 (descriptor heap memory is the title's) | KEPT | the hook writes no title byte the title did not ask for; marks live in leaked host memory |
| WT-A1 | KEPT | the copy runs on the title's thread as before; our work is a few loads and atomic ors, no lock, no allocation |
| WT-A3 (genuine faults reach the title unchanged) | AT RISK (I_Lim), same class as the stubs | a genuine fault inside the copy now unwinds through our frame (`extern "system-unwind"`, Rust unwind tables, so SEH can pass through). Before the call we read the destination's tag for a slot only partly inside the copy, on the same 4 KiB page as written bytes: if that page is unmapped the fault comes from our read (other RIP) instead of the title's copy. Same fault, different address. |
| binding a title import to code of ours | SILENT | as `titlewrite::import` (COPY_BESIDE) and the timeline imports; not counted |
| title-visible values | unchanged (CODE) | same bytes, same return value; timing only |

## 5. The ONE run arm (measured config: Series X + `VICTORY_HOST_RT=shadow` + `VICTORY_RT_SITES=host` + `VICTORY_HOST_RT_BARRIER_FIRST=1` + DLSS balanced, pinned shop pose)
Arm: `VICTORY_DESC_MARKS=count+plant`, **without `VICTORY_DESC_BOOK=count`** (2 of 2 load hangs today had it, U_Lim; not chased here). Count only: nothing the title or card sees changes except timing.
Answers (the first ~60 s of draws):
1. Stdout: `DESC-MARKS-1: 6 of 6 descriptor record stores ... patched`; log: `the title's placed view heap whose slots the stores mark`.
2. The line `descriptor store marks (DESC-MARKS-2, ...)`: `the title's copies hooked: memcpy+memmove(+memset)`. `NONE (copies NOT OBSERVED)` means the title imports none of them by name and A is not testable this way (then the evidence lines decide).
3. `into the marked heap N copies ... writing V view records`: V > 0 means the title's copies do write view records into the heap (candidate A exists).
4. THE QUESTION: `MISSED view records` per frame. Expected (GUESS): from ~180 to near 0 if A was the whole class. Whatever remains: `of them on a block a title copy wrote lately` and the WARN lines `DESC-MARKS-2: a view record changed in the marked heap that no store, copy or call of ours marked` (slot, handle, record bytes, neighbours, block's last copy) name class B / C / E.
5. Admission: both `unaccounted` 0; `FILLED ... of them view records` ~0.
6. Control: `plant: marks dropped` > 0 and `missed planted` > 0 (copy marks are planted too); `by the title's stores` > 0.
7. Cost: `classifying .. ms` (count stage only) and the sync line's ms against run 190628 (copies add a few loads per title copy into the heap).
Stop once 2-6 are read on a few lines.

## 6. Tests (through `tools\lock`, owner DESC-MARKS-2)
`cargo test -p victory-gpu -p victory-loader --lib -- descmarks desc_sites`, then `cargo check -p victory`. Logs `W\logs\desc-marks2-test.txt`, `desc-marks2-check.txt`. Result: sec. 8.
| test | holds | must-fail |
|---|---|---|
| `descmarks::a_title_copy_marks_what_it_writes_and_a_raw_copy_is_missed` (new) | `copy` and `set` write exactly what the plain call writes and return its value; views → `BY_COPY`, others → `BY_FILL`, the block's copy noted; classified: 2 marked and changed, 2 FILLED, the raw copy deferred then MISSED with its bytes and neighbours `.CFC*....` kept | the raw copy (a writer not hooked) must come out MISSED; without the hook the two copied views would be missed too (no mark) |
| `descmarks::a_fill_mark_explains_a_not_view_only_as_filled` (new) | a fill-only mark makes FILLED, not marked; a fill a round late is LATE; a copy view mark counts as marked by the title's copies only | - |
| DESC-MARKS-1's 7 + 3 | unchanged classes, plant, take, line, parse; sites, stub, all-or-none | as before |

## 7. Not verified
- Nothing ran in the game. Whether the title imports `memcpy`/`memmove`/`memset` by name is CODE-likely (titlewrite binds the same names and its doc says the title's `memcpy` faulted, run faults-1) but is shown only by the line's "copies hooked".
- Whether A is the whole class: U_Lim until the run. B (global table setters) is the next candidate. The evidence lines are there to name it.
- Compare-at-store: designed in sec. 3 only, not built (live stage).
- The cost rows are GUESS on MEASURED counts; the take's own cost is not split out of `classifying`.
- A stub store writes the byte 1 over a slot's copy/fill bits (`mov byte`), so a slot stored and copied in one round counts as "by the title's stores". Attribution only; admission unaffected.
- Re-adoption after `let_go` (a second placed view heap) re-points the slot maps and block cells while a title copy or store may still hold the old length: in that window an index can be read against the new, possibly shorter, map (memory is leaked, never freed, but an out-of-range access is possible). This race already existed for DESC-MARKS-1's slot maps. MEASURED 190628: 0 other placed view heaps seen, so no re-adoption happened. Not tested.
- The merge with other train branches touching `host.rs` / `descriptor.rs`: not tried beyond the integration base.

## 8. Test result
(appended when the lock runs end)
MEASURED (lock runs owner DESC-MARKS-2, 19:22-19:31): `cargo test -p victory-gpu -p victory-loader --lib -- descmarks desc_sites`: victory-gpu `ok. 9 passed; 0 failed` (7 of DESC-MARKS-1 + 2 new), victory-loader `ok. 3 passed; 0 failed` (lock exit 0). `cargo check -p victory` (app, with the host.rs chain): exit 0; the only descmarks warning is `adopted` never used, from DESC-MARKS-1 and not new. No check.py, no release exe (as briefed). Branch head 47968c5ec. Target dir deleted at hand-back.
