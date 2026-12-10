# ZEROCOPY-PRIVATE-WIRING: the store pass lands into the title's private allocation, opened in place (design, 2026-12-01)

Design only: no code edit, no cargo, no game, no card test, no git change, no post. One file written: this one. It still needs an independent refute before any builder starts (design, refute, build).

**Goal.** The 15.1 MB and about 11.6 ms a frame of copy-back that land in ONE allocation (slot 1, 0x948a00000, 1,277 MiB = 1,339 MB, asked write-combined GPU read-write, mapped by our host read-write with a write watch) stop being fetched and merged by the CPU. The allocation is opened as card memory at the title's own address, and the store pass that is already built stores the card's changed dwords into it, inside the flight, ahead of our fence.

**Keys.**
- S/ = `W\build-zerocopy-store\crates\` (branch `max/zerocopy-store`, 4d6f7d2d8). Every S/ line below was read there. Stage W0 moves the work to an integration branch, so every line must be checked again in the worktree that is edited.
- C/ = `W\build-zerocopy-census\crates\` (`max/zerocopy-census`, 46232823d): the allocation registry and the import wrappers.
- P/ = `W\build-zerocopy-private\` (`max/zerocopy-private`, e06b6e31a): the card tests and the private `Title` of the rig.
- CARD = `W\ZEROCOPY-PRIVATE-CARD.md`. MINE2 = `W\ZEROCOPY-KIT-MINE-2.md` (V1, V5, V8, V9). R3 = `W\ZEROCOPY-Z1-STORES.md`, REVISION 3. PRIV = `W\ZEROCOPY-PRIVATE.md` and its refute.
- Kit: GDKX 10.0.26100.9661, in my own words only.
- Labels: KIT, MEASURED (ours: a card test, a log, or code read), THEIRS, DESIGN, GUESS. A named blank is written {NAME} with the stage that fills it.

**The switch.** One launch switch, `VICTORY_INPLACE_PRIVATE`, default `0`, off on Wine (`on_wine`, S/victory-hle/src/modules/xmem.rs:38).

| Level | What runs | What the title can meet |
|---|---|---|
| `0` | nothing: no registry, no hook, no thread, no new call. A test proves the off path makes no new call | byte-identical to today |
| `count` | registry, writer widths, private candidates in the count pass (twins on the card), CPU-side counters. No part is opened, no hook is live | nothing |
| `loads` | `count`, plus: hooks live, parts opened, the store pass runs with stores off and counts would-blend per dword. Every piece still lands by today's copy | a backing-changing call closes parts first |
| `store` | `loads`, plus: blocks are leased and their changed dwords are stored on the card | as `loads` |

---

## 1. Scope rule

**Which allocation** (DESIGN). At first only this one: a private allocation made by `XMemVirtualAlloc` with a null base, committed in the reserving call, write-watched, class write-combined, 64 MiB or larger. In the census run that is slot 1 alone.

**Which classes** (KIT V8, `memclass` names at S/victory-gpu/src/memclass.rs:65-80):

| Class | Leased | Why |
|---|---|---|
| `wc` | yes, first | the 15.1 MB are here (MEASURED, census) |
| `coherent` | later, own stage, after a count | 0.05 MB a frame in slot 0 today (MEASURED): no gain yet |
| `noncoherent` | later | 0 pieces in scope (MEASURED) |
| `uncached` | **never** | KIT V8: end-of-pipe writes there are CPU-visible at once and are polled without a sync; the 64 KiB label block stays the CPU's. `class_out` already keeps it out (S/victory-gpu/src/host/inplace_land.rs:883-888) and that test is kept in front of the new one |
| `gpu-ro`, `cpu-only`, `unknown` | no | nothing to store, or no contract |

**How a private candidate is recognised** (DESIGN). There is no section page, so the key is the allocation and the offset in it:
- A registry of private allocations: (serial, base, length, class, state). The serial is ours and grows on every allocation, so a freed and reused address gets a new one (PRIV R-P5). It is fed where the layer already hears of allocations and frees: `title_memory_allocated` (S/victory-gpu/src/watch.rs:2236; the census feeds its own registry at C/victory-gpu/src/watch.rs:2243, `census::allocated`, C/victory-gpu/src/census.rs:827) and `title_memory_freed` (S/watch.rs:6270). The class comes from `title_memory_protection` (S/memclass.rs:134), called at S/xmem.rs:241.
- Lease key: `Block::of((PRIVATE | serial, offset))` (S/victory-gpu/src/host/inplace_land/lease.rs:87-96). A high bit of the section word marks the allocation, so the lease model is used unchanged.
- The two places that send private pieces away today take the registry's answer in place of `NOT_VIEW`:
  - `ensure_twin`: the `shown_bytes` test (S/inplace_land.rs:905-909);
  - the scope pass of `plan`: `page_sections_shown` returns `None` (S/inplace_land.rs:1586-1589, the match at 1620-1622). `Cand.at` becomes (PRIVATE | serial, offset) and `twice` is false.
- A piece is a candidate only if all of it lies in one in-scope allocation that is not barred, its class is `wc` on every byte (`memclass::pieces`, S/memclass.rs:248), and its first and last byte sit on a dword boundary (`store_cuts`, S/victory-gpu/src/host/inplace_land/store.rs:573-590 already refuses the rest).

## 2. Opening

**Part size: 64 MiB, at 64 MiB multiples of the allocation's offset; 20 parts for this allocation, the last 61 MiB.**
- MEASURED (CARD 1.2): a part must start on a 64 KiB boundary and may have any 4 KiB length; 20 of 20 parts of 64 MiB open at once.
- MEASURED (CARD 1.4): an open costs 3-18 ms whatever its size. So 2 MiB parts (638 opens, 2.7 s) are out, and the whole heap as one part (51-70 ms) is the cheapest per byte.
- Why not the whole heap: a part locks what it covers (CARD, "locked memory"), and this PC runs with 0.5-2 GB of physical memory free (MEASURED, WORKBOARD 02:15). Parts let the layer lock only the 64 MiB regions the card writes. MEASURED (code): one raw view is at most 512 MiB (`MOST_BYTES`, S/victory-gpu/src/host/inplace_land/slots.rs:52) and `raw_view` has its first element fixed at 0 (slots.rs:347-362), so the whole heap would need view offsets too.

**The record format.**
- MEASURED (code): the built store record does not pack `slot << 21`. That packing is binding (b) of the rig (`mix.rs` in P/). The store record carries the slot, the slot's generation and the first byte in the part as three words (`PART_BYTES`, `STORE_RECORD_BYTES`, S/store.rs:117-121; the shader's `slot`, `generation`, `at`, S/store.rs:170-176; `Target::words`, slots.rs:83).
- What does assume 2 MiB is the slot table's key and lookup: `Key::Part { section, offset, big }` (slots.rs:56-63) and `Map::page` (slots.rs:232-238), which tries the 2 MiB part and then the 64 KiB page.
- DESIGN: add `Key::Private { alloc: u32, part: u16 }` and `Map::private(alloc, offset)`, which returns the slot of part `offset >> 26` and `at = offset & (64 MiB - 1)`. `at` stays below 2^26, so the 32-bit word holds it. The shader, the record and `store_part` (store.rs:555-563) do not change. A piece that crosses a part's end is cut by `store_cuts` through its `room` argument, as today.
- The table keeps its 8,192 slots; this allocation uses at most 20.

**When, and on which thread** (DESIGN).
- Not at allocation time: the device may not exist when the title allocates at boot (GUESS, not checked), and opening all 20 parts then would lock 1.3 GB before anything is known about where the card writes.
- Lazily, by a worker thread of our own ("inplace-private"), never the submitting thread and never a title thread. A part is opened when the count of the last second shows candidate pieces in it and the memory rule below holds. At most one open a second. A part is opened once and stays open until the allocation is barred or the process ends. No part is ever closed and reopened per frame (CARD rule 1).
- Until its part is open, a piece lands by today's copy. So opening is never urgent and never waited for.
- Memory rule (PRIV refute P1-4): a part is opened only if available physical memory, after counting the part's bytes that are not resident now, stays above 768 MB. A refused open is counted and tried again after 10 s. {RESIDENT} = the resident share of each part, printed by W3 at `count`.
- Open path: `inplace::place_part` (S/victory-gpu/src/inplace.rs:120-131) with `private_whole` asked first (inplace.rs:842-852), then `Slots::bind` (slots.rs:466-475) under the parts mutex. MEASURED (code, slots.rs:8-14): the table's descriptors are volatile, so a free slot may be written while lists that bind the table are in the air.
- Check after an open (PRIV P2 item 4, with refute P2-5's fix): the card reads 64 dwords of the part that are not zero and the CPU reads the same ones; they must agree after one retry, else the part is closed and the allocation barred. No check ever stores into title memory (R3-8).

**The open names every page of the part once** (MEASURED, CARD row 3: opening 20 parts named all 326,912 pages; a close names nothing).
- Rule: nothing is reset, before or after an open. The pages stay named, and the next ordinary asking returns all 16,384 pages of the part.
- Why no title store is lost: the named set after an open is a superset of the pages the title wrote before, during and after it. MEASURED (CARD row 3): CPU stores with parts open are named 4,096 of 4,096. CARD rule 2 forbids a reset after the open, because a title store between the open and that reset would vanish.
- The cost: every copy that covers pages of the part refreshes them once. The bound is the bytes of copies over the part, at most 64 MiB of memcpy and sends, paid at the next takes. {OPEN_TAX} = ms and MB of that refresh, printed by W5 for each open. One open a second keeps two taxes out of one frame.
- GUESS: the kernel names the pages because the driver locks them for writing. A direct read into title memory by the kernel would be named the same way; nothing here relies on it.
- Not measured: an open's cost under a running game, and whether it stalls other threads (CARD, "what was not run"). W5's log line gives both. If an open stalls the submitting thread by more than 5 ms, opens move to a loading screen or the stage stops (rule S9).

## 3. The store

Everything below is R3 applied with (allocation serial, offset) in place of (section serial, offset).

**Kept as R3 has it** (DESIGN):
- **Block states and tickets.** CPU, CARD, RETURNING, CHANGING; tickets given after a plan's last early `None`; a dropped ticket undoes its flips (R3-0 items 2-3, R3-10c). `Lease::begin` / `take` / `close` (lease.rs:377, 388, 515) are called at the end of `card_take`, after `send::take` (S/victory-gpu/src/host.rs:8780), and in `card_done` (host.rs:9329).
- **The twin.** The count's twin on the card is the reference. The store's close moves it only where title memory took the card's value (store.rs, module text).
- **Plan numbers.** 16 bits per stored dword in the `gen` pool, 32 KiB per leased block, written only by the store pass (R3-1a; `number`, store.rs:214-226).
- **The pull list.** A title write into a card block reaches the card as R3-1 says: the page is listed unmarked, snapshotted at the take with `copy_mapped`, and applied in the plan's prelude where the snapshot differs from the twin and no pass newer than F stored the dword. F comes from the ring of (lease number, fence value).
  - Why the pull is not replaced by a card read of the opened part: P+1's free placed copies write title memory while P+1 is prepared (R3-1c), and a read at execute time would show them to P's draws. THEIRS (lxcky77, WORKBOARD 01:48): unguarded pulls leaked in 99-100 % of 1,000 submits.
- **The CPU-side gates** of table R3-2: section 5 walks them.
- **Forced runs** for placed copies and card steps (R3-1c, R3-10b), and layers for two candidates of one plan that share a dword (`layers`, store.rs:614).
- **The start-up probe** (R3-8), on a private allocation of our own of 2 MiB made as the host makes the title's; never on title memory.

**Simpler than the section case, and dropped** (DESIGN):

| R3 / R4 item | Why it goes |
|---|---|
| the alias rule (R3-10a, all of REVISION 4), `title_memory_view` marking, "shown twice" | one title address per page (MEASURED, census); a private allocation cannot be shown again |
| the unmap / remap / map pre-hook at the five xmem entries and its 250 ms time-out (R3-4) | no mapping call can reach private memory. The only calls that matter are those of section 7, and their rule has no time-out |
| "gone" words set by `views_gone` and `title_memory_section_gone` | no view. A slot goes stale only when section 7 closes its part |
| the section page map and the 2 MiB / 64 KiB part choice, part budgets, `want` / `unwant` (S/victory-gpu/src/host/inplace_land/parts.rs:170-260) | a fixed table of at most 20 parts per allocation, indexed by `offset >> 26` |
| slot pins, release and reclaim in steady state (slots.rs:242-300) | a part is never released while the allocation is in scope; reclaim runs once, at a bar |
| the natural hand-back of cool blocks (R3-3) | first stages: a block stays the card's until a bar, a demotion or the exit. Only the settle form is built. {CARD_BLOCKS} and the `gen` pool's MB are printed; a natural hand-back is added only if they grow past the budget |
| the partial merge (2d: load, merge, store), the X criterion of R3-7, gap fill, and the per-block cost cap of R3-9 | section 4: a leased block has whole-dword stores only. The pass budget is kept as a stop rule (S6), not as a per-block cap |
| the lazy and view branches of the relay's landing (`land::piece` asking `beside`, S/victory-gpu/src/land.rs:735-736) | private memory has no side view |

**What one plan does at `store`** (DESIGN):
1. Take (prep thread, end of `card_take`): for each private candidate, look up its block's part slot and its sticky writer class (section 4), and ask `Lease::take`. A block flips to CARD only if its class is W4A, its part is open and checked, the `gen` pool has room, and no out-of-scope piece of the same plan touches it. Pull pages are snapshotted here.
2. Record (`card_record`, where the count is recorded today, host.rs:9155): the pull prelude, then at the plan's end the store pass with `storing = 1` and `partial = 0` (the `Step` words, store.rs:183-192). Each leased candidate's record carries a "whole" bit, so its partly changed dwords are plain 32-bit stores of the card's value with no load (the branch at store.rs:326-336 changes). The pass sits in the plan's own lists ahead of our fence.
3. Relay: a piece of a leased block is neither fetched nor merged. The gather skips it by key (the compare and fetch at host.rs:9543-9606; the two `land_card` calls at host.rs:9754 and 9763 get a debug assert). That is the saving.
4. Consumption (`card_done`): the ticket closes. The stored ranges are declared to the journal (`watch::wrote`, S/watch.rs:1314) so that other copies and textures over the same bytes refresh; the write watch does not name card stores (MEASURED). The writing copy's own pages are stamped as taken, the way `landed_beside` does it (S/watch.rs:3403), so that our own store does not come back as a pull page. GUESS: that this bookkeeping can be reused as it is; W8b's builder checks it.

## 4. Partly changed dwords: the rule

**The rule** (DESIGN, on KIT V1). The unit is the 64 KiB block.
- **A block is leased only while every writer declared on it stores 4 bytes or more at a 4-byte-aligned title address. Every changed dword of a leased block, changed in whole or in part, is stored whole: one plain 32-bit store of the card's value, with no load of title memory and no merge.**
- **A block with any narrower writer, or any writer whose width or alignment is not known, is not leased. All of it lands by the ordinary copy.**
- There is no block with both kinds. The 2d merge and its loss of 1,300-3,900 per million CPU byte stores (MEASURED, WORKBOARD 01:25) are never used, and R3-7's "partial = false" decision stands for everything outside W4A.

**Why it is legal** (KIT V1, in my words): a dword that only looks partly changed by value was written whole on the console when the writer's store unit is 4 bytes or wider and aligned. A CPU byte stored into the "unchanged" bytes during the flight races a GPU store of the same bytes there too, and the console gives that race no order. KIT: the page on the raw-address store intrinsics gives each store a signed byte offset and states no alignment rule. So "4 bytes or more" is not enough by contract; alignment has to be known too.

**How the layer knows the narrowest writer.**

| Source | Where | What it gives |
|---|---|---|
| the translated program | `stores()` decodes the console program and tells whether it can store to buffers at all (S/victory-gpu/src/pipeline.rs:670-690; the flag at pipeline.rs:247). DESIGN: it also returns the narrowest store unit by opcode name (`victory-shader`, gfx10/opcodes.rs: `..._store_byte`, `_short`, `_d16_...` are narrow; `_store_dword`, `dwordx2-4` and the 32-bit atomics are 4 or more; `..._store_format_...` depends on the bound view). Code that does not decode, an unknown instruction or an indirect jump gives UNKNOWN, as it gives `true` today | width per program |
| the bound view | the buffer-view declare site (S/victory-gpu/src/draw.rs:6099): the view's format element size and stride, and whether its offset is a multiple of 4 | width and alignment for format stores and view stores |
| the declare | the program's class travels the way the `STORES` flag does (thread-local, set at S/draw.rs:2359-2365) into `defer_gpu_write` (S/host.rs:12790-12804). `Step::GpuWrite` gets a fourth field (host.rs:3373), and `declared_writes` (host.rs:8175-8196) hands it on | a class per declared range |
| stores to computed addresses | KIT (MINE2 V12): a shader may store to any raw GPU address with no binding. MEASURED (code): those stores go through the memory windows, which declare each written page (S/victory-gpu/src/memory.rs:786-789) under the running program. They get the program's width; their alignment is not known | W4U unless proved |
| our own copies | placed copies and card steps (S/victory-gpu/src/host/place.rs:447, S/victory-gpu/src/host/card_steps.rs:1755): byte copies. Both ends on dword boundaries gives W4A, since the copy writes every byte of its range; else NARROW | a class per copy |
| the card-side diff | the count pass sees which dwords changed, not who changed them. It is used for one check only: a changed dword in a block with no declared writer since the block's twin was last equal makes the block UNKNOWN | a guard, not a width |

**Classes:** W4A (4 bytes or more, alignment known), W4U (4 bytes or more, alignment not known), NARROW, UNKNOWN.

**Sticky per block.** A block's class is the worst class of every writer declared on it since the registry first saw the block, whether the piece was flagged or not. It never improves during a run. A block that held back nothing yesterday can still hold a narrow writer's bytes that did not change.

**When it cannot know** (W4U, UNKNOWN): not leased; ordinary copy. A leased block that gets a worse writer is demoted: no flip at that take, one settle-form hand-back (twin to CPU side, R3-3), counted as "demoted", and the block is barred for the run.

**W4U has two ways out, neither in the first stages:**
1. The translator proves alignment from the address expression of the store (a multiple of 4 from the index scale, the instruction's offset and the base). {W4U_SHARE} from W3 says whether that is worth a stage.
2. The user's say, after the counter below shows 0 for W4U over a whole run. That would be a measured licence, not a contract one, and it is not assumed here.

**The counter that proves the rule before any store** (level `loads`, DESIGN).
- The pass runs with `storing = 0`. For every partly changed dword of a private candidate it loads the title's dword and counts **would-blend**: the title's other bytes are not the twin's (the test at store.rs:331; the result word `BLENDED`, store.rs:143). That is a CPU store into the dword's other bytes between the take and the landing, the one event a whole-dword store would overwrite.
- A second word counts **raced whole**: a wholly changed dword whose title value is not the twin's.
- Both are summed on the CPU from the candidates' mirror, split by writer class (W4A / W4U / NARROW / UNKNOWN) and by memory class.
- **Lag.** At `loads` the CPU still lands, and a later flight's pass can run before the relay has landed the flight before it. Title memory is then older than the twin with no title store at all. The plan sets a "lag" bit on a candidate whose block has an unlanded earlier landing; its dwords are counted as "not judged" and left out of the bar.
- **Cross-check.** The CPU landing's own blend count (`census::landed`, C/census.rs:650) covers the longer window from the take to the CPU landing, so it is an upper bound. A card count above it is a bug and stops the run.
- **The pass bar**, over one run of opening scene, a drive and a scene change, at least 180 s:

| Number | Bar | If it fails |
|---|---|---|
| partly changed dwords on W4A blocks, share of all partly changed dwords of the allocation | at least 90 % (MINE2 V1's bar) | below 50 %: the rule gains little; keep today's copy and judge W4U's way 1 |
| would-blend on W4A | **0**, over at least 10^9 judged dwords | no `store` run. The title stores bytes beside the card's during flights; that goes to the user with the addresses |
| raced whole on W4A | 0 | the same |
| would-blend on NARROW | under 0.1 dwords a frame (R3's G5), for information: such blocks are never stored | none |
| not judged | under 20 % of partly changed dwords | the bar is not met; lengthen the run or fix the lag |
| card count against the CPU's upper bound | card at or below CPU | bug: stop |

## 5. The CPU side

**The title.** Its reads and writes of a leased block need nothing: the memory is its own, at its own address, with its own protection.
- KIT V5: a title thread is owed only the work whose completion we have signalled. Bytes of a flight still running may be old on the console too.
- MEASURED (CARD rows 2 and 5): card stores are read by the CPU with 0 wrong dwords over the whole heap, and 2.7 billion CPU stores beside the pass's whole-dword stores had 0 undone.

**While a store is in flight**, any CPU reader can see some dwords of that flight stored and others not. That is the console's state before the fence. The table says why no reader of ours acts on it.

| Reader or writer of ours | Site (S/victory-gpu/src/) | What it does on a CARD block | What it sees mid-flight |
|---|---|---|---|
| refresh: `update_free`, `copy_stale`, `take_now`, `take_landed_in`, `copy_now`, `resend_ahead` (R3-2 W2) | shadow.rs:6389, 6481, 6647, 6557, 6722, 5780 | runs are cut by the copy's card-block bitmap first; card-block parts are not taken; their written pages go on the pull list | nothing: it does not read the block |
| merge under writes (W1) | shadow.rs:5881, 6110 | no read and no write of the CPU side; the page is listed for the pull | nothing |
| the pull snapshot (R3-1a) | new, at the take (host.rs:8780) | copies whole listed pages from title memory | possibly a half-stored flight. Harmless: a dword stored by a pass newer than F is skipped by its plan number, and a dword stored by a pass up to F equals the twin |
| compare for the title-wrote test (R1) | shadow.rs:5609, 5633 | never reads the CPU side; answers Unknown, counted | nothing |
| placed copy into the CPU side (W3) | shadow.rs:6830 | returns before the write; the bytes are the plan's forced runs | nothing |
| the relay's landing (W4, W5) and `card_merge` (W6) | shadow.rs:7276, 7128, 7066 | never called for a leased piece; debug assert and the counter "CPU writes into card blocks" | nothing |
| lazy landing (W7) | shadow.rs:7344; lazy.rs:104-109 | lazy copies are `XMemAllocDefault` blocks only (S/victory-gpu/src/lazy.rs:260). The exclusion at lazy.rs:109 gets the new switch (PRIV refute P2-6) | none |
| runs into `dirty` (W8) | shadow.rs:1042 (`card_dirty`), 6797 | cut by the bitmap as it stood before this take's flips | nothing |
| diagnostics (R2-R5) | shadow.rs:6430, 1103, 6855, 7048 | skip card blocks; `store` does not start while the upload check is on | nothing |
| our guards and the fault handler | watch.rs (guards arm views only) | never arm watched private memory (MEASURED, PRIV refute "tried and failed" 3) | none |
| the reader probe | S/victory-gpu/src/probe.rs | makes title pages inaccessible, which an open part refuses with error 87. It refuses to start at `loads` and `store` | none |
| other copies and textures over the same bytes | through the journal (`watch::writes`, watch.rs:1472) | our stores are declared at consumption (section 3 step 4), so they refresh after the fence, as after a CPU landing today | old bytes until the fence, as today |
| our own CPU writes into title memory: bottom-of-pipe values, texture write-back, DirectStorage | host.rs (the relay's late writes), texback.rs | CPU stores into the title's pages: the write watch names them and the pull takes them like a title write. GUESS for texture write-back into a leased block: not traced. W3 counts "our CPU writes into candidate blocks by kind"; any kind above 0 keeps that block out until it is traced | n/a |
| kernel copies on the title's behalf (file reads into the allocation) | the kernel | the same physical page, so coherent (MEASURED, CARD row 4: no split). Tracking is as today | n/a |

**What "landed" means for the completion signal** (DESIGN).
- KIT (MINE2 V5): no completion signal may be given before the card has finished the flights it covers.
- For a leased piece, landed means our fence for its plan has passed: the store pass is in that plan's lists ahead of the fence, so at the fence title memory holds the stores (MEASURED, CARD row 2, read after the fence).
- MEASURED (code, the `settle` text, S/host.rs:10466-10479): the relay gives bottom-of-pipe values and fence signals only after a flight's landing, in order. That order is kept: the relay still waits for the plan's fence and still lands the plan's other pieces before it signals. A plan whose pieces are all leased has nothing to fetch; it signals at its fence.
- Test (W8b, WARP): `the_title_reads_the_stores_once_the_fence_is_told`: a thread waits for the signal and reads title memory with no relay landing in between.

## 6. Write tracking

- MEASURED (CARD row 3): card stores are never named by the write watch; CPU stores are named exactly, with parts open.
- **What must still be asked:** title CPU writes into leased blocks. The pull depends on them: a page the title wrote must be listed before the next take. So the watch over the allocation stays, and nothing about a leased block makes an asking unnecessary. THEIRS' plan to skip askings of card-owned blocks (lxcky77, WORKBOARD 01:48) would lose title writes here.
- **What need not be asked for:** nothing is dropped. What goes away is the reason many pages are named: today our own CPU landing stores 15.1 MB a frame into this allocation, and those stores are named like any other (GUESS from MEASURED parts: 21 MB named a frame over slot 1, 15.1 MB put there by our landing; THEIRS: "our own landings dirty about 857 blocks a frame").
- **Does the 3.4 ms shrink?** Partly (GUESS).
  - The walk does not: 526 askings and 1,871 MB a frame stay, at about 0.47 µs a MB idle (CARD row 3).
  - The per-named-page part does: each written page costs about 1.0-1.2 µs to reset with busy cores (CARD), and the refresh that re-reads those pages follows it. If most of the 21 MB is our own landing, named pages fall toward a third.
  - {NAMED_SPLIT} = pages named over the allocation a frame, by "our landing wrote it this frame" against the rest; W3 prints it, and the `store` run's frame line shows the askings' ms over the allocation before and after.
  - The walk itself is the quiet-chunks idea (census wave 2). It is separate work and is not claimed here.
- **One-time cost:** each open names its part once (section 2).
- KIT: the kit's write tracking is the title's own API, and this title imports none of it (MINE2 section 0), so nothing here is title-visible.

## 7. Backing-changing calls

**What can arrive** (MEASURED, MINE2 section 0, a string scan; a real import-table parse still has to confirm it): the exe has `VirtualAlloc`, `VirtualFree`, `VirtualQueryEx` and the `XMem` calls. It has no `VirtualProtect`, no lock, offer, discard or reclaim call, and no `VirtualAlloc2`.

**What needs a close** (MEASURED, CARD row 4): only tightening a protection (read-only, no-access, guard), decommit and release are refused with error 87 while a part covers the page. All three are taken once the part is closed.

| Call | Site | Rule (DESIGN) |
|---|---|---|
| the title's `VirtualFree` (release, decommit; also release that keeps a placeholder, PRIV refute "missed site 1") | `title_virtual_free`, S/xmem.rs:2575. The pre-hook goes at the top, before the placeholder test at 2578 | close first |
| `XMemVirtualAlloc` with a base inside the allocation | S/xmem.rs:133-139, before `VirtualAlloc2` at 193. The protection is compared after `HOST_PROTECTION` strips the console bits (xmem.rs:101, 153) | a host protection that differs from read-write: close first. Commit over committed pages with the same protection: pass (CARD: taken, harmless) |
| the title's own `VirtualAlloc` (bound to the host directly today) | a new override, by the census's wrapper mechanism (`census::import`, C/census.rs:1212; bound at C/victory-hle/src/host.rs:86-93), live at `loads` and `store` | commit with another protection: close first. `MEM_RESET`: pass and count (CARD: taken; a later reset-undo would fail the title with 170, and this exe cannot reach it by name) |
| `VirtualProtect` and the `Ex` forms | the same wrappers, for the DLLs; the exe has no import | a change of GPU or cache bits only: pass (CARD: taken). A tightening: close first |
| any free that reaches the layer another way | `inplace::title_memory_freeing` (S/inplace.rs:183), which every free notice already passes through | backstop: closes too, and counts "a free reached the layer with parts open", which must stay 0 |

**The close** (DESIGN, the PRIV refute's P0-1 rule, with no time-out). It runs on the calling thread, with no lock of ours held, before the call reaches Windows.
1. Mark the allocation BARRED for the run: no new record names its slots and no block of it flips.
2. Make its slots' generations even (`Slots::release`, slots.rs:508): passes already queued store nothing into it, counted as stale.
3. Wait, **without bound**, for the fence of every plan that may have recorded those slots (`Slots::reclaim`, slots.rs:516). A heap cannot be released under queued work. After 2 s an ERROR line is written every 2 s, and the wait goes on.
4. For decommit and protect: hand the allocation's card blocks back in the settle form (twin to CPU side, R3-3), on our copy queue, and wait for that fence. For a release: forget the blocks.
5. Retire the buffers and heaps (CARD: a close takes under 1 ms), then forward the call.
- **A free must never fail** (KIT V9: the console has no such state for this memory). So the call is forwarded only with every overlapping part closed. If Windows still answers 87, the layer closes every part of the allocation and tries again, up to 8 times with 1 ms between, then returns the title its answer and writes an ERROR. The counter "error 87 returned to the title" must stay 0; its baseline with the switch off is printed at `count`.
- MEASURED (census): the title made no such call into the allocation in 183 s, so the bar is expected to cost nothing. The wait is the one place a title thread can stall. GUESS (PRIV refute): a queue standing at a memory-value wait that the stalled thread would satisfy never ends. It cannot be excluded by design; the ERROR line makes it visible.

## 8. Stop rules, fallbacks, and the first runs

Each rule has its log line. All lines begin `inplace_private`.

| # | Trigger | What the layer does | Line |
|---|---|---|---|
| S1 | switch on under Wine, or the card lacks the binding tier | level acts as `0` | `off: wine` / `off: binding tier` |
| S2 | start-up probe fails (open, bind, store, read back) | level acts as `count` | `probe failed at <step>: counting only` |
| S3 | a part's open or its read check fails | that part stays closed; a second failure bars the allocation | `part N of #a: open refused <code>` / `check failed` |
| S4 | the memory floor refuses an open | the part's pieces land by copy; retry after 10 s | `part N of #a: not opened, <MB> free` |
| S5 | a backing-changing title call | close, bar for the run (section 7) | `title call <kind> into #a +<offset>: barred, N parts closed, waited <ms>` |
| S6 | pass on the card above 1.0 ms a frame for 5 s | warning; above 1.5 ms the level drops to `loads` after a settle (R3-9's 7f numbers) | `pass <ms>: over budget` / `dropped to loads` |
| S7 | a worse writer on a leased block | demote and bar the block | frame line: `demoted N` |
| S8 | an out-of-scope piece touches a leased block | residual return, bar the block; in a judging run the first one is a STOP-RUN (R3-6) | frame line: `residual returns N` |
| S9 | an open stalls the submitting thread by more than 5 ms | no further opens outside loading screens | `part N: open stalled prep <ms>` |
| S10 | "CPU writes into card blocks", "stale stores", "error 87 returned", "a free reached the layer with parts open", or the card's would-blend above the CPU's bound: any above 0 | ERROR line; in a game run STOP-RUN | frame line fields, and one ERROR each |
| S11 | at `store`: would-blend or raced whole on a leased block | impossible to see without a load, so every 64th leased candidate is recorded with the load on (`storing = 1`, counting kept). Any hit: ERROR, STOP-RUN | frame line: `sampled blend N` |

**Order of the first game runs.** Each rides a batch, on the current baseline, after a grep of WORKBOARD for the same config (check judged history).
1. **`count`** (eye-free; W3's exe; 256 lists, `UNIFIED_BACK=0`, as the census run): opening scene, a drive, a scene change. The answer lines come once a second from about 60 s into the world: candidates and bytes put by writer class ({W4A_SHARE}, {W4U_SHARE}), parts that hold them, {RESIDENT}, {NAMED_SPLIT}, pull pages a frame ({PULL_PAGES}), twins' MB, our own CPU writes into candidate blocks. Stop when the shares hold for 30 s in each of the three places. Go on only if W4A covers at least half of the allocation's put bytes.
2. **`loads`** (eye-free for the counters, with a glance at the picture, since parts are open and hooks are live): the same route, at least 180 s. Answers: section 4's bar, each open's ms and tax, the pass's ms with stores off, title calls that barred (expected 0), error 87 (0). Stop when 10^9 judged dwords are reached and the route is done.
3. **`store` on a picture scene** (visible, the user judges; only after an independent refute of the built code and a passing `loads` run): the opening scene, then the shop front. Stop at once on any S10 or S11 line, or a wrong picture.
4. **Paired A/B** (`0` against `store`, two launches each, same scene and route): frame time and the copy-back line. Stop as soon as two pairs agree.

**What the first `store` run must show on the frame line:**
- `copying back`: MB and ms a frame fall by the leased share of slot 1. With all of slot 1's 15.1 MB and 11.6 ms leased that is about 25.6 to 10.5 MB and about 25 to 13.4 ms (MEASURED inputs from the census run, whose times include count overhead; GUESS for the sum).
- `private: leased <blocks>, stored <MB> in <dwords> dwords a frame, by copy <MB> (W4U <MB>, narrow <MB>, unknown <MB>, no part <MB>)`: stored plus by-copy equals what `count` put in slot 1.
- `pass <ms>` at or under 1.0; `pull <pages> pages, deferred 0, given up 0`.
- `sampled blend 0, stale 0, CPU writes into card blocks 0, demoted <n>, residual returns 0`.
- `parts <n> of 20 open, <MB> locked; calls that barred 0; error 87 returned 0; check failures 0`.
- The askings' ms and named MB over the allocation, beside their `count` values.

## 9. The stage list

One commit each. Base: W0's branch. Cargo only under the build lock, each stage with its own test filter only. "Line" is what the stage adds to the log.

| Stage | Model | Files | What it adds | Tests | Line that shows it |
|---|---|---|---|---|---|
| **W0** integration | Sonnet | none new | branch `max/zerocopy-private-wire` from `max/zerocopy-census` 46232823d, with the four store commits (8f4457b52, 99072ee92, 1ada52952, 4d6f7d2d8) and the two private test commits (eda8b7e31, e06b6e31a) picked on top. No new code; conflicts are expected in `host/inplace_land.rs` | the existing filters of lease, slots, store and census, unchanged | none (levels 0 and count as before) |
| **W1** switch and registry | Sonnet | perf.rs (the launch variable beside `INPLACE_LAND`, S/perf.rs:985-993, registered at 1838); new `host/inplace_land/own.rs`; watch.rs:2236, 6270 (feed); lazy.rs:109 and probe.rs (exclusions) | `VICTORY_INPLACE_PRIVATE` with its four levels; the registry (serial, class, state); the scope predicate of section 1 | registry unit tests: reuse of an address gets a new serial; the class table, uncached never; a piece over two allocations is out; at `0` the feed is not called | at launch: `level=count; #1 0x948a00000 1277 MiB wc: in scope, 20 parts` |
| **W2** writer class | Opus | pipeline.rs:247, 670-690; draw.rs:277, 2359-2365, 2613, 6099; host.rs:3373, 8175-8196, 12790-12804; memory.rs:788; host/place.rs:447; host/card_steps.rs:1755 | the narrowest store unit per program and view, carried on each declared write (section 4's table) | a table test of every store opcode name against its class; undecodable code is UNKNOWN; a format store takes the view's element size; a declared write keeps its class through `declared_writes` | count line: `declared: W4A <MB> W4U <MB> narrow <MB> unknown <MB> a frame` |
| **W3** count | Opus | host/inplace_land.rs:883-910 (`ensure_twin`), 1586-1622 (scope), 1967 (the line); own.rs | private candidates in the count pass; the sticky class per block; the counters of run 1 | rig tests with a private `Title` (P/ `mix.rs`): a candidate is recognised, the class filter holds, a block's class only gets worse; WARP: the card's changed-dword counts equal the CPU cross-check on a private piece | `count: cands <n>, put <MB> by class ..., parts needed <n>, resident <%>, named ours/title <pages>, pull <pages>` |
| **W4** hooks | Opus | victory-hle: modules/xmem.rs:133-139, 2575-2578, the export list at 2597; host.rs and lib.rs (the wrappers' binding, as C/ does it); victory-gpu: own.rs, inplace.rs:183 | the pre-hook, the call table of section 7, the bar. No part exists yet, so it bars and counts only | a unit test per call kind (tighten, same protection, GPU bits only, commit over committed, reset, decommit, release, release keeping a placeholder); the baseline counter with the switch off | `title call <kind> into #1: barred, 0 parts closed`; frame line `calls that barred 0, error 87 returned 0` |
| **W5** parts | Opus | new `host/inplace_land/own_parts.rs`; slots.rs:56-63, 232-238 (`Key::Private`, `Map::private`); own.rs | the worker thread, lazy opens at one a second, the memory floor, the read check, the close of section 7 steps 2-5, the start-up probe. Level `loads` | card tests (ignored, built on P/ `private.rs`): writer threads store through an open, and every stored page is in the named set afterwards; after a close `VirtualFree` succeeds; unit: `Map::private` targets and a piece cut at a part's end | `part 7 of #1 opened in 4.1 ms, tax 2.3 ms 11 MiB, 3 of 20 open, 192 MiB locked` |
| **W6** loads-only pass | Opus | store.rs:326-336 (the whole bit, raced whole), 777 (`put_parts`); host.rs:9155 (record); own.rs (sums, lag bit) | the store pass recorded for private candidates with stores off; would-blend and raced whole by writer class and memory class; the cross-check against the CPU's count | WARP: a title byte stored between the take and the landing into a partly changed dword is counted once; title memory is byte-identical to a run without the pass; a lagging block is "not judged"; card: the race test of CARD 5.1 with stores off stores nothing | `loads: partly changed <n> (W4A <%>), would blend W4A 0 W4U 0 narrow <x>, raced whole 0, not judged <%>, pass <ms>` |
| **W7a** CPU-side gates | Opus | shadow.rs: the rows of section 5 (5609-5633, 5780, 5881, 6110, 6389-6748, 6797, 6830, 1042, 1103, 6430, 6855, 7048) | the card-block bitmap per copy and every gate of R3-2. No block flips in a game yet; at `loads` each gate counts what it would have cut | the canary test of R3-2 over every row; `no_cpu_path_reads_or_writes_the_cpu_side_of_a_card_block` | `gates: would cut refresh <n> merge <n> dirty <n> a frame` |
| **W7b** pull | Opus | new `host/inplace_land/pull.rs`; host.rs:8763-8784 (snapshot at the take), the sync list's prelude; store.rs (the `gen` pool as the pull's input) | the pull list, the snapshot, the F ring and the pull pass (R3-1a) | R3-1e tests 1-5 on a private `Title`; the model test 6 | `pull: would list <pages> a frame` at `loads`; `pull <pages>, deferred 0` at `store` |
| **W8a** settle and hand-back | Opus | lease wiring in own.rs; host.rs:9329 (`card_done`), the settle beside host.rs:10480 | tickets, the settle-form hand-back for bar, demotion and exit, the undo of a dropped ticket | R3-3's tests that do not need the natural hand-back; `a_bar_hands_every_card_block_back_before_the_call_goes_on`; `a_dropped_ticket_undoes_its_flips` | `settles: bar 0 demoted 0 exit 0, hand-back <ms>` |
| **W8b** `store` | Opus | host.rs:8780 (flips), 9155 (stores on), 9543-9606 and 9754-9763 (the relay skips leased pieces); own.rs (journal declare, the sampled load, the frame line) | level `store`: section 3's four steps and the stop rules S6-S11 | WARP: `the_title_reads_the_stores_once_the_fence_is_told`; `a_leased_piece_is_never_fetched`; `another_copy_over_the_same_bytes_refreshes_after_the_fence`; card: CARD 5.1's race with whole stores of partly changed dwords and no CPU byte writers gives 0 missing | the frame line of section 8 |

After W8b: an independent refute of the built code (Fable), then run 3.

## 10. What is not covered, and what would extend this

- **The 10.8 MB a frame in section pages shown at three or more title addresses** (MEASURED, census). Not touched. What would extend this design: the same lease and store, keyed by section page, plus an answer to the alias question REVISION 4 left open: whether all shader writers and all CPU-reachable addresses of a page can be handled as one (MINE2 V6 and V7, census wave 2's lines). The pieces that carry over unchanged are the writer class, the whole-dword rule, the would-blend counter and the pull. The pieces that come back are the ones section 3 dropped: unmap hooks, "gone" words and the page map.
- **Uploads** (title to card, 49.1 MB and 9.6 ms a frame of refresh). Not touched; the pull here covers only pages of leased blocks. lxcky77 works on the upload half (WORKBOARD 01:16); nothing of it is duplicated. An extension would read the opened parts on the card in place of the CPU snapshot, which needs the guard or stall that their race result asks for.
- **The other private allocations** (the coherent heaps, 1,162 + 194 MB): the same wiring with a class row of their own, after a count shows bytes there.
- **Blocks with narrow or unknown writers, and W4U.** They stay on today's copy. Byte-exact narrow stores are a card question (MINE2 2b item 5), not designed here.
- **The write watch's walk** (1,871 MB a frame): the quiet-chunks work.
- **Wine / Proton:** off.

## 11. Statements I could not verify

1. That the D3D device does not exist when the title makes this allocation. I did not trace the boot order; the lazy open does not depend on it.
2. That `landed_beside`'s stamping can serve the store's own pages as it is (section 3 step 4). I read its signature only.
3. That the refresh after an open copies and sends every named page of every copy over the part, and does not compare first. The {OPEN_TAX} bound assumes the worse case.
4. Which of our own CPU writers (texture write-back, bottom-of-pipe values, DirectStorage) land in slot 1. W3 counts them.
5. That every shader store to a computed address is declared through the memory windows (memory.rs:786-789). I read that site, not every path of the translator's `memory` call.
6. That a release or a decommit never reaches Windows without passing `title_virtual_free` or `title_memory_freeing`. The `XMemFree` paths were not walked.
7. How many of the 20 parts hold card-written pieces, how much of the allocation is resident, and how many distinct blocks would be leased. All are W3's numbers.
8. The W4A share. Nothing measured says how the 15.1 MB split by writer class; if most of it comes through raw computed-address stores, it is W4U and the first stages reach little.
9. That the census's time split (11.6 ms for slot 1) carries over to a build without the count's overhead.
10. Line numbers are S/ at 4d6f7d2d8 and C/ at 46232823d. W0's branch will move them.
11. The kit facts are MINE2's, re-opened by its judge. I re-opened one page myself: the raw-address store intrinsics, for the byte offset and the missing alignment rule.

---

## REFUTE (independent)

Read only (2026-12-01). No code edit, no cargo, no game, no git change, no post. Nothing above this heading was changed. Sources: the code graph first where it held the symbol, then the worktrees `W\build-zerocopy-store` at 4d6f7d2d8 (S/ as above, plus S-HLE/ = `crates\victory-hle\src\modules\`) and `W\build-zerocopy-census` (C/); the kit (GDKX 10.0.26100.9661) through its graph, pages named, in my own words. Labels as in the header.

### Verdict: BUILD WITH CHANGES

- **W0-W3 (count only) may start now**, with the additions to W1-W3 below. Nothing there stores into title memory.
- **W4-W8b must not start** until the design text answers P0-1, P0-2 and P0-3 and the P1 items, and until run 1 (`count`) shows W4A at 50 % or more of slot 1's put bytes. As written, the `store` level has three paths that leave wrong bytes in title memory or in our other copies of it. Two are certain whenever they trigger; none of the three is caught by a counter the design specifies.
- The rule itself (whole-dword stores only in blocks where every writer is W4A, no 2d merge) survives. I tried to break it on contract grounds and could not (see "tried and failed"). What fails is the bookkeeping around it, the close path and the gate that is meant to prove it.

### P0 (must change before W4)

**P0-1. The stores are never declared to the journal, so our other copies and textures over leased bytes go stale for good.**
- DESIGN (§3 step 4, §5 last rows): the stored ranges are declared at consumption with `watch::wrote` (S/victory-gpu/src/watch.rs:1314).
- MEASURED (code): `wrote` returns at once unless a submission's single asking stands (`if !j.kept || len == 0 { return; }`, watch.rs:1317; `kept` is set at 1144 and cleared by `ask_once_end`, 1301-1305). It exists for the title's buffer copies done at submission. `card_done` runs on the relay thread (S/host.rs:9885), outside any asking, so the call notes nothing.
- MEASURED (CARD row 3): card stores are never named by the write watch. Today slot 1 is landed by direct CPU writes at the title's address (no side view for private memory, S/victory-gpu/src/land.rs:736-759), and the write watch names those pages. That is how every other copy, PC-memory copies, read-only card copies and host textures over the same bytes learn of them today. The design removes the naming and puts nothing in its place.
- Also: `landed_beside` (watch.rs:3386-3437) does not "stamp the writer's pages as taken" (§3 step 4). It notes the pages as written, numbered after the bytes are in, so that copies take them again, and it tells placed textures (`descriptor::host::remapped`). That is the mechanism the stores need, for everyone. The writer holder's own pull then finds snapshot = twin and does nothing.
- Timeline. Flight n stores new values, W4A, into block X of slot 1. The title waits for n's fence (the signal comes after `card_done`, host.rs:9874-9907) and submits m. m samples X through a host texture, or reads it through a second buffer copy Y that only reads it (not a holder, R4: holders are the copies declared as writers). Y's refresh asks the journal: nothing written since Y's last take. So Y's card side still has the bytes from before n. m's shaders read stale data, and anything m writes from it is stored into title memory as W4A results. On the console, m reads n's values. Nothing counts it: "CPU writes into card blocks" counts only `land_card`, and the sampled load compares title memory with the twin, not with other copies.
- THEIRS (MrDenn, WORKBOARD 01:30): ranges left on the card that the title never touched still broke shadows. Our own readers do read GPU-written title memory, so this path is likely to trigger, not rare.
- Also the window. MEASURED (code comment, host.rs:5339-5350): between the relay taking flights out of the line and the rebuild, a refresh planned under writers stays correct only through `title_wrote_in`, which reads the journal and the bytes. For card blocks, R3-2 R1 makes that test answer Unknown. `copy_back_done` lets the flight's ranges go (host.rs:9863-9867) before `card_done` (9885). A declaration made in `card_done` comes after the ranges are released, even once it notes something.
- Change: note every stored range with a `landed_beside`-style numbered note (pages and spans, `remapped` included), after the plan's fence and before `copy_back_done` lets the flight's ranges go. That is where today's landing notes are made, not in `card_done`. Test (W8b, WARP): `a_reader_copy_over_a_leased_block_reads_the_stores_in_the_next_submission`, and the same for a host texture over the block. With `watch::wrote` called from `card_done`, both tests fail.

**P0-2. The close path drops the queued stores of every part, by design, and nothing lands them afterwards.**
- DESIGN (§7 step 2): on any backing-changing call, make all the allocation's slots stale; "passes already queued store nothing into it". Then wait for the fences, hand the blocks back (twin → CPU side), close the parts and forward the call.
- MEASURED (code): a stale slot stores nothing, and the close leaves the twin as it was for that candidate (S/victory-gpu/src/host/inplace_land/store.rs:447-452, 462, 474). The relay skips leased pieces by key (§3 step 3), so the CPU never fetches them. The hand-back copies that old twin into the CPU side. GUESS (from the compare's text, host.rs:3876-3878: "each flight's compare flags exactly what changed since the compare before it"): the next compare does not flag the piece again. So no path lands the bytes.
- MEASURED (code): the plan also conflicts with the slot table. A slot is pinned while a card block lies in its part, and `release` of a pinned slot is refused (slots.rs:31-33, 507-512). Only `section_gone` forces it. So step 2 either fails as written, or a builder forces it and the loss above follows.
- Timeline. The title decommits 64 KiB at +900 MiB of slot 1. KIT (xmemvirtualalloc remarks, as MINE2 V9 reads it): a decommit is legal, and the kit's own heap asserts that it succeeds. At that moment plans n to n+80 are in the air with leased pieces at +100 MiB. The hook releases all 20 slots, so those passes store nothing at +100 MiB. The title waits for n+80's fence and reads +100 MiB: it gets the old bytes. On the console the bytes are new. The "stale stores" counter reports it (S10), so this is not silent, but the data is lost on every bar that meets plans in the air.
- Change: never release a slot of a live allocation early. The order is:
  1. Bar: no new flip and no new record.
  2. Wait without bound until every plan that recorded the slots is consumed. Being fenced is not enough: the hand-back needs `card_until` consumed, lease.rs:421-428.
  3. Hand back in the settle form.
  4. Release the slots, now unpinned, and reclaim them.
  5. Close the parts and forward the call.

  The queued stores then land before the call goes on. That is right for the range not being freed, and for the freed range it is what a title that waited would see. Test (W8a): `a_decommit_elsewhere_keeps_every_queued_store`.

**P0-3. The `loads` gate cannot judge the blocks that matter, and the `store` level leases blocks that were never judged.**
- DESIGN (§4): a candidate whose block has an unlanded earlier landing is "not judged". The bar allows up to 20 % not judged over all partly changed dwords of the allocation, and leasing at `store` depends only on the class (§3 step 1).
- MEASURED (census, WORKBOARD 01:12): slot 1 is landed 450 pieces a frame at 256 lists. MEASURED (code): at `loads` nothing flips, so a block declared by consecutive flights always has the previous flight in the air when the next one is recorded. The relay lands each flight only after its fence (host.rs:3748-3779).
- INFERENCE: every block written every frame (the 15.1 MB) is "not judged" in every flight. Then either:
  - (a) the share is above 20 %, the bar fails, and the design has no way to fix the lag ("lengthen the run" does not help); or
  - (b) the hot blocks are under 20 % of the dwords, the bar passes with them never judged, and `store` leases them because their class is W4A.
- Timeline for (b). Block Y holds per-instance records. Compute program K writes them every frame with dword stores (W4A). The title's CPU patches a flag byte in the same dwords without waiting for K's flight. The title's own discipline makes that safe on the console because the patch lands before K's store in practice. At `loads`, Y is lagged in every plan: 0 judged, would-blend 0. At `store`, Y flips. Every flight now stores K's dwords at the plan's end, so the flag byte written during the flight is lost with a window of the whole flight instead of K's few microseconds on the console. KIT ([kit-ref:2ab7229e], cached garlic rules 1-4): the one-writer and whole-line rule is stated for cached garlic only. The write-combined row carries none, so the console neither forbids nor promises this. The bar exists to show that the title does not do it, and the lag rule hides exactly the blocks where it would. Would the counter have shown it: **no**. The sampled load (S11) sees 1 candidate in 64 per event.
- Change:
  - (1) Judge per block. At `store`, a block flips only if it was judged in at least N flights with would-blend and raced-whole 0 at `loads`, keyed by (allocation offset, block), the same across runs while the allocation is the same.
  - (2) Give hot blocks a lag-free sample at `loads`: settle once a second before one plan, so that plan's candidates are judged. At 180 s that gives about 180 judged flights per hot block. Print the cost of that settle.
  - (3) Print "not judged" per block, not as a global share. A block with 0 judged flights is never leased.

### P1

**P1-4. The lazy open races the bar, and the design lets error 87 reach the title.**
- DESIGN (§2): the worker opens a part with `place_part` (3-18 ms idle, MEASURED; GUESS: much longer when its pages are paged out) and then binds it under the parts mutex. §7: the hook bars, closes the parts and forwards the call. If Windows still answers 87, it retries 8 times and "returns the title its answer".
- Timeline. The worker has checked that #1 is not barred and is inside `OpenExistingHeapFromAddress1` for part 7. Meanwhile a title thread calls `VirtualFree(base, 0, MEM_RELEASE)`. The hook bars #1, closes parts 0-6 (part 7 is not in the table yet), and forwards the call.
  - If the open locked the pages first, Windows answers 87. The retries close only the parts in the table, so after 8 ms the title gets FALSE with error 87.
  - If the release went first and the title's next `XMemVirtualAlloc` received the same range, the open succeeds over the new allocation. GUESS: `VirtualAlloc2` with address requirements usually returns the lowest fit, which would be that range. The part is then bound under the old serial. No record names it (#1 is barred), but it keeps the new allocation's pages locked, so a later free or decommit of the new allocation fails with 87, and its hook has no part of its own to close.
- Change:
  - The worker sets an "opening" mark for (serial, part) under the bar lock before it opens. It binds only if, under that lock after the open, the serial is still live and not barred; otherwise it closes the heap itself.
  - The hook, once it has set the bar under that lock, waits for any opening in progress before it closes parts.
  - 87 goes back to the title only when our table proves that no open part of ours overlaps the range (the title's own bad argument). Otherwise the hook keeps closing and waiting, with the ERROR line every 2 s, as the fence wait does.
  - Test (W5, no card, a fake opener that takes 20 ms): a free during an open is never forwarded with a part over its range, and no part is bound to a barred serial.

**P1-5. The backstop does not exist, and two free paths miss the hook.**
- MEASURED (code):
  - `inplace::title_memory_freeing` is called only from `title_memory_changed` (S/victory-gpu/src/watch.rs:6490-6500), which runs for mapping changes. `title_memory_freed` (watch.rs:6270-6345) never reaches it.
  - It also returns at once unless `VICTORY_INPLACE` windows exist (S/victory-gpu/src/inplace.rs:183-189). Its own comment says it waits for the runtime to take the call over (inplace.rs:82-86).
  - `title_virtual_free` tells the GPU side nothing when a placeholder is kept (S-HLE/xmem.rs:2578).
  - `XMemFreeDefault` calls the host's `VirtualFree` directly (S-HLE/xmem.rs:605, 614), past `title_virtual_free`.
- §7's last row and §11 item 6 therefore rest on nothing.
- Change:
  - The hook goes in `title_virtual_free` above 2578 (as §7 says), and also in front of every direct host free in xmem.
  - The scope rule names `XMemAllocDefault` blocks as out of scope explicitly. Today they are out only because their class is unknown (xmem.rs:539-541).
  - A unit test per entry point. Drop the backstop claim, or build a real one: a check, at each forwarded call, that our open-part table holds nothing over the range.

**P1-6. If the twin's follow list fails, that plan stores against a stale twin.**
- MEASURED (code):
  - `land_prelude` can be `None` (S/host.rs:8988).
  - `send_follow` then, or on a recording error, only sets `twin.whole` for a later plan (S/victory-gpu/src/host/inplace_land.rs:1100-1110, 1752-1767).
  - This plan's count, and at `store` its store pass, still run against a twin that missed the flip-take's sends and the stale-piece refills.
- Timeline. On a flip take, block X's dirty runs go up in the sends, and the follow (card → twin) fails because `make_prelude` cannot allocate. This PC runs with 0.5-2 GB free (WORKBOARD 02:15). The pass now sees "changed" dwords that only the sends changed. It stores them whole, with the bytes of the last refresh, over a title write made during the flight. No GPU writer touched those dwords, so the console keeps the title's byte. Nothing counts it.
- Change: at `store`, a failed follow means the plan stores nothing for the copies whose follow failed. Leased blocks of those copies take the residual-return path (wait, settle, bar), and a frame-line count goes up. Simpler: `fail()` the run at `store`. Test (W8b): `a_failed_follow_stores_nothing_in_leased_blocks`.

**P1-7. The flip rule leaves out `cpu_until <= consumed` and the entry settle.**
- MEASURED (code): the lease flips a block only if no CPU landing of it is still to come (lease.rs:454). Otherwise it lands on the CPU again and moves `cpu_until` forward (466-475).
- DESIGN (§3 step 1) lists other conditions and never names this one. R3's entry settle (Z1-STORES §0 item 6, 1d) does not appear at all.
- With lazy part opens, every hot block of slot 1 is CPU-pending when its part opens, and with 100+ lists in the air it stays pending. The first `store` run would flip almost nothing.
- If a builder "fixes" that by flipping anyway, flight n's CPU landing (relay, after n's fence) lands after flight n+1's GPU store into the same block. The older bytes then win in title memory, and the next pull copies them into the card side and the twin.
- Change: keep lease.rs:454 as it is. Add one entry settle after each part opens (at most 20 a run, at most 1 a second), counted and timed on its own line.

**P1-8. Our relay-ordered CPU writes can land after a later plan's GPU store.**
- MEASURED (code): read-backs (`read_backs_flight`, host.rs:9883), bottom-of-pipe values (`Late::Write`, 9899-9901), and texture write-back (§5 row "our own CPU writes", GUESS: not traced) are CPU writes into title memory by the relay, after their flight's fence.
- The GPU runs ahead of the relay, so plan n+1's store into the same block can come first. The order is then inverted: n's bytes over n+1's. The console cannot produce that, and today both writes are relay-ordered, so it cannot happen today either.
- §5 says the pull takes such writes like title writes. That covers the card side, not the order. "CPU writes into card blocks" does not count them; it counts `land_card` only.
- GUESS on frequency: rare in slot 1 (labels usually sit in the uncached class, which stays out).
- Change: a plan with a read-back, late write or texture write-back into a block declares `Want::Cpu` for that block. These are known at submit time. The block then cannot flip, or waits (lease.rs:423-428), until that CPU write is consumed. Count them by kind per frame (W3).

**P1-9. The writer-width classification has three holes.**
- (a) KIT ([kit-ref:adc5a007], "[REDACTED: kit quote]"): a typed store on a byte-address view takes a byte offset and a data format from an immediate in the instruction (8, 16, 8_8 and so on), overriding the descriptor. So the width of a format store can come from the instruction, not from "the bound view's element size" (§4 table).
  - MEASURED (code): our translator refuses every MTBUF store and every typed store of fewer than four channels or at an offset (S/victory-shader/src/emit/lower.rs:12716-12717, 13062-13064). Such programs do not translate, so the case is latent.
  - The rule must still read: width = channels written × channel size of the format that applies (the instruction's format for tbuffer, the descriptor's otherwise). For TypedStore the alignment of the offset is unknown (W4U).
- (b) MEASURED (code comment, S/victory-gpu/src/memory.rs:57-60): stores by raw address reach title buffers that the same dispatch was given as UAVs.
  - The class of a UAV range must therefore include every by-address store of that dispatch, not only the stores the translator ties to the UAV's descriptor.
  - Otherwise a `global_store_byte` into a W4A-declared buffer leaves a dword changed in one byte. The whole-dword store then reverts the other three bytes, including any the title's CPU wrote during the flight.
  - Would the counter show it: only if it happens on the route and the block is judged (P0-3).
- (c) The card-diff guard (§4, last row) acts after the fact at `store`: the pass has already stored. It also works per block: a block with any declared W4A writer in that flight hides an undeclared narrow change. Keep it as a stop signal, not as a guard: a hit at `store` is an S10 ERROR and STOP-RUN.
- Also (label, not a hole): raw view stores build their offset from VGPR + SGPR + immediate (lower.rs:12775-12786). The alignment the design assumes for them comes from the HLSL rule for byte-address buffers, which is a compiler convention, not a kit statement. Label it GUESS and count dword view stores whose offset is not provably a multiple of 4 (W2 can see the instruction's offset fields).

**P1-10. The registry would give one title block two lease keys.**
- MEASURED (code): `XMemVirtualAlloc` calls `title_memory_allocated` for every successful call that is not a placeholder, commits with a base included (S-HLE/xmem.rs:230-235).
- §1 feeds the registry there, so a commit inside slot 1 would add a second entry with a new serial over the same bytes: two keys `(PRIVATE | serial, offset)` for one block, which breaks "one owner per block".
- Change: entries come only from null-base reservations. A call with a base goes to the hook only. Test (W1): `a_commit_inside_an_allocation_adds_no_entry`.

**P1-11. R3's twin-exactness gate G1 was dropped.**
- R3-5c: G1 requires that the CPU landing finds 0 changed bytes in every piece the count found equal to its twin ({EQ_CPU_CHANGED} = 0). At `store` a change the twin misses is a GPU write that is never stored, and the relay skips the piece.
- Change: put G1, and "GPU/CPU listed mismatch 0", for slot 1 into the `count` and `loads` bars.

### P2

- **S11 sample.** As the shader stands, a partly changed dword with the load on is merged and stored (store.rs:327-331), so the 1-in-64 sample would run the 2d merge the design says is never used. Specify the sample as load and count only, then store c whole.
- **`loads` needs `partial = 1, storing = 0`.** With `partial = 0` the shader drops partly changed dwords before the test (store.rs:288), so BLENDED cannot count and a 0 means nothing. W6's first test catches this; keep it.
- **Level 0.**
  - W2 changes `Step::GpuWrite` and the STORES path on every draw at every level (S/host.rs:3373, draw.rs:2359-2365, 6099).
  - Compute the class only behind one relaxed load of the level. At 0, carry a constant and do no view-format lookup.
  - `stores()` keeps returning the same boolean (pipeline.rs:670-689). Test this, not only that "the feed is not called".
- **Switches.** State what `VICTORY_INPLACE_PRIVATE=count` requires of `VICTORY_INPLACE_LAND`, and that `INPLACE_LAND=count` with `PRIVATE=0` is today's count byte for byte.
- **Open check.** Pick the 64 dwords from pages the last asking did not name. A title writing them gives two mismatches and bars the allocation for nothing.
- **Device removal.** Fail closed, as today (host.rs:10549-10563). Never fall back to a CPU landing of pieces whose store was lost.
- **Wrapper binding.** The census wrappers bind at import resolution (C/victory-hle/src/host.rs:77-103). Check that `GetProcAddress("VirtualAlloc")` goes the same way; the exe has GetProcAddress (MINE2 §0).
- **`MEM_RELEASE` with size 0.** The hook resolves the range from the registry, not from `size`.
- **Growth.** With no natural hand-back, leased blocks (32 KiB of `gen` each) and twins only grow. Give a card-memory floor that stops new flips, counted.
- **W0** resolves the conflicts it expects, and that is code: require the census and count golden lines to be unchanged.
- **W5's card tests are ignored,** so they do not fail its commit. P1-4's test does.
- **Order.** The summary says the runs come after W8b; §8 says run 1 uses W3's exe. Write the gates into §9: W4 only after run 1 (W4A ≥ 50 % of put bytes); W7a only after run 2 passes P0-3's per-block bar.

### The seven questions, answered

| # | Question | Answer |
|---|---|---|
| 1 | Writers the layer does not see or mis-sizes; a lost CPU byte; would the counter show it | Typed and tbuffer formats come from the instruction (KIT; latent today, P1-9a). By-address stores into UAV buffers (P1-9b). Copies classed by their ends are right, since they write every byte between. Our own clears and copies are fine with aligned ends. Unaligned footprint copies must be classed per row. A neighbouring CPU byte in the same dword in the same frame: KIT gives write-combined memory no word or line rule, so not forbidden and not promised; the store makes the loss certain where the console makes it unlikely. Lost-byte timelines: P0-3 (the counter would **not** show it) and P1-9b (only by chance) |
| 2 | Title reads during the flight | A title that waits sees nothing new: stores finish before our fence, and signals come after `card_done` (host.rs:9874-9907). A title that does not wait sees new dwords earlier, torn by runs (different dispatches), not by bytes. KIT V5 allows both. The one state impossible before and on the console: an earlier flight's relay-ordered CPU write over a later flight's store (P1-8) |
| 3 | Our readers and writers during a flight | Holder refreshes are gated (R3-2). The pull snapshot of a half-stored piece is handled by `gen`/F: a dword stored by a pass newer than F is deferred; one stored up to F was in memory before the snapshot. I found no hole there; the host has one queue (host.rs:280), so F is a prefix. Non-holder copies and textures: P0-1. Write-watch resets do not interact with card stores (CARD row 3). Kernel file reads: tracking as today. GUESS: a DMA read is named when its pages are locked, before the data arrives; that gap is the same today |
| 4 | The open | The superset rule holds (CARD row 3; never reset after an open). A title store between the open and the first asking is named. Opening while title threads run: P1-4. The 3-18 ms is idle and single-threaded; keep it off the submitting thread and outside the mutex the take needs. The fallback is today's **count** path (twins and the count pass still run), not level 0. That is fine |
| 5 | Calls and lifetime | P0-2, P1-4, P1-5. Error 87 can reach the title in two places: the retry exit (§7) and the open race. Device removal: P2 |
| 6 | Level 0 | P2 "Level 0". W1's feed and W4's hooks are a single load each if written so; W2 is the risk |
| 7 | Stage list | P2 "W0", "W5", "Order". Each stage also needs the tests named in P0-P1. W4-W8b are front-loaded before run 1 and must wait for it |

### Changes required (into the design text before W4)

1. P0-1: numbered `landed_beside`-style notes of the stored ranges, made before `copy_back_done`. Drop `watch::wrote` from the design. Tests for a reader copy and a host texture.
2. P0-2: the close order bar → consumed → hand-back → release → reclaim → close → forward. No stale release of a live allocation. The pin rule stays.
3. P0-3: per-block judging, a once-a-second settle at `loads`, and no lease for a block that was never judged.
4. P1-4: an opening mark under the bar lock, re-check at bind, and 87 returned only when our table proves no overlap.
5. P1-5: hooks at every free site; drop or replace the backstop claim.
6. P1-6: at `store`, a failed follow stores nothing for those copies (residual return or `fail()`).
7. P1-7: keep `cpu_until <= consumed`; one entry settle per part opened.
8. P1-8: read-backs, late writes and texture write-back into a block make it `Want::Cpu` for that plan.
9. P1-9: the width rule by channels × channel size of the format that applies; by-address stores fold into the dispatch's UAV ranges; the guard is a STOP signal; view-store alignment labelled GUESS and counted.
10. P1-10: registry entries from null-base reservations only.
11. P1-11: G1 and "listed mismatch 0" in the bars.
12. The P2 items, and explicit run gates in §9.

### Counts to read from game runs before `store` is ever switched on

All of these are for slot 1, over the opening scene, a drive and a scene change.
1. `count`: W4A share of partly changed dwords (≥ 90 %) and of put bytes (≥ 50 %); W4U share; by-address store bytes into candidate blocks, by program.
2. `count`: other copies and host textures over candidate blocks, a frame (non-holder card copies, PC copies, textures, placed textures). This sizes P0-1, and its test must cover each kind seen.
3. `count`: our own CPU writes into candidate blocks by kind (read-backs, late writes, texture write-back, DirectStorage, early placed copies). Each kind above 0 is `Want::Cpu` (P1-8).
4. `count` and `loads`: G1 {EQ_CPU_CHANGED} = 0 and listed mismatch 0.
5. `loads`: per block, judged flights (≥ N, e.g. 100, for every block that would be leased), would-blend and raced whole 0 on W4A; the list of blocks never judged (must be empty among leasable blocks); the settle's cost.
6. `loads`: follow failures 0; title calls that barred 0; error 87 returned 0 (and its baseline at level 0); opens' ms and tax; entry-settle ms per part.
7. Locked MB, twins and `gen` MB, and physical memory free, against the floor.

### Objections I tried and that failed

1. **"Whole-dword stores of W4A dwords break the console contract."** No. KIT ([kit-ref:adc5a007], "Global Load/Store") states that the raw-address stores write whole 32-bit words and gives a signed byte offset with no alignment rule, which is the design's own re-opened point. Where the writer stored the whole dword, our value is the GPU's, and a CPU byte during the flight is an unordered race on the console too (V1). The whole-dword store is one legal outcome. What remains is P0-3: how often the title does this.
2. **"The pull undoes a store, or applies a stale snapshot."** No, as long as the host submits on one queue (it does, host.rs:280). F is then a prefix, and R3-1a's `gen` rule covers snapshots taken in the middle of a pass.
3. **"The title is told before the stores land."** No. `card_done`, then late writes and signals, in order (host.rs:9874-9907); the stores precede the plan's fence.
4. **"A narrow writer arriving later goes unhandled."** The lease already returns `Wait` for a card block that a plan must land on the CPU (lease.rs:423-428). The demotion maps onto it, provided the narrow writer's plan declares `Want::Cpu` for the block.
5. **"Open names every page, so title stores are lost."** No. The set named is a superset, the design never resets after an open (CARD rule 2), and no part reopens.

### What I could not check

- Whether the next compare flags a stale-slot candidate again (P0-2 rests on a GUESS from the compare's text). That is moot if P0-2's order is adopted.
- Which other copies and host textures lie over slot 1 in this title (count 2 decides how often P0-1 bites).
- Whether this title's shaders use typed stores, tbuffer stores or by-address byte stores into slot 1 (today the first two do not translate).
- How the HLE's `GetProcAddress` resolves names, and whether the wrapper sees it.
- How the kernel's write watch treats DMA reads into watched pages (GUESS: named at lock time).
- Open cost under paging, and whether the open takes any lock the submitting thread needs.
- The lag share per block at 256 lists. My inference that hot blocks are always lagged rests on the relay landing after each fence and on 100+ lists in the air (census settings), not on a measurement of this design's lag bit.
- Line numbers are S/ at 4d6f7d2d8 and C/ at 46232823d; S-HLE/ is the same worktree's victory-hle crate.

---

## REVISION 2 (answers to the refute)

Design only (2026-12-01): no code edit, no cargo, no game, no git change, no post. Nothing above this heading was changed. Where this section and sections 1-11 disagree, this section stands.

**Sources.** Code graph first for callers (`landed_beside`, `copy_back_done`, `card_done`, `title_memory_freed`); it is the release line, so every line below was then read in S/ at 4d6f7d2d8 (S-HLE/ = `crates\victory-hle\src\`), C/ at 46232823d for the wrappers. Kit (GDKX 10.0.26100.9661) through its graph: the shader-compiler intrinsics page, sections on typed memory access and on global load/store, in my words. Labels as in the header. R3 = `ZEROCOPY-Z1-STORES.md` REVISION 3.

**Refute lines that moved or are wrong by a line or two** (MEASURED): `follow_failed` is S/host/inplace_land.rs:1102-1110, `send_follow` 1752-1767 (called at S/host.rs:9186 and 9285); `title_memory_changed` is S/watch.rs:6489, its call of `title_memory_freeing` at 6500; `defer_gpu_write` is S/host.rs:12792; the pin refusal is slots.rs:262-265 (wrapper 508-512). Everything else the refute cites I found where it says.

### R2-0. What changes, in short

1. The stores are told to everyone by a numbered note made by the relay at the plan's fence, before the flight's ranges are let go. `watch::wrote` is out of the design (P0-1).
2. A slot of a live allocation is never made stale with records in the air. The close waits for consumption, hands back, then releases (P0-2).
3. A block is judged by the CPU landing, per block, on every flight (it has no lag); the card-side count is a second judge on lag-free samples after a settle. At `store` a block flips only after it was judged clean **in the same run** (P0-3).
4. One lock (OWN) orders the worker's open, the take's slot lookup and the bar (P1-4).
5. The hooks are HLE exports of the xmem module, not import wrappers: `GetProcAddress` by name would walk past a wrapper (found here, settles the refute's open point).
6. Alignment that is only a compiler convention gets a class of its own, W4G, and is not leased in the first stages (P1-9).
7. A block that takes any relay-ordered CPU write is out for the run (P1-8), and a flip needs its follow list in hand at the take (P1-6).
8. Stages: W4 and W5 are split, W6 is split, W7c and W8c are added; two run gates are written into the list.

### R2-1. Every finding

| Id | Verdict | In one line |
|---|---|---|
| P0-1 journal | **accepted**, with a fix to the refute's change | note at the fence in `relay_card_back`; the holder is stamped, or it would snapshot 15 MB a frame for nothing |
| P0-2 close drops queued stores | **accepted** | bar → consumed → hand-back → release → reclaim → retire → forward |
| P0-3 the gate cannot judge hot blocks | **accepted**, the refute's sample has a hole | CPU judge per block on every landing; card samples as second judge; in-run gate at `store` |
| P1-4 open races the bar | **accepted** | opening mark under OWN; the hook waits for it before it forwards |
| P1-5 no backstop, two free paths | **accepted** | one feed site, a check at every forwarded call, default blocks out by name |
| P1-6 failed follow | **accepted**, the refute's "store nothing" variant is rejected as unsafe | prelude in hand before any flip; a recording error at `store` is `fail()` |
| P1-7 `cpu_until <= consumed`, entry settle | **accepted** | lease.rs:454 kept; one entry settle per opened part |
| P1-8 relay-ordered CPU writes | **accepted**, the refute's change has a hole | such a block is out for the run, not `Want::Cpu` per plan |
| P1-9 width holes a, b, c and the label | **accepted** | width from the instruction; class per program; guard is a stop signal; class W4G |
| P1-10 two keys for one block | **accepted** | entries from one site only |
| P1-11 G1 dropped | **accepted** | G1 and listed mismatch back in the bars, for the allocation |
| P2 S11 sample | accepted | load and count, then store whole |
| P2 `partial = 1, storing = 0` | accepted | |
| P2 level 0 | accepted | |
| P2 switches | accepted | |
| P2 open check | accepted | |
| P2 device removal | accepted | |
| P2 wrapper binding | accepted, and settled from code | exports, not wrappers |
| P2 `MEM_RELEASE` size 0 | accepted | |
| P2 growth | accepted | |
| P2 W0, W5 ignored tests, order | accepted | |
| Required changes 1-12 | all accepted | 1 = P0-1 … 12 = P2, as the rows above |
| Counts 1-7 before `store` | all accepted | (c) and R2-4 name their lines |

Nothing is rejected outright. Four of the refute's own changes are replaced by a stricter one (P0-1, P0-3, P1-6, P1-8); the reasons are in each entry.

**Names used below.**
- OWN: the mutex of `own.rs` (registry, part table, opening marks, bar). Order for paths that do not wait: QUEUE_ORDER → `merging` → OWN → slots → lease mutex. Nothing waits, opens a part or calls the card with OWN held. The hook and the worker take OWN alone.
- Ticket: the lease's plan number (`Lease::begin`, lease.rs:377). It runs for every plan from level `loads` up, because `consumed` and `newest` order the close.
- Frame line: the once-a-second `inplace_private` line.

---

#### P0-1. Telling the stores (accepted)

- MEASURED: `wrote` notes nothing without a standing asking (S/watch.rs:1317). The relay lets the flight's ranges go at S/host.rs:9863-9867, runs `card_done` at 9885 and the late writes at 9899-9901. So a note in `card_done` is after the release, as the refute says.
- MEASURED, against the refute's wording: the stamping the design meant exists, one level up. `Notes::flush` (S/land.rs:649-676) calls `landed_beside` and then, where one copy alone landed in the block, `Shadow::landed` / `Shadow::landed_ahead` (S/shadow.rs:7414, 7444), which move that copy's taken stamp to the note's number only if the copy had taken the block after its last noted write (`before`). `landed_ahead` is the form for write-watched private memory: a title write no asking has named yet gets a number above the note's at the next asking, so it is not lost.
- **Hole in the refute's change.** It leaves the holder unstamped ("its pull finds snapshot = twin and does nothing"). Then every stored page reads as written since taken at the holder's next take, goes on the pull list and is snapshotted with `copy_mapped`: up to 15.1 MB a take copied to find nothing, and with passes newer than F in the air the pull's rule defers those pages (snapshot ≠ twin, `gen` newer, R3-1a) until "deferrals given up" counts. The saving is partly paid back and a counter that must be 0 is not.
- **Changed text for section 3 step 4 and the last rows of section 5:**
  1. New `watch::stored(pieces: &[(usize, usize)]) -> (u64, Vec<(usize, u64)>)` beside `landed_beside` (S/watch.rs:3386): the same body (`LANDED.note`, `note_landed` at 3442, `descriptor::host::remapped` per span), no `elsewhere` work beyond what `note_landed` does (private memory has no second view), pages = every 4 KiB page of each stored record's bytes.
  2. New `Shadow::stored(block, before, now)` beside `landed_ahead` (S/shadow.rs:7444), without its `lazy` test: the holder's stamp moves to `now` only if it was at or above `before`. A holder with an older stamp is left alone and its page is pulled once, which is correct.
  3. Call site: `Host::relay_card_back`, right after the `land.fenced()` loop (S/host.rs:9422-9426), for every plan of the batch, before any fetch. That is after each plan's fence (the bytes are in) and before `copy_back_done` (9863). The relay reads each candidate's STORED word from the mirror (`LandPlan::mirror`, S/host/inplace_land.rs:1252; `sres::STORED`, store.rs:141-146) and notes the candidates with STORED > 0.
  4. `card_done` declares nothing. The non-relay path (`card_back`, S/host.rs:9986-9993) gets no note: `store` needs the relay (R3-2 W6); without it the level acts as `count`.
  5. While the flight's ranges are held, a reader's refresh under writers keeps going through `title_wrote_in`, which answers Unknown for a card block (R3-2 R1): the reader is filled from the writer on the card, as today for Unknown.
- Tests (W7c unit, W8b WARP):
  - `a_reader_copy_over_a_leased_block_reads_the_stores_in_the_next_submission`: copy Y only reads block X; flight n stores into X; the test waits for n's signal and submits m; m's probe of Y reads n's values. Fails with the note in `card_done` or with `wrote`.
  - `a_host_texture_over_a_leased_block_is_refreshed_after_the_fence`: the same for a placed texture (`remapped`).
  - `the_holder_does_not_snapshot_its_own_stores`: after n's note the holder's pull list for X is empty at the next take. Fails with the refute's unstamped note.
  - `a_title_write_before_the_note_is_still_pulled`: title writes X, no asking yet, the note is made, then an asking: the page is listed. Fails if the stamp is moved without the `before` test.
  - `the_note_is_made_before_the_ranges_are_let_go`: a hook in `copy_back_done` asserts the plan's note number is set.
- Reports: frame line `noted <pieces> pieces <pages> pages, holder kept <n> of <m>`; ERROR and STOP-RUN (S10) on `stored but not noted` > 0 (STORED summed at `card_done` against pieces noted).

#### P0-2. The close (accepted)

- MEASURED: a stale slot stores nothing and its candidate's twin is left (store.rs:322-323, 462, 474); a pinned slot is not released (slots.rs:262-265); only `section_gone` forces it (slots.rs:307-319). The relay skips leased pieces, so a dropped store is landed by nobody. The refute's timeline holds.
- The changed close is list (b) below. The refute's order is taken as it is, with three additions it does not state:
  1. The slot lookup of a take and the bar are ordered by OWN, and `A = Lease::newest()` is read under OWN after the bar is set. Without that a take can read a slot, lose the processor, and record it after the hook read `newest`.
  2. The ticket runs at `loads` too: records name slots there (the pass loads title memory through them), so the release of a part must wait for `consumed ≥ A` at `loads` as well.
  3. On the relay thread or the thread that sends, the hook cannot wait for the relay. R3-4's time-out path is not available (it drops stores). There the hook calls `fail()`; the kind of thread is printed on every bar, and at `loads` the count "bar on a host thread" must be 0.
- Tests:
  - W5a (model, no card): `a_bar_releases_no_slot_before_its_plans_are_consumed` (a slot's generation word stays odd until `consumed ≥ A`); `a_take_after_the_bar_names_no_slot_of_the_allocation`.
  - W8a (rig with the store pass): `a_decommit_elsewhere_keeps_every_queued_store`: 8 plans in the air store at +100 MiB, a decommit at +900 MiB is called; after it returns title memory at +100 MiB holds all 8 plans' values and STALE is 0. Fails with section 7's step 2.
  - W8a: `a_bar_hands_every_card_block_back_before_the_call_goes_on` (kept).
- Reports: `title call <kind> into #a +<off> on <title|host> thread: barred, waited <ms> for plan <A>, handed back <n> blocks <MB> in <ms>, <n> parts closed`; S10 counters `stale stores` and `pinned releases refused` (slots.rs `Counts::pinned`, `gone_pinned`) must stay 0.

#### P0-3. Judging (accepted; the sample is not enough)

- The refute's inference holds from code: at `loads` every flight lands on the CPU after its fence (relay), so a block declared by consecutive flights always has a landing pending; `Lease::decide` would answer `Cpu` for it at every take (lease.rs:466-475).
- **Hole in the refute's change (2).** A settle empties the queue. The judged plan's pass then runs about a millisecond after its take, where in steady state 100 or more lists stand between take and pass. The event to catch is a title byte store between the take and the pass; the sample watches a window many times shorter than the one `store` will have. A title that patches a flag 20 ms after its submit would pass the samples and lose bytes at `store`.
- **Hole in change (1), "the same across runs".** Nothing ties a block's content to its offset across launches. A judgment is used only in the run that made it.
- MEASURED: a judge without lag already exists. The CPU landing compares each partly changed dword's other bytes in title memory with the copy's CPU side before it puts anything (S/land.rs:762-792, `partial_at`, S/host/inplace_land.rs:1863-1890, counted as `CPU_PARTIAL_OTHER`, 1912). The CPU side is brought up by every landing in order, so there is no lag, and its window runs from the take to the CPU landing, which contains the take-to-pass window. It runs on every flight of every block.
- The changed rule is list (c). In short: the CPU judge decides per block; the card samples check the card-side count against it; `store` gates each flip on the block's own record in the same run.
- Tests (W6a, W6b): `a_title_byte_between_take_and_landing_is_counted_on_its_block` (CPU judge, per block); `a_lagging_block_is_not_a_card_sample`; `the_first_declaration_after_a_settle_is_a_card_sample`; `the_card_count_never_exceeds_the_cpu_count_on_a_sample`; W8b: `a_block_with_fewer_than_n_clean_landings_does_not_flip`, `a_block_with_one_blend_never_flips`.
- Reports: the `loads` line and the per-block file of (c).

#### P1-4. Open against bar (accepted)

- Changed text for section 2 "when, and on which thread":
  1. Worker: take OWN; if the serial is live, not barred and the part is not open, set `opening = (serial, part)`; drop OWN; `place_part` (S/inplace.rs:120) and the read check; take OWN; if the serial is still live and not barred, `Slots::bind` (slots.rs:466) and enter the part; else retire the heap itself and count "open thrown away"; clear the mark; notify.
  2. Hook: take OWN; set BARRED; while an opening mark of this serial stands, wait on the condition (no bound, an ERROR line every 2 s); go on with list (b).
  3. The call is forwarded only when the table has no part of ours over the range and no opening mark. So the range cannot be released and given out again under an open: the refute's second case cannot occur, and no part is ever bound to a serial that is gone.
  4. Error 87 goes back to the title only if, under OWN, the table holds no open part and no opening mark over the range. Otherwise the hook closes and tries again without bound, with the ERROR line.
- Test (W5a, a fake opener that sleeps 20 ms): `a_free_during_an_open_waits_for_it_and_finds_no_part` (the forward happens after the mark clears; the table is empty over the range; nothing is bound to the barred serial). Fails with section 2 as written.
- Reports: `part N of #a: open thrown away (barred meanwhile)`; frame line `opens thrown away <n>`; `error 87 returned <n> (ours 0)`.

#### P1-5. Free paths (accepted)

- MEASURED: `title_memory_freeing` is reached only from `title_memory_changed` (S/watch.rs:6489-6500) and returns at once without `VICTORY_INPLACE` windows (S/inplace.rs:183-186). `XMemFreeDefault` frees directly at S-HLE/modules/xmem.rs:605 and 614. `title_virtual_free` skips the GPU side when a placeholder is kept (xmem.rs:2578).
- Changed text for section 1 (registry) and section 7 (last row):
  1. **One feed site.** The registry is fed by a new call `own::reserved(at, size, protect, flags)` in `XMemVirtualAlloc` at xmem.rs:230-235, only when `base.is_null()`, the call succeeded, it is no placeholder and it committed. Not from `title_memory_allocated` (S/watch.rs:2236). This is also P1-10.
  2. **Default blocks out by name.** `XMemAllocDefault` (xmem.rs:530-543) sets a thread-local "default block" around its inner `XMemVirtualAlloc`; `own::reserved` enters such an allocation as OUT for good. `title_memory_protection_unknown` (S/memclass.rs:206) stays as the second lock.
  3. **Hook sites:** the top of `title_virtual_free` above xmem.rs:2578; `XMemVirtualAlloc` with a base, ahead of `VirtualAlloc2` at xmem.rs:193; the two direct frees at xmem.rs:605 and 614; the new exports of P2 "wrapper binding".
  4. **A real backstop:** `own::forwarding(at, len)` at each of those sites, immediately before the host call. Under OWN it checks that no open part and no opening mark overlap; if one does it runs list (b) there and counts "backstop closed", which must stay 0. `title_memory_freeing` is no longer named as a backstop.
  5. `split` (xmem.rs:2297) acts on placeholders only; an in-scope allocation is never one. No hook, one debug assert.
- Tests (W4a), one per entry: `virtual_free_release`, `_decommit`, `_release_keeping_a_placeholder`, `xmem_free_default_32bit`, `xmem_free_default_watched`, `xmem_virtual_alloc_with_a_base`; `a_default_block_is_never_in_scope`; `a_forward_with_a_part_over_it_is_closed_by_the_backstop`.
- Reports: `title call ...` (P0-2); frame line `backstop closed 0`.

#### P1-6. A failed follow (accepted; "store nothing" rejected)

- MEASURED: `land_prelude` can be `None` (S/host.rs:8988); `send_follow` then only sets `twin.whole` (S/host/inplace_land.rs:1102-1110, 1752-1767). The sync list's own shortage is already a `fail()` (S/host.rs:8989-8991).
- **Why "the plan stores nothing for those copies" is unsafe.** The flips were made at the take, before the record. A leased candidate that is not stored is fetched by nobody (the relay skips it), and `twin.whole` then refills the twin from the card side, so the next count no longer sees the change. That is P0-2's loss again.
- Changed text for section 3 step 1:
  1. A block already the card's needs no follow: its title writes arrive by the pull, which writes card side and twin together (R3-1a). Only a flip sends dirty runs and needs the follow.
  2. So a take may flip only with the follow's list in hand: at the end of `card_take`, before `Lease::take`, the take pops or makes the prelude (`work.sync.pop().or_else(|| self.make_prelude())`, as S/host.rs:8988 does) and carries it in `CardTake`. Without one, every in-place want on a CPU block becomes `Want::Cpu` for this plan; counted "flips held: no list".
  3. A follow that then fails to record (`follow_list` Err, inplace_land.rs:1761-1764) at `store` in a plan that flipped is `fail()`, as the sync list is today.
  4. Invariant kept for later (see "not settled" 3): the twin piece of a card block is never marked stale or refilled whole.
- Tests (W8b): `no_list_no_flip` (the prelude maker returns None: 0 flips, title memory equals the CPU landing's); `a_failed_follow_stores_nothing_in_leased_blocks` is replaced by `a_follow_that_cannot_be_recorded_fails_the_run_at_store`.
- Reports: frame line `flips held: no list <n>`.

#### P1-7. The flip rule and the entry settle (accepted)

- Changed text for section 3 step 1: a block flips only if `Lease::decide` says `Flip`, which needs `cpu_until <= consumed` (lease.rs:454). No builder may flip past it. `flips_refused` (lease.rs:262) is printed.
- Entry settle: on the prep thread in `submit`, before `card_take`, next to today's settle (`relay_wait`, S/host.rs:10480-10491), with the submission lock as today's settles there and none of the others. It waits until `consumed == newest`. Asked for when a part has just been opened and checked; then at most once every 5 s while `flips_refused` stays above 50 a second; at most 40 a run.
- After a settle every block flips at its first declaration, since no landing of it is pending.
- Tests (W8a): `a_block_with_a_cpu_landing_in_the_air_does_not_flip`; `one_entry_settle_lets_a_hot_block_flip`; the model test `an_older_cpu_landing_never_lands_over_a_newer_store`.
- Reports: `entry settle for part N: <ms>, <n> blocks flipped in the next frame`; frame line `flips <n>, refused <n>`.

#### P1-8. Our relay-ordered CPU writes (accepted; hole in the change)

- MEASURED: the order in the relay is read-backs (S/host.rs:9883), `card_done` (9885), then the flight's own bottom-of-pipe writes as separate items behind it (`Late::Write`, 9899-9901; they are appended right after their flight at S/host.rs:10255-10263).
- **Hole in the refute's change.** `Want::Cpu` for plan n ends when n is consumed, and the ticket closes in `card_done`, before n's `Late::Write` items run. A take in that gap may flip the block, and n's write may then land after a later plan's store.
- Changed text for section 5, row "our own CPU writes":
  1. A sticky mark CPUW per block: set the first time any plan has a read-back, a texture write-back, a bottom-of-pipe write or an early placed copy's CPU write whose target touches the block. A CPUW block is never leased in that run. It is not a per-plan want.
  2. The targets are resolved at the take, from the lists' deferred read-backs (`texture_backs`, `backs`, S/host.rs:8266-8275), the flight's `texture_back_ranges` and its bottom-of-pipe writes. If the block is the card's at that take, the plan declares `Want::Cpu` for it once: wait, settle, hand back (lease.rs:423-428), and the block is CPUW from then on, so no later store exists that the write could overtake.
  3. A net for what the take did not know: before each such write the relay asks `Lease::is_card` for the target's block. A hit is the S10 counter "relay CPU write into a card block": ERROR, STOP-RUN.
  4. DirectStorage and kernel file reads are CPU writes with no order against the GPU on the console either; they are named by the write watch and pulled like the title's.
- Tests (W8b): `a_block_with_a_late_write_never_flips`; `a_first_late_write_into_a_card_block_hands_it_back_first`; `the_relay_counts_a_cpu_write_into_a_card_block`.
- Reports: `count` line `our CPU writes into candidate blocks: read-back <n> texback <n> late <n> placed <n>`; frame line `CPUW blocks <n>`.

#### P1-9. Writer width (accepted)

- (a) KIT (intrinsics page, typed memory access): a typed access puts a format from an immediate in the instruction over the access and passes the descriptor's by; typed stores exist for the raw read-write buffer kind only. MEASURED: such stores do not translate today (S/victory-shader/src/emit/lower.rs:12716-12717, 13062-13064).
  - Changed rule: width = channels written × channel size of the format that applies: the instruction's for a typed or tbuffer store, the descriptor's otherwise. A typed store's offset is a byte offset: never better than W4U. A store that does not translate gives UNKNOWN for the program.
- (b) MEASURED: by-address stores reach buffers the same dispatch holds as UAVs (S/victory-gpu/src/memory.rs:57-60). `stores()` already walks every store encoding of the program (S/pipeline.rs:670-690).
  - Changed rule: the class is per **program**: the worst class of every store instruction in it, by any encoding. It is put on **every** range the dispatch declares, UAV ranges and memory-window pages alike. A view can only make it worse (a format store through a narrow view), never better.
- (c) The card-diff guard is a stop signal: a changed dword in a block with no declared writer since its twin was last equal is "undeclared change"; at `store` it is S10 (ERROR, STOP-RUN), at `count` and `loads` it is printed per block and that block is UNKNOWN.
- **Alignment, a new class.** KIT (intrinsics page, global load/store): the raw-address stores take a signed byte offset and state no alignment. The HLSL rule that raw-buffer offsets are multiples of 4 is a compiler convention (GUESS for this title).
  - W4A is now only what the layer can prove: a store addressed by element index with no register byte offset, immediate offset, view offset and stride all multiples of 4 (the view from S/draw.rs:6099), and our own byte copies with both ends on dword boundaries.
  - **W4G** (new): 4 bytes or wider, aligned only by convention (a register byte offset on a raw view). Not leased in the first stages. It is counted on its own, with a measured check: `straddle` = pairs of neighbouring partly changed dwords where the high bytes of one and the low bytes of the next changed (the mark of an unaligned dword store), counted by the CPU landing per block.
  - W4U (alignment unknown: by-address and typed stores), NARROW and UNKNOWN as before. Worst-first order: UNKNOWN, NARROW, W4U, W4G, W4A.
- Tests (W2): the opcode table against classes, with tbuffer and typed rows; `a_byte_store_by_address_makes_every_uav_range_of_the_dispatch_narrow`; `a_register_offset_store_is_w4g_not_w4a`; `an_unaligned_view_offset_is_w4u`; (W3) `an_undeclared_change_makes_the_block_unknown`; `a_straddling_pair_is_counted`.
- Reports: `count` line `declared: W4A <MB> W4G <MB> W4U <MB> narrow <MB> unknown <MB>; by-address store bytes into candidates <MB> by <n> programs; straddle <n>; undeclared change <n>`.

#### P1-10. One key per block (accepted)

- MEASURED: `title_memory_allocated` runs for commits with a base (xmem.rs:230-235). The feed moves to `own::reserved` (P1-5 item 1). A call with a base goes to the hook only.
- Test (W1): `a_commit_inside_an_allocation_adds_no_entry`; `two_serials_never_cover_one_byte` (property test over allocate, commit, free).
- Reports: launch line `#<serial> <base> <MiB> <class>: in scope | out (<why>)`.

#### P1-11. G1 (accepted)

- Into the `count` and `loads` bars, for the allocation: {EQ_CPU_CHANGED} = 0 (the CPU landing finds no changed byte in a piece the count found equal to its twin) and listed mismatch 0 (`listed_by_cpu`, S/host/inplace_land.rs:1271, against the card's list).
- At `store` no CPU landing exists for a leased piece, so G1 is watched on the sampled candidates only (S11).
- Test (W3, WARP): `a_change_the_twin_misses_is_counted` (the twin is made stale by hand; the counter rises).
- Reports: `count` and `loads` lines `G1 eq-but-changed 0, listed mismatch 0`.

#### P2 items (all accepted)

| Item | Changed text | Place | Test | Report |
|---|---|---|---|---|
| S11 sample | a sampled record carries a `sample` bit: load the title's dword, count would-blend and raced whole, then store the card's dword whole. No merge anywhere at `store`. The sample is by block: block index plus ticket, modulo 64, so every leased block is sampled once in 64 of its plans | store.rs:326-336; the record's spare bits of `phase` (store.rs:171) carry `whole` and `sample` | `a_sampled_dword_is_stored_whole_and_counted` | frame line `sampled <n> blocks, blend 0, raced 0` |
| whole bit, elsewhere | the whole bit also lifts the drop of partly changed dwords (store.rs:288) and lets the close move the twin for them (store.rs:474) | store.rs:288, 474 | `a_whole_candidate_leaves_title_twin_and_card_equal` | none |
| `loads` constants | `partial = 1, storing = 0` | `Step` words, store.rs:183-192 | W6a `a_title_byte_is_counted_once` fails with `partial = 0` | `loads` line |
| raced whole | no free result word (store.rs:141-146 uses 12-15). Raced whole goes in the high 16 bits of BLENDED; a piece has at most 16,384 dwords | store.rs:329-331 | `raced_whole_and_blended_do_not_mix` | `loads` line |
| level 0 | the class is computed behind one relaxed load of the level; at 0 `Step::GpuWrite` (S/host.rs:3373) carries a constant, no view-format lookup, and `stores()` returns the same boolean | S/pipeline.rs:670-690, S/draw.rs:2359-2365, 6099 | `level_0_declares_as_before` (same `declared_writes` output, same call count) | none |
| switches | `PRIVATE` at `count` or above needs `VICTORY_INPLACE_LAND=count`; else it acts as 0. `INPLACE_LAND=count` with `PRIVATE=0` is today's count byte for byte | S/perf.rs:983-993 | golden test of the count line and of title bytes | `off: needs INPLACE_LAND=count` |
| open check | the 64 dwords come from pages the last asking did not name; a mismatch picks other pages, up to 3 times; then the part stays closed. One part's check never bars the allocation | `own_parts.rs` | `a_title_write_under_the_check_does_not_bar` | `part N: check retried <n>` |
| device removal | `fail()`, as today (S/host.rs:9827-9837, 10549-10563). A leased piece whose store may be lost is never landed by the CPU afterwards | no new code; one debug assert in the relay | `no_cpu_landing_of_a_leased_piece_after_a_failure` | the existing fail text |
| wrapper binding | **settled from code.** The title's `GetProcAddress` is ours (S-HLE/modules/kernel.rs:153). For a host module it asks `host_override` (kernel.rs:161, 186-199), which looks in the HLE export registry, not in the import wrappers of C/victory-hle/src/host.rs:77-103. So a census-style wrapper is passed by a lookup by name. The hooks are therefore exports of the xmem module, like `VirtualFree` (xmem.rs:2597): `VirtualAlloc`, `VirtualAllocEx`, `VirtualFreeEx`, `VirtualProtect`, `VirtualProtectEx`. They are added to the export list only at `loads` and `store`, so levels 0 and `count` bind as today | xmem.rs:2593-2612 | `the_hooks_are_found_by_import_and_by_name`; `at_0_and_count_the_export_list_is_todays` | launch line `hooks: 5 exports bound` |
| `MEM_RELEASE`, size 0 | the hook takes the range from the registry entry of the address | `own.rs` | in `virtual_free_release` | the `title call` line prints the resolved length |
| growth | a floor stops new flips: `gen` pool above its cap (default 256 MB), or the twins' budget refusing (`room`, S/host/inplace_land.rs:372), or physical memory under the 768 MB floor | the take | `no_flip_past_the_pool_cap` | frame line `flips held: pool <n>`, `gen <MB>, twins <MB>, locked <MB>, free <MB>` |
| W0 | the census and count golden lines must be unchanged after the picks | — | the existing golden tests | none |
| ignored card tests | every stage has at least one test that is not ignored and fails without its change; card tests are extra | — | — | — |
| order | gates G-A and G-B in (d) | — | — | — |

---

### (a) The life of a leased block, corrected

Each step names what orders it.

1. **In scope.** The block lies in a registry entry made by `own::reserved` (one site), class `wc` on every byte, not barred, not a default block. *OWN.*
2. **Class.** Its sticky writer class is W4A and it has no CPUW mark, no "undeclared change", no straddle. *OWN; the class only gets worse.*
3. **Judged in this run.** At least 100 CPU landings of it with other-bytes 0, whole-other 0 (list c). Until then it lands by copy. *The landings are the relay's, in flight order.*
4. **Part open.** Its 64 MiB part was opened by the worker under an opening mark, checked, bound to a slot. *OWN around the mark and the bind; the open itself holds nothing.*
5. **Entry settle** once for the part: the prep thread waits until `consumed == newest`. *Submission lock only.*
6. **Take of plan m** (prep thread, end of `card_take`, after `send::take` at S/host.rs:8780, before the queue's order is let go at 8782). With the follow's list in hand: under the holder's `merging` write lock, then OWN, then the lease mutex, `Lease::take` answers `Flip` only if no CPU landing of the block is still to come (lease.rs:454). On `Flip`: the slot is pinned (slots.rs:498), the block's `gen` slot is filled with `consumed`, the holder's card-block bit is set, the block's dirty runs go up in m's sends. *QUEUE_ORDER → `merging` → OWN → slots → lease.*
7. **Record of m** (the thread that sends). One queue, in this order: sends; follow (card side to twin); pull prelude; the title's lists; the store pass (`storing = 1`, the record's whole bit, sampled records loading first); the close (the twin takes what title memory took); m's fence. *List order on the host's submission queue (`host.queue`, as `send_follow` uses it, S/host/inplace_land.rs:1759).*
8. **While it is the card's.** No CPU path reads or writes its CPU side (R3-2, asked through `Lease::is_card` for non-holders). Title writes are named by the write watch, listed unmarked, snapshotted at the next take with F read first, and applied in that plan's prelude unless a pass newer than F stored the dword. *The lease mutex for the question; F and `gen` for the pull.*
9. **Each later take** answers `Card`; `card_until` moves to that plan. A plan that needs the block on the CPU (out-of-scope piece, a worse writer, a relay-ordered CPU write, the bar) gets `Wait` and goes to step 12. *Lease.*
10. **At m's fence** (relay, top of `relay_card_back`, S/host.rs:9422-9426): the store words are read; `stale`, sampled blend and "stored but not noted" are checked; the stored pieces are noted with `watch::stored`; the holder is stamped with `Shadow::stored`. *After the fence, before `copy_back_done` (9863-9867).*
11. **Consumption of m** (relay): read-backs, then `card_done` closes the ticket (`Lease::close`, lease.rs:515); `consumed` moves over the closed prefix; then m's late writes and signals. Before each relay CPU write into title memory the relay asks `is_card`. *Relay order; a dropped ticket undoes its flips: unpin, bit cleared, twin pieces stale, snapshot stamps put back (R3-3).*
12. **Hand-back, settle form** (bar, demotion, CPUW, residual, exit; no natural hand-back in these stages): `Lease::settle` bars the block; the settling thread waits, holding nothing, until `card_until` is consumed; then `Settle::Go`: twin to CPU side for each holder on our copy queue; wait for that fence; under each holder's `merging` write lock `Lease::settled`, bits cleared, slot unpinned. Pages still listed read as written and are taken by the CPU path. *`consumed`, then the copy's fence, then `merging`.*
13. **After.** The block is the CPU's. If it was demoted or marked it stays out for the run.

### (b) The close path of a backing-changing title call, corrected

On the calling thread, before the call reaches Windows. No lock of ours is held at any wait.

1. Resolve the range from the registry by address (size 0 means the whole entry). Not in scope and no part or opening mark over it: forward at once (one lookup).
2. Decide by the table of section 7 whether the call needs a close. A pass (same protection, GPU bits only, `MEM_RESET`): count, forward.
3. Take OWN. Set BARRED for the run: no flip, no new record naming its slots, no new open. Read `A = Lease::newest()`. Drop OWN. *OWN orders this against every take's slot lookup and against the worker.*
4. If this is the relay's thread or the thread that sends: `fail()` with the call's kind. (A wait here could never end.)
5. Wait while an opening mark of this serial stands. No bound; ERROR line every 2 s.
6. Wait until `consumed ≥ A`. No bound; ERROR line every 2 s with the oldest open plan (`Lease::oldest_open`, lease.rs:677). Every store already queued lands; none is dropped. Takes made meanwhile want the allocation's blocks on the CPU and wait for step 7 (lease.rs:422-428).
7. Hand back every card block of the allocation in the settle form (list a, step 12), in one list of ours; wait for its fence; clear bits; unpin. For a release of the whole entry the copy is skipped and the blocks are forgotten after step 6.
8. Take OWN. Release every slot of the allocation (`Slots::release`, slots.rs:508, with `after = A`; none is pinned now) and reclaim (`Slots::reclaim(consumed)`, slots.rs:516). A refused release is an ERROR and the hook goes back to step 6.
9. Retire the parts' buffers and heaps; empty the part table for this serial. Drop OWN.
10. `own::forwarding`: nothing of ours over the range. Forward the call.
11. If Windows answers 87: with the table empty over the range and no mark, the answer is the title's own and is returned, counted "error 87 returned (not ours)". Otherwise back to step 5.
12. Print the `title call` line.

What a title thread can be held by: steps 5 to 7. MEASURED (census): no such call in 183 s.

### (c) Judging at `loads`, corrected

**Two judges.**

| | CPU judge | Card samples |
|---|---|---|
| What | the CPU landing, per block: of each partly changed dword, are the title's other bytes the CPU side's (`partial_at`); new beside it: of each wholly changed dword, is the title's dword the CPU side's ("whole-other"); and `straddle` | the pass with `partial = 1, storing = 0`: would-blend and raced whole per candidate |
| Where | S/land.rs:762-792 (the counting branch), summed per (serial, block) in `own.rs` | store.rs:322-336; summed from the mirror |
| Lag | none: the CPU side follows every landing in order | a candidate is a sample only if, at its take, `Lease::decide` would have answered `Flip` (`cpu_until <= consumed`, the ticket in shadow mode), its twin piece is not stale and its follow is in. Otherwise "not a sample" |
| Window | take to CPU landing: contains the take-to-pass window in steady state | take to pass, short after a settle |
| Coverage | every flight of every block | a block's first declaration after each settle |

**The settle.** Once a second at `loads`, the prep thread settles before one take (as the entry settle). Every block declared in the following frame gives one sample. Cost (GUESS, to be printed): one drain of what is in the air, about a frame of card work and its landing, 15-40 ms, so 1.5-4 % of the time at `loads`. If its average passes 60 ms the interval becomes 2 s. There is no such settle at `store`. Line: `settles <n>, avg <ms>, max <ms>`.

**The bar, per block.** A block is leasable when all hold:

| Number | Bar |
|---|---|
| writer class | W4A, sticky, no CPUW, no undeclared change |
| CPU landings judged (L) | at least 100 |
| other-bytes (CPU would-blend) | 0 |
| whole-other | 0 |
| straddle | 0 |

**The bar, for the run** (run 2, at least 180 s over opening scene, drive and scene change):

| Number | Bar | If it fails |
|---|---|---|
| partly changed dwords in leasable blocks, share of the allocation's | at least 90 %; below 50 % stop | keep today's copy; judge W4G and W4U |
| put bytes in leasable blocks, share of the allocation's | at least 50 % | the same |
| other-bytes and whole-other over all W4A blocks | 0 over at least 10^9 judged dwords | no W7; the addresses go to the user |
| card samples | at least 10^5 sampled candidates; would-blend and raced whole 0 on W4A | no W7 |
| card against CPU on the same sample | card at or below CPU, every sample | bug: stop |
| blocks with W4A put bytes and L < 100 | listed by offset; they are not leased; their bytes count as "by copy" | none |
| G1 eq-but-changed, listed mismatch | 0 | bug: stop |
| follow failures, calls that barred, error 87 returned, bars on a host thread | 0 | per item |

The global "not judged under 20 %" bar is dropped. Printed once a second: `loads: blocks <n> leasable <n> (W4A <n> W4G <n> W4U <n> narrow <n> unknown <n> CPUW <n>), judged dwords <n>, other 0, whole-other 0, straddle 0, samples <n> blend 0 raced 0, pass <ms>, settles ...`; at the end of the run a file `inplace_private-blocks.txt`: offset, class, L, partly changed, other, whole-other, straddle, samples.

**At `store`.** The same per-block bar is applied live, in that run: a block lands by copy and is judged by the CPU until it has 100 clean landings, then it may flip. After the flip the CPU judge is gone for it and S11's sample takes over. One hit of either kind, before or after, puts the block out for the run; after a flip it is also S10 (STOP-RUN).

### (d) The stage list, W4 to W8c

One commit each. W0-W3 as section 9, with: W1 the single feed site and `a_commit_inside_an_allocation_adds_no_entry`; W2 P1-9's rule, W4G and `level_0_declares_as_before`; W3 the CPUW kinds, `straddle`, "undeclared change", G1, and the count of other copies and textures over candidate blocks (the refute's count 2).

**Gate G-A, before W4a:** run 1 (`count`, W3's exe) shows W4A at 50 % or more of slot 1's put bytes, G1 clean, and names the CPUW kinds and the other readers of candidate blocks. If W4A is small and W4G large: stop and ask (see "not settled" 1).

| Stage | Adds | Files (S/, to be re-checked on W0's branch) | Tests that fail without it | Line |
|---|---|---|---|---|
| **W4a** hooks and bar | the five exports at `loads` and above; the hook sites and `own::forwarding`; the bar state under OWN; default blocks out. No part exists: it bars and counts | xmem.rs:133-139, 193, 530-543, 605, 614, 2575-2612; `own.rs` | P1-5's per-entry tests; `the_hooks_are_found_by_import_and_by_name`; `at_0_and_count_the_export_list_is_todays` | `hooks: 5 exports bound`; `title call <kind> into #1 ...: barred, 0 parts closed` |
| **W4b** tickets in shadow mode | `Lease::begin` / `close` for every plan at `loads` and above, on every early return of `card_gather`, `card_take`, `card_record` (S/host.rs:8752, 8769, 8775, 8989-8991) and in `card_done` (9329); decisions computed, none applied | host.rs; `own.rs` | `every_plan_number_is_closed` (each early return); `consumed_reaches_newest_after_a_settle` | frame line `tickets <newest>/<consumed>, open <n>` |
| **W5a** part table, worker, close (no card) | the table of 20 parts, `Key::Private`, `Map::private`; the worker with the opening mark and the memory floor behind a trait for the opener; list (b) steps 1-12 | new `own_parts.rs`; slots.rs:56-63, 232-238 | `a_free_during_an_open_waits_for_it_and_finds_no_part`; `a_bar_releases_no_slot_before_its_plans_are_consumed`; `a_take_after_the_bar_names_no_slot_of_the_allocation`; `Map::private` targets; a piece cut at a part's end | `part N of #1: open thrown away`; the `title call` line with waits |
| **W5b** real opens | `place_part` with `private_whole` first (S/inplace.rs:120, 842), bind, the read check on un-named pages, the start-up probe on our own 2 MiB. Level `loads` opens parts | `own_parts.rs`, `inplace.rs` | `a_title_write_under_the_check_does_not_bar`; `the_probe_never_touches_title_memory`; card (ignored): stores through an open are all named; `VirtualFree` succeeds after list (b) | `part 7 of #1 opened in <ms>, tax <ms> <MiB>, <n> of 20 open, <MiB> locked` |
| **W6a** loads pass | the pass recorded for private candidates with `partial = 1, storing = 0`; the whole and sample bits; raced whole in BLENDED's high half; the sample rule; the once-a-second settle | store.rs:171, 288, 322-336, 474, 777; host.rs:9155 | `a_title_byte_is_counted_once`; `title_memory_is_byte_identical_with_the_pass_on`; `a_lagging_block_is_not_a_card_sample`; `the_first_declaration_after_a_settle_is_a_card_sample`; `raced_whole_and_blended_do_not_mix` | `loads: ... samples <n> blend 0 raced 0, pass <ms>, settles <n> avg <ms>` |
| **W6b** CPU judge | per-block sums from the CPU landing (other-bytes, whole-other, straddle, L); the cross-check on samples; the per-block bar and the blocks file | land.rs:762-792; inplace_land.rs:1863-1890; `own.rs` | `a_title_byte_between_take_and_landing_is_counted_on_its_block`; `the_card_count_never_exceeds_the_cpu_count_on_a_sample`; `a_block_is_leasable_only_with_100_clean_landings` | `loads: blocks <n> leasable <n> ..., other 0, whole-other 0, straddle 0` |

**Gate G-B, before W7a:** run 2 (`loads`, W6b's exe) passes the run bar of (c), every count of the refute's list 1-7 is on the line, and the settle's and the opens' costs are known.

| Stage | Adds | Files | Tests that fail without it | Line |
|---|---|---|---|---|
| **W7a** CPU-side gates | as section 9, plus `Lease::is_card` for copies that are not holders | shadow.rs rows of section 5 | the canary test of R3-2 over every row; `a_non_holder_copy_asks_the_lease` | `gates: would cut refresh <n> merge <n> dirty <n>` |
| **W7b** pull | as section 9 | new `pull.rs`; host.rs:8763-8784 | R3-1e tests 1-6 on a private `Title` | `pull: would list <pages>` |
| **W7c** store notes (new) | `watch::stored`, `Shadow::stored`, the call in `relay_card_back`, "stored but not noted". At `loads` it runs dry: it counts what it would note and checks its place | watch.rs:3386-3442; shadow.rs:7444; host.rs:9422-9426 | `the_holder_does_not_snapshot_its_own_stores`; `a_title_write_before_the_note_is_still_pulled`; `the_note_is_made_before_the_ranges_are_let_go` | `notes: would note <pieces> <pages>` |
| **W8a** settle and hand-back | the settle form, the entry settle, the dropped ticket's undo, list (b) step 7, pins | `own.rs`; host.rs:9329, 10480 | `a_decommit_elsewhere_keeps_every_queued_store`; `a_bar_hands_every_card_block_back_before_the_call_goes_on`; `a_dropped_ticket_undoes_its_flips`; `one_entry_settle_lets_a_hot_block_flip`; `a_block_with_a_cpu_landing_in_the_air_does_not_flip` | `settles: entry <n> bar 0 demoted 0 exit 0, hand-back <ms>` |
| **W8b** `store` | flips behind every condition of list (a) steps 1-6, the follow's list in hand, stores on, the relay skipping leased pieces, CPUW, the in-run judge, S6-S11 | host.rs:8780, 9155, 9543-9606, 9754-9763; `own.rs` | `a_reader_copy_over_a_leased_block_reads_the_stores_in_the_next_submission`; `a_host_texture_over_a_leased_block_is_refreshed_after_the_fence`; `the_title_reads_the_stores_once_the_fence_is_told`; `a_leased_piece_is_never_fetched`; `no_list_no_flip`; `a_block_with_a_late_write_never_flips`; `a_block_with_fewer_than_n_clean_landings_does_not_flip`; `a_sampled_dword_is_stored_whole_and_counted`; `no_flip_past_the_pool_cap` | the frame line of section 8, plus `noted`, `flips held`, `CPUW blocks`, `sampled` |
| **W8c** fault tests (new) | test hooks only, no shipped behaviour: each S10 counter is made to fire once (a forced stale slot, a note left out, a relay write into a card block, a twin made stale under a lease, a release of a pinned slot) | tests | `every_stop_counter_fires_when_its_fault_is_injected`: one case per invariant of (e) | none |

After W8c: the independent refute of the built code, against list (e); then run 3 (picture), then the paired A/B.

### (e) Invariants the built code must keep

| Name | One line |
|---|---|
| OFF-IS-TODAY | at `0`, and at `count` for anything the title can meet: no new export, no hook, no thread, same declares, same bytes |
| ONE-FEED | a registry entry comes only from a null-base, committed, non-default `XMemVirtualAlloc`; no two serials cover a byte |
| CLASS-ONLY-WORSENS | a block's writer class, CPUW, undeclared-change and straddle marks never improve in a run |
| W4A-PROVEN | W4A only from index-addressed dword stores with proven multiples of 4, or our aligned byte copies; the class is per program |
| JUDGED-THIS-RUN | no flip without 100 clean CPU landings of that block in this run |
| FLIP-NEEDS-NO-PENDING-CPU | a flip only when `cpu_until <= consumed`; never past lease.rs:454 |
| FLIP-NEEDS-LIST | a flip only with the follow's list in hand; a follow lost after a flip is `fail()` |
| WHOLE-OR-NOTHING | at `store` a dword is stored whole or not at all: no merge, no load except the sample's count |
| NO-CPU-TOUCH | no CPU path reads or writes the CPU side of a card block; non-holders ask the lease |
| NO-RELAY-WRITE | no relay CPU write into title memory of a card block |
| NOTE-AT-FENCE | every stored piece is noted after its fence and before its flight's ranges are let go |
| HOLDER-STAMP-GUARDED | the holder's stamp moves only if it was at or above the block's last write before the note |
| PULL-FROM-TAKE | the pull's snapshot is taken at the take, F read first; a dword stored by a pass newer than F is not pulled |
| TWIN-NEVER-STALE-UNDER-LEASE | the twin piece of a card block is never marked stale or refilled whole |
| NO-STALE-RELEASE | a slot of a live allocation is released only unpinned and with `consumed ≥ A` |
| BAR-BEFORE-FORWARD | no backing-changing call is forwarded with an open part or an opening mark over its range |
| OPEN-UNDER-MARK | a part is opened only under an opening mark and bound only to a live, unbarred serial |
| NEVER-REOPEN | a part is opened once; a barred allocation opens nothing again |
| NO-WAIT-UNDER-LOCK | OWN, the lease mutex, `merging`, QUEUE_ORDER are never held across a wait, an open or a card call |
| TICKET-ALWAYS-CLOSED | every plan number is closed, done or dropped, on every path |
| NO-87-OF-OURS | error 87 reaches the title only with our table empty over the range |
| FAIL-CLOSED | device loss or a lost store ends the run; a leased piece is never landed by the CPU afterwards |
| NO-STORE-IN-CHECKS | the open check and the probe never store into title memory |
| UNCACHED-NEVER | no block with an uncached byte is a candidate |

### What I could not settle from code or kit

1. **How much is W4G.** The kit gives the raw-address and typed stores a byte offset and no alignment rule; that raw-buffer offsets are multiples of 4 is a compiler convention. If run 1 shows most of the 15.1 MB written with register byte offsets, the proven class reaches little and leasing W4G needs the user's say on a measured licence (straddle 0, other-bytes 0 over a run). I did not read this title's shaders.
2. **Whether every relay-ordered CPU write's target is known at the take.** The read-backs are in the lists' deferred data (S/host.rs:8266-8275) and the late writes come with the flight (10255-10263); I did not trace that both exist before `card_take`, nor that a flight and its `Late::Write` items always land in one relay batch. The relay's `is_card` check is the net.
3. **Twin staleness under a lease.** `mark_stale` runs on plans that return early (S/host.rs:8769, 8775) and `follow_failed` sets `twin.whole`. I did not walk whether either can touch the twin piece of a card block (a placed copy or card step into it in a plan with nothing else). The invariant is stated and W8c injects it; the walk belongs to W8a's builder.
4. **`registry::lookup`.** I read `host_override` and its call; not the registry's own code, nor how DLLs the title loads get their imports bound. The W4a test decides.
5. **Calls that pass xmem entirely** (the NT calls, another DLL's own frees). A real import-table parse is still owed (section 7). With a part open Windows refuses them with 87: visible to the title, no corruption.
6. **A title thread that the queue depends on.** If the freeing thread is one a queued memory-value wait needs (S/host.rs:3767-3777), steps 5-7 of (b) never end. Not excludable by design; the ERROR line shows it.
7. **Costs:** the settle at `loads`, an open with pages paged out, whether `place_part` takes a lock the prep thread needs, and the hand-back of all card blocks at a bar. All are printed; none is measured.
8. **The G1 counters' present state** in the count build (`checks.rs`): not read; W3 confirms or adds them.
9. **The CPU judge's false alarms.** A title write between the copy's last refresh and the take, in the other bytes of a partly changed dword, would count as other-bytes without being a race. I believe the take's refresh covers declared ranges; not walked. A false alarm only keeps a block on the copy.
10. **Kit, write-combined memory:** that it carries no word or line rule is the refute's reading of the graphics memory overview; I re-opened only the intrinsics page.
11. **How many settles a block needs** when most of its plans carry an out-of-scope piece (it never finds `cpu_until <= consumed`). `flips_refused` shows it; the 5 s repeat is a guess.
12. **One queue.** The pull's F and list (a) step 7 need every list of a plan on one queue in order. The refute cites S/host.rs:280 for it; that line is the struct of a second queue used to wait for new memory (`Aside`), and the relay's fetch has a copy queue of its own. I saw the follow go to `host.queue` and did not prove that no plan list goes elsewhere. W7b's builder must, before the pull is trusted.
13. Line numbers are S/ at 4d6f7d2d8. W0's branch moves them.

---

## CHECK OF REVISION 2 (independent)

Read only (2026-12-01). I wrote neither the design, the refute nor the revision. No code edit, no cargo, no game, no git change, no post; nothing above this heading was changed. Code read in S/ at 4d6f7d2d8 (store worktree), C/ at 46232823d; graph first where it held the symbol, the zero-copy code read directly. Kit: only what MINE2 and the refute cite; nothing copied. Labels as in the header. Line numbers are S/ unless marked.

### Verdict: W4-W8b MAY START WITH CHANGES, in two bands

- **W4a, W4b, W5a, W5b, W6a may start** (they store nothing into title memory) with N5, N7 and the two additions named under P1-4. W6b may start only with N1's judge fix, because W6b is the judge.
- **W7a, W7b, W7c, W8a, W8b, W8c MUST NOT START** until the text answers N1 (the judge does not see the race it is meant to judge) and N3 (two holders of one block are both stamped). N2 and N4 must be answered before W8b. N1 and N3 are paths to a lost or stale byte that no counter in the revision reports with certainty.
- Nothing of the revision stores into title memory before W8b, so W4a-W6a are safe to build while this is answered.

### The refute's findings, one by one

| Id | State | Code line that proves the step, or what is missing |
|---|---|---|
| P0-1 journal | **PARTLY** | Place is right and buildable: `relay_card_back` calls `land.fenced()` for every plan first (host.rs:9422-9426, read), the ranges are let go at 9863-9867, `card_done` is 9885. `landed_beside` (watch.rs:3403) notes after the bytes are in and takes a number from `next_asking()` (3473-3491), so a copy that read earlier has a lower stamp and takes the block again. `sres::STORED` is word 12 of the mirror that `record_store` copies after the close (store.rs `CopyBufferRegion(... MIRROR_AT ...)`), so the relay can read it after the fence. **Missing:** one-copy-alone rule for the stamp (N3); the `late = false` path (N4) |
| P0-2 close | **PARTLY** | Order is right: pinned slots are refused (slots.rs:262-265), `release` keeps a slot until `reclaim(done)` (284-302). `OWN → slots → lease` is buildable. **Missing:** `Lease::begin` must happen before (or inside) the OWN section that looks the slots up (N5) |
| P0-3 gate | **OPEN** | The per-block CPU judge (land.rs:762-792, `partial_at` inplace_land.rs:1863) compares title memory with the copy's CPU side, and a later take's merge changes that CPU side before the landing (N1). In steady state it does not see the race |
| P1-4 open/bar | CLOSED, two small additions | Mark under OWN, bind after re-check, hook waits for it: buildable (`place_part`, inplace.rs:120-131, takes no lock of ours; `Slots::bind`, slots.rs:466, is under the slots mutex). Additions: the mark must be cleared by a drop guard on every exit of the open (error, device removed, panic), else the hook waits forever; the retry in list (b) step 11 must sleep and print, not spin |
| P1-5 free paths | **CLOSED** | `registry::lookup` (victory-hle registry.rs:56-64) filters the modules that serve the DLL and takes the first export of that name; the import resolver (lib.rs:68) and the title's `GetProcAddress` (`host_override`, kernel.rs:186-199) both go through it, and no module exports `VirtualAlloc`, `VirtualAllocEx`, `VirtualFreeEx`, `VirtualProtect` or `VirtualProtectEx` today. So five exports in the xmem module are found by import and by name; `own::forwarding` at the sites is buildable |
| P1-6 follow | **PARTLY** | The list in hand: `work.sync.pop()` is in `CARD_WORK` (host.rs:8988 under the lock taken at 8827), which the sender holds for its whole record (`card_record`, split_send). `card_take` says it must not take that lock (8771-8773). So the take cannot pop from that pool as written: it needs a pool with its own mutex, filled by `card_done`. And the `fail()` rule covers only a plan that flipped: N2 |
| P1-7 flip rule, entry settle | **CLOSED** | `State::Cpu if !group.cpu && e.cpu_until <= self.consumed` is lease.rs:454; `flips_refused` 262; the place is `submit` before `card_take`, beside today's `relay_wait` (10480-10491): a stall there, not in the take |
| P1-8 relay-ordered CPU writes | **PARTLY** | Order in code: read-backs 9883, `card_done` 9885, `Late::Write` 9899-9901, as said. The net (`is_card` before each such write) is buildable and safe (it stops the run). **Missing:** that every target is known at the take (the revision says so itself, "not settled" 2) |
| P1-9 width, W4G | **CLOSED in text** | Formats and typed stores are as said (victory-shader emit/lower.rs:12716-12717, 13062-13064; raw offset built from VGPR + SGPR + immediate, 12770-12786). `stores()` (pipeline.rs:670-690) sees name and encoding only; W2 must add operand fields. Provable by W2's own tests |
| P1-10 one key | **CLOSED** | `title_memory_allocated` is called for every successful non-placeholder call (xmem.rs:230-232), base or not; only `base.is_null()` feeds `own::reserved` |
| P1-11 G1 | CLOSED in text | `listed_by_cpu` (inplace_land.rs:1271) exists; the counters' present state is not read ("not settled" 8) |
| P2 items | CLOSED in text | wrapper binding verified above; `raced whole` in the high half of BLENDED is free (store.rs:141-146: words 12-15, piece ≤ 16,384 dwords) |
| Count 7 ("one queue") | **CLOSED** | Every plan list goes to `host.queue`: sync list 9179/9278, follow inplace_land.rs:1760, published lists 10358/10389/10393, late 11446/11450, sync submission 11510. The other queues run no plan list: Aside (349), the relay's copy queue (9371, 9683: fetches only), `awake.rs` 138 (its own compute lists), the start-up touch copies (1381). Checked by call site, read at the places named; I did not run it. F is a prefix |

### New findings

**N1 (P0). The CPU judge is blind to the race at steady state, so `loads` can certify a block that loses title bytes at `store`.**
- MEASURED (code). `land_card` compares the fetched card bytes `now` with `held` = the copy's CPU side (`self.data`, shadow.rs:7276 ff., the call of `land::piece`), and skips runs that were sent after the fetch (`skip` = dirty runs + `sent.near(..)`). The judge (`partial_at`, inplace_land.rs:1863) counts a partly changed dword as `other` only if title memory's other bytes differ from that same CPU side.
- MEASURED (code). A later take changes that CPU side: `stale_under_flights` (host.rs:4963-4974) calls `merge_under_writes` (shadow.rs:5881) for every refreshed range the title wrote while flights declare it, and `merge_page_under_writes` (6110) writes the title's changed bytes into `held` = `self.data` **and** into the dirty runs. In the census regime (100+ lists in the air, `late_exact`), every later submission that refreshes the block does this before the earlier flight lands.
- Timeline (one dword d of block X, copy C):
  1. Plan m is taken; K will write byte 0 of d (d partly changed by value). The title's CPU then writes byte 3 of d, v.
  2. Plan m+1 is taken and refreshes X (C is read by a later dispatch). `merge_under_writes` puts v into C's CPU side and into the dirty runs.
  3. Plan m lands at `loads`: `held` already holds v, so byte 3 equals title memory; the judge records "kept", other 0. After 100 such landings, with or without this event, X is leasable.
  4. At `store`, X is the card's. The title writes v between m's take and m's pass, exactly as before. Plan m's pass stores d whole: byte 3 becomes the old value. Title memory loses v for good; the take of m+1 snapshots what is there.
  5. Nothing counts it with certainty: the sample sees 1 candidate in 64, the pull's `deferred` may rise and then clear once the overwritten byte equals the twin.
- The card samples do not close it: they run right after a settle, where the take-to-pass window is about a millisecond, not the steady window. "Card count at or below CPU count, every sample" then also fires falsely when a race did happen (card 1, CPU 0 because the merge hid it), which is at least a stop.
- The judge is right only when no later submission refreshes the block between the title's write and the landing. Blocks that every frame both reads and writes are exactly the ones that are refreshed.
- Required: do not let `store` overwrite a dword the judge cannot see. The safe form is a **conditional store**: for every dword a pass would store in a leased block, load the title's dword first (the load already exists in the partial branch, store.rs:326-336); if it is not the twin's dword, do not store it, do not move the twin for it, count `raced skipped`, and let the pull take the title's bytes next plan. The remaining window is the load-to-store of one shader invocation, which is the console's own race (GUESS). Sampling 1 in 64 is only a later economy, after runs with the check on every dword show 0. And a test that merges first: `a_title_byte_merged_by_a_later_take_is_still_judged` (two plans, the refresh between them; the judge must count it). Without it W6b cannot certify anything.

**N2 (P1; a P0 as soon as N1's conditional store exists). The invariant TWIN-NEVER-STALE-UNDER-LEASE has no code behind it.**
- MEASURED (code). `Twin.whole` is per copy (inplace_land.rs:831-843): a whole refill copies the copy's whole card side over the twin, card blocks included (1463-1470). `follow_failed` (1102-1110) sets it on **every** copy of a plan's follow list. The revision (P1-6 item 3) makes that `fail()` only in a plan that flipped. A plan that flips nothing but sends to another block of the same copy (its dirty runs make the follow list) is not a `fail()`.
- Timeline, with N1's fix (which leaves raced dwords unstored): block X of copy A is the card's; plan m skips dword d (raced), so card and twin differ there; plan m+1 sends dirty runs of block Y of A and its follow list cannot be recorded, so `whole` is set on A; plan m+2 refills A's twin from the card side, X included; the twin now equals the card at d, the pass finds no change, and d's card value is never stored. The relay skips the block. Title memory never gets it; nothing counts it.
- Without N1's fix a card block holds no unstored change by design, so the refill is harmless. The revision states the invariant (its item 4) and injects it in W8c, but no stage changes `follow_failed` or `whole` to consult the lease.
- Required, in W8a's list: at `store`, `whole` is never set on a copy that holds a card block (the failed follow is `fail()` whatever flipped), and `mark_stale` / `mark_off` (985-994, 998 on) refuse pieces of card blocks. The dropped-ticket undo (R3-3) may then mark stale only blocks that go back to the CPU.

**N3 (P0). Two holders of one block: both stamps move to the note, and one of them is left stale.**
- MEASURED (code). `Notes::flush` (land.rs:649-676) moves a stamp only when **one copy alone** landed in the block. The revision's `Shadow::stored` is modelled on `landed_ahead` (shadow.rs:7444), which has no such test, and the revision says "the holder's stamp", not "the only holder".
- Timeline. Copies A and B both hold X (two buffers whose ranges meet in a 64 KiB block; `Lease` allows several holders, lease.rs:279, `join`). In one plan A stores d1, B stores d2. The note takes one number N; `before` is lower for both, so A's and B's stamps both become N. A's card side does not have d2 and B's does not have d1 (only their own stores). Submission m+1 reads d2 through A: A is "up to date" at N, so nothing refreshes it. A shader reads the old d2, with no counter. On the console it reads the new one.
- Required: keep `Notes::flush`'s rule: stamp a holder only if its candidate is the only one that stored into that block in the note; else leave both and let the pull list the pages. Simplest for the first stages: a block with two holders in one plan does not flip, and a block with a second holder over it is not stamped. Test: `two_copies_storing_in_one_block_are_both_pulled`.

**N4 (P1). Submissions that are not sent ahead (`late = false`) bypass the relay.**
- MEASURED (code). In relay mode `Host::execute` (host.rs:10138) and `execute_sync_internal` (10150) call `submit(.., late = false, ..)`; `flown` is then false, and the plan is landed by `card_back` and closed by `card_done` on the calling thread (11602, 11607), not by `relay_card_back`. So a leased piece of such a plan is neither skipped (the skip is in the relay's gather) nor noted (the note is in the relay), and `card_back` would fetch and land it on the CPU against a CPU side that is frozen.
- Required: at `store`, a plan with `!late` declares `Want::Cpu` for every in-scope block (settle and hand back first), or it is refused with `fail()`; a counter for "leased piece in a synchronous plan" must stay 0. (Whether our own synchronous lists ever declare writes into slot 1 was not checked: GUESS that they do not. The rule makes it not matter.)

**N5 (P1). `Lease::begin` before the slot lookup.**
- List (b) step 3 reads `A = newest()` under OWN after the bar; the hook then waits only for plans up to A. If a take looks its slots up under OWN (before the bar) and calls `begin` only afterwards, then `A` does not cover it: the take records a slot under a ticket A+1, the hook sees `consumed ≥ A`, releases the slot, and the pass of A+1 finds it stale and stores nothing, a loss the revision calls P0-2. Required, one sentence: `begin` runs before the OWN section that looks up slots (or inside it), and the take re-checks the bar in that section. Test: `a_take_that_begins_after_the_bar_names_no_slot` and its mirror, `a_take_that_begins_before_the_bar_is_waited_for`.

**N7 (P1). Where a take waits.**
- MEASURED (code). `Lease::take` returns `Wait` (lease.rs:422-428, 148-172 for the meaning), and the design calls it at the end of `card_take`, after `send::take` and before `drop(order)`: with the relay the queue's order (`QUEUE_ORDER`, host.rs:8740) is still held there. The relay takes the same lock for its fetch (9694, and 9624/9648 when there is nothing to fetch) unless the fetch runs on the copy queue.
- Timeline without the copy-queue fetch (`RELAY_FETCH_COPY` = 2): take m+1 holds QUEUE_ORDER and waits for `consumed` to reach plan p; the relay's fetch for p needs QUEUE_ORDER; `consumed` never moves. The take never returns. (With `split_send` the copy queue is required, so the cycle is not there today, but the design must not rest on it.)
- R3 already says it: the residual wait comes before `card_gather`, holding only the submission lock (R3-0 item 8, R3-4). Revision (a) step 9 and (b) step 6 say "gets `Wait`" and "wait for step 7" without saying where. Required: the text says the plan's blocks are scanned and any needed wait and hand-back is done before `card_gather` (the bar, the writer class, the out-of-scope pieces and the relay-ordered targets are all known at that point: `declared_writes` and `written`, host.rs:11318-11323); a `Wait` returned by the take itself is `fail()` at `store`, and a counter (`waits at the take`) must stay 0. This is in W8a's list.

**N6 (P1). Two smaller rules of the text do not hold as written.**
- `title_wrote_in` for a card block answers Unknown, and `from_writers_checked` treats that as stale: the reader waits for the writers' flights (`PlanHolds::Stale` → `Wait(TitleWrote)`, host.rs:5646, 10805-10850); it is not "filled from the writer on the card". That is correct but a stall per reader; the rate must be counted, and the sentence corrected.
- The hook's unbounded wait is a hang, not corruption: the ERROR line should also say whether the queue stands at a memory-value wait, and which plan is oldest. I ask for a time limit of a chosen length (say 30 s) after which it calls `fail()`, rather than a freeze of unknown length.

### Attacks on the new mechanisms that failed

- **Notes against the release of the ranges:** the note is made at the top of `relay_card_back`, before any fetch, and the ranges go at 9863-9867, so a refresh that finds the ranges held still goes through the card (writer) path and one that finds them released sees the note. A refresh that reads between the GPU store and the note has a number below the note's and takes the block again. I found no window.
- **Notes against the next submission's refresh:** the stamp rule (`before`) covers a title write that was named before the note; the note's number is above every asking made before it. What remains is N3 (several holders) and the copies that are not refreshed through the journal at all, if any exist (not enumerated).
- **Deadlock of the close:** the hook holds no lock while it waits; the relay needs none of the hook's locks; the sender's waits (`sender_wait`, host.rs:10337) hold no lock the relay wants; a take that must wait waits for `card_until` of an earlier plan, or for the hook's own settle (`barred`, lease.rs:422), which needs nothing from the take if the take holds no lock (N7). The one cycle I could not exclude is the memory-value wait (host.rs:3767-3777: a queue that stands for a value the blocked thread would write), which the revision states itself.
- **A placed copy with no other work, marking the twin of a card block stale on an early return (host.rs:8769):** not reachable through placed copies or card steps. Both declare their destination (`gpu_writes`, place.rs:447, card_steps.rs:1755), so that submission has a plan. And a copy shaders ever wrote is refused as a from-writers target (`shadow.written()`, host.rs:10756, 5698).
- **`GetProcAddress` past the hook:** it resolves through the same registry (above), so a name lookup and an import reach the same export.

### Conditions for switching `store` on in a game for the first time

1. Built and tested: W4a-W8c plus the fixes N1 (conditional store: load, compare with the twin, skip and count), N2, N3 (one holder per block, or the one-copy-alone stamp), N4, N5, N7, and the pull and note tests named above and in the revision. Independent refute of the built code (Fable), against list (e) with N1-N5 and N7 added.
2. Run 1 (`count`) passes G-A as written (W4A ≥ 50 % of put bytes, G1 0, kinds of CPU writes named, other readers counted).
3. Run 2 (`loads`) passes G-B as written, **plus** the merge test above passes, **plus** "raced skipped" of the dry conditional check is 0 over 10^9 judged dwords of W4A blocks. A block with any raced dword is out for the run.
4. The first `store` run uses no sampling: every dword of every leased block is loaded and compared, `raced skipped` is on the frame line, and any value above 0 ends the run by STOP-RUN (and the block's bytes are given back by a settle). One holder per block only; lists in the air at 32; eyes on: the opening scene, the shop front, a drive and a scene change; at most 10 minutes; the picture is judged by the user as it runs.
5. Stop lines of the run: any of `stored but not noted`, `stale stores`, `pinned releases refused`, `relay CPU write into a card block`, `twin refilled under a lease`, `two holders of one block`, `leased piece in a synchronous plan`, `raced skipped`, `error 87 returned (ours)`, `opens thrown away` without a printed cause, an ERROR line from the hook's wait.
6. Only after that run is clean for its whole route, an A/B pair of two launches each (`0` against `store`); the sample rate is lowered only after three such clean runs.
7. `fail()` stays the answer to a lost store or a device loss, as today; never a CPU landing of a leased piece afterwards.

### What I did not check

- Whether the title's own lists ever take the synchronous path (N4's GUESS); the sync lists of ours and the diagnostics paths.
- Whether two holders of one block in one plan occur in this title (N3 is a hole of the rule, not a measurement).
- The dropped-ticket undo (R3-3) end to end.
- Whether other copies that never go through the journal (GPU-only sources, if any) read leased bytes.
- The kit again: I relied on MINE2's and the refute's readings; I did not re-open the kit. So "the console's own race" in N1 is a GUESS, and so is any claim of mine about what the console promises.
- N1-N5 and N7 are read from code, not run: no test and no card test was made. N1 rests on four pieces of code I read (land_card, merge_under_writes, merge_page_under_writes, partial_at) and on `late_exact` being on in the run; a rig test is the proof.

## REVISION 3 (MAX, 2026-12-01 04:25): store kinds after the count run and the card tests

Paper only. No code, build or run. Labels: KIT / MEASURED (our run or card test; one RTX 5080, one driver) / CODE (read) / DESIGN / GUESS. This section answers the CHECK's N1-N7 and changes what may be stored. It does not replace REVISION 2 where it does not say so. Kit 10.0.26100.9661; its answer on buffer alignment mode and on mixed byte writes to one dword was looked for (kit graph, headers, docs text search) and not found.

### R3-0. What is new

| Fact | Source |
|---|---|
| Put by the CPU landing in the private heap, 2.5 min, opening scene, 32 lists: W4A 17.2 %, W4G 80.4 %, narrow 0.6 %, unknown 1.8 %; about 2.36 M whole-changed and 1.11 M partly changed dwords a frame | MEASURED, run 20261201-035507 |
| "Other bytes changed by the title" 0 over the run; G1 eq-but-changed 0 of 190 checked (1,745 over the cap); listed mismatch 0; undeclared change 0 | MEASURED, same run; the cap leaves the G1 figure weak |
| A typed R8_UINT store writes exactly one byte: 18 cases x 1e9 CPU stores, 0 undone (4.50 billion looked at), 0 card bytes missing, 0 wrong | MEASURED, max/byte-store 8623ecfd2 |
| A 4-byte raw store at an unaligned address writes the whole dword at (address & ~3); loads too; through our translator the same | MEASURED, max/byte-store 0e3bb85b5 (agent's report, not re-run by MAX) |
| Lone stores cost 4.84 ms per 256 k (same as masked 16-bit) in the one-byte-per-dword pattern | MEASURED |
| `unaligned neighbours` (the straddle mark) fires at 1.4e-4 of partly changed dwords for W4A (proven aligned) and 2.2e-4 for W4G: a value heuristic, mostly false for both | MEASURED + CODE own_count.rs:663 |
| AMD's public guide 8.1.7: dword-or-larger non-formatted stores ignore the two low address bits unless the alignment mode is UNALIGNED | EXA (public document); the console's mode is unknown |

### R3-1. What is stored, per changed dword

`m` = the bytes of the dword the pass would change (card against twin).

| Class of the block | m = 4 bytes | m = 2-3 bytes or 1 | Why |
|---|---|---|---|
| W4A, W4G | whole dword, plain store | whole dword, **conditional** (R3-2) | every host store of these programs is a whole aligned dword (MEASURED), so the bytes whose value did not change were stored too, the same as today's eager landing writes them |
| W4U, narrow, unknown | whole dword if m = 4, else one 16-bit masked store per whole half changed and one typed byte store per lone byte | nothing is written that the card did not change |
| blocks with CPUW marks (our own CPU writes) | not leased (as before) | exact bytes cannot help: our own CPU write and the card's store race outside the rules |

W4G is treated as W4A **on this host only**: an instruction that is not a raw dword store at a register offset keeps its class. A block written by W4G at a view that does not start on 4 bytes is W4U already. If the console ran in UNALIGNED mode, today's eager path is already wrong for such a program, and storing the whole dword is no worse. That needs the user's sign-off (gate G-A); it is not a proof.

### R3-2. Answer to N1: the conditional store

For each partly changed dword that would be stored whole, the pass loads the title's dword `t` first and compares the bytes not in `m` with the twin's `w`.

- If they are equal: store the whole dword. The bytes not in `m` are rewritten with the value they have.
- If not: store only the bytes in `m` (byte stores, R3-1 rows for narrow), count `raced skipped whole`, leave the twin unchanged for the dword, let the pull take it.
- W4U, narrow and unknown never need the condition: their bytes not in `m` are never written.
- The condition does not move between load and store: the remaining window is load to store inside one shader (GUESS: no wider than the console's own unsynchronised write). A dword the title writes later than the store is the console's own race and the card's byte stands only for the bytes it wrote.
- The load reads title memory from the card over the bus in the number of partly changed dwords (1.1 M a frame). **Cost unmeasured**; the pass must be timed with the loads before any build above W6a.
- The judge of REVISION 2 (c) keeps counting; the "merge test" of N1 stays required: `a_title_byte_merged_by_a_later_take_is_still_judged`.

### R3-3. Answer to N3: two holders

A block held by two copies in one plan is **not flipped** in the first version. The lease records the holder copy per block (REVISION 2 has `holder` in the count). A second holder in a plan sets `mark::SECOND` for the run and keeps the block on today's path. Counter `two holders` printed. Later, stamping needs one-copy-alone as `Notes::flush` has it.

### R3-4. Answers to N2, N4, N5, N6, N7

- N2: at `store` a failed follow is `fail()` whatever flipped; `mark_stale` and `mark_off` refuse pieces of card blocks. Test: `a_failed_follow_at_store_fails`.
- N4: a `late = false` plan that declares writes into the leased allocation settles and hands back first (`Want::Cpu`), counter `late=false into lease` must be 0.
- N5: `Lease::begin` is taken before or inside the OWN section and a bar re-check follows it. Both named tests of N5 stand.
- N6: the reader of a card block counts its stall; the hook's wait names the oldest plan in the ERROR line and calls `fail()` after 30 s.
- N7: the scan runs before `card_gather`; a `Wait` from the take at `store` is `fail()`.

### R3-5. Eligibility

A block may be leased if: class W4A or W4G (or any, for the exact-byte path, but that is not in the first version); no CPUW, OTHER, ADDRESS or UNDECLARED mark; one holder; both ends on a dword. **STRADDLE no longer keeps W4A or W4G out** (a false alarm by R3-0); it is counted and stays a kept-out mark for narrow and unknown.

### R3-6. Before any of it is built: one more count (run 1b)

The count build gets three more numbers, nothing else:
1. **MB a frame put into leasable blocks** under (A) the old rule, (B) W4A + W4G without the straddle mark, (C) the same with CPUW allowed, so the size of the gap is known. Today: 62 leasable of 1,272 put-into blocks.
2. **Lone, half and whole changed bytes** a frame (the counters exist: `changed [whole, half, lone]` in `Landing::landed`), by class.
3. **Partly changed dwords whose other bytes differ from title memory at the landing** by class (the R3-2 skip rate) with the G1 cap raised to 2,000 a frame so the check is not weak.

Bar to go on: (B) at least 7 MB a frame put into leasable blocks.

### R3-7. Open for the refuters

- R3-1 rests on two card tests and one count run in one scene. A drive and a scene change are owed.
- Does the conditional load of R3-2 pay for itself? If the loads cost more than the saving, whole stores are the only cheap path and N1 has no other answer.
- Is the byte-exact store exact when the typed view covers the whole allocation and not the window tested?
- A reader of a leased block that is a card copy: does it see the store before the fence? (REVISION 2 R3-1a covers pulls only.)
- What happens if a program writes W4G here and narrow somewhere in the same block in the same plan (class only gets worse per block)?
- The bottom of REVISION 2's "Not settled" list still stands.

## REVISION 3 CHECK 1 (independent, Sonnet, contract and data loss, 04:3x): VERDICT BUILD THE COUNT (R3-6) ONLY
P1-1 skipped-dword phantom store: twin must move per byte for exactly the bytes stored, a raced byte keeps its twin value, the pull moves the twin in the same GPU step; test a_skipped_dword_is_not_restored_by_the_next_plan. P1-2 R3-6 item 3 reads low: partial_at compares with the CPU side that merge_under_writes already changed; count title bytes merged into partly changed dwords of W4A / W4G blocks at merge_under_writes, against take-time bytes; the named merge test goes into the count build. P1-3 conditional load may read a stale cached title dword: load must be coherent / bypass, planted-race test must count 1; cost bar for the loads at W6a. P1-4 second holder of an already flipped block: demote (settle, bar, SECOND) and a stop line, not only refuse a flip. P2: straddle stays counted as an alarm only; pulled-dword one-plan staleness counted; R3-0's 0e3bb85b5 not re-run by MAX; sign-off must say W4G is not a contract fact. Tried and held: whole store, conditional equal case, exact-byte path, two programs in one copy, narrow writer on a flipped block, depth / format stores.

## REVISION 3 CHECK 2 (independent, Sonnet, cost and evidence, 04:3x): VERDICT BUILD THE COUNT (R3-6) ONLY, WITH CHANGES
- P0-1: R3-2's load, compare, whole store has the same shape as the masked CAS pass that MAX-WAVE1-CHECK measured undoing 85 k-107 k CPU stores a run. Needed before anything above W6a: a card race of load + compare + whole store against a CPU thread storing the other bytes of the same dwords, in watched write-combined memory, WITH A POSITIVE CONTROL (the old CAS pass) that must fail.
- P1-2: bytes.rs has no positive control; counts all CPU stores, not those near a GPU store (the evidence is the number of rounds); 1 sweep in 4 checked; Var::Plain / PlainWc only, the real heap is Var::HostWc (watched); 4 MiB races only; no non-zero heap offset, no structured buffers.
- P1-3: the unaligned test asserts only aligned rows and prints the others; one card, one driver; an AMD card is needed before "W4G = W4A" is more than this host.
- P1-4: a typed R8 view is limited to 2^27 elements = 128 MiB (EXA), so many windowed views are needed; only the tail window was tested.
- P1-5: straddle rates (1.37e-4 W4A, 2.18e-4 W4G) show noise, not that W4G has none; the code + card test is the stronger argument. Dropping it as a gate is right for that reason.
- P1-6 / P2: R3-0 used the last line's dwords; run mean 2.17 M whole, 0.88 M partly (median 2.25 M / 1.12 M); put = 4 B x changed dwords = 12.76 MB; the 0.44 ms per 8 MiB was not like for like (cached, all changed; 0.66 ms sparse); the 20 ms byte-store figure was for byte rows only.
- R3-6: print in ms, not MB: landing wall time per class and per leasable set (A/B/C); changed-dword runs and isolated dwords; blocks carrying only STRADDLE; per-program straddle; a time series. Bar in ms: (leasable landing time) minus (pass + loads, 1-4 ms) at least 3 ms.
- Timing test to write: max_card_timing_8mib over HostWc and 459 pieces: whole stores only / plus loads / plus loads with a CPU writer.

## REVISION 3, R3-8: the contract map (MAX, 04:40; own words; docs/contracts ids, kit 10.0.26100.9661; every row is a claim for the next refuter)

| Contract rule | What the design does | Standing |
|---|---|---|
| LD-A1 (one copy; a GPU store changes the title's bytes in place, bytes it never stores keep what the CPU left) | stores only bytes the card changed, or whole dwords where LD-A13 names the dword | kept for the stores of W4A / W4G programs if LD-A13 applies; not for a byte the GPU never named |
| LD-A13 (the raw store writes 1 to 4 whole 32-bit words; its address is not stated to be aligned) | whole-dword store for W4A and W4G blocks | the GPU **names the dword**, so all four bytes are GPU bytes by contract. The unproven part is the address: W4A from the code; W4G from the card test (our host) only. The console's alignment mode is SILENT |
| LD-A14 (SILENT: which bytes writers narrower than a dword change besides those they name) | narrow / unknown never whole; exact-byte path for later, not in version 1 | no promise to keep; the exact-byte test shows our host only |
| LD-A15 (SILENT: CPU and GPU store in the same byte or the same dword while the work is in flight, write-combined memory) | whole store with the conditional check (R3-2), or none | **a title write into the same dword while the GPU's store of that dword is in flight is SILENT on the console, so either outcome is allowed by the contract.** Today's eager path keeps the title's byte (title-wins is our DESIGN rule). Dropping the check would keep LD-A13 and LD-A15 but change a design choice |
| LD-A2, LD-A3, LD-A8 (a title reads GPU data only after a release with a write-back, by the title's own choice) | stores complete in the plan's lists before the plan's fence; the title is told only after (unchanged, I keep "told after every piece") | the fence must come after the stores; a title told before that reads stale bytes. The label of GPU-uncached memory (LD-A8): excluded |
| CP-A25 / LD-A16 (a list may read and write only what the title finished before submit; a write after submit needs a wait) | the pull and the demotion of R3 must not lose a title write made after the title was told | duty, unproven until the planted tests (R3 CHECK 1 P1-1) pass |
| MEM-A14, MEM-A22 (atomic remap, page-mapping copies change no CPU mapping) | remaps bar the part first (W4a) | unproven until W5 |
| MEM-A26, LD-A11 (CPU reads of write-combined memory legal and slow) | nothing relies on the title not reading; the copies stay for any reader that is not the card | kept |

**Consequence (claim, to be refuted):** the conditional load is a defence for **our lateness**, not a contract duty. Whether it is needed is a measurable question: how often does the title change the other bytes of a partly changed W4 dword while the store is late? Run 1b counts exactly that at merge time (title bytes merged into partly changed dwords, against take-time bytes; R3 CHECK 1 P1-2). If that count is 0 over the opening scene, a drive and a scene change, whole stores without the load keep the contract and the cheap path (about 0.5 ms a frame, GUESS from 0.44 ms per 8 MiB, not like for like) stands. If it is not 0, the conditional or byte-exact path is needed and its cost must be measured.

**Not covered by a rule:** CP-A2 (when the GPU reads a title byte) and the order of a late store against a later title read are not used here.

## REVISION 3, CHECK 3 (independent, Sonnet, contract map R3-8, 04:4x): VERDICT HOLDS WITH CHANGES (W4A only); MAX accepts

- **P1-1** the map left out the section 3 duties of LD-A15 / A16: the title's bytes written after submit win over bytes the card did not change. LD-A13 lifts that only for writers **proven** to store whole aligned dwords = W4A (17.2 %). For **W4G (80.4 %) the check (or byte-exact stores) is a duty** until gate G-A is signed; a sign-off is a licence on this host, not a contract. R3-8's consequence is split: W4A = measured need; W4G = the check stays.
- **P1-2** GX-A17: a title write made while a title wait holds the list is ordered before the GPU store (not in flight, LD-A15 does not apply); the pull snapshot at the take misses it, the check catches it, the shader has already read the stale byte. Fix: GX-A17 row; take no card block for a held list, or snapshot again when the hold releases. Tests `a_title_write_while_the_list_is_held_survives_the_pass` / `..._is_read_by_the_shader`, must-fail control = check off.
- **P1-3** told-paths: the null-event wait gives up after 500 ms / at once with `late()` off, so the title can be told before the stores (LD-A7, A2); A19 / A20 (frame origin, Present) unchecked. Fix: list every told-path in the map; a leased block makes a give-up wait settle first or `fail()`.
- **P1-4** the settle hand-back must be per byte (a block-wide copy loses a late title byte). Test: a title write after told, then bar / demotion / exit.
- **P2** "title wins" is not blanket (late_exact); MAX-WAVE1 measured the byte-race on this host, so a zero in run 1b does not clear P1-1 / P1-2; no kit support for byte granularity between a GPU store and the CPU's neighbouring dword in cached classes (the kit says the opposite), write-combined SILENT: the pass must never touch a neighbour dword (tests with a must-fail 16-byte store); atomics / read-modify-write carry the loaded byte; wrong rule ids (LD-A16 is a REF: cite CP-A25 + GX-A17; MEM-A14 does not say atomic; "CP-A2 not used" is wrong; CP-A7, LD-A5, A19 / A20 missing; LD-A8 is a duty); every row must name its section 5 test.
- Not checked by this reviewer: any code; card tests; other drivers; whether sync lists declare writes into leased slots.

**Consequence (MAX, revised):** R3-2's check stays for W4G. The W4A share alone (17 %) is not enough for a build. So the design goes on only if the race test (load, compare, whole store) is clean with its must-fail control AND its cost fits, or the W4G blocks use the byte-exact path (cost per lone byte 18.9 ns; about 0.88 M partly changed dwords = too dear unless run 1b shows clustering), or G-A is signed with the licence wording. W4a-W6a (no stores) may still be built behind the count.

## TOLD-PATHS MAP (Explore agent, CODE at e9a651480, 04:5x; MAX has not re-read each line; answers CHECK 3 P1-3)

**Ordered before the title is told, for the same flight, by construction:** fence values and events, queue waits, Signal / Signal2X / SignalX, bottom-of-pipe values, labels, timestamps and query resolves, because they come only from the tell loop after the flight's host fence (host.rs:10032-10065, 10769-10789, 11800-11834; check list sent before the Signal, 10565 / 11686 / 11701). Later flights are not covered.

**NOT ORDERED or unknown, worst first (each needs a rule before stores):**
1. Null-event fence wait give-up (fence.rs:121-126): returns E_NOTIMPL with only the line's items settled; a leased block may still be in the air. Rule: that path settles leased blocks or fail()s.
2. Frame origin / flip / Present (frame.rs:335-352, throttle.rs:624 with the default throttle 0, queue.rs:1070-1074) return with flights in the air. This is LD-A19 / A20, true today for eager too.
3. ReadFile / fread / DirectStorage into a leased block (watch.rs:5646-5688, files.rs:696, dstorage.rs:2349): no look at flights; overlapped ReadFile unknown.
4. XMem free / decommit / unmap / remap return with no wait (xmem.rs:2590-2609, 600-625; watch.rs:6244, 6287): that is what W4a-W5 bars for leased parts only.
5. A tell that is a CPU write (label, query, read-back) into a block that a LATER in-air flight leases (host.rs:10056): the later store can overwrite it.
6. Data-then-flag inside one flight: two 64 KiB pieces merge in parallel, so a shader-written flag can be seen before its data (host.rs:6981). Same property in the store pass.
7. WaitX (queue slot 37) is a stub: work after it is not held at all. Held lists: steps are re-read at release (ordered), except a placed copy that reads its source at RECORD time (place.rs:405-440).
8. Settle / bar / demotion hand-back writes first-to-last differing byte span-wise (shadow.rs:5421, 7099): per byte is not proven. 9. device removed and exit: nothing is told, unknown for saves.

Existing violations (LD-A7 / A19 / A20, data-then-flag) are today's eager path too; they go to the contract list, not to this design's bars. The lease is not wired: every mod is test-only at e9a651480.

## REVISION 3 IS DEAD FOR W4G (card race, MEASURED, 5d6289402, RTX 5080, HostWc and PlainWc; agent's report, rows in the agent's scratch, not re-run by MAX)

Conditional whole-dword store (load, compare, store whole) against CPU byte writers: **LOSES** (dense: 10-45 % of in-flight CPU stores depending on loads; spaced like a real pass: 1 loss per about 194 whole stores with 3 CPU threads, 1 per 752 with 1). The must-fail controls (plain store 58 %, CAS pass 2.8 %, atomic load 68 %) all lose, so the detector works. **A plain load is stale** (700 of 700 pairs wrong; `globallycoherent` and atomic loads fresh). Isolated loads cost 52 ms per 233 k in a dense pass (PCIe round trips); clustered loads +0.1-0.3 ms. **Byte-exact typed stores: 0 lost** (181 M CPU stores in flight, and 17 M in the spaced row). => R3-2 withdrawn; whole-dword stores for W4G are not safe by any check that loads.

## REVISION 4 (MAX, sketch, 05:0x): write-protected leases (for the refuters; nothing built)

Idea: a block may be stored whole only while **no CPU write to it can happen unseen**. The title's private heap is watched by the kernel's write watch today, so writes are known only after the fact. Instead:
1. A block is leased only if it passes the class and mark rules (W4A, W4G) AND the title's CPU has not written it in the last N frames (known from the write watch) AND our own CPU has not (CPUW). N is measured by the count (pages named by others in candidate blocks: 120 a frame in run 035507, 54 in blocks that might be leased).
2. While leased, its pages are write-protected (PAGE_READONLY | the title's own write-combined attribute kept as the query shows it). A title write faults into our handler: the handler waits for the plan's fence of the block's stores (bounded), settles the block, demotes it for the run, lifts the protection and lets the write go on. Reads never fault.
3. Stores by the pass are then whole dwords for W4A / W4G, with no load, no compare: no title write can be in flight for the block. The whole-changed dwords (about 2.2 M a frame) and the partly changed (about 0.9 M) both go as whole stores.
4. Our own writers into leased blocks (read-back, late writes, kernel reads, DirectStorage) demote first, through the existing kernel_will_write / told paths; held lists and told-paths as in the map above.

Costs to count or test before any build: protection calls per lease change (not per frame), faults per frame (from the run 1b count of pages the write watch names in leasable blocks), stall per fault (the wait for in-flight stores), the write-watch reset interplay (GetWriteWatch + PAGE_READONLY on private WRITECOMBINE), whether the title ever reads its protection back (VirtualQuery) or protects these pages itself, the write-combined attribute after protect / unprotect, kernel writes to read-only pages. Contract rows: LD-A15 (kept: no CPU write in flight), LD-A1, LD-A13, CP-A25, MEM rows on protection: to be mapped first. Byte-exact stores stay the fallback for narrow / unknown.

Questions for the refuters: what else can write a leased block without a fault (DMA, DirectStorage by physical page, our own views of the memory, kernel, other processes' views, cards); does protecting lose write-watch information we need for the refresh; does the title hold its own write lock (guard pages, XMem attributes) on this heap; a demotion storm; does the fault handler deadlock with the settle (the LD-A2 lock chain).

## REVISION 4 CHECK 1 (independent, Opus, contract and data loss, 05:1x): VERDICT DO NOT BUILD (MAX accepts)

- **P0-1** protecting a block with a part open is refused by Windows (error 87, MEASURED earlier: ZEROCOPY-PRIVATE-CARD.md row 4; inplace.rs `private_whole` needs PAGE_READWRITE). Escapes: protect first then open (unmeasured), or close / protect / reopen at 3-18 ms an open. One card test, T1 `a_read_only_page_opens_is_stored_and_is_lifted_under_the_open_part` (Var::Host: protect, open, card store, CPU read; CPU write faults; unprotect under the open part; the write is named) with a must-fail control (open then protect = 87). Any step fails = R4 dead on Windows, byte-exact stores the only route.
- **P0-2** take-to-protect window: a title byte written after the take and before the protect is lost with no fault. Order: protect, FlushProcessWriteBuffers, ask the write watch with reset, pull, only plans whose take begins after that may store whole. Test `a_title_write_between_the_take_and_the_protect_survives_the_whole_store`.
- **P0-3** kernel and device writes never fault: overlapped reads (window ends at the call), unhooked imports fail in our face (ERROR_NOACCESS / short read; ReadFileScatter named but unhooked), `kernel_will_write` does not demote. Tests and an import parse owed.
- **P1-1** the fault proxy is blind where it matters (`named` drops pages our landing also touched; W4A only): count title changes by bytes per block, after N quiet frames, with a planted write that must count. **P1-2** bounded wait has no correct end: bind the lease at card submit, bar before waiting, expiry = fail(). **P1-3** demotion order: bar, read newest, wait the fence, hand back per byte, unprotect. **P1-4** write-watch naming after a lift is unmeasured: the handler notes the block itself. **P1-5 the real heap is Var::Host (no write-combine: HOST_PROTECTION strips it): the race was run on HostWc / PlainWc only, so "R3 is dead" is not yet measured on the title's memory kind.** **P1-6** VirtualQuery visibility. **P1-7** existing openers lift without a card wait.
- **Could not break:** no CPU alias of private memory, title reads, false serialisation, straddling stores, page granularity, genuine access violations pass on.
- Not checked: the title's import table; the recorder; other cards.

**Consequence:** R4 is a design, not a build. Next measurements, cheap and first: T1 (protect-open-store-lift) and the race and stale cases re-run on Var::Host. If T1 fails, the whole private-heap route has only byte-exact stores left (cost) and I say so to the user.

## RUN 1b (MEASURED, MAX, run 20261201-050535, exe 3a4313dd = b0d912fb1, s, 32 lists, copyall, opening scene standing still, closed by MAX, exit 0, 0 ERROR lines)

In the scene, this second (the run-wide averages are diluted by 31,947 frames of menus and loading):
- Put by the CPU landing **13.04 MB a frame**; under rule **B (W4A or W4G, no straddle rule) 12.63 MB (97 %)**, under A 0.01, under C 12.64. Landing thread-time of the pieces (sum over threads, not wall): B 3.68 of 4.17 ms a frame.
- **Title bytes changed under flights: 0 over the run, and the R3-2 skip rate is 0.00 % of 4.1 billion partly changed dwords in B blocks** (against the take-time bytes, G1 cap 2,000). Exposure only, this scene only; not proof the title never does it.
- **A second copy is declared on leased blocks: 301,439 events in 35 blocks (B)** where the rule says 0. So the "two holders" stop line fires often and those 35 blocks must stay out. (The counter counts a re-made copy at the same range as a new copy.)
- 488 W4G blocks carry only the STRADDLE mark and would lease under B; 29 W4G programs show straddled pairs, the top one 525,122 dwords in 259,027 pieces (a heuristic, see R3 check 1).
- Title writes the pull would take: 53 pages a frame under B (0.22 MB). Blocks put into 1,223; leasable A 88, B 761, C 1,062.
- Lone / half / whole changed bytes this second (W4G): 6.27 MB whole, 0.84 half, 0.47 lone; runs 12,503 of 2.17 M dwords, 2,227 alone: **the changes are clustered**, so few isolated stores.

Reading (MAX): volume is there (12.6 of 13 MB); the summary's "bar not met" is the run average over loading frames, not the scene. The open points are safety (R4 / T1 / Var::Host race), the 35 two-holder blocks, and a drive and scene change (only the opening scene was run).

## REVISION 4 CHECK 2 (independent, Opus, concurrency): VERDICT DO NOT BUILD (MAX accepts)

P0-1 protect refused under an open part (same as CHECK 1; Proton detaches the whole part on an open over one RO page: THEIRS). P0-2 the fault proxy is blind where we land (`named` drops pages our landing touched; 54 / 120 are lower bounds; `leasable()` W4A only). P0-3 our own threads deadlock waiting for the plan's fence (sender_wait host.rs:10512, relay writes): no thread of ours waits in the handler; refuse blocks named by unlanded relay-ordered writes. P0-4 demotion races a take (bar before reading the fence, per block). P0-5 the bounded wait has no correct end (title watchdog 30 s; precedents: landing_yield 35 ms, block_gate 374 ms). P0-6 arm order. P1: safe copies lose bytes in a leased block; handler order; nested faults; VirtualProtect under GUARDS froze 4.24 s (MEASURED run 225603); overlapped reads; device removed; holes break later opens. Alternatives in the reviewer's order: a second view (measured on 13 of 13 steps in MAX-ZEROCOPY0; the one place write protection works); **store only whole-changed dwords**; byte-exact (19 ms); guards do not cover private memory. Estimates: protect 2-10 us idle, about 6 us in game; fault about 14 us; storm 0.6-6 s (GUESS); prize slot 1 landing 12.16 ms thread time.

## REVISION 5 (MAX, sketch, 05:2x): store only dwords whose four bytes all changed (for the refuters)

For each dword the pass compares with the twin (as today, on our copy's bytes at the title's 4-aligned address): **if all four bytes differ, store the dword whole; otherwise leave it to the CPU landing as today.** No protection, no load, no class and no alignment: every byte of the stored word was changed by the card's program, so no title byte is overwritten except one the title wrote to the same byte in the same window (LD-A15 SILENT; the same on the console). Contract rows: LD-A1 (bytes the GPU did not store keep the CPU's: kept, all four bytes are the GPU's), LD-A13 not needed for the address (alignment of the title address is checked, not assumed), LD-A14 no narrower store, LD-A16 / CP-A25 duty kept for the bytes the card did not change (they are never in a stored word).

Needs before any build: (1) the twin after the store: per byte for the stored bytes, and for the partly changed dwords the CPU landing keeps the twin as now (no phantom store, CHECK 1 P1-1); (2) the CPU landing must merge the partly changed dwords of a piece whose whole-changed dwords the card already stored (the two must not undo each other: the CPU writes only differing bytes: verify); (3) told-after-every-piece: the card stores finish before the plan's fence, the partial dwords land by the CPU before it is told, as today; (4) N3 two holders; (5) the told-paths and held-list rows.

**Is it worth it? Not known.** The pieces that still hold one partly changed dword must still be fetched. Count needed (run 1c): per piece and per 64 KiB block, whether it has zero partly changed dwords, the MB and ms in such pieces, the share of changed dwords in such pieces, and the fetch bytes a frame with and without them. In run 1b, W4A + W4G: 2.10 M whole-changed of 3.18 M changed dwords a frame (66 %).

Questions for the refuter: is "all four bytes differ from the twin" the same as "the card's program wrote all four" (a read-modify-write that loaded stale bytes; a title write between take and store already merged into the copy so the twin differs from the copy; a byte the card wrote with the value the title had stored since); the memory order of the card's whole store against a neighbouring dword's CPU store (must-fail 16-byte store control); the interaction of the two landings (race on the same dword of two pieces); any title byte the CPU could lose because the card store is earlier than the CPU landing it replaces.

## R4 CONTRACT MAP (Opus, ZEROCOPY-R4-CONTRACT.md, 05:2x): R4 has no host mechanism

Protecting a block with a part open is refused (87, MEASURED; documented secured-range rule). Worst rows besides that: K1 (pending overlapped reads: the reviewer MEASURED 7.7-7.9 k of 8,192 pages changed after a protect with no fault and no watch notice, so CHECK 1's P0-2 cure does not cover them and today's refresh likely misses them too), P3 / F3 (a commit over committed pages or a GPU-bits-only protect lifts our read-only silently), K11 / H6 (our own label / query / read-back stores into a leased block take the failing safe-copy exit: a lost label hangs the title). Corrections: LD-A15 is SILENT, not kept; the write watch survives protecting (MEASURED). Proposed rows: MEM-A35..A40, WT-A27..A30, GX-A32, LD-A28 (not added to the contract files). Escape by section-backed heap: protect / store / lift MEASURED on sections, at the cost of the write watch, decommit and query answers. Host measurements by the mapper are inline scripts without a card and without an open part.

=> R4 closed. The route with a chance is R5 (no protection) or a section-backed heap (a new design, not a patch). T1 is still worth its result (the protect-before-open answer and the Var::Host race). MAX has read the summary, not the file.

## TEST PLAN (Opus, docs/contracts/TEST-PLAN-LD-GX.md): the R5 tests are 1 (whole-store race on Var::Host, with must-lose controls), 2 (phantom store), 3 (no neighbour, must-fail 16-byte store), 4 (held title write), 6-10 (told-after, data-then-flag, kernel writes, free / remap, hand-back). Rule-id corrections apply to R3-8, the map above and the told-paths map: Present is not a told path; "kernel reads" are kernel writes; LD-A7 / A11 / A16 / A19 are REF ids.

## REVISION 5 CHECK (independent, Opus): VERDICT DO NOT BUILD (MAX accepts). Two reasons: four non-SILENT data-loss sequences (an unfetched whole store landed again over a legal title write; our own store taken for a title write; an older CPU landing over a newer card store and a blend straddling a card store; a card store no one notes), and the value: run 1b's own log bounds the prize at about 0.5-0.6 ms of relay wall, **ceiling if ALL private landing vanished about 2.8 ms of relay wall, on a thread that waits 8.4 ms a frame** (arithmetic mine on their numbers, one scene, count-level inflation, frame-time effect unknown). What would reopen it: at least 3 ms in blocks clean in every in-air plan, and a block-exclusive rebuild (R2 lease + pull + notes + hand-back). The two references (card twin and the copy's CPU side) must move together: neither R3, R4 nor R5 did.

**MAX conclusion (05:2x):** the private-heap store route in all five revisions does not survive its attacks, and its wall-clock prize looks small (about 3 ms at most on a thread that is idle waiting). The stretch is about LATENESS: that has two other answers, (a) skip the copy-back of big write-combined copies as upstream does (contract break, being ported as value 2), (b) do not let the title move on before landing (the told paths; frame origin and Present without a throttle, GX-A21 / A22 / A25). Section pages 41 % stay parked.

## REVISION 6 (MAX, 05:4x, after reading discussion [#4515](https://github.com/trustno1-coder/VIctory-NVIDIA/discussions/4515) in full; user: 'didnt we confirm it is possible'): back to REVISION 2 with whole-word stores, NO CHECK

I let R3's check (dead) stand for the whole route. What stays confirmed (our posts in [#4515](https://github.com/trustno1-coder/VIctory-NVIDIA/discussions/4515), MEASURED): plain 32-bit stores of owned dwords next to CPU stores on 5080 / 4070 SUPER / 4070 Ti SUPER / 4090: 0 undone in billions; split dispatch by run, predicted under 1 ms a frame; contract point (1 of the 11-30 23:59 post): a dword partly changed BY VALUE is usually not a partial GPU write, so landing the whole dword is an outcome the console could produce where every writer stores whole aligned words; (7) no promise either way for a CPU byte beside a GPU write in one word. Tonight: the host writes whole aligned dwords for every raw store (0e3bb85b5); W4A + W4G = 97.6 % of put bytes; run 1b: title bytes changed under flights 0 and skip rate 0.00 % of 4.1 billion partly changed dwords (one still scene).

**R6 = REVISION 2's lease, pull, notes and hand-back, with stores of WHOLE changed dwords for W4A and W4G (partly changed ones included), no conditional load, no protection; narrow and unknown stay on today's copy.** The title-byte loss it accepts: the title writing another byte of a dword while the card's store of that dword is in flight (LD-A15 SILENT, not a duty when the dword is named by LD-A13). CHECK 3's objection (for W4G the LD-A15 / A16 section 3 duty binds until the alignment is proven) needs the **user's sign-off G-A** (a licence on this host; the card test is the evidence; the user has granted MAX the sign-off while asleep) and the counter of run 1b staying 0 in a drive and a scene change.
Still owed from R2's checks, unchanged: N2 (failed follow = fail at store), N3 (two holders: the 35 blocks with 301,439 second-copy events never flip), N4, N5, N6, N7, GX-A17 held lists, the told-paths (fence give-up, frame origin, kernel writes, free / remap), hand-back per byte, no CPU path touches the CPU side of a leased block (R5's core finding: the two references move together only under R2's lease), fault injection. 
**Prize, measured, not the reviewer's 2.8 ms arithmetic:** `unified_back` (skip copy-back by class, batch 11) = 34.82 -> 29.65 ms at matched draws, -5.17 ms, a resolved win (ledger); R6 removes the same copy-back from the 59 % without its contract break.

Open for the refuter (Opus, when one is free): what differs from R2 that makes R6 worse or better; are the sign-off words honest; which of N2-N7 still lose bytes without the check; the neighbour-dword and same-dword exposures on Var::Host (T1 test B answers); whether run 1b's zero is blind (R3 CHECK 1 P1-2 said so).

## REVISION 6 CHECK (independent, Opus, 05:4x): VERDICT BUILD THE COUNT / A/B FIRST (MAX accepts)

Not W4b..W6 and no stores until A/B step 1 shows at least 2 ms. P0: (1) the sign-off must also say the four bytes come from inputs holding every title write ordered before the plan: W4 **read-modify-write and atomic** stores put loaded bytes back (writer.rs classes atomics Whole): new class RMW, not stored whole until counted; (2) the pull's `newer16` drops legal title writes after about 60-100 s (16-bit ticket window against 320-550 tickets a second; R3-1a not coded yet): newer means (g-F) mod 65,536 in 1..(newest-F), never give up; (3) "never flip" does not answer N3 (second copies are declared AFTER the lease; rule: a second holder meeting a Card block wants Cpu, settles, marks for the run; MB of the 35 blocks must be printed; B's 12.6 MB includes them); (4) R2's straddle bar leaves 0.04 MB (12.62 of 12.66 MB carries only the straddle mark; one program 269b802f has 549,431 of 632,236 W4G straddled dwords): prove the address from the shader (29 programs, 269b first), not a licence; (5) the samples R6 inherits are blind (plain loads are stale 700 of 700): globallycoherent / atomic loads; (6) N4 / N5 still lose bytes. P1: N6 is a cost (stall), N7, N2 and the fence give-up stand. G-A wording: "licence of this host, not a console claim" plus the RMW exclusion; our contract file forbids W4G-as-W4A as a rule (contract_ld_13's must-fail control), and LD-A13's cited text is about by-address global stores: the row needs its own source for descriptor stores. Run 1b's zero has eight blind spots (no denominator, partly changed only, equal values, 32 lists standing still, DirectStorage 0).
**Prize:** the relay was not the bottleneck; about 3.6 of unified_back's 5.17 ms is the preparing thread; R6's net about 1-2 ms GUESS, under the 1.2 ms noise floor. So: **A/B first** (one exe, live switch, ABAB x4, matched draws, shop front 256 and opening 32, then a drive): E0 eager; E1 ceiling = the relay drops fetch + merge of B, single-holder, non-read blocks (declares and compares stay; timing only, never judged for picture; save backup; land all at the end); E2 unified_back on slot 1 only; E3 on everything else; E4 full (must reproduce about -5 ms); an A/A control. Bar: E1 at or below -2.0 ms, else stop the store route.
Order after it: count 1d (second-holder MB, N6 waits by leased block, RMW share, whole-other, exposure, planted write, forced releases, overlapped reads; drive, scene, menu, video; 32 and 256 lists), shader proof of the 29 programs, G-A ask in the honest wording, rewrite R6 and refute again, then W4b-W6.
