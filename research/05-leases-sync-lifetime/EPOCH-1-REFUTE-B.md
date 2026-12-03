# EPOCH-1-REFUTE-B: independent refute of ZEROCOPY-EPOCH-1 (lens B: cost, evidence, can the tests fail)

Review sub-agent, NOT the author. Documents only: no build, no cargo, no game run, no commit, no
push, no subagent. Target `ZEROCOPY-EPOCH-1.md` (the 111-line version, updated at 07:53 with
Prologue's hybrid and EPOCH-1-REFUTE-A's answers; this refute started on the 57-line version and
targets the current one), on base `max/substrate-wire c651a290e`, against `CARD-CANARY-1.md`,
`ZEROCOPY-OWNERSHIP-ROADMAP.md`, `S2-REVIEW-1.md` (P2-6, the live-read shape), the live run
`rel045-dev2-check/substrate/bvh-runs/20261202-070512-mangrove-series-s-play`, and the card test
`build-substrate-wire/crates/victory-gpu/src/inplace.rs:2406-2525` (CODE).

Labels: CODE = read in this worktree; MEASURED = the live log or a quoted number from this PC;
THEIRS = quoted from procotos-art, Prologue, FLUXER-CORPUS-1 or the card notes, not re-taken; KIT = the
console contract; GUESS = not known. Exa is NOT connected in this session (no web search).
graphify-code: the `src-current` snapshot (18383 nodes) has no node for `card_l0_dma`,
`l0_source_offset`, `card_l0_again` or `laid_out_with` (get_node found none), so every site was read
in the worktree. graphify-kit: the kit graph has the console write watch and the memory pages, and
says nothing about `OpenExistingHeapFromAddress1` or about a CPU-mapped VRAM mapping being re-read
by a later flight; the epoch question is a host/D3D12 matter, not a console guarantee (KIT SILENT).
No kit text is copied here.

## VERDICT: BUILD THE COUNT ONLY, WITH CHANGES (the design's own stage, but three P1s in the new hybrid)

No P0. The design has adopted the right shape: A (snapshot) for mutable/reused bytes, C only for
provably immutable, B parked, the trim after proof. EPOCH-1-REFUTE-A already killed the
"classify-historical-reuse" idea; the design now says so. This lens agrees with the verdict and
finds the remaining cost and evidence holes in the ADOPTED hybrid:

- P1-1: the trim's "real win" is unquantified, and the design's own sentence gives it the wrong
  domain (the proven-stable set, not the mutable GPU-RO ring).
- P1-2: the recheck-before-submit discipline doubles the source read and can refuse/rebuild the
  submission on a ring that is rewritten every frame; no rate, no cost, no necessity argument.
- P1-3: the must-fail section was not reconciled with REFUTE A: the "existing card canary must
  PASS" sentence is still vacuous, the canary still says "(or the source)" against REFUTE A's
  destination-compare P0, and there is still no positive control that a provably-immutable source
  goes L0 in the production gate.
- P1-4: the in-game contamination and the WC_BAR trigger are still unmeasured (primitive only), and
  B's VRAM ring does not fit the live depth.

The one number that anchors the whole cost: the L0 direct is 3.4 MB a frame in about 122 runs, all
inside the one 27 MiB per-run heap (MEASURED, below). The snapshot the design adopts costs the same
CPU copy L0 saves, so the epoch fix is a wash for L0 and the trim has to carry the value. That makes
P1-1 the load-bearing finding.

---

## The measured base (MEASURED, `20261202-070512`, L0 on, WC_BAR=3)

- `L0_DMA per frame`: 2.8 to 3.8 MB in 115 to 147 runs (median about 3.4 MB / 122 runs), all inside
  ONE per-run heap: `a heap opened on 1 card copies (28311552 MB)` = 27 MiB (28311552 bytes). 0
  watch silent, 0 run gone, 0 host refused, 0 let-go, 0 timeouts.
- `bytes of submissions' own sent up` (the CPU send copy, L0 bytes excluded): 9.5 to 10.5 MB in
  258 to 284 runs, 1.08 to 1.39 ms `taking them out of the CPU sides`.
- `20.0 fps, 50.1 ms/frame (26.2 preparing: copies 10.2 ms 46.5 MB ... 10.2 copying back 0.6 MB)`.
- `card's own 8334 of 15209 MB; shared with the card 5799 of 15058 MB` at the end (run range 1258
  to 8334 MB of 15209). The brief's 7.4 GB used sits inside the measured range.
- Flights in the air: 13.1 per wait (`refreshes under other copies' writes ... per wait 13.1
  flights in the air`), 31 flights landed a frame.
- One run of the same build opened 0: `20261202-070436` logs `1 watch silent on the opened span`
  (the fail-closed path), so L0's engagement is not deterministic.
- Every substrate run in that folder is `VICTORY_LOW_L0_DMA=1` (five env files); there is no
  L0-off arm on this exe.

The 27 MiB heap is the first GPU-RO run of the 174 MiB Card buffer (CODE `shadow.rs:1173-1283`; the
run base 0xb10000, 27 MiB, `NICK-413-REPLY.md`; `FLUXER-CORPUS-1.md` Z2 calls it a per-frame
CPU-written constant/table ring, THEIRS). Our run shows it dirty every frame for the whole run, so
it is a ring by construction, not a stable interval. The snapshot the design adopts for it is
3.4 MB a frame, and the send copy L0 saves is 0.42 to 0.49 ms at our measured 10 MB / 1.3 ms (7.5
GB/s), or 1.44 ms at procotos-art's measured SEND_OWN drop (2.37 to 0.93 ms for 3.2 MB / 130 runs, THEIRS).
That is a wash, and it is why the design's "real win" must be the trim, not L0.

## P1-1 (CODE/MEASURED, the trim's domain and its win): "the trim's delete-work domain = the
proven-stable set" contradicts "the mutable set still deletes the GPU-write machinery"

The design says, lines 59 to 61:

> The ownership trim's delete-work domain = the proven-stable set; the mutable set keeps a small
> exact CPU snapshot at record but still deletes the GPU-write machinery (copy-back/compare/
> landing), which is the real win.

These two clauses disagree. The proven-stable (immutable) set is what L0 live-read is kept for
(C); it is small or empty today and it is not where the GPU-write machinery runs. The GPU-write
machinery (landing, compare, dword merge, descriptor dirty sync, flight wait) runs on the GPU-RO
mutable interval, the 27 MiB ring, which is exactly the set that must snapshot under A. So the
"real win" is the mutable GPU-RO ring's trim, not the proven-stable set's. The roadmap's step 3 says
the same ("for a PROVEN GPU-RO interval there are none, so all of it is deletable"). The design
should say: the trim's domain is the proven GPU-RO interval (the ring, mutable for CPU bytes); the
epoch fix (snapshot) is for the CPU bytes; the two proofs are orthogonal.

The win itself is unquantified. The live run's candidates (MEASURED):

- `our passes over copies in the card's memory per frame: 142 hash passes over 326 pieces ... 489
  compare passes`.
- `host copies in the card's memory ... per frame: 14.8 MB sent up in 70653 ranges, 11786 pieces
  compared on the card, 654 of them fetched (33.4 MB) with 21.3 more waits for the card (6.9 ms)`.
- `refreshes under other copies' writes ... waited for the writers ... 1.00 waits, 15.72 ms`.
- `10.2 copying back 0.6 MB`; `the relay ... 14.3 ms landing`.

None of these is attributed to the 27 MiB ring. The design's acceptance of a wash on L0 rests on a
trim win that has no ms figure and no counter. Smallest fix: name the counter/line that will show
the trim's win on the 27 MiB run (compare passes and fetch waits on that run, landing bytes for it)
before the hybrid is adopted on "the real win"; fix the domain sentence to the GPU-RO interval.

## P1-2 (THEIRS/CODE, the recheck discipline): "RECHECK the source immediately before submission;
if it changed after recording, REFUSE that submission and rebuild the snapshot"

This is the one new cost in the adopted hybrid, and it is not costed.

- A recheck is a second read of the captured bytes. For the 3.4 MB ring snapshot that is another
  0.42 to 0.49 ms a frame (our rate) on the submitting path, doubling the snapshot read.
- The ring is rewritten every frame (MEASURED, 3.4 MB a frame). A recheck "immediately before
  submission" that refuses on ANY change will fire whenever the title wrote the ring between
  record and submit, which is the common case for a per-frame ring; the design gives no refuse
  rate. A refused submission is "rebuild the snapshot", i.e. re-record and re-submit the
  submission, a cost the design does not bound and a possible rebuild storm of the same class as
  the alias-fallback storm the project already fought (see the `ask_flush`/`ask_once` history).
- The recheck is only necessary for bytes that are NOT snapshotted. If A snapshots every L0 source
  run at record, the GPU reads the snapshot and a later source write is harmless to the GPU read
  (it belongs to a later flight, PB-23). So the recheck is redundant for a fully snapshotted L0
  set and is needed only for the descriptor/CBV/VB path if that path still reads live. The design
  does not say which path is not snapshotted.

Smallest fix: state what the recheck protects (which bytes are read live); if A snapshots all L0
runs, drop the recheck for them and keep it only for the descriptor/CBV/VB path if that path is
live. If kept, give the refuse rate and the rebuild cost, and count both.

Related (CODE): the descriptor/CBV/VB discipline may already be satisfied by the send's pairs.
`run_work` reads exact words from `shadow.card_data()` (`send.rs:381-398`), which the refresh
copied at prepare (`host.rs:15125-15140`), so the pairs are a snapshot at refresh. The design
should map the in-tree descriptor path before claiming new work there; if the pairs are the path,
the "exact descriptor/CBV/VB snapshot" is already the code and costs nothing new.

## P1-3 (CODE, the must-fail section was not reconciled with REFUTE A): the canary sentence is still
vacuous, "(or the source)" still contradicts the destination-compare P0, and the positive control
is still missing

The design's must-fail list (lines 72 to 79) is unchanged from the pre-REFUTE-A text, while REFUTE
A's answers (lines 91 to 96) say: compare the DESTINATION at the submission's own fence, and keep
the card L0 case with an INJECTABLE class. The must-fail list must be rewritten to say that, or the
next reviewer will test the old claims.

Concretely, line 72-74 is still vacuous: the card test (`inplace.rs:2406-2525`, CODE) calls
`record_copy` on its own `Rig`, not `card_l0_dma_allows`/`l0_run_allowed`/the classifier, so
unchanged it still FAILS after the fix, and re-scoped to the upload control it does not exercise
L0. REFUTE A's injectable class fixes the "does not exercise L0" half, but only if the injected
class is driven through the production gate; the design does not say how the injection reaches
`card_l0_dma_allows` (which reads the shadow's `L0Dma`, a production type) in a test. And there is
still no POSITIVE control that a provably-immutable source is routed to L0: with "effectively L0
live-read off for mutable now", the immutable set may be empty, and the count would prove nothing
about the L0 path surviving.

Also line 66 still says "compare the destination (or the source) against the snapshot", against
REFUTE A's P0 (destination; a source compare false-positives on legitimate later writes and
false-negatives X to Y to X). The canary section must say destination, and the cost of a
destination compare is P2-1.

Smallest fix: a classifier unit test with a stable source (positive: must route L0, and the
primitive copy must read the recorded bytes) and a mutable source (negative: must route snapshot,
and the knock-out that forces L0 must read the later bytes). Drive the classifier through the same
predicate `card_l0_dma_allows` uses, not a parallel copy.

## P1-4 (MEASURED/THEIRS, the evidence is not in-game, and B does not fit): the contamination is
primitive-only; WC_BAR's trigger is unlogged; B's ring is depth x buffer

In-game contamination: `CARD-CANARY-1.md` says it is not measured (plain 16 MiB allocation, no
placeholder, no write watch, no guards). The design still states "The road-quilt class is PB-23, not
offset" as fact (line 6). What is measured: the offset is cleared on the card (test 1, 200704 bytes,
0 mismatches); the primitive admits the violation (test 2, 4096 bytes all the rewrite's); the run
shows a patchy road with L0 on (the user's eye); one run opened 0 with no recorded eye verdict; no
L0-off arm exists. So the road quilt is attribution by elimination, GUESS. The design should label
it. The run that measures it: the epoch canary over the same road scene, L0 on, with the answering
line being the per-buffer destination mismatch count (test 2's shape) plus `L0_DMA per frame` to
show the runs went direct. That line does not exist yet.

WC_BAR: the design now says "canary must cover WC too or B's trigger cannot fire" (REFUTE A P1),
which is right, but the trigger is unobservable today. The placement info line is in
`victory_gpu::shadow` (`shadow.rs:1675-1679`) and the run's `VICTORY_LOG` enables only
`victory_gpu::host`; no info line counts `WC_MAPPED_BYTES`. So we cannot say whether WC_BAR placed
anything in `20261202-070512`. The `2.62 MB` in the `wc_no_back` line is a different feature. Add
the placed/bytes line before B's trigger can be judged.

B's VRAM cost: depth = flights in air = 13.1 (MEASURED); the WC cap is 1024 MB default and never
past a quarter of the card's budget (`shadow.rs:1607-1616`; budget/4 = 3802 MB at 15209). At the
cap and depth 13 that is up to about 13 GB, over the 5.5 to 6.9 GB free (8334 of 15209 MB used).
The ring fits only if the cap is divided by the depth (about 79 MB), which shrinks procotos-art's 683.9 MB
placed set (THEIRS) to a fraction. The alternative, a ring of only the changed bytes per flight
(2.62 MB a frame), is about 34 MB but is not "the GPU reads buffer N" for the unchanged bytes; it
is a different mechanism. Smallest fix: give the depth and the cap/depth arithmetic, and bound the
ring or drop B.

## P2 findings

1. (P2, cost) The destination compare that REFUTE A requires is the sound signal but is on the
   critical path. In-game it needs a readback resource per flight (the card copy is not
   CPU-readable) plus the fence; the run's readback is wait-bound (`10.2 ms copying back 0.6 MB`),
   so a per-flight destination compare of 3.4 MB a frame could cost several ms and distort the very
   timing the canary measures. Batch it (one readback per flight, compare offline) or sample a
   subset, and keep the canary out of any perf arm. The card test's `got==recorded` is a full
   readback in its own `Rig`, which is fine there and not evidence for the in-game cost.

2. (P2, cost) The snapshot at record is 3.4 MB a frame, about 0.45 ms, plus 3.4 MB of scratch. The
   design calls it "small exact"; state the number. The snapshot lifetime is already safe: the
   upload pool is given back at `card_done` ("when nothing of ours is on the card", CODE
   `send.rs:175-182`, `host.rs:9842-9848`), which is stronger than "never refresh while its flight
   is active", so that discipline costs nothing new.

3. (P2, CODE) "At record, CPU-copy" is the wrong copy site: the old path copies at prepare/take
   (`send.rs:519-534`, called at `host.rs:9308`/`9688`), and `Own::record` runs under the
   recorder's locks (`host.rs:9543`). The simplest A is "do not route mutable sources to L0" at
   prepare, which is the old copy with no new copy site. The design's "at record" can move the copy
   under the record locks for no gain.

4. (P2, design) The hybrid's "true zero-copy L0 only for sources that can be held stable (blocked
   guest alias or serialized flight)" is option D in disguise. On a deferred host, blocking the
   guest alias while the GPU consumes the slot stalls the title (the freeze class); serializing the
   flight reintroduces the flight wait the trim wants to delete. The design says "a narrow set",
   but it should name the set, or say plainly that L0 live-read is off in this stage and be done.

5. (P2, evidence) The L0 source is not only the 27 MiB GPU-RO run: REFUTE A P0 notes
   `l0_run_allowed` admits a non-UAV, non-declared-write run without GPU-RO (`shadow.rs:1398-1406`).
   The live run opened one heap, but a future open on a 16 MiB non-UAV buffer would add L0 bytes and
   grow A's snapshot. Size A against the gate's actual admits, not today's 3.4 MB.

## What I tried and could NOT break

- A's epoch correctness: the submission's upload memory is held until `card_done` (nothing of ours
  on the card), so a snapshot into it is a real snapshot (CODE). The design's snapshot path is
  sound.
- The hybrid's lifetime discipline: "never refresh while the flight is active" is already the
  pool's behavior (give_back at card_done), so it adds no work.
- The fail-closed direction: A for mutable adds no corruption; a wrong classifier label gives the
  road quilt (visual), not title data loss.
- The going-back race (S2-REVIEW-1 P1-1) is closed in this line (`3a68ad4fd`, `GOING_BACK` in
  `watch/lowprivate.rs`), so I did not reopen it.
- The offset and containment (cleared by CARD-CANARY-1 and S2-REVIEW-1): not re-opened; the 27 MiB
  heap opens with off 0.
- The card canary's controls: the upload snapshot control is a sound discriminator; the primitive
  violation is measured (4096/4096 and CASE B).

## What I did NOT check

- No build, no cargo, no game run. All numbers are from the live log and the quoted notes; procotos-art's
  and Prologue's numbers are THEIRS, not re-taken.
- The exact stable (immutable) fraction of L0 bytes: no run classifies them; I infer about 0 from
  the per-frame dirty pattern in the 27 MiB heap. Whether a specific slot is reused between record
  and execution is unmeasured (PB-23's open question).
- WC_BAR's placed bytes on our rig (unlogged), and the 5080 driver's behaviour for B's ring.
- The in-tree descriptor/CBV/VB path: whether it reads title memory live (the design's new
  snapshot discipline would be a no-op if the send pairs are the path, which is likely).
- The trim's ms on the 27 MiB run: the counters above exist but are not attributed to the ring.
- Exa not connected; graphify-code has no nodes for this line; the kit is silent on the host heap
  API and the epoch.