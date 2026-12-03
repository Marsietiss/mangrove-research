# D1-APPLY-DESIGN: D1 v2 stage 2, the apply (design on paper, 2026-12-02, MAX-agent)

Design only: no crate edit, no build, no cargo, no game, no card test, no post, no push. Every statement is
labelled **KIT** (GDKX 10.0.26100.9661, page, our words) / **CONTRACT** (rule id, `docs/contracts/`) / **CODE** (read in
`build-d1-log` at **`aaaf0efff`**, lines from that worktree) / **MEASURED** (our runs) / **DERIVED** (arithmetic on those) /
**SPEC** (offline D3D12 spec mirror, reference text only) / **GUESS**. Silence is named, never hidden.

Sources read whole: `D1-DESIGN-2.md`, `D1-V2-REFUTE-CONTRACT.md`, `D1-V2-REFUTE-COST.md`, `D1-LOG-1.md`, `D1-DESIGN-1.md`
§1-§2, `D1-VERDICT.md`, `DARK-MAGIC-1.md`, `BACK-SPLIT-1.md`; `docs/contracts/{LD,CP,GX,WT,MEM}.md` (the rules cited);
the code at `aaaf0efff` (`host.rs` 2963-3122 `LogWork`/`read_log`, 3660-3718 `CardPlan`, 4335-4435 `land_never`/`attr_skipped`/
`flagged_pieces` + its test, 9441-10173 `card_gather`/`card_record`, 10178-10231 `card_results_low`/`card_done`/`card_log_read`,
10290-10668 `relay_card_back`, 10859-11006 `card_back`, 11438-11466 and 12531-12545 the two callers; `shadow.rs` 1012-1071
`SentRuns`, 1566-1589 `merge_piece`, 3639-3683 `put_changed`, 5620-5657 `copy_back_done`, 6985-7020 `card_changed`, 7074-7098
`card_sides`, 7124-7146 `card_span`/`card_run`/`card_piece`, 7249-7371 `card_merge`/`card_merge_relay`, 7446-7526 `land_card`;
`land.rs` 403-519 `each`/`ordered`/`jobs`, 603-681 `Notes`, 691-822 `piece`/`piece_at`; `safecopy.rs` 181-260 `merge`;
`host/flight.rs` 159-218 `Seen`/`Sources`/`sourced`, 65-157 `Taken`/`Arena`; `d1log.rs` whole). The run
`rel045-dev2-check/d1-log/bvh-runs/20261202-005948-.../victory.log` six `d1 log` lines and the frame lines, re-read.

graphify-code: **no index exists for `build-d1-log`** (checked; `docs/graph/src-current` predates `d1log.rs`) — the worktree
is read directly, which the graph defers to. graphify-notes: queried (BFS, topic words); no D1 apply note newer than
`D1-VERDICT`; the notes graph has no D1 apply cluster. graphify-kit: not needed here — every rule this stage leans on is
PC-side (barriers, states, fences), where the kit is silent (GX-A6 owns that silence, quoted below); the console rows
(LD-A1, LD-A2, LD-A13, LD-A16) are taken from `docs/contracts/` as written. Exa not used: every open question is a number
on this machine (card test, count, or frame A/B), as DARK-MAGIC-1 §7 rules.

**Status: not refuted.** Two refutes must run on this text (CONDUCTOR step 3); every P0/P1 must be answered here with a
failing test before any code. Nothing has been built or run by this agent.

---

## 0. What stage 2 is, and what it is not

| stage | what | state |
|---|---|---|
| 1 | the count arm (`VICTORY_D1_LOG=count`), commit `aaaf0efff`: hash flag → card byte compare → per-piece runs → CPU counts | **built**, run once (heavy stall, run 005948) |
| **1b** | the changes stage 1 must carry before anything can apply: piece-level union (P0-1), per-flagged arena (T2), entries in mapped memory, reset at the check list's head (P0-3), states/barriers (P1-1), overlapping-dword clip (P1-2), the flag-first arm (cost P1-2) and the position-0 counters | this design, §1-§2 |
| 1c | the optional cost fusion T1 (one GPU-built flagged list + `ExecuteIndirect` per copy) — decides on the shop count, not on correctness | designed in D1-DESIGN-2 §1 T1; this design keeps it compatible (§2.5) |
| **2** | **the apply**: fetch the log, apply runs at the three merge sites, in flight order, with the `plan.sent_as` guard, the per-site H rule, fallbacks and counters | **this design, §3-§5** |

D1-DESIGN-2 §6 calls the apply "stage 3"; this file uses the brief's numbering (stage 2) and that table's row names.
T4 (4-8 KiB sub-piece flags) is **not in this stage** (cost refute P1-5: its own arithmetic predicts ~5 %; the 16x
bookkeeping is unpriced). The entry format leaves it a door (§2.6.4), nothing more.

**The premise in one sentence.** Today a flagged piece is fetched whole (21 MB, 452-473 pieces) and walked against the
CPU side (14.4-14.8 thread-ms a frame) to store ~1.06 MB (MEASURED, shop 234708; split BACK-SPLIT-1). The log already
knows the exact bytes and offsets at compare time (1.15-1.26 MB a frame, 12.2-13.4 dwords a run, MEASURED 005948). Stage 2
fetches that log and applies it — or, where the log cannot be trusted, falls back to today's fetch. **The only title-visible
rule is which title bytes get stored and by whom.**

---

## 1. The union: what the log must contain (P0-1, the contract refute's first hole)

### 1.1 What the code does, and why the v2 list loses bytes (CODE)

A plan's declared ranges are merged only where they touch (`from <= last.1`, host.rs 9596-9600), so two **disjoint**
ranges of one copy in one 64 KiB piece become two spans, each with its own `differs` slots (`at` advances per span,
9640-9652). On the relay the compare runs `mode = 2` (`flown && !picked`, 9917) and **stores the hash it made**
(CARD_COMPARE 3238/3315). The first span's group hashes the whole piece, flags, stores; the second span's group hashes the
same bytes, finds that hash stored, and **is clean** — the code's own doc says so (`flagged_pieces`, 4382-4389). Today the
fetch survives this only by the **union**: `flagged_pieces` reduces to (copy, piece) and the fetch loop walks *every* range
of the plan, fetching the piece clipped to *each range's* span (10375-10399; `card_piece`, shadow.rs 1339-1344; test
`a_piece_flagged_under_one_range_is_fetched_under_all`, 4424-4435). The batched form makes the clean-sibling outcome a race,
not a fixed order (12 spans a dispatch, two groups of one piece contending on `hashes.Load4/Store4`; GX-A6 SILENT both ways).

The stage-1 measurement already shows the population: **43-85 % of flagged slots have zero runs** (flagged 722/522/383/
371/449/386 against empty 615/316.7/175.3/159.3/236/182.7, MEASURED 005948). The counter's own doc says "should be none"
(`d1log.rs` 70-73: "a race or a torn flag"). Some are the clean sibling; some may be a genuine zero difference. **The six
lines cannot tell the two apart** — that split is stage 1b's first new counter.

### 1.2 The fix: a piece-group table, and a group-level flag test

**CPU at record time.** While it already walks every range piece by piece (host.rs 9710-9724 today), the CPU builds, per
plan, a `slots` table ordered by **piece group**:

```
group g (8 B, upload)      : { member_first: u32, member_count: u32 }
slot  s (24 B, upload)     : { differs_index: u32,   // r.at + p (where the flag is read)
                               piece: u32,           // span.first + p (piece in the copy)
                               from: u32, to: u32,   // the DECLARED clip of this slot (overlapping dwords, §1.4)
                               skew: u32 }           // span.skew, for the shader's addressing
```

A group is one **(copy, piece)** inside one plan; its members are every slot of that plan that covers that piece (two
spans, or a span and the `lazy` sweep — the same keying `flagged_pieces` uses). The table is small: ≤ compared slots
(~6 k × 24 B ≈ 146 kB a frame of upload stores, DERIVED; priced in the split line, §5.4).

**The shader (both forms).** The byte compare's **early-out is the group, not the slot**: thread 0 of a group loops the
group's members' `differs` dwords; if **none** is flagged the group returns without touching anything; if **any** is
flagged, every member slot proceeds and byte-compares **its own clip**. A slot whose own flag is clear therefore still
writes the declared bytes the card changed there — P0-1's loss cannot happen, and in the batched race too (the union is
computed from the flags after the compare's UAV barrier, not from the stored-hash outcome).

**The count (stage 1b).** `FLAGGED_EMPTY` splits in two: an empty flagged slot whose **sibling in the same group was
flagged** (benign: the runs are under the other slot) and one whose **siblings were all clean** (the case P0-1 named; must
read 0 before any apply). Printed beside the existing line (`d1log.rs` 169-184).

*Why not v1's "flagged but empty → fetch the whole piece"*: today's fetch is clipped to the span (`card_piece`), so a whole
piece fetch would land bytes the old path does not — a behaviour change, not a fix. The union is the fix; the empty
sibling is then genuinely empty (§3.3).

### 1.3 What the apply relies on this for

The apply receives, per plan, one `entries` record per **slot** (not per piece) and applies the plan's slots as one piece
(§3.3). If the union were missing, a plan's piece would be "landed" (its declared ranges closed by `copy_back_done`,
shadow.rs 5620-5631) with the second span's bytes never stored, and — because mode 2 stored the hash — no later compare
would ever flag it. That is the permanent loss P0-1 described; §1.2 removes it and §5's test 1 must fail without it.

### 1.4 The clip: overlapping dwords at the declared ends (P1-2)

Stage 1's shader clips **inward** (`a0 = max(lo, (from+3) & ~3)`, `b0 = min(hi, to & ~3)`, CARD_COMPARE_LOG 3440-3444,
3485): a declared range `[0,6)` with a card store at 4 compares nothing (8 > 6), so the card's bytes 4-5 are neither
logged nor stored — **narrower than today**, whose fetch is clipped to the span and whose merge stores every differing byte
in it. Nothing rounds declared ends (they come from bindings, `defer_gpu_write` host.rs 13728-13740, `gpu_writes`
shadow.rs 5026-5054, `draw.rs` 2675-2688). LD-A13 does not promise alignment of a raw store, so the strict clip is not
licensed by the dword rule.

**Fix:** compare dwords that **overlap** the declared range (`a0 = from & ~3`, `b0 = (to + 3) & ~3`), and keep the store to
whole **changed** dwords — the existing `put_changed`/`safecopy::merge` rule (only dwords that differ are stored; a
neighbour byte of a partial dword keeps the title's value, `safecopy::merge` 181-260 byte path). The log may then carry at
most 3 bytes beyond the declaration at each end; those bytes are the card's own values, spliced only where they differ from
H — LD-A1 kept (a byte the card did not change is never written). Test 8 (§5) must fail on the inward clip.

---

## 2. Stage 1b: the layout the apply needs

### 2.1 Per plan, all in the plan's slice (CODE: fields go on `CardPlan`, 3660-3718)

| buffer | size | writer | reader |
|---|---|---|---|
| `slot` table (upload) | 24 B × compared slots, in piece-group order | the CPU at record time | the byte compare (SRV) |
| `group` table (upload) | 8 B × groups | the CPU at record time | the byte compare (SRV) |
| `entries` (PC memory, mapped write-back, UAV) | header 16 B { cursor: u32 in bytes, pad } + 32 B × compared slots: `{piece, from, to, log_at, runs, dwords, flags}` | CPU: piece/from/to at record; shader: log_at, runs, dwords, flags | the CPU after the fence |
| `log` (VRAM, UAV then COPY_SOURCE) | the plan's slice from the arena | the byte compare (runs: `u32 offset, u32 len, bytes padded 4`) | the log fetch's `CopyBufferRegion` |
| `args` (VRAM, only in the T1 form, §2.5) | 16 B a copy: `{group_count, 1, 1, 0}` | the compact pass (atomic add) | `ExecuteIndirect` |

Sizes at the shop (all DERIVED from MEASURED 005948): entries 32 B × ~6 k = 188 kB a frame, of which the CPU reads the
flagged slots' cache lines, ~450 × 64 B ≈ 29 kB; slots 146 kB of CPU stores + one upload copy (the 73 kB the cost refute
priced, now 2x); log 1.15-1.26 MB used. The upload copies are printed in the split line beside the submission's clock
(cost refute P2-5), and > 0.1 ms reopens the one-dispatch-per-plan variant (D1-DESIGN-2 §2 note).

### 2.2 The plan's slice: an arena with the right sizing (cost refute P0-3 / P1-3)

The build's `work.log.taken` is a bump pointer reset only when `out == 0` (card_done, 10211-10220); with the relay that is
rare, so a frame's reservation is charged against whatever is in flight — luck, not arithmetic (cost refute P0-3: 31 % vs
0 % at equal piece counts). And `slice = MB/16` × 15-17 plans against 16 MiB still starves the last plan.

**Fix:** a free-list arena over the log buffer, exactly the shape of `flight::Arena` (`host/flight.rs` 75-157: `reserve
(want)`, `release(id)`, `used`, `slots`):

- at record: `slice = clamp(capacity / (plans_out + 2), 64 KiB, 4 MiB)`; the plan takes a slice and keeps it until
  `card_done` (which runs after its landing read it) — per plan, not at `out == 0`;
- `VICTORY_D1_LOG_MB` default **32**; each flagged entry takes `SLOT = 4096` bytes from the slice cursor with one
  `InterlockedAdd`; a slot past the slice sets `NO_SLOT` and writes nothing;
- counters printed per frame: `plans_out`, **plans with no slice** (capacity story, distinct from overflow), the arena's
  peak and size — so B3's `no-slot + overflow ≤ 0.1 %` is read against a measured reservation.

The cursor is a word in the plan's mapped `entries` header, zeroed with the args (below), so the CPU reads the used range
`[slice, slice + cursor)` without a round trip.

### 2.3 Order inside the check list, with the right states (P0-3, P1-1)

`check_prelude` exists **whenever any range is compared** (host.rs 9752-9759) — not when `dirty` is empty. The args/cursor
reset goes **at its head**, never in the sync list (`sync_prelude` is `None` when `dirty` is empty, 9744-9751: the common
GPU-only buffer after its first send); P0-3's zero-group measurement trap dies here.

```
check list, per plan:
  [transition log: COPY_SOURCE → UNORDERED_ACCESS]          (first plan only; see the queue note)
  [CopyBufferRegion 0 → entries header (16 B): cursor = 0]  (and args, T1 form)
  [transition args: COPY_DEST → UNORDERED_ACCESS]           (T1 form)
  UAV barrier                                                — the submission's shader writes are visible
  compare, per span (CARD_COMPARE, unchanged except the clip §1.4)
  UAV barrier                                                — `differs` is read
  byte compare, per copy: flag-first dispatch (§2.4) or compact + ExecuteIndirect (T1, §2.5)
      log: UAV writes (runs) and entries: UAV writes (counts/flags); cursor: atomic
  [UAV barrier]                                              — `entries`/`log` complete before the copy engine
  [transition log: UNORDERED_ACCESS → COPY_SOURCE]
  [transition args: INDIRECT_ARGUMENT → COPY_DEST]           (T1 form; INDIRECT_ARGUMENT before ExecuteIndirect)
  Signal f (inside the flight, as today)
after f:
  the log fetch: one CopyBufferRegion [slice, slice+cursor) → the mapped fetch buffer, on the DRAW queue
  SetEventOnCompletion/Wait, then the CPU reads entries
```

- **The states are the resource states, not just UAV barriers** (P1-1): a shader-written argument buffer must be
  `INDIRECT_ARGUMENT` while the command processor reads it (SPEC `IndirectDrawing.md` 506-510; the project's own idiom
  `batch_place`/`batches_common`, host.rs 14026-14037), and the log fetch reads a UAV-written buffer as `COPY_SOURCE`.
  The `list`/`entries` reads need the UAV barrier (kept). Test 13 runs the whole chain with `VICTORY_D3D12_DEBUG=1` and
  must fail with the UAV-only version.
- **The log fetch is forced onto the drawing queue** for this stage (`queue = None` in `RelayFetch`): the same queue as the
  compare, where the state transitions are recorded. The copy-queue variant (`RELAY_COPY=1`) is left to a later stage and
  counted (GX-A6: cross-queue ordering is SILENT; the CPU-side flight wait today is what makes the existing piece fetch
  legal on the copy queue — not stretched here). The fallback piece fetch keeps today's copy-queue path untouched.
- LD-A2 / GX-A12 kept: the runs are UAV stores, the fetch is a copy on the same queue, `f` is signalled after them, and the
  CPU reads nothing before the wait (test 9).

### 2.4 The byte compare, flag-first (the cost refute's stage 0b, made the correctness base)

One dispatch per span, `ceil(pieces/256)` groups, thread layout as stage 1 (256 threads a piece, contiguous 256-byte
stripes). Per group (thread 0): the **group-level** empty test (§1.2). Then, per member slot: clip the piece by the slot,
walk `now` (C) against `staging` (H) at dwords, emit runs.

- **What changes from stage 1's shader:** the empty test is the group's, not the slot's; the clip is the overlapping form
  (§1.4); the slot record replaces the root-constant span table (small root signature: `now` t0, `staging` t1, slots t2,
  groups t3, log u0, entries u1, cursor u2); the run writer takes `log_at = InterlockedAdd(cursor, SLOT)` and writes
  `runs`/`dwords`/flags into `entries[slot]`.
- **What it still costs** (cost refute P1-2): every compared group launches and does thread 0's few dword reads (~6 k
  groups = ~0.003 ms of launch by the WAVE1 row, `MAX-WAVE1-CHECK.md`:78-86). This is the arm whose shop count the stage
  0b run measures; if it meets B2 (≤ 2.0 ms at the shop), T1 is not built.
- Nothing is applied here; the count and the apply read the same entries, so a count run measures the chain that applies.

### 2.5 The T1 form (optional, cost only): compatible with the union

If the shop count says the per-group form is too expensive, the compact pass + `ExecuteIndirect` of D1-DESIGN-2 §1 T1 is
added **without changing the entries**: one compact dispatch per copy reads the group table and, for each group with any
member flagged, appends every member's slot index to the list (one atomic per member), bumping the copy's args word; the
byte compare is the same shader, one indirect dispatch per copy with `group_count = args.x`. Two consequences carried here:
the compact pass is **per group** (so the union survives T1 — D1-DESIGN-2's per-slot version did not, which is P0-1); and
the args reset is at the check list's head (§2.3). `slots` is sized for the compared count either way (§2.1).

### 2.6 Smaller points the refutes raised, settled here

1. **The dword rule, stated plainly** (P2-1): the shader emits **dword** runs, so a one-byte difference becomes a 4-byte
   run; the apply is value-exact, not store-exact (LD-A13's direction). `d1_partial_dword_run_is_byte_exact` is retargeted
   to a **model** input (a 1-byte run), and the pipeline-level claim is "a neighbour byte the card did not change is never
   written" (test 12's clean-dword arm).
2. **`entries` is one buffer, mapped** (P2-2): §2.1's table is the only statement; the CPU's read is priced in §5.4.
3. **Two cursors** (P2-5): one, the plan's slice cursor in the entries header; `entries[].log_at` is the slot's own offset
   inside that slice. The arena releases at `card_done` (§2.2), the slice cursor at the next check list's head.
4. **T4's door** (P1-5): an entry's `piece` field would become `(piece, sub)` and `from/to` the sub-clip; the group key
   becomes (copy, piece, sub). Nothing else in this design assumes piece granularity, but T4 is not built here and its
   per-byte coverage test (P1-5) is its own gate.
5. **The heavy arm** (cost refute P0-1/P2-1): no stage-2 bar is measured at the heavy spot. It is a 0.3-0.4 fps streaming
   stall (2440-3498 ms frames, MEASURED 005948); the shop is the only bar.

---

## 3. Stage 2: the apply

### 3.1 Where it hooks (CODE)

| site | today | with `VICTORY_D1_LOG=apply` |
|---|---|---|
| `Host::card_back` (10859-11006) | collect flagged pieces (10882-10897), fetch, merge through `Shadow::card_merge` (10993 / 10976, wide path) | read the plan's entries; **apply the log**; fetch only the fallback pieces (today's loop, unchanged) |
| `Host::relay_card_back` (10290-10668) | collect pieces once per landing (`seen`, 10318-10395), fetch, land through `land_card` (10622) | per plan: apply the log; fetch only the fallback pieces (the same loop, keyed plan-first) |
| `Shadow::card_merge` (7249-7294) | merge a fetched piece | keep for fallback pieces; the log path uses `apply_log` (§3.4) |
| `Shadow::card_merge_relay` (7314-7371) | merge a fetched piece (land off) | keep for fallback pieces; `apply_log` when land is off |
| `Shadow::land_card` (7446-7526) | merge fetched pieces | keep for fallback pieces; `apply_log` when land is on |
| `CardWork::read_log` (3058-3122) | counts only | keeps the counts, hands the plan's entries to the apply (§3.2), **once per plan** |

The apply is **once per plan**: a new `log_applied: AtomicBool` beside `log_counted` (3717). `card_back` and
`relay_card_back` both see some plans (`card_log_read`, 10226-10231), so the same swap guards the apply.

### 3.2 What the CPU has, after the fence

Per plan: the mapped `entries` header (`cursor`) and the slot records; the fetched log bytes of `[slice, slice+cursor)`.
Each entry becomes a candidate:

```
Candidate { shadow, piece, from, to, log_at, runs, dwords, flags }   // from/to are the declared clip, copy offsets
```

Skipped classes, counted, exactly as today's fetch loop does (10380-10381, 10888-10889):
`r.picked` (compared, not landed — never applied); `!r.compared` (no slots/`differs`: the piece is fallback-fetched,
today's behaviour when the results area ran out, 9600); `land_never`/`attr_skipped` (the class policy: not fetched today,
therefore not applied — their ranges still close with the flight; P1-3's second half).

The flag semantics per entry: `NO_SLOT` and `overflow` (the slot could not hold its runs) and `runs == 0` (**empty:** the
card changed nothing in this slot's clip at this plan's compare — a positive statement, only sound with §1.2's union).

### 3.3 The rule: newest covering plan, byte by byte (the flight-capture rule, not the relay's `seen`)

The log is a **snapshot**: entry `(plan, slot)` holds the card's bytes at that plan's compare, and the plan's delta is
"where C differs from H at that time". Today's relay dedupes a piece across flights with `seen` (10318, 10383-10398) and
keeps the **oldest** — with live fetches that is harmless (the fetch is the newest card state); with snapshots it loses the
later flight (contract refute P1-4 / P0-3). Applying **every** plan oldest→newest is also wrong in one case: if a later
flight writes a byte back to the value the CPU side already had (C_{N+1} = H), that plan's delta is empty there, and the
older plan's run would be applied over it (test 5, "changed back").

**The supplier per byte is the newest plan in flight order whose declared clip covers that byte.** That is exactly the rule
`host/flight.rs` already encodes for capture slots (159-202: the newest capture of a piece stands; a later plan that found it
the same keeps the older capture, and the older `sent_as` filters the title bytes sent in between).

Implementation, per (copy, piece) in one landing batch, plans newest→oldest:

1. `claimed: Vec<(lo, hi)>` starts empty; for each plan's clip of the piece: the part of the clip **not already claimed**
   is this plan's to supply; add the whole clip to `claimed` (even where its log is empty — "the card had H's value here
   at this compare" is a claim too).
2. For the supplyable part, intersect with the plan's runs (each run clipped to the slot's own `[from,to)`), then cut by
   the **guard** (§3.5) with this plan's `sent_as`.
3. The surviving run parts of all plans for the piece form one parts list; a **single** `land::piece` call applies it (§3.4).
4. Counters: `superseded` (runs dropped by a newer clip), `claim_empty` (clips whose log was empty but which blocked an
   older plan), `guarded` (bytes cut by the guard).

**The cases the brief names:**
- *Two plans, one piece, both write different bytes*: the newer clip covers the whole piece, and its snapshot carries the
  older flight's writes too (the card's state is cumulative — the older write is in C_{N+1} where it still stands); the
  newer plan's runs then contain both bytes. **Both land, later last** (test 4). If the newer plan's log is missing
  (overflow/refusal), the fallback fetch lands the newest card state (test 7) — never the older plan alone.
- *A later plan declares only part of the piece*: bytes outside its clip stay with the older plan, which is their newest
  cover (test 14).
- *A plan with no slots for the piece* (`!r.compared`): it cannot claim; the fallback fetch covers the piece (§3.6).

### 3.4 The store, per site, and the H rule (P0-2, P2-4)

One `apply_log` per (plan, piece), called with the piece's parts:

- **Land on:** `land::piece(piece_base + off, now, data + lo, parts_relative_to_base, true, &mut notes, copy)` per run
  group — **one call a piece** with all parts relative to the piece base, so `piece_at`'s page walk and the beside/view
  logic run once a piece, not once a run (the per-run call would be ~20 k journal/`beside` decisions a frame — rejected
  on cost, not correctness). `now` is a per-worker scratch of the piece's length in which only the run bytes are written
  (the log's values); `land::piece` reads `now` only over `parts` (`for_pages`, land.rs 826-835), so the untouched scratch
  is never read. The lazy split runs first exactly as `land_card` does (`lazy.land(...)` on the piece, 7499-7512, then
  `land::piece` on the remainder) so the pages `crate::lazy` keeps ahead still take the card's bytes into the CPU side only.
- **Land off (relay):** the same parts through a splice mirroring `card_merge_relay`: read the title stretch
  (`read_into`), splice the card's bytes over the parts, `put_changed`; the title's bytes outside the parts are never read
  over a wider stretch (the LD-A15 window is unchanged, neither narrowed nor widened).
- **Sync site:** the shape of `card_merge` (splice + `put_changed`), guarded (§3.5).
- **H (the CPU side = `Card::staging`, what `Shadow::data` maps, shadow.rs 345):** the merge updates it at the applied
  positions (`merge_piece`'s `*h = ...`, 1586; `safecopy::merge`'s `held` write) — exactly today's relay merge.
  **The dirty mark is the site's rule, not the apply's:**
  - **dirty iff the range's compare ran mode 1** (the hash was not stored). Mode 1 is the sync path (`flown == false`,
    9917); mode 2 is the relay's (`flown && !picked`) and lazy ranges. At the sync site, `card_changed` over the applied
    parts (today `card_merge` dirties the whole differing stretch, 7292) so the next send rehashes them; at the relay/land
    sites **no** `card_changed` — sending those bytes up could undo a later flight's card write (the doc's own warning,
    7301-7304), and the stored hash keeps the next compare clean.
  - The rule is carried as a `CardPlan` field (`hash_stored`, set from `flown` at record, 9917), so the apply never infers
    it from the site. Test 6 must fail if either site gets the other rule.
- **Bookkeeping per piece, as `land_card` does it:** `note_landing(lo, hi)` when anything was put (7517-7519),
  `walls_merged`, `notes.flush()` at the job's end (10634), and the flight closes its declared ranges through
  `copy_back_done` **after** the apply (10735-10738), so the pending ranges stay closed to refreshes while it runs.

### 3.5 The guard: `plan.sent_as`, never the landing's fetch order (P0-2)

`SentRuns::near(number)` adds what sends **after** `number` took (shadow.rs 1055-1061). The log frozen at a flight's
compare holds the card side **at that compare**; the number that describes it is the send order the flight ran behind,
`plan.sent_as` (taken with the queue order at record, host.rs 9484-9498, stored at 3704-3705). The landing's fetch order
(`after`) describes a **live** fetch, and is right only for the fallback piece fetch. Sequence that the refute gives and
test 2 plants: flight N's log is C_N vs H_N at `sent_as = n`; the title writes `x` in N's declared span with value `v`
and a later submission sends it (`s > n`), emptying `dirty`; the landing applies with `near(m ≥ s)` and `x` survives —
**with** `near(n)` it does not.

So: `skip = dirty ∪ sent.near(plan.sent_as)` — built once per **plan** per copy (the `dirty` and `sent` locks taken once
each, as `land_card` does at 7454-7460), not once per piece. With relay off, `sent` is never noted (`card_dirty`'s
`if relay()`, 1089-1093), so the guard is `dirty` alone — strictly more than today's `card_merge`, which guards nothing.

### 3.6 Fallbacks: nothing may be silently lost (P1-3)

A piece is **fallback-fetched** (today's live fetch, today's merge, the landing's `after` guard) when any covering plan
cannot supply its clip: `NO_SLOT`, `overflow`, `!compared`, the **log fetch refused** (the `fetchmem` refusal,
10504-10518), or the copy is not in the card's memory. A piece with a fallback drops **all** plans' entries (the live fetch
is newer than every snapshot) — counted `superseded_by_fetch`.

- The fallback fetch keeps today's dedupe (`seen`, 10383-10395) and its `land::Had` skip (`VICTORY_LAND_SKIP=1`,
  10385-10391): across plans in one landing the live fetch is idempotent and newest, so the dedupe is correct here.
  **The log path does not go through either** (P1-4): each plan's snapshot applies once, in flight order, and `Had` — a
  *fetch* dedupe across landings — would drop a later plan's runs exactly like `seen`.
- `land_never`/`attr_skipped`: not applied and not fetched, as today (§3.2).
- If the fallback **piece fetch itself** is refused, that is today's counted skip (`fetchmem::skipped`, 10512); D1 adds no
  new form of it. The must-fail is the log-refusal → piece-fetch hop (test 7), which is the new risk.
- Counters per frame: `fallback_no_slot`, `fallback_overflow`, `fallback_not_compared`, `fallback_log_refused`,
  `fallback_piece_refused`, `superseded_by_fetch`, `fallback_bytes` — beside the applied bytes, so a run says how much of
  the landing took each path.

### 3.7 Threading and order (P1-4, P1-6)

The relay lands jobs on several threads (`land::each`/`land::jobs`, 10601-10636). After §3.3's precedence, **each
(copy, piece) has exactly one supplier** (a log part list or a live fetch), so the existing job split — pieces of one copy
in one job, jobs split where a 64 KiB block begins (`land::jobs`, 506-519) — stays disjoint and the later plan cannot be
applied before the older one that supplies a different byte of the same piece: the plan order is inside the piece's single
parts list. Test 4 runs both plans in one `land::each` batch on two threads.

**GX-A6's ordinal count is in this stage, not after it** (P1-6): per piece, the plan ordinals of the suppliers (log and
fetch) against the last applied ordinal; a landing that sees a lower ordinal after a higher one increments `inversions` and
prints it. It must read 0 across the stage-2 run. (The console is SILENT on completion order; this is our own order, proven
by the code path, counted because it is load-bearing.)

---

## 4. Contract map

Console question first, unchanged: the kit gives one copy of graphics memory in one address space; a GPU store changes the
title's bytes in place; a release that carries cache operations performs them before it stores its value (LD-A1, LD-A2).
Everything D1 does is the layer standing in for that on a PC (CP-A14); the log, entries, slots and groups are ours, and the
only title-visible rule is which title bytes get stored and by whom.

| Rule | What stage 2 does | Kept / SILENT / unproven | Test that must fail if broken |
|---|---|---|---|
| **LD-A1** (GUARANTEE) one copy, in place; bytes the GPU never stored keep the CPU's | the log holds only dwords where C ≠ H at the compare (plus the overlapping-dword ends of §1.4, themselves C ≠ H); the store writes only differing dwords (`put_changed`/`safecopy::merge`); a byte the card did not change is never written | **KEPT** | 12: a clean dword inside a flagged piece is not stored; delete the C≠H filter → the clean dword is overwritten |
| **LD-A13** (GUARANTEE) the unit is the dword; a raw store's alignment is not promised | runs are dword-granular; a partial dword stores byte by byte without touching its neighbours; the clip overlaps the declared ends so a store at an unaligned end is not dropped | **KEPT (value-exact, not store-exact)** | 8: declared `[0,6)`, card store at 4 → bytes 4-5 land; the inward clip fails it |
| **LD-A14** (SILENT) narrow writers: neighbour bytes are not promised | we reproduce what the compare saw byte for byte; nothing wider is stored | **SILENT; counted** (partial-dword runs printed) | 12's neighbour arm |
| **LD-A16 / CP-A25** (REF / LIMIT) nothing versions memory for an older list; a later title write is the layer's to keep (our title-wins rule is stricter than the console) | the guard cuts every run by `dirty ∪ SentRuns::near(plan.sent_as)`; the log's C and the guard describe the same moment | **KEPT (stricter than KIT)** | 2: a title byte sent after the flight's compare survives; the landing's fetch order fails it |
| **CP-A25** (LIMIT) bytes written before the submit are what it reads | the take is unchanged; H is the CPU side that was sent; the compare reads it | **KEPT** | `contract_cp_25_write_before_submit` unchanged, must still pass |
| **LD-A2** (GUARANTEE) a release performs its cache operations before its value | UAV barrier → the log fetch's `CopyBufferRegion` on the same queue → `Signal f` → wait; the CPU reads entries only after the wait | **KEPT** | 9: hold `f`; entries and log untouched, nothing applied |
| **GX-A12** (GUARANTEE) a wait ends only at the value | the same | **KEPT** | the existing fence tests |
| **WT-A1** (GUARANTEE) a title store never faults, never waits | **untouched**: the GPU writes only log/entries/args; every title byte is stored by the CPU through `land::piece`/`put_changed`; no protection, no guard, no title-thread wait | — | the existing WT tests |
| **CP-A14** (REF) every copy of ours is a layer artefact | log/entries/slots/groups are ours; nothing in title memory | **SILENT** | — |
| **GX-A6** (SILENT) completion order on one queue is not stated | the apply rests on **our** flight order, not on GPU completion order; the log fetch is forced onto the draw queue (no cross-queue state); the ordinal count proves the order | **SILENT; counted** (inversions) | 4 and the ordinal count |
| **MEM-A26 / LD-A11** (GUARANTEE) CPU reads of write-back memory are legal, slow | entries and the cursor are read from mapped write-back memory after the fence; the log bytes come by copy, never by a mapped read (0.37 GB/s, rejected in D1-DESIGN-2 T5) | **SILENT; counted** (entries' read time in the split) | — |
| **D3D12 states** (SPEC, PC API) a shader-written argument buffer is `INDIRECT_ARGUMENT`; a UAV-written copy source is `COPY_SOURCE` | §2.3's three edges | **SPEC, not console** | 13 under `VICTORY_D3D12_DEBUG=1`; the UAV-only build fails |
| **LD-A7** (GUARANTEE) a value is shown only after its landing | the landing is the fetch's fence value; the compare's value is never shown | **KEPT** | the existing fence tests |

---

## 5. Must-fail tests

Each names the failing build; a zero without one proves nothing. Model/unit tests run without the card unless said.

1. **`d1_union_applies_a_clean_sibling_span`** (P0-1): one copy, one plan, spans A `[0, 4 KiB)` and B `[32 KiB, 36 KiB)` of
   one piece; relay mode (the hash is stored after A); the card changed one byte in each. Both bytes must land. A build
   whose list/early-out is per slot (stage 1's) applies A only and **fails on B's byte**. Positive control: A flagged in
   both builds; a second arm forces A's group ahead of B's (the batched race) and must pass.
2. **`d1_a_title_byte_sent_after_the_flights_compare_survives`** (P0-2): two sends, one plan; the title writes `x` in the
   declared span after the plan's compare and sends it; the landing keeps the title's byte. Guarding with the landing's
   fetch order **fails**.
3. **`d1_a_plan_with_no_dirty_range_still_resets_and_dispatches`** (P0-3): a plan with two declared spans, **empty dirty**,
   three flagged pieces; the cursor/args read 0 at the compact pass's start and the byte compare dispatches for all three
   (T1: `args.x = 3`). Recording the reset only in the sync list **fails** (0 groups) — the positive control test 8 lacked.
   The count line must print the empty-dirty plans and their groups so a live run shows it.
4. **`d1_two_plans_one_piece_both_writes_land`** (P1-4, the relay `seen`): flights N and N+1 both declare the same piece;
   N writes byte `a`, N+1 writes byte `b` (the card holds both); both plans in one landing, one `land::each` batch on two
   threads: both bytes land, `b` last. The relay's `seen` (oldest wins) **fails** on `b`; a build that parallelises
   without §3.3's precedence fails as an inversion.
5. **`d1_a_newer_plan_without_a_delta_suppresses_the_older_plans_run`** (the changed-back case): N writes `x = v`, N+1
   writes `x` back to H; N+1's log is empty at `x`; the title must keep H. Applying every plan oldest→newest **fails**
   (the title holds `v`). Positive control: with N+1 still holding `v`, the newer plan's own run applies it.
6. **`d1_h_is_dirtied_only_when_the_hash_was_not_stored`** (P0-2/P2-4): a mode-2 plan (relay) applied at the land site leaves
   `Card::dirty` unchanged; a mode-1 plan (sync) applied has its applied parts in `dirty`. Dirtying at both sites **fails**
   the first; at neither **fails** the second.
7. **`d1_refused_log_fetch_falls_back_to_the_piece_fetch`** (P1-3): a model fetch that refuses the log once; the piece's
   bytes must land in the same landing through the piece fetch, and `fallback_log_refused` must count it. Dropping the
   fallback **fails** (the piece is closed with nothing stored).
8. **`d1_unaligned_declared_end_lands_its_declared_bytes`** (P1-2): declared `[0,6)`, card store at 4; bytes 4-5 land,
   byte 6 does not. The inward dword clip **fails**.
9. **`d1_nothing_is_read_or_applied_before_the_value`** (LD-A2/GX-A12): hold the plan's fence; entries, cursor and title
   memory are unchanged; moving the read before `WaitForSingleObject` **fails**.
10. **`nothing_is_dispatched_or_applied_when_the_switch_is_off`**: with `VICTORY_D1_LOG` unset, dispatch counts, entries,
    cursor, `dirty` and title bytes are unchanged; removing the `on()` guards **fails**.
11. **`d1_a_piece_is_never_applied_and_fetched`**: a piece that falls back is not also applied from a log (its title bytes
    equal the live fetch's), and its log entries count as `superseded_by_fetch`. A build that applies then fetches
    **fails** if the fetch is stale or the apply double-counts.
12. **`warp_d1_compare_log_apply_round_trip`**: a planted difference in a piece → the card's runs → the CPU reference
    formula applies them → title == the card side byte for byte; a clean dword inside the piece is unchanged (LD-A1);
    comparing against `hashes` instead of `staging` **fails**.
13. **`d1_fused_pass_states_and_barriers`** (P1-1): the whole chain under `VICTORY_D3D12_DEBUG=1`; the UAV-only version
    **fails** the debug layer on the argument buffer or the copy source.
14. **`d1_newest_cover_splits_at_the_declared_clip`**: the newer plan declares `[0, 32 KiB)` of a piece, the older
    `[0, 64 KiB)`; the card changed bytes in both regions; the byte at 48 KiB (older only) lands, the overlap follows the
    newer. Claiming the whole piece for the newer plan **fails** the 48 KiB byte; claiming only the newer's runs **fails**
    the changed-back case in the overlap.
15. **`d1_land_never_and_attr_skipped_stay_as_today`**: those pieces are neither applied nor fetched, their ranges still
    close, and the classes are counted. Applying them **fails** against the policy.
16. **`d1_ordinal_count_sees_an_inversion`**: a model landing with plan N+1's piece applied before N's increments
    `inversions`; the correct order reads 0. A counter that cannot move **fails** (planted inversion, positive control).

---

## 6. Gates and the stage-2 go/no-go

Nothing is built before the refutes answer every P0/P1 here with its test. Then, in order, one commit each, off =
byte-identical, reviewed by someone other than the author, MAX reads the diff (CONDUCTOR steps 5-6).

| gate | what must hold before the next | measured how (pre-registered) |
|---|---|---|
| **G0a** | the split of today's pass: `StoreFirst − FlagFirst` = the byte work; `StoreFirst − Probe` = the rest. Shop, not heavy (cost refute P0-1). Prints frame ms and draws per arm. | one shop count run, the stage-0a/0b exe, `VICTORY_D1_LOG=probe` and the flag-first arm, interleaved |
| **G0b** | the flag-first arm's own price: frame ms off vs `count` at matched draws, ABAB ×4, CI excludes 0 | the same run's arms; if the arm meets B2 the T1 fusion is not built |
| **G1b** | shop count run: card pass ≤ **2.0 ms**; **no-slot + overflow ≤ 0.1 %** of flagged; the empty-flagged split prints **0 clean-sibling** cases; plans with no slice printed; empty-dirty plans dispatch > 0 groups; `COMPARED_BYTES` printed (B4) | the stage-1b exe, shop, 256 lists, `WC_NO_BACK=2`, `UNIFIED_BACK=0`, `CARD_STEPS=2` |
| **G2 (GO/NO-GO)** | **frame ms at matched draws**: `VICTORY_D1_LOG=apply` vs unset, ABAB ×4, first arm off, shop, CI excludes 0, **≥ 2.0 ms lower**. Diagnostics printed beside it and not the bar: landing wall **−3.0 ms** (today 5.0-5.5, beside2 232227), log fetch ≤ 0.4 ms, apply ≤ 1.5 ms, applied bytes ≈ the count's ~1.06 MB, guarded runs, inversions = 0, fallbacks' shares | the stage-2 exe; recorder on, GAME-LOCK, saves backed up, 10 min a phase |
| **stop lines** | card pass missed twice at the shop ⇒ D1 stops (T1/T2 do not rescue a pass that costs what it saves); B4 missed and T4's gate failed ⇒ stop; apply > 1.5 ms after one fix round ⇒ stop; any inversion or any clean-sibling empty in the apply stage ⇒ **stop immediately** (a correctness signal, not a cost one) | — |

**Honest numbers the bar is set on** (cost refute, carried unchanged): card pass **1.1-2.3 ms, expected ~1.6**, never measured
at the shop; net on the landing wall **+1.2 to +3.0 ms** by D1-DESIGN-2 §8's own rows; **frame prize 0 to +2.5 ms** (the
transfer from landing wall to frame is ≤ 100 %: `WC_NO_BACK=2` removed ~24.5 MB of copy-back and bought ~3 ms). The apply
adds **0.5-1.5 ms** (GUESS: ~450 `land::piece` calls + ~20 k runs + 29 kB of entry reads + a 1.2 MB fetch at the MEASURED
0.09-0.1 ms/MB = 0.11-0.12 ms plus one round trip). **A design that nets +0 frame ms does not pass**, whatever the landing
wall does — G2 is the frame line's number at matched draws, not the relay thread's time.

---

## 7. Cost, projected (labelled)

| part | today (MEASURED, shop 234708) | with stage 2 | basis |
|---|---|---|---|
| pieces fetched | 21.0-21.7 MB, 452-473 pieces, 2.03-2.24 ms | 1.15-1.26 MB, one range a plan, ~0.12-0.15 ms + a round trip = 0.2-0.4 | MEASURED rate, DERIVED |
| merge walk | 14.4-14.8 thread-ms a frame | ~450 pieces × one `land::piece` over their run parts; ~1.06 MB stored | DERIVED from the count; apply 0.5-1.5 GUESS |
| compared slots' runs | — | ~20.6 k runs, ~247-274 k dwords logged (same as today's fetch on bytes) | MEASURED 005948 |
| entries/slots CPU | — | 146 kB of stores + a copy, printed; < 0.1 ms else the one-dispatch variant returns | DERIVED (cost refute P2-5) |
| card pass | 2.665-4.689 at the heavy stall (invalid as a shop base) | 1.1-2.3 at the shop, expected ~1.6, **to be measured (G0b/G1b)** | cost refute |
| **landing wall** | 5.0-5.5 production | **GUESS +1.2 to +3.0 lower** | D1-DESIGN-2 §8 rows |
| **frame ms** | 32-34 at the shop | **unproven: 0 to +2.5** | G2 decides |

Not priced: the entries' readback cache misses across the plan slices (~29 kB, GUESS < 0.05 ms); the arena's worst case (a
cutscene with every declared piece flagged: the slice caps it, `NO_SLOT` counts it, the fallback is today's fetch).

---

## 8. Questions this design hands to its two refuters (CONDUCTOR step 3)

1. **Contract / data loss.** With the newest-cover rule (§3.3), is there any sequence where a byte the card holds is not
   applied, or a byte it reverted is applied? Consider H changing between compares (`H` is the CPU side; landings and
   refreshes move it) and the guard's `dirty ∪ near(sent_as)` under that change. Does the union (§1.2) cover the `lazy`
   sweep and the picked ranges' pieces? Can a piece be claimed by a newer plan whose clip the piece only partly lies in?
2. **Data loss / coverage.** Is "one `land::piece` per (plan, piece) with all parts" equivalent to the per-piece merge for
   the lazy split, `land_never`/`attr_skipped`, and unmapped title memory? Where is the coverage control that every declared
   piece of every compared range is either applied or fetched (the P0-1 "marked landed" hole)?
3. **Cost / evidence.** Is the flag-first arm's per-group empty test (~6 k groups) cheap enough to keep the apply, and does
   one `land::piece` a piece with sparse parts beat per-run calls as this says? Is the entries' mapped read really < 0.05
   ms, and the upload tables < 0.1 ms on the submitting thread?
4. **Tests.** Can test 3 be green with the reset in the sync list (empty dirty)? Can test 4 pass with `seen` kept if the
   newer plan happens to be collected first? Can test 5 pass with oldest→newest application when H moved? Where is the
   positive control for the ordinal count?

---

## 9. Not checked

No build, no run, no card test, no WARP run. The card pass at the shop, the apply's ms, the entries' readback, the
flag-first arm's price, the arena's worst case: all unmeasured. The state-transition wording is from the offline spec mirror
and the project's own idiom, not from a debug-layer run. T4 is excluded and its door (§2.6.4) is one line, unproven. The
two refutes have not run on this text.