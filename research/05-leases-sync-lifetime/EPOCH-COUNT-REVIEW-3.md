# EPOCH-COUNT-REVIEW-3: independent review of the P1 FIX delta (CONDUCTOR step 6)

Reviewer: a third review sub-agent, not the author and not the author of REVIEW-1 or REVIEW-2. Documents only:
no build, no cargo, no test, no game run, no commit, no push, no subagent. Target `max/substrate-wire`
`2aca166cc..5fbeaad01` (2 commits: `9c21093e9` ring domain + upper bounds/denominators, `5fbeaad01`
the two `launch_var!` declarations), read in `work/build-substrate-wire` (HEAD 5fbeaad01, worktree clean
except untracked `graphify-out/`).

Scope of the delta: `crates/victory-gpu/src/shadow.rs` (+126/-3) and `crates/victory-gpu/src/host.rs`
(+35/-18). No other file changed (`git diff --name-only`).

## Sources, in the required order

- graphify-code: `docs/graph/src-current/graphify-out/graph.json` (21246 nodes) was queried for the L0
  symbols and their neighbors. It has `l0_ring_count`, `ring_landed`, `L0Dma`, `try_open_low_l0_dma_on`,
  `l0_candidates`, `l0_run_allowed`; it does NOT have `l0_is_ring`, `ring_fetched`, `l0_ring_span` or
  `l0_epoch_class` (added after the snapshot). Its line numbers are stale (e.g. `l0_ring_count` at
  L1163 in the graph, L1175 in the worktree), so every claim below was re-read at 5fbeaad01.
- graphify-kit (GDKX 10.0.26100.9661): the "[REDACTED: kit quote]" section was read. It
  binds CPU-written memory that the GPU reads to cache flushes (a write barrier and the GPU cache
  flush), one-way; it says nothing about a source that the title rewrites between our record and the
  flight's execution. KIT SILENT on PB-23, as both refutes recorded. No kit text is copied here.
- graphify-notes: `EPOCH-1-REFUTE-A`, `EPOCH-1-REFUTE-B`, `ZEROCOPY-EPOCH-1`, `EPOCH-COUNT-1` and
  `EPOCH-COUNT-REVIEW-2` are present; no design contradicts this review.
- Exa: NOT connected in this session. No web fact was used.

Labels: CODE = read at 5fbeaad01; MEASURED-HERE = a number read from a run log on disk, not re-taken;
DESIGN; KIT; GUESS.

## Verdict: RUN WITH CHANGES (one P1; the count run already happened and its main figures stand)

The three P1s of REVIEW-1/REVIEW-2 are answered: the ring domain is now the per-run heap only (P1-1,
verified in code and in the live count run), the frame line labels every ms as an upper bound and prints
the denominators (P1-2, labels and denominators verified), and both switches are declared (P1-3,
verified against the menu-group log). Off path is unchanged, no routing or trim moved, and the
classifier, canary and snapshot code are untouched.

One NEW P1: in the frame line both byte-share fields always print 0%, because the counters they divide
are read (and reset) a second time. The line tells the reader to scale by that share, so the printed
trim value reads as zero work on the ring. The live run shows it: "7.71 MB ... those plans fetched
16.80 MB, ring share 0%" and "7.71 MB ... those runs held 7.83 MB, ring byte share 0%" (the true shares
are about 46% and 98%). The smallest fix is local (capture the counters once); no routing, no rebuild of
the design. The run's useful numbers are not lost: `FETCH_SCALED_US` is computed in the counter, not
from the share, so the board's 0.29 ms scaled fetch stands, and the two MB figures let the share be
recomputed by hand from the existing log.

## P1-1: the ring domain is the GPU-RO per-run heap only (FIXED)

CODE. `Shadow::l0_ring_span` (shadow.rs:7997) now gates the span on `l0_is_ring` (shadow.rs:1549):
`allow_uav && span_len >= L0_DMA_MIN && !(off == 0 && span_len >= len)`. `L0_DMA_MIN` is 16 MiB
(shadow.rs:1020). The predicates match REVIEW-1's and REVIEW-2's prescription exactly.

The four excluded shapes and why each is right:
- whole-buffer open (`off 0`, `span_len == len`): excluded, this is the old path, not the ring (CODE,
  `try_open_low_l0_dma_on`'s `Ok(placed)` branch sets `off 0, span_len len`);
- small heap (`span_len < 16 MiB`): excluded; the opener refuses a candidate under `L0_DMA_MIN`
  (`l0_candidates`, shadow.rs:1479), so a small heap is not a candidate at all;
- non-shader-writable (`allow_uav` false): excluded; the ring is a GPU-read-only run, and callers get
  per-run candidates of GPU-RO pieces only on the `allow_uav` path (`l0_candidates` line 1466);
- a first run at `off 0` with `span_len < len`: INCLUDED (the whole-buffer test needs `span_len >= len`).
  This is the shape the live ring may have, so the exclusion does not catch it (see P2-1 for the test).

Live evidence that the fix keeps the ring and not only excludes others, MEASURED-HERE (run
`20261202-085042`, exe 5919BD5C = 5fbeaad01): `L0_DMA per frame` shows 3.5 MB in 110 runs direct and
"a heap opened on 1 card copies (28311552 MB)" = 27 MiB; the `L0_RING` line then attributes
7.71 MB/frame of fetch and landing to the ring, so the counter is not zero on the live ring. The 27 MiB
heap is the first GPU-RO run of the 174 MiB Card buffer (DESIGN/MEASURED-THEIRS, REFUTE-B), and that
run is produced only by the per-run fallback: the same run's line records "whole-buffer refused and
per-run fallback tried 1 (1 opened ...)", so the ring is a per-run heap with `span_len < len` and the
whole-buffer exclusion cannot take it. Span 27 MiB is at or above `L0_DMA_MIN`, and the buffer is
shader-writable (its runs come from GPU-RO pieces), so `allow_uav` holds.

Mutation strength: the predicate asserts at shadow.rs:13307-13314 are unconditional (ring true,
whole-buffer false, non-shader-writable false, small false), and the small-heap span asserts at
13305-13311 fail if `l0_ring_span` ignores `l0_is_ring`, when that branch runs (see P2-1).

## P1-2: upper-bound labels and denominators (PARTLY FIXED; the shares are broken, see P1-A)

CODE. The line (host.rs:7487) now says "EVERY ms BELOW IS AN UPPER BOUND ... scale by the byte share",
labels the fetch waits whole, the scaled wait, the landing ms as summed CPU time over land threads, and
the run-timed landings whole. The denominator constants exist (`ring_stat::FETCH_PLAN_BYTES`,
`FETCH_SCALED_US`, `FETCH_ALL_WAITS/US`, `LAND_ALL_BYTES/MERGED`, shadow.rs:1153-1170), `ring_fetched`
(shadow.rs:1239) computes the scaled wait in u128 with a zero guard, `ring_landed` (shadow.rs:1221)
adds the all-run denominators, and both host fetch sites call `ring_fetched` inside `l0_ring_count()`
(host.rs:10315, 10705). The format string has 20 placeholders and the argument list 20 values, in the
right order (read and counted).

Not right: the two `share(...)` arguments re-read (and reset) counters already passed earlier in the
same argument list, so both shares print 0%. That is P1-A below. With it, the instruction "scale by the
byte share" produces 0 and the ring's trim value reads as zero for fetch and landing, which is an
UNDER-read (REVIEW-2's fear was an over-read).

## P1-3: the two switches are declared and the declaration test no longer names them (FIXED)

CODE. `victory_core::launch_var!("VICTORY_L0_RING_COUNT", "", "...")` at shadow.rs:1183 and
`...("VICTORY_L0_EPOCH_CLASS", "", "...")` at shadow.rs:1568, both at module scope, outside test code,
in the literal form `scan.rs` takes as `Kind::Launch` (scan.rs:557-577), in this crate, so build.rs puts
them in `LAUNCH` and `every_declaration_is_in_the_index` agrees. Neither name is on
`docs/switches-unregistered.txt`, so the "declared now, take it off" check does not fire.

MEASURED-HERE (check log `check-logs/20261202-084500-build-substrate-wire.log`, 9c21093e9+dirty, the
declarations were in the worktree): the menu group ran (`menu 150/1 (1 known)`), the one known failure
is `switches::tests::every_victory_variable_read_is_declared`, and its failure text names
`VICTORY_AB_MIN_DRAWS`, `VICTORY_DESC_MIRROR_CAP`, `VICTORY_GUARD_SHARDED`, `VICTORY_LOCK_TRIM`,
`VICTORY_SKIP_UNREAD_TWINS`, `VICTORY_THIN_PEEPHOLE`, `VICTORY_THIN_PEEPHOLE_COPIES`, and NOT the two
L0 names. The base fails the same test (check.py marks it known), so the branch's failure set is the
base's, not a new one. The declaration commit is 2 lines (`git show 5fbeaad01`).

## P1-A (NEW): both byte-share fields always print 0%

CODE. `let n = |i: usize| L0_RING[i].swap(0, Ordering::Relaxed) as f64 / frames.max(1.0);`
(host.rs:7483) resets the counter it reads. The line passes `n(r::FETCH_BYTES)` and
`n(r::FETCH_PLAN_BYTES)` at host.rs:7502/7504, then passes them AGAIN inside
`share(n(r::FETCH_BYTES), n(r::FETCH_PLAN_BYTES))` at host.rs:7506; the second swap reads 0. Same for
`n(r::LAND_BYTES)` / `n(r::LAND_ALL_BYTES)` at 7511/7513 and the share at 7515. `share`'s guard is
`whole > 0.0`, so 0/0 returns 0.0 and prints "0%". Rust evaluates the arguments left to right, and the
log confirms it: the MB fields carry the real values, only the shares are zero.

MEASURED-HERE (run 20261202-085042, three frames):
- fetch: 7.71 MB ring of 16.80 MB plans prints "ring share 0%" (true 45.9%);
- landing: 7.71 MB ring of 7.83 MB timed runs prints "ring byte share 0%" (true 98.5%);
- second and third frames: 7.94/16.97 = 46.8%, 7.94/8.06 = 98.5%; 7.79/16.34 = 47.7%,
  7.79/7.90 = 98.6%, all printed as 0%.

Effect: the reader is told to scale every ms by this share; applied literally, the ring's fetch and
landing value is 0. `FETCH_SCALED_US` is unaffected (computed in `ring_fetched`), which is why the
board's "0.29 ms scaled" is right. The landing ms is not scaled by any counter, so the only scaling
factor for it is this broken share; the MB pair in the line is the fallback (recompute by hand).

Smallest fix: read each ring counter once. Bind the 18 swapped values to locals (or one array) before
the `tracing::info!` and pass the locals to both `mb`/`ms` and `share`, e.g.
`let (fetch_bytes, fetch_plan) = (n(FETCH_BYTES), n(FETCH_PLAN_BYTES));` then `mb(fetch_bytes)` and
`share(fetch_bytes, fetch_plan)`. Same for landing. No other change; there is no test for the line's
arithmetic (P2-4), so add one if the capture is factored into a helper.

Why P1 and not P0: the data path, routing and counters are untouched; only the printed scaling is
wrong, and the underlying figures are still in the line. Why not P2: the count stage's deliverable is
this readout, and its stated scaling factor is always 0.

## Are the other review points still true?

- Off path byte-identical: YES. The delta's functional additions are all behind `l0_ring_count()`
  (`ring_fetched` at host.rs:10315/10705 and its own guard, the `ring_landed`/`l0_ring_note` adds, the
  span's new predicate which feeds only counters, and the line inside the count block). The
  `launch_var!` lines compile to a `const _` name check and run nothing. No routing, trim, WC-ring,
  lock or SPARE order change. The only non-counter reads are `l0_ring_span`'s callers, all counter
  paths (grep: host.rs:9636/10310/10700, shadow.rs:1209/8010/8016/8030).
- Classifier / canary / snapshot discipline from 2aca166cc: UNCHANGED. The delta does not touch
  `card_l0_dma_allows`, `l0_epoch_permits`, `declare_l0_stable`, `send::pooled`, `inplace.rs` or the
  canary; only the `VICTORY_L0_EPOCH_CLASS` declaration was added.
- Double counting: none found. Each new denominator is added at the same event as its ring figure,
  the two fetch sites and the two back paths are exclusive, and `ring_fetched` counts one wait per
  plan.

## P2 findings

1. Test gap, the live ring's boundary shape is not asserted. `l0_is_ring(true, 0, 16 MiB, 32 MiB)`
   (a first run at offset 0 of a longer buffer, `span_len < len`) is not in the four predicate asserts
   (shadow.rs:13307-13314); only `off = 16 MiB` is. The live ring may be this shape (its run base is
   reported as 0xb10000 in REFUTE-B, not re-derived here). A future edit changing the exclusion to
   `off == 0` would pass every test and zero the live count. Smallest fix: one assert line, true for
   `(true, 0, 16 MiB, 32 MiB)`.
2. The domain is a CLASS, not the ring instance. Any second per-run heap on a shader-writable buffer
   would be merged into the same figures. The live run has 1 opened (the `L0_DMA` line), so this run is
   the ring, but the line's "the ring" is only guaranteed by the opened count. Smallest fix: one
   sentence in the note (or print the opened count in the line). Not a run blocker.
3. The landing denominator mixes units. `l0_ring_note` (shadow.rs:8036) adds `LAND_ALL_BYTES` equal to
   the piece's own bytes, so a piece-timed landing has a 100% share by construction; `ring_landed`
   adds the whole run. The line's "those runs held X MB" therefore mixes piece units and run units.
   The live run shows 7.71 of 7.83 MB, so most of the timed units are run-timed and the read is close;
   wording fix only ("timed units"), or split the two denominators.
4. No test covers the frame line's arithmetic. The P1-A defect passed both the shadow group (which
   exercised `ring_fetched`/`ring_landed` directly) and the menu group. Smallest fix: factor the
   counter capture and the share into a pure helper and test that the share is non-zero when the part
   is non-zero. This is why P1-A is P1 and not P2.
5. Pre-existing, unchanged: the line prints only under `late_line` and `low_l0_dma` (REVIEW-2 P2-1);
   a straddling piece is credited whole (REVIEW-2's note); the `host::send` test is outside every
   group's filter (REVIEW-2 P2-2); the canary docstring (P2-4 there). The delta does not make any of
   these worse.

## What I could not break

- P1-1's domain on the live shape: the ring is the per-run fallback heap (whole-buffer refused, 1
  opened, 27 MiB) on a shader-writable buffer, so `l0_is_ring` includes it, and the run's counters
  are non-zero; the whole-buffer and small shapes are excluded by the predicate and asserted.
- Off path: every new call is behind `l0_ring_count`; `l0_ring_span` feeds only counters; no lock,
  routing, trim or pool change; the classifier, canary and snapshot code are byte-for-byte untouched.
- The upper-bound arithmetic: the scaled fetch is at most the whole wait by construction; the share
  guards zero; the format and argument counts match (20/20).
- The declarations: correct form, correct crate, and the menu-group log's failure set does not name
  them.

## What I did not check

- No build, cargo, test or game run. The check log and the run log are MEASURED-HERE (read from
  `check-logs/` and `rel045-dev2-check/substrate/bvh-runs/20261202-085042-...`), not re-taken.
- The 174 MiB Card buffer's `allow_uav` flag: inferred from REFUTE-B's "first GPU-RO run" (GPU-RO
  classes are produced only on the shader-writable path) and from the live non-zero count; not
  re-derived from the title's resource creation flags.
- Whether a second per-run shader-writable heap can open in another scene or config (this run: 1).
- The count line's magnitude beyond the share defect: whether the 7.71 MB fetched and the 1.36 ms
  landing are all the ring's work is the run's data, not re-derived.
- The `#[ignore]` card canary and the `host::send` test were not run.
- Exa (not connected). The kit section on coherence was read but states no epoch rule; KIT SILENT.

## Run recipe (for the fixed line)

`VICTORY_LOW_L0_DMA=1 VICTORY_L0_RING_COUNT=1`, `VICTORY_L0_EPOCH_CLASS` unset, relay on (the rig
default; not `VICTORY_RELAY=0`, `VICTORY_KEEP_SNAPSHOTS=1` or `VICTORY_GPU_TIMING`), and read the
`L0_RING` line next to `L0_DMA`'s opened count. With the existing log: fetch share 46 to 48%, landing
share 98 to 99%, ring fetch wait 0.29 to 0.36 ms scaled, landing 1.36 to 1.60 ms summed CPU time.