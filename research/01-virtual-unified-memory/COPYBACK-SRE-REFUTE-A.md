# COPYBACK-SRE-REFUTE-A: independent refute, lens = CONTRACT and DATA LOSS

Refuter A (did not write the design; not told the author's hope). Read-only: no cargo, no game, no
commit. Target `COPYBACK-SRE-1.md`, input `COPYBACK-WHY-1.md`. Code re-read in `build-texcam` HEAD
`604a25b00ff9e490e803d44d3618e71eee562085` (the two uncommitted `texgen.rs` / `texgen/tests.rs` edits
are another agent's and were ignored, per brief). The graph snapshot `docs/graph/src-current` is behind
that HEAD, so every line below was confirmed in the worktree, not the graph.

Sources used (CLAUDE.md holy-grail rule): graphify-code (`explain take_now / word_runs /
unified_pieces`, callers confirmed in worktree); graphify-notes (copy-back / [#3838](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/3838) / one-home
community, MAX-UNIFIEDBACK-1 sec 6); contracts `docs/contracts/` LD + MEM + CP (kit 10.0.26100.9661,
checked paraphrases, M8 review 12-01); `MAX-UNIFIEDBACK-1.md` sec 6.6 / 7; WORKBOARD tail + topic grep
(keep_stores, [#3838](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/3838), unified_alias, one-home); the worktree reads named per finding. Exa NOT used:
every question here is our own code, our own log and the console contract, which the graph, the
contracts and the worktree answer; no driver/D3D12 behaviour was guessed (the one D3D12 fact, raw
`CopyBufferRegion` between card resources, is already in our fetch path, host.rs:10507/10510). Kit NOT
re-opened: the axioms cited are the checked paraphrases in `docs/contracts/`.

Labels: KIT = contract axiom; MEASURED = run 162631 number; CODE = read in the worktree; DERIVED =
arithmetic; GUESS = not established. Limitation classes per CLAUDE.md: H_Lim / I_Lim / U_Lim. Nothing
below is declared hardware-impossible; every DO NOT BUILD is a cost/risk verdict (I_Lim), and the
route stays open.

---

## Verdicts (one word per part, per CONDUCTOR)

| Part | Verdict | Why (one line) |
|---|---|---|
| COUNT stage C1-C4 | **BUILD WITH CHANGES** | C1/C2 are sound pure counters; C1 must measure the REAL compare volume in the default config (the existing "title-changed runs 0.0" is a vacuous zero, P0-1); C3's per-frame clear is blind to late landings (P1-5); C4 is a perturbing, structurally blind probe, not a byte-identical counter (P1-6). |
| 2A reset-safe changed-dword send | **DO NOT BUILD as written** (I_Lim, route open) | The mechanism (raw fetch into R3 + `word_runs` value-diff) silently replaces the cited 6.6(c) title-wins merge into R1, inherits the write hole, adds a torn-baseline race, and its prize rests on a vacuous zero (P0-1, P0-2, P1-1, P1-2). Re-design to 6.6(c) or add the merge's skip discipline, and re-count first. |
| 2B alias card-to-card / one holder | **BUILD WITH CHANGES (B1)**; B2 parked (I_Lim) | B1 is feasible only after C2 plus a format/layout compatibility gate (P1-3), fence ordering (P1-1 shared), and partial-overlap offset mapping (P2-3). B2 one-holder needs physical-page identity (P1-4), the MEM-A15 protection fix and WT-A9 cross-view tracking: it is the separate section-holder substrate, not buildable here. |

The design's own first step (build the count, not 2A/2B) is right. The count is buildable, but not as
one byte-identical commit lumping C4 with C1-C3, and not carrying the invalid "0.0 means ~nothing"
claim. 2A as written is weaker than the basis it cites and must not be built on the present evidence.

---

## P0 findings (data loss, or evidence that would license a wrong build)

### P0-1. The 2A prize rests on a VACUOUS ZERO: "title-changed runs 0.0" is no-observation, not no-events (CODE + KIT)

The unified line's `{:.1} runs the title changed in card copies with writes left` is `LINE[4]`
(memclass.rs:823-824, 863-865, printed :890/908). Its doc says it counts dwords "sent alone with
`unified_keep_stores` 1". Its ONLY production caller is `take_now` shadow.rs:8556, inside the
changed-dword branch gated at :8516-8519 by
`changes_only || send_changed() || (ub_left && UNIFIED_KEEP_STORES.on())`. In the shipping config
(unified_back=1, keep_stores=0, changes_only false, send_changed false) that branch is NOT reached for
a left card copy: the `else` at :8520-8524 runs `copy_as` -> `copy_now_one` (whole), which never calls
`word_runs` and never calls `title_changed`. (The sibling `wcnoback::title_changed` at :8553 is gated
on `wcnb == CARD_ONLY`, also inactive under unified_back=1.) So `LINE[4] = 0.0` in run 162631 because
the compare NEVER EXECUTED, not because the title changed nothing.

COPYBACK-WHY-1 sec 2 reads this as "the compare found no title changes in those copies this frame, so
a changed-dword send would have sent ~nothing" (MEASURED label). COPYBACK-SRE-1 sec 2A repeats it
("title-changed runs 0.0 (MEASURED) ... the prize is ... a near-zero changed-dword send") and C1 says
it "confirms title-changed runs 0.0 means a reset-safe changed-dword send would send ~nothing. Decides
whether 2A is worth building." That confirmation is invalid: the observer was never armed. This is
exactly the CONDUCTOR vacuous-zero standard's dangerous case (a zero read as "safe to enable" while the
observer never ran), and the same class the board measured at 07:2x (readers_noted 23890 of 585028
reuses = 4 percent, epoch_violations 0 UNANSWERABLE).

Concrete consequence: the real changed-dword volume under a card baseline is NOT ~0. For every left
piece, the dwords the shader wrote and the title did not re-write differ (title stale vs card new), so
a card-baseline value-diff sends them all (see P0-2). The "near-zero send" prize is unestablished and
likely wrong for the 28.8 MB population, which is precisely "card copies with writes left".

Smallest fix: C1 must run the compare COUNT-ONLY in the DEFAULT config (keep_stores=0) over the left
card copies, counting the dwords a card-baseline diff WOULD send, with a positive control that injects
a known title change and a known shader-only change and asserts both are counted. Retract the
"0.0 means ~nothing" MEASURED claim in both documents; relabel it "0.0 = compare not executed in the
default config (no observation)". The lever-1 ranking must wait for that count. Class: I_Lim (our
counter is gated off the path we need), not a hardware wall.

### P0-2. 2A's mechanism drops the title-wins merge it cites, inherits the write hole, and makes it timing-dependent (CODE + KIT)

The cited basis, MAX-UNIFIEDBACK-1 sec 6.6(c), says: "fetch the card's bytes for that page's left
pieces and **land them before the refresh**. Title writes and GPU writes then **merge as in the normal
path**." The normal path is `card_merge_relay` (shadow.rs:9270) / `merge_under_writes` (:7654) /
`relay_merge` (:7087). `card_merge_relay`'s own doc (:9262-9267) is explicit: it leaves out "bytes of
the CPU's side that hold title bytes the card had not received when the fetch ran, those still to go up
and those that went up with a later send ... taking it for a shader's write would put it over what the
title wrote." It reads title just before the store (:9301) and skips via `card.dirty` / `card.sent` /
`fetched_after` (:9292-9297). That is the LD-A1 / LD-A16 / CP-A25 title-wins merge, and it is reset-safe
(the reset is a title byte the card had not received, so it is kept out of the merge and then sent by
the refresh).

COPYBACK-SRE-1 sec 2A CHANGES this: "the fetch lands into R3, NOT into R1 (title memory), so it does
not create the RING-PUTBACK-1 lost-write", then `word_runs(title vs R3-now-card-current)`. `word_runs`
(shadow.rs:4795, called at :8551) is a pure value-diff (`dword_runs` / `word_runs_avx2`), with NO
dirty/sent skip, NO read-title-just-before-store, NO `fetched_after`. It is the keep_stores compare
mechanism with the baseline swapped from R3-stale to R3-card-current.

The stated rationale is a false equivalence. RING-PUTBACK-1 (board 08:5x, RING-PUTBACK-1.md) was the
L0 in-place ring's RAW put-back of stale card bytes over newer title writes. 6.6(c)'s "merge as in the
normal path" is NOT a raw put-back; it is the title-wins merge that keeps out exactly those bytes. So
diverting to R3 to "avoid RING-PUTBACK" avoids a hazard the cited mechanism did not have, and in
exchange drops the protections it did have.

Data-loss sequence (the write hole, inherited and then made non-deterministic):
1. Page P is title-written this frame (some dword X reset to 0). P is a left card copy (ub_left).
2. Flight N's shader wrote dword Y on P's card side (R2) to S; Y was never written by the title, whose
   R1/R3 hold the older T.
3. A1 fetches R2 into R3, `word_runs(T vs S)` finds a diff at Y, sends T over S. R2.Y = T (stale title).
   The shader's S is lost. On the console (LD-A1 one copy) Y holds S, because the title never stored Y.
4. Timing dependence: if the fetch reads Y BEFORE flight N's shader executes, R3.Y = pre-shader value
   = T, no diff, no send, S survives. If AFTER, S is overwritten. Whole-send (today) always overwrites
   deterministically; A1 overwrites or preserves depending on fetch-vs-shader timing. That is a NEW
   intermittent-artifact race the shipping default does not have.

This also breaks the design's own must-fail 2A.4 ("a shader-written dword with no title change stays on
R2 ... the changed-dword send touches only title-changed dwords"). Under a card-baseline value-diff,
"shader-written, title-unchanged" IS a diff (title stale != card new) and IS sent. The must-fail as
written fails under A1 AND under today's whole-send (memclass.rs:48-54 documents the whole send going
"over what shaders left beside it", the 11-28 "write hole"). So must-fail 2A.4 tests a property the
shipping default does not have; it cannot serve as A1's acceptance gate, and "CP-A25/LD-A16 title-wins
KEPT" is overclaimed (CP-A25 = do not lose title writes before submit, which A1 keeps; LD-A16 = landing
must not undo title writes, the other direction; neither says "refresh must not overwrite shader
writes", which is the LD-A1 one-copy property the write hole violates).

Smallest fix (choose one):
- (a) Implement 6.6(c) AS WRITTEN: fetch the left pieces and run the normal title-wins merge
  (`card_merge_relay` with its dirty/sent/`fetched_after` skip) into R1, then refresh. This is
  reset-safe and keeps the write hole no worse than upstream (the merge preserves title bytes the card
  had not received). The RING-PUTBACK fear does not apply to this merge.
- (b) If the R3 diversion is kept, replace `word_runs` value-diff with the merge's skip discipline
  (do not send a dword the card changed and the title did not store, do not undo a later flight's
  write), and LABEL the residual write hole an inherited I_Lim deviation, picture-gated, not
  "title-wins KEPT".
Either way, correct must-fail 2A.4 to the real acceptance gate: "A1's card bytes after refresh ==
whole-send's card bytes after refresh" (byte-exact equivalence on the left pieces) PLUS the reset
canary (INDIRECT_LARGEST <= ~425, indirect line; unit test
`a_counter_reset_reaches_the_card_only_without_keep_stores` shadow.rs / MAX-UNIFIEDBACK-1 sec 7).
Class: I_Lim (our mechanism choice). The route is open; 6.6(c) is the stronger starting point.

---

## P1 findings (each with a concrete sequence and the smallest fix)

### P1-1. 2A/2B fetch must be ordered behind EVERY flight whose writes are left, and must not undo a later flight (KIT LD-A17, CODE)

`relay_card_back` (host.rs:10490-10538) orders the fetch by `line().target` (or the copy queue's
fence) and prefers the flight-end capture (`copied_from`/arena, :10506) over the live side (:10510).
LD-A17: the copy-queue fetch of flight N reads memory ordered only by N's fence; later flights' bytes
seen early are legal but must not be landed as N's under a wrong fence. `card_merge_relay`'s
`fetched_after` + `sent.near` (:9296) is the skip that stops a later send being undone.

Sequence (reset canary reproduced): A1's fetch for the refresh of submission N+1 waits only for an
older fence and reads R2 BEFORE flight N's shader wrote the counter N. Baseline = pre-shader 0. Title
reset = 0. `word_runs(0 vs 0)` = no diff, no send. R2 keeps N. Next dispatch increments N -> N+1:
the growing mesh (INDIRECT_LARGEST tens of thousands), the exact keep_stores=1 failure. So the fetch
seeing the left writes is not optional; it is the reset-safety condition.

Fix: A1/B1's fetch must wait for the newest flight that left writes on the piece (or use the
flight-end capture), and the send must apply the `fetched_after`/`sent.near` skip so a dword a later
flight will write is not overwritten. Must-fail: reset canary with N+1 in flight; INDIRECT_LARGEST
<= ~425 across frames; a unit test where the fetch is ordered behind an older fence MUST lose the
reset (positive control for the ordering). The design cites LD-A17 but frames it only as "landing under
a wrong fence"; for A1 the fetch lands in R3 (no title landing), so the real hazard is a torn/stale
COMPARE BASELINE and an overwriting send, which the design does not name.

### P1-2. 2A's fetch cannot reuse the relay thread's arena/fence/event from the prepare thread (CODE)

The fetch at host.rs:10500-10538 uses `allocator`, `list`, `buffer`, `fence`, `event` that the comment
(:10496-10498) says are "this thread's" (the relay/landing thread), and `QUEUE_ORDER` (:10527). A1's
fetch runs in the prepare/submit thread (inside `take_now`). Reusing the relay's staging buffer, fence
and event concurrently corrupts the landing's fetch (two threads resetting the same allocator/list,
signalling the same fence). The design says "reuses the existing fetch (host.rs:10507)" without
addressing thread ownership.

Fix: A1 needs its own copy-queue staging/fence/event, or must serialize against the relay's fetch
(a lock the relay also takes), or must run its narrow fetch ON the relay thread before the refresh
reads R3. Name which, and add a must-fail that runs a prepare-thread fetch concurrently with a relay
landing and asserts the landing's bytes are intact.

### P1-3. 2B B1 card-to-card is only valid between compatible layouts; C2 does not count format (CODE + KIT LD-A23)

`others_hold` (shadow.rs:10848-10861) matches RANGE overlap among BUFFERS (256 entries) and LOOSE; it
returns a bool, not the resource kind, dimension, format or tiling. `CopyBufferRegion` is a raw byte
copy. Between two buffers (linear) it is sound. Between a tiled/swizzled texture resource and a buffer
(or two different swizzle modes) it corrupts: LD-A23 says a GPU-written texture lies in its swizzle
layout, computable from the resource; a raw copy ignores that. The alias guard fires on wc pieces of
copies under 1 MiB (memclass.rs:42-44, unified_shared :6845-6854); small textures can overlap a buffer.

Sequence: copy1 is a small tiled texture with left shader writes; copy2 is a buffer overlapping the
same title range. B1 copies copy1's R2 (tiled bytes) into copy2's R2 (linear). copy2's shaders read
garbage; the picture breaks, and the guard that used to land copy1 into R1 (so copy2 refreshed linear
title bytes) is gone.

Fix: C2 (or B1's feasibility gate) must record both resources' dimension/format/layout and refuse
card-to-card across incompatible layouts (fall back to the R1 round trip for those). Add a must-fail
with a tiled-vs-buffer overlap that B1 MUST refuse. C2's carded/host/busy split alone does not
establish B1 feasibility.

### P1-4. 2B B2 one-holder needs physical-page identity, not range overlap (KIT MEM-A16, CODE)

MEM-A16 is about the SAME PHYSICAL PAGES mapped at many addresses. `others_hold` tests title-address
range overlap, which is not the same thing: a window and its buffer share pages, but a lazy-ahead copy
and the original are different backings of one range at different times, and two allocations never
share a title address simultaneously. Unifying holders on range overlap alone can merge distinct
memory. `inplace.rs` has the page identity (`pages_of`, `has_alias`, `shown_elsewhere`, per MEM.md
code map A16).

Fix: B2 must verify the overlapping copies map the same physical pages (section + offset) before
unifying; C2 should count physical-page-identity overlaps separately from mere range overlaps. B2 also
needs the MEM-A15 view-protection fix (xmem.rs:2275 maps every view read-write today, VIOLATES) and
WT-A9 cross-view write tracking; those are the separate section-holder substrate
(ZEROCOPY-SECTION-HOLDER-2). B2 is DO NOT BUILD here (I_Lim, parked behind that substrate), not
impossible.

### P1-5. C3's per-frame side-table clear is blind to late landings (CODE + CONDUCTOR vacuous-zero)

C3 populates (shadow_ptr, a, b) at `unified_pieces` shadow.rs:6795 (submit) and reads it at fetch
(host.rs:10549), put (:10649), compare (:10360), "cleared per frame". The relay lands BESIDE prep and
often LATE (the known stretch / PB-23 population; COPYBACK-WHY sec 4: 14 landings/frame, settles
0.1/frame). A piece declared in frame N whose fetch runs in frame N+1 finds the table cleared: it is
attributed non-alias. So "alias-guarded fetch ~0" can be no-observation (the entry was cleared before
the late read), not no-events. The design's ordering claim ("declaration precedes landing") is true
but the CLEAR removes the entry before a late read.

Fix: key the table by (shadow, flight) and retire it at `copy_back_done` (host.rs:10736-10739), not
per frame. Positive control must include a LATE landing (declared frame N, fetched frame N+1) and
assert it is still attributed alias-guarded. Report the share of alias-guarded pieces whose landing
was late, so a zero is interpretable.

### P1-6. C4 is a perturbing probe and is structurally blind for much of the cpu-only population (CODE)

`probe/class.rs` header: "test only, off by default ... pages are made inaccessible for a second at a
time ... A title call the runtime passes straight to the host (`WriteFile`, `send`) from armed memory
would fail for that second". So C4 ON changes page protection and can fail title host calls: it is a
title-visible behaviour change, NOT a byte-identical counter. The count-stage rule ("no behaviour
change ... off byte-identical") holds OFF but is misleading ON; C4 must not be lumped into the same
"one commit, off byte-identical" arm as C1-C3.

Worse, the probe EXCLUDES pages that are (header lines 11-17): not committed plain read-write (write
guard made read-only, lazy copy holds ahead, foreign protection); in a 64 KiB block the write guard
protects (`guards_any`); physical views (unless `VICTORY_READER_PROBE_VIEWS=1`). The cpu-only class is
"no GPU bits: the GPU reaches the pages only through another mapping" (memclass.rs:25-26) = physical
views / aliases, and title-written cpu-only blocks are guard-protected. So the probe is structurally
blind for a large share of exactly the population C4 must census. A zero-read result is UNANSWERABLE
unless the excluded share is reported (the 4-percent-coverage lesson, board 07:2x).

Fix: run C4 as its OWN perturbing arm (separate launch, not stacked with C1-C3), with the recipe
watching for failed file/network calls and fault latency. Report the share of cpu-only pages excluded
by each arming condition (physical view / guarded / non-RW / lazy). The positive control must fire on
a cpu-only page OF THE ACTUAL POPULATION (a physical view, or a guarded block with VIEWS=1), not only
"a known-read wc page". A cpu-only zero with a high excluded share is UNANSWERABLE, never "safe to
skip". Class: U_Lim on whether the title reads cpu-only ranges; I_Lim on the probe's coverage.

### P1-7. R7 cpu-only skip is only safe with the alias landed or one holder; C4 alone does not establish it (KIT MEM-A16 / LD-A3 / LD-A11)

The inventory R7 verdict is SHARE / skip gated by C4's read census. cpu-only has no GPU bits; the GPU
writes the ALIAS (wc class). If the alias piece is LEFT (wc_pieces=2 / under the floor) and cpu-only
copy-back is skipped, the shared physical page is stale at the cpu-only address. A title read there
must fault-in from the ALIAS's card resource (the cpu-only copy has no GPU writes to fetch). Until one
holder (B2) exists or the alias is guaranteed landed, skipping cpu-only copy-back loses GPU writes read
through the cpu-only address. LD-A3 freedom ("never land unobserved") requires that NO address of the
page is observed, and LD-A11/MEM-A26 require fault-in or land-before-read for WC reads.

Sequence: GPU writes alias A (wc, left on card). Title never reads A but reads the cpu-only address C
of the same page after a fence. C's copy-back was skipped (C4 said cpu-only reads 0, but the probe was
blind for the guarded/physical-view page, P1-6). C holds stale bytes; the fault-in path fetches from
C's own card side (no GPU writes) not A's. Title reads stale. MEM-A16 violated.

Fix: the skip decision must conjoin (no title read of ANY address of the page, established by a
census that covers the alias too) AND (the alias's writes are landed, or fault-in serves the cpu-only
address from the alias's card resource). Add a must-fail: GPU writes alias, alias left, title reads
cpu-only address -> sees the card's bytes. C4 reads=0 on the cpu-only address alone is not sufficient.

---

## P2 findings (implementation care, each named so the builder does not trip)

- **P2-1 (C2 off-path).** `others_hold` returns `Option<bool>`; `unified_shared` (:6848/6850) uses
  `!= Some(false)`, so `None` (busy table) counts as shared (conservative copy-back). C2's kind return
  must map Busy -> the None-equivalent (shared) on the OFF path, or the guard's decisions change.
  Verify byte-identical guard decisions OFF (a busy table still forces copy-back).
- **P2-2 (C3 lock order).** Populating the side-table at shadow.rs:6795 inside `unified_pieces`
  (submit path, called from `gpu_writes` :6615) adds a Mutex acquisition under whatever lock submit
  holds. The PB18 timing regression (a switch read inside the views lock, fixed by 66ec9a5f1 moving it
  before the lock; board 08:2x) is the template. Verify blockcount's Mutex is a LEAF per
  `docs/anchors/LOCK_ORDER.md`; if not, populate outside the critical section or use a lock-free side
  channel. The design asserts "the table is behind blockcount's existing Mutex (FETCH_ROWS pattern)"
  without naming the lock order at the new populate site.
- **P2-3 (2B partial overlap).** B1 must copy only the INTERSECTION with the correct src offset in
  copy1's R2 and dst offset in copy2's R2; copy2's non-overlapping bytes still refresh from R1. Wrong
  offsets corrupt. Add a must-fail with a partial overlap (copy1 [0,100), copy2 [50,150)) asserting
  only [50,100) is card-to-card and [100,150) still comes from R1.
- **P2-4 (C1 reason coverage).** `card_whole_over_left` (memclass.rs:842) increments LINE[6]/[7]
  INSIDE `copy_now_one` (:8669) and at `resend` (:8767). C1's reason split must sum to LINE[7] without
  double-counting: if reasons are tagged at the outer sites (update_free :8211, take_landed_in
  :8416/8427, resend :8767, refresh caller) AND copy_now_one still increments LINE[7], reconcile. The
  coverage control (sum reasons == LINE[7]) catches it; name each bypass path in the positive control.
- **P2-5 (2A must-fail #2 wording).** "Assert R1 unchanged" is correct for the R3-diversion, but if
  redesigned to 6.6(c) (merge into R1) R1 DOES change (title-wins merge). The must-fail must match the
  chosen mechanism: for 6.6(c), assert the merge keeps out title bytes the card had not received
  (card_merge_relay's skip), not "R1 unchanged".

---

## What I tried and could NOT break

- **The RETAIN verdicts R5 (flight snapshot), R6 (fetch arena), R8 (texback staging).** These are
  temporal snapshots or transient DMA staging, not redundant spatial backings. No console rule requires
  eliminating them; SHARE would break shader-write detection (R5, LD-A17 flight-end capture) or the
  DMA path (R6/R8). The inventory's "sync already selective (declared ranges only)" is consistent with
  `writing` shadow.rs:6864-6879 (dedupe per submission) and texback's kinds. Could not break.
- **The R1/R2 SHARE direction (one canonical backing).** LD-A1 (one copy, in place) and MEM-A16 (every
  address same bytes) support it; the separate D3D12 card resource is I_Lim (host API), not
  console-required. The direction is right; only the mechanism/timing (P0-2, P1-1) is wrong. Could not
  break the direction.
- **The [#3838](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/3838) stale-skinning must-fail (2B.1).** Dropping the alias guard WITHOUT changing the refresh
  source does reproduce stale skinning: the second copy refreshes from R1 (copy_now_one :8655,
  `copy_mapped` from the title address), R1 is stale under unified_back, so the second card side loses
  the first's shader writes. memclass.rs:42-44 documents exactly this. The design's positive control
  (guard dropped, source unchanged, MUST fail) is correct. Could not break.
- **C1/C2 as pure counters.** OFF is one OnceLock read per hook, no clock/alloc/atomic/kernel/lock
  (blockcount.rs:9-12 pattern); ON is CPU overhead with self-cost printed and subtracted, output BYTES
  byte-identical. No title-visible change. The coverage control (C1) and the carded/host/busy positive
  controls (C2) are sound. Could not break (modulo P2-1/P2-4 implementation care).
- **The reset canary's reachability (INDIRECT_LARGEST).** memclass.rs:834-838 stores the largest
  indirect mesh group count from the host's indirect line, printed on the unified line (:887/900)
  REGARDLESS of keep_stores. It is not gated on the changed-dword branch, so it fires in the default
  config. The unit reproducer `a_counter_reset_reaches_the_card_only_without_keep_stores`
  (MAX-UNIFIEDBACK-1 sec 7: count 3 after 3 frames with keep_stores 1, 1 with 0) exists. Could not break
  its reachability (unlike LINE[4], P0-1).
- **The alias guard's conservative busy-table behaviour.** `others_hold` returns None on a busy table
  (`try_read().ok()?`, :10851/10859) and `!= Some(false)` treats None as shared, forcing copy-back.
  This is the safe direction (a missed overlap check lands rather than skips). Could not break it into
  a data-loss path; C2 must preserve it (P2-1).

---

## Contract map of this refute (rule -> claim -> kept/broken)

| Rule | What the design does | Verdict here |
|---|---|---|
| LD-A1 (one copy, in place) | whole-send / A1 overwrite shader writes on title-written pages with stale title bytes (the write hole) | Inherited I_Lim deviation, picture-gated; A1 makes it timing-dependent (P0-2). NOT "title-wins KEPT". |
| CP-A25 (no title write before submit lost) | A1's card-baseline diff detects the reset | KEPT (the reset reaches R2), but the prize volume is unmeasured (P0-1). |
| LD-A16 / CP-A14 (landing must not undo title writes) | 6.6(c)'s normal merge keeps out title bytes the card had not received | The cited basis KEEPS it; A1's R3+value-diff DROPS it (P0-2). |
| LD-A17 (fetch ordered by N's fence; no later flight under wrong fence) | A1/B1 fetch reads live R2 | Hazard named wrong (torn baseline / overwriting send, not title landing); fix = fence behind newest left-write flight + sent.near skip (P1-1). |
| MEM-A16 (every address same bytes) | B2 one holder; R7 cpu-only skip | B2 needs physical-page identity (P1-4); R7 skip needs alias landed or fault-in from alias (P1-7). |
| LD-A11 / MEM-A26 (WC CPU reads legal; fault-in or land-before-read) | unified_back=1 already VIOLATES (LD.md:99); A1 fetch into R3 does not widen it | A1 does not widen (R1 untouched) KEPT; R7 skip can widen if alias left (P1-7). |
| LD-A23 (texture swizzle layout) | B1 raw card-to-card | Valid only between compatible layouts; C2 must count format (P1-3). |
| MEM-A15 (view protection follows reservation) | B2 one holder | VIOLATES today (xmem.rs:2275); B2 parked behind the fix (P1-4). |
| LD-A3 (never land unobserved) | R7 cpu-only skip gated by C4 | Freedom only if NO address observed AND alias served; C4 alone insufficient (P1-6, P1-7). |
| CONDUCTOR vacuous-zero | LINE[4]=0.0 read as "no title changes" | BROKEN: no-observation (compare gated off in default config), P0-1. C3 late-landing clear and C4 excluded pages are the same class (P1-5, P1-6). |

## What was NOT checked

- The real card-baseline changed-dword volume in the default config (C1 must build it; P0-1).
- A1/B1 fetch correctness under concurrent in-flight shaders on the live card side (P1-1 must-fail,
  not run; no cargo/game here).
- Whether the alias second copies are carded AND layout-compatible AND same-physical-page (C2 + P1-3 /
  P1-4 build it).
- The cpu-only read census with the probe's excluded share reported (C4 + P1-6 build it).
- The prepare-thread vs relay-thread staging ownership for A1's fetch (P1-2, code reading only).
- No game, no cargo, no commit, no push. Texgen uncommitted edits ignored. Exa not used (own
  code/log/contract questions); kit not re-opened (checked paraphrases).