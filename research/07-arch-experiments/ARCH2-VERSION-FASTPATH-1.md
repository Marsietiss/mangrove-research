# ARCH2 version fast path: clean memory costs one version check, not a registry transaction

Audit of `build-arch2` `crates/victory-gpu/src/watch/backing.rs`
at the GUARDS-LOCK SITES result (run 20261204-001645): ~40-42k guards takes/frame, of which
`backing::snapshot` (from `shadow.rs update_backing` via `update_free`, every shared block of
every refresh range) is ~38-40k, and ~99% find nothing dirty. The BATCH fix (081003c0e) cut
acquisitions ~90% but kept the serialized work and raised contention for real title writers.
The target is to make the clean case cost ~one cheap version check, not merely fewer locks.

## What the lock protects today

`Backings { clock, pages: BTreeMap<Key,Backing>, views: BTreeMap<usize,Key> }`,
`Key=(block,generation)`. `Backing { written:[u64;PARTS], exposed: BTreeMap<view,mask>,
consumers: BTreeMap<(gen,view),Consumer>, fallback, capped }`. `snapshot`/`still_closed` take
`arch2_guards(Cost::TakeLock)` and compare `views[block]==key`, `pages[key].written==snap.written`,
`exposure(page)==0`, `!capped`. `snapshot_in` additionally prunes, re-arms and does consumer
bookkeeping. All of that runs under the guards lock even when the answer is "unchanged".

## The fast path

A per-backing **version** published lock-free. A cached `Snapshot` carries `(key, version)`.
`still_closed` fast path: read `views[block]` identity and the version WITHOUT the guards lock;
if the identity equals `key` and the version equals the cached one, the backing has not mutated
since the snapshot, so return clean without the lock. Only on a mismatch (or first sight) take
the lock and run the full `snapshot_in`.

The version must be per-Key (not the global `Backings.clock`): ~200 blocks are dirty every
frame, so a global counter would invalidate every clean block each frame and defeat the path.

## Invariant 1 - complete invalidation

Every mutation that can change the clean answer must bump the version of the affected Key.
Audited sites in backing.rs (line numbers at audit):

- view close / retire: `views.remove`, `exposed.remove`, `consumers.retain`, `pages.remove` (~82-87, ~106-107)
- cap: `page.capped=true` (~128-129)
- page creation + view insert: `pages.insert`, `views.insert` (~134-150) - a NEW Key starts at a
  fresh version; a reused block gets a new generation (see invariant 2)
- expose / alias: `exposed.insert`, `clean.remove`, `aliased.insert` (~156-172, ~200-202)
- whole_open: `exposed.insert(block,WHOLE)` + `advance` (~254-266)
- fallback: `fallback=true` + `invalidate` + `epoch_drop` (~269-274)
- written (any bypass/landing store): `advance` (~278+)
- prune: consumer/page removal (~494)
- rearm / journal_report: `prune`+`rearm`+`clean.insert` (~235-244, ~543)

`advance` and `invalidate` are the two choke points most writes already flow through; routing
the version bump through them plus the structural sites (insert/remove/cap/fallback/expose)
covers the set. A mutation that forgets to bump is a stale-clean bug, so the bump belongs in the
same critical section as the mutation, not at call sites.

## Invariant 2 - stable identity

Remap, retirement and backing reuse must never validate an obsolete cached version. `Key` already
carries a generation; a reused block gets a new Key. The fast path must compare the FULL identity
(the current `views[block]` Key), not just a version number, because a version counter could
otherwise coincide across a reuse. Pack identity+version so they are read together, or read the
identity first and re-check after the version (seqlock-style) so a remap between the two reads is
detected and falls back to the lock.

## Invariant 3 - correct publication

A matching atomic counter alone does not guarantee the clean state is visible to this submission.
Two requirements:

- The version bump is a Release store performed AFTER the mutation, inside the guards lock; the
  fast reader uses an Acquire load. That orders the mutation before the version the reader sees.
- The clean decision also depends on the asking's journal commit (PUBLISHED) and the submission
  synchronization boundary (STARTED/FINISHED). The fast path may only assert "unchanged since the
  cached snapshot"; the caller must still apply the epoch/submission boundary before using a clean
  snapshot for THIS submission. So the fast path replaces the lock for the *identity+mutation*
  check, not for the submission-ordering check. The cached snapshot is reused ACROSS
  publication epochs (changed 12-04 per review P2-7): `snapshot_in` reads no epoch state, so the
  locked clean answer does not depend on the epoch; the epoch rules still apply to every take.
  Only `VerCache::clean` uses the fast path; `still_closed` always locks (review P1-1).

## Cost model / what to measure

Clean visit today: guards take + BTreeMap lookups + prune/rearm/bookkeeping. Fast path: one
identity load + one version load + compare. Measure guards takes/frame (expect ~38-40k -> ~the
dirty+first-sight count, a few hundred), contended summed ms, and matched-draw ms/frame at the
shop. The win is contention relief for real title writers, not just fewer acquisitions (the BATCH
lesson). Keep a counter of fast-path hits vs lock fallbacks, and a must-fail per invariant:
a missed bump (stale clean), a reuse validating an old version, and a cross-epoch reuse.

## Status

Design only. Build after B1 answers (one game at a time; no cargo during the measured run).
Switch `VICTORY_ARCH2_VERFAST=1` default off, OFF byte-identical. PRIVATE.
