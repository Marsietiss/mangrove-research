# LARP-FREEZE-1: why LarpCity v1.2.4 froze twice at about 2 h (title thread 35696 spinning in a range-allocator free)

Agent LARP-FREEZE-1 (Sonnet 5.5, acct 7), 2026-12-08 18:1x-19:xx. Read-only: no game, no cargo, no source edit, no push. Only this note and one WORKBOARD line were written. Scratch scripts (pdata/xref/stack grouping) live in the session scratchpad, not in any repo.
Labels: KIT / MEASURED / CODE / EXA / GUESS. Limits: H_Lim / I_Lim / U_Lim as in CLAUDE.md.
Image: `%USERPROFILE%\Desktop\Larp\cache\images\larp-image-b99f876b74d4a77f.dll` = the title `game_scarlett_master.exe` (build 1.0.2.1, BLAKE3 b99f876b...), disassembled with objdump at ImageBase 0x140000000; function bounds from its `.pdata` (no PDB, no RTTI: 133 type names in the whole image, none of them for these classes). Larp source: `W\larp-base` (base/v1.2.4). Offsets below are image-relative.

## 0. Answer (read this first)

1. **MEASURED + CODE: the stuck thread is not waiting, it is looping.** Thread 35696 is the only one of 145 threads that is runnable. Its top frame +0xad523b is the load inside a 5-instruction loop at +0xad522d..+0xad5241 in the function +0xad5100..+0xad52c8: a walk down a doubly linked list of 20-byte nodes with 16-bit indexes (`i = nodes[i].next` until `i >= limit`). The walk ends only when it reaches a node whose index is at or above a limit (a free block or a sentinel). Over an intact list it is bounded by the node count (under 65,536 steps, well under a millisecond). For it to still be running 30 s after the freeze began, the list it walks has a **cycle among its "allocation" nodes, or it points into something that never reaches the limit** (CODE: the loop has no step bound and no cycle check). One stack sample cannot by itself tell a tight infinite loop from an outer loop that keeps calling short work (section 6, test A fixes that).
2. **The job it runs is the title's deferred object destruction**, not the settings manager (CODE): worker loop +0x221c1f0 -> job runner +0x63cd0 -> job body +0x3f2eb60 (walks a queue of 32-byte entries linked by u16) -> +0x4f4b1d0 loop -> command switch +0xbc280 (virtual call [vtable+0x20]) -> object release +0xad46c0 -> destructor +0xad4aa0 -> sub-object release +0xad4f80 -> handle release +0xad4fe0 -> **range free +0xad5100** (the first of its two calls, the "front" node). The label "the title's settings manager (thread 35696)" in Larp's log is only the thread that happened to run one job node of the settings manager at startup (section 3), it says nothing about what thread 35696 does at 16:08.
3. **title-main (30116) waits for the flush marker job of its previous frame, and that job can never run while 35696 spins** (CODE, traced in the bytes in section 3b; restart 2026-12-08 after the supervisor's check). `+0x812620` is Larp's `frame_game_state_ingame_tick_q`, the title's per-frame in-game tick (`larp-game/src/hooks.rs:1448`, Larp's wrapper is `ingame_ticking`, `apps/larp/src/hooks.rs:1063` = `larp.exe+0x94b99`), so the wait is a once-per-frame step, not a rare state change. Each tick flushes the job system (+0x21b6ca0 -> event 2 -> +0x67b730 -> +0x5098940): it waits until the marker job queued by the previous tick (+0x5098a70: `lock inc [g+0x48]`, enqueue body +0x500a0f0) has run and done `lock xadd [g+0x48], -1` and SetEvent. The job queue wakes sleeping workers only for `ceil(pending/16) - (workers already marked active)`; a worker stuck in a non-ending job stays marked active, so with 1 pending job and 1 "active" spinner the wake count is 0: **no sleeping worker is woken, the marker is never run, title-main blocks the next frame, everything else sleeps in the kernel** (exactly the MEASURED picture). So the spinner is the only thing the group waits for, and this is why one wedged job freezes the whole title. What triggered it at ~2 h is now answered for the *wait* (nothing: the next tick after the wedge), and stays U_Lim for the *wedge* itself (the cycle). One residual: that 35696 belongs to the worker set of the marker's queue is CODE-consistent with the dump but not provable without the dump (section 3b, check 2).
3b. **Restart deliverables (supervisor, 2026-12-08):** (a) the KIT part is section 12 below; (b) the chain title-main -> group -> spinning job is section 3b; both are in this file.
4. **The root cause is not decided by the evidence on disk: U_Lim.** Ranked candidates (section 5): (C1) a title-internal race or logic error that left the address chain cyclic (a check-then-act on the same handle without a lock between the resize path and the deferred destroy, CODE-visible); (C2) a stray write into the node array by a host-side writer (dstorage, XMA decoder, copy-back); (C3) bad title input that the loop cannot take (zero-size ranges, a count that overflows the 16-bit index). Nothing found says Larp's HLE failed to signal or that a Larp counter or handle table filled: **no Larp frame is on the stuck thread's stack, and no Larp object is waited on by title-main** (MEASURED).
5. **Cheapest confirming test (no build, env only):** run `series-x-stacks.cmd` with two more lines in `bin\launch-stacks.ps1`: `$env:LARP_STALL_S = '7'` (Larp's own stall dumper then prints every stack at 21 s, the kill dump comes at 30 s: two samples 9 s apart) and `$env:LARP_TITLE_WATCHDOG = '0'` (works for this build: BUILD_1_0_2_1 = b99f876b, trap bytes checked in `larp-loader/src/hooks.rs:38`) so the frozen process stays alive 5 more minutes for a full `comsvcs` MiniDump (registers of 35696: r15 = node array base, rdx = the node, r8w = index in the loop; memory: the whole node array at image+0x908f020, section 6). That names the cycle, the nodes in it and what values are in them.
6. **Fix:** none can be named honestly before the dump says which of C1/C2/C3 it is (I_Lim/U_Lim, not H_Lim). Smallest mitigation that is certain to remove the *hang* (not the corruption behind it): a bounded walk in the title's loop, patched in by Larp the way it already patches the audio-mix lock (`apps/larp/src/hooks.rs: audio_mix_unlock`): detail in section 7.
7. **Our build shares the code, not (yet) the freeze:** same image, same allocator (CODE). Our dumps so far (counts2, base1, exact2b/c, census, late2 stack files) hold no thread in +0xad4xxx/+0xad5xxx (MEASURED by grep). The five 12-06 load hangs had no stacks (U_Lim whether they are the same spin; their timing, 80-100 s after launch, differs from 2 h). Our `VICTORY_STALL_STACKS=10` already gives two samples in one stall, so one arm of it on a long play would answer for us.

## 1. Sources and what was not used

- graphify-notes first (query: watchdog / hang / settings manager): returned COUNTS-CRASH-1, STALL-STACKS-1, HOST-RT-3 notes and the WORKBOARD lines I read. graphify-code: the Larp checkout `W\larp-base` has no `graphify-out\graph.json` (the tool refused), so Larp source was read by hand at the named files (`stall.rs`, `stacks.rs`, `crash.rs`, `lifecycle.rs`, `settings.rs`, `make.rs`, `run.rs`, `hooks.rs`) after a text search. **graphify-kit: USED in the restart** (two `query_graph` calls on the spin / lock / wait primitives, then the seven kit pages they named, read for the topics threads-and-spinning, locking, floating threads, time-sensitive threads, synchronization-primitive costs, the game life-cycle states and D3D suspend/resume; own words only, no kit text or path in this note): results in section 12. The first hand-back wrongly skipped it (my own judgement, the brief named it). Exa: the project's AGENTS.md records the Exa MCP as down; not queried, and no web fact is needed for a title-internal loop (said, not hidden). Kit verdict on the title's own node-list ordering: SILENT.
- Title bytes: read-only objdump of the cached image copy. No title code was run.

## 2. The stuck code (CODE, from the bytes)

### 2.1 The data structure

A global range allocator over 109,000 units (`mov [0x14908f038], 0x1adc0` in the init +0xcc3e90), with:

| global (image+) | meaning |
|---|---|
| 0x908f020 | pointer to the node array, 20 bytes a node |
| 0x908f01c | node capacity = 4N+3 (u32) |
| 0x908f02c / 0x908f02e | N / 2N (u16): nodes below 2N are "allocation" nodes (two per object), nodes at or above 2N are free-block nodes |
| 0x908f030 / 0x908f032 | the head and tail sentinels (capacity-2, capacity-1) |
| 0x908f040 | N, set at startup as 2 x [0x763b2f0] (a runtime number set in +0x24b90d0; not fixed in the file) |
| 0x908eff0 | table of 48-byte "entries" (one per object handle): +0 front node id, +2 back node id, +0xc/+0xe sizes, +0x10 bitmap start, +0x14/+0x16 counts, +0x18 refcount |
| 0x908f008 | bitmap of 65,536 cells (cell allocator, +0x2626c70) used beside the node ranges |
| 0x76b8e70 / 0x76b8e50 | the two title locks (custom recursive spin-then-wait locks, +0x4004b40 acquire, +0x4d9dab0 release): the allocator's front-ends take 8e70; the destroy path takes 8e50, then 8e70 |

Node layout (CODE, from init +0x5ba9270 and the alloc/free functions): `+0 u16 prev, +2 u16 next` (address order, allocation and free nodes together), `+4 u16 fprev, +6 u16 fnext` (free list), `+8 u32 start`, `+0xc u32 size` (size 0 = empty slot, that is how free-node slots are found). Unused node = `ff ff ff ff ff ff ff ff, 0, 0`. The function +0x2626830 allocates from the front of the first fitting free block, +0x2626930 from the back; both are called only under 8e70 (front-ends +0xbc0530, +0xbc0670).

### 2.2 The free (+0xad5100, the stuck function)

1. Reads the node. If `size == 0` and all four of `{prev,next,fprev,fnext}` are 0xFFFF it returns (a node never allocated or already freed).
2. `isfree(x)` = `x >= limit && x != head && x != tail` (+0xad52d0). If the next node is free: merge into it (+0xad52f0); if the previous is free: merge as well; return.
3. **Neither neighbour free (the path of the stuck thread):** find the first empty slot at index >= 2N (`size == 0`, +0xad5195..), copy the node there, repoint its neighbours (`nodes[next].prev = new`, `nodes[prev].next = new`), mark the old node `-1`, then **walk forward from `new.next` over allocation nodes until the first node with index >= limit** (+0xad522d: `cmp r8w, cx / jae out / r8 = nodes[r8].next`), and link the new free node into the free list in front of that node (+0xad5274..). That walk is the loop.
4. Exits that are handled: a missing slot hits `int3` (+0xad52ab) and would end as a break, not a hang. `next == 0xFFFF` leaves the loop at once (0xFFFF >= limit) and then reads 1.3 MB past the array (a crash or garbage, not a spin).

**So the loop is infinite only if following `next` from the freed node never reaches an index >= limit: a cycle of allocation nodes (or a chain that leads into one).** (CODE: no counter, no visited mark.)

### 2.3 What +0xad523b is

`140ad523b: movzx r8d, WORD PTR [r15+r8*4+0x2]` with r8 = 5 x index: the load of `nodes[i].next` (MEASURED location of the sample, CODE reading of the instruction). The sample sits on the load of the loop's only memory access.

## 3. The chain from the stack to the job system (MEASURED frames, CODE reading)

Frames of thread 35696 (Larp's unwinder walks the copied stack with the image's `.pdata`, `stacks.rs:150-215`, so these are unwound frames, not a raw scan), function bounds from `.pdata`:

| frame | function | what (CODE) |
|---|---|---|
| #0 +0xad523b | +0xad5100 | range free, the walk loop (2.2) |
| #1 +0xad5042 | +0xad4fe0 | release of a handle entry: under locks 8e50 + 8e70, `ad5100(front id)` then `ad5100(back id)`, then clears the bitmap cells, dec refcount (first call site: the stuck call is the front node) |
| #2 +0xad4f96 | +0xad4f80 | sub-object release (taken at `[obj+0x54]`); then clears fields under the object's own lock (+0x110) |
| #3 +0xad4768 | +0xad46c0 | object release into an object pool (17-bit index + generation), calls the destructor +0xad4aa0 (tail-jumps into +0xad4f60 -> +0xad4f80) |
| #4 +0xbc478 | +0xbc280 | command switch on a type byte (0..7): `call [vtable+0x20]` (here, release) |
| #5 +0x4f4b23a, #6 +0x4f4b1e0 | +0x4f4b210, +0x4f4b1d0 | loop: pop an index (0xFFFF ends), dispatch, `4f4b390` decides to stop |
| #7 +0x3f2eb9e | +0x3f2eb60 | job body: head of a queue in `ctx[+0x3918]` (32-byte entries, u16 link at +4) |
| #8 +0x63e78 | +0x63cd0 | job runner: `call [job+0x50]` |
| #9 +0x4eaa05a | +0x4eaa040 | dispatch |
| #10 +0x221c29c | +0x221c1f0 | worker loop (idle workers sit at +0x221c3c2 in WaitForSingleObject: 14 threads) |
| #11 +0x2215eca | +0x2215ea0 | the title's generic thread wrapper, used by **every** title thread including the watchdog |

Corrections to the first read of the stacks:
- "start +0x2215ea0" does not identify a thread's role; all title threads (workers, the watchdog thread +0x2215c35 -> +0x2215eca, the 4 +0x25782e2 threads, ...) start there.
- "the title's settings manager (thread 35696)" (CODE, `larp-hle/src/settings.rs: asking`): the hook sits on the manager's *update condition*, a node of the job graph the title begins each frame (see the doc comment at `settings.rs:1008-1022`), so the thread printed by `thread()` is whichever worker ran that node at the moment the F10 menu change was handed over, at startup (log lines 32-35: thread 45984 then 35696). It is a worker like the 40 others. No setting is written at 16:08 (no menu line after startup in the log). The stuck job is entity destruction (frames above).

### title-main (30116), MEASURED stack + CODE

`IMG+0x509898d < +0x67b779 < +0x67b74e < +0x54267e5 < +0x21b6cee < +0x81269b < larp.exe+0x94b99 < +0x53ec040 < +0x53ebf3a < ...`:
- +0x5098940: the job-group wait (section 0 item 3): counter `[g+0x48]` non-zero, waits on the event `[g+0x50]` with timeout -1.
- +0x67b730/+0x67b770 (flush of the title's job system, flag at `[0x1499aad40]+0x6f8`) is called as a listener (+0x54267a0 walks a listener list by event id, `call [node+0x18]`) of event 2 raised in +0x21b6ca0 (which raises event 1 then 2 around a state change: sets a byte, calls +0x14221c4c0 pairs, +0x1428bc4a0 ...).
- CORRECTED in the restart: +0x812620 is not a rare "state change handler". It is `frame_game_state_ingame_tick_q(state)`, the title's per-frame in-game tick (Larp names it so in `larp-game/src/hooks.rs:1191-1197, 1448` with entry bytes `56 48 83 EC 30`, the same bytes as +0x812620; its doc comment: "one frame of the game in play, on the title's update thread... runs the tick's job graph, waits for the render thread, builds the frame's draws"). It is entered from the state machine +0x53ebfe0 (state 1, phase 1; the state-1 case at +0x53ec033 calls it) every frame. `larp.exe+0x94b99` is Larp's `ingame_ticking` (`apps/larp/src/hooks.rs:1063`: Reflex tick markers around the original), the return address after its call of the original. The flush wait therefore happens in every frame (about 32 per second before the freeze), and **there is no trigger to find**: the first tick after a worker is wedged is the one that blocks (section 3b). What is still unknown is why the worker wedged (U_Lim, section 5).
- The wait is the effect of the freeze, and the reason the 20 s "no frame begun" fires: title-main stops starting frames while it waits (MEASURED: log silent from 16:08:31, last normal frame 16:08:28).

### 3b. The link, traced in the bytes: title-main's group -> the marker job -> the job queue's wake rule -> the spinner (CODE; restart)

All addresses image-relative. The pieces, each read from the disassembly of `larp-image-b99f876b74d4a77f.dll`:

| piece | where | what the bytes do |
|---|---|---|
| the group object `g` | qword at +0x99aad40 (flag byte at `g+0x6f8`, bit 0, set when a flush is wanted) | read in +0x67b730, passed to +0x67b770 -> +0x5098940 |
| the wait | +0x5098940: eax = `[g+0x48]`; if non-zero `lock xadd [g+0x48], 0x80000000` (marks "a waiter is here"); if the old value was non-zero, wait INFINITE on the event `[g+0x50]` (call +0x1784d0 -> the OS wait, frame KERNELBASE+0x1427f, i.e. the real OS wait, not a Larp HLE one); then `[g+0x48] = 0` | the counter holds the number of outstanding marker jobs, the top bit says someone waits |
| the enqueue | +0x5098a70 (called from +0x50989b0, the tail of the same method): `lock inc [g+0x48]`, then builds a job descriptor on the stack (flags word 8, no dependency, no parent; its queue field holds 4 = "take the parent's queue", and with no parent +0x548c0 stores queue id 0 at +0x54c2c) and calls the job-node allocator/queue function +0x548c0 with the body closure -> +0x258d740 (`mov rcx,[rcx]; jmp +0x500a0f0`) | one marker job per tick, queued after the wait returned |
| the job body | +0x500a0f0(g): resets per-task fields of the `g+0x3c` entries (`[g+0x40][i]`), then at +0x500a232 `lock xadd [g+0x48], -1`; if the old value was `0x80000001` (one job left and a waiter) it calls the SetEvent thunk +0x5930 on `[g+0x50]` | the complete half: only this job body ever signals the group's event |
| the queue push | +0x548c0 -> +0x50f6bb0: queue struct = `[0x20c9142 area] + (job.queue_id * 0x40)`; the job is pushed into a lock-free ring (+0x4da41a0; ring selected by the job's byte +0xc, 0x6008 bytes each, 0x800 slots) and `lock xadd [queue+0x1c], 1` counts it; then +0x4da4200 wakes workers | marker job id 0 (default queue) |
| the wake rule | +0x4da4200: wanted = `(pending+15)>>4`; +0x4da4240: `min(wanted, worker_count[queue+0x14]) - sum(active flag [slot+0x10] over the queue's worker slots)`; only if that is positive, it takes sleeping slots (flag 0), sets flag 1 and SetEvents `[slot+0x18]` | **one pending job and one active worker means zero wakes** |
| the worker | +0x221c1f0 (thread body; slot = its argument): pop (+0x4d9d9f0 over the rings), run `call [job]`; when nothing is found it does `xchg [slot+0x10], 0` (declares itself asleep), pops once more, then waits on `[slot+0x18]` (the 14 idle workers at +0x221c3c2 in the dump) | while a job runs, the slot's flag stays 1; it only becomes 0 when the worker finds the rings empty |

The chain, in one line each (CODE):
1. Tick N-1 queues marker M(N-1) (`g+0x48` becomes 1) and goes on; the workers drain the queue in the normal case within the frame.
2. Worker 35696 is handed the deferred-destroy job (+0x3f2eb60) and enters the free +0xad5100, where the list walk never ends (section 2). Its slot flag is 1 (active) for as long as it runs.
3. Whether M(N-1) was queued before or after the wedge, the queue's wake rule counts 35696 as capacity: a marker that arrives (1 pending job, wanted = 1, active = 1) wakes nobody; the other workers stay asleep (MEASURED: 14 idle workers in kernel waits). If an awake worker had been free, it would have run M(N-1).
4. Tick N starts: +0x812620 -> +0x21b6ca0 -> event 2 -> +0x67b730 -> +0x5098940 sees `[g+0x48] = 1`, sets the top bit (`0x80000001`) and waits on `[g+0x50]` forever: only M(N-1)'s body would signal it (section above), and M(N-1) sits in a ring that no awake worker polls. This is the MEASURED title-main stack.
5. title-main no longer begins frames; Larp's "no frame begun for 20 s" fires; at 30 s the title's own watchdog (+0x2215c35) stores to 0.

What this establishes and what it does not:
- **Established (CODE + MEASURED, consistent with the dump):** the job-system wait is not a separate hang. It is the second symptom of one wedged worker, through the wake rule (a design point of the title's job queue: a worker counted active is assumed to drain the queue). So *nothing in Larp's event or wait emulation is involved in the connection* (the wait is a real OS wait on a title-created event, the signal is by a title job body).
- **Residual (U_Lim, testable with the same dump as test B):** the code shows the rule; whether 35696's slot is in the worker set of the marker's queue (so that its flag is the one counted) is data in the dump, not in the image. Three memory checks from the dump make it a proof: (1) `[g+0x48]` at `qword[image+0x99aad40]+0x48` reads `0x80000001`; (2) 35696's slot flag `[slot+0x10]` reads 1 and every other worker slot of that queue reads 0; (3) the marker job is still in a ring (queue head/tail of the id-0 queue differ) with its closure pointing at +0x258d740. A different reading (the marker already ran and the event signal was lost, or `[g+0x48]` is a different count) would show as (1) reading `0x80000000` or `0x80000002`, or the ring empty. Until then this chain is CODE, not MEASURED.
- **Not exhaustive:** a scan found 121 functions with a lock-prefixed operation on some object's `+0x48` field. The three sites that fit the wait/complete/enqueue triple (xadd 0x80000000, compare 0x80000001, inc with the job enqueue) are the ones above and the only ones next to the 0x80000000 constant; a writer of the same field on the same object elsewhere is not excluded.

### The other threads (MEASURED, grouped from the dump by `stk.py` in the scratchpad)

14 idle workers at +0x221c3c2, 8 at +0x43c421e, 4 + 4 at +0x22511f (wait helpers), 2 at +0x56a0d (the "wait N times" helper +0x569f0), ... all `WaitForSingleObject`-type waits; 12+12+3 Larp pool threads (dstorage, pipelines) idle; 16 D3D12 background, NVIDIA driver and 6 NVIDIA service threads idle; the watchdog (36564) is the one that stores to 0. `larp.exe+0x6efc06 < +0x5dfbcb` (threads 47212 and 47800) is Larp's HLE of the title's `Sleep` (ntdll 0x166a64 < SleepEx): MEASURED by Larp's own line "the title's own Sleep calls ... +0x3da3da9 Sleep(16)" in the freeze-2 log (the second caller +0x1e951bb sits in the same Larp Sleep path, so it is a Sleep caller too: CODE by the identical Larp frames, not named by the log). They are 16 ms pollers, not blocked on anything of Larp's. No title thread waits on the allocator locks 8e50/8e70 in the dump (the only holder is the spinner itself, GUESS since the lock words were not read: a dump of the process would show).

## 4. Larp-side evidence (MEASURED, CODE)

- Larp's own stall report (16:08:51): no frame for 20 s, submitting thread idle with 0 lists, **0 threads of ours noted a wait**, guards' and journal locks free (last taken 20 s earlier by "larp-relay" and thread 42144): the card and the layer's queues are idle and not in a wait that waits for the title.
- No larp.exe frame lies on thread 35696's stack at all (MEASURED): the spin runs inside title code with no HLE call in progress. Larp cannot be "failing to signal" on this thread.
- Memory MEASURED flat (private 5.4-6.5 GB, host copies ~1.02 GB, VRAM 11.4-12.1 GB, WORKBOARD 18:1x).
- Larp already knows the title has host-only bugs (the audio-mix lock fix, `hooks.rs:61-100`), so a title bug triggered by the host's timing is a normal class here.

## 5. Ranked candidates (what could leave the chain cyclic), with evidence

Rank is by fit to the evidence; none is MEASURED beyond "the loop is where the thread is".

**C1. A title race on one handle (GUESS from CODE; the shape is visible in the bytes).**
- The resize path `+0xbc0380` reads the current size with `+0xbc0470` **without** a lock, then calls `+0xbc04d0` (free front, locked) and `+0xbc0530` (allocate, locked): a check-then-act spread over three separately locked calls. The destroy path `+0xad4f80` frees through the same handle (`[obj+0x54]`) and takes the per-object lock (+0x110) only **after** the free (`ad4f80`: `call ad4fe0` first). If two threads work on one object (a resize in an update thread and the deferred destroy job), the handle's nodes can be freed twice or freed while re-owned: the destroy clears the entry's refcount and fields but not the entry's `+4`/`+0xc` words, so a late resize path still sees a "size != 0" and frees the front node again (the guard at +0xad512f..+0xad5152 only protects a node already marked -1 with size 0). A node that was re-handed to another object and then freed is exactly how an allocation node is put in the free chain twice (a cycle).
- Why it would show after hours and not on a console: Poisson-rare (two destroys on one handle within microseconds), more likely with Larp's thread placement/priorities (placement.rs binds title threads to the best cores; the title's worker threads run at priority 10) than on the console's fixed scheduling. Two freezes within ~9 min of each other in "time since launch" are compatible with a rate of about 0.5 a hour (P about 0.2 for two within +-10 min, so it neither supports nor excludes a time-based cause).
- What would refute it: a dump showing the cycle contains nodes that no object owns (C2), or all nodes owned and consistent.

**C2. A stray write into the node array (GUESS, no direct evidence).** The array is title heap memory (allocated by +0x4d9c140 at init). Host-side writers into title memory exist: dstorage completions (title destination buffers), the XMA decoder thread (context memory), copy-back / readback destinations, and Larp's own guards/pagers (`regions`, `streamed`, `pager` hooks). A late write after the title freed and reused a region would put unrelated bytes where `next` links live. Against it: the structure is small (about 20 x (4N+3) bytes) and a random write must hit `next` links of nodes in one chain to make a cycle; a cycle by garbage is less likely than by logic (C1) unless a whole block is overwritten. For it: the host does write title memory at a rate nobody has audited. The dump (section 6) settles it: garbage looks like pixel/audio/decompressed data, a logic cycle looks like valid small indexes.

**C3. Input the loop cannot take (GUESS).** (a) N such that 4N+3 > 65,535: the sentinels are stored as u16 (+0x5ba92a6/ad) and would alias real nodes; N = 2 x a runtime config number (+0x24b90d0, not read). If that number is host-dependent (memory size / console model) the structure would be broken from the start, but then the game would hang early, not at 2 h: unlikely as the sole cause. (b) a zero-size range: `ad5100` frees a node with valid links and size 0 into a free node whose "empty slot" test (size == 0) then lets the slot be reused for another free block (two live nodes in one slot): needs a zero-size allocation request, none was found on the paths read.

**Excluded by evidence**: a Larp HLE call that fails to return (no larp.exe frame on 35696; the others are idle waits); a memory leak or table fill in Larp (flat, 2.2); a GPU wait (the card is idle: 0 lists); the title's watchdog as a cause (it is the effect: it fires 30 s after the heartbeat stops, CODE COUNTS-CRASH-1).

## 6. The confirming tests (cheapest first)

**A. Two stack samples, env only (cost: 2 lines, one user session).** In `%USERPROFILE%\Desktop\Larp\bin\launch-stacks.ps1` (after line 51, the user's launch script, not Larp source) add:
```
$env:LARP_STALL_S = '7'          # Larp's stall dumper: says at 7 s, every thread's stack at 21 s (stall.rs:288-297: 3 x LARP_STALL_S)
$env:LARP_TITLE_WATCHDOG = '0'   # optional, see B: the title's 30 s watchdog is told to quit (this build: b99f876b, checked)
```
With the watchdog left on, the kill dump (`LARP_STACKS_AT_KILL=1`) at about 30 s is the second sample: if thread X is again at +0xad522d/+0xad523b/+0xad5233/+0xad5241 (the five instructions of the loop), **the spin is proved infinite** (today's single sample cannot). If X is elsewhere in the same call chain, it is an outer loop (a cycle in the destroy queue at +0x3f2eb60/+0x4f4b1d0, a different bug class: then the queue head list, 32-byte entries, is the corrupt structure).

**B. A frozen process to dump (cost: the same session; needs LARP_TITLE_WATCHDOG=0).** The process stays up. When Larp's stall WARN appears in `logs\play.log` run (elevated if needed): `rundll32 C:\Windows\System32\comsvcs.dll, MiniDump <pid> C:\...\freeze.dmp full` (MAX tried this too late in freeze 2: the watchdog had already ended it). Then read, with a small script over the dump (parse MINIDUMP streams: ThreadList for thread 35696's CONTEXT, Memory64List for memory):
1. image base (the log's `mapped at`), `R15` = node array base (cross-check: `*(base+0x908f020)`), `RDX` = the node being linked, `R8w` = the walked index, `CX` = limit (cross-check `*(u16*)(base+0x908f02e)`).
2. Walk `i = nodes[i].next` from `RDX+2` and print each index and its 20 bytes until an index repeats: that is the cycle. Print also `limit`, head/tail sentinels (base+0x908f030/032) and capacity (+0x908f01c).
3. Classify: (i) indexes small and valid, nodes of live objects -> C1 (title logic/race): the entry table at `*(base+0x908eff0)` (48-byte entries, refcount at +0x18) tells which handles own the cycle nodes and the object pointer at entry+0x28/obj+0x4d0 says which object; (ii) bytes look like texture / audio / decompressed asset data -> C2: then search the process for the destination of the last dstorage/XMA/copy-back writes covering that address (Larp's `regions`/`journal`); (iii) a chain that reaches 0xFFFF or leaves the array -> C3.
4. Read the two lock words (base+0x76b8e50, +0x76b8e70: owner thread id in the high 32 bits) to confirm 35696 holds them, and the title-main group counter (the `[g+0x48]` it waits on) to confirm the dependency of 3.

**C. Unattended confirmation of C1 only (GUESS-level, build needed):** none proposed before A/B, because a switch that serialises the two paths cannot be written without knowing which functions run on the other thread (U_Lim until B names it).

Neither A nor B changes anything the title sees (the quit flag B uses is the title's own flag; the stall dumper only suspends threads for a context read, `stacks.rs:164-186`).

## 7. The fix (smallest, after the cause is named)

- **Certain mitigation of the hang, any cause: bound the title's walk (I_Lim: Larp can do it, at the cost of a bad list).** Patch the loop at image+0xad522d..+0xad5241 (4 instructions + the `jmp`) with a jump to a cave that counts steps (limit = capacity, `[0x908f01c]`) and, when exceeded, exits as if `next` had reached the tail sentinel (`r8w = [0x908f032]`) so the function links the new free node before the tail and returns. Precedent in the same tree: `larp-base/apps/larp/src/hooks.rs:61-100` (`audio_mix_unlock`) and `settings_cave_bytes` (cave, displaced bytes compared before writing, hash-checked). It converts a permanent freeze into a continued session with a damaged list (later effects unknown: another free in the cycle, a leak of ranges, a wrong cell allocation, an eventual crash). It is not a fix of the corruption; label it a mitigation and log each firing (a positive control: the patch must fire in a test with a hand-made cycle).
- **Root fix:** needs the dump (6B). If C1: serialise destroy and resize on a handle (a Larp detour that takes one lock around +0xad4f80 and +0xbc0380, or one that makes +0xad4fe0 clear the entry's size words and refuse a second free); if C2: the writer's route gets a guard; if C3: patch N's source or the u16 sentinel storage. Each would be checked for the console's contract by the usual KIT step (the title's own allocator invisible to the contracts: SILENT).
- **Not recommended:** `LARP_TITLE_WATCHDOG=0` as a "fix". It only removes the kill; the game stays frozen (README troubleshooting already states this: "a real hang then no longer ends by itself"). Using it as the user's default would turn each freeze into a process that has to be closed by hand.
- **Worth doing independently of the cause:** a second stack dump in Larp's stall path earlier than 60 s (the default `stacks()` call is at 3 x 20 = 60 s, after the title's 30 s kill, so the default build never prints it: MEASURED, freeze 2 needed the `LARP_STACKS_AT_KILL` switch). Setting `LARP_STALL_S` to 8 or less by default in `launch-stacks.ps1` is enough (no Larp change).

## 8. Why about 2 h (U_Lim; what is excluded)

- Not a leak, not a table that fills in Larp (flat measurements, and no Larp object on the chain).
- Not a title counter that wraps at 2 h that I can find: the object pool's 15-bit generation (+0xad4768 area) advances per reuse of a slot, not per second; the sizes in the allocator are u32 over 109,000 units; the indexes are u16 (N-dependent, 3(a)). No timer arithmetic was found on the path read.
- Frame counters at the freeze: 321,986 and 256,462 (stall WARN lines), not equal, so not a frame-count threshold.
- Remaining: a rare race with a per-destroy probability (C1; about 2 h fits a rate of a few 1e-5 per destroy at tens of destroys a minute, GUESS), or a game-clock event, or the cumulative amount of streamed data (C2). The two cannot be told apart from the logs; test B can.

## 9. Does our build (integration 8017e85c5) share it?

- **The code: yes** (CODE). Same image (`victory-image-b99f876b74d4a77f.dll` = the same title build; COUNTS-CRASH-1 disassembled the same file), same allocator, same lock-free-check-then-act shape in the resize path, same loop.
- **The freeze: not shown** (MEASURED absence, not evidence of absence): no stack file or crash log of ours that I searched has a thread in +0xad4xxx/+0xad5xxx (regex `0xad[45]xxx` over `W\logs\`, `W\notes\` and the `bvh-runs\` folders of `rel045-dev2-check\cause-b1-rev`; the hits were NVIDIA `nvgpucomp64` offsets and unrelated statistics lines, none a title frame; other rig folders were not searched). The five 12-06 load hangs (110146, 122657, 190339, 193230 and COUNTS-CRASH-1's) ended in the same watchdog write but have **no stacks** (U_Lim whether they are this spin; their timing, 80-100 s, is another regime than 2 h, so I would not assume the same cause). The 12-06 stall dumps we do have are the DLSS PTX JIT (STALL-STACKS-1) and others, not this.
- Differences that matter: our build runs `VICTORY_LARP_HOLD`'s heartbeat feeding only during the render-phase creation (`phases_hook.rs`), not for the whole run; our thread placement/affinity differs from Larp's; our HLE of dstorage/XMA is ours. So C1's odds on our build are unknown; C2's writers are different code.
- How we find out at no cost: any long play of ours with `VICTORY_STALL_STACKS=10` (already in the release exe: two dumps in one stall, `stall.rs:1-30`, wired in `runtime.rs:278`). Whoever plays 2 h on it gets the answer for our code; no code change is needed.

## 10. Line-by-line check of the brief (asked vs delivered)

| asked | delivered | where | status |
|---|---|---|---|
| (1) what the stuck thread is doing | a 5-instruction walk down a u16-indexed doubly linked list inside the range-free +0xad5100, in the job "destroy a queued object", infinite only if the list is cyclic; one sample (needs test A to prove the loop) | 0, 2, 3 | done; "infinite" is CODE-inferred from one sample, labelled |
| (2) what title-main waits on and how it connects | WaitForSingleObject on the event of a job group whose outstanding counter is non-zero, inside the title's state-change event 2 listener (flush of the job system); the spinner is the only runnable thread so it is the thing the group waits for; Larp detour at +0x812620 on that path | 3 | done; the exact group membership of 35696's job is GUESS (needs the dump) |
| (3) root cause or ranked candidates with evidence | three ranked candidates and the excluded ones with evidence | 5, 4 | **candidates, not a proven root cause: U_Lim** (no memory of the allocator at the freeze exists on disk; evidence class named; test B closes it) |
| (4) smallest fix or confirming test, in Larp | test A (2 env lines, no build), test B (watchdog off + MiniDump + read the array), mitigation (bounded walk patch, spec) and root fix by class | 6, 7 | done for the test; the root fix is conditional on B, said in 0.6 |
| (5) does our build share it | code shared; no recorded instance; how to check at no cost | 9 | done |
| method: graphify first (notes, code, kit) | notes used first; code graph of larp-base does not exist (read by hand, said); kit/Exa not used with reasons | 1 | done, reasons given |
| disassemble the title around +0xad523b the way COUNTS-CRASH-1 / HOST-RT-3 did | objdump + `.pdata` function bounds + cross-references of the allocator globals and callers by byte scan | 2, 3 | done |
| is +0xad523b a spin on a flag/lock/counter/timer, what does it poll, who releases it | it is a pointer-chasing walk, not a flag/lock/counter/timer; nothing can "release" it: the data it reads must be repaired or the walk bounded | 2.2, 2.3 | done |
| is it an HLE service Larp emulates that could fail to signal | no: no Larp frame, no Larp object waited on by title-main, Larp's queues idle | 4 | done |
| why after about 2 h (counter, timer, handle table that wraps or fills: check sizes) | sizes checked: 109,000 units u32, handles u16 (N), pool generation 15 bits, frames not equal; nothing wraps at 2 h; remaining causes listed | 8 | done; the reason stays U_Lim |
| what larp.exe+0x6efc06 / +0x5dfbcb are | Larp's HLE `Sleep` of the title (Sleep(16) pollers at +0x3da3da9 and +0x1e951bb); no PDB, mapped by the matching Larp log line, not by symbol | 3 (last para) | done, resolution method stated |
| impossibility claims labelled | none made as H_Lim; U_Lim / I_Lim marked | throughout | done |
| deliverable: the stuck code explained, chain to title-main, ranked causes, cheapest confirming test, the fix, line-by-line check | all present | 2, 3, 5, 6, 7, 10 | done |
| write only the note + one WORKBOARD line | done; no source edit, no cargo, no game | | done |

## 11. Not verified

- That the loop is really infinite (one sample). Test A.
- The cycle itself, its nodes, and which of C1/C2/C3 made it (no memory of the title at the freeze exists). Test B.
- The identity of the title's data structure (what the 109,000 units are: no RTTI, no PDB, no strings tied to it). Only its shape is read.
- What state change title-main was handling and what triggered it (U_Lim).
- Freeze 1 (no stacks): only the signature (same watchdog address, guards lock last taken by "dstorage 5" 2 s before) is shared; that it is the same spin is a GUESS.
- Whether our five load hangs are this spin.
- The patch bytes for the bounded walk: specified, not written or tested (read-only task).
