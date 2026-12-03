# SUBSTRATE-WIRE-1: LOW_PRIVATE_WATCH ported onto fox-all and wired to L0_DMA (2026-12-02)

Implementation sub-agent. Branch `max/substrate-wire`, worktree `W\build-substrate-wire`, based on
`max/fox-all` **4030004c9** (clean). Three commits:

- `7491c1b92` — GPU asking substrate + the L0_DMA connection machinery.
- `fc5643c75` — HLE private substrate (xmem) + hooks.
- `49e861801` — `any_view` derefs the base (style, matches `has_alias`).

Diff vs base: **12 files, 1751 insertions, 17 deletions**. Source: `git diff aa56a2df6 exp/max-lowprivate`
(18 files, 2521 ins), the third exe **7cef695f9** (the asking optimizations preserved). Design source:
`MAX-LOWPRIVATE-1.md` (contract map s1, design s3, tests s4, card test s4b, asking-cost s7). Consumer:
`FOX-ZEROCOPY-1.md`. Review: `FOX-ALL-REVIEW-1.md` P2-4.

**BUILD/TEST: PENDING — could not run.** The user is playing fox-all (run 20261202-032412); the legacy
GAME-LOCK counts as **MEASURE = 0 build slots**, RAM **1.5 GB free < 2 GB floor**, C: **21 GB** (a fresh
double test build with no `target\` would risk the 20 GB floor). `tools\lock.py run --kind build` was
attempted and **QUEUED** ("MEASURE: no cargo while a measured run holds the PC"), then released — no cargo
started, no disk used. No check.py line exists yet; **no test has run**. Command for MAX when the session
ends (run ALONE, serial, no parallel base-cache race):

```
python -I W\tools\check.py build-substrate-wire --base 4030004c9
```

Everything below is verified by **CODE reading**, not by a build or a run. Labels: KIT / CODE / MEASURED / GUESS.

## 1. What was ported, and what was excluded

Ported (the LOW_PRIVATE_WATCH substrate only):
- `crates/victory-hle/src/modules/xmem/lowprivate.rs` (+`tests.rs`, 7 tests) — the runtime half.
- `crates/victory-gpu/src/watch/lowprivate.rs` (+`tests.rs`, 3 tests + ignored bench) — the asking half.
- Hooks re-derived for the current tree: `xmem.rs`, `watch.rs`, `inplace.rs` (`any_view` + the warp/card
  `low_private_part` tests), `host.rs` (Meter line), `shadow.rs` (declared-landings test + the L0 let-go),
  `dstorage.rs` (`into_pages`), `lib.rs` (re-exports), `host/send.rs` (`&l0` for the owned buffer clone).

**EXCLUDED entirely (titlewins, a different feature that rode the old branch):** `titlewins.rs`,
`titlewins/tests.rs`, and every titlewins-only hook — `descriptor.rs::preparing_put`, `perf.rs`
TITLE_WINS/LANDING_YIELD, `host/modmenu.rs` (the two menu switches), `throttle.rs` (titlewins line),
`land/tests.rs` (the titlewins land test), `host.rs` Flight.put / RelayBack.after / relay_hand_back puts /
land_back+relay_merge `after` params / put_us / booking / as_landing, `shadow.rs` merge_piece pub /
relay_merge+land_back `after` / keep_title*, `watch.rs` install() LANDING_YIELD/title_wrote hooks.
Verified: **0** titlewins/title_wins/landing_yield/keep_title/put_us references in the diff. A wholesale
merge was NOT done (it reverts ~43k exp2 lines).

## 2. How each hook was re-derived for the current tree (CODE)

- **watch.rs `kernel_written`** — split into `kernel_written` (the run-by-run hook) + `kernel_written_in`
  (one asking), exactly as the third exe. The current body had `prepsplit` timing added; preserved. The
  hook covers every caller (`ask_run`, `ask_rest`, `writes_with`) because they all go through `kernel_written`.
- **watch.rs joining gap** — the third exe's `ahead_gap` (<=1 MiB inside the reservation, else 8 MiB) is
  applied to **both** `ask_ahead` **and** `ask_more`. `ask_more` is the fox-copyup ASK_FLUSH port (new since
  the old base); its join loop is byte-identical to `ask_ahead`'s, so it needed the same hook or the
  ASK_FLUSH=1 arm would walk whole runs again. This is the main re-derivation the old diff did not have.
- **watch.rs guard-vs-watch** — unchanged mechanism confirmed: `writes_with` tries `kernel_written` first;
  `guard()` returns None for non-view memory (`is_view`), so write-watched private runs are asked, not
  guarded. `known_view`/`published` are false for a private run (no `title_memory_view` call). The
  GUARD_SHARDED/LOCK_TRIM/ARMING machinery is untouched (the substrate adds no protection).
- **xmem.rs** — every hook site re-read in the current tree and matched: `XMemVirtualAlloc` after
  `note_protection`; `Physical.private` field (derives Default); `write_physical`/`page_window` GATE;
  `XMemMapPhysicalPages` clear/same **before** `map_first`/`map_kept` and make **after** the slices, under
  the existing `_changing`; `map_alias`/`map_aliases` (3 sites: decouple batch, coalesced batch, page group)
  /`scatter` `clear_for_aliases`; `title_virtual_free` refuses_free/released. The current `map_first`,
  `Decoupled`, `page_map_coalesce`, `title_memory_protection_freed` sit around the hooks unchanged. A private
  run is not in `Physical.views`, so `map_kept`/`shows` see it as changed and fall through to the substrate.
- **dstorage.rs `into_pages`** — `drop(window)` before `pages_written` (the window holds GATE shared; the
  stream notice may wait for a change of mapping that needs GATE exclusive). Current site matched.
- **inplace.rs `any_view`** — added over the current `Views.views` BTreeMap (same shape); derefs the base.

## 3. The L0_DMA connection — verified by CODE (the point)

Chain with `VICTORY_LOW_PRIVATE_WATCH=1` + `VICTORY_LOW_L0_DMA=1`:
1. `xmem::lowprivate::make` replaces a placeholder piece with
   `MEM_RESERVE|MEM_COMMIT|MEM_REPLACE_PLACEHOLDER|MEM_WRITE_WATCH`, `PAGE_READWRITE`, one allocation per
   mapping call, 64 KiB-aligned, length a multiple of 64 KiB (CODE).
2. `inplace::private_whole(at, bytes)` (VirtualQuery: MEM_PRIVATE + MEM_COMMIT + PAGE_READWRITE + one region
   covering the range) **passes** for a card copy whose title buffer lies within one private run (CODE).
   The 174 MB heap copy spans three runs + a 2 MB hole, so it is still refused (one region cannot cover it)
   — its CPU side goes up as before; copies that fit one run (e.g. the 47/100/27 MB mapping calls) open.
3. `try_open_low_l0_dma` → `place_part` → `OpenExistingHeapFromAddress1` opens the heap (CODE).
4. `card_l0_dma_allows` → `l0_run_allowed(has_heap = !gone, !allow_uav, !changes_only, !send_changed,
   !written, bounds)`; `host/send.rs laid_out_with` routes dirty runs >= `L0_RUN_MIN` (512 B) to `l0_runs`;
   `record` does `CopyBufferRegion(shadow.buffer, a, &l0, bias+a, n)` straight from the title's memory (CODE).

The gate logic lines up: a non-UAV buffer in the all-on arm has `written=false`; `send_changed`/`changes_only`
still refuse (correct). Off (`VICTORY_LOW_PRIVATE_WATCH` unset/0): no run is private, `private_whole` refuses
guarded/view memory, L0 opens on nothing — the fox-all default, byte-identical.

### 3b. Heap lifetime on fallback (FOX-ALL-REVIEW-1 P2-4) — addressed

While a heap opened from an address stands, `VirtualProtect`/`VirtualFree` of its pages fail (error 87)
(KIT/CODE, inplace.rs header). The substrate's `back()` protects + releases a run going back to views, so an
open L0 heap would make the fallback fail (and the unprotected copy-out would risk a lost title write).
Fix implemented:
- `L0Dma` now holds `slot: Mutex<Option<L0Slot{heap,buffer}>>` + `gone: AtomicBool`.
- `card_l0_dma_allows` gates on `!gone` (no NEW run after let-go starts); `card_l0_dma` still returns the
  buffer (clone) while the slot is Some, so a submission **already laid out** records its runs (no TOCTOU).
- `shadow::l0_dma_let_go(at,len)`: mark gone, wait until `host::landed_ticket() >= started+queued` (the
  reviewed flight ticket, past `bury_lag` — the margin for a list recorded but not yet sent), then take and
  drop the heaps. On a 5 s timeout it `host::retire`s them instead (dropped after flights) and the runtime's
  release fails and keeps the run private (counted) — never a free under a flight that still reads it.
- `xmem::lowprivate::back()` calls `victory_gpu::title_memory_low_private_let_go(at,len)` **before** its
  change-of-mapping lock, where only `PHYSICAL` is held: no lock a landing takes is held while we wait, so
  the card finishes (landings advance FINISHED independently). Exported via watch/lowprivate + lib.

This is the review's "smallest fix when the substrate returns", implemented and switch-gated (only reachable
when a private run falls back AND L0 opened a heap on it; 0 fallbacks observed in run 135943).

## 4. Declared landings (the CRITICAL card-test finding, MAX-LOWPRIVATE-1 s4b)

The card's own DMA writes are **not** seen by the kernel write-watch (a card write names 0 pages — MEASURED
on the 5080, s4b). So zero-copy landings into private memory must be **declared** to the tracking. The path
is intact (CODE):
- `watch::landing(at,len)` notes `LANDED` per 4 KiB page (and `writing`); the land path calls it for every
  landing, private memory included.
- `watch::lowprivate::count` splits the pages an asking names into ours (`LANDED.since(page, now-1, now)`)
  and the title's; nothing named is dropped (a landing and a title store in one page are one bit).
- The refresh compares landed pages (`Shadow::take_landed_in` / `land_echo`) and sends only what differs.
- Test `shadow::landing_tests::in_write_watched_memory_a_landing_is_named_but_only_the_title_s_bytes_go_up`
  (ported): real write-watched memory, pages 1-3 landed, title stores in 2 and 5 → watch names 1,2,3,5;
  refresh sends only 2 and 5. Must-fail: if the landing compare were dropped, pages 1/3 would go up too.
- The warp/card `low_private_part` tests (ported) re-prove: a part opens in place, the GPU reads the CPU's
  bytes, 200 randomized rounds of CPU writes with the heap standing are all named (0 missed/extra), the
  GPU's write is at the title's address and names 0 pages on the card, back to a placeholder once gone.

## 5. Asking-cost risk and the exact measurement fields (the parked reason)

The substrate was PARKED (WORKBOARD 14:29, 1564): run 142909 measured **3.74 ms/frame** of askings over
**3428 MB walked**, against ~2 ms of guard waits it replaces; a second rig (tikD1337) saw no frame-time gain.
Micro-benchmark (MEASURED, this PC): GetWriteWatch+reset ~0.5 us/MB idle, **~3.5 us/MB under 12 busy threads**;
VirtualQuery 89-127 us/call. The third exe (7cef695f9, preserved here) cut asking: no VirtualQuery (run table
from the runtime), tight askings clipped to the caller range, joins <=1 MiB inside the reservation. Its judge
run was **never done**. With L0_DMA saving the CPU copy+upload, the **net is UNKNOWN** — the A/B decides.

Fields to read in the A/B (both per-frame lines):
- lowprivate line (`watch::low_private_line`, after the guards' line):
  `write watch over the 32-bit private runs per frame (VICTORY_LOW_PRIVATE_WATCH): N askings made run by run
  (A runs asked, R refused ...), **X ms in them**, **Y MB walked**; P 4 KiB pages named written: S landed by
  us ..., T the title's`. **X ms** is the asking cost; **Y MB** walked. Bar: X well under ~2 ms/frame needs
  Y well under ~400 MB/frame (~20 MB/submission). If submissions read the whole 174 MB heap copy each time,
  Y ~3.4 GB → ~16 ms at the busy rate → cannot beat the guards.
- L0_DMA line (`shadow::L0_DMA_STATS`/`L0_OPENED`, the switch's own line): **MB/runs** sent straight and
  **buffers opened** (and bytes). On the default route this is 0/0 (P2-4); with the substrate it should be
  >0 for copies that fit one run. The win is the CPU copy+upload those runs no longer pay.
- Also: `copies` ms, guards' lock waits, protection changes (expect down), and `VICTORY_SEND_OWN` MB / card
  pieces (the first exe's 3.1 GB feedback must NOT return — R refused should be 0).

Net win = (guard waits + copies + CPU upload saved by L0) down MORE than (X ms asking) up, at matched draws,
with the picture unchanged. **GUESS**: unknown until the A/B; the substrate alone was a judged loss.

## 6. Contract map (kit 10.0.26100.9661, own words; MAX-LOWPRIVATE-1 s1)

| rule | what the port does | status | control |
|---|---|---|---|
| AL-1/AL-3 (one memory per page at every address; map/unmap/remap) | private only where no page is shown elsewhere; bytes copied in/out on every map/unmap/remap; alias/scatter/page-copy/partial-remap → views first | KEPT (CODE) | `an_alias_of_a_private_page_falls_back_to_views`, `page_mapping_copies_and_scatters_fall_back_too`, `bytes_go_in_and_out_with_the_pages` |
| MEM-7 (write watch is the kernel's page-table bookkeeping) | private runs are write-watched; asked allocation by allocation; nothing named is dropped | KEPT (CODE) | `every_cpu_write_in_a_private_run_is_reported`, `an_asking_across_the_private_runs_is_made_by_allocation` |
| xmemvirtualalloc (32-bit flag only places; cache fixed at reserve; placeholder split/replace exact) | reservation stays a placeholder; per-mapping private replace; host write-back unchanged | KEPT (CODE) | `off_keeps_the_old_views`, `bytes_go_in_and_out_with_the_pages` |
| xmemmapphysicalpages (commits not zeroed; map over replaces) | bytes copied in from the pages (not zeroed); same mapping again a no-op | KEPT (CODE) | `bytes_go_in_and_out_with_the_pages` |
| WT-A1 (title store never waits/faults) | private run is read-write; the fallback's read-only moment makes a title write wait for the change and re-make it (`came_back`) | KEPT (CODE) | `a_title_thread_goes_on_using_the_rest_of_a_private_run` |
| LD-A1 (one copy; GPU store in place) | L0 only for !allow_uav; the heap is the title's memory, no second copy | KEPT (CODE) | `l0_dma_refuses_anything_a_shader_writes` (existing) |
| CP-A25 (reads at execution, not prepare) | L0_DMA reads title memory when the submission runs — KNOWN WEAKNESS (FOX-ZEROCOPY-1), off by default | UNPROVEN (picture gate) | A/B picture check; no device-free must-fail |
| MEM-A26/LD-A11 (CPU reads of WC see GPU bytes) | the title reads its own private memory; L0 landings declared (s4) | KEPT for private (CODE) | the declared-landings test |
| our rule: default off = byte-identical | every branch behind an empty-map/atomic check; L0 let-go only when a private run falls back | KEPT (CODE) | `off_keeps_the_old_views`; review by reading |
| our rule: a must-fail per claim | the 7 + 3 + 2 tests above; the card test names 0 pages for a GPU write | mostly KEPT | named above; **not run yet** |

SILENT rules are not treated as licence: the asking cost (kit silent on host backing) is counted/measured
(s5); CP-A25's read moment is the known L0 weakness, picture-gated.

## 7. Switch table

| switch | kind | values | default | what |
|---|---|---|---|---|
| `VICTORY_LOW_PRIVATE_WATCH` | launch (read once at the reservation; declared `launch_var!`) | unset/0, 1 | off | the 32-bit graphics reservation's mappings through write-watched private memory where no other address shows the page; off = views, byte-identical |
| `VICTORY_LOW_L0_DMA` | launch (existing, fox-zerocopy) | 1 | off | dirty runs >=512 B of a card copy go CopyBufferRegion straight from a heap on the title's memory; needs the substrate to open |
| `VICTORY_WC_BAR` | launch (existing) | unset/0, 3 | off | unchanged by this port |

`VICTORY_LOW_PRIVATE_WATCH` is launch-only (like `VICTORY_OWN_CPUS`), NOT a live switch in `perf::ALL` /
modmenu `SWITCHES` — so the golden-table tests (107/87) and the registry test are unaffected. It shows in the
run's `switches` line via the launch_var declaration. The workspace-wide `every_victory_variable_read_is_declared`
test is satisfied by the `launch_var!` beside the read in xmem/lowprivate.rs.

## 8. What was NOT done

- **No build, no check.py, no test run** (MEASURE + RAM floor + disk; s0). Compilation is verified by reading
  only — there may be compile errors a build would catch. The must-fail tests are ported but UNRUN.
- No game run, no eye, no exe, no card test run (the warp/card `low_private_part` tests are ported, ignored
  on default; the card one needs `--ignored --exact --nocapture` when no game is up).
- No push (brief). No subagents (brief). No waiting on a run (brief + memory).
- The L0 heap-lifetime flight-wait (s3b) is argued by CODE and reuses `landed_ticket`; it has no dedicated
  must-fail test yet (a two-thread test: a flight reading the heap vs a fallback letting it go). Recommended
  before default-on, with the review's other follow-ups (P1-1 WC_BAR WAR picture gate, P1-2 flight lifetime).
- `XMemVirtualQuery` still reports MEM_MAPPED for private runs (the old substrate's noted gap; its only
  caller, the BVH builder, reads flags/state — not changed here).
- The asking-cost net (s5) is UNKNOWN; only the A/B decides. Do not read the substrate alone as a win.

## 9. Sources used

graphify-code `query_graph` (watch.rs kernel_written/ask_ahead/LANDED/guard; inplace private_whole/place_part;
snapshot src-current 11-30, stale for fox-all — every line re-read in the worktree). graphify-kit available;
the kit facts here are from MAX-LOWPRIVATE-1 s1 (kit 10.0.26100.9661) and inplace.rs's own measured header.
`W\docs\contracts\` CP/GX/LD/MEM/WT rule ids; `W\docs\anchors\LOCK_ORDER.md`. WORKBOARD tail + MAX-LOWPRIVATE-1
/ FOX-ZEROCOPY-1 / FOX-ALL-REVIEW-1 read in full. **Exa: not used** — no driver/D3D12 question arose that the
kit facts + the code's own SAFETY/header comments did not answer (error 87 under an open heap,
OpenExistingHeapFromAddress1, CopyBufferRegion execution-time read are kit/code facts).