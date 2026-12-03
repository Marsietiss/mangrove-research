# INSTRUCTION-BOOK-DESIGN-1: the instruction book, guard removal, and the graduation ledger

REVISION 2 (2026-12-02). Answers INSTRUCTION-BOOK-REFUTE-1 (verdict BUILD WITH CHANGES,
scoped to the graduation ledger + automatic re-guard + independent byte-canary, NOT a full
instruction book). Every P0 and P1 is answered in the text with a named must-fail test and a
must-pass counterpart (section "Answers to the refute"). The two decisive claims the refute
ruled OVERSTATED are corrected in section 0. The ledger now carries the BOOK-LIVE intermediate
state the existing ringbook already implements, and BOOK-LIVE is the PRIMARY graduation target;
LEARNED (guard removal) is the exception that must justify itself on cost and coverage. The
graduation granularity is stated honestly given RING-ROUTE-REFUTE-B-1 P0-1 (the smallest live
serve unit is the registered buffer, not the ring).

Design only. No code, no cargo, no game, no subagents, no network writes, no worktree edits.
Author: design reviser (instruction-book / graduation-ledger), 2026-12-02. Ideas-only from the
reference line; nothing copied or merged.

Code baseline: `build-l5-pb14`, base commit 9207eb3 (read-only). The worktree HEAD is 8c2ad1e
(the PB-14 L5 commit on top of 9207eb3); that commit touches only l0_span.rs, lib.rs, build.rs
and shadow.rs (net -7 lines in shadow.rs after the L0 span extraction). ringbook.rs, ringhook.rs,
watch.rs, memclass.rs, upload.rs and placeonion.rs are byte-identical at both commits. Every
`file:line` below was verified in that worktree at base 9207eb3 (shadow.rs lines cited at base;
the HEAD equivalent is 7 lower). Contracts: `docs/contracts/` (WT, MEM, CP, GX, LD; A-numbered,
kit-cited, own words) and `docs/contracts/zero-copy.md` (PB-1..22). Kit GDKX 10.0.26100.9661,
paraphrased only, no kit text reproduced.

Labels: KIT (console guarantee via the contract files), MEASURED (our run/canary, or a recorded
reference run named THEIRS), CODE (this tree), THEIRS (reference package, unverified here),
GUESS (estimate). Every limitation is H_Lim / I_Lim / U_Lim per the hard rule; default
I_Lim/U_Lim, never impossibility. PB-13 stays the only H_Lim. No em dashes. Repo-relative code
paths only; no personal handles, no local user paths. Game/console names and technical
identifiers are allowed (relaxed scrub).

Sources used this revision, and why each (holy-grail rule, per source):
- graphify-notes: topic query (instruction book, graduation ledger, ringbook live mode, canary,
  re-guard). Hit RINGBOOK-1 / RINGBOOK-REVIEW-1 (the prior book design and its review, community
  126), CARD-CANARY-1, the ringbook note_guard_write / live_pages nodes. Used to confirm the
  prior book line and its P0 fixes before re-reading code.
- graphify-code: NOT queried for lines. The kept graph indexes another worktree (src-current
  c651a290e), not build-l5-pb14; the brief requires verifying every citation in this baseline,
  so direct Read/Grep of build-l5-pb14 was the grounded route (the same choice both refutes
  recorded). Verified this revision: ringbook.rs:1-13/89-119/540-598/686-743, ringhook.rs:30-33,
  watch.rs:4758-4783/7507-7508/6609/702, memclass.rs:11-26/87-105, upload.rs:138-169,
  shadow.rs:7899/10555 (base), placeonion.rs:386-409 (the start+len<=end check at :398).
- graphify-kit: NOT queried directly. The contract files already cite the kit pages in own words
  with rule ids; the brief's kit rules are mapped through WT/MEM/CP/GX/LD/PB. No kit text
  reproduced; the kit's statements enter only via those paraphrased rows.
- Exa: NOT used. Down per AGENTS.md, and every fact this revision rests on is local code, the
  kit-cited contracts, or a recorded reference run (THEIRS). No web claim was needed.
- Board tail + grep (INSTRBOOK lines 2845/2850/2851, RINGROUTE-REFUTE lines 2848/2852),
  MAX-MORNING, INSTRUCTION-BOOK-REFUTE-1, RING-ROUTE-DESIGN-1, RING-ROUTE-REFUTE-B-1,
  RING-ROUTE-REFERENCE-1, RINGBOOK-1, RINGBOOK-REVIEW-1, MAX-LEONIDA-1 (#3 WRITE_SITES, #7
  PORT_DESCRIPTORS), ZEROCOPY-COMPARE-1.
- Reference package (IDEAS-ONLY): `wt_native/docs/memory-at-the-source.md` (ask cost lines 39-41,
  tell cost lines 184-194/300-301, census-then-hook-then-graduate lines 48-54, residual never-told
  writers lines 360-377). Never copied or merged.

Two premise corrections from the conductor are integrated as first-class requirements:
(1) the direct-read host pool needs NO instruction book and NO guards where the substitution
applies (RING-ROUTE-REFERENCE-1, ZEROCOPY-COMPARE-1 correction), CORRECTED this revision to carry
the ring route's conditionality and granularity (section 0, 0g); (2) the end-state is INCREMENTAL
GRADUATION via a region-level learning ledger with automatic re-guard, not a global switch (user
end-state message). Section 0 triages per part; section 4 builds the ledger.

## Answers to the refute (REVISION 2 closure table)

Each finding maps to its answer (section), a named MUST-FAIL test (fails against the broken
design/implementation, the case that proves the fix is load-bearing) and a named MUST-PASS
counterpart (the positive control). Test names are the intended `cargo test` names; the existing
ringbook tests named as models are already in the tree.

| Finding | Answer (section) | Named MUST-FAIL test | Named MUST-PASS counterpart |
|---|---|---|---|
| A-P0-1 canary window measures post-submit, not the pre-submit duty | baseline = previous submit/consume snapshot, diff at CURRENT submit (net full-frame change); submit->consume kept as a SEPARATE epoch detector; net-zero transient blind spot named (4.2) | `canary_flags_presubmit_only_writer` (a writer whose stores all land before submit, open page, book misses it: FAILS on the old snapshot-at-submit window, the write is baked into the baseline) | `canary_confirms_booked_presubmit_writer` (a booked pre-submit write is in the diff AND in the book set: numerator defined) |
| A-P0-2 REGRESSED recovery does not journal the already-happened write | journal the canary diff ranges DIRECTLY via `title_memory_written` at the canonical home; keep MEM_WRITE_WATCH armed on graduated private runs so a re-ask recovers window writes; for VIEW regions diff-journaling is the ONLY recovery (4.1) | `regressed_journals_already_happened_open_page_write` (an open-page write that already landed, no fault: FAILS if recovery relies on the re-armed guard, which faults on FUTURE writes only, and FAILS for a view region with no watch) | `regressed_private_reask_recovers_window_writes` (watch stayed armed; re-ask names the dirty pages including writes between detection and protection) |
| A-P0-3 LEARNED is config-settable, bypassing the coverage gate | config/inspector accept only UNLEARNED / BOOK-LIVE / SHADOW / REGRESSED; LEARNED reachable ONLY by runtime graduation after the gate; a config LEARNED is refused fail-closed to UNLEARNED and counted (4.1) | `config_learned_without_proof_refused_failclosed` (registry/inspector sets region:LEARNED with no runtime proof: FAILS if guards are removed) | `config_book_live_accepted_and_inert_where_uncovered` (BOOK-LIVE accepted; on a covered chunk asks_avoided>0, guards armed; on an uncovered region it falls back to asking, harmless) |
| B-P0-1 canary cost unaccounted and permanent in LEARNED | stage-C criterion becomes (tell + hook + canary) < (asking + guard) ms removed; where the canary alone exceeds the prize, LEARNED is REFUSED ON COST (I_Lim); canary scoped to LEARNED regions only; S1 measures canary ms/frame + resident bytes (4.5, 4.2) | `learned_refused_when_canary_alone_exceeds_prize` (measured canary ms >= asking+guard removed: FAILS if the region graduates on the old tell+hook-only criterion) | `learned_admitted_when_total_cost_below_prize` ((tell+hook+canary) < prize AND coverage proven -> admitted) |
| A-P1-3 BOOK-LIVE intermediate omitted (the KEY P1, adopted as PRIMARY target) | add BOOK-LIVE: guards armed, book replaces asking, miss/open-page falls back to asking; the existing ringbook live mode (verified, 4.1/4.3); default graduation target; LEARNED the further riskier step; no permanent canary needed (4.1, 4.3) | `book_live_miss_falls_back_to_asking` (model: existing `a_miss_falls_back_to_the_watch`, ringbook.rs:701; FAILS if the book keeps serving after a miss = stale copy) | `book_live_skips_asking_guards_armed` (model: existing `a_told_span_is_the_written_set`, ringbook.rs:686; asks_avoided>0, guarded_all true) |
| A-P1-1 MF7 "same frame" contradicts recovery latency; ARMING lock does not stop title writes | detection-to-reguard <= 1 frame (canary path) or same-fault (fault path); the ARMING lock (watch.rs:4758-4783) serializes guard OPERATIONS, NOT title writes (WT-A1); the title-write window between REGRESSED-set and RO-landing is recovered by the armed watch + diff journaling, not the lock; one stale submission is COUNTED, a SILENT title-visible deviation needing sign-off (4.1, 5 MF7) | `regressed_reguard_latency_bounded_and_write_journaled` (FAILS if the design claims same-frame canary recovery, or claims the lock closes the title-write window) | `fault_path_reguard_same_fault` (VEH opens the block on the fault, REGRESSED set under the guards' lock before protection lands) |
| A-P1-2 canary diff not attributed; our landings/copies pollute coverage | the canary diff subtracts (a) declared GPU landings (land_echo/compare names them) and (b) our own copy/merge write activity (the journal knows what we wrote); each exclusion gets a positive control; authority is over TITLE writes net of our declared activity (4.2) | `canary_excludes_declared_landing_not_title_write` (an injected declared landing is excluded; FAILS if it triggers a false REGRESSED) | `canary_flags_injected_title_write` (an injected title write is NOT excluded, it is flagged) |
| B-P1-1 cost-LOSS headline cherry-picks the single-ask baseline | cite BOTH ask numbers (3.5 single-ask mirror, 6.6-7.4 per-submit); the tell 5.95-6.92 was measured guards-on in check mode; the fair baseline for our per-flush route is 6.6-7.4 -> roughly BREAK-EVEN; the gate is OUR measured (tell+hook+canary) vs OUR (asking+guard) per region (0, 4.5) | (evidence framing; the runtime gate is B-P0-1's test) | `stage_a_measures_our_asking_and_tell_per_region` (S1 produces OUR numbers, not THEIRS, before any cost verdict) |
| B-P1-2 reference coverage 93.4-95.2% is a guard-fault-based upper bound | label it guard-fault-based (blind to open-page writes); the canary-based 100% target is strictly harder; the span book's canary-based coverage was never measured; the negative conclusion rests on the residual unhooked writers (THEIRS 360-377), not the 93-95% number (0, 9) | (evidence framing) | `canary_based_coverage_not_guard_fault_based` (the shadow's coverage denominator is the independent canary, not the guard-fault log) |
| B-P1-3 MF2 is one-sided (suppression only) | MF2 two-sided: (i) suppress real guard faults -> book STILL predicts from its own sources; (ii) inject fake guard faults -> book must NOT predict them (no leakage); (iii) the canary positive control (5 MF2) | `book_ignores_poisoned_guard_log` (injected fake faults: FAILS if the book leaks the guard log into its prediction set) | `book_predicts_with_guard_log_suppressed` (real faults suppressed, book still predicts the real writes) |
| B-P1-4 instruction-site hook infra not costed; open-page writer SITE discovery unsolved | the canary detects missed WRITES (byte diff), gives no rip, does NOT enumerate missed SITES; LEARNED requires the book to predict every write; open-page writer site discovery is U_Lim with no cheap mechanism today; the practical graduation is BOOK-LIVE for allocator-span regions whose writers are all hooked; instruction-level coverage is a research direction, not a build plan; indirect stores are not marked "hookable" without costing the per-instruction hook infra + discovery loop (2, 3, 9) | `canary_diff_does_not_enumerate_missed_sites` (FAILS if the recovery path claims to learn a booked SITE from a byte diff; a diff -> REGRESSED, not a new site) | `book_live_covers_allocator_span_regions` (BOOK-LIVE serves the ring's hooked allocator spans today) |
| A-P2-1 MF4 ambiguous (refusal vs physical-page keying) | commit to REFUSAL for aliased regions (fail-closed); MF4 tests the refusal; a late-mapped alias after graduation is caught by the canary diff at the canonical home -> REGRESSED (named backstop); MF4b (physical-page keying) is separate, not built now (5 MF4) | `aliased_region_refused_from_learned` (a region with a registered alias must NOT reach LEARNED by=Book; FAILS if it graduates) | `late_alias_after_graduation_regresses` (a late alias write is caught by the canary diff -> REGRESSED) |
| A-P2-2 pieces 0/1 writers unknown until census | the triage table marks pieces 0/1 "epoch observer coverage UNKNOWN until census maps their writers"; S1's census must enumerate 0/1 writers before claiming the observer covers them (0, 4.2) | `pieces_01_observer_coverage_requires_census` (FAILS if observer coverage of 0/1 is claimed without the census) | `census_maps_pieces_01_writers` (S1 enumerates them) |
| B-P2-1 MF1 primary leg tests the detector, not title-writer coverage | MF1 requires BOTH legs: (i) neutered real title writer hook -> book misses a real TITLE write -> canary catches + REGRESSED (the COVERAGE test); (ii) raw store from our own thread -> canary catches + REGRESSED (the DETECTOR test); each names the claim it refutes (5 MF1) | `neutered_title_hook_missed_write_caught` (leg i, coverage) | `raw_store_from_our_thread_caught` (leg ii, detector) |
| B-P2-2 MF10 must cover every NEW hook's wiring | MF10 is per-hook: every added site (the ten-path set + any instruction site) gets a wiring test (fake Regs/stub slot, assert booked + return address restored); a mis-wire passes the book-direct test but fails the wiring test (5 MF10) | `new_hook_miswire_fails_wiring_test` | `every_ten_path_hook_wiring_tested` |
| B-P2-3 LEARNED bar strict, may admit few regions; provisional | the 4.4 bar is for LEARNED (guard removal), deliberately strict; graduation is PROVISIONAL (the canary+re-guard is the permanent net, with its cost); "every writer CLASS exercised" != every SITE; the practical incremental win is BOOK-LIVE; the end-state number is asking+guard ms removed over BOOK-LIVE and LEARNED SEPARATELY (4.3, 4.5) | `learned_coverage_is_window_provisional` (FAILS if the design claims absolute coverage of all possible writes from a finite window) | `book_live_chip_away_is_the_practical_win` (BOOK-LIVE removes asking for covered regions at the lower bar) |
| RING-ROUTE-REFUTE-B-1 P0-1 granularity (co-owned) | the smallest LIVE-SERVE unit through the existing placed serve is the REGISTERED BUFFER (ring+3+4), not the ring; per-piece graduation inside a substituted buffer is inert today (I_Lim); BOOK-LIVE on the COPY route graduates per booked chunk/refresh range (works today); the ledger states the unit per path (0g, 7) | `ring_only_placement_cannot_serve_registered_buffer` (a 27 MiB ring-only placement: placed_for returns None for the 0xae00000 key, start+len > end; FAILS if S2 claims a live ring-only serve) | `whole_registered_buffer_placement_serves_at_bias` (a placement covering the whole registered range serves at bias 0xb00000) |
| Claim 1 REDUNDANCY overstated | the substitution SHAPE applies uniformly, but LIVE SERVE is unconditional only for the GPU-RO pieces 0/1/2 (38 MiB, read-safe; 0/1 card-serve path UNKNOWN until census); pieces 3/4 (147 MiB, GPU-writable) are SUBSTITUTABLE-CONDITIONAL on bus cost, else REFUSED to the copy route with declared landings (PB-13), NOT book-graduable; the serve unit is the whole registered buffer (0, 0g) | (table correction) | `triage_marks_3_4_conditional` (the table no longer marks all five YES unconditionally) |
| Claim 2 COST-LOSS overstated | the negative conclusion is sound on COVERAGE (residual writers never told), NOT on a proven cost loss; tell vs the per-submit ask is roughly break-even; the tell was guards-on check-mode; the coverage figure is a guard-fault-based upper bound (0, 4.5) | (framing correction) | `cost_gate_uses_our_measured_numbers` (the gate is OUR tell+hook+canary vs OUR asking+guard, not THEIRS 3.5) |

WHAT THE REFUTE COULD NOT BREAK, KEPT VERBATIM IN THIS REVISION: the PB-13 hard floor and its
exclusion handling (4.7, MF6); the kernel-write hook (WT-A20/A22, 2c, MF5); the contract map's
rule ids (section 1, all resolve); the honest submit-thread bound (4.6); triage-first (section 0,
K11); per-region isolation (4.1, PB-4 generation); the must-fail discipline; and the headline
(the book is largely redundant for the pool, the ledger + canary are the added value).

## 0. THE PREMISE, TRIAGED PER PART (corrected)

The user's hypothesis: use the live inspector, the census and the hooks to see exactly which
title instructions write and read a region; build the INSTRUCTION BOOK for it; then remove the
4 KB page guards because we know when the title writes it.

THE CORRECTION (THEIRS + CODE, RING-ROUTE-REFERENCE-1, ZEROCOPY-COMPARE-1): the direct-read host
pool needs no book and no guards where the substitution applies. On that route the card reads
the guest's PC memory live; there is no landing copy, so no put-back hazard; correctness rests
on the guest's OWN FENCED REUSE of ring chunks (GX-A10) plus honest done signals, not on a writer
book. The elaborate writer coverage belongs to the BOOK/MIRROR line, which is PARKED (THEIRS: the
mirror fed by the book stayed UNUSED because the book misses 11-19% of the ring's written pages,
rtold4/5). The instruction book is NOT what makes direct-read work.

THE TRIAGE, per part of the upload buffer (the 185 MiB reservation at title+0x1e8649f, five
pieces; THEIRS rpool1 layout, RING-ROUTE-DESIGN-1 section 0b). CORRECTED this revision: the
original table marked all five "YES" unconditionally; the refute ruled that OVERSTATED. The
substitution SHAPE (one committed host region answering the reservation, the split/commit/map/
protect no-oped) applies UNIFORMLY. The LIVE SERVE (the part that removes guards + asking + copy)
is NOT unconditional for all five:

| Part | Bytes | Class | Substitution SHAPE | LIVE SERVE (removes guard+ask+copy) | Book needed as dirty-set source? |
|---|---|---|---|---|---|
| pieces 0+1 | 11 MiB | GPU_RO cached/WC | YES (uniform) | read-safe (no GPU store); card-serve path UNKNOWN until census (outside the registered 0xae00000 key, the card may not read them through placed_for) | NO if live-served; epoch observer coverage UNKNOWN until census maps their writers |
| piece 2, the RING | 27 MiB | GPU_RO WC | YES (uniform) | the proven GPU-RO part; BUT through the existing placed serve it is served only as part of the WHOLE registered buffer (0g), not alone | NO if live-served; only the epoch observer |
| piece 3 | 47 MiB | WC, GPU-writable | YES (uniform) | SUBSTITUTABLE-CONDITIONAL on bus write cost (census/GPU probe); else REFUSED to the copy route + declared landings (PB-13) | NO; a GPU-written region cannot graduate by CPU book alone (PB-13 floor) |
| piece 4 | 100 MiB | cached NONCOHERENT, GPU-writable | YES (uniform) | SUBSTITUTABLE-CONDITIONAL on bus cost (the biggest risk, CPU reads it too); else REFUSED to copy + declared landings (PB-13) | NO; PB-13 floor |
| the registered 0xae00000 buffer | 174 MiB | ring+piece3+piece4 | YES | the SMALLEST LIVE-SERVE UNIT through placed_for (0g); all-or-nothing, gated on EVERY piece's coverage + bus cost + epoch | NO if live-served |

CODE (the G-5 block, verified at base): `title_memory_onion` is called only on a fresh COMMITTED
allocation (xmem.rs:274-276); the pool reservation is a PLACEHOLDER (xmem.rs:166, no MEM_COMMIT),
so onion never fires for it; the pieces commit at a fixed base, so onion never fires for them
either. `private_whole` (inplace.rs:737-747) requires MEM_COMMIT + MEM_PRIVATE + PAGE_READWRITE +
one region; a placeholder fails it and a SEC_RESERVE section view (xmem.rs:397, 1065) is
MEM_MAPPED, not MEM_PRIVATE. `upload::reserve` (upload.rs:138-169) ALWAYS adds MEM_WRITE_WATCH
(line 162), which the direct-read route must not. These are the blockers the substitution removes
by never letting the five pieces exist.

CORRECTED CONCLUSION (Claim 1 REDUNDANCY, ruled OVERSTATED not refuted): the instruction book is
REDUNDANT as a dirty-set source for any pool piece that IS live-served. The live serve is
unconditional only in CLASS for the GPU-RO pieces 0/1/2 (38 MiB, read-safe, no GPU store); for
the GPU-writable pieces 3/4 (147 MiB, the bulk) it is SUBSTITUTABLE-CONDITIONAL on the bus write
cost, else REFUSED to the copy route with DECLARED landings + compare (PB-13), and the book is
NOT a dirty-set graduate for them either (a GPU-written region cannot graduate by CPU book
alone). And the serve unit through the existing placed serve is the WHOLE registered buffer
(0g), so "covers all five pieces" is an end-state conditional on coverage + bus cost + epoch +
whole-buffer granularity, not a present fact. The "no landing copy so no put-back hazard" clause
holds only for fully live-served pieces; a hybrid piece keeping a card copy (poolfill) has a
landing and the mirror's guarded write-back hazard (THEIRS rmirror17b), and RING-ROUTE-REFUTE-B-1
P0-1 shows the hybrid reintroduces asking, landing and put-back. Aliased section pages and
non-pool multi-allocation spans remain legitimate book candidates (the substitution refuses
them). The book's only legitimate role for the live-served pool is the PB-18(c) epoch OBSERVER,
which RING-ROUTE-DESIGN-1 S1 / MC2 builds; this design consumes its counters, does not rebuild.

CORRECTED COST CLAIM (Claim 2 COST-LOSS, ruled OVERSTATED not refuted): the original headline
"tell 5.95-6.92 vs ask 3.5 = LOSS" cherry-picked the reference's SINGLE-ask-per-frame mirror
number. THEIRS memory-at-the-source.md:39-41 gives BOTH: about 3.5 ms with ONE ask, and 6.6-7.4 ms
when asked at EVERY submission (rsplitm1, rmirror17b). Our copy route asks per flush (PB-22), so
the FAIR baseline is the per-submit ask 6.6-7.4, against which the tell 5.95-6.92 (THEIRS:191,
and 6.5-6.7 at :300-301) is roughly BREAK-EVEN or slightly cheaper, NOT a clear loss. The tell
was measured in NATIVE_RING=check/compare mode with guards ON (THEIRS:184-194), not a graduated
guards-off state; the hybrid rhyb1 tell with guard classification was ~15.8 ms (ring design 5),
pure observer hooks cheaper. The 3.5 is THEIRS, not ours; our asking is ~4.5 ms total (4.6) and
our measured write-watch asking is ~2.0-2.2 ms median (board 13:0x), our per-flush cost
unmeasured. The 93.4-95.2% coverage figure (misses 4.8-6.6% best, THEIRS rclass2) is
GUARD-FAULT-BASED (check mode compares book vs write-watch), an UPPER bound blind to open-page
writes; the span book's true canary-based coverage is unknown and likely LOWER. So the negative
conclusion is sound on COVERAGE (the residual unhooked writers never told, THEIRS:360-377:
+0x4f45bc memcpy, node tails), NOT on a proven cost loss. The actual gate is OUR measured
(tell + hook + canary) vs OUR measured (asking + guard) for the region (4.5), never THEIRS 3.5.

WHERE THE BOOK-THEN-UNGUARD HYPOTHESIS ACTUALLY APPLIES: regions the substitution REFUSES.
Per RING-ROUTE-DESIGN-1's refusal list and the contracts:
- aliased / section-view pages (PB-2, MEM-A16: one physical page at many addresses; a private
  pool cannot hold them coherently). The section-holder line is a separate design.
- GPU-written regions (PB-13 H_Lim floor; 4.7): shaders/DMA store there, the CPU book cannot see
  those writes, so they cannot graduate by this method alone.
- multi-allocation spans that cannot be substituted (PB-6) and are not the pool: the private
  heap's 1.3 GB (the private-wiring line), other WC pools (1e1d4db shader-written).
- any region whose CPU readers forbid PC-memory live serve, or whose shape the census cannot
  match (U_Lim until stage A).
For these, the book-then-unguard hypothesis is the candidate, and the graduation ledger is how
it is attempted safely region by region. The PRACTICAL graduation for the allocator-span regions
(the ring and the pools whose writers are hooked) is BOOK-LIVE (4.3): guards stay armed, the book
replaces asking, a miss falls back to asking. LEARNED (guard removal) is the further, riskier
step, reserved for regions where the canary cost is affordable and coverage provable (4.5).

THE END-STATE (user): if done for EVERYTHING, the whole submit-thread guarding could go; best
case the submit thread is "basically just standing around catching flies". The actual plan is
the fallback: KEEP guarding and watching the sections not yet learned, and chip away region by
region. Section 4 builds that ledger; 4.6 states the honest bound (the submit thread does NOT go
idle; descriptor translation and remaining copies stay).

## 0g. GRADUATION GRANULARITY (co-owned with RING-ROUTE-DESIGN-1, answers its refute P0-1)

The ledger is CO-OWNED with the ring route. The ring route consumes these state definitions;
this section states the unit that can actually graduate TODAY, per path, so neither design
overclaims per-piece graduation inside a substituted buffer.

VERIFIED CODE (base 9207eb3): `lookup_with` resolves the registered buffer key and calls
`placed_for(key.0, len)` with `len = entry.end - key.0` = the WHOLE registered 0xae00000 range
(shadow.rs:10544/10555 at base; HEAD 10537/10548). `placed_for` returns None when
`start.saturating_add(len) > placement.end()` (placeonion.rs:398; RING-ROUTE-REFUTE-B-1 cited
:405, the check is at :398, substance confirmed). The registered range is exactly ring + piece3
+ piece4 (0x1b00000 + 0x2f00000 + 0x6400000 = 0xae00000).

THREE DIFFERENT UNITS, stated honestly:
1. LIVE-SERVE (substitution, LEARNED by=Substitution): the smallest unit through the EXISTING
   placed serve is the WHOLE registered buffer [pool+0xb00000, pool+0xb900000), or the whole
   0xb900000 reservation. A ring-only 27 MiB placement CANNOT serve the registered buffer key
   (start+len > end -> None -> the buffer falls to the copy path, the live arm is inert). So
   per-piece graduation INSIDE a substituted registered buffer does NOT work as written: the
   no-ops leave no views and no guards for pieces 3/4, and a hybrid poolfill is a NEW card-copy
   route with its own asking + landing + put-back (RING-ROUTE-REFUTE-B-1 P0-1). This is I_Lim
   (the serve is keyed by the buffer, not the run range); a per-range placed serve is new
   integration the ring route must name and test, not built here. The ledger therefore marks
   LEARNED(by=Substitution) at the REGISTERED-BUFFER region id, all-or-nothing, gated on every
   piece's coverage + bus cost + epoch. Pieces 0/1 are outside the registered key; their
   card-serve path is UNKNOWN until the census maps it.
2. BOOK-LIVE (copy route, guards armed): the unit is the BOOKED CHUNK / the refresh range that
   lies wholly inside one booked chunk with no miss and full 4 KiB pages (ringbook.rs:564-598,
   `find_holding`). This is FINER than the registered buffer and WORKS TODAY on the copy route
   (shadow.rs:7899 at base consumes it). The existing live mode is scoped to the ring's booked
   allocator-span chunks; the ledger extends it per region to other allocator-span regions whose
   writers are hooked. So per-region chip-away IS possible on the copy route via BOOK-LIVE, just
   not via live-serve substitution inside the pool.
3. LEARNED by=Book (copy route, guards removed): the unit is the LEDGER REGION (reservation
   identity + PB-4 generation). Coverage must be proven per region; aliased and GPU-written
   regions are refused (MF4, MF6). The permanent canary runs per graduated region.

REGION ID SCHEMA (shared, the ring route exports/consumes): for pool pieces, the
placepool::piece_split Piece record (reservation base, piece offset, len, protect, class,
allow_uav, gpu_ro) + map_event classification; for the substitution unit, the registered-buffer
region id; for book regions, the reservation identity (base + len + class + site RVA) + PB-4
generation. A remap invalidates the identity (PB-4). The ledger keys writers by region so a
writer shared by the book and the epoch observer is counted once.

## 1. CONTRACT MAP FIRST (rule -> what the design does -> KEPT / SILENT / UNPROVEN + test)

The console contract is question 1. Where the kit is silent it is named SILENT and
counted/measured, not treated as licence; a title-visible change there needs sign-off. This map
was verified sound by the refute (every id resolves); it is kept, with three clarifications the
refute's P1s require (WT-A1 / ARMING, PB-22 / watch armed, PB-12 / recovery).

WHAT GUARANTEES THE GUARD TODAY: WT-A19 / CP-A25 (the journal duty). Every write that
happens-before the title's submit call must be in the journal before the work reads it. For VIEW
memory the mechanism is the read-only guard + the vectored write-fault handler (watch.rs
`on_write`, `guard` arms PROTECTED/ARMING) that opens the block and notes it written; for PRIVATE
runs it is MEM_WRITE_WATCH + the asking walk (lowprivate.rs, watch.rs `kernel_written` :702).
Removing the guard replaces that mechanism with the book. The book must discharge the SAME duty
(every pre-submit write seen) or the region must be served live (no copy, so the duty is moot,
CP-A14). BOOK-LIVE keeps the guard armed and falls back to asking, so the duty is discharged by
the existing net; LEARNED (guards off) must discharge it by the book + the permanent canary.

| Rule | What it says (own words) | What the design does | State + test |
|---|---|---|---|
| WT-A1 (KIT GUARANTEE) | A title thread may write writable committed memory at any moment, no fault, no wait for GPU activity. | Guards today deviate (fault+open, timing-only). LEARNED restores WT-A1 there. BOOK-LIVE keeps guards (the deviation stays, counted). The ARMING lock (watch.rs:4758-4783) serializes guard OPERATIONS, NOT title writes: a title store between REGRESSED-set and RO-landing lands on a still-open page (the comment at watch.rs:4791-4794 says so). | KEPT (improved by LEARNED). The title-write window is recovered by the armed watch + diff journaling, NOT the lock (A-P1-1). Test MF3/MF7, `regressed_reguard_latency_bounded_and_write_journaled`. |
| WT-A19 / CP-A25 (KIT duty) | Every pre-submit write is in the journal before the work reads it; a post-call write is the title's race (freedom), unless a title wait held the list. | The book is the dirty-set source for a graduated COPY-route region; it must be complete over the PRE-submit interval. The coverage canary's window is baseline=prev submit/consume, diff at CURRENT submit (A-P0-1). For a live-serve region there is no copy, duty moot. | UNPROVEN until shadow coverage (stage C). Test MF1/MF2/MF8, `canary_flags_presubmit_only_writer`. |
| CP-A2 (KIT, read moment SILENT edge) | Reading up to the card's execution is legal if the title cannot have been told done before the read. | Live serve rests on this; book-then-unguard COPY route reads at submit as today. | SILENT edge GX-A31 counted. Test MF9 (epoch). |
| CP-A14 (KIT) | CPU and GPU share one address space and one copy; every copy of ours is a layer artefact; never write a byte into title memory neither the title nor a shader stored. | Live serve restores one memory. A book-driven COPY still has a landing: the title-wins / put-back duty stays. | KEPT. Test: a graduated copy region's landing never overwrites a newer title write (the RING-PUTBACK must-fail). |
| WT-A9 / MEM-A16 / PB-1/2/19 (KIT alias) | One physical page at many addresses shows the same bytes; a write through any alias is a write at all. | COMMIT to REFUSAL for aliased regions (A-P2-1, fail-closed). A VA-keyed book misses alias writes; physical-page keying is MF4b, not built now. | REFUSED (fail-closed). Test MF4 `aliased_region_refused_from_learned`; late alias backstop `late_alias_after_graduation_regresses`. |
| WT-A20 / WT-A22 (KIT GUARANTEE) | A file / DirectStorage read writes the destination by kernel/hardware, not by title instructions; no fault, no hook; a physical-page write reaches every alias. | The instruction book CANNOT see these. The separate kernel book source (`kernel_writing` hook, files.rs / dstorage.rs) must journal them. | KEPT by hooking, not by instruction enumeration. Test MF5: a ReadFile into a learned region is journaled. |
| PB-13 (H_Lim MEASURED) | GPU DMA writes bypass the CPU dirty bit (GetWriteWatch names 0); landings must be DECLARED and compared. | GPU-written regions cannot graduate by a CPU book. They keep declared landings + compare, or a GPU-side mechanism, or stay guarded. | KEPT (the floor). Test MF6: a GPU-written region is NOT admitted to LEARNED by CPU coverage alone. |
| PB-18(c) (U_Lim, NOT ADMITTED) | A live read needs a PROSPECTIVE mechanism guaranteeing no give-back-and-retake and no title write to the read bytes from record to the consuming fence; the book is an OBSERVER until COVERAGE; canary FAIL while book 0 = coverage gap, route closed. | Graduation to live-serve requires the preventing mechanism, not a retrospective count. The ledger's LEARNED(by=Substitution) is gated on the ring route's CORRECTED epoch witness (its refute P0-2: a write-before-fence counter + a GPU-side canary arm, not the destination canary the live route lacks). | UNPROVEN. Test MF9 + the ring route's MC2/MC6 (co-owned). |
| PB-12 (KIT MEM-7) | A write to a held page loses no bytes. | Automatic re-guard on ANY unpredicted write; on REGRESSED the canary diff ranges are journaled DIRECTLY (A-P0-2), and a graduated private run keeps MEM_WRITE_WATCH armed so a re-ask recovers window writes. A missed writer never becomes a silent lost write. | KEPT by re-guard + diff journaling. Test MF7, `regressed_journals_already_happened_open_page_write`. |
| PB-10 (going-back lease) | A run going back to views holds a going-back note from before the RUNS drop until after free/restore; prepare must not remove its read-only guard. | A learned region going back to views must re-guard before the RUNS drop. For a SUBSTITUTED region the fallback must COPY OUT before release (PB-12; the ring route's corrected lowprivate::back pattern, its refute A P0-1), never release with no copy-out. | KEPT. Test: prepare_rw on a mid-back run restores the guard; the substituted fallback copies out. |
| PB-6 (host, SILENT in kit, MEASURED) | A heap span must lie in ONE allocation. | Live serve needs one allocation (the substitution). BOOK-LIVE / LEARNED by=Book on the COPY route do not (guards work on views). | N/A for copy-route graduation; KEPT for live serve. Test MC4 (ring route). |
| PB-16 / PB-17 | Restore RW before opening; placeholder coalesce keeps the GPU-RO record. | For live serve only. | N/A for copy-route book. KEPT (ring route). |
| PB-22 (asking coalesces) | One walk per reservation per flush, journal-cached, re-asked each flush. | BOOK-LIVE/LEARNED skip the ASKING WALK for the region, but a graduated PRIVATE run KEEPS MEM_WRITE_WATCH ARMED (the watch is cheap, the walk is the cost) so a re-ask on REGRESSED recovers window writes (A-P0-2). The coalescing duty is moot for the skipped walk, not for the armed watch. | KEPT. Test: asking-walk ms for a graduated region = 0; watch armed; `regressed_private_reask_recovers_window_writes`. |
| MEM-A29 / A30 / LD-A12 (KIT) | GPU read-only = no GPU store for a conforming title; such memory never needs landing. | GPU-RO regions are live-serve candidates; GPU-writable regions keep landings (the PB-13 floor). | KEPT. Test MF6. |
| GX-A10 / A12 / A21 / A31 (KIT duty + SILENT) | The title fences the end of GPU work and waits before reuse (A10); a fence value is shown only after completion (A12); the frame origin is the CPU throttle (A21); whether frame events alone license overwriting per-frame CPU memory is SILENT (A31). | The epoch observer relies on honest done signals. Our hazard: frame origin/flip are clock ticks at throttle level 0 (throttle.rs:606), so the title can run ahead. | SILENT A31 counted; UNPROVEN on our timing. Test MF9 + the event ladder / PACE_COUNT. |
| WT-A26 (SILENT) | VEH order, guard-page protection, a title applying its own protection: nothing stated. WT-M2: one title DLL adds a vectored handler. | Removing guards changes the fault surface; the title's own handler must still see only console faults. | SILENT, counted. Test: a foreign first=1 handler is never run for our handled fault (contract_wt_26). |
| MEM-A5 / A7 / A12 (KIT) | State rules / placeholder; auto-assigned addresses (low 4 GB with the 32-bit flag); physical pages are opaque, never moved. | The book's region identity is keyed by reservation; placeholder / section views are refused for live serve. | KEPT. Test: a region identity survives a remap only via PB-4 generation. |
| AL-4 / AL-6 (brief ids) | NOT present in the current docs/contracts set. The alias identity rules that ARE present are AL-1 / AL-3, cited by PB-1/2/19 and MEM-A16 / WT-A9. | Mapped to those. | Honest gap: the brief's AL-4/6 ids do not resolve here; the alias duty is carried by MEM-A16 / WT-A9 / PB-1/2/19 above. |

SILENT rules counted (title-visible change needs sign-off): GX-A31 / CP-A2 / CP-A17 (the live
read at execution); WT-A14 (a mapping change's concurrent visibility); WT-A26 (the fault
surface); frame pacing (GX-A23 hold); and the ONE-STALE-SUBMISSION cost of a canary-path
regression (A-P1-1: detection at submit, re-guard at next refresh, the affected submission read
stale bytes; bounded, detected, recovered, counted, sign-off). Removing guards itself is a HOST
mechanism choice (the kit does not promise guards); it is SILENT, counted, and the duty it
discharged (WT-A19/CP-A25) must be replaced, not dropped.

## 2. WHAT THE BOOK CONTAINS (static sites vs dynamic execution)

Per region, the book holds the set of title instructions that WRITE it and that READ it, plus
the non-instruction writers. The hypothesis needs DYNAMIC execution (the instruction actually
ran, and when, and what bytes it touched), not just STATIC existence.

THREE DISTINCT BOOK SOURCES (do not conflate them):

(a) INSTRUCTION SITES (static identity + dynamic execution evidence).
- Identity: module + RVA. CODE: `titlewrite::place` (titlewrite.rs:414-431) resolves an address
  to (image file name, offset); the instruction bytes and addressing mode are decoded by
  `titlewrite::decode::store` (decode.rs:141) at the fault; `write_sites.rs` (victory-loader)
  decodes `or byte [m],const`, `mov [m],reg/const`, vector stores and refuses rip-relative,
  stack, plain-address and register forms.
- What exists today is NOT a full writer census. CODE: `titlewrite::LEARNED` (titlewrite.rs:375)
  records rip -> (stayed, changed) counts, and `learn` writes a site to the VICTORY_WRITE_SITES
  file ONLY when it mostly leaves memory unchanged. The file is the COMPARE-FIRST rewrite list,
  not the set of all writers. `SITES` counts faulting stores per rip hash to decide sparse vs
  dense.
- DYNAMIC execution evidence today is FAULT-DRIVEN: a site is known only when its store faults
  on a guarded page. This is the blind spot: a write to an OPEN page does not fault, so its site
  is never learned. A full instruction book needs either a static scan enumerating ALL stores
  targeting the region plus a per-site execution hook, or an independent detector that sees
  open-page writes (section 3, MF8).
- B-P1-4 ANSWER (kept plain): our tree has NO per-instruction site hooks. ringhook.rs:30-33
  hooks SIX FUNCTION-ENTRY sites via callhook::hook_entry_scan (copies a prologue, ringhook.rs:19).
  Hooking an arbitrary store (inline patch, decode, relocate, rip-relative fixup) is a different,
  much more invasive mechanism, NOT costed here. The canary detects a missed WRITE (byte diff)
  but gives no rip; turning a diff into a booked SITE requires re-guarding and waiting for the
  writer to fault (a discovery loop) that may never converge for a rare writer in an unvisited
  scene. So "100% dynamic instruction coverage" has no concrete discovery mechanism for
  open-page writers' sites today (U_Lim). Indirect stores are NOT marked "hookable" without
  costing that infrastructure. The practical graduation is BOOK-LIVE for allocator-span regions
  whose writers are all hooked; instruction-level coverage is a RESEARCH DIRECTION, not a build
  plan. Test `canary_diff_does_not_enumerate_missed_sites`.
- A book line for an instruction site carries: region id, page range, module+RVA, instruction
  bytes, addressing mode, extent predicate, execution evidence (thread, frame epoch, asking
  number), and whether the target is statically resolvable or data-dependent.

(b) ALLOCATOR-STATE SPANS (the existing ringbook; dynamic extents, not instructions). THIS IS
THE BOOK-LIVE SOURCE THAT WORKS TODAY.
- CODE: ringbook.rs books chunks from the bump allocator's moving top (`+0x90` top, `+0x98`
  left), the chunk take (node `+0x10`), and the per-pass writer's three TLS arrays (`+0x8f0/
  +0x910` records 24 B, `+0x8f8/+0x918` words 4 B, `+0x900/+0x91c` transforms 48 B).
  ringhook.rs:30-33 hooks SIX sites: SLOW_PATHS [0x4d9f450, 0x4e32460], TAKE 0x5c280, GIVE_BACKS
  [0x1f75eb0, 0x24749d0], WRITER 0x325b4f0.
- These tell EXTENTS at runtime, stamped with the asking number. DYNAMIC (the state moved) but
  not instruction-level.
- MISSING vs the reference set (THEIRS ringhook.rs:17-47, ringbook.rs:257-346; verified our tree
  lacks them): the second allocator's six kinds (bases +0x77ae310, cursors +0x77ae340, read at
  tell, not hooked), the transform job (+0x4e333f0), the record filler (+0x4e4af00), the
  per-frame areas (AREA_BASE 0x8f23700, parity flip +0x3d0d80, writers +0x4f3fc40), the slot
  pools (tables 0x8f23608/0x8f23798, alloc +0x4f3fad0/+0x4f3f960, free +0x5244d50), LEFT_UNSEEN,
  and lag re-telling. RING-ROUTE-DESIGN-1 section 4 enumerates these for the epoch observer; the
  ledger consumes them, does not rebuild them. Each added hook gets its own MF10 wiring test.

(c) KERNEL / HARDWARE WRITES (not instructions; WT-A20/A22). KEPT (the refute could not break it).
- CODE: `watch::kernel_writing` (the KernelWrite window) is called by hle files.rs ReadFile /
  fread, dstorage.rs, xmem.rs, host.rs copy_mapped. It opens the destination blocks, holds them
  open for the call, then notes them written. A physical-page write (WT-A22) is told at every
  alias via `title_memory_written(at,len,pages)` (watch.rs:6609 at base).
- The instruction book misses these entirely. They are a SEPARATE book source, already hooked.
  A graduated region must keep this hook journaling its writes (MF5).

THE READ SIDE. CODE: readcensus.rs records OUR OWN code's CPU reads of title memory (Kind:
Refresh/Send/Compare/Land/CopyRun = producer; Other = consumer), per 4 KiB page, for the
home-placement gate. It does NOT census the TITLE's reads. The reference read probe (THEIRS
rreads9) showed the title barely reads the ring; nearly all reads are OURS. So the "read book"
for a region is mostly our own readers, which decide the HOME (rring7: descriptor translation
reads the ring on the CPU, so card memory made frames 800 ms+), not the guard. The title's own
reads are UNKNOWN without a no-access read probe we lack.

RUNTIME MATCHING. An instruction site matches by rip at a fault or a per-site hook; an allocator
span matches by state poll at `tell()` (once per submission); a kernel write matches by the
hook's destination range. STATIC existence never implies DYNAMIC execution. The extent predicate
turns a dynamic execution into bytes.

## 3. THE COVERAGE PROBLEM (every way a write can reach the region that the book can MISS)

For each writer class: can the live inspector / census / hook observe it, and the consequence if
missed (a silent lost write, RING-PUTBACK-1 / PB-12). This table was verified sound by the refute
and is kept; the "hookable" labels now carry the B-P1-4 caveat (infrastructure not costed).

| Writer class | Observable by inspector/census/hook? | Consequence if missed | Class |
|---|---|---|---|
| Indirect / computed stores (data-dependent address) | The instruction is statically enumerable; its TARGET is dynamic. A per-site hook reading registers at execution sees it, but that infrastructure is NOT built or costed (B-P1-4). The fault census sees it only when it faults on a guarded page. | Silent lost write. | I_Lim (hookable in principle, infra uncosted) / U_Lim (target enumeration, site discovery) |
| Block copies / fills (memcpy/memset/rep movs, inline expansions) | Imported memcpy/memmove/memset ARE wrapped (`titlewrite::import`, VICTORY_COPY_BESIDE). INLINE rep movs / compiler expansions are NOT imports, observable only by a site hook or a fault. | Silent lost write of the whole copied range. | I_Lim |
| GPU DMA writes / shader-written regions (PB-13) | NOT observable by ANY CPU mechanism: GPU DMA bypasses the CPU dirty bit, and a guard is a CPU PTE protection the DMA does not consult. | A CPU-book-graduated region that is also GPU-written loses the GPU writes. The HARD FLOOR. | H_Lim (PB-13, the only one) |
| Transform-job writer (+0x4e333f0) and second allocator (six kinds, cursors +0x77ae340) | NOT hooked in our tree (ringhook.rs:30-33 has six sites, these are not among them). Observable by ADDING the hooks (THEIRS set). | The largest miss class (THEIRS rclass1 kind misses 30,527; the job+record fix dropped to 8,932, rclass2). Silent lost write. | I_Lim (hookable, not yet hooked) |
| Write through an alias / a different view | Observable via watch::cover / alias_note / views_mapped (WT-A9) IF registered. A VA-keyed book misses it. | Silent lost write at the canonical home. | I_Lim / U_Lim (alias rate unmeasured); REFUSED fail-closed (MF4) |
| JIT / self-modifying / dynamically generated code; a module not yet loaded | A module-load event can trigger a re-scan (late-loaded modules). JIT / self-modifying NOT observable by a static scan. The title is native x64 GDK code; JIT presence UNKNOWN; WT-M2 notes one DLL adds a vectored handler. | A new writer missed until re-scan; a self-modifying writer missed entirely. | I_Lim (re-scan on load) / U_Lim (JIT presence) |
| A write from a thread / fiber the hooks do not cover | The per-pass writer is TLS-based (gs:[0x58]). A thread whose TLS index the loader moved tells 0 MB (THEIRS r1check4). A fiber or unhooked thread is missed. We lack the hardware-write-breakpoint control that reaches other threads. | Silent lost write from the uncovered thread. | I_Lim / U_Lim |
| Kernel / file / DirectStorage writes (WT-A20/A22) | NOT title instructions; the instruction book misses them. Observable via the `kernel_writing` hook (already journals). | A ReadFile into a graduated region is a silent lost write if the kernel hook is not kept. | I_Lim (hook exists) |
| A write while the page is OPEN (not currently guarded) | The guard-fault detector is BLIND here: an open page does not fault. Observable ONLY by an independent detector (byte canary, write-watch on a canary sub-region, or a hardware write breakpoint), NOT by guard faults. BOOK-LIVE handles it by requiring guarded_all and falling back to the watch (ringbook.rs:570); LEARNED (guards off) needs the permanent canary. | The shadow's "100% coverage" is FALSE if measured against guard faults alone (the blind-counter problem). | I_Lim (detector choice) |

THE CENTRAL COVERAGE FINDING: the guard-fault log is NOT an independent detector. It is blind to
open-page writes, the arming window, named late writes, and alias writes through an unguarded
view. A shadow that compares the book against guard faults (the reference ringbook `check` mode
compares book vs write-watch, the very thing being replaced) measures agreement with a blind
counter. The shadow MUST cross-check against an independent byte-level detector (MF2/MF8), with
the CORRECTED window (A-P0-1) and attribution (A-P1-2). PB-18(c): "canary FAIL while the book
reports 0 = coverage gap, route closed."

## 4. THE SAFE PATH TO REMOVING GUARDS: STAGED, WITH THE GRADUATION LEDGER

One commit per stage, behind a switch default OFF = byte-identical old path. The ledger is the
end-state mechanism (user): incremental graduation, region by region, never a global switch.
BOOK-LIVE is the PRIMARY graduation target; LEARNED is the exception.

### 4.1 THE AUTHORITATIVE LEDGER STATE MACHINE (the ring route consumes these definitions)

Every guarded region carries a state. THE STATES (authoritative; RING-ROUTE-DESIGN-1 0c/4.1
consumes them):

- UNLEARNED: guards and watch stay, exactly as today. The DEFAULT for every region. Asking runs.
- BOOK-LIVE: guards STAY ARMED; the book replaces the ASKING WALK for a refresh that lies wholly
  inside one booked chunk with no miss and full pages; a miss or an open page falls back to
  asking (the existing ringbook live mode, verified below). The asking prize is captured with the
  guard as backstop. NO permanent canary needed (the guard+watch fallback is the net). This is
  the DEFAULT GRADUATION TARGET.
- SHADOW: the book predicts, the watch STILL answers the refresh (asking NOT skipped), and the
  independent byte-canary runs alongside; disagreements counted BOTH ways. Nothing functional
  changes. This is the MEASUREMENT stage that decides whether LEARNED is worth its cost/risk.
- LEARNED: guards REMOVED for that region only. Two DISTINCT sub-paths, recorded by a `by` field:
  - by=Book (COPY route): the book is the dirty-set source; the permanent byte-canary is the only
    unbooked-writer detector; gated on the strict 4.5 bar + the cost criterion.
  - by=Substitution (LIVE-SERVE route): the region is served live (no copy, no asking, no guard),
    at the REGISTERED-BUFFER granularity (0g); gated on the ring route's epoch witness (PB-18c)
    + coverage + bus cost. NO book needed. Reported by the ring route as GRADUATED-BY-SUBSTITUTION.
- REGRESSED: a disagreement or a missed writer was observed; guards AUTOMATICALLY restored for
  that region (if they were off); the detected write is JOURNALED (below); the event counted.
  Reachable from ANY state. A region re-enters UNLEARNED or SHADOW after a fix.

THE PRIMARY PROGRESSION: UNLEARNED -> BOOK-LIVE -> SHADOW -> LEARNED, with REGRESSED reachable
from any state. SHADOW is also reachable from UNLEARNED (a region may be measured before
BOOK-LIVE). The substitution path is UNLEARNED -> LEARNED(by=Substitution) at registered-buffer
granularity, NOT via BOOK-LIVE/SHADOW (no book needed); REGRESSED from it falls back per region
(the whole registered buffer today, 0g).

VERIFIED: BOOK-LIVE IS ALREADY IMPLEMENTED (the refute's KEY P1, adopted). CODE at base 9207eb3:
- ringbook.rs:8-13 (Mode::Live header): "for a refresh that lies wholly inside one booked chunk
  with no miss recorded, the book's ranges are the written set, and the watch is not asked for
  it; the guards stay armed, and a guard fault the book did not name marks that chunk as missed,
  so the watch is asked for it again (the safety net). Nothing owned by the book is unguarded."
- ringbook.rs:564-598 `live_pages`: requires Mode::Live (:565), `crate::watch::guarded_all(from,
  to)` (:570, so an OPEN page forces the watch path, the comment :568-569 "Open pages are the
  watch's to re-arm"), full 4 KiB alignment (:573), the whole range in one booked chunk
  (`find_holding` :577), not given_back/degraded/misses>0 (:583), at least one named page (:588);
  otherwise `fallbacks += 1` and None = ask the watch. On success `asks_avoided += 1` (:594).
- ringbook.rs:540-558 `note_guard_write`: ANY guard fault in a booked chunk marks `misses += 1`,
  even inside a named span (the REVIEW-1 P0-2 fix, :552-553); `tell_miss += 1` if no span names
  it. watch.rs:7507-7508 wires the fault handler to it when ringbook::on().
- shadow.rs:7899 (base; HEAD 7892) `update_free`: polls `ringbook::tell()` once a submission, and
  if `live()` and `live_pages(from,to)` returns Some, copies the book's pages (`copy_stale`) and
  SKIPS the watch asking; otherwise falls through to `watch::writes` (the asking). This IS "the
  book replaces asking, guards stay, a miss falls back". CONFIRMED, not just the header.
- Existing tests as models: `a_told_span_is_the_written_set` (ringbook.rs:686-698),
  `a_miss_falls_back_to_the_watch` (:701-712), `a_give_back_before_the_readers_fence_is_counted`
  (:715-727), `a_reuse_before_the_reading_submission_finished_is_counted` (:730-743).
WHY BOOK-LIVE NEEDS NO PERMANENT CANARY: `live_pages` requires `guarded_all`, so any open page
forces the watch asking, and any guard fault the book did not name marks the chunk missed ->
fallback. The guard+watch IS the net for the open-page blind spot. The canary is only needed for
LEARNED (guards removed), where there is no fault net. The existing live mode is GLOBAL
(VICTORY_RING_BOOK=live) and scoped to the ring's booked chunks; the ledger makes it PER REGION
and extends it to other allocator-span regions whose writers are hooked. Instruction-level
regions (no allocator spans) cannot use BOOK-LIVE today (no book coverage, U_Lim, B-P1-4).

THE SWITCH, PER REGION (A-P0-3 ANSWER, the config gate):
- A registry `VICTORY_BOOK_LEDGER=<region-id>:<state>,...` (launch) plus a live inspector command
  to move one region between states for a one-scene A/B.
- CONFIG AND INSPECTOR ACCEPT ONLY THE SAFE STATES: UNLEARNED, BOOK-LIVE, SHADOW, REGRESSED.
  These are safe: UNLEARNED/REGRESSED keep guards+asking; SHADOW changes nothing; BOOK-LIVE keeps
  guards armed and falls back to asking where uncovered (inert, harmless). This is the
  my-settings.txt all-on trap defense: an all-on config can at most set BOOK-LIVE/SHADOW, never
  remove a guard.
- LEARNED IS RUNTIME-GATED ONLY: reachable ONLY by the runtime graduation logic after the 4.5
  gate (coverage + must-fails + cost) for by=Book, or the ring route's epoch+coverage+bus gate
  for by=Substitution. A config/inspector LEARNED is REJECTED, fail-closed to UNLEARNED, and
  counted (`config_learned_without_proof_refused_failclosed`). No proof token is accepted from
  config; the proof is the runtime's own measured gate.
- Region id = the reservation identity (base + len + class + site RVA) + PB-4 generation, or the
  Piece record / registered-buffer id for the substitution (0g). A remap invalidates it.
- Removing guards from one region NEVER touches another: the guard arming / asking paths consult
  the ledger per region and fall through to today's mechanism for UNLEARNED/SHADOW/REGRESSED.

AUTOMATIC RE-GUARD AND RECOVERY (requirement 4, the safety requirement; A-P0-2 + A-P1-1 ANSWER):
ANY observed write the book did not predict restores the guard for that region and counts the
event (state -> REGRESSED). A missed writer must NEVER become a silent lost write. The recovery
is concrete, not "the re-armed watch will journal it" (which is mechanically wrong for an
already-happened open-page write):
1. RESTORE the guard for the region (if LEARNED had removed it). The fault path is atomic with
   detection: the VEH opens the block on the fault and the ledger sets REGRESSED under the
   guards' lock BEFORE the protection lands (the ARMING pattern, watch.rs:4762-4763), so there
   is no check-then-protect gap FOR GUARD OPERATIONS.
2. JOURNAL THE DETECTED WRITE DIRECTLY. For a canary-detected unpredicted write (no fault, open
   page, already happened), the canary DIFF RANGES are fed to the journal as observed write
   events at the canonical home (`title_memory_written(at,len,pages)`, watch.rs:6609 at base).
   The diff is the witness AND the journal entry. A re-armed guard faults on FUTURE writes only;
   it does NOT retroactively journal the past one. For a VIEW region (section-backed, the
   aliased/refused book candidates) MEM_WRITE_WATCH does not apply (it is a private-allocation
   flag, upload.rs:162), so canary-diff journaling is the ONLY recovery; named.
3. KEEP MEM_WRITE_WATCH ARMED on graduated PRIVATE runs even when the asking walk is skipped
   (the watch is cheap, the walk is the cost). On REGRESSED a RE-ASK (`kernel_written`,
   watch.rs:702) names all dirty pages in the window, including writes between detection and
   protection. This recovers what the diff might miss at page granularity.
4. THE TITLE-WRITE WINDOW IS NAMED, NOT CLOSED BY THE LOCK (A-P1-1). The ARMING lock
   (watch.rs:4758-4783, `settled()` waits for ARMING to clear) serializes guard OPERATIONS so
   another asking cannot treat a block as clean while it is being protected. It does NOT stop a
   TITLE thread writing between "REGRESSED set" and "RO protection lands" (WT-A1 GUARANTEE; the
   comment at watch.rs:4791-4794: "Until finish has made a block read-only, a write to it lands
   with no fault"). A write in that window lands on a still-open page; the armed watch (private)
   or the canary-diff journaling (all) recovers it, NOT the lock.
5. LATENCY AND THE STALE SUBMISSION (MF7 corrected). Detection-to-reguard is <= 1 FRAME on the
   canary path (detect at submit, re-guard at the next refresh) or SAME-FAULT on the fault path.
   The affected submission's stale read is COUNTED, not claimed impossible: a regression costs
   ONE stale submission (bounded, detected, recovered). That is a title-visible deviation
   (SILENT), needing sign-off, NOT a silent loss. MF7 no longer says "within the same frame" for
   the canary path.

OBSERVABLE IN GAME (requirement 2): a counter line PER REGION showing its state, its `by` path,
its book coverage (predicted / canary-observed), its guard-fault count, its disagreements
(unpredicted writes, over-told lines), its canary diffs, its asks_avoided / fallbacks (BOOK-LIVE),
and the ms its graduation bought (submit-thread guard+ask ms attributable to it, SEPARATELY for
BOOK-LIVE asking-removed and LEARNED guard-removed). MAX reads which regions graduated and what
each bought. The line is emitted only when the ledger switch is on (off = no line, no counter,
byte-identical).

MONOTONIC CHIP-AWAY (requirement 3): the submit thread's guard-and-ask work shrinks as regions
graduate. MEASURED by tracking submit-thread ms attributable to guards + asking SEPARATELY from
the rest (descriptor translation, copies, list recording, card wait), per region. The existing
asking line names guard waits and protection changes (MAX-LEONIDA-1 #3: 8.6 ms waiting for guards
+ 6.0 ms changing protections, 33.5 ms all threads). The end-state claim is a NUMBER (sum of
guard+ask ms removed over BOOK-LIVE and LEARNED regions SEPARATELY), not a hope.

CO-OWNED GATE ASSERTIONS (the ring route's MC12/MC13, RING-ROUTE-REFUTE-B-1 P1-6): the ledger's
graduation call enforces, and the ring route co-owns these must-fails:
- `graduate(by=Book)` REFUSES when `gpu_written(region)` (PB-13 floor, MF6).
- `graduate(by=Substitution)` REFUSES when `!gpu_ro(region)` for the served pieces, OR the epoch
  witness is unproven, OR the bus cost is refused, OR the unit is not the whole registered buffer
  (0g). The ring route reports GRADUATED-BY-SUBSTITUTION at the registered-buffer id.
- REGRESSED for by=Substitution uses the ring route's CORRECTED fallback (copy out before
  release, the lowprivate::back pattern, its refute A P0-1; PB-12 no bytes lost), NOT a bare
  release. The ledger does not define its own release mechanism.
- The ledger's LEARNED(by=Substitution) is NOT admitted until the ring route's epoch witness
  exists (its refute P0-2: epoch_violations on take/give-back AND a write-before-fence counter
  AND a GPU-side canary arm, each with a positive control). The ledger consumes those counters.

### 4.2 STAGE A: COUNT ONLY (`VICTORY_INSTR_BOOK_COUNT=1`)

Build the book and count; change nothing. No guard removed, no asking skipped.
- Sources: the allocator spans (the existing ringbook + the extended writer set RING-ROUTE-DESIGN-1
  S1 builds), the kernel hooks (already journaling), and the instruction census (extend the
  write_sites decoder, or fault-driven discovery plus the canary; B-P1-4: site discovery is
  U_Lim, the census counts what it can, it does not claim 100% dynamic coverage).
- Counts per region: writer sites found (static), execution hits (dynamic), guard faults
  predicted / unpredicted, book lines with no guard fault (over-told OR open-page write,
  distinguished by the canary), open-page writes the canary caught, alias writes, kernel writes,
  the region's share of asking ms / guard ms / copy MB, the hook/tell cost, and the CANARY cost.
- THE INDEPENDENT BYTE-CANARY, CORRECTED WINDOW (A-P0-1): the COVERAGE canary's baseline is the
  PREVIOUS frame's consumption (or previous submit) snapshot; it is compared at the CURRENT
  submit. The net byte diff over the full inter-submit interval is the candidate write set the
  book's claimed PRE-submit set must cover. A writer whose stores all land BEFORE submit is in
  this diff (its bytes changed since the last baseline) and is flagged if the book missed it.
  The OLD window (snapshot AT submit, compare at consume) baked pre-submit writes into the
  baseline and saw only POST-submit changes (CP-A25 freedom), so it could not be the coverage
  authority; that window is kept as a SEPARATE EPOCH detector (live serve / PB-18c), not coverage.
  NET-CHANGE SEMANTICS: a write X->Y->X inside the window nets zero, harmless for the COPY route
  (submit bytes equal baseline) but NOT harmless for LIVE SERVE (the card may have read Y); the
  byte canary is sufficient for copy-route net coverage, INSUFFICIENT for live-serve transient
  writes (the event ladder + card canary are the detectors there). The transient blind spot is
  named (`canary_net_zero_transient_write` must-fail if the design claims the byte canary covers
  live-serve transients).
- CANARY ATTRIBUTION (A-P1-2): the diff subtracts (a) declared GPU landings (the land_echo/compare
  machinery names them) and (b) our own copy/merge write activity (the journal knows what we
  wrote). The canary's authority is over TITLE writes NET of our declared activity. Each
  exclusion gets a positive control: an injected landing is excluded
  (`canary_excludes_declared_landing_not_title_write`), an injected title write is NOT
  (`canary_flags_injected_title_write`). Without this, GPU-writable refused regions (pieces 3/4
  if refused, the private heap's GPU-written pages) thrash REGRESSED on our own landings.
- CANARY COST MEASUREMENT (B-P0-1): stage A measures the canary's ms/frame (snapshot write +
  compare read) and RESIDENT snapshot bytes per region. The GUESS figures (27 MiB ~ 81 MiB
  traffic/frame ~ 4-8 ms; the 185 MiB pool ~ 25-50 ms) are replaced by MEASURED numbers before
  any cost verdict. Snapshot memory counts on a 32 GB PC with ~2 GB free. The canary is scoped
  to graduated (LEARNED) regions only, never the whole pool in shadow.
- TRIAGE OUTPUT: for each region, does the direct-read substitution apply (section 0/0g)? If
  yes, the book is redundant as a dirty-set source; report that and do NOT build the book stages
  for it. If refused, report the prize share (asking+guard ms) and the coverage gap. Pieces 0/1
  writers and pieces 3/4 bus cost are UNKNOWN until the census/GPU probe (A-P2-2; the ring
  route's P1-5: the CPU census cannot see GPU traffic, default 3/4 REFUSED until a GPU-side probe).
- Must-fail: MF3 (off inert), MF10 (hook wiring, per-hook), the canary positive control
  (`canary_confirms_booked_presubmit_writer`), `canary_flags_presubmit_only_writer`,
  `stage_a_measures_our_asking_and_tell_per_region`. check.py NO NEW FAILURES; one commit;
  independent review; MAX reads.
- DECIDES: is the prize share nonzero? is the coverage gap closeable? what does the tell cost?
  what does the CANARY cost? If the prize share is ~0 or the total cost >= the prize, the region
  stays UNLEARNED or BOOK-LIVE (cost verdict I_Lim, not impossibility).

### 4.3 STAGE B: BOOK-LIVE, THE PRIMARY GRADUATION (`VICTORY_BOOK_LEDGER=<id>:BOOK-LIVE`)

The practical, affordable, SAFE graduation. Guards STAY ARMED; the book replaces the asking walk
for covered refreshes; a miss or open page falls back to asking. This captures the ASKING prize
at a MUCH LOWER bar than LEARNED, with the existing guard as backstop, and NO permanent canary.
- REUSES the verified ringbook live mode (4.1): `live_pages` (ringbook.rs:564-598) + the
  shadow.rs:7899 consumer + `note_guard_write` (ringbook.rs:540-558). The ledger makes it PER
  REGION (today it is global VICTORY_RING_BOOK=live) and extends it to other allocator-span
  regions whose writers are hooked (the ten-path set, RING-ROUTE-DESIGN-1 section 4).
- THE BAR is the existing live-mode safety, NOT 4.5's 100%-canary: the range must be fully
  guarded (`guarded_all`), wholly inside one booked chunk, no miss, full pages; else fall back.
  The guard fault is the net. A region whose writers are NOT all hooked cannot enter BOOK-LIVE
  (live_pages returns None everywhere = inert; the ledger reports it uncovered).
- PRIZE ACCOUNTING: asking-walk ms removed for the region (asks_avoided), SEPARATE from the
  guard-removed ms of LEARNED. The guard cost REMAINS in BOOK-LIVE (guards armed).
- Must-fail: `book_live_miss_falls_back_to_asking` (model ringbook.rs:701),
  `book_live_open_page_forces_watch` (a range with an open page -> guarded_all false -> None ->
  watch asked; FAILS if BOOK-LIVE skips asking on open pages), `book_live_not_a_guard_removal`
  (guards armed throughout; FAILS if BOOK-LIVE is conflated with LEARNED). Must-pass:
  `book_live_skips_asking_guards_armed` (model ringbook.rs:686), `book_live_covers_allocator_span_regions`.
- check.py; one commit; review; MAX reads. This is the DEFAULT target; most regions graduate
  here, not to LEARNED.

### 4.4 STAGE C: SHADOW, THE MEASUREMENT FOR LEARNED (`VICTORY_BOOK_LEDGER=<id>:SHADOW`)

Book and guards run SIDE BY SIDE; the watch STILL answers the refresh (asking not skipped); the
independent byte-canary (corrected window + attribution, 4.2) runs alongside. Count every
disagreement in BOTH directions:
- (i) a guard fault the book did not predict (an unpredicted write) -> the book is incomplete.
- (ii) a book line with no guard fault -> over-told (safe for a copy) OR a write to an open page
  the guard missed (the canary distinguishes: byte changed = a real write the guard was blind to,
  book predicted it = good; no change = over-told = harmless).
- COVERAGE = (writes the book predicted that the canary confirms) / (all TITLE writes the canary
  observes, net of our declared activity). The denominator is the INDEPENDENT canary, NOT the
  guard-fault log (`canary_based_coverage_not_guard_fault_based`). A guard fault the book missed
  AND a canary write the book missed both count against coverage.
- MF2 TWO-SIDED (B-P1-3): (i) suppress real guard faults -> the book STILL predicts the real
  writes from its own sources (`book_predicts_with_guard_log_suppressed`); (ii) inject fake guard
  faults -> the book must NOT predict them (`book_ignores_poisoned_guard_log`, no leakage);
  (iii) the canary positive control (a known open-page write detected). A book whose prediction
  leaks the guard log passes (i) but FAILS (ii).
- This is the measurement that decides whether LEARNED is worth it. A zero without a must-fail
  proves nothing (CONDUCTOR step 7): MF1 (both legs) and MF2 (both sides) must FIRE in shadow.
- Must-fail: MF1, MF2, MF4 (alias refusal), MF5 (kernel), MF8 (open-page, corrected window).
  Positive: a booked write is predicted and canary-confirmed. check.py; one commit; review; MAX.

### 4.5 STAGE D: LEARNED, THE EXCEPTION (`runtime-gated only`, guards removed), WITH RE-GUARD

ONLY for a region whose shadow coverage is proven to the stated number, with automatic re-guard
fallback on ANY disagreement (4.1). LEARNED is the EXCEPTION that must justify itself on cost
and coverage; BOOK-LIVE is the default. Two sub-paths:

by=Book (COPY route): guards removed for that region only; the book is the dirty-set source; the
PERMANENT byte-canary is the only unbooked-writer detector (with guards off, nothing else faults).
by=Substitution (LIVE-SERVE route): the ring route serves the registered buffer live (0g); gated
on its epoch witness + coverage + bus cost; no book, no canary as dirty-set (no copy).

THE JUSTIFICATION NUMBER (what would justify LEARNED by=Book):
- Shadow coverage = 100% of the INDEPENDENT canary's observed TITLE writes (net of declared
  activity, NOT guard faults), over >= 2000 frames (~30 s at 60 fps) spanning boot + the shop
  spot + a scene change + the road spot, AND >= every writer CLASS in the section 3 attack table
  exercised (each class has a positive control that fired). PROVISIONAL (B-P2-3): this is 100%
  of the OBSERVED WINDOW, not all possible writes; a rare site in an unvisited scene is
  unobserved. The canary + re-guard is the permanent net for what the window missed.
  `learned_coverage_is_window_provisional` must-fail if absolute coverage is claimed.
- ZERO unpredicted writes (canary diffs outside the book set = 0; guard faults the book missed
  = 0) across that window.
- EVERY must-fail control fired (MF1 both legs, MF2 both sides, MF3 off byte-identical, MF4 alias
  refusal, MF5 kernel, MF6 GPU floor, MF7 re-guard + recovery, MF8 open-page corrected window,
  MF9 epoch, MF10 per-hook wiring).
- THE CORRECTED COST CRITERION (B-P0-1): (tell + hook + CANARY) ms/frame MEASURED < (asking +
  guard) ms removed for that region. The canary is PERMANENT in LEARNED (guards off, it is the
  only detector), so its cost is part of the criterion, not omitted. Where the CANARY ALONE
  exceeds the prize, LEARNED is REFUSED ON COST (I_Lim); BOOK-LIVE (guards stay, no permanent
  canary) is the affordable graduation. The reference tell 5.95-6.92 vs the PER-SUBMIT ask
  6.6-7.4 is roughly break-even (0), NOT the bar; the bar is OUR measured numbers.
  `learned_refused_when_canary_alone_exceeds_prize` / `learned_admitted_when_total_cost_below_prize`.
- The picture clean (no stale bytes, no lost write; the road check for a live serve).

WHAT WOULD REFUTE IT (any one closes LEARNED for the region):
- Any unpredicted write in shadow (coverage < 100% of the independent canary).
- (tell + hook + canary) cost >= the asking+guard cost removed (no win).
- The region is GPU-written (PB-13 floor; MF6).
- The independent canary shows open-page writes the guard-fault comparison missed (MF8).
- An alias / kernel / uncovered-thread write the book cannot journal (MF4/MF5).
- The epoch canary FAILS while the book reports 0 (PB-18c coverage gap; MF9).
- For by=Substitution: the unit is not the whole registered buffer, or the epoch witness is
  unproven, or the bus cost is refused (0g, ring route gates).
A refuted region stays UNLEARNED or BOOK-LIVE, or returns to SHADOW after a fix; it is NOT
declared impossible (I_Lim/U_Lim cost/coverage verdict). The reference's own book never reached
"misses near 0% and tell under the watch's cost" (THEIRS 48-54, 191); the negative evidence is
COVERAGE (residual unhooked writers), not a proven cost loss (0).

### 4.6 THE HONEST BOUND ON THE END-STATE (requirement 5, KEPT, the refute could not break it)

Removing guards and asking does NOT make the whole submit thread idle. MEASURED baseline
(PROJECT.md, MAX-LEONIDA-1, the board): CPU prep ~22-25 ms/frame, of which copies ~10.5 ms and
non-copy ~12.5 ms; descriptor tables ~14.4 us/draw (222k slots, ~7.4 ms on its threads + 1.3 ms
waited on the submitting thread, #7); asking ~4.5 ms/frame total (THEIRS + ours; our measured
write-watch asking ~2.0-2.2 ms median, board 13:0x); guards' lock waits 8.6 ms + protection
changes 6.0 ms in the asking line, 33.5 ms all threads (#3); settle ~8-9 ms card-bound (Coz null
inconclusive for a card-bound wait). Shop OFF baseline 42.39 ms matched @5594 draws (ring
design 5).

WHAT THIS ROUTE REMOVES: the guard+ask portion FOR GRADUATED REGIONS ONLY. BOOK-LIVE removes the
asking-walk share; LEARNED removes the guard share too. The ledger's per-region ms attribution
makes this a number, SEPARATELY for BOOK-LIVE and LEARNED.

WHAT THE SUBMIT THREAD STILL DOES AT THE END-STATE (even if every CPU-written region graduates):
- Descriptor translation (~14.4 us/draw, the 222k-slot look). NOT guard/ask work; it stays. The
  lever is descriptor pack/prune (SUBMIT-DESCRIPTOR-DESIGN-1), a separate port.
- Copies for ungraduated and GPU-written regions (the ~10.5 ms copy share minus what the
  substitution removes for the live-served pool). GPU-written regions keep copies and landings
  (PB-13 floor).
- The card wait (settle ~8-9 ms, card-bound). The lever is the settle cure / done-ladder, not
  the book.
- List recording, submit, the relay lane.
So "basically just standing around catching flies" is NOT reachable by guard removal alone. For
the submit thread to approach idle, the OTHER levers must land: the direct-read substitution,
descriptor pack/prune, the settle cure. The book-then-unguard route removes only the guard+ask
share of the regions it graduates, bounded by the asking ~4.5 ms plus the guard cost, MINUS the
tell/hook/canary cost it adds. State the end-state as: submit-thread guard+ask ms -> ~0 for
graduated CPU-written regions, with descriptor translation, remaining copies and the card wait
still on it.

### 4.7 THE PB-13 HARD FLOOR (requirement 6, KEPT, the refute could not break it)

A GPU DMA write sets no CPU dirty bit (PB-13, H_Lim MEASURED: GetWriteWatch names 0 after a GPU
write). Neither a page guard nor a CPU instruction book observes it. Regions written by DMA or
by shaders CANNOT graduate by this method alone. CODE (memclass.rs:11-26): the GPU-writable
classes are write-combined / garlic, coherent / onion, cached garlic, and GPU-uncached (fence
and label write-backs, always copied back). The GPU-RO class (PAGE_GRAPHICS_READONLY / _EXECUTE
/ _EXECUTE_READ) is the only one whose copy-back the contract lets us leave out (MEM-A29/A30,
LD-A12). memclass.rs:16-17: the title reads GPU-written pages of its 1.3 GB pool (reader probe).

NAMED regions that cannot graduate by CPU book:
- the 1.3 GB private heap's GPU-written pages;
- the shader-written WC pools (1e1d4db, ring design 11);
- fence / label write-back memory (GPU-uncached, memclass.rs:22-24);
- pool pieces 3/4 if refused live serve (GPU-writable).
WHAT THEY NEED INSTEAD: declared landings + compare (PB-13), or a GPU-side mechanism (the
card-side copy route, which still asks), or the substitution live host serve (bus cost measured),
or staying guarded. The GPU-RO ring/pool pieces are LIVE-SERVE candidates (the substitution),
not book-graduation candidates. MF6 is the must-fail: a GPU-written region admitted to LEARNED
by CPU coverage alone FAILS.

## 5. MUST-FAIL CONTROLS (at least one per claim, updated for the refute)

- MF1 UNBOOKED WRITER, BOTH LEGS REQUIRED (B-P2-1). (i) COVERAGE leg: neuter a real TITLE writer
  hook so the title writes via a path the book no longer sees -> the book misses a real title
  write -> the canary catches + REGRESSED (`neutered_title_hook_missed_write_caught`). This tests
  whether the book covers TITLE writers. (ii) DETECTOR leg: a raw store from our own test thread
  to a LEARNED region -> the canary catches + REGRESSED (`raw_store_from_our_thread_caught`). This
  tests the canary+re-guard, NOT title coverage (our thread bypasses title hooks by construction).
  Both are required; each names the claim it refutes. Must-fail: book reports 0 while the canary
  shows the write = coverage gap, route closed. Positive: a booked write is predicted and
  canary-confirmed.
- MF2 BLIND COUNTER, TWO-SIDED (B-P1-3). The book's prediction must be computed from instruction
  execution / allocator state / kernel hooks INDEPENDENT of the guard-fault log. (i) SUPPRESS real
  guard faults (or disable guards on a canary sub-region) -> the book STILL predicts the real
  writes from its own sources (`book_predicts_with_guard_log_suppressed`). (ii) INJECT fake guard
  faults (poison the log) -> the book must NOT predict them (`book_ignores_poisoned_guard_log`, no
  leakage). (iii) The byte-canary positive control: a known open-page write detected. A book that
  leaks the guard log passes (i) but FAILS (ii). Must-fail: a book whose prediction is derived
  from the guard's own answer. (The reference ringbook `check` mode compares book vs write-watch,
  the thing being replaced: the blind comparison this control forbids.)
- MF3 OFF BYTE-IDENTICAL. With the ledger switch unset: no hooks installed, no book calls, no
  counter changes, guards/asking exactly as today. Assert the WHOLE Counters is default (not four
  fields, RINGBOOK-REVIEW P2). Must-fail if the gate is gone (placeonion off-test pattern).
- MF4 ALIAS, COMMITTED TO REFUSAL (A-P2-1). A region with a registered alias must NOT reach
  LEARNED by=Book (`aliased_region_refused_from_learned`; must-fail if it graduates). Backstop: a
  late-mapped alias AFTER graduation is caught by the canary diff at the canonical home ->
  REGRESSED (`late_alias_after_graduation_regresses`). MF4b (physical-page keying journals an
  alias write at the canonical home) is SEPARATE, not built now; the design commits to refusal,
  not keying.
- MF5 KERNEL WRITE. A ReadFile / DirectStorage into a LEARNED region is journaled (WT-A20/A22).
  Must-fail if the instruction book misses it (the kernel hook must stay).
- MF6 GPU DMA FLOOR. A GPU store to a region is NOT visible to the CPU book; the region must NOT
  graduate by=Book (or must keep declared landings). Must-fail if a GPU-written region is
  admitted to LEARNED by CPU coverage alone (PB-13).
- MF7 RE-GUARD ON REGRESSION, CORRECTED LATENCY + RECOVERY (A-P0-2, A-P1-1). After a region
  graduates, an injected unpredicted write restores the guard: SAME-FAULT on the fault path,
  <= 1 FRAME on the canary path (detect at submit, re-guard at next refresh). The detected
  write's bytes ARE JOURNALED by the recovery (canary diff -> title_memory_written; private re-ask
  with the watch kept armed). The affected submission's stale read is COUNTED (one stale
  submission, bounded, detected, recovered; SILENT, sign-off), NOT claimed impossible. The
  ARMING lock serializes guard ops, NOT title writes; the title-write window is recovered by the
  armed watch + diff journaling. Must-fail if the guard stays off and the write is silent, OR if
  the design claims same-frame canary recovery, OR if it claims the lock closes the title-write
  window. `regressed_journals_already_happened_open_page_write`,
  `regressed_reguard_latency_bounded_and_write_journaled`, `fault_path_reguard_same_fault`.
- MF8 OPEN-PAGE WRITE, CORRECTED WINDOW (A-P0-1). A write to a page the watch already opened (not
  guarded), whose stores land BEFORE submit, is caught by the independent canary (baseline = prev
  submit/consume, diff at current submit), NOT by guard faults.
  `canary_flags_presubmit_only_writer` FAILS against the old snapshot-at-submit window (the write
  is baked into the baseline). Must-fail if shadow coverage is measured against guard faults
  alone and reports 100% while the canary shows the write. Counterpart
  `canary_confirms_booked_presubmit_writer`. The submit->consume epoch detector is SEPARATE
  (`canary_epoch_postsubmit_write_separate`); the net-zero transient blind spot is named
  (`canary_net_zero_transient_write`).
- MF9 EPOCH (PB-18c, shared with RING-ROUTE-DESIGN-1 MC2/MC6, co-owned). An injected premature
  reuse on each hooked path is reported; canary FAIL while book 0 = coverage gap, route closed.
  For the LIVE-SERVE path the witness is the ring route's CORRECTED detector (its refute P0-2):
  epoch_violations on take/give-back AND a write-before-fence counter (an in-place rewrite of a
  held chunk) AND a GPU-side readback canary arm, each with a positive control. The destination
  canary the live route lacks is NOT the witness. A re-take before the reader's fence; a title
  write to a read byte while held; admission on a retrospective count without a preventing
  mechanism.
- MF10 HOOK WIRING, PER-HOOK (B-P2-2). EVERY added site (the ten-path set + any instruction site)
  gets a wiring test driving the ACTUAL hook entry/after routines with synthetic state (a fake
  Regs, a fake stub slot), asserting a chunk is booked and the return address restored. The
  existing ringbook tests drive the book directly, not the hooks; a mis-wire passes them but
  FAILS the wiring test (`new_hook_miswire_fails_wiring_test`,
  `every_ten_path_hook_wiring_tested`).
- MF11 CONFIG GATE (A-P0-3, new). A config/inspector LEARNED without runtime proof is REFUSED,
  fail-closed to UNLEARNED, counted, guards NOT removed
  (`config_learned_without_proof_refused_failclosed`). The safe states are accepted
  (`config_book_live_accepted_and_inert_where_uncovered`).
- MF12 COST GATE (B-P0-1, new). LEARNED is refused where the measured canary alone exceeds the
  asking+guard prize (`learned_refused_when_canary_alone_exceeds_prize`); admitted only when
  (tell+hook+canary) < prize AND coverage proven (`learned_admitted_when_total_cost_below_prize`).
- MF13 GRANULARITY (ring P0-1, co-owned, new). A ring-only placement cannot serve the registered
  buffer (`ring_only_placement_cannot_serve_registered_buffer`); a whole-registered-buffer
  placement serves at bias (`whole_registered_buffer_placement_serves_at_bias`). The ledger marks
  LEARNED(by=Substitution) at the registered-buffer id, not per piece.

## 6. WHAT COULD KILL IT (concrete sequences, smallest fix, limitation class)

- K1 INDIRECT STORE, data-dependent base lands in a LEARNED region, the book misses it -> silent
  lost write. Fix: hook the site and read registers at execution (infrastructure NOT costed,
  B-P1-4); or keep guards (BOOK-LIVE) on any region with an unresolvable indirect writer. I_Lim /
  U_Lim.
- K2 BLOCK COPY, inline rep movs (not an imported memcpy, not wrapped). Fix: a site hook decoding
  rcx/rdi at execution, or keep guards. I_Lim.
- K3 GPU DMA / shader write to a graduated region (PB-13). Fix: such regions NEVER graduate by
  CPU book (MF6); declared landings + compare stay. H_Lim (the DMA dirty-bit bypass), handled by
  exclusion.
- K4 SECOND ALLOCATOR / TRANSFORM JOB unhooked (the largest miss class). Fix: add the hooks
  (THEIRS set), read the cursors at tell, each with an MF10 wiring test. I_Lim.
- K5 ALIAS WRITE through a second view. Fix: REFUSE aliased regions (MF4, committed); the canary
  diff at the canonical home is the late-alias backstop. I_Lim / U_Lim.
- K6 MODULE LOADED AFTER BOOK BUILD / JIT. Fix: re-scan on the module-load event; keep guards
  until the re-scan completes. JIT / self-modifying: U_Lim (presence unknown). I_Lim / U_Lim.
- K7 UNCOVERED THREAD / FIBER (TLS index moved). Fix: per-thread TLS validation; a hardware write
  breakpoint control we lack; keep guards until thread coverage proven. I_Lim / U_Lim.
- K8 TELL/HOOK/CANARY COST >= THE PRIZE (no win). CORRECTED FRAMING (B-P1-1): the reference span
  book measured tell 5.95-6.92 ms guards-on in check mode; against the PER-SUBMIT ask 6.6-7.4
  (the fair baseline for our per-flush route) that is roughly BREAK-EVEN, not the LOSS the
  single-ask 3.5 comparison implied. The instruction-level book is GUESS more expensive per
  writer than a span poll, and the CANARY is permanent in LEARNED (B-P0-1). Fix: measure OUR
  hook + canary cost in stage A; the criterion is (tell+hook+canary) < (asking+guard) removed;
  if >= the prize, the region stays UNLEARNED or BOOK-LIVE (cost verdict I_Lim, NOT
  impossibility). I_Lim.
- K9 SHADOW ZERO IS FALSE (blind counter, open-page writes). Fix: the independent byte-canary
  with the CORRECTED window (A-P0-1) and attribution (A-P1-2); guard-fault agreement alone is
  insufficient. I_Lim.
- K10 RE-GUARD RACE, CORRECTED (A-P1-1). Sequence: a disagreement is detected; between detection
  and guard restoration a TITLE write lands on the still-open page. The ARMING lock
  (watch.rs:4758-4783) serializes guard OPERATIONS, NOT title writes (WT-A1; watch.rs:4791-4794).
  Fix: the armed watch (private) + canary-diff journaling recover the window write; the lock
  alone does NOT close it. One stale submission is counted (SILENT, sign-off). I_Lim.
- K11 THE REGION IS A SUBSTITUTION CANDIDATE (the book is redundant work). Fix: triage first
  (section 0/0g); do not build the book where substitution applies. I_Lim (scope).
- K12 GRADUATION REMOVES ASKING BUT THE COPY ROUTE STILL NEEDS THE JOURNAL (CP-A25). Fix: the
  book is the dirty-set source ONLY if coverage proven (4.5); BOOK-LIVE keeps the guard+watch
  fallback; else keep asking. UNPROVEN until shadow. I_Lim / U_Lim.
- K13 PER-PIECE GRADUATION INSIDE A SUBSTITUTED BUFFER IS INERT (ring P0-1, 0g). Sequence: a
  ring-only placement cannot serve the registered 0xae00000 buffer key (placed_for start+len >
  end); the no-ops leave no guards for pieces 3/4; a hybrid poolfill reintroduces asking +
  landing + put-back. Fix: the live-serve unit is the whole registered buffer; per-piece
  chip-away is on the COPY route via BOOK-LIVE, not inside a substituted buffer; a per-range
  placed serve is new integration the ring route must name. I_Lim.
Every limit is I_Lim / U_Lim except PB-13 (H_Lim, handled by exclusion). None declared
impossible; a parked region is parked for cost/risk/unknown, not hardware impossibility.

## 7. THE INTERFACE TO THE DIRECT-READ ROUTE (RING-ROUTE-DESIGN-1, co-owned)

- THE AUTHORITATIVE STATES the ring route consumes: UNLEARNED / BOOK-LIVE / SHADOW /
  LEARNED(by=Book|Substitution) / REGRESSED (4.1). The ring route's 0c/4.1 listed
  UNLEARNED/SHADOW/LEARNED/REGRESSED; this revision adds BOOK-LIVE and the `by` field, and is the
  authoritative definition. The ring route reports GRADUATED-BY-SUBSTITUTION -> the ledger marks
  LEARNED(by=Substitution) at the REGISTERED-BUFFER region id (0g), NOT per piece.
- WHICH REGIONS: the 185 MiB upload pool is the substitution's SHAPE; the LIVE SERVE is
  conditional (0) and whole-buffer (0g). The book is REDUNDANT as a dirty-set source for any
  live-served piece. The book's only role for the live-served pool is the PB-18(c) epoch
  OBSERVER, which RING-ROUTE-DESIGN-1 S1 / MC2 builds. This design consumes its coverage counters
  (tell_miss, ask_misses, over_told, guard_hits, epoch_violations; ringbook.rs:89-119) and the
  ring route's CORRECTED write-before-fence counter + GPU-side canary arm (its refute P0-2).
- WHICH WRITERS: the observer set (slow paths, take, give-backs, per-pass writer, transform job,
  record filler, second-allocator cursors, areas, slot pools) = ring design section 4. The
  instruction book adds the instruction-level census + kernel hooks for regions the substitution
  REFUSES. The two writer sets overlap on the pool; the ledger keys them by region so a writer
  is counted once.
- WHAT A BOOK LINE MUST CARRY: region id (reservation identity + PB-4 generation, or the Piece /
  registered-buffer id), page range, source kind (instruction / allocator / kernel), site
  identity, extent predicate, execution evidence (thread, frame epoch, asking number), read
  sites (readcensus Kind). The epoch observer needs take/write/give-back/reuse events with the
  submission epoch; the ledger needs the coverage counters and per-region ms attribution.
- THE EPOCH WITNESS DEPENDENCY (co-owned): the ledger does NOT admit LEARNED(by=Substitution)
  until the ring route's corrected epoch detector exists (write-before-fence counter + GPU-side
  canary arm + injected positives, its refute P0-2). The destination canary the live route lacks
  is not the witness. The ledger consumes epoch_violations + write_before_fence.
- THE FALLBACK (co-owned): REGRESSED for by=Substitution uses the ring route's corrected
  copy-out-before-release fallback (lowprivate::back pattern, its refute A P0-1; PB-12), at the
  registered-buffer granularity today (0g). The ledger does not define its own release.
- THE PUT-BACK: direct-read has no landing copy -> no put-back hazard for the SERVED pieces. The
  book-then-unguard COPY route STILL has a landing -> the put-back guard (VICTORY_GPU_RO_LEAVES /
  the title-wins merge) STAYS for any landed region. Book graduation does NOT remove the put-back
  guard. A GPU-written region keeps declared landings + compare (PB-13) regardless of CPU-book
  coverage. A hybrid poolfill piece reintroduces the put-back (ring P0-1), priced by the ring
  route, not assumed away.

## 8. THE IN-GAME JUDGEMENT PLAN FOR MAX (agents never launch or wait on a run)

ONE exe (the substrate + the ledger + the book census + the extended writer hooks + pace-count +
the substitution as available), ONE A/B per graduated region. MAX builds the joined exe after
the independent review and reads the diff; agents hand back switch-gated branches, never launch
or wait.
- SPOT: SHOP FRONT [-2029.14, -5326.99, 5.98, 0], noon, 256 lists, save data-9376 (the fps bar;
  NOT the road spot the earlier zero-copy A/Bs used). Matched draws within 5%. ABAB interleaved,
  first phase = all new switches off. Recorder on, save backed up, fresh byte copy of the exe per
  launch. Stop when answered (play-coolfox STOP-RUN). The TRAP: the substrate rig my-settings.txt
  is all-on and overrides ab.py; move it aside for BOTH arms and set the same substrate switches
  explicitly in both (ring refute P1-2), so the only difference is the ledger arm. Check env.txt
  of every arm. The config gate (MF11) means an all-on my-settings can at most set BOOK-LIVE/
  SHADOW, never LEARNED.
- ARMS: OFF (ledger unset, all UNLEARNED) vs per-region BOOK-LIVE (the PRIMARY win) vs per-region
  SHADOW vs per-region LEARNED (the exception, runtime-gated). Stack VICTORY_RING_BOOK=1 (observer
  coverage), VICTORY_PACE_COUNT=1 (run-ahead), VICTORY_POOL_COUNT=1 (census), VICTORY_READ_CENSUS=1
  (our readers). The substitution arm (VICTORY_RING_SUB) is the ring route's; A/B it separately,
  do not double-count the pool. Measure the hook cost separately (hooks off vs on); keep
  diagnostic switches identical in both arms.
- COUNTERS / LOG LINES THAT ANSWER IT:
  * the LEDGER line per region: state, by-path, coverage % (predicted / canary-observed TITLE
    writes net of declared activity), guard-fault count, disagreements, canary diffs,
    asks_avoided / fallbacks (BOOK-LIVE), ms bought (asking-removed for BOOK-LIVE, guard-removed
    for LEARNED, SEPARATELY).
  * ringbook counters: tell_miss, ask_misses, over_told, guard_hits, epoch_violations
    (ringbook.rs:89-119) + the ring route's write_before_fence; the epoch observer's coverage
    (every path's positive control fired).
  * the INDEPENDENT canary: byte diffs outside the book set, net of declared landings/our copies
    (the authority for coverage, NOT guard faults), corrected window.
  * the CANARY cost: ms/frame + resident bytes per region (B-P0-1, replaces the GUESS).
  * submit-thread guard+ask ms SEPARATE from descriptor translation, copies, card wait; asking-walk
    ms for the region (0 if BOOK-LIVE/LEARNED); watch ARMED on graduated private runs; guard faults
    in the region (0 if LEARNED, or the re-guard fired and counted REGRESSED).
  * the event ladder: CONFIRMED hazardous reuse = 0, source-read-after-done = 0; run-ahead depth;
    unmatched = invalid. EVERY zero counter needs a positive at the same spot (ring refute P1-3:
    the OFF arm shows it above 0, or a calls-seen counter above 0). A zero without one proves
    nothing.
  * frame line: ms_per_frame, draws_per_frame, us_per_draw, preparing_ms, prep_copies_ms,
    copy_back_ms, gpu_wait_ms.
- ROAD PICTURE CHECK MANDATORY for any LIVE-SERVE graduation (the quilt is a road phenomenon;
  shop speed cannot show it). The BOOK-LIVE / LEARNED by=Book COPY route's picture check = no
  stale bytes / no lost write (the canary + the user eye on a copied save). The shop verdict is
  CPU-side; a card-bound or heavy arm is needed before any live-serve route is shippable (ring
  refute P1-4).
- DECISION: a region graduates to BOOK-LIVE if its writers are hooked allocator spans and the
  live-mode safety holds (guards armed, miss falls back); the asking-walk ms removed is the win.
  A region graduates to LEARNED ONLY if shadow coverage = 100% of the independent canary over the
  stated frames/sites (4.5, provisional), every must-fail fired, (tell+hook+canary) cost < the
  asking+guard cost removed, and the picture clean. The END-STATE claim is a NUMBER: submit-thread
  guard+ask ms before vs after, summed over BOOK-LIVE (asking) and LEARNED (guard) SEPARATELY. If
  the prize share is ~0 (a substitution candidate, or GPU-written), the book is redundant; say so
  and do not build it there. Coz (VICTORY_COZ prep/ask regions) for the causal lever; Coz cannot
  speed a card-bound wait, so the bus-read cost / settle wait needs an intervene A/B, not a Coz
  null (the standing correction).
- THE MISSING-LINE GATE (the board 19:46 lesson): the exp json carries the log filter + each
  count's target; the run script greps the first 60 s for each expected ledger/canary/pace line
  and STOP-RUNs (void) if one is missing.

## 9. WHAT REMAINS UNKNOWN (never guessed, updated for the refute)

- AL-4 / AL-6 (brief ids): not present in the current docs/contracts set; the alias duty is
  carried by AL-1/3 / MEM-A16 / WT-A9 / PB-1/2/19. Honest gap, not a licence.
- JIT / self-modifying code presence in the title (U_Lim): a static scan cannot see changed
  bytes; whether the title generates code at runtime is not determined.
- The title's exact alias rate for the pool and for refused regions (stage A census). Aliased
  regions are REFUSED fail-closed (MF4), so the rate gates refusal, not keying.
- Our own hook / tell cost (unmeasured; stage A). The reference span book measured tell 5.95-6.92
  ms GUARDS-ON in check mode (THEIRS); against the per-submit ask 6.6-7.4 that is roughly
  break-even, NOT a proven loss. The instruction-level cost is GUESS higher, not measured, and
  the per-instruction hook infrastructure is NOT costed (B-P1-4).
- THE CANARY COST (unmeasured; stage A, B-P0-1). GUESS ~4-8 ms/frame for a 27 MiB region (~81 MiB
  traffic), ~25-50 ms for the 185 MiB pool, plus resident snapshot bytes. S1 MUST measure: the
  canary's ms/frame (snapshot write + compare read) and resident bytes per region; OUR asking+guard
  share per region; OUR tell/hook cost. The GUESS figures are replaced by measured before any cost
  verdict. Where the canary alone exceeds the prize, LEARNED is refused on cost.
- The prize share per region (unmeasured; stage A). The asking ~4.5 ms total / ~2.0-2.2 ms
  measured write-watch is the total; a region's share is unknown until counted.
- Whether the instruction-level census can reach 100% DYNAMIC coverage. The reference's
  93.4-95.2% (misses 4.8-6.6% best, THEIRS rclass2) is GUARD-FAULT-BASED, an UPPER bound blind to
  open-page writes; the canary-based 100% target is strictly harder and the span book's
  canary-based coverage was never measured. U_Lim; the shadow decides. The negative evidence is
  the residual unhooked writers (THEIRS 360-377), not the 93-95% number alone.
- OPEN-PAGE WRITER SITE DISCOVERY (U_Lim, B-P1-4): the canary detects a missed WRITE (byte diff)
  but gives no rip; turning a diff into a booked SITE has no cheap mechanism today (a re-guard +
  fault discovery loop that may never converge for a rare writer). BOOK-LIVE sidesteps this for
  allocator-span regions (the spans are hooked, the guard is the net); instruction-level site
  discovery is a research direction, not a build plan.
- The open-page write rate (the guard-blind spot; the canary measures it in stage A, corrected
  window).
- The title's own reads of a region (readcensus censuses OUR reads, not the title's; we lack the
  no-access read probe).
- Which done signal authorizes reuse of a given region (RelevantDone, PB-18 U_Lim; the epoch
  observer + ladder pin it, ring route MC6; the ladder must not presume the answer, ring refute
  P1-7).
- Pieces 0/1 writers (UNKNOWN until the census maps them, A-P2-2); pieces 3/4 bus cost (UNKNOWN,
  the CPU census cannot see GPU traffic, default REFUSED until a GPU-side probe, ring refute P1-5).
- The per-range placed serve (whether a run-range-keyed live serve can replace the whole-buffer
  unit, 0g): new integration the ring route must name and test, not built here (I_Lim).

## 10. WHAT THIS DESIGN DOES NOT DO

- It does not build the book for the upload pool as a dirty-set source: the substitution covers
  the live-served pieces and the book is redundant there (section 0/0g). It consumes the epoch
  observer's counters, does not rebuild them.
- It does not claim per-piece live-serve graduation inside a substituted registered buffer: the
  smallest live-serve unit is the whole registered buffer (0g, ring P0-1). Per-region chip-away
  inside the pool is on the COPY route via BOOK-LIVE.
- It does not remove guards globally: the ledger is per region, UNLEARNED by default, BOOK-LIVE
  the primary graduation (guards armed), LEARNED the runtime-gated exception, automatic re-guard
  on any disagreement (4.1).
- It does not let config or the inspector set LEARNED: only the safe states are config-settable;
  LEARNED is runtime-gated (A-P0-3, MF11).
- It does not graduate GPU-written regions by CPU coverage (PB-13 floor, MF6).
- It does not remove the put-back guard for a landed region (section 7).
- It does not claim the submit thread goes idle (4.6 honest bound).
- It does not claim the byte canary covers live-serve transient writes (the net-zero blind spot,
  A-P0-1); the event ladder + card canary are the detectors there.
- It does not claim the ARMING lock closes the title-write window (A-P1-1); the armed watch +
  diff journaling recover it, and one stale submission is counted (SILENT, sign-off).
- It does not claim a proven cost LOSS for the book (B-P1-1); the negative conclusion is on
  COVERAGE, and the cost gate is OUR measured (tell+hook+canary) vs OUR (asking+guard).
- It does not declare any route impossible: every limit is I_Lim/U_Lim except PB-13 (H_Lim,
  handled by exclusion). A refuted region stays UNLEARNED or BOOK-LIVE for cost/coverage, not a
  wall.
- It does not copy, merge or credit the reference code (IDEAS-ONLY, re-implemented behind our
  switch).
- It does not build, run, push or create an exe. Design only; MAX refutes, then stages.

## 11. HANDBACK (REVISION 2)

Note: INSTRUCTION-BOOK-DESIGN-1.md (this file), REVISION 2. Answers INSTRUCTION-BOOK-REFUTE-1
(BUILD WITH CHANGES, scoped to the ledger + re-guard + canary). The closure table ("Answers to
the refute") maps every P0 (A-P0-1 canary window, A-P0-2 recovery journaling, A-P0-3 config gate,
B-P0-1 canary cost), every P1 (A-P1-1 MF7 latency + ARMING, A-P1-2 attribution, A-P1-3 BOOK-LIVE
primary, B-P1-1 cost framing, B-P1-2 coverage upper bound, B-P1-3 MF2 two-sided, B-P1-4 site
discovery), every P2 (A-P2-1 MF4 refusal, A-P2-2 pieces 0/1, B-P2-1 MF1 two legs, B-P2-2 MF10
per-hook, B-P2-3 LEARNED provisional), the ring route's P0-1 granularity, and both OVERSTATED
claims to its answer and a named must-fail test + must-pass counterpart.

THE AUTHORITATIVE LEDGER STATES (the ring route consumes these): UNLEARNED -> BOOK-LIVE ->
SHADOW -> LEARNED(by=Book|Substitution), REGRESSED from any. BOOK-LIVE is the PRIMARY graduation
target (guards armed, book replaces asking, miss/open-page falls back to asking, no permanent
canary; verified implemented at ringbook.rs:564-598 + shadow.rs:7899 base + note_guard_write
ringbook.rs:540-558). LEARNED is the exception (guards removed, runtime-gated, permanent canary,
cost criterion (tell+hook+canary) < (asking+guard)). Config/inspector accept only the safe states.

GRADUATION GRANULARITY (honest, 0g): LIVE-SERVE (by=Substitution) unit = the WHOLE registered
0xae00000 buffer (ring+3+4), all-or-nothing, per-piece inside it inert today (I_Lim, ring P0-1).
BOOK-LIVE / LEARNED by=Book (COPY route) unit = the booked chunk / refresh range / ledger region,
finer, works today. The ledger marks by=Substitution at the registered-buffer id.

CORRECTED CLAIMS: REDUNDANCY (the substitution SHAPE is uniform; LIVE SERVE unconditional only in
class for GPU-RO pieces 0/1/2, pieces 3/4 SUBSTITUTABLE-CONDITIONAL on bus cost else REFUSED to
copy + declared landings PB-13; the serve unit is the whole registered buffer). COST-LOSS (the
negative conclusion is sound on COVERAGE, residual writers never told, NOT a proven cost loss;
tell vs the per-submit ask 6.6-7.4 is roughly break-even, the tell was guards-on check-mode, the
93.4-95.2% coverage is a guard-fault-based upper bound).

KEPT (the refute could not break): the PB-13 floor + exclusion, the kernel-write hook, the
contract map (all ids resolve), the honest submit-thread bound, triage-first, per-region
isolation, and the headline (the book is largely redundant for the pool, the ledger + canary are
the value).

WHAT REMAINS UNKNOWN: section 9 (canary cost, our tell/hook cost, per-region prize share,
open-page writer site discovery, JIT presence, alias rate, pieces 0/1 writers, pieces 3/4 bus
cost, RelevantDone, the per-range placed serve). All I_Lim/U_Lim except PB-13 (H_Lim).

Next per CONDUCTOR: a re-check that each P0/P1 is really closed (an independent checker, not the
author), then MAX reads, then the corrected count stage (A) behind VICTORY_INSTR_BOOK_COUNT, then
BOOK-LIVE (B) as the primary graduation. One WORKBOARD line prefixed MAX-INSTRBOOK-DESIGN
(appended ASCII via shell, the legacy-encoding rule). No code, no cargo, no game, no network
writes, no subagents, no worktree edits.