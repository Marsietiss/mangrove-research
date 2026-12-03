# HOMES-2-REVIEW-1: independent review of VICTORY_HOME_REBAR (stage 2)

Documents only: no build, no cargo, no game run, no commit, no push, no subagent.

- Review target: `build-ringbook`, `max/ringbook`, diff `606e4e3fe..a8de06b58`
  (one commit, "home: place CPU-writes, GPU-reads title buffers in CPU-mapped
  card memory"). Files: `crates/victory-gpu/src/{home.rs,memclass.rs,shadow.rs,
  ringbook.rs,host.rs,lib.rs}` (537 insertions).
- TARGET MOVED while I reviewed: HEAD is now `ab93ada59` ("read census: record
  our own title memory reads for the home placement", 12:57), one commit on top
  of `a8de06b58`, and the worktree is clean. `ab93ada59` is outside the brief's
  diff. It changes the admission evidence (a live census of our own reads can
  make a portion Clear without the learned file), so it is in whatever exe a
  run builds. I flag what I found in it (P0-2, P1-1 notes) but I did not review
  it as a diff.
- Read: `HOMES-2.md`, `MAX-ZEROCOPY-STATUS.md` (Coz: prep_copy causal, 11:4x
  board line), the reference homes table (the user's attached
  `memory-at-the-source` doc, section "the homes table", rebar row: "no CPU read
  may ever touch it (about 40 MB/s over the bus)"), the fluxer three-homes
  table (`ref/fluxer-messages/files/unified-memory-report-v1.md:26-31`),
  `docs/contracts/MEM.md` (A25, A29, A30), `docs/contracts/zero-copy.md`
  (PB-11 fail-closed), `rel045-diag/DIFF.md` (the read-blocks file is
  scene-keyed), `ZEROCOPY-IDEAS.md` rows 3-4 (measured CPU read of a GPU_UPLOAD
  mapping: 13.3 MiB/s, UMA-1 section 5), `CARD-CANARY-1.md`.
- Tools: `graphify-code` queried for `wc_mapped_buffer`/`wc_mapped_for`/
  `lookup_with`; the code graph is a snapshot older than this diff (it has no
  `home.rs` nodes), so line anchors below are read from `git show a8de06b58:`
  and from HEAD. `graphify-kit` queried for the XMem page-protection pages; it
  indexes doc pages, not the protection table, so the console facts used here
  are the contract ids (MEM-A25/A29/A30) and nothing is copied from the kit.
  Exa is NOT connected in this session: no web evidence was used.

## Verdict

**DO NOT RUN** as a lever measurement (stage 2 as committed places nothing,
see P0-1), and **not before** the admission evidence is settled (P0-2) and a
call-site must-fail exists (P1-3). I found **no safety P0**: every non-Place
verdict falls back to the old copy path, the off path is byte-identical by
inspection, and the placed copy is written only by the refresh.

If the user wants a run anyway, it is a **count-only check run** (home line +
read census line), not an A/B, and only after P1-3 and one of P0-1/P0-2 is
settled (sequence at the end).

## P0

### P0-1 (run-viability, CODE + MEASURED): no census file on this PC has a `clean` line, so the committed gate places nothing

The gate is `CENSUS_CLEAN`, filled only by `read_blocks_for`
(`memclass.rs:583-612` at a8de06b58) when the learned file has a site line for
the reservation's key `(memtype, len, ordinal)` with status `clean` and no
`blocks read` spans. `read_census` (`memclass.rs:630-646`) returns `Blind` for
every byte not inside a clean span, and `home::wanted` (`home.rs:97-120`) places
only on `Clear`.

- Every one of the **94** `unified-read-blocks.txt` files under the rig
  (`rel045-dev2-check\*`, `rel045-check`, `freezerun-20261129-213123`) is the
  same 6-line file (md5 aa764d0c): one `read 1 0x83 0x4fd00000 0` site plus its
  `blocks read`/`blocks written` lines, and **zero** `clean` lines
  (`grep -c "^clean"` = 0 in 94 of 94). `bvh-runs\attr-learned*.txt` likewise.
- Nothing in this tree writes the site-line format: no `File::create`/`fs::write`
  of it in `probe/`, `probe.rs`, `readcensus.rs`, or elsewhere (grep). The
  producer is the contributor's probe, not ours.
- Consequence: with `VICTORY_HOME_REBAR=1` and any file the rig has, every
  candidate is `CensusBlind`; the home line would read `portions placed ... 0`,
  `census blind N`, and the run would buy no measurement. `HOMES-2.md`'s
  "Which portions qualify today" (a GPU_RO buffer "in a reservation the probe
  found clean") names a case that does not exist in the data we have.
- Smallest fix: choose the evidence path before any run. Either (a) the live
  read census of `ab93ada59` as the coverage (then P0-2 must be settled), or
  (b) obtain a census file with `clean` lines (not producible in this tree:
  I_Lim today, needs the contributor's probe).

### P0-2 (run-viability, CODE, in HEAD `ab93ada59`, outside the reviewed diff): the live census preempts the learned file, and a `read` site with no blocks is not fail-closed

At `ab93ada59` `read_census` (`memclass.rs:644-666`) is: live `Read` wins;
then the learned `blocks read` spans (`title_read`); then, **if the live
census answers at all**, return that answer (`if let Some(live) = live { return
live; }`); only then the learned `clean` coverage. The live census asks
`readcensus::census_read` (`readcensus.rs:174-207`): `Read` if any page was
read by **our code**, `Blind` if not fully covered, else `Clear`. Coverage is
every reservation made while `VICTORY_READ_CENSUS=1` (`cover`,
`readcensus.rs:131`).

Two consequences:

1. `read_blocks_for` turns a `read` site into protection **only through its
   spans**; a site line `read ...` with no `blocks read` line adds nothing to
   `READ_BLOCKS` and nothing to `CENSUS_CLEAN` (`memclass.rs:599-612`). With the
   learned file alone that key is `Blind` (safe). With the live census on and a
   covered range, it is `Clear` and placed. The doc's own rule ("a `read` line
   with no blocks is not clear", `HOMES-2.md:50-52`) is broken by the live
   preemption. The current 6-line file has blocks for its one read site, so this
   is latent, not live; it is a fail-open the moment a probe writes a site line
   without block detail.
2. The live census covers **our** readers of title memory, not the title's. It
   therefore licenses placement on title ranges the *title's* CPU may read
   (the case the learned census exists for). Harmless under the analysis in
   P1-1 for GPU_RO pieces; for WC pieces the census is load-bearing (WC is
   GPU-writable on the console, MEM-A25/A3), so this is not free.

Smallest fix: in `read_census`, when the learned file has a site the probe
marked `read` (status, not only spans) for a range, treat that range as `Read`
before the live answer; and do not let the live `Clear` stand in for the learned
coverage where the learned file's site says `read` with no spans. Reviewer
needed for `ab93ada59` as its own diff.

## P1

### P1-1 (design/safety claim, CODE): the census gate protects a hazard this mechanism cannot reach, and does not cover the readers it names

`wanted` refuses unless the census says `Clear` "because a CPU read of card
memory runs at about 40 MB/s" (`home.rs:18-21`). But HOMES-2 does not move title
memory: it makes a **new** `GPU_UPLOAD` copy (`host.mapped_card_buffer(size,
false)`, no UAV flag, `shadow.rs:1910-1943`) and the title keeps its pointer and
its page protections. Therefore:

- The title's CPU reads of a placed buffer read **title memory**, at normal
  speed. They never touch the copy. (The reference homes table's rebar row is
  about the copy being the home; HOMES-2 keeps the source home and adds a card
  copy, so the row's rule does not apply to the title's reads.)
- Our translators read title memory at title addresses (`host::read_into` and
  `read_there` callers: `draw.rs:5500`, `descriptor/host.rs:4705`, `deser.rs`,
  `device.rs`, `texture.rs` staging), not the copy. The one production reader of
  a copy's CPU side is `host/send.rs:802,845` (`card_data`), and a placed copy
  has `card == None`, so it is never in the dirty/send list (`send_up`/
  `take_dirty` unwrap `card`); `take_now`'s compare (`word_runs` over the
  mapping) is reached only when `self.card` is `Some`, and the `!title_dst`
  `copy_mapped` recording is the refresh's own read of title memory. The
  remaining readers of `data` are diagnostics (`host/upcheck.rs:604`) and tests.
- The place that *would* read a mapped copy is `land_back` (`shadow.rs:8801`),
  reachable only through a declared GPU write; the `!allow_uav` gate at
  `home.rs:72` makes that impossible today, and no test asserts it (P1-3).

So "clean" is neither necessary nor sufficient for the copy's safety; what it
actually does with today's data is block every placement (P0-1). What the gate
*does* need to cover is the WC/Garlic class (GPU-writable: a copy-engine write
into the copy would be lost to title memory and the title's CPU would read stale
bytes if it reads them), and there the census is the right kind of evidence but
from the wrong run (P1-4). For GPU_RO pieces (the class HOMES-2 adds over
`WC_BAR=3`, and the only class it can add with the ready config's `WC_BAR=3`),
MEM-A29/A30 make the census unnecessary: the GPU must not write them, and the
contract says their bytes need no landing.

Smallest fix (design, for MAX to choose): keep the census for WC pieces only
(or for all WC when `WC_BAR != 3`), and let GPU_RO pieces use the class gate
plus the `!allow_uav` gate; document either choice against MEM-A25/A29/A30.
Second-smallest: keep the gate as is and accept that stage 2 is inert until a
census with clean lines exists. Do not present the current gate as the proof
that "no CPU read ever touches" a placed copy; the proof is "there is no
pointer to it, and only the refresh writes it".

### P1-2 (evidence, MEASURED-ABSENT): the mapped-copy mechanism has never placed a buffer in any logged run

The home path is `mapped_card_buffer` + a mapped `Shadow`: CPU stores go into a
write-combined GPU_UPLOAD mapping and the GPU reads it, with no card side, no
send, no compare, no landing. That exact mechanism is `WC_BAR=3`'s, and I
searched every run log in `rel045-dev2-check\*\bvh-runs\*\victory.log`:

- `VICTORY_WC_BAR=3: ...` placement lines: **0** in every log.
- `mapped on the card` (the shadow's buffer name): **0** in every log.
- The verified ready run `20261202-095849` had `VICTORY_WC_BAR=3` in env
  (env.txt) and the log target filter shows `victory_gpu` INFO lines, so a
  placement would have been visible. It placed none. The 03:3x board line said
  the same before FIX2 ("WC_BAR=3 placed 0 copies").

So there is **no live evidence** that a CPU store written into a GPU_UPLOAD
mapping reaches the card at the draw, for WC_BAR or for home. The only test of
the home refresh is `a_placed_portions_cpu_store_reaches_the_card`
(`shadow.rs` home_tests), which writes into a `vec![0u8; 8192]` stand-in through
`Shadow::unbacked_home`; it proves the Rust path picks the mapping, not that the
card sees it. The L0 card canary (`CARD-CANARY-1.md`) is a different mechanism
(direct copy from a sub-span heap).

Smallest fix: one real-card canary, following `CARD-CANARY-1.md`'s shape (own
process, own device, `#[ignore]`, `tools/lock.py run --kind test`): make a
`mapped_card_buffer`, write a known pattern through a mapped `Shadow` refresh,
`CopyBufferRegion` it to a READBACK buffer on a COPY queue, compare; the
must-fail arm writes to a heap copy instead of the mapping. This is a documents-
only review, so I did not run it.

### P1-3 (tests, CODE): the must-fails do not fail for the wiring

Every `home` test calls `classify` (pure) or `wanted` (env off) directly.
Nothing exercises `lookup_with`'s choice at `shadow.rs:10274-10338`: no test
asserts that a `Blind`/`Read` buffer gets `copied_buffer` and a `Clear` one gets
`home_mapped_buffer`, and `crate::home::placed` is never asserted. Mutations
that would not fail: replace `let home = (!wc).then(|| wanted(...))` with
`Some(1)`; or swap the `mapped && wc` arms; or pass `Census::Clear` from
`wanted` (the classify tests still pass). The claim "MUST FAIL if the census
gate is dropped" is true only for edits inside `classify`.

Smallest fix: a test-only seam (e.g. `wanted_with(census, profile, our_reader,
...)` or a test hook on `lookup_with`) with three cases: Blind -> the shadow is
a plain copy (`!mapped && !home`), Read -> the same, Clear -> `mapped && home`
plus `PLACED` moved; and one case proving a declared GPU write can never be made
on a placed copy (or, if it can, that it fails closed to the copy path).

### P1-4 (soundness of identity, CODE + DOC): the census key is a per-process allocation ordinal, learned in another run

`read_blocks_for` matches `(memtype, len, ordinal)` where `ordinal` is the count
of fresh reservations of that `(memtype, len)` **in this process**
(`memclass.rs:160-167`), and `fresh` is only true when the title did not choose
the address (`xmem.rs:249`). The file was learned in another run and another
scene; `rel045-diag/DIFF.md:68` records exactly this ("keyed by (memory type,
length, n-th reservation); it was learned in another scene"). Nothing verifies
that a `clean` line names the same allocation in our run. A clean line can
therefore licence a different buffer. That is a GUESS-level identity argument,
not a proof; the label is U_Lim (not established either way), not H_Lim.

Smallest fix: corroborate with a same-run fact (the live census's coverage of
that exact range) before a learned `clean` can place, and log the matched site
key once per placement so a run can be audited. (The live census alone already
does the first half; what it lacks is P0-2's fail-closed repair and P1-1's
class split.)

## P2

- **P2-1 (parser order, CODE).** `parse_read_blocks`: a `clean` line *after*
  a `blocks read` line for the same key sets status `Clean` while spans are
  non-empty (`memclass.rs:539-556`), because the site-line branch only refuses
  to overwrite `Read`. `read_blocks_for` then refuses to note it clean (spans
  non-empty), so no unsafe placement, but the documented invariant is
  order-dependent and the test only covers clean-then-blocks. Fix: normalise
  after parsing (`!spans.is_empty() => Read`) and add the reversed-order test.
- **P2-2 (ring exclusion is chunk-only, CODE).** `booked_overlaps`
  (`ringbook.rs:340-347`) sees only chunks the book holds, i.e. chunks already
  taken from the pool. The ring's reservation is not registered as a span; a
  buffer over the ring registered before its first chunk is taken passes the
  overlap test. Today the census blocks it (P0-1); with a live census on
  (`ab93ada59` covers the reservation) it could be placed, and then the ring's
  descriptor tables would live in card memory only. Fix: record the ring's span
  when the allocator state is first seen (or refuse any range inside a
  reservation whose chunks the book has booked), plus a test: a buffer inside
  the ring with no booked chunk is refused.
- **P2-3 (counter naming).** `wanted` returns `pieces.len()`, the number of
  class **runs** (1-3), not 4 KiB portions; `home::placed` logs it as
  "pieces"/"portions". Naming only, but the doc's "portions placed" is
  misleading.
- **P2-4 (fallback double count).** `wanted` is re-asked on each `lookup_with`
  loop turn, so `CENSUS_*`/`OurReader` fallbacks can be counted twice for one
  buffer when the registration is replaced; `Budget` is counted only at
  publish. Counters only.
- **P2-5 (locks).** `wanted` runs under the global buffer-table write lock
  (ticket path, `shadow.rs:10244-10299`) and takes `RECORDS` (read),
  `CENSUS_CLEAN` (read) and the ring book. I found no inversion: the record
  order is `RECORDS -> CENSUS_CLEAN` (`memclass.rs:139/158`, `CENSUS_CLEAN`
  released inside the statement), `read_census` releases the live locks before
  `CENSUS_CLEAN`, and `booked_overlaps` takes only the book. `read_file` is not
  called from `wanted` (only from `read_blocks_for`), so there is no file I/O
  under the table lock. Cost: three extra lock acquisitions per first use of a
  non-WC buffer.
- **P2-6 (test hygiene).** `home_off_changes_nothing` asserts the env var is
  unset; it fails if the harness ever exports `VICTORY_HOME_REBAR`. check.py
  does not, so it is safe today.
- **P2-7 (doc).** `HOMES-2.md` says the census "cannot prove no CPU read
  without the probe's file"; the truer statement is that with every file on this
  PC it proves nothing at all (P0-1) and that the copy never has a title
  pointer. Correct the "Residuals" claim that the census is the proof.

## The six attacks, answered

1. **Rebar safety / is "clean" enough.** For the copy, no CPU read can touch
   it: the title has no pointer to the `GPU_UPLOAD` buffer, and our production
   code writes it and never reads it (card `None` keeps it out of send/compare/
   land; the diagnostic and test readers are listed in P1-1). The learned
   "clean" is an observational, cross-run, ordinal-keyed fact (P1-4) that says
   nothing of our own readers; the committed code covers only the ring
   (`booked_overlaps`) and nothing else. It is not sufficient as proof, and,
   because title reads are harmless here, not necessary for GPU_RO. Feels
   safe for GPU_RO; for WC it is the load-bearing gate (GPU-writable class).
   Label: the safety claim is CODE/U_Lim, not proven.
2. **Fail-closed.** Every path out of `wanted` other than `Place` returns
   `None` and `lookup_with` makes the ordinary `copied_buffer`; blind is
   `Blind` for empty pieces (`UNKNOWN`), no record, no clean span, no file, no
   profile, booked overlap, UAV, other class. I found no path that places
   blind. `place` is `wc || home.is_some()`, so a WC_BAR tie cannot be turned
   into a home by an empty home answer. Keeps PB-11 in shape at the decision
   site.
3. **No card side / send / compare / hash; missed update.** The refresh for a
   mapped copy goes `take -> take_now -> card None -> copy -> copy_now`, which
   writes title memory into the mapping and calls `changed()` (bookkeeping) and
   `card_changed` (no-op). It never compares, hashes or lands. There is no
   `card.staging`, so `send_up`/`take_dirty` cannot be reached (they unwrap a
   card). The only missed-update route is a declared GPU write, which the
   `!allow_uav` gate makes unreachable; if one ever appeared, `land_back` would
   read the mapping (13.3 MiB/s measured class) and would be slow, not wrong.
   The unit canary passes on a stand-in mapping; the card canary is missing
   (P1-2). Byte exactness on the card is UNPROVEN, not disproven.
4. **Off = byte-identical.** By inspection: `wanted` returns before any lock or
   counter when the var is not `1`; `place == wc` then; the `wc` buffer choice,
   `wc_mapped_for`, `wc_mapped_buffer`, the ticket give-back and the `make`
   fallback are unchanged; the only added work on the off path is one
   `wanted` call (first line return) for non-WC buffers and the `home::line`
   call in the meter (returns `None` with every counter zero). No behaviour
   change seen.
5. **Must-fails fail.** At the `classify` level, yes (UAV, class, profile,
   census read, blind, our reader each refused; a mixed WC+GPU_RO buffer
   placed). At the call site, no (P1-3): the tests cannot fail for the wiring,
   the census source, or the counters.
6. **Ring-book overlap refusal.** Correct in isolation (half-open overlap,
   empty range false, book off false; test present). Incomplete in scope: only
   taken chunks (P2-2). The ring is not placed with today's data because the
   census is blind for it (no line), not because of the book.

## What I could not break

- Fail-closed at every non-Place verdict, including empty pieces, unknown
  classes, no profile, booked overlap, and the `wc`-first ordering.
- The off path (byte-identical by inspection).
- The mapped refresh's write-only nature with `card == None`; `send_changed`
  set to 1 does not make it compare (the card filter is `None` first), and
  `changes_only` is never set on a mapped copy (`keep_stores` is refused for
  mapped/placed before it can set it).
- Capacity accounting and give-back: `wc_mapped_for` reserves both caps and
  `wc_mapped_give_back`/`Drop` release them; the `Some(buffer, data)` publish
  path is only reached with a live registration.
- The lock orders listed in P2-5 (no inversion found).

## What I did not check

- No build, no cargo, no test run, no game, no recorder, no picture.
- `ab93ada59` as a diff: I read `readcensus.rs` and the `memclass` wiring, not
  its tests or every call site of `record`; its `record` marks the refresh's own
  read of title memory (`copy_mapped`, `!title_dst`), so with the live census on
  a previously refreshed range reads as ours-by-us (fail-closed, but it shrinks
  coverage and inflates the "our reads" line).
- The GPU_UPLOAD state-transition/ordering rules for a GPU read of a
  CPU-written mapping: I relied on the existing `WC_BAR` creation path; no card
  evidence exists either way (P1-2).
- `land`/`relay` in full, `DirectStorage` HLE writes into a placed buffer, and
  the ring book's own hooks (RINGBOOK-REVIEW-1 owns those).
- The title's real allocation mix (which buffers would be GPU_RO/WC and
  non-UAV) in a scene; only a run's counters can answer that.
- Exa: not connected.

## Concrete sequence (smallest path to a run that means something)

1. Settle the evidence path (P0-1/P0-2): either commit a reviewed live-census
   admission with the `read`-site-without-blocks case fixed, or obtain a census
   file with `clean` lines. Without one of these, do not spend a run.
2. Decide P1-1 (class-split the census for GPU_RO vs WC) so there is a lever to
   measure; otherwise expect 0 placed.
3. Add the call-site must-fail (P1-3) and the real-card canary (P1-2).
4. Then a **count-only** launch (not an A/B): `VICTORY_HOME_REBAR=1`,
   `VICTORY_RING_BOOK=check` (home only needs `on`, so avoid live's risk),
   `VICTORY_READ_CENSUS=1` if that path is used, ready config otherwise; read
   the `homes per frame` and `read census per frame` lines early in the world.
   It answers: how many portions and MB are placed, how much title memory is
   written into them a frame (the bus copy that remains), and which fallbacks
   dominate. Stop when those lines are read (STOP-RUN).
5. Only then a matched-draws A/B against the same config with
   `VICTORY_HOME_REBAR` off, one launch each, camera held; the lever Coz ranked
   is prep_copy, so the home line's refreshed MB is the size of the prize before
   the A/B.

## WORKBOARD

One ASCII line, appended by the reviewer (below).