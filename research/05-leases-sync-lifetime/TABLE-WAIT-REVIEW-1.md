# TABLE-WAIT-REVIEW-1: independent review of the count stage and the crash probe

Reviewer: independent (not the author). Re-derived from the committed diff, not the handback.
Under review: worktree `build-table-wait`, branch `max/table-wait-count`, commit `66f7a773f`,
base `92670e84d`. 5 files, +1543/-37. Spec `LOCK-FREE-PORT-DESIGN-1.md` (revised), refute
`LOCK-FREE-PORT-REFUTE-1.md`, builder note `TABLE-WAIT-BUILD-1.md`.
Scratch: own external target `target-tw-review` (debug=0, incremental=0), own clone
`tw-review-scratch` for broken variants. `build-table-wait` NOT modified. Nothing pushed/merged.
No game. All cargo through `tools\lock.py run --kind test --owner TABLE-WAIT-REVIEW`.

## VERDICT: PASS WITH FINDINGS

The two items are correctly built: count-only and diagnostic, both launch switches default 0,
OFF byte-identical (code + test), the completed regression gate is MET (re-run WITH base), the
required must-fails are real (two broken variants fail). One P1 measurement-integrity finding on
the ON-arm holder attribution (a residual window that can overcount the readonly share and move
the decider), plus P2 findings (crash-probe snapshot caveat absent; per-site/pair counters drained
but never printed). None affects OFF or any live behaviour: `decide_2b` is dead code in production
(no consumer), 2b/2c stay count-gated. The P1 must be closed before a count run is used to gate 2b.

## My own test and check output (quoted)

Diagnostics OFF (shipping), single-threaded, combined run:
```
test shadow::tablewait::tests::creator_held_wait_does_not_greenlight_2b ... ok
test shadow::tablewait::tests::off_arm_is_byte_identical_and_counts_zero ... ok
test shadow::tablewait::tests::readonly_held_wait_gates_2b ... ok
test shadow::tablewait::tests::shipping_count_excludes_diagnostics_only_sites ... ok
test shadow::tablewait::tests::synthetic_contention_reports_nonzero_and_attributes_to_holder ... ok
test shadow::tablewait::tests::unknown_holder_class_is_counted ... ok
test watch::lock_profile_tests::guards_cross_check_present_in_shipping ... ok
test switches::tests::every_victory_variable_read_is_declared ... FAILED   (pre-existing only, see below)
test result: FAILED. 7 passed; 1 failed; ... 1352 filtered out
```
Diagnostics ON: `shadow::tablewait` "test result: ok. 6 passed; 0 failed".
Crash probe (victory-loader, OFF): `crash::tests::breakpoint` "test result: ok. 8 passed; 0 failed"
(default_off, refuses_unreadable, survives_free_between_query_and_read, clamps_to_region,
redacts_user_paths, prints_ascii_and_utf16, never_takes_loader_lock, enumerates_readable_set).

Completed regression gate, re-run WITH base (supersedes the builder's --no-base preliminary):
```
- 03:16 CHECK build-table-wait 66f7a773f vs base 92670e84d: unified_back 6/0; keep_left 0/0;
  shadow 128/0; replan 23/0; lock 160/0; ladder 12/0; smoke 344/0; foxcopyup 4/0; cpuonly_count 0/0;
  NO NEW FAILURES; log check-logs\20261203-031256-build-table-wait.log
```
HEAD is the clean commit `66f7a773f` (the builder's preliminary line showed `92670e84d+dirty`).
My run selects replan (23/0) and ladder (12/0), which the builder's quoted group set omitted; the
gate above is the complete matched set. Because every matched group has zero failures, check.py
never triggered a base build (it builds the base only to reclassify a non-known failure), so the
with-base gate cost no base compile and stayed disk-safe.

## Registration: no new failure introduced (verified by execution)

`every_victory_variable_read_is_declared` is in the `menu` group (filter `switches::`), which is
NOT path-selected by this diff, so it runs in neither the builder's nor my check.py gate. I ran it
explicitly. It FAILS, but the problem list is entirely pre-existing names: VICTORY_AB_MIN_DRAWS,
VICTORY_DESC_MIRROR_CAP, VICTORY_GUARD_SHARDED, VICTORY_LOCK_TRIM, VICTORY_PLACEMENT_BOOK,
VICTORY_PLACE_GARLIC(_MB), VICTORY_PLACE_ONION(_MB), VICTORY_PLACE_RING_LEN/_SITES,
VICTORY_SKIP_UNREAD_TWINS, VICTORY_THIN_PEEPHOLE(_COPIES). NEITHER `VICTORY_TABLE_WAIT_COUNT` NOR
`VICTORY_CRASH_BREAKPOINT_ARGS` appears. Both are declared with `victory_core::launch_var!` beside
their reads (tablewait.rs:46 / on() env read :65; crash.rs launch_var! / breakpoint_args_on() env
read), and neither is in the `UNREGISTERED` allowlist, so they add no "undeclared" and no "declared
now: take it off" problem. Code + execution agree: no new registration failure.

## ITEM 1 byte-identical OFF (verified, code + test)

- `take()` off branch (`!on()`): returns `TableGuard { inner: ManuallyDrop::new(block()), reg: None, .. }`
  where `block()` is the plain `.read()/.write().unwrap_or_else(|e| e.into_inner())`, identical poison
  handling. `TableGuard::drop` runs `ManuallyDrop::drop(inner)` (releases the plain guard) then
  `if let Some(slot) = self.reg` which is None off, so no register access. Deref/DerefMut are
  transparent to the map. No counter written, no mode change.
- Gate `on()` is the holders.rs AtomicU8 pattern: one relaxed load after the first read; the first
  call only does env::var + compare_exchange once per process. Off hot path = that load + the
  original RwLock take. NO new allocation, NO new mutex, NO new kernel call when OFF (attack answered).
- `buffers_at`: `BUFFERS_CHANGED.fetch_add(1, SeqCst)` still exactly once under the write guard,
  unchanged; `note_bump(site)` off = one relaxed load + return. All lock modes preserved at every
  converted site (read stays read, write stays write); `near`/`extent`/`stale_pages`/`spans` keep
  their original WRITE takes (read-only callers on write locks, the 2b surface), not downgraded.
- Every production blocking LOOSE/BUFFERS acquisition is routed (grep confirms); the only raw
  accesses left are try-only sites and `#[cfg(test)]` code. `buffers()`/`buffers_read()` no-arg
  wrappers are now cfg(test); the OFF non-test build compiles, so no production caller remains.
- `loose_ticketed` map param made generic `G`; it only `drop(map)` early (line 11211) BEFORE the
  ticket lock, preserving "never wait for a ticket while holding the table". Sound.
- Test `off_arm_is_byte_identical_and_counts_zero` passes: all counters zero, generation bump +1,
  frame line empty. Positive control (b) real.

## ITEM 1 holder-class attribution and the decider (verified, with a P1 residual)

- Leaf register REGS[2] (Mutex<Reg>, 64 slots). Holder takes it under the table lock (register on
  acquire); waiter takes it BEFORE acquiring (sample) and drops it before block(). No thread
  acquires the table while holding REGS, so LOOSE -> REGS is acyclic, no new lock-order edge.
- Classes correct: creator (LooseCreator/TicketedPublish/TicketedRecheck), sweep (LetGoIdle),
  in_place (InPlaceLoose/InPlaceBuffers), mutate (Register/Unregister/LookupMake/LookupPublish),
  readonly (the read-only WRITE takers), read_fast (LooseReadFast), other, unknown. RO_SPLIT credited
  only when `hclass == Readonly && hwrite`, bucket 1 always-on / 0 diagnostics (index consistent
  across note_wait, note_bump, readonly_always_wait_ns, frame line: the inverted-bucket bug is fixed).
- Decider `decide_2b(readonly_always_ns, frames, floor_ms)` is pure and keys ONLY on RO_SPLIT[1]
  (always-on readonly WRITE-holder wait). TOTAL never keys it. Creator-held wait cannot green-light
  2b: broken variant (a) below proves the control catches a keying mutation. `decide_2b` has NO
  production consumer (only host.rs calls table_wait_line); 2b/2c stay count-gated.
- Try-only sites genuinely never wait: windows_try = `LOOSE.try_read().ok()?`; others_hold =
  `BUFFERS.try_read().ok()?` then `LOOSE.try_read().ok()?`; let_go_for_room -> let_go_idle_windows
  uses the caller's held map or `LOOSE.try_write()` returning 0 on Err. Leaving them uninstrumented
  is correct, not a blind spot.
- ON-arm waits are a try-first ESTIMATE: stated in the frame line ("ESTIMATE: ON-arm waits are the
  try-first path's"), the module doc, the builder note, and spec P2-5/9.11. No consumer reads it as
  exact (decider is a pure API; the line labels the estimate).
- Thread-class heuristic names match the real spawns: `victory-list-{i}` (thin.rs:348), `mapping {i}`
  (xmem.rs:2320, space prefix correct), `victory-send` (host.rs:4622), `victory-window` (host.rs:18313),
  `title-main` (windows.rs:397) / `title-prewarm` (title_stock.rs:206), None -> Title. The decider
  never reads BY_THREAD/PAIR, so even a thread misattribution cannot move the decider (attack answered).
- Overflow: register full -> REG_UNNOTED++ and the holder is unregistered; note_wait STILL credits
  every wait (unknown if unsampleable), so no event is dropped. Overflow mainly loses read-holder
  attribution (read_fast/other/unknown), it does not overcount readonly WRITE (a write lock is
  exclusive), so its decider risk is low. REG_UNNOTED is printed.

### P1 FINDING: the drop-order fix leaves a dual residual window that can OVERCOUNT readonly

The builder fixed "clear register before releasing lock" by releasing the table lock FIRST
(ManuallyDrop) then clearing the slot. Verified in code (Drop :400-409, register immediately after
acquire :468). The acquire-to-register window (try success -> register) credits `unknown`, which is
inert for the decider (safe undercount), counted never dropped. BUT the fix introduces the DUAL
window: between the table-lock release and the slot clear, the slot still holds the OLD holder with
its OLD (earliest) `since`. `sample()` uses `min_by_key(since)`, so it SYSTEMATICALLY prefers that
stale slot over the new blocker. Concrete sequence (CODE-derived, magnitude U_Lim, not measured):
1. A readonly WRITE holder (e.g. SpansLoose) holds LOOSE.write, slot since=T0.
2. It drops: releases LOOSE.write at T1; slot persists until T2 (REGS acquire + slot take, sub-us).
3. In [T1,T2] a creator acquires LOOSE.write (slot since=T1+e).
4. A waiter try-fails behind the creator and samples in [T1,T2]: min picks the stale readonly slot
   (T0 < T1+e), credits its FULL block wait to Readonly/always-on -> RO_SPLIT[1] inflated.
5. The wait was really creator-held, but keys the 2b decider as readonly. A false green-light.
This is exactly the corruption the user warned about (days of investigation at a bottleneck that
does not exist). It is ON-arm only, count-only, and `decide_2b` is dead code today, so NO live
behaviour is affected; but the count run's readonly share must not gate 2b until this is closed.
Smallest fix: in Drop, take REGS, clear the slot AND accumulate hold, THEN release the inner table
guard WHILE STILL HOLDING REGS, then drop REGS. A sampler must take REGS, so it can observe neither
a cleared-but-held slot nor a released-but-registered slot; any wait sampled during the release
critical section falls to `unknown` (inert) instead of a stale real class. No new lock-order edge
(REGS is acquired under the table or with no table; the table is RELEASED, not acquired, under REGS).
Add a deterministic must-fail: a seam that samples during the release window and asserts the credit
is the real holder or unknown, never a stale other class.

### P1 companion: the shipped suite does NOT pin the drop-order fix (broken variant c)

Reverting Drop to clear-before-release on the scratch clone: ALL 6 tablewait tests still PASS
(>=90% creator thresholds tolerate the sub-us window; unknown_holder_class_is_counted injects a full
drop, order-independent). So the builder's "tests caught it" is not a shipped deterministic must-fail.
The fix is correct in code but unpinned; the must-fail above is owed.

## ITEM 2 crash probe safety (verified, code + 8/8 tests)

- Fault-proof read: VirtualQuery for state/protection/clamp ONLY, then
  `ReadProcessMemory(GetCurrentProcess(), addr, buf, want, &got)`. NEVER a raw dereference of the
  register pointer. `ok == 0 || got == 0` -> None (ReadProcessMemory returns FALSE on a short read,
  so partial reads are treated as nothing readable, matching the spec). TOCTOU test injects a free
  in the before_read seam and passes (a raw-deref variant would AV).
- No loader lock: probe calls only VirtualQuery + ReadProcessMemory + GetCurrentProcess (pseudo
  handle, no call) + bounded String/Vec allocation. No module_of / GetModuleHandleExW /
  GetModuleFileNameW. Transitive: imports are load-time resolved (IAT), allocation uses the process
  heap (no loader lock), format!/scan/redact take no loader lock. The test holds ntdll
  LdrLockLoaderLock while a PRE-WARMED worker probes and passes (3 s timeout), pinning it.
- Readable set: exactly the six (READONLY, READWRITE, WRITECOPY, EXECUTE_READ, EXECUTE_READWRITE,
  EXECUTE_WRITECOPY) via `protect & 0xff`; refuses NOACCESS, pure EXECUTE, GUARD (checked separately),
  MEM_RESERVE/FREE (State != MEM_COMMIT), non-canonical (VirtualQuery n==0). WRITECOPY protections
  exercised through section-backed copy views. Broken variant (b) proves the set is pinned.
- Clamp: `remaining = RegionSize - (addr - BaseAddress)` (saturating), `want = min(256)`, fixed
  [u8;256] stack buffer; region-end and 256-cap tests pass.
- Scan: printable ASCII runs >=4 up to NUL, UTF-16LE runs >=4 up to NUL; shorter/non-printable not
  strings. Redaction: user-name component of `:\users\` and `\documents and settings\` replaced with
  `<user>`, both patterns tested. (Minor limit: a UNC path with no drive colon is not matched; beyond
  the spec's two patterns, noted not required.)
- OFF byte-identical: report() calls breakpoint_args only when code==EXCEPTION_BREAKPOINT &&
  breakpoint_args_on(); off -> the old report. default_off test passes.
- Residual (pre-existing class, I_Lim, not new): the probe allocates inside the VEH report path; if
  the breakpoint occurs with the process heap lock held, allocation could block. report() already
  allocates (format!, GPR dump, memory_at), so this is not a new risk class; bounded work is satisfied.

### P2 FINDING (ruling 2): no torn/stale snapshot caveat

The output, log wording and note present the strings as BEST-EFFORT diagnostic ("its argument
registers MAY name the reason", launch_var desc "(diagnostic; ...)"), NOT as authoritative state or
a snapshot of record. So no wording implies authoritative state (not a P1 misrepresentation). BUT a
successful ReadProcessMemory does NOT guarantee a consistent snapshot of concurrently changing
memory, and NOTHING states that limit. Per the user's ruling, require a named comment pinning it.
Smallest fix: a doc comment on breakpoint_args / probe_register_hooked: "The kernel read is
fault-proof but NOT a consistent snapshot: bytes may be torn or stale relative to a concurrent
writer; the probe establishes only what was readable at that instant. Output is best-effort
diagnostic text, never authoritative state." Optionally a test comment naming the limit.

## Broken variants (scratch clone tw-review-scratch, build-table-wait untouched)

(a) Decider keying: note_wait `if hclass == Readonly && hwrite` -> `if hwrite` (credit ANY write
holder to the always-on readonly bucket). `creator_held_wait_does_not_greenlight_2b` FAILED:
"creator-held wait must not green-light 2b (readonly always-on 91677500 ns)". Must-fail REAL.
(b) Readable set: readable_protect drops PAGE_EXECUTE_READWRITE.
`breakpoint_probe_enumerates_readable_set` FAILED: "protection 0x40 is read-capable". Must-fail REAL.
(c) Bonus (user's concern): Drop reverted to clear-register-before-release. ALL 6 tablewait tests
PASS -> the shipped suite does NOT deterministically catch the holder-register drop-order bug (P1
companion above). (a) and (b) reverted after their runs; only (c) remains in the scratch diff.

## What the --no-base gate does NOT establish (ruling 1), and the gate status now

`--no-base` applies the per-group `known` allowlist but cannot reclassify a non-known failure that
also fails on the base as "fails on the base too"; every non-known failure counts as NEW. It is a
PRELIMINARY check, not the completed regression gate. It also does not run the registration test
(no matched group). The completed gate is NOW MET: I re-run check.py WITH `--base 92670e84d` on the
clean commit; all 9 matched groups pass 0 failures (NO NEW FAILURES), so there is nothing to
reclassify and no base build was needed. The registration test was verified separately by execution
(pre-existing names only). The builder's preliminary --no-base NO NEW FAILURES is superseded by this
with-base run; the item is NOT passed on the preliminary run alone.

## Other attack answers

- OFF hot path: no new allocate/lock/kernel call (one relaxed gate load + the original RwLock). Verified.
- 64-slot overflow: events never dropped (note_wait always credits, unknown if unsampleable);
  REG_UNNOTED counted and printed; under-attribution possible, decider risk low (does not overcount
  readonly WRITE). Verified.
- Thread-class heuristic: names match real spawns; decider never keys on thread class, so no
  misattribution can move the decider. Verified.
- Unrelated diff content: none. All 5 files serve the two items (tablewait module, shadow routing,
  host frame line, watch cross-check test, crash probe); the loose_ticketed generic and cfg(test)
  wrappers are required by the routing. The 37 deletions are the replaced accessor bodies/raw takes.

## Findings (severity, smallest fix)

- P1 (measurement integrity, ON-arm only, no live behaviour): residual released-but-registered stale
  slot window; min_by_key(since) systematically prefers it, can overcount readonly always-on and
  false-green-light 2b. Fix: hold REGS across slot-clear AND table-release in Drop; add a
  deterministic release-window must-fail. Close before a count run gates 2b.
- P1 companion: shipped tests do not pin the drop-order fix (variant c passes). Fix: the must-fail above.
- P2 (ruling 2): crash probe lacks a torn/stale snapshot caveat. Fix: the named doc comment above.
- P2: SITE_WAITS and PAIR are drained (swap 0) every frame in table_wait_line but NEVER printed; the
  per-site wait diagnostic is collected and lost. Fix: print a per-site (and pair) segment, or keep
  them cumulative with an accessor, or document them as control-only.
- P2/observation (U_Lim): ON-arm register/release takes REGS on EVERY acquisition including hot reads,
  so parallel readers serialize on the leaf mutex; the instrument perturbs the ON-arm wait it measures
  (beyond the try-first estimate caveat). Unmeasured. Accept as ON-arm diagnostic cost or skip register
  for hot reads (trades read_fast attribution for less perturbation).

## UNKNOWN / limits

- No shop run: actual shipping LOOSE/BUFFERS wait counts and holder shares are U_Lim until a count run.
- The P1 stale-window magnitude is CODE-derived, not measured (U_Lim); direction (readonly overcount)
  is code-derived. Whether it moves a real per-frame floor is unmeasured.
- ON-arm try-first estimate is not exact plain-path wait (stated); register-mutex perturbation unmeasured.
- Thread class is a name heuristic (best-effort), not a proven classification.
- Nothing here is declared impossible. 2b/2c/D2/stripes-default/entry_burst-default stay count-gated
  (I_Lim, cost/risk), not H_Lim. The only H_Lim in the spec (PB-13, GPU DMA dirty bit) is untouched.

## Disk / cleanup

C: stayed above the 20 GB floor throughout (16.7 GB before any build, recovered to 22-26 GB as
concurrent sessions pruned; builds used debug=0/incremental=0 to bound footprint). Own scratch
`target-tw-review` and clone `tw-review-scratch` deleted at handback. No shipped/rel/exp target or
other session's scratch touched. check-logs gate log kept.