# LARP-MEM-1: Larp's memory model whole, one profile + offline self-check (Opus 5.5, 2026-12-07 22:4x, no game, no build)

User 22:41 'so dont do the fucking heap twins then' / 'do the memory how they do it'; 22:46 'no just do their memory model how they do it'.
Config only: no code change was needed, so no branch, no worktree, no train entry (the brief allowed a config-only answer first).
Sources: Larp source (ref\larp-scout-20261207: heapfeed, wcheap, readbacks, shadow.rs merge_piece), our ports' notes (HEAPFEED-PORT-1,
WCHEAP-PORT-1, PIECES-SHARE-1, LARP-THREADS-1, LEAD-OUTSIDE-1), integration code at f003819b8 (build-integration, file:line below).
graphify-code: not used (snapshot predates heapfeed / pieces / shared sites, as HEAPFEED-PORT-1 and PIECES-SHARE-1 found); code read
in the worktree. Kit: rule ids from docs\contracts only (no new kit question: same buffers as the ports' notes). Exa: not needed.

## Scope table
| id | status | evidence / what is left |
|---|---|---|
| S1 | done | `rel045-dev2-check\cause-b1-rev\play-coolfox\profile-larpmem1.txt` (canon.py, canonical v2 + prep4 fixes + 18 differences; `canon.py check` = OK; 102 lines, 102 CRLF). Table sec. 1. ONE DEVIATION from the brief's words: VICTORY_HEAP_TWIN stays 1 (sec. 2a): in our code heapfeed's card buffer IS the twin; HEAP_TWIN=0 refuses heapfeed and puts the heap on our generic copies |
| S2 | done (offline, CODE) | sec. 2: every mechanism reaches its site; one shared detour on the two contested sites; no conflict needing code. "No stretch by design" is NOT established (U_Lim, sec. 2c) |
| S3 | done | `Play-larpmem1.cmd` (+ `Play-larpmem1-base.cmd`), exe victory-integration-a83943191.exe (regenerated 22:5x after the train: f003819b8 + max/rt-counters only, VICTORY_RT_COUNT default off; code read at f003819b8 is unchanged for these mechanisms), copied to victory-play.exe by the base launcher at launch (base line 296). Answer lines sec. 3. Not launched (MAX launches) |

## 1. The profile (S1): switch -> value -> Larp site -> our site -> why
Base = canonical v2 + prep4's four fixes (AMBIENT_HOST_RAYS=yield, FRONT_SUM=1, WATER_TURQ=local, WAVE_WIDE_ONLY incl. 71883e40620a567a); RT on, Series X via the launcher (default `x`).
| switch | value | Larp site it mirrors | our site | why |
|---|---|---|---|---|
| VICTORY_LARP_PIECES | liveplus | larp-gpu pieces.rs (piece numbers +0x38, bytes held on the card, never refreshed) | larp_census.rs:59, larp_pieces.rs; hooks pieces_hook via shared_sites.rs | Larp's pieces; L+ = numbers backed by window A's pages (a CPU read through a number reads true bytes) |
| VICTORY_LARP_PIECES_RESEND | tracked | send.rs (lean send: nothing goes up unless written) | larp_pieces.rs:939 | = larp-send (LARP-SEND-1); the closest to Larp's 'never refreshed' that keeps a demoted piece correct |
| VICTORY_LARP_PIECES_ASKS | cached | send.rs / pieces.rs lookups without the book's lock | larp_pieces.rs:959 | larp-send S2 |
| VICTORY_HEAPFEED | 1 | heapfeed.rs (one card buffer over the heap's title buffer, fed only from the 17 heap hooks' announcements) | heapfeed.rs:78; hooks heap_hooks.rs:1514 | Larp's heap model; the twin's sync / fill / patch are cut out of the fed range (heapfeed.rs:463-490) |
| VICTORY_HEAPFEED_FROM | larp | heapfeed.rs fed range = title buffer 0x4fc60000+0xae00000 (174 MB) | heapfeed.rs:85/716 | parts a+b (11 MB descriptors) stay old path, as in Larp; `all` would feed descriptors no hook announces |
| VICTORY_HEAP_HOOKS | 0 | (Larp has no separate book) | heap_events.rs:80 | heapfeed places the 17 hooks itself; the book's ms stay out; `take` is forbidden in canonical |
| VICTORY_HEAP_TWIN | 1 (unchanged) | heapfeed's card buffer | heap_twin.rs:103; heapfeed.rs:756 | see 2a: the container heapfeed feeds; its own copy machinery is off over the 174 MB |
| VICTORY_WCHEAP | 1 | wcheap.rs:215 `registering` (taken buffers GPU-owned from creation) | wcheap.rs:81; shadow.rs:7290 (`wcheap_declare` before the class rules) | shader writes to taken buffers stay on the card: no snapshot / fetch / compare / copy-back |
| VICTORY_COPYBACK_DECLARED | 1 | copyback/readbacks.rs (declared ranges of readback objects only) | declback.rs:54; shadow.rs:7258 (first, before every rule) | replaces our generic copy-back: only readback objects land, plus bytes another host copy holds |
| VICTORY_STRETCH_BACK | 1 (unchanged) | readbacks.rs `locked` / `closing` (wait for a landing on a read lock) | readers.rs:82; readers_hook (outer layer of the shared detour) | IS Larp's readback table (STRETCH-BACK-1 port); declback builds on it |
| VICTORY_FINALS | 1 | finals.rs (StreamedChunks: final ranges, no refresh) | finals.rs:67; finals_hook.rs (6 sites) | refreshes of bytes already taken in a final range's generation skipped (no write-watch asking, no copy) |
| VICTORY_FINALS_FILLS | unset (0) | - | finals.rs:76 | vertex-fill ranges counted, still refreshed: not checked against Larp in the time (open, sec. 4) |
| VICTORY_TITLE_CORES | fast | threads.rs `LARP_CORES=fast` | cores.rs:452 | Larp's placement |
| VICTORY_SUBRENDER | 8 | threads.rs, 8 recording threads | subrender_hook.rs:631 | Larp's 8 recording threads (title patch, async compute off). NEVER RUN: first to drop if the launch fails |
| VICTORY_CACHE_CORES / TITLE_AFFINITY | 1 / ignore (unchanged) | threads.rs | cores.rs | already Larp-like |
| VICTORY_PIECES | 0 | (LEAD-OUTSIDE-2, our count/skip variant) | pieces.rs:71 | superseded by LARP_PIECES; would be a second consumer of gbuf_create_resource outside the shared detour |
| VICTORY_SENT_OVER_BACK | 0 | - | sentover.rs:68 | ours, unreviewed, stretch suspect 21:26 |
| VICTORY_UNIFIED_BACK / UNIFIED_ALIAS / WC_PIECES | 1 / (1) / (2) unchanged | - | perf.rs:1110/1190/1177 | under COPYBACK_DECLARED=1 they decide ONLY the 'another host copy holds it' bytes (shadow.rs:7320, `split.shared` -> by_rule); 0 there would leave those bytes stale in the other copy |
| VICTORY_UNIFIED_KEEP_STORES | 0 unchanged | (Larp merges changed bytes, shadow.rs:646 merge_piece) | perf.rs | =1 is FORBIDDEN in canonical (broken picture, judged) |
| VICTORY_STALE_SCAN / _PAUSE | 1 / critical unchanged | - | stale_scan.rs:68 | uploaded TEXTURES' late writes; no buffer these mechanisms take; a validated fix |
| VICTORY_READBACK_POOL | 1 unchanged | readbacks.rs (per-object read-back buffers) | rbpool.rs:78 | reuse of read-back buffers = the route the declared landing uses; not a second owner |
| VICTORY_SHADOW_BACK | 2 unchanged | - | shadow_back.rs:52 | see hazard H5: under declared=1 its forced landing is reached only for shared bytes |
| VICTORY_TWIN_* , SYNC_FINE, SYNC_IN_PLACE, HEAP_SYNC_FIRST | unchanged | - | heap_twin.rs, descriptor.rs:852 | now act only on parts a+b (11 MB descriptors); SYNC_IN_PLACE is descriptor records, not the twin 'in place' that heapfeed refuses |
| VICTORY_LOG | + heapfeed, finals, readers, larp_census, larp_pieces, wcheap, declback = info | - | - | the once-per-change lines (e.g. heapfeed.rs:799 'fed', finals.rs:113) are under their module targets; the per-frame lines are under victory_gpu::host (host.rs:19483-19532), already on |

## 2. Self-check (S2), CODE at f003819b8
a) HEAP_TWIN. heapfeed.rs:755-756: `if want & TWIN != 0 && target.is_none() { refuse("no heap twin in card memory to feed (VICTORY_HEAP_TWIN, or the twin is in place)") }`. So HEAP_TWIN=0 + HEAPFEED=1 = heapfeed refused, old path. And HEAP_TWIN=0 does not remove copy machinery: it puts the heap on our generic shadow copies (SHADOW-FLICKER-1, run 165713: 190 runs / 24.8 MB a frame of whole sends over card copies, ~50x the twin's; user 17:0x 'EVEN THE SHADOWS FLICKER'). Larp's model = ONE card buffer over the heap fed only by announcements = our twin + HEAPFEED=1. With it, over the 174 MB: `heap_twin::synced` skips every chunk (no kernel asking, no whole-4-KiB copy_up = the heap_twin.rs ~3904 revert), fills and the owed patch are cut (heapfeed::clip), frame heap 4 is never written (HEAPFEED-PORT-1 tests). This is 'no heap twins' in what it does; the name stays.
b) Sites. Two contested title sites only (PIECES-SHARE-1, test `no_other_site_is_named_by_two_installers` covers heap_hooks incl. heapfeed's 17, finals' 6, wcheap's 6, larp_title's loads): gbuf_create_resource +0x6dc20 = ONE detour, readers outer (STRETCH_BACK + WCHEAP + COPYBACK_DECLARED all ride the readers layer, readers_hook.rs:325 prints all three modes), pieces inner; tex_lock +0x5121690 = readers. heapfeed was NOT what held the creation site in 215143 (MEASURED there: readers held it; heapfeed 17 of 17 + heap hooks placed). wcheap: 3 sites through readers + 6 own (wcheap_hook.rs:181). VICTORY_PIECES=0 so no outside consumer of the creation site. subrender_hook finds its sites by search, not in the scan (U_Lim: never run).
c) Owners per buffer class:
 - heap title buffer (174 MB): twin fed by announcements only (one owner). Parts a+b: twin's old sync (descriptors; shaders do not write them: GUESS).
 - taken WC buffers: card (wcheap=1, not declared). A title write lock on one sends written pages up (shadow.rs: `ub_left`, 'as with unified_back'): whole pages over card bytes if the GPU wrote the same pages (H3).
 - readback objects: declared ranges land whole (declback inside) + readers' lock waits (one owner: the title reads after landing).
 - other declared shader writes: left on the card (declared=1), EXCEPT bytes another host copy holds, which still land by the class rules so that copy is refreshed (our rule, stricter than Larp; Larp has no second copy).
 - streamed buffer objects: pieces (+0x38 numbers) on the card; the old +0x18 window copies are still refreshed by the write watch where finals does not skip them. THIS is the two-owner case the stretch theory needs; nothing in this profile removes it. Pieces bytes live in pager windows, not in the graphics heap (GUESS: heapfeed's range is the heap's title buffer only), so the heap twin is probably NOT the second owner of piece bytes. 'No stretch by design' = NOT established, U_Lim (STRETCH-PIECES-1 owns the cause).
d) No code conflict found that needs a fix: no branch.

## 3. Lines MAX reads (S3)
Startup (stdout, all must be present; any 'NOT placed' = stop):
1. `readers 3 of 3 placed (VICTORY_STRETCH_BACK=Route, VICTORY_WCHEAP=..., VICTORY_COPYBACK_DECLARED=...)`
2. `shared  gbuf_create_resource at title+0x6dc20: one detour, 2 consumer(s) in call order (outermost first): readers, pieces`
3. `shared  tex_lock at title+0x5121690: one detour, 1 consumer(s) ...: readers`
4. `pieces  2 of 2 placed (VICTORY_LARP_PIECES=liveplus ...)` + `larp pieces title side  placed`
5. `wcheap  6 of 6 placed (VICTORY_WCHEAP=...; ... creation / lock / release by the readers detours)`
6. `heapfeed    hooks for the feed: 17 of 17 heap hooks placed (VICTORY_HEAPFEED=1; ...)`
7. `finals  6 of 6 placed (VICTORY_FINALS=...)`
8. subrender (8 threads) and cores (`fast`) lines; WARN `VICTORY_HEAPFEED=1: not in force: <why>` = refused (should never print after the first flip).
Per second (victory_gpu::host):
- heapfeed: `hooks placed 17 of 17`; `the twin sync left c chunks of 2 MiB to the feed` (engaged: c > 0, ~87 per twin sync; 0 = NOT engaged); `OVER BYTES SHADERS WERE DECLARED TO WRITE` ~0; `dropped (asked for, not in force)` 0; `into the twin x ms`.
- wcheap: `hooks 9 of 9 placed; CREATIONS c = ... + unaccounted 0`; `taken X MB` (> 0 = engaged); `VIOLATIONS ... read locks on taken buffers 0, title bytes changed with no event 0`; `positive control fired f of p` (f = p > 0).
- declared copy-back: `readers hooks 3 placed; readback objects held N; declarations ... LEFT D, unaccounted 0` (D > 0 = engaged).
- finals: skips per frame (> 0 = engaged), `FINALS VIOLATION` WARN must not print.
- larp pieces: `pieces made N/frame, unaccounted 0`, `L+ views ... FAILED 0` (run 215440: 175/frame).
- readers: `STALE 0`.
- cost: prep_split / frame line `preparing` ms (ref 22-23 with pieces alone, 27-28.5 without; Larp 2.7-4.9), `copies`, `ask`, heap twin line askings ms and heap_sync (was 7.36), copy_back (was 3.17); frame ms at draws at the 24/7 / start spot.
- stretch observer: user eye + the 30-frame sheet at the start scene (characters; the player during a fall), plus the A-B-A blink map on the flower beds left of the truck (MAX 22:4x: prep4 blinks there; this run discriminates the twin revert: with the fed range the copy_up is gone there).
PROFILER: NO CAPTURE on the first launch. Worth a second launch only if the picture holds and preparing is still above ~12 ms (then the prep_split stages do not say where the rest goes).

## 4. Hazards and open items
- H1 device-hung (NV shader heap): the base launcher copies the integration exe to victory-play.exe (Play-larpmem1-base.cmd, copy line); the 2048 MB shader-heap setting is the driver profile for that exe name: NOT verified here (U_Lim; MAX's preflight).
- H2 first launch of FOUR never-run-live mechanisms together (heapfeed=1, wcheap=1, copyback_declared=1, finals=1) plus SUBRENDER=8 (title patch, async compute off) and TITLE_CORES=fast. A failure does not name its mechanism; all except SUBRENDER/TITLE_CORES/LARP_PIECES are live switches (heapfeed, wcheap, copyback_declared to check/0 live; finals launch-only). User decision 22:41/22:46 asks for the model whole. I_Lim.
- H3 wcheap/declared 'left' copies: a title page write over a copy with card-left bytes sends written pages whole (KEEP_STORES=0; =1 forbidden, broken picture) = one-frame revert class (SHADOW-FLICKER-1). Larp merges changed bytes only (shadow.rs:646). I_Lim: a merge-on-send like Larp's is the fix if the sheet blinks.
- H4 heapfeed=1 completeness: a CPU write no hook announces stays stale in the twin (CP-A25 kept only if announcements are complete). Only `check`/`1check` observe it (174 MB model); `1` does not. 215143 ran check but its violation line was not reported. U_Lim.
- H5 COPYBACK_DECLARED=1 returns before the class rules (shadow.rs:7258), so SHADOW_BACK=2's forced landing of shadow-chain writes is reached only for shared bytes. If the title reads shadow-chain results on the CPU outside readback objects, they go stale (Larp's title rule says it does not). The twin-off shadow flicker (165713) was the generic-copy path, which this profile does not use (twin kept as heapfeed's buffer). U_Lim.
- H6 stretch: not removed by design (sec. 2c), U_Lim; STRETCH-PIECES-1.
- H7 prep4's flower-bed blink carries in (same base, 71883e40 wide).
- Open: FINALS_FILLS vs Larp's fills (not compared, U_Lim); subrender sites not in the shared-site scan (U_Lim).

## 5. Contract (docs\contracts, kit 10.0.26100.9661, by id)
- LD-A1 (one copy; GPU stores are what the CPU sees): BROKEN for taken buffers (wcheap=1), for declared writes outside readback objects (declared=1), for card-written bytes in the fed heap (heapfeed=1, inherited from the twin) and for pieces (LARP-PIECES-1 exceptions). Each rests on Larp's TITLE rule (the CPU does not read them), not a console rule.
- MEM-A26 (CPU reads of WC memory return the GPU's bytes): kept only under that title rule; observed for taken buffers through read locks (wcheap VIOLATIONS), not for plain pointer reads (U_Lim).
- CP-A25 (writes before submit are seen): kept iff every CPU write in the fed range is announced (H4); pieces resend=tracked keeps it for demoted pieces via the write watch.
- MEM-A16 (aliases): L+ numbers share window A's pages: kept.
- Threads (TITLE_CORES, SUBRENDER): SILENT on affinity; SUBRENDER changes the title's own thread count and turns async compute off = title-visible behaviour in a SILENT area: the user's 22:41/22:46 words are the sign-off asked for ('how they do it'); MAX confirms.
Stricter than Larp: bytes another host copy holds still land (both copy-back switches).
