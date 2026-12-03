# INSTRUCTION-BOOK-REFUTE-1: independent refute of the instruction-book design, SCOPED

Refute only. No code, no cargo, no game, no network writes, no subagents, no worktree edits.
Author: independent refuter (instruction-book / graduation-ledger hypothesis), 2026-12-02.
Scope per the brief: attack (1) the two decisive claims and (2) the parts actually proposed
for build, the GRADUATION LEDGER + AUTOMATIC RE-GUARD + INDEPENDENT BYTE-CANARY. The design
itself concludes the full instruction book is largely redundant and a possible net loss; this
refute does NOT re-refute a build nobody proposes. Two lenses kept separate: (a) contract and
data loss, (b) cost, evidence and can-the-tests-fail.

Code baseline verified read-only: `build-l5-pb14` at 9207eb3. Every `file:line` below was
checked in that worktree, not in a graph snapshot. Contracts: `docs/contracts/` (WT, CP, MEM,
GX, LD, zero-copy PB-1..22), kit GDKX 10.0.26100.9661 paraphrased only, no kit text reproduced.
Reference package IDEAS-ONLY, read-only: `ref/wt-memory-source-20261202/.../wt_native/docs/memory-at-the-source.md`
(cited as REF doc below). Labels: KIT / MEASURED / CODE / THEIRS / GUESS. Every limitation is
H_Lim / I_Lim / U_Lim; default I_Lim/U_Lim; PB-13 stays the only H_Lim. No em dashes, no kit
text, no personal handles, no local user paths (repo-relative code paths, W-relative docs).

## VERDICT

**BUILD WITH CHANGES**, scoped to the graduation ledger + automatic re-guard + independent
byte-canary (NOT a full instruction book). Four P0s must be answered in the design text with
named failing tests before any build (CONDUCTOR step 4). The first build is the corrected
count/shadow stage; LEARNED (guard removal) and re-guard stay gated on the fixes plus the
section 4.4 bar. The ledger should add the BOOK-LIVE intermediate state the existing ringbook
already implements (guards armed, book replaces asking) as the practical graduation target.
The two decisive headline claims are OVERSTATED and must be corrected. No finding here is
H_Lim except PB-13 (handled by exclusion); every finding is I_Lim or U_Lim, fixable or
measurable, none declared impossible.

Sources used (holy-grail rule, per source):
- graphify-code: NOT queried. The kept graph indexes another worktree (src-batch11/src-current),
  not build-l5-pb14; the brief requires verifying every citation in build-l5-pb14, so direct
  Read/Grep of that worktree was the grounded route (the same choice RING-ROUTE-REFERENCE-1
  recorded). Verified: ringhook.rs:30-33, watch.rs:4758-4783, ringbook.rs:1-13/89-119,
  memclass.rs:11-26/87-105, upload.rs:138-169.
- graphify-notes: NOT queried as a graph; the hook-injected WORKBOARD tail + MAX-MORNING and the
  primary docs (INSTRUCTION-BOOK-DESIGN-1, RING-ROUTE-DESIGN-1, RING-ROUTE-REFERENCE-1) were read
  directly. The load-bearing prior findings (PB-18(c), PB-13, the put-back) were verified in
  docs/contracts/zero-copy.md rather than taken from the design's summary.
- graphify-kit: NOT queried directly. The contract files already paraphrase the kit in own words
  with rule ids; I verified the cited ids resolve (WT-A1/A9/A14/A19/A20/A26, CP-A2/A14/A25,
  MEM-A16/A29/A30, GX-A10/A31, LD-A12, PB-1..22). No kit text reproduced.
- Exa: NOT used. Every fact is local code, the kit-cited contracts, or the reference package's
  recorded runs (THEIRS). No web claim was needed; no network writes made.
- REF doc (IDEAS-ONLY, read-only): lines 39-41 (ask cost), 48-54 (census-hook-graduate roles),
  184-194 (tell cost, check mode), 293-314 (rmap1 tell 6.5-6.7, missed writers), 360-377
  (late-write gap, residual never-told writers). Nothing copied or merged.

## LENS (a): CONTRACT AND DATA LOSS

### A-P0-1 The byte-canary's window measures the wrong interval, so it cannot be the coverage authority for the journal duty (CP-A25 / WT-A19)
Sequence. Design 4.2 specifies "snapshot the region's bytes at submit, compare at consumption;
any differing byte outside the book's claimed written set = a miss the guard did not see." The
book's claimed written set is the PRE-submit dirty set (the writes that drove the copy). A
snapshot taken AT submit already contains every pre-submit write. Comparing it at consumption
finds only POST-submit changes, which CP-A25 explicitly makes the title's freedom ("a write
after the call need not be seen unless a title wait held the list", CP.md:83), not the duty.
So a writer whose stores all land before submit, the exact coverage question, is baked into
the baseline and never flagged. The 4.3 formula "coverage = (writes the book predicted that
the canary confirms) / (all writes the canary observes)" is incoherent with this window: the
predicted pre-submit writes are in the baseline, so the canary cannot confirm them (numerator
undefined or zero). MF8 (open-page write) as written would FAIL against this spec for a
pre-submit open-page write, because the canary would not see it. This is the blind-counter
question turned on the canary itself: it compares against something already changed.
Evidence. CP.md:83 (CP-A25 duty = pre-submit; freedom = post-submit), CP.md:82 (CP-A2); design
4.2/4.3; WT.md:37 (WT-A19 journal duty).
Smallest fix. The coverage canary's baseline is the PREVIOUS frame's consumption (or previous
submit) snapshot, compared at the CURRENT submit: the net byte diff over the full inter-submit
interval is the candidate write set the book's claimed set must cover. Keep the submit->consume
diff as a SEPARATE epoch detector (live serve / PB-18(c)), not the coverage authority. State
the net-change semantics: a write X->Y->X inside the window nets zero and is harmless for the
copy (submit bytes equal baseline) but NOT harmless for live serve (the card may have read Y);
the byte canary is sufficient for copy-route net coverage, insufficient for live-serve transient
writes (the event ladder + card canary are the detectors there). Name the transient blind spot.
Class. I_Lim (detector window choice), fixable.

### A-P0-2 The REGRESSED recovery does not journal the detected write; "journaled by the re-armed watch/guard" is mechanically wrong for an already-happened open-page write
Sequence. Design 4.1: "For a canary-detected unpredicted write (no fault, open page), the ledger
re-guards at the next refresh and the write is journaled by the re-armed watch/guard; the canary
diff is the witness." A guard restored AFTER a write faults on FUTURE writes, not the past one.
The past write already landed on an open page; re-arming RO does not retroactively journal it.
For a private run with MEM_WRITE_WATCH still armed and not reset, a re-ask after REGRESSED would
name the dirty page (the watch bit was set by the write), but graduation removed asking (design
1, PB-22 row: "asking ms for a graduated region = 0") and the design never says the watch stays
armed or that a re-ask runs on REGRESSED. For a VIEW region (section-backed, the aliased/refused
regions that are book candidates), MEM_WRITE_WATCH does not apply (it is a private-allocation
flag, upload.rs:162); there is no watch to re-ask, so the detected write is journaled by NOTHING
in the recovery path. The canary diff is called "the witness" but is never fed into the journal.
Evidence. Design 4.1, 1 (PB-22 row); upload.rs:138-169 (watch is a private-allocation flag);
zero-copy.md PB-12 (a write to a held page loses no bytes).
Smallest fix. On REGRESSED, journal the canary diff ranges DIRECTLY as observed write events
(the diff is the witness; feed it to title_memory_written / the journal at the canonical home).
Separately keep MEM_WRITE_WATCH armed on graduated private runs even when asking is skipped (the
watch is cheap, the walk is the cost), so a re-ask on REGRESSED recovers all window writes
including those between detection and protection. For view regions, canary-diff journaling is
the only recovery; name it.
Class. I_Lim.

### A-P0-3 LEARNED is directly settable by launch config and the inspector, bypassing the coverage gate
Sequence. Design 4.1: "a registry VICTORY_BOOK_LEDGER=<region-id>:<state>,... (launch) plus a
live inspector command to move one region between states for a one-scene A/B." The state enum
includes LEARNED. Nothing restricts which states the config/inspector may set. An agent, a stale
launcher, or the substrate rig's all-on my-settings.txt trap (named in design 8) can write
region:LEARNED and remove guards for a region that never passed shadow coverage. The 4.4 gate
is then advisory, not enforced. This is the "can a region graduate by editing it?" question:
yes, as written. The ledger is agent-writable by design (for A/B); the LEARNED transition must
not be.
Evidence. Design 4.1, 8 (the my-settings.txt all-on trap).
Smallest fix. The launch registry and inspector accept only UNLEARNED, SHADOW, REGRESSED (the
safe states). LEARNED is reachable ONLY by the runtime graduation logic after the 4.4 gate
(coverage + must-fails + cost), never by config. A config LEARNED is rejected (fail-closed to
UNLEARNED, counted) or requires a recorded proof token the runtime verifies. Add a must-fail: a
config-set LEARNED without proof must not remove guards.
Class. I_Lim.

### A-P1-1 MF7's "within the same frame" contradicts the design's own recovery latency, and the ARMING lock does not close the title-write window
Sequence. MF7 (design 5): "an injected unpredicted write restores the guard within the same
frame... the write is not lost." But 4.1's canary path detects at consumption and re-guards "at
the next refresh" = the NEXT frame's submit. Detection-to-reguard is one frame, not the same
frame; MF7 as worded fails against the design's own recovery path. Separately K10 claims the
re-guard is "atomic with the detection under the guards' lock (the ARMING pattern, watch.rs:4763)
... no check-then-protect gap." Verified watch.rs:4758-4768: arm_run sets PROTECTED/ARMING under
the guards' lock; settled() (:4778) waits for ARMING to clear. This serializes guard OPERATIONS
(another asking cannot treat a block as clean while it is being protected). It does NOT stop a
TITLE thread writing between "REGRESSED set" and "RO protection lands" (WT-A1 GUARANTEE: the
title may write at any moment, no wait, WT.md:19). A write in that window lands on a still-open
page, unjournaled by the book. "No check-then-protect gap" overclaims: the gap exists for title
writes; only the armed watch (A-P0-2) or canary-diff journaling recovers it.
Evidence. Design 4.1, 5 (MF7), 6 (K10); watch.rs:4758-4783; WT.md:19.
Smallest fix. MF7 specifies detection-to-reguard latency <= 1 frame (canary path) or same-fault
(fault path), and asserts the detected write's bytes are journaled by the recovery (A-P0-2) and
the affected submission's stale read is COUNTED, not claimed impossible. K10 names the title-write
window explicitly and relies on the armed watch + diff journaling, not the lock alone. State
that a regression costs one stale submission (bounded, detected, recovered), a title-visible
deviation needing sign-off (SILENT), not a silent loss.
Class. I_Lim.

### A-P1-2 The canary diff is not attributed; our own landings/copies and declared GPU writes pollute shadow coverage and cause false regressions
Sequence. The canary compares bytes; a diff says bytes changed, not WHO wrote. In shadow
("nothing functional changes") today's copy-back/landing continues. For a GPU-writable region,
declared landings write title memory (our writes); land/merge writes title memory for any landed
region. The canary flags those as "outside the book's claimed written set" = unpredicted ->
REGRESSED, though they are our own declared activity, not a missed title writer. The 4.3 formula
does not exclude them. For GPU-RO under unified_back=1 (default) there is no landing, so the
pollution is absent; but the book candidates include GPU-writable refused regions (pieces 3/4 if
refused, the private heap's GPU-written pages, memclass.rs:16-17) where landings are constant.
Shadow coverage there never reaches 100% and the ledger thrashes REGRESSED. MF6 correctly refuses
graduation for GPU-written regions, but shadow is polluted before the refusal.
Evidence. Design 4.2/4.3; memclass.rs:11-26; zero-copy.md PB-13 (declared landings + compare),
section G (unified_back=1 leaves GPU-RO).
Smallest fix. The canary diff subtracts (a) declared GPU landings (the land_echo/compare machinery
already names them) and (b) our own copy/merge write activity (the journal knows what we wrote).
Each exclusion gets a positive control (an injected landing is excluded; an injected title write
is NOT). State that the canary's authority is over TITLE writes net of our declared activity.
Class. I_Lim.

### A-P1-3 The ledger omits the safer intermediate state the existing ringbook already implements, conflating "book as dirty-set source" with "guards removed"
Sequence. ringbook.rs:8-13 (verified) already has a `live` mode: "for a refresh that lies wholly
inside one booked chunk with no miss recorded, the book's ranges are the written set, and the
watch is not asked for it; the guards stay armed, and a guard fault the book did not name marks
that chunk as missed, so the watch is asked for it again (the safety net). Nothing owned by the
book is unguarded." This achieves the ASKING removal with guards as the backstop, at a lower
coverage bar (a miss falls back to asking, not to a stale copy). The design's ledger jumps
UNLEARNED (guards+asking) -> SHADOW -> LEARNED (guards REMOVED, book dirty-set). It never names
the intermediate BOOK-LIVE state (guards stay, asking replaced). For most regions the intermediate
is the practical graduation: the asking prize is captured, the guard cost remains, the safety net
is the existing guard fault (no canary needed as primary). LEARNED (guard removal) is the further,
riskier step requiring the canary backstop and the strict 4.4 bar. Omitting the intermediate forces
every graduation through the strictest bar and the canary cost, when a cheaper, safer partial
graduation already exists in the tree.
Evidence. ringbook.rs:1-13 (Mode::Live header); design 4.1 state enum.
Smallest fix. Add BOOK-LIVE to the ledger (guards armed, book replaces asking, miss -> fall back
to asking + count). Its bar is the existing ringbook live-mode safety (guards are the net), not
4.4's 100%-canary. LEARNED (guards removed) is a separate later transition gated on 4.4 + the
canary cost. Prize accounting separates asking-removed (BOOK-LIVE) from guard-removed (LEARNED).
Class. I_Lim (scope/design choice).

### A-P2-1 MF4 is ambiguous between refusal and physical-page keying; the design offers both, commits to neither
Sequence. Design 1 (WT-A9 row): "Key by physical page / section holder, or REFUSE aliased regions
... Test MF4: a write through a second view is journaled at the canonical home." MF4 (5): "A write
through a second view of a page in a LEARNED region is journaled at the canonical home. Must-fail
if the VA-keyed book misses it." But if aliased regions are REFUSED (the design's preference, and
the ring design's MC10), they never reach LEARNED, so MF4's test cannot occur. The test as written
assumes physical-page keying is built. Which is it?
Smallest fix. Commit to REFUSAL for aliased regions (the pool alias rate is U_Lim; refusal is
fail-closed). MF4 then tests the refusal: a region with a registered alias must NOT reach LEARNED
(must-fail: it graduates). If physical-page keying is later built, a separate MF4b tests journaling
at the canonical home. A late-mapped alias after graduation is caught by the canary diff at the
canonical home -> REGRESSED (name this backstop).
Class. I_Lim.

### A-P2-2 Pieces 0/1 writers are unknown until census; the epoch observer's ten paths may not cover them
Sequence. Ring design 0b: pieces 0+1 writers = "constants / the title's own; not the ring bump
allocator", census must map. The ten writer paths (ring design 4) are the bump allocator, chunk
pool, per-pass writer, transform job, record filler, second allocator, areas, slot pools; these
touch pieces 2/3/4. Pieces 0/1 (11 MiB, outside the registered 0xae00000 buffer) may have writers
among none of those. The book design 0 table says pieces 0/1 need "only the epoch observer", but
the observer S1 builds may not enumerate 0/1's writers. U_Lim until the census maps them.
Smallest fix. The triage table marks pieces 0/1 "epoch observer coverage UNKNOWN until census maps
their writers"; S1's census must enumerate 0/1 writers before claiming the observer covers them.
Class. U_Lim.

## LENS (b): COST, EVIDENCE, CAN-THE-TESTS-FAIL

### B-P0-1 The canary's cost is unaccounted, is permanent in LEARNED, and can exceed the prize; the stage-C cost criterion omits it
Sequence. The canary snapshots and compares the region's bytes every frame. For a 27 MiB ring:
~27 MiB read + 27 MiB write (snapshot) + ~27 MiB read (compare) ~ 81 MiB traffic per frame; at
single-thread memcpy/compare bandwidth (~10-20 GB/s effective) that is ~4-8 ms/frame (GUESS, must
be measured). For the whole 185 MiB pool: ~25-50 ms/frame. The asking it replaces is ~3.5-7.4 ms
(REF doc:39-41) / ~4.5 ms (design 4.5, ours). So for large regions the canary ALONE costs more
than the asking+guard prize. The 4.4 criterion "tell/hook cost MEASURED < the asking+guard ms it
removes" omits the canary. But the canary must keep running in LEARNED: with guards removed it is
the ONLY detector of an unbooked open-page writer (the 4.1 re-guard net depends on it). If it stops
at graduation, MF1's unbooked writer writes silently forever. So the canary cost is permanent and
the true criterion is (tell + hook + canary) < (asking + guard) ms removed. The design never costs
the canary (4.2 calls it "count-only"; 9 lists hook/tell cost as unknown but not the canary).
Snapshot memory (another copy of the region) also counts on a 32 GB PC with ~2 GB free.
Evidence. Design 4.2/4.4/9; REF doc:39-41; the canary is the 4.1 re-guard detector.
Smallest fix. Stage A measures the canary's ms/frame and resident bytes per region; the 4.4
criterion becomes (tell + hook + canary) cost < (asking + guard) ms removed for that region. Where
the canary alone exceeds the prize, LEARNED is refused on cost (I_Lim); BOOK-LIVE (A-P1-3, guards
stay, no canary as primary) is the affordable graduation. Scope the canary to graduated regions
only (a small set), never the whole pool in shadow.
Class. I_Lim (cost), U_Lim (exact ms unmeasured).

### B-P1-1 The "tell 5.95-6.92 vs ask 3.5 = LOSS" headline cherry-picks the single-ask baseline; the fair per-submit comparison is roughly break-even, and the tell was measured with guards ON
Sequence. Design 0/4.4/6 (K8) cite REF doc line 191 tell 5.95-6.92 vs line 39 ask ~3.5 = LOSS.
Verified REF doc:39-41: "about 3.5 ms a frame with ONE ask, and 6.6-7.4 ms when asked at EVERY
submission (runs rsplitm1, rmirror17b)." Line 191-194: tell 5.95-6.92 "against about 3.5 ms for
the MIRROR's write-watch asks." The mirror asks once per frame; our copy route asks per flush
(PB-22: "one walk per reservation per flush... re-asked each flush"). The fair baseline for our
route is the per-submit ask (6.6-7.4), against which tell 5.95-6.92 is roughly break-even or
slightly cheaper, NOT a clear loss. REF doc:300-301 (rmap1) gives a second tell number 6.5-6.7 ms,
same ballpark. Moreover the tell was measured in NATIVE_RING=check/compare mode (guards stay
armed, REF doc:184-194), not a graduated guards-off state; the ring design 5 notes the hybrid
rhyb1 tell was ~15.8 ms WITH guard classification and "pure observer hooks... are cheaper." So
5.95-6.92 is a guards-on observer cost, not the LEARNED-state cost. The 3.5 is THEIRS, not ours;
our asking is ~4.5 (design 4.5) and our per-flush cost is unmeasured. "Reference evidence points
to a loss" is overstated on cost (it is sound on coverage: the book never reached zero misses).
Evidence. REF doc:39-41, :184-194, :300-301; ring design 5; zero-copy.md PB-22.
Smallest fix. The headline cites BOTH ask numbers (3.5 single, 6.6-7.4 per submit) and labels the
tell as a guards-on check-mode measurement; the fair comparison for our per-flush route is tell vs
6.6-7.4 (break-even), and the actual gate is OUR measured tell+canary vs OUR measured asking+guard
for the region (stage A). The negative conclusion rests on COVERAGE (never zero misses, unhooked
residual writers REF doc:365-375), not on a proven cost loss.
Class. I_Lim (evidence framing).

### B-P1-2 The reference coverage figures (93.4-95.2%) are guard-fault-based, an UPPER bound; comparing them to the 100%-canary target is apples-to-oranges
Sequence. Design 0/9: "instruction-level dynamic coverage reaching 100% is doubtful where the span
book reached 93.4-95.2% (reference evidence negative)." The reference's misses (4.8-6.6% best,
rclass2) are measured in check mode: "each guard fault in booked memory must be inside the next
tell's ranges or it is a tell-miss" (RING-ROUTE-REFERENCE-1 section 5). That metric is blind to
open-page writes (the design's own K9/MF2 criticism). So the span book's TRUE coverage of all
writes is unknown and likely LOWER than 93.4-95.2%. The design's 100% target is against the
independent canary (a stricter, less-blind metric). "They reached 93-95%, we need 100%" understates
the gap: they reached 93-95% of a BLIND counter; against the canary they would score lower. This
reinforces the "doubtful" conclusion but the number comparison is misleading.
Evidence. RING-ROUTE-REFERENCE-1 section 5 (check mode), section 11 (rclass2 4.8-6.6%); design 3
(K9), 9.
Smallest fix. Label the reference coverage as guard-fault-based (an upper bound); state that the
canary-based 100% target is strictly harder and the span book's canary-based coverage was never
measured. The "doubtful" conclusion stands on the unhooked residual writers (REF doc:365-375:
+0x4f45bc memcpy, node tails "never told"), not on the 93-95% number alone.
Class. I_Lim (evidence framing).

### B-P1-3 MF2 is one-sided; it proves the book ignores a suppressed guard log but not that it ignores a POISONED one
Sequence. MF2 (design 5): "falsify the guard-fault log (or disable guards on a canary sub-region)
and assert the book STILL predicts the writes from its own sources." This tests that suppressing
real faults does not suppress predictions. It does NOT test that INJECTING fake faults does not
create predictions. A book that leaks the guard log into its prediction set (the blind-counter
failure mode) could pass MF2 as written: with the log suppressed it still predicts from its own
sources (good), but with the log poisoned it would predict the fake entries (bad, undetected).
The blind-counter question is bidirectional.
Smallest fix. MF2 two-sided: (i) suppress real guard faults -> book still predicts the real writes
from its own sources; (ii) inject fake guard faults -> book must NOT predict them (no leakage).
Both must hold. The canary positive control (a known open-page write detected) is the third leg.
Class. I_Lim (test design).

### B-P1-4 The instruction-site hook infrastructure is not costed or planned; "hookable" is I_Lim in principle but U_Lim in effort, and open-page writer SITE discovery is unsolved
Sequence. Design 3 marks indirect/computed stores "I_Lim (hookable)" via "a per-site hook reading
registers at execution". Our tree has NO per-instruction site hooks: ringhook.rs:30-33 (verified)
hooks six FUNCTION-ENTRY sites via callhook::hook_entry_scan (copies a prologue, ringhook.rs:19).
Hooking an arbitrary store (inline patch, decode, relocate, rip-relative fixup) is a different,
much more invasive mechanism. K8 costs a "per-instruction thunk (8 GPRs + 6 XMM saves each way,
two Rust calls, a Vec push, TLS reads)" times ~3,700 writer calls/frame, but that is the per-pass
writer's call count, not the count of all indirect stores targeting a region (unknown, potentially
far larger). The write_sites decoder refuses rip-relative, stack, plain-address and register forms
(design 2a), so it cannot enumerate all stores. Worse: the canary detects a missed WRITE (byte
diff) but gives no rip; turning a diff into a booked SITE requires re-guarding and waiting for the
writer to fault (a discovery loop), which may never converge for a rare writer in an unvisited
scene. "100% dynamic instruction coverage" has no concrete discovery mechanism for open-page
writers' sites.
Evidence. ringhook.rs:19,30-33; design 2a, 3, 6 (K8); REF doc:365-375 (residual writers never told).
Smallest fix. This reinforces the design's own negative conclusion (the instruction-level book is
not proposed for build). For the ledger+canary scope state plainly: the canary detects missed
writes and triggers REGRESSED but does NOT enumerate missed sites; LEARNED requires the book to
predict every write, and open-page writer site discovery is U_Lim with no cheap mechanism today.
The practical graduation target is BOOK-LIVE (A-P1-3) for allocator-span regions whose writers are
all hooked; instruction-level coverage is a research direction, not a build plan. Do not mark
indirect stores "hookable" without costing the per-instruction hook infrastructure and the
site-discovery loop.
Class. I_Lim (infrastructure) / U_Lim (discovery, effort).

### B-P2-1 MF1's primary injection tests the detector, not the book's title-writer coverage; require the neutered-hook variant
Sequence. MF1 (design 5): "a raw store from our own test thread to a LEARNED region, or a neutered
writer hook." Our test thread is not a title writer; its store bypasses all title hooks by
construction, so it tests the canary+re-guard, not whether the book covers TITLE writers. The
neutered-hook variant (disable a real title writer hook so the title writes via a path the book no
longer sees) is the actual coverage test. The design offers it as an alternative ("or"), not a
requirement.
Smallest fix. MF1 requires BOTH: (i) neutered title writer hook -> book misses a real title write
-> canary catches + REGRESSED (the coverage test); (ii) raw store from our thread -> canary catches
+ REGRESSED (the detector test). Name which claim each leg refutes.
Class. I_Lim (test design).

### B-P2-2 MF10 must cover every NEW hook's wiring, not just the existing ringbook hooks
Sequence. MF10 (design 5) drives "the ACTUAL hook entry/after routines with synthetic state... The
existing ringbook tests drive the book directly, not the hooks; a mis-wire passes them." Good. But
the ledger consumes the EXTENDED writer set (transform job, record filler, second allocator, areas,
slot pools) that ring S1 adds, and the book design's instruction census. Each new hook site needs
its own MF10-style wiring test (fake Regs/stub slot, assert booked + return address restored). The
design names MF10 generically.
Smallest fix. MF10 is per-hook: every added site (the ten-path set + any instruction site) gets a
wiring test with a must-fail (a mis-wire passes the book-direct test but fails the wiring test).
Class. I_Lim.

### B-P2-3 The stage-C bar is appropriately strict for GUARD REMOVAL but likely admits few regions; paired with BOOK-LIVE it is practical, without it the ledger may never graduate anything
Sequence. The 4.4 bar (100% of independent detector over >=2000 frames spanning boot+shop+scene-
change+road, every writer-class positive control fired, zero unpredicted, tell+canary cost < prize)
is correct for guard removal: with guards off the canary is the only net, and its blind spots
(A-P0-1 window, A-P1-2 attribution, transient writes) mean a missed write is a CP-A25 violation.
But "every writer CLASS exercised" does not mean every writer SITE exercised; a rare site in an
unvisited scene is unobserved, coverage reads 100%, graduation is provisional. The design
acknowledges REGRESSED as the backstop, but the bar's "100%" is over the observed window, not all
possible writes. For regions with indirect stores, inline rep movs, unhooked threads or JIT
(U_Lim) the bar is likely unachievable. LEARNED may admit few or no regions. That is the RIGHT
conclusion for guard removal (cost/risk, I_Lim), but the design should not present the ledger as a
chip-away engine if LEARNED is unreachable; the practical chip-away is BOOK-LIVE (asking removed,
guards stay), lower bar, already exists.
Smallest fix. State that the 4.4 bar is for LEARNED (guard removal) and is deliberately strict;
graduation is provisional (the canary+re-guard is the permanent net, with its cost). The practical
incremental win is BOOK-LIVE for allocator-span regions; LEARNED is reserved for regions where the
canary cost is affordable and coverage provable. The end-state number is asking+guard ms removed
over BOOK-LIVE and LEARNED regions separately.
Class. I_Lim (cost/risk verdict, not impossibility).

## RULING ON THE TWO DECISIVE CLAIMS

### Claim 1 REDUNDANCY: OVERSTATED (not refuted)
The mechanism (substitution + no-ops) does apply uniformly to the whole 185 MiB reservation as a
memory SHAPE (ring design 0b: "SUBSTITUTION + NO-OPS: applies UNIFORMLY"). But the part that
removes guards+asking+copy is the LIVE SERVE, which the ring design proves only for the GPU-RO
ring (piece 2), marks pieces 0/1 SUBSTITUTABLE (UNKNOWN until census), and marks pieces 3/4
SUBSTITUTABLE-CONDITIONAL on bus cost, else REFUSED (copy route + declared landings, PB-13). The
book design's triage table marks all five "YES" unconditionally and its conclusion says
substitution "removes guards, asking AND copy at once" for the whole pool. Overstated:
unconditional only for pieces 0/1/2 (38 MiB, GPU-RO); conditional/unmeasured for pieces 3/4
(147 MiB, the bulk, GPU-writable). If 3/4 refuse live serve they stay guarded on the copy route
with declared landings, and the book is NOT a dirty-set graduate for them either (PB-13 floor:
GPU-written regions cannot graduate by CPU book alone). The whole-block substitution is itself
all-or-nothing and gated on coverage for EVERY piece (ring design 0b), so "covers all five pieces"
is an end-state conditional on coverage + bus cost + epoch gate, not a present fact. The "no
landing copy so no put-back hazard" clause holds only for fully live-served pieces; a hybrid piece
keeping a card copy (poolfill) has a landing and the mirror's guarded write-back hazard (THEIRS
rmirror17b: stale card bytes over CPU bytes, title read a pointer as 0, RING-ROUTE-REFERENCE-1
section 7). The claim is correctly scoped to the pool (aliased section pages and non-pool
multi-allocation spans are refused by the ring route and are book candidates, as the design says),
but the unconditional "all five pieces" headline must carry the ring design's conditionality.
Smallest fix: the triage table marks 3/4 SUBSTITUTABLE-CONDITIONAL/UNKNOWN; the headline says
"redundant as a dirty-set source for the GPU-RO pieces unconditionally; for the GPU-writable pieces
only if the conditional live serve is admitted, else they need the copy route with declared
landings, not the book."
Evidence: ring design 0b (per-part disposition), 0c (PB-13 floor), 2 step 1b (per-piece fallback);
book design 0 (table/conclusion); RING-ROUTE-REFERENCE-1 section 7 (rmirror17b).

### Claim 2 COST-LOSS: OVERSTATED (coverage half sustained; cost half not a proven loss)
"tell 5.95-6.92 vs ask 3.5 = LOSS": the ask 3.5 is the reference's SINGLE-ask-per-frame mirror
number; the per-submit ask is 6.6-7.4 (REF doc:39-41), the fair baseline for our per-flush copy
route (PB-22). Against 6.6-7.4, tell 5.95-6.92 is roughly break-even, not a loss. The tell was
measured in check/compare mode with guards ON (REF doc:184-194), not graduated; the hybrid rhyb1
tell with guard classification was ~15.8 (ring design 5), pure observer hooks cheaper. The cost
evidence is mixed, not negative. The 3.5 is THEIRS, not ours; our asking is ~4.5 (design 4.5), our
per-flush cost unmeasured. The coverage half ("instruction-level 100% doubtful where the span book
reached 93.4-95.2%") is sustained in direction but the number is an upper bound: the reference's
misses are guard-fault-based (check mode), blind to open-page writes, so true coverage is lower;
the residual unhooked writers (REF doc:365-375: +0x4f45bc memcpy, node tails "never told") are the
real evidence zero misses was not reached. The design's conclusion (perf prize UNPROVEN, stage A
must measure, reference evidence negative on coverage) is correct; the headline "LOSS" on cost is
overstated. Smallest fix: cite both ask numbers, label the tell as guards-on check-mode, rest the
negative conclusion on coverage (unhooked residual) not cost, gate on OUR measured tell+canary vs
OUR asking+guard.
Evidence: REF doc:39-41, :184-194, :300-301, :365-375; ring design 5; zero-copy.md PB-22; design
0/4.4/9.

## WHAT I COULD NOT BREAK
- The PB-13 hard floor and its exclusion handling (GPU-written regions never graduate by CPU book;
  memclass.rs:11-26 confirms the classes; MF6/MC12 are the right controls). Sound.
- The kernel-write hook (WT-A20/A22 GUARANTEE; watch::kernel_writing journals files.rs/dstorage.rs/
  xmem.rs/host.rs writes; MF5 testable). Sound.
- The contract map's rule ids resolve (WT-A19/CP-A25 journal duty, CP-A2 read moment, CP-A14 one
  copy/layer artefact, MEM-A16/WT-A9 alias, MEM-A29/A30 GPU-RO, LD-A12, GX-A10 fenced reuse,
  GX-A31/CP-A17 SILENT, WT-A26 SILENT, PB-4 generation, PB-10 going-back, PB-18(c) prospective epoch
  admission). The SILENT edges are named and sign-off required. The AL-4/AL-6 honest gap (ids not
  in the current set, mapped to AL-1/3) is correctly declared.
- The honest bound (design 4.5): the submit thread does not go idle; descriptor translation
  (~14.4 us/draw), remaining copies (~10.5 ms), card wait (~8-9 ms) stay. Correct, matches ring
  design 0c.
- The triage-first principle (do not build the book where substitution applies; K11). Correct.
- The ledger's per-region isolation (guard removal for one region never touches another; PB-4
  generation invalidates a remapped identity). Sound.
- The must-fail discipline is largely present (every claim has a control, positive counterparts
  named; MF3 whole-Counters assertion learned from RINGBOOK-REVIEW P2; MF10 wiring from P1-2). The
  gaps are specific and fixable (MF2 one-sided, MF4 ambiguous, MF7 timing, MF1 primary leg).
- The design's own headline conclusion (the instruction book is largely redundant for the pool, a
  candidate only for refused regions, the perf prize unproven, the ledger+canary are the added
  value) is honest and I agree with it. This refute strengthens it by fixing the canary
  window/recovery/cost and the two overstated claims, not by overturning it.
- The existing ringbook live mode (guards armed, book replaces asking, miss -> fall back) is a
  working, safer partial graduation the design can build on (A-P1-3); I could not break its safety
  shape ("nothing owned by the book is unguarded", ringbook.rs:13).

## HANDBACK
Note: INSTRUCTION-BOOK-REFUTE-1.md (this file). Verdict BUILD WITH CHANGES scoped to the ledger +
re-guard + canary. Four P0s (A-P0-1 canary window, A-P0-2 recovery journaling, A-P0-3 config-LEARNED
bypass, B-P0-1 canary cost) must be answered in the design text with named failing tests before
code; the P1s answered likewise; the P2s noted. Both decisive claims OVERSTATED, corrections named.
Next per CONDUCTOR: the designer answers every P0/P1 in INSTRUCTION-BOOK-DESIGN-1 (or a -2), then a
re-check that each is really closed, then MAX reads, then the corrected count/shadow stage behind
VICTORY_INSTR_BOOK_COUNT. One WORKBOARD line prefixed MAX-INSTRBOOK-REFUTE (appended ASCII via
shell, the legacy-encoding rule). No code changed, no cargo, no game, no network, no subagents, no
worktree edits.
