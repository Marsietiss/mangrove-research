# ARCH1-LEASEFIX: the section import opens again (address API, not file mapping)

Worktree `build-arch1`, branch `exp/arch1-canonical`,
over `5d9b56142` (ARCH-1 B1-LEASE). Fixes the regression the two lease-build runs
measured (20261204-003459, 20261204-003716): sections_opened=0, direct population
collapsed from ~13-14.6 MiB/frame (stage 1) to ~0, copied refusals open=8-10 MiB/frame.

## Root cause (CODE + MEASURED, not the brief's chicken-and-egg)

The brief's hypothesis (a gate refuses class/open BEFORE selection/commit) is
REFUTED by the run logs and the code:

- `resolve` (shadow/arch1_section.rs:200) does NOT gate on the committed flag
  (TASK 2 removed that gate, comment at :209). Selection runs, `Cache::open`
  runs, `commit_section` SUCCEEDS (no `reserved` refusal, no commit warn in
  either run log).
- The refusal is INSIDE `Cache::open`: `inplace::open_section(device, handle,
  false)` = `ID3D12Device3::OpenExistingHeapFromFileMapping` returns
  **E_INVALIDARG (0x80070057)**. Run 003716 log, three warns:
  handle=5008 bytes=193986560 (the 185 MiB section stage 1 imported),
  handle=3888 bytes=42991616, handle=3884 bytes=268435456, all 0x80070057.
- WHY: `OpenExistingHeapFromFileMapping` checks the section's CREATION flag,
  not its page state. A section CREATED `SEC_RESERVE` is refused even after
  every page is committed with `VirtualAlloc(MEM_COMMIT)`. This was already
  measured by the earlier probe (inplace.rs module doc, `reserved_section_refused`;
  NICK-CONFIRMATIONS.md:17, MAX-ZEROCOPY-1.md:87). TASK 2 changed creation to
  SEC_RESERVE (xmem.rs make_physical_section) and assumed committing the pages
  would satisfy the import; it does not. Re-measured here at the API level:
  test `a_reserved_section_is_refused_by_file_mapping_but_opens_on_a_committed_view`
  (SEC_RESERVE + committed pages -> FromFileMapping Err, positive control).
- The failed open is CACHED per handle (`cache.heaps.entry(handle).or_insert_with`,
  arch1_section.rs:232): one E_INVALIDARG poisons that handle for the run; with
  Mode::First the selector stays unlatched and tries the next eligible handle,
  which fails the same way. Hence open=8-10 MiB/frame every frame, opened=0.
- `class=13.4-14.7 MiB/frame` is NOT part of the regression: stage 1 (run
  20261203-225957) shows the same class refusals (13.4-14.3) beside its
  direct=13.3-14.6. That is the GPU-RO population, excluded by design
  (`range_is_gpu_readonly`, shadow.rs:2192, admit at arch1_section.rs:180).

Classification: I_Lim (an API-choice implementation limitation; a different
import API takes the same pages, measured below). Not a hardware limit.

## Dead end measured on the way (do not retry)

- `SEC_COMMIT` creation + immediate whole decommit (`VirtualFree MEM_DECOMMIT`
  on a temporary view): REFUSED by Windows on section views (test panicked at
  "the decommit succeeds"; MEM_DECOMMIT is private-memory only). The section
  object cannot be made SEC_COMMIT-at-creation and reserved-in-pages.
- `SEC_COMMIT` creation does NOT charge `PagefileUsage` up front (measured:
  64 MiB section, +132 KiB only). The stage-1 +4 GB WS / +2.7 GB commit cost
  mechanism is not creation-charge alone (U_Lim, unmeasured detail); the
  measured run difference stands, so up-front whole-pool SEC_COMMIT stays out.

## The fix (one site: `Cache::open`, shadow/arch1_section.rs)

Import with the ADDRESS API instead of the file-mapping API:

1. `commit_section` (unchanged): lazily commit ONLY the selected section.
2. Map a whole view of OUR own (`MapViewOfFile FILE_MAP_WRITE`), kept in
   `ImportView` (drops AFTER buffer and heap, field order in `Heap`).
3. `inplace::open(device, From::Part(view, bytes))` =
   `ID3D12Device13::OpenExistingHeapFromAddress1(view, bytes)`: checks the
   PAGE state, takes committed SEC_RESERVE pages (MEASURED, probe + tests):
   - opens at low AND high addresses (fresh views landed at 0x211c7fa0000 /
     0x22b1f2d0000; explicit placeholder view at 0x10_0000_0000 also opens).
     The B1-era "view above 4 GiB is refused" reading was wrong for whole
     committed views; the page state is the gate (comment corrected in
     inplace.rs open_section).
   - heap size = the section (131072 for the 2-page test section).
   - GPU reads the TITLE view's bytes through it (physical identity kept).
   - `VirtualProtect(PAGE_READONLY)` on the title's OTHER views SUCCEEDS under
     the heap (both Address1 and Device3 FromAddress witnessed alone): the
     TASK 1 read lease keeps working (no error-87 class).
4. `place` one buffer over the whole heap (unchanged), `Source { handle, offset }`
   unchanged: the direct path, the lease, the canary, retirement all key on the
   same handle/offset as before.

xmem creation STAYS SEC_RESERVE (TASK 2): the diff vs 5d9b56142 in xmem.rs and
inplace.rs is COMMENTS ONLY. The memory win is kept by construction: no
up-front pool commit; only the imported section is committed (185 MiB class).
Commit-on-touch for non-imported sections unchanged (`Section::window` /
`commit_shown`, `arch1_committed=false` on Windows).

Budget note for the run: address-based imports LOCK the opened pages in RAM
(MAX-ZEROCOPY-1.md residency note; FromFileMapping locked nothing). Expect up
to the imported section's size (~185 MiB) of locked working set, inside the
stated budget (~15 GB + the imported heap). The per-frame line's
working_set_MiB / process_commit_MiB witness it. U_Lim until the run measures it.

## Switches (unchanged; off = byte-identical to 56ccff1a4)

| switch | default | meaning |
|---|---|---|
| VICTORY_ARCH1_SECTION | off | 1 = one section (_ONLY), all = every eligible |
| VICTORY_ARCH1_SECTION_ONLY | first | first / 0x<va> (ASLR: a stale VA selects nothing) |
| VICTORY_ARCH1_LEASE | off | read lease over the section direct reads |
| VICTORY_ARCH1_LEASE_MS | 50 | bounded fault wait; past it = broken lease |
| (needs) VICTORY_ARCH1_DIRECT + VICTORY_LOW_L0_DMA | off | the existing ARCH-1 gate |

OFF: `enabled()` false, `Cache::open` never runs, xmem creation is the old
single SEC_RESERVE section per allocation. No new switch was added.

## Tests (shadow group, single-threaded, real card; each with a must-fail)

NEW:
1. `a_reserved_section_is_refused_by_file_mapping_but_opens_on_a_committed_view`:
   SEC_RESERVE + committed pages -> FromFileMapping MUST refuse (regression
   control); the address import on the same section MUST open; GPU reads the
   title view's bytes; the title view protects under the heap (lease).
2. `a_reserved_registered_section_is_selected_committed_and_opened`: through
   `resolve` with Mode::First, a SEC_RESERVE section registered RESERVED (as
   the runtime registers the pool) is selected, committed lazily (MEM_COMMIT
   assert), opened (OPENED +1); a second resolve reuses the ONE heap; the
   admitted source's GPU fetch returns the title's bytes.

MUTATION CHECK (the fix site reverted to `open_section(device, handle, false)`
for one run): test 2 FAILED with `MUST FAIL ... (the regression): Open` (the
exact run-log refusal); test 1 still passes (it witnesses the API itself, not
Cache::open). Restored, both pass. The pre-existing three tests (two_views,
only_the_imported, retire) pass THROUGH the new import unchanged.

## Contract map (kit 10.0.26100.9661; ids from docs/contracts)

- MEM-1/4/8-11 (one physical backing, all views): KEPT. The address heap reads
  the section's pages; the test writes through the title view and the GPU sees
  it. One heap per section, one buffer, Source{handle,offset} unchanged.
- CP-A25 / PB-23 (epoch): same WEAKER trade as B1-LEASE (SILENT, experimental,
  user-authorized); the lease + canary witness it, unchanged.
- GX / MEM lifetimes: KEPT. ImportView drops after buffer+heap; retirement
  (FIX-5 fence-VALUE wait) unchanged; the heap may outlive its view (measured
  by the earlier probe, section_outlives_views).
- LD-A1 / MEM-7: inherited, unchanged (mirror refresh kept, ub_left).
- OFF: byte-identical to 56ccff1a4 (creation and gates untouched).

## RESULTS

- Commit: `7dc3d010a` (7dc3d010af2a963d7d83385870dfebf02415b741) on
  exp/arch1-canonical (build-arch1, over 5d9b56142). Tree clean. PRIVATE, no push.
- check.py gate (QUOTED): `- 01:08 CHECK build-arch1 5d9b56142+dirty vs base
  4a7a9d50a: hostpoolcount 0/0 (NO TESTS RAN); injector_admission 0/0 (NO TESTS
  RAN); unified_back 6/0; keep_left 0/0 (NO TESTS RAN); shadow 135/0; inplace
  15/0; lock 158/0; ladder 0/0 (NO TESTS RAN); smoke 334/0; foxcopyup 4/0;
  cpuonly_count 0/0 (NO TESTS RAN); readcensus 0/0 (NO TESTS RAN); lowroom 0/0
  (NO TESTS RAN); inorder 0/0 (NO TESTS RAN); refreshclass 0/0 (NO TESTS RAN);
  coz 0/0 (NO TESTS RAN); arch2 0/0 (NO TESTS RAN); NO NEW FAILURES; log
  check-logs\20261204-010507-build-arch1.log` (shadow 133 -> 135 = the two new
  tests; the empty groups are flagged NO TESTS RAN, not a pass).
- Release exit 0, 42.05 s, CARGO_INCREMENTAL=0, built AFTER the commit (embeds
  7dc3d010a, verified in the binary). exe SHA256
  `2291F8044D048FB0AAB68C4A037F22157DCE3B710DFA89BBB80A5A6646C86FBE`,
  15092224 B. At `build-arch1\target\release\victory.exe`; COPIED (hash verified
  identical) to `W\arch1-exe\victory-leasefix.exe` (own name; the pinned
  `arch1-exe\victory.exe` 19D4F895 of recipe s5c-arch1-6ca32e5f4 is UNTOUCHED,
  so that recipe's preflight still matches its own exe; a new recipe/arm for
  this fix needs exe_sha256 2291F804...).
- Mutation check: with the fix site reverted to `open_section(device, handle,
  false)` for one test run, `a_reserved_registered_section_is_selected_committed_and_opened`
  FAILED with `MUST FAIL ... (the regression): Open`; restored, 5/5 arch1_section
  tests pass. Must-fail controls: 2 named tests, 9 must-fail asserts (test 1:
  file-mapping refusal, address open, identity, protect-under-heap; test 2:
  resolve selection, lazy commit, one open, one heap on re-resolve, identity).
- For the run (SECTION=1 + _ONLY=first + LEASE=1 + DIRECT=1 + LOW_L0_DMA=1):
  expect `ARCH1 SECTION selected` (one handle), sections_opened=1,
  direct_MiB/frame back to the stage-1 class (~9-14.6), open refusals ~0,
  lease_stalls/broken_leases and judged_samples/judged_divergences as the
  correctness read. A judged divergence with broken_leases=0 is a real bug;
  failed_samples>0 means a lease broke (never judged clean). Watch
  working_set_MiB for the address import's locked pages (up to the imported
  section, ~185 MiB; U_Lim until measured). SECTION_ONLY=0x20ed0000 is a stale
  VA under ASLR: use `first`.
- No game launched by me, no push (PRIVATE). C: 22 GB free after the build.
