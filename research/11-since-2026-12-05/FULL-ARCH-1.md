# FULL-ARCH-1: one exe with the whole zero-copy / unified-memory architecture

Opus sub-agent, 2026-12-04 23:4x..12-05. No game was launched.
Labels: KIT / MEASURED / CODE / EXA / GUESS. Every "cannot" carries H_Lim / I_Lim / U_Lim.

## Result

- Branch `exp/full-arch` (worktree `W\build-full-arch`), local only. HEAD = @@HEAD@@.
- Exe: `rel045-dev2-check\cause-b1-rev\play-coolfox\victory-full-arch-@@SHA8@@.exe` (sha256 @@SHA@@; victory.exe untouched).
- Settings: `rel045-dev2-check\cause-b1-rev\play-coolfox\my-settings-full-arch.txt` (CRLF, 30 lines, every piece on, canaries on).
- Gate: @@CHECK@@

## Commits (in order on 5eac7d38d)

| commit | piece | from |
|---|---|---|
| 5eac7d38d | 1. BASE: ARCH-1 B1 (section import, read lease, PROT-OWNER arbiter, 1024 stripes, VICTORY_PROT_LAZY) | exp/prot-lazy |
| cc20e8f2f | 2. ARCH-2: parts + epoch + BATCH (081003c0e) + VERFAST (44c883992, 846c753e5) + positive-judged arm (601b701b2 = the Codex VERFAST fix, committed by MAX 03:5x) + COPYFAST (718802f53); + the arbiter composition | port of 0b51433a7..718802f53 (exp/arch2-copycost) |
| e76992642 | 4. heap twin through 454352e21 (lookup counting, placed-span sync; MAX 12-04 late: use 454352e21, not 42c63de41 alone) | port of 2ce1ceff0..454352e21 (exp/heap-twin) |
| 4b648a9b1 | PROT-LAZY-2 review fixes (cherry-pick of 1159618e8) | exp/prot-lazy |
| 0daf2018b | PROT-LAZY-2 guard records, levels 3/4 (cherry-pick of a30d174b1) | exp/prot-lazy |

Piece 3 (alias extra buffers) is NOT in: see "Left out".

## How each piece was ported (CODE)

**ARCH-2 (cc20e8f2f).** The ARCH-2 line is not on our history: it sits on the public import (1b2678649) plus the
count / refresh-census / texgen / coz layers (merge-base with our line 940d32f69, 104 vs 280 commits apart; 4 patch-
equivalents only, the camera fixes). None of ARCH-2's code was in 5eac7d38d (CODE: `git grep ARCH2` empty). Ported as
the cumulative diff 0b51433a7..718802f53 (3-way), 33 conflict hunks resolved by reading both sides:
- Hooks into layers this line does not have were dropped: `holdpages`, `refreshclass`, `refreshcause`, `blockcount`,
  `texgen` (count-only instrumentation in the ARCH-2 parent; none changes behaviour).
- `note_opened` (ARCH-2 tree, watch.rs) is a refresh-count function that ALSO carries ARCH2-EPOCH's snapshot
  invalidation. Its six call sites are context (not ARCH-2 lines) in the diff, so a plain port would have lost epoch
  invalidation at openings. Kept: a `note_opened` with only `epoch::invalidate`, called at the same six sites
  (`open` one-view branch, `open_aliased_note` x2, `unguard`, `open_part` x2). CODE, all 7 occurrences match the
  ARCH-2 tree.
- shadow.rs: `copy_judged` (read census) and the refresh-class test module dropped; `copy_staged`, the epoch source
  read in `take_now`, `note_copy_op`, the BATCH switch and divergence log kept.
- Tests that set a count-layer field (`why_open`) lost that line.

**Heap twin (e76992642).** 3-way merge mis-aligned shadow.rs and xmem.rs (the twin's base 2ce1ceff0 differs from ours),
so hunks were placed by exact context instead (`patch -F0`: all 10 shadow.rs hunks at exact context, offsets only;
7 of 12 xmem.rs hunks the same, 5 by named anchor). `host/submission.rs` does not exist here: the twin's sync call went
into `Host::submit` (host.rs) at the same point (after the waits, before `begin_sync_heaps`). watch.rs: the kernel
asking timer takes `kernel_written_in`'s `(start, end - start)` (same range; our base split the function). xmem.rs:
`AtomicBool` import.

**PROT-LAZY-2.** Clean except two hunks in watch.rs `writing` / `kernel_writing` against ARCH-2's trace lines: kept
the trace + PROT-LAZY-2's order (wake after `host_write`, P1-C; `kernel_pin`, P1-D).

## Conflicts between pieces, and the composition chosen

**ARCH-2 parts vs the PROT-OWNER arbiter (the one real fight). CODE.**
- ARCH-2 changed 4 KiB part protection with raw `VirtualProtect`: `open_part` (watch.rs, fault path; part made RW)
  and `arch2_close` (part re-arm RO). Under PROT-OWNER the arbiter (`crate::prot`) is the only owner of title-page
  protection: the lease relies on its records. A raw RW flip on a page a read lease holds would let the title store
  into bytes the GPU is reading (lease broken, no counter: the arbiter believes it is RO); a raw RO flip leaves the
  arbiter's records stale (PROT-LAZY level >= 1 / guard records at 3 decide from records, so stale records turn into
  wrong protections later).
- Composition (both kept correct): a part open = `prot::drop_at(addr, 4 KiB, Kind::Guard)` (4 KiB is the arbiter's
  page); not writable -> the guard hold is put back and the fault goes to today's whole-block path (which already
  defers to the lease). A part a lease holds is never opened by ARCH-2 (`prot::lease_holds` first -> whole-block
  path). A re-arm = `prot::hold(run, Kind::Guard, block)`, whole run or nothing. The guardable test stays where the
  guard hold was taken (as the whole-block `guard_hold`). Guard records (level 3) are per 4 KiB page, so part-sized
  holds/drops fit them (CODE, prot.rs `hold`/`drop_at` are page-granular).
- ARCH-2's timing wrappers (`arch2_protect`, Cost::Rearm/Open) on calls PROT-OWNER had already moved into the arbiter
  were dropped (13 sites; `guard_hold`/`guard_open`/`drop_at` kept). Effect: the 'ARCH2 cost' line's protect buckets
  count only part opens/re-arms; whole-block protection time is on the arbiter's cost line (`prot_cost`, in the
  ARCH1 SECTION line). Not a correctness change.
- Conformance test (with must-fail): `watch::arch2_tests::round2::full_arch_part_open_goes_through_the_arbiter_and_never_opens_a_leased_part`:
  positive control (an unleased part opens through the arbiter: its guard hold is gone, page writable, the other parts
  keep theirs) + lease case (returns 0, lease hold stands, page stays RO). MEASURED (cargo, through the lock): passes;
  the mutation back to ARCH-2's raw VirtualProtect without the lease check FAILS at the leased-part assertion.
- Contract map: WT-A1 (title write with no fault/no wait, KIT GUARANTEE) is already broken invisibly by every guard and
  lease (our design rule: the fault is resumed and the store lands); the composition adds no new wait: a leased part
  takes the same bounded lease wait as the whole-block path (VICTORY_ARCH1_LEASE_MS). MEM-A16 / WT-A9 (one physical
  page at several addresses) is why the lease must see every view's protection: kept, because only the arbiter
  changes it. WT-A20 (kernel writes never fault): PROT-LAZY-2's `kernel_pin` kept in `kernel_writing`.
  Title-visible protection reports (MEM-A11 / WT-A4): unchanged by this port (SILENT on our hidden guards, as before).

**Heap twin vs ARCH-1 / ARCH-2.** No fight found (CODE): the twin changes no page protection (its fault hook counts
only), its heap becomes private memory under the kernel write watch (not a section view, so no section import and no
lease; not the 64 KiB guarded class, so no ARCH-2 parts). U_Lim: never run together; the twin with UNIFIED_BACK=1 + the
B1 settings is untested in a game.

**ARCH-2 BATCH/VERFAST/COPYFAST vs PROT-LAZY.** Different locks (guards lock / backing snapshots vs the arbiter's
stripes); no shared path found. U_Lim at run time.

## Reachability (CONDUCTOR rule): site, switch path, defaults, proving line

All switches are default off (off = the base's path). The all-on file sets each. Lines go to the log targets in the
file's VICTORY_LOG.

| piece | site (exp/full-arch) | switch path (default) | proves it ran (positive control, not a zero) |
|---|---|---|---|
| ARCH-1 section import | shadow/arch1_section.rs `enabled`/import | VICTORY_ARCH1_SECTION=all (off) + ARCH1_DIRECT=1 + LOW_L0_DMA=1 | `ARCH1 SECTION per frame: sections_opened=N heaps_live=N direct_MiB/frame=X gpu_reads_issued=N` with sections_opened > 0 and direct > 0 |
| read lease | shadow/arch1_lease.rs | VICTORY_ARCH1_LEASE=1 (off), _MS=50 | same line: `acquire_us[views,lock_wait,holds,attach,inflight_waits]` with holds > 0 and `lease_stalls` > 0 (NOT `unleased_reads=0`: that field is hard-coded 0 when the lease is on, a vacuous zero, CODE arch1_section.rs `unleased`); broken_leases=0 is the correctness read |
| ARCH-1 canary | shadow.rs l0_prompt canary | VICTORY_L0_PROMPT=1 + VICTORY_L0_PROMPT_CANARY=1 (off) | same line `canary_samples=N canary_divergences=D` with N > 0 |
| arbiter + stripes | prot.rs | always on in this line; VICTORY_PROT_STRIPES=1024 (default 1024) | `prot_cost[...]` in the ARCH1 SECTION line (takes > 0) |
| PROT-LAZY level 3 | prot.rs `guard_records` | VICTORY_PROT_LAZY=3 (0) | `prot_lazy[level=3 ... guard_vq_skipped[hold,drop]=[a,b] probed[lease,guard]=[..]` with level=3 and guard_vq_skipped > 0 |
| ARCH-2 parts | watch.rs fault handler -> `open_part` | VICTORY_ARCH2_PARTS=1 (off) | `arch2 parts (VICTORY_ARCH2_PARTS=1 ...): part-faults P` with P > 0 (else it prints NOT REACHED) |
| ARCH-2 arbiter composition | watch.rs `open_part` / `arch2_close` | with PARTS=1 | same line `arbiter (FULL-ARCH): part opens writable A / not writable B / lease-held skipped C, part re-arms held D / failed E`: A > 0 and D > 0 when P > 0; prints `ARBITER PATH NOT REACHED with part-faults > 0` otherwise |
| ARCH2 epoch | shadow.rs `preparing` -> watch/epoch.rs | with PARTS=1 | `ARCH2 cost frame ...` epoch/staged counters (staged bytes > 0) |
| BATCH | shadow.rs `arch2_batch` | VICTORY_ARCH2_BATCH=1 (off) | `ARCH2 batch frame N: clean shared blocks skipped after one batched snapshot S` with S > 0 |
| VERFAST + positive-judged arm | arch2.rs `verfast`, VerCache | VICTORY_ARCH2_VERFAST=1 (off; needs PARTS); CHECK_EVERY=16 | `ARCH2 verfast frame N: fast-path hits H ...; canary re-checks 1 in 16: checked C verfast_stale 0 raced R judged J` with H > 0 and J > 0 (J = 0 is reported NOT EXERCISED, 601b701b2) |
| COPYFAST | arch2.rs `copyfast` | VICTORY_ARCH2_COPYFAST=1 (off; needs PARTS + VERFAST) | `ARCH2 cost frame ...; lock-free consume X, batched snapshots Y` with X > 0 |
| ARCH-2 canary | arch2.rs `canary_rate` | VICTORY_ARCH2_CANARY=64 (64 when PARTS on) | `arch2 parts ...: canary divergences 0 among S samples (... control K ...)` with S > 0 and the control count |
| heap twin | heap_twin.rs, shadow.rs `twin_part`/`lookup_with`, host.rs submit sync, xmem.rs | VICTORY_HEAP_TWIN=ro (0) | `VICTORY_HEAP_TWIN: the title's 32-bit graphics heap is looked for` once, then the twin line: `placed X, placed since the start N; lookups answered by the twin L` with N > 0 and L > 0 (run 4 on 42c63de41 read placed 0: watch this first) |

## The run's read lines, per piece (what answers what)

1. First 60 s in world: `ARCH1 SECTION` sections_opened > 0, acquire_us holds > 0, broken_leases=0, canary divergences 0;
   `prot_lazy[level=3` with guard_vq_skipped growing; `arch2 parts` part-faults > 0 with the arbiter counters > 0 and
   no NOT REACHED; verfast judged > 0; heap twin placed since the start > 0.
2. Any `ARBITER PATH NOT REACHED`, `broken_leases>0`, `verfast_stale>0`, canary divergences > 0, 'unclaimed read-only
   write fault' ERROR lines above the base's 16-19 a run, or a 0xC0000005: stop (correctness), note the line.
3. Frame time only after correctness reads clean, canary off (both canaries cost frame time: ARCH-2 canary-on frames
   were ~450 ms on 12-04 08:2x, MEASURED then); compare with the B1 baseline at matched draws.

## Left out, and why

- **Piece 3, alias extra buffers: NOT IN (U_Lim: the code is not on this PC).** Searched: `git log --all` messages and
  `-G` code history in ext/VIctory, mangrove, mangrove-zero-copy-audit since 12-02 (extra buffer / alias view /
  view_home); every dirty build-* worktree diff; graphify-notes; the research note
  `mangrove-research/.../ALIAS-EXTRABUF-AB-1.md` itself says no commit, branch or switch name was ever recorded
  (board 01:1x 12-04 'user-relayed, parallel session'). The two named candidates are not it: 63cee837f (11-28, a test
  placement fix) and 0bbbbf416 (11-27, grown windows), both upstream (gurvan) window commits weeks before the A/B.
  Re-implementing from the board description would be new design work, not a port. Next step: the parallel session
  hands over its commit; it ports onto exp/full-arch as one more commit (it touches descriptor/host.rs view_home and
  shadow::exact; check the ARCH-1 section route and the lease against pool views placed in extra buffers: the
  research note lists that composition as untested).
- VICTORY_PROT_LAZY levels 2/4: not in the settings file (MAX: wait for the independent review of PROT-LAZY-2);
  the code is in (0daf2018b).
- Switch declarations: the ARCH-2 switches are read without `launch_var!`, as on the ARCH-2 line, and as
  VICTORY_PROT_LAZY in the base (the switches index test was failing on the base already; check.py compares).

## Cherry-pick points

- PROT-LAZY-2: taken (1159618e8 -> 4b648a9b1, a30d174b1 -> 0daf2018b). Further exp/prot-lazy commits after a30d174b1
  cherry-pick on top of exp/full-arch HEAD; watch.rs `writing`/`kernel_writing` carry ARCH-2 trace lines first
  (the only overlap so far).
- HEAP-TWIN-PLACE: taken up to 454352e21. A later exp/heap-twin commit: `git diff 454352e21 <new> | patch -p1 -F0`
  in build-full-arch (3-way merge mis-aligns shadow.rs/xmem.rs here; place by context); host/submission.rs hunks go to
  `Host::submit` in host.rs.
- Alias extra buffers: one commit on exp/full-arch HEAD when its code is found.

## Sources used

- graphify-code: the MCP code graph (src-current) did not resolve `guard_hold` (the snapshot predates PROT-OWNER), so
  callers/callees were read in the worktree (grep + reading both sides of each hunk); stated per CLAUDE.md.
- graphify-notes: queried for the alias extra-buffer piece (nothing beyond the board/research note).
- Kit / contracts: docs/contracts WT.md, MEM.md, LD.md, CP.md (WT-A1, WT-A9/MEM-A16, WT-A20, MEM-A10/A11/WT-A4) for
  the protection composition; no kit binary run, no kit text copied.
- Exa: not used (no driver or D3D12 behaviour question arose; every question was code-internal).
