# DONE-LADDER-REFUTE-A (lens A: does the count tell the truth, does it change nothing) 2026-12-02
Verdict: BUILD WITH CHANGES (docs only; re-read after sec 9 appeared). All findings are I_Lim, none H_Lim.
Sources: code read in build-count-launch (fence.rs 85-135, 150-175, 225-250; host.rs 6803), RINGBOOK-REVIEW-1, PB-18, CP-A2/A25.
Code graph, kit graph, Exa: NOT used (docs-only pass, lines read directly; kit signal set taken from GX-A12/A21 text; D3D12
marker-after-copy ordering stays U_Lim and the design already gates level 2 on it).

## P0 (the count can report A it did not observe)
P0-1 "Told" is stamped when the title READS, not when the value BECAME readable. PB-18 bounds the epoch by the first moment the title CAN
  have been told. F-read stamps at GetCompletedValue; `Fence.value` is plain memory published earlier by `fence::set`/`signal` or a
  flight's bottom-of-pipe write (host.rs late_met_known). Sequence: fence=7 published t=10, copy read lands r=12, title polls t=15, reuses
  the chunk. Ladder: d=15 > r -> A. Truth: d=10 < r -> B. Poll lateness converts B into A. Sec 9 does not fix it (its seq is taken at the
  hook). Fix: take `ladder_seq` immediately BEFORE the store in `fence::set` (still no wait, no changed value) and at the landing for
  card-written values; F-read is a diagnostic column only. If publish order vs landing is not establishable: UNKNOWN.
P0-2 Un-hooked done kinds make A unprovable. The title can read the fence with no call into us: `gpu_address` returns the CPU address of
  `value` (WaitOnAddress/plain load; `WakeByAddressAll` already targets it), list-side waits on memory values (GX-A17, `late_met`),
  internal `completed()` callers. The design counts "paths the hooks cannot see" only for copies. Fix: stamp at publish (P0-1) which makes
  every poll kind covered by construction; any fence whose value reaches the title by a path other than a hooked store prints in an
  "unhooked done" census and its copies are UNKNOWN, not A.
P0-3 Ring book is NOT in build-count-launch (verified: no ringbook/ring_book in any .rs there; it exists only in build-ringbook:
  ringbook.rs, ringhook.rs, run.rs, home.rs, lib.rs, shadow.rs, watch.rs, victory-hle lib.rs). Relevance (sec 3), D, give-back times all
  come from it. Without it relevance is unprovable, so A, B, D must ALL print UNKNOWN(n) (C already is). The text covers "none found" but
  not "ringbook module absent". Danger: a builder defaults relevant to "any fence" and prints A=all. Fix: relevance is tri-state
  {observed, none found, unavailable}; unavailable forces A=B=D=UNKNOWN(D) and the line prints "ringbook: absent". Must-fail test: build
  without ringbook, copy with fence retire after the read -> printing any number in A fails.
  Minimal merge: ringbook.rs + ringhook.rs and their five hook sites, CHECK MODE ONLY, `live` compiled out. Preconditions from
  RINGBOOK-REVIEW-1: P1-1 (give-back chain dereferenced without validation: it reads the title's ring memory and can fault the title, which
  violates change-nothing) and P1-2 (hook sites pinned by a test). The two live P0s (guarded_all arming window, span asking) stay out
  because live is DO NOT RUN. "Ring book is read-only here" is false for the merge unless those are done.

## P1
P1-1 Sec 9.1 promotion path: D "confirmed if ... a snapshot-free live read whose start is later than done by value order". Read START is
  unestablishable by construction (sec 9.1 itself: C = UNKNOWN). Value order of a write vs done says nothing about when the read began, so
  this clause promotes POTENTIAL to confirmed through a back door. Fix: delete the clause; D is always POTENTIAL-WRITE ("write between
  done and the finish bound") until a read-start witness exists (U_Lim). Also check §4 rung 4 (done < r and give-back in (d, r)) and rung 5
  and the line text "CONFIRMED HAZARDOUS REUSE" in sec 4/8/Reading-it, which still say CONFIRMED and "real console-contract hazard": must
  say "potential hazard" (sec 9 overrides only where it conflicts; "Any rung 5 -> a real hazard" in Reading It does conflict, rewrite it).
P1-2 A can be tautological. If the relevant done is the consuming fence itself (relay sets it from the landing thread after landing),
  consuming-fence-retire < done holds by construction and A = every copy. A is informative only for a done signal published by a path
  independent of the consuming fence (origin tick, present, a different fence). Print A split by "done kind is the consuming fence"
  vs "independent", and do not read a high same-fence A as evidence for sync governing reuse.
P1-3 Sec 9.2 order-by-values is right, but "marker covered by fence F; done after F's landing" mixes two orders: GPU order (marker before
  fence write) and host landing order. The card-written fence can be visible to the title before our landing runs (P0-1), so "done after
  F's landing" is false there. Order must be: marker value readable at landing AND done seq > marker's fence publish seq; otherwise UNKNOWN.
  A one-sided relaxed fetch_add on `ladder_seq` from title thread and landing thread gives a total order of stamps, not of the events
  stamped; stamp-before-store (P0-1) is what makes the seq a bound.
P1-4 `dropped > 0` must turn the affected counters to UNKNOWN(dropped) (sec 9.4 lists it as a reason, make it per-kind not global
  silent) and F-read "store on change only" loses re-reads; harmless once F-read is diagnostic.
P1-5 Relevance by covers == n can be satisfied by chance (title measured only 1 present ahead, 191042): require min n and print n.

## P2 (change-nothing wording)
P2-1 Absolute wording survives: title line "byte-identical", sec 6 "no frame-ms distortion", sec 8 "Change-nothing guarantee ... cannot move",
  "adds no GPU command" level 0/1. Sec 9.3 says overhead is perturbation, so these conflict. Rewrite to "no wait, no lock, no changed
  value or return; timing perturbation exists and is measured". Atomic fetch_add on a shared cache line and Instant::now on the title's
  poll path do move when the title polls.
P2-2 Paired off/on "token sequence identical" cannot hold between two live runs (title timing nondeterminism). Use: identical on a
  replayed/deterministic input OR compare distributions (submit count/s, MB/s, token deltas) within the run-to-run noise measured by
  two OFF runs. The 3 percent frame-ms void threshold also needs an off/off baseline to know noise; without it a void verdict is arbitrary.
P2-3 Hook sites: `fence::set` store then release_held: place stamp before the store, one relaxed op, none inside the `waiters` mutex in
  `set_event_on_completion` (the hook must not run under that guard).
P2-4 Tests: add must-fail for (i) A printed with ringbook absent, (ii) publish-before-read with late poll must be B, (iii) D promoted to
  confirmed by value order alone, (iv) dropped > 0 prints a bare number, (v) same-fence done counted in "independent" A, (vi) a CPU
  timestamp used in a verdict (grep-style test: verdict function takes no ns argument). Test h should also cover the F-read hook not
  touching the waiters mutex.

## Could not break
Level-1 r = land_t as an upper bound on read time; sec 9.1 marker semantics (finish-only, C UNKNOWN by construction); sec 9.2 values-not-
timestamps rule; denominators/coverage thresholds fixed before the run; the off path (one bool); no pacing code touched; level 2 gated
on marker-after-copy ordering being proven (U_Lim).
