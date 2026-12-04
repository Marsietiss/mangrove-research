# ARCH1-LEASE-LOOKUP review: 2a1859b7b (vs 53b97effd), build-arch1

Read-only review, 2026-12-04. No build, no test run, no game.

## Verdict: RUN WITH CHANGES (P0-1, P0-2 required before the run; P1-1, P1-2 strongly recommended)

Run config checked: tools/eye-queue.json:1173 (SECTION=1, SECTION_ONLY=first, LEASE=1, LEASE_MS=50, L0_PROMPT=1 + CANARY=1, REFRESH_FROM_WRITERS=1; COPY/STORE_BESIDE are not set, so titlewrite is off).

## P0

**P0-1. Kernel file reads never wait for a lease and never hold one off. The title's read fails; no handler sees it, nothing counts it.**
`watch::kernel_writing` (watch.rs:6494) has no `arch1_lease::host_write`. Its callers are files.rs:698 and :736 (ReadFile/fread) and dstorage.rs:2359. The kernel writing into a PAGE_READONLY user page does not raise a VEH exception. The call fails (ERROR_NOACCESS, per Exa/SO and the watch's own doc at watch.rs:6487-6492: "a read cut short, which the title takes for what the file holds").
`writing()` (kernel_will_write, watch.rs:6444; dstorage.rs:2339/2368, xmem.rs:1430) does wait. But nothing stops a NEW lease between `host_write` and the kernel's write.
Scenario: the title freads into a buffer in section S. `prompt_send` leases S over the min..max union span that holds the buffer (send.rs:406-421). ReadFile returns short or failed. The title gets corrupt data, or crashes on its own path. The lease counters stay clean. This breaks the watch's existing guarantee: a kernel write never fails because of our protection (WT; kit rule id not checked, so SILENT/unproven).
Fix:
- (a) Call `host_write(at,len)` at the top of `kernel_writing`.
- (b) Add a kernel-write hold: a range set entered by `kernel_writing` / `writing` and left at KernelWrite drop. `acquire_inner` checks it and breaks the lease at acquire when the span overlaps (outcome broken, samples FAILED; no waiting on the submit thread).
- Must-fail test: kernel_writing(range); acquire over range; ReadFile into it must succeed.

**P0-2. `resolve` can chase newer leases for 64 rounds, then return CONTINUE_SEARCH on a still-leased page. That crashes with 0xC0000005.**
arch1_lease.rs:773-789. Each `fault()` waits only for the holders in its snapshot (:707-735). A lease acquired during that wait joins the page (:364-369), so `leased(page)` -> `continue`.
After 64 rounds `resolve` returns false. `on_write` then finds the block not PROTECTED and `open()` returns 0. The page is not writable and `came_back` is false, so it returns CONTINUE_SEARCH (watch.rs:7620-7640): crash.
Scenario: a hot page (ring buffer, per-frame data) sits inside a union span. A new prompt list leases it every few ms, faster than the GPU latency. The faulting store stalls 64 x up to 50 ms (about 3 s) and then dies. The bound is per round, not per store.
Fix:
- One deadline per store: `lease_ms` across the whole loop.
- At the deadline or on exhaustion, `release(id, true)` every remaining holder (counted broken, samples FAILED), then resume. Never return false while `leased(page)`.
- Better still: a lease whose id is newer than the fault's first snapshot is broken rather than waited for, because the store came before its record.
- Must-fail test: a thread acquires a new lease each time `fault` releases; the store must complete with broken leases counted and no AV.

## P1

**P1-1. The bounded wait is not bounded for Prompt leases.**
`Target::reached` -> `prompt_completed` (send.rs:319-326) takes the PROMPT mutex. `prompt_submit` holds that mutex across `prompt_send` + `canary`, which has two `WaitForSingleObject(…, 10_000)` (send.rs:487, 560-567).
A title thread inside the VEH blocks on PROMPT for the whole canary. It then sees "reached" and the lease counts as clean, so a >50 ms stall is never a timeout. `reap()` does the same.
Fix: query the fence without PROMPT (keep a clone of the `ID3D12Fence` in a OnceLock, or publish the completed value to an atomic).

**P1-2. Orphan safety net via `inplace::cover()` now runs AHEAD of the write watch, even with no lease active.**
At arch1_lease.rs:764-771 and :783-787, `resolve` has no `ACTIVE==0` fast exit. Any write AV on a read-only section-view page that is not PROTECTED is `orphan_restore`d to RW, counted orphan + broken, and every judged sample of that frame is failed (:866).
Real case: guarded blocks being unmapped or split. watch.rs:7132-7138 clears PROTECTED while the page is still RO, and the old path waited in `came_back` until the remap ended. Now the store is resumed mid-remap and the frame fails falsely, so the run cannot answer.
Fix:
- Use the orphan net only for pages the lease knows. That means a `prot` hit, or a new "restored-to-RO" set filled by `drop_pages` when the target is not RW and cleared on the next fault or remap. That set replaces the cover() branch.
- Everything else returns CONTINUE_SEARCH. `on_write` already resumes writable pages (watch.rs:7523-7528) and waits for remaps.

**P1-3. One lease per section covers min..max of all runs (send.rs:406-421, 1126-1135).**
It protects pages the GPU never reads. Title stores there stall on the GPU, which is what feeds P0-1 and P0-2. Each acquire/release does pages x views `VirtualProtect` calls while holding every VP stripe + GUARDS. The RECENT ring also overflows (P1-4).
Fix: one lease per run, merging only overlapping or adjacent 64 KiB pages.

**P1-4. The RECENT ring (512, arch1_lease.rs:196-206) evicts itself.**
One release of more than 512 view pages pushes its own early pages out. A store that raced that release then has only `cover()`.
If the page was restored to RW, `on_write`'s writable check saves it. If it was restored to RO (`p.old` RO, not guarded), it crashes, the same as run 3.
Fix: covered by P1-2's restored-to-RO set. Also add an early `if writable_now(at) && !guarded { return true }` in `resolve` (always safe).

## P2

- **A view the registry forgot is never protected.** `acquire` flags a page "missing" only when it has zero views (:332-341). A view the registry forgot (hypothesis A: `views_gone` drops a whole view on a partial remap, inplace.rs:477-496) gets no protection. Title stores there are invisible except in canary samples, so `bypassed_leases=0` does not certify the lease held. `host_write` is keyed only by the title address (:684) and also misses beside landings for such views.
- **Stale `prot` entries after an unmap.** `title_memory_unmapping` / `views_gone` have no lease hook. A placeholder AV then waits up to 50 ms and breaks the lease falsely. The release then calls `VirtualProtect` on whatever is mapped there now, and new RW memory at that address makes `opened_under` report a false BYPASS. Fix: forget prot entries in `views_gone`.
- **A failed `Signal` strands its leases.** When `Signal` fails (send.rs ~467, `return section_sent`), the Prompt leases are never reapable. Each page stays RO until a store breaks it.
- **Orphan accounting only reaches the current frame.** An orphan fails only the judged samples of its own frame (:866). Samples judged in the frame before still count as clean.
- **`stage_bytes` can read an unmapped view.** It reads our whole view (:311-319) with no hold against `title_memory_section_gone` unmapping it (inplace.rs:434-439), which would be a read AV on the submit thread.
- **No re-entrancy guard.** A thread that holds a VP stripe, GUARDS or PROMPT and stores into a leased page self-deadlocks in `drop_pages` or `reached()`. I found no such site; a thread-local assert would catch one.
- **`view_mapped` runs after the OS map.** A store through the new view before it runs is undetected.

## Checked and OK

- **VEH order.** `AddVectoredExceptionHandler(1, …)` inserts at the head, so `on_lease`, added after `on_write` (watch.rs:7649-7658), runs first. This matches MS docs via Exa. lazy/probe handlers are diagnostic and off. The loader crash handler is last (First=0).
- **No lock held across a fence wait.** `fault` snapshots holders and then drops LEASES. Lock order is consistent everywhere: PROMPT -> LEASES -> VP -> GUARDS -> HELD, and Mapping(write) -> LEASES (`view_mapped` under `title_memory_remapping`). `host_write` runs before `urgent_guards` and before any mapping hold.
- **Release vs lookup is atomic.** `drop_pages` restores and calls `note_recent` while holding LEASES, so `leased()` / `recent()` cannot see a half-released page.
- **No open-path window.** PROTECTED is cleared after the RW `VirtualProtect` in `unguard` / `open_alone_finish` (watch.rs:6432, 5666), so a page is never RO and unprotected while being opened.
- **Accounting.** Broken or bypassed leases record outcome broken, and the canary skips judging and counts every sample FAILED (send.rs:586-603). Timeouts and stage failures are counted as failed. Judged samples are staged after the lease is held.
- **Memory.** `section_whole` maps address space only, with no commit beyond the imported sections. Tables are bounded by live leases; outcomes stay at or below 1025.

## Sources

- **graphify-code:** used for `kernel_writing` callers. The snapshot predates the lease symbols (`arch1_lease.rs::resolve` is not in the graph), so every line was verified in build-arch1.
- **Exa:** used for VEH order and ReadFile on read-only buffers (ERROR_NOACCESS).
- **Kit (GDKX):** not used. The findings are host Windows memory and VEH behaviour, which the kit does not cover. The title-visible effect in P0-1 (a file read cut short) is named above as a SILENT rule needing a kit check.
