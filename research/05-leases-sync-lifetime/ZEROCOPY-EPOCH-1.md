# ZEROCOPY-EPOCH-1: make PB-23 (flight-snapshot / source-epoch) real (design)

Base max/substrate-wire c651a290e. The card canary (CARD-CANARY-1) pins it: L0 byte-exact
PASS on the 5080, but flight-snapshot FAIL (record -> rewrite ring -> execute delivers the
rewrite's bytes; two flights on one slot cross-contaminate; upload-snapshot controls pass).
The road-quilt class is PB-23, not offset. L0 direct reads LIVE title memory at GPU
execution; the title reuses ring slots between record and execution (it runs ahead of our
queued flights). WC_BAR shares the shape (CPU-mapped VRAM written at refresh, read later).
The old CPU path is epoch-correct only because its upload buffer is a separate snapshot.

GOAL: a direct zero-copy copy consumes its submission-epoch bytes (PB-23), or that source
is not zero-copied. Before broadening L0 / the ownership trim, this must hold.

## Options

A. EPOCH SNAPSHOT for reused sources: at record, CPU-copy the dirty runs into the
   submission's upload scratch (the old path) for sources that can be reused; L0 only for
   proven-stable sources. Epoch-correct; zero-copy lost for rings (they are the minority of
   bytes? measure). Simple, fail-closed.
B. PER-FLIGHT CARD RING for WC: write epoch N's changed bytes into VRAM buffer N; the GPU
   reads buffer N for flight N. Epoch-correct, still no CPU shuttle for the GPU read; costs
   a VRAM ring (depth = flights in air). Applies to WC_BAR; not to L0 (title memory).
C. REUSE-EXCLUSION (recommended): classify each L0 candidate source as ring (reused between
   record and execution) vs stable; route L0 ONLY for stable; ring/unknown -> A (snapshot).
   Classification from writer/usage metadata (the title's resource usage / upload-vs-default
   / per-flight rewrite pattern), fail-closed: unknown -> snapshot. The ownership proof
   (roadmap 2) gains not-reused-before-execution, not merely GPU-RO.
D. LATENCY BOUND: execute L0-bearing flights before the title's next epoch write. Hard on a
   deferred host (lists cap, queued flights); conflicts with the trim's delete-flight-wait;
   risky, not recommended as the primary.

RECOMMENDATION (updated with Prologue's recovered solution, THEIRS, adopted): the HYBRID.
Mutable / reused-ring sources and descriptor/CBV/VB bytes use a FLIGHT-PRIVATE SNAPSHOT
(Prologue's first-draw mechanism); true zero-copy L0 only for sources that can be held
stable (blocked guest alias or serialized flight), a narrow set on a deferred host.

Prologue's first-draw snapshot discipline (adopt for the snapshot path):
- Capture the EXACT descriptor/CBV/VB bytes into flight-private storage; preserve exact
  offsets, never round the guest address down into neighboring data.
- Retain that storage until the consuming fence retires.
- RECHECK the source immediately before submission; if it changed after recording, REFUSE
  that submission and rebuild the snapshot.
- NEVER refresh an existing snapshot while its GPU flight is active.
- Their tests overwrite the source during a paused flight and prove the GPU-visible
  snapshot stays the old epoch; the rectangle path snapshots descriptor header + exact
  96-byte CBV + VB and independently rejects descriptor/CBV/VB mutation before submission.

Prologue's L0 mechanism (stricter): retain exact physical backing; stable GPU-accessible
alias; BLOCK writes through the guest alias while the GPU consumes it; release guest access
only after the relevant fence + visibility op; keep old backing alive across remaps until
mapping_done/fence retirement. BUT generic native direct imports assumed a SERIALIZED
flight. IMPOSSIBILITY (THEIRS, confirmed by our card canary): there is NO mechanism that
lets the title overwrite a live ring slot while guaranteeing a delayed GPU copy reads its
previous contents. Hence on our deferred host, mutable rings MUST snapshot (or be excluded
from L0); zero-copy is only legal where the source is held stable or flights serialized.

So: A (Prologue hybrid snapshot) for mutable/reused + descriptor/CBV/VB; C (held-stable /
serialized) only where provable, fail-closed to A; B (per-flight WC ring) is the WC analogue
of the snapshot (freeze epoch N in VRAM buffer N). The ownership trim's delete-work domain
= the proven-stable set; the mutable set keeps a small exact CPU snapshot at record but
still deletes the GPU-write machinery (copy-back/compare/landing), which is the real win.

## Production canary (classify blast radius, switch-gated, diag)

VICTORY_L0_EPOCH_CANARY: at record, snapshot each L0 source run's bytes to scratch; at the
flight's fence, compare the destination (or the source) against the snapshot; count and log
per-buffer mismatches (which buffers/rings actually contaminate in-game). Identifies ring
vs stable empirically, feeding C's classification. Off = no cost.

## Must-fail

- The existing card flight-snapshot canary must PASS for whatever L0 routes after the fix:
  a reused ring routed direct -> fail. (Today it FAILS for L0; after C, L0 must not route
  rings, so the canary's L0 case is excluded / the snapshot control is what runs.)
- A source rewritten between record and execute that L0 still routes -> fail (PB-23).
- Unknown-classification source routed direct -> fail (fail-closed to snapshot).
- Off (canary/classification off) = byte-identical old path.
- WC per-flight ring (B): flight N dest holds epoch N even if the title rewrites before
  execution -> the ring canary passes; a shared single WC buffer -> fail.

## Refute A answers (BUILD THE COUNT ONLY; EPOCH-1-REFUTE-A)

- P0 C cannot prevent PB-23: "not rewritten recently" is a property of the PAST; PB-23 needs
  the FUTURE (bytes at record). No ring/reuse or shader-binding metadata in-tree (memclass =
  protection only; allow_uav/written = our copy's flags; watch = history). Fail-closed => C
  equals A for every source; any "stable" label is heuristic. ALSO: for a non-UAV copy with
  no declared writes, l0_run_allowed does NOT require GPU-RO, so ordinary CPU-uploaded
  buffers (the likely rings) are admitted today. => ADOPT A (Prologue hybrid snapshot) as
  the default for mutable; L0 live-read only for provably-IMMUTABLE (never rewritten), else
  fail-closed to snapshot. Effectively L0 live-read off for mutable now.
- P0 production canary: compare DESTINATION vs the snapshot at that submission's OWN fence
  (not source; source comparison false-positives on legitimate later writes and
  false-negatives X->Y->X). The card test already does got==recorded; keep that shape.
- P0 keep the card flight-snapshot L0 case with an INJECTABLE class (do not remove the only
  PB-23 pin); after the fix, L0 must not route mutable, so the canary's L0 case runs against
  the injectable class to stay meaningful.
- P1: epoch = RECORD (define it); snapshot lifetime named to the consuming fence; B (WC ring)
  needs per-flight binding identity (raw GVAs draw.rs:2023/2699/2731, descriptor/host.rs
  4871/4887/5404), a real depth number + ring accounting (WC_MAPPED_BYTES/CARD_BYTES/
  wc_bar_most), slot-free at fence; canary must cover WC too or B's trigger cannot fire.
  The trim's CPU-owned domain is the HIGHEST-risk L0 domain, not the safe one => trim only
  after the snapshot/epoch proof, count stage first.
- BUILD THE COUNT ONLY: this stage = canary fixes + L0 fail-closed-to-snapshot for mutable +
  Prologue snapshot discipline (recheck before submit, refuse+rebuild, never refresh while
  active, retain till fence). The ownership TRIM is a later stage after proof.

## Refute B answers (BUILD THE COUNT ONLY WITH CHANGES; EPOCH-1-REFUTE-B rev2)

- COST ANCHOR (the reframe): L0 = 2.8-3.8 MB/frame in 115-147 runs, ALL in the one 27 MiB
  GPU-RO ring (Card buffer first run, dirty every frame). The send copy L0 saves = 0.42-0.49
  ms (up to 1.44 at the contributor's SEND_OWN drop). A snapshot costs that SAME copy => the
  epoch fix is a WASH for L0; THE TRIM CARRIES THE VALUE (delete compare/fetch/copy-back/
  landing/descriptor-sync/flight-wait on the proven GPU-RO ring).
- P1-1 trim domain = the proven GPU-RO RING (not the stable set); the live run's 489 compare
  passes / 11786 pieces / 6.9 ms fetch waits / 10.2 ms copy-back / 14.3 ms landing are NOT
  attributed to the ring. COUNT STAGE: add per-ring attribution counters for those ms so the
  trim's value is measurable BEFORE adopting the hybrid on the ring.
- P1-2 recheck-before-submit doubles the source read (~0.45 ms) and rebuild-storms (ring
  rewritten every frame => refuse every submission). DROP it for fully-snapshotted runs (the
  snapshot is already epoch-frozen); keep/bound/count it only for live-read bytes it protects.
- P1-3 reconcile must-fail with A: classifier test driven through card_l0_dma_allows with a
  STABLE positive (immutable -> L0) and a MUTABLE knock-out negative (-> snapshot); card
  canary dest-vs-snapshot at its OWN fence (remove "(or the source)"); keep the L0 case with
  an injectable class so it is neither vacuous nor always-failing.
- P1-4 evidence primitive-only: canary = plain alloc (no placeholder/watch/guards); road quilt
  GUESS by elimination; WC placed bytes unlogged (placement line under victory_gpu::shadow,
  filtered); B ring depth 13.1 x 1024 MB vs 8334/15209 used (~13 GB) => PARK B.
- P2: dest-compare in-game is wait-bound (readback per flight) => batch/sample, keep OUT of
  the perf arm; snapshot = 3.4 MB + 0.45 ms (state it); copy at PREPARE not record (record
  holds locks); "L0 only held-stable" is option D in disguise (stall/serialize) => name the
  set or say L0 OFF for mutable.
- COUNT STAGE scope: attribution counters + classifier/canary fixes + prepare-time snapshot
  discipline + drop redundant recheck. NO routing change yet (wash); NO trim yet. Run the
  count, read the ring's ms, THEN design the trim on the proven GPU-RO ring.

## Trim targets (graphify-code, refreshed graph 21246 nodes, 2026-12-02)

The GPU-write machinery the trim would delete for the proven CPU-owned epoch-frozen ring:
relay_card_back (host.rs:9987), relay_land (host.rs:10412), card_back (host.rs:10591),
landing_from (host.rs:5665), compare (host/card_steps.rs:303), piece (land.rs:687),
refresh_from_writers (host.rs:5417), defer_gpu_write (host.rs:13555), read_back_buffer
(host.rs:16135). Gate: the count run's L0_RING attribution (compare/fetch/copy-back/landing
ms on the ring) must show the value BEFORE the trim is built (REFUTE B). Domain = the proven
GPU-RO ring only, epoch-frozen (snapshot), not the mutable live-read set.

## Gate

Design -> two independent refutes -> answer P0/P1 -> build switch-gated -> independent
review -> MAX reads -> production canary run (needs a pause/restart) -> then re-enable
zero-copy only where epoch-correct -> ownership trim. The road quilt must clear (L0 off or
epoch-correct) before any perf claim.
Classification (HARD rule 12-02): PB-13 GPU-DMA-blind = H_Lim (architecture). PB-18 wrong-epoch live read = I_Lim + U_Lim, NOT H_Lim. S2/S6 parked for I_Lim cost / U_Lim unknown, not hardware impossibility.
