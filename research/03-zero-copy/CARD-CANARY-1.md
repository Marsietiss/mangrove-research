# CARD-CANARY-1: real-card L0 byte exactness and flight snapshot (2026-12-02)

Test-only. No production path changed, no exe, no game run, no push, no subagent.
Worktree `build-substrate-wire`, branch `max/substrate-wire`, test commit
`c651a290e` on head `89bc8592b`. Both tests are `#[ignore]` and use their own
D3D12 device; the game's process is untouched.

## Why

The live run 20261202-070512 showed a patchy, stale road-tile picture with L0
active (one 27 MiB per-run heap, 3.9 MB in 128 direct runs a frame). Two
different failures can look like that:

1. a wrong source offset in the direct copy (`bias + a - off` versus the old
   `bias + off + a`), a byte-level bug; or
2. the direct copy reading the title's LIVE memory at GPU execution instead of
   the bytes of its submission epoch, so a ring slot the title reuses between
   record and execution reaches the card at a newer epoch (PB-23).

`warp_direct_copy_from_a_sub_span_heap_is_byte_exact` (shadow.rs) covers (1)
on the software adapter only. The corruption is on the card, so that pass does
not clear it. These two canaries measure both on the PC's adapter.

## Command

```
tools\lock.py run --kind test --owner MAX-cardcanary -- \
  cargo test -p victory-gpu --lib -- --ignored --nocapture --test-threads=1 card_l0_
```

Run from `build-substrate-wire` (the lock executes in the caller's folder; a
run from the W root fails with "could not find Cargo.toml"). Grant was 0 s
once the memory floor cleared; the game was up (EYE) and the canary ran in its
own process and device.

## Test 1: `card_l0_sub_span_copy_is_byte_exact_canary` (PASS)

A 32 MiB private `MEM_WRITE_WATCH` allocation at 0x30000000, below 4 GiB. Every
8-byte word holds a pattern of its offset. A heap on the SECOND 16 MiB
(off = 16 MiB, bias 0) and a heap on the whole buffer (off = 0). Each copy is a
real `CopyBufferRegion` read through the placed heap, waited on its fence, and
every byte is compared with the source bytes captured before the copy.

```
card canary: 33554432 bytes at 0x30000000..0x32000000, below 4 GiB: true
CASE whole-buffer (off=0): PASS; 98304 bytes, 0 mismatches
post-open write watch over the opened 16 MiB: Pages(64)
CASE sub-span (off=16 MiB): PASS; 200704 bytes, 0 mismatches; old formula out of the placed span for 3/3 runs
negative control: a one-page shift of the source offset
  MISMATCH at title 0x31000001 (byte 1): want 0x00, got 0x2a
  MISMATCH at title 0x31000002 (byte 2): want 0xa0, got 0x98
  MISMATCH at title 0x31000003 (byte 3): want 0x82, got 0x17
  MISMATCH at title 0x31000004 (byte 4): want 0x4f, got 0x4e
  MISMATCH at title 0x31000005 (byte 5): want 0xe9, got 0x5c
  MISMATCH at title 0x31000006 (byte 6): want 0x2f, got 0x23
  MISMATCH at title 0x31000007 (byte 7): want 0x37, got 0xa6
  MISMATCH at title 0x31000009 (byte 9): want 0x7c, got 0xa6
CASE shift: PASS (an in-range wrong offset gives different bytes)
CASE C (overlapping heaps, one backing): PASS
CPU stores with the heap standing: 2 pages named (outside the heap: true, inside the opened span: true)
GPU DMA write into the opened span: 0 pages named (the DMA blindness: expected 0)
CASE E (every compare after the fence): PASS
CANARY PASS (L0 byte exactness on the card): 200704 bytes in 5 runs, 0 mismatching bytes; old formula out of range 3/3; a one-page shift differs
```

What this settles on the 5080:

- The production source offset `l0_source_offset(bias, off, a) = bias + a - off`
  reads the right bytes with off = 16 MiB and with off = 0. Every byte of five
  runs (200,704 bytes) matched. The old formula `bias + off + a` would read
  outside the placed 16 MiB span for all three sub-span runs, and an in-range
  one-page shift is shown to change the bytes, so the comparison can fail.
- Opening the second 16 MiB names pages in the write watch (`Pages(64)` over a
  16 MiB span, the probe's 64-page buffer full), so the production post-open
  probe would not stop this heap.
- CPU stores into pages inside and outside the opened span are named (2 pages).
- A GPU `CopyBufferRegion` write into the opened span lands at the title's
  address and names 0 pages: the DMA blindness, as measured before.
- Two overlapping heaps over one backing resolve the same bytes (an
  overlapping-heap model of PB-24, not the full descriptor/table view shape).

## Test 2: `card_l0_flight_snapshot_canary` (FAIL, the headline)

One 16 MiB private write-watched allocation, a heap on the whole buffer, a
4096-byte ring slot at +0x1000. The copy is recorded on a real list and NOT
submitted; the slot is then rewritten with the next epoch; only then is the
list submitted and fenced. The upload snapshot (what the CPU path makes at
prepare) is the control.

```
card canary (flight snapshot): 16777216 bytes at 0x30000000, below 4 GiB: true
  MISMATCH at title 0x30001000 (byte 0): want 0xef, got 0xde
  MISMATCH at title 0x30001001 (byte 1): want 0xcd, got 0x9b
  MISMATCH at title 0x30001002 (byte 2): want 0xab, got 0x57
  MISMATCH at title 0x30001003 (byte 3): want 0x89, got 0x13
  MISMATCH at title 0x30001004 (byte 4): want 0x67, got 0xcf
  MISMATCH at title 0x30001005 (byte 5): want 0x45, got 0x8a
  MISMATCH at title 0x30001006 (byte 6): want 0x23, got 0x46
  MISMATCH at title 0x30001007 (byte 7): want 0x01, got 0x02
CASE A (one L0 flight, source rewritten between record and execute): destination is the recording's bytes: false; the rewrite's bytes: true; mismatches against the recording: 4096
CASE A control (upload snapshot at prepare): destination is the recording's bytes: true
CASE B (two L0 flights on one slot, both recorded before either ran): flight N holds its own epoch: false; flight N+1 holds its own epoch: true; contamination: flight N read the next flight's bytes
CASE B control (two upload snapshots): both flights hold their own epoch: true
CASE F (same byte, ordered): CPU after the GPU's fence gives 0xbb (declared 0xbb); GPU after the CPU store gives 0xdd (declared 0xdd)
CANARY FAIL (flight snapshot on the card): A recording held false; A control true; B flight N false; B flight N+1 true; B control true; F ordered collision true
```

What this settles on the 5080:

- An L0 direct copy is not a snapshot. Its destination holds the bytes the
  title wrote AFTER the copy was recorded, not the bytes at the recording
  (all 4096 bytes differ; every one matched the rewrite's epoch). The upload
  snapshot control held its recording's bytes, so the harness and the compare
  are sound.
- Two flights on one ring slot, both recorded before either ran,
  cross-contaminate: flight N's destination holds flight N+1's bytes.
- The ordered CPU/GPU collision is coherent (the later actor wins both ways).

## Reading

- L0 OFFSET CORRUPTION IS CLEARED. The direct copy reads the right bytes for
  both the off = 16 MiB and the off = 0 shapes on the 5080. The patchy road
  tile is not a `bias/off` arithmetic bug.
- L0 FLIGHT SNAPSHOT IS VIOLATED. An L0 direct copy from a ring the title
  reuses between record and execution delivers the newer epoch to the earlier
  flight. This is the PB-23 shape and the road-quilt class named in
  `ZEROCOPY-OWNERSHIP-ROADMAP.md` section 8. The CPU path does not have it
  because it snapshots into upload memory at prepare.
- The canary heap is a plain allocation, not a `MEM_REPLACE_PLACEHOLDER`
  substrate run, and the canary models the primitive WITHOUT the production
  guards and write watch. Whether a guarded L0 range in the game can in fact
  be rewritten by the title between record and execution, and whether
  `came_back` waits in time, is NOT measured here. The canary narrows the
  question: if the L0 interval is not proven not-reused before execution, the
  primitive admits the violation.

## What was not checked

- No game run and no production path. The canary is test-only.
- The descriptor/table view shape of PB-24 (two views of one backing with
  different inner offsets) is only modelled by two overlapping heaps.
- The placeholder-replaced substrate allocation was not used here; the live
  run already opened a per-run heap on one and reported 0 watch silent.
- The title's own reuse timing, and the production guards around the copied
  interval, are not modelled.
- The test process exits 101 because test 2 asserts the violation; test 1
  passed. Both are `#[ignore]`, so normal suites (and check.py) do not run
  them.

## Sources

- CODE: every symbol was read in this worktree (`inplace::place_part`,
  `Rig::{new, committed, fetch, store}`, `write_watch_probe`,
  `shadow::l0_source_offset`). graphify-code's snapshot is of a different
  line (S2-BUILD-1 says the same), so it was not used for line numbers.
- KIT: not load-bearing. This canary measures the host driver and D3D12
  behaviour of `OpenExistingHeapFromAddress1` and `CopyBufferRegion`; the
  console contract (PB-23/PB-24) is ours, in `ZEROCOPY-PB-CONTRACT.md`.
- Exa: not connected in this session; no web fact was needed (the run is a
  direct measurement on this PC).