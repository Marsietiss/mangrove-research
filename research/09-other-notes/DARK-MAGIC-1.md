# DARK-MAGIC-1: aggressive host-side techniques for zero copy and copy up, ranked (2026-12-01, MAX-agent, research only)

No code, no build, no cargo, no game, no card test, no post, no push. Read-only over an existing tree. Every technique below is proposed behind a switch, default off, off = byte-identical; none is "switch it on and hope". Contract breaks are named, not hidden, and each carries the must-fail case that would catch it.

Labels: **KIT** (GDKX 10.0.26100.9661, pages named, own words) / **CONTRACT** (rule id from `docs/contracts/`) / **MEASURED** (our logs, our card tests, our code read) / **DERIVED** (arithmetic on MEASURED) / **CODE** (read in `build-w4a-s3` at 4edfb1651 or `build-wcnb` at 4d97b1b0d) / **SPEC** (the offline mirror `ref/api-docs/`) / **EXA** (untrusted web; not used) / **THEIRS** / **GUESS**.

## Sources actually used (brief: say which, and why)

- **graphify-notes**: the topic graph first — it is how the two judged dark-magic lists were found (`ZEROCOPY-IDEAS.md`, `ZEROCOPY-HACKS-1.md`), plus `EMUS-1.md`, `COPYUP-SECTION-1.md`, `COPYUP-SENDGAP-1.md`, `COPYUP-PULL-1.md`, `ZEROCOPY-PRIVATE-WIRING.md`, `WCNB-CONTRACT.md`, `ZEROCOPY-WC.md`, `ZEROCOPY-GATE.md`, `ZEROCOPY-GAP.md`, `ZEROCOPY-UPLOAD.md`, `ZEROCOPY-STATUS.md`, `ZEROCOPY-POMXARK.md`, `MAX-GDKX-TRACKING-1.md`.
- **graphify-code**: `shadow.rs` (`copy_back_with` 5441, `land_card` 7436, `take_now` 6787), `watch.rs` (`ask_once` 1096, `ask_rest`, `kernel_written`), community map of the land path. Line numbers were then confirmed in the worktree.
- **graphify-kit** + the kit: the memory/coherence pages behind the contract rows cited here (LD-A1/A13/A14/A15/A16, WT-A1/A9/A19/A22/A26, MEM-A16/A26, CP-A2/A25, GX-A17). Kit content is paraphrased only.
- **SPEC** (`ref/api-docs/`): `DirectX-Specs/d3d/D3D12GPUUploadHeaps.md` (read in full), `D3D12EnhancedBarriers.md`, `win32-docs/desktop-src/Memory/memory-management-functions.md` (the mirror holds only the function index for GetWriteWatch/ResetWriteWatch — the full pages are not in it; anything beyond the index is marked MEASURED/EXA, not SPEC).
- **Exa: not used.** Every open question this list raises is answerable on our own machine (card test or count); the Exa-relevant facts about write-watch and placeholders were already reproduced in `ZEROCOPY-WC.md` §3 and `COPYUP-SECTION-1.md` §7. If a refuter wants a second source for the Windows side, that is where to spend it.
- NOT used: no game, no card, no builds; `ledger\` not queried (nothing here is a run).

---

## 0. Bottom line

| # | Technique | Scope | Prize, frame ms | Confidence | Contract | Cheapest kill test |
|---|---|---|---|---|---|---|
| **D1** | **CARD COPY-BACK LOG**: the card compares C against H and writes only the differing dword runs; the CPU fetches the log, not 25 MB, and applies with the existing T==H rule | copy-back | **2-6 (GUESS)** on top of whatever the fetch/compare really is | low until the split is counted | kept (LD-A1, LD-A16, CP-A25); WT-A1 untouched | count the split + a card compare/log pass (1 day + half a day) |
| **D2** | **CARD PULL with a hard present bound** (U4/E, made concrete) | copy-up | **4-8 (GUESS)**, minus card time | low | CP-A25 kept only with the bound; P0-1 open | T1 sparse pull rate + [take,exec] rewrite count |
| **D3** | **FROZEN T** (HACKS-1 #2): the guarded block *is* the snapshot; the take stops memcpy'ing | copy-up | 0.3-1.2 (their GUESS, not refuted) | medium | WT-A1 **needs sign-off** (openers wait ≤0.5 ms) | the count in HACKS-1 §3.2; card test (b) |
| **D4** | **GPU_UPLOAD (WRITE_COMBINE L1) as OUR card copy's memory** | copy-up | **0.5-2.5 (DERIVED)** | medium-high | SILENT — our own memory | the WC harness we already have (bus + race rows) |
| **D5** | **Whole-block store form inside W4A** (quiet blocks store whole, mixed store dwords) | copy-back | 0 frame (card 34-56 % busy); card time ÷7 | high (measured card cost) | same as W4A | gate/gap harness, one row |

**Build first: D1's count** (`VICTORY_BACK_SPLIT`/`VICTORY_BACK_LOG=count`). Reason in §4: it is the only item here whose decisive test is cheap, it is the **fallback half of W4A** (the blocks the store pass cannot own), and the 13-25 ms figure nobody has split is what every other route's prize rests on.

**Not a single item here beats W4A (the card storing in place, 13-25 ms).** W4A is live, signed to the same-byte rule, and gated on WT-A1 for S8/S9. Everything in this list is either (a) strictly compatible with it, (b) something to do instead where WT-A1 is refused, or (c) a copy-up trick that never touches title memory.

---

## 1. Where the money is, as measured (the numbers this list spends)

| Item | Number | Source |
|---|---|---|
| Copy-back, frame line | **13-25 ms/frame, ~25 MB**; S mode median **23.8 ms** (16.8-39.9 MB), 256 lists | PROJECT.md "Open problems"; ZEROCOPY-UPLOAD §1b table (run 225710) |
| Copy-back, relay line (same runs) | the landing thread *waited 0.1 ms*, fetched 0.0 ms, **landed 0.0-5.2 ms** | MEASURED, `victory.log` relay lines, runs 225710 / 150609 |
| **The 13-25 ms is NOT split** | the two counters above do not measure the same thing; nobody has printed wait / fetch / scan / store / notes separately | MEASURED (both lines quoted from the same run folder) |
| Copy-up ("copies") | S median **10.8 ms**, 48.8-99.2 MB; X median **15.9 ms**, 140.6-247.9 MB | ZEROCOPY-UPLOAD §1b |
| of which asking | **52 % of the refresh's thread time**; 3.4 ms submit + 1.9 helper; **1,931 MB walked, 4.7 ms** a frame | MAX-PREPSPLIT-RUN; HACKS-1 N8; MAX-GDKX-TRACKING-1 |
| of which memcpy | 38 % | MAX-PREPSPLIT-RUN |
| Sends (CPU side → upload) | **1.9 ms** (S, 25.5 MB), **3.9 ms** (X, 62.2 MB) | ZEROCOPY-UPLOAD §1b |
| Guard machinery (arming, openings, lock, settles) | **7.5-8.7 ms thread** a frame; 430-475 faults a frame | COPYUP-SECTION-1 F3/F4 |
| Asking is already deduped per submission | `VICTORY_ASK_ONCE` on by default since run 81; `ask_rest` skips ranges the submission's asking already covers | CODE watch.rs:1096-1115; MEASURED 2,300 → 582 askings a frame |
| Card → title memory, dense | 45 GB/s; 24-27 GB/s at 1 MiB; 3.7 GB/s at 64 KiB | ZEROCOPY-GATE 4a |
| Copy-queue fetch | 0.35-0.5 ms per 8-10 MB (card→PC) | ZEROCOPY-UPLOAD §2d(b) |
| Store pass into title memory | one pass 2.6 ns/line; G2 split at 8 runs **19 ns/line**; 64 MiB | ZEROCOPY-WC §1 |
| Write-combined CPU rates | read **0.37 GB/s**, write **10 GB/s**; a store-then-load 364-395 ns | ZEROCOPY-WC §5 |
| A committed WRITE_COMBINE L0 heap on this PC | **0.4 ns/line** GPU store — it is VRAM, reached through the BAR | ZEROCOPY-WC §1 (M3 row) |
| WC_NO_BACK=2 (experimental, shipped off) | copy-back **25 → 0.5 MB**; user eye: stretch gone, flicker reduced | MAX-MORNING 3i |

Two consequences that decide the ranking:
1. **Copy-up has a measured frame ceiling of about 3 ms** of takes (HACKS-1 N8). Any copy-up crime that keeps the asking is capped near that. Only D2 removes the asking.
2. **Copy-back's prize is real (13-25 ms) but unattributed.** Until the split is printed, every "aggressive" route below is a bet on which component it removes. That is why the first build is the split.

---

## 2. What this list does not repeat (so nobody re-commits it)

The topic graph found **two judged dark-magic lists already on disk**, both from 2026-12-01:

- `ZEROCOPY-IDEAS.md` (judge of a 3-finder workflow): 5 survivors, 9 dead; rows 1-5, bars, and a "dead list" that includes hold-back resets, hot blocks pulled by the card, quiet chunks' first form, large pages, AWE, PAGE_GUARD as a write detector, QueryWorkingSetEx, ETW, hypervisor dirty bits, copy-on-write views, GPU-side diff over the alias, bus compression.
- `ZEROCOPY-HACKS-1.md` (8 ranked hacky ideas): **idea 1 plan-again (1-2 ms, build first)**, idea 2 FROZEN T, idea 3 carve the left set, idea 4 one home (count only, 0-1 ms), idea 5 card twin, idea 6 steps, **idea 7 announce two hot store routines = DEAD**, **idea 8 ask once a frame = DEAD (1.02 faults per block and frame)**, and a judged section on one home that ends "not killed as an end state, killed as the next build".

The 8 dead ends posted on [#4515](https://github.com/trustno1-coder/VIctory-NVIDIA/discussions/4515) (20059232) and the board's judged list overlap these. **In particular, do not re-propose:** WC destination for the store pass (measured: no gain on this host), GPU_UPLOAD/steered heaps **for title memory** (measured dead), placeholder page swap (i2/L7), copy-on-write views, draws reading title RAM (PORT_CONSTANTS 38→119 ms), learned hot blocks / guard cooldown, samples-instead-of-guards, asking more cheaply by re-using resets (no such mode), one-home as a *build* (0-1 ms after plan-again), and ask-dedup (already in the tree as `VICTORY_ASK_ONCE`).

What is left, and what this file adds, is below.

---

## 3. The five, in order

### D1. Card copy-back log — the card compares and tells; the CPU applies only dwords

**What it does.** Today the copy-back path (`Shadow::copy_back_with`, CODE shadow.rs:5441) fetches the card copy's marked pieces into the CPU side, then: compares each 64 KiB piece against the snapshot of title memory before the submission (`differing`), reads title memory, builds a byte mask, and writes **only the differing dwords** (`put_changed`). The comparison and the dword selection are already exact and already page-narrowed by the shader view marks. **The bytes still cross PCIe to do it.**

The crime: move the compare to the card. After a writer's fence, one dispatch on the drawing queue reads the card copy C and the CPU side H (which is title memory as of the take) for the marked pieces and writes `(offset, run length, values)` for every differing dword into a **log buffer**. The CPU fetches the log (not the pieces), and applies it with the rule it already has: for each logged dword, if title memory still equals H, store the card's value; if the title wrote since the take, skip. That last rule is exactly `put_changed`'s merge, unchanged.

**Prize** — GUESS **2-6 ms/frame**, from MEASURED parts: the fetch of 16.8-39.9 MB at the measured 0.35-0.5 ms per 8-10 MB is **1-2 ms**; the CPU 64 KiB compare of the same bytes sits inside the unsplit 13-25 ms and is *assumed* (GUESS, not measured) to be of the same order; the log itself is ~1.1× the changed bytes (run header + payload) — S0 puts the card's changed pages at 3.7-4.6 MB, so **4-6 MB** of log at worst, and often far less. The dword apply is ~0.5-1 ms. The fence wait (N1's 2.1 ms, HACKS-1) is **not** removed by this: the CPU still lands, so it still waits. That is why D1 ranks below W4A but above the rest: it is the cheapest way to make the *fallback* path cheap, and the fallback is everything W4A cannot own.

**Contract map.**

| Rule | What D1 does | Test that must fail |
|---|---|---|
| LD-A1 (a GPU store changes the title's bytes in place; no copy-back on the console) | Only dwords where C ≠ H are logged, so a dword the card did not write is never applied. Kept | delete the C≠H filter: a title dword H already holds is overwritten by C — must FAIL |
| LD-A16 / LD-A1 (a title byte survives a landing) | The T==H check skips every dword the title stored after the take. Kept | skip the T==H check: the title's newer byte is lost — must FAIL |
| CP-A25 (bytes written before the submit are what it reads) | Same take, same H, same rule; nothing new is read early. Kept | `contract_cp_25_write_before_submit`, unchanged, must still pass |
| LD-A13 (the GPU names dwords) | The log is dword-granular, like `put_changed`. Kept | a byte-granular writer below a dword must be merged, not logged: test with a 1-byte title store under a 4-byte card store |
| WT-A1 (a title store never faults, never waits for the GPU) | **Untouched**: the card never writes title memory; the CPU does, as today | - |
| WT-A26 / MEM-A33 (SILENT: no new title-visible change) | No new SILENT: the same bytes are written by the same agent | - |

**Host limits that could kill it (all answerable cheaply).**
1. **The log must be drained before the next submission reads those pages** — the same serialisation as today's landing, but the log is a *single* readback: if the log crosses 8 MB the transfer stops being cheaper than the pieces.
2. **Log explosion.** A frame where the card rewrites whole buffers (arrival, cutscene) logs everything. Cap per copy; over the cap, fall back to today's whole-piece fetch. The cap must be counted, not guessed.
3. **A compare+log shader does not exist.** The gate/gap harness has store passes (`store_dwords`, `store_bytes`), no compare. Half a day on the harness, on the gate's 64 MiB part, 200 destinations.
4. **Ordering with the twin question disappears**: H is the CPU side we already have, so this needs **no 174 MB of VRAM twin** (HACKS-1 idea 5's cost).

**Reversibility.** One switch (`VICTORY_BACK_LOG`), count level first; off = the old fetch+compare.

**Cheapest test first.** The split (below) — because if the fetch+compare is 2 ms of the 23.8, D1 is worth 2 ms and W4A is worth 21; if it is 15 ms, D1 is the cheapest 15 ms we can get without the sign-off.

**Kill bar.** Logs over 8 MB/frame at either spot, or the card pass over 3 ms, or (in the split) fetch+scan under 3 ms of the frame line's copy-back at both spots.

---

### D2. The card pulls copy-up at execution — with the present bound made hard

**What it does.** The refresh's two CPU copies (title→CPU side, CPU side→upload) become one card-side read: the plan's prelude reads the title's marked pages **in place** (through the opened parts) into the card copy, then rehashes. No staging memcpy, no send memcpy, no upload ring. This is ZEROCOPY-UPLOAD's option E / U1 and its U4 (asking removed by a card compare), consolidated.

**Prize.** MEASURED parts: memcpy 38 % of 10.8 ms = **4.1 ms** (S) / 6 ms (X); sends 1.9 / 3.9; asking 4.7 ms only if U4's card compare replaces it. Card cost: 8-48 MB at 45 GB/s = **0.2-1.1 ms**, hidden (card 34-56 % busy). GUESS **4-8 ms/frame** at S, before the asking.

**Contract.** CP-A25 is kept *by construction* for every page the title does not rewrite between take and execution: the pulled bytes **are** the take-time bytes, so the design takes no freedom at all. For the pages it does rewrite, the shader would read a newer value — the old `VICTORY_SEND_OWN` failure shape (CODE host/send.rs:5-20: later preps rewrote the CPU sides; earlier shaders read later bytes). **This is U1's P0-1 and it is not closed here.** Two ways to close it, both countable:
- a hard rule: a plan whose prelude would run more than K presents after its take uses today's path (K from the count);
- a retract at record: any page the journal shows rewritten between the take and the prelude's *recording* is re-sent from H (the take-time bytes). This covers only the CPU-side window (microseconds), **not** the card-side window, so it is necessary but not sufficient.

**Host limits.** Sparse 4 KiB page lists over many parts are **unmeasured**; the 45 GB/s is the dense row and the same table has 3.7 GB/s at 64 KiB. T1's 35 GB/s bar is a hope. Also: an opened part is locked in RAM, and every page a plan touches may need a part that does not exist yet (0.18 ms per 64 KiB part to open, MEASURED, and `Shared` refusals).

**Reversibility.** Two switches (pull, bound), count level first.

**Kill bar.** T1 sparse rate under 35 GB/s, or [take,exec] rewrites over 0.1 % of listed pages at K presents, or card time over 2 ms.

**Verdict.** Keep alive; **do not build before the count**. This is the only route that touches the asking, but its prize rests on two unmeasured numbers and its correctness on a bound we do not have.

---

### D3. FROZEN T — the guarded block is the snapshot (HACKS-1 idea 2, adopted)

An armed block cannot change, so **T is H** until someone opens it. The take stops copying: it arms (as it already does) and queues a copy-queue DMA of the 64 KiB block from our own view into card staging; the plan's queue waits for it on the card; whoever opens the block first waits for that DMA (bounded: 0.35-0.5 ms per 8-10 MB) and copies T to H only if a later compare needs it — **on a title thread, which has 12 ms of slack at presents**.

**Prize** 0.3-1.2 ms frame (their GUESS, not refuted); whole blocks instead of 5 MB = 0.4 ms of copy queue.
**Contract:** CP-A25 kept and "bytes as at submit" kept (stricter than the console); LD-A1 inside the scope rule; **WT-A1 needs the user's sign-off** (about 3 stores a frame wait up to 0.5 ms) — same class as R4-S.
**Why it is not D2:** the read happens at the take on an idle queue, not at execution, so there is no later-bytes hazard at all.

I would not spend the sign-off on 0.3-1.2 ms. It is listed because it is the **only** copy-up route that is exact without a bound, and because its "H lazily = T" primitive is what D2's retract needs.

---

### D4. GPU_UPLOAD (WRITE_COMBINE L1) as **our** card copy's memory — the brief's candidate, judged for our own memory

**What the spec says** (SPEC `D3D12GPUUploadHeaps.md`, read in full): heap type `D3D12_HEAP_TYPE_GPU_UPLOAD` is CPU-page `WRITE_COMBINE` with memory pool **L1** (VRAM) on a discrete GPU; it needs `GPUUploadHeapSupported` (OPTIONS16) **and developer mode**; it requires the whole frame buffer to be CPU visible; it cannot carry `SHARED`, `SHARED_CROSS_ADAPTER` or `ALLOW_DISPLAY`; and **"write-watch does not detect some writes to GPU upload heaps"**. On our PC the WC bus/race tests already measured a committed WRITE_COMBINE L0 heap at **0.4 ns/line from the GPU**, i.e. it really is card memory (ZEROCOPY-WC §1 M3 row).

**What it would buy here.** For a copy that lives in the card's memory today, the two CPU copies (title→CPU side, CPU side→upload) and the copy-engine upload region collapse into **one CPU write straight into the card copy**: the send (1.9 ms S / 3.9 ms X) and one `CopyBufferRegion` per range (2,200-9,014 ranges a frame) go away.

**Prize** — DERIVED from MEASURED: −1.9 ms (send) + 25 MB × (1/10 − 1/23) GB/s = **+1.4 ms** of extra CPU write time (WC writes run at 10 GB/s against 23) = **0.5 ms net** at S; 3.9 − 62 × 0.0565 = **0.4 ms** at X. Plus the hidden copy-engine traffic. **Not a top prize on this CPU**, which is the honest answer to the brief's "no upload copy".

**What kills it for the other use.** For **title** memory it is dead by measurement: CPU reads of write-combined memory run at 0.37 GB/s (60× slower), and the title reads its own heap; `VirtualProtect`/`GetWriteWatch` on such a heap fail with 87 (UMA-1 §5, MEASURED), which breaks MEM-A9/MEM-A11 and WT tracking; and a release cannot require **developer mode**. That is a **HOST LIMIT** death, not a contract one.

**Contract for our own copies: SILENT.** These are layer artefacts (CP-A14: "every copy of ours is a layer artefact"); nothing the title can see changes. The only table-visible question is residency/budget (it eats VRAM, and heavy spots already run 13.5-14.9 GB of 16).
**Kill risk:** any CPU read of the copy's CPU side (merge_under_writes, card_differs, refresh_check, texture hashing) becomes a 0.37 GB/s read. U1's RO_DIRECT census already shows the CPU side is read for mixed copies. **Count first: MB read from a card copy's CPU side a frame.**
**Test:** the existing WC harness (`host/inplace_land/wc.rs`, `VICTORY_WC_KINDS`), one new row: a copy's CPU side on a committed WRITE_COMBINE L1 heap, refresh memcpy into it, send removed; measure prep-thread ms and the CPU-read count.

---

### D5. The whole-block store form inside W4A (a speed form, not a route)

The store pass is per-dword with a same-byte compare: **19 ns/line at 8 runs** (ZEROCOPY-WC §1, G2). A **whole-block** store (blocks whose journal shows no title write since the take, so the card's bytes and the title's are the same set) is **2.6 ns/line** — about 7× cheaper card time, and it needs no compare and no per-dword record.

**Prize: no frame time** (the card is 34-56 % busy; this work is hidden) — its value is that it makes the pass affordable at 256 lists and simplifies the S8/S9 code.
**Contract:** identical to W4A (LD-A1/LD-A16 kept because T == H == C for quiet blocks); the must-fail is the same: a title store after the take into a "quiet" block must survive, so the journal proof must be re-checked at the fence, not at the take.
**Kill risk:** the quiet set is small (the hot blocks are exactly the mixed ones — WCNB-CONTRACT §1.2 (a): 8.4-10.2 page-shares a frame, mixed 383 pages in 33 blocks). Count the quiet share before writing a line.

---

## 4. The one to build first, behind a switch

**D1's count, not D1.** Two switches, both default off, off = byte-identical:

1. `VICTORY_BACK_SPLIT=1` — diagnostics only. Split the frame line's "copying back" into: wait for the fence, log/piece fetch, 64 KiB scan, title read, `put_changed` stores, notes. The counters already exist (`copystat::C::BackScanUs`, `BackSyncUs`, `BackDiffer`, `BackCompared`); this is printing them per frame and per class. **A zero without a control proves nothing:** plant (a) a frame with copy-back disabled (WC_NO_BACK=2) and require the split to sum to 0.0; (b) one copy whose scan is skipped and require "scan" to drop by that copy's bytes.
2. `VICTORY_BACK_LOG=count` — the histogram the log needs: differing **dwords** and **runs** per frame per copy class (not pages: `BackDiffer` counts pieces today), the bytes a log would carry, and the share of dwords where T ≠ H (the ones the CPU must skip).

**Why this one.** It is the cheapest decisive test on the list (one agent, ~80-150 lines in a diagnostics build, no title-visible change, no card, no game beyond one count run — and the run can ride an existing count run); it is the **gate for every other copy-back route** (if the split says fetch+scan, D1 is the cheapest 2-6 ms without WT-A1; if it says the wait, plan-again and W4A are the only answers and D1 is dead); and the 13-25 ms has never been split, which is the single weakest point in everything written about copy-back so far.

**Pre-registered bars (fixed now, no second tuning).**
- B1: the split must sum to the frame line's copy-back within 10 % on every printed frame, else the counters are wrong and nothing else is decided.
- B2: D1 is worth building only if (fetch + scan) is **≥ 3 ms/frame** at either spot.
- B3: the log is viable only if logged bytes are **≤ 8 MB/frame** and runs are **≥ 4 dwords** on average (else the per-run overhead eats the gain).
- B4: the skip share (T ≠ H dwords) must be **≤ 5 %** of logged dwords at the shop front (else a large share of the compare is spent on pages the title rewrote, which points back to W4A, not to the log).
- **Stop lines:** any bar missed = D1 stops; B1 missed = the split is re-built before any run; a count run that shows copy-back under 5 ms at both spots = the whole copy-back list is closed and the work goes to copy-up.

**Must-fail controls in the count build itself** (unit tests, no card): a planted copy whose `differing` is forced non-empty must print scan > 0 (the counter can see work); the same with the scan skipped must print 0 (the zero means something); a planted T ≠ H dword must appear in the skip histogram.

**Then, if B2-B4 pass:** D1's build is one commit per stage — log buffer + compare shader on the harness, then `VICTORY_BACK_LOG` in the tree, count level, then the apply behind a live switch — each reviewed by someone other than its author before anything holds memory (CONDUCTOR step 6).

---

## 5. Dead, by cause (so the next agent does not spend a day on it)

**Dead by HOST LIMIT on this PC (measured, not argued):**
- *Write-combined destination for the store pass* — 0.94× at 8 runs; the gap cost stays (ZEROCOPY-WC §1). The PR's 11× on a 4090 does not reproduce on a 5080 + Ryzen host.
- *Title memory in GPU_UPLOAD / steered driver heaps* — CPU reads 0.37 GB/s; protect and write-watch refused with 87; developer mode required; no shared flags (SPEC + UMA-1 §5 + POMXARK T6/T51).
- *ResetWriteWatch / GetWriteWatch to make the ask O(changed)* — there is no O(changed) mode: the ask is a page-table walk at 2.2-2.5 µs/MB, and a reset costs 30-70 µs **whatever its size** (i1, MEASURED). The only cut is walking fewer bytes; the per-submission union walk already exists (`VICTORY_ASK_ONCE`), so this is closed.
- *Placeholder + MapViewOfFile3 / NtMapViewOfSection / NtProtectVirtualMemory alias games* — a mapping call is dearer than a protect (i2), and the fill under no-access is invisible (L7): a hole. Measured on section views.
- *Copy-on-write views as a detector*; *AWE*; *large pages*; *PAGE_GUARD as a write detector*; *ETW page-fault events*; *hypervisor dirty bitmap*; *driver/ring-0 logging (PML, IBS)* — all dead on host limits (ZEROCOPY-IDEAS dead list; COPYUP-SECTION-1 h1-h4).
- *Direct NVAPI tricks on the 5080* — no user-mode dirty-page or alias API exists; the D3D12 gates (developer mode, whole VRAM visible) are the only lever, and they are dead above.

**Dead by CONTRACT (a rule the console states):**
- *Learned hot blocks left unguarded* (GUARD_REST, learn copies ×10): over-copy, and mixed pages lose the card's bytes.
- *Changed-dword send over card-written bytes* (`keep_stores`, #4340 as written): CP-A25 — a same-value store is lost (board 1577/1585, the largest indirect group 294 → 14,786).
- *Quiet mode storing twin bytes over a title write* (MM-3 without a per-address guard): LD-A16.
- *Placed-copy / early CPU write into CARD blocks*: the ordering in W4A's section 4 (must be a card step at its place).

**Dead by NO PRIZE (measured):**
- *One home per byte* as the next build — 0-1 ms after plan-again; 14.5 of 17.8 refreshes under others are already card-to-card (HACKS-1 §2).
- *Announce the two hot store routines* (N5: two instructions, 82-84 % of population B) — patching title code, silent loss from any third writer (HACKS-1 idea 7).
- *Ask once a frame for population A* — 1.02 faults per block and frame (HACKS-1 idea 8).
- *Enhanced barriers to skip copy-back* — they make aliasing and transitions cheaper, but a skip still needs the GPU-read-only proof that `unified_back` already requires; no new legal skip and no cost to remove (SPEC D3D12EnhancedBarriers.md; the aliasing section is about D3D12 subresource aliasing, which we do not use for copy-back).
- *Samples instead of guards* — N6: a 174 MB copy's block is asked 17-20 times a frame; 229-273 blocks × 18 × 64 KiB = 270 MB read a frame.

---

## 6. Not checked (and what would change the ranking)

1. **The copy-back split.** Everything in D1 and the ranking of D5/D1 rests on it. It is the first build for exactly this reason.
2. **The [take, exec] rewrite rate at byte level** (U0 item 4). D2's correctness rests on it and it has one page-level proxy (0.9 %, 5.5 % while arriving).
3. **Sparse pull rate** (T1). D2's card cost at 4 KiB page lists over many parts is unmeasured; 45 GB/s is the dense row.
4. **MB read by the CPU from a card copy's CPU side per frame** (D4's killer). RO_DIRECT's census (THEIRS) says whole GPU-RO copies receive 0 MB; ours never ran.
5. **The quiet-block share inside W4A** (D5). S0 has mixed pages, not quiet blocks.
6. **Whether the log's compare shader can run at the marked pieces only** without a per-piece dispatch count that costs more than the fetch (200-400 dispatches a frame is fine; 4,000 is not).
7. Nothing here was refuted. Per CONDUCTOR step 3, D1's design text must be refuted by two smaller models (contract + cost) before code, and D2 must not be built on its section 4 until its P0-1 answer is in the text.

---

## 7. What each source gave (brief: per-source, or why not)

- **graphify-notes**: the two judged lists, the dead lists, the measured tables (copy-back, copies, asking, guard machinery, WC rates). Without it this file would have re-proposed four dead ends.
- **graphify-code**: the copy-back path's real shape (`copy_back_with` already fetches, compares 64 KiB pieces, reads title memory only where the GPU wrote, and stores only differing dwords) — this is what makes D1 a *narrowing* rather than a rewrite, and it is why "the CPU compares 25 MB" is not the same claim as "the CPU fetches 25 MB".
- **graphify-kit + kit**: the contract rows (LD-A1/A13/A16, CP-A25, WT-A1/A26, MEM-A16/A26) and the console model that makes "the GPU reads at execution" a design choice, not a guarantee (CP-A2 SILENT).
- **SPEC mirror**: the GPU-upload-heap restrictions and the enhanced-barriers reality (both quoted above); the write-watch pages are only an index in the mirror, so anything past the index is marked MEASURED/EXA.
- **Exa: not used** — see the header. Every open question here is answerable on our own machine.