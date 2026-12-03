# COUNT-GAPS-REVIEW-1: independent review of the count-batch gap-close commit

Independent review sub-agent (COUNT-GAPS-REVIEW), 2026-12-03. Not the author. CONDUCTOR step 6:
every claim re-derived from the built diff and my OWN executions in a scratch clone, not trusted
from the handback. MAX reads the diff after this, before any run.

UNDER REVIEW: commit c26ab430c on max/count-batch (parent 995ff4ca3 = N1 gathered fills, base
92670e84d), worktree build-count-batch, 4 files +333/-18 (blockcount.rs, blockcount/tests.rs,
host.rs, memclass.rs). Author note COUNT-GAPS-CLOSE-1.md. Prior round COUNT-BATCH-REFIX-REVIEW-1.md
(the seven fixes F1-F7, residuals N1/N2). Spec STEP1-COUNT-BY-BLOCK-DESIGN-1 rev3. Method: a
detached scratch CLONE (scratch-count-gaps-review) at c26ab430c, my OWN external target
(target-count-gaps-review, debuginfo=0 incremental=0), every cargo through tools\lock.cmd owner
COUNT-GAPS-REVIEW, one cargo at a time. build-count-batch NOT modified (read-only inspection only).
No game, no push, no merge. Scratch clone + my target removed at handback.

## VERDICT: PASS WITH FINDINGS

The two HIGH gaps are genuinely closed for the DOMINANT reservation-reuse paths, each with a real
per-finding must-fail I reproduced INDIVIDUALLY. The wide-fanout control drives the REAL production
drain (not a reconstruction), the process-wide test arm is correct and cannot leak into production,
OFF is byte-identical, RECORDS->HOMES is one-way and acyclic, and the no-per-fill-timer constraint is
honored. Gates re-derived clean: 60 blockcount tests pass, both must-fails 59/1 (exactly their own
test), check.py WITH base NO NEW FAILURES.

No P0 and no P1. Three P2 findings (all count-only I_Lim/U_Lim, none a regression or title-visible):
the incarnation hook set MISSES PB-4's pure physical-remap / page-replacement event and the note
overclaims PB-4 compliance; the cap's touch does NOT protect idle-but-live reservations and an
evicted steady-state home is lost PERMANENTLY (the "until its next placement" wording overstates);
and check.py has NO group that runs the blockcount suite, so the new must-fails are not regression-
gated by the tool. Two P3 observations (a third thread-local blindness of this class exists in
readcensus on the same fanout, out of scope; a theoretical cross-test window for the process-wide
test arm that did not bite). The count run may proceed; the integrator must NOT read the home column
as remap-safe, and should add a blockcount check group before this becomes the basis for every
zero-copy measurement.

## Sources, in the user's order, and why any was skipped

- graphify-code: queried for the reservation generation / lifecycle source. The kept snapshot
  (src-current c651a290e) PREDATES blockcount.rs, so it returns no blockcount node; every load-
  bearing line was re-read in the scratch clone at c26ab430c (memclass.rs, blockcount.rs, host.rs
  Batch::fill / wide_fills / copy_mapped, shadow.rs wide_each / wide_each_at / workers / copied_buffer,
  xmem.rs title_memory_protection callers / XMemMapPhysicalPages / title_virtual_free, watch.rs
  title_memory_remapping_in). The graph was used for orientation only; the diff is the ground truth.
- graphify-notes: topic query (count-batch blockcount incarnation forget_homes gathered fill wide
  fanout). Hit the HOMES-2 / pool-gate nodes and the COUNT board lines; no decisive node for this
  recent commit (it postdates the notes graph). Used to confirm the generation-source finding.
- Contracts (docs\contracts\zero-copy.md): PB-4 read in full ("generation changes on destroy/recreate,
  unmap/remap, page replacement; stale lookups invalidated; handle reuse never turns an old home into
  a new backing"), PB-9 (mapping changes serialized, lock order acyclic), PB-13 (the only H_Lim).
  ALLOC-VERSION-WAIT-DESIGN-1 sec 1.1 read: it states plainly that memclass::GENERATION is GLOBAL and
  is NOT bumped on a pure remap (remap goes through allocclass, which has no generation), and that
  watch::REMAP_EPOCH is global, not per-reservation. This is the honest basis for the derived
  incarnation AND the ground for the remap-gap finding below.
- Anchors: LOCK_ORDER.md consulted (RECORDS = memclass.rs:117 RwLock; the proven order lives in the
  contracts, the anchor lists primitives). CODEBASE_MAP / VICTORY_FLAGS orientation before host.rs.
- Kit (GDKX 10.0.26100.9661): not re-opened. The console rules used here (PB-4, MEM-A14 remap keeps
  the reservation, PB-9, PB-13) are already kit-cited in own words in docs\contracts. No kit text
  reproduced. This is count-only instrumentation; no title-visible behaviour and no new console
  freedom is used.
- Exa: not used. Every fact is local (our code, the kit-cited contracts, the design and prior
  reviews). No web fact decides a host-side count hook. No network writes made.
- Board tail + grep: the COUNT-GAPS / COUNT-REFIX lines and the user's 03:2x ruling (the two HIGH
  gaps, the per-block Fill TIME constraint, PB-4 as the principle) read.

Labels: CODE (tree, verified at c26ab430c in the scratch clone), MEASURED (my own executions below),
KIT (console guarantee via the contract files). Limits H_Lim / I_Lim / U_Lim; PB-13 the only H_Lim
(none claimed here). No em dashes. No kit text, no personal handles, no local user paths in
code/tests/commit (repo-relative paths and worktree identifiers only).

## My own execution evidence (re-derived, NOT quoted from the author)

Clean suite (cargo test -p victory-gpu --lib blockcount::tests:: -- --test-threads=1, through
tools\lock.cmd owner COUNT-GAPS-REVIEW, my own external target, debuginfo=0 incremental=0):
  test result: ok. 60 passed; 0 failed; 0 ignored; 0 measured; 1353 filtered out. exit 0.
  (57 prior + 3 new: home_reused_address_not_stale, home_cap_bounded_and_drop_printed,
  gathered_fill_wide_fanout_per_block.)

Must-fail A, reproduced INDIVIDUALLY (reverted ONLY the two memclass forget_homes hooks, cap and
everything else kept; tests untouched):
  test result: FAILED. 59 passed; 1 failed; 0 ignored; 1353 filtered out.
  The ONE failure: blockcount::tests::block_count_home_reused_address_not_stale. No other test fails.
  Restored (git checkout memclass.rs) -> 60/0.

Must-fail B, reproduced INDIVIDUALLY (reverted ONLY the wide branch's note_up at host.rs:15930, the
narrow branch and everything else kept; tests untouched):
  test result: FAILED. 59 passed; 1 failed; 0 ignored; 1353 filtered out.
  The ONE failure: blockcount::tests::block_count_gathered_fill_wide_fanout_per_block. No other fails.
  Restored (git checkout host.rs) -> 60/0.

Regression gate, check.py WITH --base on the CLEAN commit (git status empty, HEAD c26ab430c), quoted:
  - 04:25 CHECK scratch-count-gaps-review c26ab430c vs base 92670e84d: unified_back 6/0; keep_left 0/0;
    shadow 122/0; replan 23/0; lock 159/0; ladder 12/0; foxcopyup 4/0; cpuonly_count 0/0; heap_probe 0/0;
    NO NEW FAILURES; log check-logs\20261203-042304-scratch-count-gaps-review.log
  CHECK_EXIT=0. No base build was triggered (no branch group failed), so the gate was disk-safe.
  (A first run labelled c26ab430c+dirty only because my saved under-review.diff sat untracked in the
  clone; I removed it and re-ran on the truly clean tree. Same result. The compiled source was
  identical to c26ab430c in both runs.)

## The seven attacks, answered

### 1. The incarnation derivation / hook-set completeness (the central claim)

WHAT IS COVERED (CODE). memclass has exactly TWO reservations.remove sites: the reserve-over `over`
vector (memclass.rs:151-153) and the release `gone` vector (:206-208). Both now call forget_homes on
exactly the bases removed (:163, :214), under RECORDS.write. Every production path that destroys or
re-reserves a memclass reservation routes through one of these:
- XMemVirtualAlloc reserve / fixed-base reserve-over -> title_memory_protection(reserve=true)
  (xmem.rs:269, :171). The PLACEHOLDER MEM_REPLACE_PLACEHOLDER split path (xmem.rs:166-172) ALSO
  calls title_memory_protection(reserve=true), so it IS hooked (the brief's placeholder/split worry
  is covered for the XMemVirtualAlloc replace).
- VirtualFree MEM_RELEASE -> title_virtual_free (xmem.rs:2698) -> title_memory_protection_freed
  (release=true) (:2731). So title_virtual_free is NOT a third missed release site; it routes through
  the hooked one. MEM_DECOMMIT (release=false) returns early (:189) and correctly keeps the
  reservation identity.
- A COMMIT (reserve=false) only cuts/inserts `ranges`, never `reservations` (:148-149), and does NOT
  call forget_homes. VERIFIED correct for this tree: a commit keeps the reservation; the class change
  it causes is the generation-keyed lookup cache's concern (lookup at blockcount.rs:174-186 keyed by
  memclass::generation(), F9), not the home identity. memclass::GENERATION bumps on commit (:181) but
  the home is keyed by the DERIVED incarnation, not GENERATION, so a commit does not reset the home
  (F3 persistence kept). title_memory_protection_unknown (:231) cuts ranges only, not reservations,
  and correctly does not forget.

WHAT IS MISSED (CODE) -> P2-1. The PURE PHYSICAL REMAP path is outside the hook set.
XMemMapPhysicalPages (xmem.rs:1636), map_kept (:1720), and the alias/page-window/lowprivate remaps
(:1873, :1940, :1949, :1989, :2049; lowprivate.rs:275) wrap the change in
watch::title_memory_remapping_in (watch.rs:7091), then unmap / allocclass::forget_within /
note_physical / map. note_physical (xmem.rs:1121-1131) calls ONLY allocclass::note. NONE of these
calls title_memory_protection or title_memory_protection_freed, so memclass Records.reservations is
UNCHANGED and forget_homes does NOT fire. This matches ALLOC sec 1.1 (a pure remap does not bump
memclass GENERATION; it goes through allocclass). PB-4 explicitly names "unmap/remap, page
replacement" as generation-changing, and MEM-A14 says "remap replaces the old mapping; reservation
stays". So the BACKING changes at a stable reservation base without the home being forgotten.

Concrete stale sequence (CODE-derived): frame N, copied_buffer (shadow.rs:10725) places home=OLD
(HOMES[base].home=OLD). The title remaps physical pages at base (no forget_homes; HOMES[base] stays
OLD). Frame N+1, copied_buffer re-fires note_home with NEW home: note_home sets row.home=NEW (the
row branch, blockcount.rs:781-783) so frame N+1 reports NEW correctly, but HOMES[base].home is NOT
overwritten (the `if e.home == HOME_NONE` guard at :773 is false). Frame N+2, steady state: a copy-up
keeps the row alive with NO new placement, row.home=NONE, so line() merges homes.get(base).home=OLD
(:964) and reports OLD though the backing is now NEW. That is exactly the PB-4 silent misattribution.

MATERIALITY (U_Lim, not proven either way): the home is LOWPRIVATE iff card.l0_dma.is_some() at
copied_buffer, else COPY (shadow.rs:10727-10730). Whether try_open_low_l0_dma flips across a pure
physical remap in a real session is NOT established from code; lowprivate runs are specially managed
(lowprivate::clear / refuses_free) and COPY is the fallback, so the home may be INVARIANT across
remaps in practice. The hook-set gap is real (CODE); its bite is unproven (U_Lim). I did not declare
it impossible or harmless. Also missed (minor, same class): VirtualFree with MEM_PRESERVE_PLACEHOLDER
/ MEM_COALESCE_PLACEHOLDERS (xmem.rs:2720) SKIPS title_memory_protection_freed, so a placeholder
split/coalesce does not forget; but placeholders are unwatched/unplaced (home NONE), so low risk.

CLEARING A DIFFERENT LIVE RESERVATION (CODE): SAFE. reservations are keyed by start and non-
overlapping; `over`/`gone` are exactly the bases removed from the book, and the home map mirrors the
book. forget_homes(base) cannot clear a home for a still-live DIFFERENT reservation, because no two
live reservations share a base. The placeholder-replace tail (the book shrinks [base,L) to
[base,size)) reads UNKNOWN afterwards, not a stale home: a count-only loss, not misattribution.

The author's named lookup-then-insert race (note_home looks up before locking HOMES; a stale
note_home could insert after forget_homes) is REAL and correctly named (I_Lim, count-only, rare).

RULING ON COMPLETENESS: the hook set is COMPLETE for memclass RESERVATION destroy/recreate events
(reserve-over, release, the XMemVirtualAlloc placeholder replace, title_virtual_free release), and
the commit-is-not-destroy/recreate claim is CORRECT for this tree. It is NOT complete in the strict
PB-4 sense: the pure physical remap / page replacement (and placeholder split/coalesce via VirtualFree)
is outside it. The note's claim that the derived incarnation "obeys PB-4 for the home column"
OVERSTATES. Smallest fix: either hook forget_homes on the remap path (map the changed ranges to bases
under RECORDS.read BEFORE locking HOMES, preserving the order), OR explicitly name the remap residual
in the note and the frame line so the integrator does not read the home as remap-safe across scene
changes. P2 (I_Lim hook set, U_Lim materiality), elevated from the prior round's P3 N2 because the
author now claims PB-4 compliance.

### 2. The cap (HOMES_MOST=4096)

MECHANICS (CODE): a NEW base over the cap evicts min-by-`last` (note_home:764-769), dropped++ and the
count is printed every frame (line:937, taken at :897). Never silent. The cap control
(block_count_home_cap_bounded_and_drop_printed, 4200 bases) passes in the 60 and asserts exactly 4096
entries and "104 dropped by cap".

TOUCH GAP (CODE) -> P2-2. line() touches ONLY the bases in rows.keys() (:892-895), i.e. bases with a
ROW THIS FRAME. An active-but-IDLE reservation (home set, no placement/copy-up/ask this frame) is NOT
touched. forget_homes does NOT update `last` (:805-809). So a long-idle LIVE reservation can have
`last` older than a recently-freed DEAD base, and the LIVE one evicts FIRST. The author's claim
"active entries are touched at each merge so dead incarnations evict first" holds only for
active-THIS-frame entries, not idle-live ones. OVERSTATES.

PERMANENT LOSS (CODE): a steady-state placed reservation fires note_home ONCE (at copied_buffer).
After eviction its home reads UNKNOWN and note_home does NOT re-fire (no new placement), so the home
is lost PERMANENTLY, not "until its next placement" (which may never come for a stable reservation).
The printed wording overstates.

MATERIALITY (U_Lim): the design says the title's bases are "largely stable (the five allocator
blocks, the ring)"; the crosswalk (line:925-931) names ~8 call sites of ONE allocator. The number of
DISTINCT placed reservation bases is likely far below 4096 (the major pools are a handful of big
reservations). No census count of distinct bases is given in the design, so I cannot quantify a real
session exceeding 4096. The cap probably NEVER binds in practice -> no bias. IF it binds (heavy
streaming churn), idle-live steady-state homes are permanently lost -> the pool-share measurement M2
depends on is UNDERCOUNTED for those reservations (their bytes read home:unknown).

RULING ON CAP BIAS: the cap CAN bias the pool-share measurement, but only CONDITIONALLY (>4096
distinct placed bases AND idle-live evictions), which is U_Lim and probably latent on the known block
structure. The touch mechanism does NOT protect idle-live reservations. Smallest fix: prefer evicting
home==NONE (dead/forgotten) entries before live ones (min_by_key (home!=NONE, last)); and/or touch all
LIVE reservation bases each frame (collect bases under RECORDS.read BEFORE locking HOMES); and/or
correct the wording to "a steady-state reservation may never re-place". P2 (I_Lim, U_Lim binding).

### 3. The wide-fanout control

DRIVES THE REAL PATH (CODE): CONFIRMED, not a reconstruction. test_batch_fill_wide (host.rs:3727+)
forces wide_fills()=true via the cfg(test) thread-local WIDE_FILLS_IN_TEST on the CALLING thread,
builds a real Batch, push_fill x2048, and calls Batch::fill. fill() (host.rs:15901) takes the SAME
else branch as shipping: wide_each_at(Fanout::Fills, 2048.div_ceil(PART=64)=32, closure). wide_each_at
-> wide_each (shadow.rs:3666) spawns REAL worker threads (workers() pool, :3527-3559, wide_threads()
on this 32-CPU machine) running the SAME production closure (copy_mapped + note_up(src,len,UP_FILL,0),
host.rs:15929-15930). The branch decision is on the calling thread; the workers execute the production
drain. 8 reservations x 256 x 512B, 32 PART chunks, many threads. Asserts per-block up_bytes 131072 /
up_calls 256 EXACTLY and the sums (1048576 / 2048). MEASURED: passes in the 60; removing the wide
note_up fails exactly it (must-fail B above).

PROCESS-WIDE TEST ARM (CODE): on() (blockcount.rs:52) reads the thread-local TEST_ON first, then the
cfg(test) process-wide TEST_ON_GLOBAL for threads with no local override (the workers), then the
production launch OnceLock. test_on/test_off set/clear the global (:1104-1116). This is the harness
fix for the second silent-instrumentation bug (workers saw on()=false, half the fills). The fix IS
exercised: wide_each spawns real workers, so the multi-thread path is witnessed.

LEAK (CODE): NONE into production. TEST_ON_GLOBAL, TEST_ON_GLOBAL_SET, WIDE_FILLS_IN_TEST,
test_batch_fill_wide and the wide_fills override are ALL cfg(test); they vanish in a release build,
where on() is the unchanged launch OnceLock and wide_fills() is the unchanged env/CPU default.
test_off (Clean Drop, tests.rs:19-24) clears the global; the blockcount suite serializes on
TEST_SERIAL; WIDE_FILLS_IN_TEST is per-test-thread and reset to 0. check.py's other groups (shadow,
lock, replan, ...) ran clean (NO NEW FAILURES), so no cross-test breakage was observed.

THIRD BLINDNESS (CODE) -> P3-1. Within BLOCKCOUNT there is NO third thread-local blindness: every
counter gates on on() (process-wide) and the fill path's note_up / note_site_us (SITE_US atomics) are
process-wide. BUT the SAME class of bug exists in READCENSUS on the SAME fanout: copy_mapped with
title_dst=false (the fill case, host.rs:16117-16118) calls readcensus::record(src,len); the reader
KIND is a THREAD-LOCAL (readcensus.rs:152-154 Cell<u8>) set by with_kind(Kind::Send) on the CALLING
thread at fill() (host.rs:15904); the fanout WORKERS do NOT inherit it and record with the default
Kind::Other. So the read census's producer-kind tagging (VICTORY_CENSUS_PRODUCER_EXEMPT) is blind on
the fill fanout workers. It is OFF by default (VICTORY_READ_CENSUS, diag), a SEPARATE subsystem, NOT
changed by this commit and NOT affecting the blockcount fill census. Named for the integrator as the
third of this class; out of scope here. P3 (pre-existing, I_Lim).

### 4. OFF byte-identical / lock order

OFF (CODE): forget_homes short-circuits on !on() (one OnceLock relaxed read) + bases.is_empty(),
no lock/alloc/kernel; the `over`/`gone` Vecs already existed (the diff changed by-value to by-ref
iteration, the SAME removals). note_home returns on !on() before lookup/HOMES/ROWS. line() returns
None on !on() before the HOMES clone and the cap print. The host.rs wide_fills override /
test_batch_fill_wide / WIDE_FILLS_IN_TEST and the blockcount process-wide test state are ALL cfg(test).
No new launch_var; VICTORY_BLOCK_COUNT stays declared; no GetWriteWatch added. off_path_byte_identical
passes in the 60. VERIFIED.

LOCK ORDER (CODE): RECORDS -> HOMES is ONE-WAY. forget_homes is called under RECORDS.write and locks
HOMES (a leaf). note_home does lookup (RECORDS.read, guard dropped on return) BEFORE locking HOMES,
then ROWS (HOMES released first). line() takes ROWS (released), then HOMES (released), then class_of
(RECORDS.read) later in the row loop. HOMES is NEVER held while taking RECORDS/GUARDS/Mapping, and
HOMES and ROWS are never held simultaneously. No cycle against the proven order (PB-9 kept). VERIFIED.

### 5. The must-fails are real

REPRODUCED INDIVIDUALLY (MEASURED, above): A (two memclass hooks reverted) -> 59/1, exactly
block_count_home_reused_address_not_stale; B (wide note_up reverted) -> 59/1, exactly
block_count_gathered_fill_wide_fanout_per_block. No other test fails in either. Clean 60/0. The
controls are genuine: A's test drives the REAL memclass protection/freed and asserts both the
behavioral home (copy-path not lowprivate) and the white-box incarnation (gen>=1); B's test drives
the REAL wide drain and .expect("the title block has a row") panics when note_up is gone (the precise
N1 invisibility). Both would pass if the claim were false only with the fix present.

### 6. The constraint (no per-fill timers)

HONORED (CODE): the wide branch's note_up passes us=0 (host.rs:15930), bytes and calls only. The
batch-level timer `started` (host.rs:15914) feeding SITE_FILLS (:15936) is PRE-EXISTING (the N1 parent
995ff4ca3); this commit's host.rs diff adds NO timer (only the cfg(test) harness). Per-block Fill TIME
stays at the SITE_FILLS batch level. VERIFIED.

### 7. The regression gate

MET (MEASURED): check.py WITH --base 92670e84d on the CLEAN commit c26ab430c, NO NEW FAILURES, quoted
above. The --no-base preliminary is superseded. All shared-static groups ran single-threaded (the
check-groups.json threads:1 for every victory-gpu group here; the blockcount suite --test-threads=1).

## Findings (severity, concrete sequence, smallest fix)

P2-1 (I_Lim hook set / U_Lim materiality, count-only) The incarnation hook set misses PB-4's pure
physical remap / page replacement (XMemMapPhysicalPages / title_memory_remapping_in -> allocclass
only, no memclass reservation change, no forget_homes) and placeholder split/coalesce via VirtualFree.
Sequence and ruling in attack 1. The note's "obeys PB-4 for the home column" overclaims. Fix: hook
forget_homes on the remap path (ranges->bases under RECORDS.read before HOMES), OR name the remap
residual in the note and the line. Do not read the home as remap-safe across scene changes until then.

P2-2 (I_Lim / U_Lim binding, count-only) The cap's touch covers only active-THIS-frame bases; an
idle-but-live reservation is not touched, forget_homes does not refresh `last`, so a live home can
evict before a dead one, and an evicted steady-state home is lost PERMANENTLY (no re-placement). The
"dead incarnations evict first" and "until its next placement" wording overstates. Conditional bias
on M2 pool-share only if >4096 distinct placed bases (U_Lim, probably latent). Fix: evict home==NONE
first; and/or touch all live bases each frame (RECORDS.read before HOMES); and/or correct the wording.

P2-3 (I_Lim, test-selection coverage) check-groups.json has NO group whose paths match
crates/victory-gpu/src/blockcount.rs or blockcount/. So check.py auto-selection NEVER runs the
blockcount suite (the 60 tests incl. the 3 new must-fails); a future blockcount-only change would
select just the default smoke group. The author and I ran the suite SEPARATELY, but the must-fails
are not regression-gated by the tool. Fix: add a "blockcount" group (cargo -p victory-gpu --lib,
filters blockcount::tests::, threads 1, paths blockcount.rs + blockcount/). Material because this
commit is to become the basis for every zero-copy measurement.

P3-1 (pre-existing I_Lim, out of scope) readcensus KIND is thread-local and not inherited by the fill
fanout workers (attack 3): a third silent-instrumentation blindness of this class, in the READ census
not blockcount, off by default. Named for the integrator; not a regression of this commit.

P3-2 (theoretical I_Lim, did not bite) TEST_ON_GLOBAL is process-wide; a non-blockcount test running
concurrently (not holding TEST_SERIAL) could observe on()=true while a blockcount test has it set.
Counting is side-effect-free for tests that do not assert blockcount state, Clean/test_off clears it,
and check.py's groups ran clean. No observed breakage. Named for completeness.

Carried named limits (unchanged, acceptable for the count stage): the lookup-then-insert race
(author-named, I_Lim); LAST_ASK global and LAST_REPORTED uncapped (prior review, out of these gaps'
scope).

## What I could not break / did not check (labelled)

- COULD NOT BREAK: the two individual must-fails (each fails exactly its own test); OFF byte-identical
  (no new lock/alloc/kernel, all new state cfg(test) or on()-gated); RECORDS->HOMES acyclicity; the
  wide control driving the real drain; the no-per-fill-timer constraint; the commit-is-not-destroy/
  recreate claim; clearing a different live reservation's home (safe, bases are unique in the book).
- NOT CHECKED / UNKNOWN: no game run (count-only; MAX runs the phases). Whether the placement home
  actually CHANGES across a pure physical remap in a real session (U_Lim, P2-1 materiality). Whether
  a real session exceeds 4096 distinct placed bases (U_Lim, P2-2 binding); no census count of distinct
  bases is in the design. The remap-gap stale sequence is CODE-derived, not run-measured. Per-block
  shop numbers unmeasured (U_Lim). The readcensus worker blindness (P3-1) is code-derived, not driven.
- Sources: graphify-code/notes used for orientation (snapshot predates blockcount.rs, every decisive
  line re-read in the clone); kit via docs\contracts (no kit text); Exa not used (no web fact decides
  a host count hook). Per-source reason recorded above.

## Disk / scratch note

C: dipped below the 20 GB floor during my cold build (17.6 GB at the lowest) because CONCURRENT
sessions' targets were large (build-table-wait\target ~9 GB, mangrove-zero-copy-audit ~3.5 GB,
xcl-next ~4.4 GB); I did NOT touch their scratch and pruned NO rel/* or exp/* shipped/ready target
(target-rel-exp3/exp4 left intact). My OWN footprint was small (clone ~14 MB hardlinked objects,
external target ~0.35 GB, debuginfo=0 incremental=0). By the clean gate re-run C: had recovered to
24 GB (the concurrent owners reclaimed their space). At handback I remove my scratch clone
(scratch-count-gaps-review) and my own target (target-count-gaps-review). The check-logs gate evidence
referenced by the quoted line is left in place (tool output, not scratch).

## Handback

PASS WITH FINDINGS. Commit c26ab430c on max/count-batch (parent 995ff4ca3, base 92670e84d), 4 files
+333/-18. Both HIGH gaps closed for the dominant reservation-reuse paths with genuine individual
must-fails I reproduced (A 59/1, B 59/1); 60 blockcount tests green; check.py WITH base on the clean
commit NO NEW FAILURES (quoted). Wide control drives the real drain; process-wide test arm correct,
no production leak; OFF byte-identical; RECORDS->HOMES one-way acyclic; no per-fill timer. THREE P2
findings (remap hook gap + PB-4 overclaim; cap idle-live eviction + permanent steady-state loss +
overclaim; check.py does not gate the blockcount suite) and two P3 observations (readcensus third
blindness out of scope; theoretical cross-test arm window). No P0/P1, no regression, nothing
title-visible. The count run may proceed; the integrator must NOT read the home column as remap-safe,
should treat the cap bias as conditional/probably-latent, and should add a blockcount check group
before this becomes the basis for every zero-copy measurement. MAX reads the diff before any run
(CONDUCTOR step 6). Nothing here runs the game, pushes or merges. My scratch clone and target are
removed at handback.
