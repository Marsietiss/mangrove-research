# READ-CENSUS-REVIEW-1: independent review of VICTORY_READ_CENSUS

Documents only: no build, no cargo, no game run, no commit, no push, no subagent.

- Review target: `build-ringbook`, `max/ringbook`, diff `a8de06b58..ab93ada59`
  (one commit, "read census: record our own title memory reads for the home
  placement"). Files: `crates/victory-gpu/src/{readcensus.rs (new, 378),
  host.rs (+12), texture.rs (+3), memclass.rs (+21), home.rs (+40), lib.rs (+4)}`.
- Read: `READ-CENSUS-1.md`, `HOMES-2.md`, `HOMES-2-REVIEW-1.md` (found while
  reading, for cross-check only), the diff and the whole new `readcensus.rs`,
  `host::read_into` / `host::copy_mapped` / `host::read` / `read_there`,
  `texture::Staging` refresh, `memclass` (`title_memory_protection`,
  `_freed`, `pieces`, `read_blocks_for`, `parse_read_blocks`, `read_census`),
  `home::{classify,wanted}`, `shadow::lookup_with` and the `Shadow::data`
  readers, `hle xmem` reservation and alias paths.
- Tools: `graphify-code` (readers of a copy, `Shadow`/`Staging`/host read
  paths; the snapshot is older than this diff, so every line below was
  re-found in the worktree), `graphify-notes` (READCOUNT-1, HOMES, zero-copy
  notes), `graphify-kit` (host reads of GPU upload memory, write-combined
  memory, barriers). The kit returns no rule on host reads/residency: KIT is
  silent here, as `READ-CENSUS-1.md` says; this is a host limit (I_Lim), not a
  console rule. No kit text is copied. **Exa is NOT connected** in this
  session: no web evidence was used, and nothing here needed it.
- **The worktree is dirty while I reviewed**: `crates/victory-gpu/src/memclass.rs`
  has an uncommitted +11 line change (a `learned_any_read()` check in
  `read_census`, citing `HOMES-2-REVIEW-1 P0-2`). It is outside the brief's diff
  and is reviewed separately as P0-2 below. I did not touch it.

Labels: CODE (read in this tree), DERIVED, GUESS, I_Lim. Nothing here is
MEASURED: no run was made for this review.

## Verdict

**RUN WITH CHANGES**, for a **count-only** run (`VICTORY_READ_CENSUS=1` +
`VICTORY_HOME_REBAR=1` + the ring book), not as an A/B and not as a lever
measurement.

- No safety P0 in the diff: nothing moves, no protection is changed, a
  non-Clear verdict falls back to the old copy path, and the off path is
  semantics-identical (one `OnceLock` look, P1 below says where that look is).
- Two P0s are gate/run-viability, not memory: a learned `read` site with no
  block detail loses to a live `Clear` (P0-1, latent with today's file), and
  the uncommitted worktree fix for it is file-global and would make the run
  place nothing (P0-2). Settle both before the run, else the census line
  answers the wrong question.

If the user wants the census numbers regardless, run only after P1-1 (the
races) is fixed or accepted in writing; the numbers remain usable for
"portions the instrumented title readers touched", not for "no CPU read of the
placed copy" (P1-2).

## P0

### P0-1 (committed diff, safety gate): a learned `read` site without blocks is cleared by the live census

`read_census` (`memclass.rs:644-662` at ab93ada59) is: live `Read` wins; learned
`blocks read` spans (`title_read`) win; then, **if the live census answers at
all**, return its answer; only then the learned `clean` coverage.

`read_blocks_for` (`memclass.rs:591-616`) turns a site line into protection only
through its spans: a site line `read 1 <memtype> <len> <ordinal>` with **no**
`blocks read` line adds nothing to `READ_BLOCKS` and nothing to `CENSUS_CLEAN`.
So that key is `Blind` with the learned file alone (safe, HOMES-2's own rule:
"only `clean` with no blocks certifies", `HOMES-2.md:50-52`), but with the live
census on and the range watched it is `Clear` and may be placed. The live
census preempts a site the probe marked read.

Today's rig file has one `read` site and it has a `blocks read` line
(`HOMES-2-REVIEW-1.md` P0-2, 94 of 94 files), so this is latent, not live. It is
a fail-open the moment any probe writes a site line without block detail, and
the census run is exactly the run where the live answer is load-bearing.

Smallest fix: when `read_blocks_for` sees `status == Read` with no spans, record
the whole reservation `[at, at + len)` in `READ_BLOCKS` (or a per-reservation
site map cut on release, like `CENSUS_CLEAN`), so `title_read` wins over the
live `Clear` for that key only. Not "any read site in the file", see P0-2.
Add a test: a `read` site with no blocks for key A makes A `Read` with the live
census on; a `read` site for key B does not affect A.

### P0-2 (uncommitted worktree, outside the diff, run-viability): the pending fix is file-global

The dirty `memclass.rs` adds:

```rust
if live == Census::Clear && learned_any_read() { return Census::Blind; }
...
fn learned_any_read() -> bool { read_file().values().any(|site| site.status == SiteRead::Read) }
```

`learned_any_read()` scans the **whole** learned file, not the portion's
reservation key. Today's file names the 1.3 GB private heap as `read`; that one
site therefore turns **every** live `Clear` into `Blind`, so the census run
would place nothing and would look safe for the wrong reason (P0-1's problem
inverted, and the count run's product is void). It has no test.

Smallest fix: drop it and implement P0-1 per reservation. If it is kept, a JSON
style "any site read anywhere" rule is not evidence about this buffer; do not
build an exe with it.

## P1

### P1-1 (CODE, fail-open windows): cover/record and release/cover races

`title_memory_protection` records the reservation under the `RECORDS` write lock,
**drops it**, then calls `cover(a, b)` (`memclass.rs:161-170`).
`title_memory_protection_freed` drops `RECORDS` and then calls `uncover`
(`memclass.rs:199-212`). Two windows:

1. Reserve: a read of the new range between the drop and `cover` sees no watched
   range, marks nothing, and the range then answers `Clear`. The read entry
   points do not take `RECORDS`, so the window is real if a reader already
   knows the address (title hands it out only after the call returns, so this
   needs an internal caller reading it speculatively: small, not impossible).
2. Release/cover: reserve in thread A (recorded, not yet covered), release in
   thread B (uncovers nothing), then A covers. A released range is left watched.
   A later commit-classed range at that address (protection recorded with
   `reserve=false`, which inserts into `RECORDS.ranges` but does not `cover`)
   can then answer `Clear` without ever being watched from creation.

Both are fail-open against the doc's "watches a title range from its creation"
(`READ-CENSUS-1.md:58-60`). They are timing windows, not corruption; label
I_Lim. Smallest fix: call `cover`/`uncover` inside the `RECORDS` write critical
section (before `drop(r)`). No lock-order change: nothing takes `COVER` and then
`RECORDS` (checked below).

### P1-2 (CODE + DOC, scope of the proof): the census cannot see reads of the placed copy

`record` clips reads to `COVER`, which holds title reservations. The home copy's
CPU side is `shadow.data`, the mapping of our own `GPU_UPLOAD` resource, at our
own VA and outside every watched title range. Every CPU read of that mapping is
invisible to the census, and `record` deliberately marks nothing for our own
memory. The readers of `shadow.data` in this tree are
`shadow.rs:6405/6428` (snapshot in `writing`), `6493` (`copy_back_with`),
`6566` (`relay_merge`), `6804` (`stale_against_title`), `6887`
(`same_as_reference`), `7396` (`merge_page_under_writes`), `7694`
(`refresh_check`), `8460/8479/8547` (`card_differs`/`card_merge*`), `8096`
(write), plus `card_held` (`shadow.rs:8286`).

Consequence: "no CPU read per portion" is proven for **title-address** readers
only. If one of the above runs on a home shadow, the CPU reads the write-combined
mapping (the 40 MB/s class, UMA-1 measured 13.3 MiB/s per page), and a second
hazard appears: a read of WC memory without a fence can miss the CPU's own
unflushed writes, so it is not purely perf. I could not construct a default-path
read of a home copy: `card_held` and the merge/compare paths need `card.is_some()`,
`update_free`'s checked branch needs `watched != NOT_WATCHED`, and
`stale_against_title` is called only from `VICTORY_REPLAN_COUNT` and tests.
Label the exposure I_Lim (a different implementation could tag these reads), and
do not present the census as the proof that no CPU read ever touches the copy.
Smallest fix for the claim: a `readcensus` counter at these sites keyed by the
shadow's title range (a copy is our VA, so the title range must be passed
explicitly), or a test that a placed shadow never reaches them. The prior
`HOMES-2-REVIEW-1.md` P1-1 reaches the same conclusion from the mechanism side.

### P1-3 (CODE + DOC, residuals incomplete): aliases and kernel reads

`XMemMapPhysicalPages` and its scatter form map title pages at new addresses
(`xmem.rs:1560`, `1720`, `map_alias_coalesced:1770`) without
`title_memory_protection`, so `cover` never sees those VAs and `record` clips
reads there. A read of a home buffer through an alias is a title read the census
cannot see. Also not in the residual list: the kernel's own reads of title
memory (`WriteFile` from title memory in `files.rs`, socket sends in `net.rs`,
the DirectStorage decoder's plain loads are listed but its kernel copies are
not). The listed residuals (`lazy.rs:552-553`, `inplace.rs:956`,
`titlewrite.rs:263/282/300`, `memory.rs:766`, `dstorage.rs:2191/2301`) check out;
add the two above to `READ-CENSUS-1.md` so the next stage does not inherit a
certificate wider than the evidence.

## P2

- **P2-1 (CODE): copy stats bypass the record.** `copy_mapped` returns before
  `record` when `copystat::mode()` is 1 or 2 (`host.rs:15893-15903`; record at
  `15909`). A census run that also sets copy stats would miss those copies.
  Move `record` above the `copystat` match.
- **P2-2 (tests): isolation and the wiring.** The census tests use crate-global
  statics plus a thread-local `test_on`, cleared by `forget()`; they are
  correct only single-threaded (check.py does that, plain `cargo test` may not).
  The home test that claims "MUST FAIL if the live census is not consulted"
  calls `memclass::read_census` then `classify`, not `home::wanted` /
  `shadow::lookup_with`, so the wiring `wanted -> read_census` is still
  untested (same hole as `HOMES-2-REVIEW-1.md` P1-3).
- **P2-3 (CODE, cost claim):** `mark` takes the read lock only when **every**
  page of the range is already marked (`readcensus.rs:113-127`); a large,
  mostly-marked range takes the write lock and re-scans/inserts every page. On
  the 1.3 GB heap's first refresh that is about 327k inserts, and `record`
  holds `COVER.read()` for the whole walk, which blocks a title thread's
  reserve/release (`COVER.write`). Diagnostic only; the doc's "cheapness"
  paragraph should say "a range whose pages are all already marked".
- **P2-4 (DOC, interpretation):** the frame line's "reads of title memory by
  our code a frame" includes the **refresh** reads (`copy_mapped` title source)
  that happen after a portion was placed. It is not a statement about the
  placed portions; the "portions asked: read/clean/blind" counter is. Say so, or
  split pre- and post-placement reads.
- **P2-5 (CODE):** `VICTORY_READ_CENSUS` is declared with `launch_var!` but
  `on()` reads the variable directly (`readcensus.rs:50`), so any alias value
  the registry accepts is not accepted here. Minor consistency.
- **P2-6 (CODE, diagnostics):** `hle image_watch` reads image words through
  `ReadProcessMemory` (`image_watch.rs:32`) and is not listed; it is a
  diagnostic and reads the image, not these buffers, so it does not change the
  count.

## The six attacks, answered

1. **Coverage completeness / residuals.** The listed title-address readers are
   correctly called residuals, but the list misses aliased VAs and the
   kernel's reads (P1-3). In stage 2 an uninstrumented **title-address** reader
   reads PC memory, so it is not a stall and not a correctness risk; an
   uninstrumented **copy** reader would read card memory, and the census cannot
   see it at all (P1-2). So: perf plus a possible WC stale read (no fence) if
   such a reader exists, not a correctness risk today; the claim is wider than
   the evidence.
2. **Live Read / live Blind precedence and off.** `live == Some(Read)` wins;
   `live == Some(Blind)` beats a learned clean; a learned `blocks read` wins
   over a live `Clear`; a learned `clean` cannot stand in for live coverage
   when the census is on. That is the documented fail-closed direction, and it
   is implemented. The exception is a learned **site** `read` with no blocks
   (P0-1). Off: `asked` is `None`, `record`/`cover`/`uncover` return before any
   lock, the frame line returns `None`; `read_census` reduces to the old code
   plus two comparisons. Semantics byte-identical.
3. **Our-own-memory clipping.** Correct: `record` clips to the watched ranges
   and marks nothing for an address outside them (`readcensus.rs:74-108`,
   test `a_read_outside_the_watched_ranges_is_not_a_title_read`). A read that
   straddles a watched edge marks only the watched part. No false title reads
   found (the copy's VA is never a reservation).
4. **Coverage cut on release.** `uncover` cuts the released range; a re-reserve
   covers again and old `READ` marks persist, so a reused range is at worst
   conservatively `Read`, never stale-clean. Two caveats: the early return in
   `title_memory_protection_freed` skips `uncover` when `RECORDS` is empty
   (COVER is empty then too; checked), and the release/cover races in P1-1.
5. **Lock order.** No cycle found. Orders in use: `record` takes `COVER.read`
   then `READ` (read, then write only when marking); `census_read` takes
   `READ.read`, releases it, then `COVER.read`; `cover`/`uncover` take
   `COVER.write` only; `line` takes `COVER.read` then `READ.read`; `home::wanted`
   holds the shadow table, then `RECORDS` (`pieces`), then `COVER`, then
   `READ_BLOCKS`, then `CENSUS_CLEAN`; `title_memory_protection` holds
   `RECORDS.write` then `CENSUS_CLEAN.write`; `read_blocks_for` takes
   `READ_BLOCKS.write` then `CENSUS_CLEAN.write`. No path holds `READ` while
   taking `COVER`, and no path takes `RECORDS` under `COVER`, so the doc's
   "leaves" claim holds. It is fragile: `census_read` must keep releasing
   `READ` before `COVER`; the fix in P1-1 must not add `RECORDS` under `COVER`.
6. **Must-fails.** Each unit test's drop-the-gate mutation fails the test within
   its unit: no `record` -> the read does not mark; no `cover` -> Blind; no
   clipping -> a read of our memory counts; no live consult ->
   `CensusBlind` instead of `CensusRead`; no switch check -> counters move.
   The one mutation not caught is the `wanted -> read_census` wiring (P2-2),
   and there is no test for P0-1 or P0-2.

## What I tried and could not break

- `cut`'s `take_while` early stop: safe on a non-overlapping map. If a
  higher-start range's end <= `a`, any lower-start range has end <= that start
  (non-overlap), hence <= `a`; no overlap is missed. `cover` and `uncover` are
  the only mutators and both maintain non-overlap by induction.
- The clipping loop in `record`: `from` strictly increases, gaps are skipped,
  a range starting past `b` breaks; no infinite loop, no double count.
- The page-rounding mark and the page-granular answer: a read anywhere in a
  4 KiB page refuses the whole page. Conservative, not wrong.
- `census_read`'s coverage walk across adjacent ranges: correct (walks each
  range end, `Blind` on any gap, including the first byte).
- Off-path: no lock, no counter, no allocation; `home::wanted` already returns
  before any call when `HOME_REBAR` is unset.
- Release: a released range answers `Blind`; a re-reserved range must be
  covered again.

## What I did not check

- The kit in depth: `graphify-kit` has no rule on host reads of GPU upload
  memory, WC read-after-write, or a fence before a CPU read; the doc's "host
  limit" label stands (I_Lim), but I did not search the local kit copy by hand.
- Real-card behaviour: that a CPU store into a `GPU_UPLOAD` mapping reaches the
  card at the draw is `HOMES-2-REVIEW-1.md` P1-2's open canary, not this diff.
- Whether any listed residual reader actually runs on a home-placed buffer; that
  needs a run or a counter.
- Whether the title aliases WC/GPU_RO buffers in practice; the alias hole is
  code-level, its frequency is unknown.
- The check log: I read its tail (test binary started, lock released, exit 0)
  and the board/note counts; I did not re-run `check.py`.
- The dirty `memclass.rs` change: I do not know whether its author is still
  working; I reviewed it as found at 13:0x.

## Sequence (smallest set before a count run)

1. In `build-ringbook`: drop the uncommitted `learned_any_read()`; implement
   P0-1 per reservation; add its two tests.
2. Move `cover`/`uncover` inside the `RECORDS` write section (P1-1); move
   `record` above the `copystat` match (P2-1).
3. Amend `READ-CENSUS-1.md`: title-address readers only (P1-2), aliases and
   kernel reads in the residual list (P1-3), the frame-line interpretation
   (P2-4). No code change for the doc alone.
4. Rebuild one exe; `python -I tools/check.py` (quote its WORKBOARD line); then
   the count-only run: `VICTORY_READ_CENSUS=1`, `VICTORY_HOME_REBAR=1`, ring
   book on, matched config per `HOMES-2.md`; read the two frame lines, stop when
   portions read/clean/blind are stable. Do not judge frame time from a census
   run.
5. Only after a clean canary (`HOMES-2-REVIEW-1.md` P1-2) and a copy-read
   counter or the P1-2 test, present the census as proof that a placed copy is
   not CPU-read.