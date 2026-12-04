# ARCH2-VERFAST review (44c883992 on 081003c0e, build-arch2)

Independent review (not the author). Read-only. Claude Opus, 2026-12-04 ~02:15.

## VERDICT: RUN WITH CHANGES

The main mechanism (`VerCache::clean`: skip a shared block whose (Key, version) slot is unchanged) holds up.
I found no mutation of the state the locked snapshot reads (views, pages, exposed, written, capped,
fallback, consumers, this copy's `taken`) that skips a bump. Seqlock, identity and ABA handling are
correct. Off is behaviour-identical. One part does not hold: the second fast path, in
`still_closed`, depends on an ordering claim that is false at three sites, and it saves almost
nothing. The run as configured also has no correctness observer at all.

Required before the run: **C1** (delete the still_closed fast path). Recommended: **C2** (a
differential canary on fast hits), or label the run's correctness explicitly as NOT OBSERVED.

## P0
None proven.

## P1

**P1-1: the "bump precedes every PUBLISHED clear" claim is false, and the `still_closed` fast path relies on it.**
The comment at backing.rs:216-221 and the commit message say the version moves before any PUBLISHED bit
is cleared. Three sites clear PUBLISHED for a tracked view **before** the bump. All three are in
the same guards critical section, and the bump comes later from `unguard` -> `whole_open` -> `advance` -> `invalidate`:
- watch.rs:6375 `open()`, `open_one_view` branch (`VICTORY_OPEN_ONE_VIEW` is `toggled!` = **on unless 0**; the run does not set it).
- watch.rs:7121 `open_aliased_note`, `one` branch (`VICTORY_ALIAS_PROTECT_UNLOCKED=1` **is set** in cause-s5-arch2 Play-mangrove.cmd:262).
- watch.rs:7878 `title_memory_splitting` (clears every other view's bit, then `open()`).
These sites are reachable for tracked views: a fault escalated out of `open_part` (budget k, dense, capped,
arming/busy) takes the whole-open path, and tracked views are in `g.aliased` (backing.rs:188).
Interleaving: copy R of view V2 does a dirty take, then `consumed` (clean), then `arch2_journal_stamp(V2)`, which reads
P(V2) **already cleared** by W (a fault on V1 inside `open()`, holding the guards lock and not yet at
`whole_open`). R then calls `still_closed`: the fast path reads the old version and returns true, so
`copied.pages[V2] = stamp`. W then bumps, opens V1 read-write, and the store lands in V2's bytes. The locked
`still_closed` cannot do this: it blocks until W's whole section is done and returns false (`written`
changed, exposure WHOLE), so the stamp is 0. The fast path breaks the linearisation that the
pre-announce-then-prove protocol (shadow.rs:8505-8516) was built on. Whether this loses a write depends on
which asking number the journal gives W's write, compared with a stamp computed on the "not published"
branch of `writes_with`. Nobody has argued that. Class: U_Lim on the journal semantics, not
proven safe.
`VerCache::clean` is NOT affected: a skip makes no lasting claim (no page stamp is written; `nothing_new`
always sends shared blocks to `update_free`), so it linearises before W.
**Smallest fix (C1):** delete the fast branch of `still_closed` (backing.rs:425-437). It only runs for
dirty whole-block takes (~1% of asks, a few hundred lock takes a frame against ~38k saved by
`VerCache::clean`). Alternative: bump before those three PUBLISHED clears, plus a must-fail test (below).

**P1-2: no correctness observer can see the fast path (vacuous zero by construction).**
`canary_rate() != 0` turns verfast off everywhere (shadow.rs:8391, backing.rs:429). The canary only samples
inside `update_backing`, which a hit skips. The recipe therefore flipped CANARY 1->0 (WORKBOARD 01:43).
So in **every** configuration a stale clean served by the fast path has no observer. A clean
run proves nothing about it (CONDUCTOR: absence of evidence; "keep the correctness canary").
**Smallest fix (C2):** with the canary on, keep verfast on. On 1 in N fast hits, also run the locked
`snapshot_in` for the same (copy, block, range) and count `verfast_disagree` (fast clean, locked dirty).
Add a planted must-fail test (plant `Site::Invalidate` away, then disagree > 0). Then run with e.g.
CANARY=64. If C2 is skipped, the run is perf-only and its log line must say correctness NOT OBSERVED.

**P1-3: the ordering properties have no must-fail test.**
(a) The pre-protect bump at watch.rs:7552. The part-fault site test plants away every `Site::Invalidate`
bump, and `part_open` bumps again afterwards (also Invalidate). So deleting the 7552 bump, or moving
`bump` after the PUBLISHED loop in `invalidate`, fails no test. `ARCH2_OPEN_PROBE` (watch.rs:7563, runs
after the RW change, under the lock) can host the check: inside the probe a cached entry for the other view must already
miss. (b) The `still_closed` fast path has no test at all: no positive hit, no must-fail, and its hits are
counted together with `VerCache` hits in VF_HIT. If C1 is applied, (b) goes away.

## P2
- P2-1: 3 of the 8 wrapped tests (`..._write_during_materialization_...`, `..._refresh_copies_a_whole_open_...`,
  `..._a_take_only_consumes_...`) do not assert `asked() > 0`, so they may never consult the fast path (no
  observation, reported as a pass).
- P2-2: `VERFAST_HERE` / `PLANT` are thread-locals. A test whose mutation or reader runs on another thread
  sees the env (off): the bump is skipped there, or the fast path is not consulted. That gives a false failure
  or a vacuous pass, never a false pass with `asked()` asserted. Production uses OnceLock, so it is not affected.
- P2-3: `Site::Prune` is a conservative bump, not a correctness one. A pruned consumer's copy still holds current
  bytes, and the next mutation bumps anyway. The test's oracle ("fast hit only where locked is clean") is
  stricter than correctness. Fine, but do not cite it as a lost-write guard.
- P2-4: each cache entry holds one `requested` mask. Two alternating sub-ranges of one block thrash (miss,
  lock, overwrite). Correct, but a perf loss. VF_FIRST also counts "range wider than cached", so the name is misleading.
- P2-5: "off = byte-identical" holds for behaviour, not for cost: `Consumer.last_ask` is now an
  `Arc<AtomicU64>` (a heap alloc per new consumer when off), plus a null TABLE look in `unpublish` and a
  bigger `Snapshot`/`Shadow`. All negligible.
- P2-6: slot pieces are 512 KiB per GiB of view VA touched and never freed. Likely a few MB to 20 MB; worth one
  counter, given the RAM pressure.
- P2-7: the design doc (ARCH2-VERSION-FASTPATH-1.md:71-72) says a cached snapshot is reusable "only within
  the same publication epoch"; the code reuses it across epochs. I agree with the code: `snapshot_in` reads
  no epoch state, so the locked clean answer does not depend on the epoch. Update the doc.
- P2-8: in eye-queue.json the cause-s5-arch2 `needs` text still names exe 11119e449, while the recipe has
  44c883992 / 1EB10E78. Metadata only.

## Checked and could not break
- **Completeness.** Every write to Backings/Backing/Consumer: forget (unpublish 91/117, survivor bump 100,
  consumer retain at the forgotten view = that view is unpublished), join (cap -> invalidate, new view
  unpublish then exposed insert then invalidate; re-mapping a view to another Key unpublishes it),
  whole_open/part_open/written/rearm close -> advance -> invalidate (bump first), fallback -> invalidate,
  prune (bumps on removal). The "not bumped" list is right: `consumed` only raises the asking copy's own
  `taken` (toward clean); a new consumer, `wanted` and `last_ask` do not enter any other copy's answer;
  `g.clean` (journal_report) is never read by the snapshot.
- **Open parts.** Exposure != 0 means closed=false, which is never cached. Every way into exposure != 0
  (part_open, whole_open, join WHOLE for unprotected/arming/busy views) bumps. An open part, an unguarded
  view and a write-watched view (joined as WHOLE) are never answered clean by the fast path.
- **Unlocked opens.** `open_unlocked` defers `whole_open` to the next guards take (settle_unlocked, watch.rs:6854),
  which the fast path never takes. This would be a P0, but it is unreachable: it needs SOLE, which is set only
  by `note_sole` under `VICTORY_OPEN_UNLOCKED`, default 0 and not set in the run, and tracked views are `aliased`.
  It is **latent**: before OPEN_UNLOCKED=1 is combined with VERFAST, add a must-fail or have the fast path check `SETTLE_N == 0`.
- **The aliased-unlocked fault path** (watch.rs:7141): whole_open (bump) happens under the lock before the
  change outside the lock. It is safe for `VerCache::clean`. It is affected for `still_closed` only through the 7121 clear (P1-1).
- **Told writes after the bytes land** (beside 2872, host writer Drop, copy-back): `written` advances after the
  store, exactly as on the locked path. Not widened.
- **Lazy landing RW behind the watch** (lazy.rs:569/675; LAZY_LAND=1 in the run): the backing state does
  not change, so the locked and fast answers are the same. Pre-existing, counted by the ARCH2-LAZY witness. Not widened.
- **Seqlock.** The writer (odd seq store, Release fence, data, even seq Release) and the reader (Acquire seq,
  data, Acquire fence, re-read) are the standard crossbeam pattern. There is one writer at a time (every publish is under
  the guards lock: bump/unpublish are only reached through `&mut Backings`, and urgent takes use the same GUARDS mutex).
  Versions come from one global u64 counter and are never reused, so a re-created Key (forget, then rejoin) cannot
  validate an old entry, even without the seqlock. Slot pieces are published by CAS Release/Acquire and never freed.
- **Concurrent keep/clean races** inside one Shadow: a stale `keep` of an older version only misses. Versions are
  monotonic, and `taken` only grows, so an entry whose version still matches is still true. VerCache is a leaf
  mutex: never held across the guards lock (snapshot guards are dropped before `keep`).
- **Reachability.** Run config PARTS=1, CANARY=0, VERFAST=1, BATCH=1: `verfast()` is true, `update_free` takes
  `arch2_verfast_clean`. Every tracked page is bumped at join (version != 0), so entries are made. The
  `ARCH2 verfast frame` line (expect_lines) gives hits and misses, and prints NO OBSERVATION on 0 asks.
  With the canary on, the fast path is fully off: correct, but see P1-2.
- **Tests.** I ran `tools\lock run --kind test --owner VERFAST-REVIEW -- cargo test -p victory-gpu --lib arch2_ -- --test-threads=1`:
  **57 passed, 0 failed** (21 arch2_verfast_* included), 02:11. The 9 site tests each have a working plant half
  (fast hit while the locked path is dirty), so they can fail. The seqlock, two-views and no-lock reachability tests have
  positive controls. I did not reproduce the author's source-mutation table (read-only brief).

## Sources
graphify-code: `explain` on `backing.rs::still_closed` / `still_closed` found no node. The src-current snapshot does not
hold the build-arch2 ARCH2 tree, so I used grep and read the code. GDKX kit: not used, because this is host-side lock and
ordering logic; the console view-aliasing contract is quoted at watch.rs:6964-6968 (one physical page at several
addresses; a store through one view is visible at once through every other). Exa: not used (no external behaviour in question).
