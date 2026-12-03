# Contracts

Step M8 of the structure rework. Seven subsystem contracts: five reviewed on 2026-12-01 against the GDK documentation and the code graph; `DS.md` and `TX.md` added the same day from the same documentation set (author's review only, no independent refuter yet; see each file's section 7). Entry file of the project: `PROJECT.md`. Plan: `STRUCTURE-PLAN.md` sections 2.2, 2.3 and 5.

## 1. What a contract is

A contract is one file per subsystem that says what the console promises a title, in our own words, so that the subsystem can be rebuilt against the file and its tests instead of against today's code. Each file has six parts:

1. Scope and borders (what the subsystem owns, what its neighbours own).
2. Axioms: one testable claim per row, each with a tag and a citation `page path :: section heading` of the GDK documentation. Never a quotation.
3. What the layer may do and must do because of each axiom (freedom or duty).
4. Code map: where today's code implements, assumes or violates each axiom, plus the code that has no axiom behind it (host guesses).
5. Conformance tests: existing tests that pin an axiom, and missing tests as one-line assertions.
6. Open questions with the cheapest measurement for each.

Each file ends with the judge's review: what was changed, ten or more code-map entries checked against the code graph, and a Struck list.

Tags:

| Tag | Meaning | What it gives the layer |
|---|---|---|
| GUARANTEE | The title may rely on it. | A duty: keep it true. |
| LIMIT | The title must not do it (or must do something first). The documentation's word for the consequence is given. | A freedom: a title that breaks it has no promised outcome. |
| SILENT | The documentation does not say. | Nothing. The layer guesses; the guess is named and gets a count or a test. |
| REF | The fact is stated in another contract. The row is a pointer. | See the owner. Not counted. |

Two rules the review added:

- One fact, one home. A fact lives in the subsystem that owns it; every other file cites the id. Where draft 1 had the same fact in several files with different tags, the documentation decided the tag.
- Page generation is part of the citation. Pages under `[kit-dir:70bd4c04]/` are labelled for the first console family; the Series reference has no page of its own for those methods and links to them, so they are taken as in force by inheritance and say so. Pages under `[kit-dir:6c882580]/` are PC API pages shipped in the documentation. White papers of the first family are used only where the Series pages are silent, and are marked.

## 2. Id scheme

- `<SUB>-A<n>`: an axiom (documentation). Ids are never reused or renumbered; a withdrawn or moved axiom keeps its row as REF or goes to the file's Struck list.
- `<SUB>-M<n>`: a measured project fact used as a premise (run id or test id). `<SUB>-D<n>`: a design decision of ours (`docs/decisions/`).
- Section 3 and 4 rows use the same number as the axiom.
- Tests: `contract_<sub>_<nn>_<what>`, so `cargo test contract_cp_` runs one subsystem's conformance set. `<nn>` is the axiom number; a second test for one axiom takes a letter (`contract_wt_19b_...`).
- Violations in a file may carry a short id (`V1`...) local to that file.

## 3. The seven contracts

Counts after the review (REF rows are pointers and are not axioms of that file):

| File | Subsystem | Ids | GUARANTEE | LIMIT | SILENT | REF |
|---|---|---|---|---|---|---|
| `MEM.md` | memory, views, aliases, pools | 34 | 20 | 9 | 3 | 2 |
| `WT.md` | write tracking and guards | 26 | 7 | 2 | 3 | 14 |
| `CP.md` | copies and refresh, title to card | 25 | 5 | 2 | 3 | 15 |
| `LD.md` | landing and copy-back, card to title | 27 | 8 | 2 | 6 | 11 |
| `GX.md` | lists in flight, queues, fences, frame events | 31 | 15 | 7 | 5 | 4 |
| `DS.md` | DirectStorage: queues, notifications, priority, bandwidth, decompression | 27 | 17 | 3 | 4 | 3 |
| `TX.md` | textures, tiling, streaming, residency, sampler feedback | 25 | 14 | 3 | 5 | 3 |
| all | | 195 | 86 | 28 | 29 | 52 |

Draft 1 of the first five had 141 axioms (83 / 33 / 25). The M8 review added 2 (CP-A25, GX-A31), turned 45 duplicates into REF rows, and changed 3 tags (MEM-A26 LIMIT to GUARANTEE, MEM-A30 SILENT to LIMIT, WT-A6 LIMIT to GUARANTEE). DS and TX are first drafts written against the same documentation set: DS owns completion order, start order (SILENT), auto-submission, the priority classes, the bandwidth promise and the storage error/notification rules; TX owns the texture layout, the 64 KB tile, reserved resources and tile mappings, the residency calls and sampler feedback. Neither has had an independent refuter; each file says so in its section 7.

Who owns what (the ids the other files cite):

| Fact | Owner |
|---|---|
| aliases, one cache attribute per page, mappable reservations, cache mode fixed at reserve, protection calls, query fields | MEM-A16, A17, A13, A14, A8, A10, A11, A33 |
| page-mapping copies | MEM-A22, A24, A23 |
| CPU reads of write-combined memory; cached non-coherent rules; GPU read-only memory | MEM-A26; MEM-A27; MEM-A29, A30 |
| the title's drain before the GPU reads; upload, command-allocator and descriptor memory; GPU-side copies | CP-A7; CP-A11, A12, A13; CP-A20 |
| what a signal or a bottom-of-pipe value publishes; query results; texture layout | LD-A4, A5; LD-A21, A22; LD-A23 |
| execute before close, re-execute, Reset, no flush at submit, queue waits, fences, list waits, frame events, present | GX-A2, A3, A7, A8, A9, A4, A1, A12, A16, A17, A18, A21 to A26 |
| storage completion order, start order, auto-submission, priority classes, real-time, bandwidth, cancellation, errors, staging, file close | DS-A3; DS-A5; DS-A2; DS-A6, A7; DS-A7; DS-A8; DS-A12; DS-A13; DS-A1; DS-A16 |
| texture layout and the 64 KB tile; reserved resources and tile mappings; unmapped tiles; tiled copies; residency calls; sampler feedback and the MinMip clamp | TX-A1, A2; TX-A3 to A6, A9, A19; TX-A4; TX-A5, A6; TX-A10 to A14; TX-A15 to A17 |

## 4. The four shared ordering statements

Each is stated in one file and cited by the others.

| # | Statement | Home | Tag | Cited by |
|---|---|---|---|---|
| 1 | A CPU write before a submission is seen by it. The title must have finished its CPU writes before the GPU executes the list that reads them: writing before the submit call is the common way, holding execution back with a fence or wait is the other. A write after the call is seen only where the title held the list back; otherwise it is the title's race. | **CP-A25** (the silent rest, the exact read moment: CP-A2) | LIMIT on the title; SILENT for the moment | WT-A19, LD-A16, GX-A19, GX-A10 |
| 2 | A GPU write is visible to the CPU after a release event that carries a write-back of the last-level cache, at the moment its fence or label value is stored; a bottom-of-pipe event alone promises nothing about memory; GPU-uncached memory shows end-of-pipe writes at once. | **LD-A2**, LD-A3, LD-A8 (silent edges: LD-A5 plain Signal, LD-A20 frame events, LD-A26 coherent memory) | GUARANTEE / LIMIT | MEM-A28, GX-A13, GX-A14, GX-A15 |
| 3 | Which bytes a GPU store changes: the bytes it stores, in place, in the one copy of memory; bytes it never stores keep the CPU's value. Raw shader stores, bottom-of-pipe values and query results are whole 32-bit or 64-bit words. Narrower writers: not stated. | **LD-A1**, LD-A13 (silent: LD-A14 sub-dword writers, LD-A15 a byte both sides write) | GUARANTEE; SILENT for narrow writers | CP-A14 |
| 4 | When a title may reuse memory: after the GPU is done with it, known through a fence the title waited for (resources, lists executed again, allocators, pool pages). Not stated: raw memory freed or remapped under GPU work, and whether the frame events alone license per-frame reuse. | **GX-A10** (stated), **GX-A31** (silent) | LIMIT; SILENT | MEM-A31, CP-A15, CP-A17, LD-A18 |

The review's main finding sits in statement 1. Draft 1 (WT-A19, CP-A2, GX-A19) called it unstated and LD-A16 called the opposite a guarantee. The persistent-map page states it as the title's duty. Two things follow: reading title bytes at the submit call is legal for every list no title wait holds back, and reading them later, at the card's execution, is equally legal as long as no fence value or frame event tells the title "done" before the read has happened.

The two new files use the same four statements as pointers, not restatements: DS-A27 for statement 1 (a storage request's source, destination and page list are CPU-written and must be final before Submit), DS-A26 for statement 2 (what a notification's fence publishes), TX-A20 for statement 3 (a CPU reader of a GPU-written texture sees the tiled bytes) and TX-A24 for statement 4 (a texture or heap is freed only after the fence).

## 5. Violations in today's code

Release line, lines checked in the worktree. "Known bug" names a bug from the board only where the mechanism matches; "candidate" means it matches in shape and is unproven.

| # | Axiom | Where | What could go wrong | Known bug |
|---|---|---|---|---|
| 1 | GX-A21 (and GX-A25) | `frame.rs:335 wait`, `throttle.rs:606 frame_wait`; default level 0, pinned by `throttle.rs:898` | Origin and flip are clock ticks: the title is told a frame is done before its flights have read and landed. A title that reuses per-frame memory on that word (GX-A31) has an older flight read newer bytes. | candidate: fast copy stretches faces (the stretch bug); the gate levels that close it cost 8 to 9 ms |
| 2 | CP-A25 / CP-A2, reader half | one host copy per title buffer; `host.rs:4981 stale_under_flights` covers writers only | A refresh for submission N+1 replaces bytes that flight N has not read yet. Legal only if the title could not know N was done. | candidate: same bug as 1 |
| 3 | GX-A22 | `frame.rs:101 set_interval` (period logged, unused) | Run-ahead depth is not the title's. | none |
| 4 | GX-A23 | `queue.rs:1033 present` | A present with an early token returns before the real origin. | none |
| 5 | GX-A24 | `queue.rs:1037 _parameters` | Immediate and do-not-wait have no effect; the still-drawing return never happens. | none |
| 6 | GX-A1, GX-A18 | `queue.rs:1418` (WaitX slot is a logged stub) | A queue that should stall does not. Unknown whether the title calls it. | none |
| 7 | GX-A1, GX-A16 | `queue.rs:121 forces()` (default on) | A present releases queue waits that were never met: work runs before the fence it waited for. | none |
| 8 | GX-A12 | `fence.rs:95 set_event_on_completion`, `:150 block_until` | A blocking wait returns an error code after two bounded waits (at once with late off): the title goes on without the value. | none; the warn line "blocking fence wait timed out" counts it |
| 9 | GX-A12 | `fence.rs:211 set` | A lower value signalled later lowers the completed value. | none |
| 10 | GX-A2, GX-A3 | `queue.rs:575 execute`, `list.rs:730 close` | A list executed before close is taken as closed: later segments are lost or run early. Unknown whether the title does it. | none |
| 11 | CP-A25, GX-A17 | `queue.rs:213 submit_split` (a wait holds its whole list when cuts are off) | Deadlock if the title writes the value only after a fence from earlier commands of the same list. | none |
| 12 | CP-A20 | `list.rs:1775 copy_memory`, CPU copy in `host.rs:13256 run_deferred` | A GPU-timeline copy runs on the CPU at submit, earlier than the console would. | the known early-write class; guarded by the card-steps read-through tests |
| 13 | CP-A12 | `list.rs:1957 allocate_upload` (freed at list Reset) | A block could be freed while a flight still reads it, if the lifetime is the allocator's. | none |
| 14 | LD-A21 | `list.rs:1830 resolve_queries` | Occlusion always passes, statistics are 0, timestamps are ours. Nothing is culled by a query; GPU timings the title computes are wrong. | none as a picture bug; a cost (the title draws what it would have culled) |
| 15 | LD-A1, LD-A23 | `texback.rs:42 kinds` (four kinds by size and format) | A GPU-written texture of another kind that the title reads on the CPU is never landed. | candidate: stale baked skins after a long frame (upstream report on the board); unproven |
| 16 | MEM-A26 | `wcnoback.rs:154`, `memclass.rs:435` (`unified_back=1`); off by default | Skipping landing by class breaks legal CPU reads of write-combined memory. | matches the fork report of face vertices pulled when a class is left on the card; default is off |
| 17 | LD-A27, MEM-A26 | `lazy.rs` header (kernel reads not seen); `host/lazy.rs` compare | A file write or send from a lazily landed page reads old bytes; the compare loses shader bytes in a page sent up first. | the old lazy-land failure; off by default |
| 18 | MEM-A11, MEM-A33 | `xmem.rs:301 XMemVirtualQuery`; the stock query is not overridden | Queries report host protection (our guards), host region sizes and type mapped for views. The exe imports the stock query (string scan). | none; uncounted |
| 19 | MEM-A5 | `xmem.rs:162` (every 64 KB-page reserve becomes a placeholder) | A later commit of part of it fails. | none (the title's 23 calls are said not to) |
| 20 | MEM-A12, MEM-A19 | `xmem.rs:994`, `:1522` | 2 MB clusters and 2 MB reservations are mapped one 64 KB page per entry. | none (unused by this title, unmeasured) |
| 21 | MEM-A15 | `xmem.rs:2275 map` | A read-only reservation's views are writable: a write that faults on the console succeeds. | none |
| 22 | MEM-A20 | `xmem.rs:1093 XMemFreePhysicalPages` | Partial frees are reported as full. | none |
| 23 | MEM-A22, MEM-A24 | `queue.rs:1312 copy_page_mappings` | Done at the call, not in queue order (its comment assumes every earlier submission has run, false with flights in the air); flags dropped. | none confirmed |
| 24 | MEM-A10 | no hook on the title's protection call | The class record goes stale after a protection change. | none (the exe is said to import none) |
| 25 | GX-A10, GX-A31 | `inplace.rs:33-36`, `:183 title_memory_freeing` | An in-place heap makes the title's free fail with error 87 if the let-go does not run first. | none; zero-copy line only |
| 26 | WT-A20 | hle `files.rs:689 ReadFile` | An overlapped read goes on after the guard window closes: the read fails with no-access or a refresh misses it. | none; one log line exists |
| 27 | WT-A14 | `watch.rs:5902 came_back` (2 ms / 1 s bound) | Past the bound the title gets a real access violation on a page it never gave up. | none |
| 28 | MEM-A16 | `watch.rs:4296 MANY_VIEWS = 64` | A write through one alias of a page shown at more than 64 addresses is not told at the others. | none |
| 29 | WT-A7 | no write-watch exports in the HLE | Latent: a title using its own write watch would lose bits to our askings. | none (not imported) |
| 30 | LD-A1 (statement 3: bytes the GPU never stores keep the CPU's value) | `VICTORY_LOW_L0_DMA=1` with `VICTORY_UNIFIED_BACK=0` (branch max/substrate-wire 5fbeaad01): `host/send.rs:571-581` sends live title bytes at the card's execution; the merge (`shadow.rs:8525 land_card` -> `land.rs:687` -> `safecopy.rs:181`) compares against the refresh-time copy, so a title store between refresh and execution reads as a GPU store and is put back after a later title store | A GPU-read-only range (MEM-A29) gets older title bytes written over newer ones: lost title writes. MEASURED 0.02-0.06 MB/frame (run 20261202-085042, shop, one launch); mechanism CODE (RING-PUTBACK-1.md), not seen byte by byte. Off by default; the shipped `unified_back=1` leaves GPU-RO memory on the card and does not reach it. | candidate: the road quilt seen with zero copy on (run 20261202-070512); fix BUILT behind VICTORY_GPU_RO_LEAVES (max/substrate-wire 32b6f0f8f, reviewed, unit tests with must-fail controls; residual: three flights across a protection flip); in-game put-back 0.00 NOT yet measured |
| 31 | CP-A2 (late read legal only if no "done" was told first) through GX-A21 (row 1) | the same switches: the direct copy reads the title's ring at the card's execution while origin and flip are clock ticks (row 1) | The title, told a frame is done by a clock tick, rewrites a ring slot an earlier flight has not read: the flight reads the newer bytes. MEASURED on the card (CARD-CANARY-1: record, rewrite, execute delivers the rewrite); in game GUESS. Fences and labels are told only after the card ran (PB23-TITLE-SYNC-1.md, CODE), so the open door is the frame events; whether the title reuses on frame events alone is GX-A31(b), SILENT. Contract consequence: zero copy is legal by CP-A2 once origin/flip are honest (GX-A21); a snapshot (PB-23 in ZEROCOPY-PB-CONTRACT.md, a host rule stricter than the contract) is the other way out and costs what zero copy saves (~0.45 ms). | candidate: road quilt; same root as row 1 (the stretch bug). 12-02 refutes (GX21-REFUTE-A/B): for this time-out-0, token-on-timeout title an origin hold does nothing; the run-ahead bound on the console is the PresentX hold for an early token (GX-A22/A23), so the open door is most likely ROW 4 (GUESS). Count built (VICTORY_PACE_COUNT, max/pace-count 7a0b755ef), not yet run |

Stale comments that hide a violation: `list.rs:738` and `queue.rs:1306` ("every earlier submission has run"), `shadow.rs` header L13-16, `host.rs` L4.

DS and TX keep their own violation lists in their section 4 rather than extending the numbering here: `DS.md` has 14 (the worst: V2 auto-submission not implemented — the reason 2,079 requests once ran on stale page lists; V3 Close drops unstarted requests; V5 the error event is never set; V7 `EnqueueSetEvent` is off by default; V9 the storage file's Close and GetHandle are missing). `TX.md` adds none of its own: the one violation its path touches is README row 23 (the page-mapping copy done at the call), which is MEM's.

## 6. The SILENT list (where the layer guesses)

All 20, ordered by how much frame time or how many bugs ride on the guess. Figures are from the board (5080, opening scene census, and the testers' runs) and are not paired A/B results.

| # | Axiom | The guess today | What rides on it |
|---|---|---|---|
| 1 | LD-A5: what a plain Signal or a fence completing writes back | every signal and label is a full write-back, so everything lands before every value | the whole copy-back: about 25 ms and 25.6 MB a frame in the census; the flags of the other signal forms are dropped too (LD-A4) |
| 2 | CP-A2: the moment the GPU reads title bytes | read once at the submit call | frame preparation (the largest CPU part of a frame in the testers' runs), the write-watch askings (3 to 7 ms), the upload pull, the stretch bug |
| 3 | GX-A31: reuse of raw or per-frame memory without a fence of the title's own | told fence, origin and flip are each taken as a licence, but origin and flip are clock ticks | the stretch bug; the gate that closes it costs 8 to 9 ms; settle at unmap |
| 4 | LD-A14: byte-exactness of narrow GPU writes | bytes for narrow writers, whole dwords otherwise, width not known | the in-place store pass: a third of changed dwords are partly changed |
| 5 | LD-A15: a byte written by both sides in flight | title wins unless the card changed it; merge has a window | lost CPU stores at 1,305 to 3,945 per million in the store pass |
| 6 | LD-A20: do frame events publish data | read-backs land before the next token | landing depth per frame; what land on demand may leave on the card |
| 7 | GX-A6: completion order on one queue | FIFO, signals behind earlier work | every told fence value; the relay's line order |
| 8 | GX-A20: any limit on lists in flight | caps of 32 lists and 64 submissions, 250 ms bounds | frame time at the caps (the 32 against 256 lists runs) |
| 9 | LD-A27: kernel reads of GPU-written memory | land before a host call that reads title memory; lazy does not see them | lazy and on-demand landing correctness |
| 10 | WT-A14: what a thread sees during a mapping change | one page changes, wait up to 2 ms, then pass the fault on | the layer's only title-visible fault; the map-call cost shaping |
| 11 | LD-A26: do GPU writes into coherent memory stay in the last-level cache | landed at the fence like the rest | coherent heap landing (small: 0.05 MB a frame) |
| 12 | WT-A26: order of vectored handlers, a title's own protections | ours first, nobody registers ahead later | every guard, lazy and on-demand trap |
| 13 | MEM-A33: what a title can learn of its backing beyond the query fields | host answers leak; nobody looks | in-place heaps, section views, guards (all visible to a query) |
| 14 | CP-A8: is the GPU owed a CPU write only after a top-of-pipe invalidate | never used as a signal | a cheaper refresh grain, unused |
| 15 | GX-A26: how PresentX orders against its frame's lists | present sits behind its frame's lists | throttle level flip |
| 16 | WT-A23: a DirectStorage destination before its completion | opened before, noted after | streaming writes into guarded blocks |
| 17 | CP-A10: non-temporal stores into cached non-coherent memory | tracked like any write | none while no flush hook is used |
| 18 | MEM-A21: views of freed physical pages | views stay readable | none known |
| 19 | GX-A30: state carried between lists | PC rules | none known |
| 20 | MEM-A34: three conflicts inside the documentation | the looser reading (32-bit floor 0) | none known |

The nine SILENT rows of DS and TX are listed in their own files. Three carry weight here: **DS-A5** (which request starts first — the only change `DSTORE-ORDER-1.md` makes), **TX-A7** (when a tile mapping takes effect — the assumption `tiles.rs` makes when it records `UpdateTileMappings` in a submission-time step) and **TX-A12** (what an eviction does on a console — unused while no title resource is evicted). The rest (DS-A18 GPU caches after a storage write, DS-A24 the auto-submit threshold conflict, DS-A25 an event handle's life, TX-A18 filtering across a residency boundary, TX-A21 heap lifetime under mappings, TX-A25 live tile residency as a queryable fact) have no consumer in today's code or are counted before use.

## 7. What these contracts mean for the work in progress

Three lines of work on the board, each against the axioms.

**(a) Landing card writes only when the title's CPU touches them** (land on demand, lazy landing).

- Permitted by: LD-A1 (the title cannot tell where the card's bytes live until it looks), LD-A2 and LD-A3 (it is owed the bytes only from a write-back-carrying observation on), GX-A12 (a fence value promises that value, not a copy).
- Conditions, each a duty:
  - MEM-A26: reads of write-combined memory are legal, so the trap must cover every class. No class may be left on the card without a trap.
  - MEM-A16: a page shown at several addresses must trap at all of them, and every host copy of ours that shows those physical pages must get the card's bytes too. The card itself reads its own writes through any alias (LD-A1). This is the tester's "untouched ranges still broke shadows": a reader that is not a title CPU touch.
  - LD-A27 (SILENT) and WT-A20, WT-A22: kernel reads and writes on the title's behalf do not fault like a title thread. They must land first (reads) or open first (writes); a physical-page DirectStorage write faults nowhere.
  - WT-A1: the title's own access must never fail or wait on anything but time. WT-A14 and WT-A26 (both SILENT) are the trap's weak points: mapping changes and handler order.
  - LD-A8: fence and label words in GPU-uncached memory are polled; trapping them is legal but pointless. Land them with their flight.
  - MEM-A11, MEM-A33: a no-access page is visible to a query. The exe imports the stock query (string scan). Count the calls before relying on it.
- Forbidden by: nothing outright.

**(b) Storing card results straight into title memory, including words changed only in part** (the in-place store pass, rule R3-7).

- Permitted by: LD-A1 (this is what the console does: one copy, stored in place), MEM-A16 (a store through our view reaches every title address of the page).
- Whole words: LD-A13 makes a whole-dword store a console-legal outcome where every writer of that word stores 32-bit words. The review adds one condition: the raw shader store takes a byte offset, so 4-byte alignment has to be proven from the shader, not assumed.
- Words changed in part by a narrow writer: LD-A14 is SILENT. A load-merge-store that can lose a CPU byte stored into the same word in between writes a byte that neither the title nor a shader stored: LD-A1 forbids that in write-combined memory. The measured loss (1,305 to 3,945 per million) is therefore a contract violation there, and keeping R3-7 (such words are not stored in place) is right.
- Two narrow exits, both to be counted before use: for cached non-coherent memory MEM-A27 makes a simultaneous CPU and GPU write to one line the title's own violation, so any outcome is legal; for all CPU-cached classes the text behind LD-A14 says the console's own partial writes are read-modify-writes of whole blocks, so a rewritten neighbour byte is a console-possible outcome (a lead, not a guarantee).
- LD-A15 (SILENT): for a byte both sides wrote, either value is defensible; a third value is not.
- Duties: LD-A2 (the store is complete before a write-back-carrying value is told); MEM-A29, MEM-A30 (never store into GPU-read-only memory); MEM-A17 (one cache attribute per page: never open in place on a view whose cache mode differs from the section's, the hazard found on the write-combined probe); WT must not report our store as a title write (CP-A14 to LD-A1: it is a card byte), or the block is uploaded again.

**(c) Pulling uploads at the card's execution instead of copying at submit.**

- Permitted by: CP-A25. The title's bytes are final before the GPU executes the list, so reading them at execution is the console's own timing. CP-A2 lists what the hardware overview says is read at execution (commands, index data, indirect arguments, constants, wait words).
- Required, not only permitted, where the title holds a list back: GX-A17 and GX-A1 (a wait met by a later CPU store). A copy at submit is wrong there today except through the wait split.
- A side effect worth its own count: under CP-A25 a range that is only ever pulled at execution needs no write tracking (no asking, no guard).
- The condition that decides it: GX-A10 and GX-A31. The title may overwrite upload memory once it knows the GPU is done. A fence value is told only after the work ran (GX-A12), so fence-driven reuse is safe if the pull is finished before the value is told. Frame-driven reuse is the SILENT half: with origin and flip as clock ticks (violation 1, GX-A21) a pull at execution can read the next frame's bytes. So (c) is forbidden at throttle level 0 unless either the frame events wait for the pulls, or a count shows the title never rewrites a pulled range before a fence of its own, or the pulled range is versioned.
- CP-A12: command-allocator memory lives as long as its list, and a list may be Reset while it executes (GX-A8). Whether that ends the block's life is open (CP question 3). Until it is counted, that class stays copied at submit.
- MEM-A26 is in favour: a pull by the card avoids our slow CPU read of write-combined memory.

**(d) The two new files against the work in progress.**

- `DSTORE-ORDER-1.md` (queue start order, wake-ups) cited DS-2, DS-3 and DS-4 before any DS file existed. They are now **DS-A3** (completion order, GUARANTEE), **DS-A6** (weights) and **DS-A7** (real-time) and **DS-A8** (bandwidth); its own DS-3a is **DS-A5** (start order, SILENT): a host choice, counted, not licensed. Its "no data dependencies between pending requests" row is **DS-A4** (LIMIT on the title). None of the design's contract claims changes: completion order and the weights are untouched, and the only change is when a start happens, which is exactly the silence.
- `COPYUP-PULL-1.md` (the card pulls section memory itself) rests on the same one-memory rules as before (LD-A1, CP-A2, CP-A25); the new files add no rule that forbids it and two that shape its scope: the title's streamed textures come through the **page-mapping copy** path (MEM-A22; TX-A23 points there), and a texture a shader writes is in the title's memory in the console's tiled layout (**TX-A1**, **LD-A23**), so a pull reads those bytes, not a host copy. The 64 KB tile (**TX-A2**) is the streaming unit; D3D12 tile mappings (**TX-A3** to A9) are not the path this title uses, so TX-A7's silence is our own assumption in `tiles.rs`, not a title requirement.
- **The five guarantees that matter for copy-up** (in one place): (1) one memory and one copy, GPU stores in place (LD-A1); (2) the GPU reads at execution, so a pull later than the submit call is console timing, bounded by CP-A25; (3) a CPU reader of a GPU-written texture sees exactly the tiled bytes (TX-A1, LD-A23); (4) storage writes go straight into the title's destination and a completion notification means every earlier request's data is there (DS-A10, DS-A3); (5) all committed resources are resident at creation and the title changes memory only through page or tile mappings, so a pull needs no residency step (TX-A10, TX-A14, TX-A3).

## 8. What the next four contracts (PL, TH, PR, HLE) should copy

1. Start from the owner table in section 3. Before writing an axiom, search the seven files for the fact; if it is there, write a REF row. Draft 1 lost 45 of 141 rows to duplicates, some with three different tags for one sentence.
2. One tag per row. A row that wants two tags is two axioms, or an axiom and an open question.
3. Tag by what the title may rely on, not by the page's tone. "Discouraged" is not LIMIT if the call still works (MEM-A26). A violation whose outcome is unstated is LIMIT, not SILENT (MEM-A30).
4. Put the generation in the citation (first-family page, Series page, PC API page, presentation, white paper). Say when a first-family page is taken as in force and why.
5. Mark every inferred half ("follows from", "our reading"). The over-reads the review found were all of one kind: a description or an example read as a rule (GX-A18, GX-A21, LD-A16, LD-A17, MEM-A22, WT-A5, WT-A12).
6. Search before writing SILENT. The rule draft 1 called unstated in four files was one paragraph on a PC API page (CP-A25). The documentation graph matches titles only, so body text needs the page read through `section`; whole-page `section` output is capped and for one long article returned a single section, so ask by heading.
7. Keep section 3 (freedom or duty). It is the part the work in progress reads.
8. In the code map give `file:line symbol`, the main callers, and one of OK / ASSUMES / VIOLATES / HOST. Check lines in the worktree: the graph snapshot drifts (up to about 80 lines in `draw.rs`, 21 in `list.rs`). The code graph does not resolve bare method names that repeat (`map`, `wait`, `signal`, `cover`), does not link vtable slots or title imports to callers, and stops at the `lib.rs` re-export between crates.
9. List host guesses with no axiom separately; they are the candidates for `docs/decisions/`.
10. Name missing tests `contract_<sub>_<nn>_...` and say which would fail today.
11. Never name the kit product, its version or a local path in a contract; cite `page path :: heading` only. Project folders whose names carry the product name are referred to by role.
12. PR will want GX-A21 to A26 (frame events, present) and should take them over as owner when it is written; TH will want GX-A11 (queues are not thread-safe); HLE will want MEM-A11, MEM-A33 and WT-A20 to A25; PL should expect few axioms and many host guesses. TX took the layout half of LD-A23 as TX-A1 and left MEM-A22 (page-mapping copies) to MEM; DS took completion order and storage notifications and left the write into title memory to WT-A20 to A23 and what a fence publishes to LD-A2/A5.
