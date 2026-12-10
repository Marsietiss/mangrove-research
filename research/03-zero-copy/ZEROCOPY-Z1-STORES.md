# ZEROCOPY-Z1-STORES: the store half of Z1, redesigned (2026-11-30, design only)

What I did: read and design only. No build, no cargo, no game, no git, no post.
Copy-back by memory class is a dead lead (it stretches faces on warm launches too; posted on upstream [#3838](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/3838) at 21:41). This file is zero copy only.

Sources read:
- ZEROCOPY-NEXT.md (sections 1-9 and the REFUTE: R1-R11, "Must change before build" 1-7), ZEROCOPY-STATUS.md, MAX-WAVE1-CHECK.md.
- WORKBOARD.md up to 22:32, scout drop 2026-11-30_2143 (picks 1 and 2).
- Code of the release line: S/ = `W\build-rel045-dev2\crates\victory-gpu\src\` (shadow.rs, land.rs, safecopy.rs, host.rs, host\send.rs, host\place.rs, inplace.rs).
- The count-only half as it stands now: Z/ = `W\build-zerocopy\crates\victory-gpu\src\` (host\inplace_land.rs, host\inplace_land\*, the hooks in host.rs, inplace.rs, land.rs, shadow.rs, perf.rs). Read only.
- The 19:47 run log, L/ = `W\rel045-dev2-check\Mangrove-0.4.5-dev.1\bvh-runs\20261130-194708-mangrove-series-s-play\victory.log`. That run had `unified_back=1`, not the judge config.
- Kit: GDKX 10.0.26100.9661. K/ = `[kit-docs-root]/`. I read every kit page I cite. Nothing is copied; all kit content is in my words.

Labels:
- KIT = what the console contract says (file named).
- MEASURED = our test, run or code line (named).
- THEIRS = someone else's measurement, not checked by us.
- DESIGN = my proposal, not built, not tested.

---

## 0. Decisions in short

> REVISION 3 replaces this section: see R3-0 in "## REVISION 3 (after refute 2)" below.

1. DESIGN. The unit of ownership is one **title block**: 64 KiB of title memory. A copy's piece is exactly one block.
2. DESIGN. A block is owned by the **CPU** or by the **card**. It is the card's from the moment a flight that lands it in place is taken, until the CPU has consumed the newest such flight. This record is the **lease**.
3. DESIGN. While the card owns a block, only queue-ordered work of ours on the card writes its title bytes, and nobody writes the copy's CPU side (`staging`) for it. The CPU never compares, fetches or merges it.
4. DESIGN. Title CPU writes into a card block reach the card side through a **pull** pass on the card, in the next flight's prelude, in queue order. It compares title memory with the twin there.
5. DESIGN. The CPU side of a card block is frozen. When the block goes back to the CPU, it is refilled from the twin once.
6. DESIGN. A block goes to the card only when no CPU landing of it is pending. It goes back to the CPU only when no pass of it is pending. Hot blocks need one **entry settle** when stores are switched on.
7. DESIGN, R2. Partial dwords are stored on the card as **whole merged dwords**: the pass reads the title's dword, keeps its unchanged bytes, and stores the result with one 32-bit store. No piece fetch, no CPU leftovers. The only loss is a CPU store to another byte of the same dword in the microseconds between that load and that store.
8. DESIGN, R3. The twin follows copies from other flights' writers. Placed copies and card steps are not followed: their bytes are **forced** stores of their own flight's pass, in queue order. Stale pieces are refilled piece by piece. Pieces are listed once.
9. DESIGN, R4. **Settle at unmap** for card blocks, bounded to 250 ms, with an epoch skip if the bound is hit. The count-only counter "views moved before the fence ... touched their pages" decides whether that stays.
10. DESIGN, R9. The 5080 race test in the real layout is a gate before any game run. CPU-only bytes beside landed bytes: 0 lost.
11. DESIGN. Seven build parts, one agent each, in three waves of at most three agents. Levels of `inplace_land`: `0` (as today), `count` (= 1), `store` (= 2).
12. DESIGN. One judging run: store on from launch, 256 lists, copy-back of everything. Faces and the shop front first, then ABAB 0/store at the shop front. Expected copy-back about 9 ms down to about 4 ms.

---

## 1. One owner per block (R1, must-change 1)

### 1a. What goes wrong today if the pass stores (the R1 premise)

- MEASURED (code): the CPU side of a card copy has three jobs.
  - It is the source of sends: title bytes go into it, then go up to the card (S/shadow.rs:288-323, the `Card` struct).
  - It is the reference of the CPU landing: a byte is the shader's if the fetched card byte differs from it (`merge_piece`, S/shadow.rs:1567-1577).
  - It is the reference for title writes under flights: `merge_under_writes` compares title memory with it, page by page (S/shadow.rs:5904-6123, card branch at 6153-6180).
- MEASURED (code): today those are serialized by the copy's `merging` lock (taken for writing at S/shadow.rs:5969 and in `placed_copy`, S/shadow.rs:6859).
- A GPU pass that stores title memory or `staging` holds no CPU lock. So any CPU compare of a block that a pass may be storing is wrong. That is the whole of R1.

### 1b. Who may write what

| Bytes | CPU block (as today) | Card block (DESIGN) |
|---|---|---|
| Title memory | the title; our CPU landing; our placed-copy early write | the title; our land pass; our placed-copy early write (healed by a forced store, 3c) |
| CPU side (`staging`) | our CPU code (refresh, `merge_under_writes`, `placed_copy`, landing) | **nobody** (frozen; refilled from the twin at hand-back) |
| Card side | shaders; our sends; copies from writers; placed copies and card steps on the card | shaders; our pull pass; copies from writers; placed copies and card steps on the card |
| Twin | follow copies after sends; refills | land pass; pull pass; follow copies of copies from writers; refill at the flip |

- The CPU still *reads* a card block's title memory for other copies' refreshes. Those are readers (Z3's problem), not landings.
- No CPU landing of any copy may write a card block. A second copy that writes the same title block must land it in place too, or wait (1d).

### 1c. The lease: where it lives, who changes it, which lock

> REVISION 3 replaces this section's key (R3-10a), its plan numbers (R3-10c) and its lock order (R3-4).

- DESIGN. New module Z/host/inplace_land/lease.rs.
  - A table keyed by title block number: `card_until` (the newest plan that lands it in place or pulls it) and `cpu_until` (the newest plan that will land it on the CPU), plus the set of copies landing it in place (usually one).
  - `consumed`: the highest plan number such that every plan up to it is done (results read, notes flushed). Plan numbers are given at the take, in submission order. `card_done` marks a plan done; `consumed` moves over the contiguous prefix only.
  - A block is the card's while `card_until > consumed`.
- DESIGN. A per-copy mirror for the fast checks: a bitmap of card pieces in the copy's `TwinSlot` (Z/host/inplace_land.rs:566-580), plus one atomic "has card pieces" flag. The CPU paths look at the flag first (one relaxed load), and at the bit only when it is set.
- Who changes it, and under what:
  - **Take** (Host::card_take or Host::card_before, the prep thread, in submission order). The take sets `card_until` or `cpu_until` for every block the flight declares. A flip from CPU to card is done under the copy's `merging` write lock and the lease table's mutex, after `send::take` has taken the block's dirty runs into this flight's sends.
  - **Consume** (`card_done`, the relay, in plan order). It advances `consumed`. A block whose lease has ended is queued for hand-back (1d).
  - **Readers** (every CPU path in 1e) check the bit while they hold the copy's `merging` lock. A flip cannot happen while they hold it.
- Why the take and not the record: with `split_send` the take runs on the prep thread (`card_take`, S/host.rs:8792) and the record on the sender thread later (`card_record`, S/host.rs:8842). The prep thread meanwhile prepares the next submission and runs `merge_under_writes`. The lease must already say "card" when that runs. So it is set at the take.
- No bit is kept on the card. Every pass and pull of a card block is ours and runs in queue order. The card never needs to ask who owns a block; the plan lists only card blocks.

### 1d. Hand-over rules

> REVISION 3 replaces the card-to-CPU rules and the hand-back wait of this section: see R3-3 and R3-6.

- **CPU to card**, at the take of flight M, per block:
  - Allowed only if `cpu_until <= consumed`: no CPU landing of the block is still to come.
  - Then: the block's dirty runs go up in M's sends (already so), its twin piece is marked stale and refilled after M's sends, before M's lists (the follow list order of Z/host/inplace_land.rs:1340-1355). From then on `staging` is frozen for the block.
  - Not allowed: the block lands on the CPU in M, and `cpu_until = M`.
- **Entry settle.** A hot block is declared by nearly every flight. With 100+ lists in the air it would never find `cpu_until <= consumed` by itself. So when the level becomes `store` live, the host settles once: it waits until every flight in the air is consumed. Then all eligible blocks flip at the next take. Counted ("entries", ms).
  - At launch with `store` set, a copy gets its twin at its first declaring flight, so its blocks flip at once; no settle.
  - A twin made late (refused for budget first, made later) finds its hot blocks CPU-pending: it asks for one entry settle, at most one every 5 s for all such copies together. Counted.
- **Card to CPU**, only when `card_until <= consumed` (no pass or pull of the block pending):
  - The block's twin is copied into `staging` (one `CopyBufferRegion` of 64 KiB, card to PC memory).
  - Naturally (a cool block no flight declares any more): the copy rides in the next prelude, the lease is extended to that plan, and the bit clears when that plan is consumed.
  - At a settle (exit, unmap, hand-back wait): the copies go in one list of their own, the host waits for its fence (well under 1 ms for a few blocks), then the bits clear.
  - After the switch to `0`: one **exit settle**, then all blocks hand back. DESIGN estimate of the cost (not measured): the 174 MB heap is about 2,800 blocks, so one copy of 174 MB at about 25 GB/s, about 7 ms once.
- **Hand-back wait.** Flight M declares a card block but cannot land it in place (no arena room, a second copy with no twin, lazy or capture flags; see 1g). M's take then waits until the block's `card_until` is consumed, and the block hands back. This is a partial settle. Counted ("hand-back waits", ms). The count-only run must show it is rare (section 8, unknown 3).
- Never: a CPU landing of a block while a pass of it is pending, or a pass of a block while a CPU landing of it is pending. Both orders are excluded by the two rules above.

### 1e. What each CPU path does for a card block

> REVISION 3 replaces this table: see R3-2.

| Path | Today | For a card block (DESIGN) |
|---|---|---|
| `merge_under_writes` (S/shadow.rs:5904) | compares title with `staging` for pages the title wrote, sends the changed words | skips the block; each page the journal says the title wrote goes on the copy's **pull list**; the page is marked taken as today (S/shadow.rs:6080-6106) |
| Refresh (`Shadow::update`, send_changed path, S/shadow.rs:3465-3489) | takes title pages into `staging`, marks dirty | skips the block; written pages go on the pull list |
| `placed_copy` (S/shadow.rs:6853-6869) | writes the copy's bytes into `staging` | does not write `staging`; adds the destination bytes to the flight's forced runs (3c) |
| CPU landing (`relay_card_back` S/host.rs:9420, `land::piece` S/land.rs:687, `merge_piece`, `put_changed` S/shadow.rs:3611) | fetch, merge, put | never: a card piece is not fetched; its landing was the pass. Only the notes are made (1f) |
| `card_back` (non-relay, S/host.rs:9982) | the same | `store` requires the relay (the default); without it `store` acts as `count` |
| Any other writer of `Card::staging` | - | the S5 agent greps for every write through `Shadow::data` of a card copy and gates it; a counter "CPU writes into card blocks" must stay 0 |

### 1f. The pull: title writes into card blocks

> REVISION 3 replaces this section: the pull works from a snapshot taken at the take (R3-1).

- DESIGN. For each copy with a non-empty pull list, the next flight's sync prelude runs a pull pass, inside `record_sync` (S/host.rs:9025-9100) after the sends and before its rehash loop (9069-9096).
- One thread per dword of each listed 4 KiB page, inside the block's hashed range:
  ```
  t = title[d]        // a load through the part (title memory, PCIe)
  r = twin[d]
  if t != r: card[d] = t; twin[d] = t; pulled += 1
  ```
- The pulled pieces join the rehash set, so the compare after the flight does not flag them as shader writes.
- It rests on the queue order between our `ExecuteCommandLists` calls, as the sends already do (MEASURED, code: the sync list runs in a call of its own ahead of the flight's lists, Z/host/inplace_land.rs:1337-1355 and the release line's sync prelude). The pass of flight N and the pull of flight M > N are in different calls.
- The pull extends the lease to its own plan (`card_until = M`).
- Why this is right: in queue order, at M's prelude, every earlier pass has stored its landing into title memory and taken the same value into the twin. So `t != r` means exactly a title write not yet brought to the card. MEASURED volume today: 39 pages a frame go through `merge_under_writes`, 0 changed runs (L/:17305).
- Notes after a card landing: the pass's pieces get the CPU landing's bookkeeping with no bytes moved: pages, span and `(block, copy, false)` into `land::Notes`, then `Notes::flush` (S/land.rs:586-677). Other copies and textures re-take the block as today. Other copies that land the same block in place get it on their pull list instead, because their `staging` is frozen.

### 1g. Flags that keep landings on the CPU

- `picked` ranges are never landed (S/host.rs:3346-3349): no conflict.
- `lazy` keeps shader writes in the copy and lands them later on the CPU: off for twinned copies at `store`.
- Flight capture (`capture`) is a CPU-landing aid: off for card blocks at `store`.
- `land_never` and `attr_skipped` pieces are landed by nobody: no conflict.
- Two copies with in-place landings of one title block in one flight: the candidates go in **layers** (the k-th candidate of a block in layer k), one `ExecuteIndirect` per layer with a UAV barrier between, in the order `land::ordered` would land them (S/land.rs:472). Usually one layer. Counted.

### 1h. Fault timeline a (R1), before and after

Before (ZEROCOPY-NEXT 3c, pass stores title and `staging`):
1. Flight N is taken; block B lands in place in N.
2. On the card, N's pass stores `title[d] = c`. Its store into `staging[d]` is not yet seen by the CPU.
3. The prep thread prepares M and runs `merge_under_writes` on B's page: title holds `c`, `staging` still the old value.
4. It takes `c` for a title write: `staging[d] = c`, dirty run.
5. Flight N+1 (between N and M) wrote `d = c2` on the card, and its pass landed `c2`.
6. M's prelude sends `c`: the card holds `c` over `c2`. Title memory holds `c2`. The card is now a flight old.

After (this design):
- At step 3, B is the card's (`card_until >= N+1 > consumed`). `merge_under_writes` does not read B. If the title wrote the page, the page goes on the pull list.
- M's pull runs after N+1's pass in queue order. It reads `title[d] = c2` and `twin[d] = c2`: equal, nothing moves.
- If the title did write `d`, the pull moves exactly that value into the card and the twin.
- Steps 4 and 6 cannot happen: the CPU writes no `staging` byte and sends nothing for B while the card owns it. Step 2's split cannot happen either: the pass stores no `staging` at all.

### 1i. Fault timeline b (R1), before and after

> REVISION 3 replaces the hand-back wait in "After" (R3-6); the rest stands.

Before:
1. N's piece in B has a partial dword, so it is "left". The relay fetches it at t1 (from the live card side, possibly later than N's end: S/host.rs:9553-9556).
2. N+1's pass stores `staging[d] = c'` and `title[d] = c'`.
3. At t2 the CPU merges N's piece: the fetched byte differs from `staging` (now `c'`), so N's older byte goes into title memory over `c'`, and into `staging`.
4. Title memory is a flight old. Other copies re-take it (notes) and read old bytes. That is the stretch class.

After:
- There is no "left": partial dwords are stored on the card (section 2). No piece of a card block is ever fetched or merged on the CPU.
- A flight that cannot land B in place waits until B's lease is consumed (hand-back wait). Then no pass of B is pending, so nothing can store between a fetch and its merge.
- The reverse order (an older CPU landing after a newer pass) is excluded too: B goes to the card only when `cpu_until <= consumed`.
- The lease is per title block, so another copy's landing of the same title bytes is under the same rule.

Related prior art (THEIRS): Marvisak's RFC #3703 page states CPU_OWNED / SHARED / GPU_OWNED (scout 2143, pick 2). Ours has no SHARED state and no read faults: ownership moves only at takes and consumption.

---

## 2. Partial dwords without a piece fetch (R2, must-change 2)

### 2a. What the kit says

> REVISION 3 relabels bullet 3 as a DESIGN inference (R3-8); the rest stands.

- KIT: the CPU may rely on a GPU write only after the work has finished and the L2 cache has written it back; bottom of pipe alone promises nothing about memory. The end-of-pipe release does the write-back and then writes the fence ([kit-ref:3f277511], Pipelining and Cache coherency sections, the L2 row of the cache table). So before the fence, the CPU is promised nothing about bytes the GPU is writing.
- KIT: the GPU's vector memory instructions can store 8-, 16-, 32- or 64-bit values ([kit-ref:44169385]:407). Sub-dword shader stores exist.
- KIT: writes smaller than 16 bytes are real and are done by the memory controller as a read-modify-write of the 16-byte block; small scattered UAV writes cause them ([kit-ref:0238014e], "[REDACTED: kit quote]"). So a GPU store changes only the bytes it names. Bytes it does not name keep what the CPU stored.
- KIT: for cached non-coherent ("cached garlic") memory the title must give one writer at a time and think in 64-byte lines; partial-line writes cannot always be ensured ([kit-ref:2ab7229e], cached garlic rules 1-4). So in that class the title may not write a line the GPU writes during the flight.
- KIT: noncoherent GPU writes reach DRAM when L2 evicts the line; the CPU caches are not told ([kit-ref:0238014e], Memory coherence section). Nothing there says the CPU's bytes beside them are lost.

### 2b. Option (i): a list (offset, value, mask), applied by the CPU

- Byte-exact.
- But every entry is a CPU landing after the fence, out of queue order. A later flight's pass may store the same dword first. To stay in order, the block would have to go "CPU-ordered" until the list is applied: later passes put all their changes of it into lists too, and the pull must skip it. That brings back fault b's machinery.
- Size: 12 bytes an entry against a 64 KiB fetch. A piece breaks even at about 5,400 partial dwords (a third of its 16,384). Floats that change a little keep their high bytes, so dense float data is mostly partial. Lists would then cost more than the fetch.
- Overflow (if it were picked): per piece at most 1,024 entries, per plan 65,536 (768 KiB). A piece over its cap is fetched and merged on the CPU, and the next flight that declares the block waits for this one (hand-back wait).
- Rejected for Z1.

### 2c. Option (ii): a whole 32-bit store of the card's dword

- When only some bytes differ, the other bytes of `c` equal the twin's: what the card side held when the flight began.
- Legal for a byte b under the kit when any of these holds:
  1. the shader stored b (a 32-bit store that wrote the same value is still a store); then b is under an in-flight write and unspecified before the fence;
  2. the title did not write b since the card side last took it; then title, twin and `c` agree on b and the store changes nothing;
  3. the class is cached non-coherent and the GPU wrote b's 64-byte line in the flight; then the title may not write that line meanwhile (2a).
- It loses a CPU write when all of these hold: the title wrote b after the last send or pull reached the card side, and before the pass; the shader wrote other bytes of the dword with a sub-dword store and not b; the class is write-combined, coherent, cpu-only or unknown. On the console that byte keeps the CPU's value.
- It also reverts a byte another copy's landing put there in the same window (two copies over one title block).
- MEASURED (code): today's host already assumes a dword belongs to one side in the *up* direction ("a word is the title's or the shaders'", S/host/send.rs:44-61; "no shader writes less", S/shadow.rs:3469-3471). Today's *down* direction is byte-exact: `safecopy::merge` reads title memory 32 bytes at a time just before it stores the changed dwords (S/safecopy.rs:82-137, 165-244). Its loss window is a few nanoseconds.

### 2d. Pick: (ii), checked. The pass does what `safecopy::merge` does, on the card

> REVISION 3 replaces part of this section: the per-dword rule stands, with the line rule per shape and class (R3-9) and the `gen` store (R3-1a) added; the cached non-coherent speed-up is now part of the rule.

DESIGN, the per-dword rule of the store pass (FXC `cs_5_1`, one thread per dword):

```
// c = card side, r = twin, f = forced byte mask of this dword (3c), t = title memory
x = c ^ r
m = bytemask(x) | f                       // the bytes to land
if m == 0:          nothing
else if m == FULL:  v = c                 // whole: no read of title memory
else:
    t = title.Load(at)                    // one load through the part
    v = (t & ~m) | (c & m)                // the title's other bytes, as read just now
    if ((t ^ r) & ~m) != 0: blended += 1  // the title changed them during the flight
title.Store(at, v)                        // one 32-bit store through the part
twin.Store(at, c)                         // the twin takes the card's value, never the blend
count whole / partial / blended / forced  // groupshared, one atomic per group, results on the card
```

- When the title's other bytes still equal the twin's, `v == c`: the plain whole store.
- When the title changed them, they are kept, and the next pull moves them into the card side (the twin holds `c`, title holds `v`, so `t != r` there).
- Loss: only a CPU store to another byte of the same dword between the pass's load and its store (a PCIe round trip, about a microsecond). Same class as today's CPU landing, with a wider window. A plain store of a fully changed dword reads nothing and loses nothing outside its own bytes.
- What it costs: one PCIe load per partial dword. MEASURED: reading 8 MiB of PC memory in order took 0.158 ms in the pass layout (MAX-WAVE1-CHECK §3, last paragraph of the reading).
- Optional speed-up, not in the first build: skip the load for the cached non-coherent class (2a, KIT rule 3-4).
- Why not 16-bit stores now: FXC cannot make them; dxc is Z2 work. Stage 0 measured 16-bit stores at 0 lost (MEASURED, MAX-ZEROCOPY0 via ZEROCOPY-NEXT §2b). They would close the window for half-dwords only.

### 2e. The list and its overflow rule

- No CPU list in the store path.
- One diagnostic list only: per plan, up to 256 samples of blended dwords (title address, title before, card value, mask), in the card's memory, copied out with the totals. The frame line names the top copies and addresses.
- Overflow: counted, nothing else. It never changes what is stored.
- Fall-back if the game shows blended dwords at a real rate: Z2's 16-bit stores for halves, and option (i) for lone bytes with the CPU-ordered block state. Not built now.

### 2f. What the count-only run must show for the pick to hold

> REVISION 3 replaces this section: see R3-5c.

- The twin is exact: "flagged but equal to the twin" near 0, "GPU/CPU listed mismatch" 0 plans, and the CPU cross-check's whole/half/lone shares within about 10 % of the card's (Z/host/inplace_land.rs:1469-1476). A wrong twin would make (ii) store stale bytes.
- The partial share (half + lone against whole). If it is large, (i) cannot save the fetch for dense pieces, and (ii) is the only lever; it also sizes the title loads.
- Out of scope "placed copy / card steps / from_writers" per frame: the size of the forced-run work.
- Blended dwords themselves need the title loads, so the count-only exe cannot count them. Two ways:
  - the store build's `count` level runs the full pass with loads and no stores, and counts "would blend";
  - or a 20-line add to the count-only build: at `done`, ask the journal whether the title wrote each candidate page since the plan's take (a page-level upper bound).
- The pick holds if blended dwords stay below about 0.1 a frame at the judge scene. MEASURED hint that it will: 0.0 landed runs a frame went into the landing copy itself over bytes given after the landing flight was sent (L/:17306); `merge_under_writes` found 0 changed runs in 39 pages a frame (L/:17305).

---

## 3. The twin, our own copies, stale pieces, dedupe (R3, must-change 4)

### 3a. Already in the count-only build (MEASURED, code)

- The twin is filled whole the first time, follows the sends after the sync list, and refills stale pieces piece by piece before the next counted flight (Z/host/inplace_land.rs:1101-1146).
- A flight that is not counted marks the pieces it may change stale (`mark_off`, 753-777; `mark_stale`, 740-749; no room, 1277-1296).
- Pieces are listed once: on the CPU one candidate per (copy, piece) whatever ranges hold it (1158-1184); on the card the compaction lists a candidate once by an `InterlockedOr` on its "listed" word (311-313).
- Pieces written by the flight's own copies are counted out of scope and marked stale (`written`, 706-736; reasons PLACED, CARD_STEPS, FROM_WRITERS).

### 3b. Copies from other flights' writers: the twin follows

- DESIGN. These copy another copy's in-flight shader bytes into this copy's card side (L/:17304: 11.8 refreshes, 89.2 KB in 31.2 card copies a frame). Those bytes land through the writer copy.
- So the twin takes them too: the same ranges card to twin, in the same list, right after the copies and before their `after` barrier (`record_from_writers`, S/host.rs:10858; the copies at 10902).
- If the writer copy lands the same title block, the lease makes it land in place too, or wait (1d).

### 3c. Placed copies and card steps: forced stores, not a twin follow

> REVISION 3 replaces the forced-run rules of this section: exact runs, never the whole piece, taken from `written` at the take (R3-10b, R3-1c).

- MEASURED (code): a placed copy is done on the card at its place in the list, and title memory also takes the copy's bytes at submission, for readers at submission (S/host/place.rs:14-32). Today the CPU side takes the same bytes (`placed_copy`, S/shadow.rs:6853-6869). L/:17299: 18.6 copies, 85.4 KB a frame. Card steps: 16.29 fills, 6.8 KB a frame (L/:17301).
- Why the twin must *not* simply follow them (a deviation from must-change 4, with the reason):
  - An older flight's pass may run after the CPU's early title write (later in wall time, earlier in queue order). It overwrites the copy's bytes in title memory. If the twin had followed the copy, the newer flight's pass would see no change there and never put them back. Title memory would end with the older flight's bytes.
  - Example: a counter is copied to 0 and counted back up to its old value 37 by the newer flight. Twin before = 37, card after = 37. A following twin (0) lands 37: right. A twin that did not follow (37) lands nothing, and title memory keeps the early 0: wrong.
- DESIGN. So the destination bytes of the flight's placed copies and card steps in a card block are **forced**: the pass lands them whatever the twin says (`f` in 2d). The twin takes the card's value as for any stored dword.
- The CPU keeps its early title write (readers at submission need it) but no longer writes `staging` for a card block (1e).
- Forced runs per candidate: a short list in the arena (offset, bytes), at most 8 per candidate; more than 8 forces the whole hashed range of the piece. Counted apart, so whole/partial counts stay clean (R3's pollution point).

### 3d. Flights not landed in place

> REVISION 3 replaces this section's hand-back wait: see R3-6.

- A CPU block in a flight that does not land it in place: stale, refilled before its next in-place flight (as built). At the flip to the card it is refilled anyway (1d).
- A card block cannot be in a flight that does not land it in place: that flight waits (hand-back wait, 1d).

---

## 4. Remap or free while the pass is queued (R4, must-change 5)

> REVISION 3 replaces where the unmap settle runs: before any lock, in the xmem entries (R3-4); "hold" and the epoch fallback stand.

- MEASURED (code): the pass writes the section page it resolved when the plan was made. A queued GPU pass holds nothing that stops the title's unmap; only CPU readers do (`title_memory_reading`, the release line's S/watch.rs:6019-6040). Today's CPU landing resolves the address when it lands and skips unmapped memory (S/shadow.rs around 7268).
- KIT: mapping over mapped pages unmaps them; a NULL page array decommits; one physical page may be mapped many times with the same caching ([kit-ref:e9704767], Remarks). The kit says nothing about GPU work still writing pages at unmap; that order is the title's. A title that waits for its fence is safe here too, because our fence comes after the pass. A title that frees by frame count can be hit here and not on the console, since the host runs up to 143 lists late (L/:17293).
- THEIRS (#4210, scout 2143 pick 1d): a heap outlives its let-go until the bury lag; for sections opened through our view the title's calls still succeed. MEASURED (stage 0): only our view's opened part is locked.
- Guards weighed:
  - **Hold** (parts keep an `Arc` of our whole view; the count-only build already retires parts before the view, Z/inplace.rs `title_memory_section_gone`). Cost 0. Stops device removal and error 87. Does not stop a store into an offset the title has given to another allocation.
  - **Epoch check** (the pass reads a "gone" word per part, written by `views_gone` before it returns; stores to gone parts are skipped and counted). Cost: one load per group. Leaves a window of one load-to-store, and drops the shader's bytes for the old mapping (a console race too).
  - **Settle at unmap** (the unmap waits until the leases of the card blocks it touches are consumed). Exact. Cost: up to the flights in the air, tens of ms per event.
- DESIGN pick: **hold always, plus settle at unmap for card blocks**.
  - In `views_gone` (Z/inplace.rs) and `title_memory_section_gone`: if any removed page lies in a card block, wait for that block's `card_until` to be consumed, then hand the block back (1d), then let the unmap go on.
  - Bound: 250 ms. A flight may wait on a fence the title signals after this unmap returns; waiting longer could deadlock. On time-out: set the epoch "gone" word for the part, warn once, count it.
  - A card block therefore never sees its mapping change. That also keeps its part pinned and its slot valid.
- The counter that decides: the count-only line's "views moved before the fence in X (Y touched their pages)" (Z/host/inplace_land.rs:965-975, the `REMOVED` ring in Z/inplace.rs).
  - Y at most 0.05 plans a frame, at the judge scene and while driving: keep settle at unmap.
  - Above that: switch the default to the epoch check, and count the bytes it drops.

---

## 5. The 5080 race test in the real layout, as a gate (R9, must-change 6)

> REVISION 3 replaces this gate's pass criterion ("dense 8 MiB at most 1.0 ms" becomes a floor check; the line-mix replay decides, R3-9) and adds the X threshold (R3-7) and the many-part probe (R3-8).

DESIGN. Test `rtx5080_store_pass_real_layout` (ignored; card only; run alone, no game). It is the gate before any game run with `store`.

What it builds (the real layout, not a scratch one):
- A section of 8 MiB, committed page by page as the reserve pool is, a title view and our whole view of it.
- Parts of 2 MiB opened by the real `parts` code, with the real UAV slots.
- Card side and twin in the card's memory (`uav_buffer`), the real compaction, `ExecuteIndirect`, store pass and results on the card.
- 128 pieces per landing, 2,000 landings per run, 3 runs. Sentinel pieces between the listed ones.

What it stores, per piece (positions random per piece, every kind present in every 64-byte line):
- W: the shader changes all 4 bytes.
- P: the shader changes 1 to 3 bytes; the CPU never writes this dword.
- F: forced dwords (a placed-copy run), some equal to the twin.
- C: the shader changes nothing; two CPU threads store into it all the time (8- and 32-bit stores of counter values).
- X: the shader changes byte 0; the CPU threads store bytes 1-3 all the time.

What counts as lost, checked after each landing's fence with the writers stopped at a known point:
- A lost CPU byte: a C byte, or an X byte 1-3, that is not the writer's last stored value.
- A wrong card byte: a W, P or F byte whose landed bytes are not the card's, or a P byte outside the mask that changed.
- A wrong twin: any dword where twin != card.
- A stray store: any byte of a sentinel piece changed.

Two more cases in the same test:
- Control: the same with the writers paused during each pass (they write only between landings). X must lose 0. This proves the merge itself is exact.
- Pull: between landings the writers change random bytes of C dwords in 16 pages; after the pull pass, card == title for every one of them.

Timing, in the same binary: GPU time per 8 MiB landing for all-W, all-P (with the title loads) and 1 dword in 16. And a plain store rate in GB/s into an opened part, in address order. This settles the conflict between our stage 0 (about 50 GB/s, MEASURED) and #4210's 2.0 GB/s on a 5080 (THEIRS, scout 2143 pick 1c).

Pass criterion (all 3 runs):
- C lost 0; wrong card bytes 0; wrong twin 0; stray stores 0; pull differing 0; control X lost 0.
- Dense 8 MiB landing at most 1.0 ms of GPU time; store rate at least 10 GB/s.
- X under hammering: reported per million CPU stores, not gating. It measures the load-to-store window of 2d.
- If the store rate is under 5 GB/s, stop Z1 stores and rethink (unknown 1).

The gate agent already running in `build-zerocopy-gate` can take this spec. Its own pass copy must be replaced by S3's shader before the gate counts.

---

## 6. Build split

> REVISION 3 replaces this build split: see R3-12.

Levels of the live switch `inplace_land` (Z/perf.rs:985-993 today: `["0", "count", "alt"]`):
- DESIGN. Choices become `["0", "count", "store", "alt"]`, so the index is the level: 0, 1 (count only), 2 (stores). `alt` stays 0 and `count` in turn; stores are never toggled by time (each toggle is a settle). ab.py sets the level per phase.
- `0` is byte-identical behaviour: every new hook first checks one atomic "store active" flag (false at `0` and `count` while no lease is held) and returns.
- `store` needs the relay (the default). Without it `store` acts as `count`, with a warning.

Seven parts, one coding agent each (Opus), in three waves of at most three agents. Suites under BUILD-HOLD for `cargo build` only; filters `inplace_land`, `land`, `shadow`, `place`, `card_steps`, `perf`, `modmenu`, `registry`. The full victory-shader suite waits for a gap with no queued runs.

| Part | Wave | Files (Z/ unless said) | What | Tests |
|---|---|---|---|---|
| S1 lease | 1 | new host/inplace_land/lease.rs, lease/tests.rs | The lease table, `consumed`, take decisions (card / cpu / wait until n), hand-back queue, per-copy mirror bitmap and flag, pull lists | Unit: fault a and fault b replayed as event sequences, both impossible; flip only when `cpu_until <= consumed`; hand back only when `card_until <= consumed`; `consumed` moves over a contiguous prefix; 10,000 random interleavings with the invariant "no CPU compare or landing of a block with a pass pending, no pass with a CPU landing pending" |
| S2 slots and page map | 1 | host/inplace_land/parts.rs, host/inplace_land.rs | One shader-visible heap of 8,192 UAV slots (R6: 174 MB in 64 KiB pages needs about 2,800); a pin count per part while a card block lies in it (no eviction); candidate record from 32 to 64 bytes: slot, offset in the part, forced-run base and count, layer | Unit: slot of a Scattered page; refusal keeps the block on the CPU; a pinned part is not evicted; budget counts retiring bytes (WAVE1 B1); record layout |
| S3 store and pull passes | 2 | host/inplace_land.rs | STORE_PASS (2d) and PULL_PASS (1f), FXC `cs_5_1`; a root signature with a descriptor table of the slots; `ExecuteIndirect` per layer with UAV barriers; results and the blend sample list on the card; `count` level runs the pass with loads and no stores | WARP: whole, partial, blended, forced; untouched dwords never stored (sentinels); twin == card after; two layers land in order; pull moves title bytes into card and twin; at `count` title and staging bytes unchanged |
| S4 gate | 1, then again after S3 | host/inplace_land/gate.rs (cfg(test), ignored) | Section 5 | The 5080 gate itself; must pass before any game run |
| S5 CPU hooks | 2 | shadow.rs (`merge_under_writes`, refresh, `placed_copy`), host/place.rs, host/card_steps.rs, host.rs (`record_sync`: pull before the rehash loop, pulled pieces rehashed; copies from writers followed into the twin), host/inplace_land/pull.rs | 1e and 3b-3c: lease checks under `merging`; pull lists; forced runs registered at the take; the "CPU writes into card blocks" counter | WARP: fault a timeline on two flights; the counter stays 0 in every flight test; the copy-to-0-count-to-37 case ends with 37 in title memory; bytes of copies from writers are not landed twice |
| S6a consumption | 3 | host.rs (`relay_card_back`, `card_back`, `card_done`), land.rs (notes for card landings; flush puts other in-place copies' pages on their pull lists) | Card pieces are not fetched; notes without bytes; leases released in plan order; hand-back copies twin to staging | WARP: fault b timeline (an older flight cannot CPU-land a block a newer pass owns: the take waits); notes match a CPU landing of the same bytes; staging == twin after hand-back |
| S6b settles, switch, line | 3 | host.rs (settle reasons entry, exit, hand-back, unmap), inplace.rs (`views_gone`, `title_memory_section_gone`), perf.rs, host/modmenu.rs | 1d and 4; level `store`; the frame line of section 7 | WARP: one entry settle at `store`, one exit settle at `0`; unmap with a queued pass waits, no store after the unmap returns; time-out path sets the epoch word; golden test at `0` (same title bytes, same counters as the base); registry counts |

- Then, as a workflow (design, refute, build): an independent Fable refute of the built store half against this file and the kit, before the exe goes to a run.
- Credit in the commits and CREDITS: "after lxcky77's zero-copy stage 1/2 design" (parts on our view, landing at the flight's end before the fence by an indirect dispatch), as the count-only half already does. Mention Marvisak's RFC #3703 as related.

---

## 7. The run that judges it

### 7a. Before it

> REVISION 3 replaces this section's count-only run and gates: see R3-5e and R3-12.

- The gate (section 5) has passed on the 5080.
- The count-only run has been made (it can ride in any batch): `inplace_land=count`, 256 lists, copy-back of everything, shop front, about 3 min. It answers unknowns 3-9 (section 8). If the store exe exists by then, use it at `count`: it also counts "would blend".
- Pre-run checklist (CLAUDE.md):
  1. Latest baseline: the dev.2 line (07b6932e7 plus 94d962546 as now) plus the count-only commits (44a2a1c42, 09a9de79f) plus S1-S6b, as a fresh byte copy.
  2. Substantial batch: the whole store half, its counters and its frame line.
  3. No tester recipe supersedes it: scout 2143 has no zero-copy fix (#4210 is tests and docs, #2776 is a Proton design).
  4. The answer is in the lines below and the user's eye, within about 8 min.

### 7b. Setup

> REVISION 3 replaces this section's budget setting: see R3-5e.

- Settings at launch: `VICTORY_LATE_WAIT_LISTS=256`, `VICTORY_UNIFIED_BACK=0` (copy-back of everything: the known stretch config, WORKBOARD 19:36), `VICTORY_INPLACE_LAND=store` (from the first frame), `VICTORY_INPLACE_LAND_MB=1024` (or more if the count run showed twins refused), `FRAMEGEN=0`, `STRETCH_ROUTE=0`, `table_same` at dev.2's default.
- Cache: warm, from a copy of the library stored without the FG plugin.

### 7c. Order in the one launch

1. **Picture first, with stores on since launch** (about 3 min). A stretch that starts lasts (WORKBOARD 19:38, 21:38), so this must come before any `0` phase.
   - The face close-up the user judged before at 256: the bar cutscene spot (-1293, 400, 1.9) of run 213400 (face spike from the brow in every shot), if the save reaches it; else the prison close-ups of run 193320.
   - The shop front (-2029.14, -5326.99, 5.98), clock 12: the diagonal streak.
   - The user's eye: face spike, NPC stretch, streak, spikes, flicker, black patches.
2. **Numbers**: ab.py ABAB x4, 25 s each, `inplace_land` 0 / store, at the shop front, gameplay camera held, `discard_s` 3 (drops the entry and exit settles). The streak at the shop front flipped live with the copy-back switch before (WORKBOARD 16:32), so it can be judged per phase here.

### 7d. The lines that answer

- New frame line (`victory_gpu::host`, beside `memclass::line`, S/host.rs:15561; the count-only line already sits there in Z/):
  ```
  land in place per frame (inplace_land=store, budget 1024 MB): P pieces landed on the card (M MB of pieces; whole W / partial Q / blended B / forced F dwords; layers L),
  K blocks held by the card, pulls G pages (H dwords moved); fetched for the CPU N pieces; CPU writes into card blocks R (must be 0);
  waits: entry e (x ms), hand-back h (y ms), unmap u (z ms, t timed out); parts ..., slots ..., twins ...; pass on the card T ms; top blended: ...
  ```
- The frame line's "copying back X ms Y MB".
- The relay line: "waited A ms for fetches", "landing in all B ms" (L/:17295 is the shape).
- "fetched pieces checked per frame" (L/:17298).
- "title bytes put in under flights' shader writes per frame: N pages looked at" (L/:17305): should fall, those pages now go to the pull.
- The settles line, with the new reasons.
- `indirect mesh largest group count` (healthy at or under about 425).
- ab.py: ms at matched draws, GPU time.
- Warnings: device removed, error 87, unmap time-outs.

### 7e. Expected numbers (DESIGN estimate)

> REVISION 3 replaces this section: see R3-5d.

- Before (MEASURED, 9d line at 256 with copy-back of everything; ZEROCOPY-STATUS §4): copy-back about 9 ms a frame: fetch 2.8, merge 4.9, guard opens 1.1, for 7.8-7.9 MB.
- MEASURED (9d): view memory was 644-650 of 931-941 landed pieces (about 69 %).
- After: if the view pieces land on the card, fetch about 2.8 to 1.0 ms, merge about 4.9 to 1.8 ms, guard opens unchanged (they belong to pieces landed through the title's address). **Copy-back about 9 ms down to about 4 ms** (plus or minus 1). Fetched pieces down by 55-65 %.
- GPU: plus 0.3 to 1.0 ms a frame (pass 0.16-0.44 ms per 8 MiB dense, MEASURED in WAVE1 §3, plus title loads for partial dwords, plus the pull), if the store rate is near our stage 0 figure. At #4210's 2 GB/s it would be about plus 3 ms: the gate catches that first.
- Frame: minus 1 to 3 ms at matched draws (the relay runs beside the submitting thread, so not all of the copy-back drop reaches the frame).
- Blended dwords under 0.1 a frame; CPU writes into card blocks 0; hand-back waits under 0.5 ms a frame; one entry settle per `store` phase.

### 7f. Verdicts

> REVISION 3 replaces this section's GPU-time line with the pass-time criterion (R3-9) and its hand-back-wait STOP rule with the residual-return rule (R3-6).

- Pass: copy-back at least 3 ms lower in `store` phases, fetched pieces at least 40 % lower, GPU time up at most 1.5 ms, picture equal or better, the R line 0.
- Stretch: no face spike and no streak with `store` from launch, where 256 with copy-back of everything stretches: the late landing was the carrier. Spike or streak still there: the readers carry it, and Z3 (pull in place for readers) is next.
- STOP-RUN at once: any new artefact in a `store` phase, device removal, error 87, unmap time-outs above 1 a minute, hand-back waits above 5 a frame, CPU writes into card blocks above 0, frame time up 3 ms or more. Close the run as soon as both questions are answered.

---

## 8. Open unknowns, ranked

> REVISION 3 replaces this table: see R3-5f.

| # | Unknown | Why it matters | Answered by |
|---|---|---|---|
| 1 | Store rate into an opened part in the real layout (ours about 50 GB/s vs #4210's 2.0 GB/s) | Under about 5 GB/s the stores cost more than the copy-back they save | Gate (S4), not count-only |
| 2 | Whether landing carries the face and shop-front stretch, or readers do | Decides whether Z1 fixes the picture or only time | The store run's picture phase only |
| 3 | How often a block in place in one flight is out of scope in a later one while leased (second copy, no room, lazy, capture) | Each one is a hand-back wait (a partial settle) | Count-only: the reasons per frame (placed, card steps, from_writers, no twin, no room). The flips themselves need a 20-line counter added to the count build |
| 4 | Unmaps that touch pages of plans not yet fenced | Decides settle at unmap or epoch check | Count-only: "views moved before the fence ... touched their pages" |
| 5 | Partial dwords whose other bytes the title changed during the flight (blended) | The only loss window of the pick | Store build at `count` ("would blend"); or the journal proxy added to the count build. Not the count-only exe as built |
| 6 | Whole / half / lone shares in view memory | Sizes the title loads; confirms (i) would not save the fetch | Count-only (card count and CPU cross-check) |
| 7 | Twin exactness | A wrong twin makes stores wrong | Count-only: flagged but equal, listed mismatch, cross-check |
| 8 | Pull volume: title-written pages in candidate blocks | Pull cost and rehash cost | Count-only partly (39 pages a frame under flights today, L/:17305); a counter of those pages in candidate blocks makes it exact |
| 9 | One title block landed through two copies in one flight (layers) | Order and loss between copies | Not counted yet; a counter of candidates sharing a title block in one plan is cheap to add to the count build |
| 10 | Parts and slots: 2 MiB vs 64 KiB, refusals, slots needed, locked MB | Budget and slot count | Count-only |
| 11 | Entry and exit settle cost at 256 lists | One hitch per switch | The store run |
| 12 | Undeclared shader writes inside hashed ranges | They land with the next declared range, as today | Count-only partly (flagged but equal) |

Ranked by how much they can stop the plan: 1, 2, 3, 4, 5, then the rest.

---

## 9. What stays from ZEROCOPY-NEXT, what changes

- Stays: parts on our whole-section view (lxcky77's Task B idea), the twin in the card's memory, one thread per dword with results on the card (WAVE1), compaction before the indirect dispatch, the notes after a landing, the budget, the count-only half as built.
- Changes:
  - The pass stores title memory and the twin; it never stores `staging` (NEXT 3c step 6 stored both).
  - Partial dwords are merged and stored on the card; nothing is "left" to the CPU (NEXT 3c steps 6-7).
  - A lease per title block replaces "the CPU merge finds exactly them".
  - A pull pass replaces CPU compares of card blocks.
  - Placed copies and card steps are forced stores, not twin follows.
  - Settle at unmap for card blocks, bounded.
  - The build is seven parts, not one session (R5).

---

## REFUTE 2 (independent)

Reviewer: independent agent, read only, 11-30. Nothing was built or run. Paths: S/ = build-rel045-dev2 victory-gpu src, Z/ = build-zerocopy victory-gpu src, K/ = kit documentation (GDKX 10.0.26100.9661), L/ = run 20261130-194708 victory.log. Labels: KIT, MEASURED, DESIGN. Kit pages are given in my own words.

Checked and found right: the line numbers of 1e for `merge_under_writes`, `placed_copy`, `land::piece`; the log lines L/:17293-17306; kit claims 2a bullets 1 and 4 and section 4.

### Objections that HOLD

**O1. The pull reads title memory when the card runs it, not when the flight was prepared. HOLDS, P1 (P0 if the counter below is not 0).**
- MEASURED (code): today the bytes going up are taken at prep into the submission's own memory (`send::take`, S/host.rs:8801-8803; reason given in S/host/send.rs:1-20). A later title write cannot reach an earlier flight.
- DESIGN 1f: the pull loads `title[d]` in M's prelude on the card. That is up to 102-143 lists after M's prep (MEASURED, L/:17293).
- Timeline: title writes X at A (card block), submits M. The page goes on the pull list. Title writes X+k at A while M is in the air. M's pull moves X+k. M's draws run with X+k. X never reaches the card.
- KIT: a title that keeps the sync rule (one writer at a time, [kit-ref:2ab7229e], cached memory rules) does not do this, and on the console the GPU reads at run time too. So the kit does not forbid the pull. But it is a change from what we run today, and the host runs far later than the console.
- MEASURED: this title does write under flights in our timing: 10.1-13.1 landed runs a frame lay over bytes given after the landing flight was sent (L/:17306), 13.4 refreshes a frame under other copies' writes, the title is never held ("held at its present 0.00 times").
- The volume is not the 39 pages of L/:17305. Every title-written page of a card block from the refresh path goes to the pull too (1e row 2).
- Smallest change: at level `count`, snapshot the listed pages at prep (CPU only) and count "dwords the pull would move that differ from the prep snapshot". Gate the store run on about 0. If it is not 0: send the prep snapshot s with the page's last snapshot s0, and the card applies s only where s != s0. A plain prep send alone is not a fix (it would put pre-landing bytes over a newer pass's bytes).

**O2. A compare of title against staging is missing from table 1e. HOLDS, P1.**
- MEASURED (code): `Shadow::same_as_reference` (S/shadow.rs:5656-5687), called from `title_wrote_in` (5632-5644), used by the from_writers refresh. It takes `merging` (5672) and compares title memory with `self.data` (5681-5682).
- For a card block staging is frozen and passes store into title memory. The compare then says "the title wrote" for bytes a pass landed. From_writers would refresh over them or skip wrongly.
- `refresh_check` (S/shadow.rs:6453-6480) does the same (diagnostic only).
- 1e's last row greps only *writers* of staging. This is a reader.
- Smallest change: S5 greps every read and write of `Shadow::data` of a card copy. `same_as_reference` for a card block answers from the journal, or "cannot tell" and the page goes to the pull.

**O3. Hand-back with pages still on the pull list loses the title's write. HOLDS, P1.**
- DESIGN 1e: a page is marked taken when it goes on the pull list (as S/shadow.rs:6096-6104 does today).
- DESIGN 1d: hand-back copies twin to staging. At a settle (exit, unmap, hand-back wait) no next prelude has run the pull.
- Result: staging and card hold the old bytes, the page says taken, no path looks again. A lost title write.
- Also: `watch::writes` returning None (S/shadow.rs:5942-5945) means "caller must settle" today. 1e gives no card-block rule for it.
- Also: a natural hand-back whose copy is queued must be cancelled if a later take extends `card_until` first. 1d does not say so.
- Smallest change: a hand-back first runs the block's pending pull in the same list, or clears "taken" for all the block's pages. None from the journal = pull the whole block. State the cancel rule. Add a unit test for each in S1.

**O4. The unmap settle sits under two locks that the landing needs. HOLDS, P1.**
- MEASURED (code): `views_gone` holds the views write lock for its whole body (Z/inplace.rs:525-566, `views_mut` 392). It is called from `title_memory_changed` (Z/watch.rs:6471), inside `title_memory_unmapping` / `title_memory_remapped`. The runtime calls those after it took the exclusive mapping lock (`title_memory_remapping`, victory-hle xmem.rs:392-393 and the same pattern at 374-376, 1554, 1630, 1780, 1830-1836, 1875, 1928).
- MEASURED (code): a CPU landing asks `inplace::beside` (S/land.rs:728), which needs the views read lock. `reading_range_now` (727) does not wait, but `beside` does.
- So a wait inside `views_gone` (DESIGN 4) blocks every CPU landing of the flights it waits for. `consumed` cannot move. Every such unmap runs to the 250 ms bound, then takes the epoch path. Title threads that want the mapping lock stand for 250 ms.
- Smallest change: the settle goes ahead of the mapping lock (a hook in xmem before `title_memory_remapping`, or in `title_memory_remapping` before it takes the lock). Never inside `views_gone`. The design states for each wait (entry, exit, hand-back wait at the take, unmap) which locks are held: none of `merging`, the lease mutex, the views lock, the mapping lock, `QUEUE_ORDER`. Note `card_gather` holds `QUEUE_ORDER` through the take (S/host.rs:8769-8805): the hand-back wait of 1d must not sit there.

**O5. The design does not use the count run that exists, and that run fails the design's own conditions. HOLDS, P1.**
- MEASURED (run 20261130-215509, ZEROCOPY-NEXT.md:439-447). The design still lists this run as to do (7a, 2f, section 8).
- 2f asks "flagged but equal to the twin near 0". The run has 300 of 885 in-scope flagged pieces equal to the twin. Either the twin is wrong or the hash flags too much. Until explained, 2c/2d rest on a twin not shown exact.
- Partial dwords: half 0.37 M + lone 0.74 M of 5.0 M changed dwords a frame. So about 1.1 M title loads a frame go through the 2d blend path, not a rare case.
- Scope: 885 flagged pieces a frame in scope, about 673 out of scope (not view memory 489, class 121, lazy 59, no twin 4). 7e's "69 % of pieces" and "9 ms to 4 ms" are not supported by this.
- Budget: 1024 MB refused 182 twins and 2032 parts. Twin upkeep is 75 MB refill + 43 MB follows a frame. Working set 18.3 GB against 5.6 GB, unexplained.
- Smallest change: redo 2f, 7e and unknowns 3-9 from run 215509. Explain the 300 and the working set before any store run. Set the budget from the run.

**O6. Hand-back waits are full settles, and the count run says the cause is common. HOLDS, P1.**
- DESIGN 1d: M's take waits until the block's `card_until` is consumed. With 100+ lists in the air and a hot block declared by nearly every flight, that is a settle of everything.
- MEASURED (run 215509): per frame, declared pieces out of scope: lazy 714, class 431, no twin 170. If one of them shares a title block with a card block, every frame waits.
- After the wait the block is the CPU's (`cpu_until > consumed`) and only the 5 s entry settle brings it back. So: thrash, or no saving for that block.
- Smallest change: before S6 is built, add one counter to the count build: card-candidate blocks that an out-of-scope declared piece also touches, per frame. Then rule: such a block is never given to the card (decided at the take, no wait). A block that needed a wait is barred for N seconds.

**O7. Part S5 is too large for one agent, and two tests cannot catch their fault. HOLDS, P1 (build), P2 (tests).**
- S5 touches `merge_under_writes`, refresh, `placed_copy`, place.rs, card_steps.rs, `record_sync`, the from_writers follow and a new pull.rs, plus the audit of O2. That is the half where every fault of the stretch class lives.
- S1's unit tests replay event sequences on a model. They prove the table, not that every code path asks it. O2 is a path they cannot see.
- The gate (section 5) cannot see O1, O3 or O4: they are host-order faults, not card faults. It needs no change for them; a host test does.
- The gate reports X "not gating". Then nothing bounds the 2d window. The pass's own counters cannot see such a loss (MEASURED, MAX-WAVE1-CHECK.md §2 and §5: 42-55 CPU bytes lost per 64 KiB landing, unseen by the pass).
- Smallest change: split S5 into S5a (shadow.rs readers and writers of staging, with the audit list in the hand-off) and S5b (pull lists, `record_sync`, forced runs). Add WARP host tests: O1 timeline, O3 hand-back with a pending pull, unmap during a queued pass with a CPU landing pending. Give X a stop threshold (for example: above 1 lost per million CPU stores, stop and take 2b for lone bytes).

**O8. One kit claim is labelled KIT but is an inference. HOLDS, P2.**
- KIT ([kit-ref:0238014e], the part on encrypted memory and partial writes): a GPU write smaller than the encryption block is done as a read of the block, a change and a write back; it costs bandwidth. The page is about cost. It does not say that bytes the GPU did not name keep a CPU value stored at the same moment.
- 2a bullet 3 draws "a GPU store changes only the bytes it names" from it. The page even shows the console itself doing a read-modify-write there.
- Smallest change: relabel as DESIGN inference. This helps 2d (a console title cannot rely on byte-exact racing there), but only for encrypted memory.

**O9. `OpenExistingHeapFromAddress` on parts of a view is outside what its page describes. HOLDS, P2.**
- KIT ([kit-ref:c8c880df] and [kit-ref:ccdbce55], PC API pages in the kit): the heap wraps a whole VirtualAlloc region; system memory, cross-adapter; meant for diagnostics.
- MEASURED: parts of a section view work on driver 616.56 only. 8,192 UAV slots of such heaps and `ExecuteIndirect` per layer are not measured.
- Smallest change: the gate also opens 2,800 parts and binds them all once; a start-up probe turns `store` into `count` when the open or the first store fails.

### Objections that FAIL

- **Partial dwords lose a neighbour byte (2d).** FAILS as a design fault. Today's CPU landing does the same blend per 32-byte block (S/safecopy.rs:103-115). "would blend" over the whole flight bounds the loss in the short window from above. It stands only if "would blend" at `count` is a hard gate in 7a (change 5) and X has a threshold (O7).
- **Fault a and fault b as written (1h, 1i).** FAIL. The lease excludes both orders, if every path asks it (O2, O3).
- **Twin drift through from_writers, placed copies, card steps.** FAILS for exact forced runs. Forced stores with the twin taking the card's value (3c) and the follow (3b) close it. The whole-piece force is O12. The 300 "equal to the twin" of O5 is the open point, not these.
- **Kit sync rule.** FAILS. The pass lands before our fence, and the fence is told only when the card ran the work (S/host.rs:3783-3873).
- **FXC cs_5_1.** FAILS. 32-bit loads and stores and descriptor tables are enough (as S/host/send.rs:63-75 already does).
- **Switch 0 not byte-identical.** FAILS. One flag check per hook is acceptable; the golden test at `0` in S6b covers it. Keep the twins of `count` out of level `0`.
- **Whole dwords: the card wins over a title write made during the flight.** FAILS at P2. Racy on the console too. Keep a counter (title != twin at a whole store costs a load; count it at `count` only).
- **Deadlock between the lease mutex and `merging`.** FAILS if the order is fixed as "merging, then lease" everywhere and no wait holds either (stated in change 4).

### Added after the gate result (W\ZEROCOPY-GATE.md, 22:10) and a second pass over the source

**O10. The store rule of 2d has no line rule, and gapped lines cost about 130 times more. HOLDS, P0 for cost (it blocks any `store` run, not the build of S1/S2).**
- MEASURED (ZEROCOPY-GATE.md 4b): a 64-byte line stored as one run costs 1.4-2.5 ns. A line with gaps between stored dwords (every other dword) costs about 330 ns. Only 1 run and 8 runs per line were measured.
- MEASURED (count run 215509): 885 flagged pieces a frame, 300 of them unchanged, so about 585 changed pieces = about 600,000 lines a frame. Only 57 pieces had no partial dword. How the changed dwords sit in lines is not counted.
- So the pass costs between about 1.5 ms (all lines one run) and about 190 ms (all lines gapped) a frame, before the fence. 7e's "plus 0.3 to 1.0 ms" and the gate criterion "dense 8 MiB at most 1.0 ms" (section 5) test only the dense case. The run of section 7 could not tell a slow card from a bad line shape.
- MEASURED (ZEROCOPY-GATE.md TEST 1): the plain rule is safe on gapped lines. CPU dwords sat in the gaps of lines the pass stored, 0 undone in 6 runs. The slow path is not a line-wide read-modify-write. So the fault is cost only.
- Ruling on gap fill (the card stores the gap dwords too, so the line goes as one run):
  - KIT: legal only in the cached non-coherent class, for a line the GPU writes in the flight. There the title must give one writer at a time and think in whole lines ([kit-ref:2ab7229e], cached memory rules). The gap dwords can then be stored from the card side with no title load: title, twin and card agree on them after the pull.
  - KIT: for every other class the kit gives the GPU no right over dwords the shader did not write. DESIGN reading: a gap fill there is a host read-modify-write with no console counterpart.
  - Race: not safe in the other classes. Filling from the card side or the twin undoes every title write since the last pull, with no window at all. Filling from a title load has the load-to-store window. MEASURED (ZEROCOPY-STATUS.md stage 0): a card read-modify-write lost 41-65 % of racing CPU bytes, and 6 % as AND+OR. It is R1/R9 again, now for whole dwords the flight never touched. It is wider than 2d's blend, which only risks the other bytes of a dword the shader did write.
  - "Leave gapped lines to another path" is not open for a card block (1b, 1e). It would be option (i) of 2b with its order fault.
- Smallest change, in this order:
  1. Count build: per frame, lines of changed dwords by shape (one run / two runs / three or more), split by memory class. Card side only, no stores. It rides in the next count run.
  2. Gate: time 2, 3 and 4 runs per line, a gap on the 32-byte boundary, and scattered single title loads (the 2d partial path; the gate's read rows read every dword).
  3. Then pick. Gapped lines under about 3,000 a frame (1 ms): keep 2d as it is. More: gap fill from the card side for the cached non-coherent class only. A block whose gapped lines in other classes stay over a cap is not given to the card at the next take (decided from its last flights, no wait, same rule as change 6).
  4. Section 5 and 7f get a criterion for it: pass time per frame on the card, with the line shapes in the frame line.

**O11. The lease is keyed by title address, but one page can be shown at several addresses. HOLDS, P1 (P0 if the counter below is not 0).**
- KIT: the same physical pages may be mapped many times ([kit-ref:e9704767], remarks).
- MEASURED (code): the view map keeps a list of title addresses per section page and counts pages shown twice (Z/inplace.rs:504-520, `pages_twice`).
- DESIGN 1c keys the table by title block number. A copy over the second address has another block number. Its `merge_under_writes` compares the page against its own staging while the pass stores it: fault a. Its CPU landing writes the page with a pass pending: fault b.
- Smallest change: key the lease by (section, offset / 64 KiB). The plan already resolves that (`Cand::at`, Z/host/inplace_land.rs:1428). Or: a block with a page shown twice is never the card's, counted.

**O12. More than 8 forced runs forces the whole piece, and that undoes title writes for good. HOLDS, P1.**
- DESIGN 3c: over 8 runs, every dword of the piece's hashed range lands the card's value whatever the twin says, with no title load (mask full, 2d).
- Timeline: the title writes dword d of that piece (not a copy destination) after the flight's pull. The pass stores the old card value over it and into the twin. Title, twin and card now agree. The pull never sees it. The title broke no rule: the GPU never wrote d.
- Exact runs are fine: those bytes are the copy's, and a title write there races on the console too.
- Smallest change: no whole-piece force. The forced-run list has base and count in the record already (S2): let it be as long as needed, or join runs only across gaps of 0 bytes. WARP test: 9 runs in a piece, a title write between them survives.

**O13. Plan numbers have holes, and `consumed` moves only over a contiguous prefix. HOLDS, P1.**
- MEASURED (code): `card_gather` takes the next number and then returns `None` when nothing is declared or dirty (S/host.rs:8769-8782). `card_take` returns `None` after numbering when the card work is not ready (8798-8800). `card_record` can return `None` (8851). None of these reach `card_done`.
- DESIGN 1c: `consumed` is the highest number with every plan up to it done. With the queue's numbers, the first hole stops every flip and hand-back for good.
- Smallest change: the lease gives its own number only when a plan is certain to reach `card_done`, or every early return marks its number done. S1 unit test: a number that is taken and dropped does not stall `consumed`.

**Addition to O1 (raises it to P0 for placed copies).**
- MEASURED (code): a placed copy's bytes are written into title memory by the CPU when its submission is prepared, and the header says draws ahead of the copy must not read them (S/host/place.rs:5-32).
- With the pull, flight M's prelude runs on the card after flight M+1 was prepared. If the page is on M's pull list, the pull moves M+1's copy bytes to the card ahead of M's draws. This is the host's own early write, not a title race. The kit does not excuse it.
- The s/s0 rule of O1 answers it (a snapshot at M's prep is older than M+1's write). A plain count gate does not. So change 1 becomes: build the prep snapshot rule, and add the WARP test "a draw ahead of a later submission's placed copy reads the old bytes with the page on the pull list".

**Ruling on the 300 of 885 "flagged but equal to the twin" (extends O5).**
- MEASURED (code): "flagged" is bit 0 of a compare word of any range that holds the piece (Z/host/inplace_land.rs:402-408, entries per slot at 1448-1450). "Equal" is 0 changed dwords of card against twin over the piece's bytes inside the twin (`piece_bytes`, 1446, 1456). A write of the same value changes no hash, so it is not a reading of this number.
- Benign reading: the flag is wider than the piece. A compare word covers a range that holds other pieces or bytes outside the twin's part of the piece, or the hash from before is older than the twin. Then the cost is only wasted candidates.
- Bad reading: the twin is ahead. It took the flight's bytes before the count (a refill or a follow ordered after the shader's write), or the count covers fewer bytes than the hash. Then a store pass would find nothing to store and the shader's bytes would never land. That is a lost landing, P0.
- The run cannot tell them apart. "GPU/CPU listed mismatch 0" checks the list, not the bytes.
- The check: at `count`, for every flagged-but-equal piece, fetch it and run today's CPU compare against the CPU side (the cross-check path already fetches). CPU also finds 0 changed bytes: benign. CPU finds changed bytes: the twin is ahead or the range is short; stop. Also count how many of the 300 share a compare word with a piece that did change. Gate the store run on "CPU found changes in a flagged-but-equal piece" = 0.
- Until that number exists, 2f is not met and the twin-exactness premise is open, not broken.
- The other figures of that run: whole 78 % / half 7 % / lone 15 % means about 1.1 M title loads a frame in 2d (not timed as scattered loads, O10 step 2). 182 twins refused at 1024 MB means the budget must come from the run before 7b is fixed.

### Verdict

BUILD WITH CHANGES: (1) the pull uses the prep snapshot rule (s/s0), with the placed-copy order test; (2) add `same_as_reference` / `title_wrote_in` and every reader of `Shadow::data` to 1e and S5; (3) hand-back runs the pending pull or clears "taken", plus the None and cancel rules; (4) move the unmap settle ahead of the mapping lock and out of `views_gone`, and state the locks held at every wait; (5) redo 2f, 7e and section 8 from count run 215509, add the flagged-but-equal CPU check and gate on it, explain the 18.3 GB working set, make "would blend" a hard gate in 7a; (6) no hand-back wait for blocks shared with out-of-scope pieces: keep them on the CPU, counted first; (7) split S5 in two, add the host tests, give X a stop threshold; (8) relabel the 2a bullet 3 claim and add the 2,800-part probe to the gate; (9) count line shapes per class and time 2-4 runs per line before S3's store rule is fixed, gap fill only for the cached non-coherent class, a pass-time criterion in sections 5 and 7f; (10) key the lease by section page; (11) no whole-piece force; (12) lease numbers without holes. S1 (with 10 and 12), S2 and the count and gate additions can start now; S3's store rule waits for change 9; S5-S6b wait for changes 1-6; no `store` game run before changes 5 and 9 have their numbers.

---

## FINAL BUILD PLAN (2026-11-30, folds REFUTE 2 with O1-O13; design only)

What I did: read and design only, and this section. No build, no cargo, no game, no git, no post. `build-zerocopy` and `build-zerocopy-gate` were read, not touched.
Copy-back by memory class stays a dead lead (authors told on upstream [#3838](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/3838) at 21:41, WORKBOARD). This plan is zero copy only.
Sources I checked myself for this section: REFUTE 2 above (all of it, O1-O13 and both verdicts); ZEROCOPY-NEXT.md "COUNT RUN" (run 215509, lines 439-447); ZEROCOPY-GATE.md (G/ below, gate commit c7594d131); the count-fix diff now uncommitted in `build-zerocopy` (read only); the code lines cited; the kit pages cited; scout drop 2215 (no zero-copy fix; #3641 shader page marks = WATCH, not in Z1).
Paths: S/, Z/, K/, L/ as above. G/ = `W\ZEROCOPY-GATE.md`. H/ = `W\build-zerocopy\crates\victory-hle\src\modules\xmem.rs`.
Labels: KIT, MEASURED (test, run or code line), DESIGN (proposal).

### F0. Status, first

> REVISION 3 replaces this list: see R3-0 (P1 is ready only with the edits of R3-12).

- **Part 1 is READY TO BUILD**: the lease table with the reference rules (P1). Host only, not wired, unit tests only. It touches no file in `build-zerocopy`.
- **Not ready**: anything that stores into title memory or is wired into the host (P4-P10). It waits for count run 2 and the decision table F3.
- No objection is left at REDESIGN. Three points cannot be answered from code and kit. They are measurements, and each has a gate in F3:
  1. **Store cost.** MEASURED (G/ §4b): a 64-byte line with gaps between stored dwords costs about 330 ns, 130 times a line stored in one run. The line shapes of real landings are not counted. If gapped lines are many, the pass costs milliseconds before the fence. This can cut Z1 to dense blocks, or stop it (G3, G4).
  2. **The 300 of 885 flagged pieces equal to the twin.** The code does not show the cause. If the twin is ahead of the card, a landing would be lost. A CPU check decides it (G1).
  3. **The 18.3 GB working set** at `count` (5.6 GB in an earlier dev.2 run). The count-fix agent's memory line measures it (G7).

### F1. Review changes and what this plan does

> REVISION 3 replaces change A's pull rule, change I's probe target and part of changes C, F, G, K and M: see R3-14.

| Review change | This plan | Where |
|---|---|---|
| (1) prep snapshot pull, placed-copy test | change A: snapshot at the take, applied per byte against the twin and the title | P1 rule, P5 pass, P8 take |
| (2) `same_as_reference` and every reader of staging | change B | P7 |
| (3) hand-back with pending pulls, None, cancel | change C | P1 table, P9 |
| (4) unmap settle before the mapping lock; locks at every wait | change D | P1 table, P10 |
| (5) use run 215509; flagged-but-equal check; 18.3 GB; would blend as a gate | change E, F3 | P2, F3 |
| (6) no hand-back wait for shared blocks | change F | P1 table, P8 |
| (7) split S5, host tests, X threshold | change G | P7, P8, P9, P10, P6 |
| (8) relabel 2a bullet 3; 2,800-part probe | changes H, I | this text, P3, P4 |
| (9) line shapes, gap fill only for cached non-coherent, pass-time criterion | change J | P2, P3, P5, F3 |
| (10) key the lease by section page | change K | P1 |
| (11) no whole-piece force | change L | P4, P5 |
| (12) lease numbers without holes | change M | P1 |

**Change A (O1 and its placed-copy addition): the pull carries a prep snapshot, applied per byte against the twin and the title.**
- DESIGN. At the take of flight M, beside `send::take` (S/host.rs:8804, under QUEUE_ORDER as today): for each page on a copy's pull list, read the journal's generation g, copy the page's title bytes s into M's own memory as `send::take` does for sends (S/host/send.rs:1-20), and mark the page taken at g. This is the only place a card page is marked taken.
- DESIGN. M's pull pass, in M's sync prelude after the sends and before the rehash loop. Per byte, with s (snapshot), r (twin), t (title memory, loaded when the card runs it), c (card side):
  - applied = s != r and t != r;
  - card := c with the applied bytes of s; twin := r with the same bytes; one 32-bit store each, into card memory only;
  - counted: late (t != s: the title or our early write changed it after M's prep), held back (s != r and t == r).
- The cases (X = a title write before M's prep unless said):

| Case | s | t | r | Applied | Right? |
|---|---|---|---|---|---|
| 1 title wrote X, stable | X | X | old | X | yes |
| 2 title wrote X, then X+k after M's prep (O1) | X | X+k | old | X | yes: M sees X; the journal saw X+k after g, so M+1 pulls it |
| 3 title wrote only after M's prep | old | X+k | old | none | yes: M sees old; M+1 pulls |
| 4 a pass landed c2 into a dword after the snapshot | old or c | c2 | c2 | none | yes: the newer landing stays |
| 5 a pass landed c before the snapshot, none after | c | c | c | none | yes |
| 6 pass N landed c before, pass N+1 landed the old value back after | c | old | old | none | yes |
| 7 M+1's placed copy wrote its bytes into title memory at M+1's prep (O1 addition) | old or X | copy bytes | old | old side only | yes: M's draws read what was there at M's prep (S/host/place.rs:5-32) |
| 8 title wrote X, then wrote the old value back after M's prep | X | old | old | none | **no**: M sees the old value, for one flight. Counted inside "held back" (not separable from case 4) |
| 9 the title wrote byte 1 while a pass blended byte 0 of the same dword (2d) | per byte | | | per byte | yes, because the rule is per byte |

- Case 8 is the one known loss. It is a one-flight view. No title byte changes.
- Why not the review's s/s0 (s0 = the page's last snapshot): a page on the pull list because the title wrote one dword can hold another dword that only shaders write. Pass N lands c into it before M's take, pass N+1 lands c2 after. Then s = c differs from s0, s/s0 applies c over c2 on the card, and the card is a flight old. With r and t, t == r = c2 and nothing is applied (case 4).
- MEASURED (code): today's sends are prep-time snapshots on purpose (S/host/send.rs:1-20). Change A keeps that meaning for card blocks.
- KIT: on the console the GPU reads title memory when it runs; a title that keeps the one-writer rule never sees the difference ([kit-ref:2ab7229e]:93). The host runs up to 143 lists late (L/:17293), so prep semantics are kept on purpose.
- So the count gate of review change (1) is not needed for correctness. "Late" and "held back" stay counted at every level (G6).
- Tests: P1 (rule cases 1-9), P8 (WARP, through the real take: the O1 timeline; and "a draw ahead of a later submission's placed copy reads the old bytes with the page on the pull list").

**Change B (O2): no CPU compare of title against staging in a card block.**
- `Shadow::same_as_reference` (S/shadow.rs:5656-5687) returns None for a range that touches a card block. MEASURED (code): None gives `TitleWrote::Unknown` (S/shadow.rs:4215-4224), `holds()` is false (4208-4210), and the from_writers plan is made again or waits, as today for Unknown (S/host.rs:10799-10816, 10823-10834). Counted: "title-wrote asked of a card block".
- The journal half of `title_wrote_in` (S/shadow.rs:5638-5642) stays. It is right for card blocks: a page is marked taken only at its snapshot (change A), and the from_writers copies of a later submission are recorded behind that pull in queue order (S/host.rs:10780-10792).
- `refresh_check` (S/shadow.rs:6453-6480) skips card blocks.
- The audit (P7), every read and write of `Shadow::data`. MEASURED (grep of S/): 29 sites in shadow.rs, 1 in host.rs. By function: `stale_pages` 1170; `writing` 5281-5304; `copy_back_with` 5369; `relay_merge` 5442; `differing` 5491; `same_as_reference` 5681; `merge_under_writes` 5972; `merge_page_under_writes` 6190, 6198; `refresh_check` 6470; `take_landed_in` 6627; `take_now` 6699; `copy_now` 6749-6754 (with `card_held` 6885); `placed_copy` 6863; `card_data` 6873; `card_differs` 7059; `card_merge` 7078; `card_merge_relay` 7146; `land_card` 7294, 7305; `lazy_lander` 7332; `land_back` 7376; tests 7555, 7626, 10985; S/host.rs:17796 (test). Each gets a ruling in P7's hand-off: gated, skipped for card blocks, or unreachable for them (with the reason).
- Counter "CPU reads or writes of staging in card blocks": 0 in every test and in the run (stop rule).

**Change C (O3): hand-back never loses a title write.**
- A page goes on the pull list without being marked taken. Until its snapshot it still reads as "written since taken".
- Hand-back copies twin to staging only when `card_until <= consumed`. Every snapshotted pull extended `card_until` to its plan, so it has run before the copy.
- At a hand-back the block's pull-list pages never snapshotted are dropped from the list and given back. They still read as written, so the CPU path (`merge_under_writes` or the refresh) takes them from title memory into staging and sends them, as for any CPU block.
- A block that turned CPU between `merge_under_writes` and the take: its pull-list pages are compared and sent the CPU way at the take (the page step of `merge_under_writes`, under `merging`), before `send::take`. The flight does not miss the write.
- `watch::writes` returns None (S/shadow.rs:5942-5945): every page of the card blocks in the range goes on the pull list (whole-block pull, 16 pages; counted "pulls by unknown journal"). CPU blocks in the range keep today's rule (return true: settle).
- Cancel rule, natural hand-back H (a cool block: not declared for 2 s, no pull page pending; its copy rides in H's prelude): at H's consumption, under the lease mutex, the bit clears only if `card_until == H`. If a later take recorded a pull or an in-place landing first, H is cancelled: the block stays the card's. Staging then holds the twin's old bytes, which nobody reads while the block is the card's. Counted "hand-backs cancelled".
- Hand-back at a settle (exit, unmap, residual return): `card_until <= consumed` first, so no pass or pull of the block is pending. The copies go on a queue of ours that waits on no title fence (a copy queue), and the settling thread waits for that fence only (DESIGN estimate well under 1 ms; not measured). Then the bits clear. A take that meets a block in this state waits for that fence before `card_gather` (no lock held). If the host has no such queue, P10 uses the main queue right after the settle and says so.

**Change D (O4): the unmap settle runs before any lock; locks are stated at every wait.**
- MEASURED (code): `views_gone` runs under the views write lock (Z/inplace.rs:525; `views_mut` 392), called from `title_memory_changed` (Z/watch.rs:6471), inside the mapping lock that xmem takes first (H/:374, 392; `title_memory_remapping_in` at 1554, 1630, 1780, 1830-1836, 1875, 1928; unmaps at 2096, 2445). xmem holds its own table lock `physical()` around them too (H/:1538 for XMemMapPhysicalPages).
- DESIGN. New entry `victory_gpu::title_memory_will_change(at, len, shown) -> WillChange`. xmem calls it at the top of every entry that unmaps, remaps, maps or frees title memory, before `physical()` and before any victory lock. `shown` = the section pages a map call will show (for change K). It:
  1. marks the card blocks in `[at, at+len)` and the leased blocks among `shown` "changing" (lease mutex, briefly): no flip, no snapshot for them;
  2. waits with no lock held until their `card_until` is consumed, as `settle_now` waits (Z/host.rs:6487-6513: the lander never takes the submission lock), bound 250 ms;
  3. hands them back (change C, settle form);
  4. returns the guard; xmem drops it at the end of the call. The blocks may be leased again after, if still mapped once.
- On the bound: set the "gone" word of the blocks' parts before returning (the pass skips stores to a gone part and counts them), warn once, count. The bound exists because a flight may wait on a title fence that the title signals after this call.
- A free by address, where only xmem's table knows the range: read the range first without holding `physical()` across the wait. P10 lists every xmem site with its range source.
- `views_gone` and `title_memory_section_gone` never wait. They only check. A removed page in a block still leased sets the gone word, warns once and counts "unmap of a leased block not settled ahead" (stop rule: must stay 0).
- Locks held at every wait:

| Wait | Thread, place | May hold | Never holds |
|---|---|---|---|
| unmap / remap / map pre-hook | title thread, top of the XMem entry | nothing | `merging`, lease mutex, views lock, mapping lock or stripes, QUEUE_ORDER, xmem `physical()` |
| entry settle (store switched on live) | prep thread, top of `card_take` / `card_before`, before `card_gather` | the submission lock if its caller holds it (as `settle` does today) | the same |
| exit settle (switched to 0) | the same | the same | the same |
| residual return (change F) | the same | the same | the same |
| hand-back fence at a settle | the settling thread | nothing | the same |
| take meeting a block whose hand-back fence is pending | prep thread, before `card_gather` | the submission lock if held | the same |

- Lock order where nobody waits: QUEUE_ORDER, then `Shadow::merging`, then the lease mutex. Never the reverse. Nothing is taken while the lease mutex is held. P1 writes it in the module text; P7 and P8 check by grep that no path breaks it.
- The hand-back wait of 1d inside the take under QUEUE_ORDER (S/host.rs:8770-8806) is gone (change F).

**Change E (O5 and the 300 ruling): the plan rests on run 215509 and count run 2.**
- 2f, 7e and section 8 are replaced by F3 (gates on count run 2) and F5 (unknowns).
- Baseline, MEASURED (run 215509, ZEROCOPY-NEXT.md:439-447; safe pair, 32 lists, copy-back of everything): in scope 885 flagged of 4,185 declared, 300 of them equal to the twin, so 585 changed; out of scope flagged 673 (not view 489, class 121, lazy 59, no twin 4); changed dwords whole 3.89 M, half 0.37 M, lone 0.74 M (5.0 M = 20 MB); twins 96 (435 MB card), refused 182; parts over budget 2,032; refill 75 MB + follows 43 MB a frame; pass 0.43 ms; working set 18.3 GB.
- 7e redone, DESIGN estimate: changed pieces that could go in place = 585 of 1,258 flagged (46 %), not 69 %. Upper bound before any exclusion: (fetch 2.8 + merge 4.9 ms, MEASURED at 256 lists, ZEROCOPY-STATUS §4) × 0.46 = about 3.5 ms saved; copy-back about 9 down to about 5.5 ms at best. Change F's exclusions and the cost cut of G3 lower it. Run 215509 was at 32 lists, run 2 is at 256.
- GPU cost model, MEASURED (G/ §4a-4b): dense lines about 1.4 ns, one-run lines about 2.5 ns, gapped lines about 330 ns; title reads about 45 GB/s. 20 MB a frame in dense lines is about 0.45 ms. Every 3,000 gapped lines add about 1 ms.
- The 300 equal pieces. MEASURED (code, my reading): every range sent up is hashed again after the sends (Z/host.rs:9040-9075, the loop over `dirty`, scatter words included), so un-hashed sends are not the cause as far as I read. One lead to check: only a flown submission's compare stores its hashes (S/host.rs:8734-8736); a piece flagged against an older hash would equal the twin. Run 2 decides it (G1, G2). Equal pieces store nothing, so by themselves they cost card reads, not bytes.
- "Would blend" is a hard gate (G5). The count-fix diff already counts, per CPU merge, partial dwords whose unchanged bytes are not title memory's (uncommitted `partial_at`, `CPU_PARTIAL_OTHER`). That is an upper bound of blends.
- The budget for 7b comes from the count-fix "budget for full coverage" line (uncommitted `full_coverage`), not 1024 MB.

**Change F (O6): no wait at the take; a leased block never needs a CPU landing.**
- DESIGN. A block flips to the card at a take, with no wait, only if all hold:
  1. every declared piece of it in this flight is in scope with a twin;
  2. no out-of-scope declared piece touched it in the last 10 s (a per-block stamp set at every take, for the reasons lazy, class, not view, capture, not compared, no twin, no room);
  3. `cpu_until <= consumed`; not changing, not returning, not barred;
  4. shown at one title address only (change K);
  5. its gapped lines per landing under the G3 cut (from run 2, later from the store build's results), unless its class is cached non-coherent (change J);
  6. no blended dword in the last 10 s, if G5 fails.
- Once leased, every later declared piece of the block lands in place:
  - lazy and capture are turned off for ranges over a leased block (1g);
  - a new copy over a leased block gets its twin at once, over the budget if needed (counted "twins over budget for leases");
  - leased pieces get arena room first; new flips stop when leased pieces reach the arena's room (counted "at cap");
  - picked, attr_skip and land_never pieces are landed by nobody, so no conflict.
- Residual (the card refuses a new twin, or a range that is not compared appears over a leased block): the take marks the block returning, waits before `card_gather` with no lock (table of change D), the block hands back (settle form), then the flight lands it on the CPU. Counted by reason. Bound 250 ms, then a warning every 250 ms. In the judging run the first one is a STOP-RUN. A returned block is barred for 30 s.
- Why the residual must wait: staging has to equal the card side as the title gave it at the moment the block turns CPU, and later pulls keep changing the card side. I found no wait-free order that keeps both. The rules above make the residual rare by construction.
- Counted first in run 2 (G9): candidate blocks also touched by out-of-scope declared pieces, by reason.

**Change G (O7): S5 split; host tests; X threshold.**
- S5 becomes P7 (shadow.rs readers and writers of staging, the audit of change B) and P8 (pull lists, snapshot at the take, `record_sync`, forced runs, the from_writers follow).
- WARP host tests: the O1 timeline and the placed-copy order (P8); a hand-back with a pending pull page (P9); an unmap during a queued pass with another block's CPU landing pending: the pre-hook waits, no store after it returns, no deadlock within the bound (P10).
- X threshold in the gate (P6): above 1 CPU byte lost per million CPU stores in the X case, stop and design option (i) of 2b for lone bytes (not built now).
- P1's model tests prove the table. P7's audit table proves that every path asks it.

**Change H (O8): relabel.** 2a bullet 3 is a DESIGN inference, not KIT. KIT ([kit-ref:0238014e]:398-410): a write smaller than 16 bytes to encrypted memory is done as a read, a change and a write of the 16-byte block, and costs bandwidth. It promises nothing about CPU bytes stored at the same moment. No effect on the pick: 2d keeps the title's other bytes by its own load, as `safecopy::merge` does (S/safecopy.rs:82-137).

**Change I (O9): scale probe.** P3 opens 2,800 parts of 64 KiB, binds them in one descriptor table of 8,192 slots, stores through each once, with `ExecuteIndirect` per layer. P4 adds a start-up probe: at the first `store`, open one part and store one dword; on failure the level acts as `count`, with a warning.

**Change J (O10): line shapes decide the cost; gap fill only where the kit allows it.**
- KIT: for cached non-coherent memory the title must give one writer at a time and think in whole 64-byte lines; partial line writes cannot always be ensured ([kit-ref:2ab7229e]:89-94). The other classes get no such line rule.
- DESIGN. In a cached non-coherent block, a line with at least one stored dword is stored whole: the gap dwords take the card side's value, no title load. After the pull, title, card and twin agree on them unless the title broke the line rule.
- DESIGN. In other classes gaps are never filled (it would undo legal CPU stores; MEASURED stage 0, ZEROCOPY-STATUS.md:10: a plain card store over bytes the CPU was racing lost 41-65 % of them, AND+OR about 6 %). Their gapped blocks are leased only under the G3 cut (change F rule 5).
- P2 counts line shapes per class (if the count-fix commit lacks them). P3 times 2, 3 and 4 runs per line, a gap on the 32-byte boundary, scattered single title loads (the 2d partial path) and a whole-line store. 7f gets a pass-time criterion (F6).

**Change K (O11): the lease is keyed by section page.**
- KIT: one physical page may be mapped many times ([kit-ref:e9704767]:60). MEASURED (code): the view map keeps the title addresses per (section, 64 KiB offset) and counts pages shown twice (Z/inplace.rs:504-512, `pages_twice`).
- DESIGN. Key = (section, offset / 64 KiB), resolved at the take (`page_sections`, Z/inplace.rs:469; the plan already has it, `Cand::at`). A block shown at two title addresses is never leased (change F rule 4, counted). So a leased block has exactly one title address, and the per-copy mirror can stay by title address.
- The pre-hook (change D) also gets the section pages a map call will show, and settles a leased block about to be shown a second time.

**Change L (O12): no whole-piece force.** Forced runs are kept exactly, as many as there are (the record has a base and a count, P4). Runs are joined only where they touch. WARP test (P5): 9 forced runs in a piece; a title write between them survives.

**Change M (O13): lease numbers have no holes.** The lease table gives its own number (a ticket), under QUEUE_ORDER, at the end of the take, after every early `None` of `card_gather` / `card_take` (S/host.rs:8781-8783, 8799-8801). A ticket dropped before its lists are submitted (for example `card_record` returning None, 8852) marks itself done. Once submitted it moves into the plan and `card_done` consumes it. P1 test: a dropped ticket does not stall `consumed`.

### F2. Build parts, in order

> REVISION 3 replaces these waves and the start conditions: see R3-12.

One coding agent per part (Opus), at most three at a time. 11 agents in all: 10 that build or test, 1 that refutes. BUILD-HOLD only for cargo; full victory-shader suite only in a gap with no queued run. Every brief names its sources: the code graph first; the kit only in briefs for game-visible parts (P5, P6, P8, P10); Exa only for driver behaviour.

| Part | Needs | Worktree and files | Functions | Tests | Gate before what follows |
|---|---|---|---|---|---|
| **P1** lease table and reference rules | nothing | new `W\build-zerocopy-lease` (branch `max/zerocopy-lease` from 09a9de79f): new `host/inplace_land/lease.rs`, `lease/tests.rs`; one `mod` line in `host/inplace_land.rs` | new only | unit (F4) | all pass, API frozen → P7, P8, P9 |
| **P2** count additions | the count-fix agent's commit | `build-zerocopy`: `host/inplace_land.rs` (`COUNT_PASS`, `sum`, `plan`, `LandPlan::done`, `line`), `host.rs` (`card_done`), `land.rs` (`piece_at`), `shadow.rs` (`merge_under_writes`, `update`: page counters only) | see F3 list | WARP: each new counter on crafted pieces | count exe → **count run 2** → F3 |
| **P3** gate additions | nothing | `build-zerocopy-gate`: `host/inplace_land/gate.rs` | card tests | 2/3/4 runs per line, gap at 32 B, scattered title loads, whole-line store, pull shape (4 KiB pages), 2,800 parts in one table, layers | numbers → F3 |
| decision F3 | P2 run, P3 | | | | go / dense-only / stop |
| **P4** slots, page map, probe | F3 go | `build-zerocopy`: `host/inplace_land/parts.rs`, `host/inplace_land.rs` | `Parts` (pin per leased block), new slot heap (8,192), candidate record 64 B (slot, part offset, forced base and count, layer, class), probe | WARP: scattered page slot, refusal keeps CPU, pinned part not evicted, retiring bytes counted, probe failure → count | → P5 |
| **P5** store and pull passes | P1, P4 | `host/inplace_land.rs` (or new `host/inplace_land/pass.rs`) | `STORE_PASS` (2d + gone word + change J + change L), `PULL_PASS` (change A), `record_store`, `record_pull`; `count` level = full pass with loads, no stores (exact would-blend, late, held back) | WARP, against P1's rules: whole, partial, blend, forced runs, sentinels untouched, twin == card, two layers in order, pull cases 1-9, gone part skipped, at `count` title and staging unchanged | → P6, P8 |
| **P6** gate on P5's shader | P5 | `build-zerocopy-gate` | | section 5 race (W, P, F, C, X kinds) with P5's pass, pull race, X ≤ 1 per million, bus rows with P5's pass | must pass before any `store` game run |
| **P7** staging audit (old S5a) | P1 | `build-zerocopy`: `shadow.rs` | the 22 functions of change B; `merge_under_writes`, `update` (send_changed), `placed_copy` → pull list or forced runs | WARP: the counter stays 0; `same_as_reference` gives None for a card block; journal None → whole-block pull | audit table in the hand-off → P8 |
| **P8** pulls, forced runs, follows (old S5b) | P5, P7 | `host.rs` (`card_take`, `card_before`, `card_gather`, `record_sync`, `record_from_writers`), `host/send.rs`, `host/place.rs`, `host/card_steps.rs`, new `host/inplace_land/pull.rs` | snapshot at the take; pull before the rehash loop; pulled pieces rehashed; forced runs registered at the take; from_writers copies followed into the twin; CPU-turned pages sent at the take | WARP: fault a on two flights; O1 timeline; placed-copy order; copy to 0 counted to 37 ends 37; from_writers bytes not landed twice | → P9 |
| **P9** consumption (old S6a) | P8 | `host.rs` (`relay_card_back`, `card_back`, `card_done`), `land.rs` (`Notes`, `Notes::flush`) | card pieces never fetched; notes without bytes; tickets consumed in order; natural hand-back complete or cancelled; pages given back | WARP: fault b; notes equal a CPU landing of the same bytes; staging == twin after hand-back; hand-back with a pending pull page (O3) | → P10 |
| **P10** settles, xmem hook, switch, line (old S6b) | P9 | `host.rs` (settle reasons entry, exit, residual, unmap), `inplace.rs` (`views_gone`, `title_memory_section_gone`: check only), `watch.rs`, H/ (every unmap/remap/map/free entry), `perf.rs` (level `store`), `host/modmenu.rs`, `release_defaults.rs` | changes C, D, F (residual) | WARP: one entry settle, one exit settle; unmap during a queued pass (pre-hook waits, no store after, no deadlock in the bound); time-out sets the gone word; golden test at `0` (same bytes and counters as the base; no twins at `0`) | → P11 |
| **P11** refute (Fable) | P10 | read only | | | → the judging run (section 7 with F6) |

Waves: A = P1, P2, P3 (P2 starts when the count-fix agent commits). Then count run 2 and F3. B = P4, P7. C = P5, then P6 and P8. D = P9, then P10. E = P11.

### F3. Count run 2 and the decision table

- P2 adds only what the count-fix commit lacks, from this list:
  - line shapes of changed dwords per frame (one run / two / three or more; gap dwords), split by memory class;
  - the flagged-but-equal CPU check: for every such piece, fetch it and run today's CPU compare against the CPU side; count pieces where the CPU finds changed bytes; split the equal pieces by cause (shares a compare word with a changed piece / got sends, scatter words or a refill in its prelude / the last compare stored no hash / none);
  - a per-piece cross-check: pieces both counted and CPU-merged in one flight, whole/half/lone per piece, mismatches (fetches later than the flight's end left out);
  - candidate blocks also touched by out-of-scope declared pieces, by reason (G9); candidate blocks shown twice (G10); two copies over one candidate block in one plan (layers); "not compared" pieces over candidate blocks;
  - title-written pages of candidate blocks per frame, and of those, pages written while a flight that declares the block is in the air (G6);
  - an eligibility estimate: fetched pieces per frame in blocks that pass change F rules 1-4 (G4).
- Run 2 (eye-free, about 4 min, can ride in any batch, CLAUDE.md checklist: latest count line + P2; one batch; no tester recipe supersedes it; the answer is the count line within 3 min): `VICTORY_LATE_WAIT_LISTS=256`, `VICTORY_UNIFIED_BACK=0`, `VICTORY_INPLACE_LAND=count`, `VICTORY_INPLACE_LAND_MB=2048`, FRAMEGEN=0, warm good cache; shop front 3 min, a short drive, then `alt` for 1 min (working set per half).
- Gates (hard ones in bold):

| Gate | Measure | Go | Else |
|---|---|---|---|
| **G1 twin exact** | CPU finds changes in a flagged-but-equal piece; per-piece cross-check mismatches | both 0 | stop; find the cause before any store code is wired |
| G2 the 300 | causes of the equal pieces | reported | (cost only once G1 = 0) |
| **G3 cost** | line shapes × P3's per-shape costs + partial loads × P3's load cost, for blocks that pass change F | ≤ 1.0 ms a frame | cap non-CNC gapped blocks until ≤ 1.0 ms |
| **G4 saving** | eligible share of fetched pieces × (fetch + merge ms in run 2) | ≥ 2 ms a frame | stop Z1 stores; report why |
| **G5 would blend** | `CPU_PARTIAL_OTHER` per frame (upper bound) | ≤ 0.1 | blocks with blends are not leased (change F rule 6; P5's `count` level per block) |
| G6 pull volume, late | pages per frame | reported | P3 times the pull if above 100 pages a frame |
| **G7 memory** | working set and private bytes, `count` vs `0` halves; full-coverage budget; card free after twins | difference explained by our parts and arena + 0.5 GB; card free ≥ 1.5 GB | explain before any store run; shrink the budget |
| G8 unmaps over unfenced plans | "views moved before the fence ... touched their pages" | reported | sizes the pre-hook waits |
| G9, G10, layers, not compared | counts | reported | excluded by change F; layers: P5 builds them only if not 0 |

### F4. Brief for the first coding agent (P1), ready to hand over

> REVISION 3 changes this brief before hand-over (pull rule, RETURNING snapshots, key, dropped tickets, deferrals): see R3-12's P1 row and R3-14.

```
BRIEF P1 (Opus). Zero copy Z1, part P1: the lease table and the reference rules.
Host only. Nothing is wired. Unit tests only.

W = W

Rules
- Plain short sentences in comments and in your report.
- Do not edit W\build-zerocopy or W\build-zerocopy-gate (other agents build there). Read them freely.
- No game, no push, no post. Commit only on your own branch.
- cargo only while you hold W\play-coolfox\BUILD-HOLD: check none is there (wait if one is),
  create it with one line naming you and the command, delete it after each cargo command.
  Keep C: above 20 GB free.
- Sources, in this order: the code graph first
  (graphify explain "<path>::<symbol>" --graph W\docs\graph\src-current\graphify-out\graph.json;
  it is a snapshot: check lines in your worktree), then the files named here.
  Exa is not needed for this part.

Read first: W\ZEROCOPY-Z1-STORES.md sections 0, 1c-1i, 3c, 4, and "FINAL BUILD PLAN"
changes A, C, D, F, K, M and table F2. Skip the rest.

Setup
- git -C W\build-zerocopy worktree add W\build-zerocopy-lease -b max/zerocopy-lease 09a9de79f
  (this adds a worktree entry only; it changes no file of build-zerocopy).
- Your files, all under crates\victory-gpu\src\host\inplace_land\:
  new lease.rs, new lease\tests.rs, and one line in ..\inplace_land.rs: `pub(crate) mod lease;`
  next to `mod parts;` (line 71). No other existing file changes.
  Nothing calls the module yet: allow dead code in it, with a one-line reason.

1. Reference rules (pure functions; the card passes of P5 will be tested against them)
- bytemask(x): 0xFF in each byte where x has a non-zero byte.
- store_rule(c, r, f, load_title) -> Store { title: Option<u32>, twin: Option<u32>, class }
  c = card side, r = twin, f = forced byte mask, load_title = closure that reads title memory.
  m = bytemask(c ^ r) | f. m == 0: no store, no load. m == FULL: title c, no load.
  Else load once: title (t & !m) | (c & m); class Blended if ((t ^ r) & !m) != 0, else Partial.
  Twin takes c whenever m != 0. Class Forced when f != 0 (counted apart).
- pull_rule(s, r, t, c) -> Pull { card, twin, applied, late, held_back }
  Per byte: applied where s != r and t != r.
  card = (c & !applied) | (s & applied); twin = (r & !applied) | (s & applied).
  late = s != t. held_back = some byte has s != r and t == r.
- line_fill(class) is NOT in P1 (it waits for gate F3).

2. The lease table `Leases` (plain struct; the host will hold it in one Mutex later)
- Keys. Block = (section: usize, index: u64), index = section offset / 64 KiB.
  TitleBlock = title address >> 16 (one per leased Block, change K). CopyId = u64 (Shadow::id).
  Plan = u64 ticket given by the table (change M).
- Tickets. ticket() -> Ticket, strictly rising. Ticket::drop without submitted() marks it done.
  done(plan) marks one plan done; `consumed` moves over the contiguous prefix only.
- Per block: card_until, cpu_until, state (Cpu | Card | Returning{hand_back: Option<Plan>} | Changing),
  title block, copies landing it in place, last out-of-scope stamp (ms), barred until (ms),
  last declared (ms).
- Per copy mirror: mirror(copy) -> Arc<Mirror { any: AtomicBool, blocks: Mutex<sorted Vec<TitleBlock>> }>.
  The table updates it on every flip and clear. Readers load `any` first.
- Pull list per (copy, page): Pending, or Snapshotted(plan).
- Config in new(): bar_out_ms 10_000, bar_return_ms 30_000, cool_ms 2_000,
  entry_every_ms 5_000, max_leased_pieces.

3. Operations (each takes now_ms, so tests are exact)
- take(plan, now_ms, decls, hints) -> Take
  decls: [Decl { block, title_block, copy, scope }], scope = InScope{twin} | Out(reason).
  hints per block: shown_twice, gapped_over_cut, blended_recently.
  Take gives, per declared block: InPlace | Cpu | ForceInPlace{lazy_off, capture_off}
  | MakeTwin{copy} | MustReturn(reason); flips (CPU -> card; the caller refills the twin piece);
  pulls to snapshot now (Pending pages of card blocks -> Snapshotted(plan); card_until = plan);
  natural hand-backs recorded now (cool blocks with no Pending page: card_until = plan,
  state Returning{Some(plan)}); CPU-turned pages (Pending pages of blocks that are CPU now)
  for the caller to send the CPU way.
  Rules: flip only if change F rules 1-6 hold and cpu_until <= consumed, and not at the cap.
  Cpu sets cpu_until = plan. Never Cpu for a block with card_until > consumed.
  Out-of-scope decls stamp their block. Changing and Returning blocks: no flip, no snapshot.
- pull_wanted(copy, page) -> bool. true: block is the card's, page is Pending. false: CPU path.
- journal_unknown(copy, block): its 16 pages Pending.
- on_done(plan) -> Done { cleared, cancelled, pages_back }: after done(plan).
  A natural hand-back H clears only if card_until == H; else it is cancelled (stays Card).
  pages_back = Pending pages of cleared blocks (never snapshotted).
- changing(blocks) -> Option<Plan> (the plan to wait for); changed(blocks) after.
- returning(block) -> Option<Plan> (residual: mark Returning{None}, give the plan to wait for).
- settled(blocks): after the caller's hand-back fence. Bits clear, pages_back given,
  residual returns barred for bar_return_ms.
- entry_due(now_ms) -> bool: at most one entry settle per entry_every_ms.
- stats(): flips, refusals by rule, at cap, hand-backs natural / cancelled / settled,
  returns by reason, pulls by unknown journal, tickets dropped.

4. Module text: who owns a block, the lock order
   (QUEUE_ORDER, then Shadow::merging, then the lease mutex; never the reverse; nothing taken
   under the lease mutex), and that the table never waits.

Tests (lease\tests.rs; no D3D12)
- Rules: pull cases 1-9 of change A, one test each (case 8 shows the known one-flight
  loss and sets held_back). Store: whole (load not called), partial with the title unchanged,
  blend (title keeps its bytes, twin == c), forced equal to the twin (stored), m == 0.
- A small model world: title, card, twin and staging bytes per block; preludes, lists, passes
  and pulls in ticket order; a prep thread; a lander. It drives Leases and the rules.
  - fault a (section 1h) and fault b (section 1i) replayed: impossible;
  - O1 timeline: X before the take, X+k after: M's card at its prelude holds X, M+1's holds X+k;
  - placed copy of M+1 written into title memory at M+1's prep: M still sees the old bytes;
  - hand-back with a Pending page: it comes back in pages_back; after the CPU path,
    staging, card and title agree;
  - journal None: whole-block pull;
  - cancel: a pull after a natural hand-back -> on_done(H) cancels; a later hand-back completes;
  - flip only when cpu_until <= consumed; hand-back only when card_until <= consumed;
    done out of order: consumed moves over the contiguous prefix only;
  - a dropped ticket does not stall consumed;
  - changing, returning, shown-twice, barred and out-of-scope-stamped blocks never flip;
    a take during changing snapshots no page of the block;
  - at the cap no new flip;
  - 10,000 seeded random interleavings (takes, title writes, shader writes, passes, pulls,
    done out of order, changing, journal None, hand-backs). Invariants: no CPU compare or
    CPU landing of a block while a pass or pull of it is pending; no pass or pull of a block
    while a CPU landing of it is pending; at the end title memory equals a serial replay of
    the same events, except bytes the model marks racy (title and shader wrote the same byte
    in one flight) and counted case-8 views.
- Run: cargo test -p victory-gpu --lib inplace_land::lease (under BUILD-HOLD), and
  cargo build -p victory-gpu once: no new warnings.

Hand-off: your final message, and the same as "## BUILT P1" (15 lines at most) appended at the
end of W\ZEROCOPY-Z1-STORES.md: commit hash on max/zerocopy-lease, files, the API as built
(signatures), tests run / passed / failed, and anything of changes A, C, D, F, K, M you could
not express, with the reason. Label MEASURED (test output) or DESIGN.
Stop when done. Do not start P2 and do not wire anything.
```

### F5. What stays unknown until count run 2

| # | Unknown | Answered by |
|---|---|---|
| 1 | Line shapes of real landings, by class; so the pass time | run 2 (P2) × P3's costs (G3) |
| 2 | Whether the twin is exact (the 300 equal pieces) | run 2 CPU check and cross-check (G1, G2) |
| 3 | What our count mode adds to the working set (18.3 GB) | run 2 memory line, `count` vs `0` halves (G7) |
| 4 | Eligible share after change F (out-of-scope sharing, shown twice, not compared) | run 2 (G4, G9, G10) |
| 5 | Would blend, upper bound | run 2 `CPU_PARTIAL_OTHER` (G5); exact only at P5's `count` level |
| 6 | Pull volume and late pages | run 2 (G6) |
| 7 | Two copies over one block in one plan (layers) | run 2 |
| 8 | Unmaps over unfenced plans (pre-hook wait cost) | run 2 (G8) |
| 9 | Full-coverage budget, twins and locked parts | run 2 count-fix line (G7) |
| 10 | All of the above at 256 lists (run 215509 was at 32) | run 2 is at 256 |

Still unknown after run 2:
- the store rate and race in the real layout with P5's pass (P6);
- scattered title loads and 2-4 runs per line on this card (P3);
- residual returns, entry and exit settle cost, hand-back fence time (the store run);
- whether landing in place carries the face and shop-front stretch, or readers do (the store run's picture phase only);
- undeclared shader writes inside hashed ranges (unknown 12 of section 8; later lever: #3641 shader page marks, WATCH).

### F6. Changes to the run of section 7

- 7a: the gates are F3 (G1, G3, G4, G5, G7) and P6. Count-only run = run 2.
- 7b: `VICTORY_INPLACE_LAND_MB` from G7. Lists 256, `VICTORY_UNIFIED_BACK=0`, `store` from launch.
- 7d frame line adds: late and held back, pulls by unknown journal, hand-backs natural / cancelled / settled, returns by reason, twins over budget for leases, at cap, unmaps of leased blocks not settled ahead, line shapes stored, pass time.
- 7e: copy-back about 9 → 5.5-9 ms (change E), GPU per G3 (≤ 1.0 ms by construction).
- 7f STOP-RUN adds: any residual return; any unmap of a leased block not settled ahead; CPU reads or writes of staging in card blocks above 0; pass time above 1.5 ms a frame.

---

## REVISION 3 (after refute 2)

What I did: design only. No code, no build, no run, no commit. This answers O1-O13 of REFUTE 2 with the changed rule for each, concrete enough to build from. Earlier sections stay as written. Each section this revision replaces, in whole or in part, has a one-line note under its heading.

The "FINAL BUILD PLAN" above was appended by another agent at 22:36, after this task was set. It folds the same objections. This revision keeps its part names (P1-P11) and its gates (G1-G10), takes what it gets right, and says where its rules must change (R3-14). Where the two differ, this revision stands. Its P1 brief (F4) must not be handed over as written.

Sources and keys:
- Z/ = `W\build-zerocopy\crates\victory-gpu\src\` at 22:40: branch `max/zerocopy-z1` at 09a9de79f, plus another agent's uncommitted edits (host\inplace_land.rs, inplace_land\parts.rs, rig.rs, tests.rs, land.rs, shadow.rs). Read only. I read every Z/ line cited below there; the line numbers include those edits. H/ = `W\build-zerocopy\crates\victory-hle\src\modules\xmem.rs`.
- The code graph (`W\docs\graph\src-current\graphify-out\graph.json`, snapshot 21:12) was used first, for callers and callees. Its line numbers can be up to about 25 lines off Z/. For calls through a `Shadow` method it often lists no caller (`card_data` has none), so a text search over Z/ completed the callers.
- C/ = count run 20261130-215509: `W\rel045-dev2-check\Mangrove-0.4.5-dev.2-proof\bvh-runs\20261130-215509-mangrove-series-s-play\victory.log`, and its env.txt: `VICTORY_INPLACE_LAND=count`, `VICTORY_LATE_WAIT_LISTS=32`, `VICTORY_LAZY_LAND=1`, `VICTORY_UNIFIED_BACK=0`, `VICTORY_FLIGHT_CAPTURE=0`. The log has 232 count lines, 192 of them in the world (19:56:06-19:59:22).
- GATE = `W\ZEROCOPY-GATE.md` (commit c7594d131). `W\ZEROCOPY-GAP.md` does not exist, so its numbers stay blank.
- K/ = the kit documentation, GDKX 10.0.26100.9661, as in the header. I found the pages through the kit graph (`[kit-dir:d744c3b3]`) and read the paragraphs I cite. Kit content here is in my words.
- Labels: KIT, MEASURED, DESIGN, as in the header. A **named blank** is written {NAME}: a number not measured yet, followed by the count or test that fills it.

### R3-0. Decisions in short (replaces section 0 and F0's list)

1. DESIGN, O11. The unit is a **section block**: 64 KiB of a section, keyed (section serial, offset >> 16). The serial is our own number, given when the runtime announces the section. The handle cannot be the key, because handles are given out again (Z/inplace.rs:401-403). A block shown at two title addresses is never the card's.
2. DESIGN. A block is CPU, CARD, RETURNING or CHANGING (as F4). The card holds it from the take of the first plan that lands it in place until a hand-back completes at a consumption where `card_until` is consumed.
3. DESIGN, O13. Lease numbers are tickets. A ticket is given only after a plan's last early `None`. A dropped ticket marks itself done, undoes its flips and lists its snapshotted pages again.
4. DESIGN, O1. A pull applies a **snapshot taken at the take**, never over the plan's own forced runs, and never over a dword that a pass newer than the snapshot's fence point stored. A 16-bit `gen` per dword, written by the store pass, tells which dwords those are (R3-1). This replaces change A's rule, which has two holes (R3-14 item 1).
5. DESIGN, O2. Every reader and writer of a card copy's CPU side has a rule (table R3-2). Sends are gated in one place: `card_dirty` (Z/shadow.rs:1042).
6. DESIGN, O3. A page goes on a pull list unmarked. It is marked taken at its snapshot. Hand-back follows change C, except that RETURNING blocks are still snapshotted (a snapshot cancels the hand-back).
7. DESIGN, O4. Waits happen only where no lock of ours is held: the unmap pre-hook at the top of the xmem entries, and the entry, exit and residual waits before `card_gather`. The submission lock is the one exception, held as today's settles hold it. Lock order: QUEUE_ORDER → `merging` → views → lease mutex.
8. DESIGN, O6. As change F: no wait at the take. A residual return waits before `card_gather`, is counted, and bars the block. Compare room for leased pieces is reserved at the take, so "not compared" never forces a return (R3-11).
9. DESIGN, O10. Partial dwords follow 2d. Per 64-byte line: a line with one run is stored as is. A gapped line is filled from the card side only in the cached non-coherent class. In other classes it is stored as is under a per-frame cost cap that keeps costly blocks off the card. The per-shape costs are named blanks (R3-9).
10. DESIGN, O12. Forced runs are exact and unlimited in number. The whole piece is never forced.
11. DESIGN, O5/O7/O9/O10. No `store` game run until these all exist: count run 2's gates, the card's per-shape costs, a passing P6 with X at most 1 lost per million CPU stores, and the many-part probe (R3-12).

### R3-1. O1: the pull works from a snapshot taken at the take

**R3-1a. The rule** (DESIGN)
- Where: at the take of plan P, on the prep thread, right after the sends are taken. With `split_send` that is the end of `Host::card_take` (Z/host.rs:8763-8784), after `send::take` (8780) and before `drop(order)` (8782). Without it, the snapshot goes in `card_record` next to `send::take` / `send::prepare` (Z/host.rs:9168, 9202), which run on the prep thread on that path.
- F first. Read the host fence's completed value once (Acquire), before any page is copied. F = the highest lease number whose plan's fence value is at or below it. A ring of (lease number, fence value), filled when each plan is submitted, maps one to the other. Every pass of a plan up to F has run.
- Then the pages. For each copy with a non-empty pull list, each listed 4 KiB page (cut to the copy and the block) is copied from title memory with `copy_mapped` into P's own upload memory. Unmapped pages read as zero, as in `take_now` (Z/shadow.rs:6671). This is how `send::take` takes sends (Z/host/send.rs:1-20, 441-457). The page is marked taken with the journal number it was listed with, the way `copy_stale` marks (Z/shadow.rs:6481-6497), and leaves the list.
- On the card, P's sync list runs the pull after the sends and their barrier (Z/host.rs:9018-9049) and before the rehash loop (9050-9076), one thread per dword of each snapshotted page:
```
s = snap[d]; r = twin[d]; g = gen[block][d]
if d in forced(P):        nothing                              // P's own placed copies and card steps (R3-1c)
else if newer16(g, F):    if s != r: deferred += 1, page bit   // a pass after F stored d: s may be older
else if s != r:           card[d] = s; twin[d] = s; pulled += 1
```
- The pulled pieces join the rehash set, as in 1f.
- `gen`: one 16-bit lease number per dword of each card block, in card memory: a pool slot of 32 KiB per block, keyed like the lease. The store pass writes `gen[d] = n` (its plan's number) for every dword it stores, whether whole, partial, forced or gap-filled. Nothing else writes it: pulls, sends and follows do not. When a block flips to the card, its slot is filled with `consumed` at that take. No later F can be below that value, because F ≥ consumed.
- `newer16(g, F)`: (g − F) mod 65,536 lies in 1..32,767. P1's table makes a take settle if the oldest unconsumed ticket is 16,384 or more behind it. MEASURED for scale: lists in the air peak at 89 at 32 lists (C/:22703).
- Deferrals. When P is consumed, every page with its bit set is listed again, with its taken stamp put back to the one it had before P's snapshot, so a later take snapshots it again. After 8 deferrals in a row a page is not listed again; this is counted as "deferrals given up". It should be 0 for a title that keeps the one-writer rule (next bullet group).

**R3-1b. Why it neither drops a title write nor undoes a newer store** (DESIGN, reasoning; R3-1e tests it)
- If g is not newer than F, every pass that stored d ran before the snapshot was read. So s holds the last landed value or a later title write, and r holds the last landed or pulled value. If s ≠ r, the title wrote d since then: apply it. If s = r, there is nothing to do.
- If g is newer than F, a pass of plan n > F stored d, possibly after the snapshot. Skipping it cannot put an older value over n's.
- A skip delays a title write only when n's shaders also wrote d. Either the title wrote d while n was in flight, or n was submitted after the write. The first is a race on the console too: the kit asks the title for one writer at a time (KIT, [kit-ref:2ab7229e], section on cached garlic, rule 3). In the second case the page was listed at n's own take and pulled in n's prelude, before n's shaders ran. The remaining case, a pass finished but its fence not yet seen when F was read, is the one that re-listing covers.
- The title learns that a flight ended only after our fence: bottom-of-pipe values and fence signals are given after the landing, in order (MEASURED, code: the `settle` comment, Z/host.rs:10470-10479; REFUTE 2 checked S/host.rs:3783-3873). So when the title waits for flight n and then writes d (a counter reset to 0, as in run 20261130-144357), the snapshot sees F ≥ n and the write is applied at once.

**R3-1c. Placed copies: the order rule**
- MEASURED (code): a placed copy writes title memory early only when no flight in the air writes its source or its destination. That flag is `free` (Z/host.rs:13340; `Placed::prepare`, Z/host/place.rs:233-256), and in that case the copy also notes the bytes as written in the journal (place.rs:252). It does this in list order while P is prepared (`run_deferred`, Z/host.rs:13268, step at 13338-13364, called at 11268), before P's take (11325-11329). P's CPU side takes the bytes only after the take (11348-11352).
- MEASURED (code): `inplace_land::written` lists every placed copy and every card step of P into a card copy, free or not (Z/host/inplace_land.rs:846-876). It runs before the take (Z/host.rs:11321).
- DESIGN, the rule:
  1. P's forced runs are the PLACED and CARD_STEPS entries of P's `written` that lie in card blocks, fixed at P's take. P's pull never writes them. P's pass stores them, forced, at P's end. A free copy's early bytes can reach P's own snapshot, because a later refresh step of P lists the page; this rule keeps them from landing ahead of P's draws that come before the copy.
  2. P's snapshot is taken at P's take and never later. P+1's placed copies run while P+1 is prepared, after P's take and on the same thread. So P's snapshot cannot hold them, whatever thread records P and whenever the card runs it.
  3. An earlier plan's free placed copy: its dwords carry g = M after M's pass. A later snapshot whose F is below M skips them. One whose F covers M finds s = r, unless the title wrote them again, because M's pass stored the card's value into title and twin.

**R3-1d. Cost** (DESIGN estimate): the snapshot costs 4 KiB per listed page per take. MEASURED for scale: 193 pages a frame are looked at under flights (C/:22715); the card-block share is {PULL_PAGES} (P2). `gen` takes 32 KiB of card memory per card block, about 90 MB for 2,800 blocks. The pull reads s (upload memory), and the twin and `gen` (card memory). It loads nothing from title memory.

**R3-1e. Tests that catch a reorder** (WARP host tests, P8). In each one, a fence that the test signals holds back a plan's lists.
1. `the_pull_gives_the_title_as_it_was_at_the_take`: title writes X at A (card block), take P, title writes X+1, then P runs. P's probe copy of A reads X. The next plan reads X+1.
2. `a_draw_ahead_of_a_later_submissions_placed_copy_reads_the_old_bytes` (split_send on; REFUTE 2's test): P's page is listed. P+1 is prepared with a free placed copy of 7 into A while P's lists are held. P's probe reads the old value; P+1's probe, behind its copy, reads 7. This test catches a snapshot moved to `card_record` (the sender's thread).
3. `the_pull_leaves_its_own_placed_copy_to_its_place_in_the_list`: one plan P probes A, then runs a free placed copy A := 7, then probes A again, with A's page listed by a refresh step after the copy. The probes read old, then 7, and title memory holds 7 after P. This test catches a pull that ignores forced runs; change A has this hole.
4. `a_store_newer_than_the_snapshot_is_not_undone`: N1 stores Y at d. P's take happens after N1's fence and before N2 runs. N2 stores Z at d. The title, after N2's fence, writes W to another dword of the page. After P: card, twin and title hold Z at d, and W is pulled. This test catches change A's rule and the s/s0 rule.
5. `a_reset_after_the_fence_reaches_the_next_flight`: every flight's shader adds 1 at d, landed in place. The test waits for N's fence, writes 0 at d and takes N+1. N+1's shader reads 0. This test catches an F taken from `consumed` instead of the fence.
6. P1 model test `the_gen_rule_never_puts_an_older_value_over_a_newer_store`: 10,000 seeded interleavings of passes, rule-keeping title writes, takes and card order. The invariant: at every prelude the card side equals the value of the console order. A mutated model that takes the snapshot at record instead of at take must fail it; this checks that the test can catch a reorder at all.

### R3-2. O2: every reader and writer of a card copy's CPU side (replaces table 1e)

MEASURED (code): `data` is a private field of `Shadow` (Z/shadow.rs:205), and its accessors are `pub(crate)`, so nothing outside victory-gpu can reach it. The 36 uses of `.data` in Z/shadow.rs, and the callers of `card_data`, `card_held`, `card_sides`, `card_differs`, `card_merge*`, `land_card`, `title_wrote_in` and `placed_copy` anywhere in Z/, are all in this table. Tests are left out. `Card::staging` (shadow.rs:294) is reached only through `card_sides` (6873-6877).

| # | Path (Z/ lines) | What it does with the CPU side | Card copies reach it | Rule for a CARD or RETURNING block (DESIGN) |
|---|---|---|---|---|
| W1 | `merge_under_writes` (shadow.rs:5881; the reference is the CPU side, 5946-5952) → `merge_page_under_writes` (6110; card branch 6130-6157). Caller: `stale_under_flights` (host.rs:4974, from 10654, 11209, 11232), prep thread, submission lock | compares title with it, writes the changed runs into it and into `dirty` | yes | Under `merging` write (5946): no read or write of the CPU side, no run. The page goes on the pull list with the asking's `now` and is **not** marked taken (skip it in 6073-6081). If the journal returns None (5919-5922) and every busy part lies in card blocks, list every page of those blocks in the range and return "no settle"; otherwise behave as today |
| W2 | Refresh: `update` (6229) → `update_around` (6266) → `update_free` (6389) → `copy_stale` (6481) → `take_all` (6508) → `take_now` (6647; writes 6676-6689), `take_landed_in` (6557; reads and writes 6604-6611), `copy_now` (6722; writes 6726-6748). Also `update_free` with no journal → `copy` (6415), and `resend_ahead` (5780) → `copy` (5816) | takes title into it and marks the runs dirty | yes, only outside declared ranges and `held_in` (6267-6281): a card block's undeclared bytes, and its bytes after its flights landed | Cut each run by the copy's card-block bitmap first: in `copy_stale`, in the no-journal branch of `update_free`, and in `resend_ahead`. Card-block parts are not taken. Their written pages go on the pull list (by the journal's `written`, or all pages when there is no journal), unmarked. `took_whole` (6497) is called for the CPU parts only |
| W3 | `placed_copy` (6830; writes 6840). Caller host.rs:11351, after the take | puts the copy's bytes into it | yes | Card block: return before the write. The bytes are already P's forced runs (R3-1c) |
| W4 | `land_card` (7276; `lazy.land` 7318, `land::piece` 7329). Callers host.rs:9754, 9763 (relay) | merges fetched card bytes into title and the CPU side | yes | The relay never passes in a piece of a block that its plan landed in place (P9). It checks each piece by key, then calls under `merging` read (7281). A debug assert, and the counter "CPU writes into card blocks" |
| W5 | `card_merge_relay` (7128; 7141-7178). Caller host.rs:9782 | the same, for the rest of a piece | yes | Same as W4 |
| W6 | `card_merge` (7066; 7073-7106). Callers host.rs:10104, 10121 (`card_back`, no relay) | the same, without the relay | yes | `store` needs the relay. Without it the level acts as `count`, with a warning (as 1e) |
| W7 | `lazy_lander` (7344), which gives the CPU side to `lazy::slot_for` (7356); `lazy` then lands into it | lands into it | yes | At `store`, a copy with a twin is not lazy: `lazy_copy` is false (host.rs:8868). A lazy copy's pieces are out of scope and stamp their block (change F rule 2) |
| W8 | Runs into `card.dirty`: `card_changed_runs` (6797; callers 6044, 6611, 6689, 6748, 6778 `card_send_whole`, 6787 `resend` ← memory.rs:594, 705; 7106), **and** the direct push in `merge_under_writes`'s `under_lockfree` branch (6015-6039), which bypasses `card_changed_runs` | runs to send from it | yes | Gated where they are taken: `card_dirty` (shadow.rs:1042, called by `card_gather`, host.rs:8749) cuts every run by the bitmap as it stands before this take's flips. Parts in CARD or RETURNING blocks are dropped and counted as "CPU writes into card blocks", which must stay 0 once W1-W7 hold. Blocks that flip in this take still send their runs (1d) |
| W9 | (new) the hand-back copy, twin → CPU side, on the card (R3-3) | writes it | yes | Only while the bit is set, when no CPU path reads it |
| R1 | `same_as_reference` (5633; reads 5658), through `title_wrote_in` (5609; the graph shows this call). Caller `from_writers_stale` (host.rs:10805-10823) | compares title with it | yes | It never reads the CPU side of a card block. Journal untouched → `Untouched`, as now (5615-5620). Otherwise `None` → `TitleWrote::Unknown`, counted apart as "title-wrote test, card block". The from_writers plan then does what it does today for Unknown (host.rs:10829-10840). The rate is {FW_CARD} (P2). MEASURED for scale: 12.17 "page not bytes" a frame (C/:22714) |
| R2 | `refresh_check` (6430; 6447), only with `VICTORY_REFRESH_CHECK=1`, from `update_free` 6400 | diagnostic compare | yes | Skips card blocks |
| R3 | `stale_pages` (1103; 1138), from upcheck.rs:466 | diagnostic compare | yes | Skips the pages of card blocks |
| R4 | `card_held` (6855; 6862), from `copy_now` 6729/6732 and upcheck.rs:604; `card_sides` staging at upcheck.rs:544 | diagnostic read | yes | `store` does not start while `upcheck` is on (warning). `copy_now` never runs on card blocks (W2) |
| R5 | `card_differs` (7048; 7054), from host.rs:4010 (attr_skip verify) | read | yes | Not asked for card blocks; counted |
| R6 | `send::prepare` through `card_data` (send.rs:388, 419), and `record_sync` through `card_sides` when `VICTORY_SEND_OWN=0` (host.rs:9022-9027) | reads it at the dirty runs | yes | Reads only runs that passed W8's gate |
| R7 | `writing` (5183; 5258-5281), `copy_back_with` (5303; 5346), `differing` (5460; 5468), `find_all` (2743; 2751), `relay_merge` (5404; 5419), `land_back` (7381; 7400) | snapshot paths | no: card copies return at 5201 before any snapshot is made, `relay_merge` returns at 5406, `land_back` at 7382, and the others need the snapshot | No rule. A debug assert: "no card side" |
| R8 | `card_whole` (host.rs:8789); twin making (inplace_land.rs:795) | read the card side's hashes or sizes only | — | No rule |

Tests (P7, WARP): `no_cpu_path_reads_or_writes_the_cpu_side_of_a_card_block` fills a card block's CPU side with a canary and runs every row above: refresh with and without the journal, merge under writes (both `under_lockfree` values), placed copy, title-wrote test, `resend`, `card_send_whole`, `refresh_check`. The canary must stay and the counter must stay 0. Then hand back and check CPU side == twin.

### R3-3. O3: hand-back (replaces 1d's card-to-CPU rules; amends change C)

Change C stands, with one fix and two additions.
- DESIGN (as change C): a page goes on a pull list without being marked taken. Its taken stamp is set only at its snapshot (R3-1a). Pages still listed at a hand-back were never snapshotted, so they still read as "written since taken". Once the bits clear, the CPU path (W1 or W2) takes them from title memory into the CPU side and sends them. Snapshotted pages are in the twin by then, because their pull ran before `card_until` was consumed. So the lost write of O3 cannot happen.
- DESIGN (as change C): when the journal says None, every page of the card blocks in the range goes on the pull list: a whole-block pull, counted.
- DESIGN (as change C): a natural hand-back H is for a cool block (not declared for 2 s, no listed page). The twin → CPU side copy rides in H's prelude, after H's pulls. At H's consumption the bits clear only if `card_until == H`; otherwise H is cancelled and counted. The settle form (exit, unmap, residual) waits until `card_until` is consumed, copies on our copy queue, waits for that fence only, then clears.
- **Fix** (DESIGN): RETURNING blocks are **snapshotted and pulled** like CARD blocks. A snapshot moves `card_until` past H, and so cancels H. F4 says "Changing and Returning blocks: no flip, no snapshot". That rule keeps a title write made while the block is RETURNING away from every plan taken before H is consumed. Those plans see the card side as it was at H's take: a flight-late view that no rule allows. CHANGING blocks (an unmap in progress) stay unsnapshotted; there the title is changing memory it also writes.
- **Addition** (DESIGN, O13): a ticket dropped without `card_done` (only `fail()` paths drop plans today: Z/host.rs:8991, 9181, 9279-9292) undoes the flips it made. Those blocks go back to CPU and their twin pieces are marked stale; nothing ran on the card, so the CPU side is still right. It also puts the stamps of the pages it snapshotted back to their earlier values (so they read as written again), then warns once and counts.
- **Addition** (DESIGN): pages deferred by a pull (R3-1a) are re-listed at the plan's consumption. A block whose hand-back clears while one of its pages is deferred gives that page back the same way: it reads as written, and the CPU path compares and sends it. That is safe: the CPU side now holds the twin, so a page with no title write compares equal.
- Tests (P1 model, P9 WARP): `a_page_listed_at_hand_back_is_sent_after_it`; `no_journal_lists_the_whole_block`; `a_snapshot_during_returning_cancels_the_hand_back` (the title write reaches the next plan; the bits stay); `a_dropped_ticket_undoes_its_flips_and_relists_its_snapshots`; `the_cpu_side_equals_the_twin_after_hand_back`.

### R3-4. O4: where the waits are, and the locks held at each (replaces section 4's placement; amends change D)

Change D's pre-hook stands. The sites are pinned below, with one more rule.
- MEASURED (code): `views_gone` holds the views write lock for its whole body (Z/inplace.rs:525-566). It is called from `title_memory_changed` (Z/watch.rs:6463, the call at 6471), inside the title's mapping calls, after xmem has taken its own table lock (`physical()`, H/:913-929) and the mapping lock (`title_memory_remapping` / `_in`, Z/watch.rs:6023, 6047). A CPU landing asks the mapping read permit without waiting (`reading_range_now`, Z/land.rs:727), and asks `inplace::beside` (views read lock, Z/land.rs:728), which does wait.
- DESIGN: the pre-hook `victory_gpu::title_memory_will_change(at, len, shown)` is called by each xmem entry that unmaps, remaps, maps or frees, before `Busy::begin`, `urgent_guards` and `physical()`. The sites:
  - `XMemMapPhysicalPages` (H/:1522): after `pages` is read (1531), before 1534.
  - `map_alias` (H/:1771): before 1774.
  - `map_aliases` (H/:1801): before 1804. It is called once per batch, for every range.
  - `scatter` (H/:1883): before 1886.
  - `free_guarded_unwatched` (H/:385): before 392.
  - `shown` is given where the call's page numbers are known before `physical()`, as in `XMemMapPhysicalPages`. Where they are not, see R3-10a.
- DESIGN: the hook resolves the range's blocks through `inplace::page_sections` (Z/inplace.rs:469-479, views read lock, released before any wait) and marks them CHANGING. Then it waits with no lock held. On the relay thread or on the thread that sends (a thread-local flag), it does not wait and takes the time-out path at once. `map_aliases` serves the card's page-mapping copies (H/:1766-1770); which thread calls it is not verified.
- DESIGN (as change D): `views_gone` and `title_memory_section_gone` (Z/inplace.rs:415; from `Section::drop`, H/:731-745) never wait. A removed page of a block still leased sets the "gone" word of its parts, warns once and counts "unmap of a leased block not settled ahead". That count must stay 0.

| Wait | Thread | Where | Held while waiting | Not held | Bound |
|---|---|---|---|---|---|
| unmap / remap / map / free pre-hook | the title's thread, in its xmem call | top of the H/ entries above | nothing of ours, and not xmem's `physical()` | `merging`, lease mutex, views lock, mapping lock or stripes, QUEUE_ORDER, guards' lock, submission lock | 250 ms. Then the parts' "gone" word is set (the pass skips stores to them and counts them), with one warning |
| entry settle (`store` switched on live); exit settle | prep thread | `submit`, before `card_take` / `card_before` (Z/host.rs:11325-11329), next to today's WHY_MOST settle (11303-11309) | the submission lock (Z/host.rs:10972), as today's settles there | all the others: QUEUE_ORDER is taken later, at 8740 | as today's settle (`relay_wait`, Z/host.rs:10484-10491) |
| residual return (change F) | prep thread | the same place | the submission lock | the same | 250 ms, then a warning every 250 ms; STOP-RUN in the judging run |
| hand-back fence (settle form) | the settling thread | after the copy is queued | nothing | everything | as a relay fetch wait |
| take meeting a block whose hand-back fence is pending | prep thread | before `card_gather` | the submission lock | the same | that fence |

- Lock order for paths that do not wait: QUEUE_ORDER → `merging` → views → lease mutex. Nothing is taken while the lease mutex is held.
  - `merging` → views exists today: `land_card` holds `merging` read (Z/shadow.rs:7281) when `land::piece` asks `beside` (Z/land.rs:728).
  - views → lease is new: when `title_memory_view` (Z/inplace.rs:504-520) finds a leased block shown a second time, it marks it aliased (R3-10a).
  - P1 writes the order into its module text; P7 and P8 check it with grep.

### R3-5. O5: sections 2f, 7e and 8 from count run 215509

**R3-5a. What the run says** (MEASURED, C/; 32 lists with lazy landing on, not the judge config)

| What | 192 in-world lines | ZEROCOPY-NEXT summary | Last line (C/:22724) |
|---|---|---|---|
| declared in scope / flagged | 4,274 / 724 average (flagged 481-916) | 4,185 / 885 | 4,185 / 844 |
| flagged but equal to the twin | 296 average (231-371): 41 % of flagged | 300 | 284 |
| changed dwords whole / half / lone | — | 3.89 M / 0.37 M / 0.74 M (78 / 7 / 15 %) | 3.74 M / 0.33 M / 0.73 M (77.9 % whole) |
| pieces with no partial dword | 46.7 average (10.8-64.0) | 57 (3.66 MB) | 56.2 (3.59 MB) |
| GPU/CPU listed mismatch | 0 plans in every line | 0 | 0 |
| CPU cross-check (all CPU merges) | — | — | 1,101.5 pieces (581.3 view memory), whole 73.9 % |
| out of scope, flagged/declared | — | not view 489/2,493, class 121/431, lazy 59/714, no twin 4/170 | 528/2,513, 123/862, 74/969, 4/157 |
| twins | 96 = 435 MB of card memory; refusals 169 a frame on average (42-259) | refused 182 | refused 144 |
| parts | — | over budget 2,032 | 37 × 2 MiB + 39 × 64 KiB, 76 MB locked; host refused 0; pages with a part 1,822 |
| twin upkeep a frame | — | refill 75 MB + follows 43 MB | refilled 120 MB, followed 42.8 MB |
| views moved before the fence | 2.7 plans a frame (0.5-10.8); **0.0 touched their pages in every line** | — | 0.8 (0.0) |
| count pass on the card | 0.43 ms (0.3-0.5) | 0.43 ms | 0.456 ms |

Other lines of the same run:
- Copy-back: 17.0 ms for 38.8 MB (C/:22440) and 17.8 ms for 38.8 MB (C/:21834). The relay landed 16 flights in 10.5 landings, waited 3.7 ms for fetches, and spent 19.4 ms landing in all (C/:22705).
- Fetched pieces checked: 1,567.4 a frame (C/:22708).
- Under flights: 193 pages looked at, 0 changed runs (C/:22715).
- Settles: 1.3 a frame, 5.8 ms, all for lists in the air (C/:22702, 22704).
- Placed copies and card steps: 21.0 copies, 123.7 KB, and 84.33 fills, 132.7 KB (C/:22709, 22711).

The twin refusals are per event (`TWINS_REFUSED` is added at each refusal, Z/host/inplace_land.rs:811, 816). They are not distinct copies.

**R3-5b. The working set is not count mode** (MEASURED, the last "memory limits" line of each run under `W\rel045-dev2-check\*\bvh-runs\`)
- C/: 23.5 GB private and 18.0 GB working set at the end (C/:22649), with 0.55-0.78 GB of physical memory free. The working set was already 13.9 GB at 19:55:25, before the world (C/:8809), and peaked at 20.6 GB at 19:56:56 (C/:16432).
- Runs today without `inplace_land`, private / working set in GB:

| Run | Private | Working set |
|---|---|---|
| 193320 | 24.6 | 17.0 |
| 193750 | 23.3 | 20.9 |
| 193946 | 23.0 | 18.1 |
| 194708 | 22.7 | 19.3 |
| 194923 | 26.8 | 15.7 |
| 210139 | 22.9 | 13.7 |
| 211207 | 26.6 | 10.7 |
| 213400 | 23.8 | 5.3 |

- Private bytes are the same in every run. Only the share Windows keeps resident moves, from 5.3 to 20.9 GB. The 5.6 GB of ZEROCOPY-NEXT is the low end of that spread.
- Count mode adds 435 MB of card memory (twins) and 76 MB of locked title pages. G7 stays as a check on the next run: the uncommitted per-making memory measure, Z/host/inplace_land.rs:244-277, will show it.

**R3-5c. 2f again** (replaces 2f)

| 2f condition | Status in C/ | Gate before a `store` run |
|---|---|---|
| listed mismatch 0 | holds: 0 in every line (MEASURED) | stays 0 |
| cross-check shares within about 10 % | holds: whole 77.9 % on the card, 73.9 % on the CPU (different populations) | kept |
| flagged but equal near 0 | **fails**: 41 % of flagged | **G1** (as F3): at `count`, the CPU landing of the same plan finds 0 changed bytes in every flagged-but-equal piece, over the whole run: {EQ_CPU_CHANGED} = 0. P2 adds a "changed dwords" word per candidate result (16 bytes each, Z/host/inplace_land.rs:86-90) and returns a bitmap of equal candidates with the plan's small copy. The relay's counting merge (Z/land.rs:758) looks the piece up. Also {EQ_SHARED}: how many share a compare word with a changed piece. F2's lead: `record_check` stores hashes only in mode 2 (Z/host.rs:9147) |
| the partial share | measured: 22 % of changed dwords (1.1 M a frame); 57 of 885 pieces have none | 2d stays the rule. Its title loads are the common path: {N_PL} lines with a partial dword a frame (P2), at {T_LOAD} each (P3) |
| forced-run work | about 105 runs a frame (21 copies + 84 fills) | an arena of 65,536 runs per plan window is ample (R3-10b) |
| would blend | not counted by the count exe | **G5, hard** (REFUTE 2's FAILS note): {BLEND} < 0.1 dwords a frame at the shop front, exact from P5's `count` level (loads, no stores). Before P5, the upper bound `CPU_PARTIAL_OTHER` (uncommitted, Z/host/inplace_land.rs:192-196) below 0.1 lets P5's store rule go ahead; it does not clear the game run |

**R3-5d. 7e again** (replaces 7e)
- Before (MEASURED, C/, 32 lists): copy-back 17.0-17.8 ms a frame for 38.8 MB. 1,567 pieces checked as fetched a frame.
- The candidates (MEASURED): 724-885 in-scope flagged pieces a frame, 46-56 % of the fetched count. 41 % of them did not change. Change E's other share is 585 changed of 1,258 changed flagged pieces, 46 %.
- After (DESIGN, a formula only): fetched pieces fall by (1 − {BAR}) × 46-56 %, where {BAR} is the share of candidate pieces whose block is not leased (change F's rules, G3's cap; P2 counts it as G4). If copy-back time follows fetched pieces, it falls by (1 − {BAR}) × 7.8-9.5 ms at 32 lists. At 256 lists the base is different (ZEROCOPY-STATUS §4: about 9 ms for 7.8 MB). Run 2 gives {COPYBACK_256}.
- GPU (DESIGN, a formula only): pass time a frame = Σ {N_shape} × {T_shape} + {N_PL} × {T_LOAD} + the pull. The only known term is one-run lines at 1.4-2.5 ns (GATE 4b). The old "plus 0.3 to 1.0 ms" is withdrawn: it held only for dense lines.
- No frame-time number is claimed until {BAR}, {N_shape} and {T_shape} exist.

**R3-5e. 7a and 7b**
- 7a: run 215509 is the first count run. **Count run 2** (P2's counters) is run as F3 says: 256 lists, `VICTORY_UNIFIED_BACK=0`, `VICTORY_INPLACE_LAND=count`, shop front, a short drive, `alt` for 1 min. One change: `VICTORY_INPLACE_LAND_MB=4096`, so the full-coverage line (uncommitted, Z/host/inplace_land.rs:1793) is not capped. Lazy is set as the judge run will have it.
- 7b: `VICTORY_INPLACE_LAND_MB` = {FULL_MB} + 25 %, if card memory has room (C/: 8.9 of 15.2 GB of card memory in use at 32 lists). Otherwise the largest that fits, with refused copies counted.

**R3-5f. Section 8 again** (replaces section 8; F5 lists what run 2 answers)

| # | Unknown | Status after C/ and GATE | Filled by |
|---|---|---|---|
| 1 | store rate in the real layout | MEASURED in part: dense 45 GB/s, 1 dword in 16 1.5 GB/s, gapped lines 330 ns (GATE). Open: the real line mix | {N_shape} (P2), {T_shape}, {T_LOAD} (P3) |
| 2 | landing or readers carry the stretch | open | the store run's picture phase |
| 3 | out-of-scope sharing (residual returns) | open | P2 (G9) |
| 4 | unmaps over unfenced plans | **answered at this scene**: 0.0 touched in 192 lines (MEASURED); driving is not covered | run 2's drive (G8) |
| 5 | would blend | open | P5 at `count` (G5) |
| 6 | whole / half / lone | **answered**: 78 / 7 / 15 % (at 32 lists) | run 2 at 256 |
| 7 | twin exact | partly: mismatch 0, cross-check within 4 points; 41 % equal is open | G1 |
| 8 | pull volume | partly: 193 pages a frame under flights, 0 changed runs | {PULL_PAGES} (P2, G6) |
| 9 | two copies over one block in one plan | open | P2 (layers) |
| 10 | parts and slots | **answered**: 37 + 39 parts, 76 MB, host refused 0, 1,822 pages with a part (fits 8,192 slots) | — |
| 11 | entry and exit settle cost | open | the store run |
| 12 | undeclared shader writes in hashed ranges | open | later lever (#3641 page marks, WATCH) |
| 13 | working set | **answered**: not count mode (R3-5b) | G7 confirms |
| 14 | full-coverage budget | open | run 2 ({FULL_MB}) |
| 15 | title-wrote test on card blocks | open | {FW_CARD} (P2) |
| 16 | blocks shown twice | open | P2 (G10) |

Ranked by how much each can stop Z1: 1, 7, 3, 5, 2, then the rest.

### R3-6. O6: blocks shared with out-of-scope pieces (replaces 1d's hand-back wait and 3d)

Change F stands. Two points are added.
- MEASURED: declared out of scope a frame, C/: lazy 714-969, class 431-862, no twin 157-170. None of these is counted per block yet (G9).
- DESIGN: compare room for leased pieces is reserved at the take (R3-11 item 1), so "not compared" is never a residual reason. Change F lists it as one; it is not needed.
- DESIGN: a residual return bars the block for 30 s (change F). In the judging run the first residual return is a STOP-RUN (F6), and the 7f STOP rule "hand-back waits above 5 a frame" is replaced by that.

### R3-7. O7: S5 split, host tests that see O1-O4, the X threshold

- **The split** (as change G: P7 = old S5a, P8 = old S5b). The named boundary is the `Leases` API of P1, frozen before either starts:
  - P7 calls only `pull_wanted(copy, page)`, `journal_unknown(copy, block)` and the counters ("CPU writes into card blocks", "title-wrote test, card block"). It reads the per-copy mirror under `merging`. It writes rows W1-W3, W7 and W8 and rows R1-R5 and R7 of R3-2.
  - P8 calls only `take()` (flips, snapshots, forced runs from `written`), the F ring and the pull recording. It writes R3-1 and R3-11 item 1.
  - Neither edits the other's files. P7 owns shadow.rs; P8 owns host.rs `card_take`/`card_record`/`record_sync`, host/send.rs, host/place.rs, host/card_steps.rs and the new pull.rs.
- **Host tests that see O1-O4** (WARP; the card gate cannot see them):
  - O1: R3-1e 1-5 (P8).
  - O2: the canary test of R3-2 (P7).
  - O3: R3-3's tests (P1 model, P9).
  - O4: `an_unmap_waits_for_a_queued_pass_with_a_cpu_landing_pending` (P10). Plan N lands block B in place, and plan N+1 lands block C of the same section on the CPU, with N held on a fence. A title thread unmaps B's pages. The call waits, holding no lock of ours. N+1's CPU landing proceeds, and `consumed` moves once N is released. After the call returns, no store reaches the unmapped pages. With N held for over 250 ms, the time-out sets the "gone" word and the pass skips B, counted.
- **X stop threshold** (P6, DESIGN): X is counted as CPU bytes lost per million CPU stores into X bytes, over the hammering runs. At most 1 per million in all 3 runs: go. Control X (writers paused during the pass) must be 0.
  - Above 1 per million, at once: no partial-dword store outside the cached non-coherent class. A block with partial dwords in another class is not leased (change F rule 6, widened).
  - Option (i) of 2b (change G) or Z2's 16-bit stores is then designed as a separate step. Option (i) brings back fault b's order machinery, so it is not the immediate fallback.
  - MEASURED for scale: 22 % of changed dwords are partial and only 57 of 885 pieces have none. A stop there leaves Z1 to the cached non-coherent class.

### R3-8. O8 and O9

- **O8, relabel 2a bullet 3** (as change H), now with the kit pages read:
  - KIT: title memory may be encrypted at 16-byte granularity, and a write narrower than that block is done as a read, a change and a write of the block, at a cost in bandwidth ([kit-ref:0238014e], "[REDACTED: kit quote]"). That is a cost statement. It says nothing about a CPU store to another byte of the same block at the same moment.
  - KIT: on the newer console all CPU-cached graphics memory, cached garlic included, is made as encrypted memory, and GPU partial writes into it are inefficient ([kit-ref:2ab7229e], the paragraphs after the cached garlic rules).
  - DESIGN inference: so a console title cannot rely on byte-exact racing between a GPU partial write and CPU stores in CPU-cached memory either. For write-combined memory the kit says nothing either way. 2d does not rest on it: 2d keeps the title's other bytes by its own load.
- **O9, scale probe** (P3, card only, ignored test `rtx5080_many_parts_one_table`):
  - Setup: a committed section of 2,800 × 64 KiB pages, some left uncommitted, so the real `parts` code opens a mix of 2 MiB and 64 KiB parts. Each part is opened as `inplace_land::parts` opens it.
  - Pass: one UAV descriptor per part in one shader-visible heap of 8,192, one root descriptor table, and one `ExecuteIndirect` store pass with one record per part, each storing a marker dword.
  - Check: every marker is read back through the title's view, then the parts are retired before the view.
  - It passes if every marker is right, no error 87 occurs and the device is not removed. It reports the open time per part and the GPU time.
  - KIT: `OpenExistingHeapFromAddress` and the existing-heaps feature are documented as PC API pages in the kit ([kit-ref:c8c880df]; [kit-ref:ccdbce55]). REFUTE 2 gave their content; I confirmed the paths, not the text.
- **Start-up probe** (P4, DESIGN; replaces change I's probe):
  - When the level first becomes `store`, the host makes a 2 MiB SEC_COMMIT section of its own and maps a view of it. It opens a part through the real path, binds it in the real heap, runs the real store pass on one record, and checks the dword after the fence.
  - If any step fails (open, bind, device removed, wrong dword), the level acts as `count`, with one warning, and the frame line says so.
  - The probe never stores into title memory. A probe store into a title page can undo a title write made between its read and its store.

### R3-9. O10: the store rule per line shape and class (adds to 2d; replaces section 5's pass criterion and 7f's pass line)

- MEASURED (GATE 4b, title memory, 64 MiB): one run per line costs 1.4 ns (whole line) to 2.5 ns (half a line or one dword). Every other dword (8 runs) costs 329 ns; the race layout costs 334 ns per gapped line. Into card memory every pattern takes 0.40-0.47 ms per 64 MiB.
- MEASURED (GATE TEST 1): plain whole-dword stores beside CPU dwords in the same lines undid 0 CPU stores in 6 runs. The gapped-line problem is cost, not loss.
- Shapes (DESIGN). For a 64-byte line of a card piece, S = the dwords the pass stores (changed or forced):
  - **R1**: S is one contiguous run.
  - **R2h**: two runs, each inside its own 32-byte half.
  - **R2**: two runs, any other way.
  - **R3+**: three or more runs.
  - **P**: the line holds a partial dword.

| Class (Z/memclass.rs:63-80) | R1 | R2h | R2 | R3+ | P (partial dword) |
|---|---|---|---|---|---|
| noncoherent: CPU cached, GPU-writable, not coherent ("cached garlic") | store as is | **fill**: store from the first to the last stored dword, gap dwords from the card side (one run) | fill | fill | no title load: v = c (the title may not write the line during the flight; KIT rules 3-4) |
| wc, coherent, cpu-only, unknown | store as is | store as is; counted as gapped unless {T_R2h} ≤ 5 ns | store as is; gapped | store as is; gapped | 2d: one title load per line with a partial dword, {T_LOAD} |
| uncached; all gpu-ro | out of scope, as now (Z/host/inplace_land.rs:780-783) | | | | |

- **Gap fill** (cached non-coherent only):
  - KIT: for cached garlic memory the title must give one writer at a time and think in whole 64-byte lines ([kit-ref:2ab7229e], section on cached garlic, rules 3-4).
  - DESIGN: the fill stores the card's value of each gap dword and sets their `gen`. After the pull, title, twin and card agree there, unless the title wrote such a dword after the take's snapshot. That is a write into a line the GPU writes during the flight, which rule 3 excludes.
  - KIT: the other classes give the GPU no right over dwords the shader did not write. DESIGN: a fill there is a host read-modify-write with no console counterpart. MEASURED (ZEROCOPY-STATUS stage 0): a card read-modify-write lost 41-65 % of racing CPU bytes. So the other classes are never filled.
- **Cost cap**, other classes (DESIGN):
  - The pass counts, per candidate, lines by shape and P lines (results on the card, like the count's). At `store` the same pass runs with stores off on candidates not yet leased, so a block is measured before it flips.
  - Per block, an average over its last 8 flights gives the cost per flight = R2 × {T_R2} + R3+ × {T_R3} + P × {T_LOAD}, plus R2h × {T_R2h} if counted gapped.
  - Once a second, card blocks and candidates are ranked by cost per frame. The cheapest are kept up to {B_PASS} = 1.0 ms a frame of pass time, one-run lines included at 2.5 ns.
  - A candidate over the budget is not leased. A card block over it is barred, and is handed back when it cools, with no wait. If it does not cool within 10 s, there is one counted residual return.

| Named blank | What | Filled by |
|---|---|---|
| {N_R1}, {N_R2h}, {N_R2}, {N_R3} per class | lines a frame by shape | P2 (card side against the twin per line; no stores) |
| {N_PL} per class | lines with a partial dword a frame | P2 |
| {T_R2h}, {T_R2}, {T_R3}, {T_R4} | ns per line into title memory | P3 (2, 3 and 4 runs per line; a gap on the 32-byte boundary) |
| {T_LOAD} | ns per line of scattered title loads, coalesced as the pass would | P3 |
| {B_PASS} | the pass budget | DESIGN 1.0 ms; reviewed after P3 |

- Rough bound now (DESIGN): about 600,000 lines a frame hold a changed dword (REFUTE 2's count from C/). All R1 would cost about 1.5 ms; all gapped, about 190 ms. The cap keeps the pass under {B_PASS} whatever the mix. The price is {BAR}.
- **Pass-time criterion, section 5** (P6): the race criteria as before, plus X (R3-7). Also replay count run 2's line-shape and class mix (one frame's lines laid out in the real layout) at ≤ {B_PASS} = 1.0 ms a frame on the card, with fill on for the cached non-coherent lines. Print each shape's ns per line. "Dense 8 MiB at most 1.0 ms" stays as a floor check only.
- **Pass-time criterion, 7f**: in `store` phases, "pass on the card" ≤ 1.0 ms a frame at the shop front is a pass. Above 1.5 ms is a STOP-RUN (F6). The frame line names lines by shape and class, filled lines, P lines and blocks barred for cost.

### R3-10. O11-O13

**R3-10a. O11: the lease key is the section page** (replaces 1c's key; amends change K)
- KIT: one physical page may be mapped at many addresses ([kit-ref:e9704767], Remarks).
- MEASURED (code): the views keep, per (section, 64 KiB offset), every title address that shows it, and count pages shown twice (Z/inplace.rs:361-376, 504-520, 552-563). The count plan already resolves each candidate's (section, offset) (`Cand::at`, Z/host/inplace_land.rs:1418-1428, from `page_sections`).
- DESIGN: key = (section serial, offset >> 16). The serial is a number of ours, given in `title_memory_section` (Z/inplace.rs:398-405) and kept in `Views::sections`. A reused handle gets a new serial; change K keys by the raw handle, which a reused handle would confuse.
- DESIGN (as change K): a block whose `Views::pages` entry holds two or more addresses is not leased (counted, G10).
- If a map call shows a leased block at a second address and the pre-hook could not know it in advance (no page numbers before `physical()`), `title_memory_view` marks the block aliased (views → lease, no wait). The relay already checks each piece by key (W4). The next take that meets a declared piece through the new address treats it as an out-of-scope touch: one counted residual return, and the block is barred.

**R3-10b. O12: no whole-piece force** (as change L)
- DESIGN: forced runs are exact. Each is (offset, bytes) in a per-plan-window arena of 65,536 runs (512 KiB, PC memory, written at the take), with base and count in the 64-byte candidate record (P4). Runs are joined only where they touch.
- MEASURED for scale: about 105 runs a frame (C/:22709, 22711).
- If the arena overflows, the blocks involved are not leased at that take. For a CARD block it is a counted residual return; it should never happen.
- WARP test (P5): `nine_forced_runs_keep_a_title_write_between_them`.

**R3-10c. O13: lease numbers without holes** (as change M, plus the undo of R3-3)
- MEASURED (code):
  - `card_gather` numbers the take (QUEUE_ORDER, Z/host.rs:8740-8747), then may return None (8751-8753).
  - `card_take` returns None after that, when the card work is not ready (8773-8776).
  - `card_record` can return None at 8828.
  - The sync list reaches the queue under QUEUE_ORDER (9179 or 9278), and `drop(order)` follows (9188 or 9287).
- DESIGN: the lease number is not `sent_as`. `Leases::ticket()` gives the next number only after the last early `None`:
  - With `split_send`: at the end of `card_take`, after `send::take` (8780).
  - Without it: in `card_record`, after `work.as_mut()?` (8828).
  - The ticket moves into `CardTake` and then `CardPlan`, and `card_done` (Z/host.rs:9329) consumes it.
  - A dropped ticket marks its number done and undoes its flips and snapshots (R3-3).
  - The F ring (R3-1a) is filled when the plan's submission is signalled.
- P1 tests: `a_number_taken_and_dropped_does_not_stall_consumed`; `consumed_moves_over_a_contiguous_prefix_only`; `a_dropped_ticket_undoes_its_flips_and_relists_its_snapshots`.

### R3-11. Found while checking (not in REFUTE 2)

1. **Decisions must move to the take.** MEASURED (code): the count plan is made in `card_record` (Z/host.rs:8987). With `split_send` that runs on the thread that sends, after the prep thread has gone on to the next submission. `compared` (8899) and the lazy pick (8868-8897) are decided there too, so a card block's piece could come out "not compared" after the take already counted on it. DESIGN: at `store`, scope, arena room, compare room for leased pieces, forced runs and layers are decided in the take; `card_record` only records them. The compare room for leased pieces is reserved at the take: a region of the compare results is kept for them, so the record never refuses one.
2. **Two ways into `dirty`.** MEASURED (code): `merge_under_writes` pushes runs straight into `card.dirty` in its `under_lockfree` branch (Z/shadow.rs:6015-6039), bypassing `card_changed_runs`. A gate in `card_changed_runs` alone would miss them. The gate goes in `card_dirty` (W8).
3. **Placed copies on hot blocks write title memory late anyway.** MEASURED (code): the early write happens only for `free` copies (Z/host.rs:13340). A block that flights keep writing mostly has no early write; its placed copies land as declared shader writes. Forced runs are still taken for every PLACED and CARD_STEPS entry, which is harmless for copies that are not free.
4. **The CPU side is GPU-writable.** MEASURED (code): a card copy's CPU side is a shared buffer, in system memory, write-back, that shaders read and write (Z/host.rs:16530-16535; made at Z/shadow.rs:9140). So the hand-back copy twin → CPU side (W9) is a legal copy destination.

### R3-12. Revised build order (replaces section 6 and F2's waves)

The part names are F2's (P1-P11). The old S-names map as: S1 = P1, C1 = P2, G1 = P3, S2 = P4, S3 = P5, S4 = P3 + P6, S5a = P7, S5b = P8, S6a = P9, S6b = P10. At most three agents at once (memory: small workflows). Cargo runs only under BUILD-HOLD, and each part runs only its own filters.

Unblocked now (no number needed):

| Part | What changes from F2 | Starts when |
|---|---|---|
| **P1** lease table and rules | F4's brief needs these edits before hand-over: `pull_rule(s, r, g, F, forced)` per R3-1a in place of `pull_rule(s, r, t, c)`; RETURNING blocks are snapshotted, and a snapshot cancels the hand-back (R3-3); the key is (section serial, index) (R3-10a); a dropped ticket undoes its flips and snapshots (R3-10c); deferral re-listing with 8 tries (R3-1a); the model tests of R3-1e 6 and R3-3; compare room is not a residual reason (R3-6) | now (no worktree yet: `build-zerocopy-lease` does not exist) |
| **P2** count additions | F3's list, plus: the R3-9 shapes (R1 / R2h / R2 / R3+ and P lines per class); {FW_CARD}; {PULL_PAGES} | when the count-fix agent has committed its work in `build-zerocopy` (uncommitted now) |
| **P3** gate additions | F2's rows, plus `rtx5080_many_parts_one_table` (R3-8) and the R2h row | now, in `build-zerocopy-gate` |
| **P7** CPU-side gates (old S5a) | the R3-2 table, rows W1-W3, W7, W8, R1-R5, R7, and the canary test | after P1's API is committed. It needs no number. F2 holds it until F3 so that no work is spent if F3 says stop; starting it before F3 is a bet on a go |

Then count run 2 (eye-free; it can ride in a batch), and P3's card numbers. Then decision F3 with the gates as R3-5c and R3-9.

| Part | Waits for |
|---|---|
| **P4** slots, page map, `gen` pool, forced-run arena, 64-byte record, start-up probe (R3-8) | F3 go. In detail: G1 ({EQ_CPU_CHANGED} = 0), G4 (the saving at {BAR}), G7 ({FULL_MB}, card room) |
| **P5** store and pull passes | P1, P4. The pull half (R3-1) needs no number. The store rule's line part waits for {N_shape} (run 2), {T_R2h}, {T_R2}, {T_R3}, {T_R4}, {T_LOAD} (P3) and {B_PASS}; the per-dword rule (2d), forced runs and `gen` do not |
| **P6** gate on P5's shader | P5. The criteria of R3-9 use run 2's mix |
| **P8** take side (old S5b) | P5's pull half, P7 |
| **P9** consumption, hand-back (old S6a) | P8 |
| **P10** waits, xmem pre-hook (H/: the victory-hle crate too), level `store`, frame line | P9 |
| **P11** independent refute | P10 and a passing P6 |
| `store` game run (section 7 with F6 and R3-5e) | P11, plus G1, G3 (pass ≤ 1.0 ms at the mix), G4, G5 ({BLEND} < 0.1, from P5 at `count`), G7 |

Waves: A = P1, P2, P3. B = P7, then P4 once F3 says go. C = P5, then P6 and P8. D = P9, then P10. E = P11.

### R3-13. Statements I could not verify

1. That the title learns of a flight's end only after our fence, on every bottom-of-pipe path. I read the `settle` comment (Z/host.rs:10470-10479), not each path. REFUTE 2's check of S/host.rs:3783-3873 was not repeated in Z/. R3-1's F rests on it.
2. Which thread calls xmem's `map_aliases` for the card's page-mapping copies. Whether any relay or sender path takes xmem's `physical()` or the mapping write lock. I only read that `land::piece` takes a non-waiting read permit (Z/land.rs:727).
3. That every production CPU side of a card copy is a shared buffer. I read one creation site (Z/shadow.rs:9140), not 8926 or 9459.
4. The per-shape costs, title-load cost, many-part behaviour, 16-bit `gen` traffic and pull time: none of these is measured.
5. That D3D12 makes UAV writes of one `ExecuteCommandLists` call visible to the next on the same queue. The sends already rely on it; I did not look for it in the kit (it is PC behaviour).
6. That a copy-queue copy into the CPU side is visible to the CPU after that queue's fence. The relay's fetches do the same into other memory.
7. The figures cited from other files and not reread: MAX-WAVE1-CHECK §2/§5 (42-55 CPU bytes lost per 64 KiB landing); ZEROCOPY-STATUS stage 0 (41-65 % lost, 6 % as AND+OR) and §4 (9 ms for 7.8 MB at 256 lists).
8. The cross-run working-set table uses each run's last memory line. I did not check those runs' settings or scenes. Nor did I verify that 213400 is the "earlier dev.2 run" of ZEROCOPY-NEXT; it shows 5.3 GB, not 5.6.
9. Where run 215509 was played (ZEROCOPY-NEXT says "in the world"). Whether the judge run sets `VICTORY_LAZY_LAND=1` as that run did.
10. The 46-56 % share compares two counters with different scopes (in-scope flagged against fetched pieces checked). It is a ratio of what the lines print, not a per-piece match.
11. The uncommitted lines in Z/ (full-coverage budget, process memory, CPU partial counters). I read them as text only; they are not built or run by me.
12. That `record_check`'s hash mode (Z/host.rs:9147) explains the 41 % equal pieces. That is F2's lead, not checked.
13. The kit pages on `OpenExistingHeapFromAddress`: paths confirmed, content not reread. The kit's silence on GPU work still writing pages at an unmap (section 4): not rechecked.
14. The claim that a deferral (R3-1b) delays only writes that the console would race on is a reasoning, not a test. Test 6 of R3-1e is what checks it.

### R3-14. Against the FINAL BUILD PLAN

| Item | FINAL | This revision | Why |
|---|---|---|---|
| 1 pull rule (change A, F4 `pull_rule`) | apply s per byte where s ≠ r and t ≠ r (t = title at the prelude) | R3-1a: `gen` and F, plus forced runs skipped | Hole 1: the snapshot holds a; pass n (< M) runs after M's take and stores c into title and twin; the title, after n's fence, writes Y. At M's prelude s = a, r = c, t = Y, so change A applies a, and M's card side goes back to the value from before n's landing. R3-1 sees g = n > F and keeps c. Hole 2: P's own free placed copy, listed by a later refresh step of P, has s = t = the copy's bytes and r = old, so change A writes it ahead of P's draws that come before the copy (R3-1e test 3). R3-1 also has no case-8 loss and loads no title memory in the pull |
| 2 RETURNING blocks | no snapshot | snapshotted; a snapshot cancels the hand-back | otherwise a title write made while RETURNING misses every plan taken before H is consumed (R3-3) |
| 3 lease key | (section, offset >> 16), section = handle | section serial | handles are given out again (Z/inplace.rs:401-403) |
| 4 dropped ticket | marks itself done | also undoes its flips and relists its snapshots | otherwise a flipped block has a frozen CPU side and no pass, and the snapshotted pages read as taken |
| 5 start-up probe | one part, one dword (target not said) | a section of our own; never title memory | a probe store into title memory can undo a title write |
| 6 X above threshold | design option (i) for lone bytes | at once: no partial-dword stores outside cached non-coherent; (i) or Z2 later | (i) brings back fault b's order machinery |
| 7 "not compared" | a residual reason (wait) | compare room reserved at the take | it is decided in `card_record` today (R3-11 item 1) |
| 8 the 2f gate on the twin | G1 | same | — |
| 9 hand-back, pre-hook, change F, J, L, the lock order, the P7/P8 split | — | taken as written, with the sites pinned (R3-2, R3-4) | — |

## REVISION 4 (the alias rule)

What I did: design only. No code, no build, no run, no commit, no post. This replaces the last sentence of R3-0 item 1, the last two bullets of R3-10a, and change F rule 4. Everything else of revision 3 stands unless §4 lists it. Sections are §0-§7; the rules are R4-1 to R4-11 (in §3).

Sources and keys:
- Z/ = `W\build-zerocopy\crates\victory-gpu\src\` at bfed02242 (max/zerocopy-z1, clean tree). H/ = `W\build-zerocopy\crates\victory-hle\src\modules\xmem.rs`. Read only. The shadow.rs and host.rs lines of R3-2 still hold at this head (checked: 1042, 5609, 5633, 5780, 5881, 6389, 6430, 6481, 6797, 6830, 6855, 7048, 7066, 7128, 7276, 7344). inplace.rs moved: R3's 504-520 is now 537-553, 525-566 is now 558-599, 469-479 is now 485-495.
- The code graph first (`title_memory_view`, `map_aliases`, `beside`: callers and callees). It has no node for `page_sections_shown` (added after the snapshot), so a text search completed it.
- C2/ = count run 2, `...\20261130-225710-mangrove-series-s-play\victory.log` (19,489 lines; 156 "land in place checks" lines).
- S1 = the lease model, commit 54ab1e29d (`host/inplace_land/lease.rs`), read with `git show`.
- K/ = the kit, GDKX 10.0.26100.9661, pages found through the kit graph. Kit content is in my words.
- Labels: KIT, MEASURED, THEIRS, DESIGN, GUESS. A named blank is {NAME}.

### §0. Verdict

1. **The stores stage can lease blocks shown at two title addresses. The ban is dropped.** DESIGN.
2. **The count is right, and it is not a one-line fix.** MEASURED (code): the counter counts title addresses only. Our own views are kept elsewhere and are never counted (§2). So 5,555 of 5,555 and 4,329 of 4,329 are real: every in-scope block is shown to the title at two addresses or more.
3. **Why the ban existed.** It was a shortcut, not a need. REFUTE 2 O11 found the lease keyed by title address; it offered two fixes, "key by section page" or "never lease a page shown twice". Change K took both, and gave the reason for the second: "so a leased block has exactly one title address, and the per-copy mirror can stay by title address" (line 765). The failure it prevents is a copy over the second address that does not see the lease: its `merge_under_writes` compares the page with its own CPU side while a pass stores it (fault a), and its CPU landing writes the page with a pass pending (fault b).
4. **What makes the ban unnecessary.** Three things, all already in hand:
   - The lease is keyed by section page (R3-10a; S1 has it, and S1 has no shown-twice rule at all).
   - Every declared piece is resolved to its section page from its own address (`Cand::at`, Z/host/inplace_land.rs:1573, 1627). So a copy over the second address meets the same lease. A second copy over a second address is then the same case as a second copy over the same address, which revision 3 already rules (holders, layers, change F rules 1-2).
   - MEASURED (code): the write guards already treat all title views of a page as one. A block is clean only while every view of its page is read-only; a write through any view opens them all; a view mapped anew opens the others (Z/watch.rs:17-27, `cover` 4343-4368, `open` 4536-4563, `views_mapped` 5754-5773). Our own writes are noted at every view (`wrote` 1335-1342, `landed_beside` 3403-3438).
5. **What must change.** Five address-keyed things in the revision 3 design: the per-copy mirror, the pull list, the forced runs, the map/unmap pre-hook, and the memory class. Rules R4-1 to R4-11. None needs new machinery in the guards.
6. **Conditions.** A block is leased only while its views can all be guarded: `VICTORY_VIEW_GUARD` on, at most 64 title views (`MANY_VIEWS`), and the last asking covered every view. Count run 3 must show how many blocks that keeps (§5). I expect all of them (GUESS: two views each), but run 2 printed only "more than one".
7. **Cost.** No new guard work. The second-view guards are already paid by today's layer for every copy: about 2.7 ms a frame over all threads in C2/ (§6). The stage adds none, because it asks the journal exactly where today's refresh asks it.

### §1. Why the rule was written, and the reader table walked again

**The failure** (REFUTE 2 O11, lines 579-583): design 1c keyed the table by title block number. A copy over the second address has another block number. It runs fault a and fault b against a block the card owns. The table that was keyed by address was the lease table itself, and with it F4's per-copy mirror ("TitleBlock = title address >> 16, one per leased Block", line 867).

**What is keyed by address in the layer today** (MEASURED, code):

| Thing | Keyed by | A second address changes its answer? |
|---|---|---|
| Lease (S1, R3-10a) | section page | no |
| Count plan's candidates (`Cand::at`) | resolved per piece from its own address | no |
| Copies (`Shadow`), their CPU side, card side, twin, `merging` lock | the copy's own title span | yes: two copies over one page can sit at two addresses; each has its own of everything |
| Write journal (`Journal::written`, Z/watch.rs:524) | title address page | no, while the views are guarded together: a fault through any view takes clean from all (`open`), so each address reports the write at its next asking; our own writes are noted at every view (`wrote`, `landed_beside`). Yes for a page in more than 64 views, or with `VICTORY_VIEW_GUARD=0` (`elsewhere` returns nothing, Z/watch.rs:1411-1416) |
| Guards (`protected`, `clean`, `aliased`) | title address block, joined per page through `Views::pages` | no (same condition) |
| Parts and slots | section, on our own view of the whole section (`whole_of`, Z/inplace.rs:517) | no |
| `views_removed_over` ("views moved before the fence") | title address of the copy's pages | only the copy's own view counts, which is right: the store goes through our view |
| Placed copies and card steps in `written` | the destination copy and its address range (Z/host/inplace_land.rs:935-965) | **yes** (row W3 below) |
| Memory class (`land_classes`, `allocclass`) | the reservation at the address (H/:1075-1085, 248) | **yes** if the two reservations differ (R4-10) |
| The pre-hook's range (R3-4) | title address | **yes** (R4-5, R4-6) |

**The 17 rows of R3-2, for a page P shown at A (a holder copy's address) and at B.** "Holder" = a copy that lands P in place. "Other copy" = a copy over P, at A or at B, that does not.

| # | Path | Second address changes the answer? | What R4 needs |
|---|---|---|---|
| W1 | `merge_under_writes` | **Yes, through the mirror.** The gate reads the copy's own bitmap. A holder at B must have its bit. An other copy at B runs as today (it is a reader of title memory, as an other copy at A is: 1b). The journal answer at B is right under R4-2 | R4-3 (mirror), R4-7 (pull list by section page) |
| W2 | refresh: `copy_stale`, `update_free`, `resend_ahead` | Same as W1 | R4-3, R4-7 |
| W3 | `placed_copy` | **Yes.** `written` names the destination copy and its address. A placed copy whose destination copy sits at B writes title memory early through B (when free) and notes the journal at A too (`wrote`). The holder at A then finds the page listed, and its snapshot holds the copy's bytes. With forced runs taken from the holder's own entries only, the pull writes them ahead of the holder's earlier draws: hole 2 of R3-14, back through the alias | R4-9 (forced runs by section page) |
| W4 | `land_card` (relay) | No. The relay checks each piece by key (R3-2), and the key is the section page | the check resolves the piece's page at its own address; nothing new |
| W5 | `card_merge_relay` | No, as W4 | — |
| W6 | `card_merge` (no relay) | No: `store` needs the relay | — |
| W7 | `lazy_lander` | **Yes, through the mirror**: "a copy with a twin is not lazy" must hold for a holder at B too. An other copy at B that is lazy is an out-of-scope touch of P (change F rule 2), found by section page | R4-3; the out-of-scope stamp is per section page (S1 already) |
| W8 | `card_dirty` gate | **Yes, through the mirror**: the cut uses the copy's bitmap | R4-3 |
| W9 | hand-back copy twin → CPU side | No: per holder, on the card | one copy per holder |
| R1 | `title_wrote_in` / `same_as_reference` | Through the mirror only. The journal answer is per address and right under R4-2 | R4-3 |
| R2 | `refresh_check` | Mirror only (diagnostic) | R4-3 |
| R3 | `stale_pages` | Mirror only (diagnostic) | R4-3 |
| R4 | `card_held`, `card_sides` | No (`store` does not start with `upcheck` on) | — |
| R5 | `card_differs` | Mirror only | R4-3 |
| R6 | `send::prepare`, `record_sync` | No: reads only runs that passed W8 | — |
| R7 | snapshot paths | No: card copies return before any snapshot | — |
| R8 | `card_whole`, twin making | No | — |

Three more paths write title memory by address and are not in R3-2. Each already knows aliases (MEASURED, code):
- `Batch::title_written_at` (Z/host.rs:14415-14422): a write of ours into a page shown elsewhere does the full flush, not the narrow one.
- `card_steps` redirect (Z/host/card_steps.rs:1294-1298) and the constant cache (Z/host/place.rs:498-501): both refuse aliased pages.
- DirectStorage writes through xmem's own window of the section (H/:660-671) are told at the title's addresses (`title_memory_written`, Z/watch.rs:5719). C2/ counted 0 such writes. R4-8 covers them.

So: the second address changes four answers (mirror, pull list, forced runs, class) and one hook. No row needs the ban.

### §2. What "shown twice" is in this title

- MEASURED (code): `Views::pages` maps (section, 64 KiB offset) to the title addresses that show it (Z/inplace.rs:364-368). Only `title_memory_view` adds to it (537-547). Its callers outside tests are all in xmem, and all pass an address the title sees: `map` (H/:2275-2289), the scatter path (H/:2131-2136), and the guarded-unwatched allocation (H/:374-377, 405).
- MEASURED (code): our own views are never registered there. `beside`'s view of the whole section goes into `Views::whole` (Z/inplace.rs:373-375, 798-802). xmem's write window (H/:660-671) and its short write views (H/:1115-1125) are not told to the GPU side at all. `open_section`'s view is in `SECTION_VIEWS` (Z/inplace.rs:261, 290).
- MEASURED (code): the count reads `Views::pages` only: `page_sections_shown` returns `v.pages.get(..).map_or(1, Vec::len)` (Z/inplace.rs:499-512); a candidate is "twice" when that is above 1 (Z/host/inplace_land.rs:1630); a block is counted once if any of its candidates is (Z/host/inplace_land/checks.rs:265-284).
- **So the count does not include our own view. The trigger is right. There is no one-line fix.**
- Which title calls make a view (MEASURED, code). All end in `map` → `show`: `MapViewOfFile3` of the section over a placeholder, `PAGE_READWRITE` (H/:2307-2321). So on the host **every title view is writable**, whatever the title asked.
  1. `XMemMapPhysicalPages` (H/:1522-1588): one view per run of consecutive pages of one section, any size in 64 KiB units.
  2. `XMemMapPhysicalPagesScatter` (H/:1654, 1883): one 64 KiB view per page.
  3. `CopyPageMappingsBatchX` on the queue (Z/queue.rs:1306-1367) → `map_aliases` / `map_alias` (H/:1771, 1801; wired at `victory-hle\src\modules\d3d12x.rs:21-22`): maps the pages shown at a pool address at a GPU virtual address of the title as well. The comment there says the title maps pages into a pool view and then has the GPU map them into its tiled heap.
- Write-combined or not: the cache mode belongs to the reservation at the address, not to the mapping call (H/:238-249, `note_physical` 1075-1085). C2/ printed every in-scope piece as write-combined, by the address the copy is declared at.
- KIT: the same physical pages may be mapped more than once in the address space, and all mappings of a page must give the same caching attribute ([kit-ref:e9704767], Remarks). KIT: the page-mapping copy maps page ranges of a registered pool into the GPU virtual address space ([kit-ref:6bc794da]). Both are title-visible aliases by contract.
- **Not known** (GUESS, two readings): the two addresses of the in-scope blocks are (a) a pool view made by call 1 plus a GPU address made by call 3, or (b) two views made by call 1. ZEROCOPY-PRIVATE guesses (a) for all graphics pages. C2/ has no line that says which. It also does not say whether any block has three views or more, nor through which address the title's CPU writes. MEASURED for scale (C2/:19380-19489): 271-287 mapping calls a second, 1-2 page-mapping batches a second with 3-23 ranges. §5 counts all of this.

### §3. The rules R4-1 to R4-11

These replace R3-0 item 1's last sentence, R3-10a bullets 3-4, change F rule 4 and change K's last two sentences.

**R4-1. One owner per section page; every title view alike.** DESIGN. A block is a section page, keyed (section serial, offset >> 16), as R3-10a. It may be the card's however many title addresses show it. The state of the block is the state of the bytes at every one of those addresses. No rule of the layer may ask "which address" to decide who owns bytes.

**R4-2. A block is leased only while all its views are guarded together.** DESIGN, on MEASURED code. At the take, a block flips to the card, and stays the card's at later takes, only if all hold:
1. `VICTORY_VIEW_GUARD` is on (Z/watch.rs:4327).
2. Its `Views::pages` entry holds 1 to 64 addresses (`MANY_VIEWS`, Z/watch.rs:4323). A page in more views is guarded one view at a time (test `a_page_of_many_views_is_guarded_one_view_at_a_time`, Z/watch.rs:10544), so a write through one view is not seen at the others.
3. The asking that listed its pages for this take was made at a holder's address with the guards on, and the journal gave an answer. A `None` answer is R3-3's whole-block pull, as before.
4. Nothing new is asked of `cover`. Where a view cannot be made read-only (the kernel writes through it, the runtime is changing it, the block rests after a write: `protect_alias`, Z/watch.rs:4375-4391), the block is not clean and every asking tells it written (`cover` 4337-4342). That over-reports. It costs a pull of the whole block; it loses nothing.
- A block that fails 1 or 2 is not leased (counted by reason: "view guard off", "more than 64 views"). A CARD block that comes to fail them takes R3-6's residual return.
- **What a missed view means** (DESIGN, reasoning): a CPU write through a view no guard covers is never listed, so no pull brings it to the card. The card side and the twin keep the old dword. The pass sees card = twin and stores nothing, so title memory keeps the title's value: nothing is undone. But shaders read the old value until some later write lists the page. That is a stale read with no bound. It is the same harm as a missed refresh today, and the reason condition 2 is hard.

**R4-3. The mirror is per copy and complete.** DESIGN. Replaces "TitleBlock, one per leased Block" (F4 line 867) and "the per-copy mirror can stay by title address" (change K).
- Each copy keeps its bitmap in its own piece index. A copy's bit for piece i is set while the section page under piece i (resolved at the copy's own address) is CARD or RETURNING **and** the copy is a holder of it.
- A flip sets the bit of every holder: the copies named in this take's declarations for the block, whatever their address. A copy that becomes a holder later (a new copy over a leased block, change F) gets its bit at that take, with its twin refill, as R3 says.
- A copy that is not a holder has no bit and runs its CPU paths as today, at A or at B. It reads title memory; it lands nothing there (change F rule 1 makes every declared piece of a leased block in scope, by section page).
- The flip is done under the `merging` write lock of each holder, taken in ascending copy id, then the lease mutex. Usually there is one holder.
- Test (P1 model, P7 WARP): `a_copy_over_the_second_address_finds_the_lease`: copy X at A leases P; copy Y at B declares P in a later take; Y becomes a holder, its bit is set, its W1/W2/W8 paths skip P and list pull pages; the canary test of R3-2 runs for both.

**R4-4. Guards before the hand-over.** DESIGN. No new call. The order at a take is already: the holders' refresh or `merge_under_writes` asks the journal over their own ranges (which arms the block and covers every view), then `send::take`, then the flip. So when the block becomes the card's, every view was read-only at the last asking, or the block was told written. From then on each asking of a holder's range does the same. R4-2 item 3 is the check that this asking happened.

**R4-5. A view of an owned page is mapped.** DESIGN. Replaces R3-10a's last bullet ("marks the block aliased ... residual return ... barred") and change K's "settles a leased block about to be shown a second time".
- No wait, no settle, no hand-back, no bar. The pre-hook needs no `shown` argument for this, which also ends the problem that `map_alias` does not know its page numbers before `physical()`.
- MEASURED (code): `title_memory_view` calls `views_mapped` (Z/inplace.rs:552), which opens every guarded view of the page (Z/watch.rs:5754-5773). They are then not clean, so the next asking at a holder's address tells the block written and guards the new view with the others.
- `title_memory_view` also tells the lease (views → lease, the order R3-4 already allows): if the entry now holds more than 64 addresses, the block is marked for a residual return (R4-2 item 2). Otherwise nothing.
- A copy that already lies over the new address is an other copy until it declares the page.

**R4-6. A view of an owned page is unmapped.** DESIGN. Narrows R3-4's pre-hook.
- The pre-hook marks a block CHANGING and waits only if (a) the range holds an address through which a holder's piece of the block is declared, or (b) the range holds the last title view of the block. Then R3-4 applies as written.
- Otherwise (another view of the page goes, a holder's view stays): no wait and no state change. The section page stays committed, our view of the whole section stays, the part stays open, and the pass stores as before. `views_gone` drops the address from the entry (Z/inplace.rs:585-597); the guard set shrinks by one.
- `views_gone`'s check (R3-4: "a removed page of a block still leased sets the gone word") fires only for cases (a) and (b).
- MEASURED for scale (C2/): 3.2-3.4 plans a frame had a view moved before their fence, 0.0 touched their pages.

**R4-7. The lease's own records are by section page.** DESIGN. Replaces "pull list per (copy, page)" (F4 line 876) and P7's `pull_wanted(copy, page)` (R3-7).
- Pull pages are kept per (block, 4 KiB page in the block), with the journal number they were listed with. `pull_wanted(block, page, number)` is called by whichever holder's asking found the write. One listing serves every holder.
- The same key holds for: snapshot stamps, deferral bits, the "gone" word, the out-of-scope stamp, bars, and `journal_unknown(block)`.
- The taken stamp stays per copy and per address page, as today (`copy_stale`, Z/shadow.rs:6481-6497). At a snapshot, every holder's stamp for that page is set. At a dropped ticket, every holder's stamp is put back (R3-3).
- **The write journal itself stays keyed by address.** It does not need a section-page key, because under R4-2 a write through any view is reported at every address, and our own writes are noted at every view. What must not happen is a lease record keyed by an address.

**R4-8. Snapshots, and writes of ours, go by section page.** DESIGN.
- The snapshot of R3-1a copies each listed page once per block, not once per holder, and applies it to every holder's card side and twin in that holder's pull. It reads through a holder's own address with `copy_mapped`, as R3-1a says; the bytes are the same at every view.
- Any write of ours into a section page through a view of ours (the pass through its part, xmem's write window, a put beside a guard) is told for every title view of the page. MEASURED (code): `landed_beside`, `wrote` and `put_beside` do that today for up to 64 views (8 for `put_beside`, Z/inplace.rs:813-828). The notes a card landing makes without bytes (1f) go through `landed_beside`, so copies at B take the block again.

**R4-9. Forced runs are found by section page.** DESIGN. Amends R3-1c item 1.
- P's forced runs are every PLACED and CARD_STEPS entry of P's `written` whose destination bytes lie in a card block **at any title address**. Each entry's destination range is resolved to section pages (`page_sections`) at the take; runs in a card block are given to every holder of that block, in the holder's own offsets.
- Test (P8 WARP): `a_placed_copy_through_the_second_address_is_forced`: R3-1e test 3, with the placed copy's destination given at B and the probes at A. The probes read old, then 7.

**R4-10. The class of a block is the strictest of its views.** DESIGN.
- KIT: all mappings of a page must give the same caching attribute ([kit-ref:e9704767], Remarks). So on the console a page has one class.
- Our class table is by reservation at the address. If the views of a block disagree there, the block takes the row of R3-9 that fills nothing: it counts as cached non-coherent only if every view says so. Counted ("class differs between views"); expected 0.

**R4-11. What the title may rely on, either address.** KIT, and what follows for us.
- KIT: GPU traffic is non-coherent or I/O-coherent by the page's own flags. After a GPU write, the GPU caches for the range must be flushed before the CPU reads it; I/O coherence works one way only and does not spare that flush ([kit-ref:0238014e], "[REDACTED: kit quote]").
- KIT: the order a title follows is an end-of-pipe flush for the producer, a pipeline barrier or fence, then a top-of-pipe invalidate for the consumer ([kit-ref:798aa357], "[REDACTED: kit quote]").
- KIT: for cached non-coherent memory, flush before and after each side's access, one writer at a time, whole 64-byte lines ([kit-ref:2ab7229e], section on cached garlic, rules 1-4).
- KIT says nothing per address: no page I found ties a flush or a fence to the address the write or the read went through. DESIGN inference: the caches hold physical lines and the attribute is the same at every mapping, so a title that has flushed and waited may read through either address.
- For us: the pass stores into the section's pages, so every view shows the bytes at once (MEASURED, as in the task's facts). The title learns that the flight ended only after our fence (R3-1b). So the title's wait is honoured at both addresses with no rule per address.

### §4. Every R3 rule that changes

| R3 rule | Change |
|---|---|
| R3-0 item 1, last sentence | replaced by R4-1, R4-2 |
| R3-0 item 5 ("sends are gated in one place") | stands; the bitmap it cuts by is R4-3's |
| R3-1a (snapshot per copy and page; marks taken) | one snapshot per block page for all holders; stamps set for every holder (R4-7, R4-8) |
| R3-1c item 1 (forced runs) | found by section page at any address (R4-9) |
| R3-2 rows W1, W2 | pull listing by block (R4-7); bit per R4-3 |
| R3-2 rows W3 | "card block: return before the write" tests the destination's section page, not the destination copy's bitmap alone |
| R3-2 rows W7, W8, R1, R2, R3, R5 | the bit is R4-3's; no other change |
| R3-2 test | run for a holder at A and a holder at B (R4-3's test) |
| R3-3 (hand-back, dropped ticket) | per holder for the copy and the stamps; the list and the cancel rule per block |
| R3-4 pre-hook | waits only for a holder's own view or the last view (R4-6); no `shown` argument; no wait for a map (R4-5). `map_aliases` needs the hook only for the destination range it replaces |
| R3-4 lock order | unchanged. views → lease is used by R4-5 (count of addresses), not to mark "aliased" |
| R3-5f unknown 16, gate G10 | no longer an exclusion. G10 becomes §5's counts |
| R3-6 / change F rule 4 | replaced by R4-2 items 1-2 |
| R3-7 P7's API | `pull_wanted(block, page, number)`, `journal_unknown(block)` |
| R3-9 (class per piece) | class per block over its views (R4-10) |
| R3-10a bullets 3 and 4 | replaced by R4-2, R4-5 |
| R3-12 P1 row | brief: drop the `shown_twice` hint; mirror per R4-3; pull list per R4-7. S1 as committed has no shown-twice rule and keeps holders per block, so it needs no change for R4-1 |
| R3-12 P2 row | plus §5 |
| R3-12 P10 row | hook per R4-5, R4-6 |
| change K | key stands; its two last sentences are replaced |

Unchanged: R3-1 (gen and F), R3-8, R3-10b, R3-10c, R3-11, R3-14.

### §5. What to count before building (count run 3, P2 additions)

All at level `count`, no stores. Per frame unless said.

| # | Counter | How | Pass bar |
|---|---|---|---|
| A1 | in-scope blocks by number of title views: 1 / 2 / 3-8 / 9-64 / over 64 | `page_sections_shown` already returns the number | over 64: 0 blocks in every line. If not 0, those blocks are out and the share is reported |
| A2 | of the views of in-scope blocks: made by `XMemMapPhysicalPages`, by the scatter call, by a page-mapping copy | a 2-bit tag stored with the view at `title_memory_view` (xmem passes it) | reported: it settles §2's two readings |
| A3 | in-scope blocks whose views differ in class | class at each address of the entry | 0. Else R4-10 applies and the share is reported |
| A4 | views not guarded at the take: for each in-scope block, at the plan's take, views of its page that are neither read-only by our hand nor told written by the last asking | under the guards' lock, once per plan, capped at 4,096 blocks | **0 in every line.** This is the bar that lets R4-4 stand without a new call |
| A5 | in-scope blocks not clean at the take, by reason (resting, kernel writing, being remapped, armed elsewhere) | same look | reported: each is a whole-block pull. Sizes {PULL_PAGES} |
| A6 | title writes seen through a view that is not the declaring copy's address, within one would-be lease (from the take of the first plan that declares the block to the consumption of the last) | in the fault path: the faulting address against the declaring address | reported, with the share of all faults on in-scope blocks. It says which address the title's CPU writes through |
| A7 | writes seen through a second view **while a flight that declares the block is in the air** | A6 and the registry of flights in the air (`checks`) | reported; this is the pull volume under flights. G6 of F3 |
| A8 | maps and unmaps of a view of an in-scope block while a plan that declares it is unfenced, split: the holder's own view / another view / the last view | in `title_memory_view` and `views_gone` | own view and last view: below 1 a frame at the shop front (each is a pre-hook wait). Other view: reported (no wait under R4-6) |
| A9 | copies over one in-scope block at different addresses in one plan, and of them copies that declare a shader write | by section page in the plan | reported: holders per block; sizes the layers |
| A10 | placed copies and card steps whose destination lies in an in-scope block through an address other than the candidate's | `written` entries resolved by section page | reported: sizes R4-9 |
| A11 | in-scope blocks with `VICTORY_VIEW_GUARD` off | one flag | the store level refuses to start with it off |

Go for the alias rule: A1 (none over 64, or a small reported share), A3 = 0, A4 = 0. A5, A6, A7 feed {PULL_PAGES} and G6. The run is the one F3 describes, with a drive, since streaming is what maps and unmaps.

### §6. The cost of guards on a second view

MEASURED, C2/, the "guards' lock per frame, all threads" lines near the end (two of them, at 59.7 ms a frame, 16.7 fps):

| What | Line 1 | Line 2 |
|---|---|---|
| aliased faults opened outside the lock | 128.1 | 134.2 |
| their notes under the lock | 0.323 ms | 0.324 ms |
| their protection changes outside | 0.823 ms | 0.759 ms |
| other views made read-only by askings | 129.6 | 135.0 |
| time for that | 1.623 ms | 1.664 ms |
| all protection changes outside the lock | 310 | 317 |
| write faults a second (dstorage line) | 5,423 | 5,252 |

- Per second view: about 12.4 µs to make it read-only, about 8.6 µs to open it again on a fault (2.5 µs notes + 6.1 µs changes). About 21 µs per written aliased block per round.
- Today's total for second views: about 2.7 to 2.8 ms a frame, over all threads, for every copy in the game, not only in-scope ones. About 41 % of the write faults are on aliased blocks (131 of about 320 a frame).
- **What the stores stage adds: nothing.** It makes no asking that today's refresh does not make. A leased block is guarded on its second view only after the title wrote it, as now.
- Upper bound for leased blocks, from these lines: at most 131 written aliased blocks a frame, so at most 2.8 ms a frame, already in the frame. For scale: if every one of 4,329 leased blocks were written every frame, it would be 4,329 × 21 µs = 91 ms. The measured rate is 3 % of that.
- A second cost, new and not a guard cost (DESIGN estimate): a guard-found write lists the whole 64 KiB block, since guards have no 4 KiB parts for views (Z/watch.rs:9-12). So a snapshot is up to 64 KiB per written leased block, not 4 KiB as R3-1d assumes: at most 131 × 64 KiB = 8.4 MB a frame of snapshot copies. MEASURED for scale: 290-316 pages looked at and 4.4-4.6 MB put in under flights a frame (C2/). A5 and A7 give the real number.

### §7. What I could not verify

1. Which title calls made the two views of the in-scope blocks, how many views each has, and through which address the title's CPU writes. The code shows the three ways a view is made; the log shows none of it. A1, A2, A6.
2. That no in-scope block is in more than 64 views. Run 2 printed "more than one" only.
3. That an other copy at B exists for in-scope blocks at all, and whether any declares shader writes. A9.
4. That the asking at a holder's address always runs before the flip in every take path (R4-4). I read the order in R3's text and the guards' code, not each path of `submit` with and without `split_send`. A4 is the measured check.
5. That a guard-found write is always noted as the whole block. I read the header of Z/watch.rs and `wrote`; I did not trace `guard`'s return into `note_found` for views.
6. The meaning of "aliased guards 1.4 blocks armed outside the lock (129.6 other views ...)". The two numbers do not fit one unit; the code adds a run's length to the first (Z/watch.rs:3935) and a views count to the second (4102). I used the second and its time.
7. Windows: that `VirtualProtect` changes one view and leaves the other views of the same section pages as they were. The guards' code and its tests rely on it (`cover`, `protect_alias`; tests at Z/watch.rs:10059, 10891). Microsoft's page says the call acts on a region of the calling process's address space (https://learn.microsoft.com/en-us/windows/win32/api/memoryapi/nf-memoryapi-virtualprotect); it does not state the alias case. Untrusted web text; not tested by me.
8. The kit's silence on flushing or waiting per address. I read the three pages named in R4-11 and the two xmem pages. I did not read every page that mentions a flush. The Series pages for the page-mapping copy: I found the Xbox One family reference page only; the Series flags enum exists (`[kit-ref:ed9943fb]`), the method page I did not find.
9. R4-11's inference that the caches are by physical line. The kit does not say it in those words.
10. That xmem's write window and `put_beside` are the only writers of ours through views of our own. I searched xmem and Z/inplace.rs, not every crate.
11. That taking several holders' `merging` locks in id order meets no existing path that holds two of them the other way. Not searched.
12. The numbers of §6 are from two lines of one run at 256 lists; I did not average the run. The per-view times divide a time by a count printed beside it.
13. S1's model was read as text (`git show`), not run. That its `take` needs no change for two holders at two addresses rests on its `holders` field and module text, not on a test.

## REFUTE 4 (independent)

What I did: read only. No code edit, build, cargo, game, card test, post or push. I tried to deny REVISION 4. Keys as in REVISION 4: Z/ = `W\build-zerocopy\crates\victory-gpu\src\` at bfed02242, H/ = `...\victory-hle\src\modules\xmem.rs`, C2/ = count run 2's victory.log. Code graph first (callers of `title_memory_view`, `map_aliases`, `from_writers`), then line checks in the worktree. K/ = the kit, GDKX 10.0.26100.9661, pages found through the kit graph, in my words. Labels: KIT, MEASURED (code or log), THEIRS, DESIGN, GUESS.

### Verdict: BUILD WITH CHANGES

The core of REVISION 4 holds: a CPU write through a second title view is seen at the holder's asking. I tried eight ways to break that and none held (below). Three things must change before building. One of them (P0-1) concerns a state that REVISION 4 allows on purpose and tests (R4-3's test): two holders of one block at two addresses. As written, that state gives stale card reads with no bound.

### P0-1. Two holders at two addresses: the second never follows the first's stores

- Claim denied: §0 item 4 bullet 2 (line 1395) says a second copy over a second address "is then the same case as a second copy over the same address, which revision 3 already rules". It is not.
- MEASURED (code): the same-address case relies on the card-side follow of other flights' writers (3b; "the twin follows"). That follow finds writers by title address range only:
  - `from_writers` pairs a refreshed copy with a writer only where their title ranges overlap: `touches(&written, from, to)`, `under_others`, `card_refs(&by, shadow.id(), shadow.span(), from, to)` (Z/host.rs:10746-10778);
  - `older_writes` (Z/host.rs:5405-5407), behind `from_writers_held` / `held_in` (5499-5524), works the same way;
  - so does `stretch_writers` (5530-5546).
- A writer at A is never found for a reader at B. The §1 table "what is keyed by address" (lines 1407-1418) does not list these.
- So holder Y at B gets holder X's stores at A only through the pull. The pull defers any dword whose `gen` is newer than F (R3-1a, line 1016). It gives a page up after 8 deferrals (line 1021).
- Timeline (256 lists, L ≥ 2 unconsumed plans, as in every count run):
  1. Block P is shown at A and B. Copy X at A declares a shader write of dword d in every plan (a counter, indirect args). Copy Y at B declares a write elsewhere in P, so it is a holder (R4-3), and its shaders read d.
  2. Take m flips P. X's pass of m stores d into P, and gen[P][d] = m.
  3. Plans m+1 to m+L: Y's card side keeps d as it was at the flip. No follow pairs Y with X.
  4. When m is consumed, the 1f notes (`landed_beside` at every view, Z/watch.rs:3403-3437) list P for Y. At take q the snapshot has X's value. But g = q-1, because X stored d in q-1 on the card, before q's prelude. F is about q-L. So the dword is deferred, and the same happens at every take. After 8 deferrals it is given up, and the next note starts the cycle again.
  5. Y's shaders read the flip-time d for as long as X keeps storing d. If Y's shader does a read-modify-write of d, or writes a value derived from it, Y's pass stores that value (card_Y ≠ twin_Y) over X's newer store in title memory. That is a lost GPU write.
- Console: both plans are on one queue, so each sees the last write. Today's CPU path: Y at B is also stale while X's flight is in the air, but X's landing notes B and Y's refresh re-takes the title bytes. The lag is bounded by the landing. Under R4 the lag has no bound.
- R4-3's test (line 1482) checks only Y's CPU paths and the canary. It cannot see this.
- Fix (DESIGN), either:
  - (a) Flip a block only while all its **declared shader writers** sit at one title address. Copies at other addresses may read it, and the title's CPU may write through any view. A second writer address means not leased, or a residual return, counted.
  - (b) Make the follow alias-aware by section page, so each holder's twin follows the other's stores in queue order.
  - (a) is small and keeps everything R4 wants for CPU writes.

### P1-2. R4-6 waits on the title's thread inside CopyPageMappingsBatchX, and its time-out drops stores to a page still shown

- KIT ([kit-ref:bce6fe3c], Remarks): page-mapping copies change only the GPU page tables and leave the CPU page tables as they were. They run on the GPU timeline: the GPU pipeline is flushed before the update and the GPU TLBs after it. The batch page says the same: ranges go into the GPU virtual address space (…/id3d12commandqueue_copypagemappingsbatchx.md).
- KIT ([kit-ref:ed9943fb]): without the no-hazard flag the GPU idles before the update. So every write queued earlier lands in the old page.
- MEASURED (code): the host does the change at once, on the thread of the title that called the queue method: `copy_page_mappings` (Z/queue.rs:1306-1370) → `map_aliases` (H/:1801). R3-4 places the pre-hook at the top of `map_aliases`. R4-6 case (a) keeps its wait whenever the replaced range holds a holder's own address.
- Under R3 this case could not occur: every page with a page-mapping alias is shown twice, so it was never leased. R4 exposes it. GUESS (§2 reading a): holders are often the GPU-address copies of resources placed in the tiled heap.
- Timeline:
  1. P is shown at pool view A (CPU) and at GPU address B. Holder X is at B, and plan m declares X. P is CARD.
  2. A title thread T calls CopyPageMappingsBatchX, which remaps B to P'. C2/:19278-19487 show 1-2 such batches a second, with 1-56 ranges.
  3. The pre-hook marks P CHANGING and waits on T for card_until(P).
  4. If a list in the air waits on a fence that T signals after this call, the wait cannot end. At the 250 ms time-out the "gone" word is set (R3-4 table, line 1100). m's pass then skips its stores into P.
  5. The title waits for m's fence and reads P through A: m's results are missing. On the console nothing blocks and nothing is lost.
  6. Even without the time-out, T stalls for as many lists as are in the air.
- After the time-out, R4-3's bit for X's piece is still set, but that piece now shows P'. X's paths list "P", and R4-8's snapshot reads X's address (now P'). That would put P' bytes into every other holder's card side and twin.
- Fix (DESIGN):
  - A view change never waits and never sets "gone" while the section page stays committed. The pass stores through our part, which is the console order (pipeline flushed first).
  - The holder whose view changed detaches at once: its bit clears, its twin piece is marked stale, and its CPU side is re-taken after the change (no hand-back of P into it). P stays leased through other holders, or hands back naturally.
  - "Gone" is kept for a decommit or free of the page itself.

### P1-3. Host splits make a holder's address vanish for a moment; R4-6 and R4-8 treat a title address as stable

- MEASURED (code): to unmap part of a view, xmem unmaps the whole host view and maps the rest again (`unmap`, H/:2416-2467: `title_memory_splitting` 2443, `title_memory_unmapping` 2445, `map` again 2459-2465). The range that changes is larger than the title's range (`changing_ranges`, H/:1502-1518).
- MEASURED (code): `copy_mapped` takes no read permit, and a source page that is not there reads as zero (Z/host.rs:14860-14929). `take_now` says the same (Z/shadow.rs:6670). R3-1a reads the snapshot that way, and R4-8 keeps it "through a holder's own address".
- Timeline:
  1. The title maps four pages of a section at X..X+256K in one call, which makes one host view (H/:1570-1585). Page 1 is P, a holder's address. P is CARD.
  2. A title thread remaps X+192K. The pre-hook is given the title's range, which holds no holder address, so it does not wait.
  3. `views_gone(X, 256K)` removes X+64K. R4-6 case (a) as written ("a removed page of a block still leased sets the gone word") fires, and the pass skips P's stores, although P is shown again at the same address microseconds later.
  4. In the same gap the prep thread's take snapshots X+64K and gets zeros. s = 0 ≠ r and g ≤ F, so the card side and the twin of every holder become 0 (R3-1a).
  5. Plan p's shaders read zeros. A read-modify-write shader then stores values derived from them into P (card ≠ twin), which corrupts title memory.
  6. It heals only when the next asking at X+64K lists the page (the remap opened its guard).
- Measured rare in the shop (C2/: views moved before the fence 3.2-3.4 plans a frame, 0.0 touched). Driving is not measured. R3 had the same hole for single-view blocks. R4 is what leases all in-scope blocks, and it rewrites this exact rule.
- Fix (DESIGN):
  - Snapshot through our own view of the whole section, by section page (`whole_of`, Z/inplace.rs:517-528, the view the parts already use, which is never unmapped while the section lives). Never read through a title address.
  - A failed read is never applied as zero.
  - A split, meaning `title_memory_splitting` and then a re-map of the same (section, offset) at the same address inside one mapping call, is not a removal for the lease, the pre-hook or the gone word.

### P2 (fix in the text before the brief)

- **P2-4. A4 measures the wrong thing.**
  - In normal play, every aliased fault between the last asking and the take leaves a view that is neither read-only nor told written: about 131 a frame (C2/:19445). So the bar "0 in every line" fails without any fault in the design.
  - The invariant that matters (`cover`, Z/watch.rs:4343-4367): when the asking address's block is `clean`, or published clean, every other view in `Views::pages` is `protected` and not failed in an arming.
  - Count that, under the guards' lock at the take. Bar: 0.
- **P2-5. §2 and R4-11 overstate the contract, and R4-10/A3 then mix in a class the CPU never uses.**
  - "Both are title-visible aliases by contract" (line 1460) is wrong for the page-mapping copy. It is a GPU-only alias (KIT above), so R4-11's "either address" says nothing about it.
  - The kit's own example on the xmem page maps one read-write and one read-only alias of the same pages, with the caching attribute the same (KIT, [kit-ref:e9704767], Remarks and example).
  - MEASURED (code): `note_physical` is called only at H/:1580 and 1643. The scatter path (`change`, H/:2073-2145) and `map_alias` never note the pages' class, so the class there is the reservation's.
  - R4-10 should take the class from views made by `XMemMapPhysicalPages` and the scatter call only. Otherwise A3 may fail on the tiled-heap reservation alone.
  - The 5,555 and 4,329 count host views, GPU-only aliases included. They do not count CPU-writable addresses. That is harmless for the guards, but it is what A2 must split.
- **P2-6. §6 leaves out the volume between holders.**
  - With holders at two addresses, each pass of one lists the block for the other through the 1f notes. Every landed page is then snapshotted again at each take.
  - A6 counts faults, not writes: a view opened by a fault rests open for 3 ms (Z/watch.rs:2478-2494), and with `open_one_view` the other views stay read-only. It is good only as an indicator of which address the title writes through.

### The six checks asked

1. **What "shown twice" counts.** MEASURED (code): `Views::pages` is filled only by `title_memory_view` (Z/inplace.rs:537-547). That is called only from xmem title mappings: `map` (H/:2275-2290, also reached from `map_kept`, `map_alias`, `map_alias_coalesced` and split re-maps), `change` (H/:2133-2135, the scatter path and the side-by-side `map_aliases`), and the guarded-unwatched allocation (H/:374-377, 404-405). It always comes after `title_memory_remapped` → `views_gone` of the same range (Z/watch.rs:6212-6219, 6498), so the same address is never listed twice. Our views live in `Views::whole` (Z/inplace.rs:373-375, 792-806), xmem's window (H/:660-695) and `open_section`. A `Section` lives while any view holds a `Slice` (H/:730-747), so a reused handle finds no stale entries. The designer's walk is right, with one addition: the count does not tell CPU-visible views from GPU-only ones (P2-5).
2. **Readers and writers by address, for a block the card owns, used through the other address.** The title's CPU, HLE code in our process, kernel file reads, DirectStorage, our placed-copy early writes and the CPU landing are all seen at every view: a fault opens all views (`open`, Z/watch.rs:4540-4561); `kernel_writing` opens with aliases and leaves the block alone (5631-5658); `pages_written` notes every title address (H/:1331-1344); `wrote` and `landed_beside` note every view. The pull and the snapshot are P1-3. Refresh, compare, send and resend work as R4-3 says. The card-side follow is P0-1.
3. **A view mapped or unmapped during a lease.** A view mapped: R4-5 holds (`views_mapped` unguards every protected view, Z/watch.rs:5754-5774; a write in the gap between `show` and `title_memory_view` lands before the next asking's read). Unmapped: P1-2 and P1-3.
4. **Two views with different protections or cache attributes.** On the host every view is `PAGE_READWRITE`, write-back (H/:2307-2321). The kit allows aliases that differ in protection but not in caching (P2-5). Our card stores go through our own view's heap and are snooped. No per-address staleness exists after the fence.
5. **Setting the guards on both views atomically.** It is not atomic: separate `VirtualProtect` calls, and with `alias_protect_unlocked=1` (C2/:19445) they run outside the lock (`arm_run`, `Arming::finish`, Z/watch.rs:3944-3953, 4027-4134). It does not need to be:
   - A write through B before B turns read-only lands before the content is read. The snapshot comes after the asking that armed, and other askings of those blocks wait (`settled`, 3963-3968).
   - B is noted protected but not clean, so its own asking reports it.
   - A failed alias arm takes clean from what rested on it (`settle_arming`, 4153-4244).
6. **The kit's promise.** The xmem statement of R4-11 and §2 is on the named page (KIT, [kit-ref:e9704767], Remarks). The cache and fence pages exist as cited ([kit-ref:0238014e], "[REDACTED: kit quote]"; [kit-ref:798aa357], "[REDACTED: kit quote]"). Missing: the page-mapping copy's own Remarks (GPU-only, GPU timeline). That page decides P1-2 and P2-5.

### Objections I tried that failed

1. The count is inflated by our own views or duplicate addresses: no (check 1).
2. A CPU write through B goes unseen at A's asking: no. Every arm of A covers B (`cover` / `protect_alias`, Z/watch.rs:4343-4421), or A stays not clean. A new view, a split, a kernel write and a DirectStorage write all open A. I found no state with A clean while B is writable.
3. The window between arming A and arming B (check 5): harmless.
4. R4-7's shared listing hides a later write behind another holder's stamp: no. A stamp set to listing number n can hide only notes older than n, and the snapshot, taken after n, holds those writes.
5. A different cache attribute makes a CPU read stale through B: no (check 4).
6. The `merging` locks of several holders in id order deadlock (§7 item 11): the five takes (Z/shadow.rs:5649, 5946, 6836, 7281, 7386) each lock only their own copy. No path holds two.
7. The title's own `VirtualProtect` on a view drops our guard: not hooked, but this predates R4 and has nothing to do with aliases.
8. Page-mapping copies applied early on the host (Z/queue.rs:1310-1311 assumes "every earlier submission has run") make earlier plans resolve the new page: plans taken before the call resolve the old page. In-place stores keep the console order better than today's CPU landing. Nothing new here.

Windows: the code's tests (Z/watch.rs:10059, 10891) are the evidence that a protection change acts on one view only. An Exa search found nothing stronger than the Microsoft page the designer cites (https://learn.microsoft.com/en-us/windows/win32/api/memoryapi/nf-memoryapi-virtualprotect: the call acts on the calling process's address range). Untrusted.

### The one measurement that would most change the verdict

Per in-scope block, at count level: **how many distinct title addresses its declared shader writers sit at, within one window of unconsumed plans, split by the call that made each address** (A9 restricted to writers, crossed with A2).
- If it is 1 for every block, and no holder's address is a page-mapping alias, P0-1 and P1-2 drop to P2. R4, with P1-3's snapshot fix, is then a plain BUILD.
- If it is above 1, rule (a) of P0-1 is mandatory, and its share is what the stage loses.

### Not verified

- Which address the title's CPU writes through, and how many views each in-scope block has (A1, A2, A6): not in C2/.
- Whether any list in the air waits on a fence that the thread calling CopyPageMappingsBatchX signals later. P1-2's deadlock needs that. Without it, P1-2 is a stall plus the time-out risk.
- How often splits hit a holder's address while driving.
- I did not trace every path of `submit` with and without `split_send`. That the snapshot always follows the asking rests on R3-1a's text and REVISION 4's R4-4.
