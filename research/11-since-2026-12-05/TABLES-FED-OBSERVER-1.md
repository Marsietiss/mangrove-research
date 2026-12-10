# TABLES-FED-OBSERVER-1: count-only observer for F-H2 (VICTORY_TABLES_FED in-flight version) (Opus 5.5, 2026-12-07 ~23:50-00:15)

Branch `max/tables-fed-observer` from integration ce3501522, worktree `W\build-tables-fed-observer`. Commit: f6fc86ca9 (queued on the merge train).
Finding answered: ONE-OWNER-REVIEW-2 F-H2 (P4 binds descriptor-table constants on the fed twin; a title announcement over a page whose binding list has not run on the card makes that list read the newer bytes; no counter saw it).

## What it does (count only: which bytes are bound does NOT change)
- `one_owner_heap::table_constants` Taken (switch `1`): `binder_bound` adds 1 to a per-page `pending` (AtomicU32 beside `Pages::at`) for every 4 KiB page of the table.
- `draw.rs` (the Taken branch): `list.bound_fed_table(address, size)` keeps the range on the `HostList` (`fed_tables`, plus an AtomicBool so a list without fed tables costs one load at submission).
- `host.rs` `submit_inner`, at each of the three `note_submission_fence` sites (publish, late, normal: the host fence value that completes the submission): `l.fed_tables_sent(value)` for every list -> `binders_sent`: per page `binder.fetch_max(value)` (AtomicU64 beside `Pages::at`), and `pending -= 1` the first time the list is sent since its reset (a re-executed list only raises the fence value).
- `HostList::reset`: binds of a list never sent leave `pending` (`binders_dropped`).
- `one_owner_heap::fed_on` (the feed put announced bytes into the twin; called from `heapfeed::Feed::take`): for each page stamped, if `pending > 0` or `binder > host fence completed` (`host_fence_completed()`, queried once per announcement and only when a page has a binder), count one event and the announced bytes in that page.

## The line MAX reads (P4 clause of the per-second `one owner heap` line, victory_gpu::host)
`TABLE CONSTANT FILLS a (b MB) = bound on the fed buffer, NO FILL c (d MB) [ANNOUNCED OVER A FED TABLE STILL IN FLIGHT e (f MB): count only, F-H2] + count only (would be) ...`
- e > 0: P4 (and the twin generally) shows future constants to lists in flight; the review's follow-up is to keep the fill for pages with an unfinished binder.
- e = 0 with c > 0 (tables bound): no announcement landed over a table whose list had not finished. e = 0 with c = 0: NOT EXERCISED (nothing bound), never "safe".

## Switch table
| switch | kind | values | default | this branch |
|---|---|---|---|---|
| VICTORY_TABLES_FED | live | 0 / count / 1 | 0 | unchanged; the observer runs only at `1` (only `1` binds on the fed buffer). `0`: `fed()` returns after one load as before; `count`: pages stamped, no binds, so nothing is pending/bound |

Off cost: `fed()` one load (unchanged); per list per submission one AtomicBool load (`fed_tables_sent`); per list reset one AtomicBool swap.

## What it can and cannot see (labels)
- Over-count possible (conservative): a list that is reset without passing `submit_inner` (e.g. sent through `execute_own` / `execute_sync_internal`, which note no submission fence) keeps its binds pending until its reset; a list bound on the fed buffer during `submit_inner` after the fence was noted stays pending until reset. Neither hides an event (I_Lim, chosen for no vacuous zero).
- Granularity: 4 KiB page, as P4's announcement guard (F-H3). An announcement over other bytes of a page with an unfinished binder is counted even if it did not touch the table bytes (over-count; bytes shown are the announced bytes in that page).
- The completed value is the host fence's (the graphics queue's), the same fence `note_submission_fence` / read leases use (LEASE-DURATION).
- Contract: CP-A13 (a title reuses memory only after the work that reads it completes, as our fences tell it). The counter measures whether our fence emulation + the twin ever break that; SILENT otherwise.

## Tests (through tools\lock)
Logs: `W\logs\tables-fed-observer-1\` (test.log, test-serial.log, test-mut.log).
- `cargo test -p victory-gpu --lib -- one_owner heapfeed --test-threads=1`: **25 passed, 0 failed** (7 one_owner_heap incl. the 2 new, 11 heapfeed, larp_pieces/uploaded/rtreflect one_owner tests).
- Same filter in parallel: 23 passed, 2 FAILED, both `larp_pieces::tests::one_owner_pieces_*` (ONE-OWNER-PIECES-1's tests share the pieces' global counters: one line read 16.8 candidates, the other 0.0). Not touched by this branch; they pass single-threaded. Pre-existing test isolation issue of those two tests (flag for check-groups as single-threaded).
- New: `tables_fed_observer_counts_an_announcement_over_a_table_still_in_flight` (bind via the real `table_constants`, sent at fence 7, completed 6, announce -> (1 event, 0x100 bytes) and the line shows `ANNOUNCED OVER A FED TABLE STILL IN FLIGHT 1.0`; completed 7 -> 0; bound but not sent -> 1; reset unsent -> 0; re-executed at 30 after 20, completed 25 -> 1, 30 -> 0) and `tables_fed_observer_counts_nothing_with_the_switch_off_or_on_other_pages`.
- **Must-fail checked**: with the count disabled (`if false && (pending > 0 || binder > done)` in `fed_on`) the positive control FAILS: `announced over a fed table still in flight, left: (0, 0), right: (1, 256)` (test-mut.log); file restored byte-identical before commit.
- Not tested: the `host.rs` wiring (HostList cannot be built in a unit test); it is three one-line calls next to `note_submission_fence` plus reset. In the run, engagement shows as `NO FILL c > 0`; a list sent through a path without a submission fence shows as an over-count, never as a zero.
- Graphify: graphify-code used to find the submission fence (`submission_fence`, `host_fence_completed`, `submit_inner`); kit: not needed (host-only bookkeeping, CP-A13 named from the review); Exa: not needed (no driver behaviour in question).
