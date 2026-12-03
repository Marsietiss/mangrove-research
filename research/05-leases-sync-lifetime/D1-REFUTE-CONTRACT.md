# D1-REFUTE-CONTRACT: the card copy-back diff-log, independent refutation (contract + data-loss lens), 2026-12-02 00:1x

Read-only: no crate edit, no build, no cargo, no game, no card test, no post, no push. Not the author; the author's hope was not read, only the design text.

Sources used, per source:
- **CODE**: `build-back-split` at **5717ac1cf** (fresh worktree read; every line below is that commit). graphify-code (`docs/graph/src-current`) first for the shapes, then every line checked in the worktree; the snapshot is older and its numbers differ (e.g. `Shadow::land_card` is L7252 in the snapshot, L7446 in this worktree).
- **CONTRACT**: `docs/contracts/{LD,CP,GX,WT}.md` (rule ids as written there), with LD-A2/LD-A16/CP-A25/GX-A6/GX-A12/WT-A1 read in full.
- **KIT**: graphify-kit (kit 10.0.26100.9661), page `[kit-ref:3f277511]` :: [section redacted] ; paraphrased, no kit text copied.
- **NOTES**: graphify-notes for the topic (the S5 refutes, BACK-SPLIT-1, DARK-MAGIC-1, the board's zero-copy lines).
- **MEASURED**: the two count runs on disk, `rel045-dev2-check/back-split/bvh-runs/20261201-234708-…` (shop, exit 0) and `20261202-000944-…` (the heavy spot, see §1).
- **Exa: not used.** Every open question in this lens is settled on our machine (code read, count run), as DARK-MAGIC-1 §7 says; nothing here is a driver/web behaviour question.

**Verdict: DO NOT BUILD (as written).** Two independent reasons, in this order:
1. **The design's own pre-registered stop line is met at both spots.** B2 is (fetch + scan) ≥ 3.0 ms; MEASURED **shop 2.03-2.24 ms** and now **heavy 2.25-2.28 ms** (run 20261202-000944, §1). D1-DESIGN-1 §3.3/§9: "any bar missed = D1 stops … no re-tuning", and re-registering a bar is "MAX's call, not this design's". Nothing in this refute re-registers it.
2. If MAX re-registers a bar on the merge walk instead, this becomes **BUILD WITH CHANGES**: three P0 data-loss holes in the text (P0-1, P0-2, P0-3) each need a sentence, a named failing test and a stated site, and five P1s need answers, before code.

What is *not* broken: WT-A1 (state it plainly: the card writes only our log and reads our own C and H; every title byte is stored by the CPU through the fault-safe merge), LD-A1 as a value rule, the take path of CP-A25, and the design's four code corrections (hash-not-twin `Card::before`; H card-readable; merge-not-only-fetch; relay-dominant landing) — all four verified true in the code (§5).

---

## 1. The bar, on the record (not this lens, but it decides the verdict)

D1-DESIGN-1 §3.3 and §9 say HEAVY was pending. It landed while this refute was being written:

- `20261202-000944-mangrove-series-s-play/victory.log`, the heavy spec's spot (−2058.0, −5257.83, 5.99), started 22:09:45Z, reached the spot 22:11:02Z, log ends 22:12:43Z. Consistently: **"B2 MISSED (2.25-2.28 ms)"**, fetch 20.7-21.1 MB in 455-463 pieces, scan beside 0.00 ms; frame line 7.51-7.62 ms copying back; **merges 13.0-13.5 ms on threads**; log model 1.18-1.23 MB, 13.9-14.2 dwords a run.
- Shop, `20261201-234708` (exit 0): **B2 MISSED (2.03-2.24 ms)**; frame line 7.32-7.97 ms.
- Caveat, stated so MAX can weigh it: the heavy folder has **no `exit.txt`** and its log is cut ~100 s after the teleport (started 22:09:45Z, last line 22:12:43Z; the spec is warmup 20 + discard 6 + 3 × 60 s). It is a valid reading of the heavy spot but not a completed arm; one complete count run would seal it. The conclusion (fetch ≈ 2 ms, not ≥ 3) is the same at both spots, so the reading is robust; only the formality is owed.
- Consequence: the pre-registered rule says D1 stops. The *merge walk* (13.0-13.5 thread-ms at the heavy spot, 14.4-14.8 at the shop) is real and B2 deliberately excludes it; re-registering a bar around it is a MAX decision that this refuter does not take. If MAX takes it, the six P0/P1 below are what the design must answer first.

---

## 2. P0 findings (each would lose title-visible bytes if built as written)

### P0-1. One log slot per piece, but a plan can dispatch the same piece twice — and the second dispatch clears the first's runs

**What the design says** (§2.2, §2.3): the log pass runs "per plan, per copy, per `CardSpan`" (`card_pass` host.rs:3251, `record_card_passes` host.rs:3267), and "per piece … if the piece's hash flag is clear (`differs` odd bit 0), write `log_meta[piece] = 0` and stop"; one slot per piece per plan.

**What the code does** (CODE):
- `card_record` (host.rs:9035 call path → record_check, host.rs:9398) merges each copy's declared ranges into spans only where they *touch* (`if from <= last.1`), so two disjoint declared ranges of one copy can lie in the **same 64 KiB piece** and are dispatched as two `CardSpan`s — two groups, one piece index, one slot.
- The compare stores its hash after each pass on the relay (`mode = 2` at host.rs:9463 when `flown && !picked`, default: the relay is on by default, `shadow::relay()` L1477), and `flagged_pieces`' own doc (host.rs:4080) says exactly this: "Two ranges of a plan may hold parts of the same 64 KiB piece; the compare hashes the whole piece for each and stores the hash, so the second of them may find it stored already and not flag it."
- So: dispatch A flags the piece and writes its runs; dispatch B (same piece, same plan) sees the stored hash, finds it clean, and — per the design — **writes `log_meta[piece] = 0` and stops**. The apply then sees zero runs, and per the design's coverage rule ("mark every fetched piece landed") marks the piece landed. The bytes the card wrote in that piece are never applied and never re-fetched: **permanent loss** (LD-A2's duty broken: the title can be told with D1's bytes not in title memory; LD-A1's bytes of the card lost).

Note the existing machinery already treats this piece as needs-fetch: `flagged_pieces` unions the flags by piece (host.rs:4080), and `card_back` fetches it (host.rs:10309-10317). The design's per-piece slot + "clean ⇒ 0" discards that.

**Smallest fix:** (a) the log entry is written **only** by a dispatch that flags (never zeroed by a clean one), and run counts **accumulate** (`InterlockedAdd` on the count word), or the slot is keyed by `(span, piece)`; and (b) as a safety net, a piece whose `differs` bit is set but whose log entry is empty **falls back to today's whole-piece fetch in the same landing**, counted — this is exactly the missing entry in §2.6's fallback list.

**Must-fail test (new, CPU model):** `d1_a_piece_flagged_by_one_range_and_clean_by_another_keeps_its_runs` — two model dispatches over one piece, the second with the hash already stored; the apply must store dispatch A's runs; the test fails if the second dispatch clears the entry or if the piece is marked landed with zero runs while `differs` is set.

### P0-2. The apply writes H "so the next send carries it" — right for `card_merge`, wrong at the relay/land sites

**What the design says** (§2.4 step 2): "…and write the merged span into the CPU side (`self.data`) so the next send carries it"; §2.7 applies the same `apply_log` at `card_merge` (7249), `card_merge_relay` (7314) and `land_card` (7446).

**What the code does** (CODE):
- `card_merge` (the *synchronous* path only) writes H and then calls `card_changed(at, at+n)` (shadow.rs:7280-7295), which pushes the range into `dirty` and marks the copy touched — the next submission sends it up. Correct there.
- `card_merge_relay` and `land_card`/`land::piece` update H only where the card changed (`merge_piece`, shadow.rs:1579-1591: `*h = …`), and **do not** mark it dirty. `merge_piece`'s own doc says why (1570-1578): nothing is stored into the card's side, because "the card may be writing it for a later flight at this moment" and a store there, even of the value just read, "could undo that write". `card_merge_relay`'s header repeats it: "Nothing is sent up afterwards (the card holds these bytes or newer ones: sending them up could undo a later flight's write)."
- Consequence if built as written at the relay/land sites: the landed bytes of flight N go into `dirty`, the next submission's sync list copies them to the card, and they overwrite whatever flight N+1 (or our own send) put there after N's compare — the card's copy loses a newer write that later shaders read. That is a title-visible error, and the type that the existing code's comment was written to prevent.

**Smallest fix:** one sentence splitting the site behaviour: `apply_log` marks H dirty **only** at the synchronous `card_merge` site; at `card_merge_relay`/`land_card` it updates H exactly as `merge_piece` does (bytes only, no `card_changed`), or not at all. **Must-fail test:** `d1_a_later_flights_card_side_write_survives_the_next_send` — apply plan N's runs, then a model send of H; the later flight's bytes must still be in the model card side (fails if the apply pushed N's bytes into `dirty` at the relay site).

### P0-3. The gather dedupes a piece across flights; the design's per-plan logs make that dedupe a loss

**What the design says** (§2.4): "A piece can appear in several plans' logs. Applies must run in flight order … This is the design's main open correctness question" (and §7 Q2 hands it to the refuter).

**What the code does** (CODE):
- `relay_card_back` (host.rs:9717) iterates the flights' plans in line order and keeps **one** fetch per piece: `seen.insert((copy, lo, hi))` (host.rs:9821) — a piece declared by flights N and N+1 in one landing batch is fetched once, from the live card side, which already holds N+1's bytes. That is *why* it is correct today: the fetch is "the newest end", not N's end.
- `land::Had` (host.rs:9810-9816, `VICTORY_LAND_SKIP=1`, off by default) is a second cross-landing dedupe, and `land::ordered` (land.rs:472-500) merges touching pieces of one copy before jobs.
- With D1 the fetch is replaced by **per-plan logs**, each holding only that flight's changes. If the build keeps the `seen` dedupe (the obvious "reuse the gather" shape), only the first plan's runs are applied; the later flight's runs are never applied, and `copy_back_done` still closes both flights' ranges (relay_land, host.rs:10165-10169) — **permanent loss** of the later flight's bytes under a told fence (LD-A2).

**Smallest fix:** the log path is gathered and applied **per (plan, piece)**, in flight order, with no `seen`/`Had` dedupe across plans; coverage ("landed") is marked for a piece only after the **last** plan whose log covered it; `land::ordered`'s same-copy piece merge is applied to the runs, not to a single fetched blob. **Must-fail test:** `d1_two_flights_one_piece_both_logs_land_in_order` — a piece changed by N and again by N+1; both runs must be in title memory, the later one last; fails if only one plan's runs are applied.

---

## 3. P1 findings

### P1-1. The staging-read race: the guard cannot protect the *compare*, and the design names the wrong invariant

Question 1 of the brief. **CODE facts**:
- H (`Card::staging`, our own CUSTOM/WRITE_BACK/L0 buffer) is written by the CPU in `take_now` (shadow.rs:6832-6870): it copies the page into H first and calls `changed`/`card_changed_runs` *after* (`held[..].copy_from_slice`, then `self.changed(...)`, then `self.card_changed_runs(...)`).
- While a flight is in the air, a refresh leaves **declared (pending) ranges** alone: `Shadow::update` → `update_around` (shadow.rs:6414-6450) builds `busy` from `self.pending` and `held_in` and copies the gaps only. That — not the apply-time `dirty ∪ sent.near` guard — is what keeps the *declared* bytes the card wrote stable while the card compares.
- But the compare is **whole-piece** (the hash covers the piece widened to 16 bytes; `card_hash_size`, shadow.rs:7183, is `len` rounded to 16, not the declared range), and the refresh may write H at **non-declared** offsets inside a flagged piece during the flight. The apply-time guard cuts those runs only if `dirty`/`sent` already names them when the apply reads it; a *torn* read inside the copy→note window cannot be undone by a guard that runs later.
- The product's own precedent refuses this compare in flight: `upcheck::look` (host/upcheck.rs:513-525) *skips whole pieces that overlap a dirty range* ("What has not gone up yet differs rightly"). upcheck is a check at rest; D1 is the same C-vs-H compare run during the flight, which is new ground, not a reuse.

**Assessment:** I could not build a sequence that loses a *card-written* byte (a declared byte is stable; a non-declared differing byte is cut by the guard unless the refresh's copy and note straddle the apply's guard read — the same window the existing merge has, and not widened by D1). But the design's LD-A16/CP-A25 rows say the guard is the protection; that is the wrong mechanism, and a build that believes it may shrink `Shadow::update`'s pending skip (which is what actually keeps the compare honest).

**Smallest fix:** state the invariant in the LD-A16 row (a refresh never writes a pending range; the compare therefore reads the declared bytes the card was sent); and **clip the log pass to the piece ∩ the plan's declared span**, which is stable by construction, instead of comparing the whole piece and relying on the guard. Out-of-declared-range shader writes are not promised to land anyway (`cards()`'s header: "shaders write a copy only in ranges declared as written"), so clipping costs no promised byte. **Must-fail test:** `d1_a_refresh_of_a_non_declared_byte_between_compare_and_apply_is_cut` (model: H written at an offset of the flagged piece outside the declared range, between the compare and the apply; the apply must not store the card's older byte there).

### P1-2. The apply must go through `land::piece`, not raw `put_changed`

§2.4 says "read title there (`read_into`), splice the logged bytes …, `put_changed(…)`"; §2.7 says "reused by `apply_log` for its parts (no new store rule)" — and points at `piece_at`. These disagree, and only the second is safe:
- **beside** (WT-A9/A22): `land::piece` → `piece_at` (land.rs:691-708) decides whether to write through our own view of the title's pages (`crate::inplace::beside`) and feeds `Notes` so `watch::landed_beside` tells the journal; a raw store at the title address on guarded view memory can fault or fight the guard.
- **missing memory** (CP-A15): `land::piece` handles `safecopy::merge`'s `there`: "Where title memory cannot be read or written, the rest of `held` takes `now` if `take` says so" — `card_merge_relay` does the same with `mapped`. The design says nothing about what `apply_log` does when the title read fails; it must keep H (the card's bytes nowhere else on the relay) exactly as `land_card`/`card_merge_relay` do.
- **lazy** (LD-A11): §2.4 step 4 says the run parts take the lazy split; that split lives inside `land_card` (shadow.rs:7499-7512) around `land::piece`, not in `put_changed`.

**Fix:** say `apply_log` calls `land::piece(start+part, …, take=true, &mut notes, copy)` for each part and lets the existing store rule do its work.

### P1-3. `log_meta` in `differs`'s buffer would clobber the folded hash and the flags the plan reads

§2.3 says the meta word lives "in `CardWork.differs`'s mapped PC buffer, which the CPU already reads after the fence (host.rs:2992-2996)"; §2.2 says it is a new u2 binding; §2.7 says "+ `log_meta` (mapped)". One of these must win, and §2.3's is unsafe: the same dword carries `(folded hash << 1) | flag` (CARD_COMPARE's `differs.Store(item.y, (folded << 1u) | …)`, host.rs:3130-3140; `torn::flagged`/`folded`, host/torn.rs:181-187), and `plan.picked_found`/`lazy_found` (host.rs:3370-3386) and `card_back`'s flagged test (10309) read it. Run counts in those bits break the torn repair (`host/torn.rs`) and the picked/lazy bookkeeping. `work.taken` (host.rs:2997-2999) is a dword count for per-plan slices; a second word per piece needs its own accounting.

**Fix:** a separate mapped buffer for `log_meta` (as §2.2 says), its own per-plan taken slice, and never written by a dispatch that did not flag (P0-1).

### P1-4. Two fallback entries are wrong against the code

- **`land_never` / `attr_skipped`:** §2.6 says a piece "cut by `land_never`/`attr_skipped`" falls back to "today's whole-piece fetch". Today those pieces are **skipped**, not fetched (`if land_never(..) || attr_skipped(..) { continue; }`, host.rs:10312-10314 in `card_back`; the same in `relay_card_back`). Building the sentence literally would fetch and land pieces the class policy deliberately leaves (attr_skip: "Only the fetch is left out: the write guard and the watch of the copy stay"), i.e. a behaviour change and a policy regression. Correct text: those pieces are left exactly as today — not fetched, not landed, and the range is still done with.
- **log-fetch refusal:** §2.6 reuses "the existing 'nothing is merged, the pieces stay' path" (host.rs:9935, 10340). That is not the same under D1: the log is per plan and its slot is recycled at `card_done`, while the piece data stays in the card's copy and the hash was **already stored at the compare** (mode 2), so the piece will not be flagged again. "The pieces stay" must mean **today's piece fetch in the same landing** (the bytes are still in C), or the plan's log slot must be kept and retried; otherwise a fetch refusal becomes a silent permanent loss. Count it and say so.

### P1-5. LD-A2's ordering sentence is false in the code as it stands; the log needs a new UAV barrier

§1 LD-A2 and §2.5 say "The log's UAV stores are ordered by the list's UAV barrier" and "[copy queue] wait f … CopyBufferRegion". In this tree the check list starts with one global UAV barrier ("What the submission's shaders wrote, first", host.rs:9405-9416) and **ends with none**; today nothing on the GPU reads the compare's output, so none is needed. D1 copies the log on the GPU (`CopyBufferRegion`), which needs a UAV barrier between the log's writes and the copy (same queue), and — with `VICTORY_RELAY_COPY=1` (off by default, host.rs:3954/3972) — the fetch runs on a **separate copy queue with no GPU wait on f**; it is ordered only by the relay thread having observed the fence (GX-A12) and the line's processing order (GX-A6, SILENT). The design's §2.5 diagram does not exist in either case; the main-path claim is right only because `RELAY_COPY` defaults to 0.

**Fix:** add the end-of-check-list UAV barrier; reword LD-A2/§2.5 to "same queue by default; on the copy queue, ordered by the CPU's observation of f (GX-A12), with the in-line order of GX-A6 assumed"; count copy-queue fetches.

### P1-6. GX-A6's "counted" line counts the wrong thing

§1 GX-A6: "counted: one line when the fetch list is on a different queue than the compare list." With the default `RELAY_COPY=0` that line never fires; when it fires it only names a configuration. The assumption D1 actually leans on is the **in-line landing order across plans** (which P0-3 makes load-bearing). §6.4's proposed count (per piece: the plan's flight ordinal against the last applied) is the right one; make it a must-read, not an optional.

---

## 4. P2 (text/derivation, no loss by themselves)

1. **"Byte for byte" overclaims.** `put_changed` stores whole dwords where the value changed (safecopy.rs:289-330); the dword's other bytes are the title's own values read just before, not "never written" (LD-A13/A14 rows and §2.2). It is value-exact, not store-exact; LD-A14's row should say so (the existing LD-A15 window is unchanged).
2. **B3's derivation is unproven.** The count's 12.2-14.2 dwords/run is a *sequential* CPU walk (`count_slices`, shadow.rs:7270); the GPU pass walks 64 interleaved stripes per piece, so its runs break at thread/stripe boundaries and the run count is inflated — the design's "within ~2 %" is a guess, not derived. Print the log's own run count at stage 1 (it does) and drop the 2 % claim.
3. **Geometry:** the log pass must use the hashed `[lo, hi)` (lo/hi as in CARD_COMPARE, clipped to `card_hash_size`), not the 64 KiB buffer end, or it would compare bytes the hash never covered and the buffer may not maintain.
4. **"The torn-piece hazard disappears"** is true for log-covered pieces only; fallback pieces still fetch the live side and keep today's torn hazard (`torn::on()` default off; `VICTORY_FETCH_CHECK`).
5. **Diagnostics that expect fetched pieces** must be handled: `attr_verify` (`VICTORY_ATTR_SKIP=3`, host.rs:4071-4078), `upcheck::fetched`/`declared`, `flight::Sources`/`Check` (host/torn.rs) — say they are off/adapted on the log path, or their counts silently read wrong.
6. **Mode 1 (sync) duplicate entries:** two ranges, same piece, no hash stored at the compare → both dispatches log the same runs; if the slot cursor accumulates in global memory the entries double (idempotent but larger). Say which.
7. **Slot reuse across plans:** the design borrows `work.taken`'s gating for `log_meta` but not for the log's *bytes*; state that a plan's log slice is held until the plan is done (`card_done`) and what happens when `card_results_low`-style pressure forces a new plan while an old log is unfetched (fallback, counted).

---

## 5. What I tried and could NOT break (positive controls)

- **WT-A1:** the GPU never writes title memory and no title thread waits on a GPU activity we add; the compare reads only our C and H; the apply is CPU stores through the fault-safe merge. Nothing in D1 touches guards, protection or waits on a title thread. **Untouched**, confirmed by the code paths (`land::piece`/`safecopy`, `Card::staging` is our buffer). This is the design's strongest row and it holds.
- **LD-A1 as a value rule:** runs carry only bytes where C ≠ H at the compare; `put_changed` stores only changed dwords; a byte the card did not change is never given the card's value (only its own). Could not break it, given P1-1's declared-clipping.
- **CP-A25's take path:** untouched — same take, same H, same send; the compare reads the H that was sent. Could not break it where the declared bytes are stable (P1-1).
- **LD-A2 / GX-A12 for the default path:** the CPU reads the log only after `SetEventOnCompletion` + `WaitForSingleObject`, as `card_back`/`relay_card_back` already do; the telling (`fence::set`) stays after the landing (relay_land, host.rs:10104-10196). Could not break the *order*; the missing barrier (P1-5) is the gap, not the order.
- **LD-A13:** a byte-run log is not weaker than the dword rule; a partial-dword run widened at the store to a whole dword with the title's own bytes is the existing rule. Could not break it.
- **The four code corrections** (§0 of the design) are all true at 5717ac1cf: `Card::before` is 16 hash bytes per piece filled from the **card's side** before the lists (`card_make_before` shadow.rs:7093-7121; CARD_COMPARE hashes `now`, compares `hashes`); `Card::staging` is CUSTOM/WRITE_BACK/L0 UAV (host.rs:17245-17268) and upcheck binds it as SRV (host/upcheck.rs:544-548); the shop merge is 13-15 thread-ms against a 2 ms fetch; the relay lands 18.7 flights in 12.1 landings and waits 2.0 ms for fetches (run 234708, relay line).
- **The design's own claim that torn.rs has nothing to repair for log pieces:** verified. The log is a per-plan snapshot of the compare; no live-side read is involved (fallback pieces excepted, P2-4).

---

## 6. Direct answers to §7's questions (this lens)

- **Q1 (staging-read race):** the guard is necessary at the apply, but what keeps the *compare* honest is the per-flight rule (`Shadow::update`/`update_around` leaves pending ranges alone), which the design does not name; whole-piece comparison adds non-declared bytes whose protection is only the apply-time guard (and a copy→note window). Clip the log to the declared span and say the invariant. No sequence found that loses a card-written byte *if* the pending rule stays and the guard is read under the same locks `land_card` uses.
- **Q2 (data loss / ordering):** yes — P0-1 (erasure by a second dispatch of one piece) and P0-3 (the existing `seen` dedupe across flights + per-plan logs) are losses, not just ordering questions; P0-2's H-dirtying is a loss on the relay site.
- **Q4 (tests):** test 7's positive control is the wrong one: it *requires* a zero-run flagged piece to be marked landed, which is exactly the erasure case; add "flagged in `differs`, empty in the log" as a fallback must-fail. Tests 1-10 do not cover the second dispatch, the relay-site H write, or the cross-plan dedupe.

**Not checked:** no build, no run, no card test; the card pass's real ms; H's PCIe read rate; the apply's real cost; whether the heavy count run was complete (it is cut, §1); the driver's behaviour for a same-queue copy after a UAV write *without* the barrier (the design adds one; the spec reading is D3D12's, not measured here); Exa (not needed, §header).