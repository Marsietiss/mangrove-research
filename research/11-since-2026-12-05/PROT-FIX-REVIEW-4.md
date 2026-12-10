# PROT-FIX-REVIEW-4 (Opus 5.5, independent verification, read-only)

2026-12-06. Subject: `max/prot-fix` df069d61e, e75b17453, 63740e80f on integration 5806fb068 (worktree
`W\build-prot-fix`, HEAD b09d625d1 = + merge of integration), merged into local `integration` 9469b4eb7 (exe sha
5e8d981d, the FAST/REFERENCE/AUDIT profiles' exe). Read the diff and the call sites in the worktree; PROT-FIX-4.md
read only after forming the view below. Labels: CODE (worktree file:line), MEASURED (test run), GUESS.

Sources: code read in the worktree, plus `git diff 5806fb068 63740e80f`. The graphify-code MCP was connecting when I
started; the call sites here were few and exact, so I verified them by grep inside the worktree's `crates\` (the
graph is a snapshot older than this branch anyway). Kit: WT-A20 / WT-A4 / MEM-A10 / MEM-A11 taken from
`docs\contracts` (no new kit question: the diff changes no title-visible API). Exa: not used. The one external fact
(an overlapped read's buffer is locked by the kernel at the call) is CODE-cited from files.rs's own comment and
labelled U_Lim below.

## Verdict, FAST runs (PROT_LAZY=3, read lease OFF) on exe 9469b4eb7: SAFE AS IS
Also SAFE AS IS at PROT_LAZY=0 with the lease off (byte-identical; no line).

Per new site, with FAST's switches (`VICTORY_ARCH1_LEASE` unset, `VICTORY_ARCH1_DIRECT=0`, `VICTORY_LOW_L0_DMA=0`):
| site | reached on FAST? | effect |
|---|---|---|
| `watch::kernel_writing` -> `arch1_lease::host_write` (watch.rs:7617) | yes, every hooked ReadFile / dstorage raw read / fread | returns at `ACTIVE.load()==0` (arch1_lease.rs:1104): no lease is ever acquired with the lease off. No wait, no lock. |
| `prot::kernel_pin` level 0 branch (prot.rs:1228) | level 0 only | `arch1_lease::on()` false -> `return 0` as before. At level 3 the pin path is the old one, only moved into `register_pin` (same three statements). |
| `lease_pinned` in `hold` / `hold_lazy` (prot.rs:704, 845) | yes (every guard hold) | `kind != Kind::Lease` -> false before any lock. Guards are unchanged. |
| `cpu_upload_gate` kernel check (arch1_section.rs:374) | NO: only from `admit`, called at send.rs:1059 for section runs (needs ARCH1 section = ARCH1_DIRECT + LOW_L0_DMA) | none |
| `after_wait` (item 4) | NO: inside the lease handler `resolve` | none |
| `arch1_hot` `looked` / UNLOOKED | NO: `VICTORY_ARCH1_HOT` off -> `refused`/`say` return first | none |
| `kernel_write_failed` (files.rs:722, dstorage.rs:2330) | yes, on a failure | one atomic add |
| `prot::line` from the Meter (host.rs:17556) | yes, ~1/s at level 3 | NEW log line; calls `cost()`, which now SWAPS the arbiter counters on FAST (before: never swapped, never printed with the section off). Nothing else reads those counters (only `arch1_section::say`, off). `cost()` -> `lazy_counters()` -> `sweep_pending_reads()`: one load at level 3 (PENDING_READS only at stage B). No lock but the stripes' own counters (atomics); no title memory touched. |

- Block / deadlock: no new wait is reachable with the lease off. New lock nesting exists only for `Kind::Lease`:
  stripe lock -> `KERNEL` mutex (`pinned_any`). `KERNEL` is a leaf (taken alone by `register_pin`, `kernel_unpin`,
  `pinned_any`, `kernel_pinned`; nothing is taken under it), and the same nesting existed already (`kernel_pinned`
  under a stripe, stage B). LOCK_ORDER.md lists `KERNEL` (prot.rs:1071 in the snapshot) with no outgoing edge. No cycle.
- Title-visible bytes / protections: unchanged (WT-A20 kept as before, WT-A4 / MEM-A11 untouched: no protection call
  is added or removed on this path). Cost: one log line per second plus the counter swaps (sub-microsecond).
- Wake path question (file read waiting on something that never releases): with the lease off there is no wait at all.
  With the lease on (canary): `fault` waits for the lease's fence, bounded by `lease_ms()` (arch1_lease.rs:1243ff);
  past the bound the lease is BROKEN and released (counted `broken_leases`), so the read always proceeds. The wake is
  the card reaching the fence; the bound is the backstop. The reading thread holds none of our locks across the wait
  (`host_write`'s `table()` guard is a temporary dropped before `fault`; `fault` drops the table before waiting:
  "No lock held from here across the wait"). dstorage holds no lock of ours around `fill` either (dstorage.rs:2364).

## Verdict, level-4 canary run (PROT_LAZY=4, read lease ON): SAFE WITH CONDITIONS
Conditions: read `file_reads_failed`, `broken_leases`, `lease_holds_refused_under_kernel_write`, `unclaimed_ro`,
and treat `after_wait_repaired` as MIXED (see P1-3). No P0 found. P1-1 can let a GPU read go unleased in a narrow
race (lease reported established); the canary's samples are the observer, so a divergence there is the signal.

## P0
None (default path or canary).

## P1
**P1-1 (lease on; pre-existing, made reachable by the new refusal): `hold_mask` returns a PARTIAL hold set as
success, and the entry is then marked fully held.** CODE arch1_lease.rs:306-316 (unchanged since 5806fb068):
```
for (first, n) in mask_runs(mask) { let (h, _) = prot::hold(..); if h.is_empty() { return if holds.is_empty() { None } else { Some(holds) }; } holds.extend(h); }
```
Phase 3 of `acquire_inner` (arch1_lease.rs:~700) does `Some(h) => { p.holds.extend(h); p.mask |= m; }` with the FULL
`m`, and the "established" check `p.mask & m == m` then passes. Sequence: a lease wants sub-pages {0, 2} of a 64 KiB
view page (two runs, a hole at 1); the admission passed (no pin then); a title ReadFile pins sub-page 2
(`kernel_writing`); phase 2 holds run {0} (read-only), meets the pin at run {2} (`lease_pinned` -> refused, counted)
-> `hold_mask` returns `Some([hold 0])` -> the entry's mask says {0,2} held -> the lease is returned ACTIVE with
sub-page 2 writable, and the GPU reads sub-page 2 while the kernel writes it, unleased and unreported (not in
`broken_leases`; only in `lease_holds_refused_under_kernel_write`, which reads as a "backstop worked" count).
Before this diff the same path existed for an uncommitted sub-page (rare); the new refusal adds a reason that the
fix itself makes likely (a file read racing a section run). Contract: WT-A20 is kept (the kernel write lands), but
the lease's own premise (the card reads the bytes held at submission, CP-A2 read moment) is broken for that sub-page
without a count. Smallest fix: in `hold_mask`, on a refused run drop the holds already made and return `None`
(`let _ = prot::drop_holds(&holds); return None;`). Test (must fail now): pin only the second run of a two-run mask,
acquire, assert the lease is NOT active and nothing is read-only.

**P1-2 (lease on): `host_write` does not wait for a RETIRING lease's drop, so the kernel can still meet a read-only.**
CODE arch1_lease.rs:1196-1226: `fault` returns `true` at once when the page's lease owner is being retired
(`t.retiring`, holds dropped OUTSIDE the table lock), or when no lease hold is found (`raced`). In the store handler
the caller retries the store; in `host_write` the return value is ignored and the kernel's write runs next. Sequence:
lease L reaches its fence; the reaper detaches L's entry (retiring) and is about to `drop_detached` the holds;
ReadFile's `kernel_writing` -> pin -> `host_write` -> `fault` sees a retiring owner -> returns -> the kernel writes a
page that is still read-only for some microseconds -> ReadFile fails ERROR_NOACCESS (or dstorage retries). The pin
does make the drop give the page BACK (not idle) at stage B, so this is a window, not a stuck page. Effect: counted
`file_reads_failed[readfile_noaccess]` (now observed every one), and the title's synchronous reads retry forever
(files.rs:684-689 comment), dstorage retries with backoff. So a counted retry, not lost bytes, for the hooked paths;
a title read that does not retry would see the failure. Smallest fix: in `host_write`, after `fault(page)`, loop
(bounded, as `resolve` does) while `prot::lease_holds(page)` is true; or have `fault` report `raced` and wait on
the retiring set to clear. The same ordering question does NOT apply to a lease acquired after the pin (refused).

**P1-3 (lease on; observability): item 4 turns our own LEFTOVER read-only (a leak) from an `unclaimed read-only`
ERROR into the silent `after_wait_repaired` count, mixed with the legitimate stage-B idle repairs.** CODE:
`after_wait` maps `LastLook::Repaired` -> `AFTER_WAIT_REPAIRED` for BOTH of `last_look`'s repairs (prot.rs:~1998
`repair_in` = an idle mark of ours, stage B, normal; and prot.rs:~2014 the leftover rule = a MAPPED read-only with
no hold, no idle mark, a writable base: a protection of ours that no record holds any more = an arbiter leak). Before
63740e80f the lease handler reported the leftover case as unclaimed (writable_now false, repair_idle false,
holds_on empty -> `note_unclaimed`). `prot::leftovers()` counts the leftover rule but is printed NOWHERE outside
tests (grep: only prot.rs:2685-2688). At PROT_LAZY 0/1/3 (no stage B, no idle marks) every `after_wait_repaired` is
a leak; at 2/4 the two are indistinguishable on the line. This is "absence of evidence" by reclassification:
`unclaimed_ro=0` no longer means "nothing of ours or anyone's left a read-only". The author's note says "from here on
an unclaimed ERROR means a read-only nothing of ours explains (a true stop)", which is right, but the leak class
lost its stop. Smallest fix: return `LastLook::Leftover` (new variant) or compare `LEFTOVER` before/after in
`after_wait`; print `after_wait_repaired[idle,leftover]` and treat leftover > 0 as a stop like `unclaimed_ro`.

Q3 directly (can item 4 hide a FOREIGN read-only?): no more than before. What separates ours from foreign in
`last_look` is our records only: an idle mark (`idle_run`) or, for the leftover rule, `MEM_MAPPED` +
`PAGE_READONLY` exactly + `!entry.unknown` + `entry.base != PAGE_READONLY` + no hold. A title protection change
that goes through our hook marks the page `unknown` / adopts the base (`outside_change`), so it stays Foreign. A
read-only we are NOT told of (an unhooked protection path, or an untold view replacement at the same address) is
indistinguishable and is made writable, which would break WT-A4 / MEM-A11 (the title's protection replaced). That
was already the write watch's decision right after the old pass-on (same `last_look`), so 63740e80f moves it
earlier but does not widen it. U_Lim (we do not know that every title protection path is hooked), not new here.

## P2
- P2-1 (vacuous zeros on FAST): on the new line, `section_runs_to_cpu_under_kernel_write` and
  `lease_holds_refused_under_kernel_write` print `0` on every FAST/REFERENCE/AUDIT run because their sites are
  UNREACHABLE (section off, lease off), not because nothing happened. Fix: print `n/a (section off)` / `n/a (lease
  off)` when `!arch1_section::enabled()` / `!arch1_lease::on()`.
- P2-2 `file_reads_failed[readfile_noaccess]` observes only SYNCHRONOUS failures (`done==0 && ERROR_NOACCESS`); an
  overlapped read that fails at completion is not seen (no hook on completion, I_Lim). Zero = no synchronous failure.
  No denominator on the line (reads through the hook); `kernel_pins` is a near-denominator at level >= 1 only.
- P2-3 `arch1_hot`: a page re-marked keeps `looked` from its previous entry (`mark_pages`:
  `looked = t.get(&page).is_some_and(|h| h.looked)`), so a page matched once and later written only through an alias
  view is not counted as unlooked. Fix: reset `looked` on re-mark (the question is "since it was marked").
- P2-4 fread (files.rs:741): `kernel_writing(buffer, size*count)`, but fread reads beside and copies from user mode
  (files.rs:733-739 comment), so the kernel never writes title memory there: its pin only costs (with the lease on:
  every section run above `buffer` within the length goes to the CPU upload, every lease there is waited for, holds
  there are refused -> broken leases, and through P1-1 possibly partially held). Cost, plus P1-1's exposure; I_Lim.
  Smallest fix: no pin / no host_write for fread (the user-mode copy faults into the handlers like a title store).

## Q4: counters, zero = no events or no observation
| counter | observer / zero means | positive control outside cfg(test) |
|---|---|---|
| state `exercised` / `NOT EXERCISED` | LOCK_TAKES (every stripe take, prot.rs:390) or KERNEL_PINS, read before `cost()` swaps them: per-second, real | yes on FAST: guards take stripes and every title ReadFile pins at level 3 |
| `file_reads_failed[readfile_noaccess]` | every synchronous hooked ReadFile; zero = none failed synchronously (async unobserved, P2-2) | none (failure counter; no injected control in a run) |
| `file_reads_failed[dstorage_retry]` | every failed raw read in `read_into`; zero = none | none |
| `section_runs_to_cpu_under_kernel_write` | `admit` only; FAST: NO OBSERVATION (P2-1) | none on FAST; with section on, fires when a run meets a file read |
| `lease_holds_refused_under_kernel_write` | Lease holds only; FAST: NO OBSERVATION (P2-1) | none |
| `after_wait_repaired` (SECTION line) | lease handler waits; zero = none; MIXED idle+leftover (P1-3) | `handler_seen` is its denominator |
| ARCH1 HOT `never under a gate look` | prune; printed with `marks pruned=N`, so 0 of 0 reads as no observation | HOT off on FAST: line absent |

## Q5: tests
- The 9 targeted tests (names in PROT-FIX-4.md) through the lock: RESULT BELOW.
- Mutation M4 (kernel check removed from `cpu_upload_gate` alone), assessed by reading (CODE, not run):
  `a_lease_is_not_taken_on_a_page_a_file_read_is_writing` asserts `gate == Some(Gate::KernelWrite)` first; with M4
  the gate returns None and that assertion fails ("MUST FAIL (P1-2): a run under a file read is admitted"). The later
  `!during` assertion would NOT fail (the backstop refusal still breaks the lease), so only the first catches it. Caught.
- Untested paths: (a) `admit`'s own call of `cpu_upload_gate` (needs a device; a source-text test like the existing
  `include_str!` one would pin it); (b) the pin-BEFORE-host_write order (no concurrent test; swapping the two lines
  passes every test); (c) overlapped ReadFile with the lease on; (d) the dstorage and fread routes into
  `kernel_writing`; (e) P1-1 (two-run mask, one refused); (f) P1-2 (retiring owner during host_write); (g) the
  file-read test at levels 3 and 4 (only 0 and 2).

## Q2: the order (pin, then host_write) is CORRECT
- Pin first: a lease hold checks the pin under its page's stripe lock (`lease_pinned` in `hold` each_piece and at the
  top of each group in `hold_lazy`, before the protection change, same lock). Either the hold came first (its record is
  in the stripe, `fault`'s `holds_on` sees it under the same lock and waits), or it sees the pin and is refused.
  The lease's table entry and `ACTIVE` are made in phase 1, before phase 2's holds (arch1_lease.rs:640-673), so
  `host_write` does not skip a lease whose hold is already made. (Memory order: `ACTIVE.fetch_add` and the KERNEL
  mutex are locked RMWs on x86, so the store-load pattern between `KERNEL_N` and `ACTIVE` cannot both read stale;
  formally Relaxed in Rust's model, sound on this hardware. GUESS-level note for a non-x86 port.)
- host_write first (the earlier review's order): a lease held between the wait and the pin re-protects the page and
  the write fails: a real window. So the author is right.
- Windows that remain in the author's order: P1-2 (retiring owner) and P1-1 (partial hold reported held: not a
  failed write but an unleased read). Overlapped reads at levels 0/3: the pin ends at return; per files.rs:705-708
  the kernel has the pages locked by then and the write lands regardless of a later read-only (no ERROR_NOACCESS);
  the risk is a lease not seeing that write, which needs the title to use the buffer before the read completes
  (a title race). U_Lim (kernel locking behaviour taken from our own comment, not measured).

## Q6: the author's listed costs
- Saturated fread length: cost, but it feeds P1-1 (more refused holds) and is avoidable (P2-4). Not by itself a
  correctness problem.
- Overlapped pin ends at return (levels 0/3): cost / observability as above, not a write failure. U_Lim.

## What I tried and could not break
- FAST deadlock via the new stripe -> KERNEL nesting (KERNEL is a leaf; Guards never take it).
- A file read blocked forever (every wait is bounded by `lease_ms`, ends in a break).
- Double swap / double print of `prot_cost` (`line(section_line)` uses the same `arch1_section::enabled()` as
  `say`'s guard; `line` loads LOCK_TAKES / KERNEL_PINS before `cost()` swaps).
- Level 0, lease off: `kernel_pin` returns 0, `line` returns None, `hold` unchanged: byte-identical.
- Item 4 classifying a hooked title read-only as ours (`outside_change` marks unknown).
