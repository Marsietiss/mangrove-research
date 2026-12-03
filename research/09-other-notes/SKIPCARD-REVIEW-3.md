# SKIPCARD-REVIEW-3: third independent review of max/skip-card, HEAD bee0361ea (base 4d97b1b0d; round 3 = six commits on 8b7c0688e)

2026-12-01, Opus, not the author, not reviewer 1 or 2. READING ONLY: no cargo, no game, no probe. Lines are watch.rs in build-skipcard unless a file is named. credit lxcky77.
Labels: CODE (default), EXA, KIT, BOARD, GUESS, PREDICTED (a control not run).

**VERDICT: FIX FIRST** (three small fixes, about 45 lines, GUESS; no redesign). No P0 found. All three C controls of review 2 are answered. What stops the run:
- P1-1: the takeover made a new state (read-only, and none of ARMING / GUARDED / OPENING set). A title store there is passed on as an access violation; a file read there fails. Very rare, fix = 2 lines.
- P1-2: one unbounded wait on a title thread is still there with ASKING held (the armer's own abort, and step 0). Fix = 2 words.
- P1-3: the AUDIT=8 plant is **not** bounded by 8 frames, and is not the only way to have a control. **AUDIT=1 plus a page of our own gives a better answer with no rule broken on purpose.**

After F1-F3 and the MAX's read of that diff: OK TO RUN THE AUDIT ON A COPIED SAVE, with AUDIT=1 and the conditions at the end. Timing runs: not judged here.

## 1. Review 2's findings: fixed?

"Real hook": `VICTORY_TEST_CARD_OFF` is or-ed into `card_hook_off` (2267), the same predicate the production code calls at the hook; not a copy; `cfg(test)` only, constant false outside. So a forced bit takes the real line out. Limit: a hook out shows that the line matters in that scene, not that the scene covers the rule. I did not repeat the fixer's red runs.

| Finding | Fixed? | Where | Can its test fail without the hook? |
|---|---|---|---|
| P0-1 RW and still GUARDED | YES for the stated sequence; opens P1-1 | `card_take_over` 3950-3978: GUARDED taken, cool-down, WHOLE, then TAKEN, then RW | Yes (OFF_TAKE_RECORD, C1). It never holds the taker between its take and its protect, so P1-1 is not seen |
| P1-a late taker | YES | CARD_TAKING 2657; armer 4331; invalidation 4161-4165. SeqCst pairs checked both ways | Yes, both halves (OFF_TAKING). `with_a_late_taker` uses only an opener that had already taken GUARDED |
| P1-b freeze in the handler | HALF | both OPENING waits bounded (3733-3739, 3761, 3779). ARMING wait left and said. Not fixed and not said: UNARM_ABORT / UNARM_SWITCH_OFF under ASKING (P1-2) | Yes (OFF_FAULT_BOUND), both opener positions |
| P1-c partial loss | YES where a guard is opened with census; not at a free (P2-1) | `card_guard_lost_in_part` 3577, 3618-3636 | Yes (OFF_LOST_LOOK), five ways to open, plus an ordinary-opening control |
| P1-d live-off count dropped | YES | 2304-2331, take_with | Yes (OFF_LOSS_KEPT) |
| P1-e no guarantee, no control | HALF | turn by span and frame 2369; counted after the answer 4473; plant 2437 | Yes (OFF_AUDIT_SPREAD, OFF_AUDIT), but one span asked in every frame: cannot see P1-3 |
| P1-f false lost guard | YES | CARD_TAKEN 2654, 3629, 3972, cleared by the arm 4335 | Yes (OFF_TAKEN_MARK), and that a later loss still counts |
| C1 / C2 / C3 | YES, all three are in as tests | skip_card_tests.rs 1633 / 1914 / 2022 | C1-C3 by reading: yes |
| P2-1 EVER | **NO** | 3378 unchanged; EVER is stored only in `skip_card_set(true)` 2311 | no test |
| P2-2 off path of the 32-bit free | YES | 9061, xmem.rs:605 | Yes; the control is the old call. It calls the watch function, not XMemFreeDefault |
| P2-3 text "never nested under ASKING" | **NO** | 2168 text stands; class refusal (4507) still reaches CARD_DRAIN_LOCK with ASKING held. No cycle found again | - |
| P2-4 plant is not a commit | YES | `plant_title_commit` | - |
| P2-5, P2-7 | unchanged (P2-5 SILENT, WT-A26) | 3637-3641, 4167 | - |
| P2-6 words | YES | "thread ms", "EST net_thread_ms" | key check only |
| Q1 kernel writers uncounted | unchanged, one log line 4436 | | |
| Q2 takeover | YES but for P1-1 | | |
| Q3 AUDIT=8 | better, not guaranteed (P1-3) | | |
| Q4 class flip | unchanged; now VOID in the verdict (3054) | | |
| Q5 LANDED | unchanged, fine | | |
| Q6 locks / waits | section 6 | | |
| Q7 the run | YES: 20 s off phase, no "set 1", VOID words (tools-ab/exp-skipcard-audit.json.held) | | |
| Q8 EST | YES | | |
| Q9 64 KiB re-send | open, text now right (3724-3726); section 7 | | |

## 2. New findings

**P1-1 Read-only and nobody's (made by f4d53c837; WT-A1, WT-A20).**
The file's own rule (2157-2159: while read-only, one of ARMING / GUARDED / OPENING is set) no longer holds.
Sequence: O (title thread, or an unarmer) claims OPENING and loses its processor before `card_take_guarded` (P0-1's window). W waits 100 us, takes GUARDED (3958), records, and is still before its VirtualProtect (a GetWriteWatch, with AUDIT a VirtualQuery, then the process's memory lock). O runs again: its take fails, it **releases OPENING** (3764-3766, 4038-4040). Now: read-only, three bits clear, only CARD_TAKING set, which nobody but the armer and the free looks at.
 - O's retried look, or any title store: `card_handle_write_fault` says "not ours"; the outer handler tries some six more looks (9432, 9436, 9543, came_back), then EXCEPTION_CONTINUE_SEARCH: the title gets an access violation. VirtualQuery in those looks waits behind a running VirtualProtect, so W must be preempted before its call.
 - `kernel_writing` / `writing` / landing: `active` is 0 (4125), returns at once; the file read meets read-only memory (error 998, the title retries for ever), or our write is lost.
Two preemptions needed: very rare, but a crash or hang and not a count, so it would look like any other crash.
**F1 (2 lines):** before `card_release_opening` in both failing-take branches: `card_wait_takers(block, block + 1)`. OPENING then stays set until the page is open. A taker never waits for the opener after its stall check, so no cycle. Failing test R1: `with_a_late_taker` with the opener NOT having taken GUARDED; opener: take (false), release; then `card_handle_write_fault(base)` must be true and `kernel_writing(base, 64)` must return with the page READWRITE. PREDICTED false / READONLY on bee0361ea.

**P1-2 The submit side still waits without bound for a title thread, with ASKING held (WT-A1's freeze class; run 225603).**
Sequence: T (idle priority) faults in the arming: DISTURBED, waits for ARMING. The armer hands over, releases ARMING, sees DISTURBED, calls `card_unarm_block(UNARM_ABORT)` (4430). T meets GUARDED at the same moment; if T claims OPENING first and loses its processor, the armer waits at 3307 with no bound, `takeover: false`, holding ASKING (with ASK_FINE off that is every range). Every submission stands until T runs (Windows helps a starved ready thread only after about 3-4 s: EXA). Not a corner: this contest is built into the DISTURBED path. Same wait: step 0 (4482, 4486) and the class refusal (4507), also under ASKING; live off.
**F2:** `takeover: true` in UNARM_ABORT and UNARM_SWITCH_OFF (3894, 3892). Safe: TAKING keeps free and arm off; a free itself (UNARM_INVALIDATE) keeps waiting. Failing test R2: arm; claim OPENING by hand; `card_unarm_block(b, UNARM_ABORT)` on another thread returns within 300 ms. PREDICTED: does not.

**P1-3 The plant is unbounded (CP-A25 broken on purpose without limit), and it chooses its own spans.** Section 3. **F3** there.

P2:
1. **Lost guards are not counted at a free** (UNARM_INVALIDATE census false, 3890), though `title_memory_freed` and `unmapping` are called BEFORE the change, when the block is still ours. A block lost, written, then freed counts nowhere at AUDIT=8. Fix: census true for the two pre-change hooks (false for allocated / remapped). With AUDIT=1 the next ask counts it before.
2. EVER (review 2 P2-1), not fixed: launch on, off, on, or a first "on": a read begun in the off phase and longer than 4 frames can meet a guard. Fix: 1 line in the arm, or never turn it on live while loading.
3. A **told** commit is told after it: xmem.rs XMemVirtualAlloc with a base calls VirtualAlloc2, then `title_memory_allocated` (231). In between the page is RW and GUARDED; another thread's store plus its submit in those microseconds is missed once (bit found next ask). Fix: `title_memory_card_freed`-like unarm before the call when base is not null.
4. False LOSS: `card_plant_found` (4481) clears the plant, then unarms; a landing that takes the block in between reads old = READWRITE and no plant: lost_guards = 1, STOP. A few instructions. Goes with F3.
5. The exe can never print "VOID: nothing was armed": `skip_card_set` prints the OFF line only if arms != 0 (2326). The verdict test asserts a string that does not occur. The exp notes cover it ("OFF line missing = VOID"). Fix: print always when the switch was on.
6. `gone` is not limited: planted 20, found 1, gone 19 reads "zero counted".
7. A takeover notes WHOLE also when the opener was a landing or a `writing` of ours and the title stored nothing: 64 KiB of title bytes re-sent for nothing (Q9's exposure, no title store needed). Rare.
8. CARD_TAKEN hides a real lost guard from the stalled opener's census (only where a takeover happened). Read takeovers beside the zero.
9. Priority chain under ARMING: the armer takes CARD_KERNEL's mutex, OWNED and (restore) a lazy slot's lock while ARMING is set; a title thread of low priority preempted inside `card_kernel_enter` holds the armer, and with it a faulting title thread.

**Asked: can a store be told twice, late, or from a stale value?** Twice: yes, harmless (a later note re-sends). Late: only through P1-1's crash path, the plant, and P2-3. Stale value: the record can be drained and copied before the retried store lands; the store then sets the watch bit in a block that is no longer GUARDED and the next ask finds it (double cover, test 1327). Texture tell then comes before the store lands: additive to the base. Takeover against a free: waits (4161), early return covered by CARD_ACTIVE_N being raised before TAKING. Against live off / class flip: off does not wait for takers; a late RW there is harmless, and a later arm looks at TAKING after claiming ARMING. Against an opener of a free in progress: the free waits for takers after its own opening. CARD_TAKING is a hash of 256: a collision only refuses or waits.

**f48d5379f, AUDIT off.** Correct: a page lost and not written costs nothing if it is opened (it is asked from then on); one written is found by the non-resetting ask (EXA: Microsoft, GetWriteWatch without reset leaves the state; EXA, Wine tests: protection does not drop written bits; a **decommit** can, not our case). At a fault with AUDIT off nothing is looked at: told WHOLE, not counted. No false positive found: nothing sets a bit in read-only private memory; arming drained before. Cost: one 16-page GetWriteWatch per opening by writing / landing / kernel / live off, under OPENING: about 1 us (GUESS), counted in unarm_ns; it lengthens the window in which a faulter waits and a takeover starts. Live off: one more call per guard (tens of thousands = some 10-50 ms, GUESS).

## 3. The AUDIT plant

- **Only effect?** No. (a) Title stores to that 64 KiB are silent while it stands, in all submissions, not one frame. (b) When found, part 0 (4 KiB the title never wrote) is noted and re-sent from title memory: LD-A1 for undeclared card bytes, made by us every 10 s. (c) The block cools down 60 frames. (d) A real title store in it is hidden as `found`.
- **Bounded?** No. It is found only by an ask in which (first + frame) % N = 0. A span asked every second frame: planted in frame f (its turn would be f + 1, it is not asked then), then asked only in frames of the wrong parity: N = 8 never matches. It stays GUARDED, writable and punched; no store faults; stores are lost until a landing, a `writing`, a free or the off phase opens it. The exp notes say "longer only if it is not asked at all": wrong, it can be asked every second frame. (The run then reads VOID, and no second plant is made.) The same span's real losses are never audited either.
- **With AUDIT off?** No: `skip_card_audit() == 0` returns first (2378); N = 1 plants nothing (2388); needs the switch on.
- **Without breaking CP-A25? Yes, smallest (F3):** run **AUDIT=1**. Every span that would be punched is asked anyway in the same asking, and what is found is noted as in the base: a lost guard's store reaches its submission (exception: a range answered by `asked` / `nothing_new` alone), every span is covered, a block lost and freed later is counted by the next ask, and no title store is delayed. The run only loses its speed, which it does not measure. The positive control = one 64 KiB block of OUR OWN (VirtualAlloc reserve + commit + MEM_WRITE_WATCH, never title memory): each 10 s protect read-only, drain, `card_claim_guarded`; make it writable, store a byte; `writes()` over it; step 0 must count `found`; open it. That goes through the punch, the audit, the kernel and step 0 exactly as title memory does. It replaces `card_plant` (and P2-4, the masking, the 4 KiB re-send), and N = 1 is no longer VOID. About 30 lines for 45. It does not show the arm or the fault; the unit tests do.
- If AUDIT=8 were wanted anyway: plant with a deadline (opened by ourselves after N + 1 frames, noted WHOLE, counted "not found"), and a block-coverage count. Not recommended.

## 4. The OFF path
xmem.rs:605 off: one call, three loads (the live switch, CARD_ACTIVE_N, CARD_FAULTED_N), return; then exactly the base's lines. Byte-identical but for the loads: YES (read). Others re-read: ask paths, `writes_with`, `nothing_new`, drain, handler, landing, `card_note_left_out`, slot_for, submitting(): loads only, no off behaviour changed by round 3. After on -> off: BLACKLIST, candidates wiped; LANDED kept; CARD_TOTALS kept (counts only). Test storms are cfg(test).

## 5. Can a run that found nothing look like "zero counted"?
Not if nothing was armed, guarded or audited, or if a plant was lost, or a class was on: all VOID. Yes in these ways (AUDIT=8): (a) **coverage is not measured**: `audited == 0` is the whole test. One audited span passes, however much of the guarded memory was never audited; (b) plants land only in spans that are about to have their turn, so found = planted says nothing of the rest; (c) `gone` without limit (P2-6); (d) losses in blocks freed before (P2-1); (e) no OFF line at all (stop, crash, arms = 0): the frame lines still say lost_guards=0. Only the exp notes call that VOID. (f) `missed_writes` counts only where GUARDED still stands at step 0; a block opened in between is then left to the opener's census (with AUDIT that covers it).
With F3 (AUDIT=1 + own page) (a) (b) (d) go; (c) changes shape; (e) stays a reading rule. Still blind by design: `asked` / `nothing_new` alone, kernel writers we do not hook, Q9.

## 6. Unbounded waits left

| Wait | Trigger | Who waits, what it means |
|---|---|---|
| Handler, ARMING (3751) | a title store while our asker arms that block | the title thread, for our asker's two system calls; asker preempted or of low priority (asking on a title's thread) = no bound. WT-A1 says "no fault, no wait for any GPU activity": a host wait, not a GPU one, but by our stricter reading BENT. P2-9 makes it longer |
| `card_unarm_block` ARMING (4020) | writing, landing, kernel read, free, off | the caller, as above |
| UNARM_ABORT, UNARM_SWITCH_OFF, OPENING (4013) | DISTURBED abort, step 0, class refusal, live off | our submit / refresh thread **with ASKING held**: every submission. **P1-2** |
| UNARM_INVALIDATE, OPENING | free, remap, unmap, alloc, own, lazy slot, `card_note_left_out` | the title thread in its free (not a store: WT-A1 not touched), behind an idle faulter (about 4 s class) |
| `card_wait_takers` (3986) | a free while a taker is at work (or another block of the same hash) | the title thread in its free; a taker can be a title thread of idle priority in the handler |
| CARD_DRAIN_LOCK (3812, 4189) | a free with a pending record; every ask with a record | short holders, a mutex |
| VirtualProtect, process memory lock | any | cannot be avoided |

Bounded now: both handler OPENING waits, writing / landing / kernel OPENING waits.

## 7. Q9, exactly what the user accepts
"Declared writes only" is **not a setting**: nothing makes the title declare its card writes, and the compare never sees the others. So the user accepts, on a copied save:
1. After any title store into a guarded (card-owned, quiet) 64 KiB block, all sixteen 4 KiB parts of it are taken from title memory and put over the card's plain copy; the title wrote one of them. The base does that for the stored 4 KiB only; view guards do it at 64 KiB already.
2. If a shader wrote another of those parts through a view nobody declared (so no copy-back, no pending write), its bytes are replaced by older title bytes until a shader writes them again. LD-A1 broken for those bytes. Shape: one stale pose, instance list, argument set; which: GUESS.
3. It is not counted, has no log line, and the audit's zero says nothing of it. The picture is the only witness; and the state can persist: a later shader can read the stale bytes and write declared output that is copied back and saved. Hence copied save only, no use as evidence of correctness.
4. The same without any title store: a lost-guard note, a takeover (P2-7), today's plant (4 KiB).
Cheaper than accepting: note the faulted 4 KiB part only (the siblings' stores set their own watch bits and the block is asked from then on, review 1's argument; the WHOLE hardening serves only the interval under a standing ask). Not proposed for this run: design and refute first. At least count parts noted WHOLE whose watch bit was clear at the next ask (an upper bound).

## 8. Contracts

| Rule | Verdict |
|---|---|
| CP-A25 (written before the submit call = read by it; only held-back execution reads later) | KEPT by takeover (P0-1, P1-a closed by reading). BROKEN on purpose by the plant at AUDIT > 1, without bound (P1-3). BROKEN at a lost guard (unchanged; WT-A26), and for microseconds in a told commit (P2-3) |
| LD-A1 (bytes not stored keep what they had) | BROKEN for undeclared card writes, 64 KiB (Q9, open), and 4 KiB per plant. KEPT for declared, pending, landed; classes off for the whole run only |
| LD-A11 / MEM-A26 (CPU reads of write-combined memory work) | KEPT: reads never fault; PAGE_READWRITE private memory only (WC refused at the arm) |
| MEM-A33 | SILENT: split read-only regions in a title query, unchanged |
| WT-A1 (title may write committed memory, no fault, no wait for GPU activity) | BENT by any handled fault (inherited, not stated, as the rule's own note says). BROKEN by P1-1 (an access violation delivered). ARMING wait: host wait, SILENT in the text, our stricter reading bends it |
| WT-A20 (kernel / DirectStorage writes land, no fault) | KEPT for hooked readers; BROKEN by P1-1 and for unhooked ones, uncounted |
| WT-A26 (title's own protection, handlers) | SILENT; counted with AUDIT, not at a free (P2-1) |

## 9. Tried and could not break
Opener and taker orders with each of the two having GUARDED; two takers; taker against armer (both Dekker orders); taker against free, remap, 32-bit free; taker against an opener with NOACCESS found underneath; two faulters and a plant; TAKEN cleared while an old opener is on the block (arm refuses on OPENING); handler heap / lock use in the takeover; false lost_guards from the non-reset ask, locked buffers, our landings; counts lost at live on / off (swap, totals); span cell left over from a refused audit (take() clears it); planted byte against a racing title store (a locked add of 0 keeps the value).

## 10. Conditions for the audit run (after F1-F3)
AUDIT=1 and the own-page control; N > 1 refused. Read-only exe copy fresh, recorder on, copied save only, never the user's save. Plain copy-all: unified_back, wc_no_back, attr_skip 0 at launch and in every phase (my-settings.txt sets them); FILL_TITLE unset; no rt, fastcopy, ondemand, READER_PROBE; GUARD_TELLS 1; env.txt read after launch. 240 s on (shop, walk, drive, interior, a new area, one load), 20 s off. Judge: OFF line present; armed > 0, guarded_mib(most) > 0, audited_mib per frame near the on-phase guarded_mib, own page found = planted >= 10, class = 0, takeovers listed, lost_guards = missed_writes = 0 in every line. STOP list as in the exp file. A zero is no evidence on Q9, on unhooked kernel writers, or on other scenes. CHECK line (tools/check.py) first: there is none for bee0361ea yet. The exp notes must be changed ("longer only if it is not asked at all" is wrong).
If the user wants it today without code: only AUDIT=1 on bee0361ea, and then a LOSS is a loss but a zero is VOID (no in-run control).

## Sources
- Contracts (rows read in full in docs/contracts): CP-A25, LD-A1, LD-A11, LD-A15, MEM-A26, MEM-A33, WT-A1, WT-A19, WT-A20, WT-A26. WT-A1 and MEM-A26 confirmed: WT-A1 speaks of GPU activity and marks "never faults" as inherited; MEM-A26 gives no freedom on reads.
- Code graph: explain of ask_once, writes_with, title_memory_freed, ask_early, nothing_new, kernel_written (callers: submit and settle_stale ask; writes_with from shadow take, ask_early); one query. Snapshot predates the branch; lines checked in the worktree.
- Kit graph: one query; the VirtualAlloc / VirtualFree page (system-memory-working) as before; nothing found about re-commit or protection of GPU-read memory: agrees with WT-A26 SILENT. Pages not opened, nothing copied.
- Exa: Microsoft GetWriteWatch, VirtualAlloc, VirtualProtect (first page's old protection; a commit over committed pages does not fail, protection not said); Wine MR 7871 tests (written bits stay over VirtualProtect, a decommit can drop some); scheduler texts (starved ready thread boosted after about 3 s).
- Notes graph: not available to this agent. WORKBOARD grepped for skip card (non-recursive); tools-ab exp file read.

## Not checked
Nothing compiled or run; R1, R2 are PREDICTED; the fixer's red runs and "42/0" not repeated, no CHECK line for bee0361ea; title priorities (which thread asks under ARMING) not traced to the HLE; texture path under WHOLE; other modules' vectored handlers; the friend's later commits. PROJECT.md and the handoff not read (the brief's list was).
