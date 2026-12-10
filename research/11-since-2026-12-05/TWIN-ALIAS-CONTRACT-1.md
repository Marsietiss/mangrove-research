# TWIN-ALIAS-CONTRACT-1: heap twin, Darner's sync timing, alias extra buffers against the XGDK contracts

Opus contract + test agent, 2026-12-05 20:1x. User order: write the map and the tests; no refute round, no waiting for one.

- **Code examined:** `exp/codex-full-arch` at `b4ea9748c` (read-only worktree `W\build-codex-full-arch`).
- **Tests:** branch `max/twin-contract` (worktree `W\build-twin-contract`, base `b4ea9748c`).
- **Production code:** no line changed. Only test code was added (section 6).
- **Line numbers** below are those at `b4ea9748c`. The tests were added after every cited site, so the numbers also hold on `max/twin-contract`.

## 0. Sources used

| Source | Used? | What it gave |
|---|---|---|
| graphify-code (`docs/graph/src-current`) | yes | The graph was built on 12-03 from `max/texcam 0b51433a7`. It holds **no node** from `heap_twin.rs` or `shadow/alias_extra.rs`: 0 of 22758 nodes are in either file. The query returned only older neighbours, such as the watch alias tests. I therefore read the files by hand with `rg`. **The graph needs a rebuild on `b4ea9748c`.** |
| graphify-kit + kit (GDKX **10.0.26100.9661**, `[kit-dir]`, KIT-VERSION.txt) | yes | Located the pages for MEM-A16 and for the descriptor heaps. Re-read in the kit: `[kit-ref:e9704767]` (the same physical pages may be mapped several times, and every mapping must carry the same cache attribute) and `[kit-ref:f1533fe9]` § [section redacted]. |
| graphify-notes | yes | `HEAP-TWIN-1.md` (§10, §11), `TWINS-REVIEW-1.md`, `TWIN-SYNC-1.md`, and the contracts' MEM section. |
| Exa | **no** | Every question was about our code, the kit, or our run logs. The one host-side question (LD-A5 row: does write-combined CPU data reach the card before `ExecuteCommandLists`?) is left as GUESS and named as the check owed. |
| Run logs | yes | `rel045-dev2-check\cause-b1-rev\bvh-runs\20261205-194339-*` (and the other twin runs of 12-04 and 12-05): the alias, page-copy, mapping and declared-shader-write counters. |

Labels: **KIT** (the contract row, with kit 10.0.26100.9661 behind it), **MEASURED** (a run log), **CODE** (a file:line read), **GUESS**.
Status: **KEPT / BROKEN / SILENT / UNPROVEN**. Both NOT EXERCISED (the site is reachable, but no event happened in any run) and N/A are stated where they apply.

## 1. What reaches what (switches and their defaults on the path)

| Switch | Default | In the measured runs (191918, 193916, 194339) | Sites it reaches |
|---|---|---|---|
| `VICTORY_HEAP_TWIN` | `0` (off: every hook returns at its first line) | **`1` = `all`**: GPU read-only **and** write-combined **and** cached non-coherent parts (`heap_twin.rs:696`) | xmem makes the heap private (`wants_private_in` `heap_twin.rs:250`). Placements: `place` (`:842`), `place_view` (`:922`). Sync: `host.rs:12087` → `sync` (`:1024`). |
| `VICTORY_TWIN_LATE` | `1` (admitted under late submission) | 1 | `late_refused` (`:232`); `0` refuses whenever `host::late()` |
| late submission | **on**: the relay default (`host::late()`, `host.rs:4094`), with `VICTORY_LATE_WAIT_LISTS=256` in 194339 | on | `twin_order` (`host.rs:11391`): O3/O4 |
| `VICTORY_TWIN_AHEAD` / `_JOIN` / `_CANARY` | `0` / `0` / `0` | 1 / 1 / 1 | cover-skip (`covered_by` `:1257`, clock read `:1278`); joined askings (`sync_joined`); canary (`:1051`, `:1482`) |
| fill of new placements (`fills_new`) | on whenever AHEAD, JOIN or CANARY is on, or late submission is on | on | `fill_uncovered` (`:1298`), from `place` and `place_view` |
| `VICTORY_HEAP_SYNC_FIRST` / `SYNC_FINE` / `SYNC_IN_PLACE` | `0` / `0` / `0` | 1 / 1 / 1 | `host.rs:12021`; `descriptor.rs:737`; `descriptor.rs:579` |
| `VICTORY_ALIAS_EXTRA_BUFFERS` | unset = off (`alias_extra.rs:13`) | 1 | `view_home` (`descriptor/host.rs:1838`, read-only structured views only) → `alias_extra::view` (`:75`) → `twin_view` (`:149`, private heap first, `:87`) → `heap_twin::place_view` |

The contract-safe twin mode is **`ro`**, and **no run since 12-05 00:00 used it.** Every measured twinsync and alias run used `1`.

## 2. Rule × mechanism

Key: **T** = heap twin (VICTORY_HEAP_TWIN). **S** = Darner's sync timing and the ordering O1-O4. **A** = alias extra buffers served from the twin (80044752e).

| Rule | Mech | What it does (site; config) | Status | Label |
|---|---|---|---|---|
| **MEM-A16** (one physical page at several addresses shows the same bytes) | T, S | The twin assumes no page of the heap is shown at a second address (header assumption 1, `heap_twin.rs:57`), and no code enforces it. xmem answers the title's mappings into the private heap by copying the page bytes in (`xmem.rs:385-400`). A later write through another mapping of the same physical page never reaches the heap: it is counted (`xmem.rs:1890-1895`), not carried. | **UNPROVEN**. NOT EXERCISED: run 194339 printed "pages mapped into the heap 0" and "aliases 0" on all 223 of its lines. With no physical pages in the heap, no alias can arise in this title and scene. | CODE + MEASURED |
| MEM-A16 | A | Twin views are cached by title address for the twin's life (`TWIN_VIEWS`, `alias_extra.rs:144`) and never rebound (80044752e). That is correct only while the heap's address→bytes relation is fixed, i.e. under assumption 1. | **UNPROVEN** (as above) | CODE |
| **MEM-A22 / MEM-A24** (a page-mapping copy changes the GPU page tables only, on the GPU timeline) | T, A | `map_alias` (`xmem.rs:2164-2172`): a copy **into** the private heap returns `true` and **does nothing**. Neither the twin nor its views ever see the source pages, although the GPU must see them at the destination; the flags are irrelevant to a no-op. A copy **out of** the heap goes the normal path, which refuses because the private heap has no physical pages. | **BROKEN** (CODE). NOT EXERCISED: "page-mapping copies 0" in 194339. The counter sits at the only entry (`map_alias`), so its zero means no events. There is no positive control. | CODE + MEASURED |
| **MEM-A26** (CPU reads of write-combined memory return the bytes, GPU-written ones included) | T `ro` | Only GPU read-only parts are twinned (`takes`, `:692`). A conforming title stores nothing there, so the title has nothing to read back. | **KEPT** | KIT (MEM-A29/A30) + CODE + MEASURED: declared shader writes on the twin were 0.0 in `ro` runs 20261204-230205 and 20261205-000006. The observer is armed: the same counter reads 30-130 per frame in `1` runs. |
| MEM-A26 | T `1` | Write-combined and non-coherent parts are twinned. Shaders store into them through twin buffers made with the UAV flag (`:820`, `place` `:842`), and nothing lands those bytes back in title memory (no code reads `t.mapped` except the canary). A title CPU read of GPU-written write-combined bytes returns stale bytes. | **BROKEN** (MEASURED exposure: 194339 declared about 35-97 shader writes a frame on the twin; earlier `1` runs 30-130). Whether the title reads those bytes is U_Lim. This is the same class as the shipped `unified_back 1` (README row 16). | CODE + MEASURED |
| MEM-A26 | A | The views are read-only structured views (`descriptor/host.rs:1838`: `read_only && !raw && format == 0`), so nothing is stored through them. | N/A (no writer) | CODE |
| **LD-A1** (one copy: a GPU store changes the title's bytes in place; bytes it never stores keep the CPU's) | T `ro` | No GPU store lands in GPU read-only parts. A GPU store through another host copy lands in title memory, and O3 then brings it into the twin before the next reader. | **KEPT** (for a conforming title) | KIT + CODE |
| LD-A1 | T `1` | Broken in two ways. **(a)** The title never sees shader bytes (the MEM-A26 row above). **(b)** The card loses them too. A sync copies whole 4 KiB parts the CPU wrote over shader bytes beside the CPU's store (`sync_run` / `copy_runs`). A new placement sets its chunks' asking back to 0 (`Twin::cover`, `:990`), so the next sync copies **every part the CPU ever wrote** in those chunks again. The header admits (b) (`:44-46`). | **BROKEN** | CODE + test witness (two `#[ignore]` tests that FAIL, §6) |
| LD-A1 | S (O3) | Flights whose declared writes (`back` + `texture_back_ranges`, `host.rs:11134-11142` and `11328-11336`) touch served spans land before the sync (`twin_order`, `host.rs:11391-11421`). A sync that began while such a flight was in the air never covers (`sync_now` `:1269`; `WRITERS`). **Gap:** bottom-of-pipe and label writes (`sent.writes` → `Late::Write`) are in neither `line.written` nor `twin_writes`, so a cover can predate their landing. | **KEPT** for declared writes (CODE + unit tests m1/m5). **UNPROVEN** for `Late::Write` in `1` (impossible in `ro` for a conforming title). Runtime: **NOT EXERCISED**; runs 191918 and 194339 show "O3/O4 0" with no writer flights. | CODE + MEASURED |
| LD-A1 | A | The views read the twin, the one copy the card reads, so the card side is consistent with T. | KEPT given T `ro`; inherits BROKEN under `1` | CODE |
| **LD-A5** (SILENT on the console: what a signal writes back) | T, S | Host side, not the console: CPU stores into the GPU_UPLOAD twin (a write-combined CPU mapping, `:769`) must be visible before the card runs the list. In the own-sync path, the copy and the submission happen on one thread. In the covered path, the copy is on the `victory-heap-twin` thread, published through the `COVER` mutex, and then submitted on another thread. | SILENT on the console. Host rule **UNPROVEN**: the GUESS is that x86 locked operations drain the write-combining buffers and that D3D12 makes CPU writes to upload heaps visible at `ExecuteCommandLists`. Owed: one Exa/spec check. | GUESS |
| **LD-A15** (SILENT: the same byte written by both sides in flight) | T `1` | Same byte: the title wins at the next sync. That is one of the two values, never a third. | SILENT; our outcome is defensible. Neighbouring bytes are the LD-A1 row, which is BROKEN. | CODE |
| **CP-A2** (the read moment is SILENT; reading later is legal only while the title cannot have been told "done" before the read) | T, S, A | The card reads the twin **at execution**. The twin is changed for later submissions while earlier flights are still queued (O2: the ahead thread, later syncs, placement fills). Fences and bottom-of-pipe values are told only after the card ran (`host::late`, "never earlier"), which covers fences. **Frame events are not covered:** with the default frame throttle level 0, the origin and flip are clock ticks (README row 1; `throttle.rs:606`). The title can therefore be told "presented" before our flights read, then rewrite per-frame memory, and the twin carries the new bytes to a queued flight. COPY under late submission has the same exposure from host preparing onwards; the twin widens it to the card's execution. | Fences: **KEPT** (CODE). Frame events: **UNPROVEN** (CODE + GUESS). The canary **cannot** see this: `look` flags only a twin older than title memory, and a newer byte read early is never "Lost". | CODE |
| **CP-A25** (ordering statement 1) / **WT-A19** | S (O1) | The stamp is taken at the title's put (`queue/behind.rs:191`), after its writes. A list held by a title wait is stamped 0 (`behind.rs:503`) and always syncs itself (GX-A17). The cover clock is read before the asking (`:1278`). A cover needs a complete sync, no writer flight in the air, and the same writer count (`covered_by` `:1257`). | **KEPT** | CODE + tests: `a_sync_covers_only_what_the_title_put_in_before_it_began`, **`twin_contract_cp_a25_a_covered_submission_holds_every_write_before_its_put`** (new; the real journal and clock), `a_write_between_asking_and_copy_stays_dirty`, `the_joined_sync_loses_no_write`. MEASURED: canary LOST 0 in 191918, 193916 and 194339, with flights in the air at 2.3-3.2 a second and a positive control of 0.9-1.6 (> 0). **GPU read-only parts only** (§3). |
| CP-A25 | T, A (placement) | A new placement or view is covered (`cover` `:979`) and filled from title memory where no earlier span covers it (`fill_uncovered` `:1298`; `place_view` `:949-960`). **Race:** in `place_view`, the covered check, the `earlier` snapshot and `cover` + fill take the lock separately, so two threads placing the same new range both fill. The second fill can carry newer title bytes into a range a list sent after the first fill already reads (the O2 class), or, under `1`, overwrite shader bytes. | **KEPT** single-threaded (CODE + `a_new_placement_is_filled_around_the_earlier_ones`). The race is **UNPROVEN**: GUESS that it is rare, never observed. | CODE |
| **CP-A12** (command-allocator memory) | T, S, A | `allocate_upload` (`list.rs:1957`) serves it from our own `Upload` arena, not the title's heap, so none of the three touch it. | N/A | CODE |
| **CP-A20** (GPU copies run in queue order; our CPU copies at submit are a known early write) | S (O4) | Before a submission whose CPU steps write served spans (`Step::Copy` / a free `Placed` / any `Run`), every flight is settled (`host.rs:11397-11410`). The copy is written through into the twin (`host.rs:14444`, `wrote_through`), and `ours` forces the next sync. This removes the early-write hazard for twin-served spans. Assumption: `Step::Host` writes no title memory (the `ours` predicate treats it as false). | **KEPT**, and stricter than the contract (§4) | CODE + `a_copy_of_ours_is_written_through_inside_the_spans_only` |
| **CP-A23 / MEM-A29 / MEM-A30** (GPU read-only memory: no GPU store) | T `ro` | `ro` places only GPU read-only parts. Nothing is landed from the twin. | **KEPT** | KIT + CODE (`ro_takes_only_gpu_read_only_parts`, `a_range_not_wholly_of_a_twinned_class_is_never_placed`) + MEASURED 0 declared in `ro` runs |
| **GX-A10 / GX-A12** (reuse after a crossed fence; fence semantics) | S (O2) | The twin's bytes change under queued flights only where the title rewrote memory. The title may do that only after a fence we tell after the card ran. | **KEPT** for fences | CODE (structural; I_Lim: no unit test, it needs a card) |
| **GX-A17** (list-side wait) | S | A held list is stamped 0 and never covered. | **KEPT** | CODE + the "no stamp" case of the cover test |
| **GX-A21** (the frame origin is the CPU throttle) | T, S, A | Inherited: our default origin and flip are clock ticks (pre-existing README row 1). | **UNPROVEN** for the twin; see the CP-A2 row | CODE |
| **GX-A31** (SILENT: do frame events alone license reuse?) | T, S, A | SILENT. Per CLAUDE.md, a SILENT rule must be counted, not assumed. Its counter exists in this build (`VICTORY_PACE_COUNT`, merged in b4ea9748c from 7a0b755ef) and has **never run** with the twin. | SILENT, **not counted yet** | CODE |
| **WT-A1** (title writes never fault or wait) | T | The private heap is kernel write-watched with no guards. Splits, joins and frees of parts are answered by xmem (`xmem.rs:3022-3034`). | **KEPT** | CODE + MEASURED: 0 write faults in the heap, run 045554 (board 05:2x) |
| **WT-A14** (SILENT: access during a mapping change) | T | The title's mappings never unmap the private heap, because xmem answers them. A mapping fill copies the page bytes in while title threads may read, so a torn page is possible. | SILENT. Stricter than the contract (no fault window). Fill NOT EXERCISED (pages mapped 0). | CODE + MEASURED |
| WT-A19 (journal duty) | S | Ask first, copy after; a write between the two stays dirty. | **KEPT** | CODE + `a_write_between_asking_and_copy_stays_dirty` |
| (descriptor records, MEM-A26 / CP-A25) | S | `SYNC_IN_PLACE` reads the records in place in the private heap (`descriptor.rs:579`). `HEAP_SYNC_FIRST` starts the round before the twin's waits and starts it again on `redo` (`host.rs:12021`). Records come from title memory, not from the twin. | **KEPT** (CODE). See U2 for the release race. | CODE |
| (our own memory safety; no console rule) | T, S | `heap_released` (`heap_twin.rs:302`, called from `xmem.rs:3033` before the host frees the heap) clears `PRIVATE`. A sync, the ahead thread, the canary or an in-place descriptor read that is already past its check reads the heap with no guard. | **UNPROVEN**: an access violation in our thread. A whole-heap release was never seen: "frees answered 0" and no release warning in any run. | CODE |
| **Alias view origin** (CP-A25 for views) | A | `origin` (`alias_extra.rs:190`) picks a 64 KiB base such that the bias is a whole number of elements and base + bias is the title's offset. The view's first element is the title's first element. | **KEPT** | CODE + `alias_base_preserves_the_physical_byte_for_real_structured_strides`, `..._rejects_an_impossible_residue...` |
| **Alias view lifetime** (80044752e) | A | A served twin view carries no epoch and is never rebound. A refused one carries the epoch, and its refusal is kept until the memory classes change. | **KEPT**, given MEM-A16 and MEM-A22 hold (both UNPROVEN or BROKEN above) | CODE + **`twin_contract_twin_views_are_never_rebound_and_epoch_views_are_after_a_remap`**, **`twin_contract_a_twin_view_refusal_carries_the_epoch_...`** (new) |

## 3. What "canary LOST 0 with flights in the air, positive control > 0" does NOT show

1. **Classes:** it samples only GPU read-only parts (`heap_twin.rs:1503`, `ro_only = true` at `:1051`). Under `1` it never looks at the write-combined or non-coherent parts, which are exactly where LD-A1 and MEM-A26 break.
2. **Direction:** it flags only a twin **older** than title memory (a lost CPU write). It cannot flag:
   - **a lost GPU write**: after a sync overwrites shader bytes, twin and title agree;
   - **a newer byte read early** by a queued flight (CP-A2, GX-A21, GX-A31);
   - **a page-mapping copy** (MEM-A22): twin and title agree, and both are wrong for the GPU's view.
3. **When:** it compares at sync time, not at the card's read.
4. **Positive control:** "differ > 0" shows that the compare sees a title change. It does not show that the Lost/Ahead classification is armed in the shipped configuration; unit test m2 covers the classification.
5. **Sample size:** one random 4 KiB part per submission (about 9.7 a second). It is a sample, not a proof.
6. **O3 and O4 were not exercised at runtime:** the waits were 0 because no writer flights reached the spans in these scenes. Their correctness rests on the unit tests until a scene declares writes into served spans through a non-twin copy (the positive control owed).

**What each rule needs beyond the canary:**
- LD-A1 and MEM-A26: a WC-part canary under `1` that compares the twin with title memory on parts a flight declared written. A difference there is title-visible staleness.
- CP-A2 and GX-A21/A31: `VICTORY_PACE_COUNT` on the twin config, counting early presents or tokens while twin-reading flights are queued.
- MEM-A22 and MEM-A16: the existing counters, plus a forced positive control (a test map into the heap).
- O3: a scene with writer flights.

## 4. Where our design rule is stricter than the contract

- **O4** settles **every** flight before our CPU step writes served spans. CP-A20 needs order only against the flights that read those spans. Cost: a settle in place of a targeted wait, unmeasured; 0 events in these runs.
- **WT-A14:** the private heap is never unmapped by the title's mappings, so there is no fault window at all. The contract is SILENT.
- **`ro`** leaves write-combined parts out even where the title never reads GPU-written bytes back. MEM-A26 requires the bytes only on a read.
- **Fences and bottom-of-pipe values** are told only after the card ran **and** landed. That equals GX-A12; the landing is our addition.
- **Same byte (LD-A15):** the title wins. The contract is SILENT, so this is a design choice, not a duty.
- **A held list never takes a cover.** This is exactly GX-A17, not stricter.

## 5. BROKEN and UNPROVEN items: the smallest fix and its class

| # | Item | Smallest fix | Class |
|---|---|---|---|
| **B1** | LD-A1 + MEM-A26 under `VICTORY_HEAP_TWIN=1`: shader bytes stay in the twin, and the CPU's 4 KiB parts plus the cover's asking reset overwrite them. | **(a) Configuration, no code:** the playable and correctness configs use `VICTORY_HEAP_TWIN=ro`; the `ro` perf cost is unmeasured (U_Lim). **(b) Code:** land the ranges that flights declared written on twin-placed buffers back into title memory after the flight (GPU_UPLOAD reads are uncached: cost to be measured). The sync then copies only the bytes the CPU wrote (needs a sub-4 KiB journal, or a compare). **Not built:** it is larger than a small fix. | I_Lim (H_Lim not proven: GPU_UPLOAD is CPU-readable) |
| **B2** | MEM-A22: a page-mapping copy into the private heap is a silent no-op (`xmem.rs:2170`). | Count it, then leave the twin for that range: stop placing and serving it, and give twin views over it an epoch so their slots are rebound. Or write the source bytes into the twin at the destination (the GPU's view) and keep syncs off it until the title's CPU writes there. **Not built:** 0 events in every run. | I_Lim |
| U1 | MEM-A16: a write through a second address of a heap page is not carried. | The first `aliased > 0` leaves the twin for that page (as B2). Or carry the write (`physical_write` mirrored already does this for DirectStorage). | I_Lim |
| U2 | Heap release vs our readers (sync, ahead, canary, `SYNC_IN_PLACE`). | One `RwLock`: readers hold it shared and check `heap()` again under it; `heap_released` takes it exclusively before returning to xmem's free. About 20 lines, behind the switch. **Not built:** it touches the title's `VirtualFree` path, and no event was ever seen. | I_Lim |
| U3 | `place_view` / `place`: check, cover and fill are not atomic. | One placement mutex around the covered check through the fill. | I_Lim |
| U4 | O3 leaves out `Late::Write` (bottom-of-pipe and label values) into served spans (`1` only). | Add `sent.writes` ranges to `twin_writes` and to a twin-only in-air check. Not to `line.written`, so the non-twin paths stay unchanged. | I_Lim |
| U5 | CP-A2 / GX-A21 / GX-A31: a queued flight can read the twin's newer bytes after a clock-tick frame event. | **Measure first:** `VICTORY_PACE_COUNT=1` on `my-settings-twinsync-alias-perf.txt`. Early presents or tokens with twin flights queued means the exposure is real. Then frame throttle `writer_n` or a PresentX hold (needs the user's sign-off: frame pacing is SILENT). | U_Lim |
| U6 | LD-A5 host side: are write-combined twin writes visible at `ExecuteCommandLists` across threads? | One Exa/spec check (D3D12 upload-heap visibility; x86 locked operations and write-combining). Add an `SFENCE` after the copies if the check says so: one line. | U_Lim |
| U7 | O3 and O4 not exercised at runtime. | A scene, or a forced test, where a flight declares writes into served spans through a non-twin copy. `WaitWriters > 0` with LOST 0 is the positive control. | U_Lim |

No item was a small, clear BROKEN fix. B1 and B2 are BROKEN, but neither fix is small, so neither was built. Every production line is unchanged.

## 6. Tests added (`max/twin-contract`), and the mutations they catch

| Test | File | Rule | Must-fail (mutation) |
|---|---|---|---|
| `twin_contract_cp_a25_a_covered_submission_holds_every_write_before_its_put` | heap_twin.rs | CP-A25, WT-A19, O1 (real journal + clock) | M1: `covered_by` without `cover.0 > needed` |
| `twin_contract_ld_a1_a_sync_keeps_shader_bytes_beside_a_cpu_write` | heap_twin.rs | LD-A1 (B1, the CPU's 4 KiB part) | `#[ignore]` **violator witness: FAILS today** (`--ignored`) |
| `twin_contract_ld_a1_a_new_placement_keeps_shader_bytes_of_earlier_ones` | heap_twin.rs | LD-A1 (B1, the cover's asking reset) | `#[ignore]` **violator witness: FAILS today** |
| `twin_contract_a_twin_view_refusal_carries_the_epoch_and_is_asked_again_after_a_class_change` | shadow/alias_extra.rs | Alias view lifetime (80044752e) | M2: a refused twin view returns no epoch. M3: refusals kept across a class change. |
| `twin_contract_twin_views_are_never_rebound_and_epoch_views_are_after_a_remap` | descriptor/host.rs | Alias view lifetime (80044752e) | M4: `alias_stale(None)` true |
| `heap_twin_admission_obeys_effective_late_submission` (**fixed**, existing test) | heap_twin.rs | Admission under late submission (CP-A25 ordering kept by O3/O4, or refused) | M5: `late_refused` reads only the explicit `VICTORY_LATE_WAIT` (266780d00's bug) |

This test came from 266780d00 and expected a refusal under the relay default. The merge 6b687b9c2 made `VICTORY_TWIN_LATE=1` (admit) the default, so the test **failed on `b4ea9748c`**: nobody had run check.py on the merged branch. It now has three cases:
- `VICTORY_TWIN_LATE=0` with the relay default refuses;
- the default (`VICTORY_TWIN_LATE` unset = 1) admits;
- no late submission (`VICTORY_LATE_WAIT=0`) admits.

The fix touches the test only.

Helper: `heap_twin::TestHeap` (`cfg(test)`) sets the heap range under the lock the module's own tests use (`TEST_HEAP_LOCK`, which replaces the private `HEAP_TESTS`).

The existing tests that hold KEPT rows are named in §2.

Results, mutations and the check line are in §7.

## 7. Results

Commit **`1b13eee5e`** on `max/twin-contract`, base `b4ea9748c`. The author is MAX, and the commit changes test code only. Every cargo command ran through `tools\lock` as owner TWINC.

**Tests** (log: `check-logs\twinc-test-2.log`):
- `cargo test -p victory-gpu --lib -- twin_contract_ heap_twin:: shadow::alias_extra --test-threads=1`: **29 passed, 0 failed, 2 ignored**.

**The two `#[ignore]` witnesses, run with `--ignored`** (log: `check-logs\twinc-test-ignored.log`): **both FAIL at their LD-A1 assertion** (`left: 0, right: 195`), after their controls pass. This is BROKEN item B1, executable.

**Mutations.** Each was applied to the sources and tested, then reverted with `git checkout`; `git status` was clean after each round.

| Round | Mutations | Result | Log |
|---|---|---|---|
| A | M1 + M2 + M4 | M1 caught by `twin_contract_cp_a25_...` **and** the existing `a_sync_covers_only_...`. M2 caught (`alias_extra.rs:263`, the epoch assertion). M4 caught. | `check-logs\twinc-mut-A.log` |
| B | M3 | Caught (`alias_extra.rs:282`: "asked again after the classes changed"). The other three tests stayed ok. | `check-logs\twinc-mut-B.log` |
| M5 | `late_refused` reads only the explicit `VICTORY_LATE_WAIT` | Caught by the admission test | `check-logs\twinc-mut-M5.log` |

**check.py** (vs base `b4ea9748c`):

`- 20:35 CHECK build-twin-contract 1b13eee5e vs base b4ea9748c: shadow 181/0; reuse 0/0 (NO TESTS RAN); looksquiet 0/0 (NO TESTS RAN); heap_twin 25/0; twin_contract 3/0; NO NEW FAILURES; log check-logs61205-203027-build-twin-contract.log`

The groups `reuse` and `looksquiet` were selected by the changed paths, but no test ran in them: that is no observation, not a pass.

**Check group:** `twin_contract` was added to `W\tools\check-groups.json` (filter `twin_contract_`, single-threaded).

**What was not checked:**
- **No game was run.** The runtime witnesses owed (U5 pace count, U7 a positive control for O3, a write-combined-part canary for B1) are only described.
- **`twin_order`** (O3/O4) still has no unit test; it needs a Host (I_Lim).
- **A served twin view** (the `Some` half of `twin_view`) needs a D3D12 device; that half is CODE only.
- **The code graph is stale** for these files.
