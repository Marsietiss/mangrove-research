# D1-DESIGN-1: the card-side copy-back DIFF-LOG (design on paper, 2026-12-02 00:0x, MAX-agent)

Design only: no crate edit, no build, no cargo, no game, no card test, no post, no push. Every claim is labelled **KIT** (GDKX 10.0.26100.9661, page + section, our words) / **CODE** (read in `build-back-split` at `5717ac1cf`, line numbers from that worktree) / **MEASURED** (our runs) / **DERIVED** (arithmetic on those) / **GUESS**; **SILENT** counts are named, not hidden.
Sources used: `W/DARK-MAGIC-1.md` (D1 + bars B1-B4), `W/BACK-SPLIT-1.md` (the count build), `W/ZEROCOPY-S5-VERDICT.md`, the shop count run `20261201-234708` (`victory.log` read in full for its split/count/relay/card-clock lines), `docs/contracts/{LD,CP,GX,WT,MEM}.md`, graphify-code (`docs/graph/src-current`), graphify-kit (`[kit-dir:29a184b6]`, page `[kit-ref:3f277511]` :: [section redacted] 

**Status: not yet refuted.** CONDUCTOR step 3 (two independent refutes, contract/data-loss and cost/tests) has not run. Nothing here may be built before it has, and every P0/P1 answered in this text with a failing test.

---

## 0. What this design changes about the brief (read this first)

Four facts from the code change the shape of D1 as DARK-MAGIC-1 §3 wrote it. All CODE, `build-back-split`:

1. **There is no byte twin, and none is needed — but not for the reason the brief gave.** The pre-submission bytes of a card copy (`Card::before`, shadow.rs:685-689) are **16 hash bytes per 64 KiB piece**, not a copy of the bytes (`card_hash_bytes`, `card_make_before` shadow.rs:7093; the compare reads `hashes` as a UAV, not a byte twin). So today's card compare is a **hash compare**, and a hash mismatch flags the *whole piece* for fetching. That is why the fetch is 21.0-21.7 MB in 452-473 pieces to land 1.0 MB of change.
2. **H is card-readable today** (this was listed as "unproven"). A card copy's CPU side (`Card::staging`) is created in a `D3D12_HEAP_TYPE_CUSTOM` heap, `WRITE_BACK`, `MEMORY_POOL_L0`, UAV-capable (`create_shared_buffer` host.rs:17245-17268), and `host/upcheck.rs:544-548` already binds it as a compute SRV beside the card side and compares dwords on the card. **CODE**, and exercised only under `VICTORY_UP_CHECK` at rest (so the *rate* is unmeasured, §6).
3. **The crop that matters is the merge, not only the fetch.** The shop split (MEASURED, run 20261201-234708): card copies **7.49-7.78 ms** wall, of which **fetch 2.03-2.24 ms of 21.0-21.7 MB in 452-473 pieces**; **merges 14.4-14.8 ms on threads**; the count walked **8-9 MB to land ~1.0 MB differing**. The pre-registered B2 measures only fetch+scan, so it reads 2.03-2.24 ms at the shop — **MISSED**. The bar is not moved here (§4).
4. **The landing that costs is the relay's.** MEASURED, same run: "18.7 flights landed in 12.1 landings by the thread that copies back, beside the submitting thread; that thread … waited 2.0 ms for fetches of card copies' pieces, and was 9.7 ms landing in all (the frame line's 'copying back' is its time)". So the fetch and the merge D1 must remove sit mostly on `relay_card_back` → `card_merge_relay`, not on the synchronous `card_back` → `card_merge`. A D1 that converts only the synchronous path converts a minor share.

Consequence: D1 is **a change of the compare's output and of the merge's input**, in the three merge sites the tree already has, with the hash compare kept as the piece selector. It adds no VRAM twin; it adds one log buffer (≤ 8 MB) and one new apply function.

---

## 1. Contract map (first, as CONDUCTOR requires)

Console question first: *what does the console guarantee about a GPU store reaching the CPU?* KIT: one copy of graphics memory in one address space, a GPU store changes the title's bytes in place, and there is no copy-back step (LD-A1, from the memory overview + first-family paper); a release event that carries cache operations performs them **before** it stores its fence or label value, so a title that sees the value sees the data (LD-A2, Series sync page :: Cache coherency). Everything D1 does is the layer standing in for that guarantee on a PC, where our copy is a layer artefact (CP-A14). The log is **our** memory; the only title-visible rule is which bytes of title memory get stored, and by whom.

| Rule | What D1 does | Kept / SILENT / unproven | Test that must fail if the rule is broken |
|---|---|---|---|
| **LD-A1** (KIT) one copy, in place; bytes the GPU never stored keep the CPU's | The log holds **only bytes where C ≠ H** at the fence. The apply writes those bytes; a dword that must be stored whole takes the title's bytes for every position the run does not name (`put_changed`, safecopy.rs:289 / shadow.rs:3639) | **KEPT** | delete the C≠H filter in the model: a dword the card did not change is overwritten — `d1_apply_never_stores_a_byte_the_card_did_not_change` MUST FAIL |
| **LD-A13** (KIT) the unit the GPU names is the dword; a raw store's alignment is **not** stated | The log is **finer** than the rule: runs of differing *bytes*, expanded to dword-aligned spans only at the store (as `put_changed` already does). No alignment is assumed of the writer | **KEPT (stricter than the rule)** | `d1_one_byte_run_leaves_its_neighbours`: a 1-byte run must not change the other 3 bytes — MUST FAIL if the apply stores the whole logged dword |
| **LD-A14** (SILENT, counted) narrow writers: which neighbour bytes a sub-dword store changed is not promised | We reproduce exactly what the compare saw, byte for byte, so a neighbour byte the card did not change is never written | **SILENT; counted** — the build prints partial-dword runs per frame | the count's partial-dword share is printed (adding ~1 B/dword to the log at worst) |
| **LD-A16 / CP-A25** (KIT) a title byte written after the submit survives a landing | The apply drops the parts of a run inside the copy's `dirty` ranges and inside `SentRuns::near(fetched_after)` — the guard `land_card` (shadow.rs:7446-7462) and `card_merge_relay` (shadow.rs:7314-7345) already use | **KEPT** | `d1_title_byte_in_a_refreshed_range_survives`: plant a title write into a dirty range overlapping a run; its byte must survive — MUST FAIL with the guard removed |
| **CP-A25** (KIT) bytes written before the submit are what it reads | The take is unchanged: H is the CPU side that was sent before the submission, and the compare reads exactly those bytes | **KEPT** | the existing `contract_cp_25_write_before_submit` must still pass unchanged |
| **LD-A2** (KIT) a release event performs its cache operations before storing its value; **GX-A12** (KIT) a wait ends only at the value | The log's UAV stores are ordered by the list's UAV barrier, the fetch's `CopyBufferRegion` executes on the same queue, and only then is the fence value signalled; the CPU reads the log **only** after `SetEventOnCompletion` + `WaitForSingleObject` (the shape `card_back` host.rs:10330-10350 already has) | **KEPT** | `d1_nothing_is_read_or_applied_before_the_value`: hold the fetch's fence; the apply must do nothing and the log mapping must be untouched — MUST FAIL if the read moves before the wait |
| **GX-A6** (SILENT) completion order on one queue is not written | compare → fetch rests on the drawing queue's processing order (as today's fetch already does) | **SILENT; ASSUMES**, as today | counted: one line when the fetch list is on a different queue than the compare list |
| **WT-A1** (KIT) a title store never faults, never waits for the GPU | **Untouched**: the GPU writes only the log; the CPU stores title memory, as today. No guard, no protection, no wait on a title thread | — | — |
| **MEM-A26 / LD-A11** / **CP-A14** | The log buffer is our own PC (L0) memory, a layer artefact; nothing the title sees | **SILENT** | — |
| **LD-A7** (KIT) a value is shown only after its landing | The landing of the log's bytes is the fetch's fence value; the compare's own value is never shown | **KEPT** | the existing fence tests (`fence.rs with_fence`) |
| **LD-A15** (SILENT) the same byte written by both sides in flight | Unchanged: the apply reads title and stores in one pass like today; a title byte stored into a logged dword between the read and the store is still lost | **SILENT; unchanged** (the window test 10 of `TEST-PLAN-LD-GX.md` already records) | not widened, not narrowed; the design claims nothing here |

---

## 2. The design

### 2.1 Shape

Today, per card copy and per submission that declared it written:

```
sync list   : dirty ranges of the CPU side → card side; rehash of those pieces
(check list): hash compare (CARD_COMPARE, host.rs:3026) — per piece: differs = (hash ≠ stored hash)
             (submitted inside the submission; the flight's fence covers it)
after fence : fetch the flagged pieces (CopyBufferRegion per piece → mapped buffer), wait
             merge each piece: card_merge / card_merge_relay / land::piece via land_card
```

With `VICTORY_BACK_LOG=apply`:

```
check list  : same hash compare (unchanged, still stores `differs` and the new hashes)
              + for each FLAGGED piece only: a byte compare C vs H (H = `Card::staging`, bound as SRV)
                writing the differing BYTE RUNS into that plan's slice of the log
after fence : fetch the log's used slots (few CopyBufferRegions), wait  -- instead of the pieces
              apply: per piece, per run: cut out the guarded ranges, read title, splice the logged
              bytes, store the dwords that changed (put_changed), update the CPU side;
              mark every piece the old fetch would have merged as landed
fallback    : a piece that overflowed its log slot, was not compared, was land_never/attr_skipped,
              or whose copy is not in the card's memory: today's whole-piece fetch and merge
```

The GPU still never writes title memory; the CPU applies (WT-A1 untouched). The prize is the difference between fetching+walking **21 MB in 452-473 pieces and 8-9 MB of merge** (MEASURED, shop) and fetching **1.18-1.25 MB of log** and applying **~1.06 MB of bytes** (MEASURED count, same run).

### 2.2 The card diff pass

* Placement: in the existing check list, after the hash compare's UAV barrier, per plan, per copy, per `CardSpan` (`card_pass` host.rs:3251 is the dispatch helper; `record_card_passes` host.rs:3267 batches spans). One new pipeline (a second `CardPipeline` beside `work.pipeline`), or the same `CARD_COMPARE` source with a `#define LOG` arm — the refuter should pick; the log arm is ~90 lines of HLSL beside the existing main.
* Inputs: `now` = the card side (SRV t0, already bound), `staging` = H (SRV t1, **new binding**; `shadow.card_sides()` returns it, host.rs:9338 already fetches it for the copy-up), `hashes`/`differs` (u0/u1, unchanged), `log_meta` (u2, new, PC memory mapped), `log` (u3, new, VRAM), and root constants extended by `log_at` (the plan's slice) and `slot` (bytes per piece).
* Per piece (one 64-thread group, as today): if the piece's hash flag is **clear** (`differs` odd bit 0), write `log_meta[piece] = 0` and stop. Else every thread walks its 1 KiB stripe comparing `now` vs `staging` **as dwords**, and where a dword differs emits byte-runs at byte granularity (a differing dword with a partial mask emits one run per changed byte span; the common case — all four bytes differ — emits one 4-byte run). Threads append into the piece's slot under a `groupshared` atomic; the group's thread 0 writes `log_meta[piece] = (run_count << 1) | overflow` and the slot's used bytes.
* **Why byte runs and not dwords:** a dword-value log would need a 4-bit mask per dword (5 B/dword) or would lose the title's bytes in a partial dword. Byte runs cost 8 B/run + bytes with no mask, are exact under LD-A14, and their size matches the count's assumption: 12.2-12.6 dwords/run (MEASURED) ≈ 49 B/run + 8 B header ⇒ the count's 1.18-1.25 MB/frame stands (DERIVED, within ~2 %).
* Runs are capped at 4096 B and never cross a piece boundary; a run longer than that is emitted as several entries.

### 2.3 The log format and its sizing (B3)

Per plan (one submission), in the plan's slice, one **slot per piece** it compared:

```
log_meta[piece]  : u32   bits 1..  run count, bit 0  overflow   (in `CardWork.differs`'s mapped PC buffer,
                                                               which the CPU already reads after the fence: host.rs:2992-2996)
slot (per piece) : u32[2] + entries
                   entry: u32 offset (in the copy), u32 len (1..4096, bytes), len bytes padded to 4
```

* `slot = min(4096, capacity / pieces)`, floor 1024; `capacity = VICTORY_BACK_LOG_MB` (default 8 MiB) shared across plans like `differs` (`work.taken`, host.rs:2997-2999; `card_results_low` host.rs:9621 gates a new plan). If `pieces × 1024 > capacity`, the last pieces in order get no slot: they are counted as **log-less** and fetched whole.
* MEASURED at the shop: 20.7-21.3k runs, 253-269k differing dwords ⇒ 1.18-1.25 MB used, ~2.3 KB per flagged piece — inside a 4 KiB slot at 452-473 pieces (1.8-1.9 MB capacity). **B3 met.** Capacity never exceeds 8 MB by construction.
* An over-full slot sets its overflow bit and stops writing; the piece falls back (§2.6). The count of overflowed pieces and of log-less pieces is printed per frame (the "fall back counted" the brief requires).

### 2.4 The CPU fetch and apply

* **Fetch.** After the flight's fence, the plan reads `log_meta` (already mapped) and builds CopyBufferRegions over the **used** spans, coalescing adjacent used slots (typically a handful of regions); one `ExecuteCommandLists` + `Signal` + `SetEventOnCompletion` + `WaitForSingleObject` — the exact shape of `card_back` host.rs:10320-10355 and `relay_card_back`. Fetch bytes ≈ used bytes (1.2 MB at the shop; DERIVED at 0.09 ms/MB plus one round trip, GUESS 0.2-0.4 ms against MEASURED 2.03-2.24 ms today).
* **Apply.** New `Shadow::apply_log(&self, at, runs, fetched_after, notes) -> u64` beside `land_card` (shadow.rs:7446) and `card_merge_relay` (7314):
  1. build the guard once per call, exactly as `land_card` does: `dirty` ranges of this copy ∪ `sent.near(fetched_after, …)` (shadow.rs:7446-7462);
  2. for each run `(off, bytes)`: cut `[off, off+len)` by the guard (`for_outside`); for each part, extend to dword bounds, read title there (`read_into`), splice the logged bytes over the part's positions only, `put_changed(start + part, &was, merged)` (the same store rule `card_merge` uses, shadow.rs:7249-7300), and write the merged span into the CPU side (`self.data`) so the next send carries it;
  3. `land::Notes` takes the same counters (`SPENT[NOTES]`, the B4 "waiting for the title's bytes") and `note_landing`/`landed` bookkeeping runs **per piece**, including pieces with zero runs — **this is the coverage condition**: every piece the fetch would have handed to the merge is marked landed even when nothing is stored (see the must-fail in §5, test 7);
  4. lazy: where `land_card` splits a piece into the pages `crate::lazy` keeps ahead (shadow.rs:7499-7512), the run parts take the same split (run ∩ lazy part).
* **PC copies** (`card.is_none()`, `land_back` shadow.rs:7567): untouched. MEASURED 0.00 ms at the shop.
* **Ordering per piece.** A piece can appear in several plans' logs. Applies must run in flight order (the relay lands in line order; `landable`/`landed_once` already model this) — an older plan's log must never be applied over a newer one's bytes. This is the design's main open correctness question for the refuters (§7, Q3).
* **The torn-piece hazard disappears on this path**: the log holds exactly the bytes the compare read, so `host/torn.rs` (which exists because a *fetch* can bring a later flight's bytes) has nothing to repair. State it; the refuter should confirm nothing else depends on the fetch's "live card side" property.

### 2.5 Fence and queue order (the brief's LD-A2/GX-A12 row)

```
[drawing queue] … submission's lists … UAV barrier … hash compare … byte-compare+log writes … (Signal f after the submission)
[copy queue]    wait f … CopyBufferRegion log → mapped buffer … Signal g
[CPU]           SetEventOnCompletion(g); WaitForSingleObject  →  read log_meta and the log spans  →  apply
```

* The UAV barrier before the fetch is the "flush" the brief asks for; the fence value `g` is told only after it (LD-A2's shape). The CPU reads nothing before `g` (GX-A12). This is today's fetch order with a different source buffer; no new ordering primitive.
* The compare itself must not be assumed complete by the CPU before `f`: `card_back`/`relay_card_back` are only called for a flight whose value has been reached, and the compare was recorded inside that submission.

### 2.6 Switch and fallbacks

* `VICTORY_BACK_LOG=apply` (launch var, read once; today's `count` value stays). **Unset = today's fetch+walk, byte-identical** (one `OnceLock` branch where the fetch list is built and where the merge input is chosen).
* `VICTORY_BACK_LOG_MB` (default 8) — capacity.
* Falls back to today's whole-piece fetch, **counted per frame**, for: a piece whose slot overflowed; a piece with no slot (capacity short); a piece not compared (`r.compared == false`); a piece cut by `land_never`/`attr_skipped`; a copy not in the card's memory; a plan whose log fetch failed (`fetchmem` refusal — the existing "nothing is merged, the pieces stay" path, host.rs:10318-10328).
* No new title-visible state; no new protection; no new VRAM twin; +≤ 8 MB VRAM for the log (on a card at 13.5-14.9 of 16 GB, MEASURED elsewhere — worth one line in the build).

### 2.7 Where it hooks (CODE, `build-back-split` 5717ac1cf)

| file:line | today | D1 |
|---|---|---|
| `victory-gpu/src/host.rs:3026` | `CARD_COMPARE` HLSL (hash only) | `#define LOG` arm, or a new `CARD_COMPARE_LOG` beside it |
| `host.rs:3251` `card_pass`, `3267` `record_card_passes` | dispatch per span | + `log_at`, `slot` constants; dispatch the log arm for flagged pieces |
| `host.rs:2979-3005` `CardWork` | `differs` mapped PC buffer; `taken` slicing | + `log_meta` (mapped), `log` (VRAM), `log_taken` slice bookkeeping |
| `host.rs:9035` `card_before` | builds the plan (sync/check lists) | + allocate the plan's log slice; bind `staging`, `log_meta`, `log` |
| `host.rs:10285` `card_back` | piece fetch + `card_merge` | log fetch + `apply_log`; piece fetch kept for fallback pieces |
| `host.rs:9717` `relay_card_back` | piece fetch for held flights | same, on the relay's own list |
| `host.rs:10104` `relay_land`, `10777` `settle` | landing spans (`COPY_BACK[0]`, `backsplit`) | unchanged clocks; they will show the new split by themselves |
| `shadow.rs:7249` `card_merge`, `7314` `card_merge_relay`, `7446` `land_card` | merge a fetched piece | take `Option<&Runs>`; runs ⇒ `apply_log` per piece, else the old body |
| `shadow.rs:7093` `card_make_before`, `7074` `card_sides`, `7183` `card_hash_size`, `7139` `card_piece` | the hash twin and piece geometry | unchanged (still needed: the flag is the piece selector) |
| `land.rs:691` `piece` + `land.rs:708` `piece_at` | the fused read+store merge | reused by `apply_log` for its parts (no new store rule) |
| `shadow.rs:6993` `card_changed`, `5620` `copy_back_done`, `6725` `note_landing` | landing bookkeeping | unchanged; `apply_log` must call them per piece |

---

## 3. Cost: the card pass, and the prize

### 3.1 The card pass (unproven, the design's main cost risk)

Per flagged piece: read 64 KiB of C (VRAM) and 64 KiB of H (`staging`, **system memory over PCIe**), write ~2.3 KB to the log, plus the run compaction. At the shop that is 21.0-21.7 MB read twice.

* VRAM read 21 MB at ~45 GB/s = **0.47 ms** (DERIVED; the dense row of ZEROCOPY-GATE 4a).
* PCIe read 21 MB at 20-25 GB/s (GUESS, no measured row for a compute SRV walk of an L0 heap) = **0.85-1.05 ms**.
* Compaction and stores: GUESS 0.2-0.5 ms.
* **GUESS 1.5-2.5 ms of card time a frame.** DARK-MAGIC's kill bar is "card pass over 3 ms" — this design sits inside it but with almost no margin, and the figure is a guess until built.
* Headroom: MEASURED, same run — "nothing of ours queued 9.3 ms (the card about 73 % busy by this count) … the submitting thread stood waiting for the card 1.4 ms". At 73 % busy, 1.5-2.5 ms may or may not hide; the frame is 37.3 ms at 26.8 fps in that run, so ~10 ms of card idle — **GUESS it hides**, to be measured.
* Note the H read is *only* on flagged pieces (the hash flag already narrows), so the pass costs the same bytes the fetch costs today, but on the card instead of the CPU, and it is overlapped instead of synchronously waited for.

### 3.2 The prize (DERIVED from MEASURED)

| part | today (shop) | with D1 | basis |
|---|---|---|---|
| fetch (wall, synchronous wait) | 2.03-2.24 ms for 21.0-21.7 MB | ~0.2-0.4 ms for 1.18-1.25 MB (GUESS) | MEASURED fetch rate 0.09-0.1 ms/MB + one round trip |
| merge walk (thread time) | 14.4-14.8 ms on threads, 8-9 MB walked | ~1.5-3 ms on threads for ~1.06 MB read + spliced + stored (GUESS) | MEASURED count: 8-9 MB walked vs 1.06 MB differing |
| apply | — | ~0.3-0.6 ms wall (GUESS) | 1.06 MB reads + dword stores |
| card pass (new) | — | 1.5-2.5 ms card (GUESS, hidden?) | §3.1 |
| **frame line's "copying back"** | **7.66-7.97 ms** | **GUESS 3.5-5.5 ms**, if the card pass is hidden | — |

The prize is therefore **GUESS 2-4.5 ms/frame at the shop** and unknown at heavy — larger than DARK-MAGIC's 2-6 ms guess at the top end only if the merge walk really is the bulk, which the split says it is (14.8 thread-ms against 2.03 fetch-ms).

### 3.3 Pre-registered go/no-go (bars fixed by DARK-MAGIC-1 §4; not tuned here)

* **B1** split sums to the frame line within 10 % — **MET** at the shop ("B1 ok (+0 %)"), both printed seconds.
* **B2** D1 is worth building only if (fetch + scan) ≥ **3.0 ms** at the shop **or** heavy.
  **SHOP: MISSED** — 2.03-2.24 ms. The count pass inflated the arm (6.09-6.27 ms inside it), but the split-only reading is the one quoted.
  **HEAVY: PENDING** (`tools-ab/exp-back-split-heavy-256.json`; the run was not in `rel045-dev2-check/back-split/bvh-runs` at 00:02). If heavy also reads < 3.0 ms **D1 stops** — the pre-registered rule, no re-tuning. What that would leave: the merge walk (14.8 thread-ms, not part of B2) would still be the prize D1 could take, and MAX would have to decide whether to re-register a bar (that is MAX's call, not this design's).
* **B3** log ≤ 8 MB/frame and runs ≥ 4 dwords — **MET**: 1.18-1.25 MB, 12.2-12.6 dwords/run.
* **B4** title-conflict skip ≤ 5 % — **MET**: 9-11 skipped dwords of 253-269k (0.0 %). Note: the apply here is byte-masked and has **no** dword-level skip by construction (a title byte outside a run is never written); B4 measures the coarser variant and, at 0 %, also bounds the guard's cost.
* **Card-pass kill** (DARK-MAGIC-1 D1 kill bar): card pass **> 3 ms** at either spot ⇒ stop; and the frame must still not grow at matched draws.
* **Design's own stage-0 go/no-go** (before the live switch): after the log pass exists (stage 1, output counted, apply off), a split-only arm must show (a) the card pass ≤ 3 ms as measured by the card-clock line, (b) log used ≤ 8 MB, (c) the fetch bytes drop by ≥ 80 % of the piece bytes. Only then stage 2 (apply).

---

## 4. What the count says about where the 21 MB goes (for the refuters' cost lens)

MEASURED, run 20261201-234708, per frame: 452-473 pieces fetched (21.0-21.7 MB), 249-260 pieces counted as merged by the land path, 8-9 MB walked, 253-269k differing dwords in 20.7-21.3k runs, 1.18-1.25 MB would be logged, 9-11 dwords skipped, count pass 6.09-6.27 ms. Also MEASURED: 170 hash passes over 352 pieces + 333 compare passes a frame. **Open number the design needs:** how many pieces the compare *covers* (CARD_STATS[2]) versus how many are flagged — if the compare covers many more than it flags, the log pass must run only on flagged pieces (it does) and the card cost is bounded by the fetch bytes, which is what §3.1 uses. `BACK-SPLIT-1.md` does not print that ratio; the stage-0 build should.

---

## 5. Must-fail tests (each fails if its rule is broken; a zero without one proves nothing)

CPU model / unit (no card), over `apply_log` and a model log:

1. **`d1_planted_run_is_applied`** — a log with one planted run over a model title: exactly the logged bytes land; the neighbours keep the title's. (Positive control for every later zero.)
2. **`d1_zero_difference_frame_emits_empty_log`** — a frame with no differences: `log_meta` all zero, the apply stores nothing, the piece-fetch path is **not** entered (call counter = 0), the CPU side unchanged. **Must fail** if the code falls back to the old fetch on an empty log.
3. **`d1_title_conflict_byte_is_kept`** — a title byte written since the take, inside a dirty range that overlaps a run: the guard cuts it, the title's byte survives, the rest of the run applies. **Must fail** if the guard is dropped (LD-A16/CP-A25).
4. **`d1_over_capacity_frame_falls_back_counted`** — a model appender that overflows a slot: the overflow bit is set, the fallback counter increments, and that piece goes to the old whole-piece fetch. **Must fail** if the fallback is removed or uncounted.
5. **`d1_apply_never_stores_a_byte_the_card_did_not_change`** — an equal byte inside a run's dword: the stored dword keeps the title's byte there. **Must fail** if the apply stores the whole logged dword (LD-A1).
6. **`d1_partial_dword_run_is_byte_exact`** — a run of 1 byte on an otherwise-equal dword: only that byte changes. **Must fail** if the run is widened to a dword (LD-A13/A14).
7. **`d1_every_fetched_piece_is_marked_landed`** — a piece flagged by the hash with **zero** runs must still be marked landed (coverage / `note_landing` / `copy_back_done` state), and a piece that is land_never must still be skipped. **Must fail** if the bookkeeping is tied to "bytes stored > 0".
8. **`d1_log_bytes_match_the_count`** — a planted pattern's byte-run log size equals the count's dword-run estimate within the stated 8 B/run + padding (pins the format to the MEASURED 1.18-1.25 MB), and the partial-dword overhead is printed.
9. **`d1_nothing_is_read_or_applied_before_the_value`** (stage test, no card) — hold the fetch's fence: the apply must do nothing.
10. **WARP card test** (`indirect.rs` harness, beside `warp_card_compare_flags_as_the_narrow_one_and_hashes_as_torn`, indirect.rs:2015): the log arm over a planted card side and staging writes **exactly** the expected runs, and a piece with equal bytes writes no run. **Must fail** if the shader compares against `hashes` instead of the staging bytes.

---

## 6. What is unproven (and the cheapest count that settles each)

1. **The card diff-pass cost** (1.5-2.5 ms, GUESS). Cheapest: stage 1 — the log pass built, output counted, apply off; one split-only run at the shop and heavy reads it from the existing card-clock line and the new "log used / runs / partial dwords" line. ~1 day of build, one run.
2. **H's read rate over PCIe** (`staging` as a compute SRV, 21 MB a frame). Code path proven (upcheck); the *rate* is not. Cheapest: the same stage-1 run (its card-clock delta is the answer), or the existing `VICTORY_UP_CHECK` path once on a real run (it walks the same memory at rest).
3. **The heavy prize** — RUNNING/pending: `exp-back-split-heavy-256` (ab.py `bgd09i6qr`). B2 decides D1 at the heavy spot; nothing here can substitute.
4. **Per-piece apply order across plans** (§2.4) — is every card-copy landing on one thread in flight order (the relay's) so a plan's log can never be applied over a newer one's bytes? Cheapest: a count in the log-apply path (per piece: the plan's flight ordinal vs the last applied) printed per frame; free in the stage-1 build.
5. **Whether the 1.2 MB log fetch is one round trip or two** (the meta is mapped, so one fetch list — GUESS). Same stage-1 run reads it.
6. **Whether the card pass hides.** MEASURED headroom (73 % busy, 9.3 ms of ours queued) is encouraging, not decisive; the stage-1 run's frame line at matched draws decides.
7. **The compare's coverage ratio** (§4) — print `CARD_STATS[2]` (pieces compared) beside the flagged count in the stage-1 build.
8. **B4 is 0.0 % at the shop only.** Heavy may differ; the count prints it there.

---

## 7. Questions this design hands to its two refuters (CONDUCTOR step 3)

1. **Contract / data loss:** is the staging-read race (a refresh's CPU writes to `staging` while the compare reads it) fully covered by `dirty` ∪ `SentRuns::near` applied to *runs*, or is there a sequence where a title byte is lost or a card byte is dropped? Is the byte-run log **stricter** than LD-A13 in a way that could break a title that relies on the dword rule?
2. **Data loss:** can a piece be merged by two plans' logs out of order, or marked landed without its bytes applied (§2.4 ordering)? Where does `copy_back_done`/`landed` state depend on the merge having run?
3. **Cost / evidence:** does the card pass really hide at 73 % busy, and is 21 MB of PCIe read a fair GUESS? Would a VRAM byte twin (copy C→twin before the shaders, ~1.1 MB per submission) be cheaper than the PCIe read — and if so, is that still "no twin"?
4. **Tests:** can each of the ten must-fail tests pass while the claim is false? Which positive control is missing (especially test 7, bookkeeping)?

---

## 8. Stages (once refuted and every P0/P1 answered here)

| stage | what | switch | proof before the next |
|---|---|---|---|
| 0 | nothing to build — read the heavy split when it lands | — | B2 at heavy |
| 1 | card log pass (HLSL log arm + `log_meta` + `log` buffer + constants), output counted, apply off | `VICTORY_BACK_LOG=log` | WARP test 10; a count run prints log MB, runs, partial dwords, card-pass ms, coverage; card pass ≤ 3 ms |
| 2 | `apply_log` + the three merge sites take runs; fallbacks counted | `VICTORY_BACK_LOG=apply` (off = byte-identical) | unit tests 1-9; check.py no new failures; one A/B at the shop (off first) |
| 3 | the relay path (`relay_card_back`/`card_merge_relay`) | same | the ordering count (§6.4) reads zero inversions |
| 4 | capacity tuning / `VICTORY_BACK_LOG_MB` | — | B3 at both spots |

One commit per stage, off = byte-identical, reviewed by someone other than the author, MAX reads the diff; no run that holds memory before that (CONDUCTOR step 6).

---

## 9. Handback

* Design: `W/D1-DESIGN-1.md` (this file).
* Prize bar (pre-registered, unchanged): B2 (fetch+scan) ≥ 3.0 ms at shop **or** heavy — **shop MISSED at 2.03-2.24 ms**, heavy pending; B3 ≤ 8 MB and ≥ 4 dwords/run — **met** (1.18-1.25 MB, 12.2-12.6/run); B4 ≤ 5 % — **met** (0.0 %); card pass ≤ 3 ms — unmeasured (GUESS 1.5-2.5 ms).
* Not checked: no build, no run, no card test; the heavy split; the compare's coverage ratio; the staging-read rate; the apply's real ms; the ordering question §6.4.