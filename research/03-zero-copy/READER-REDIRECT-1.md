# READER-REDIRECT-1: the readers of title memory, and how each reaches the PC side

Design sub-agent, 2026-12-02. Documents only: no build, no run, no cargo, no commit, no push, no subagents.

Tree: `build-ringbook`, branch `max/ringbook`, head `c620c3311` (WC_BAR second arm). Paths below are in that
tree; `gpu` = `crates/victory-gpu/src`, `hle` = `crates/victory-hle/src/modules`.

Sources, in the required order. Graphify-code: `docs/graph/src-current` (21246 nodes; snapshot, so every line
was checked in the worktree). Graphify-kit: `[kit-dir:29a184b6]` (used; the kit has no page on host
reads of title memory, see section 8). Contracts: `docs/contracts/` (CP, LD, MEM, WT, GX). Code: the reader
sites in section 1. Logs: run `20261202-134817` (size arm on), run `20261202-135310` (size arm off), both
`rel045-dev2-check/substrate/bvh-runs`. Notes: MAX-ZEROCOPY-STATUS, WC-BAR-SECOND-ARM-1, READ-CENSUS-1,
GPU-UPLOAD-CANARY-1, HOMES-2, READCOUNT-1, and the reference doc "Memory at the source" (Way 1 step 3).
Exa: NOT connected, so not used; nothing here needed a web source (host behaviour only).

Labels: CODE (read in the tree), MEASURED (a log or a recorded test), DERIVED (arithmetic on MEASURED),
KIT (a contract rule, cited by id), DESIGN, GUESS. Limitations carry H_Lim / I_Lim / U_Lim (CLAUDE.md rule).

---

## 0. Verdict, and two corrections to the brief's premise

**Verdict: build the count first (R0), then the producer exemption (R1), then the per-piece gate (R2).
R0 is cheap and decides the size of the prize; R1 is the change that most likely unlocks the refused copies;
R2 is the one that is contract-grounded. The "keep a PC shadow for placed buffers" option is rejected: it buys
nothing and it costs memory.**

The brief asks for readers that "read a placed CPU-mapped card mapping" to be redirected to "the PC copy".
Two facts in the code contradict that shape, and the design has to start from them.

**(C1) The second arm placed 2,972 copies, 323 MB, in run 134817. It did not place 0.** MEASURED, the final
copy line of `20261202-134817`:

```
2972 copies placed in CPU-mapped card memory (323 MB), 64 of them through the size arm
(VICTORY_WC_BAR_MIN_KB=256); turned down: 377 shader-written (below the arm),
85 not wholly write-combined, 0 over the caps or the budget, 0 refused by the card,
54 our translation reads it, 0 the read census blind
```

So 2,908 placements are the non-UAV first arm (no census gate at all, `shadow.rs:1936`), and the size arm
accounts for 64 placed and 54 refused. The board line of 13:5x ("placed 0") is wrong for this run; it matches
only the first seconds of the log (`0 copies placed`, before the first buffers are made). Everything below is
about those 118 size-arm copies, not about 3,000.

**(C2) Nothing of ours reads a placed copy's mapping.** A placed copy is made with `card: None` and
`data` = the CPU mapping of card memory (`wc_mapped_buffer`, `shadow.rs:2114-2133`; `Shadow::new` sets
`card: None`, `shadow.rs:6221`). Every path that reads the copy's CPU side asks `card` first:

- `card_data()` (`shadow.rs:8463`) is used only by `host::send::prepare` (`host/send.rs:802, 845`), and a
  copy with `card: None` never enters the send: it has no card side and no dirty list (`card_changed`,
  `shadow.rs:8238`, pushes into `card.dirty`).
- `card_held` (`shadow.rs:8469`), the compare (`shadow.rs:8679, 8753`), `take_now`'s word compare
  (`shadow.rs:8092-8101`), the landing/relay and `upcheck` all return early or are unreachable with
  `card: None`. The size arm's `wc_bar_uav` branch skips snapshot, compare and landing outright
  (`gpu_writes`, `shadow.rs:6270-6273`).

The `read_census` refusal is therefore not about a bus read of the mapping. It is about reads of **title
memory at the copy's title address** (`[start, start+len)`), which stay in PC memory after placement. The
ground the second arm carries (WC_NO_BACK: what shaders write stays on the card, so title memory keeps the
title's bytes) makes such a read a *staleness* risk, not a *speed* risk: the reader may get bytes the card has
since overwritten. READ-CENSUS-REVIEW-1's "the census cannot see reads of the placed copy" says the same from
the other side: there is no record hook on the mapping because no path of ours reads it (CODE).

So the "redirect" this lever needs is not "read a PC copy instead of the mapping". It is three things:

1. stop counting the reads that *produce* the copy (the refresh) as if they consumed it;
2. scope the remaining gate to the pages where a consumer can actually be stale (GPU-RO pieces cannot be
   stored by the GPU at all, KIT LD-A12/MEM-A29; WC pieces only where the card may write);
3. instrument the readers that are invisible today, so a per-page gate is not blind.

A PC shadow of the placed bytes is option (a) of the brief and is rejected in section 2.6: title memory
already *is* the PC side of the copy's CPU-written bytes, so a second PC copy costs memory and a store per
byte and changes neither correctness nor speed.

DERIVED, the census in the same run: in-game it reads 24,529-30,722 times a frame for 99.9-115.6 MB (peak
316 MB while loading). The refresh alone reads 53.6-54.6 MB a frame (`copies ... 54.6 MB`) and textures
21.0-21.6 MB; at the refresh's 4 KiB page granularity that is ~13.6k of the ~25k read calls. So most of the
~100 MB the census reports is our own copy path, not independent translation. This is what R0 measures
exactly.

---

## 1. The per-class list of our readers of title memory

Four groups: **P** producer reads (they build the copy; they never consume it), **C** consumer reads (the data
is used as GPU input or as an answer), **X** readers the census cannot see, and **M** readers of a copy's CPU
side (the mapping once placed). "Blocks" is what the census gate at `shadow.rs:1930-1946` sees today.

| # | Class | Site (this tree) | What it reads | Kind | Blocks today |
|---|---|---|---|---|---|
| P1 | refresh (title into the copy) | `shadow.rs:8175` `copy_now`; `:8171` upcheck branch; `:8111` `take_now` per 4 KiB page; `:8033` `take_landed_in`; `:8100` `copy` | title pages the copy does not hold yet | produce | yes (dominant MB) |
| P2 | send / prep_copy | `host/send.rs:802, 845` (`card_data`) | the copy's CPU side, never title | produce | no (no `read_into`) |
| P3 | compare / snapshot | `shadow.rs:8679, 8753`, `card_held :8469`, `upcheck` `host/upcheck.rs:606` | the copy's CPU side and title, for declared writes | produce | yes (title half) |
| P4 | landing / merge | `texback.rs:446` (title kept bytes), `land`'s merge through `read_into`; `memory.rs:581, 695` (arena merge) | title bytes to merge card results | produce | yes |
| P5 | CPU-run copies | `copykeep.rs:599`; `host/place.rs:243` and `:255` (verify after a title write); `host/card_steps.rs:339, 1087, 1656, 1722`; `inplace.rs:1398` | title source of a copy we run ourselves | produce | yes |
| C1 | descriptor translation and the descriptor mirror | `descriptor.rs:574` (changed pages of a descriptor heap, `SYNC_PAGES = 8`); `descriptor/host.rs:1862, 4705, 5564-5577, 6470`; `deser.rs:63, 71`; `pipeline.rs:1145, 1154`; `resource.rs:2832` | the title's descriptor records and root data | consume | yes |
| C2 | draw constants, bake records, indirect args | `draw.rs:3323, 3332, 4656, 6455`; `indirect.rs:2440` | constants and indirect arguments the card will read | consume | yes |
| C3 | list and queue | `list.rs:2457` (list header words); `queue.rs:693-752` (present/barrier parameters) | command data before it is translated | consume | yes |
| C4 | textures | `texture.rs:1049, 1478, 1627` (`Staging`), `:1935` (settled byte), `:497, 1054, 1412, 1543, 1776`; `texback.rs:446` | the title's texture memory | consume | yes |
| C5 | by-address arena, upload-block names | `memory.rs:476, 607, 1166` (arena headers); `memory.rs:767` `named_in_upload` (plain loads over an upload block) | arena and upload-block words | consume | `:476/607/1166` yes; `:767` NO (plain loads) |
| C6 | probe/check paths | `book.rs:297`, `stretchroute.rs:473`, `device.rs:386`, `host/place.rs:255` | title words for a check or a hash | consume | yes |
| X1 | lazy page fill | `lazy.rs:552` (`safecopy::copy`) | a title page against the held page | consume | NO |
| X2 | in-place compares | `inplace.rs:954` `same` | title bytes against ours | consume | NO |
| X3 | write-site compares | `titlewrite.rs:262` and the same closure at 282/300 | the title's next bytes | consume | NO |
| X4 | memory word scans | `memory.rs:767` (also listed C5) | upload-block words | consume | NO |
| X5 | DirectStorage | `hle/dstorage.rs:2069, 2196` (`read_into`), and the decoder's plain loads of a borrowed source | a request's source | consume | partially (the two `read_into` sites) |
| M1 | copy-side readers (mapping if placed) | `card_data` (`:8463`), `card_held` (`:8469`), compare (`:8679`), `take_now` (`:8092`), land/relay, `upcheck` | the copy's CPU side | neither | n/a: all need `card.is_some()`, and a placed copy has none |

Which of these actually fall inside a WC upload copy's title range: **P1** by construction (every dirty page),
**C1** wherever a descriptor heap lies in WC memory (KIT CP-A13 says GPU-visible descriptor heaps *are*
WC memory the title writes), **C5/X4** on the upload block, **C4** on streamed WC textures, and **P4/P5** on
the title sources of copies. The 54 refusals must come from C1, C4, C5 or P4/P5 of *another, overlapping*
copy, because a copy's own P1 reads all happen after its decision (the decision is at first creation,
`shadow.rs:10476-10512`; a shadow is created once and reused, `:10430-10437`). Which of them it is, is not
knowable from today's census: R0 answers it.

---

## 2. The way to the PC side, per class, with cost and lock order

### 2.1 P1, P4, P5 (producer reads): exempt by tag, never redirected

The "PC side" of these reads *is* title memory; the refresh exists to move it into the copy. There is no other
copy to read. So the fix is not a redirect but a **reader tag**: the census records *who* read, and the gate
ignores the producer kinds.

- Shape: a thread-local kind (`crate::readcensus::Kind`, about 10 values) set around each entry point's call
  site, the same pattern READCOUNT-1's C4 proposes. `record` takes `(at, len, kind)`; the page map keeps a
  small per-page kind mask only for pages a consumer read (producer-only pages cost one relaxed flag), so the
  memory of the census does not grow with the refresh's page churn.
- Cost: one thread-local write and read per `read_into`/`copy_mapped` call; no lock change. `record` already
  takes the watched-ranges read lock and the pages lock in that order (`readcensus.rs:74-127`), and the kind
  is a leaf value, so the order is unchanged.
- Why it is safe: a producer read never feeds the GPU; it only writes the copy. A consumer read is the only
  read that can carry stale bytes into what the card does.
- Residual: P3 reads title memory for the declared-write compare; it is a producer for the merge but its
  *result* (the diff) is used to land. It must stay a consumer kind when the landing direction is "card to
  title" (P4's merge reads title for the same reason). Tagging them produce is still right: they read title
  memory as the CPU-side truth, never as card-written bytes, and the merge is the place where card bytes are
  written *in*, not read out. Named as a P1 residual for the refuter.

### 2.2 C1, C2, C3 (translation): scope the gate by contract, not by another copy

On the console the descriptor heap is WC memory the title writes with plain stores, and CPU reads of it are
legal and slow (KIT CP-A13, MEM-A26, LD-A11). The title's own reads of it return the bytes; ours do too. The
only page class where a read can be stale is a page the GPU stores into, and the contract says where that is
possible: a GPU-RO protection means the memory is read-only on the GPU and a conforming title has no GPU store
there (KIT MEM-A29, LD-A12). So:

- **Per piece, not per copy.** `memclass::pieces(start, len)` already returns `(a, b, class)` with `GPU_RO`
  and `WC` (`memclass.rs:67, 69, 263`), and `home::wanted` already uses it (`home.rs:103-116`). A `GPU_RO`
  piece needs no read check at all: no consumer read there can be stale, by contract. A `WC` piece needs the
  census.
- **Per page, for the WC pieces.** The census already records 4 KiB pages (`readcensus.rs:113-127`); the gate
  becomes `census_read` per WC piece instead of over the whole copy. Placement that passes for some pieces and
  not others is a split: the passing WC pieces and every GPU_RO piece place (the existing first arm already
  places non-UAV copies whole, so this only extends the second arm's reach, it does not change the first arm).
- Cost: the pieces list is already computed in `home`; the census call is one pages-lock read over the
  piece's pages; the lock order is the one `home::wanted` takes today (buffers table -> pages/cover). For a
  split, the Shadow keeps a fixed page-run list, so the refresh routes per run (mapping store or PC copy) with
  no new lock; the send skips placed runs (it already skips `card: None` copies, so the run filter is local).
- Speed: a read of a GPU-RO piece is a read of PC memory; nothing changes for the reader. This is why the
  answer to "read the PC side instead" for C1-C3 is "it already does; the gate is what must change".
- Limit: for a `WC` piece the card may write and a consumer read there is exposed. That is the 2.4 / R3 case.

### 2.3 C4 (textures): a class rule, then the same piece gate

Texture memory is GPU-RO for the classes our translation reads (KIT LD-A12: the GPU must not store there), so
the piece rule of 2.2 covers it: those pieces place without a read check, and no redirect is needed. The
residual is the in-place refresh's direct slice and `texture.rs:1935`'s settled byte, which are **X-class**
(not instrumented) and must be either instrumented in R0b or kept out of placement by leaving the texture
ranges unplaced (the current behaviour).

### 2.4 C5, C6, X1-X5 (arena, probes, blind readers): instrument first, then piece gate

`memory.rs:767` (`named_in_upload`) reads an upload block with plain loads; `lazy.rs:552`, `inplace.rs:954`,
`titlewrite.rs:262`, and the DirectStorage decoder are the same shape. They are invisible to the census, so a
per-page "no read" answer over their ranges would be a lie.

- R0b adds a tag and a `record` at the four cheap sites (`memory.rs:767`, `lazy.rs:552`, `inplace.rs:954`,
  `titlewrite.rs:262`) and at the DirectStorage borrowed source. Cost: one call each; the lazy and inplace
  sites are on fault paths, so the tag is set by the caller, never inside the handler's lock.
- Until they are instrumented, their ranges must be treated as read: placement refused where the census is
  blind, which is what the gate already does (`Census::Blind` -> reason 5, `shadow.rs:1969`). That is the
  fail-closed direction and needs no new code.

### 2.5 M1 (copy-side readers): a guard, not a redirect

Every M1 path already requires `card.is_some()`. For a placed copy that is `None`, so they are unreachable.
The design keeps that as an invariant with a test (section 4, must-fail 5), and refuses placement wherever a
path that *does* read the copy's CPU side unconditionally is switched on: `VICTORY_UPCHECK` and
`VICTORY_FETCH_CHECK` (`host/upcheck.rs`) read the copy's bytes; with them on, the second arm must refuse
(reason 6, new). Cost: one env look at the decision, already read once elsewhere.

### 2.6 The three "read the PC side" options the brief names, judged

| Option | What it would be | Cost | Verdict |
|---|---|---|---|
| keep a PC shadow for placed buffers | a second PC copy of the placed bytes, written by the refresh next to the mapping store | +the placed MB in PC memory (323 MB today, up to the 1 GiB WC cap); +1 store per refreshed byte (the refresh does 54 MB/frame); no correctness gain (title memory already holds the CPU-written bytes) | reject |
| read via a staging copy | map read the 4-64 KiB range, copy to PC, parse there | 294 us per 4 KiB page of mapping (MEASURED, READCOUNT-1), so 13.6k pages a frame = about 4 s; only viable for a handful of pages | reject for volume; keep for one descriptor page if ever needed |
| reorder so the read happens before placement | place after the first read | the reads recur every frame; the decision is once per shadow; ordering buys the first frame only | reject |

The one place a PC copy is genuinely needed is a consumer that must see bytes the card wrote: those bytes
exist only on the card after a declared write. The PC side then needs a land (card to PC), which is exactly
the compare and land the WC_NO_BACK ground removes. Section 3 keeps those pages unplaced instead.

---

## 3. What cannot be redirected, and stays unplaced

1. **P1 (the refresh's read of title memory).** It is the copy's production; there is no PC side other than
   the one it reads. It cannot be redirected; it must be exempted by tag. If it is not exempted, every copied
   buffer is refused forever (R1 exists for this). Class: I_Lim (our census design), not H_Lim.
2. **A consumer read of a `WC` page the card wrote, with no land.** The current bytes exist only on the card;
   a CPU read of the mapping costs 294 us a 4 KiB page (MEASURED, READCOUNT-1), which is H_Lim for any
   volume, and a land costs the compare and fetch the ground removes (I_Lim). These pages stay unplaced,
   fail-closed. R3 (section 4) is the only way past it, and it needs the user's sign-off because it accepts
   the same LD-A1 break the title itself already takes on this ground.
3. **X-class readers not yet instrumented** (`lazy`, `inplace`, `titlewrite`, the DirectStorage decoder, and
   `texture.rs`'s raw slice). We cannot name their pages, so a per-page clearance over their ranges cannot
   be honest. U_Lim until instrumented; I_Lim to instrument (four sites, one day).
4. **The title's own reads of WC memory.** Legal (KIT MEM-A26) and outside our control; the WC_NO_BACK=2
   ground already accepts them (user-eyed, board 06:5x 12-01). Nothing here changes that.
5. **A consumer read that first appears after the placement decision.** The census is past tense; the gate is
   asked once per shadow at creation. A reader that starts touching a placed range later is not caught. U_Lim:
   the rate is unmeasured; R0's live line makes it countable. The design keeps the per-copy census answer live
   and prints a per-second audit of placed copies whose pages gained a consumer read.

---

## 4. Staged, switch-gated plan (off = byte-identical)

One switch per stage, launch-only, `launch_var!`-declared so the switch index test sees it. Off, each stage is
one `OnceLock` look at the call site and the old path runs unchanged (`check.py` NO NEW FAILURES against
`4030004c9`, the base used by the last four commits on this branch).

| Stage | Switch | What it changes | Off is |
|---|---|---|---|
| R0 | `VICTORY_READER_CLASS=1` (diag) | kinds on `record`; per copy at decision: the kinds that made it Read; frame line per kind; the per-second placed-copy audit | unchanged: `record` returns before any lock (`readcensus.rs:75`) and no line prints |
| R0b | same switch | the four X sites + the DirectStorage source call `record` | unchanged |
| R1 | `VICTORY_WC_BAR_READERS=producers` | the gate ignores P kinds; a copy whose only reads are producers places; `P1`/`P3` tags required | unchanged: the gate reads `census_read` exactly as today |
| R2 | `VICTORY_WC_BAR_READERS=pieces` | the gate is per piece: `GPU_RO` pieces place with no read check; `WC` pieces need Clear; placement splits at the piece boundary | unchanged: whole-copy gate |
| R3 | `VICTORY_WC_BAR_READERS=all` | with the user's sign-off: a consumer read of a card-written WC page is accepted on the WC_NO_BACK ground (same LD-A1 break the title takes) | unchanged |

R1 is the stage most likely to unlock the 54: today's reason 4 cannot tell a refresh read from a translation
read, so the count decides between R1 (refresh/overlap) and R2 (descriptor/texture): if R1 clears them,
the gate was refusing copies for our own refresh of overlapping ranges.

### Must-fails (each is a test that fails if the claim is false)

1. **Off path byte-identical.** With every switch unset, `check.py` shows NO NEW FAILURES and the copy line
   text is byte for byte the one in run 134817's format.
2. **Producer-exempt (R1).** Unit: a copy whose only recorded read is a P1 refresh is `Census::Clear` under R1
   and `Read` without it; the test MUST FAIL if the P1 tag is removed (mutation) and if the gate still asks
   the untagged answer.
3. **Consumer-still-refused (R1).** A copy read by `read_into` from the C1 site is refused under R1, with
   reason 4; the test MUST FAIL if consumer kinds are also exempted.
4. **Piece gate (R2).** A `GPU_RO` piece with a recorded read places (KIT LD-A12); a `WC` piece with a
   recorded consumer read does not; the test MUST FAIL if the class from `memclass::pieces` is ignored.
5. **A placed copy never enters the send.** Unit: `host::send::prepare` over a dirty list that contains a
   `card: None` shadow is refused (and counted); MUST FAIL if the assertion is dropped. This is the guard that
   makes "no reader of the mapping" an invariant rather than a coincidence.
6. **Placement refused with a mapping reader on.** With `VICTORY_UPCHECK=1` or `VICTORY_FETCH_CHECK=1`, the
   second arm returns reason 6; MUST FAIL if the arm places while a copy-side reader is switched on.
7. **Redirect byte canary (R1, R2).** Host test, no game: a 1 MiB title buffer; the title writes a per-byte
   pattern; our code reads it through the redirect path; the copy is refreshed; the card's readback and the
   title are compared every byte. A read from the wrong side (the mapping for a placed copy, or a stale PC
   copy) differs, so the test cannot pass falsely. The same test with a consumer read of a WC piece MUST
   show the copy refused (pair of the positive control).
8. **Live audit.** R0's per-second line prints placed copies whose pages gained a consumer read; a run with
   any such line is a P0 to read, not a number to average.

Lock order, all stages: `record` takes watched-ranges then pages (leaves, `readcensus.rs:82-127`); the gate is
asked at `lookup_with` under the buffers table's writer, the same call and order as `home::wanted`
(`shadow.rs:10476-10477`), so it is table -> pages/cover, no new cycle. R2's run list is built under that
writer and read without it thereafter (immutable after creation). No lock a landing takes is held while the
gate is asked.

---

## 5. The expected prep_copy reduction, and how to measure it

MEASURED, two runs (not a matched A/B, different scenes):

| Run | Second arm | Sent up a frame | Copies |
|---|---|---|---|
| 134817 | on (`WC_BAR_MIN_KB=256`) | 12.8-13.1 MB in 56,875-74,247 ranges | 13.0-13.3 ms, 53.6-54.6 MB |
| 135310 | off | 15.6-15.9 MB in 54,362-68,641 ranges | 11.4-11.7 ms, 55.5-56.4 MB |

DERIVED: the 64 size-arm placements took about **2.8 MB/frame** out of a ~16 MB/frame send (~18 %), and the
range count did not fall (the placed copies were byte-heavy, not range-heavy). The 2,908 first-arm placements
are in both runs of the pair (`WC_BAR=3` was set in each), so the pair `20.6 fps / 48.6 ms` vs
`20.4 / 49.1` (board 13:5x) measures the second arm only: it bought ~0 ms.

So the prize is **not** proportional to bytes placed; it is proportional to the refused copies' share of the
57-74k sent ranges and of the 16 MB. prep_copy's causality is Coz-measured at about 6.5 ms a frame at ~10k
draws (on 5.4 vs off 6.05 us/draw, MAX-ZEROCOPY-STATUS), and the cost of the send is mostly per range (66k
ranges for 13 MB), not per byte.

Answer to "which MB/frame of the ~12 ms copies become rebar stores": the bytes of each placed copy's dirty
runs, which is what leaves the send; today 64 copies, ~2.8 MB/frame; the other 54 are unknown (U_Lim) and R0
prints their bytes, ranges and read kinds. Expected range for the full redirect: **0.5-2 ms** if the refused
copies look like the placed ones; **up to most of the 6.5 ms** only if they are the range-heavy ones. The
first arm's 323 MB already contradicting a byte-proportional prize is the reason to count before building R3.

Measurement plan, in this order, all at matched draws (`ab.py`), one launch per arm, copy line and send
counters read first:

1. `VICTORY_READER_CLASS=1` + arm on: the per-copy kind report and the per-kind frame line. This names the
   54's readers. No perf claim.
2. Coz `prep_copy` on/off at matched draws, three arms in one campaign: second arm off, on, on+R1 (or R2 if
   R0 says descriptor/texture). The causal difference between the last two is the redirect's value; the
   difference between the first two is today's arm.
3. The same with `VICTORY_COPY_SITES=1` (that branch's meter, if merged) to see the send's per-block ms drop
   where a copy placed.

---

## 6. Contract map (rule -> what the design does -> kept / SILENT / unproven -> test)

| Rule | What the design does | Status | Test |
|---|---|---|---|
| CP-A13 descriptor heaps are WC memory the title writes; CPU reads legal, uncached, slow | C1 reads title memory (PC) before and after placement; nothing is redirected | KEPT | must-fail 3 |
| CP-A14 / LD-A1 one copy; every copy of ours is a layer artefact | a placed copy removes one artefact (the send copy); the refresh read stays | KEPT | must-fail 7 |
| KIT MEM-A26 / LD-A11 CPU reads of WC memory work, slow, discouraged | the plan never reads the mapping for volume (section 3, item 2) | KEPT | must-fail 6 |
| KIT MEM-A29 / LD-A12 GPU-RO: no GPU store; no landing needed | R2 places GPU-RO pieces with no read check | KEPT | must-fail 4 |
| CP-A25 writes before the submit are what the submission reads | the refresh order is unchanged; a placed copy's mapping store happens in the same refresh | KEPT | existing CP-A25 group |
| CP-A20 our copies run on the CPU at submit | the send removed by placement has no console counterpart, which is the point | KEPT (moves toward the console) | n/a |
| WT-A1 a title thread never faults | unchanged: no guard, no protection on the placed path | KEPT | existing watch group |
| GX-A21 / GX-A12 told paths | a landed page is told only after it landed; the design adds no new tell | KEPT | existing |
| LD-A1 broken on WC_NO_BACK's ground (title memory lacks card writes) | R1/R2 keep consumer-read pages unplaced; R3 needs a sign-off to accept it | R3: SILENT, needs sign-off | must-fail 4, 7 |
| Residency of title memory on a PC | nothing new | SILENT | n/a |

---

## 7. Limitations, classified

- **H_Lim:** CPU reads of a CPU-mapped card mapping are ~294 us a 4 KiB page (MEASURED, READCOUNT-1, UMA-1);
  this bounds the "read the placed mapping" option and is a hardware/architecture fact, not ours.
- **I_Lim:** the census has no reader attribution (R0/R1); the gate is whole-copy (R2); the X readers are
  uninstrumented (R0b); a PC shadow costs memory for no gain; a land for card-written pages costs the compare
  the ground removes.
- **U_Lim:** which class blocks the 54 refused copies (R0 answers); the refused copies' bytes and range count;
  the rate of consumer reads that appear after placement; the uninstrumented readers' volume. None of these
  is proven impossible; the count decides.

Not H_Lim, stated explicitly: the redirect itself. Nothing in the kit or on the 5080 prevents our translation
from reading a PC copy of the bytes it needs; the PC copy is title memory, and it is already read there.

---

## 8. Not done, and the sources that were silent

- No game run, no exe, no build, no cargo, no commit, no push, no Coz A/B. Every MB above is from existing
  logs; the per-class split is a design output, not a measurement.
- The 54 refused copies are not named; the log has counts only.
- Run 135310 (arm off) ran a different scene; the 2.8 MB difference is DERIVED, not a matched pair.
- The kit (graphify-kit) has no page on host reads of engine memory or on PC residency; that is expected (a
  host limit), and it is said rather than worked around. The two kit facts this design rests on (descriptor
  heaps are WC and CPU-written; GPU-RO forbids GPU stores) are in the contracts as CP-A13, MEM-A29, LD-A12.
- Exa NOT connected; no web source was needed.
- `READ-CENSUS-1`'s residuals list is the source of section 3's X class; `READ-CENSUS-REVIEW-1` P1-1 (the
  census cannot see the placed copy) is answered here as C2: there is nothing to see because no path reads it.