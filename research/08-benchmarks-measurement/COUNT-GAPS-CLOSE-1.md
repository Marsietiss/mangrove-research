# COUNT-GAPS-CLOSE-1: the two HIGH count-batch gaps closed (generation-aware home + wide-fanout must-fail)

Implementation sub-agent (COUNT-GAPS), 2026-12-03. Worktree build-count-batch, branch
max/count-batch, commit c26ab430c, parent 995ff4ca3 (N1 gathered fills), base 92670e84d (the
commit before the count work). ONE commit, count-only, no game, no push, no merge. The third gap (per-block Fill
TIME) is deliberately LEFT OPEN at the SITE_FILLS batch level, per the user's explicit constraint:
no new per-fill timers (7-12k fills/frame would change the workload being measured).

## Sources, in the user's order, and why any was skipped

- graphify-code: queried for the reservation generation / identity / free / remap source. It
  returned `memclass::GENERATION` (memclass.rs:122, GLOBAL), `Records.reservations` (start->end),
  `title_memory_protection` / `_freed`, and placepool's `reservation()`/`Remap` (the OP-9 pool book,
  UNBUILT in the count batch). Confirmed there is NO per-reservation backing generation node. The
  graph is the src-current snapshot (c651a290e), which predates blockcount.rs, so every load-bearing
  line was re-read in build-count-batch at 995ff4ca3 (blockcount.rs, memclass.rs, host.rs Batch::fill
  / wide_fills / copy_mapped, shadow.rs wide_each_at / Fanout).
- graphify-notes: topic query (block count HOMES generation reservation identity reused address
  gathered fill wide fanout must-fail). Hit ALLOC-VERSION-WAIT-DESIGN-1 sec 1.1 ("Backing identity
  has no explicit generation"), the HOMES-2 / pool-gate nodes and the COUNT board lines. Used to
  confirm the generation-source finding and the PB-4 principle.
- Contracts (W\docs\contracts): PB-4 (zero-copy.md) read in full: "generation changes on
  destroy/recreate, unmap/remap, page replacement; stale lookups invalidated; handle reuse never
  turns an old home into a new backing." This is the architectural principle the user ruled the
  instrumentation must obey: AN ADDRESS IS NOT AN ALLOCATION IDENTITY. MEM (memclass classes) and
  the count design's home column (STEP1-COUNT-BY-BLOCK-DESIGN-1 rev3 sec 2.1, F4/F9) read.
- ALLOC-VERSION-WAIT-DESIGN-1 sec 1.1: read. It states plainly that backing identity has NO explicit
  generation today, and enumerates the generation-like precedents (memclass::GENERATION global;
  watch remap_epoch cross-submission; descriptor view generation; ringbook per-chunk epoch), NONE of
  which is a per-reservation backing generation reachable at the home note site. This is the honest
  basis for the alternative below (not a fabricated generation).
- Anchors (CODEBASE_MAP / VICTORY_FLAGS): consulted before opening host.rs (20k+ lines); the fill
  machinery was located by grep at the named lines (Batch::fill 15866, wide_fills 15094,
  copy_mapped 16065, FEW=96 / PART=64).
- Exa: not used. Every fact is local (our code, the kit-cited contracts, the count design and
  re-review). No web fact was needed; no network writes made.
- Board tail: the COUNT lines and the user's 03:2x ruling (the two HIGH gaps, the per-block Fill TIME
  constraint, PB-4 as the principle) read.

Labels: CODE (tree, verified at 995ff4ca3), KIT (console guarantee via the contract files), MEASURED
(our test executions below). Every limitation is H_Lim / I_Lim / U_Lim; PB-13 the only H_Lim. No em
dashes. No kit text, no personal handles, no local user paths in code/tests/commit (repo-relative
paths and worktree identifiers only).

## GAP 1 (HIGH): the home is keyed by allocation identity, not base alone

DEFECT (CODE, the re-review's N2): `HOMES` was `Mutex<BTreeMap<u64,u8>>` keyed by reservation BASE,
first-write-wins (`entry(base).or_insert(home)`), never evicted in production. An address freed and
re-reserved (a remap) kept the OLD home forever, so a later allocation at the same base was silently
misattributed to the first one's home. Uncapped, it could also grow without limit across a session.

GENERATION SOURCE (the honest finding, CODE + the ALLOC design): the tree carries NO per-reservation
backing generation reachable at the note site. `memclass::Records.reservations` is start->end only;
`memclass::GENERATION` is GLOBAL (bumped by EVERY protection change, commit included), too coarse to
be an allocation identity (keying the home by it would reset the home on every commit and break the
F3 steady-state persistence). So, per the brief's sanctioned alternative, the count arm DERIVES the
incarnation from the tree's REAL reservation lifecycle events rather than fabricating a generation:

- `blockcount::forget_homes(bases)` advances the entry's `generation` and clears its `home` to NONE.
- It is hooked at the TWO memclass sites that destroy/recreate a reservation, inside the RECORDS
  write section, on the exact bases memclass removes:
  - `title_memory_protection` reserve-over: the `over` vector (old reservations the new one covers).
  - `title_memory_protection_freed` release: the `gone` vector (reservations released).
  A COMMIT (reserve=false) does NOT call it: a commit keeps the reservation identity (PB-4: a commit
  is not destroy/recreate); the class change a commit causes is the lookup cache's concern (F9,
  generation-keyed), not the home identity.
- `HOMES` is now `Mutex<Homes>` where `Homes { map: BTreeMap<u64, HomeEntry>, touch, dropped }` and
  `HomeEntry { generation, home, last }`. `note_home` sets the home only when it is NONE for the
  CURRENT incarnation (first placement of that incarnation decides, one home per reservation, never
  both). A reused address starts at NONE until its OWN placement fires, so it can never inherit the
  old home. This obeys PB-4: handle reuse never turns an old home into a new backing.

LOCK ORDER (CODE): forget_homes takes HOMES under RECORDS.write. The count lock is never held while
taking RECORDS (note_home and line look up BEFORE locking HOMES, and never take RECORDS under it), so
RECORDS -> HOMES is one-way and cannot deadlock. OFF: forget_homes short-circuits on `!on()` (one
OnceLock read), no lock, no allocation; the `over`/`gone` vectors already existed in production.

THE CAP (explicit, never silent): `HOMES_MOST = 4096`. A NEW base over the cap evicts the
least-recently-active entry (`last`, touched by a placement or a print merge) and increments
`dropped`. Every frame the line prints `home map N entries (cap 4096), D dropped by cap (evicted home
reads unknown until its next placement)`. A dropped home reads `unknown` until its next placement,
never a stale one. Active reservations are touched at every print merge, so the cap evicts dead
incarnations first, not live ones.

MUST-FAIL (MEASURED): `block_count_home_reused_address_not_stale`. Place a reservation at a base with
home lowprivate, print frame 1; FREE and RE-RESERVE the SAME base (gpu-ro) with home copy-path; print
a LATER frame kept alive by a copy-up with NO new placement (the steady state where the persistent map
is merged). Asserts the reused address reports copy-path and NOT lowprivate, and that the incarnation
advanced. Reverting ONLY the two memclass forget_homes hooks (cap kept) -> 59 passed / 1 failed,
EXACTLY this test; the report shows `block 0x7f5000000000+0x20000 class=gpu-ro home:lowprivate` (the
old incarnation's home leaked into the new). Restored -> 60/0. The cap control
`block_count_home_cap_bounded_and_drop_printed` (4200 distinct bases) asserts the map stays at 4096
and the line prints `104 dropped by cap`; it passes with the fix and would fail if the cap were
removed or the drop silent.

## GAP 2 (HIGH): the gathered/wide fill fanout has a per-block must-fail

DEFECT (CODE, the re-review's N1 residual): N1 (995ff4ca3) added `note_up(src, len, UP_FILL, 0)` to
BOTH drain branches of `Batch::fill`, but no shipped test drove the WIDE fanout (the dominant
production path at >=4 CPUs, 7-12k fills/frame). The dominant path had no regression control: the
original silent measurement failure survived both the suite and the reconciliation bar (refresh
dominates the bytes, so the bar did not catch the missing fill attribution).

THE CONTROL (MEASURED): `block_count_gathered_fill_wide_fanout_per_block` drives the REAL
`Batch::fill` drain through a new cfg(test) hook `host::test_batch_fill_wide(fills)`, which forces
`wide_fills()` on (a cfg(test) thread-local override, mirroring STEPS_FAST_IN_TEST) and pushes 2048
fills (8 title reservations x 256 fills x 512 bytes) so the `wide_each_at(Fanout::Fills,
fills.len().div_ceil(PART=64))` branch runs over 32 PART chunks and many threads. The dst is a real
upload buffer (NOT a title reservation, lookup None); the src is each title reservation. Asserts each
block's `up_bytes[UP_FILL] == 131072` and `up_calls[UP_FILL] == 256` EXACTLY, and the per-block sums
equal the whole fanout (1048576 bytes, 2048 calls). Removing ONLY the wide branch's note_up ->
59 passed / 1 failed, EXACTLY this test: the title blocks have NO row at all (note_up is what creates
the row), the precise silent invisibility N1 found. Restored -> 60/0.

TEST-HARNESS FIX (cfg(test) only, production on() unchanged): `on()` read the thread-local TEST_ON,
which the fanout WORKER threads do not inherit, so they saw the arm OFF and counted nothing (the
calling thread's share landed: 65536 of 131072, exactly half). In production `on()` is process-wide
(the launch OnceLock), so the test arm must be too: `test_on`/`test_off` now also set a process-wide
cfg(test) atomic that `on()` honors for threads with no local override. The blockcount suite
serializes on TEST_SERIAL, so this cannot race another count test. This is test infrastructure; the
production OFF path is byte-identical (the cfg(test) blocks vanish in release).

## CONSTRAINT HONORED

Per-block Fill TIME stays at the SITE_FILLS batch level. NO new per-fill timer was added: the wide
branch's note_up passes `us=0` (bytes and calls only), exactly as N1 left it. The third gap is left
open at batch level, as the user ruled.

## OFF byte-identical / count-only

- The memclass hooks short-circuit on `!on()` (one OnceLock read), no lock/alloc/kernel OFF; the
  `over`/`gone` vectors already existed (iterating by ref instead of by value is the same removals).
- The HOMES restructure, cap, forget_homes, and the line's home-map print are all inside the count
  arm (gated by on()); OFF never locks or inserts HOMES.
- The host.rs wide_fills override and test_batch_fill_wide hook, and the blockcount on()/test_on
  process-wide test state, are ALL cfg(test): they do not exist in a release build.
- No new launch_var; VICTORY_BLOCK_COUNT stays declared. No GetWriteWatch call added. No plan, wait,
  copy, landing or guard changed. The arm is count-only.

## Gates (MEASURED)

- blockcount suite (cargo test -p victory-gpu --lib blockcount::tests:: --test-threads=1, through
  tools/lock, own external target, debuginfo=0 incremental=0): 60 passed; 0 failed; 0 ignored;
  1353 filtered out (57 original + 3 new). Both must-fails reproduced individually (59/1 each).
- check.py regression gate, WITH base, on the CLEAN commit c26ab430c (re-run after committing; the
  earlier dirty-tree run gave the same result). Quoted WORKBOARD line:
  - 04:01 CHECK build-count-batch c26ab430c vs base 92670e84d: unified_back 6/0; keep_left 0/0;
    shadow 122/0; replan 23/0; lock 159/0; ladder 12/0; foxcopyup 4/0; cpuonly_count 0/0;
    heap_probe 0/0; NO NEW FAILURES; log check-logs\20261203-035744-build-count-batch.log
  No base build was triggered (no branch group failed), so the gate was disk-safe. The menu group's
  known pre-existing failure (every_victory_variable_read_is_declared) is unchanged from the re-review
  and not in the auto-selected groups for these paths; no new launch_var was added.

## Residuals / limits (labelled, not impossibilities)

- The incarnation is COUNT-ARM-DERIVED from the real free/remap events, not a tree backing generation
  (which does not exist, ALLOC sec 1.1). I_Lim: a true per-reservation backing generation would need
  a memclass Records change (an OFF-path cost); the lifecycle-derived identity obeys PB-4 for the
  home column at zero OFF-path cost. U_Lim: whether a future backing generation (the ALLOC design's
  target) should replace this derived one is open; this is the smallest honest fix now.
- lookup-then-insert race (I_Lim, best-effort, named): note_home looks up the reservation before
  locking HOMES; a stale note_home whose lookup preceded a removal could insert after forget_homes.
  Count-only diagnostic, rare, bounded; not a title-visible behaviour.
- LAST_ASK global and LAST_REPORTED uncapped: the re-review's two named limits, UNCHANGED here (out
  of these two gaps' scope).

## Disk / scratch

Built into my OWN external target (target-count-gaps), minimal footprint (CARGO_PROFILE_DEV_DEBUG=0,
INCREMENTAL=false), one cargo at a time through tools/lock. C: stayed above the 20 GB floor during my
runs (the concurrent table-wait/HEAP-FIX sessions dipped it below at times; I did not touch their
scratch, pruned no rel/* or exp/* shipped/ready target). My target is removed at handback.

## Handback

Commit c26ab430c on max/count-batch (parent 995ff4ca3, base 92670e84d), 4 files, +333/-18:
blockcount.rs, blockcount/tests.rs, host.rs, memclass.rs. Both HIGH gaps closed with individual
must-fail controls (GAP 1 home reuse 59/1; GAP 2 wide fanout 59/1); 60 blockcount tests green;
check.py WITH base on the clean commit NO NEW FAILURES. Per-block Fill TIME left at the SITE_FILLS
batch level per the constraint (no new per-fill timers). Count-only, OFF byte-identical. Nothing here
runs the game, pushes or merges. My external target (target-count-gaps) is removed at handback.
