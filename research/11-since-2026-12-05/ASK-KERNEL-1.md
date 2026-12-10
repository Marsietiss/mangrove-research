# ASK-KERNEL-1: every write-watch asker off the kernel, Larp's way (Opus 5.5, acct 2, 2026-12-08 00:59-; restarted 01:16 on the full scope; no game launched)

Branch `max/ask-kernel` from integration 12ea2cdd4 (worktree `W\build-ask-kernel`, target dir deleted at hand-back). Labels: MEASURED (log line, named), CODE (file:line on the branch), TEST, GUESS.
Sources: graphify-code (callers of `watch::writes*` / `kernel_written*`, thread names), graphify-notes (census, SKIP_VIEW_ASK, ASK_EARLY history). Kit: contracts by id (CP-A25, WT-A19; TX is SILENT on when a host re-reads a texture). Exa: not used (Larp source on disk). Donor: Larp, gamingwithhomie/larp, `W\ref\larp-scout-20261207` a8d0dee (`larp-allkinds-20261207` 1e2ebf4 has the same askers).
Run read: larpmem3 `R\bvh-runs\20261208-005802` (exe 12ea2cdd4).

## 00. Supervisor restart 01:39: the three owners' populations, shown off the asking (sec. 2b), and the pieces' ms
- Conflict between two assignments, raised and NOT decided by me: the 01:16 restart says "Owners: PIECES-SEND-LARP-1, PAGER-WIN-2, MIRROR-1. Do not edit their files in parallel; read their branches and notes. The task closes only when each population is shown off the asking." The 01:39 restart says "do these parts in your own worktree". I did not copy their code into this branch: that would be a second version of one optimization (CONDUCTOR, one owner per merge). Instead, sec. 2b shows each population off the asking from the owner's commit, with the CODE site, the test and the run-time proof line. Two are already in integration 9a2643280 (MIRROR-1 bc997bf39, PAGER-WIN-2 ef190f069 + a25ff987f). Pieces-send 5cbf9e087 waits on MAX's merge b14c574f4. **Ask (to the supervisor / MAX):** if you still want the code on max/ask-kernel itself, say so and I will cherry-pick the three owners' commits here. Still open until a run: the proof lines below read in a game (no game by agents).
- Pieces' expected ms: sec. 4 table, from larpmem3's own send split (MEASURED).

## 0. First lines: status, blockers
- Every population that larpmem3 asks is either already off the kernel (CODE + line) or has a default-off switch that takes it off Larp's way. Mine: heap twin, textures, early thread, known views. The owners': pieces (PIECES-SEND-LARP-1), pager windows (PAGER-WIN-2), descriptors (MIRROR-1). Table 2.
- **NOT OBSERVED (needs the user's sign-off before any default; not a blocker for the arm): `VICTORY_TEX_EVENTS=larp`** drops the verify turn, as Larp does. A title CPU store into a texture's memory that no event tells is then not seen (CP-A25 weakened; TX SILENT). Larp's design assumes the title changes texture memory only at its events (Larp texevents.rs 6-20). Our `count` measured 'would have been missed 0.00' (run 20261207-235955, control 300/0), but larpmem3 shows 'fell back 7.0' textures, i.e. writes with no event of ours were found. Those textures keep the old path under `larp`. Picture check required.
- U_Lim: the exact per-caller split of the ~300-730 other-thread calls a frame is from CODE (table 2). A run count needs `VICTORY_WATCH_CENSUS=1` (line in sec. 4).
- Why our submitting thread asks more than Larp (183-214 kernel calls, 10.1-14.7 ms a frame, MEASURED `kernel_asks` in 005802). The submission's own `ask_once` / refresh askings are Larp's code line for line (table 1). What Larp does not have on that thread:
  - refused askings over known views (Larp spares them always; ours only with `VICTORY_SKIP_VIEW_ASK=1`);
  - the heap twin's inline sync;
  - texture checks among the spreads the submitting thread runs (21-24 of ~80 jobs a frame, MEASURED 'spreads while preparing');
  - the larp pieces' send before preparing (charged to 'others' unless `VICTORY_PREP_SPLIT_WHOLE=1`).
  Each now has its switch. How many of the 200 calls each one makes: census run (U_Lim).

## 1. Already Larp's code (CODE: ours -> Larp a8d0dee `crates/larp-gpu/src/`)
| ours | Larp | difference |
|---|---|---|
| `ask_once` watch.rs (`ask_once_end`, `ask_ahead`, `ask_rest`) | watch.rs 274 / 317 / 80 / 195 | none in what is asked |
| `ask_ahead` join `AHEAD_GAP` 8 MiB, `AHEAD_MAX` 1 GiB | watch.rs 80, same constants | `lowprivate` split only with `VICTORY_LOW_PRIVATE_WATCH` (off in larpmem3) |
| `ask_run` by halves on refusal | watch.rs 351 | known views spared only with `VICTORY_SKIP_VIEW_ASK=1` (Larp always: 92-97, 207-212, 464) |
| `writes` -> `writes_with` -> `answer_ahead` (journal while the standing asking covers) | `writes` 434-460 | none |
| `asked_spans` host.rs (per copy, hull of its refreshes) | host.rs 9788-9861 | none in kind |
| shadow refreshes `writes(.., true)` shadow.rs 2758/2783/8778/10033 | shadow.rs 2627, 2686, 2901, 2989 | none: answered from the journal inside the asking, the kernel outside it, as Larp |

## 2. Every population, its asker, thread, and the route off the kernel
| population | asker (CODE) | thread | MEASURED larpmem3 | route (switch) | proof line it engaged |
|---|---|---|---|---|---|
| heap twin sync | heap_twin.rs `sync_run_with` -> `writes_now(_bounded)`; ahead loop | `victory-heap-twin` (TWIN_AHEAD), `victory-twin-beside`, submitting | `write-watch askings 10.0` a frame (heap twin line) | **`VICTORY_TWIN_IN_ASK=1` (this branch)**: Larp host.rs 9788-9836: the twin's used chunks go into the submission's one asking, the sync runs after it and is answered from the journal (watch.rs 434-460); TWIN_AHEAD rounds left out | `heap twin in the submission's asking (ASK-KERNEL-1, VICTORY_TWIN_IN_ASK=1 ...) TWIN ASKINGS a = answered from the submission's asking (no kernel call) b + asked the kernel: ... c, ... d + unaccounted 0`: b ~ a, c+d ~ 0, `TWIN_AHEAD rounds left out` > 0 |
| texture remainder | texture.rs `refresh_old` `writes(..)` (1622, 1655) | refresh workers + submitting (spreads) | texevents line: verify turn 30.4, young 5.1, fell back 7.0, event 2.0, first 0.2, looked again 0.8 a frame; est. 0.160-0.196 ms per quiet old-path refresh | **`VICTORY_TEX_EVENTS=larp` (this branch)**: Larp texevents.rs 1-30 / texture.rs 8-11: no verify turn, no young pass; an event or a first look reads the bytes with no asking. Bake, fell back, owed, partly mapped keep the old path | texevents line clause `LARP (VICTORY_TEX_EVENTS=larp ...): taken off that 1 would have passed young a, on a verify turn b; read with NO ASKING c of d event + first look (unaccounted 0.0, must be 0); writes no event tells: NOT OBSERVED`; `still on it by reason: ... young 0.0 ... verify turn 0.0` |
| early-asking thread | watch.rs `ask_early` (1799) `writes(.., false)` per hot 2 MiB piece | `victory-ask-early` | `VICTORY_ASK_EARLY=2` in the base launcher (switches line of 005802); census 12-06: 'point: other file' 209-270 calls a frame, EMPTY 196/270, REPEAT 175/270 | **profile `VICTORY_ASK_EARLY=0`** (Larp has no such thread; `hot()` = LARP_GUARD_HOT only). Code default is already 0 | census `point: other file` falls by the early thread's share; the `victory-ask-early` thread is never made (`note_hot` returns before spawning, watch.rs ~1783) |
| refused askings over known views | `ask_run` / `writes_with` | submitting + workers | not counted while the switch is off | **profile `VICTORY_SKIP_VIEW_ASK=1`** (Larp always) | `write-watch askings not made per frame, known views the kernel would refuse (VICTORY_SKIP_VIEW_ASK): N` |
| descriptor heaps | descriptor.rs `sync_heaps` -> `watch::Tracked::take` | `victory-heap-sync` | `descriptor records ... ms asking` 9.93-10.54 ms a frame, 943 MiB asked (MIRROR-1) | MIRROR-1 `VICTORY_DESC_MIRROR=larp` (max/mirror; sent back for Larp's bind side) | MIRROR-1 note: `rounds answered` > 0, `ms asking` ~0 |
| larp pieces resend | larp_pieces/card.rs 234, 249 `writes_guarded_now` | submitting, before preparing | `left out unread 3296.2, checked 52.33` | PIECES-SEND-LARP-1 `VICTORY_LARP_PIECES_RESEND=larp` (max/pieces-send 5cbf9e087: no piece asks the watch) | its note |
| pager windows / uploaded | shadow.rs window journal route; uploaded refused | workers | journal 76.1 refreshes 24.588 ms; uploaded refused window 83.6 | PAGER-WIN-2 `VICTORY_FINALS_PARTLY=larp`, `VICTORY_UPLOADED_REGISTER=1` (max/pager-win a25ff987f) | its note |
| two-sided card copies (uploaded refused 'two-sided' 484.2) | shadow refreshes, answered from the journal | workers | finals `refused: not final, outside window B 482.2 (1.958 MB, 1.843 ms)` = 3.8 us each, under one kernel call (>= 46 us) | **already off the kernel**: the submission's asking covers them, answered from the journal (Larp's same) | that finals row stays at ~2 ms for ~480 |
| RT memory directory | memory.rs 322, 602 | submitting | NOT REACHED: creation line `title memory by address: a shader reads or writes through raw addresses` (memory.rs:266) 0 times in 005802 | none needed in larpmem3 | that line absent |
| takesafe / take | heap_events.rs 1499, 1635, 2628 | heap-sync | `VICTORY_HEAP_HOOKS=0` in larpmem3: not reached (CODE) | none | none |
| LANE_PAR line ask, ASK_BESIDE, ASK_FAST reset | lanepar.rs, watch.rs 2171, askfast.rs | own threads | off in larpmem3 (switches line) | none | none |

## 2b. The owners' three populations: off the asking (CODE at the owner's commit + test + proof line)
| population | commit, state | CODE: where the asking stops | test (owner's log) | run-time proof line (profile value) |
|---|---|---|---|---|
| descriptor heaps (the descriptor step's `watch::Tracked::take` on `victory-heap-sync`, 9.93-10.54 ms a frame MEASURED larpmem3) | MIRROR-1 bc997bf39, **in integration 9a2643280** (merge 8f0a6768b) | descriptor.rs `sync_heaps`: with `descmirror::answers()` (= `VICTORY_DESC_MIRROR=larp` and all 3 descriptor writer hooks placed, descmirror.rs:102) `taken = round.take(start, polled_end, end)` (the title's announcements, byte-exact) in place of `written.take(..)` / `take_now(..)`, the only kernel asking there. With fewer than 3 hooks placed it asks as before and says REFUSED | `heap_events_mirror_feed_is_byte_exact_and_never_reaches_another_consumer`, `heap_events_mirror_admission_accounts_for_every_range`: 9 passed; MIRROR_MUSTFAIL=1 FAILED as required (MIRROR-1 note) | `VICTORY_DESC_MIRROR=larp`: `descriptor mirror (MIRROR-1, Larp's tablefill, VICTORY_DESC_MIRROR=Larp) per frame: the descriptor step answered from the announcements, no kernel asking; ... ANNOUNCED RANGES a = taken by a round b + ... unaccounted 0 (must be 0); rounds answered r` with r > 0; the `descriptor records ... ms asking` figure ~0. Not engaged if the line says `REFUSED: n of 3 descriptor writers placed` |
| larp pieces' tracked resend (`Watched::arm` / `unchanged` -> `writes_guarded_now`, larp_pieces/card.rs 234/249; 3,296 + 52 a frame) | PIECES-SEND-LARP-1 5cbf9e087; MAX's merge onto 9a2643280 = b14c574f4 (untested, not queued: MAX 01:4x) | card.rs (5cbf9e087) 1029: `signal = if resend_tracked() { Watched } else { Unwatched }`: `Watched` (the only caller of `writes_guarded_now` for pieces) exists only under `tracked`. Under `larp`, `send` takes `asked = Some(Vec::new())` (card.rs:831, the lists are not asked what they read), the resend loop in `Core::take_with` is not entered, and pieces go up only at make / fill (events.rs `go_up`, Larp pieces.rs 668/793/883). Counter `C_WATCH_ASKS` (core.rs:338) counts every `Watched` question | `larp` tests 77 passed (`W\logs\pieces-send-test2.log`); PIECES_SEND_MUSTFAIL=1 FAILED at tests.rs:1684 as required | `VICTORY_LARP_PIECES_RESEND=larp`: larp pieces line clause `send by event (PIECES-SEND-LARP-1 ...) ... demoted waiting at sends N = re-sent 0.00 + ... + unaccounted 0; write-watch questions of the send 0.00`; the old `write watch (tracked): left out unread` reads 0.0 (it was 3296.2 in 005802). Positive control: the same counter under `tracked` > 0 |
| pager windows / uploaded copies no tracked buffer covers (window journal route 76.1 refreshes 24.588 ms; uploaded refused 560.8) | PAGER-WIN-2 ef190f069 + a25ff987f, **in integration 9a2643280** (merges 1f0988585, 9a2643280) | MEASURED+CODE (PAGER-WIN-2 sec. 1): the 24.6 ms was NOT kernel asking. It was the 1-in-16 check reading the window copy through the BAR (`window_holds`, 0.825 MB a frame uncached). Under `VICTORY_FINALS_PARTLY=larp` (Larp finals.rs 291-462, shadow.rs 2806-2975) the check sums title bytes only. Window refreshes are answered from the journal under the submission's asking, Larp's own route. Under `VICTORY_UPLOADED_REGISTER=1` (Larp `register_object` shadow.rs 3546-3632) views over class objects read the object's copy, not a window, so no window refresh is made for them | 25 passed (`W\logs\pager-win2-test2.log`); `PAGER_WIN2_MUSTFAIL=1`: 2 FAILED as required (`pager-win2-mustfail2.log`) | pager windows line `engaged: X of Y window refreshes a frame on Larp's route` with X > 0 and `[window] candidates Y = ... + unaccounted 0`; finals `[window]` ms back to larpmem1's order (~0.3-3 ms); uploaded clause `REGISTERED (PAGER-WIN-2 ...): IN CLASS a = registered r + ... + unaccounted 0`, r > 0, `WINDOWS ASKED w = inside a registered object 0 ...` |
The two-sided card copies (uploaded refused 'two-sided' 484.2) are mine and already off the kernel (sec. 2: answered from the journal, 482.2 refreshes in 1.843 ms).

## 3. The code (this branch)
| switch | kind, values, default | what | commit |
|---|---|---|---|
| `VICTORY_PREP_SPLIT_WHOLE` | launch, 0/1, 0 | prepsplit charges the submitting thread's work outside preparing (the pieces send) to 'submitting' | 3a51eaa28 |
| `VICTORY_TWIN_IN_ASK` | launch, 0/1, 0 | heap twin under the submission's one asking | 26ad47bf7 |
| `VICTORY_TEX_EVENTS=larp` | live, new value of 0/count/1 | texture events only, no verify turn, no asking | f93c136ab |
Off = byte-identical old path (TWIN_IN_ASK: `Deferred` unarmed, `route()` = Kernel, `may_cover()` true, `spans_for_ask()` empty; TEX_EVENTS 0/count/1 take no new branch: `unasked()` false unless mode 3).

Ported, with Larp source locations:
- twinask.rs `spans_for_ask` / `used_runs` + host.rs ranges extension <- Larp host.rs 9788-9836 (per-copy spans gathered into the one `ask_once`).
- heap_twin.rs `sync_run_with` standing answer via `watch::asked` <- Larp watch.rs 422-460 (`asked`, `writes` journal path).
- texevents.rs `LARP` gate (no verify / young), texture.rs `read_unasked` <- Larp texevents.rs 1-30 (events only), texture.rs 8-11 ("nothing reads title memory at a use"), texevents.rs 16-20 (levels read at the event).
Interfaces in the way of a straight copy: Larp has no heap twin (its heap bytes go byte-exact through heapfeed); the port puts our twin's spans where Larp puts host copies. Larp's texture registry (texevents.rs, 4,910 lines: entries by address, uploads queued at 0x230, slot holds) replaces host copies by events. Ours keeps `Staging` and the ONE-OWNER-TEX-1 gate, so the port is the gate's rule, not the registry.

Correctness (CP-A25, WT-A19):
- A twin sync answered from the standing asking does not move COVER: a write after the asking stays for the next one (TEST `..._loses_nothing`).
- TEX `larp`: NOT OBSERVED for writes no event tells (sec. 0).

## 4. For MAX
Profile lines for larpmem3:
```
VICTORY_TWIN_IN_ASK=1
VICTORY_TEX_EVENTS=larp
VICTORY_ASK_EARLY=0
VICTORY_SKIP_VIEW_ASK=1
VICTORY_PREP_SPLIT_WHOLE=1
VICTORY_WATCH_CENSUS=1
```
Plus the owners': `VICTORY_LARP_PIECES_RESEND=larp`, `VICTORY_DESC_MIRROR=larp`, `VICTORY_FINALS_PARTLY=larp`, `VICTORY_UPLOADED_REGISTER=1`.
CENSUS line (`victory_gpu::watch::census`): `write-watch census per frame (VICTORY_WATCH_CENSUS=1, WRITE-WATCH-1, N frames): calls X = by caller Y + unaccounted 0 (must be 0)`, then by caller: ask_ahead, ask_rest, point: heap_twin, point: shadow.rs, point: texture.rs, point: memory.rs, point: other file, UNLABELLED. With all switches on, heap_twin, texture.rs and 'other file' (early thread, pieces) should be near 0; ask_ahead / ask_rest / shadow.rs remain (Larp's own). `kernel_asks a/b/c` in the prep split: c (others) drops.

Expected per population (per frame):
| population | expected | label |
|---|---|---|
| heap twin | 10 kernel askings -> ~0; the spans join the submission's asking (+ its walk) | count MEASURED; ms GUESS 0.3-1 net |
| textures | 35.5 old-path passes (verify + young) left out: 5.7-7.0 ms summed on all threads; ~2 event reads with no asking | count MEASURED x the line's own per-refresh estimate; GUESS on wall |
| early thread | 209-270 calls a frame gone from 'others'; less contention for the journal lock and the kernel walk (the switch's own comment: submissions' askings 12-18 ms with it vs 9 without, old run cpu-2) | count MEASURED 12-06; ms GUESS 2-6 on the submitting thread |
| known views | 0-1 ms | GUESS |
| descriptors | -9.9..10.5 ms on victory-heap-sync | MEASURED (MIRROR-1) |
| pieces (RESEND=larp) | Submitting thread **-3.5 to -6.5 ms a frame** (GUESS), within a MEASURED bound. larpmem3's send is 9.61 ms a frame (005802, 9.3 sends), split into: orders 5.03-5.48 (the resend set walked in `take_with`), copy up 1.42-2.63 and record 0.34-0.59 (the lean send, where the 3,296 + 52 `Watched` questions run), asked ranges 0.24-0.30, premise check 1.85-3.87 (kept). RESEND=larp removes the resend walk, the watch questions and the asked ranges. Removable at most: orders + asked ranges + the questions' share of copy up and record = ~5.3-9.0 ms. GUESS 3.5-6.5 net, because orders also takes makings' ups and the event staging adds ~0.1-0.3 ms on the making threads. The 3,348 `writes_guarded_now` calls: their kernel share is not split (U_Lim; the census line `point: other file` gives it) | MEASURED send split; GUESS net |
| pager windows | 24.6 -> 2-4 ms | GUESS (PAGER-WIN-2) |
| two-sided | already ~1.8 ms for ~480, no kernel calls | MEASURED |
Picture: 30-frame sheet + blink map required (TEX `larp` and TWIN_IN_ASK change which bytes the card gets when).

## 5. Tests (tools\lock, --test-threads=1)
Final (head f93c136ab): `cargo test -p victory-gpu --lib -- --test-threads=1 texevents ask_kernel twinask prepsplit` **33 passed, 0 failed, 2 ignored** (`W\logs\ask-kernel-test5.log`). Must-fail `ASK_KERNEL_MUSTFAIL=1 ... ask_kernel`: **4 FAILED as required** (prepsplit whole, twinask route, twinask sync, tex larp), 8 ok, exit 101 (`W\logs\ask-kernel-mustfail5.log`). Heap twin group at 26ad47bf7: 119 passed, 2 known failures (`W\logs\ask-kernel-test3.log`). Commits: 3a51eaa28 (merged), 26ad47bf7, f93c136ab. Queued f93c136ab; merge-tree with integration 9a2643280 is clean.
- `twinask` 7 tests, `prepsplit` 9, `texevents` (+3 new: `ask_kernel_tex_larp_asks_nothing_and_reads_only_at_events`, `..._line_accounts_for_every_refresh`, `ask_kernel_tex_one_still_verifies`).
- Must-fail (`ASK_KERNEL_MUSTFAIL=1`): the old path in place of the new one; `prepsplit` whole, twinask route and sync, tex larp fail as required.
- Known failures, not mine: `heap_twin_admission_obeys_effective_late_submission` fails on the base; `a_landing_accounts_for_every_declared_byte` depends on test order (WORKBOARD HEAP-HOOKS-7).
