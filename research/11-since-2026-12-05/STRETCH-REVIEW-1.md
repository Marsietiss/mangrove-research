# STRETCH-REVIEW-1: independent review of max/stretch-back 0e7d3e78b (VICTORY_STRETCH_BACK) (2026-12-07)

Reviewer: Opus 5.5, acct 6. Read-only, except the throwaway worktree `W\build-stretch-review` (detached at 0e7d3e78b; mutants reverted, target deleted). I did not launch the game, push or post anything.
Labels: CODE (read in source, file:line at 0e7d3e78b), MEASURED (my test runs through tools\lock), EXT (Larp's source), GUESS.
The integration exe that the launches use (84fefc132) has the same code: `readers::landed` is at host.rs:14089, before `hand_back` at :14134, and `readers::declared(.., prepared())` is at shadow.rs:7226.

## Verdict: RUN WITH CHANGES

Do not launch with `VICTORY_STRETCH_BACK=1` before P1-A to P1-D are fixed. As written, the code does not keep two of the user's four constraints: newer CPU stores, and producer-fence ordering. It also breaks the author's own (d) claim on reused memory.

Both "ordering" defects survive mutation: every test still passes when the code is made to do the wrong thing on purpose. The (b)/(c) tests pass because they give the submission numbers directly. They never go through the real number source or the real landing sites. This is the vacuous-witness class (CONDUCTOR "reachability and vacuous zero").

`=count` may run as it is. It changes no byte or declaration: CODE, and the test asserts `count_lists == off_lists`. Its served / in-air split is not trustworthy until P1-A is fixed. STALE and quiet are.

`=0` is the old path in behaviour (details below).

## Scope

| id | status | evidence / what is left |
|---|---|---|
| S1 | done | Verdict RUN WITH CHANGES. Four P1 and five P2 findings, each with its sequence and smallest fix (below). Every question in the brief is answered. |
| S2 | done | 10 runs through tools\lock (baseline + 9 mutants, one build, mutants chosen at runtime by `STRETCH_MUT`). Baseline: 17 passed, 0 failed. Every behavioural mutant (7 of 7, including (c) and (d), which the author did not mutate) makes a named test fail. The 2 mutants that model the real defects (wrong producer number, landing told before the copy-back) make no test fail. Logs: `W\locks\stretch-review-mut\*.log`; mutant diff: `mutants.diff`. |

## The four constraints, as the code stands

| constraint | kept? | why |
|---|---|---|
| writable aliases | YES for two copies of the same address. NOT COVERED for a physical alias at another address (P2-2) | Nothing changes a protection, a guard or a class. The route only adds ranges (CODE; test (a)). Objects are keyed by virtual address. |
| newer CPU stores | NO (P1-A, P1-B, P1-C) | The write lock's wait compares the landing with a number that is not the producing submission's. On the synchronous path, the landing is reported before the copy-back. |
| producer-fence ordering | NO for our own wait (P1-A, P1-B, P1-C). YES for every fence the title sees | Title-visible fences and bottom-of-pipe writes still come after the copy-back on both paths (LD-A2 KEPT). The break is in the readers' own wait, which is what makes an LD-A20 (SILENT) no-fence read correct. |
| unknown readers conservative | YES outside held objects. NO on reused memory (P1-D) | `declared()` touches only ranges inside an object (CODE; tests (d)). A stale object over reused title-heap memory routes a buffer nobody identified. |

## P1 findings (fix before `=1` runs)

### P1-A: an object's write is stamped with the wrong submission number
- **CODE.** `Shadow::declare_gpu_writes` passes `prepared()` (shadow.rs:7226). `prepared()` is `PREPARED`, which is set only in `submit_inner` (host.rs:13447, `crate::shadow::preparing(this_submission)`).
- `declare_gpu_writes` runs earlier: when a list is translated (`draw.rs:7271` `readable`, `draw.rs:3099` `root_uav`), or for our own lists in `card_steps` (host.rs ~13280, card_steps.rs:1860). Both come before the carrying submission takes its number (`runs` are handed to `submit_inner` already recorded).
- So `back_at` = the number of the submission prepared before (N-k, k >= 1), never N.
- **Sequence:**
  1. The title records a dispatch that writes readback member M. It is declared while submission N-1 is being prepared: `back_at = N-1`.
  2. Flight N carries it. Flights up to N-1 land: `LANDED = N-1`.
  3. The title read-locks M. `classify` sees `LANDED >= back`, says **Served** and does not wait. The title reads bytes from before the card wrote (exactly what `=1` exists to remove), and the line counts it as served.
  4. Same for a write lock: `write_locked` sees no flight in the air. The CPU stores, then flight N lands the card's bytes over the stores (constraint (b)).
- **Smallest fix:** stamp at submission. `Shadow::writing()` (shadow.rs:7728) runs from `run_deferred` (host.rs:16388), after `preparing(N)`, for every declared range, forced ones included. Call `crate::readers::writing(address, len, PREPARED)` there, and have it do `back_at.fetch_max` for each overlapping object. Remove the `back_at` stamping from `declared()` and keep `left_at` there (count only).
- **Must-fail test:** in a shadow test, call `preparing(5)` before `declare_gpu_writes`, then `preparing(9)` before `writing()`, then `landed(5)`. A read lock must not be Served (must be InAir / Waited).
- MEASURED: the `number` mutant passes `0` instead of `prepared()`. All 17 tests still pass, so nothing checks this number.

### P1-B: a synchronous submission reports "landed" before its copy-back
- **CODE.** In `submit_inner`, `crate::readers::landed(this_submission)` is at host.rs:14084 (integration 14089). The copy-back comes later: `card_back` at :14125 and `hand_back(&back)` at :14129 ("submit: copying back"). The comment "a synchronous submission's copy-back is done with its wait" is wrong: only the card's wait is done there.
- **Sequence** (after P1-A is fixed, so that `back_at = N`):
  1. A title thread waits in `tex_lock` for N.
  2. `Host::execute` (synchronous) reaches :14084, and `landed(N)` wakes the waiter.
  3. The title reads M before `hand_back` lands it, or (write lock) stores into M, and `hand_back` then lands the card's bytes over the store.
- Today P1-A hides this, because the number is already too small.
- Reachable whenever `Host::execute` runs: synchronous title submissions, `execute_sync_present_copy`, `execute_sync_internal` (host.rs:12162-12185). How often in the profile: NOT MEASURED.
- **Smallest fix:** move the call to just after `hand_back(&back)`, `heap_twin::landed_sync` and `card_done`, before the texture read-backs and written values. Also add `crate::readers::landed(last)` after `hand_back(&back)` in the non-relay branch of `settle()` (host.rs:12743), which reports no landing at all (P2-3).
- MEASURED: the `hostorder` mutant reports the relay's landing before `hand_back.merge()`. All tests pass, so no test reaches either landing site.

### P1-C: only the first read after a write waits
- **CODE.** `classify` (readers.rs) does `read_mark.fetch_max(back.max(left))` before it decides, and returns Quiet when `back <= mark`.
- **Sequence:**
  1. Write N is declared.
  2. Read lock 1 (thread A) sets mark = N and waits. Its 20 ms run out (InAir), or it is still waiting.
  3. Read lock 2 on the same object (thread B, or A again) comes before N lands. `back <= mark` gives **Quiet**, with no wait: a stale read counted as "no write since".
  4. The vfx triangle collection is read-locked and CPU-written under that lock (EXT, Larp readbacks.rs:21-27), so a second reader is not hypothetical.
- **Smallest fix:** in Route, base the wait on `LANDING_SEEN && LANDED < back` alone, whatever the mark says. Use the mark only to choose the counter.
- **Must-fail test:** two read locks before the landing. Both must be Waited (or InAir with the limit 0), never Quiet.

### P1-D: objects outlive their buffer on the title's own heap, and route memory nobody identified
- **CODE.** Objects are let go only through `watch.rs` (OS-level free, unmap, remap, reserve: the 4 sites in the diff).
- Readback members come from the title's write-combined heap (`xmem_alloc_from_wc_heap`) and go back through `gbuf_release_parts` (0x4FA_FE10). That is a sub-allocator inside one reservation, with no OS call (EXT, Larp wcheap.rs:6-17).
- Larp hooks that release, and lets go any object that a new creation overlaps (EXT, Larp readbacks.rs:221-266 `created`, hooks.rs:1459 `buffer_parts_released`). The port instead *refuses* the new object (`Refused::Overlap`) and keeps the stale one.
- **Sequence:**
  1. Readback member M at [a, a+n) is held.
  2. The title releases it to its heap. No OS free, so it stays held.
  3. The heap gives [a, a+n) to a non-readback, shader-written write-combined buffer (for example a skinning output).
  4. Each shader write there is forced back (`=1`), and every `tex_lock` on it may wait 20 ms.
- In launch 1 (`UNIFIED_BACK=1`), that forces write-combined copy-back into memory the class rule kept on the card: the step STRETCH-BACK-1 itself names as the stretch carrier. The author's (d) claim ("a range outside every identified object is declared exactly as without the switch") does not hold there.
- A later real readback member at the same address is refused (Overlap) and never served. The table also fills toward MOST (4096), which gives Full refusals.
- **Smallest fix:**
  - (i) In `created()`, for every successful allocating creation, readback or not, call `let_go(start, start+len)` before classifying. This is Larp's rule, it costs one load when no object is held, and it uses the existing detour.
  - (ii) Better: a third detour on `gbuf_release_parts` (Larp's table: rva 0x4FA_FE10, memory at +0x18) that calls `let_go`.
- **Must-fail test:** `hold(OBJ)`, then `created(true, OBJ, LEN, 0x40, 0, true)` (not a readback object). Then `touches(OBJ, OBJ+1)` must be false.
- Watch on the line: `refused [... overlap N]` > 0, or `let go` = 0 over a long run, means the reuse is happening (NOT MEASURED).

## P2 findings

1. **Memory order.** `LANDED` is stored and loaded Relaxed (`landed`, `classify`, `wait_landed`, `write_locked`). The copy-back's stores (landing threads, `crate::land::each`) have no formal happens-before with the title's read after a Relaxed load. On x86, with locked ops in between, this holds in practice (GUESS).
   - Fix: `fetch_max(.., Release)` in `landed`, and `Acquire` loads in the three readers.
2. **Physical aliases at another address.** Objects are keyed by virtual address. A shader write declared through, or a lock taken at, another view of the same pages is not routed and not counted. That is the conservative direction, but it is invisible.
   - Fix: a counted refusal `aliased` for objects outside private memory (`lazy::title_memory_private`-style region test), or a count of locks and declares on view pages.
   - Test (a) covers two copies of one address, not two addresses of one page.
3. **Landings not reported.** When the relay is off, `settle()` (host.rs:12743) lands flights without `readers::landed`. Write locks then wait the full 20 ms, and reads count as InAir.
   - Not reachable in reflect62/63: the relay is on by default (shadow.rs:3076). But nothing says so on the line.
   - Fix: as in P1-B.
4. **Double counts and mixed pages.**
   - (i) `wcnoback::left(len)` still counts a range that `=1` then forces back, so the WC line over-counts what is left.
   - (ii) Forcing is byte-granular inside a copy whose rule leaves it. Pages that are part landed and part left on the card are new under `=1`. WCNB-CONTRACT B2/B4 name this class. That it is safe here is not shown (U_Lim).
   - Fix: count forced ranges that are not page-aligned on the readers line.
5. **Cost.** A wait of up to 20 ms inside the title's `tex_lock`, per lock. Bounded, but not measured (I_Lim). The note itself says NO CAPTURE.

## What I tried and could not break

- **`=0` is the old path.** Each call site of the diff, checked:
  - `install` returns at Off before reading the image.
  - `declare_gpu_writes`: one OnceLock load, then `declare_gpu_writes_by_rule` with the same closure.
  - `landed`: returns at Off.
  - `watch.rs`: `let_go` returns on `ANY == false`; `any()` is false.
  - The Meter line returns None.
  - `run.rs` adds one call, which returns.
  - Not bit-identical: there is a new call layer. But no byte path and no declaration changes.
- **`count` defers the `declare` calls until the rules have run.** The rules (`unified_pieces`, `wc_keeps`, `gpu_owned_split`, `ro_leaves_pieces`) do not read the list state that `defer_gpu_write` writes, so the declarations and their order are the same. The test asserts it.
- **Detour sites.**
  - The table matches Larp's for b99f876b (hooks.rs:1280-1290). The hash is checked first, then the bytes (`refusal`; must-fail test).
  - The displaced bytes are whole instructions: `41 57 | 41 56 | 56` = push r15, r14, rsi; `41 57 | 41 56 | 41 55` = push r15, r14, r13. Not RIP-relative, no branch.
  - `victory_loader::detour` writes a 5-byte rel32 jump to a page within reach, with the site compared again.
  - No other branch in integration 84fefc132 detours either rva (git grep).
  - Signatures (2 args and 1 arg) are those of Larp's whole-function replacements (pieces.rs:117, 391), which use nothing else. Whether no branch lands inside the displaced bytes was not disassembled (U_Lim, as the author says).
- **Thread safety and re-entrancy.**
  - `OBJECTS`, `LANDED_LOCK` and `PLACED` are leaf locks: nothing else is taken inside them, and no title code is called under them.
  - Our part runs after the title's function returns (`create` reads before and after; `lock` reads after), inside `catch_unwind`. Panic strategy: unwind (no `panic = "abort"` in Cargo.toml).
  - `mode()` is initialised in `install` before any title thread runs, so the one `tracing` call does not run inside a detour.
  - Condvar: `landed` takes `LANDED_LOCK` to notify after the `fetch_max`, so no wakeup is lost.
  - The `memclass` RECORDS table is filled whatever `UNIFIED_BACK` says, so the class admission works in launch 2 too.
- **Fence order on the relay path.** `readers::landed` comes after `relay_card_back`, `hand_back.merge()` and `copy_back_done`, and before any read-back, bottom-of-pipe write or Signal (host.rs:11834-11856). Flights land in line order on one thread. That is correct on this path. The defects are in the number (P1-A) and the synchronous path (P1-B).
- **Newer CPU stores on bytes the shader did not write** survive the landing: `copy_back_with` merges only bytes that differ from the submission's snapshot (shadow.rs:7845-7861). Forced ranges get snapshots like any declared range (`writing()` at submission).

## What each launch means

- **Launch 1** (`UNIFIED_BACK=1` + `STRETCH_BACK=1`).
  - Unknown readers keep the profile's class rule, unchanged by this switch: their write-combined, non-coherent and large-copy ranges stay on the card (MEM-A26 / LD-A1 broken there, as today).
  - Inside held objects, `=1` restores MEM-A26. After P1-A to P1-C it also restores our own ordering for the LD-A20 (SILENT) no-fence read.
  - With P1-D unfixed it can also force write-combined copy-back into reused, unidentified memory.
- **Launch 2** (`UNIFIED_BACK=0` + `WC_NO_BACK=1` + `STRETCH_BACK=1`, user 15:20).
  - Everything is copied back except shader writes into write-combined copies of at least `VICTORY_WC_NO_BACK_MIN_KB` (1024) that lie outside held objects. For those, nothing is declared (`declare_by_class` returns at `wc_keeps`): no snapshot, compare or landing.
  - What that allows (WCNB-CONTRACT sec. 1, written for value 2, which shares "nothing declared"):
    - B1: the title's CPU reads the old bytes. Historically measured: 5,089 title reads into skipped write-combined memory (board 881).
    - B2: a title store into such a page sends the whole page up over the card's other results (board 883: 42.5 title writes a frame).
    - B3/B4: other host copies, and smaller eager copies landing beside it, take title memory that lacks the card's bytes.
    - B5: a copy that is let go loses its card results.
    - B6: kernel and DirectStorage reads see old bytes.
  - So the approval covers more than "unknown CPU readers read stale". Card-side results can also be lost on CPU stores, aliases and let-go copies.
  - Held readback objects inside such copies are forced back by `=1` (CODE: the gaps are the whole object when `got` is empty).

## Sources used

- **graphify-code (src-current):**
  - `explain` on `shadow.rs::declare_gpu_writes` (callers: `gpu_writes`, tests), `host.rs::relay_land` (`relay_worker` caller), `shadow.rs::copy_back`, `draw.rs::readable` (translation callers), `shadow.rs::gpu_writes` / `prepared` (no inbound edges: method dispatch).
  - `path readable -> submit_inner`.
  - Callers of `gpu_writes`, `run_deferred` and `writing` were then found with rg, and the lines were checked in the worktree.
- **graphify-notes:** query on copy-back / readback / stale / fence / unified_back / WC_NO_BACK. It led to READBACK-MARK-1, READBACK-POOL-1, WCNB-REVIEW-1, COPYBACK-COUNT-REVIEW-2 and READER-REDIRECT-BUILD-1. I read WCNB-REVIEW-1 and WCNB-CONTRACT sec. 0-1 for launch 2.
- **Contracts** (`docs/contracts`, kit 10.0.26100.9661, own words): LD-A1, LD-A2, LD-A20, MEM-A26, read in LD.md and MEM.md. Raw kit pages were not opened: the contract rows carry their sources, and nothing here needed more.
- **Larp ref** (`ref\larp-20261207`): readbacks.rs (lifetime, created-over, read lock waits for nothing), pieces.rs (create/lock signatures), hooks.rs (table, release_parts), wcheap.rs (heap and release).
- **Exa:** not used. No question here was about D3D12 or driver behaviour; all were about our code and Larp's.
