# MAX-PORTS-1 (worktree build-max-ports, branch exp/max-ports from exp/max-freeze 3b20f0cdd; no exe built, no game run, nothing pushed)

## 1. XMem page-number recycle - 84214018f
- Source: Dont-DMCA-ME/VIctory-32FPS 108a8971 (same as avatarmanz#316 port). Not in any scout-apply/exp branch (only pr* branches and gurvan/razda remotes had it).
- Switch: VICTORY_PAGE_RECYCLE=1 (unset: numbers only grow, same code as before via take_with(n,false)).
- Conflict: only the test hunk (a 32-bit-heap test from the author's tree leaked into the 3-way apply; removed). Test extended with the switch-off case.
- Tests: xmem::page_numbers_freed_are_given_again... ok; modules::xmem + dstorage 58 ok.
- Judged by: log "page numbers reach the title's 21 bits: freed ones given again" (after ~124 GiB of allocations, long session) and no "XMemAllocatePhysicalPages: out of page numbers" warn. Short runs never show it.

## 2. Small-map open - ae7d3353c
- Source: Marker689/VIctory-NVIDIA 454043c5. Our tree has no open_unlocked; the hole is the same: unguard (watch.rs ~3880) and open_alone_finish (~3830) ignore a failed VirtualProtect over the block, then clear PROTECTED, so the write refaults.
- Switch: VICTORY_SMALL_MAP_OPEN=1: after the failure, open_small_map(block) walks VirtualQuery regions inside the block and makes committed read-only runs RW (never beyond the block). Marker opens only the faulting page's run; ours opens all committed read-only runs of the block (unguard has no fault address).
- Counter (always on, pure): note_refault(block) in the fault handler's opened path; warn at 8/16/32.. consecutive faults at one block base.
- Judged by: log "a write fault at the same block base refaulted N times" (base=0x..): present = hole hit (then run with the switch; line must vanish and no 100 % core). Absent = not hit.
- Not touched: other ignored VirtualProtect sites (~3371 restore path, 3299/3500/3539). Tests: a_block_with_a_smaller_mapping_opens_the_pages_that_exist ok; watch:: 71 ok.
- Conflict risk: another agent is editing watch.rs (three small hunks: new fns before open_alone_finish, unguard, open_alone_finish, handler `note_refault` line).

## 3. DirectStorage boost - 61a5287ae
- Source: Melsinus/VIctory-NVIDIA b8b55ab5. Our tree had NO worker priority at all (the boost only acts on below-normal workers), so I added the base: VICTORY_DSTORAGE_PRIORITY=below (from repository commit eccc9de1, without its worker-count switch).
- Switch: VICTORY_DSTORAGE_BOOST_MS=<ms> (author's name). DEVIATION: author defaults to 16; here unset = 0 = off (byte-identical old path). Needs PRIORITY=below too, else no-op. A run wants both: VICTORY_DSTORAGE_PRIORITY=below + VICTORY_DSTORAGE_BOOST_MS=16.
- Also: submitted stamp is taken when BOOST_MS>0. The author's debug->info change of the 5 s line is NOT taken; instead an info line "dstorage: workers leaving low priority for waiting requests" (boosts, most_waited_ms) every 5 s when the switch is on (launcher already has dstorage=debug/info logging).
- Tests: workers_leave_low_priority_while_requests_wait ok; dstorage module ok.
- Judged by: that info line (boosts > 0, most_waited_ms falling vs PRIORITY=below alone; author: p90 61 ms, max 618 ms) plus texture pop-in while driving.

## 4. QuasiForEver eac054cc launcher recipe (no code)
Their set: STORE_BESIDE=1, COPY_BESIDE=1, GUARD_LOOSE=1, GUARD_SPIN_US=30, SUBMIT_PRIORITY=2, HELPER_PRIORITY=1; CARD_AWAKE removed (with Reflex + frame generation).
At exp/max-freeze:
- STORE_BESIDE: exists (titlewrite.rs:78, copystat.rs), off unless asked.  COPY_BESIDE: exists (titlewrite.rs:70).  GUARD_SPIN_US: exists (watch.rs lock_spin / parse_spin_us).  CARD_AWAKE: exists (host/awake.rs, off unless asked).
- GUARD_LOOSE, SUBMIT_PRIORITY, HELPER_PRIORITY: NOT in our tree at all (grep of all crates; only VICTORY_PROCESS/STREAM/TARGET/TITLE_PRIORITIES and DSTORAGE_PRIORITY exist). Setting them does nothing.
Play-max-batch1.cmd sets none of the six, and not CARD_AWAKE (so nothing to remove; the -fg / -sweep launchers set it per the sweep). It does set GUARD_OUTSIDE=1, TITLE_PRIORITIES=0, TARGET_PRIORITY=1, and logs dstorage=debug.
Lines a perf launcher would add today (effective ones):
  set "VICTORY_STORE_BESIDE=1"
  set "VICTORY_COPY_BESIDE=1"
  set "VICTORY_GUARD_SPIN_US=30"
  (plus from this branch) set "VICTORY_DSTORAGE_PRIORITY=below" / set "VICTORY_DSTORAGE_BOOST_MS=16" / set "VICTORY_SMALL_MAP_OPEN=1" / set "VICTORY_PAGE_RECYCLE=1"
Inert until ported: GUARD_LOOSE=1, SUBMIT_PRIORITY=2, HELPER_PRIORITY=1 (do not add; port needs their commits read first). Do not set CARD_AWAKE with frame generation.
Marker689 f2541f31 (unlocked open for the proactive title-memory write): NOT covered by our split. guard_lock_split is used only in the fault handler (watch.rs ~4803, open_alone_here/open_alone_note); the proactive path writing(at,len) (~3920) and the other guards_timed() callers (~3967) take the guards' lock and call open(). VICTORY_GUARD_LOCK_SPLIT=1 therefore fixes only the fault path; the proactive path (what Marker measured: 240-byte copy waiting 13 ms) stays under the lock. Not ported (watch.rs being edited); the diff is 27 lines: open_unlocked_range() + a branch at the top of writing(), needs open_unlocked(block, at), which we lack (ours is open_alone_*), so it is not a copy-paste port.

## Overlap warning
WORKBOARD 00:00 SCOUT-APPLY-7 (exp/scout-apply-7, dc92ea938) ported the same two items (VICTORY_PAGE_NUMBER_REUSE = 108a8971, VICTORY_ONE_PAGE_BLOCK = 454043c5) under other switch names. exp/max-ports has them as PAGE_RECYCLE / SMALL_MAP_OPEN: pick one branch; do not merge both (same lines in xmem.rs and watch.rs). Items 3 (DSTORAGE_BOOST_MS) and the refault counter are only here.
