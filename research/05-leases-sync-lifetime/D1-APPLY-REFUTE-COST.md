# D1-APPLY-REFUTE-COST: D1 v2 stage 2 (the apply) read for cost, evidence and test falsifiability

Read-only: no crate edit, no build, no cargo, no game, no card test, no post, no push. Not the author; the other
refuter's output was not read. Labels: **MEASURED** (a log line quoted) / **CODE** (read in `build-d1-log` at
`aaaf0efff`) / **DERIVED** (arithmetic on MEASURED) / **GUESS**.

Sources read whole: `D1-APPLY-DESIGN.md`, `D1-DESIGN-2.md`, `D1-LOG-1.md`, `D1-V2-REFUTE-COST.md`, `DARK-MAGIC-1.md`,
`BACK-SPLIT-1.md`, `D1-VERDICT.md`; the run logs `rel045-dev2-check/d1-log/bvh-runs/20261202-005948-.../victory.log`
(the six `d1 log` lines + frame lines), `rel045-dev2-check/back-split/bvh-runs/20261201-234708-.../victory.log` (the
shop back-split run), `rel045-dev2-check/beside2/bvh-runs/20261201-232227-.../victory.log` (the uninstrumented shop),
and — found on disk and decisive — `rel045-dev2-check/d1-s0/bvh-runs/20261202-021107-.../victory.log` (a **stage-0
shop run** of store-first / flag-first / probe arms, 2026-12-02 02:11, not cited in the design). Code at `aaaf0efff`:
`host.rs` `read_log` 3058-3122, `card_record` 9557-10173 (log slots 9708-9724, preludes 9744-9759, log dispatch
9926-10020), `card_done` 10190-10222, `relay_card_back` 10290-10668 (fetch 10496-10572, land 10601-10638), `card_back`
10859-11006, `relay_copy` 4282-4285; `shadow.rs` `SentRuns` 1012-1071, `put_changed` 3639-3683, `card_merge`
7249-7294, `card_merge_relay` 7314-7370, `land_card` 7446-7526; `land.rs` `each`/`ordered`/`jobs` 403-519, `Notes`
588-681, `piece`/`piece_at` 691-822; `host/flight.rs` `Arena` 75-157, `Sources` 178-201; `watch.rs` `landing` 3353;
`d1log.rs` whole (SLOT 53, capacity 42-48).

graphify-code: no index for this worktree (`docs/graph/src-current` predates `d1log.rs`); the worktree was read
directly, which the graph defers to. graphify-notes: queried by text; nothing newer than `D1-VERDICT` on disk. Exa not
used: every open question is a number on this machine, as DARK-MAGIC-1 section 7 rules.

---

## Verdict

**BUILD WITH CHANGES** — stage 1b (the count) may be built once P0-1 and P0-2 are answered with failing tests; stage 2
(the apply) only after the apply's own ms is measured and G2's frame A/B is shown reachable. The direction survives and
one claim is now *measured* in the design's favour (the shop card pass is far below the heavy stall's 2.665-4.689).
But the design carries a bar its own measurement contradicts (P0-1), repeats an inverted split rule (P0-2), and prices
the apply and the frame prize with GUESSes at the top of their honest bands (P1-1/P1-2).

The honest bands I would book (shop, 256 lists, `WC_NO_BACK=2`, `UNIFIED_BACK=0`):

| | design | this refute |
|---|---|---|
| card pass (flag-first, stage-0) | 1.1-2.3, expected ~1.6 | **MEASURED 0.8-2.1, median 0.98, p75 1.11, max 2.08**; stage 1b (union+slots) **0.9-1.8, expected ~1.2** |
| overflow of flagged pieces | ≤ 0.1 % (G1b/B3) | **MEASURED 3.7-7.8 % at 4 KiB (shop), 4.7-10 % (heavy)** — bar missed ~40-80× |
| log fetch | 0.2-0.4 ms | 0.11-0.13 + round trip = **0.2-0.4**, DERIVED (unmeasured at the shop) |
| apply | 0.5-1.5 (GUESS) | **0.6-2.5, GUESS** — guard open is span-wide (P1-1) |
| landing wall net | −1.2 to −3.0 | −1.2 to −3.0 **by the design's rows; base 5.0-5.5 is low (measured 5.8-7.3)** |
| frame ms net | 0 to +2.5, bar ≥2.0 | **0 to +2.0, likely <2.0** (the relay idles 14-18 ms; P1-2) |

---

## P0

### P0-1 — the 4 KiB slot is contradicted by the design's own measurement; G1b's "no-slot + overflow ≤ 0.1 %" is already missed ~40-80×.

The design (§2.1, §7; D1-DESIGN-2 §T2) keeps `SLOT = 4096` because "the measured 2.6-3.1 kB a piece fits it". That is
the **average**: 1.15-1.26 MB over 371-449 flagged pieces. The **tail** does not fit. MEASURED overflow of flagged
pieces (the shader's `meta |= 1` when `old + bytes > slot`, `host.rs` 3417-3420; counted in `read_log` 3089-3092):

- run 005948: frame 1 **33.7 of 722 = 4.7 %**, frame 5 **45 of 449 = 10.0 %**, frames 2-6 42-45 each (9-12 %);
- stage-0 shop 20261202-021107: **16.5 of 412 = 4.0 %**, **34.3 of 458 = 7.5 %**, **43.2 of 458 = 9.4 %**.

The mechanism is CODE: the shader breaks every run at its 256-byte thread stripe (`host.rs` 3465-3468, `start =
lo + thread * per`), so one CPU run becomes two card runs at a stripe boundary; the card's run count (~25 k at the shop,
MEASURED `dwords 248-260k in runs 24.3-27.1k`) is inflated ~2× versus the CPU reference. The design keeps this geometry
(§2.4: "256 threads a piece, contiguous 256-byte stripes"), so the overflow persists; the per-flagged arena fixes
*no-slot*, not *overflow*. Every overflow piece falls back to today's whole-piece fetch (§3.6), i.e. ~18-35 pieces ×
~46 kB ≈ 1-2 MB of fallback per frame on top of the 1.2 MB log — not the "fallback only where the log cannot be
trusted" of §7.

**Smallest fix:** coil the stripe runs in the shader (a run ending at a stripe boundary joins the next stripe's first
run — a few lines, and it also shrinks the log and the apply's run count), or set `SLOT` 8-16 KiB, and set the G1b
overflow bar from the measured distribution (e.g. ≤10 %, or ≤2 % after coiling), printing `overflow %` and the
fallback MB. **Must-fail:** test 6 (`d1_entry_overflow_falls_back_counted`) must be fed the measured case (a piece
with >4 KiB of stripe-broken runs) and must show the fallback fetch and the fallback MB; a build that claims "4 KiB
fits" must fail on the 005948 frame-5 input. **Also** G1b must print `overflow %`, which it does not name today.

### P0-2 — G0a's split rule is inverted, and the measured split proves it.

Design §6 G0a: "`StoreFirst − FlagFirst` = the byte work; `StoreFirst − Probe` = the rest." The measured shop split
(20261202-021107, same spot/256 lists as G1b; per-arm ms from the `d1 log` line, n=42/44/72 frames with ≥5 plans,
MEASURED):

| arm | median | p75 | max |
|---|---|---|---|
| store-first (today's form) | 1.262 | 1.750 | 5.182 |
| flag-first (flag read first, byte walk kept) | 0.982 | 1.112 | 2.083 |
| probe (byte loop cut after the flag check) | 0.125 | 0.194 | 0.321 |

DERIVED: `FlagFirst − Probe` = the **byte work** ≈ **0.86 ms**; `StoreFirst − FlagFirst` = the two stores a clean group
does today ≈ **0.28 ms**; `Probe` = dispatch + barrier + launch ≈ 0.13 ms. The design's G0a labels are exactly swapped
(and `StoreFirst − FlagFirst` is *not* the byte work at all — both arms walk the bytes). This is the prior refute's
P1-1 inverted rule, recurring: with the measured data, G0a as written would report the byte work as 0.28 ms and the
"rest" as 1.14 ms (which *is* the byte work). The consequence it would misstate: the stores/barrier are cheap (0.28),
the byte walk is the term (0.86-1.1 ms), and no flag-first reorder removes it — only coiling/finer flags/T1 do. The
design's §2.4 "~6 k groups = ~0.003 ms of launch by the WAVE1 row" is the launch row (`MAX-WAVE1-CHECK.md`:78-86,
0.55 ns/group) and prices only launch; it does not price the 0.86-1.1 ms byte walk the arm keeps.

**Smallest fix:** correct G0a to `FlagFirst − Probe = byte work; StoreFirst − FlagFirst = stores/barrier; Probe =
launch+dispatch+barrier`; quote the measured medians. **Must-fail:** the split line must print all three arms and a
build that reports `StoreFirst − FlagFirst` as the byte work (≈0.28) must fail against the measured 0.86.

---

## P1

### P1-1 — the apply's 0.5-1.5 ms is a GUESS, and the guard open is span-proportional, so sparse parts save less than the design implies.

CODE: `land::piece` → `piece_at` reads `now` only over `parts` (`for_pages` 826-835; `safecopy::differ`/`merge` over
part bytes) — that part of the claim holds (see "could not break"). But `piece_at` computes the **first-to-last
differing page** over the parts and calls `crate::watch::landing(from, to - from)` (land.rs 738-758); `watch::landing`
notes **every** `KERNEL_PAGE` in `[at, at+len)` (watch.rs 3353-3368). For the measured shape — ~46 runs spread over a
~46 kB declared piece — the first-to-last differing page is essentially the whole declared span, so the guard/page-note
cost is **≈ today's merge**, not proportional to the ~2.6 kB of run bytes. Only the C/H differ read and the store bytes
shrink (~46 kB → 2.6 kB). Today's merge is MEASURED 10.8-15.9 thread-ms for ~396 pieces (234708 split; includes the
5.0-5.6 ms `VICTORY_BACK_LOG` count pass), i.e. ~18 µs/piece after the count is removed — a fixed per-call cost the
design does not decompose. 450 calls × (fixed + sparse bytes) could be 0.6-1.5 ms or 2-4 ms; nothing measures it.

**Smallest fix:** in the stage-1b count build, clock `land::piece` per call (a `VICTORY_BACK_LOG`-style piece clock)
and print the apply's ms on the real pieces before stage 2; widen the stop line to "apply > 2.5 after one round". The
**per-run alternative really is worse** (20-25 k calls × the fixed cost) and is correctly rejected. **Must-fail:** a
count-build test that reads the apply's own clock on a spread-run piece and fails if >1.5; a build that reads only the
run bytes but opens span-wide guards must show both numbers.

### P1-2 — G2's ≥2.0 ms frame bar sits at the top of the honest band; the measured relay wait shows the landing is not the frame's critical path.

MEASURED (beside2 232227, the same shop): the relay thread "waited **14-18 ms** for the card with nothing to land ...
and was **9.4-14.4 ms landing** in all"; 234708: "18.7 flights ... waited 16.2 ms ... was 9.4 ms landing". The shop
frame is 32-42 ms with 22-31 ms preparing on the submitting thread; copy-back is on a separate thread that idles
14-18 ms waiting for the card. D1 cuts the landing/fetch, but the wait is for the card, not the landing, so the saving
need not transfer. The design's own honest row is "frame prize 0 to +2.5"; a ≥2.0 bar is therefore a coin flip. The
zero-frame-gain trap the prior refute named is correctly closed — G2 is the frame line, and a +0 net does not pass —
so this is not a defect, only an expectation: book 0 to +2.0, likely <2.0. **Fix:** state the expected frame gain as
"<2.0, G2 may reject"; keep G2 as the gate. **Must-fail:** none needed beyond G2; but the ABAB must print frame ms and
draws per arm (the design says so) — the stage-0 shop run's `VICTORY_AB` produced **no** A/B phase summary in its log
(no `exit.txt`, no "A/B phase" line), so the frame-time control has not yet been read out once.

### P1-3 — most of the 16 must-fail tests are model-only; the real pipeline failures they name cannot be produced by the test; the off-arm must-fail is counters-only.

Model-only (can be green while the claim is false, because the real race/refusal/order is simulated): **1** (the
batched clean-sibling race — "a second arm forces A's group ahead of B's" is a model, not the GPU race), **2** (the
guard — model of `sent_as`; no proof the real `sent_as` is the supplied number), **3** (empty-dirty reset — model;
the real control is a counter, below), **4** (two plans/one piece — model; the real `seen` order is not reproduced),
**5** (changed-back — model with a positive control, fair), **7** (refused log fetch → piece fetch — "a model fetch
that refuses"; the real `fetchmem` refusal at 10504-10518 is not exercised), **9** (nothing before the value — model),
**11** (never applied and fetched — model), **14** (newest-cover clip — model, good controls), **15** (land_never/attr
— model), **16** (ordinal inversion — model with a planted control, good). Tests **6, 8, 10, 12** are real/unit with
controls. Test **13** is a *run* under `VICTORY_D3D12_DEBUG=1`, not a cargo test, and it targets the T1 argument
buffer, which is not in the chosen flag-first form (§2.5 is optional) — retarget it to the log's `COPY_SOURCE`
transition, or label it a run.

Test 3 in the **real** record path: the scenario is real (`check_prelude` exists whenever any range is compared,
`card_record` 9752-9759; `sync_prelude` is `None` when `dirty` is empty, 9744-9751), but the test asserts a model.
The design's live control — "the count line must print the empty-dirty plans and their groups" — is the only one that
can fail in the real path; it must be added to the line and asserted. **Missing:** the frame-time off/on must-fail the
prior refute demanded. G0b (off vs `count`, ABAB) and G2 (apply vs off) are the price measurements; test 10 is a
counter model and does **not** show a frame difference. Add: a build with the `on()` guard removed must show a d1 line
and a frame difference versus off, on one run.

### P1-4 — the cost inputs are from the heavy stall, not the shop, in both directions.

All of the design's cost arithmetic uses run 005948's `~6 k compared, ~20.6 k runs, 12.2-13.4 dwords/run, entries
188 kB, slots 146 kB`. At the shop (20261202-021107, MEASURED) compared is **2,426-2,841** (not 6 k), runs are
**24.3-27.1 k** (not 20.6 k, i.e. *more*), dwords/run **9.5-10.2** (not 12.2-13.4), entries **~83 kB**, slots **~62 kB**.
So the design overstates the CPU prep (safe) but understates the card's run count/log-header overhead and the apply's
run-loop by ~25 %. The `~450` flagged pieces and `~1.0 MB` stored are correct at the shop. Fix the table to the shop
numbers or label them heavy.

---

## P2

- **P2-1 — the guard is *more* lock takes than `land_card`, not "as" it.** `land_card` takes `dirty` + `sent` once per
  copy-batch (`shadow.rs` 7454-7460, once per landing run of a copy); §3.5's "built once per plan per copy" takes them
  once per *plan* × copy touched (~15-18 plans × the copies each declares vs one per copy). Small (µs) but a
  regression the design calls an optimisation.
- **P2-2 — the log fetch on the draw queue is *not* a new serialisation.** Today's piece fetch is already on the draw
  queue by default (`relay_copy()` = `VICTORY_RELAY_COPY == "1"`, off; `host.rs` 4282-4285), so the design's draw-queue
  log fetch is the same queue as today, just 1.2 MB instead of 17-20 MB — better, not worse. But §3.6's "the fallback
  piece fetch keeps today's copy-queue path untouched" is wrong: the default fallback is the draw queue.
- **P2-3 — §3.4 says "one `apply_log` per (plan, piece)"; §3.3 says "a single `land::piece` call" per (copy, piece).**
  Reconcile: the ~450-call count holds only for one call per piece. If a piece is supplied by two plans and the call is
  per (plan, piece), the count rises by the multi-plan pieces (measurable in the count).
- **P2-4 — entries in mapped write-back: the GPU-side write is not priced.** The CPU read of ~29 kB at the measured
  0.37 GB/s (`DARK-MAGIC-1` §1) is **0.078 ms**, not the design's "<0.05"; and the shader's write of 83-188 kB into
  PC memory over PCIe (0.04-0.09 ms) is not in the split at all.
- **P2-5 — the landing-wall base is low.** Design says "today 5.0-5.5, beside2 232227"; beside2's frame line at
  5.5-6.1k draws reads **5.8-7.3 ms copying back** and its relay line **9.4-14.4 ms landing**. The bar is the frame,
  but the net row's base is optimistic by ~0.8-1.8 ms.

---

## What I could not break

- **The card pass, priced.** The stage-0 shop run (20261202-021107) measures flag-first **0.8-2.1 ms** (median 0.98,
  p75 1.11) at the shop — far below the heavy stall's 2.665-4.689, so the design's decision to base on the shop is
  right and G1b (≤2.0) is reachable for the stage-0 form. The card pass hides: the shop frame line reads 0.4-0.9 ms
  "on the GPU", so ~1 ms of compute is slack. The design's 1.1-2.3 / ~1.6 is high but inside the measured band.
- **The scratch claim.** `piece_at` reads `now` only over `parts` (`for_pages` 826-835; `safecopy::differ`/`merge` over
  part bytes), so a piece-length scratch with untouched bytes unwritten is never read. Confirmed against the code.
- **The per-flagged arena sizing.** `plans_out` is known at record (`work.out`, incremented `card_record` 10171,
  decremented `card_done` 10208; `card_record` holds `CARD_WORK`); 32 MB / (plans_out+2) ≈ 1.5-1.8 MiB/plan against
  ~75-114 kB used/plan, so no-slot → ~0. The free-list shape of `flight::Arena` (reserve/release/used, flight.rs
  75-157) fits, though the design's per-plan byte slice + GPU cursor is not literally `flight::Arena`.
- **The union as a correctness fix.** The piece-group keying matches `flagged_pieces` and the fetch's "a piece flagged
  under one range is fetched under all" (`host.rs` 10375-10399); the 4.7-11 % empty-flagged measured population is the
  right target for the clean-sibling counter.
- **The zero-frame-gain trap.** G2 is the frame line at matched draws, ABAB ×4, first arm off, CI excludes 0 — the bar
  the prior refute demanded; a +0 net cannot pass. This part is correct.
- **The H rule.** `card_merge` calls `card_changed` over the applied stretch (7292, mode 1); `card_merge_relay` and
  `land_card` do not (7314-7370, 7446-7526, mode 2). "Dirty iff the hash was not stored" matches the sites.
- **The P0-3 prelude placement.** `check_prelude` exists whenever any range is compared (9752-9759); `sync_prelude`
  is `None` on empty `dirty` (9744-9751). Resetting at the check list's head is code-correct.
- **The per-run rejection.** 20-25 k `land::piece` calls × the fixed per-call cost would be far worse than ~450; the
  rejection is right, provided P1-1's per-call cost is measured.

## Not checked

No build, no run, no card test, no WARP. The apply's ms, the fallback volume, the frame A/B, the arena's worst case
(all-flagged), the union form's card pass, the exact copies-per-plan and plans-out counts at the shop, the real card
race for test 1 and the `fetchmem` refusal for test 7, and the state-transition chain under the debug layer (test 13)
are all unmeasured. The stage-0 shop run that supplies the card-pass numbers has 80-95 % no-slot (16 MiB, per-compared
slots) and no `exit.txt`/A/B summary, so its flag-first ms is a lower bound for the stage-1b form and its frame-time
control is unread.