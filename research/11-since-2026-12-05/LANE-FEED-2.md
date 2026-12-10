# LANE-FEED-2: the submitting thread's 41.5 ms by zone, and two cuts (Opus 5.5, 2026-12-07 ~03:50-04:20; no game launched)

Branch `max/lane-feed2` in `W\build-lane-feed2`, from integration 5f92f38e9, commit a1dee3342. Labels: MEASURED (capture / run log / test log) / CODE (this worktree, file:line) / EXA (web, untrusted) / GUESS. Limits: H_Lim / I_Lim / U_Lim. No millisecond claims for the changes: MAX measures.
All capture ms are of the TRACY exe (mean frame 44.4 ms vs 37-40 ms without it). "/f" = per frame over 341 frames.

## Answer in 6 lines
1. MEASURED (Tracy, thread 4): busy 41.49 ms/f in zones + 2.90 ms/f in no zone = the whole 44.40 ms frame. Inside the submissions (38.80 ms/f over 18 line entries): refreshes made first (front) 10.97, the lists' steps 8.34, waiting for flights it reads from 3.73 (holds the heap twin's sync), asking the write watch 3.65, the sweep 2.45, copies in the card's memory 2.41, title bytes under flights' writes 1.67, sending 1.66, steps given to the card 1.13. By step: COPY 13.9, ASK 9.3, LIST/SEND 6.9, front-spread wait+copy 6.0, other waits 1.8, line overhead 1.4, twin 1.1, landing helped 0.9.
2. Of the brief's three families, only ONE is mostly on the submitting thread. Write-watch askings: 318.6 GetWriteWatch/f, 4.16 ms/f (of 952 / 10.0 ms over all threads). List closes: 230.9/f, 1.53 ms/f. List RESETS are NOT on it (6.6/f, 0.12 ms): 7.6 ms/f are on helper thread 2, 3.8 ms/f on 8 recorder threads. FAULTS are NOT on it at all (5.6/f, 0.000 ms): 8.8 ms/f are on the title's threads 13-25.
3. Why 465 resets and 465 closes for ~241 title lists (CODE list.rs `recycle` / `detach` / `reset` / `close`): every title list's host list is reset TWICE and closed TWICE per frame. Landing: `recycle` resets it (thread 2, 32.5 us). Submission: `detach` hands the title's list a pooled list, already reset, and CLOSES it on the submitting thread (6.6 us, 224/f outside any submission zone) only so that the title's Reset finds it closed. The title's Reset then resets it again (recorder threads, 17 us). The title's Close closes the re-recorded list (recorder threads). The middle close and the second reset undo each other.
4. Why 952 askings (MEASURED + CODE): submitting thread 319 (the submission's own asking 252 = 12.6 per submission x 20; the twin's whole-heap askings 12 at 130 us; texture point askings 47), `victory-ask-early` 300 (2 MiB pieces, 6 us), the 8 wide helpers ~280 (point askings of copy refreshes), the heaps' records thread 23.5, the twin's ahead thread 9.1 (220 us). Census run 234319 (other exe and pose): of the submission's 253, 145 REPEAT bytes already asked since the last title submit (124 of them empty), 180 EMPTY.
5. BUILT (S2, launch, default off). `VICTORY_LIST_KEEP_OPEN=1` removes the middle close from the submitting thread and the second D3D12 reset from the recorder threads. `VICTORY_SHARE_RANGED=1` (with `VICTORY_WATCH_SHARE=1|check`): the existing share admitted 2.4 of 864 askings because ANY write of ours anywhere refused every share (39.5/f). Now a write of ours refuses only shares on its pages. Its line also splits the 818.6/f no-stamp refusals into "held by a title wait" vs "not preparing a submission".
6. NOT BUILT, with reasons. Faults: the writers whose faults we could avoid are ours, 0.000 ms/f on the lane (MEASURED); the rest are the title's own stores into guarded blocks, on title threads that wait 28.9 ms/f anyway. Resets on thread 2: off the lane. The largest single lane item, the front spread's 5.96 ms/f (wait for `victory-wide-*`), is covered by the existing unjudged `VICTORY_COPY_ENGINE=pipe` (LANE-FEED-1). The twin's 3.7 ms/f by `VICTORY_TWIN_BESIDE` (judged 03:50: engaged, no frame gain). 231 prelude allocator resets/f on the lane by the existing `VICTORY_PRELUDE_SHARED_ALLOC` (never judged alone, sec. 5).

## Scope table
| id | item | status | evidence |
|---|---|---|---|
| S1 | thread 4's 41.5 ms by zone (full table, unattributed named) and why each family's count is what it is, by step | done | sec. 1 (table from `tracy-csvexport -u -e`, thread 4; tree from `-u`), sec. 2 (per family, per thread, parents, CODE paths); unattributed 2.90 ms/f named in sec. 1c (U_Lim on its split) |
| S2 | switch-gated changes that cut the lane's work in those families, per-frame line, tests that fail without them, queued | done for list closes/resets (`VICTORY_LIST_KEEP_OPEN`) and write-watch askings (`VICTORY_SHARE_RANGED`); faults: none built (no lane work to cut, MEASURED 0.000 ms/f; recommended out of this lane's scope, the assigner decides) | sec. 3; tests sec. 4; branch queued on the train |

## 1. S1: the submitting thread (thread 4), Tracy capture reflect8-20261207-034822

### 1a. Self time by zone (ms per frame; zones are ours; "where" = the zone's source line in the capture = this worktree's base)
| ms/frame | calls/frame | us each | zone (self time) | where | step |
|---|---|---|---|---|---|
| 5.958 | 46.7 | 127.6 | work spread over threads | shadow.rs:3982 | WAIT+COPY (front spread; LANE-FEED-1: mostly the wait for victory-wide-*) |
| 4.164 | 318.6 | 13.1 | write watch: GetWriteWatch | watch.rs:782 | ASK |
| 3.256 | 240.8 | 13.5 | submit: a list's steps run (copies, fills, refreshes) | host.rs:13300 | COPY |
| 2.511 | 240.8 | 10.4 | submit: a list's prelude recorded | host.rs:13325 | LIST/SEND |
| 2.340 | 20.0 | 117.2 | submit: the refreshes made first (front) | host.rs:13288 | COPY |
| 1.643 | 95.5 | 17.2 | write watch: point asking (writes) | shadow.rs:9304 | ASK |
| 1.528 | 230.9 | 6.6 | closing a host list | host.rs:14176 | LIST/SEND |
| 1.406 | 18.0 | 78.3 | the line: submissions joined | behind.rs:864 | LINE (serve/join overhead) |
| 1.364 | 42.8 | 31.8 | submit: the lists given to the queue (ExecuteCommandLists, sent ahead) | host.rs:13530 | LIST/SEND |
| 1.345 | 20.0 | 67.4 | submit: the write watch asked | host.rs:13213 | ASK |
| 1.088 | 12.0 | 91.0 | write watch: asking now (writes_now) | heap_twin.rs:3805 | ASK |
| 1.021 | 204.8 | 5.0 | a step of ours | host.rs:15809 | COPY |
| 1.014 | 20.0 | 50.8 | submit: the heap twin brought up to what the title wrote | host.rs:13049 | TRACK (twin) |
| 0.870 | 10.3 | 84.3 | landing: spread over threads | land.rs:328 | LANDING (helped) |
| 0.856 | 19.1 | 44.7 | submit: what to do about refreshes under other copies' writes | host.rs:13127 | COPY |
| 0.849 | 19.2 | 44.2 | submit: the refreshes this submission makes, listed | host.rs:13125 | COPY |
| 0.846 | 20.0 | 42.4 | refreshes of copies | host.rs:17236 | COPY |
| 0.769 | 20.0 | 38.5 | submit wait: the heaps' records, made by another thread, done | host.rs:13479 | WAIT |
| 0.739 | 20.0 | 37.0 | submit: the copies in the card's memory sent ahead | host.rs:13393 | COPY |
| 0.670 | 112.9 | 5.9 | a copy's refresh | host.rs:16996 | COPY |
| 0.535 | 5.6 | 95.9 | steps on the card: chosen | card_steps.rs:1605 | COPY |
| 0.501 | 19.2 | 26.1 | submit: title bytes under flights' writes looked for | host.rs:13232 | COPY |
| 0.488 | 50.5 | 9.7 | a texture's refresh | texture.rs:1528 | COPY |
| 0.479 | 2.7 | 176.9 | submit: the card's plan for the writers' bytes checked (may wait for flights) | host.rs:13247 | WAIT |
| 0.471 | 0.1 | 3827.6 | waiting for landings: title memory read | host.rs:7683 | WAIT |
| 0.404 | 20.0 | 20.2 | submit: the spans to ask about | host.rs:13194 | ASK |
| 0.375 | 19.2 | 19.5 | submit: refreshes under other copies' writes counted | host.rs:13126 | COPY |
| 0.355 | 1.0 | 356.2 | the host's Present | host.rs:19396 | LIST/SEND |
| 0.323 | 77.8 | 4.1 | write watch: waiting to hold the range | watch.rs:2524 | ASK |
| 0.282 | 20.0 | 14.1 | submit: steps planned for the card | host.rs:12997 | COPY |
| 0.253 | 2.5 | 102.4 | submit: the writers' bytes sent | host.rs:13404 | COPY |
| 0.248 | 0.8 | 328.4 | submit: the sweep of what lists let go of | host.rs:13093 | LIST/SEND |
| 0.233 | 15.9 | 14.6 | copies in the card's memory: taken | host.rs:10784 | COPY |
| 0.215 | 20.0 | 10.8 | submit: sending | host.rs:13493 | LIST/SEND |
| 0.163 | 20.0 | 8.2 | submit: the lists' steps | host.rs:13293 | COPY |
| 0.154 | 20.0 | 7.7 | submit: the writes the lists declare gathered | host.rs:13385 | LIST/SEND |
| 0.132 | 20.0 | 6.6 | submit: the sweep | host.rs:13081 | LIST/SEND |
| 0.121 | 6.6 | 18.4 | resetting a host list | host.rs:14266 | LIST/SEND |
| 0.110 | 20.0 | 5.5 | submit: the fence signalled (sent ahead) | host.rs:13548 | LIST/SEND |
| 0.097 | 20.0 | 4.8 | copies in the card's memory: what changed | host.rs:10262 | COPY |
| 0.089 | 47.7 | 1.9 | write watch: point asking (writes) | texture.rs:1592 | ASK |
| 0.088 | 20.0 | 4.4 | submit: noting what is in the air | host.rs:13557 | OTHER |
| 0.085 | 14.4 | 5.9 | submit: looking whether the flights block the reads | host.rs:13012 | OTHER |
| 0.074 | 0.2 | 310.1 | submit: the write watch asked again (the plan fell) | host.rs:13250 | ASK |
| 0.073 | 20.0 | 3.7 | submit: the sent submission noted (sent ahead) | host.rs:13556 | LIST/SEND |
| 0.072 | 20.0 | 3.6 | submit: the steps ended | host.rs:13336 | COPY |
| 0.071 | 5.6 | 12.8 | steps on the card: the list | card_steps.rs:1835 | COPY |
| 0.069 | 20.0 | 3.5 | submit: the heap twin's ordering before its sync | host.rs:13040 | TRACK (twin) |
| 0.067 | 41.8 | 1.6 | write watch: point asking (writes) | texture.rs:1625 | ASK |
| 0.062 | 5.6 | 11.1 | steps on the card: the slots | card_steps.rs:1898 | COPY |
| 0.057 | 20.0 | 2.9 | submit: the heaps' records begun early | host.rs:12970 | OTHER |
| 0.510 | | | 38 smaller zones (< 0.05 ms each) | | mixed |
| **41.49** | | | **sum of zones = busy** | | |
| 2.90 | | | outside any zone (span 44.40 - zones 41.49) | | UNATTRIBUTED (1c) |

By step: COPY 13.94, ASK 9.28, LIST/SEND 6.91, WAIT+COPY front spread 5.96, WAIT 1.75, LINE 1.41, TRACK (twin) 1.08, LANDING helped 0.87, OTHER 0.30, unattributed 2.90 (ms/f).
The step classes are by zone name (the script in sec. 6). "work spread over threads" is one zone whose self time mixes the thread's own pieces with its wait for the helpers. LANE-FEED-1's stacks put most of it in the wait (`wide_with` condvar, 94 of 119 samples); its split here is U_Lim, because the zone has no child for the wait.

### 1b. The same thread as a tree (inclusive, ms/f)
- `the line: submissions joined` 38.80 (18.0 entries/f, 20 submissions): refreshes ahead of writes (front) 10.97 | the lists' steps 8.34 | waiting for flights it reads from 3.73 (the twin's sync, its writes_now 1.56 + holds 0.24, is inside) | asking the write watch 3.65 | the sweep 2.45 | copies in the card's memory 2.41 | title bytes under flights' writes 1.67 | sending 1.66 | steps given to the card 1.13 | waiting for the heaps' records 0.70 | gathering 0.42 | rest 0.27.
- `closing a host list` at ROOT 1.50 (224.3/f): the close in `list::detach` (list.rs:548/566), outside every submission zone (sec. 2b).
- `the line: a submission` 0.63, `the line: a present` 0.56 (the host's Present 0.36).

### 1c. The unattributed 2.90 ms/f
Thread 4's time in no zone at all. CODE: `Lane::serve` (behind.rs ~288) waiting with nothing free to run has no zone. Neither do `detach`'s other work around the close, the line's lock and the take-along loop (behind.rs ~430-500). LANE-FEED-1 measured `Lane::serve` idle at 5.2 % of samples (~2.3 ms), so most of the 2.90 is likely that idle (GUESS). The split is U_Lim. To close it: a zone around the `wait_timeout` in `Lane::serve` (one line).

## 2. S1: the three families, by step

### 2a. Write-watch askings (ASK + wait to hold)
Per thread (MEASURED, GetWriteWatch zone, calls/f, ms/f, us each): submitting 318.6, 4.16, 13.1 | thread 46 (`victory-ask-early`, its zone's caller is watch.rs:1811 `ask_early`) 300.5, 1.79, 6.0 | thread 45 (twin's ahead thread, `writes_now` heap_twin.rs:3805) 9.1, 2.01, 220 | thread 1 (the heaps' records) 23.5, 1.10, 47 | wide helpers 32-39, ~35 each = ~280, 0.12 each | recorder threads ~17 in all. Sum 952.
The submitting thread's 318.6, by parent (MEASURED, from zone nesting):
| parent | calls/f | ms/f | us each | CODE |
|---|---|---|---|---|
| `submit: the write watch asked` (ask_once = ask_ahead + ask_rest) | 251.9 | 2.39 | 9.5 | host.rs:13213 -> watch.rs `ask_once` :1863 -> `ask_ahead` :1200 (joined runs, `ask_run` :2308) + `ask_rest` :1959 (one asking per range `ask_ahead` left) -> `kernel_written` :713 |
| `write watch: asking now (writes_now)` (the twin's host sync) | 12.0 | 1.56 | 130 | host.rs:13049 -> heap_twin sync -> watch `writes_now`; + hold 0.24 ms (20 us each) |
| texture refresh point askings | 46.8 | 0.11 | 2.4 | texture.rs:1592 |
| asked again (the plan fell) | 5.8 | 0.08 | 13.6 | host.rs:13250 |
| others | 2.2 | 0.02 | | |
By step, the submission's own asking per frame on the lane: ask (kernel) 2.39 + track (`submit: the write watch asked` self, the journal's noting, sorting) 1.35 + gather (spans to ask) 0.40 + wait to hold 0.32 (all callers) = 4.46 ms/f. The twin's: kernel 1.56 + self 1.09 + hold 0.24 + its sync zone 1.01 = 3.90 ms/f. Point askings answered mostly from the journal: 1.64 ms/f self in 95.5/f (17 us each, outside the kernel).
Why 12.6 per submission (CODE): `asked_spans(runs)` gives per copy the span of its refreshed ranges. `ask_ahead` joins pieces closer than the join gap into runs, one kernel asking each, and leaves lone pieces. `ask_rest` asks each lone range that `ahead` does not cover. Each submission asks for itself, by design. CP-A25 duty: a submission owes every title store before its submit call, and only an asking begun after that call can prove it saw them.
Repeats (MEASURED, census run 20261206-234319, exe 95a2e17f2, shop pose; not this capture): ask_ahead 140 calls/f, 92 EMPTY, 70 REPEAT (57 of them empty); ask_rest 113, 88.5 EMPTY, 75.6 REPEAT (67 empty). REPEAT = every byte already asked by anyone since the last title submit. Within ONE submission there are no repeats by construction (`ask_rest` skips what `ahead` covers, watch.rs:1985). The repeats are across callers: ask-early's 2 MiB pieces, the previous submission, the wide helpers' point askings.
Why reuse did not happen (MEASURED, run 20261206-233216, `VICTORY_WATCH_SHARE=1`, the existing share): kernel_written 864 = shared 2.4 + no stamp 818.6 + a page not asked since the stamp 3.3 + **a write of ours since 39.5** + unaccounted 0. The cover rule itself refused only 3.3. The global "ours" mark refused 39.5 of the ~45 stamped decisions. The 818.6 no-stamp ones are mostly other threads (ask-early 300, wide helpers ~280, ...). How many of them are on the lane (held entries) is U_Lim, and the new line answers it.

### 2b. Host list resets and closes
Per thread (MEASURED): resets 465/f = thread 2 234.6 (32.5 us, 7.61 ms) + recorder threads 3,5-11 ~225 (16.6-17.3 us, ~0.47 ms each) + submitting 6.6 (18 us). Closes 463/f = submitting 230.9 (6.6 us, 1.53 ms) + recorder threads ~232 (10 us).
CODE, per title list per frame:
1. landing: `list::recycle` (list.rs:327) -> `HostList::reset` (host.rs ~14262: bookkeeping clears, scratch chunks given back, `allocator.Reset()` + `list.Reset()`, prelude recycled), pooled in `IDLE` open and empty. Thread 2: `helper: landed lists reset and given back` 1.89 ms/f self.
2. submission: `list::detach` / `detach_parts` (list.rs:537 / :440) take a pooled list for the title's list and `fresh.close()` it (the full `HostList::close`: twins, texture read-backs, indirect, batches, budget, coming refreshes, constant snapshots, card zones, PIX, D3D12 Close). The only reason is that "the title's next call on its list is a reset, which wants it closed".
3. the title's Reset: list.rs `reset` (~:779) -> `HostList::reset` again, on a list that recorded nothing since step 1.
4. the title's Close: `HostList::close` of what the title recorded.
So 2 resets + 2 closes per list. 465 = 2 x ~233 lists, against 240.8 preludes recorded/f (the lists the submissions run). What a reset does for 25 us (CODE): ~10 mutex-guarded clears, giving back scratch chunks, `ID3D12CommandAllocator::Reset` + `ID3D12GraphicsCommandList::Reset`. The split between them is U_Lim (no zones inside). EXA (Microsoft docs): an allocator Reset returns E_FAIL while a recording list references it, and a list Reset needs a closed list. That is why step 2 closes.
Not in this family but adjacent on the lane: 240.8 preludes/f each do their own `allocator.Reset()` + `list.Reset()` + barriers + Close (`record_own_prelude`, host.rs ~14770; 2.51 ms/f self).

### 2c. Faults looked at
MEASURED: 240/f, 8.80 ms/f. The title's threads 13-25 take 26-27/f each at ~36 us (8 threads) plus ~2/f each at ~100 us (5 threads). Our threads: submitting 5.6/f, wide helpers ~1/f each, all at ~0.1 us. CODE: the zone is the vectored exception handler `on_write` (watch.rs ~9790) for writes into blocks our guards hold read-only (prot.rs, `VICTORY_PROT_LAZY=3`, `PROT_STRIPES=1024`). The writers are the title's own CPU stores. Ours are ~13/f and cost ~0.001 ms/f.

## 3. S2: what was built (branch max/lane-feed2 a1dee3342)

### 3a. `VICTORY_LIST_KEEP_OPEN=1` (launch, default 0), module `crates/victory-gpu/src/listopen.rs`
- `list::detach` and `detach_parts`: with the switch, a pooled list that is untouched is left OPEN and marked (`HostList::kept_open`), with no `HostList::close` on the submitting thread. Off: `fresh.close()` exactly as before (the switch load short-circuits; `untouched()` is not even called).
- `HostList::reset` decides FIRST, before it clears the bookkeeping (else every list would look untouched):
  - a marked, untouched list: the bookkeeping is reset, but not the D3D12 `allocator.Reset()` + `list.Reset()` (they are as the landing left them);
  - a marked list with work since: `close()` first (as the old path's order), then the full reset;
  - not marked: as before.
- `HostList::close` takes the mark off: the live resize's `let_go`, a cut, anything else is then as before.
- `detach`: a list that is still marked (the title submitted its list again without a Reset) is closed before it runs.
- Contracts. GX-A8 (Reset needs a closed list) is KEPT: the title's list is closed from the title's view, and no D3D12 Reset is made on an open host list (that call is the one left out; a touched one is closed first). GX-A9 / CP-A5 are KEPT: the allocator reset at landing after the card finished, unchanged. Nothing title-visible moves; no title memory is read, published or protected at another moment. Title rule relied on: between its Close/submit and its Reset the title records nothing into the list. If it did, `untouched()` sees our step-level recording and the reset is full (counted).
- Expected effect (CODE, no ms claim): the submitting thread loses ~231 `HostList::close` a frame (the capture's 1.53 ms/f zone of the tracy exe), and the recorder threads lose ~225 D3D12 resets. Thread 2's 234.6 landing resets stay.

### 3b. `VICTORY_SHARE_RANGED=1` (launch, default 0; acts only with `VICTORY_WATCH_SHARE=1` or `check`), module `crates/victory-gpu/src/watch/shareranged.rs`
- What changes. A write of ours that names its range marks its pages in an interval map (latest clock per page run; at its start and at its end), not the global mark. A share (`share::before`) whose cover and stamp hold is then refused only when:
  - a marked write overlaps it at or after the earliest begin among the askings covering it; or
  - the map forgot entries newer than that begin; or
  - an UNRANGED write of ours came since (the old global mark, kept for those).
- Ranged sites (CODE): `copy_mapped` (unnamed), `write_mapped` (merge put-back), the lazy landing, queue value writes, texture read-backs, placed copies, step copies, `watch::wrote` (unnoted), and `copy_memory`'s deferred copy (the one code step: `share::ours_range_guard`). A code step that tells no range falls back to the global mark at its end (counted). A test scans the crate and fails on any `.defer(move ||` step without the guard.
- Proof (WT-A19, CP-A25 duty KEPT). The share's own rule stands: an asking begun after the stamp put every title store before the call in the journal. A write of ours to page p after that begin is marked on p before its bytes move, so a share holding p is refused and the kernel asked. A write elsewhere cannot change p.
- Also new: the share's no-stamp refusals are split, held by a title wait vs not preparing (behind.rs now calls `share::preparing_entry(stamp, held)`, with the same effect on NEED).
- Off: `ours_range` is one load like `ours_now`. With WATCH_SHARE on and SHARE_RANGED off: the global mark exactly as before, and the share line is unchanged (its tests pass unchanged).
- Check mode. `VICTORY_WATCH_SHARE=check` keeps the share's MISSED observer: title stores before the submit that no later asking noted. It also adds, for range-admitted shares (the old rule would have refused), the pages the asking made anyway found. That is an upper bound for a write of ours the map missed: title stores after the stamp are counted there too.
- This changes what is asked about title memory. Per CONDUCTOR "merged is not cleared", it stays off until an independent review and a check run. Population (MEASURED, run 233216): the global mark refused 39.5 of ~45 stamped decisions a frame. The gain is bounded by how many of those the range rule admits, plus any lane decisions now without a stamp (U_Lim; the line says).

### 3c. Not built, and why
| candidate | why not | label |
|---|---|---|
| faults avoided where the writer is ours | ours are ~13/f at ~0.1 us (MEASURED); 0.000 ms/f on the lane | nothing to cut on this lane (MEASURED). The title's 230/f are title stores into guarded blocks on title threads, off the critical path while the flip waits 28.9 ms/f. Recommend: out of this lane's scope (assigner decides) |
| landing resets on thread 2 (7.6 ms/f) | off the submitting thread | I_Lim, low value for the frame now |
| one asking per range per submission | already so by construction (ask_rest skips `ahead`) | CODE |
| asking reuse beyond the share's rule (held entries) | a held entry owes stores up to the moment its wait was met (GX-A17). Sound reuse needs the satisfying signal's clock per fence, not built | U_Lim until the new line sizes "held by a title wait"; I_Lim to build |
| prelude allocators (231 resets/f on the lane) | existing `VICTORY_PRELUDE_SHARED_ALLOC=1` (one allocator per submission) | recommend in the arm; judged only inside the fox-all stack A/B (12-04), never alone |
| front spread wait 5.96 ms/f, twin 3.9 ms/f | existing `VICTORY_COPY_ENGINE=pipe` (unjudged; pipeab not confirmed engaged at 03:50), `VICTORY_TWIN_BESIDE` (judged: no gain) | not rebuilt |

## 4. Tests (tools\lock, module only; logs in W\logs)
- `lane-feed-2-test4.log` (commit a1dee3342, `cargo test -p victory-gpu --lib -- listopen:: watch::shareranged:: watch::share:: copyengine:: switches:: --test-threads=1 --nocapture`): 58 passed, 1 failed. The failure is `switches::tests::every_victory_variable_read_is_declared`, KNOWN (tools\check-groups.json); it names the same 9 base variables (CARD_STEPS_*, LATE_FILLS, LEARN_FORGET, TWIN_*_MAP, TWIN_RANGES_RULE, XLATE_FAST_*), not mine. No "NOT EXERCISED" was printed, so the two device tests ran on the 5080.
- `lane-feed-2-test3.log`: 39 passed, 0 failed (listopen, shareranged, share unchanged, copyengine with the changed `Writing`).
- Must-fail evidence:
  - (a) `lane-feed-2-test1.log`, before the CloseFirst rule: `a_kept_list_with_work_is_reset_in_full` aborted the test process (0xc0000409): a D3D12 Reset of an open list. The rule was then added and the test passes.
  - (b) `lane-feed-2-mutation.log`, overlap check disabled: `a_write_of_ours_on_real_memory_refuses_only_its_pages` and `a_write_of_ours_refuses_only_where_it_wrote` FAILED as they must; source restored before the commit.
- listopen tests: `off_keeps_nothing_and_counts_nothing`, `a_kept_list_is_reset_cheaply_once`, `a_touched_kept_list_is_reset_in_full`, `touched_lists_and_later_closes_take_the_old_path`, `the_sites_decide_before_they_clear_and_close_what_runs` (source order: decision before the clears, D3D12 reset under the decision, CloseFirst before `.Reset()`, both detach paths), `a_kept_list_records_and_runs_after_its_cheap_reset` (device), `a_kept_list_with_work_is_reset_in_full` (device), `the_line_accounts_for_every_list`.
- shareranged tests: `the_map_answers_by_overlap`, `a_write_of_ours_refuses_only_where_it_wrote`, `a_write_of_ours_on_real_memory_refuses_only_its_pages` (real write-watched memory: share of 0..3 taken, 3..6 refused and the asking finds our page; held counted; off = old global refusal and nothing counted), `a_code_step_without_a_range_marks_everything`, `every_code_step_tells_its_range`, `the_line_accounts_for_every_decision`.
Not run: the full check.py (the conductor's), a release build.

## 5. The next launch (MAX decides; exe of the next train). Lines to read
Arm A (lane only, nothing title-visible): profile-reflect8 + `VICTORY_LIST_KEEP_OPEN=1`. Same launch or ABAB is not possible (launch switch): one launch against reflect8.
- `host lists kept open per frame (VICTORY_LIST_KEEP_OPEN=1, LANE-FEED-2, ...)` (target victory_gpu::host, info; already in the profile's VICTORY_LOG):
  - `given to title lists at submission N = kept open K + closed as before: had recorded work C + unaccounted 0`: expect N ~ 231 (the capture's closes), K ~ N, C ~ 0, unaccounted 0.
  - `reset cheaply`: should be ~K (each kept list's title Reset).
  - `reset in full` / `closed by another path` / `dropped unreset`: rare.
  - `kept and not yet reset now`: a small gauge (lists between submission and the title's Reset); a value that climbs means lists are never reset.
  - Picture and device: no "did not reset" / "Close failed" warnings; no device removal.
  - Frame: the lane's preparing and the frame line; in a Tracy capture, `closing a host list` on the submitting thread should fall from ~231/f to ~0.
- Optional, same arm: `VICTORY_PRELUDE_SHARED_ALLOC=1` (existing, unjudged alone) removes 231 per-prelude allocator resets/f on the lane. Its line is in the frame line (prelude allocator resets / records).
Arm B (changes what is asked about title memory: check first): profile-reflect8 + `VICTORY_WATCH_SHARE=check` + `VICTORY_SHARE_RANGED=1`, and ADD `victory_gpu::watch=info` to VICTORY_LOG (the 23:35 runs printed no share line without it).
- `write-watch share per frame (VICTORY_WATCH_SHARE=check, ...)`: `check: ... MISSED 0 (must be 0)`; `records > 0` (positive control).
- `write-watch share by range per frame (VICTORY_SHARE_RANGED=1, LANE-FEED-2, ...)`:
  - `stamped and covered decisions D = shared as the old rule would O + shared by the range rule R + refused: on these pages P, forgotten T, unranged U + unaccounted 0`. R is the population this switch adds; U large means some write of ours names no range (then `code steps that told no range` says if it is a code step).
  - `no-stamp refusals: held by a title wait H, not preparing a submission X`: H is the lane's unshared population (the next lever, sec. 3c).
  - `check: range-admitted asked anyway N, pages they found F`: F/N near 0 is evidence nothing was missed; F > 0 is ambiguous (title stores after the stamp), so then compare MISSED and the picture.
- Then `VICTORY_WATCH_SHARE=1` + `VICTORY_SHARE_RANGED=1` for the frame, only after MISSED 0 and an independent review.

## 6. Sources used, and where I differ from earlier notes
- Tracy capture: `tracy-csvexport -u -e` / `-u` per thread. The scripts are in the session scratchpad (t4.py: self by zone per thread; fam.py: a zone by thread; par.py: parents by nesting; roots.py: the tree and the unzoned time). They are not part of the repo; MAX can redo them with `tools\prof.py` plus a thread filter.
- Code graph: `graphify explain watch.rs::ask_once` (callers / callees); a lookup for `HostList.reset` found no node, so every line was checked in the worktree with rg / sed. Anchors: CODEBASE_MAP not opened (graph + rg sufficed); LOCK_ORDER: the new `OURS` mutex is a leaf, taken alone, never with `COVER` held; listopen takes no lock.
- Offline specs: rg `ref/api-docs` for GetWriteWatch / ResetWriteWatch (win32 Memory index only, no semantics beyond the function list) and for the command allocator / list Reset pages (CPUEfficiency.md and the d3d12 executing-and-synchronizing page exist; I used the Exa hits for the Reset rules).
- Exa: one search ("D3D12 command allocator Reset cost ...", search words only), which gave the Microsoft pages: allocator Reset E_FAIL while a list records from it; list Reset after Close. No cost numbers.
- Kit: not opened. Nothing title-visible changes; the contract ids above are from `docs/contracts` (GX-A8, GX-A9, CP-A5, CP-A25, WT-A19, GX-A17).
- Where I differ from earlier notes:
  - LANE-FEED-1: the lane is work-bound in zones (41.5 of 44.4 ms), not mainly waiting. Its stack reading of the front spread wait stays the largest single item (5.96 ms/f zone).
  - WRITE-WATCH-1: on the lane the hold is small (0.32 ms/f, 4 us each); the non-kernel part of the twin's entry is its own noting/journal (91 us self per entry), not the hold.
  - WATCH-SHARE (WRITE-WATCH-1 part 2): its 2.4/864 was not the rule failing but two over-wide conditions: a global "ours" mark (39.5 refusals), and askings made by threads that carry no stamp (818.6).
  - The brief: list resets and faults are not on the submitting thread.
  - FRAME-SPLIT-1 / CARD-IDLE-1: agree that the lane is the serial path and that the card's own ~22-31 ms busy time is a second bound above 16.67 ms (I_Lim). I add the double reset/close per list.
  - UMA-POSITIVE-2 sec. 1: agree that bookkeeping, not bytes, is the cost.
  - REFRESH-WAIT-1 / DESC-BOOK-1: not repeated (front spread fan-out; descriptor bookkeeping on other threads).
