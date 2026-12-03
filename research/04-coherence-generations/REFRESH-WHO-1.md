# REFRESH-WHO-1: who made the 64 KiB-only marks behind the unchanged refresh reads

Worktree `build-count-batch`, branch `max/count-batch`, base for the gate 92670e84d, started from 08b35f3eb (REFRESH-WHY).
Count only, off by default, no new environment variable, no game run, no push, no merge. Every cargo went through `tools\lock.cmd` (owner REFRESH-WHO), one at a time, each after checking that no game ran and no GAME-LOCK / BUILD-HOLD existed; C: stayed above 37 GB.

The question (run 20261203-110231, exe 08b35f3eb, 48 frames at 3458-3826 draws, still camera): of 53.13 MB a frame read unchanged, 21.86 were `64 KiB mark only, nothing in the 64 KiB changed (proxy)` and 7.55 `64 KiB mark only, a sibling 4 KiB changed (proxy: coarse)`, 29.4 MB a frame under 64 KiB-only marks. Which source made those whole-page marks?

Correction to REFRESH-WHY-1.md (a dated line was added there, nothing rewritten): `VICTORY_WROTE_PARTS` is 0 only as the exe's own default. The release launcher sets it to 1 (release_defaults.rs:85) and the run's env.txt and log show `wrote_parts=1`. Our own writes were already marked by 4 KiB in that run, so the 29.4 MB is not explained by `wrote_parts`. The new count shows it directly: "our write, wrote_parts off" must read ~0 in a launcher run.

## Commits

| change | SHA | subject |
|---|---|---|
| 1 | `49d39ed2f` | refresh: say which source made each whole-page (64 KiB) mark behind the unchanged reads under a 64 KiB mark alone (...), summing to each proxy, in the count arm only |

Gate on the final head, quoted:

```
- 11:51 CHECK build-count-batch 49d39ed2f vs base 92670e84d: hostpoolcount 36/0; injector_admission 8/0; unified_back 6/0; keep_left 0/0 (NO TESTS RAN); shadow 148/0; inplace 15/0; menu 150/1 (1 known); replan 23/0; lock 175/0; ladder 13/0; smoke 336/0; firstread 0/0 (NO TESTS RAN); foxcopyup 4/0; cpuonly_count 0/0 (NO TESTS RAN); heap_probe 0/0 (NO TESTS RAN); blockcount 63/0; readcensus 14/0; memclass 7/0; lowroom 0/0 (NO TESTS RAN); refreshclass 42/0; NO NEW FAILURES; log check-logs\20261203-114744-build-count-batch.log
```

The five NO TESTS RAN groups are modules this branch does not have (no observation, not passes). The menu failure is the known base failure (no environment variable was added).
A first gate at 11:47 on 07c7ce160 (log `check-logs\20261203-114150-build-count-batch.log`) had one new failure, `holdpages::tests::contract_count_s4_writer_census`: the writer census pin counts every call of `watch::wrote` / `watch::writing` / `landed_beside` by file, and the new rig tests in shadow.rs call them (3, 1 and 1 test-only calls). The pin's list was extended for shadow.rs with a comment (holdpages/tests.rs), amended into the one commit (now 49d39ed2f); the re-gate above is clean. That pin is itself the must-fail for an unlisted writer.

Release exe at the final head (tree clean, built 11:51 through the lock, `cargo build --release -p victory`):
`W\build-count-batch\target\release\victory.exe`, 15,388,160 B, SHA256 `A1A58E1032A2ED3F12620EAF4DAC507FEFF2AFA1F0FD595255D4205010B8B332`. Make a fresh byte copy for the run.

## Every site that can leave a page marked whole (file:line at the final head)

A "64 KiB mark only" read is a part of a page that was taken before, written since, and has no 4 KiB mark of its own. In the map journal (the default, `written_epochs` 0) that is a page with no parts entry; in the table (`written_epochs` 1) a part whose own number is not after the take while the page's whole-page number is. Both come only from a note that names all 16 parts or from a note made with parts not kept. Every such note goes through one of two functions, which is where the source is kept:

| funnel | where |
|---|---|
| `Journal::note` (map): a WHOLE note, or any note with `VICTORY_PAGE_PARTS=0`, removes the page's parts entry | watch.rs:60-66 (`whole_noted` at :65) |
| `epochs_note` (table): a WHOLE note sets the page's whole-page number | watch.rs:151-158 (new; replaces the seven direct `EPOCHS.note` calls) |

The call sites, each with the source it now names (a scope set around its notes):

| # | site | when its note is whole | source named | where |
|---|---|---|---|---|
| 1 | guard answer (view memory) | always: every block it reports is noted `(p, WHOLE)` | per block, why the guard reported it (sub-sources below) | watch.rs:2132 (the WHOLE), :2167-2172 (scope), `guard` :4728 (tags :4917-4926) |
| 2 | kernel write watch via `writes_with` | the kernel's 4 KiB bits fold to all 16 (:863) | kernel write watch, all 16 | watch.rs:2170 |
| 3 | kernel, reservation walk (`walk_reservation`) | same | same | watch.rs:1262 |
| 4 | kernel, `ask_ahead` / `ask_more` / `ask_rest` (submission askings) | same | same | watch.rs:1147, :1422, :1710 |
| 5 | our write `wrote` (and its other addresses) | `wrote_parts` off, or the write meets all 16 parts (`parts_met` :1968) | "our write, wrote_parts off" / "our write over all 16" | watch.rs:1914 (map), :1938 (table) |
| 6 | owner-told write `owner_wrote` | the write covers all 16 parts (:545) | owner-told write over all 16 | watch.rs:541 |
| 7 | landing beside the guard, its blocks (`note_landed`) | all 16 4 KiB of the block landed | landing beside, all 16 | watch.rs:4521 (map), :4549 (table) |
| 8 | landing beside, the same page at another address | always WHOLE, whatever parts landed | landing beside, the page at another address | watch.rs:4526/:4528, :4555/:4557 |
| 9 | any note with page parts off (`parts_on` :52) | always | page parts not kept | decided in `whole_noted` (refreshclass.rs:614) from the note's own parts |
| 10 | mode change of `written_epochs` (`epochs_follow`) | the map rebuild leaves out a parts entry whose parts all equal the last note; `EPOCHS.put` | no source kept: "unknown" | watch.rs:360-378 (map rebuild :366-371, `EPOCHS.put` :378) |
| - | "pages with no parts entry" (REFRESH-WHY's candidate) | not a source of its own: `parts_since` answers WHOLE for no entry (:86-91), and an entry is missing only after a whole note (:63), a mode change (row 10), or for a page never noted, which is not stale for a copy that took it | - | - |

Not journal marks (left alone): `Tracked::take_with` (`VICTORY_TAKE_PARTS`, a consumer of the parts), the ring book's live pages (`VICTORY_RING_BOOK`, off).

The guard's sub-sources (row 1). The guard reports a block written when it is not clean (watch.rs:4873-4886). Why it is not clean is recorded, in the count arm only, per block in `Guards::why_open` (a new field, empty and untouched with the count off):

| sub-source (log name) | recorded where |
|---|---|
| `guard: a title write opened it (fault)` | `Guards::opened` (watch.rs:3502, tag :3524): the fault handler (:8060), `opened_for_writing` (:2878, the title-store path), the unlocked opening's settle (:6258) |
| `guard: a title store put beside the guard` | at the report: the block's BESIDE bit or its put in flight (`titlewrite` stores; off unless `VICTORY_COPY_BESIDE`/`VICTORY_STORE_BESIDE`) |
| `guard: opened for a write of ours or the kernel's` | the opening's cause scope in `writing` (:6879), `kernel_writing` (:6930), `title_memory_written` (:7054); recorded by `unguard` (:6820) |
| `guard: opened another way (another view, a mapping change)` | the default cause of an opening: the other views of an opened page (`open` :5791, `open_aliased_note` :6519/:6525, `unguard`), and every block of a range whose mapping changes (`title_memory_changed` :7860-7869, which also stops an old view's note standing for a new view at the same address) |
| `guard: being armed by another asking` | at the report: `port_guard` skip and the block being armed |
| `guard: reported before, no opening since (rest, left alone, not re-armed)` | the report itself marks the block reported (:4923); a later report with no opening between is this (resting after a fault, left to the kernel, could not be made read-only, or made unclean by a path that records nothing) |
| `guard: never opened nor reported before (first asking)` | nothing recorded for the block since the count began |

Order at the report (refreshclass.rs:595, `guard_source`): beside or in flight first, then being armed, then the recorded opening, else first asking.

## How the source is carried

- Kept: `whole_noted(page, now, all)` (refreshclass.rs:614) stores `(asking number, source)` for the page in `WHOLE_BY` (refreshclass.rs:608, a leaf `Mutex<BTreeMap>`), the larger number staying. The source is the calling thread's scope (`source_scope`, :568; the guard's per-block list under `guard_scope`, :574), or `page parts not kept` when the note named fewer than 16 parts, or `a whole note with no source named` when no scope is set (a site not wired; expected zero).
- Looked up: `parts_written_marked` (watch.rs:118), already the count arm's single look at the journal, now also takes the number of the page's whole mark where a part is read under it alone (map: the page's last note, `written[page]`, which is that whole note since the entry is gone; table: `Table::whole_mark`, epochs.rs:345) and asks `whole_sources` (refreshclass.rs:641) for the source kept at exactly that number. Any other number, or none kept, is `unknown`. In the map the look happens under the same journal read lock, so no note can come between.
- Carried: `Marks` pages are now `(page, own 4 KiB marks, source)` (shadow.rs:8279-8282); `Runs::push` takes the source of the page under a `64 KiB mark only` read (`source_at`, refreshclass.rs:463) and joins runs only under the same source; `note_src` (refreshclass.rs:705) adds the bytes to `SRC_BYTES[sibling|quiet][source]` (:676).

## What MAX reads at the shop

Settings: `VICTORY_READ_CENSUS=1`, `VICTORY_READER_CLASS=1` (no new variable). Exe: the release exe above (fresh byte copy).
Log: `victory_gpu::host` at info, the line starting `read census per frame (VICTORY_READ_CENSUS=1)`. Search `[by source:` (twice, right after each 64 KiB-only reason) and `[64 KiB mark only, both proxies, by source:` (right after the `[unchanged by reason: ...]` bracket).

Shape:
```
... | 64 KiB mark only, a sibling 4 KiB changed (proxy: coarse) B (n judged) [by source: guard: a title write opened it (fault) x (n judged) | guard: a title store put beside the guard x | guard: opened for a write of ours or the kernel's x | guard: opened another way (another view, a mapping change) x | guard: being armed by another asking x | guard: reported before, no opening since (rest, left alone, not re-armed) x | guard: never opened nor reported before (first asking) x | kernel write watch, all 16 x 4 KiB written x | our write, wrote_parts off x | our write over all 16 x 4 KiB x | owner-told write over all 16 x 4 KiB x | landing beside, all 16 x 4 KiB x | landing beside, the page at another address x | page parts not kept (VICTORY_PAGE_PARTS=0) x | a whole note with no source named (unwired site) x | unknown (no source kept at the mark's number) x; the sources sum to B] | 64 KiB mark only, nothing in the 64 KiB changed (proxy) C (..) [by source: ...; the sources sum to C] | ... ; 4 KiB write tracking would still read ...] [64 KiB mark only, both proxies, by source: ...; the sources sum to B+C]
```
A non-zero source prints `name X.XX (n judged)`; a zero one `name 0.00` (a real zero: the parent's reads were all looked up). A zero parent prints `[by source: nothing to split (the figure is zero)]`.

Read in this order: (1) each `the sources sum to` equals its parent figure (by construction; the unit rig asserts it after every driven step); (2) `a whole note with no source named` ~0 (else a site is unwired) and `unknown` small (else marks are made with the count off or raced); (3) the largest sources, then the table below for whether a 4 KiB signal could exist for each.

## Per source: could a 4 KiB signal exist?

| source | 4 KiB signal in principle? | class and reason (file:line) |
|---|---|---|
| guard: title write (fault) | yes, with 4 KiB guards, at the cost of more faults | I_Lim. The OS protects per 4 KiB page (the kernel page, watch.rs:38), but the guard protects and opens whole 64 KiB blocks (`BLOCK = PAGE`, :2342; `VirtualProtect(block * BLOCK, BLOCK, ...)` :6847). The fault gives the exact address (:7938), yet after the open the whole block is writable and later stores into it are unseen, so a mask of the faulted 4 KiB alone would lose writes: not safe. Guarding per 4 KiB would make each written 4 KiB fault once (up to 16 faults where 1 now) and add protection changes; cost unmeasured |
| guard: title store beside | yes, cheaply | I_Lim. Every store is put beside the guard with its exact address (titlewrite.rs:340/:488/:511 to `put_beside` watch.rs:2758) and the block stays read-only, so every store is seen; only a block bit (BESIDE) is kept. Off in the launcher's config |
| guard: our or the kernel's write | not from the write's range alone | I_Lim. The range is exact (`writing` :6872, `kernel_writing` :6925, `title_memory_written` :7019), but the block is opened (made writable) for it and stays so until the next asking, so title stores in between are unseen; a safe 4 KiB mark needs the write to go in beside the guard without opening it, as landings already do (`landed_beside` :4459, which notes exact 4 KiB parts) |
| guard: opened another way | partly | A mapping change gives new contents with no write signal at all: whole is the right answer (U_Lim: no finer signal is known for a remap). Another view of an opened page: as the opening's own cause |
| guard: being armed by another asking | no (conservative report) | I_Lim: told written so as not to wait for the other asking; waiting would remove it |
| guard: reported again, no opening since | no, while the block stays writable | I_Lim: resting after a fault (`rest` :3371, `VICTORY_GUARD_REST`), left to the kernel or a mapping change, or not re-armable: writes while writable are unseen; 4 KiB guards or a shorter rest change it, at their costs |
| guard: first asking | no | Never read-only before: there is no signal at all; whole is correct |
| kernel write watch, all 16 | the signal is already 4 KiB and says all 16 were written | Write-watch bits are per 4 KiB page (watch.rs:805, fold :863). Not a granularity loss at 4 KiB: unchanged bytes here are same-value title writes. Finer than 4 KiB from write watch: H_Lim (page-granular dirty bits) |
| our write, wrote_parts off | yes, exists | the live switch `wrote_parts` (`parts_met` :1968); on in the launcher, so expected ~0 |
| our write / owner-told / landing over all 16 | already 4 KiB: all 16 written | genuinely whole at 4 KiB (the byte ranges are exact: :545, :1968, :4459) |
| landing beside, the page at another address | yes, cheaply | I_Lim. The landed 4 KiB pages are known (:4481-4488 build the blocks' masks) but the other addresses are noted WHOLE (:4528/:4557); applying the same mask there is what `wrote` does for its other addresses (:1923) |
| page parts not kept | yes, exists | `VICTORY_PAGE_PARTS` (default on) |
| unknown / no source named | - | not attributable (see below) |

## What it cannot distinguish (and so does not claim)

1. Only the last whole mark of a page is attributed. Two whole marks after the copy's take from different sources show as the later one (that one alone makes the page whole anyway).
2. `guard: opened another way` lumps the other views of an opened page with mapping changes. `guard: reported before, no opening since` includes paths that make a block unclean and record nothing (an arming disturbed, a cover that failed, `protect_here`), beside rests and blocks left alone.
3. The proxies stay proxies (REFRESH-WHY): a source tells who made the mark, not whether a 4 KiB signal would have avoided the read (a same-value write under a real 4 KiB mark would still be read).
4. The map's blur stays: a whole mark followed by a 4 KiB note counts as a 4 KiB mark (REFRESH-WHY point 1), so its source is not looked up.
5. A mark made with the count off, raced (a table note whose source lands after the read), or moved by a `written_epochs` change is `unknown`.

## Must-fail (each single-change plant failed the named tests; tree restored after each and checked clean)

Script: one replacement, `cargo test -p victory-gpu --lib refreshclass -- --test-threads=1` through the lock, `git checkout` of the file, tree checked clean.

| plant | failed |
|---|---|
| P1 a fault's opening not told as the title's (`Guards::opened` records "another way") | 2: `shadow::..::refreshclass_who_the_guard_through_the_refresh`, `watch::tests::refreshclass_who_the_guard_again_and_another_view` |
| P2 `writing` names no cause for its opening | 1: `..who_the_guard_through_the_refresh` |
| P3 a report does not mark the block reported | 1: `..who_the_guard_again_and_another_view` |
| P4 `unguard` records no opening | 1: `..who_the_guard_through_the_refresh` (the alias test still passes: the other view's opening went through `open`'s one-view branch, which records it itself) |
| P5 the guard's notes not under its per-block sources (named kernel) | 2: `..who_the_guard_through_the_refresh`, `..who_the_guard_again_and_another_view` |
| P6 the kernel's notes in `writes_with` name no source | 1: `..who_the_kernels_whole_page_through_the_refresh` |
| P7 `owner_wrote` names no source | 2: `..who_the_table_keeps_the_source_too`, `..why_a_64k_mark_and_a_4k_mark_through_the_refresh` |
| P8 `wrote` does not tell `wrote_parts` off from on | 1: `..who_our_writes_through_the_refresh` |
| P9 a landing's blocks named as "the other address" | 1: `..who_a_landing_beside_through_the_refresh` |
| P10 the look-up ignores the mark's number | 2: `refreshclass::..::refreshclass_who_a_whole_note_keeps_its_source_by_number`, `..who_a_mark_made_with_the_count_off_is_unknown` |
| P11 a source kept with the count off | 3: `..who_a_whole_note_keeps_its_source_by_number`, `..who_a_mark_made_with_the_count_off_is_unknown`, `..who_the_guard_again_and_another_view` |
| P12 runs join across a change of source | 1: `..who_runs_split_by_source` |
| P13 the reason carries no split by source on the line | 1: `..who_the_line_by_source` |
| P14 the table's notes keep no source (`epochs_note`) | 1: `..who_the_table_keeps_the_source_too` |
| P15 the guard's first asking told as "reported again" | 2: `..who_the_guard_source`, `..who_the_guard_through_the_refresh` |
| P16 parts not kept told as the scope's source | 1: `..who_a_whole_note_keeps_its_source_by_number` |

Not covered by a must-fail: the mapping-change retag in `title_memory_changed` (the tests only use it to clear old notes), the beside / arming / other-address sources (not driven, above).

## Tests (11 new, 3 extended, plus the sum check in `Rig::buckets`; the refreshclass group is 42/0)

| test | source(s) | drives |
|---|---|---|
| `shadow::..::refreshclass_who_the_guard_through_the_refresh` | guard first asking, title fault, our write | `update_free` over a pagefile view: the real guard, the real fault handler, `writing`, `copy_stale`, the compare |
| `watch::tests::refreshclass_who_the_guard_again_and_another_view` | guard reported again (rest), opened another way (a store through the other view), the title's at the view written; count off keeps nothing | `writes` of two views of one section, the real handler |
| `shadow::..::refreshclass_who_the_kernels_whole_page_through_the_refresh` | kernel all 16 (and a 4 KiB mark beside it) | `update_free` over write-watched memory |
| `shadow::..::refreshclass_who_our_writes_through_the_refresh` | our write wrote_parts off / over all 16 / small | `ask_once`, `wrote`, `update_free` over write-watched memory |
| `shadow::..::refreshclass_who_a_landing_beside_through_the_refresh` | landing beside, all 16 | `landed_beside`, `update_free` over owned memory |
| `shadow::..::refreshclass_why_a_64k_mark_and_a_4k_mark_through_the_refresh` (extended), `..why_the_card_compare..`, `..wide_take` (sums) | owner-told over all 16 | `owner_wrote`, `update_free` |
| `shadow::..::refreshclass_who_the_table_keeps_the_source_too` | owner-told, with the notes in the table | `written_epochs` 1, `owner_wrote`, `update_free` |
| `shadow::..::refreshclass_who_a_mark_made_with_the_count_off_is_unknown` | unknown | a mark made with the count off, read with it on |
| `refreshclass::..::refreshclass_who_a_whole_note_keeps_its_source_by_number` | kept by number; parts not kept; no source named; guard per block; count off keeps nothing | `whole_noted`, `whole_sources`, `guard_scope` |
| `refreshclass::..::refreshclass_who_the_guard_source` | guard order (beside, arming) | `guard_source` (the two not driven) |
| `refreshclass::..::refreshclass_who_runs_split_by_source`, `..why_judge_takes_a_page_together` (extended) | runs and pages by source | `judge`, `Runs` |
| `refreshclass::..::refreshclass_who_the_line_by_source` | the line | `outcome_text` |
| `Rig::buckets` (every driven step of every rig test) | - | asserts each proxy's sources sum to it |

Not driven (a pin or a pure unit only): `guard: a title store put beside the guard` (needs the store emulation's instruction decoding), `guard: being armed by another asking` (needs a concurrent asking arming outside the lock), `landing beside, the page at another address` (needs aliased views and a landing), `page parts not kept` (a launch switch read once; `whole_noted`'s branch is unit-tested), the mapping-change retag in `title_memory_changed`.

## Cost

- OFF (either switch off): per whole note one `classify_on()` look (two `OnceLock` loads) in `Journal::note` / `epochs_note`; one in `guard`, `unguard`/`note_opened`, `Guards::opened`, `title_memory_changed`, and per source scope (which then sets nothing). The `Guards` struct has one more `HashMap` field, empty and never touched (no allocation); the thread-locals are const-initialised and untouched; `WHOLE_BY` is never locked. No lock, allocation or kernel call is added. The switches are read when the fault handler is installed (watch.rs:8117), so the first look is never inside the handler. `refreshclass_why_off_makes_no_reasons_and_takes_the_same` still asserts the same bytes taken on and off.
- ON (count arm): one leaf lock (`WHOLE_BY`) and a BTreeMap insert per whole note, taken under the journal's write lock in the map (nothing is ever taken under it); one more lock of it per `copy_stale`; a HashMap insert per opening and per reported block under the guards' lock (in the fault handler too, where `opened` already inserts into a HashMap); a Vec push per reported block; a walk of min(range, entries) per mapping change. Memory: one entry per page ever noted whole and one per block ever opened or reported (title memory is ~10^5 pages: a few MB each), never trimmed while the count runs. `unchanged (n judged)` counts runs, which now split by source too, so n is higher than in REFRESH-WHY. Read ms a frame from a run without `VICTORY_READER_CLASS`, as before.

## What the run will and will not tell

Will: for each of the two 64 KiB-only proxies and for both together, how many MB a frame sit under a whole mark made by each source, summing exactly to the figure; in particular how much is the guard's (and why: the title's fault, our writes' openings, beside stores, rests, first askings, mapping changes), how much the kernel's genuine all-16 answers, and that `wrote_parts` is ~0.
Will not: whether a 4 KiB signal would have avoided those reads (still a proxy); which consumer needed them; the split inside "opened another way" and "reported again"; the sources of reads under 4 KiB marks (not looked up, already 4 KiB).
