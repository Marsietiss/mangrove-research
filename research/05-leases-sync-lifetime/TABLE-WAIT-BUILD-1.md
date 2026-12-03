# TABLE-WAIT-BUILD-1: the two cleared lock-free-port items, built

Builder handback. Worktree `build-table-wait`, branch `max/table-wait-count`, base `92670e84d`.
Spec `LOCK-FREE-PORT-DESIGN-1.md` (revised), refute `LOCK-FREE-PORT-REFUTE-1.md`. Count stage and
crash probe only. NO behaviour arm: 2b, 2c, D2, stripes-default, entry_burst-default are NOT built
(they stay count-gated). Shared external `CARGO_TARGET_DIR = W\target-table-wait`.

Commit: 66f7a773f on max/table-wait-count (base 92670e84d), 5 files, 1543 insertions, 37 deletions.
Not pushed, merged, tagged or published. No game launched.

## Item 1: VICTORY_TABLE_WAIT_COUNT (count-only, launch, default 0)

New module `crates/victory-gpu/src/shadow/tablewait.rs`; `pub(crate) mod tablewait;` in shadow.rs.
Declared with `victory_core::launch_var!` beside its read. Gate = the holders.rs ON pattern
(AtomicU8, 0 unread / 1 off / 2 on, on only for "1"); off costs one relaxed load.

What it counts (all relaxed atomics, zero cost off):
- Per-lock wait EVENTS and ns WAITED for LOOSE.read, LOOSE.write, BUFFERS.read, BUFFERS.write
  (TOTAL[lock][mode]), try-first waited() pattern: try, and only on failure sample + block + credit.
- By CALLER SITE (Site enum, 31 instrumented acquisition sites; SITE_TAKES + SITE_WAITS).
- By THREAD CLASS (BY_THREAD; thin / submit / title / mapping / diagnostics / other, by thread name,
  a documented best-effort heuristic: victory-list-* thin, victory-send submit, mapping-* pool,
  victory-window diagnostics, title-main / title-prewarm / no Rust name title, rest other).
- By HOLDER CLASS (BY_HOLDER + PAIR thread x holder): creator, sweep, in_place, mutate, readonly,
  read_fast, other, unknown. A LEAF holder register (REGS, a mutex taken under nothing, holding
  nothing, waiting on nothing; holders.rs style) records each holder's class + site + since on
  acquisition and clears it on release. A waiter whose try fails samples the LONGEST-HELD holder
  (min since) and credits its wait ns to that class; an empty register credits `unknown`, never
  dropped. The register adds no lock-order edge: holder takes it under LOOSE/BUFFERS, waiter takes
  it BEFORE acquiring and lets it go before blocking (LOOSE -> register acyclic).
- RO_SPLIT: readonly WRITE-holder wait split diagnostics-only [0] vs always-on [1] (the shipping 2b
  surface). The decider keys ONLY on the always-on share.
- BUFFERS_CHANGED bumps read-only vs mutating (BUMPS[3]: readonly-diag, readonly-always, mutating),
  counted in buffers_at under the write guard; the generation bump itself is unchanged.
- HOLD[lock][class] hold ns, accumulated on release for every class EXCEPT the hot read fast paths
  (Site::hot: loose_read, peek, lookup_read, lookup_recheck, in_buffer, small_buffer_in), so hold
  measurement stays OFF the hot path. Printed separately from wait.

Drop order (a real fix the tests caught): TableGuard releases the table lock FIRST (ManuallyDrop),
THEN clears the register slot. Clearing before release left a held-but-unregistered window where a
waiter sampled `unknown`; and the holder is registered immediately after acquiring, before crediting
its own wait, to keep that window as short as possible.

One frame line `table_wait_line(frames)` called in host.rs beside the UNGATED guard_lock_line
(host.rs:16673 area), empty when off. It states plainly: "ESTIMATE: ON-arm waits are the try-first
path's". Cross-check: the GUARDS guard_lock_line / SPLIT_STATS / split_note path is NOT
diagnostics-gated (verified in watch.rs: guards() calls split_note(SPLIT_WAITS) unconditionally;
only WAITS[3]/lock_waits are cfg(diagnostics)), so the count builds in the SHIPPING diagnostics-OFF
set and the cross-check survives. No diagnostics-ON phase needed.

Call sites converted (production only; test raw-static accesses and try-only sites left as-is):
LOOSE write: stale_pages, windows*, window_use*, let_go_idle, memory*, in_place_let_go, spans,
window_cover*, loose() creator, loose_ticketed publish. LOOSE read: audit_windows, loose() fast,
loose_ticketed recheck, near. BUFFERS write (buffers_at): register, unregister, lookup_make,
lookup_publish, in_place_let_go, extent*, near. BUFFERS read (buffers_read_at): l0_dma_let_go,
stale_pages, spans, peek, lookup_read, lookup_recheck, in_buffer, small_buffer_in. (* = the 5
diagnostics-only sites, compiled out of shipping.) buffers()/buffers_read() no-arg wrappers remain
for test callers. loose_ticketed's map param made generic (it only drops it) so test callers passing
raw guards still compile. Try-only sites (windows_try, others_hold, let_go_for_room) never wait, so
are not instrumented.

Off arm byte-identical: take() off branch is the plain .read()/.write() (same poison handling),
wrapped in a transparent guard whose drop only releases the plain guard; no counter written, no
lock-mode change, BUFFERS_CHANGED bumps exactly once per buffers_at as before. Positive control (b)
test asserts all counters zero and the generation bump unchanged.

Decider `decide_2b(readonly_always_ns, frames, floor_ms)`: pure, keys ONLY on always-on readonly
WRITE-holder wait >= floor; TOTAL never keys it. Reported but not keying: total wait, hold, bumps.

## Item 2: VICTORY_CRASH_BREAKPOINT_ARGS (diagnostic, launch, default 0, independent)

In `crates/victory-loader/src/crash.rs`. Declared with victory_core::launch_var!. report() calls
breakpoint_args(context) only when code == EXCEPTION_BREAKPOINT && breakpoint_args_on(); off = the
report is byte-identical. Probes rcx/rdx/r8/r9.

Safety (each verified by a test):
- FAULT-PROOF read: VirtualQuery for state/protection/clamp ONLY, then ReadProcessMemory(
  GetCurrentProcess(), addr, buf, want, &got). NEVER dereferences the raw register pointer (the
  in-tree safecopy.rs / host.rs:16190 pattern). FALSE or short read => nothing readable. A region
  freed between query and read fails the read instead of faulting inside the handler.
- NO loader lock: the probe calls only VirtualQuery + ReadProcessMemory + GetCurrentProcess; it
  does NOT call module_of / GetModuleHandleExW / GetModuleFileNameW. Query logic only.
- Readable protection set enumerated (readable_protect): PAGE_READONLY, READWRITE, WRITECOPY,
  EXECUTE_READ, EXECUTE_READWRITE, EXECUTE_WRITECOPY. Refuses PAGE_NOACCESS, pure PAGE_EXECUTE,
  PAGE_GUARD, MEM_RESERVE, MEM_FREE, non-canonical (VirtualQuery n==0).
- Clamp to RegionSize - (addr - BaseAddress), cap 256, fixed [u8;256] stack buffer, bounded output.
- Scan: printable ASCII runs >=4 up to NUL, and UTF-16LE runs >=4 up to NUL; shorter/non-printable
  runs are not strings.
- Redaction: redact_user_paths replaces the user-name component of <drive>:\Users\<name> and
  \Documents and Settings\<name> with <user> before printing.

## Must-fail tests (all implemented, all passing)

Count stage (shadow::tablewait::tests, run diagnostics OFF and ON):
- synthetic_contention_reports_nonzero_and_attributes_to_holder (positive control a): 4 writers
  hammer LOOSE.write while one reads; non-zero wait, >=90% credited to creator.
- off_arm_is_byte_identical_and_counts_zero (positive control b).
- creator_held_wait_does_not_greenlight_2b: stable creator holds write, readonly callers wait;
  >=90% creator, TOTAL above floor but decider false (total-wait decider variant MUST FAIL).
- readonly_held_wait_gates_2b (positive control): readonly holds write, wait credited readonly,
  decider true above floor.
- unknown_holder_class_is_counted: holder let go in the seam between failed try and sample =>
  unknown bucket non-zero.
- shipping_count_excludes_diagnostics_only_sites: diagnostics-only sites zero takes (cfg not
  diagnostics); an injected diagnostics-only readonly wait does NOT key the shipping decider.
- guards_cross_check_present_in_shipping (in watch::lock_profile_tests, runs in the diagnostics-OFF
  `lock` group): synthetic GUARDS contention makes guard_lock_line report non-zero waits.

Crash probe (crash::tests, smoke group, diagnostics OFF):
- breakpoint_probe_survives_free_between_query_and_read (injected TOCTOU via a before_read seam;
  raw-deref variant would fault and crash the test).
- breakpoint_probe_never_takes_loader_lock (holds ntdll LdrLockLoaderLock while a pre-started,
  pre-warmed worker probes; a probe taking the loader lock would block and time out).
- breakpoint_probe_enumerates_readable_set (predicate for all six + real reads; WRITECOPY /
  EXECUTE_WRITECOPY via section-backed copy views, since private VirtualAlloc cannot take them).
- breakpoint_probe_redacts_user_paths (both profile patterns).
- breakpoint_probe_refuses_unreadable, breakpoint_probe_clamps_to_region,
  breakpoint_probe_prints_ascii_and_utf16, breakpoint_args_default_off.

## Build / test / check output

cargo check -p victory-gpu -p victory-loader --tests (through tools\lock, kind build): exit 0,
0 errors (log table-wait-check.log).

Targeted tests through the lock, diagnostics OFF (shipping), single-threaded:
- shadow::tablewait: "test result: ok. 6 passed; 0 failed" (table-wait-test-off.log).
- watch::lock_profile_tests::guards_cross_check_present_in_shipping: "ok. 1 passed; 0 failed"
  (guards-off.log).
- crash::tests::breakpoint (victory-loader): "ok. 8 passed; 0 failed" (crash-off.log).

check.py gate (python -I tools\check.py build-table-wait --base 92670e84d --no-base), quoted line:
"- 02:50 CHECK build-table-wait 92670e84d+dirty vs base 92670e84d: unified_back 6/0; keep_left 0/0;
shadow 128/0; lock 160/0; smoke 344/0; foxcopyup 4/0; cpuonly_count 0/0; NO NEW FAILURES;
log check-logs\20261203-024625-build-table-wait.log"

--no-base was used to avoid building the base (disk headroom; C: was oversubscribed by concurrent
session builds). The pre-existing every_victory_variable_read_is_declared failure is NOT in any
matched group (its name matches no group filter), so it does not run here; both new switches are
declared with victory_core::launch_var! beside their reads, adding no new registration failure.
An earlier full run hit a transient LNK1104 (link output file contention with a concurrent build)
on the diagnostics-ON shadow group; re-running shadow alone gave 128/0. The final full re-run after
the warning cleanup (visibility pub(super), cfg(test) test-only wrappers, dead-code allows) confirmed
all groups pass with no warnings left in the new code:
"- 03:00 CHECK build-table-wait 92670e84d+dirty vs base 92670e84d: unified_back 6/0; keep_left 0/0;
shadow 128/0; lock 160/0; smoke 344/0; foxcopyup 4/0; cpuonly_count 0/0; NO NEW FAILURES;
log check-logs\20261203-025223-build-table-wait.log"

## UNKNOWN / limits

- The ON-arm waits are the TRY-FIRST path's, an ESTIMATE of the plain path's (design 9.11); the
  synthetic control calibrates that the counter sees the convoy. Not an exact plain-path measure.
- Thread class is a name-based heuristic (best-effort), not a proven classification.
- Holder attribution samples the longest-held holder at try-failure; a brief acquire-to-register
  window can still credit `unknown` (counted, never dropped). The register is 64 slots per lock;
  overflow is counted (REG_UNNOTED) and a full register can under-attribute.
- No shop run: the actual shipping LOOSE/BUFFERS wait counts and holder shares are UNKNOWN until a
  count run (U_Lim, design 9.1). This build only adds the counter; it measures nothing yet.
- I_Lim, not H_Lim: nothing here is declared impossible. 2b/2c stay count-gated.

## Disk

C: ran below the 20 GB floor during the concurrent builds (mine + other sessions'). target-table-wait
was my own scratch and has been DELETED at handback (PROJECT.md disk rule); C: is back to 24.79 GB
free. Nothing shared or shipped was pruned (target-rel-exp3/exp4 left untouched). The base build was
avoided (--no-base) to keep disk headroom; the pre-existing registration failure is not in any
matched group. A transient LNK1104 on the diagnostics-ON shadow group during peak concurrent disk
pressure cleared on re-run.