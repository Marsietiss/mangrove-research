# ASK-LARP-1: where our asking, 'lock' and 'sweep' go against Larp, and the fix for the 'lock' (Opus 5.5, acct 2, 2026-12-08 00:3x-; no game launched)

Branch `max/ask-larp` from integration 422eab4f8 (the 00:28 train: stretch3 + copy-regress), worktree `W\build-ask-larp`. Labels: MEASURED (a log line, named), CODE (file:line at the branch), TEST (a test run through tools\lock), GUESS.
Run read: `R\bvh-runs\20261207-235955-mangrove-series-x-play` (larpmem2), 88 in-world 'preparing split' lines (preparing > 10 ms, >= 5 submissions), 72 windows from 22:00:50 for the per-population lines. Parsers: `scratchpad\split.py`, `scratchpad\pops.py` (session 9a9962e1).
Sources: graphify-notes (asked: Larp write watch / LARP-FORKS-SCOUT-1 S2-A / WRITER-HOOKS), graphify-code (asked: write-watch callers; the snapshot predates larp_pieces' read log, so those lines were read in the worktree). Larp donor `W\ref\larp-scout-20261207` a8d0dee: `crates/larp-gpu/src/watch.rs` 1-120, 370-480, `host.rs` 810 (`sweep`); Larp's own log `W\ref\larp-run\logs\max-ref.log.err` (frame line, shadow census). Kit: not opened (host bookkeeping only; no title-visible rule changes, see Contract). Exa: not used. ASK_FAST (find-only GetWriteWatch, reset behind) already exists in our watch and was measured as a loss (+~3 ms, ASK-STAGE-1 S3), and Larp calls GetWriteWatch with the reset flag the same way (`watch.rs:370-382, 436-482`). So the kernel call's cost was not the open question.

## 0. Answer in short
- **'lock' beside the preparing is NOT the submission lock.** It is Larp pieces' send ahead of the lists (`larp_pieces::card::send`, host.rs:13413, inside `Lap::begin`..`beside::LOCK`). MEASURED: 'lock' equals the pieces line's `own cost: send` plus 0.05-0.2 ms in 47 of 68 windows from 22:00:50, within 2 ms in 63; 'lock' is never below the send (min +0.05, max +5.3 ms: the submission lock's own wait). Of the send, `asked ranges` is 15.95 ms median (p90 22.95 ms; 101 ms in one window, 22:01:55).
- **Why: a leak (CODE).** `HostList::larp_asked` gives every range in the list's `ReadLog` (ONE-OWNER-PIECES-1). The log's doc says it is "kept until the list is reset (the list's `Deferred` is made anew then)", but a list's only reset (host.rs:14956) empties the `Deferred` in place (`clear_keep_capacity`, host.rs:4508), and `larp_read` is not emptied there. A reused list keeps every range it ever read.
  - MEASURED: `asked ranges` per frame grows from 231,566 (22:00:50) to 1,032,076 (22:01:52), median 794,471. The lists read ~12,900 slot ranges a frame (`refresh steps removed 12901.7/frame`).
  - Over the same minute, 'lock' grows from 7.8 to 22-31 ms.
- **Larp has neither the log nor its cost**: a buffer of pieces is only held by the list (`shadow.rs` `owned_use`), and its send asks the lists nothing.
- **Fix**: `VICTORY_LARP_READ_RESET=1` (live `larp_read_reset`) empties the log at the list's reset, as the steps are. Section 2.
- **'sweep' (median 1.29 ms; the brief's 12.54 ms is ONE window, 22:01:59)**: the stage also holds the twin order, the heap reads, the heaps' records begun and the card-steps list. Its `sweep()` runs once a second (host.rs:685-697). Larp has the same once-a-second `sweep()` (larp host.rs:810). Not a Larp gap. No port.
- **'ask' (median 5.22 ms; kernel 195 calls 4.28 ms on the submitting thread, 608 calls 18.66 ms on others)**: Larp's watch is the same design (journal, 64 KiB unit, one asking per submission joined under 8 MiB). Larp asks less because fewer of its host copies are refreshed at all, not because it learns of writes differently. Larp's census has `windows of title memory outside buffers 0 alive` and its streamed geometry is in pieces. The populations, how each would go Larp's way, and who owns each: table 1.

## 1. Population table (MEASURED medians of 72 windows from 22:00:50, run 235955; ms are a frame's)
| population | how we learn of writes now | how Larp does | ms a frame now (MEASURED, line) | route to port, status |
|---|---|---|---|---|
| **pieces' read log at the send ('lock')** | not a write question: every range the list ever read at numbers, gathered and sorted to choose which demoted pieces go up again | no log: the list holds the buffer of pieces; no resend gate | send 18.20 (asked ranges 15.95, 794k ranges) on the SUBMITTING thread (larp pieces line `own cost: send`, `send split ... asked ranges`) | **PORTED here**: `VICTORY_LARP_READ_RESET=1`, the log ends at the list's reset. Built, tested, queued |
| submission's one asking (the 'ask' stage) | `watch::ask_once` over the hulls of every list's refreshes, joined under 8 MiB, GetWriteWatch with reset | the same (`watch.rs` `ask_ahead` / `ask_once`, 64 KiB, 8 MiB gap) | ask 5.22; kernel_asks 195 calls 4.28 ms submitting (preparing split) | no other mechanism to port: it shrinks with the populations below. ASK_SPLIT / ASK_FAST / WATCH_BOUND were judged: no gain or a loss (ASK-STAGE-1 S3) |
| pager windows (the +0x18 window copies of streamed buffers) | write watch per refresh; P5 `FINALS_PARTLY=1` asked per gap past the cap | none: `windows of title memory outside buffers 0` (Larp log); streamed geometry is pieces at +0x38, nothing refreshes the window | candidates 648.6; gaps past the cap asked 507.2 at 11.94 ms; whole takes 17.60 ms (pager windows line; all threads) | COPY-REGRESS-1 `FINALS_PARTLY=journal` (in 422eab4f8, run larpmem3 next). Taking windows off the refresh entirely (Larp's model) = STRETCH-3 / STRETCH-PIECES-1's two-owner question (who still binds +0x18). Not this task's: U_Lim until larpmem3's window counts |
| uploaded class: copies no object holds (window + two-sided) | write watch (old path) | `bufobj` uploaded: take whole at a write lock's generation, no asking; borrowed buffers join the class | refused `no object of the class holds the range` 1,181.5 at 32.54 ms old path (uploaded line; all threads) | COPY-REGRESS-1 `UPLOADED_BORROWED=1` + `UPLOADED_TAKE=journal` (in 422eab4f8, larpmem3). 235955: 24.9 of 26 creations a frame were borrowed |
| two-sided card copies | write watch | (pieces / wcheap own most; the rest asks as ours) | 535.9 refreshes a frame (uploaded line candidates) | part of the row above; nothing new |
| textures | write watch + guards per refresh | the same watch (Larp has no texture events either; GUESS from its tree: `texheap` only) | 8.10 ms refreshes, 4.25 asking; 277 refreshes, 231.8 would be taken off (texture events line, `VICTORY_TEX_EVENTS=count`) | existing `VICTORY_TEX_EVENTS=1`, held at count by ONE-OWNER-REVIEW-2 F-T1 (not fixed). Not this task's; blocker named |
| descriptor records mirror (heap-sync thread) | GetWriteWatch over the descriptor heaps (~1 GiB asked) | written-descriptor hooks: `descriptor.rs:217 mirror_now` from its title hooks, no asking | 2.18 ms asking (descriptor records line; another thread) | our port is `VICTORY_HEAP_HOOKS=take`, parked by the user (picture, TAKE-REVIEW-1). Blocker: the user's decision |
| heap twin parts a+b (11 MB descriptors) | twin sync asks the kernel | the same: parts a+b stay on the old path in Larp too (LARP-MEM-1 row HEAPFEED_FROM) | 33.3 askings 1.36 ms (heap twin line) | none: same as Larp |
| heap twin part c (174 MB, the heap's title buffer) | announcements (heapfeed=1) | the same (heapfeed) | 0 askings; the feed itself: into the twin 6.46 ms, the feed's lock held 22.25 ms on the TITLE threads (heapfeed line) | already Larp's. The 22 ms of lock hold is on title threads, not the submitting thread (coincidence with 'lock' only in size). Open: not this task |
| 'sweep' stage | - | Larp `sweep()` once a second, same | 1.29 (p90 1.71) beside the preparing | none (same as Larp) |

Not attributed by any line: the 608 kernel calls a frame on other threads (18.66 ms) split by caller. `VICTORY_WATCH_CENSUS` was not on in 235955. The rows above name 1.36 (twin) + 2.18 (descriptors, partly not kernel) + part of 4.25 (textures) + part of 11.94 (window gaps) + part of 32.54 (uploaded old path). U_Lim: one run with `VICTORY_WATCH_CENSUS=1` gives the split by caller.

## 2. The fix: `VICTORY_LARP_READ_RESET` (live `larp_read_reset`; `0` default / `count` / `1`)
CODE:
- `crates/victory-gpu/src/larp_pieces/readreset.rs` (new): the switch, the counters, the line and the count observer.
- `larp_pieces.rs` `ReadLog`:
  - a second field, where the ranges since the last reset begin (used by `count` only);
  - `at_reset`;
  - `asked` hands the fresh part to the observer under `count`;
  - `note` never joins a new read into a range from before a reset (only possible after the switch left 0).
- `host.rs` `Deferred::clear_keep_capacity` calls `self.larp_read.at_reset()` (the one reset of a list's `Deferred`).
- `larp_pieces/card.rs` `send_inner`: `readreset::judge` after the merge (`count` only).
- `larp_pieces/core.rs` `Core::resend_met`.
- `host.rs` prints the line after the larp pieces line.

Values:
- `0`: as before. One load at a reset; the log outlives it; nothing counted, no line.
- `count`: as before, and counted: the ranges a reset would drop; at each send with a demoted piece waiting, the demoted pieces that ONLY ranges from before a list's reset ask for (= the resends `1` would not make).
- `1`: the log is emptied at the list's reset.

Why `1` loses no title write (CODE). The log only decides which demoted pieces go up again before a submission (`Core::take_with`): those the submission's lists read.
- A list's commands after its reset are recorded after it.
- Every read they make at numbers is noted after it: `larp_slot_read`, from `Shadow::refresh` while the list records. The refresh steps at numbers that `larp_asked` also gives are emptied at the same reset (`copies.clear()`).
- So a range from before the reset is read by no command submitted after it.
- `count`'s `asked ONLY by ranges from before a reset` counts exactly the resends that this argument says are not needed. It is the "would have been missed" line asked for before the live mode. A resend it counts is one that only a dead recording asked for.
- The live correctness observers stay as they are: the pieces line's `write watch (tracked): ... WRONG`, `CHANGED unannounced`, the probe.

Admission line (once a second, `victory_gpu::host`, only once the switch has left 0):
`larp read log at list resets (ASK-LARP-1, VICTORY_LARP_READ_RESET=..) per frame: RESETS r = empty log e + EMPTIED (1) x + kept: switch at 0 k0, count kc + unaccounted 0 (must be 0)[ (NOT EXERCISED: no list was reset in this window)]; ranges dropped d, would be dropped (count) w[; count: sends looked at s, ranges given g of them from before a list's reset c; demoted pieces the ranges since the reset ask for f (positive control: must be > 0 while pieces are demoted), asked ONLY by ranges from before a reset (resends 1 would not make) o]`

## 3. Tests (TEST, through tools\lock, module only, --test-threads=1)
Commit **62b5995dc** on `max/ask-larp`. It merges clean onto integration 422eab4f8 (`git merge-tree`).
- Run 1, `cargo test -p victory-gpu --lib -- --test-threads=1 ask_larp larp_pieces`: **52 passed, 0 failed** (`W\logs\ask-larp-test1.log`). These are the 6 new tests plus all 46 existing larp_pieces tests (stretch3, larp_send, larp_stall, one_owner_pieces). No compiler warning comes from the new lines.
- Must-fail run, `ASK_LARP_MUSTFAIL=1` (each fix test runs with the switch at its old value 0; `W\logs\ask-larp-mustfail.log`): **2 FAILED, 4 ok, exit 101**.
  - `host::ask_larp_tests::ask_larp_the_lists_reset_ends_its_read_log` fails at host.rs:24778. This is the reset site itself: `Deferred::clear_keep_capacity` with a read in the log, then a new read. With 0 the send still gets the read from before the reset.
  - `readreset::tests::ask_larp_a_reset_empties_the_read_log_so_the_send_gathers_only_new_reads` fails at readreset.rs:276. A list is recorded 100 times; with 0 the send gets 100 ranges instead of 1 (the run's growth in small).
  - The 4 that must pass in both modes do: `switch_at_0_keeps_the_old_log_and_counts_nothing` (0 is the old path, no line), `count_tells_resends_only_old_ranges_ask_for_and_its_control_fires` (the "would not be sent" observer fires, and its positive control fires), `the_line_accounts_for_every_reset` (unaccounted 0; NOT EXERCISED when no reset), `the_switch_is_off_by_default_and_strict`.
- Not tested: `card::send_inner` calling `judge` (needs a D3D12 device). Its proof is the run line `sends looked at` > 0 under `count`.

## 4. For MAX: the lines that show it engaged
Profile: larpmem3 (COPY-REGRESS-1 sec. 4) + `VICTORY_LARP_READ_RESET=1`. The switch is live: a phase `larp_read_reset` `count` then `1` in the same launch also works. Read:
- `larp read log at list resets (ASK-LARP-1, VICTORY_LARP_READ_RESET=1)`:
  - `EMPTIED (1)` > 0 and `unaccounted 0`;
  - `ranges dropped` > 0 (= engaged). `NOT EXERCISED` = no list reset in the window.
- larp pieces line:
  - `asked ranges` from ~800k down to the ~13-25k a frame the lists read (GUESS: slot reads 12.9k + refresh steps at numbers);
  - `send split ... asked ranges` from 15.95 to under ~1.5 ms (GUESS);
  - `own cost: send` from 18.2 to ~2.5-4 ms (GUESS);
  - `resent` falls (stale ranges no longer resend pieces).
- preparing split: `beside the preparing ... lock` from 15.5 (median; 22-32 late in 235955) to ~2.5-4 (GUESS), and `Host::submit in all` down by the same.
- With `count` first: `asked ONLY by ranges from before a reset` > 0 (the resends 1 drops) and the positive control `demoted pieces the ranges since the reset ask for` > 0.
- Correctness lines unchanged at 0: pieces `WRONG`, `CHANGED unannounced`, `FAILED`. Plus the 30-frame sheet + blink map (CLAUDE.md first rule): the resend decides which demoted piece bytes go up.

## 5. Expected (labelled)
- 'lock' beside the preparing: 15.5 ms median (MEASURED) -> ~2.5-4 ms (GUESS). What is left is `send` minus `asked ranges` (MEASURED 2.25 ms median) plus gathering ~13-25k fresh ranges a frame (GUESS 0.3-1.5 ms).
- Submitting thread: about -12 ms a frame at the median, -20 to -28 ms late in a long run (MEASURED growth, GUESS for the cut). The growth is with time, so long play sessions gain the most.
- Preparing itself: unchanged by this fix (the send is outside 'preparing'). Copies up a little lower (fewer stale resends; GUESS).
- Frame: shorter only while the submitting thread holds the frame (it does: Host::submit 59 ms median against a ~37-45 ms frame, MEASURED).
- Larp's 3-7 ms preparing: this fix does not touch 'preparing'. The 'ask' 5.2 ms and the rest stay with the rows of table 1 (COPY-REGRESS-1 in larpmem3, TEX_EVENTS, HEAP_HOOKS=take).

## Contract
SILENT on every rule: host bookkeeping of which demoted pieces go up again. CP-A25 (bytes a submission reads are the title's at that submission) is kept by the argument in sec. 2: every read of a command submitted after the reset is in the log. `count` measures the difference before `1`. No title-visible behaviour changes (the same pieces' bytes for every read that is made).

## Scope
| item | status | evidence / what is left |
|---|---|---|
| table: population -> now -> Larp -> ms -> route | done | sec. 1, MEASURED medians, CODE sites, Larp sites |
| what 'lock' and 'sweep' are, and whether Larp has them | done | 'lock' = pieces send (leak); 'sweep' = same once-a-second sweep as Larp's |
| port for 'lock' | done | `VICTORY_LARP_READ_RESET`, built + module tests (sec. 6), queued |
| port for every population that still asks | NOT DONE for windows / uploaded / textures / descriptors; status per row in table 1 | windows + uploaded: COPY-REGRESS-1's routes are merged, unrun (larpmem3 answers). Textures: TEX_EVENTS=1 blocked on ONE-OWNER-REVIEW-2 F-T1. Descriptors: HEAP_HOOKS=take parked by the user. Kernel calls on other threads not split by caller (U_Lim: VICTORY_WATCH_CENSUS=1 run). Still in scope; I propose no exclusion; the next stage is the census run + larpmem3 |
