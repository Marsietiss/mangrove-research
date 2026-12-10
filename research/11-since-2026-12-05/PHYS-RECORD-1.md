# PHYS-RECORD-1: one physical-backing record (ARCH-4 scope), count stage

2026-12-06, Opus 5.5 (architecture and difficult implementation), no game launched, no sub-agents.
Restart of a predecessor that died on an account limit minutes in (it left the worktree at `integration` ca38679d9, no commits, no note).
Worktree `W\build-phys-record`, branch `max/phys-record` from local `integration` ca38679d9; commit **5815ca5c6**, queued on the merge train. Switch `VICTORY_PHYS_RECORD=count` (default off).
Labels: CODE (read in this worktree), MEASURED (run 20261206-110408, exe ca38679d9, FAST + SEM_CENSUS=1 + GUARD_HOT=c8, helipad pose,
counters on: no speed claim), KIT (GDKX 10.0.26100.9661 via the contracts), TEST (through the lock), GUESS.

## 0. What run 110408 says over the WHOLE run (medians of the steady 3/4 of the lines; the brief's figures were one early line)

| figure (per frame) | median | p10..p90 | source line |
|---|---|---|---|
| frame | 41.2 ms at 5118 draws (prep 19.1, copies 9.8 ms / 24.0 MB) | 29.0..50.6 | frame line (counters on) |
| GUARD_HOT eligible hot blocks | 79 | 41..93 | `UMA-HOT-GATE-1 admission` |
| of them admitted / excluded `alias_rearm` / unaccounted | 0 / **68** / 0 | 0 / 12..89 / 0 | same |
| hot blocks re-armed through another view | 73.6 | 28.2..89.7 | `UMA-HOT-FIX-1 population` |
| aliased write faults | 101.6 | 59.7..159.7 | `guards' lock per frame` |
| aliased guards armed outside the lock | 26.8 blocks, 155.2 other views, **2.59 ms** (clocked) | 2.14..4.79 ms | same |
| guards' lock waits | 120 takes, 3.10 ms | 1.98..17.39 ms | same |
| refresh title->copy | 16.80 MB | 11.58..19.20 | census |
| of it cpu-only (all `window` copies, reservation "graphics flags, GPU no-access protection") | 11.55 MB: aside pass 6.45, draw.rs:3036 4.56 | | census consumers |
| cpu-only also shown at a noncoherent (GPU-visible) address | **10.14 MB** | 8.71..11.46 | census consumers |
| cpu-only from asks reaching the copy's end | 4.21 MB | 3.52..5.02 | census consumers |

So the 84/84 of the brief's sample is the early shape; over the run ~86% of the hot set (68 of 79) is excluded by the alias re-arm, and
~88% of the "cpu-only" refresh (10.1 of 11.6 MB) is a GPU no-access placeholder address whose physical page another view shows to the GPU.
Contract reading (KIT): MEM-A16 (one physical page, many addresses, same bytes), MEM-A15 (a view takes the reservation's protection), MEM-A17
(all mappings of one page share one cache attribute). "cpu-only" here is a property of the ADDRESS (0x801 placeholder reservation), not of
the bytes: the same bytes are GPU data through the noncoherent view. Two of our records disagree about one physical page because each keys
by address: the census class (by asked address) and the GPU consumer (by the other view).

## 1. Inventory: every structure that keys memory state by virtual address or view (CODE)

| structure | key | what it reconstructs about aliases on its own | physical identity? |
|---|---|---|---|
| `inplace::Views` (`VIEWS`, inplace.rs ~380) | `views`: address -> (len, section, offset); **`pages`: (section, offset of 64 KiB page) -> every address showing it**; `arch2_shared` | nothing: it IS the alias table, filled by the runtime's own map / unmap (`title_memory_view`, `views_gone`) | **YES: the physical-page record that exists. The base.** |
| `watch::Guards` (`protected`, `clean`, `aliased`, `arming`, `open_parts`) + bitmaps `PROTECTED`, `SOLE`, `PUBLISHED`, `OPENING` | virtual 64 KiB block | per asking: `elsewhere()` / `pages_of()` every time a block is covered (`cover`, `cover_armed`), per fault (`open_aliased_note`), per mapping (`views_mapped`) | no (asks `inplace` each time) |
| `watch::hot` (GUARD_HOT runs, fates, `decide`) | virtual block of the FAULTING view | none; so the hot run lives on view A while the asking is on view B (UMA-HOT-GATE-1: the gate) | no |
| `watch::backing::Backings` (ARCH-2 only) | `Key = (section, offset)`: per-part write generations, exposure per view, consumers, version | its own copy of the views per key (`join`, `cached_aliases`), built from `inplace::arch2_views` | **yes, but only with ARCH-2 on** (parked: +5-8 ms MEASURED, ARCH-PARKED-1) |
| `watch::epoch` (ARCH2-EPOCH snapshots) | virtual block | invalidated by `note_opened` per view | no |
| `Shadow` copies / windows / heap twin parts | title buffer address range (one copy per view address) | none: two views of one page = two copies, each refreshed on its own | no |
| `semcensus` classes + consumers | asked address; the views dimension asks `inplace::pages_of` + `memclass` per take | per take (64 KiB block), every view's class | partial (reads `inplace`) |
| `memclass` (class records) | reservation address ranges | none: class of the address's reservation (MEM-A15) | no (by design: the class is the reservation's) |
| `prot` arbiter holds | virtual page | none | no |
| HLE `xmem` `PHYSICAL` / page numbers (victory-hle) | title physical page numbers | the source of every view; feeds `inplace` | yes (HLE side) |
| ARCH-1 lease (`arch1_lease::view_mapped`), `arch1_section` | address + section | reads mappings at map time | partial |

Where two disagree or duplicate work for one physical page (CODE + MEASURED):
1. **GUARD_HOT vs cover**: hot run keyed by A (faults), the cover at B's asking re-arms A (`protect_alias` / `alias_note`): 68 of 79 hot
   blocks excluded, 155 other views armed per frame for 2.59 ms.
2. **OPEN_ONE_VIEW vs the other views' copies**: a fault on A opens A only and marks B not clean (`open_aliased_note`, `one`): B's next
   asking takes it whether or not B's copy already holds A's newest bytes.
3. **census class vs GPU consumer**: 10.1 MB/frame classed cpu-only at B are GPU data at the noncoherent view.
4. **copies per view**: one physical page shown at two addresses with a copy at each is refreshed twice (the "alias second copy", ARCH-PARKED-1
   item C; `refresh_from_writers` serves a part of it card-to-card under FAST).
5. **ARCH-2 Backings vs Guards**: two records of the same views when ARCH-2 is on (one keyed by Key, one by block).
Do not invent a subsystem: the record is `inplace::Views.pages` extended (section 3); `watch::backing`'s per-Key generations are the shape
of its modification state, but tied to the parked ARCH-2 mechanism, so they are not the base.

## 2. Count stage BUILT (`VICTORY_PHYS_RECORD=count`, default off; count only)

Module `crates/victory-gpu/src/physrec.rs`; hooks (each one `OnceLock` load when off; with the switch off every path is byte-identical):
- refresh take: `Shadow` card path and `Shadow::copy` (next to the census's `copied_up`, so each take once), clocked to the end of the take (Drop);
- epoch sources: `watch::note_opened` (every guarded opening: fault, told writer, kernel), `watch::guard_hold` when the whole range is held
  (a writable interval ends), `watch::kernel_written` (+ the low-private path; write-watch reports), `watch::title_memory_written` (told writes);
- alias re-arms: `protect_alias` (made read-only at once, clocked) and `alias_note` (left to the arming); stale marks: `open_aliased_note` under
  OPEN_ONE_VIEW (other views left protected but not clean);
- identity: new `inplace::backing_of(page)` -> ((section, offset), every address showing it); a page no view shows is its own backing (`Virt`).

Record per backing: an EPOCH (incremented at each source above), per copy the epoch its last take saw, this frame's takes (epoch, view, copy).
A title write between two takes moves the epoch, so the two takes are two necessary snapshots (the user's ARCH-5 requirement), not a duplicate.

The line (one per report, after the census lines): `physical-backing record (VICTORY_PHYS_RECORD=count, count only; PHYS-RECORD-1) per frame:
positive control FOUND (planted 4, found 4); hooks since start [takes, openings, re-arms, write-watch reports, told writes, alias re-arms] ...;
refresh takes N (X MB, Y ms clocked); by modification state [...] (unaccounted 0.000); within the frame at the backing's epoch [...]
(unaccounted 0.000); backings touched, views per backing [1, 2, 3-4, 5-8, 9-64, >64]; class disagreements between aliases: backings, MB taken
under them, top pairs [asked <class> / others <classes> MB]; views re-armed by another view's asking: at once N (ms), left to the arming N;
other views marked stale by a write through one view N; epoch marks N; backings kept N`.

Categories (admission-breakdown rule: every byte of every take in exactly one per dimension; `unaccounted` printed, must be 0.000):
- modification state: (a) a view of the backing writable at the take (no observer can say unchanged: never counted redundant; vacuous-zero
  rule), (b) more views than looked at (>64), (c) first take by this copy, (d) changed since this copy's last take (new epoch),
  (e) **UNCHANGED since this copy's last take, page at 2+ addresses** (alias-caused re-take: the work a shared record removes),
  (f) unchanged, one address (other bookkeeping);
- within the frame: writable/unlooked, first at this epoch, **again at the same epoch through ANOTHER view** (duplicate copy of one
  snapshot), again same view another copy, again same copy.
Ms: each take is clocked (count mode only) and its time split by bytes over its 64 KiB blocks; the re-arm made at once is clocked. Existing
clocks to read beside it: `aliased guards ... (N other views, X ms)` and the guards' lock waits (`guards' lock per frame`).

Conservative directions (stated): a re-arm right after a take moves the epoch, so the next take reads "changed" (under-counts redundancy,
never over-counts); a take with any view writable is never "unchanged"; an open take records nothing, so nothing later is called redundant
against it.

### Tests (TEST, targeted through the lock; NOT check.py)
`cargo test -p victory-gpu --lib -- physrec:: semcensus:: watch::tests::admission --test-threads=1`: **`test result: ok. 24 passed; 0 failed; 1 ignored`** (6 physrec + 16 semcensus + 2 admission; the ignored one is UMA-HOT-GATE-1's reachability test, failing by design), log `Wogsphys-record-1-tests.log`, no warning in the new code. Mutation runs NOT made (the must-fail asserts are named below; a mutation pass is owed to the reviewer).
- `a_write_between_two_takes_makes_two_snapshots_not_a_duplicate`: MUST FAIL if the record were a dirty bit (the user's ARCH-5 case).
- `a_writable_view_is_never_counted_redundant`: MUST FAIL if an open backing reads as unchanged (vacuous zero).
- `unchanged_retakes_split_by_aliasing_and_every_byte_is_in_one_category`: sums equal the total; aliased vs single split.
- `the_positive_control_finds_every_planted_category` (the same planted case runs at every report and prints FOUND / MISSED).
- `a_bump_on_an_untaken_backing_keeps_no_record`, `the_line_is_off_by_default_and_reports_with_the_switch`.
Not tested: the hooks' wiring end to end in the game (needs the run); the hooks' cost with the switch on (count mode adds a mutex take per
take block and per epoch mark, plus `memclass` per alias once per backing per frame: GUESS 0.5-2 ms of summed CPU; never a speed arm).

## 3. Design (paper; to refute before any build): the shared physical-backing record

**Base**: `inplace::Views.pages` already maps (section, page offset) -> every address. Extend its value from `Vec<usize>` to a record
(GUESS ~40 lines in inplace + the readers):
```
Backing { views: Vec<usize>,                 // every alias (as today)
          epoch: AtomicU64,                  // modification epoch (sources: section 2's hooks, moved from count to record)
          open_views: u8,                    // views writable now (guard state per view stays in watch)
          cpu: ConsumerSet, gpu: ConsumerSet,// copies (shadow ids) holding it; GPU-visible views (class != cpu-only, bound as GPU view)
          route: Route }                     // selected by ARCH-4 + profitability, read by every mechanism
```
Consumers of the record, each stops reconstructing aliases:
- **GUARD_HOT `decide`**: the hot run is keyed by backing, not by faulting view, so B's asking finds A's run (closes the UMA-HOT-GATE-1 gate
  without the 250-400-line alias bypass of that note: `decide(backing)` sees the run, the bypass applies to the backing, and the re-arm of A
  through B is skipped when the backing is admitted). Its admission line keeps its categories; `alias_rearm` should fall toward 0 for
  admitted backings and the new category is per backing.
- **cover / open_aliased_note**: "is B clean" becomes "has B's copy taken the backing at its current epoch": a fault on A moves the epoch;
  B is re-taken only when its copy's epoch is older (removes category (e) above). The protection calls stay per virtual mapping (the user:
  they do not disappear): every writable view of a guarded backing is still made read-only (WT-A1/WT-A9 tracking needs the fault at every
  view), but the decision to re-arm, the clean bits and the alias lists are read from one record.
- **census / ARCH-4 route selection**: class per backing = the most GPU-visible class among its views (MEM-A16 + MEM-A15); "cpu-only" only
  when no view is GPU-visible (ARCH4-CONSUMERS-1's case-1 condition becomes one field).
- **copies (ARCH-5 input)**: one take per (backing, epoch) and frame; a second copy at another view at the same epoch is served from the
  first copy (card-to-card where layout-compatible, LD-A23 gate of `refresh_from_writers`) or from the same staging bytes. ARCH-5 gets
  "which transfers exist, for which backing, in which epoch" from the record: transfers with the same (backing, epoch) may be coalesced;
  different epochs are distinct versions and must not be (the must-fail test above is the contract test for that rule). This note does NOT
  build batching (ARCH-5's).

### Contract map (rule -> what the record does -> status)
| rule | record | status |
|---|---|---|
| MEM-A16 (one page, many addresses, same bytes) | identity = physical page; a write at any view moves the one epoch | KEPT (its premise) |
| MEM-A15 (view takes the reservation's protection) | class per view stays the reservation's; the backing's route class is derived | KEPT; note: xmem.rs maps views read-write (ARCH-PARKED-1 item C: VIOLATES today, unchanged here) |
| MEM-A17 (one cache attribute per page) | route per backing, not per view, is consistent with it | KEPT |
| WT-A1 (title writes any time, no wait) | protection stays per view; nothing new blocks a write | KEPT |
| WT-A19 / CP-A25 (writes before submit are seen) | a re-take is skipped only when the copy holds the backing's current epoch; every opening moves the epoch before the bytes can change | KEPT if every write path moves the epoch: the count stage's hook list is the inventory to refute (a missed path = lost write). Test to name before build: a fault at A, ask at B, B's copy must be re-taken |
| CP-A2 (read moment) | unchanged | SILENT (no change) |
| route choice | ours | SILENT (host-side; no title-visible change) |
Stricter design rule of ours: a take is skipped only on a closed backing with a known epoch (open = take).

### Route table (cost per frame against plain COPY; numbers that exist are MEASURED, the rest come from the count run)
| population | valid routes | cost today (MEASURED where marked) | with the record | chosen |
|---|---|---|---|---|
| alias re-arms (other views armed by another's asking) | per-view protection (required) | 2.59 ms (155 views/frame, clocked, outside the lock) + share of 3.10 ms lock waits | re-arm only views of backings that are not admitted; protection calls stay | record, if the count shows the re-arms are mostly on admitted-able backings |
| unchanged re-takes of aliased backings (category e) | skip (epoch), plain copy | count run: (e) MB + ms | 0 | record if (e) ms is large |
| same-epoch second copy through another view (B dup) | card-to-card (LD-A23 gate), staging reuse, plain copy | count run | one take + one GPU copy | ARCH-5 executes; record identifies |
| cpu-only class at a GPU-visible page (10.1 MB) | plain copy (it is GPU data) | in the copies' 9.8 ms | classed GPU data; route by ARCH-4 | reclassify only (no saving claimed) |
Which side it moves: all of these are submitting-thread / asking CPU work, so they move "card fed late" (CPU wall), not card busy. Claims are
wall ms on the asking threads (the take clock and the alias clock are per-call wall on the thread that runs them, summed over threads; the
frame-level effect needs the run's frame ms against FAST at the helipad).

### What justifies building the mechanism, what parks it
- **Build** (GUARD_HOT decide by backing + epoch-based clean): if the count run shows category (e) + "again at the same epoch through
  another view" + the alias re-arm clocks together >= **2.6 ms/frame** of clocked wall on the asking/submitting threads (the 12-06 launch
  noise: below it a frame-time A/B cannot show the gain) AND (e) + duplicates are on closed backings (not the "writable" category).
- **Build only the consumer that pays** if one share alone is >= 1.5 ms (e.g. the re-arms: GUARD_HOT by backing, no copy changes).
- **Park** (I_Lim: economics under the current implementation, class 4) if the total is < 1 ms/frame or the "writable at the take" category
  holds most bytes (no observer can say unchanged; the record could then only help after a finer write observer, ARCH-PARKED-1 D2).

## 4. Limits (labelled)
- I_Lim: the epoch moves on openings and re-arms of guarded views, write-watch reports and told writes. A writable view's writes between
  those marks are not individually seen; the count treats such a backing as open (no redundancy claimed).
- U_Lim: whether every title-memory write path reaches one of the four hooks (the record's correctness premise, WT-A19). Paths known not to:
  prot.rs's own re-protections (lease release, PROT_LAZY idle repair) bypass `guard_hold` (UMA-HOT-GATE-1 limits); they would only make
  a missed close is NOT automatically conservative (a writable interval that ends unseen, with no opening seen either, could let a later
  take read "unchanged"). Swept (CODE, `Kind::Guard` callers): outside `guard_hold` only the ARCH-2 part paths (watch.rs part re-arm
  ~6537, part restore ~7799) re-hold a guard; the count therefore reports every take as "writable" when ARCH-2 is on (no claim there).
  Not swept: prot.rs-internal re-protections and PROT_LAZY's idle read-only / wake. Before any build: prove they never open a PROTECTED
  title block without `note_opened`, or hook them.
- I_Lim: 64 KiB granularity (one block = one backing page).
- U_Lim: count-mode overhead (mutex per block-take) not measured; the count run's own frame ms is not a speed number.
- H_Lim: none claimed.

## 5. What MAX's count run must read (FAST + VICTORY_PHYS_RECORD=count [+ SEM_CENSUS=1 + GUARD_HOT=c8 to compare], helipad, 60 s)
1. `positive control FOUND (planted 4, found 4)`; both `(unaccounted 0.000)`.
2. hooks since start: takes > 0, openings > 0, re-arms > 0, alias re-arms > 0 (a 0 = the hook is not reached: the line is void for it).
3. by modification state: MB + ms of "UNCHANGED ..., page shown at 2+ addresses" and "writable at the take"; within the frame: MB + ms of
   "AGAIN at the same epoch through ANOTHER view".
4. views per backing histogram; class disagreements top pairs (expected: asked cpu-only / others noncoherent ~10 MB, as the census).
5. re-arms: at once N (ms) + left to the arming N; next to `aliased guards ... (N other views, X ms)` of the same report.
6. Sum (e) ms + duplicate ms + re-arm ms -> section 3's threshold (2.6 / 1.5 / 1.0 ms).

## Sources used
graphify-code (inplace Views / pages_of / title_memory_view nodes; then the worktree for current lines, as the snapshot predates the
census and GUARD_HOT commits); graphify-notes (section-holder refutes, MAX-FREEZE-LOCK PHYSICAL lock) + ARCH-PARKED-1 items C / D1 read
directly; contracts W\docs\contracts (MEM-A15/A16/A17, WT-A1, WT-A19, CP-A2, CP-A25) for the kit's word (kit 10.0.26100.9661 via the
contracts' citations; the kit graph not queried: no new title-visible question beyond those rules). Exa: not used (no driver or D3D12
behaviour in question; the whole matter is our own bookkeeping and the console memory contract).
