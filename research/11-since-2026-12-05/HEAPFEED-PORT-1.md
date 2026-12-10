# HEAPFEED-PORT-1: Larp's heapfeed ported (Opus 5.5, 2026-12-07, no game)

Branch `max/heapfeed` (worktree `W\build-heapfeed`, from integration a68d878b3). Switch **`VICTORY_HEAPFEED=0|check|1|1check`**
(LIVE, menu/port name `heapfeed`; launch value decides whether the hooks are placed: they are placed only when it is not `0`
at launch; `0` default = no hook placed, no byte touched, old path) + `VICTORY_HEAPFEED_FROM=larp|all` (launch, default `larp`).
Labels: MEASURED (run log named) / CODE (file:line) / KIT / TEST / GUESS. Limits: H_Lim / I_Lim / U_Lim.
Credit: Larp (gamingwithhomie/larp, GPL-3.0-or-later), `crates/larp-gpu/src/heapfeed.rs` + `apps/larp/src/heap_events.rs`
(a8d0dee; packaged v1.1.12 @ 0890fd3 same design). Credit in the file header, the commit and CHANGES.md.

## Scope table
| id | status | evidence / what is left |
|---|---|---|
| S1 | done (code + tests); run NOT DONE | `heapfeed.rs` (new): ONE card buffer over the heap's title buffer (the heap twin's GPU-upload heap, already one buffer: HEAP-ONE-1), filled once at the start, then fed ONLY from the 17 heap hooks' announcements + our own writes, written into the twin at the announcement under one lock; the twin's sync no longer asks the kernel or copies over the fed range; every other title-memory writer of the twin is cut out of it; frame heap 4 (`cards_own`) never written; a hook not placed = not fed (Larp's rule). Sec. 1-2. Tests sec. 6 |
| S2 | done (code + tests); run NOT DONE | `check` / `1check` = Larp's `LARP_HEAP_CHECK`: model of every fed byte, compared with title memory at each flip (VIOLATIONS) and at each submission over its lists' reads; in-game positive control (one model byte changed before each compare, must be found); must-fail test: a dropped announcement IS a violation. Why take flickered (sec. 3): CODE + MEASURED (TREE-VANISH-3 mechanism, take ~25x more whole-part sends). Why it hung (131932): NOT established, **U_Lim** (as HEAP-HOOKS-7 S1); the feed has none of take's hang-adjacent machinery (sec. 3.3) |
| S3 | done | `W\tools-ab\exp-arm-heapfeed1.json` (phases `heapfeed=check` 60 s, `heapfeed=1` 60 s, recorder on, exe/commit/sha TBD-by-MAX, identity: `VICTORY_HEAPFEED`, `_FROM`, `VICTORY_HEAP_HOOKS=0` + two activation patterns). Answer lines sec. 5 |

## 1. Design (Larp's, kept) and what differs (CODE)
Larp (heapfeed.rs 1-55): the heap's title buffer has one card buffer, the layer's only copy; filled once (`fill`); each announced
range is taken from title memory on the announcing thread under one lock (`written`), copied to the card before the next host
submission on the copy queue (`send`, `Host::copy_send`, `behind_copies`); nothing asked of the kernel, nothing compared, nothing
fetched back; frame heap 4's buffers (`cards_own`) are never a copy destination.

Ours (`crates/victory-gpu/src/heapfeed.rs`):
| | Larp | ours | why (cheapest valid route) |
|---|---|---|---|
| card buffer | DEFAULT-heap buffer, not CPU-mappable | the heap twin: one `GPU_UPLOAD` heap over the 185 MB, every title buffer a placed buffer at its own offset (HEAP-ONE-1 sec. 1: the 174 MB title buffer is one placement already) | already exists, CPU-mapped |
| moving bytes | title -> upload memory at the announcement; copy queue before the next submission; NO wait for earlier graphics work (Larp host.rs 7226-7400: the copy fence is waited for only by the next submission's queue) | title -> twin mapping at the announcement (`Feed::take`) | same bytes, earlier by at most the time to the next submission, same (absent) ordering against card work already sent; no staging, no copy queue, no fence |
| fed range | the title buffer `0x4fc60000+0xae00000` (174 MB) | `VICTORY_HEAPFEED_FROM=larp`: from the heap's third part (+11 MiB) to its end = the same 174 MB; `all`: whole heap | parts a+b (11 MB, descriptor heap start) keep the old path, as in Larp |
| twin's own sync | (none) | `heap_twin::synced` skips every placed chunk wholly in the fed range (`sync_twin`, `sync_joined`, `sync_bounded`); the chunk straddling +11 MiB is still asked, its copies cut (`heapfeed::clip` in `sync_run_with`); placement fills (`fill_uncovered`) and the owed patch (`patch_owed`) cut too | announcements are the ONLY source of the fed range |
| our own writes | `layer_wrote` | `heap_events::device_wrote` / `ours_wrote` / `kernel_wrote` forward to `heapfeed::written` (kinds "our device writes", "our writes landed", "kernel writes for the title") | same |
| start | at the shadow's first ask | at the first heap-twin sync after the value asks for it, under the twin's sync lock (`heap_twin::feed_tick`), once a flip has told the card's own ranges (the fill must not write them) | live switch |
| leave | n/a | nothing to do: the fed chunks' write-watch state was never reset meanwhile, so the next sync copies every page written since | live switch |
| hooks | 17, all or none, else `refused` | same 17 (`victory_hle::heap_hooks`, all-or-none group); `heapfeed::hooked(n)`; fewer than 17 = refused, WARN once, old path (TEST `heapfeed_is_refused_without_every_heap_hook`) | Larp's rule |
| flip | `flip_ranges` tail: `cards_own`, `regions`, `transient_pool`, `flipped` | `heap_hooks::feed_flip` (fixed arrays, no allocation in the hook): frame heap 4 buffers as the card's own, frame heaps 1-5 + gpupool named, the transient pool, then `heapfeed::flipped` | same table offsets (b99f876b) |

Not ported (same as HEAP-HOOKS-1, title-visible): Larp's material bind waiting for a setter in flight (`setters_done`) and the view
finish job's list edit (`without_unheld`). A bind racing a setter can send half-set bytes until the setter's own announcement
(the console shows the title the same race; GUESS harmless).

## 2. Check (S2), CODE
- `check`: the old path renders (twin untouched: TEST `heapfeed_check_reports_a_dropped_announcement_at_the_flip` asserts the twin
  stays 0). `1check`: feed + model (Larp's `LARP_HEAP_CHECK=1` on the feed).
- At each flip (`flipped` -> `check`): title memory vs the model over the fed range but the transient pool and the card's own
  (Larp heapfeed.rs 641-720). Every differing byte = a CPU write no announcement carried = **VIOLATION**, by named part
  (frame heap n buffer k / gpupool / elsewhere) with the first 8 bytes. Uncommitted bytes are counted as `unreadable`, never as equal.
- Positive control in the running game: before each compare one byte at a pseudo-random compared place is changed in the model;
  the compare must find it (`CONTROL planted p found f`; `CONTROL MISSED: the compare is not observing` otherwise). A byte that
  already differed stays a violation (not hidden by the control).
- At each submission (`Host::submit_inner`, beside `heap_events::reads_of`): title memory vs the model over the heap bytes the
  submission's lists read (HEAP-HOOKS-4's read taps). Those taps record only with `VICTORY_HEAP_HOOKS=check`; without it the line
  says `N without reads (NOT OBSERVED ...)`, never 0 differing.
- Observer of the flicker class beyond frame heap 4 (feed and check): shader writes declared on the twin (`shadow.rs`, beside
  `heap_twin::gpu_wrote`, reached in the FAST config) are kept for this + last frame; an announcement over them is counted
  `OVER BYTES SHADERS WERE DECLARED TO WRITE` (title bytes put over the card's). Counted, not refused (Larp refuses only its own
  ranges): if it is not ~0 in the check phase, that is the next lever (I_Lim: refuse them = a declared `cards_own`).

## 3. Why take made every tree flicker in sync (run 20261207-175956) and why the feed does not
3.1 Mechanism (CODE + MEASURED, TREE-VANISH-3 sec. 0, already proven for the old path): under `VICTORY_HEAP_TWIN=1` (All) shader
writes stay in the twin; the twin's sync copies WHOLE 4 KiB parts from title memory (`heap_twin::sync_run_with` -> `copy_runs` ->
`copy_up`); any byte of such a part a shader wrote (an instance count a cull stored into an indirect-argument record) is put back
to the title's stale value, and every draw fed from it draws nothing that frame (the "everything cull-fed vanishes" of TREE-VANISH-3).
With the write watch that happens only on parts the CPU actually wrote.
3.2 What take changed (CODE + MEASURED): take (HEAP-HOOKS-6, `watch::instead_of_asking`) answers the twin sync's asking with every
page a hook NAMED, and the sync still sends whole 4 KiB parts. MEASURED run 175956 heap-hooks line (16:01:50): twin sync
`pages taken from the hooks 7134.6 a frame` (whole parts sent, ~29 MB); the kernel's own askings in check run 131616 found
~377 written pages a frame (HEAP-HOOKS-7 S5). Announced ranges are wider than the bytes written (write-backs 7,224 ranges / 16.8 MB,
transient releases 11.7 MB, table fills 2.9 MB, draw blocks 1.4 MB a frame), and each is rounded out to whole parts: ~19x more
whole-part sends a frame than written pages, every frame, so the cull-fed counts are reverted every frame on every instanced
object (trees, grass, flower bed) = the in-sync blink (MAX blink map 2,581 A-B-A px-events a frame). take also never set aside
frame heap 4 (`cards_own` was not ported: HEAP-HOOKS-1 table has `cards: [4]`, unused).
GUESS (strong) until the check phase: which named parts held card bytes (the `OVER BYTES SHADERS ... ` count names it).
3.3 Why the feed cannot do that (TEST + CODE):
- byte-exact: only the announced bytes go up, never the rest of their 4 KiB parts (`written` copies `[from, to)` cut to the fed
  range; TEST `heapfeed_feed_writes_announced_bytes_into_the_twin`);
- never the card's own: frame heap 4 is cut from every announcement and from the start's fill (TEST
  `heapfeed_never_writes_the_cards_own_and_take_like_sends_do`: the same naming, sent as take sends it (a model of `copy_up` over
  the named page's parts), puts the title's bytes over the card's; the feed leaves them);
- nothing else writes the fed range from title memory (sync, fill, patch cut: TEST `heapfeed_clip_and_chunks_follow_the_state`).
What it still needs (U_Lim until MEASURED): that no announced range covers bytes a shader writes outside frame heap 4 (counted:
`OVER BYTES ...`), and that every CPU write is announced before a list reads it (check: violations, submission compare).
3.4 The hang of run 131932 (0x887A0006, RAM 97 %): not established (HEAP-HOOKS-7 S1, **U_Lim**: one hang, one clean take run, matches
the host-RT hang class of MEM-GROW-FIX-1). The feed shares none of take's machinery around it (no kernel asking with reset, no heal
sweep, no pending-page swap, no owed patch); it adds a 174 MB model only in `check` / `1check` (RAM: MAX should watch the memory
line in phase 1).

## 4. Contracts (docs/contracts; kit 10.0.26100.9661, kit graph query on caches/coherency)
| rule | `check` | `1` |
|---|---|---|
| LD-A1 (one copy; a GPU store changes the title's bytes in place) | unchanged (old path) | BROKEN as under `VICTORY_HEAP_TWIN=1` today (inherited, B1): card writes in the fed range never reach title memory. Larp's "nothing comes back" rests on the TITLE not reading card-written heap bytes on the CPU (title behaviour, not a console rule). Stricter than All: the twin's whole-part sends that today overwrite card bytes (TREE-VANISH-3) are gone in the fed range |
| MEM-A26 (CPU reads of WC memory return the bytes) | unchanged | BROKEN for card-written bytes, inherited from All: SILENT whether the title reads them; not observed by the check (it compares title memory with the model, not with the card) |
| CP-A25 (writes before the submit call are seen) | measured: flip violations + submission compare | KEPT only where every CPU write is announced before the reading submission: Larp's design, MEASURED by `check` (must be 0 violations); the write-back announcement IS the title's CP-A7 drain for cached non-coherent memory |
| CP-A25 freedom ("once every reader has read it, not before, the next bytes may replace ours") | n/a | the feed lands bytes at the announcement, possibly while an earlier submission still reads that range: the same as Larp's unordered copy queue and as the console's one copy; KEPT as long as the title keeps its own rule of not rewriting bytes in flight (it must on the console) |
| CP-A2 (read moment, SILENT) | unchanged | earlier than the sync (at the announcement), still before the reading submission |
| CP-A7 (the title drains before the GPU reads) | - | the write-back hook is the drain; WC/coherent writes have no drain: their announcements are the title's own structure statements (Larp's table), covered only empirically (check) |
| MEM-A16 (aliases) | unchanged | SILENT: a write through another mapping of the same pages is announced at the heap address only if the title's hooks name it; twin line `aliases 0` today |
Title-visible change of `1` beyond All: none in title memory (the hooks call the title's functions as they were; code bytes of 17
functions changed = HEAP-HOOKS-1's SILENT row). Our design rule stricter than the contract: none new.

## 5. Arm for MAX (S3): `W\tools-ab\exp-arm-heapfeed1.json`
One launch at the shop pose, FAST profile, recorder on, exe/commit/sha TBD-by-MAX (the train exe that holds max/heapfeed).
Launch `VICTORY_HEAPFEED=check` (hooks placed), `VICTORY_HEAP_HOOKS=0` (the feed phase's ms not loaded by the hooks' book),
VICTORY_LOG adds `victory_gpu::heapfeed=info`. Phase 1 `heapfeed=check` <= 60 s; phase 2 `heapfeed=1` <= 60 s.
Answer lines (target `victory_gpu::host`, every second: `heapfeed (VICTORY_HEAPFEED=... asked, ... in force; ...) per frame:`):
- **hooks placed N of 17** (must be 17; also the startup line `heapfeed    hooks for the feed: 17 of 17 heap hooks placed`);
- **heap MB queued**: `HEAP MB QUEUED (announced, taken from title memory) X MB in Y announcements = [by kind]`;
- **violations** (phase 1): `CHECK ... AT THE FLIP n flips checked ..., VIOLATIONS v bytes (... a frame)` (want 0; `by part [...]`,
  `first [...]` say where) and `CONTROL ... planted p found f` (want f = p > 0; `CONTROL MISSED` = no verdict);
  `AT SUBMISSIONS ... without reads (NOT OBSERVED ...)` = expected NOT OBSERVED in this arm (variant B: also launch
  `VICTORY_HEAP_HOOKS=check`, no perf verdict);
- **flicker observer**: `cut for the card's own a (b MB)` (frame heap 4 bytes take would have sent) and `OVER BYTES SHADERS WERE
  DECLARED TO WRITE ... n (m MB)` (want ~0);
- **phase 2**: `the twin sync left c chunks of 2 MiB to the feed (no kernel asking there)` (per frame = ~87 x the syncs a frame; 87 chunks = 174 MB; 0 = not engaged), the feed's own
  cost `into the twin x ms, the feed's lock held y ms`, the frame line's **preparing ms** (ref 28.7 ms at this spot, run 081201;
  take 19.3 ms run 121614 / 24.3 ms run 175956) and the heap twin line's askings ms;
- once per phase change (target `victory_gpu::heapfeed`): `VICTORY_HEAPFEED=1: the title's graphics heap 0x...+174 MB is fed ...`;
  a WARN `not in force: <why>` = refused (old path).
PICTURE CHECK (CLAUDE.md first rule): 30-frame sheet + blink map in phase 2 at the trees / grass / flower bed left of the truck
before any verdict (run 175956: 2,581 px-events a frame).
PROFILER: NO CAPTURE proposed (MAX decides): the answer is the frame/preparing lines plus the feed's own ms counters.
Expected (GUESS): preparing down by the twin sync's asking + copy over the fed range (HEAP-ONE-1 sec. 1: 7.40 ms asking + 4.08 ms
sync, most of it in the fed range) minus the feed's memcpy (~33 MB a frame announced in run 175956's kinds: GUESS 1-2 ms spread on
the title's threads). The descriptor step's own askings (5.15 ms over parts a+b+c) are NOT removed by this switch (they translate
descriptors, not twin bytes): the existing `VICTORY_HEAP_HOOKS=take` + `VICTORY_HEAP_HOOKS_TAKE=desc` (parked) is that population.

## 6. Tests / commits
MEASURED (tools\lock, owner HEAPFEED-PORT-1): `cargo test -p victory-gpu --lib heapfeed` 10 passed 0 failed, exit 0 (lock released
20:27:14); `cargo test -p victory-hle --lib heap_hooks` 4 passed 0 failed, exit 0 (released 20:29:08). Commit 1c361f510 on max/heapfeed
(one commit: the check and the feed share every site, a split would be a non-building middle commit); queued on the merge train. Logs `W\logs\heapfeed-port-1\test1.log` (victory-gpu `heapfeed`),
`test2.log` (victory-hle `heap_hooks`)). New tests (`crates/victory-gpu/src/heapfeed/tests.rs`): `heapfeed_outside_cuts_and_keeps_order`,
`heapfeed_range_is_larps_title_buffer_or_all`, `heapfeed_feed_writes_announced_bytes_into_the_twin`,
`heapfeed_never_writes_the_cards_own_and_take_like_sends_do` (S2 flicker), `heapfeed_check_reports_a_dropped_announcement_at_the_flip`
(S2 must-fail + control), `heapfeed_check_reports_a_read_of_bytes_not_gone_up`, `heapfeed_is_refused_without_every_heap_hook`,
`heapfeed_waits_for_the_first_flip`, `heapfeed_clip_and_chunks_follow_the_state` (0 = old path), `heapfeed_counts_announcements_over_declared_card_writes`.

## 7. Sources
Code graph (graphify-code: heap_twin / sync nodes absent from the snapshot, as HEAP-ONE-1 found; read in the worktree), notes graph
(graphify-notes: HEAP-ONE-1, HEAP-HOOKS-1/3/7, LARP-1, TREE-VANISH-3), kit graph (graphify-kit: caches/coherency whitepaper nodes;
the rules used are the contracts' own rows), contracts CP / LD / MEM. Exa: not used: the one D3D12 question (does Larp's copy queue
order behind earlier graphics work) was answered by Larp's own host.rs 7226-7400 (it does not), no driver behaviour is relied on
beyond what the twin already uses (CPU writes into a mapped GPU-upload heap, TWIN-UPLOAD-1). Larp read: heapfeed.rs 1-1681,
heap_events.rs 1-300 + 1420-1490, hooks.rs table (cards [4]), host.rs 7190-7420.
