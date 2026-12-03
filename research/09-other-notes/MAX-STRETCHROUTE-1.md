# MAX-STRETCHROUTE-1: counters L and A' that name the stretch route (2026-11-30)

Measure only. Branch `exp/max-stretchroute` (worktree `W\build-max-stretchroute`, from `exp/max-batch9b` tip c136650bb, the
frame_throttle gate included). Tip: 0914575fbd. Not pushed. Kit: GDKX 10.0.26100.9661 is silent on host-side counters; nothing
here is from the kit. Spec: `MAX-STRETCH-ATTRIB-1.md`, "Refute (independent)", "Single next run".

S = `build-max-stretchroute\crates\victory-gpu\src`.

## Switch

- Live `stretch_route` / `VICTORY_STRETCH_ROUTE` (0, 1, alt; default 0). S\perf.rs:888-898 (in `ALL`, :1519), menu
  S\host\modmenu.rs:522.
- 0: every hook is one switch read and returns. No ring is made, no line is looked at, nothing is counted, no line is
  logged (test `switched_off_nothing_is_written`).
- Lines go to target `victory_gpu::host` at info, which every lean launcher already logs. One "stretch route L" line and
  one "stretch route A'" line per frame line (S\host.rs:15001 -> S\stretchroute.rs:1046 `line`).

## Counter L, "given before landing"

**What is noted (the ring, S\stretchroute.rs).**
- A submission's preparing begins (S\host.rs:10785, under the submission lock, before the steps done on the card are
  planned): its number (`STARTED + 1`) and `line().written` (what flights in the air and being landed declared, joined).
  Ended when `submit` returns. Flights join the line only under that lock, so the snapshot holds every flight sent before
  this submission.
- Each give whose title range touches that snapshot (the reader's own declared writes included) becomes a ring entry
  (title range, submission number, route, reader copy, `by`). At most 4096 entries (`RING`), oldest let go first; one let go
  while a flight sent before it is still unlanded counts as "let go before their flights landed".
- Repeats in the same submission on the same thread are dropped first (exact set, S\stretchroute.rs:525 `seen_lately`); a range
  inside, or continuing, one of the last 8 entries of the same key is joined to it (`Ring::give`, :437).
- One new entry in 16 keeps up to 4 KiB of the bytes it gave, at most 64 KiB a frame (`GIVE_SAMPLE`, `FRAME_BYTES`).

| Route | Where it is noted | Range | Reader |
|---|---|---|---|
| refresh | S\host.rs:13118 (every `Step::Refresh` of the lists) -> S\shadow.rs:5789 `stretch_refresh` | the step's range less the copy's own `pending` (left alone by the refresh) | the copy |
| merge | S\shadow.rs:5747 (copy in the card's memory) / :5769 (PC memory), in `merge_page_under_writes` -> `MergeCtx::page` / `give` (S\stretchroute.rs:918, :1002) | per page, the dwords put in (a mask) | the copy |
| resend | S\shadow.rs:5412 (`resend_ahead`, the marks taken whole) | each taken range | the copy |
| placed | S\host.rs:13092 (`Step::Placed` when its source is read out of title memory: free, or out of upload memory) | the source | the destination copy |
| fill | S\host\card_steps.rs:1805 (fills and copies done on the card) | what is read | the copy written (0 for a slot/buffer); `by` = the host copy read |
| copy | S\host.rs:13044 (`Step::Copy`, title buffer copy on the CPU at submission) | the source | 0 |
| cpu fill | S\host.rs:13068 (`Step::Fill`, upload memory filled on the CPU) | the source | 0 |
| (served) | S\host.rs:10742 (`record_from_writers`, refresh_from_writers 1/2) | the card copy's range | refreshed copy; `by` = writer |

**What is met (the landing).**
- `relay_land` (S\host.rs:9636) notes, per copy its landing declared, the lowest number of those flights.
- Each landing piece, before anything is put: S\land.rs:621 (`crate::land::piece`, the default landing, both copies in the
  PC's memory and in the card's) and, without `VICTORY_LAND`, S\shadow.rs:5052 (`relay_merge`) and :6732
  (`card_merge_relay`) -> S\stretchroute.rs:638 `landing_piece` / :854 `landing_put`.
- A lock-free bloom per 64 KiB / 4 MiB unit lets pieces with no entry pass at once. Otherwise the ring's entries over the
  piece **given by a submission numbered after the landing's oldest flight that declared the copy** are met with the
  dwords the card changed (its bytes against the reference: exactly what the landing puts in).
- Served (counted apart, not in L): a refresh or merge entry over which a served entry of the same reader, from the landing
  copy, given after the flight and not after the entry, lies; a fill entry read out of the landing copy itself. A resend is
  never served: it sent title bytes over the card's.

**The line.** `stretch route L, given before landing (VICTORY_STRETCH_ROUTE), per frame: R landed runs (K KB) over bytes
copies were given after the landing flight was sent, not served; by route: refresh .., merge .., resend .., placed ..,
fill .., copy .., cpu fill ..; of them into the landing copy itself ..; served on the card ..; kept bytes compared with what
landed C, differing D; ring: N given, J joined, X let go before their flights landed, P landing pieces looked at, M met;
most: #reader given by route before #landing landed n x KB` (top 4 by bytes). Runs are runs of landed dwords; the total
counts a run once, each route counts it if it meets one of its entries.

## Counter A', the merge over another copy's declared writes

- Built once per `merge_under_writes` call (S\shadow.rs:5505): the flights in the line (with numbers) and those being
  landed that declare writes through **another** copy in the merge's span (S\host.rs:5444 `stretch_writers`; copies whose
  span lies outside are passed over).
- Per merged page, before the runs go in (S\shadow.rs:5747 / :5769 -> S\stretchroute.rs:918): pages, runs, bytes; runs that
  meet another copy's declared writes, by the writer's flight: in the air (its number above `FINISHED` at the page's merge),
  being landed (taken out of the line), landed by then. One such run in 8 is compared, the copy's bytes before (the CPU's
  side for a copy in the card's memory, the mapping for one in the PC's) against the title's going in, at most 64 KiB a
  frame: "changed".
- Line: `stretch route A', the title's bytes put in under shader writes (VICTORY_STRETCH_ROUTE), per frame: pages, runs
  (KB); over another copy's declared writes R runs (KB): its flight in the air .., being landed .., landed by then ..;
  compared .. bytes, .. changed; most: #copy under #writer n x KB`.

## How to read it (the run: shop front, close NPCs, cap 256; throttle 0 60 s, gate 60 s, 0 again; STOP-RUN)

- **L (any route) or A' "in the air" above 0 only with the gate off names the route**, and with it the fix:
  - L merge or A' in the air: the `under_others` part of fix #1 (the merge leaves bytes another copy's flight declares).
  - L resend: card copies get title bytes sent whole over refresh_from_writers' card copies before the writer landed
    (mode 1 has no `by == 1` hold for copies on the card, shadow.rs `held_in_with`).
  - L placed / copy / cpu fill: a source read out of title memory past `lazy_narrow` (`blocking()` is the narrowed set).
  - L fill (not served): a card step read out of a host copy that is not the one that lands there.
  - L refresh (not served): a reader refreshed over another copy's in-air writes that neither waited nor was served.
- **Both 0 (L all routes, A' in the air and being landed) while it stretches retires the class** "N+1 given bytes before
  their landing". Next then: CPU-side readers of GPU-made data and the D/F/G/H counters (MAX-STRETCH-ATTRIB-1).
- Check coverage first: "let go before their flights landed" near 0 (the ring held every live entry), "landing pieces
  looked at" > 0. Kept "differing" > 0 confirms the given bytes really differ from what landed (not just the same bytes
  again). Own (reader = landing copy) is the copy's own flight landing over what it was given; a hole only if the route is
  merge (the A' line tells whose writes).
- Under the gate within-frame overlap stays, so L is not 0 there; the reading is the difference between the phases.

## Tests (5080 PC, no game; release test build; BUILD-HOLD around cargo; `-j 8`; `--test-threads=1`)

S\stretchroute\tests.rs, 9 tests, all pass:
- `each_routes_entry_is_met_by_a_later_landing_over_it`: refresh, resend, placed, fill (other copy), copy, cpu fill and merge
  entries each met by a later landing (1 run, 16 bytes; pair counted); merge dwords not put in are not met.
- `only_landings_of_flights_sent_before_the_give_meet_it`: flight 9 meets a give of submission 10, flights 10/11 do not;
  nothing noted outside the line's writes or outside a submission; a copy the landing did not declare is not met.
- `served_and_own_are_counted_apart`: served by the landing writer -> served; by another writer -> L; resend never served;
  fill out of the landing copy -> served; own copy counted.
- `kept_bytes_are_compared_with_what_lands`: 16 compared, 8 differing.
- `the_ring_holds_at_most_its_entries_and_counts_those_let_go_live`: 4196 gives -> 4096 kept, 100 let go live; repeats and
  contained ranges joined.
- `merges_over_another_copys_writes_are_split_by_the_writer`: air / being landed / landed by then, own copy never, sample
  compared, pairs.
- `switched_off_nothing_is_written`: switch 0 -> the line is not looked at, no ring, no counter, no bloom.
- `a_copys_resend_and_refresh_are_met_by_its_landing`: through a real copy (unbacked, card side): `card_ahead` + `update`
  -> resend entry, `stretch_refresh` -> refresh entry, `land_card` -> `crate::land::piece` meets both.
- `a_frames_worth_costs_under_a_millisecond` (micro, release): 20,000 refresh steps (2,000 new ranges under the line's
  writes), 220 merged pages of 140 runs with 5 writers near, 120 fills, 30 resends, 30 served, then 600 landed pieces of
  64 KiB (1 in 20 changed): **0.73 ms** a frame, best of 5 (refresh steps 0.47, merges/fills/resends 0.15, landings 0.11).

## Build

- LEAN `cargo build --locked --release -j 8 -p victory` (no diagnostics), own target dir (seeded from batch9b's release
  artifacts, deleted after).
- `victory-stretchroute.exe` (+pdb) in `W\freezerun-20261129-213123\Mangrove-0.3.0-dev.1\play-coolfox\`. SHA256 AAFAB18C263BAD16CCD7A5D36D4BEDE888C8E1E34FA63A8232232ECA469F4E23.
- `Play-max-stretchroute.cmd` there: Play-max-batch9c.cmd (CRLF kept) with run tag `max-stretchroute`,
  `VICTORY_THROTTLE_PROBE=0`, `VICTORY_STRETCH_ROUTE=1`, `VICTORY_OWN_CPUS=auto`, `VICTORY_FRAMEGEN=0`,
  `EXE=victory-stretchroute.exe`. frame_throttle stays 0 at launch, flipped live (0 -> gate -> 0).

## Limits

- Per copy the landing takes its oldest declaring flight: a give after that flight but before a later one of the same
  landing is counted for the bytes either wrote.
- Texels copied back and bottom-of-pipe writes are not landings here; lazy pages (`VICTORY_LAZY_LAND`) count when they
  reach title memory through the piece, not on demand.
- A refresh entry is the requested step range, not what the batch's flush actually copied (a flush also refreshes the gaps
  between steps of one copy). Served is by overlap, not byte-exact.
- Refresh entries are deduplicated per thread and submission: a repeat after a landing emptied `pending` is not noted again.
