# GUARD-WRITTEN-1: why the guarded path calls ~20.6 MB/frame of site 0x500000000 "written" (performance track, read-only)

Sources: code graph (src-1202b has only a cache dir, no graph.json, so no graphify explain; src-current is behind HEAD) -> read the
worktree build-cpuonly-count (cbfbd7d06) directly, the reason given per rule; notes by grep; kit/Exa not used (host-only path, not asked).
Labels: CODE = file:line read, MEASURED = log quote, GUESS. No cause is PROVEN; the count below would prove it.

## 1. What marks a guarded page written (one srv-table bind end to end)
1. draw.rs:2834 `refresh_as(SrvTable,...)` -> shadow.rs:6058 -> host.rs:13706 `defer_refresh_as` (deduped by (copy,address,len), queued as Step::Refresh).
2. Flush -> `update_free` shadow.rs:7950 -> `watch::writes(from,to,true)` watch.rs:1911. `PROTECTED.any(first,last)` (watch.rs:1940, 2966) makes
   `refused` so the kernel is not asked; for 585 MB, ONE protected block is enough for the bucket label "guarded". The label is also sticky:
   shadow.rs:7958 `guarded(..) || self.watched==GUARDED`. So "ALL GUARDED" does not mean every block of the range is armed (CODE).
3. `guard()` watch.rs:4441. The ONLY signal is a bit test, not a fault: watch.rs:4585 `known = clean & !(BESIDE|in_air) | absent`;
   watch.rs:4590 every block of the range that is not `known` goes into `written` (CODE). Pages are returned as `(p, WHOLE)` (watch.rs:1973).
4. `note_found` watch.rs:383-385 stamps each of them with a NEW asking number `now`. shadow.rs `stale_runs` (shadow.rs:116, 161) takes a page when
   `write > taken`; after the take `taken = now`. So a block that is reported again at the next asking has a higher stamp and is copied again
   (CODE). A block that stays not-clean is therefore copied at EVERY refresh with no fault at all.
5. Why the 4 KiB cut removes nothing: WHOLE parts (watch.rs:1973, `parts_since` None => WHOLE at watch.rs:90) (CODE; matches the measured cut).
What puts a block into `written` without a fault (CODE, each is a bit state, none is a fault):
 a. not clean and not re-armable: `rearmable` watch.rs:3230 = !foreign (3194: "never guarded, copied every time") && !left_alone (kernel/changing
    ranges, 3199) && !rests && !busy && !armed_with_aliases; or a protect/cover that failed (watch.rs:4617-4630: "not clean because one could not be made so").
 b. BESIDE bit (a put beside the guard, no fault): put_beside watch.rs:2561 callers = titlewrite.rs:340 (COPY_BESIDE), 488/511 (the STORE_BESIDE
    path, but that one runs inside the fault handler, after the fault count). Unchanged bytes are still told on purpose (titlewrite.rs:337, CP-A25/LD-A1).
 c. `wrote()` watch.rs:1753 (our own copy into title memory at submission, host.rs:14244) and `owner_wrote` (memory.rs arenas, watch.rs:452).
 d. guard() only tests the FIRST block for "is a view" (watch.rs:4462-4472): a 585 MB merged range with non-view / failing blocks can keep them unclean (GUESS).
Excluded for this site: faults (see 2); alias opens ("0 views opened by a write through another", copystat line, MEASURED); DirectStorage "0 MB" (MEASURED);
rest window (needs a prior fault); own writes into the site 0 (MEASURED, count covers Landing/Fill/Copy only); descriptor-copy put ("300 copies since start",
MEASURED, vs ~330 blocks/frame needed; 13.8 M descriptor copies were skipped as identical, titlewrite.rs:309). BESIDE newly-told blocks in the whole process:
19,101 in 5.1 s = ~180 blocks/frame (~12 MB/frame) (MEASURED, log lines 24852..25937 deltas), all faulting stores elsewhere (the site shows 0 faults), so b does not explain this site.
=> LEADING GUESS: a (blocks of the range that are never clean or never stay clean, reported written at every asking) or d. U_Lim, not proven.

## 2. Is the 0.0 fault count real?
Wired and real as far as the code goes: `cpuonlycount::fault(at)` is called in the vectored handler at watch.rs:7435 for every write access violation, BEFORE
the store-beside / open logic; site 0 is pinned to 0x500000000+16 GB (cpuonlycount.rs:61-62, 254-263); a test calls it (cpuonlycount.rs:1233). The line prints
`FAULTS[i].swap(0)` (cpuonlycount.rs:872). The log's process-wide "181 guard faults" per frame (MEASURED) are elsewhere. Gap that remains: only WRITE faults
are counted, and writes that do not fault (b, c above) are not "faults" by definition. Verdict: real (CODE), so the written signal is not faults (U_Lim only for which bit).

## 3. Judged history (WORKBOARD / MAX-*; do not propose again)
- GUARD_REST: 3 ms default; GUARD_REST=17000 (hot blocks stay open) = no gain, worse (WORKBOARD 13:30 line ~898; MAX-ALIASFAULT-1 row 6). Not this path (needs faults).
- REFRESH_ONCE / WIDE_BUSY: removed, CR1 rainbow shirt / black label (WORKBOARD ~96-110). Do not run.
- GUARD_UNWATCHED=1: tested on a different (unwatched 21 MB private buffer) case (WORKBOARD ~599-611); not this guarded 585 MB range.
- STORE_BESIDE / COPY_BESIDE: ported, both-on = 21 s stall, A/B BROKEN (WORKBOARD ~2473); here both ON (env.txt). No judged config for "re-arm blocks that never fault".
- PERDRAW-REFRESH-DESIGN (WORKBOARD ~1022): "580 re-arms 7.4 ms" on the guard path: the cost side is known; the persistent-unclean cause is NOT judged anywhere.
- Nothing found for 'srv-table' before the 00:18 count line, 'SAME_RECORDS', 'guard re-arm' as a switch.

## 4. Smallest COUNT-ONLY addition (host-only, atomics, per frame, site 0 only, behind VICTORY_CPUONLY_COUNT)
In `guard()` right after watch.rs:4590, for each block of `written` that lies in the site, classify ONCE and add to 6 counters:
 (i) BESIDE set; (ii) in_air; (iii) foreign; (iv) left_alone (kernel/changing); (v) protected but not clean (cover failed / other view); (vi) not protected and
 rearmable-false or arm failed; plus (vii) repeat = block also reported in the PREVIOUS asking with no fault and no BESIDE between (one 1-bit-per-block "last reported" Bits
 + the clean/BESIDE state). Print in the existing per-frame line next to "5 GUARD FAULTS". Cost: a bit test per reported block (~330/frame), no lock beyond the one held. One run decides a vs b vs d.
Candidate fix (NOT built; I_Lim, a different implementation can do it): `VICTORY_GUARD_PERSIST_REARM` (default off): a block reported written >= N consecutive askings
with no fault and no BESIDE is re-armed through `guard_run` regardless of foreign/rest/busy where those are false for it, or, if it cannot be armed, marked
"unarmable" and verified by byte compare (shadow vs title) instead of copied blind (compare reads 21 MB: GUESS small saving, so arming is the prize).
Contract rows it must keep: CP-A25 / WT-A19 (every title write before the submit call is in the refresh; no bookkeeping of ours may lose a write), LD-A1 (one copy of memory;
a GPU store changes the title's bytes: landings still told), WT-A9 / MEM-A16 (other views of a page: aliased blocks stay unclean until all views are covered, watch.rs:4627),
MEM-A1/A5 (committed vs absent blocks keep their absent handling). Our stricter rule (told after every piece) stays.
Must-fail test: title writes one dword into a descriptor page of the guarded site BETWEEN two srv-table binds (no fault path used: plain store on a block the fix had re-armed
or verified); the second refresh must copy that 4 KiB part. With the fix wrongly treating the block as clean forever this test must FAIL; add the twin: a block resting after a write
fault must still count written at the next asking. Gate (refute B): unchanged share x site wall >= 3 ms, then paired A/B on frame ms (two tracks: not accepted because it runs).
Open items: the 0.3 % sample caveats of CPUONLY-COUNT-RUN-1 stand; GPU bits UNKNOWN; whether the site is an owned/arena range (watch.rs:424) is UNKNOWN (own() has memory.rs callers).
