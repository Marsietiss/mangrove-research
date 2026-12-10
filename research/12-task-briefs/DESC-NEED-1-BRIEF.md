# DESC-NEED-1 (Opus): which descriptor heap records need a host descriptor at all? (MAX, 2026-12-06 20:15)

Task name: DESC-NEED-1. One task, one hand-back, no background loops. You never launch the game. A game the user plays may be up: cargo through `tools\lock` only, in the background; it waits while a game is up, which is expected.

Read first, in full: `W\notes\process\WHIPLASH-PORTS-BRIEF.md` (the parts above the task sections apply: where, sources to use first, rules for the code, hand-back), then `W\notes\current\DESC-MARKS-1.md`, `DESC-MARKS-2.md`, `DESC-MARKS-3.md` (its last section, "open question"), `DESC-BOOK-1.md`, `DESC-SITES-1.md`, and search the notes for the topic before anything else (`graphify-notes`, then grep `W\notes\` and `W\WORKBOARD.md` for "descriptor", "heap sync", "heaps_wait", "view record"): on 12-06 a four-day-old note on this very topic was missed. W = `W`. Your worktree (from the integration head): `git -C W\ext\VIctory worktree add W\build-desc-need -b max/desc-need integration`. If the merge train has merged `max/desc-marks3` by then, start from that head; else merge `max/desc-marks3` into your branch first (it is queued, 5671fab30).

## The user's words (2026-12-06 20:12, verbatim)
> I'd also investigate the final observation about view records inside constant data. If some records never require actual host descriptors, eliminating their processing entirely could be cheaper than optimizing their change detection.

## What is measured (run 20261206-194434, exe 729103f48, `VICTORY_DESC_MARKS=count+plant`, Series X + host RT, shop pose; per frame)
Changed slots 20.7k-23.3k, of them view records 14.1k-15.8k; title copies write ~2.1k view records and ~23k not-views into the heap; marked and unchanged 62.6k; the heap sync round 10.83 ms summed (asking 2.15 + reading and comparing 4.43), `heaps_wait` median 4.24 ms on the submitting thread; 13.3k GPU binds per frame in the twin's heap (run 195215), views made 10.6k structured + 238 constant + 107 unordered.

## The question
Of the view records the sync mirrors into host descriptors each frame, how many are ever READ as descriptors by a draw or dispatch before they are overwritten, and how many are only bytes (records inside constant data, table copies never bound, slots written and overwritten the same frame)? For which populations can the host descriptor be made lazily (at bind, when a table that covers the slot is set on a list) or not at all, and what would the title be able to see (contracts GX / CP / MEM: name the rule or SILENT; a console guarantee question goes to the kit, own words)?

## Build: count only, `VICTORY_DESC_NEED=count` (launch, default off; nothing the title or the card sees changes)
Per frame over the window, with the admission identity (view records mirrored = read by a bind before overwritten + overwritten unread + still live unread at the window's end + unaccounted 0) and a positive control that fires in the shipping build:
- per mirrored view record: was a descriptor table that covers its slot set on a list (root table bind, by kind graphics / compute) between this mirror and the next write of the slot; split by who wrote it (title store, 128-byte table copy, memcpy, our call), by heap region (the frame allocator's blocks vs the persistent pool), and by whether the record sits inside a block bound as constant data instead of as a table;
- the cost side: ms of the sync round spent on records in each class (attribute by count where timing each is too dear; say which);
- what a lazy mirror at bind would cost: tables set per frame, slots covered per table (so the upper bound of work moved to the bind).
Tests for the module only, through the lock, with a case that must fail (a record bound after its mirror must be counted as read; a record overwritten without a bind as unread).

## The ONE run arm you hand back
Switches + log target + the exact lines that answer: share of mirrored view records never read; ms of the sync attributable to them; whether a lazy-at-bind mirror is cheaper than the scan plus compare. State what result makes "never mirror class X" worth a switch-gated prototype, in ms per frame against `heaps_wait` 4.24 ms. Diagnostic traps (`count+trap`) are never part of a timing comparison.

Hand-back as in the common brief: branch queued on the merge train (`--owner DESC-NEED-1`), `W\notes\current\DESC-NEED-1.md`, one WORKBOARD line (shell `>>` only), final message in plain words, target dir deleted.
