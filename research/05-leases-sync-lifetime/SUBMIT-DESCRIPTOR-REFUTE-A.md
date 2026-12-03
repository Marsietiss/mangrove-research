# SUBMIT-DESCRIPTOR-REFUTE-A: contract and correctness lens

Refute of `SUBMIT-DESCRIPTOR-DESIGN-1.md`. Documents only: no code, build, run, exe, push.
Author: independent review sub-agent, 2026-12-02. Lens A only (contract and data loss);
cost, evidence and can-fail are lens B's.

Sources, in the order used (CLAUDE.md holy-grail rule):
- `graphify-notes` (queries: submit/descriptor levers; PAGE_MAP_COALESCE/PHYSICAL; CC1/CC2
  HEAP_TICKET). It surfaced DESC-SITES-1/REFUTE-B, MAX-FREEZE-LOCK-1, PERSISTENT-VIEWS-1
  and the CC1/CC2 lines, which bound the findings below.
- `graphify-code`: not used for line numbers (the snapshot is of another worktree). Every
  line below was read in `build-ringbook`; where the worktree differs from head
  `71b06a266` I say so.
- Contract set `W\docs\contracts\` (CP, GX, LD, MEM, WT) and the frozen
  `build-zc-public\docs\contracts\zero-copy.md` (PB-18 at `683ba6da1`). The committed copy
  in `build-ringbook` at `71b06a266` is the stale PB-1..24 text with the old
  "IMPOSSIBILITY" wording (checked: `git show 71b06a266:docs/contracts/zero-copy.md`); the
  worktree copy was replaced with the 216-line frozen text after the design was written.
  The design's citation choice is therefore correct.
- `Exa`: not used. This is an internal contract read against our own tree and our own
  contract files; no driver or D3D12 behaviour outside them is at issue.
- Donor reference (ideas only, no code read): `ref/victoryhope-20261202/.../04-.../`
  `descriptor-and-submit-summary.md`, only to check what each lever claims to do.

Statement labels: KIT (console rule from our contract files), MEASURED (our run or log),
CODE (read in the tree), THEIRS (donor, unverified), GUESS, ESTIMATE. Limitation labels:
H_Lim, I_Lim, U_Lim. Nothing below is declared impossible.

---

## Verdict

**BUILD-COUNT-ONLY.** Stage 0 may be built after the count additions in P1-8. Stages 1 to 4
(stage 1 PRUNE, stage 2 PACK, stage 3 MAP residual, stage 4 HEAP_TICKET enable) are
DO-NOT-BUILD as written: P0-1, P0-2 and P0-3 each break the stage they belong to. Lever 2's
"background eviction" has no referent in our tree (P1-1) and lever 3's "inert" premise is
false and its prize is already under the project's own 1 ms bar (P0-3, P1-2). The design's
ranking of lever 1 as the top candidate is not supported: the PRUNE half removes a
protection the code deliberately keeps (P0-1), and the PACK half solves a root-signature
cap that our tree does not hit (P1-6).

| id | stage | finding | class | verdict |
|---|---|---|---|---|
| P0-1 | 1 (PRUNE) | pruning fresh tables drops descriptor-array slots the code emits whole for this exact reason | I_Lim | do not build as written |
| P0-2 | 2 (PACK) | a typed or strided buffer view packed as a raw record changes the values the shader reads; no refusal, no must-fail | I_Lim | do not build as written |
| P0-3 | 4 (HEAP_TICKET) | "inert in the arm" is false (MEASURED); the PB-18 done bound is neither enforced nor counted | U_Lim (done ladder) + I_Lim | do not build as written |
| P1-1 | 3 (MAP) | there is no kept-page set and no eviction to move; PHYSICAL is already once per batch | I_Lim | count, then drop |
| P1-2 | 4 | prize is 0.11 to 0.63 ms, under the 1 ms go bar and the noise floor | MEASURED | no A/B claim |
| P1-3 | 1, 2 | PB-4/PB-19 rows cite the descriptor view-slot generation, not the backing identity | I_Lim | answer in text |
| P1-4 | 5 (READ_AHEAD) | no mechanism and no must-fail; the existing guard covers copies shaders write, not copies they read | U_Lim | count only |
| P1-5 | all | the arm description is wrong: the relay is on by default and the behind lane runs in the arm | MEASURED | correct the text |
| P1-6 | 2 | the 64-dword root cap is labelled KIT but no contract rule carries it, and tables are not root parameters | I_Lim | restate the motive |
| P1-7 | 0 | count omissions (computed-index share, done rung, eviction existence, thread attribution, the "ms from the table" line is a test) | I_Lim | required before stage 0 |
| P1-8 | 0 | "enable the existing TICKETS line" prints nothing with the switch off, so stage 0 cannot answer its own question | CODE | required before stage 0 |
| P2 | several | line numbers are the dirty worktree, not head; M6 cites the wrong rule; heap_buffer_pass is the whole heap; CP-A13 cited for the wrong half | CODE | fix in text |

---

## P0 findings

### P0-1 (stage 1, PRUNE): pruning fresh tables drops descriptor-array slots

CODE (`build-ringbook`, head `71b06a266`, worktree lines):
- `draw.rs:5182-5204`: the fresh-table path copies the WHOLE range `0..n` into the dynamic
  slots, with `k` from 0 to `n`, not only the entries the shader names.
- `draw.rs:5185-5186` says why, in our own words: "The whole range: a shader may index past
  the entries its used-resource list names (descriptor arrays)."
- `draw.rs:5079`: `n = (group.max_dword / 8).max(selected.last() + 1) + 1`, and
  `group.max_dword` comes only from `u.table_offset_dwords` of the used-resource list
  (`draw.rs:128`), while `selected` comes only from `RootIndexedView`s whose index is
  evaluable at bind time (`draw.rs:5063-5076`). A descriptor read per lane or read from
  memory (`Source::Fetched`, `Source::Lanes`, `Source::LanePhi` in
  `victory-shader/src/resource.rs:79-97`) contributes no offset to either.

The design's PRUNE ("Skip unread slots instead of emitting the full declared range",
section 2.1) removes exactly the whole-range write that guards descriptor arrays. A dynamic
slot that is not written holds whatever the previous table left there, or nothing, so a
computed index reads a wrong view with a perfectly valid index. That is the wrong-material
class the design itself names in section 3 and in the settled finding at the end of the
frozen contract.

Contract:
- CP-A13 (layer row, `docs/contracts/CP.md:94`): the layer "may not skip re-reading a slot
  without a stamp, because nothing tells it which slots the title changed". PRUNE does not
  change re-reading, but its premise is an exact read set. For a table a shader indexes by
  a computed value, the used-resource list is NOT the read set.
- CP-A25 (duty, `CP.md:44`): the draw must read at least every record the title wrote before
  its submit call. A pruned slot is a record the draw no longer reads.
- PB-19 (`build-zc-public/docs/contracts/zero-copy.md`): overlapping views resolve one
  backing and exact inner offsets. A pruned slot resolves none.

Named failing test: **T-PRUNE-ARRAY**. A table with entries at slots 0, 1 and 3, bound to a
shader that reads slot 3 through a per-lane index (a descriptor array), with the
used-resource list naming slots 0 and 1 only. PRUNE must refuse to the full range. The test
supplies the EXPECTED material bytes for slot 3 and MUST fail if the prune drops it. A
second case with a `Source::Fetched` descriptor (the index loaded from memory) is the same
must-fail and cannot be satisfied by any static read set.

Smallest fix: state the proof obligation as "the range the shader can index", not "the
slots the used list names". Keep the full `0..n` range for every fresh table that has any
computed-index descriptor (Fetched, Lanes, LanePhi) or any root-indexed view whose constant
is not bounded by the count, and count that population in stage 0. If that population is all
fresh tables, PRUNE has no safe delta and stage 1 is a no-op; drop it.

Note this is also why the design's "M1: a stage reads slot k; PRUNE emits a table without k"
is not enough: it is satisfiable by a test where k is a named slot, while the real exposure
is the unnamed slot inside a declared array.

### P0-2 (stage 2, PACK): typed and strided buffer views change under a raw record

CODE: the host descriptor for a buffer view is the title's four dwords, `{GPU address,
size, stride, format}` (`descriptor/host.rs:703-705` reads a record as three dwords for the
handle, and `descriptor/host.rs:6107,6141` build constants from the record words). The
design's pack replaces per-draw buffer SRVs with records in an upload buffer that the shader
indexes and resolves itself ("Requires a shader-emit change (the descriptor resolve path
reads the packed buffer)", section 2.1). A shader that today uses a typed buffer load gets
the hardware format conversion (unorm, snorm, float16, and stride for structured buffers)
from the descriptor. A raw address plus size does not carry either. Packing a typed view
makes the shader read the raw bytes, which is a different value, with a valid address.

The design names no limit and has no must-fail for it: M3 to M6 are identity and lifetime
only; P1 asserts "expected material bytes" for a bind that would exceed the cap, but not
that a typed bind is refused.

Contract: CP-A25 and CP-A13 as above (the draw must read the bytes the title's record
describes); the wrong-material lesson in the frozen contract (a valid index selecting the
wrong material is only caught by expected bytes). Also CP-A11/A12 (upload memory written
once, read once, valid to the list's reset) only holds for the RECORD buffer, not the
resource.

Named failing test: **T-PACK-TYPED**. Two binds over the same bytes, one raw, one typed
(float or unorm). With PACK on, the typed bind must refuse to the table path and be counted;
the test asserts the converted values the table path returns and MUST fail if the pack path
serves the typed bind. A strided structured-buffer case is the same test.

Smallest fix: limit PACK to views whose instruction semantics are fully described by {VA,
size, stride} and whose format is raw; refuse every typed view, count by kind, and add the
must-fail. The record's field list must be stated in the design, not left to the builder.

### P0-3 (stage 4, HEAP_TICKET): the lane runs in the arm, and the done bound is unproven

The design's premise is that the lever is inert in the measured arm: "Relay is OFF in the
arm", "the lane does not run, PUT_AT stays 0, and heap_ticket falls back to LAST_ENQUEUED"
(section 1 row 3, section 2.3). Both halves are wrong.

CODE:
- `shadow.rs:2679` declares `VICTORY_RELAY` with default `"2"`, and `shadow.rs:2697-2704`
  reads it as on when unset (`map_or(!cfg!(test), ...)`, with the comment "On by default
  (stage 2)"). The "off by default" phrase in the doc comment at `shadow.rs:2683` and in
  `host.rs:4150` is stale; the code is the truth.
- `host.rs:4092-4102`: with `VICTORY_LATE_WAIT` unset and `relay()` true, `late_stage()` is
  3, so `late_free_present()` (`host.rs:4146-4148`) is true.
- `queue.rs:111`: `cuts()` is `waits() && split() && VICTORY_CUT_WAITS != 0`, all default on.
- `queue/behind.rs:1044`: the lane is on when `(VICTORY_ASYNC_SUBMIT == 1 || thin::wanted())`
  and `started()`; `list/thin.rs:58-61` reads `VICTORY_THIN == 1`, and the arm's launcher
  sets it (`rel045-dev2-check/substrate/play-coolfox/Play-mangrove.cmd:148`).
- MEASURED, run `20261202-190231` (`.../bvh-runs/20261202-190231-mangrove-series-s-play/
  victory.log`): line 59 "submissions are prepared and sent by a thread of ours ... frames=1
  runs=64"; line 60 "list calls ... translated by threads of ours (VICTORY_THIN=1)
  threads=8"; line 3373 "submissions prepared by a thread of ours, per frame ... that thread
  worked 4.1 ms". The switch list at line 10 has `VICTORY_THIN=1` and no `VICTORY_RELAY`.

So `preparing_put_at` (`queue/behind.rs:495`) is called in the arm, PUT_AT is set, and
enabling `VICTORY_HEAP_TICKET` would be live, not inert. The design's conclusion ("the
substrate is a separate decision with its own cost, this stage does not turn it on") is
void: the substrate is already on.

That matters for correctness, not only for the plan. The acceptance test at
`descriptor.rs:317-329` is only `enqueued != 0 && ROUND_COVERS > enqueued`, where
`enqueued` is PUT_AT or the latest submit call. Nothing bounds it by the first moment the
title can have been told the work is done. The frozen PB-18 says the epoch is exactly that
window, and CP-A2's layer row (`CP.md:82`) says reading later is legal "as long as the title
cannot have been told (fence value, frame event) that the work was done before the read
happened". The lane that makes the lever pay is also the one that hands the present ahead
(`late_free_present`), which is the PB-23 shape already measured on this rig. Which signal
authorises reuse of descriptor heap bytes is U_Lim: GX-A31 (`GX.md:45`) says the frame
events' licensing of reuse is not written anywhere, and PB-18 itself says "'Relevant done'
must be ESTABLISHED, not assumed".

The design states the right condition ("a round begun after handoff is legal while no done
signal for that submission reached the title ... Counted"), but neither the code nor the
plan establishes or counts it. TICKETS[0]/[1] count rounds found over or waited for, not the
rung. M12 to M15 cover the stale asking, a round begun before the handoff, a missed pre-call
write, and a false prize; none covers a round begun after a done signal.

Named failing test: **T-TICKET-DONE**. With the lane on and `VICTORY_HEAP_TICKET=1`, take a
done signal the title can read for the submission (an origin token or a fence value), then
let a round begin, then prepare. The round must be refused and counted as the "source read
after the relevant done" rung. Today it is accepted and TICKETS[0] counts it as a saving.

Smallest fix: add a per-submission done stamp (the first done signal the title can read
after its call) to the acceptance test, refuse a cover when a round begins after it, and add
the rung counter; or leave HEAP_TICKET off until a count with the lane on measures the rung
and the ladder outcomes. Do not ship the enable on the design's current text.

---

## P1 findings

### P1-1 (stage 3, MAP residual): the thing to move does not exist, and the trim is already done

CODE:
- `xmem.rs` has no kept-page cache and no eviction. The only "evict" hits are comments in
  `resource.rs:3886` and `host/card_steps.rs:1107`; views are removed on unmap and on free
  (`xmem.rs:2610,2751,2428`). A retained view holds its Slice (`Arc<Section>` + index), so
  the section cannot die under it. There is no "past-bound" set to move to a background
  thread, and the title itself unmaps (`MEM-A14`, `MEM.md:51`). Adding an eviction would be a
  new mechanism on title-visible mappings, the riskiest thing in the design (WT-A1,
  `WT.md:19`; WT-A3, `WT.md:21`; MEM-A23, `MEM.md:60`), with no measured cost to recover.
- PHYSICAL is already taken once per batch when `map_decouple() == 0` (`xmem.rs:2116-2126`)
  and once per range under the arm's `VICTORY_MAP_DECOUPLE=3` (`xmem.rs:2099-2114`), not per
  page. The design's "take PHYSICAL once per coalesced run rather than per page" is present.
- The only remaining item is `let_the_waiters_in` (`xmem.rs:1990-1996`), a yield of at most
  5 ms that exists to keep the title's own mapping call from starving (the freeze work,
  `MAX-FREEZE-LOCK-1.md`). Trimming it re-risks the freeze; the design's M11 rightly keeps
  the bound, which leaves nothing to trim.

MEASURED in the arm (run 190231): line 3780 "7 page-mapping copy batches as 1183 ranges one
at a time; the views' lock waited 0.67 ms ... (the longest 0.04 ms)" per 1.0 s; line 3077
0.52 ms per 1.4 s. That is the whole mapping-copy population, not a per-frame prize.

Contract: MEM-A14, MEM-A16, MEM-A23, WT-A1/A3 are the guards the design lists; they are
right, and they are why a NEW eviction must not be built without a measured cost to
recover. PB-9 (lock order) is the second reason.

Named failing test: **T-MAP-EVICT-CONTROL**. A positive control that an injected unmap in
the batch path is counted as eviction ms. The stage-3 count must be able to come back
"nothing to move"; with the current code it must, because no such unmap exists. A count that
reports eviction ms with no injected control is blind.

Smallest fix: drop stage 3 unless stage 0 finds a kept-page set and its eviction on the
mapping path, and rename the lever to what it is (PHYSICAL fairness yield), or leave it out.

### P1-2 (LEVER 3): the prize is under the project's own go bar

MEASURED: the design's own cited figure is a mean of 0.63 ms submit wait over run 190231
(`DESC-SITES-1.md:92`), and the arm's steady lines print 0.11 to 0.18 ms waited
(`victory.log:3353,3783`, format "0.42 ms (0.11 ms waited for)"; the second figure is
SYNCED[6], the round wait, `descriptor.rs:452,758`). DESC-SITES was already judged
DO-NOT-BUILD because "0.63 ms wait < the >= 1 ms bar" (`DESC-SITES-1.md:93`). Enabling
HEAP_TICKET can only remove what is there, so its ceiling is the same 0.1 to 0.63 ms, under
the design's own noise floor (0.4 to 1.2 ms). No A/B pair can resolve it; at most Coz can
attribute it.

Named failing test: **T-TICKET-PRIZE**. A count that prints TICKETS[0], TICKETS[1] and
SYNCED[6] as separate numbers per frame, with a positive control (a synthetic submission
prepared after a round began reports TICKETS[0] = 1). A run where the only printed number is
a total pass time cannot support a prize.

### P1-3 (PB-4 / PB-19 rows): wrong identity cited

The design says PB-19 is "KEPT by reusing the existing record identity
(`descriptor/host.rs:278,703`)" and PB-4 by keying the pack cache on "generation". The
mechanism at `descriptor/host.rs:278` and `:703-705` is the host view heap slot identity:
`[VIEW_TAG, view index, view-slot generation]`, whose generation changes when that slot is
reused. It is not the backing identity. The backing identity in our tree is the Slice:
`Arc::ptr_eq(section) && index` (`xmem.rs:1931-1934`, `view_matches`), with
`memclass::generation` (`memclass.rs:122-126`) raised by protection and reservation changes.
`Section` has no generation field (`xmem.rs:687-698`); identity is the Arc.

Consequence: a pack cache keyed on the host virtual address can serve a record whose page
was freed and replaced at the same address (`XMemFreePhysicalPages`, `xmem.rs:1149-1182`,
then a new allocation placed there). PB-4's must-fail names exactly this ("freed handle
reused, old home resolves as new backing").

Named failing test: **T-PACK-GEN**. Free the section behind a packed buffer view, allocate a
new page, place it at the same host address, serve the packed record: the test asserts the
NEW bytes and MUST fail if the old record is served. The same test with a protection change
that raises `memclass::generation` is the second half.

Smallest fix: key the pack cache on `(Arc::as_ptr(section), index)` plus the `memclass`
generation, exactly as `view_matches` does, and cite `xmem.rs:1931` instead of the host
handle.

### P1-4 (READ_AHEAD): no mechanism, and the existing guard is one-sided

CODE: `host/ahead.rs` is absent (only `texture/ahead.rs`); `Batch::refresh_front` exists at
`host.rs:15609` and `refresh_ahead` at `host.rs:15734`. The guard for copies under flights is
`stale_under_flights` (`host.rs:5256-5294`): it lists copies for steps whose
`Shadow::writes_pending()` is true, i.e. copies the shaders WRITE. It says nothing about a
copy a flight only READS. A background pre-refresh for a queued submission writes title
bytes into that shared copy while an earlier flight may read it at execution.

Two distinct hazards, neither named in the design:
- If "queued" means translated but not yet handed to us at Execute, the refresh can land
  before the title's submit call and miss a write made between the refresh and the call
  (CP-A25 duty).
- If "queued" means already handed over, the refresh is legal only while no done signal for
  that submission reached the title (PB-18, CP-A2 layer row). With the present sent ahead
  (`late_free_present`), that window can be short.

Named failing test: **T-AHEAD-DONE**. Queue a submission, send the present ahead, take the
done signal the title can read, then let a pre-refresh of its copies run: the refresh must be
refused (or the copies must not be refreshed) and the rung counted. A second case: a title
write between the pre-refresh and the submit call must be seen.

Smallest fix: keep READ_AHEAD at count only, and state which guard it would use (both
flights that read and flights that write) before any build. The design's own "COUNT FIRST"
is right; the text should say the count is not a contract answer (U_Lim).

### P1-5: the arm description is wrong in three places

MEASURED, switch list at `victory.log:10`: `VICTORY_THIN=1`, `VICTORY_RELAY_COPY=1`,
`VICTORY_MAP_DECOUPLE=3`, `VICTORY_MAP_THREADS=1`, `VICTORY_LAND_ON_HELPER=1`,
`VICTORY_TABLE_SAME=1`; no `VICTORY_RELAY`, no `VICTORY_ASYNC_SUBMIT`, no
`VICTORY_HEAP_TICKET`, no `VICTORY_CPU_CARD`.

- The relay is on (default 2), so the behind lane runs (P0-3). "Relay is OFF in the arm" is
  wrong in section 0.2, section 1 row 3 and section 2.3.
- `VICTORY_RELAY_COPY` defaults to 0 as the design says (`host.rs:4201`), but the arm sets
  it to 1 (`Play-mangrove.cmd:133`). Lever 6's "relay is off in the arm" premise for the
  fetch path is therefore wrong; the fetch path is live.
- `VICTORY_TABLE_SAME=1` is confirmed in the arm (design correct).

Named failing test: none needed; this is a measurement fact. Fix: quote the run's switch
list in the design instead of deriving the arm from code defaults.

### P1-6: the 64-dword root cap is not a KIT rule, and it is not why tables exist

The design labels the cap KIT ("PC API page shipped in the contract set; the console
inherits it", section 2.1). No rule in `W\docs\contracts\` carries it: grep for "root
signature" and "64 dword" finds only GX-A28 and GX-A30, about bundles and list state. A host
D3D12 limit is I_Lim, not KIT, and the contract map's "Root-signature cap (KIT, D3D12 64
dwords)" must be relabelled.

CODE: the root signature already sets `CBV_SRV_UAV_HEAP_DIRECTLY_INDEXED` and
`SAMPLER_HEAP_DIRECTLY_INDEXED` (`victory-shader/src/emit/host.rs:262-263`), and descriptor
tables are not root parameters at all: only per-stage user data and named root views are
(`emit/host.rs:178-214`). The max named root views mentioned anywhere in the tree is eight,
and the user-data spill is what the 64-dword budget was spent on (`lower.rs:3572-3576`). So
the PACK route's stated purpose ("bypass the 64-dword root cap") is not a problem our tree
has. The real prize, if any, is the per-slot table make cost, which is a different lever and
should be counted as such.

Named failing test: **T-CAP-LABEL**. A contract-map check that every rule id cited exists in
`W\docs\contracts\` with the claimed class; the cap row fails it today.

### P1-7: stage 0 count omissions

Stage 0 must be able to answer each question it is asked. Missing:
- (a) the share of fresh tables that carry a computed-index descriptor (P0-1's population);
  without it neither PRUNE nor PACK can be sized or refuted.
- (b) the done rung for heap rounds (P0-3): a counter of rounds begun after a done signal the
  title could read, and of covers refused for it.
- (c) whether any eviction exists and on which thread (P1-1), with the injected positive
  control.
- (d) mapping time per thread: the title's mapping call, the submit thread and the mapping
  job are different costs; the design warns about this for lens B but the counter list does
  not separate them.
- (e) the table wait hook: the only wait in the table path is `settle_for_fence()` inside
  `alloc_dynamic` (`draw.rs:946-949`), so the hook belongs there, not at "the bind path near
  `draw.rs:4934`", which has no wait.
- (f) `draw.rs:1255` is not a runtime counter: it is inside `#[cfg(test)]` and prints a
  30-run micro-benchmark ("{:.2} ms from the table, {:.2} ms by slot"). Do not count it as
  an existing counter.

### P1-8: stage 0 cannot print TICKETS with the switch off

CODE: TICKETS[0] and TICKETS[1] are incremented only inside `if heap_ticket()`
(`descriptor.rs:317-329`), and the line prints only when a value is non-zero
(`descriptor.rs:750-757`). "Stage 0 ... enable the existing TICKETS line" with
`VICTORY_HEAP_TICKET` off therefore prints nothing, so a zero would be UNKNOWN, not zero.
This is the M15 blindness the design itself warns about, in its own plan.

Named failing test: **T-COUNT-TICKET**. With the switch off, a would-cover counter must
report, per frame, the submissions whose round would have covered them (computed the same
way but not used), and the synthetic positive control must make it non-zero. Without that,
the count cannot tell "the lever is inert" from "the counter never ran".

---

## P2 findings

- **P2-1 line numbers.** The design's line numbers are the dirty worktree, not head
  `71b06a266`. `xmem.rs` `page_map_coalesce` is at 1925 in the worktree and 1879 at head; the
  difference is another agent's uncommitted pool-census change (`git status`: lib.rs,
  placepool.rs, xmem.rs, zero-copy.md modified). A builder on a clean branch off head must
  relocate every `xmem.rs` line. The design should say which tree it read, not "head".
- **P2-2 PB-18 citation.** Right file, wrong pin: cite the frozen commit `683ba6da1`, and
  note that the ringbook worktree copy is now the frozen text while head still carries the
  stale PB-1..24 copy. Otherwise a reader will "verify" against the worktree and see a
  different file from the one at head.
- **P2-3 M6 cites the wrong rule.** M6 ("refresh the packed block while a flight reads it")
  is CP-A12 (the block's lifetime is the list's) and CP-A5 (free per-list host memory only
  after the flights that read it have run). PB-18(a) is about snapshots of TITLE bytes; the
  packed block is host-written upload memory that holds records, not source bytes. The
  existing mechanism already does the right thing: `Detached` keeps `_uploads` and `_state`
  until landing (`list.rs:209-252`), and `release_tables` runs at landing
  (`host.rs:10603-10610`), while `tables_done` runs at once only for lists whose
  `host.execute` has waited (`queue.rs:166-177`). Say "allocate the block as a list Upload"
  and the lifetime is the existing one.
- **P2-4 heap_buffer_pass.** The design cites `draw.rs:1405 heap_buffer_pass` as "the
  population the pack route would move". That pass is the whole heap's buffer-view
  population, refreshed once per list ("83,000 slots a pass otherwise", `draw.rs:1409-1413`;
  CP-A13's code row in `CP.md:134`). A per-draw pack over that population would be enormous.
  The pack is per-draw root SRVs; the hook to cite for the population is the per-draw table
  plan, not the heap sweep.
- **P2-5 CP-A13 cited for the wrong half.** The design uses CP-A13 for "skips UNREAD slots,
  not re-reading". CP-A13's layer duty is about re-reading changed slots without a stamp.
  Skipping unread slots is governed by CP-A25's duty and by the read set being exact, which
  is a translation promise, not CP-A13. Keep the rule, fix the reason.

---

## Answers to the lens-A questions

**1. Descriptor pack/prune.**
(a) Missed read-set: yes, for PRUNE on fresh tables (P0-1); the code emits the whole range
for exactly this reason. (b) Dangling: not with the existing lifetime, if the block is a
list Upload (P2-3); the design's M5 is a good test but it must be written against the pack
path, not against today's path, which passes. (c) Root-cap bypass: the cap is a host limit,
not a contract rule, and the tree does not hit it (P1-6); the fail-closed test is sound but
must count the root parameters' dwords, including the tables that replace the SRVs. (d)
Identity and generation: kept by construction for the table path (one host VA per backing),
but the pack cache must key on the Slice identity and `memclass::generation`, not the host
handle generation (P1-3).

**2. HEAP_TICKET enable.**
It does not break the take_now guard: the code selects take_now exactly when the ticket is
on (`descriptor.rs:484,548`), and `writes_with(..., standing=false)` skips both the
reservation shortcut (`watch.rs:1955`) and both `answer_ahead` shortcuts (`watch.rs:1929,
1968`). I could not construct a cover that predates the handoff: ROUND_COVERS is set at the
round's end with the round's begin time and compared with a strict `>` (`descriptor.rs:271,
322,442`), and a merged preparation takes the LATEST put stamp (`behind.rs:484`), which is
the stricter bound. What is missing is the other end of the epoch: no bound by the first
done signal, and no counter for it (P0-3). Heap-sync ordering (CP-A25) is sound for
pre-call writes.

**3. MAP_CHEAP eviction / keep.**
The keep is not a cache, it is the mapping itself: `view_matches` reuses an exact Slice
(`xmem.rs:1931`), and the Slice holds the Section Arc, so a live page cannot be lost under a
retained view. I could not break retained-then-reused: freeing a page number
(`xmem.rs:1149`) does not change the section's bytes, and a new page can only match if it is
the same Arc and index, which is the same physical page. The hazard the design lists
(WT-A1/A3, MEM-A23, PB-7, PB-9) applies only if a NEW eviction is added, which is the point
of P1-1: there is nothing to evict, so the hazard is self-inflicted.

**4. READ_AHEAD.**
The hazard is real and two-sided (P1-4), and the existing guard covers only copies shaders
write. No mechanism and no must-fail are given, so the stage cannot be built on this text;
count only.

**5. The "already banked" claims.**
- PAGE_MAP_COALESCE: present and on by default (`xmem.rs:1925-1928`,
  `env != "0"`); the in-place reuse is real (`xmem.rs:1931-1935, 1974-1980`). Claim correct,
  and the design is right not to re-port it.
- HEAP_TICKET: present (`descriptor.rs:365`), off in the arm (not in the switch list), and
  NOT inert (P0-3). Claim wrong.
- table_same: present, and set to 1 by the launcher (`Play-mangrove.cmd:254`), confirmed in
  the run's switch list. Claim correct.
- root views: emitted (`emit/host.rs:196-214`), and the direct-indexed heap flags are on
  (`emit/host.rs:262-263`). Claim correct, but it weakens the PACK motive (P1-6).
- RT reserve: `1536` for the small profile (`Play-mangrove.cmd:124`), and the test that pins
  it is `release_defaults.rs:225`. Claim correct, and it is a launcher value, not an exe
  default; the design says this correctly.
- "Descriptor timing counters already present (`draw.rs:1255`)": wrong, that is a test
  (P1-7f).

---

## What I tried and could not break

- The take_now guard under HEAP_TICKET (paths above): no hole found.
- Round coverage versus the handoff, including merged submissions and the early round:
  the strict `>` plus the latest stamp makes it safe for pre-call writes.
- The descriptor-slot lifetime across a list Reset with a flight in the air: `Detached`
  holds the state and uploads until landing; `tables_done` runs at once only after
  `host.execute` for lists that ran. M5 is already satisfied by the existing mechanism.
- Retained views versus `XMemFreePhysicalPages`: the Arc keeps the section alive, and
  identity is exact.
- Cross-alias coherence under coalesced reuse: `view_matches` requires the same section Arc
  and page index, and MEM-A16 is kept by that.

## Not checked

- Donor code (ideas only; not in the tree).
- The shader emit path for a packed resolve (it does not exist), so P0-2 is argued from the
  descriptor record's fields and the instruction semantics, not from a built path.
- Cost and thread attribution (lens B). P1-2 uses our own printed counters, not a model.
- Whether the title's own descriptor heap reuse is keyed on a frame event or a fence (the
  U_Lim behind P0-3): GX-A31 says it is not written; I did not try to settle it from the
  title's code.
- `VICTORY_DESC_MIRROR_CAP` and the 925 MiB / 130 MiB heap range: not part of this lens.

## Handback summary

Verdict **BUILD-COUNT-ONLY** (stage 0, after P1-7 and P1-8), stages 1 to 4 DO-NOT-BUILD as
written (P0-1, P0-2, P0-3). The largest correction is factual and measured: the relay is on
by default and the behind lane runs in the measured arm, so the heap-ticket lever is live,
its safety question (the PB-18 done bound) is live, and its prize is 0.1 to 0.63 ms, under
the project's own 1 ms bar. The largest correctness risk is PRUNE, which would remove the
whole-range emit the code keeps for descriptor arrays. All limitations are I_Lim or U_Lim.