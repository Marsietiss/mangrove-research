# ARCH1-B1-LEASE: read lease + commit-only-imported sections

Worktree `build-arch1`, branch `exp/arch1-canonical`,
over `4a7a9d50a` (ARCH1-B1). User authorized 2026-12-03 23:1x. Implements the two
tasks the stage-1 run (20261203-225957) showed were needed: the GPU consumed the
imported section (direct 9.3-12.9 MiB/frame) BUT 176/1084 canary samples diverged
(the title rewrote section bytes between record and the GPU read), and the up-front
SEC_COMMIT of the whole pool cost ~+4 GB (WS 19.2 GB, machine 1.3 GB free).

## TASK 1 — read lease (`crates/victory-gpu/src/shadow/arch1_lease.rs`)

Switch `VICTORY_ARCH1_LEASE=1` (default off; needs `VICTORY_ARCH1_SECTION` on).
Bound `VICTORY_ARCH1_LEASE_MS` (default 50 ms).

- At the record site (prompt list in `prompt_send`, deferred runs at the end of
  `Own::record`), one lease per section handle covers the span its runs read.
  It protects the title pages backing that span READ-ONLY in EVERY title view of
  the same physical backing, through the physical-identity records
  (`inplace::section_page_views`, the `pages` map; never per-view state).
- Held until the submission's fence VALUE is reached (FIX-5 value confirmation,
  `Target::reached`, polled, never a wake): the prompt list's own fence value, or
  the submission number (STARTED was taken before the layout, so FINISHED >= it
  confirms the deferred list ran). Released by the per-frame reap
  (`arch1_section::say`), by the canary right after its fence wait, and by the
  fault handler on a reached fence.
- Restore composes with the guards (`watch::lease_under_guard_lock` = VP stripes
  then GUARDS; `lease_block_guarded` reads PROTECTED): a guarded page stays
  read-only, a page opened RW during the lease is left RW, otherwise the saved
  previous protection is restored exactly. Never blindly RW.
- A title store into a leased page faults. The lease vectored handler is installed
  AHEAD of the write-watch handler (only when enabled; off = no handler, byte-
  identical). It waits for the fence value bounded, holding NO guards/submit/
  registry lock across the wait, then releases the lease and CHAINS
  (EXCEPTION_CONTINUE_SEARCH) so the existing guard handler lets the store proceed.
- A wait past the bound is a CORRECTNESS FAILURE: `broken_leases++`, loud warn,
  and every canary sample of that submission is FAILED (`failed_samples`), never
  judged clean. A lease broken for any other reason (VirtualProtect failed, a
  physical page with no view in the identity) is counted the same.
- Canary: `judged_samples` / `judged_divergences` (lease held clean over record->
  GPU read) are reported separately from the unjudged `canary_samples` /
  `canary_divergences` (lease off) and `failed_samples` (lease broken). A judged
  divergence with no broken lease is a real bug (warned).
- No deadlock: the fence is reached by GPU/submitter progress, never the faulting
  thread; the wait holds no lock the fence path needs; even a never-reached fence
  breaks the lease at the bound so the store proceeds. Lock order LEASES -> VP ->
  GUARDS; the identity read is taken before LEASES; reap queries fences with no
  lock held (prompt_send holds PROMPT across acquire: PROMPT -> LEASES, so reached()
  never runs under LEASES).

## TASK 2 — commit only imported sections (`xmem.rs`, `inplace.rs`, `arch1_section.rs`)

- `make_physical_section` creates every section SEC_RESERVE on Windows again (the
  original commit-on-touch semantics; Wine still SEC_COMMIT). No up-front pool
  commit. OFF (`VICTORY_ARCH1_SECTION` unset) is byte-identical to 56ccff1a4
  (single section, per=n, SEC_RESERVE).
- Only the section chosen for import is committed, lazily in `Cache::open` via
  `inplace::commit_section` (map a temporary whole view, VirtualAlloc MEM_COMMIT as
  the title's own commit-on-touch does, unmap), then re-registered committed.
  `VICTORY_ARCH1_SECTION_ONLY=0x<va>` picks the section covering that title VA
  (the stage-1 pick 0x20ed0000); `first` latches the first eligible; `all` imports
  (and so commits) every eligible section. A refused commit is the `reserved`
  refusal; the section stays reserved.
- The per-frame ARCH1 SECTION line now logs `process_commit_MiB` AND
  `working_set_MiB` (budget: WS within ~0.5 GB of ~15 GB + the imported heap,
  machine free RAM >= 2 GB).

## Switches (off = byte-identical old path)

| switch | default | meaning |
|---|---|---|
| VICTORY_ARCH1_LEASE | off | read lease over section direct reads |
| VICTORY_ARCH1_LEASE_MS | 50 | bounded fault wait ms; past it = broken lease |
| VICTORY_ARCH1_SECTION_ONLY | first | now also 0x<va> (commit only that chunk) |

## Tests (shadow group, single-threaded, real card; each with a must-fail control)

1. `lease_blocks_a_store_until_the_fence_value_then_lets_the_new_bytes_through`
2. `lease_timeout_is_broken_and_fails_the_canary_samples`
3. `one_lease_protects_both_views_of_a_section`
4. `previous_protection_restored_exactly_a_guarded_page_stays_guarded`
5. `faulting_thread_never_deadlocks_when_the_fence_never_reaches`
6. `only_the_imported_section_is_committed_the_pool_stays_reserved` (arch1_section)

These six are NEW (the lease/commit mechanism does not exist on 4a7a9d50a, where
unleased_reads = every read and the canary diverged 16.2%). The two B1 card tests
still pass.

## RESULTS

- Commit: `5d9b56142` (5d9b56142225cd803cb9dc43fe71584c14c91aec) on exp/arch1-canonical
  (build-arch1, over 4a7a9d50a). Tree clean. PRIVATE, no push.
- Release exit 0, 1m00s, CARGO_INCREMENTAL=0 (rebuilt AFTER the commit so build.rs
  embeds 5d9b56142). exe SHA256
  `19D4F895378E4424300674C07A5858257E7D5186B620CBF70D5C86CFC8A75A8B`, 15083008 B.
  COPIED (all three hashes verified identical) to `W\arch1-exe\victory.exe` AND
  `W\rel045-dev2-check\cause-s5-arch1\play-coolfox\victory.exe`.
- check.py gate (QUOTED): `- 23:46 CHECK build-arch1 4a7a9d50a+dirty vs base
  4a7a9d50a: hostpoolcount 0/0 (NO TESTS RAN); injector_admission 0/0 (NO TESTS RAN);
  unified_back 6/0; keep_left 0/0 (NO TESTS RAN); shadow 133/0; inplace 15/0;
  lock 158/0; ladder 0/0 (NO TESTS RAN); smoke 334/0; foxcopyup 4/0;
  cpuonly_count 0/0 (NO TESTS RAN); readcensus 0/0 (NO TESTS RAN); lowroom 0/0
  (NO TESTS RAN); inorder 0/0 (NO TESTS RAN); refreshclass 0/0 (NO TESTS RAN);
  coz 0/0 (NO TESTS RAN); arch2 0/0 (NO TESTS RAN); NO NEW FAILURES; log
  check-logs\20261203-234024-build-arch1.log` (shadow 127 -> 133 = the six new tests).
- Recipe `s5c-arch1-6ca32e5f4.json`: b1-one (SECTION=1 + _ONLY=0x20ed0000 + LEASE=1
  + LEASE_MS=50) and b1-all (=all + LEASE=1 + LEASE_MS=50), commit 5d9b56142 +
  exe_sha256 19D4F895... pinned. my-settings.txt (CRLF) and eye-queue.json updated
  with the same switches.
- preflight b1-one (QUOTED): `preflight OK` (machine ready game=0 free=16.8 GB;
  exe embeds 5d9b56142 and sha matches). The first attempt REFUSED only on the
  machine (another agent's game up, free RAM < 12 GB) and on exe-built-before-
  commit; both cleared by the rebuild after the commit and the game ending.
- Log fields for the run: `ARCH1 SECTION per frame: ... direct_MiB/frame=X
  gpu_reads_issued=N ... lease_stalls=S lease_ms=M broken_leases=B unleased_reads=U
  ... canary_samples=CS canary_divergences=CD judged_samples=JS judged_divergences=JD
  failed_samples=FS process_commit_MiB=C working_set_MiB=W`. A judged divergence
  with broken_leases=0 is a real bug; failed_samples>0 means a lease broke.
- No game launched by me, no push (PRIVATE).