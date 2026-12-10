# AMERICAS-REVIEW-1: Zeo's "Project Americas" register held against Mangrove's source

Opus child, 2026-12-06 22:05-23:xx PC clock (user's words 2026-12-07 02:20). Documents only: no code, no build, no game.
Our tree: `W\build-integration` at integration **4adce7609** (read only). Their text: `notes\external\AMERICAS-CONSOLIDATED-20261206.md`
(author: the contributor **Zeo**; their fork "Project Americas", RTX 5090 rig). We have only their prose, not their source: every
"source comparison" below is their mechanism AS DESCRIBED against OUR code by file:line. **Nothing of theirs was copied**: no code,
no configuration block, no test.
Labels: KIT / MEASURED (our run or card test, named) / CODE (our tree, file:line at 4adce7609) / EXA (untrusted web text) /
CLAIM (theirs) / GUESS. Limits: H_Lim / I_Lim / U_Lim. Contract ids from `docs\contracts\`.

## 0. Ranked implementation opportunities (at most 8)

| # | what | where (CODE) | switch | must-fail test | expected effect (label) | cost / who |
|---|---|---|---|---|---|---|
| 1 | **A4 false-success fix in our ahead-upload worker.** `work()` calls `finish(jobs)` whether `copy()` returned Ok or Err; `finish` marks `uploaded=true`, `dirty=false`, `ahead=DONE`, runs the show-after callbacks. Fix: Err before `ExecuteCommandLists` -> undo the claim (ahead back to NONE, BYTES, ON_THEIR_WAY, LANDED notify), drop the callbacks, staging stays not uploaded so the list path uploads it; Err after the submit (Signal / SetEventOnCompletion) -> `crate::host::fail` (uncertain completion: never reuse the allocator, never race a list upload); after the wait require `GetCompletedValue() >= value` and not the removal sentinel (`fence_device_removed`). | `texture/ahead.rs:258-261` (work), `:265-288` (copy), `:318-356` (finish) | `VICTORY_AHEAD_OUTCOME=1` (launch, default 0 = today; or no switch if MAX rules it a pure fix: success path byte-identical) | `a_failed_ahead_copy_is_not_reported_as_done`: inject Err in `copy` before the submit (test hook) -> assert `!there(texture)`, `!staging.uploaded`, callback NOT run, `drain()==0`, a following `listed()` + list upload fills level 0 (bytes checked as in the existing test `a_placed_texture_is_filled_ahead_of_the_lists`). Fails today at the first assert. | correctness only; frame ms 0 (MEASURED: 0 "uploads ahead did not run" in the last 12 runs, so incidence today is 0 observed: same as Zeo's field note) | S, Sonnet |
| 2 | **M6-class: the relay fetch's event wait is not checked.** Both fetch paths do `SetEventOnCompletion(sent, event)?; WaitForSingleObject(event, INFINITE);` and take the bytes as landed: the wait's result is ignored, the fence value is never re-read, the removal sentinel is not rejected. Fix: one helper `wait_fetch(fence, sent, event) -> Result` (WAIT_OBJECT_0 AND `GetCompletedValue() >= sent` AND not the sentinel, else `fail`), the same shape as `host/send.rs:529`/`:600` already use. | `host.rs:11194-11198` (copy queue), `:11211-11214` (direct queue) | none needed (failure path only), or `VICTORY_FETCH_WAIT_CHECKED` if MAX wants one | `a_fetch_wait_rejects_the_removal_sentinel`: a fence set to `u64::MAX` (Signal from CPU) and an event that fires -> helper returns Err; the old inline sequence returns "landed". Plus a fence that reaches `sent` -> Ok. | correctness on device loss; 0 ms | S, Sonnet. Hand to TWIN-EXACT-2 (see section "For TWIN-EXACT-2") |
| 3 | **Turn on our own torn-fetch observer in the measured config.** The rig runs `VICTORY_RELAY_COPY=1` (fetch on the copy queue beside later flights) with `VICTORY_FETCH_CHECK` unset (default 0): the hazard `host/torn.rs:1-22` describes (a piece reset and refilled with the same value, fetched mid-flight, never re-fetched) is live and unobserved. Zeo's M6 fixture: 12 suspects in 24 checks (CLAIM). | `host/torn.rs:30-37`; check built at `host.rs:11057-11059` | `VICTORY_FETCH_CHECK=1` in the next batch (no build) | positive control already in torn.rs tests; the run line "pieces fetched and hashed / suspect / fetched because suspect" must be nonzero-capable | correctness observer; cost 3-4 ms per 96 MB hashed spread over landing threads (CODE comment torn.rs:32-33, our own estimate, not re-measured) | 0 build; MAX adds to batch |
| 4 | **Census column: GetWriteWatch overlapping OUR VirtualQuery / VirtualProtect.** Tests R1's contention claim on our rig before any change. `prot.rs` already times every `VirtualQuery` (`region`, :417-431) and `VirtualProtect`; add a global in-kernel counter there and a census column "while a protection query/change of ours was in the kernel" next to the existing "while another asking was in the kernel". | `watch/census.rs` (column), `prot.rs:417-431`, `set_run_old` (:471) | inside `VICTORY_WATCH_CENSUS=1` (count only) | census test: a thread holding a `VirtualProtect` loop while another asks -> column > 0; with no protect thread -> 0 (both witnesses) | decides #5 and feeds WRITE-WATCH-1 part 2; 0 ms | S, Sonnet (WRITE-WATCH-1 owner) |
| 5 | **R1 mechanism on our real target: the guard hold/drop region queries.** MEASURED (run 20261206-214554, `prot_cost`, per second at ~26 fps): `vq=14,161` VirtualQuery calls, `vq_ms=51.55`, by `[hold, drop, ..., forget] = [7007, 5063, ..., 2091]`; `vp=13,646` VirtualProtect, `vp_pages=218,336` (16 pages a call on average). So ~540 region queries and ~2 ms summed a frame. A hold of <= 16 pages could ask ONE `QueryWorkingSetEx` for the per-page protection of resident pages and fall back to `VirtualQuery` for any page not valid / shared / mixed. | `prot.rs:417-431` (`region`), callers in `hold` (:680-) / drop / forget | `VICTORY_PROT_QUERY=ws` (launch, default unset = VirtualQuery) | `a_hold_restores_each_pages_own_protection`: 16 pages, RO/RW mixed, one never touched (not in working set) -> after hold+drop every page has its original protection; the never-touched page went through the fallback (counted). Must fail if the WS answer is trusted for a non-valid page. | GUESS <= ~1-2 ms/frame summed, of which <= ~0.3 ms on the submitting thread (prep split: guards 0.75 ms submitting / 4.84 helpers, VQ about half of guard time). Worth it only if #4 shows contention. | M, Opus (protection semantics) |
| 6 | **O2D, step 1: count what we answer.** We answer every occlusion query with a constant (count 1<<20 / binary 1) at resolve; no host query runs (CODE `list.rs:1992-2036`, `query.rs:1-2`). Count resolves per frame by kind and by list, and whether the title reads them before or after the fence. | `list.rs:1992` `resolve_queries` | `VICTORY_QUERY_COUNT=1`-style count line (new name of ours) | count test: two resolves of kind 0 and 1 -> line says 2, unaccounted 0 | U_Lim on ms: Zeo measured 42% hidden answers on their title (CLAIM); a real answer lets the title skip work we draw today. GX is SILENT on queries: a real answer changes title-visible behaviour = user sign-off | count S Sonnet; real queries L Opus |
| 7 | **R6, step 1: time our draw-time texture pass.** Our foreground equivalent of their 17 ms texture pass is the texture slot pass in draw recording (`draw.rs` `early_textures`, :355-:646), run on the title's recording threads; it has NO per-frame ms line (NOT OBSERVED; the frame line's "textures 0.0 ms" is the submission-side refresh, `texture.rs:1521-1537`). Our ahead stats show lists meeting a PENDING upload 3,542 times in 65,000 (run 20261206-205848), against Zeo's 5,348 in 140k before R6 (CLAIM). If the pass is large, move it onto `victory-aside` (exists: `host/aside.rs:46-82`, `VICTORY_HEAP_PASS_ASIDE`, default ON, today only the heap's buffer views). | `draw.rs` texture pass; `host/aside.rs` | count first: inside `VICTORY_PREP_SPLIT` | timer positive control: one pass with N slots -> ms > 0 | U_Lim until counted | count S Sonnet; move M-L Opus |
| 8 | **R2-class bookkeeping in descriptor making.** MEASURED (run 214554 prep split): `desc_make` 67 jobs 16.89 ms a frame on other threads, of which driver creates 0.62 and lock 1.07: ~15 ms is our bookkeeping (ARCH-PARKED-1 DESC_BY_CONTENT measured the same: 16.80 of 17.82). R2's four cuts (no cache probe for non-reusable inline constants, reuse the allocator's known GPU VA instead of asking again, move the strong reference instead of clone+release, reuse the retirement vector) are bookkeeping cuts of exactly this kind. Not checked which of the four apply to ours. | `descriptor.rs:758-768` (making jobs), `descriptor/host.rs` `mirror` | count first (`VICTORY_DESC_BOOK` exists) | per cut: descriptor bytes and lifetimes equal on/off | GUESS: beside the frame (victory-heap-sync), so wall ms only if that thread gates a list | M, Sonnet to profile, Opus to cut |

Top three for the user: #1 (A4 defect is in our tree and reachable in the rig: `VICTORY_UPLOAD_AHEAD=1`), #2+#3 together (relay copy-queue
readback: unchecked wait and the torn-fetch observer off), #4->#5 (R1: our real region-query population is the guard hold/drop, not
ray tracing).

## 1. R1 (their 5.1): bounded index-page validation instead of region-wide queries

(i) **Mechanism (CLAIM).** Before the CPU reads a small DXR index-buffer span, ask `QueryWorkingSetEx` for its <= 16 pages; accept only
resident, valid, readable pages; else the original region-walk validation. Measured on their rig: native write-watch elapsed 5.3-5.5 ->
2.5-2.6 ms a frame; 8,338 hits / 8 fallbacks; "a shared-allocation contention case involving native write-watch" in a native test.

(ii) **Ours.**
- **Their exact target is ABSENT / INCOMPATIBLE (CODE).** Our host ray tracing never scans title index buffers on the CPU. It builds
  from the host copies the draw path keeps (`hostrt/build.rs:16-22`, `crate::shadow::existing`, shadow.rs:12635; none = refused "no
  index copy"); format-53 indices are decoded and clamped on the card (`build.rs:682-683`). The CPU reads only description words, through
  `ReadProcessMemory` (`build.rs:1235-1262`, `Safe`), a few u32/u64 per geometry. No `VirtualQuery` in `hostrt\`. The census point
  "memory.rs (RT directory)" is 4.3 GetWriteWatch calls, 0.008 ms a frame (MEASURED run 214554). Nothing for R1 to cut there.
- **The mechanism itself EXISTS in ours, independently (CODE + our history).** `texture.rs:2104-2148` `readable()` asks
  `K32QueryWorkingSetEx` for up to 256 pages at once and falls back per page to a one-byte kernel read (`host::read_into`), not to a
  region walk. Its reason is recorded at `texture.rs:2090-2099`: one `VirtualQuery` in the title's 1.1 GB block took 8.8 ms (round 6),
  and "while it ran the submitting thread's write-watch askings waited behind the walks (run 76: 8-22 askings a frame of 6-21 ms each,
  46-172 ms)". That is our own measurement of R1's contention claim (historical, MEASURED then; the VirtualQuery route survives as
  `VICTORY_COMMITTED_QUERY=1`, default off). `mapped_bytes` (:2178-) asks one page per 64 KiB block (run 81 reason at :2208-2215).
- **Region queries still on per-frame paths (CODE, counted where a counter exists):**

  | site | what | per frame (MEASURED, run 214554 / stack samples late2-215505) |
  |---|---|---|
  | `prot.rs:417-431` `region` (guard hold / drop / forget) | VirtualQuery for the protection to restore | ~540 calls, ~2 ms summed (prot_cost per second: 14,161 / 51.55 ms at ~26 fps); 25 of 2,198 samples x 11 threads in late2 |
  | `texture.rs:2129` `readable` | QueryWorkingSetEx (already R1-style) | 33 samples in late2 (largest NtQueryVirtualMemory leaf) |
  | `watch.rs:6039` `is_view` | VirtualQuery, guard path | 2 samples (census) |
  | `host.rs:17406` copy_mapped_receipt / `:17516` `read_sparse` | VirtualQuery walk, ONLY on a failed whole copy of >= 64 KiB | 5 samples (late2); the R1 shape (small span in a big region) but a fallback path |
  | `watch.rs:3619-3657` `placeholder` | NtQueryVirtualMemory class 7, 1/100 of known holes a frame (`look_at_holes`) | not seen in samples |
  | `host/card_steps.rs:1256`, `shadow.rs:1981/2017`, `lazy.rs:939`, `gpuowned.rs:701` | VirtualQuery, set-up / test / rare paths | not seen in samples |

  For scale: NtGetWriteWatch is 205 samples in late2 and 228 in the census sample; all NtQueryVirtualMemory leaves together 65 in late2.

(iii) **Does the problem exist here?** The cost R1 removes (long walks) we already removed for textures (above). What remains is many
SHORT queries (avg ~3.6 us: 51.55 ms / 14,161) on guard holds, plus ~13,600 VirtualProtect a second. Whether these delay GetWriteWatch
on our rig is NOT OBSERVED today: our census column "while another asking was in the kernel" counts only overlap among OUR GetWriteWatch
calls (texture.rs point 198.8 calls / 0.601 ms a frame; twin 1.3 / 0.253 ms), not overlap with VirtualQuery / VirtualProtect.
- Can an address-space query contend with GetWriteWatch on the same allocation? EXA (untrusted): the Windows Research Kernel's
  `NtQueryVirtualMemory` scans the process address map region by region; `NtAllocateVirtualMemory` takes the address-creation mutex and
  the working-set mutex; another VIctory fork's public commit text says a VirtualQuery walking a 4 GiB window holds the address-space
  lock ~75-80 ms and stalls GetWriteWatch on other threads. Our own run 76 (above) is the same observation. So: plausible and once
  measured here for LONG walks (MEASURED, historical); for our current short queries U_Lim. VirtualProtect (exclusive change of
  protection) is the likelier contender: GUESS.

(iv) **Opportunity:** #4 (census column) then #5 (bounded working-set query in `prot::region` for <= 16-page holds). Keep a fallback
exactly as Zeo did; count hits / fallbacks (admission line: candidates = WS-answered + fallback by reason, unaccounted 0).
Caveat for #5 (CODE reasoning, U_Lim): the working-set answer gives a page's protection only when the page is valid (resident); a
never-touched or trimmed page is "not valid" and must take the fallback; shared (section) pages need checking before trusting the field.

(v) **Their limits that apply:** residency is not a mapping guarantee (we already treat it so: `readable` falls back to a kernel read);
the saving is per run, not per hit (CLAIM); they did not identify the kernel lock (U_Lim for them and us).

## 2. R6 (their 5.5): background texture service

(i) **Mechanism (CLAIM).** A dedicated texture worker takes routine texture preparation off the rendering-list threads, coalesces requests
by heap, checks identity and readiness, routes first uploads through the ahead COPY workers, hands back what needs a list through a
generation-aware bounded handback. Foreground texture pass 17.1 -> 1.6-1.9 ms a frame; background 7.7-8.1 ms; PENDING encounters
5,348 -> 1-3; longer max upload latency and partial-maturation age.

(ii) **Ours.**
- `host/aside.rs` (CODE): `VICTORY_HEAP_PASS_ASIDE`, default **ON** (:46-48); thread `victory-aside` (:64-71); it runs the pass over
  the heap's **buffer views** (`crate::draw`) for a list, the list's close waits for it (`Coming::wait`, :26-37; `WAITED` us counted).
  Not textures. Frame line: "heap buffers 1.0 passes 4.2-4.9 ms" (MEASURED run 214554).
- `texture/ahead.rs` (CODE): `VICTORY_UPLOAD_AHEAD` (launch, default 0; **1 in the rig**, run 214554 env): two "uploads ahead" threads on
  one COPY queue, batches of <= 16 MB / 64 textures, only textures no list used yet (`claim`, :98-146). The texture pass that decides
  what to upload still runs where the title records (`draw.rs` texture pass, :355-:646; `take` called at `draw.rs:4408-4419`).
- No `victory-textures` worker, no coalescing by heap, no generation-aware handback: **MISSING**.

(iii) **Problem here?** NOT OBSERVED: no ms line for the draw-time texture pass (section 0 #7). The ahead line of run 20261206-205848
(MEASURED): 65,000 uploads, 1,807 MB, 0.2 ms average from asking to landed, longest 47 ms, 891 turned down, 3,542 waited for by lists.

(iv) **Opportunity:** #7: count first; move only if the pass is a real share of the submitting/recording threads. Carry A4's contract
(#1) first: R6 routes MORE work through the ahead workers, so the false-success defect would get more chances.

(v) **Their limits:** background time is not recovered frame time (work overlaps and moves); tail latency and handback residence rose;
the earlier-activation variant (their A6) was rejected (natural duplicate requests -> two passes per credit).

## 3. O2D (their 4.1): occlusion queries

(i) **Mechanism (CLAIM).** Real native occlusion queries; a result belongs to (query identity, generation); a later query or reused slot
never reads an old result; resolve in another list than the begin/end ("cross-list") handled after verified completion; fallback answers
counted apart. 122,618 measured answers, 42% hidden, 98.3% measured.

(ii) **Ours: FALLBACK "VISIBLE" for every query (CODE).** `query.rs:1-2` ("no query ever produces a result; the heap only remembers its
description"); `BeginQuery`/`EndQuery` are no-ops except a diagnostics coverage mark (`list.rs:1971-1981`); `resolve_queries`
(`list.rs:1992-2036`) writes, through `defer_write` (landed with the list), occlusion = 1<<20 samples, binary = 1, timestamps = GPU clock,
pipeline statistics = 0. Nothing is dropped; nothing is measured. Host `ResolveQueryData` appears only for our own timestamps
(cardzones, stamps, spans, host.rs:14000).
- Contracts: no GX / CP / LD rule names queries (grep of `docs\contracts\*.md`): **SILENT**. A constant "visible" is a legal-looking
  answer that never culls; switching to real answers changes title-visible behaviour (what the title draws) = user sign-off.

(iii) **Problem here?** A cost, not a defect: every draw the title would have culled by a query is drawn. How many: NOT OBSERVED (no count).

(iv) **What real cross-list results would need (CODE reasoning, Opus, L):** a host query heap per title heap; `query_mark` records host
`BeginQuery/EndQuery` into the host list at the title's place (our lists are recorded at submission through the card-steps / prelude
machinery: the begin and the end must land in the same host list or in lists ordered on one queue); `resolve_queries` records a host
resolve into a readback buffer and the title's result lands with that list's fence (`defer_write` already lands after the list ran:
reuse it with a measured value instead of a constant); identity = (title heap, index, generation bumped at each Begin) so a reused slot
never takes an old answer; a fallback "visible" kept and counted when a begin/end pair is split across queues or never closed.
Step 1 is #6 (count).

(v) **Their limits:** delivery shown, no measured geometry saving; not proof any texture is safe to evict.

## 4. A4 (their 4.4): asynchronous upload completion. **DEFECT PRESENT IN OURS: YES.**

Our worker: `texture/ahead.rs:240-263` `work()`:
```
value += 1;
if let Err(e) = self.copy(&jobs, value) { tracing::warn!(..., "uploads ahead did not run"); }
finish(jobs);
```
`finish` (:318-356) then sets `staging.uploaded = true`, `staging.dirty = false`, `note_held()`, `copy.ahead = DONE`, adds to the
success counters and runs every `then` callback (the show-after flips, `descriptor/host.rs:3236-3245`). `there()` (:360-362) answers
DONE, and the texture pass then treats the texture as filled (`draw.rs:3381`, `:4385`; `descriptor/host.rs:3260`). A texture picked
by index is uploaded once and then only when its memory changes (`descriptor/host.rs:853-859` comment), so a failed first upload
GUESS: stays wrong until the title rewrites that memory. Graph check: `finish` has one caller, `work()` (graphify explain, graph a few
lines behind the tree). Reachable in the measured config: `VICTORY_UPLOAD_AHEAD=1` in the rig (run 214554). Field incidence: 0 warnings
"uploads ahead did not run" in the 12 newest run logs (MEASURED; same as Zeo's "zero reported failures").

Their eight points against ours:

| # | their point | ours (CODE) | verdict |
|---|---|---|---|
| 1 | claim registers exact copy, serial, staging at PENDING, incl. before dispatch | `claim` :123 CAS NONE->PENDING; job (staging, copy) pushed to `ON_THEIR_WAY` by `copy.serial` :140-144 before `send` | YES, by serial (no generation beyond the serial) |
| 2 | validate usable staging, not just a hash / zero bytes | `Worker::copy` :266-268 calls `staging.refresh()`, which returns nothing (`texture.rs:1514`); with `once` set and a hash present it returns 0 bytes without reading (:1584-1586); a short read is not reported | NO |
| 3 | require the worker's MATCHING COPY fence, reject the removal sentinel | own fence per worker, `Signal(value)` then blocking `SetEventOnCompletion(value, null)` :283-285: matching fence YES; no `GetCompletedValue >= value` re-check, no sentinel check | PARTIAL |
| 4 | only confirmed completion updates state, counters, callbacks | `finish` runs after Err too (:258-261) | **NO: the defect** |
| 5 | pre-submit failure leaves the generation eligible for ordinary retry | state set to DONE: no retry; `listed()` CAS NONE->LISTED then fails (state DONE), list path skips | NO |
| 6 | uncertain completion keeps resource / staging / allocator / list owned through terminal handling; no DIRECT fallback racing COPY | Err after `ExecuteCommandLists` (Signal / wait fails) -> next loop `allocator.Reset()` on possibly running work; `listed()` gives up after 1 s (:182) and `drain()` after 2 s (:164) and the list then records its own upload while the COPY may still run | NO |
| 7 | early / concurrent / late callbacks once, notify outside the lock, accounting settled once | `Job::then` runs now if already done, else queues (:62-71); `finish` takes the list once, calls outside `ON_THEIR_WAY`'s lock, removes after callbacks (:342-354); BYTES subtracted once | YES |
| 8 | publication validates heap lifetime, current generation, descriptor key, destination serial | flip checks the slot still names the same descriptor record (`record_key(handle) == key`, generation in the slot word) and, when late, that memory is still mapped (`descriptor/host.rs:3443-3466`); it cannot know the upload failed (callback fires anyway); heap lifetime: `heap` is a raw pointer in the Flip (:3243) | PARTIAL |

**Smallest fix** = section 0 #1 (points 4, 5, 6 and the sentinel half of 3). Point 2 (staging validation) is a second, separate step:
make `refresh` return whether the bytes it should have read were read (the `expected` field set at :135-137 exists for this) and fail
the job pre-submit when not. Must-fail test as in section 0. Contract: the visible effect is a texture shown before its bytes are
there; title-visible only as picture, GX SILENT on our internal staging; nothing of the title's memory model changes.

## 5. M5 / M6 (their 4.2): readback after the producer's fence; torn-fetch repair

(i) **Mechanism (CLAIM).** CPU reads card-written bytes only after their real producer finished; the dedicated readback waits on the
MATCHING COPY fence with a checked wait (`7070ea8`, "rather than relying on an unchecked event wait"); a torn fetch (a later flight
writing a piece while it is fetched on the copy queue) is detected and repaired (24 checks, 12 suspects, 12 repairs, 0 wrong final).

(ii) **Ours (CODE).**
- Producer ordering: `relay_worker` takes items only when the host fence's completed value reaches each flight's fence
  (`host.rs:7701-7709`: `GetCompletedValue`, `fence_device_removed` -> `fail`, `landable(&fences, completed)`); its own wait result
  (:7736-7750) is not trusted: the loop re-reads the fence. **The producer is behind its own fence: YES.**
- The fetch itself (`relay_land`, :11161-11220): a copy list `CopyBufferRegion` from each copy (or the flight's captured arena slot) into
  the fetch buffer; on the copy queue (`relay_copy()`, :4504-4507, `VICTORY_RELAY_COPY=1`) `Signal(fence, sent)`, then
  `SetEventOnCompletion(sent, event)?` and **`WaitForSingleObject(event, INFINITE)` with its result ignored** (:11194-11198); the direct
  queue path the same (:11211-11214). The fence is the fetch's own (`f.fence`, value `sent`): matching, not a stand-in. But no
  `GetCompletedValue() >= sent` and no removal-sentinel check after the wait. **= the M6 defect class: PRESENT (fix: section 0 #2).**
- Torn fetch: our observer is `host/torn.rs` (`VICTORY_FETCH_CHECK`, default 0): hash each fetched 64 KiB piece against the flight's
  end-of-flight hash; a mismatch makes the piece "suspect" and the next flight that may write it fetches it again until it comes down
  whole. **Off in the rig while RELAY_COPY=1 is on** (run 214554 env: RELAY_COPY=1, FETCH_CHECK absent). Section 0 #3.
- `VICTORY_RELAY` in the rig: unset -> stage 2 ("exact", `relay_exact`, :4478-4484) when the relay is on (`relay()` :4467-4470 needs a
  late stage and `shadow::relay()`). `VICTORY_LATE_WAIT` not set by name; `VICTORY_LATE_WAIT_LISTS=256`, `VICTORY_CARD_STEPS=2`.
  Zeo's set (`RELAY=2, RELAY_COPY=1, LATE_WAIT=3, CARD_STEPS=2`) is close to ours by name; values are NOT to be imported (user).

(iii) **Problem here?** The unchecked wait matters only on device loss or a bad handle (INFINITE wait returns WAIT_OBJECT_0 otherwise):
correctness on the failure path. The torn fetch is a live correctness hazard with no observer in the rig (U_Lim on incidence).

(v) **Their limits:** fixture evidence, no gameplay speedup; "never replace dependency checks with elapsed time or an unrelated fence".

## 6. The rest, and their negative results against our items

| their item | ours | verdict / what their result warns us about |
|---|---|---|
| R2 descriptor scratch ownership | `VICTORY_DESCRIPTOR_SCRATCH_OWNERSHIP` absent; our making jobs measured 16.89 ms, ~15 of it bookkeeping (run 214554 prep split) | MISSING; target exists (section 0 #8). Their R2: CPU -2.3% median, D4 road failure never explained: test lifetimes exactly |
| R3 / M2 direct whole copy | `VICTORY_M2_DIRECT_WHOLE` absent; our refresh reads through `copy_mapped` (host.rs:17414) into the copy; not checked whether a scratch hop exists | NOT CHECKED in depth; their effect was within noise (35.03 vs 35.42/38.54 ms aggregate) |
| R4 / M1-A sparse plan | absent by name; our shadow point answers 812 of 814 entries a frame from the journal without a kernel call (census, run 214554) | different mechanism, same aim; their R4 worsened late texture age |
| R5 / M1-B journal blocks (REJECTED: +2.5-2.7 ms prep, instability) | WRITE-WATCH-1 part 2 design "one shared journal per epoch" | WARNS: a generation per 64-page block cost them prep time; our GUARD-PARTS (ARCH-PARKED-1 A) was parked for the same reason (bookkeeping > copies). Budget the journal's per-item cost first |
| A1 stale clean-observation reuse (REJECTED: two native counterexamples, CPU writes and ordered deferred copies) | user rule 02:05 "never carry an empty answer forward"; census: ask_ahead EMPTY 90.8 of 137.5, REPEAT 67.5 (55.9 empty) a frame | WARNS directly: the temptation in our census numbers is exactly A1. Share answers only inside a proven write epoch |
| ARRAY-EXACT (deny-compression exact view, 540 copies / 124 MB avoided) | switch absent; not checked how our arrays upload | NOT CHECKED |
| M3 GPU upload heaps / WC BAR (no title gain) | TWIN-UPLOAD-1: our twin IS one GPU_UPLOAD heap; 9.5 MB in 0.34-0.40 ms; no route gain | INDEPENDENTLY REPRODUCED |
| M4 in-place memory (GPU writes not seen by CPU write-watch) | our H_Lim (CLAUDE.md: GPU DMA does not set CPU PTE dirty bits); TWIN_HOME=title parked for cost (69-75 vs 29-31 ms) | INDEPENDENTLY REPRODUCED |
| whole-table dedupe / indirect merge (stale materialization under collision) | DESC_BY_CONTENT (parked for cost: saves <= ~0.3 ms) | WARNS: any content key must be exact host identity, never a guest-record match |
| A5 earlier publication / deferred CBV publication (unsafe: reader before owner submitted) | TWIN-EXACT-2 v1 (a524ef5cf) published undeclared / never-sent / in-air bytes -> title crash | SAME CLASS, learned the same way |
| zlib cache (REJECTED: worse p95, road loading) | none in ours; DSTORAGE census: zlib 90-92% of bytes, decode a fraction of the request | do not build |
| placeholder backoff (off: can delay discovery) | `VICTORY_KNOWN_HOLES` default on (`watch.rs:3604-3615`) + 1/100 re-look a frame (`look_at_holes`) + runtime notices | ours kept, with a bounded re-look; their warning is why the re-look exists |
| adaptive unchanged rechecks (off: may delay unnotified changes) | TEXGEN P2-C skip without staleness bound (ARCH-PARKED-1 E, rejected) | SAME conclusion |
| A6 earlier worker activation (rejected), A7, A3 | ahead `claim` | nothing to do |
| queue turns (green cars / invisible textures) | none | do not build |
| guarded scalar alias stores, front-refresh planner | none by name | no |
| DirectStorage retained-section notice | not checked | NOT CHECKED |
| VR1 short retention (`VICTORY_TEXTURE_KEEP=0`) | switch present in ours | their result: footprint down, sweep 0.86 -> 10.6 ms, FPS worse. Do not default |
| **VR2 / VR2.1 VRAM reclamation** | none | **NOT TO IMPORT (user).** Their blockers: VR2 missed its target in play (23.68 GiB); VR2.1 0 whole heaps returned live, made-null 97 -> 903 (burst 831 in 5 s), "substantially worse visual fidelity" |
| **VR2.2 sampler feedback** | none | **NOT TO IMPORT (user).** Their blocker: an older descriptor snapshot may sample the old resource after the slot changes; feedback cannot be paired with the latest slot or the native resource alone |
| BC7 dictionary correction (3.2) | ported tonight from another donor as `VICTORY_BCPACK_BC7_FIX=1` (CNF-PORTS-2 sec. 1, default 0) | see below |
| BCP-1..3 SIMD decoder commits | not compared | NOT CHECKED |

**BC7 (their 3.2 vs ours).** Their CLAIM: the corrected reading (both sets of 16 indices straight after the width bytes, stride and
signed values kept) matched the SDK decoder on 5,734 streams / 362,172,416 bytes, zero differing; `gameplay_qualified=false`; separate
checkout. Ours (CODE, CNF-PORTS-2 sec. 1): `Tables::parse_with(bytes, old_bc7)` reads 32 indices from the word after the widths when the
switch is on: the same layout. What OUR tree claims: nothing measured (no stream captured, the old test passes both readings). One odd
data point of ours: in our shipped table the word after the widths equals the widths in 254 of 255 entries, so under the corrected
reading index 0 of every entry is the constant 4. Their oracle result outweighs our oddity IF their table is the same table (question
to Zeo, ZEO-FINDINGS-1 Q1). Until then the switch stays off and is judged by eye A/B (CNF-PORTS-2).

## For TWIN-EXACT-2 (ARCH-6 exact sync; forwarded by MAX)

What Zeo's M5/M6 and A4 mean for the hand-back (step B, value 3: fence-ordered GPU copies into persistent read-back buffers):
1. **Wait on the copy's OWN fence and check it.** Our relay fetch already uses its own fence but ignores the wait result and never
   re-reads the value (`host.rs:11194-11198`, `:11211-11214`). Step B's read-back must: Signal its own fence after the copy, wait,
   then require `GetCompletedValue() >= value` and reject the removal sentinel (`fence_device_removed`) before reading one byte. Never use
   the host fence or a flight's fence as a stand-in for the copy's completion (the copy runs after the producer; the producer's fence says
   nothing about the copy).
2. **Order: producer fence first, copy second.** The relay already enforces it on the CPU side (`landable`, :7701-7709). If step B
   records the copy on a COPY queue, add the GPU wait on the producer's fence (queue Wait) or submit only after the CPU has seen the
   producer's fence; CARD-STEPS-LATE-1 notes the deadlock risk of a queue Wait when landing work needs the same queue (only safe with the
   fetch on the copy queue).
3. **Torn copies.** A later flight can write the part while step B copies it (the copy queue runs beside later submissions). Our torn
   observer (`host/torn.rs`, hash of the piece vs the flight's end hash) is the existing tool; Zeo's fixture saw 12 suspects of 24
   (CLAIM). Step B should either copy only parts no flight in the air declares (your v2 book already defers those: 9.2 "Order") or hash
   and re-fetch. Turn `VICTORY_FETCH_CHECK=1` on in the arm that judges step B (section 0 #3).
4. **Outcome before state** (A4 point 4): publish and set the record / handed bits only after the checked completion; on a failed
   submit leave the record as it was so the next landing retries; on uncertain completion (submitted, wait failed) keep the read-back
   slot and list owned and go to `fail` rather than reusing the slot.
5. Your four fixture cases (same-value reset, partial write of a declared range, neighbouring CPU bytes, overlapping submissions) are the
   ones Zeo's M5 "byte parity" did not name; ours are stricter. Add Zeo's "first-room relay defect" as a regression only if they describe
   it (asked, ZEO-FINDINGS-1 Q4).

## Licensing and permission (before taking any SOURCE)

- We have prose only. A prose description is not source; nothing of Zeo's was copied into our tree, notes or tests in this task. The
  implementation opportunities above are written from OUR code; where a fix follows Zeo's described contract (A4's eight points), the
  idea is credited to Zeo in the commit text and CREDITS when built.
- Their tree is a fork of the same emulator. Upstream relicensed GPL-2.0-only -> GPL-3.0-or-later on 2026-11-27 (PROJECT.md publishing
  rule; only post-relicense upstream code qualifies). Before reading or taking any of their SOURCE (R1 `hwrt.rs` 67374d3/5648269/0aaf2db,
  A4 `texture/ahead.rs` + `ahead_fixture.rs`, M5/M6 7070ea8 / fdf29e7 and their native fixtures) we need from Zeo: (a) explicit permission;
  (b) the licence of their tree and of each file (GPL-3.0-or-later or compatible; whether their base predates the relicense, i.e.
  GPL-2.0-only files we may not take); (c) the attribution line they want; (d) confirmation that the files contain no SDK / kit text
  (their 3.2 used a Microsoft SDK checkout as an oracle: the oracle stays out of anything we take). Record provenance in
  `notes\upstream\` as for XCL. The request is in ZEO-FINDINGS-1 section 5; the user decides whether to send it.

## Not checked (and why)

- R3 / R4 / ARRAY-EXACT / storage notice against our shadow refresh and array uploads: time; their effects were within noise or narrow.
- Our draw-time texture pass cost (R6 equivalent): no timer exists (NOT OBSERVED, section 0 #7).
- Whether VirtualQuery / VirtualProtect actually delay our GetWriteWatch now: no observer (section 0 #4).
- How often the title resolves occlusion queries: no counter (section 0 #6).
- R2's four cuts against `descriptor/host.rs` `mirror`, line by line.
- BCP-1..3 decoder commits against our `bcpack.rs`.
- Kit (GDKX) not opened: the only title-visible question (queries) has no rule in our contracts (SILENT); the kit graph was not needed
  for the rest (internal host mechanisms). Notes graph not used: grep of WORKBOARD / ARCH-PARKED-1 / the named notes was direct and
  sufficient. Code graph used for `ahead::finish` and `texture::readable` (callers confirmed); the rest by file:line in 4adce7609
  because the graph lags the tree by a few lines.
