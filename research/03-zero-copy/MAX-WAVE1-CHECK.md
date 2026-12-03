# MAX-WAVE1-CHECK: lxcky77's zero-copy Wave 1, built and run on Windows + RTX 5080 (2026-11-30)

Kit: GDKX 10.0.26100.9661 (paraphrased, nothing copied). Checked: the five branches lxcky77 pushed to Chezzuss/VIctory,
at their tips. Rig: RTX 5080, driver 616.56, Windows 11 26200 (the stage 0 rig). No game was launched. Every card test ran
alone, with no game on the card (checked before and after each one). Nothing was committed or pushed; the branches are
untouched.

**Verdict: Wave 2 is not ready to run. Task E is ready for a game run now. Tasks A, B and C need the changes in section 7
first, and `VICTORY_ZERO_COPY=1` must not be used in a game until then: the merge pass loses title bytes on this card,
and a landing that changed most of its dwords costs 67 to 171 ms of GPU time per 8 MiB. Both have a measured fix: masked
stores lost 0 bytes, and laid out one thread per dword they land the same 8 MiB in 0.44 ms.**

## 1. Per task

| Task | Tip | Builds on Windows | Shader compile | Software tests (pass / fail / ignored) | RTX 5080 | Defects | Before Wave 2 |
|---|---|---|---|---|---|---|---|
| **A** merge shader | `69211a347` | yes | FXC `cs_5_1`: narrow and wide compile at the first try, 0 errors | **21 / 0 / 1** (12 model, 8 WARP, 1 stamp check) | **Byte race FAILS, 3 of 3 runs: 84,878 / 105,062 / 106,897 CPU stores undone** (section 2) | 3 (1 loses bytes) | Masked stores, no read of title memory; new store pattern; new race pattern |
| **B** title pages as heaps | `203cb8780` | yes | - | `inplace`: **20 / 4 / 5**, 4 of the 5 new WARP tests fail. `parts_logic` 10 / 0. `xmem` 30 / 0 / 1 (the 3 new ones pass) | Part test: fails at the default on its last assert, **passes with `VICTORY_BURY_LAG=0`**: store, compare-exchange, aliases, protect / unmap / remap, evict / make resident are all right on the card. Commit-leak test: cannot decide (section 4) | 7 | Open parts on today's reserve pool; fix or drop the private path; tests green on Windows |
| **C** hook points (already in `-stage1`, not in the summary) | `0e5e09035` in `bae627057` | yes | Its flags shader compiles (FXC) | `plan` 10 / 0. WARP **0 / 4** as pushed; 4 / 0 with a one-line test fix plus `VICTORY_ZERO_COPY_PRIVATE=1` | none of its own | 2 | Tests green; no game run on the CAS pass |
| **D** stage 2 design | `ece40e7d3` | docs only | - | - | - | stale in 3 places | Update to the stage 0 facts |
| **E** copy-back counters | `1a694be59` | yes | - | **10 / 0 / 0**; registry: `perf` 5, `modmenu` 48, `registry` 1 pass | needs a game run (ours to do) | 0 | Nothing. Ready |

Existing suites that the branches touch, all green: on `-stage1` `titlewins` 13, `land` 8 (1 ignored), `texback` 3,
`shadow` 81 (1 ignored), `perf` 5, `modmenu` 48, `registry` 1, the `switch` filter 31; on the counters branch `titlewins` 9,
`land` 8, `texback` 3, `shadow` 81. The full `victory-gpu` suite was not run (game runs were queued all afternoon).

## 2. Task A on the card: the byte race

The branch's own test, `card_cpu_byte_stores_during_the_pass_are_never_lost` (2,000 landings of one 64 KiB piece; a CPU
thread stores every other byte of the same dwords all the while), unchanged:

| Run | Result | CPU stores undone | Time |
|---|---|---|---|
| 1 | FAILED at `zerocopy_merge/tests.rs:910` | 84,878 | 5.8 s |
| 2 | FAILED, same line | 105,062 | 5.6 s |
| 3 | FAILED, same line | 106,897 | 5.5 s |

The same harness, counting instead of asserting (a scratch test, not in the branch), and a masked-store variant of the
pass in it. 2,000 landings per run:

| Pass | Bytes the card owns | Run | CPU stores made | **CPU stores lost** | CAS misses | Dwords given up | Card bytes wrong | ms per landing (wall) |
|---|---|---|---|---|---|---|---|---|
| branch (CAS + retry) | every other byte (the branch's test) | 1 | 383,247,462 | **104,699** | 303,923 | 0 | 0 | 2.86 |
| branch (CAS + retry) | every other byte | 2 | 345,787,923 | **89,497** | 267,979 | 0 | 0 | 3.24 |
| branch (CAS + retry) | every other byte | 3 | 373,677,746 | **97,502** | 286,500 | 0 | 0 | 3.43 |
| branch (CAS + retry) | one 16-bit half of each dword | 1 | 407,077,920 | **107,933** | 350,682 | 0 | 0 | 3.57 |
| branch (CAS + retry) | one 16-bit half of each dword | 2 | 403,308,680 | **108,954** | 346,702 | 0 | 0 | 3.58 |
| branch (CAS + retry) | one 16-bit half of each dword | 3 | 390,460,488 | **109,866** | 352,027 | 0 | 0 | 3.51 |
| **masked stores** (scratch) | one 16-bit half of each dword | 1 | 380,332,704 | **0** | - | 0 | 0 | 3.04 |
| **masked stores** (scratch) | one 16-bit half of each dword | 2 | 356,570,104 | **0** | - | 0 | 0 | 3.37 |
| **masked stores** (scratch) | one 16-bit half of each dword | 3 | 351,948,688 | **0** | - | 0 | 0 | 3.39 |
| masked stores (scratch) | every other byte | 1 | 241,340,372 | **0** | - | all (32,649,326) | none landed, as designed | 2.46 |

Reading:
- **The CAS pass loses 42 to 55 title bytes per 64 KiB landing** under a busy CPU writer: about one lost store for every
  three compare-exchange misses. The retries never run out (0 dwords given up) and the card's own bytes are always
  right, so nothing in the pass's counters shows the loss. Only the CPU side sees it.
- This is the stage 0 result (MAX-ZEROCOPY0.md, question 3) again, now in the branch's own harness: a compare-exchange
  by the card on the PC's memory is atomic among the card's threads, not against a CPU store. The model test and the
  WARP test pass because there both sides are CPU code. They cannot catch this.
- The lost share of all CPU stores is small here (0.026 %) because the pass runs for a small part of each 3 ms round.
  Stage 0's 1 % counted only stores made while the card was merging. The two numbers measure the same fault.
- **Masked stores: 0 lost in 3 runs** (1.09 billion CPU stores, 98 million dwords landed, every card byte right), where
  the CAS pass lost 107,933 to 109,866 on the same pattern.
- The race ran the masked stores in the branch's layout (one group a piece). The one-thread-per-dword layout of
  section 3 uses the same stores; race it again once it is the real pass.
- The branch's pattern (card and CPU bytes alternating) puts a CPU byte beside every card byte in its 16-bit half. HLSL
  has no 8-bit store, so the masked pass leaves all of it to the CPU and sets the piece's unlanded bit: 0 lost, 0
  landed. A lone changed byte is the CPU's. The race test's pattern must change with the pass (section 7).

## 3. Task A on the card: what the pass costs

128 pieces of 64 KiB (8 MiB) of title memory opened in place. The card side is in the card's memory, as in a game.
GPU time by timestamp queries, best of 5. Scratch test `max_card_timing_8mib`.

Each cell: GPU ms with the reference (`held`) in the PC's memory, as Task C has it / with the reference in the card's memory.

| Pass | Dispatch | Every dword of 8 MiB | 1 MiB, in 64 KiB runs | 0.5 MiB, 1 dword of 16 | 32 KiB, 1 dword of 256 | Nothing changed |
|---|---|---|---|---|---|---|
| **branch (CAS)** | 1 group a piece, 64 threads loop | **148 / 67** | 13.9 / 7.4 | 4.8 / 3.8 | 0.31 / 0.17 | 0.158 / 0.016 |
| **branch (CAS), `WIDE`** | 1 group a piece, 256 threads loop | **171 / 82** | 14.3 / 7.4 | 2.4 / 2.0 | 0.29 / 0.13 | 0.158 / 0.008 |
| masked stores | 1 group a piece, 64 threads loop | 116 / 76 | 11.2 / 10.8 | 0.67 / 0.32 | 0.26 / 0.10 | 0.158 / 0.016 |
| masked stores | 1 group a piece, 256 threads loop | 179 / 95 | 12.4 / 11.4 | 0.69 / 0.31 | 0.24 / 0.09 | 0.158 / 0.008 |
| masked stores | 64 groups a piece, 1 thread per 16 B | 178 / 90 | 17.1 / 10.8 | 4.4 / 4.2 | 4.2 / 4.2 | 0.158 / 0.007 |
| masked stores, 16 B all changed as one `Store4` | 64 groups a piece, 1 thread per 16 B | 153 / 68 | 7.8 / 4.0 | 4.5 / 4.2 | 4.3 / 4.1 | 0.158 / 0.007 |
| masked stores | 256 groups a piece, **1 thread per dword** | **16 to 23 / 16 to 22** | 2.1 to 2.7 / 2.0 to 2.7 | 17 to 23 / 17 to 23 | 4.4 to 5.4 / 4.2 to 5.3 | 0.158 / 0.018 |
| **masked stores, bitmap and counts in the card's memory** | 256 groups a piece, **1 thread per dword** | **0.44 / 0.16** | 0.19 / 0.02 | 0.66 / 0.29 | 0.20 / 0.03 | 0.158 / 0.018 |

Every run landed every byte right. The rows of the branch's pass and of the first masked variant came out the same in
four separate runs of the test (within 8 %). For comparison, stage 0 measured dword stores into an imported part, one thread per dword in address order, at 0.17 ms for
8 MB, and a compare-exchange per dword at 1.05 ms.

Reading:
- **A landing where most dwords changed is far too slow in the branch's pass: 67 to 171 ms of GPU time for 8 MiB**, in
  the flight's own list, in front of its fence. Stage 0's stores took 0.17 ms for the same bytes. Sparse changes are
  fine (0.1 to 0.7 ms with masked stores; the CAS pass needs 2 to 5 ms for 0.5 MiB of scattered dwords).
- **The cost is in how the stores are laid out, not in the atomics.** Masked stores in the branch's layout (each thread
  takes 16 bytes, then jumps `THREADS` x 16 bytes) are no faster than the CAS: 76 to 179 ms. Giving each thread one dword,
  so that the threads of a group store 64 dwords in a row, drops the dense case to 16 to 23 ms, and one 16-byte store
  per thread does not help. Why 16 bytes per thread is slow is not established here; the measurement is.
- **What remains then is bookkeeping, not stores.** That variant runs 256 groups a piece, and each group that wrote
  something does two atomics on the bitmap and the counts, which are in the PC's memory: 0.25 to 0.35 us each. The same
  time appears when only 1 dword of 16 changed (every group still writes), a quarter of it when 1 group in 4 writes,
  0.02 ms when none does. The branch's one group a piece hides this (128 groups here), but Task C's slot buffers are in the
  PC's memory too (`host/zerocopy.rs:214`, `:382`), so every piece that lands pays two or more such atomics.
- **With the bitmap and counts in the card's memory, the same pass lands 8 MiB of dense change in 0.44 ms, and in
  0.16 ms with the reference on the card too**, every byte right. That is stage 0's number, about 340 times less than
  the branch's pass under the same conditions (148 ms), and it beats the branch's pass in every column where
  something changed.
- **In the branch's layout the reference in the PC's memory doubles the dense cost** (148 against 67 ms, 116 against
  76): every changed dword is stored twice over the bus. Reading 8 MiB of it costs 0.158 ms, against 0.008 to 0.018 ms from the card's memory.
- What this asks of the pass (item 2 of section 7): one thread per dword, in address order; the bitmap and counts in
  the card's memory, copied out once after the pass; and, for the last 0.3 ms, the reference on the card or written
  back by one copy at the end, not by a store per dword.

## 4. Task B on the card

| Test | Default | With `VICTORY_BURY_LAG=0` |
|---|---|---|
| `rtx5080_part_heap_uav_cas_aliases_refute3_and_residency` | FAILED at `inplace.rs:3024` (locked bytes 2,097,152, expected 0), after every hardware step had passed | **passed** (0.19 s) |
| `rtx5080_part_heap_no_commit_leak_after_exit` | 5 runs: 2 failed, 3 passed | 2 runs: 1 failed, 1 passed |

- The first test's hardware steps are all right on the 5080: a 2 MiB part on our view of a committed section, one
  address for two title views, shader store and compare-exchange seen through both, the title's view protected,
  unmapped and remapped under the open part, evict and make resident. It fails only on the budget count, which is
  defect B1.
- The commit-leak test cannot decide anything on this PC. It compares the whole system's commit before and after a
  child process, with a 16 MB threshold, while other agents build: the child that opens **nothing** moved the system's
  commit by -997 to +919 MB across the runs. No leak is shown and none is ruled out. It needs a quiet machine, or many
  alternating runs compared by their medians, or a much larger set of parts.

## 5. Defects (real ones; file:line at the pushed tips)

| # | Sev | Where | What | Seen how |
|---|---|---|---|---|
| A1 | **P0** | `zerocopy_merge.rs:124-148` | The merge reads title memory and writes it back with `InterlockedCompareExchange` and retries. On the 5080 that undoes CPU stores made beside the card's bytes | Section 2: the branch's test fails 3 of 3 |
| A2 | **P1 perf** | `zerocopy_merge.rs:209-226` (store pattern), `host/zerocopy.rs:328` (reference in the PC's memory) | A landing where most dwords changed costs 67 to 171 ms of GPU time per 8 MiB. One thread per dword, with the bitmap and counts on the card, lands the same bytes in 0.44 ms | Section 3 |
| A3 | P1 test | `zerocopy_merge/tests.rs:824-922`, `model.rs:979-1050` | The race test's pattern (alternate bytes) cannot be landed by masked stores, and the model and WARP versions can never fail for A1 | Section 2 |
| B1 | P1 | `inplace.rs:501-507`, `:577`, `:606`, `:628`, `:1086`, `:1110`; `host.rs:708-719`, `:826-831` | Locked bytes are given back only when `host::retire` drops the heaps, and that waits 64 submissions by default (16 on low RAM). Three WARP tests (asserts at `inplace.rs:2654`, `:2756`, `:2843`) and the card test (`:3024`) fail on it; all pass with `VICTORY_BURY_LAG=0`. In a game `trim_parts_for_pressure` (`:586-609`) compares a count that still holds the retired bytes, so under pressure each tick evicts more than it needs to | Run |
| B2 | P0 with `VICTORY_ZERO_COPY_PRIVATE=1` | `inplace.rs:611-630`; `xmem.rs:689-691`, `:699-701`, `:2696-2706` | `title_memory_freeing` only retires a private part. The heap is still open when the title's `VirtualFree` runs, which then fails with error 87 (stage 0; the in-place probe prints "decommit inside false" on WARP too). Two call sites ignore the result (the block leaks), the third returns FALSE to the title | Read |
| B3 | P0 with `VICTORY_ZERO_COPY_PRIVATE=1` | `inplace.rs:612-617` against `:868-892`, `:948` | A free that finds the three counters at 0 returns without raising the epoch. A thread between its cache miss and `PrivateOpeningGuard::enter` then opens the heap just before the free | Read |
| B4 | P1 | `inplace.rs:898-907`, `parts_logic.rs:194-197` | `VirtualQuery` gives the page of `va` as `BaseAddress`, not the start of the committed run. Any address outside the first 4 KiB of its 64 KiB block is refused. `warp_private_memory_gpu_of_and_freeing_invalidation` fails on it at `inplace.rs:2890` | Run: `va base+0x2000, region base+0x2000 +0x3fe000` |
| B5 | P1 design | `inplace.rs:645-651`; `perf.rs:907` | Parts open only on `SEC_COMMIT` sections, so pool memory needs `VICTORY_POOL_COMMIT=1` (5.8 GB of commit). Stage 0 (1c) measured that a part opens on today's reserve pool when all its pages are committed | Read |
| B6 | P2 | `inplace.rs:563-580` | `evict_idle_parts` has no caller (marked for Task C, which did not add one). With no memory pressure the 512 MiB budget fills and stays full | Read |
| B7 | P2 | `parts_logic.rs:94`, `:999` | `0x800705AD` is error 1453. The commit limit is 1455, `0x800705AF`, so that refusal is cached for good | Read |
| C1 | P1 test | `shadow.rs:6734-6751`, `:6381`; `lazy.rs:106`; `host/zerocopy/tests.rs:160`, `:162`, `:193-203` | All four WARP hook tests fail. `Shadow::carded_over` leaves `lazy` at 0, and `lazy::on()` is true in test builds, so `lands_in_place()` is false and nothing is planned. Three of the four also use private title memory, which `203cb8780` switched off | Run |
| C2 | P2 | `host/zerocopy.rs:659-667`, `:691-692`; `titlewins.rs:106-116` | With the switch off: every landing still takes the `OWNERS` mutex twice, and the stamp table now comes from `VirtualAlloc` instead of the heap. Behaviour is the same; the code path is not the old one | Read |

12 defects: 3 in A, 7 in B, 2 in C, none in E. Task B's teardown order and its commit and free paths were reviewed by a
second reader of the code. B1 and B4 are confirmed by runs; B2, B5, B6 and B7 I checked against the lines named; B3 is
read only, by both of us, and not reproduced.

Checked and found right in Task B (read, not run): the drop order is buffer, heap, then our view, on every path (each
part holds its own reference to the view, and the retire tuples are parts, view, budget); `section_gone` comes before the
handle is closed; no lock is held across a heap open; a section made again under an old handle starts with a clean cache;
no 32-bit truncation of offsets; with `VICTORY_POOL_COMMIT=0` the section is made with the same flags, call order and
error as before.

## 6. With the switches at 0

| Check | Result |
|---|---|
| `zero_copy`, `copyback_split` registered in both lists, default "0" | yes (`perf` 5, `modmenu` 48, `registry` 1, `copyback_split` switch test pass) |
| `VICTORY_POOL_COMMIT` unset | Same section flags, order and error as the base (read). `xmem` 30 / 0 |
| `VICTORY_ZERO_COPY` unset | Nothing opened, planned, recorded or logged (read; `plan::with_the_switch_off_nothing_is_planned_or_opened` passes) |
| Existing landing tests | `land`, `texback`, `shadow`, `titlewins` all pass on both branches |
| Not identical to the base | C2 above. Three new `title_memory_freeing` calls in `xmem` (3 atomic loads each when nothing is open; with the older `VICTORY_INPLACE` on they now also let go of in-place copies at those frees). `inplace::tick` reads one counter more. The frame line swaps 12 counters. On Wine only, `whole_committed` skips a count |

So: same behaviour by the tests and by reading, but not byte-identical code. No game run was made to compare frames.

## 7. What must change before Wave 2

1. **A1: masked stores.** Store only the bytes the card changed, and never read title memory in the pass. A dword all
   changed: a 32-bit store. A 16-bit half all changed: a 16-bit store (shader model 6.2, dxc). A lone changed byte, a
   dword partly another piece's, and every changed dword of a piece whose block the title stamped after the put: left
   to the CPU, reference kept, unlanded bit set. The scratch pass in `MAX-WAVE1-masked-scratch.rs` does exactly this
   and lost 0. It needs dxc at build or first use; FXC cannot make a 16-bit store.
2. **A2: the store pattern**, from the numbers in section 3: one thread per dword in address order where a piece
   changed densely, the bitmap and counts in the card's memory, and the reference not stored per dword over the bus.
   The last scratch variant does this and needs 0.44 ms for 8 MiB of dense change. One thing it does not solve: it
   looks at the stamps once per group, so 256 times a piece; look once per piece (a small pass first, its result on
   the card).
3. **A3: the race test.** The card owns whole 16-bit halves; a second case asserts that lone bytes are left to the CPU.
   Keep the card test as the gate: the model and WARP runs prove the rule, not the hardware.
4. **B5: open parts on the reserve pool.** Open a part where the section's committed bitmap covers it (or commit just
   the part through our view first). Keep `VICTORY_POOL_COMMIT` for what still refuses.
5. **B2, B3, B4: the private path.** Either fix all three (wait for the card, then drop the heap inside
   `title_memory_freeing`; one gate around open and free; query from the allocation's base) or take the path out until
   it is needed. It must stay off in games meanwhile.
6. **B1 and C1: tests green on Windows as pushed.** 8 of the new WARP tests fail today (4 in `inplace`, 4 in
   `host::zerocopy`). The patches are in section 8.
7. **Task C is merged ahead of this check.** It wires the CAS pass into flights. Leave `zero_copy` at 0 in every game
   run until 1 to 3 are in and the card race test passes here.
8. **E and `-stage1` both grow `SWITCHES` 93 to 94 and `perf::ALL` 73 to 74**: a small conflict when they meet (95 and 75).
9. **D**: the design still calls `VICTORY_POOL_COMMIT=1` a launch prerequisite (lines 78, 271, 286), treats stage 0 as
   open (lines 358, 370) and builds its phantom-write case on the CAS pass (line 233). Stage 0 has answered the first
   two; the third changes with item 1.

## 8. Patches and suggestions

**C1, one line** (`shadow.rs`, in `Shadow::carded_over`, before the `Arc::new`): with it and
`VICTORY_ZERO_COPY_PRIVATE=1` the hook tests are 14 / 0.

```rust
        shadow.watched = AtomicU8::new(1);
        // `lazy::on()` is true in test builds; 1 = lands as before.
        shadow.lazy = std::sync::atomic::AtomicUsize::new(1);
```

The three hook tests on private memory should move to a committed section with a title view, as
`warp_two_copies_of_one_page_land_in_waves` already does (that one passes with the line above alone).

**B4** (`inplace.rs`, `private_gpu_of`): ask about the run, not the page.

```rust
    let lo = (va & !part_mask).max(info.AllocationBase as usize);
    // query again at `lo`, check State / Type / Protect there, then:
    let bounds = parts_logic::resolve_private_part(va, len, lo, /* that query's */ info.RegionSize)
```

**B1**: keep a second counter of bytes retired and not yet dropped (add at each `retire`, subtract in
`LockedBytesGuard::drop`), trim on `locked - retiring`, and let the tests assert on that difference; or let the tests
run with a retire that drops at once when no host exists.

**B7**: `matches!(code, 0x8007_0008 | 0x8007_000E | 0x8007_05AA | 0x8007_05AD | 0x8007_05AF)`.

**B6**: in `inplace::tick`, when `locked + PART_BYTES > zero_copy_budget()`, call `evict_idle_parts`.

**A1**: the whole masked pass, its dxc build, the measured race harness and the timing test are in
`MAX-WAVE1-masked-scratch.rs` (beside this file). It is a child module of `zerocopy_merge/tests.rs`
(`mod max_scratch;` at the end of that file, the file itself at `zerocopy_merge/tests/max_scratch.rs`). The core:

```hlsl
// counts = (written, left to the CPU)
void land_dword(uint d, uint now, uint was, uint valid, inout uint2 counts) {
    uint changed = differ_bytes(now, was) & valid;
    if (changed == 0u) return;
    uint lo = changed & 0xFFFFu;
    uint hi = changed >> 16u;
    if (wrote_after != 0u || valid != 0xFFFFFFFFu || (lo != 0u && lo != 0xFFFFu) || (hi != 0u && hi != 0xFFFFu)) {
        counts.y += 1u;          // the CPU's: reference kept, unlanded bit set
        return;
    }
    uint at = title_at + d * 4u;
    if (changed == 0xFFFFFFFFu)  title.Store(at, now);
    else if (lo != 0u)           title.Store<uint16_t>(at, (uint16_t)(now & 0xFFFFu));
    else                         title.Store<uint16_t>(at + 2u, (uint16_t)(now >> 16u));
    held.Store(ref_at + d * 4u, (was & ~changed) | (now & changed));
    counts.x += 1u;
}
```

## 9. What changed between WAVE1-SUMMARY and the pushed tips

| Branch | In the summary | Pushed | Added since |
|---|---|---|---|
| `-shader` | `0d23a0f0` | `69211a347` | One commit, 13:40: no dynamic `uint4` indexing, the per-thread counts as a local `inout uint4`, an explicit out argument on the bitmap and stats atomics. FXC accepts it. **It is still the masked CAS loop** (our reply asking for stores came after this push) |
| `-heaps` | `fd3b92c8` | `203cb8780` | One commit, 13:40: private memory behind `VICTORY_ZERO_COPY_PRIVATE` (default 0), a refusal cache, the section tail rounded down to 64 KiB, locked bytes released at retire. The tests were not updated for the first and last of these (C1, B1) |
| `-copyback-counters` | `a2916bc7` | `1a694be59` | One commit, 13:40: the fetch time kept in nanoseconds, pending counts cleared when a section is dropped unended |
| `-stage2-design` | `ece40e7d` | `ece40e7d3` | Nothing |
| `-stage1` | A + B merged | `bae627057` | Both fix commits, and **Task C** (`0e5e09035`, 13:56: `host/zerocopy.rs`, `plan.rs`, tests, indirect dispatch, the stamp table moved to memory of its own, live switch `zero_copy`). The summary lists Task C as Wave 2's first step |

## 10. How it was run

- Worktrees `W\build-friend-wave1` (`-stage1`, detached) and `W\build-friend-wave1e` (counters, detached), each with its
  own target, `cargo test --no-run -j 8`, then the test binaries by filter with `--test-threads=1`. Card tests with
  `--exact --ignored --nocapture`, one at a time.
- Scratch code (uncommitted, in the first worktree only): the test module above, five debug prints in
  `private_gpu_of`, and the C1 line. The failures in section 1 are from the binary built before any of it.
- Contract the review was held to, in our words: on the console a shader's store changes only the bytes it names, in
  the memory the title's CPU reads and writes, at the moment the card runs it. A host pass that lands a card copy in
  place must therefore (1) put in only the bytes the card changed and never write back a title byte it merely read;
  (2) let a later title write win: bytes the title wrote after the flight was put stay the title's, and whatever it
  writes after the pass is untouched; (3) lose no title byte, beside the card's bytes in a dword or through another
  view of the page; (4) be complete before the flight's fence is reported: title memory, the reference, and the
  declaration of what was written to our write tracking, since the write watch does not see the card's writes. The
  branch meets 2 and 4 (the pass is in the compare's list ahead of the fence's signal; the landing declares what the
  bitmap names, on the landing thread, before the title is told the flight is done). It fails 1 and so 3.
- Two of my builds (the counters branch, 1 min, about 15:24; a 25 s rebuild, about 15:34) ran while a `GAME-LOCK` of the
  A/B harness self-check was up. The brief allowed builds under `BUILD-HOLD` then; the lock tool that arrived at 15:34
  does not. Later builds went through `tools\lock`.
- Raw output: `W\MAX-WAVE1-logs\` (with `scratch-tracked-files.patch`, the three tracked files the scratch build
  changed). The first worktree is back at `bae627057` with only the scratch file untracked; the second is removed; both
  target folders are deleted.
