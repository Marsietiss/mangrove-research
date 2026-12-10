# UMA-HOT-REVIEW-1: independent review of `VICTORY_GUARD_HOT=c8` (exp/uma-positive 2b206a0a2)

2026-12-06 09:3x. Opus 5.5, read-only, Diff reviewed: `git diff fbbe49808..2b206a0a2` (hot.rs new, watch.rs, shadow.rs, host.rs, memory.rs, texture.rs). View formed from the code first; UMA-POSITIVE-2 section 3 read afterwards to compare.

## Verdict for a game run on top of FAST: **FIX FIRST**

One P0: a read path that FAST turns on reopens the lost-write hole the commit says it closed. The fix is a few lines plus one test (below). P1-1 and P1-3 are small too.
If MAX wants a ms-only number before the fix, the arm is acceptable only as **perf-only, no correctness claim** with conditions C1-C5 (end of note). A run before the fix decides nothing about WT-A19 / CP-A25.

## How the route works (from the code)
- Count: write faults on PROTECTED blocks feed `hot::written` (`watch.rs:8704`). A block written in N frames in a row is hot.
- Bypass: at an asking, `guard()` calls `hot::decide` (`watch.rs:5536-5571`). `Skip` leaves the block writable, sets the BYPASSING bit and queues it for a compare.
- Compare: after the lock, `hot::detect` (`hot.rs:713`) reads the block. If it differs from the snapshot (or there is no snapshot, it can't be read, or it is forced), it is reported and the bytes read become the snapshot. Otherwise it is removed from `written` (`watch.rs:5583-5604`).
- Served takes: `Shadow::take_hot` (`shadow.rs:9000-9030`) opens a thread-local `ServeScope` per 64 KiB block. `hot::source` is checked at two read sites only: `host.rs` `copy_mapped_inner` and `Shadow::bulk_at`. With no snapshot to serve, the block is forced (`hot.rs:940`).
- Refusal (fail closed): an asking labelled anything other than `ASKER_COPY` that meets a hot block in `decide` refuses it for good (`hot.rs:1109-1119`), and it is armed in that asking. Copies holding non-title bytes also refuse through `hot_refused` (`shadow.rs:9042`).
- Exits: cool after 2 idle frames (`sweep`), refusal, `guarded_again` (an alias arm covered it), `excluded` (ARCH-2), `forget` (mapping change). Each clears the bit under the hot table's lock and drops the snapshot.

Invariant that makes it safe where it holds: a served copy holds the current snapshot, or the journal holds a note newer than the copy's take. The snapshot changes only through a reported compare. I tried to break this through concurrent askings, a snapshot taken out mid-compare, a refusal racing a serve, cooling between asking and take, and remap. It held in each case (see "Could not break").

## P0

### P0-1: `resend_ahead` reads a bypassed block's title memory unserved and unforced (WT-A19 / CP-A25 BROKEN, the GUARD-HOT-REVIEW-2 P0-1 class)
- Where: `Shadow::update` → `update_free(...)` (the asking and served take), then `self.resend_ahead(from, to, ..)` (`shadow.rs:8556`, `8558`). `resend_ahead` (`shadow.rs:8025`) ends with `taken.into_iter().map(|(a, e)| self.copy(a, e))` (`shadow.rs:8061`), which goes `copy` → `copy_now` → `bulk_at` → `copy_mapped`. No ServeScope is live there (`take_hot` dropped it), so `hot_source` returns None and title memory is read. No `force` is set.
- Reachable under FAST: `card_ahead` ranges exist only with `VICTORY_REFRESH_FROM_WRITERS` on. FAST sets it to 1, and the profile's activation check requires it to fire (min 0.01 refreshes/frame). Whether a hot, never-refused block lies in a fence-passed `card_ahead` range of an `ASKER_COPY` copy is **U_Lim**: nothing counts it.
- Sequence:
  1. Block b is bypassed, snapshot S. Copy C (ASKER_COPY, has a `card_ahead` mark in b whose fence passed) refreshes. Its asking compares title = S ("same", or "changed" and takes the new S). `take_hot` serves S.
  2. The title stores X into b. No fault: b is writable.
  3. `resend_ahead` copies title memory into C and sends it whole, so C holds X.
  4. The title stores the old value back. Title memory is S again.
  5. C's next asking compares title (S) with the snapshot (S): same, not reported. C keeps X, which the title overwrote.
  It stays stale until b changes again or cools (about 3 frames). Every submission in between reads bytes that are not the title's last write before its submit call.
- Smallest fix (closes this and any other unserved read path): in `copy_mapped_inner` (and `bulk_at`), when `hot_source` returns None for a source inside a BYPASSING block, call `hot::force(block)` (and count it). An unserved read of a bypassed block then always forces the next report, which `serve` already does for its own unserved case. Cost: one bit lookup per copy with compare mode on; nothing with it off (behind `hot::compare()`).
- Test owed (must fail today): `compare_mode_resend_ahead_forces_or_is_served`. Make b hot, mark a `card_ahead` range on the copy with a fence that has passed, plant a store with `hot_between_for_test` after the asking, put the old value back, and assert the next `update` reports the block and the copy holds title memory's bytes.

## P1

### P1-1: a bypassed block reported with no compare is served an older snapshot (CP-A25 / WT-A19 broken for one submission; self-heals)
- Where: in `guard()`, a block in `written` that does not reach `hot::decide` is reported but not compared, and its BYPASSING bit and snapshot stay:
  - the not-rearmable branch: `rearmable` false (`watch.rs:3855`: `left_alone` means a kernel write or a mapping change in progress; `busy` means an opening outside the lock or UNSETTLED; `armed_with_aliases`)
  - the `skip` arming branch (`port_parts().0`, off by default)
  `take_hot` then serves the snapshot of the LAST compare, which may predate a title store made before the submit call.
- Reachable under FAST: `VICTORY_ALIAS_PROTECT_UNLOCKED=1` and `VICTORY_MAP_DECOUPLE=3` are both in FAST, so alias armings and openings happen outside the lock. Likelihood U_Lim.
- Sequence: b is bypassed with snapshot S. The title stores X1 into b, then submits work that reads b. Another asking arms alias view B outside the lock, so b is in `g.arming` (`armed_with_aliases`). C's asking meets b: not rearmable, so b is reported with no decide and no compare. `take_hot` serves S, without X1. That submission's GPU work reads stale bytes. At the next asking, b goes through `guarded_again` or a compare, and C takes again.
- Smallest fix, either:
  - (a) Stamp each snapshot with the asking number of its last compare (`same` included), pass the consumer's `now` to `hot_serve`, and serve only when stamp ≥ `now`. Otherwise force and read. This is general.
  - (b) In those two branches, call `hot::excluded(block)` (bit cleared, snapshot dropped: the take reads title memory, and the block is not clean so it is reported again).
- Test owed: drive a hot block into `g.arming` as an alias, or into `left_alone` with `kernel_writing`, store between compares, and assert the take holds the store.

### P1-2: the `guard hot` line does not print under FAST as written
- It is logged with `target: "victory_gpu::watch"` (`host.rs:17481`). FAST's `VICTORY_LOG` is `warn,victory_gpu::host=info,...` with no `victory_gpu::watch`, so every counter of this route is ABSENT, not zero.
- UMA-POSITIVE-2 line 94 already asks for `victory_gpu::watch=info`. It is a run condition (C2), not optional.
- Note that `watch=info` also turns on any other info lines in the watch module.

### P1-3: the thing feared has no counter (vacuous-zero rule)
- `served_from_snapshot` and `read_title_and_forced` count only takes that went through `take_hot`.
- Nothing counts unserved title reads of a bypassed block (P0-1's path, a fanned-out read, any future path), or serves of a snapshot older than the consumer's asking (P1-1).
- A run cannot say "no lost write". It can only say "not observed".
- Fix: the counter in the P0-1 fix (`unserved_reads`) and one for stale-stamp serves (P1-1 a). Positive control in the new tests.

## P2
- **P2-1: texture tells.**
  - The brief and UMA-POSITIVE-2 (line 101) say FAST has `VICTORY_GUARD_TELLS_TEXTURES=1`. `profile-FAST.txt` has no such line, and the default is off (`watch.rs:3246`). Check the run's env.txt.
  - With tells on, a bypassed block's tell comes at the next compare that finds a change (`watch.rs:5590`), not at the store. A tell-driven texture pass can see a write one asking later. That is visual timing, not title memory.
  - Texture askings themselves refuse (fail closed), so this only matters for textures that rely on tells.
- **P2-2: FORCED leaks.** FORCED entries are never removed for a block that leaves the bypass. Harmless: the next bypass reports first sight anyway.
- **P2-3: switch-off cost.** With the switch off, `hot_asker_kind()` is still evaluated at every refresh (`shadow.rs:8927`: four cached switch loads plus `ub_left`/`wcnb` loads). `guard()` always loads the frame number (`hot::now()`), and the fault handler always reads `PROTECTED.any` before `hot::written`. Behaviour is identical; cost is a few loads.
- **P2-4: diagnostics interfere.** `upcheck::stale_pages` (`shadow.rs:2735`) asks unlabelled, so with upcheck on it refuses every hot block it meets: the diagnostic switches the route off.
- **P2-5: throttle probe.** `VICTORY_THROTTLE_PROBE` (diagnostic) is blind to stores into bypassed blocks, which no longer fault.
- **P2-6: integration merge.** The board's integration merge e7098d2fa resolved a `host.rs` conflict ("cost counter kept, then hot-serve take"). Not reviewed here. The `hot_source` check must stay before any read of `src` in `copy_mapped_inner`.

## Answers to the brief's questions

**1. Consumers and the four write kinds.**

| Consumer | (a) after compare, before take | (b) other thread during compare | (c) alias | (d) kernel / host |
|---|---|---|---|---|
| Copy refresh (`copy_stale` / `take_hot`, ASKER_COPY) | served: next compare differs ✓ | torn read, next compare differs ✓ | arming any view covers all (`protect_alias`, never marks the alias clean), then `guarded_again`; the compare is by physical bytes ✓ | no fault; caught by compare, BESIDE puts force a report ✓ |
| Same copy's `resend_ahead` | ✗ P0-1 | ✗ P0-1 | ✗ P0-1 | ✗ P0-1 |
| Copy with shader stores left (`ub_left`, card-only) | refuses (`decide` / `hot_refused`) ✓ | ✓ | ✓ | ✓ |
| Merge under writes (COPY_OTHER) | refuses ✓ | ✓ | ✓ | ✓ |
| Texture pass (TEXTURE label) | refuses ✓ | ✓ | ✓ | ✓ |
| Texture tells | delayed to the next compare (P2-1) | | | |
| Page records (`memory.rs`, MEMORY) | refuses ✓ | ✓ | ✓ | ✓ |
| `arm_for_textures`, upcheck (unlabelled) | refuse ✓ | ✓ | ✓ | ✓ |

- Card send: reads the copy's CPU side, which holds served bytes ✓.
- Heap twin and alias extra buffers: private kernel-watched memory, never guarded, not touched (`heap_twin.rs` header).
- `nothing_new`, `block_published`, `written_since_taken`, LAND_TAKEN: need PUBLISHED or clean. A bypassed block is never either (`publish` sets only clean or held blocks; `held` = placeholders), so they answer conservatively ✓.
- Landing: merges only dwords where card ≠ sent (`land.rs:780`), so it never writes the snapshot ✓.
- Kernel writes: `kernel_writing` puts the block in `left_alone`, which leads to P1-1 while the write is in progress. After it, the compare catches the write ✓.
- ABA or identical bytes:
  - harmless for every served copy, which holds title bytes only (copy = snapshot = title)
  - handled by refusal for `ub_left` / card-only copies
  - harmful only through P0-1 / P1-1
  - for texture tells: no tell, no byte change, harmless

**2. Landing direction.** Nothing writes INTO title memory from a hot snapshot:
- The snapshot is a read-only source for takes and compares.
- The landing merge stores only shader-changed dwords.
- A landing into a bypassed block sets BESIDE, which forces the report (`watch.rs:5440`, then `detect`'s `forced`).

The RING-PUTBACK class (an older snapshot written over newer title bytes) is not reachable through this route. Not checked: whether resending X in P0-1 can make a later card result land X-derived bytes (U_Lim; same as any stale refresh).

**3. Entering and leaving the hot state.**
- Entry: the bit is set under the lock, then compared after it. A take in between finds no snapshot, so it is forced and reads title memory ✓.
- Exit (cool, refuse, excluded, forget, guarded_again): the bit is cleared before the snapshot is dropped. `snapshot_put` re-checks the bit under the snapshot map's lock. The block is never clean at exit, so the next asking reports it ✓.
- Is there a window with neither guard nor compare? Yes, but only as P1-1: reported with no compare while not rearmable, with the bit kept. Otherwise none.
- A stuck bit (bit set with no run): not reachable. Only `decide` sets the bit, with a hot run, and `unhot` clears the bit before removing the run.

**4. Off = byte-identical.** Every new hook returns at `hot::on()`, `bypass()` or `compare()`:
- `writes_with` (`refused` is unchanged)
- `guard_open`
- `guard()` (`sweep`, `note_view`, `decide`→Normal, `guarded_again`, `excluded`; the compare list stays empty)
- `title_memory_changed` → `forget`
- the fault handler
- `install` → `preread`
- shadow: refresh label, `guarded_or_bypassed`, `hot_refused`, `take_hot`, `bulk_at`
- `copy_mapped_inner`
- memory.rs and texture.rs labels
- the host meter line

Always evaluated: `hot::now()` (one relaxed load), `PROTECTED.any` in the handler, `hot_asker_kind()` (P2-3). All pure. `HOT_BETWEEN` is `cfg(test)`. Not verified by a binary diff.

**5. Reachability on FAST + c8.**

Switches on the path and their defaults:

| Switch | Default | FAST | Effect on the route |
|---|---|---|---|
| `VICTORY_GUARD_HOT` | 0 | unset | must be `c8` |
| `VICTORY_GUARD_HOT_RECHECK` | 64 | unset | unused in compare mode |
| ARCH-2 | off | unset (null) | must stay off: with it on, compare bypasses nothing |
| `VICTORY_LOW_L0_DMA`, `VICTORY_ARCH1_DIRECT` / `ARCH1_SECTION`, `VICTORY_DIRECT_NO_MIRROR` | off | 0 / null | any of them on turns every copy into COPY_OTHER, which refuses |
| `VICTORY_UNIFIED_BACK` | | 1 | `ub_left` copies refuse |
| `VICTORY_LATE_WAIT_LISTS` | | 256 | pending flights send `merge_under_writes` (COPY_OTHER), which refuses |
| `VICTORY_GUARD_REST` | off (`toggled!`) | unset | |
| `VICTORY_PORT_GUARD` (skip) | off | unset | |
| `VICTORY_REFRESH_FROM_WRITERS` | | 1 | P0-1 path is live |
| `VICTORY_ALIAS_PROTECT_UNLOCKED` | | 1 | P1-1 window |
| `VICTORY_MAP_DECOUPLE` | | 3 | P1-1 window |

- So the bypass can be largely refused under FAST. The line tells by kind: `looks[...]` beside `refused_for_good[...]`.
- `bypassing_now` with `detect[asked]` separates "no events" from "no compare". The serve counters are cumulative since the start.
- They cannot show P0-1 or P1-1 (P1-3).
- Log: `victory_gpu::watch=info` must be in `VICTORY_LOG` (P1-2).

**6. Tests.**
- watch.rs adds 15 tests: (a)-(g), (k), (l)-(p), (o2), and a counters test. hot.rs has 9 unit tests. The compare-mode set is (k), (l), (m), (n), (o), (o2), (p). Each has must-fail text and a positive control. (d) checks 0/1 against 2.
- The author reports 17 passed and mutations M1/M2/M3 caught.
- I did **not** run them: the lock had a MAX gate for game run `arch2on-count` (new grants refused).
- No test for: P0-1 (`resend_ahead`), P1-1 (not-rearmable / alias arming / `kernel_writing` with a bypassed block), the fanned-out case (`take_all`'s `wide_each`; served blocks are kept out of it, by reading), a real second thread (all tests are single-thread with the `between` hook), a land BESIDE into a bypassed block, remap during a compare.

**7. Contract.**

| Rule | Status | Why |
|---|---|---|
| WT-A1 (G) | KEPT, better | fewer title-thread faults |
| MEM-A11 / WT-A4 | closer to console | a query on a hot page sees RW, the title's own protection, not our RO guard |
| MEM-A10 | KEPT | fewer `VirtualProtect` calls |
| WT-A19 / CP-A25 (ordering statement 1) | KEPT for served takes; **BROKEN** by P0-1 (I_Lim, fixable) and, for one submission, by P1-1 (I_Lim) | |
| CP-A2 (read moment, SILENT) | moves earlier to the compare, still after the submit call; legal | except where P1-1 serves a pre-submit compare |
| LD-A1 / LD-A16 | unchanged | landing not touched |
| MEM-A26 | not touched | |
| Kit | SILENT | on our protection of title pages: the title never receives our faults either way |

What the title can observe:
- protection: closer to the console
- faults: none either way
- timing: less fault time on title threads
- data: only through the P0-1 / P1-1 stale GPU reads

The kit graph was not queried (no new title-visible question beyond what the contracts already state).

## Could not break (tried)
- Two consumers on different threads, the snapshot replaced between one's asking and its take: over-new bytes, journal note newer, retake ✓.
- Serve versus a compare holding the snapshot: forced before the read; forces taken before the compare's read ✓.
- Refusal racing a serve: the bit is cleared first; a late serve's bytes are older than the refusing asking's note ✓.
- Cooling between asking and take: the take reads title memory; the block is not clean and is reported ✓.
- Remap: `forget` clears the bit; a compare's `snapshot_put` re-checks the bit; a decide after forget finds no run ✓.
- Alias written through the bypassed view: `protect_alias` never marks it clean, so `guarded_again` reports it ✓.
- `answer_ahead`, ask-early, S3 reservation walks: none reach a bypassed view block (they ask the kernel only, or `refused` covers it) ✓.
- ARCH-2 epoch serve: off without ARCH-2 ✓.
- PAGE = BLOCK = 64 KiB in shadow.rs, so `take_hot`'s `at / PAGE` is a block index ✓.

## Conditions for a perf-only arm if MAX runs before the fix
- C1: label it perf-only. No WT-A19 / CP-A25 claim, and no switch default change from it.
- C2: add `victory_gpu::watch=info` to `VICTORY_LOG`, and confirm the `guard hot (VICTORY_GUARD_HOT=c8 compare` line in the log within 30 s.
- C3: from env.txt, confirm ARCH-2, LOW_L0_DMA, ARCH1_DIRECT and DIRECT_NO_MIRROR are off, and record `VICTORY_GUARD_TELLS_TEXTURES`'s actual value.
- C4: read `bypassing_now`, `detect[...]`, `looks` / `refused_for_good` by kind, and `detect_ms` against ms/frame. If refusals ≈ hot8, the arm measured ~nothing (as UMA-POSITIVE-2 says).
- C5: picture not judged; an eye arm only after the fix.

## Sources
- **graphify-code:** `explain shadow.rs::copy_stale` (callers and callees). The snapshot predates `hot.rs`, so lines were checked in the worktree.
- **Code read by hand:** the worktree.
- **Contracts:** docs/contracts by rule id (CP, WT, MEM, LD).
- **Not used:**
  - graphify-notes: the brief withheld the author's notes until after; UMA-POSITIVE-2 was read directly.
  - graphify-kit: no new title-visible question.
  - Exa: no driver or D3D12 question.
- **Tests:** not run (lock gate held for a game run).
