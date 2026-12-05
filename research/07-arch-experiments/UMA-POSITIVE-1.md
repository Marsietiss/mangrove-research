# UMA-POSITIVE-1 (Opus, no game)

Goal (MAX's brief, user: "make the UMA system performance positive"): with the ARCH-1 B1 lease path on, frame time at the shop must be lower than the same exe with the lease off. Branch `exp/uma-positive` (worktree `W\build-uma-positive`) from `exp/codex-full-arch` 4fce9302e: e3de1549f (levers, tests) + b61026de3 (comment: contract ids). ARCH-2 and heap twin are OFF in every settings file below. Sources: logs (MEASURED), worktree code (CODE), Exa (EXA, untrusted text, search words only), GUESS where marked.

## 0. Three things MAX should know first

1. **The briefed OFF config corrupts. It is not a fair baseline (MEASURED).** With `VICTORY_ARCH1_LEASE=0` the GPU still reads title memory directly: run 083408 (the 12-04 lease-off control) has direct 8.0 MiB/frame and 991 GPU reads a second, and its canary was on: **879 of 3,530 samples divergent (25%)**, 882 "canary divergence" warn lines. So ON vs OFF measures what correctness costs, not UMA vs copies. Lease ON can only beat that OFF by removing work OFF also does. I wrote the OFF file as briefed, plus `my-settings-umapos-copy.txt` (no direct reads at all). The copy run is the honest no-UMA reference (~31.5-33.5 ms at 3500-4300 draws on other exes per the brief).
2. **The frame is bound by our submitting thread, not by the card or the title (MEASURED).** In run 233416 at the shop, "the card's clock" shows the card idle behind us 19.7-20.8 ms of each frame. `Host::submit` takes 33-34 ms of a ~40 ms frame. Run 081502 shows the same, with 34 ms idle. So only lease cost that lands on the submitting thread moves frame time directly.
3. **Darner's UMA is not a GPU-reads-title-memory design (MEASURED, its log).** In `darner-play-20261205-011228-44620.log`: "directly backed copies (title memory in place, no host copy): alive 0"; port constants "0 regions in place". Its win is the heap twin. The title's whole graphics-heap buffer sits in a GPU_UPLOAD (ReBAR) twin. CPU copies keep it up to date, and the kernel write watch tracks the heap (MEM_WRITE_WATCH, no guard pages). Steady shop: 1 sync per frame, ~1,740 parts of 4 KiB (6.8 MB), 0.12 ms copying, 2.4-2.6 ms asking the write watch, plus "ahead" syncs ~9.5/frame for ~3.0-3.3 ms. Series X profile, so treat it as approximate only (MAX's correction).

## 1. Decomposition: lease ON minus OFF (MEASURED; arch lines count per second, frame lines per frame)

Matched scene, same draws: run 081502 (B1 run 18, lease on, 06:17:20-06:20:00, 31 frame lines) vs 083408 (lease-off control, 06:36:10-06:37:25, 15 lines). Both have the canary on. Different exes (1ae03497 vs 33fbfcc9); this is the comparison the board used.

| cost centre (site) | ON | OFF | ON-OFF |
|---|---|---|---|
| frame ms @ draws | 53.9 @ 4183 | 39.0 @ 4170 | **+14.9** |
| preparing (submitting thread) | 47.6 | 32.0 | +15.6 |
| card stage = `card_record` (send.rs `Own::record` -> `prompt_submit` -> `prompt_send`, lease acquire at send.rs:422 -> arch1_lease.rs:574 `acquire_inner` -> :306 `hold_mask` -> prot.rs `hold_lazy` VirtualProtect) | 21.6 | 11.7 | **+9.9** |
| copies ms (same MB: 51.8 vs 47.2) (front refresh, "front (+copies)") | 15.9 | 10.1 | **+5.8** |
| guards, all threads | 15.4 | 8.1 | +7.3 |
| refresh_ask, all threads | 18.0 | 10.6 | +7.4 |
| title write faults, all threads | 38.5 (560/frame) | 34.8 (545) | +3.7 |
| lease acquire holds (acquire_us[holds]) | 131 ms/s ≈ 7.1 ms/frame | 0 | |
| lease release (lock_wait+bypass+drop) | 18+57+139 = 213 ms/s | 0 | |
| lease stalls (title stores waiting for the fence) | 320/s, 242 ms/s | 0 | |
| arbiter stripe wait / held | 481 / 837 ms/s | 15 / 425 ms/s | |
| VirtualProtect calls / ms | 21.3k / 450 ms/s (**21 µs each**) | 20.8k / 142 ms/s (**6.8 µs**) | same count, 3x cost per call |
| VirtualQuery | 23.7k / 354 ms/s | 19.4k / 206 ms/s | |
| direct MiB/frame | 9.75 | 8.02 | |

**Why the card stage went up (+9.9 ms/frame):** the lease acquire inside `card_record` makes the VirtualProtect calls. They run under the stripe locks, cost ~55 µs per hold (132 ms/s for ~2,400 `vp_by[hold_lease]` per second at level 3), and sit on the submitting thread. MEASURED. The canary was on in both runs, so its waits are in both.

**Why the copies went up (+5.8 ms for the same MB):** VirtualProtect costs 3x more per call with leases on, and stripe wait goes from 15 to 481 ms/s (MEASURED). Lease holds are read-only downgrades, which send TLB-shootdown interrupts to every core running the process (EXA: USENIX ATC'17 Amit; upstream PR #3615 names the same mechanism for guards). The memcpy threads are interrupted and refill their TLBs, and threads queue behind slow calls made under stripe locks. GUESS for the share of each. I found no duplicated copy for leased runs: the title->mirror refresh of a direct run is kept by design ("The title->mirror refresh is kept", host.rs:7580 line text). Direct reads save only the mirror->upload half.

**Current level-3 state** (run 233416, 21:35:56-21:36:26, cfc8256c, no OFF pair): 40.6 ms @ 4152, preparing 32.1, card_record 8.1, copies 13.2 ms / 49 MB, acquire holds 132 ms/s (≈5.3 ms/frame), release 123 ms/s, lease stalls 876/s for 689 ms/s, VirtualProtect 25.4k / 612 ms/s. `vp_by[hold_lease 2396, hold_guard 10045, drop_lease 1698, drop_guard 10733, forget 1072]`. Per frame: prompt 13 lists, ~104 runs, 12.1 MB. "From submit to the fence seen complete" reads 45-49 ms, an upper bound read late.

**A finding that drives lever 1:** `L0_RUN_MIN` = 512 bytes (shadow.rs:1074). A 512 B direct run still costs a 4 KiB-page lease (VirtualProtect pair) and makes the whole page stall-prone. CODE.

**A finding that drives lever 3:** `reap()`, the release of reached leases, runs only from the once-a-second section line (`arch1_section::say`, host.rs:7532). Otherwise only a title store's fault or our own write releases a lease. CODE.

## 2. Levers built (each its own launch switch; off/unset = today's admission exactly, no look, no count, no line)

| switch | what | contract rule kept | expected (GUESS) |
|---|---|---|---|
| `VICTORY_UMAPOS_MIN_KB=N` | A section run below N KiB takes the CPU upload, with no lease (arch1_section.rs:112 `umapos_refused`, called in `admit` at :318). | CP-A2: a refused run keeps today's CPU-path read moment; its refresh already ran with every dirty range. WT-A1: fewer waits. | -1..-3 ms (fewer leased pages; most runs are under 64 KiB?) |
| `VICTORY_UMAPOS_RO_ONLY=1` | A section run goes straight only if every 4 KiB page of it is read-only by the arbiter's records now (`prot::recorded_read_only`, prot.rs:572, no syscall). Its lease then makes no VirtualProtect. Other runs take the CPU upload. | Same as above. MEM-A11: leases now cover only pages that are already read-only, so a query sees no new read-only pages. MEM-A10: no new protection call. | -3..-8 ms (acquire 5.3 + VP-free releases), if enough bytes stay direct (U_Lim: how many runs are guard-held at layout) |
| `VICTORY_UMAPOS_REAP=1` | Release reached leases at each record, before this submission leases more, outside the PROMPT lock (send.rs:1043). `reap()` returns its count. | WT-A1: fewer title faults into finished leases | -0..-2 ms |
| `VICTORY_PROT_FORGET_BATCH=1` | Codex's, on in both the ON and OFF files | (Codex) | small |

Positive control, one line a second (target `victory_gpu::shadow::arch1_section`, included in the rig's `victory_gpu::shadow=info`):
`UMAPOS per frame (VICTORY_UMAPOS_MIN_KB=64 VICTORY_UMAPOS_RO_ONLY=1 VICTORY_UMAPOS_REAP=1): direct admitted runs=… MiB=…; to the CPU upload: small runs=… MiB=…, not_ro runs=… MiB=…; leases released at record=…`.
Zeros everywhere mean the levers never ran: NOT EXERCISED, never a pass. The line exists only when a lever is on.

**Reading the ON run:**
- On the ARCH1 SECTION line: `acquire_us[..,holds,..]` should fall from ~130k toward 0, and `vp_by[hold_lease]` / `[drop_lease]` should fall from ~2.4k / 1.7k.
- `lease_stalls` / `lease_ms` should fall, along with `prot_cost wait_ms`.
- On the preparing split: card 8 -> ~3, copies stage down.
- `direct_MiB/frame` falls as the UMAPOS not_ro/small MiB rise. The sum is the old direct MiB.
- The canary stays as is: `VICTORY_L0_PROMPT_CANARY=1` judges the leased runs that remain.

## 3. Tests (must-fail cases; prot group = prot:: + shadow::arch1_lease)

- `prot::tests::umapos_floor_keeps_a_small_run_off_the_direct_path`: 4 KiB refused at a 64 KiB floor; a run at the floor admitted; floor 0 admits 512 B.
- `prot::tests::umapos_ro_only_admits_only_recorded_read_only_pages`: these must fail if the lever is wrong:
  - a page never seen counted as read-only;
  - one unheld page overlooked;
  - a given-back page still counted as read-only;
  - only the first lock group looked at.

  Positive control: guard-held pages are admitted, and a lease on them makes 0 VirtualProtect and 0 VirtualQuery. Setup witness: a lease on writable pages does make the call.
- `shadow::arch1_lease::tests::umapos_reap_releases_reached_leases_and_counts_them`: must fail if reap releases before the fence or miscounts.
- Mutation runs (revert each lever, the named test fails): see section 5 (filled after the build).

## 4. Not built (labelled)

- **Copy-queue prompt (the stall window), I_Lim.** Copy title->VRAM staging on a COPY queue (the lease target becomes that queue's fence, so it is released within the copy's time). Then staging->dest in the direct-queue prompt list behind a `Wait`. Staging slices are freed on a direct-queue fence. Fixes the 689 ms/s of title stalls, but those land on title threads, not the bottleneck thread. Cross-queue state and slot-reuse risk; Codex's copy-queue review was HOLD. Next if levers 1-2 leave stalls as the gap.
- **Skip the title->mirror refresh for leased runs, I_Lim.** This would save the other half (~2-3 ms/frame for ~10 MiB). But the direct decision (`admit`, in `send::prepare`) comes after the refresh, and the mirror then needs a stale mark, or a later CPU-path send loses a title write (CP-A2). Needs the decision moved before the front refresh.
- **Lease linger (keep a lease across frames).** Already tried 12-04 08:5x and rejected: no gain, and 629 bypassed leases. Lever 2 gets the same "no VirtualProtect" effect on pages the guard already holds, without linger's correctness hole.

## 5. Darner route: our heap twin mode 1 vs Darner's "port 1" (CODE + their log)

Our `heap_twin.rs` is adapted from Darner e6245bf (credited in its header). `VICTORY_HEAP_TWIN=1` (`all`) places buffers and windows wholly inside the heap's GPU-RO, WC and cached-noncoherent parts in the GPU-upload twin. That is Darner's choice: their log places the whole 174 MB heap buffer (`start=0xf10000 len=182452224`). Our run-4 note says the title has ONE buffer over our heap (gpu-ro 27 + wc 47 + noncoherent 100 MB). So **mode 1 should place that whole buffer = Darner's port 1** (U_Lim until a run shows "placed" for it). `ro` could not place it, which is why run 4 measured a net cost.

Differences that remain:
1. Discovery is by XMem flags, not a per-build size (intended; never take Darner's constants).
2. Darner's sync timing switches are not ported: `HEAP_SYNC_AT_SUBMIT`, `HEAP_SYNC_FIRST`, `SYNC_FINE`, `SYNC_IN_PLACE`, plus `ASYNC_SUBMIT` / `RELAY=2` and the "ahead" syncs (~9.5/frame, 3 ms). Ours syncs before each host submission.
3. Mode 1 breaks LD-A1 for a title that CPU-reads shader writes in WC/noncoherent parts. The shipped `UNIFIED_BACK=1` already leaves those uncopied above its floor.
4. Mode 1 is refused with `VICTORY_LATE_WAIT` (heap_twin.rs header, assumption 3). Not checked whether the launcher's `VICTORY_LATE_WAIT_LISTS=32` default counts as that.

`my-settings-umapos-twin.txt` is the copy baseline plus `VICTORY_HEAP_TWIN=1` (+ heap_twin log).

## 6. Deliverables

- Rig `W\rel045-dev2-check\cause-b1-rev\play-coolfox\` (CRLF, same form as lazy-3):
  - `my-settings-umapos-on.txt`: lazy-3 + FORGET_BATCH=1 + MIN_KB=64 + RO_ONLY=1 + REAP=1.
  - `my-settings-umapos-off.txt`: the same but LEASE=0, no UMAPOS lines. Corrupting, see 0.1.
  - `my-settings-umapos-copy.txt`: no direct reads (ARCH1_DIRECT=0, LOW_L0_DMA=0, L0_PROMPT=0, no section/lease lines).
  - `my-settings-umapos-twin.txt`: copy + HEAP_TWIN=1.
- Exe: see section 7. Suggested order, one launch each, same exe, shop, phone closed: ON, then COPY, then TWIN; OFF only if MAX still wants the briefed pair. Compare preparing and ms at matched draws.

## 7. Build / check results

- **Exe:** `W\rel045-dev2-check\cause-b1-rev\play-coolfox\victory-uma-pos-756736f5.exe`. sha256 `756736f5623325d9e6b2f95b92512a6b1b1e19dadb5664e5b6a2f72ffa26fc04`, 15,599,616 B. Built with `cargo build --release -p victory` through tools\lock (58 s) from b61026de3, which differs from e3de1549f only by a comment. The exe contains the UMAPOS switch strings. victory.exe is untouched. Not run (no game, by brief).
- **check.py** (ran on e3de1549f): `- 04:42 CHECK build-uma-positive e3de1549f vs base 4fce9302e: hostcopy 11/0; shadow 162/0; ladder 0/0 (NO TESTS RAN); coz 0/0 (NO TESTS RAN); prot 72/0; NO NEW FAILURES; log check-logs\20261205-042102-build-uma-positive.log`. The three new tests are among the passes (log lines 647, 2370, 2371). ladder/coz are other branches' filters: no observation, not a pass.
- **Mutations** (each reverted after its run; tree clean; cargo test through the lock). Every named test FAILED:
  - a: floor check dropped -> `umapos_floor_*`: "MUST FAIL if the floor is dropped".
  - b: `recorded_read_only` always true -> `umapos_ro_only_*`: "MUST FAIL if a page never seen counted as read-only".
  - c: only the first lock group looked at -> `umapos_ro_only_*`: "MUST FAIL if only the first group is looked at".
  - d: reap releases before the fence -> `umapos_reap_*`: "MUST FAIL if a lease were released before its fence".
- **Not covered by a unit test:** the record-time reap's call site (send.rs:1043) and `admit`'s call of the gate (arch1_section.rs:318). Their positive control is the UMAPOS line in the run (`leases released at record` > 0, `admitted` + `not_ro` + `small` > 0).
- **Leftover:** a dead test helper `set_umapos_test` (warning only).
- **Disk:** C: 30 GB free; target\debug\incremental deleted (2.9 GB).

## Sources used

- **Logs**: 081502, 083408, 233416, 000902, 001309 and Darner's, read with a parser in my scratchpad (`decomp.py`).
- **graphify-code**: queried. The `src-current` snapshot has no `arch1_lease` nodes (keyword hits were unrelated), so call sites come from the worktree (rg/Read).
- **Contracts**: `docs/contracts` (CP-A2, WT-A1, MEM-A10, MEM-A11 wording checked). Kit not reopened: no new title-visible behaviour (the levers only choose CPU upload vs direct for runs today's code already routes either way).
- **Exa**: TLB-shootdown cost papers, MS docs on OpenExistingHeapFromAddress, XSEmu PR #443, upstream PR #3615.
