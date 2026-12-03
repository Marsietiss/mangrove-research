# D1-DESIGN-2: the dark magic that makes the card diff-log win (design on paper, 2026-12-02, MAX-agent)

Design only: no crate edit, no build, no cargo, no game, no card test, no post, no push. Every claim is labelled **KIT** (GDKX 10.0.26100.9661, page + section, our words) / **CONTRACT** (rule id, `docs/contracts/`) / **CODE** (read in `build-d1-log` at `aaaf0efff`, lines from that worktree) / **MEASURED** (our runs) / **DERIVED** (arithmetic on those) / **GUESS**; **SILENT** counts are named, not hidden. Exa not used: every open question here is a number on this machine (card test or count), as DARK-MAGIC-1 §7 rules.

Supersedes D1-DESIGN-1 §2.2-2.3 (the per-piece slot log and the per-span dispatch): those two are what the stage-1 measurement convicted. It keeps D1-DESIGN-1 §1's contract map (with the corrections the refutes made) and §2.4-2.7 (the apply), which stage 4 still needs. It answers D1-REFUTE-COST P1-1/P1-2/P1-4/P1-5 and D1-REFUTE-CONTRACT P0-1/P0-3/P1-1/P1-3 by construction, and carries P0-2 and P1-2 into stage 4.

Sources actually used: `D1-LOG-1.md`, `D1-DESIGN-1.md`, `D1-VERDICT.md`, `D1-REFUTE-COST.md`, `D1-REFUTE-CONTRACT.md`, `DARK-MAGIC-1.md`, `BACK-SPLIT-1.md`; the run `rel045-dev2-check/d1-log/bvh-runs/20261202-005948-mangrove-series-s-play/victory.log` (six `d1 log per frame` lines, read whole); the code at `aaaf0efff` (`host.rs` CARD_COMPARE 3137-3342, CARD_COMPARE_LOG 3343-3512, `record_card_passes` 3567, `CardWork`/`LogWork` 2979-3100, `card_record` 9557-9990, `card_done` 10190-10220, `card_passes.rs` whole, `shadow.rs` `card_hash_bytes` 672, `card_make_before`/`card_piece`/`card_sides` 7093-7200); `docs/contracts/{LD,CP,GX,WT,MEM}.md`. graphify-code: the code graph index for this worktree does not exist (`docs/graph/src-current` is an older tree and has no d1log.rs); the reading below is the worktree itself, which is the authority the graph defers to. graphify-notes: queried for the topic; nothing newer than D1-VERDICT on disk.

**Status: not refuted.** CONDUCTOR step 3 (two independent refutes) has not run on this text. Nothing may be built before every P0/P1 is answered here with a failing test.

---

## 0. What the measurement convicted

Stage 1 was built exactly as D1-DESIGN-1 §2.2-2.3 said, and the card-clock line measured it (MEASURED, run 20261202-005948, heavy spot −2058.0, −5257.83, 5.99; 256 lists, `WC_NO_BACK=2`, `UNIFIED_BACK=0`, `CARD_STEPS=2`, `COMPARE_WIDE=1`, `CARD_PASS_BATCH=1`, `D1_LOG=count`):

| frame | pieces compared | flagged | dispatches | card pass ms | no-slot | empty flagged |
|---|---|---|---|---|---|---|
| 1 (first second after the teleport) | 2,521 | 722 (29 %) | 226 | **7.890** | 0 % | 615 |
| 2 | 5,956 | 522 (9 %) | 322 | 4.689 | 11 % | 317 |
| 3 | 6,071 | 383 (6 %) | 331 | 4.549 | 11 % | 175 |
| 4 | 6,072 | 371 (6 %) | 332 | 3.556 | 31 % | 159 |
| 5 | 6,076 | 449 (7 %) | 336 | **2.665** | 0 % | 236 |
| 6 | 5,290 | 386 (7 %) | 324 | 3.318 | 6 % | 183 |

Steady state **2.665-4.689 ms**, the first second after the teleport 7.890. Log 1.15-1.26 MB a frame, 12.2-13.4 dwords a run, 249-274k differing dwords. Two facts of the build decide this design:

1. **The log pass dispatches every *compared* piece, not every flagged one** (CODE `card_record` 9895-9990: `LogBatch::push` for each `r.compared && !r.picked`, `groups` = `span.pieces`; the shader then returns early for a clean piece, `CARD_COMPARE_LOG` 3459-3461). 6,072 pieces compared to land 371-449: **5,600-5,700 groups a frame do nothing but read a flag and return**, and they ride 324-336 dispatches.
2. **A slot is reserved per *compared* piece, not per flagged one** (CODE `card_record` 9710-9723: `want = r.span.pieces * slot`). 6,072 pieces × 4 KiB = 23.7 MiB against a 16 MiB buffer — which is exactly the 31 % no-slot of frame 4 and the 0 % of frame 5 (5,290 × 4 KiB = 20.7 MiB… and `log.taken` only hands out what fits). No-slot is arithmetic, not luck.

DERIVED: the pass costs 7.9-10.5 µs a dispatch in the steady frames (35 µs in frame 1's transition). That is the same shape the CARD_COMPARE header records for the narrow form (~44 µs a dispatch, host.rs 3215-3222) — a latency-bound small dispatch, not a bandwidth pass. The split between "dispatch/early-out overhead" and "flagged-byte read" is **not measured** and is stage 0's first job (§9.1).

This is the design's whole premise: the card pass is not expensive because it reads 40 MB; it is expensive because it is 330 small, mostly idle dispatches and because it reserves 24 MB of slots to use 1.2 MB.

---

## 1. The chosen combination (five tricks, in build order)

### T1 — ONE FLAGGED LIST, ONE INDIRECT DISPATCH PER COPY (the fusion)

**What.** The compare's output `differs` (one dword a compared piece; bit 0 = a byte differs) is swept by a new small **compact** pass: one dispatch per copy, `ceil(pieces/256)` groups, 256 threads, each thread reads one `differs` dword and, if bit 0 is set, appends its slot index to the copy's list and bumps the copy's argument word. The byte-compare is then **one `ExecuteIndirect` dispatch per copy** whose group count is read from that argument word.

**Why it cuts cost (MEASURED).** The card pass is dispatch-bound: 324-336 dispatches a frame, 7.9-10.5 µs each. The compare's dispatch count stays (it is the hash pass's own geometry; not ours to change here), but the **log side drops from 324-336 dispatches and 6,072 groups to ~32 dispatches and 371-449 groups** (DERIVED: one compact + one indirect per copy, 16-17 plans a frame). At the measured per-dispatch cost that removes **~2.3-3.2 ms** of the 2.665-4.689. The 5,600 empty groups disappear with it: a clean piece is never dispatched, never re-reads its flag, never writes meta.

**Why it is safe.** The compact pass reads the compare's `differs`, so the existing UAV barrier before the log pass stays. The compact pass writes the argument word and the list; a second UAV barrier before `ExecuteIndirect` orders them (D3D12's requirement for a shader-written argument buffer — **SPEC**, D3D12 indirect-dispatch rule, not a console contract; GX-A12 is about fences and is not stretched). The argument words are per plan (§2), zeroed by a 256-byte `CopyBufferRegion` from a zeroed upload region recorded in the plan's sync list — a copy command, not a dispatch.

**What it also fixes.** D1-REFUTE-CONTRACT P0-1 (a piece in two ranges of one plan): each dispatched span writes its **own** list entry, so no dispatch can erase another's. P1-3 says the same for the meta word: in this design there is no per-piece meta word at all — the counts live in the entry (§2).

### T2 — A POOLED LOG: A PER-PLAN BYTE ARENA, ALLOCATED PER *FLAGGED* ENTRY

**What.** No per-piece slots. A plan takes one slice of the log buffer at record time (`slice = min(VICTORY_BACK_LOG_MB/16, capacity left)`, 1 MiB default), and a cursor word at the slice's head. Each flagged entry takes a fixed `slot = 4096` bytes from that cursor with one `InterlockedAdd`; a slot past the slice sets the entry's `NO_SLOT` flag and writes nothing, counted. The entry record itself is 32 bytes, indexed by the `differs` slot (§2), not by the piece.

**Why it cuts cost (MEASURED).** The measured need is 1.15-1.26 MB a frame (2.6-3.1 kB per flagged piece), and today's 16 MiB buffer is exhausted by slot reservations for 6,072 *compared* pieces before a single run is written. Flagged-only allocation turns 24 MB of reservation into **371-449 × 4 KiB = 1.5-1.8 MiB** — no-slot and overflow → ~0 (DERIVED). The 4 KiB slot is kept because the measured 2.6-3.1 kB/piece fits it; a piece that overflows falls back and is counted (T5).

**Why it is safe.** The arena is our memory (CP-A14); the GPU never writes a title byte (WT-A1). A plan's slice is held until `card_done` (`host.rs` 10206-10219 already does this for `log.taken`, and only when `work.out == 0`), so no plan can read another's bytes; the reset point already exists.

### T3 — COMPARE ONLY THE DECLARED SPAN OF A FLAGGED ENTRY (kept, and now enforced by the list)

**What.** Each list entry names the span's `[from, to)`; the byte-compare clips to it at dword granularity, as stage 1's shader already does (`CARD_COMPARE_LOG` 3440-3444) — but now the clip is carried in the entry, so the shader needs no 12-span table and its root signature is small.

**Why it cuts cost.** It is what keeps the pass honest under D1-REFUTE-CONTRACT P1-1: what keeps the compare trustworthy is `Shadow::update`/`update_around` leaving pending ranges alone, and the clip makes the compared bytes exactly the declared ones. It also bounds the read: 21.0-21.7 MB fetched today in 452-473 pieces ⇒ ~46 kB a piece; the flagged entries read their declared spans, ~20.6 MB (DERIVED).

### T4 — SUB-PIECE FLAGS AT 4 KiB, COMPUTED IN THE SAME GROUP GEOMETRY (stage 3, gated by a count)

**What.** The compare's group keeps its 256 threads and its 64 KiB piece, but computes **16 independent 4 KiB hashes** (one per 16-lane sub-quad) instead of one 64 KiB hash, writes a 16-bit sub-flag mask beside the piece's flag, and the compact pass lists **(piece, sub-piece)** pairs instead of pieces. The byte-compare then reads 4 KiB of C and 4 KiB of H per entry instead of up to 64 KiB.

**Why it could cut cost.** The H read is the one cost the fusion cannot remove: ~20.6 MB over PCIe a frame (DERIVED), ~1.0 ms at 20 GB/s (**GUESS**, no measured row for a compute SRV walk of the L0 heap). Finer flags cut it in proportion to how *clustered* the changes are: a flagged 64 KiB piece carries 46 runs of 12 dwords (MEASURED: 20,644 runs / 449 flagged), so if those runs are spread evenly, 15.2 of 16 sub-pieces are hit and the trick buys ~5 %; if they cluster, it buys 50-80 %.

**Why it is not the first move (the honest part).** The brief's item 1 ("finer hash piece 4-8 KiB") is only the right first lever if the H read dominates. The measurement says the *dispatch* term is 2.3-3.2 ms and the H read is ≤1.0-1.5 ms, so the fusion is the bigger lever, and the finer hash carries a real cost the earlier notes did not price: 16× the hash bytes (`card_hash_bytes`, shadow.rs 671-673: 16 B per piece ⇒ 16 B per *4 KiB*; 13.6 MB of VRAM for 3.4 GB of copies), and a sub-flag output the fetch path and `torn` must still read correctly. **Stage 0b's spread count decides** (§9.3), with a gate fixed now: build T4 only if the occupied 4 KiB sub-pieces of the flagged pieces average **≤ 8 of 16** at the shop.

**Why the group geometry does not blow up.** The 16 sub-hashes are made from the same 16 B loads (each thread already walks a 256-byte stripe; 16 lanes × 16 bytes = one 4 KiB sub-piece's quarter… the exact lane mapping is stage 3's own design), so the **dispatch and group counts are unchanged** — this is what makes T4 affordable at all, and it is why the naive "one group per 4 KiB piece" (16× the groups → ~10-30 ms) is rejected outright.

### T5 — THE LOG FETCH: ONE COALESCED RANGE, AND NOTHING WHEN THE COUNT IS ZERO

**What.** After the plan's fence, the CPU reads the plan's entry records and its slice's cursor from mapped PC memory (as the `meta` buffer is read today, `host.rs` 2988-2996), and issues **one** `CopyBufferRegion` over the used slice bytes (coalescing is trivial: one range). If the plan's flagged count is zero, no copy and no fallback is issued at all. A persistent-mapped read of the log instead of a copy was priced and rejected: CPU reads of the write-back class run at 0.37 GB/s (DARK-MAGIC-1 §1), so 1.2 MB would cost ~3.2 ms — worse than the copy by an order of magnitude.

**Why it cuts cost.** The fetch falls from 21.0-21.7 MB in 452-473 pieces to 1.15-1.26 MB in one range: MEASURED today at 0.09-0.1 ms/MB ⇒ **0.12-0.15 ms plus one round trip**, against the 2.03-2.24 ms MEASURED (DERIVED).

---

## 2. Layout and ordering

Per plan (`CardPlan`), all buffers our own, all sized by the plan's compared slots (the same `at` accounting `differs` uses — 4 B a slot today, so the new ones are small):

| buffer | size | writer | reader |
|---|---|---|---|
| `differs` (unchanged) | 4 B × compared pieces | the compare | the compact pass |
| `slots` (new, CPU → upload) | 12 B × compared pieces: `{piece, decl_from, decl_to}` | the CPU at record time | the compact pass |
| `entries` (new, device) | 32 B × compared pieces: `{piece, from, to, log_at, cursor, dwords, runs, flags}` | the compact pass (base fields, flags), the byte-compare (cursor, counts) | the CPU after the fence |
| `list` (new, device) | 4 B × compared pieces (only flagged ones used) | the compact pass (`InterlockedAdd` on the copy's args word) | `ExecuteIndirect` |
| `args` (new, device) | 16 B × copies a plan touches: `{group_count, 1, 1, 0}` | reset by a copy, bumped by the compact pass | `ExecuteIndirect` |
| `log` (the pool) | `VICTORY_BACK_LOG_MB` (16), 1 MiB a plan slice + a cursor word | the byte-compare | the CPU after the fence |

**Per copy, per plan** (this is the whole card side):

```
sync list   : [copy the dirty ranges up]  [reset the copy's args word: CopyBufferRegion 16 B]
check list  : UAV barrier
              compare (CARD_COMPARE, unchanged)         — per span, as today
              UAV barrier                               — the compare's `differs` is read
              compact (new, one dispatch per copy)      — 256 threads a slot: flag? append slot, bump args
              UAV barrier                               — the args word is read by the command processor
              ByteCompare (new, ExecuteIndirect)        — group_count = args.x
              UAV barrier                               — the runs are read by the copy engine
              CopyBufferRegion log slice → mapped buffer (the fetch)
              Signal f (the flight's value)
[CPU]         SetEventOnCompletion(f); WaitForSingleObject  →  read entries + cursor  →  apply / fall back
```

- LD-A2 is kept: every store the log holds is ordered by the UAV barrier before the fetch, and `f` is told only after the whole list. GX-A12 is kept: nothing is read before `f` is reached.
- WT-A1 is untouched: the GPU writes `entries`, `list`, `args`, `log` — all ours; every title byte is stored by the CPU, as today.
- The timestamps (`log_stamp`) now wrap **compact + indirect**, one pair a plan, so the line's "card pass" is the fused pass's own time and remains comparable with stage 1's.

**Per plan on the CPU at record time** (counted; it is on the submitting thread): sorting the declared ranges (already done), merging spans (already done), and filling `slots` — one contiguous 12-byte record per piece of each span, from/to constant per span ⇒ 6,072 × 12 B ≈ 73 kB of stores, **DERIVED 10-20 µs**, plus a 73 kB `CopyBufferRegion` into the upload ring (≈8 µs). This is the price of not touching `CARD_COMPARE`'s root signature (which is at 62 of 64 DWORDs, CODE `card_passes.rs` 45-52), and it must be printed in the split line.

**Why not fuse the append into `CARD_COMPARE` itself** (one fewer dispatch per copy): its root signature has 62 of 64 DWORDs and its batched form already carries 12 spans and 56 constants; adding staging (t1), a log (u2), a cursor (u3) and per-span declared ranges (24 more constants for 12 spans) exceeds 64. Fusing would force 5 spans a dispatch — **more** dispatches for the compare, the very cost T1 removes. Kept as a named alternative for the refuters: if the compact pass costs more than 0.2 ms, the fusion returns.

**Why not batch the compact pass across copies** (one dispatch a plan): each copy needs its own `differs` slice, `now` buffer and args word as root views; a descriptor-heap array of SRVs would buy 16→1 dispatches but adds descriptor churn per plan. 16 dispatches at the measured 7.9-10.5 µs is 0.13-0.17 ms — not worth the descriptor work at stage 2.

---

## 3. Contract map (rule id → what the design does → kept / SILENT / unproven + the test)

Console question first, unchanged from D1-DESIGN-1 §1: KIT gives one copy of graphics memory in one address space, a GPU store changes the title's bytes in place and there is no copy-back step (LD-A1, memory overview + first-family paper); a release event that carries cache operations performs them before it stores its fence or label value (LD-A2, Series sync page :: Cache coherency). D1 is the layer standing in for that guarantee on a PC (CP-A14); the log is our memory and the only title-visible rule is which title bytes get stored, and by whom.

| Rule | What D1-2 does | Kept / SILENT / unproven | Test that must fail if it is broken |
|---|---|---|---|
| **LD-A1** (KIT) one copy, in place; bytes the GPU never stored keep the CPU's | The list is built from `differs` only (a byte differs from the pre-submission hash); the byte compare emits only differing dwords; the apply stores only those dwords | **KEPT** | `d1_apply_never_stores_a_byte_the_card_did_not_change` (delete the C≠H filter → a dword the card did not change is overwritten) |
| **LD-A13 / LD-A14** (GUARANTEE / SILENT) the unit the GPU names is the dword; sub-dword writers are not promised | The log is dword-granular like `put_changed`; a partial-dword writer's neighbour bytes are the title's own values, read just before the store | **KEPT (value-exact, not store-exact)** | `d1_partial_dword_run_is_byte_exact` (widen a 1-byte run to a dword → fails) |
| **CP-A25** (LIMIT) bytes written before the submit are what it reads | Same take, same H, same send; the compare reads the H that was sent. The compact pass reads only `differs`, which is the compare's own output | **KEPT** | `contract_cp_25_write_before_submit` unchanged, must still pass |
| **CP-A25** (duty) a title byte written after the take survives the landing | The apply cuts every run by `dirty ∪ SentRuns::near(fetched_after)` and stores through `land::piece` (stage 4; P0-2: H is dirtied **only** at the synchronous `card_merge`, never at the relay/land sites) | **KEPT (stage 4)** | `d1_title_conflict_byte_is_kept` and `d1_a_later_flights_card_side_write_survives_the_next_send` (P0-2) |
| **LD-A2** (KIT) a release performs its cache operations before storing its value | UAV barrier → fetch `CopyBufferRegion` → `Signal f`; the CPU reads entries and log only after `f` | **KEPT** | `d1_nothing_is_read_or_applied_before_the_value` (hold f → the apply does nothing) |
| **GX-A12** (GUARANTEE) a wait ends only at the value | the same | **KEPT** | the existing fence tests |
| **GX-A6** (SILENT) completion order on one queue is not stated | compact, indirect and fetch rest on the queue's processing order; the log's argument-buffer read relies on the UAV barrier, not on completion order | **SILENT; counted** (one line when the fetch is on the copy queue, `RELAY_COPY=1`, off by default) | the count prints the configuration; no new assumption |
| **WT-A1** (GUARANTEE) a title store never faults, never waits | **Untouched**: the GPU writes only `entries`/`list`/`args`/`log`; the CPU stores title memory through the fault-safe merge | — | — |
| **CP-A14** (REF) every copy of ours is a layer artefact | the log, entries, list and args are ours; never in title memory | **SILENT** | — |
| **MEM-A26 / LD-A11** (GUARANTEE) CPU reads of write-combined memory are legal, slow | the log is device memory, fetched into a mapped buffer; nothing persistent-mapped is read (priced at 0.37 GB/s and rejected) | **SILENT** | — |

The one rule this design leans on outside the contracts is D3D12's: a buffer written by a shader and read as `ExecuteIndirect` arguments needs a barrier between the two. That is **SPEC** (PC API), not console; it is counted by the stage-1 WARP test and by the count line, not assumed.

---

## 4. Switch table (off = byte-identical)

| name | values | default | effect |
|---|---|---|---|
| `VICTORY_D1_LOG` | `count` \| `probe` \| `apply` | unset = off | `probe`: the fused pass runs, the byte compare returns after the entry check (the split control, §9.1). `count`: runs and counts, nothing applied. `apply`: stage 4. |
| `VICTORY_D1_SUB` | `1` (or 0/1) | unset = off | T4's 4-8 KiB sub-piece flags (stage 3); off = one entry a piece |
| `VICTORY_D1_LOG_MB` | 4..64 | 16 | the pool; a plan's slice is `min(MB/16, left)` |

Off = no shader made, no buffer, no dispatch, no clock, no line — the `d1log::on()` `OnceLock` branch in `make_card_work`/`card_record` that stage 1 already has (CODE `d1log.rs`).

---

## 5. Must-fail tests (each fails if its rule is broken; a zero without one proves nothing)

Model / unit (no card), over the list, the entries and a model log:

1. **`d1_compact_lists_every_flagged_piece_once`** (WARP, the compact shader): a planted `differs` with 6 slots, 2 flagged → the list holds exactly those 2 and the args word reads 2; a compact shader that appends unconditionally → 6 → **fails**. Positive control: all 6 flagged → 6.
2. **`d1_indirect_count_is_the_flagged_count`**: the byte compare is run for exactly `args.x` groups (a model runner); a build that dispatches the compared count must fail on a frame with 6,072 compared and 3 flagged (it would run 6,072 groups). This is also the **cost must-fail** of T1: the `probe` arm must be measurably cheaper.
3. **`d1_two_ranges_one_piece_two_entries`** (D1-REFUTE-CONTRACT P0-1): one piece declared by two spans of one plan → two list entries with their own slots, both runs applied; a build that clears a flagged entry on a later clean dispatch **fails**.
4. **`d1_two_flights_one_piece_both_logs_land_in_order`** (P0-3, stage 4): a piece changed by flight N and again by N+1 → both runs in title memory, the later last; a build that keeps the relay's `seen` dedupe **fails**.
5. **`d1_arena_entry_is_not_reused_before_its_fence`**: plans A and B in flight, A's slot allocated before B's; a model that resets the arena while `work.out != 0` **fails** (A's bytes are overwritten).
6. **`d1_entry_overflow_falls_back_counted`**: a slot that overflows sets `NO_SLOT`, the fallback fetches that piece whole in the same landing, and a counter prints it; removing the fallback **fails**.
7. **`d1_decl_clip_is_the_compared_range`**: a planted difference outside the entry's `[from, to)` is not logged; dropping the clip (comparing the whole piece) **fails** (D1-REFUTE-CONTRACT P1-1).
8. **`d1_zero_flagged_plan_issues_no_compare_dispatch`**: a plan with no flagged piece → `args.x = 0` → no byte-compare groups and no fetch; forcing one group **fails**.
9. **`d1_nothing_is_read_or_applied_before_the_value`**: hold the plan's fence; the entries and the log must not be read; moving the read before `WaitForSingleObject` **fails**.
10. **`d1_h_dirty_only_at_card_merge`** (P0-2, stage 4): applying plan N's runs at the relay site must not put N's bytes into `dirty`; a build that dirties H there **fails** when the next send's model card side loses a later flight's write.
11. **`nothing_is_dispatched_when_the_switch_is_off`**: the dispatch count, the entry bytes and the arena cursor are unchanged with `VICTORY_D1_LOG` unset; removing the `on()` guards **fails**.
12. **`warp_d1_byte_compare_reads_staging_and_not_the_hash`**: the byte compare over a planted C and H emits exactly the expected runs; comparing against `hashes` **fails**.

---

## 6. Stages and gates (one commit each, off = byte-identical, reviewed by someone other than the author, MAX reads the diff)

| stage | what | switch | proves before the next |
|---|---|---|---|
| **0a** | no code: the `probe` arm (a 6-line shader early-out) + the spread histogram in the existing count pass | `D1_LOG=probe` | the split: early-out vs byte-compare ms; H bytes read; runs per 4 KiB sub-piece (§9) |
| **1** | `slots`/`entries`/`list`/`args`, the compact pass, `ExecuteIndirect`, the per-plan arena; output counted, apply off | `D1_LOG=count` | WARP tests 1, 7, 8, 12; a count run: card pass ≤ 2.0 ms, ≤ 3 dispatches a plan, no-slot ≤ 0.1 % |
| **2** | T4 sub-piece flags, **only if 0a's gate passes** | `D1_LOG=count`, `D1_SUB=1` | card pass ≤ 1.5 ms, H bytes ≤ 10 MB a frame |
| **3** | the apply at the three merge sites, entries in plan order, no cross-plan dedupe, P0-2's H rule | `D1_LOG=apply` | unit tests 1-11; `check.py` no new failures; ABAB at matched draws, first arm off |
| **4** | the relay path (`relay_card_back`/`card_merge_relay`) and the ordering count | same | zero inversions in the ordinal count |

---

## 7. The prize bar (pre-registered now; not tuned after a run)

- **B1 — the split sums.** The frame line's "copying back" and the split agree within 10 % on every printed frame (already MET at the shop, BACK-SPLIT-1).
- **B2 — card pass.** With `D1_LOG=count` (apply off), the log pass's own card-clock ms ≤ **2.0** at the shop and ≤ **2.5** at heavy, with **≤ 3 dispatches a plan** (the fusion is real, not a label). Measured today: 2.665-4.689, 226-336 dispatches, 15-17 plans. A stage that misses B2 does not go to stage 3.
- **B3 — log.** Used ≤ 8 MB a frame, runs ≥ 4 dwords, **no-slot + overflow ≤ 0.1 %** of flagged pieces. Measured today: 1.15-1.26 MB, 12.2-13.4 dwords/run, no-slot 0-31 %.
- **B4 — H read.** Bytes compared from H ≤ the 21.0-21.7 MB the fetch carries today (the shader's own counter), else the card compare is not cheaper than the fetch on bytes and T4 must carry the margin.
- **B5 — the prize.** With `D1_LOG=apply`, the production landing wall (frame line, matched draws, 256 lists, `WC_NO_BACK=2`, shop) falls by **≥ 3.0 ms** from the MEASURED 5.0-5.5 ms (beside2 run 232227 at 5.5-5.8k draws), CI excludes 0, and the frame does not grow. First arm of every ABAB is the switch off.
- **Stop lines.** B2 missed twice, or B4 missed with T4's gate failed ⇒ D1 stops: the card compare then costs what it saves and the copy-back lane returns to S5/W4A. A run with copy-back under 5 ms at both spots closes the whole copy-back list (DARK-MAGIC-1 §4, unchanged).

---

## 8. Cost, projected (all GUESS unless labelled)

| part | today (MEASURED, shop) | with T1+T2+T3 | basis |
|---|---|---|---|
| dispatches a frame | 226-336 | **~32** (compact + indirect a copy) | DERIVED, 16-17 plans |
| groups a frame | 5,290-6,076 | **371-449** | DERIVED, flagged only |
| dispatch overhead | 2.3-3.2 | 0.26-0.34 | 7.9-10.5 µs a dispatch (DERIVED) |
| byte compare: C (VRAM) | — | 20.6 MB at 45 GB/s = 0.4-0.46 | DERIVED (ZEROCOPY-GATE table) |
| byte compare: H (PCIe) | — | 20.6 MB at 20-25 GB/s = 0.82-1.03 | **GUESS** (no measured row) |
| compaction + table | — | 0.05-0.10 | DERIVED, 73 kB upload |
| **card pass** | **2.665-4.689** | **1.5-1.9** with T3; **1.0-1.4** with T4 (if the gate passes) | DERIVED/GUESS |
| log fetch | 2.03-2.24 (the pieces) | 0.12-0.15 + a round trip = 0.2-0.4 | MEASURED rate, DERIVED |
| apply | — | 0.5-1.5 | GUESS (D1-REFUTE-COST) |
| landing wall (frame line) | 5.0-5.5 production | **GUESS 2.5-3.8** | — |
| **net prize** | — | **+2 to +4 ms** | DERIVED on the above |

Honest caveats, stated because the refuters will look for them:
1. **The card pass reads more bytes than the fetch does** (20.6 MB of C + 20.6 MB of H against 21 MB of C), and half of it over PCIe. D1's win is not bandwidth; it is that the scan and the merge walk (14.4-14.8 thread-ms, 3.5-4.6 ms wall — MEASURED/DERIVED) stop happening on the CPU, and that the pass is overlapped while the relay waits. If the pass is not overlapped and sits on the fence's critical path at full cost, the net can be ~0 — B5 decides, not this table.
2. **The 1.5-1.9 projection has ~0.3 ms of margin** against the 2.0 bar. That is inside the guess on H's rate; the `probe` arm (stage 0a) and stage 1's count settle it before any apply is written.
3. **The no-slot fix is arithmetic, not luck**: per-flag allocation is 1.5-1.8 MiB against a 16 MiB pool, and the per-plan slice is held until `card_done` (`out == 0`).

---

## 9. What is unproven, and the cheapest count that settles each

1. **The split of today's 2.665-4.689 between dispatch/early-out and flagged-byte read.** Cheapest: the `probe` arm — `CARD_COMPARE_LOG` returns right after the flag check (`if (arm == PROBE) return;` after line 3461), same dispatch structure, same slots. One run, two arms, the delta is the answer. Half a day, no new buffers. **This decides whether T1 is the right first stage.** The rule (corrected 2026-12-02, `D1-V2-REFUTE-COST.md` P1-1: v2 had it inverted): the delta (`StoreFirst - Probe`) is the **byte work**. **`delta < 1.0 ms` means the byte work is cheap and the surviving cost is the stores, barriers and dispatches — exactly what T1 removes, so T1 goes first. `delta >= 1.0 ms` means the byte work dominates and T4's finer flags are priced before T1.** (The flag-first arm, `StoreFirst - FlagFirst`, measures the store-and-barrier term directly.)
2. **H's PCIe read rate for a compute SRV walk of the L0 heap.** The same run (`probe` vs full) divided by the bytes compared; the shader prints its own compared bytes. No cheaper count exists.
3. **The run spread inside flagged pieces (T4's gate).** Cheapest: in the existing CPU count pass (`VICTORY_BACK_LOG=count`, `backsplit.rs`), add an 8-byte histogram per flagged piece: runs per 4 KiB sub-piece (already walking the bytes, MEASURED cost 5.65-6.27 ms thread). Gate: build T4 only if the occupied sub-pieces average **≤ 8 of 16** at the shop; else T4 is dropped and B2 must pass without it.
4. **The compact pass's cost per dispatch** (a 256-thread sweep over 6,072 dwords, 24 groups): stage 1 prints it.
5. **The CPU table's cost on the submitting thread** (73 kB of stores + a 73 kB copy): stage 1 prints it beside the submission's own clock; if it exceeds 0.1 ms, the compact pass's batch is revisited (one dispatch a plan via a descriptor heap).
6. **Whether the fused pass hides.** Stage 1's frame line at matched draws; B5 decides.
7. **The arena's worst case** (a cutscene where every declared piece is flagged): the per-plan slice caps it, `NO_SLOT` counts it, and the fallback is today's fetch.
8. **B4 at the heavy spot**: the heavy count run prints the H bytes; today's heavy fetch was 20.7-21.1 MB in 455-463 pieces (run 20261202-000944).

---

## 10. Questions this design hands to its two refuters (CONDUCTOR step 3)

1. **Contract / data loss.** Is the compact pass's read of `differs` (a UAV barrier after the compare) enough for the list to be exactly the compare's flagged set — including a piece dispatched twice in one plan and a plan whose `differs` slice wraps (`card_results_low`, `host.rs` 10178-10188)? Is the argument-buffer barrier (UAV → `ExecuteIndirect`) correctly placed, and what happens if a plan's compact pass runs while another plan's compare writes a different `differs` slice (no aliasing: slices are per plan)?
2. **Data loss / coverage.** With entries per (plan, span, piece), is there any sequence where a piece's later flight's entry is not applied, or a piece is marked landed without its bytes applied (D1-REFUTE-CONTRACT P0-1/P0-3)? The apply's ordering across plans is stage 4's; say whether entries per plan are sufficient to make it provable.
3. **Cost / evidence.** Is 20 MB of H read at 20 GB/s a fair guess for this heap, and does the pass overlap the relay's fence wait or delay it? Is the 73 kB table a fair price, or does one dispatch a plan (descriptor heap) beat 16 dispatches? Is the 2.0 ms bar reachable if the probe says the early-out groups are cheap?
4. **Tests.** Can test 2 be green with a build that dispatches every compared piece? Can test 7 be green with a build that compares the whole piece? Where is the positive control for the arena's per-plan isolation?

---

## 11. Handback

- Design: `W/D1-DESIGN-2.md` (this file).
- Chosen tricks: **T1** one flagged list + one `ExecuteIndirect` per copy (330 → ~32 dispatches, 6,072 → ~450 groups); **T2** a per-plan pooled arena allocated per *flagged* entry (24 MB of slot reservation → 1.5-1.8 MiB; no-slot → ~0); **T3** the declared-span clip carried in the entry; **T4** 4-8 KiB sub-piece flags in the same group geometry (stage 3, gated on the spread count); **T5** one coalesced log fetch, none when the count is zero.
- Projected card pass: **1.5-1.9 ms** with T1-T3 (measured today 2.665-4.689), **1.0-1.4 ms** with T4; net prize +2 to +4 ms if B5 holds.
- Bar: B2 card pass ≤ 2.0 ms and ≤ 3 dispatches a plan; B3 log ≤ 8 MB and no-slot ≤ 0.1 %; B4 H bytes ≤ today's fetch; B5 landing wall −3.0 ms at matched draws. Stop lines named in §7.
- Not checked: no build, no run, no card test; the split, H's rate, the spread, the compact pass's cost, the apply's cost; the two refutes have not run.