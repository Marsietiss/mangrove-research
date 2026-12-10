# SUBMIT-ZONES-1: where the 19.5 ms a frame of "submit: the submission lock" self time goes

Branch `max/submit-zones` (from `integration` c8e6f3821), worktree `W\build-submit-zones`. Tracy feature only; no switch, no log line, no behaviour change in a normal build. Sources: code graph not needed beyond reading `submit_inner` itself (host.rs, lines below are of this branch); kit and Exa not needed (host-only instrumentation, no title-visible behaviour). Label per claim: MEASURED / CODE / GUESS.

## 1. The finding that changes the question (CODE + MEASURED)

The 19.5 ms of self time was not time in no zone inside `submit_inner`. It is an artefact of how a Tracy zone was handed on:

- CODE: `Zone::next` (crates/victory-core/src/prof.rs) BEGAN the new zone and then ENDED the old one. Tracy's zone end carries no id: the viewer matches it to the latest zone still open on the thread. So the "end" of the old stage closed the NEW zone at once, and the first zone ("submit: the submission lock") stayed open until `submit_inner` returned. Every `stage.next(..)` of every function that uses `crate::timeline::span` in a tracy build was affected (landing:, sending:, submit:, ...).
- MEASURED (same capture, `tracy-csvexport -e -f "submit:" logs/prof/basep-20261206-220743.tracy`): "submit: the submission lock" 9377 zones, mean 927.6 us, max 22 ms, 8698 ms in 446 frames = 19.50 ms a frame of self time; each of the 14 other stage zones ("submit: the sweep", "submit: the lists' steps", "submit: sending", ...) has the SAME count (about 9200-9300) and a mean of 51-82 ns (the lists' steps 282 ns): zero-length zones, exactly what the begin-before-end order gives. So the 19.5 ms is the whole of `submit_inner` less the child zones (waits/heap-twin/write-watch zones that were already there), spread over all 15 stages. About 21 submissions a frame (9377 / 446).
- Fix: `next` now ends the old zone first, then begins the new one (prof.rs, `Zone::next`). With it the stage zones are real, siblings in source order, and the self time of "submit: the submission lock" is only the stretch from the lock to "steps given to the card".
- Side effect to know about: every other `Span::next` user (landing, sending, ...) now also shows real stage zones, and zones nested under them re-parent; numbers of an old capture and a new one of those threads are not comparable zone by zone.

## 2. Zones added (all in crates/victory-gpu/src/host.rs, inside `submit_inner`; line = line of the zone in this branch)

Two macros, both expand to just the expression without the `tracy` feature of the calling crate: `victory_core::prof_wait!` (existing; used for WAITS, named "submit wait: <what it waits for>") and `victory_core::prof_zone!` (new, prof.rs; same body, for WORK, named "submit: ..."). Every added zone is a sub-zone of the stage zone it sits in and ends before the next `stage.next`.

Stage zones that already existed (they now become real; unchanged names): the submission lock 12879, steps given to the card 12934, waiting for flights it reads from 12953, the sweep 13017, gathering what to ask about 13083, asking the write watch 13132, title bytes under flights' writes 13151, refreshes ahead of writes 13199, the lists' steps 13221, the last refreshes 13265, snapshots 13279, copies in the card's memory 13293, waiting for the heaps' records 13404, sending 13421, noting what is in the air 13485, copying back 13665.

| stage | zone added -> line | what it covers |
|---|---|---|
| the submission lock | wait: the submission lock, held by another submission -> 12880 | `self.submitted.lock()` (contention with the sender / another submitter) |
| | the strict router looks at the lists -> 12887 | `sr::two::Batch::inspect` |
| | wait: published submissions to be sent first -> 12891 | `wait_sent()` (not published only) |
| | the heaps' records begun early -> 12915 | `descriptor::begin_sync_heaps` under `VICTORY_HEAP_SYNC_FIRST` |
| | the spans to ask about, for the asking beside -> 12926; the asking beside started -> 12927 | `asked_spans`, `AskBeside::start` |
| steps given to the card | steps planned for the card -> 12942 | `card_steps` (late only) |
| waiting for flights it reads from | wait: the flights in the air settle (not late) 12955; looking whether the flights block the reads 12957; wait: ... land (relay) 12966; wait: ... settle 12970 | `settle`, `late_blocked`, `relay_wait` |
| (same stage, source order, no stage.next between them) | the heap twin's ordering before its sync 12985; the heap twin brought up to what the title wrote 12987; the heaps' records begun 13004 | `twin_order`, `heap_twin::sync` (call site only), `begin_sync_heaps` |
| the sweep | upcheck at rest 13026/13038; the sweep of what lists let go of 13028/13040; wait: ... a moment for the sweep 13036; refreshes listed 13059, counted 13060, what to do 13061; wait: flights that write under the refreshes land 13077 | `sweep`, `refreshes_for_submit`, `count_under_others`, `under_others_do`, `wait_for_other_writers` |
| gathering what to ask about | spans to ask about, for the steps on the card 13124; spans to ask about 13127 | `asked_spans` |
| asking the write watch | wait: the asking made beside, by another thread 13133; the write watch asked (4 call sites: left out 13137, steps on the card 13139, again after flights landed 13144, asked 13146) | `AskBeside::end`, `watch::ask_uncovered / ask_also / ask_once` |
| title bytes under flights' writes | upcheck of order and reads 13157; title bytes ... looked for 13164 (and 13187); wait: flights that write title bytes settle 13168 (13190); the card's plan for the writers' bytes checked 13179; write watch asked again (plan fell) 13182 | `stale_under_flights`, `settle_stale`, `settle`, `from_writers_checked`, `ask_once` |
| refreshes ahead of writes | refreshes made first (front) 13216; refreshes made ahead of the writes 13218 | `Batch::refresh_front / refresh_ahead` |
| the lists' steps | a list's steps run 13228; wait: front spread finishes 13232; strict router warmed 13234; strict router after a list's steps 13235; a list's prelude uploads 13238, planned 13240, recorded (shared 13245 / its own 13247 / plain 13253); what the fills read kept 13261; the steps ended 13264 | `run_deferred`, `front_join`, `prelude_*`, `record_shared_prelude`, `record_own_prelude`, `keep_fills`, `end_of_steps` |
| the last refreshes | the batch of refreshes flushed 13266; stale pieces compared 13268; the write-watch asking ended 13270 | `Batch::flush`, `compare_stale_pieces`, `ask_once_end` |
| snapshots | the snapshots taken 13286 | `shadow::take_snapshots` |
| copies in the card's memory | wait: flights ahead settle 13302; picked views declared 13309; the writes declared gathered 13313; copies taken (published) 13319 / sent ahead 13321; writers' bytes recorded 13330 / sent 13332; placed copies handed to their references 13343; texture read-backs listed 13367 (13497); written values listed 13370 (13500) | `settle`, `picked::declare`, `declared_writes`, `card_take`, `card_before`, `record_from_writers`, `send_from_writers`, `placed_copy` |
| waiting for the heaps' records | wait: the heaps' records, made by another thread, done 13407; pool views' aliasing mapped 13409; slots that waited for a texture made ready 13414 | `drop(heaps_synced)` (a condvar wait), `alias_extra::submitting`, `descriptor::make_waiting` |
| sending | fills put off sent 13446; the lists given to the queue (sent ahead) 13458 / (synchronous) 13543; the fence signalled 13476; the card told 13481; the sent submission noted 13484; wait: the card finishes the submission (fence event) 13574; wait: the fence value passes 13591 | `put_off::send`, `ExecuteCommandLists`, `Signal`, `awake::sent`, `card_sent`, `WaitForSingleObject`, `wait_fence` |
| copying back | the card's compare fetched and merged 13674; what shaders wrote handed back 13677; heap twin's writes landed 13681; the card's copies done with 13683; marked texture read-backs landed 13702; read-backs planned 13704; read-backs and written values given to the title 13705; the host's messages logged 13713 | `card_back`, `hand_back`, `heap_twin::landed_sync`, `card_done`, `land_marked`, `texback_plan`, `read_backs_but`, `log_messages` |

## 3. Steps NOT zoned, and why
- Small straight-line code between calls (epoch end, `Submission::begin`, the upscale loop, `working`, `submitting`, the `Vec` set-up, `fetch_add`s, `lap.*`): left to the stage's self time. CODE: all of them are atomics/small loops; if the first capture of this branch still shows more than 2 ms a frame of self time in one stage, that stage gets a second pass.
- `diagnostics`-only code (`#[cfg(feature = "diagnostics")]`): not zoned (not in the tracy exe).
- Inside the callees: `heap_twin::sync_now`, `watch::ask_once` -> `ask_ahead` / `ask_rest`, `shadow::wide_each_from_at` / `wide_with`, `descriptor` drop: only the call site is zoned (heap_twin internals are WRITE-WATCH-1's; the rest are out of the brief). Zones that other agents already put inside them ("write watch: GetWriteWatch", "write watch: point asking") nest under mine and will show where they sit.
- Mapping the outside stack samples to a stage: the sample line numbers (host.rs:13091, 13103, 13023 ...) are of the census exe's source and do not match integration's text (they point at unrelated lines), so the samples were mapped by CALLEE, not by line (U_Lim: no line-exact map until the next capture names the stages).

## 4. What the stack samples already suggest is inside the 19.5 ms (GUESS unless marked)
Census samples of the victory-submit thread (W\logs\prof\census-20261206-214916.stacks.txt, 1864 parsed samples; MEASURED as samples, the mapping to stages is CODE by callee):
- `wide_each_from_at` (18% together, mostly parked at shadow.rs about 4026 = a wait inside the fan-out): called through `Batch::fill` / `refresh_*` from the refreshes ahead of writes, the lists' steps and the last refreshes (`flush`) stages: the zones "the refreshes made ahead of the writes", "a list's steps run", "the batch of refreshes flushed" will split it.
- `heap_twin::sync` (11%, `sync_now` 9.7% + a contended mutex 1%): the zone "the heap twin brought up to what the title wrote" (waiting-for-flights stage).
- `watch::ask_once` (8%, `ask_ahead` 5.3% / `ask_rest` 2.2%): the four "the write watch asked" zones.
- descriptor drop waiting on a condvar (5%): "wait: the heaps' records, made by another thread, done" (sync path) (in the published path the drop is the sender's, not this thread's: GUESS which one the sample is).
- `record_own_prelude` (4%): "a list's prelude recorded (its own allocator)".
Together about 46% of the thread's samples; the remaining samples are spread over callees listed above and a long tail. Labelled: none of this is a limit; what the zones will show is I_Lim (our scheduling/locking) unless a capture proves otherwise.

## 5. Checks
`cargo check -p victory-gpu` and `cargo check -p victory-gpu --features tracy`, both through `tools\lock run --kind build --owner SUBMIT-ZONES-1`: both exit 0 (22:57 and 23:01; no new warning in host.rs or prof.rs; 63 warnings in each, the base's). Commit 35959f3ca, queued on the merge train. No test added: with the tracy feature the zones need a connected viewer; without it the macros are the bare expression (the existing test `off_by_default_means_empty` covers the hooks). No exe, no game, no check.py.

## 6. Next step (for MAX)
Merge train, then `python -I tools/prof.py build` + `prof.py tracy basep`: one capture. Expected: "submit: the submission lock" self time under 1 ms; the 15 stage zones add up to the submitting thread's time; the largest stage / sub-zone is the answer to "what is the largest single cost of the frame". Compare only with captures of the same branch (section 1, side effect).
