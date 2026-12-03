# GPU-UPLOAD CANARY 1 (test sub-agent, 2026-12-02)

Worktree `build-ringbook`, branch `max/ringbook` (head ab93ada59 + MAX's
uncommitted memclass P0-2 fix, untouched). One commit. No game run, no push,
no subagents.

## Job 1: the real-card canary

HOMES-2-REVIEW-1 P1-2: no logged run has ever placed a CPU-mapped copy, so a
CPU store into `D3D12_HEAP_TYPE_GPU_UPLOAD` memory reaching the card was
UNPROVEN. That is the load-bearing question under `VICTORY_WC_BAR=3` and
`VICTORY_HOME_REBAR`.

New test `host::gpu_upload_canary::card_gpu_upload_cpu_store_reaches_card`
(`#[ignore]`, `crates/victory-gpu/src/host.rs`):

1. Asks `D3D12_FEATURE_D3D12_OPTIONS16.GPUUploadHeapSupported` of the real
   device and prints it.
2. `CreateCommittedResource` on `D3D12_HEAP_TYPE_GPU_UPLOAD` (the shape
   `wc_mapped_for` makes: no ALLOW_UNORDERED_ACCESS), makes it resident,
   maps it, CPU-writes a per-byte pattern over 1 MiB, unmaps.
3. `CopyBufferRegion` into a READBACK buffer, fence, wait, read back and
   compare EVERY byte (direction 1: CPU store -> card).
4. Direction 2 (if legal): the card copies a different per-byte pattern
   from an UPLOAD buffer into the mapped GPU_UPLOAD buffer; after a fence
   the CPU reads the same mapping and every byte is compared.
5. Prints `CANARY PASS`/`CANARY FAIL`, the support flag and the adapter.

The test asserts on direction 1: a copy that did not run leaves the readback
at zeros, which differs from the pattern on most bytes, so it cannot pass
falsely. Run command:

```
cargo test -p victory-gpu --lib -- --ignored --exact --nocapture --test-threads=1 host::gpu_upload_canary::card_gpu_upload_cpu_store_reaches_card
```

### Result

Run 20261202 13:17 (lock owner TEST-ringbook, no game up), log
`check-logs\test-ringbook-canary-4.log`:

```
CANARY adapter=NVIDIA GeForce RTX 5080 (vendor 0x10de, flags 0x0)
CANARY GPUUploadHeapSupported=true
CANARY direction 1 (CPU store into the mapping reaches the card): 0 of 1048576 bytes differ, first None
CANARY direction 2 (a card write reaches the CPU's read of the mapping): 0 of 1048576 bytes differ, first None
CANARY PASS: GPUUploadHeapSupported=true, every byte of the CPU store reached the card
```

So on the real adapter (hardware flags 0x0, not WARP): the support flag is
true, a CPU store into a mapped `GPU_UPLOAD` buffer reaches the card byte for
byte, and a card write is readable by the CPU through the same mapping. The
mapped-copy semantics WC_BAR/home rest on are PROVEN here; what is NOT proven
is any placement in the game (the counters above).

## Job 2: why WC_BAR=3 placed nothing

### What the ready run says

`rel045-dev2-check/substrate/bvh-runs/20261202-095849-mangrove-series-s-play`
had `VICTORY_WC_BAR=3` in its switches. Its log says:

- `card memory the CPU maps supported=true` (host.rs `mapped_card_memory_of`),
  and every `memory limits` line says `GPU upload heaps yes`. SO: the support
  flag is not the gate, and the device was made from an exe that has
  `5afef8ef9` (xmem: register committed write-combined allocations), since
  that exe was staged from max/substrate-wire `5fbeaad01` at 08:4x.
- no `VICTORY_WC_BAR=3:` line and no `mapped on the card` name lines.

### The evidence that was read as "0 placed" could not have shown a placement

The placement line (`shadow.rs`, `wc_mapped_buffer`) is emitted under the
target `victory_gpu::shadow` at INFO. No launcher's `VICTORY_LOG` turns that
target on (the ready run's spec has `...victory_gpu::memclass=info,
victory_gpu::ab=info` and no `shadow=info`), so the line is filtered out even
when a copy IS placed. The only run that ever logged `victory_gpu::shadow=info`
(tree-twocopy, 20261202-002043) did NOT have `VICTORY_WC_BAR` set. And the
counter `WC_MAPPED_BYTES` is never printed anywhere (grep: it is only
incremented/decremented). So "0 lines in every log" is a filtered line, not a
measurement; EPOCH-1-REFUTE-B P1-3 already noted this.

### The gate, from the code and our own logs

Order at the placement call site (`lookup_with`, shadow.rs):

1. `wc_bar_wants(start, end, allow_uav)` = `mode == "3" && !allow_uav &&
   wcnoback::write_combined(start, end)`.
2. if it asks: `wc_mapped_for(size, wc)`: refuses `size >= 1 GiB`, the video
   memory budget (80 %), `VICTORY_WC_BAR_MB` (1024 MiB unset, and a quarter of
   the card's budget), the card-copy cap, then `mapped_card_buffer`.

Measured shapes (logs with `victory_hle::modules::xmem` INFO on):

- The title's only write-combined allocations: 1277 MB (protect 0x2404, kind
  0x203000), 1790 MB (0x2404, kind 0x42000), 64 KiB (0x42404). All three carry
  MEM_RESERVE in `kind`, so the reserve-only registration bug did not apply to
  these; the fix was aimed at a shape our title has not shown.
- The copies the runtime makes over that memory are 22-52 MB (the "large
  buffer copied to the host" lines inside those ranges; the card-copy line:
  3419 copies of 975 MB, maximum seen 182 MB). So the 1 GiB guard and the
  1024 MiB cap never fire for them; they are not the gate either.
- The write-combined frame line (tree-twocopy, WC_NO_BACK=2, same
  `write_combined`): "100 copies left on the card (405 MB)" and 3.7 MB a frame
  of title memory sent up over them. So `write_combined(start, end)` is TRUE
  for the copies WC_BAR would place, in the same run the copies are made.
- The same copies receive declared shader writes (that is what WC_NO_BACK
  leaves on the card). A shader can only write a resource with
  ALLOW_UNORDERED_ACCESS, so for those resources `allow_uav` is TRUE.
- The ready run's unified line: `declared [.., wc 18015.52, ..]`,
  `left on the card [.., wc 15379.57, ..]` MB a frame. The title's
  write-combined class is shader-written, i.e. UAV, essentially in full.

CONCLUSION (CODE + MEASURED): the gate that blocks placement is
`wc_bar_allowed(mode, allow_uav) = mode == "3" && !allow_uav`
(shadow.rs:1845). Every write-combined copy the title makes is a
shader-writable (UAV) resource, and WC_BAR=3 is defined to refuse those
(LD-A1: a placed copy with shader writes left on the card would leave title
memory stale). A non-UAV write-combined resource would place; the logs show
none of the class with traffic. Support, Agility, registration, caps and
budget are not the gate.

Class of the limitation: I_Lim (a different implementation could place, at the
cost of the LD-A1/MEM-A26 break), not H_Lim.

Cross-check with the port's source (WCBAR-1.md section 2, CODE): upstream's
mode 3 is `!allow_uav` OR `len >= cutoff` (any flag, with WC_NO_BACK=1). Our
port (`wc_bar_allowed`) kept only the first arm. That is the whole difference:
the big WC buffers (the 100 copies WC_NO_BACK=2 finds) are UAV, so upstream
would place them through the cutoff arm and ours refuses them. The second arm
is the routing change that would place something; it is exactly WC_NO_BACK's
ground (shader writes stay on the card, title memory keeps old bytes), which
the tree already ships as experimental WC_NO_BACK=2 with the user's eye on
it. Not made here: it needs the user's class decision (MEM-A26/LD-A1).

### The smallest fix

The placement decision stays as it is. What was missing is a way to TELL:
`0` placements was inferred from a filtered line. So, behind the switch
itself (`VICTORY_WC_BAR=3` only; unset = the line text reads byte for byte as
before):

- `wc_bar_decision` counts, per Copy, why it was turned down: shader-written
  (UAV), not wholly write-combined.
- `wc_mapped_for(size, wc)` counts: over the caps or the budget, refused by
  the card.
- `wc_mapped_buffer` counts placed copies and bytes.
- `shadow::wc_bar_text()` is appended to the per-second "host copies in the
  card's memory" line (target `victory_gpu::host`, which every launcher's log
  has on): `; VICTORY_WC_BAR=3 since the start: N copies placed ... turned
  down: A shader-written, B not wholly write-combined, C over the caps or the
  budget, D refused by the card`.

The next run with WC_BAR=3 therefore answers the question in its own log, and
a zero is explained instead of guessed. Placing the UAV class itself is a
contract decision (same ground as WC_NO_BACK=2, MEM-A26/LD-A1) and was NOT
made here.

### Tests

- `shadow::fox_zerocopy_tests::wc_bar_says_why_it_placed_nothing` (new): a
  shader-written copy in write-combined memory is counted as such, one
  outside write-combined memory as such, a read-only one wholly inside is
  still asked for, the switch off counts nothing, and `wc_bar_text()` is
  empty when the process was not started with `=3`. It fails if a reason
  counter is dropped (the case in the test says so).
- The existing gate tests still pass: `wc_bar_places_only_read_only_write_combined_buffers`
  (the UAV gate must fail if dropped), `wc_bar_falls_back_over_the_caps`.
- The canary above.

## Commit

`80ddafd5e` on `max/ringbook`, one commit, parent `83fd60b77` (MAX committed
the memclass P0-2 fix, which was uncommitted when this task started; it is
kept, not reverted). Files: `crates/victory-gpu/src/host.rs`,
`crates/victory-gpu/src/shadow.rs`. No push.

## Check

`python -I tools\check.py build-ringbook --base 4030004c9`, alone, game down:

```
- 13:27 CHECK build-ringbook 83fd60b77+dirty vs base 4030004c9: unified_back 6/0; keep_left 0/0; shadow 112/0; inplace 15/0; replan 23/0; lock 158/0; smoke 336/0; foxcopyup 4/0; NO NEW FAILURES; log check-logs\20261202-132356-build-ringbook.log
```

(shadow 112 = one more than the 111 runs before: the new counter test.)

Disk note: C: was at 16.7 GB free when the check ran (the shared
`check-logs` directory holds 15 GB); nothing of this task's was deleted.