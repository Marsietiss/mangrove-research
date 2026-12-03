# FFAST-REVIEW-1: independent review of max/ffast (6af7faed0 copies_fills_fast, 464c51f9e watch_fast_journal)

Reviewer: Opus (revff), wrote none of it. Tree read-only; mutants and tests in a scratch export of 464c51f9e, all through tools\lock. No game run.

Verdicts
- 464c51f9e watch_fast_journal: **DO NOT RUN**. SAFE (no lost write found, argument below), but it has almost nothing to skip here and makes every other note dearer.
- 6af7faed0 copies_fills_fast: **FIX FIRST** (P1-1, P1-2, both small). No P0; no picture fault found.

Frame: CP-A25 and WT-A19 (bytes written before the submit call are what that submission reads). Both commits KEEP them. Kit: SILENT on our journal's bookkeeping and on which host thread copies (one graph query).

## Journal skip: is a skipped note ever the only record of a write? No sequence found.
Map (watch.rs:60-109; written_epochs 0, the run's configuration): decided and noted under journal_mut. Skipped only when `written[page] == now` and `parts` is exactly what the note would leave; returns `now`, as `insert` would have. Same state, same return, and nothing can come in between.
Table (epochs.rs, `Leaf::note`): `any`, `whole` and the parts are written only by fetch_max (note, put) and never cleared, so a cell at >= now stays so, and the skipped fetch_max is a no-op placed at its load. A skipper that sees `any >= now` before the first noter has set the present bit: that noter is still counted in, and readers of the bits settle first (as without the switch).
Ordering: a skipper under a lower number that saw another writer's relaxed part store no longer re-releases `any`. Readers that settle are covered (the count-outs form a release sequence on `writers`). On x86 the loads and locked stores give it anyway; not shown for weaker machines, which we do not ship on.

| attack | result |
|---|---|
| equal numbers on two threads | cannot happen: one fetch_add (watch.rs:151); equal numbers are one call's |
| u64 wrap, journal reset | no wrap; the map is cleared only in epochs_follow (watch.rs:323), then rebuilt from the table |
| written_epochs flipped mid-run | epochs_follow holds the journal alone; table writers counted in earlier are settled, later ones see the generation. Equal cells give equal moves both ways |
| written again by the same round after the reader took it | a new asking has a new number, not skipped. Same number and same parts changes nothing in the base either |
| other parts, same number; whole after part; part after whole | each checked; the mutants for each are caught |
| alias views noting for one another | other page numbers, own cells |
| now = 0 | not skipped; real numbers start at 1 |
| late note (guards, landing) after the number moved on | map: lower over higher still overwrites (skip is equality only). Table: the max is a no-op |
| reader takes written[page], then a lower number arrives | settles the count first, or GiveUp = "ask" |
| flip of the switch mid-frame | read once per note; both settings leave the same state, so any mix does |

## P1 (464c51f9e)
- **P1-3: nothing to skip, and it costs.** Every caller takes a fresh number per call (watch.rs:400, 411, 419, 499, 894, 1148, 1332, 1360, 3467, 3488), so a repeat can only arise inside one call: duplicate aliases of one block in landed_beside (3412), or overlapping answers in ask_rest. The PR's saving was its second store (a map kept beside the table), which we do not have. Release microbenchmark in the scratch copy, fresh numbers, nothing skippable, switch off -> on: map 36 -> 56 ns a note (2k pages), 55 -> 95 (20k), 89 -> 141 (100k); table 13 -> 18, 18 -> 24, 57 -> 76. My mutant hooks add a few ns to the ON side; the rest is the second BTreeMap walk and the shared counter (epochs.rs note_counted, counted in the lean exe too). On the map this is under the journal's exclusive lock. Notes a frame in a game: not measured. Smallest fix: drop the wfj phases from both exp files and do not build on the commit; if a count is wanted, count repeats only, diagnostics only.

## Fills and look-up (6af7faed0)
Guard (host.rs:14316, `dst < after`): all non-empty fills ascending and apart, also after a cut fill and across empty ones; overflow refused. So no two shares write a byte. Duplicates and a list run twice are refused and take the old path. fill() returns only when all are done, so fills stay before the next step's copies; the keyed index is cleared first. Fill makers (draw.rs:1384, draw.rs:5269, list.rs:1215) write fresh scratch / upload memory from title memory, so no fill reads another's destination. New parallelism: under 96 fills with >= 256 KiB, same argument. A hole in the source: the cut only changes which fallback reads (read_sparse or read_pieces); both zero by 4 KiB page, and for_pieces cuts at absolute addresses. Upload memory is drained by each worker's locked count-down, as before. There is no cancel path; a panicking share would hang `wide` as it does today.
CARDED (shadow.rs:541): no assignment to a copy's start or len found, so the kept bounds stay right. Same copies in the same order; a Weak that died is dropped by upgrade as before; partial meets are clipped by the same from / to (shadow.rs:1227).

- **P1-1: the guard probably refuses most passes, so the byte cut may hardly run** (host.rs:14316). A pass holds the fills of many lists. Scratch chunks come last-given-first from a pool (host.rs:2757, 2794, 12838), so their addresses are in no order, and one lower chunk sends the whole pass to the old cut. Frequency not measured; the line's "left to the count-based cut" would say. Smallest fix: on refusal, sort a copy by destination and plan once more (apart destinations make order irrelevant; overlaps and duplicates still refuse). Test: two descending chunks must give a plan, the same two overlapping by one byte must not.
- **P1-2: the two live call sites are untested.** With VICTORY_COPIES_FILLS_FAST=1 in the scratch copy, Batch::fill dropping the plan without running it (mutant 35) and send_copied skipping every copy (mutant 36) each pass all 363 host:: + shadow:: tests, as the unmutated tree does. Smallest fix: one test through Batch::fill (>= 96 ascending fills, and one of >= 256 KiB) and one through send_copied, switch on against off, each failing with 35 / 36 planted.

## P2
- Fanout::Fills (shadow.rs:2589) carries two item kinds (64 fills, or a share of <= 128 KiB); `learn` moves half way up and an eighth down, so with cheap_prep on each flip or mixed pass mis-sizes several passes. Own place (FillsBytes) by the file's own rule. cheap_prep is off in this launcher, so the planned run is unaffected.
- Prize: older diagnostics logs of ours (up4526, 02:17 and 02:22, 28-32 ms frames) show "copies and fills" 1.9-2.8 ms a frame (theirs 5.0). Title buffer copies recorded 3-8 a frame in settled scenes, so the look-up filter has few calls to help. Our noise floor is 0.8-1.2 ms: judge by split_copies_fills_ms and the passes-cut count.
- "fills per worker" divides by the most workers possible, not those woken.
- epochs::PLANT is process-wide: only for single-threaded test runs.
- The commit text says each test has planted faults; the four-thread test and the reader test have none of their own, and the reader test never runs a wrong skip while a reader waits. Mutant 17 (no release of the page number when a part was stored) passes all 9 (harmless on x86). Mutant 27 (skip if noted since the standing asking) passes all 9; with the switch on, watch:: fails 3 tests and then hit my 400 s limit.
- fast_journal_tests sets the switch to 0 at its end, so a plain watch:: run tests what follows with it off. Run watch:: with --skip fast_journal_tests to cover the switch.

## Off, and counters
Both at 0: one Live load per page note (map: under the lock), two per Batch::fill, one per send_copied; CARDED entries are 24 bytes, not 8; the frame line swaps 11 atomics (diagnostics). No other new work found. Counters on: per pass and per copy cheap; per note not (P1-3).

## Tests and mutants (scratch export, debug)
Unmutated: fast_journal_tests 9/9; watch:: 127/127 and, without them, 118/118 in all four of written_epochs x watch_fast_journal; host:: + shadow:: 363/363 with the fills switch on.
Caught by the 9: 10 part after whole, 11 whole after part, 12 one part decides, 13 parts "or more", 15 page decides a whole, 16 whole decides a part, 19 now = 0 (table), 21 page before its parts, 22 / 23 wrong "before". Survive: 14 (now = 0 in the map; equivalent), 17, 27. Fills: 30 (one byte of overlap) and 37 (filter too narrow) caught; 35, 36 survive.

## Scope
Credit (author, head, GPL-3.0, AI statement, what was not taken): correct in both commits, CREDITS.md, CHANGES.md. Their author's fuller safety argument: I had the commit text and the board line only.
Not checked: card, driver, any frame, fill passes and notes a frame, weak-ordered CPUs.
Sources: code graph (Journal, written_epochs, send_copied, note_landed; its snapshot lacks Leaf::note and PageEpochs), kit graph, notes graph (MAX-EPOCHS-1), WORKBOARD, PR 4757; Exa not used (nothing here turns on the driver).
