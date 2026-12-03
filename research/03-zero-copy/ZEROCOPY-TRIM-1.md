# ZEROCOPY-TRIM-1: delete GPU-write machinery for the epoch-frozen CPU-owned ring (design)

Base max/substrate-wire 3057a2c47. Precondition: PB-23 epoch authority (ZEROCOPY-EPOCH-1):
mutable sources use the flight-private snapshot (epoch-frozen); L0 live-read only for
provably-immutable. The trim applies to the epoch-frozen CPU-owned set (the proven GPU-RO
ring once snapshotted), NOT to live-read mutable memory.

## Measured value (run 20261202-085042, L0_RING on, upper bounds + counter-scaled)

- fetching 129 pieces / 8.05 MB in 1.2 waits holding a ring piece: 0.69 ms whole waits,
  0.32 ms scaled by ring bytes/plan bytes (plans fetched 17.20 MB, ring ~47%).
- landing 129 pieces / 8.05 MB, 0.03 MB put back: 1.52 ms merging (CPU-summed over land
  threads, may exceed wall).
- comparing 7 passes over 862 pieces (a group with a ring range counts whole; no GPU ms).
- whole-frame copy-back 6.8 ms / 1.0 MB; ring put-back 0.03 MB (~3%) => ring copy-back share
  small.
- Deletable ring work ~= fetch 0.32 + landing 1.52 + compare/copy-back share ~= ~2 ms.
- The epoch snapshot re-adds the send copy ~0.42-0.49 ms (REFUTE B cost anchor) => NET ~1.5 ms
  on a 43.7 ms frame (~3-4%). MODEST. Honest: the trim is not a large win; the large costs
  (copies 9.9 ms, asking ~4.5 ms, GPU 12.9 ms) are elsewhere.

## What the trim deletes (graphify-code targets, refreshed graph)

For the epoch-frozen CPU-owned ring span only: relay_card_back (host.rs:9987), relay_land
(host.rs:10412), card_back (host.rs:10591), landing_from (host.rs:5665), compare
(host/card_steps.rs:303), piece (land.rs:687), refresh_from_writers (host.rs:5417),
defer_gpu_write (host.rs:13555), read_back_buffer (host.rs:16135). I.e. no GPU copy-back /
landing / card compare / dword merge / descriptor dirty-sync / flight-wait for returning
bytes of that span, because the snapshot is epoch-frozen and CPU-owned (no GPU writes to it).

## Preconditions / fail-closed

- Only the proven GPU-RO ring span, epoch-frozen (snapshot held to its fence). Any unresolved
  writer, any mutable live-read source, any non-ring heap => machinery STAYS (fail-closed).
- The snapshot must be epoch-correct (PB-23 canary passes for it) BEFORE its machinery is
  deleted; else deleting the compare/landing hides a wrong-epoch byte (the road quilt).
- Switch-gated (VICTORY_L0_TRIM), off = byte-identical.

## Must-fail

- A ring span with an unresolved GPU writer trimmed => wrong bytes reach the world (fail).
- A mutable live-read source trimmed => PB-23 violation (fail).
- Trim on but snapshot not epoch-frozen => road-quilt class (fail).
- Off => identical machinery (positive control).
- The ring ms counters drop by the trimmed amount when on (the value is realized).

## Refute B answers (BUILD WITH CHANGES, FIRST STEP ONLY; TRIM-1-REFUTE-B)

- FIRST STEP = skip fetch + land of GPU-RO ring pieces (the RING-PUTBACK-1 data-loss fix:
  putting card bytes back into a CPU-owned GPU-RO ring is wrong). Needs only the existing
  GPU-RO classification, NOT the unproven epoch. KEEP the compare (the only in-game
  wrong-epoch detector); count ring pieces it reports as differing; the skip disables itself
  on any differing piece. PARK the snapshot and the send-path deletions.
- P1-1 cost: landing 1.52 ms is CPU-summed over up to 4 land threads on the RELAY thread,
  which run 085042 shows ~22 ms idle => relay HEADROOM, not frame path. The snapshot re-add
  0.42-0.49 ms IS on the preparing/frame path. Realized frame value 0-0.7 ms, net can be
  NEGATIVE. Restate as relay headroom; the value check = off/on A/B at matched draws.
- P1-2 scope: restrict to relay_card_back, card_back, relay_land/landing_from, piece. DROP
  refresh_from_writers / defer_gpu_write / read_back_buffer (send/freshness; refresh_from_
  writers handles title CPU copies a CPU-rewritten ring still needs).
- P1-3 keep compare (must-fail 3 was vacuous with compare deleted).
- P1-4 counter drop is circular (LAND_US recorded only when ring_pieces>0 => 0 by
  construction); a drop proves path absence, not saved time. Use the A/B for value.
- P2: snapshot 3.5 MB vs credited 8.08 MB domain mismatch; hashing not in delete list, no ms;
  compare/hash CPU ms unmeasured; epoch precondition is a manual gate.

## SETTLEMENT (A and B disagreed; larger model = MAX settled by code read): PARK

A (DO NOT BUILD) wins. memclass::leaves(Mode::ReadOnly, class) = (class == GPU_RO)
(memclass.rs:435-441): under unified_back=ro (and the shipped Set/1 with default keeps) the
GPU-RO ring pieces are LEFT on the card, i.e. NOT declared for copy-back/fetch/land. The
085042 count run used VICTORY_UNIFIED_BACK=0 (Mode::Off, leaves=false => everything
declared), which is exactly where the ring's ~7.7-8 MB fetch/land came from. So the trim's
"delete fetch/land of GPU-RO ring" is ALREADY done by the shipped unified_back default; the
measured ~1.5-2 ms is an artifact of the non-default UNIFIED_BACK=0 in our experiments, not
additive value. On the correct gate the trim is ~0 => SUBSUMED => PARK.
B's first-step ring-putback fix is only relevant under UNIFIED_BACK=0 (a mode that declares
GPU-RO pieces); not the shipped default.
ACTION: park the trim; correct zero-copy run configs to unified_back=1 (shipped default) so
measurements are representative; the remaining zero-copy correctness item is PB-23 epoch
authority (snapshot for mutable; L0 live only provably-immutable), which on a deferred host
means the mutable ring cannot be both safe and zero-copy (Prologue's impossibility).

## Verdict sought

BUILD / BUILD THE COUNT ONLY / DO NOT BUILD (park). Given net ~1.5 ms and the risk of
deleting correctness machinery, the refutes should weigh payoff vs risk; parking until the
epoch authority is proven in-game (road clean over a long session) is defensible.