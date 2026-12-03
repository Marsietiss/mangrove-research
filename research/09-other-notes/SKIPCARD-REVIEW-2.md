# SKIPCARD-REVIEW-2: second independent review of max/skip-card, HEAD 8b7c0688e (base 4d97b1b0d)

2026-12-01, Opus, neither the author nor reviewer 1. Code read in build-skipcard; nothing edited, no cargo (MAX's word: gate until about 15:09), no game. One short Windows probe outside the tree (python, 64 KiB of its own memory: "MEASURED" below). credit lxcky77; the friend's numbers stay here.

**VERDICT: FIX FIRST.** One P0 (made by the F2 fix), six P1. All fixes together are about 80 lines (GUESS), no redesign. The P0 needs a takeover, so it is rare; but as it stands the AUDIT run would not answer its question either (P1-c, d, e): a zero there proves next to nothing.

Labels: CODE (read; the default), MEASURED (my probe), EXA, BOARD, GUESS, PREDICTED (a control not run).

## 1. The old findings: really fixed?

| Review 1 | Fixed? | Where / why |
|---|---|---|
| F1(i) census in restore | HALF | watch.rs:3195-3213 looks at `old` only = the first page's protection (EXA, MEASURED): P1-c. Counted at live off but never printed, then thrown away: P1-d. Addresses go into the counter line, no log line of its own. Control (`OFF_LOST_GUARD`) is real but plants only a whole-block VirtualProtect |
| F1(ii) audit | HALF | punch 3151-3158, writes_with 1584-1609, count 3935. Noting as usual is right; the control is real by reading (N=0 and OFF_AUDIT both lose the store). Only N=1 is tested; N=8 has no guarantee: P1-e |
| F2 freeze | HALF | `card_unarm_block` 3477-3527 bounded for writing / landing / kernel. The fault handler's own waits are not (3305, 3315, 3333): P1-b. The takeover opens P0-1, P1-a, P1-f. The control is real but fakes the opener AFTER it took GUARDED, the only safe moment |
| F3 helper class | YES (by reading) | submitwait.rs in_submission, class(); the test has an off control (it copies the wrap by hand, it does not call `wide_with`) |
| F4 times, EST label | YES | format_skip_card_line 2706-2778; P2-6 on the words |
| P1-4 class | YES for arming; a live flip has a window | `card_class_refusal` 2329; host.rs 9513 / 10019 (moved below the `continue`s). The predicate on the real switches is not asserted (the author says so) |
| P2-1 kernel_enter | MOSTLY | pushes once EVER is set; a launch with the switch on does not set it: new P2-1 |
| P2-2 LANDED | YES | 3621-3640; question 5 |
| P2-3 first line | YES, and it eats the census | P1-d |
| P2-4, P2-5, P2-8 | not changed | P2-4 / P2-5 as before; P2-8 is now timed (refused_ns), not cheaper |
| P2-6 ALLOC_32BIT | YES, but changes the OFF path | xmem.rs:605, new P2-2 |
| P2-7 order ARMING first | YES | 3264 |
| Race test wanted | YES, thin | `stores_racing_arms_reach_the_next_ask`: its control rests on the planted store (certain, and said so). Writers run on threads without the test's thread-local cool-down override, so each fault cools its block 60 rounds: few raced arms, not "again and again" |
| Kernel ask alone | YES | `skip_card_the_kernel_ask_alone_finds_a_faulted_store`: the control consumes the bit, so it can fail |

## 2. New findings

**P0-1 Takeover leaves a block writable and still GUARDED (CP-A25 broken).** `card_unarm_block`, branch `!card_claim_opening` -> `wait_opening` (3508-3512), against 3312-3327.
Sequence: title thread O (idle priority) faults; `card_claim_opening_existing` succeeds; O loses its processor before `card_take_guarded` (the same window exists in every unarmer). W (`writing`, landing or kernel_writing) sees GUARDED, its claim fails, it waits 100 us, makes the block RW and returns. State: RW, GUARDED=1, OPENING=1, no record. Title thread T stores: no fault, no record. Submit: `punch_card_guarded` / `card_all_guarded` / `nothing_new` read GUARDED and answer "clean": T's bytes miss that submission and every one until O runs again (4.2 s seen in run 225603). The comment "it has taken GUARDED (or is about to)" names the hole. Window = a few instructions, so rare; silent unless an audit meets it.
Smallest fix (about 6 lines): the taker does what the opener would, in its order: `card_take_guarded(block)`, cool-down, `card_record_fault_lockfree(block, WHOLE)`, then RW. O's failed `take_guarded` already releases and loops (3323); then "not ours", and the outer handler retries because the page is writable.

**P1-a A late taker opens a block armed again.** W times out, and is descheduled before its VirtualProtect; O opens and releases; the cool-down ends (4 frames after a `writing` opener, 60 after a fault); the block is armed; W now makes it RW: GUARDED + RW, stores silent. (W inside `kernel_writing` is safe: its range is in CARD_KERNEL.) Same for a free: `card_memory_invalidated` waits for OPENING, not for W, so W's protect can land on the next memory there.
Fix: a `CARD_TAKEOVERS` count: W adds 1 (SeqCst), looks at OPENING again (clear: round the loop), protects, subtracts. The armer's re-check after ARMING refuses while it is not 0; invalidation waits for 0.

**P1-b The freeze is still open in the handler (WT-A1).** A second title thread that faults on the block waits for OPENING (3315, 3333) or ARMING (3305) without bound; `yield_now` gives nothing to an idle thread elsewhere. The title's main thread can hang behind an idle worker as before F2. Also unbounded: `card_note_left_out` (UNARM_INVALIDATE), the class refusal and live off.
Fix: `card_wait_bit_for` plus the fixed takeover in the two OPENING waits. (ARMING is held by our own asker: leave, say so.)

**P1-c The census cannot see a partial loss (MEASURED).** Block made read-only, then `VirtualAlloc(MEM_COMMIT, PAGE_READWRITE)` over its page 5 alone: page 5 became writable, the rest stayed read-only, a store to page 5 raised nothing (its watch bit was set); our restore then got old = PAGE_READONLY: lost_guards stays 0. (A whole-block re-commit: old = PAGE_READWRITE, counted.) So the plain-commit hole is real on this Windows; commits go by 4 KiB, so partial is a likely shape. Also uncounted: a partial loss followed by a fault or a landing in the block before an audit meets it (GUARDED is gone when the kernel finds the bit).
Fix: with `census` and on the fault path, VirtualQuery before the protect; region shorter than 64 KiB or protection not READONLY = lost (about 1 us, GUESS; may be on only with AUDIT).

**P1-d The live-off census is never shown.** `skip_card_line` (2780) is None while off; `skip_card_set(true)` (2272) calls `SKIP_CARD.take()` first and drops it. So every guard found lost at live off, what review 1 called a free census, is counted and discarded, in every ABAB; and setting "on" in a launch-on run (the audit experiment's one phase does this) drops what the load counted since the last line.
Fix: log lost_guards / missed_writes / addresses at the end of `skip_card_set(false)` and keep them out of the reset.

**P1-e No guaranteed detection, no positive control in the run** (questions 3 and 7). Fix: (1) due = `(first + frame) % N == 0` instead of one global tick: a span asked every frame is audited within N frames; (2) count `audits` and audited MiB after the kernel answered, not before (a refused span is counted and then split unaudited); (3) a planted control: every 10 s our own code makes one guarded block READWRITE without telling and does `fetch_add(0)` on a byte of it (value kept, watch bit set); print `planted=` and `found=`. Without found == planted the zero is void.

**P1-f False lost_guards.** O = a census opener (`writing`, landing) descheduled after taking GUARDED, before its protect; W takes over (RW); O's protect returns old = READWRITE: counted as a lost guard, the STOP rule trips. The test uses a fake faulting opener only. Fix: the taker sets a mark for the block; the opener's census skips it.

P2:
1. EVER is not set by a launch with the switch on: launch on, off, on again: a read entered in the off phase and longer than the 4-frame hold can meet a guard (error 998; the title retries for ever). Fix: set EVER in the arm as well, or always push.
2. xmem.rs:605 calls `title_memory_freed` with the switch OFF too (remap_invalidate, tile lists, views, guards): probably right, but off is no longer the base path. Gate it or call it a separate fix.
3. Class refusal reaches CARD_DRAIN_LOCK while ASKING is held (via `card_memory_invalidated_with`): against the file's own rule ("never nested under ASKING"). No cycle found (a drain holder takes CARD_META_PIECES and JOURNAL, not ASKING). Fix the text or defer.
4. `plant_title_reprotect` says it stands for a VirtualAlloc commit; it only calls VirtualProtect.
5. If the title protected page N > 0 itself (no-access, read-only), `old` is page 0's and page N silently becomes READWRITE at our restore. WT-A26, SILENT; present before the fixes.
6. "MEASURED ... cost_ms_per_frame" sums several threads and faults' waits: thread time, not frame time; it leaves out the punching itself and the 64 KiB re-sends. "EST net_ms_per_frame" subtracts it from an estimate: rename `EST thread-ms`.
7. BLACKLIST ("refused for good") is wiped by live off and by a class refusal.

## 3. The questions
1. **Same-value store.** Fault and watch bit do not depend on the value: the punched path keeps it as the base does. What the base loses (byte compare in `merge_under_writes` while the card's write is pending; `VICTORY_SEND_CHANGED`) is unchanged. Arm refused in flight: DISTURBED / drain, not lost. Kernel: ReadFile, fread, DirectStorage address destinations hooked; recv / WinHttp / CRT streams into a guarded block still fail in the title's face, named by one log line, counted nowhere. ALLOC_32BIT free and the title's VirtualFree hooked; the hooks run before the free. Commit over a guard: lost (P1-c, MEASURED). Overlapped read after the call returned: as today.
2. **Takeover.** Open but unnoted: yes, P0-1. Guarded but writable: P0-1, P1-a. Guarded but unrecorded: covered as soon as GUARDED is clear (the kernel ask finds the bit). Protected twice: two takers or a taker and the opener both set RW: idempotent, harmless, but for P1-f. If O sits inside VirtualProtect with the process's memory lock, the taker's own protect waits there too; Windows boosts owners of such locks (EXA: AutoBoost), our user-mode bits get no such help.
3. **AUDIT=8.** Guaranteed per punched span: nothing. One global counter over a repeating list: if the punched spans of a frame number a multiple of 8, the same ones are audited for ever, and a divisor (4, 2) leaves some out (that it happens = GUESS; nothing forbids it). In its favour: a set bit stays until an ask resets it, so a later audit still finds it, unless the block was opened first (then uncounted). The audit opens nothing unless it found a dirty page; it resets bits, but the caller notes them, so nothing the title relies on is lost. A write it finds was already late for its submission.
4. **Class flip.** Guards from before stand until the next kernel ask (a wholly guarded range asks nothing, and the ask's own punching comes before the refusal); until then a store still notes WHOLE. After it all are opened, candidates wiped. Class off again: bytes left on the card stay out of title memory, and a later flag of the block arms over them: "no class on at any time in the run" must stay a run condition. Switch turned on mid-landing: safe; landing stamps LANDED whether on or off, candidates come only from compares made while on, the hold is at least 4 frames even with quiet 0.
5. **LANDED kept.** Cannot hide a store: it only keeps a block from arming (4 frames) and spares a cool-down (3 frames); no note depends on it. A stale stamp on a new allocation (frees while off do not wipe it) is too old by the time arming starts (NOT_BEFORE). `landed_lately` is then as in the base.
6. **Locks.** One new nesting (P2-3), no cycle found. Handler: no lock, no heap; another thread's store during its VirtualProtect waits on OPENING without bound (P1-b). Landing, unarm, drain: no lock of this code held inside the waits I followed, except ASKING in the class refusal; the relay's line lock around `card_note_left_out` was not traced.
7. **exp-skipcard-audit.** A zero answers almost nothing: no plant, no off phase (so standing guards are never opened and looked at; P1-d would hide it anyway), the phase's "set 1" drops the load's counts. It also reads zero if nothing was armed: require guarded_mib > 0, armed > 0, `refused: class=0`, audited MiB > 0, planted == found. Add a 20 s off phase at the end and leave the first "set 1" out.
8. **EST.** Labelled in the line, the code and the exp notes; cannot be quoted as measured by mistake, except P2-6's "cost_ms_per_frame".
9. **64 KiB re-send.** The mechanism is right: without `VICTORY_SEND_CHANGED` / `changes_only`, `copy_stale` -> `take_now` -> `copy` sends all 16 parts (`land_echo` spares only parts a landing was noted in). What breaks: after a title store anywhere in the block, a draw or dispatch that reads, from a plain card copy, another part of it that a shader wrote through a view nobody declared: it gets the title's old bytes until a shader writes again (shape: one stale pose, instance list or argument set; which = GUESS). The base does the same inside the stored 4 KiB; view memory's guards already do it at 64 KiB (`guard` pages are noted WHOLE). Not broken: changes-only copies, parts under `pending`, declared and landed parts. The handler comment is right on the mechanism and incomplete: it leaves out the immune copies, the flip window (question 4) and bytes left by an earlier class phase; "the run conditions keep the compare on declared writes only" is no safeguard (the compare never looks at an undeclared write under any condition). Textures under a WHOLE note not traced. Open and uncounted; `host::upcheck` looks like an existing instrument for it (not checked).

## 4. Contracts
| Rule | Verdict |
|---|---|
| CP-A25 | BROKEN by P0-1 and P1-a (sequences above), and at a lost guard (possible: MEASURED; whether the title does it is unknown, BOARD 0 in 183 s, one scene); else KEPT (record + watch bit) |
| LD-A1 | BROKEN for undeclared card writes, from 4 KiB (base) to 64 KiB; KEPT for declared and landed ones; with classes KEPT only if off for the whole run. A byte both sides write: LD-A15 SILENT |
| LD-A11 / MEM-A26 | KEPT: reads never fault, what is landed does not change |
| MEM-A33 | SILENT (a query shows split read-only regions); as before |
| WT-A1 | Bent by any fault ("never faults" is inherited, not stated); BROKEN by the unbounded wait of a second faulter (P1-b) |
| WT-A20 | KEPT for hooked readers; BROKEN for unhooked ones into a guarded block (they fail), uncounted |
| WT-A26 | SILENT. Counting is the right answer; the count misses a partial loss (P1-c) and is not printed (P1-d) |

## 5. Tried, could not break
Store between protect and drain; fault at ARMING -> GUARDED; two takers; taker and faulter once GUARDED is taken; free during OPENING (opener side); drain against `nothing_new` (N stays up until the notes are in); records dropped at live off or class refusal (the bit still finds the store; MEASURED: protect and partial re-commit leave the watch bit in place, and protecting alone sets none); underflow of FAULTED_N / ACTIVE_N; an arm by a thread past the switch look after off (the ask path ignores it while off); the kernel window against the armer; class() and Instant in the handler; stale LANDED.

## 6. Controls for MAX (next free slot; not run)
C1 (P0-1): the takeover test WITHOUT its `card_take_guarded(b0)` line; after `writing` returns, with the opener still held, store a byte, `ask_once_end`, `ask_once`, `writes`: the block must be told. PREDICTED to fail on 8b7c0688e.
C2 (P1-c): arm, `VirtualAlloc(base + 5 * 4096, 4096, MEM_COMMIT, PAGE_READWRITE)`, store there, `writing(base, 64)`: lost_guards must be 1. PREDICTED 0.
C3 (P1-d): arm, plant, `skip_card_set(false)`, `skip_card_set(true)`: the loss must be in a line or log. PREDICTED absent.
Existing tests, ten times: `python -I tools\lock.py run --kind test --owner skiprev2 -- cargo test -p victory-gpu -j 8 skip_card -- --test-threads=1`, and the same with `stores_racing`.

## Sources
- Code graph: explain of landing (from piece_at, put_changed), kernel_written (from writes_with, ask_rest, ask_run), title_memory_freed, copy_stale; one query. It predates the branch: lines checked in the worktree.
- Contracts CP, LD, MEM, WT: the rows above, by text. Kit graph: one query (truncated); allocation and memory-manager page titles only, nothing seen about a title protecting or re-committing memory the GPU reads (agrees with WT-A26 SILENT). Pages not opened, nothing copied.
- Exa: VirtualProtect returns the first page's old protection (Microsoft); committing committed pages does not fail, whether it changes protection is not said and a forum thread disagrees with itself (hence the probe); GetWriteWatch with RESET avoids the gap of a separate reset (Microsoft); write-watch internals (gsuberland); AutoBoost (Microsoft).
- Probe (python ctypes, this PC, Windows 26200, one run): P1-c's numbers.
- Notes graph: its tool is not available to this agent, not used. WORKBOARD grepped for skip card.

## Not checked
Nothing compiled or run; whether each control fails without its hook is by reading; C1-C3 are predictions. Relay locks around `card_note_left_out`; the texture path under WHOLE notes; other modules' vectored handlers; the title's locks around title_memory_*; whether the title ever re-commits or re-protects a card block (needs the run); the author's check.py line not repeated; non-x86 ordering; the friend's later commits. PROJECT.md and the handoff were not read in full (the brief's list was).
