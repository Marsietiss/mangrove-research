# MAX-HOLDER-2: root of the 21:06:56 freeze in run 225603 (exe 9ebc75bb, exp/max-freeze 3b20f0cdd)

Read-only. Written 2026-11-29 about 23:25 PC clock. No code edits, no cargo, no game.
Sources: `bvh-runs\20261129-225603-max-batch1-series-s-play\victory.log` (ANSI stripped), `env.txt`, `dstorage.log` (`M` lines), `maxrun-1\freezelog.csv`, code at `3b20f0cdd` (`work\build-max-freeze`). All times are UTC.
`ntdll`/`KERNELBASE` offsets were resolved against the export tables of this PC's DLLs (file dates 2026-11-25, so they predate the run).

## 0. Short answer
- **Root holder:** thread **36700**, a **title worker thread**. It has no name, and its stack runs from the title's thread start `victory-image-b99f876b74d4a77f+0x2215eca`, the same start as 51808 and the other title threads. It is not one of our `victory-*` threads.
  - It wrote to a guarded 64 KiB block (`BLOCK = PAGE = 64 KiB`, `watch.rs:1275` and `:36`). Our vectored handler `install::on_write` took the guards' lock at **`watch.rs:4731`** (`let mut g = guards();`) and called `open` -> `unguard` -> **`VirtualProtect(block, 64 KiB, PAGE_READWRITE)`** (`watch.rs:3829`).
  - It then sat in **`NtProtectVirtualMemory`** while holding the guards' lock. The hold lasted about **4.24 s** (21:06:55.92 to 21:07:00.16).
- **Same holder as 21:01:17:** yes. It was the same thread (36700) at the same site (4731), with a hold of about 0.4 s. No stack was taken that time.
- **Why the kernel call took seconds: not shown.** The evidence points to **CPU starvation of a low-priority title thread** (a priority inversion on our user-mode lock). The other reading is memory-manager contention. Section 1.3 gives both.
- **Level 2 does not cover this root.** D1 and D3 are not in the chain. D4 only puts the map call first among the waiters. It cannot shorten the hold. The ON period shows the same chain once at a smaller scale: at 21:04:38 an **urgent** map-call take of the guards' lock waited **542.8 ms**, and the views' lock was held 546 ms (a 631 ms frame).
- **Proposed level 3:** no `VirtualProtect` under the guards' lock on the write-fault path. The code already exists as `guard_lock_split`. Level 3 forces it on and adds three guards (section 4).

## 1. Root (task 1)

### 1.1 What the log shows (quoted)
- `21:06:56.507 ... the guards' lock waited for 583 ms by thread 31556 "victory-aside" at crates\victory-gpu\src\watch.rs:1788; held by thread 36700 "" at crates\victory-gpu\src\watch.rs:4731 for 583 ms`. Nine more lines follow at the same moment, with waits of 526-584 ms. The waiters were 63016, 25484, 46132, 56780, 47992, 64188 and 44680 (title faults at 4731), 48008 "victory-heap-sync" (3016), and 51808 (4403).
- `21:06:58.017 ... stall 2 of at most 5: no frame begun for 2011 ms (frames begun 46869); the views' lock (mapping calls): held by 1 [51808 at ...xmem.rs:1448 2092 ms] ...; the mapping lock: held by 1 [51808 as writer at ...xmem.rs:1457 2092 ms] ...; the guards' lock: held by 1 [36700 at ...watch.rs:4731 2093 ms], waited for by 10 [...]; the page table's lock: held by 0`
- Thread lines (21:06:58.02):
  - `36700 "": ready, ran in the last 507 ms, holds the guards' lock (at ...watch.rs:4731, 2093 ms)`. It waits for none of the noted locks.
  - `51808 "": waiting on alert_by_id(37), not run in the last 507 ms, holds the views' lock ... (xmem.rs:1448), holds the mapping lock as writer (xmem.rs:1457), waits for the guards' lock (watch.rs:4403)`
  - Other threads that were **ready and had not run in the last 507 ms**: `23924`, `44048`, and `44680` (a guards' waiter in another title module, `victory-image-cb71456919aada87`). Process totals: 3 running, 5 ready, 199 waiting. No thread was in `push_lock`, `virtual_memory` or `page_in`.
- **Stack of 36700** (taken at 21:07:00.013): `ntdll+0x166de4 <- KERNELBASE+0xc229b <- victory_gpu::watch::unguard <- victory_gpu::watch::open <- victory_gpu::watch::install::on_write <- ntdll+0xc6df6 <- ntdll+0xc6595 <- ntdll+0x16a47e <- victory-image-b99f876b74d4a77f+0x4fb05b8 <- ... <- victory-image-b99f876b74d4a77f+0x2215eca <- KERNEL32.DLL+0x2dda7 <- ntdll+0xc9c5c`
  - The offsets resolve to `ntdll+0x166de4` = **`ZwProtectVirtualMemory+0x14`** (the instruction after `syscall`), `KERNELBASE+0xc229b` = **`VirtualProtect+0x3b`**, and `ntdll+0x16a47e` = `KiUserExceptionDispatcher+0x2e`.
  - So a title write at `+0x4fb05b8` faulted, our handler ran, and the thread was inside or returning from the protection syscall.
- **Stack of 51808** (21:06:58.208): `... Mutex::lock_contended <- take_spinning<Guards> <- guards <- title_memory_changed <- title_memory_remapped <- xmem::map <- xmem::XMemMapPhysicalPages <- victory-image-...+0x2216a22 ...`. It is the title's map call. Its host map is done, and it is waiting for the guards' lock in its notices while it holds PHYSICAL and the mapping lock.
- Release: `21:07:00.162939 ... the guards' lock got after 4136 ms by thread 51808 ... at watch.rs:4403`, and all 10 waiters got it within 1 ms of each other. Frame pacing `21:07:00.132 ... max_ms=4223.5`. `M` at 21:07:00 has the longest call 4,136 ms with 0 ms PHYSICAL wait.
- **Counters that tie the hold to the protection change** (same frame line, `21:07:00.088`; divisor about 7 frames):
  - `asking about title memory per frame ... 600.5 ms waiting for the guards, 599.3 ms changing protections`. Normally this reads 6-8 ms/frame (OFF2 median 6.0). The "changing protections" counter is `tally(8)`. It is added once per `unguard` (`watch.rs:3843`) and per guard-side protect, over that call's whole `VirtualProtect` time.
  - So about 599 x 7 ≈ **4.2 s of protection-change time** landed in that window, the same length as the hold.
  - `guards' lock per frame, all threads: 553 takes waited 6185.43 ms` (10 waiters x 4.1 s / about 7 frames).
- **Freeze counters:** `0 frames in 1006 ms; 0 hard faults/s, 0 faults/s` at 21:06:56.97 and 57.97. At 58.98: 0 frames, 466 hard faults/s, 16,497 faults/s. At 59.99: 0 frames, 0 faults. The whole process stopped touching memory, since every faulting thread was queued on our lock.
- **System (csv):** free RAM 1.66-2.05 GB. Game working set 15.84 GB against **24.2 GB private**, so about 8.4 GB is outside the working set. The working set fell from 16,489 MB to 15,840 MB between 21:06:50 and 57. System pages input went 3.6k/s -> **10.5k and 11.2k/s at 21:06:57-58** (42-46 MB/s), with game faults and game I/O at 0. The csv has no CPU column.

### 1.2 What watch.rs:4731 is
It is `install::on_write` (`watch.rs:4670-4775`), the vectored exception handler for write faults on blocks we made read-only.
- Under the guards' lock it runs `open(&mut g, at, at+1)` (`watch.rs:3624`). For one block that is not aliased and not being armed, that is `unguard(g, &[first])`. Otherwise it gathers the aliased views and runs `unguard(g, &blocks)`.
- `unguard` (`watch.rs:3810-3844`) clears the notes, then runs `VirtualProtect(block*BLOCK, BLOCK, PAGE_READWRITE)` for each block, a second `VirtualProtect` back if the old protection was not ours, and `lazy::keep_ahead` (which may call `VirtualProtect(PAGE_NOACCESS)`). All of this happens **while the guards' lock is still held**.
- `guard_lock_split=0` in this run (the frame line says so). With it set to 1, the one-block case does the protection change after letting go (`open_alone_note` / `open_alone_finish`, `watch.rs:3767-3795`).
- From the stack alone, I cannot tell which of the two `open` paths 36700 took: both show `open <- unguard`.

### 1.3 Shown vs inferred
**Shown:**
1. The holder is title thread 36700, inside our fault handler, holding the guards' lock at 4731 for about 4.24 s.
2. When its stack was taken, it was in `NtProtectVirtualMemory` called from `unguard`. It waited on no other noted lock (none of PHYSICAL, the stripes or the page table), on no fence, and on no submit lane. Its stack has no `WaitForSingleObject` or futex frame.
3. The range was one 64 KiB block per `VirtualProtect` (`BLOCK`), not a big range. It was not a `VirtualQuery`.
4. The protection-change counter rose about 75x in exactly that window.
5. 36700 was "ready", not waiting, when sampled. Three other threads in the process were ready and had not run for at least 507 ms.
6. The holder's stack took about 1.8 s to get. 51808's stack line printed at 58.208 and 36700's at 00.013, while the next nine took 2-48 ms in all. `stack_of` suspends the thread and reads its context (`stacks.rs:136-200`). That call returns only once the thread has actually been suspended, so the thread was not reaching a point where the suspend could take effect.

**Inferred (leading): CPU starvation of a low-priority title thread that holds our lock (priority inversion).**
- `env.txt` has **`VICTORY_TITLE_PRIORITIES=0`**, so title threads keep the priority the title asks for, idle included.
  - The code's own note (`kernel.rs:409-417`): "Six of the title's threads run at 'idle' ... such a thread ran once in four seconds or so, when the host's scheduler took pity."
  - The 4.24 s hold fits Windows' starvation boost, which lifts a thread that has been ready for about 4 s.
  - "Ready", the slow suspend, and the other ready-not-run threads all fit a thread that is runnable but not scheduled. Kernel push-lock waits are boosted by Windows (AutoBoost). Our futex mutex is not, so a waiter's priority never reaches the holder.
- **Not shown:** 36700's priority and affinity, and the PC's CPU load. `stack_of` drops the priority, base priority and affinity that `frames_of` already reads, and the csv has no CPU column.
- **Alternative:** memory-manager contention. The call would be blocked inside the kernel on the working-set or address-space lock, held by a trim or page-in under RAM pressure (2 GB free, WS shrinking, the page-input burst at 57-58). It is weaker: no thread was in `push_lock` or `virtual_memory`, and the holder was "ready". It does not explain the other ready-not-run threads.
- **Both readings have the same fix shape:** no kernel call while holding the guards' lock.

### 1.4 21:01:17 (OFF1)
- `21:01:17.921 ... waited for 516 ms by thread 56780 ... held by thread 36700 "" at ...watch.rs:4731 for 106 ms`, plus 4 more waiters at 515 ms. At `21:01:18.021`: 51808 at 4403 waited 593 ms, holder 36700 for 209 ms. At `21:01:18.222`: all 6 waiters got it within 1 ms (773-799 ms).
- That gives **the same thread, the same site and the same victims** (51808's map call, victory-aside, heap-sync, title faults). 36700 took the lock at about 17.81 and let go at about 18.22, a hold of about 0.41 s. Someone else held it for the 0.4 s before that, which the log does not name.
  - `on_write` can take, drop and retake the lock up to 3 times (`watch.rs:4712-4760`), so that someone may also have been 36700.
- Counters: `25.0 ms changing protections` per frame at 21:01:18, against 3.2-4.0 around it, and pacing `max_ms=833.9`. `M` 21:01:18 has the longest call 798 ms.
- No stall dump (under 2 s), so there is no stack. That the hold was spent in `VirtualProtect` is inferred from the counter.

### 1.5 Chain (21:06:55.9-21:07:00.16)
1. Title worker 36700 faults on a guarded block and takes the guards' lock (4731). It then stays in `VirtualProtect` for about 4.2 s.
2. Waiting behind it:
   - 7 title threads faulting at 4731.
   - `victory-aside` in `look_at_holes`, inside `draw::heap_buffer_pass` (1788). This is the heap pass the title's list close waits for.
   - `victory-heap-sync` in `sync_heaps -> writes_with` (3016).
   - Title map thread 51808 in `XMemMapPhysicalPages -> title_memory_remapped` (4403). It holds **PHYSICAL (xmem.rs:1448) and the mapping lock as writer (1457)** for 4.1 s.
3. No frame begins for 4.2 s.

## 2. Does map_decouple=2 address it? (task 2) **No, it only reorders the queue behind it.**
- **D1** (whole-free walk before the guards' lock) is not in the chain: the holder is a write fault, not a free. In the ON period, **0 whole frees were walked** in all 195 `map decouple=` lines, so D1 never fired.
- **D3** (copy batches per range under PHYSICAL) is not in the chain: the PHYSICAL holder is `XMemMapPhysicalPages` (1448), not `map_aliases`. D3 is aimed at the separate PHYSICAL-wait shape. OFF1 had 8.1 s of it, but OFF2 (level 0) also had only 349 ms (section 3), so the drop cannot be credited to D3.
- **D4** (urgent takes): 51808's take at 4403 is inside a title map call, so at level 2 it is urgent and polls (`guards_urgent`/`take_urgent`, `watch.rs:2280-2330`).
  - Urgent only gets it the lock ahead of the other 9 waiters once 36700 lets go. All 10 got it within 1 ms anyway (00.16299-00.16304). D4 cannot shorten 36700's hold, and the map call still needs the guards' lock for its notices before it returns, at every level.
  - **The 21:06:56 chain would have frozen at level 2 for the same 4.1 s.**
- **Direct evidence from the ON period:** `21:04:38.749 map decouple=2 per 1.4 s: ... held at most 546.22 ms; ... 1077 urgent guards' takes found it held, waited 573.07 ms (the longest 542.84 ms)`.
  - In the same seconds: `M` longest call 546 ms with 0 ms PHYSICAL wait, `398.66 ms` guards' waits per frame, `65.8 ms changing protections` per frame (median 7.8), and pacing `max_ms=631.1`.
  - So the same chain ran with D4 on: a guards' holder held about 0.54 s while protections changed, and the urgent map call waited it out.
  - The holder was not named. The freeze holder checks every 100 ms for waits over 500 ms, and a 542 ms wait falls inside one tick, so it was missed. That is why the "no wait over 500 ms in ON" filter came back empty.
- **Possible cost of D4 under starvation (not measured):** urgent waiters call `yield_now`, and other takers yield for up to 1 ms while an urgent one waits. That is CPU churn while a low-priority holder needs CPU. The ON period's guards' waits per frame were the highest of the three (median 42.0 against 13.2 and 33.5), but the scenes differ.

## 3. OFF vs ON (task 3). One run, minutes each, different scenes: not a verdict.
| | OFF1 20:58:49-21:03:13 (264 s) | ON =2 21:03:13-21:06:31 (198 s) | OFF2 21:06:31-21:09:50 (199 s) |
|---|---|---|---|
| Zero-frame seconds (freeze counters) | 0 | 0 | **4** (21:06:56-21:07:00) |
| Seconds with ≤10 frames | 2 | 1 | 6 |
| Pacing windows (about 5 s each, max only) with max >200 / >500 / >1000 ms | 3 / 1 / 0 | 2 / 1 / 0 | 3 / 2 / 1 |
| Worst frame (pacing max) | 833.9 (21:01:18) | 631.1 (21:04:39) | **4,223.5** (21:07:00); 930.6 (21:06:44) |
| Pacing mean of means | 43.8 ms | 51.1 ms | 52.0 ms |
| Guards' lock waits per frame, all threads: median / p90 / max | 13.2 / 32.1 / 303.2 | 42.0 / 86.2 / 398.7 | 33.5 / 69.0 / 6,185.4 |
| "Changing protections" per frame: median / max | 4.0 / 25.0 | 7.8 / 65.8 | 6.0 / 599.3 |
| `M` longest map call | 798 ms (21:01:18) | 546 ms (21:04:38) | 4,136 ms (21:07:00) |
| `M` seconds with a call >100 ms | 8 | 3 | 1 |
| `M` PHYSICAL wait: total / seconds >50 ms | 8,094 ms / 23 | 349 ms / 0 | 349 ms / 0 |
| `M` copy-batch ms total | 9,233 | 4,571 | 2,185 |
| Freeze-holder long-wait lines | 6 (21:01:17-18) | 0 (one 542.8 ms wait missed by the 100 ms tick) | 11 (21:06:56) |
| Host ms/frame median | 41.8 | 52.1 | 45.8 |
| Draws/frame median (range) | 4,064 (638-8,021) | 5,788 (2,369-9,916) | 4,661 (2-7,212) |

ON only (`map decouple=2` lines, 195):
- The views' lock waited at most 34.3 ms in a second, the longest single wait 31.3 ms.
- "Held at most" was 546.2 ms (21:04:38). It was over 100 ms in 4 seconds (21:04:38, :40, 21:05:11, :18).
- Whole frees walked: 0.
- Urgent takes that found it held: 248,400 (about 1,250 a second). The longest urgent wait was 542.8 ms; others were 153.5, 100.7 and 65.9 ms.

Reading:
- Guards'-holder events happened in all three periods: 0.41 s in OFF1, 0.54 s in ON, 4.24 s in OFF2. Only their length differed.
- The PHYSICAL-wait type (D3's target) was large in OFF1 and small in both ON and OFF2, so the scene explains it as well as the switch.
- ON had more draws and higher ms/frame. That is the scene, not a cost that can be shown.

## 4. Smallest change that removes the root (task 4). Not written; the design only.
**`map_decouple=3` = level 2 + "no host protection change under the guards' lock on the write-fault path".** The mechanism is already in the tree: `guard_lock_split` (`GUARDLOCK-1.md`, commit b301d6eb7, with the free-wait fix).
1. **`watch.rs:4732`:** `let alone = guard_lock_split() && open_alone_here(&g, block);` becomes `let alone = (guard_lock_split() || map_decouple() >= 3) && open_alone_here(&g, block);`.
   - The notes change under the lock, as now (`open_alone_note`, 3767). The `VirtualProtect`/`keep_ahead` runs after `drop(g)` (`open_alone_finish`, 3778).
   - The level is read once per fault. `perf::MAP_DECOUPLE` takes choice "3", and the `map decouple=` line gains the count of openings made outside the lock.
2. **`wait_opening` (`watch.rs:3740-3755`) at level 3:** after 20 ms of spinning and yielding, sleep 0.2 ms between looks, the same rule as `take_urgent`. Note the wait in `holders` as a pseudo-lock "an opening".
   - Today it spins and yields forever. If the opener is a starved idle-priority thread, every waiter for that block burns CPU.
   - `title_memory_changed` waits here **while holding PHYSICAL** (`watch.rs:4630-4633`, called from `xmem.rs` under 1448). A map over the block being opened would still convoy, now only for that one block, and it must be visible in the log.
3. **Counter line at level 3 (diagnostics):**
   - Faults that still took the locked path (aliased or arming blocks), with the longest `unguard` time.
   - Any single protection change over 50 ms, with thread id, priority and whether under the lock.
   - If the remaining locked path shows long holds, the next step is moving aliased openings out too. That is riskier: Biskwit 7dfa5eb9 lost a write doing that without the lock.

What it must keep (already the split's rules, `watch.rs:3676-3700`):
- **Writes not lost:**
  - `protected`, `clean` and `PUBLISHED` are cleared under the lock before the page turns writable.
  - `PROTECTED` and `OPENING` stay set until `VirtualProtect` is done, and nobody re-arms a block while its `OPENING` bit is set (`guard` treats it as written; `protect_alias` refuses it).
  - A second fault on the block, `writing`/`kernel_writing`, `title_memory_changed` and `title_memory_freed` wait for the bit, so no late protection lands on new or freed memory.
- **Ordering:**
  - The notices of a map call still run under the guards' lock before the call returns.
  - Nobody waits for an opening while holding the guards' lock. Every wait site drops `g` first, as at 4630-4633.
  - No new lock and no lock-order change. Level 0 must stay byte-for-byte the old path, and level 3 off must equal level 2.

Targeted tests (in `watch`; with `map_decouple_here(3)` and at 0/1/2 for "same as before"):
- The 3 split tests and the free test at level 3: `a_block_opened_outside_the_lock_is_not_guarded_again_before_it_is_writable`, `faults_opening_alone_race_askings_without_a_lost_write`, `no_write_is_lost_between_askers_when_faults_open_alone`, `freeing_waits_for_a_block_being_opened_outside_the_lock`. Loop them 500x, as HANDOFF-GUARDLOCK asks, because of the unexplained early 4/40 failures.
- New `a_slow_protection_change_does_not_hold_the_guards`:
  - A test-only delay of 500 ms in `open_alone_finish`.
  - While it runs, `guards()` from another thread succeeds in < 50 ms, and an asking over other blocks completes.
  - `title_memory_changed` over the opening block waits until it is writable and then forgets it.
  - A writer thread writing the block meanwhile loses no bytes.
  - Level 0 waits about 500 ms (it shows the old behaviour).
- New `wait_for_an_opening_sleeps_after_20_ms`: an opener delayed 200 ms, the waiter's CPU time well under its wall time, then the holder line names the opening.
- xmem: `every_decouple_level_maps_the_same` extended to level 3.

Next-run logging (cheap, needed to tell the two readings in 1.3 apart):
- In the stall stack lines, print the priority, base priority and affinity that `frames_of` already returns (`stacks.rs:150-203`; `stack_of` drops them).
- Repeat stall dumps while a stall lasts (MAX-HOLDER-1's check also asked for this).
- Have the freeze holder check waits at 50 ms instead of 100 ms around 500, or note "longest wait since the last look", so a 542 ms wait is not missed.
- Zero-code follow-up if the holder shows priority 1-4: `VICTORY_TITLE_PRIORITIES` unset. That restores the clamp that lifts title IDLE/LOWEST threads to BELOW_NORMAL (`kernel.rs:418-426`). It is launch-time only, it is part of the NX1 perf recipe, and it needs its own A/B for frame time.
- Kit (GDKX) not needed: the console has no guard faults. This is an artefact of the host emulation.
