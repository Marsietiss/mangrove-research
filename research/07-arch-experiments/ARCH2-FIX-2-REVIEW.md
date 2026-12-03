# ARCH2-FIX-2 review (independent, 2026-12-03 21:0x): DO NOT RUN `7f8478c02`

Diff `ec692cc2f..7f8478c02`, worktree `build-arch2`. No game, no build, no test run, no code edit.
Class: **I_Lim** (our guard bookkeeping). Not a dead end for ARCH-2.

**FIX-2's root cause does not hold.** "No untold writer, so the divergences are false" misses writes through ANOTHER
VIEW of the same pages. The code has real lost-write paths on the bench settings. The user's 21:0x eye report on run
201834 (lines shooting to the centre) fits real stale data. It does not show which path caused it.

Bench settings (MEASURED, run 201834 `env.txt` + log): `GUARD_OUTSIDE=1`, `MAP_DECOUPLE=3`,
`ALIAS_PROTECT_UNLOCKED=1`, `OPEN_ONE_VIEW` unset (= on), `open_unlocked=0`. All 414 guard-lock frame lines read
"aliased guards ... 0.0 under it". Escalations 2.39 M, whole-fallback 7,144.

Line numbers are `watch.rs` at `7f8478c02` unless named. Everything below is CODE unless labelled.

## P0 (a copy goes clean without bytes the title wrote: CP-A25, MEM-A16/WT-A9 broken)

**P0-A. The ARCH-2 P0-2 fix is not on the bench path.**
- Only `protect_alias` (:5883) looks at the mask. With the settings above, `guard` takes `cover_armed`
  (:5112, :5262, :5389), which calls `alias_note`. At :6928-6931 it returns "covered" for any protected block,
  whatever its mask.
- Sequence: title faults view `one` part 0 (writable, resting; `two` gets mask {0}). `guard(two)` ->
  `alias_note(one)` = covered -> `two` clean, mask removed (:5264-5270). Title stores again through `one` part 0:
  no fault. `two`'s copy never re-reads it.
- Fix: the same mask condition in `alias_note` as at :5883.
- Must-fail: `arch2_a_covered_alias_has_no_writable_part` with `ALIAS_HERE`, `GUARD_OUTSIDE_HERE` on and decouple 3.
  `arch2_setup` sets none of them, so today's tests drive only the path the bench never takes. I predict it fails (not run).

**P0-B. A whole-open through one view leaves the other views' partial masks.**
- With one-view opening, `open` (:6114-6123), `open_aliased_note` (:6852-6860) and the escalation (:7256, removes only
  the faulted view's mask) leave `open_parts[two]`. `two` only loses `clean`.
- Sequence: part fault gives `two` mask {p}. Then `writing(one)` / `kernel_writing(one)`, or a third part fault on
  `one` (escalation), makes all of `one` writable; bytes land in part q. Next `guard(two)` reports {p}, not WHOLE
  (:5156). Once `one` is re-armed, `two` goes clean. Part q is lost for `two`.
- Removing the entry is not enough: "no entry = WHOLE" is implicit, so a later part fault, propagation (:7284-7295) or
  `beside_parts` (:2905) on `two` creates a partial mask and downgrades the owed WHOLE.
- Fix: an explicit owed-WHOLE (mask 0xffff, kept by `|=`) on every view that loses `clean` this way; a new entry on a
  not-clean block starts at WHOLE.
- Must-fail: fault `one` p0; `writing(one+5*4096, 16)` and store there; `guard(two)`'s mask must include part 5.

**P0-C. The own-view re-arm marks a block clean without covering its aliases.**
- :5237-5250 calls `protect_here` (no `cover`), which inserts `clean`.
- Sequence: fault `one` p1; fault `two` p2; `two` rearmable first -> `two` clean while `one` p1 is writable. Store
  through `one` p1: no fault; `two` never reported.
- Fix: `protect` (= `protect_here` + `cover`), together with P0-A.
- Must-fail: exactly that sequence; `guard(two)` must still report `two`.

**P0-D. The canary fallback forgets writable parts (from ec692cc2f, still here).**
- `arch2_fallback_whole` (:2954-2964) removes `open_parts` but leaves `protected`. Next asking: WHOLE once, then
  `cover` -> clean. The parts that were open are still `PAGE_READWRITE`; stores there never fault again.
- Fix: delete the `open_parts.remove` (`arch2_whole` already forces WHOLE), so the intercept re-protects.
- Must-fail: real fault p0, fallback, `guard`, store p0, `guard` must report. The existing fallback test has no
  really open part. 7,144 fallbacks in 201834 (how many had open parts: not counted).

## P1

1. **The new classifier can hide a real loss.** `shadow.rs:8580` asks only "not protected NOW". It absorbs a part
   that was already stale (P0-A..D) when the block happens to be whole-open at sampling (escalations about 5.6 k/s),
   and any stale-mask case in item 2. Absorbed takes still count as samples (:8584) and `note_whole_race` bumps
   `control`, so "0 among N samples (control X)" can print with every difference absorbed.
   Fix: count them as UNJUDGED: not a sample, not a control, no clean verdict from them.
2. **"Not protected => WHOLE next asking" is false on some paths.** `open_alone_note` (:6303), `open_aliased_note`
   (:6871-6876), `settle_unlocked` (:6591) and failed arming (:5657, :5692) drop `protected` but keep `open_parts`.
   The next asking reports the stale partial mask, may re-arm it clean, and the canary calls it a race. Reachable by a
   fault of our own copy (:8529 skips `open_part`; decouple 3 takes the split path) or an `open_part` refusal
   (:7242, :7267; 0 refusals in 201834). `settle_unlocked` is off on the bench.
   Fix: one "dropped protection" helper that sets owed-WHOLE.
3. **Masks are captured once, then the lock is dropped between runs** (:5148 vs :5215). A told writer that opens a
   later block in that gap (no rest after `writing` / `title_memory_written`) gets it re-armed clean with the OLD
   partial mask. Narrow. Fix: read the mask under the same hold that processes the block; not protected -> WHOLE.
4. **The canary does not use the take's mask.** It calls `parts_written` again after the take (`shadow.rs:8504` vs
   :8485). Notes made in between widen the mask (hides differences); a WHOLE note skips the page silently (:8530,
   not counted as a skip). Fix: pass the mask `by_parts` used.
5. **`CANARY=0` is not a clean timing arm.** It also removes the fallback, the only (partial) repair. With P0s open its
   ms are for a mechanism that reads stale data.

## P2
- "Told BEFORE the bytes land" is false for two writers: `title_memory_written` runs after the bytes (:7448), and the
  default-on landing-beside path (`land.rs:25-30`) writes beside the guard and journals afterwards, with no whole-open.
- Writer counters are totals of opens, not attribution of any race, and none counts "another view lost clean"
  (the class in P0-B).
- The `arch2_whole` comment "catches every writer" is wrong once the block goes clean: a clean block is not reported.

## The five questions
1. **Can the card read the copy between the take and the next asking?** Yes: `copy_stale` returns and the draw that
   asked uses it. For a write that starts after the asking this is the baseline's concurrent-write case (not owed).
   The classifier does not establish that order, and under P0-A..C there is no later WHOLE asking for the other view.
2. **Not protected => WHOLE?** No: P1-2, and for aliases still protected, P0-B. "`clean` is only set with `protected`"
   is true (:5264, :5403, :5998), but `protected` no longer means read-only (P0-A, C, D). Mapping change and free do
   clear both mask and fallback (:8361-8372).
3. **Real writer absorbed?** Yes (P1-1). The positive controls call the real `Shadow::arch2_canary` and
   `arch2_block_whole_open`, not a copy, so the plants are meaningful for the classifier. Their guard state is faked
   (`arch2_test_set_protected` on heap memory). No test drives a real two-view loss into the canary.
4. **Off:** `PARTS=0` is behaviourally unchanged by this diff (every new site is gated; only an existing return value
   is newly read). `CANARY=0` really stops sampling (`parse_canary_rate`; `shadow.rs:8503`).
5. **Counters:** `ours` and `file` are reachable on the bench. `pages`: 201834 logged 0 physical-page writes
   (MEASURED), so 0 = no events, and that writer cannot explain the hot masks there. `beside`: STORE/COPY_BESIDE are
   unset on the bench, so 0 = path off, printed the same as no events.

## Tried and could not break
Off path; the canary-off parse; single-view told writer (`unguard` clears the mask, WHOLE follows); mapping/free
cleanup; own-copy landing parts (journal union keeps them); `open_unlocked` (off on bench).

## Prediction to hold the author to
For `two` in P0-A/B the block stays or returns to `protected`, so FIX-2 would still count those as divergences:
I expect "divergences flat after warm-up" to FAIL on this exe.

## Before the next run (smallest)
A, B, C, D, then canary items P1-1 and P1-4, each with its must-fail run **with the bench's three switches on**.
Then one canary-on run; canary-off timing only after it shows judged samples > 0 and no divergence.

## Sources / not checked
graphify-code: used first (`explain` on `unguard`, `copy_stale`, `writing`); the snapshot predates ARCH-2, so all
lines are from the worktree. GDKX / graphify-kit: not queried; rule ids are those of `ARCH-2.md`'s contract map.
Exa: not used (nothing external to settle). Tests: not run (`build-arch2` has no debug test binary; C: 22 GB free).
Which P0 produced which of 201834's hot addresses: U_Lim, not traced.
