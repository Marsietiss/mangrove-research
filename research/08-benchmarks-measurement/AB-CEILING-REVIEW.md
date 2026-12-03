# AB-CEILING-REVIEW (independent, read-only; diff b0d912fb1..cb9957129; file judged: tools-ab/exp-ab-ceiling-e1-32.json)

Sources: the code graph and notes graph were NOT used (the diff is 9 files; read directly: git diff, host.rs 9550-9990, shadow.rs card_merge_relay / merge_piece, fetchmem.rs, ab.py, the launcher). Kit/Exa not needed (host-only timing switch); contract rows LD-A1/A13/A14/A15 read.

VERDICT: RUN at 32 lists on the copied save, after one P1 (time cap) and with the abort rules below.

## (1) Off path
Not byte-identical, but no new lock, allocation or I/O at 0. New loads: per landing now() (atomic load + string match), LAST.swap, 2-3 fetch_add, 3 extra Instant::now; per gathered piece gather_skip -> now() + Ceil::of, returns false before own::current() (host.rs ~9672); per submission wants_reads() (own_count.rs Readers::turn); per candidate one load (Marks::candidate); per tracked block 9 B; per second 8 swaps (line printed only if VICTORY_AB_CEIL was given; the harness gives 0, so one extra log line a second). unified_pieces: now() per call, mode stays Off. Tens of ns per piece: below noise, not zero.
P2: release exe lets the F8 menu set e1 (OLD_PATH only covers the launch env). Keep the exe unshipped.

## (2) e1: what is skipped, what can be lost
Skipped: pieces in tracked private-heap blocks that are CAND, rule B (W4A/W4G declared, no CPU-writer/other-bytes/address/undeclared mark), never a second copy, not read by another copy in the last submission. Declares, compare, count, CPU-to-card sends stay. Owed map: (copy id, lo) -> Weak copy, end.
- copy released/retired while owed: Weak dies, take() drops it; title never gets the card bytes. Harm: stale title view.
- decommit/free/remap: merge goes through read_into/put_changed; unmapped -> `mapped` false, nothing put. No crash path found.
- fetch buffer failure at the flush: fetchmem::buffer None is "not fatal" (host.rs ~9805), but flush_owed()/take() already drained OWED, so those pieces are never landed (P2: re-owe on skip; counter ceil_landed_at_flips_mb then over-states). Real D3D fetch error = fail() = process ends.
- (coordinator b) title store before the flush: merge_piece (shadow.rs:1548) writes a byte only where card(now) != held (the copy's last-seen card byte); bytes the card did not change keep the title value. A byte BOTH changed: the card wins over a title store made inside the e1 window (up to ~30 s; today one landing). Protection that exists: card_merge_relay skips card.dirty ranges and sends newer than the fetch (sent.near); a title store that went up before the flush makes card == title. Residual: a title store neither dirty nor sent yet loses to the card. Harm: wrong picture/logic for seconds, in the throwaway copy.
- the real e1 distortion, opposite direction: while on, title memory is not refreshed, so a whole-page upward send (refresh) can put OLD title bytes over the card's newer GPU bytes; the flush then sees now == held and lands nothing = GPU data lost for good (the #4340 pattern). Picture may glitch during e1; timing stays valid; draws may drift (matched-draw fit covers it).
- second holder appearing: Marks.second set at candidate(); piece stops being skipped next landing and is fetched whole (paid()). Owed range stays until then. OK.
- texture read in the same submission: window 1 submission; a read of a block already owed gets stale bytes (timing only).
- later eager landing: fetches whole = pays it; card bytes are newer, no older-over-newer.
- process exit / autosave while owed: nothing written back from owed pieces; autosave writes the title's memory into the copied save only.
All harm stays inside the run's own copy of the save and process (e1 is timing-only, never judged for picture).
- (coordinator a) backlog size: bounded by the distinct leasable pieces of the heap (key (id, lo), end = max), i.e. about run 1b's rule-B 12.6 MB, not the 1.3 GB scope; one fetch, buffer rounded to 16 MB, fetchmem tries smaller sizes, then skips (above). The run prints it (ceil_owed_mb).

## (3) Ceiling
e1 removes the relay fetch wait + merge of leasable pieces = what R6/R4-S would remove; keeps declares and the compare (R4-S needs them or a replacement); adds the per-submission Readers look-through (biases against e1: conservative). It does NOT include R4-S's added costs (lease, pull, notes, whole-dword stores, protection, second-holder settle), so it is an upper bound on the saving: right for a stop gate. It does not touch the preparing thread (the 3.6 of unified_back's 5.17 ms). It removes pieces rule B only estimates as leasable; ceil_skipped_mb says how many. It measures fetch+merge at the real submission rate, so 32 vs 256 lists matter (only 32 in this file).
Flip bias: teleport 2 s + walk 1.7 s + discard 6 s = ~9.7 s before sampling, so the flush burst (0 after e1) and e1's warm-up are outside the samples. OK.

## (4) e2-e4 under unified_back 0
Override only inside Shadow::unified_pieces (shadow.rs ~5112); m::mode() has one other reader (memclass.rs:307), so e4 equals unified_back=1 only for that function (this is why e4 "should reproduce -5 ms"; if not, look there). Nothing of the judged-broken paths (WC_NO_BACK, wc_pieces) is switched. e2/e3 leave pieces on the card: picture risk, timing only. Not in the e1-only file.

## (5) Experiment files
- e1-32.json: matched draws (ab.py fit ms = a + b*draws), A/A = 0c twice, drift flags, walk 500 ms + teleport each phase, camera gameplay, on_foot. Vehicle rule kept: ensure_on_foot reads seat first, F only for driver/passenger/pilot, any other value = no key.
- Save: pinned_save = bvh-runs\data-9376, copied fresh to bvh-runs\data-ab-<name>-<time> (VICTORY_DATA_DIR set after the launcher's lines; the launcher's robocopy backup only reads data-9376). The older files exp-ab-ceiling.json, -32.json, -e1.json have pinned_save "" = the LIVE data-9376: do not use them.
- Launcher: harness lines replace EXE line 286, after VICTORY_UNIFIED_BACK=1 (267) and lists 32 (280), so UNIFIED_BACK=0, AB_CEIL=0, 32 lists hold; INPLACE_LAND/PRIVATE=count (284-285) present.
- Auto-save: the title's own writes go into the copy; fine.
- Time: 13 phases x (30+6+2+1.7) = about 9.5 min + 20 s warmup + load/start state (several min) = over 10 min wall; stop cap is 15 min. P1.
- No 32-list e1-only file existed before e1-32.json; it is that file (e1 only, 32 lists, pinned_save set, metrics incl. ceil_*). Stale note text in it still names e2-e4 (P2).

## (6) The 4 failing tests
Plausible and unrelated to ceil.rs: three assert "the count pass changed: uint unused" (gap, gate, mix rigs: shader-compile text) and release_defaults launcher test (Play-mangrove-16gb.cmd LATE_WAIT_LISTS). Log: build-ab-ceiling-tests-final.log, 250 passed / 4 failed. "Same 4 on the base exe" is the builder's claim; I did not rerun the base. The ceil tests (rule pieces, window, flush, weak copy, counters, switch registered) passed.

## Findings
P1 e1-32.json phases: 13 phases exceed 10 min wall; cut to 9 (0,0c,0,e1,0,e1,0,e1,0 = ~6.5 min + load) or accept the 15-min cap.
P2 own_count/ceil.rs flush(): take() drains before the fetch can fail; re-owe on skipped fetch (host.rs ~9805).
P2 e1-32.json notes: stale e2-e4 text. P2 menu can set e1 in a release exe.
P2 add a void-check: if the first ab_ceil line says "none" heap allocations or ceil_skipped_mb stays 0 in the first e1 phase, e1 did nothing and the result is void.

Abort rules for the unattended run: STOP-RUN if the line says no heap allocations in scope, ceil_skipped_mb = 0 after 15 s of the first e1 phase, a frame gap over 10 s, or "fetchmem skipped" / errors in the log.

Side note: I ran `git checkout --detach` and back to max/ab-ceiling in build-ab-ceiling (same commit cb9957129, no content change).
