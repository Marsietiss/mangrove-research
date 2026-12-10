# GUARD-HOT-FIX-2 (Opus, no game)

Worktree `build-guard-hot`, branch `exp/guard-hot`, on ba1349f96 (the dead agent's WIP) on
3bb330fd4 (bypass) on f62abb7f0 (count) on base 4fce9302e. Code in `crates/victory-gpu/src/watch/hot.rs`
plus narrow hunks in `watch.rs` (`guard`, `install`, two wrappers, tests) and one in `shadow.rs`
(`update_free_legacy` + `Shadow::hot_refused`), so it stacks with UMA-POSITIVE-1's lease work.

User rule: the guards must become FASTER, NOT MORE PERMISSIVE. Every asking still learns of every
title write since that consumer's previous take.

Labels: KIT / MEASURED / CODE / EXA / GUESS. Limits carry H_Lim / I_Lim / U_Lim.

---

## 0. Verdict on the WIP (ba1349f96)

| WIP part | kept? | why |
|---|---|---|
| (A) `BYPASSING` lock-free bit; P1-1 `guard` `known` + `writes_with` `refused` fast paths; P2-6 `guarded_or_bypassed` in `Shadow.watched`; P2-5 `hot::forget` on `title_memory_changed`; `unhot`; counters | KEPT | CODE: correct as read, and its tests (e), (f), (g) stay. |
| (B) `VICTORY_GUARD_HOT_PARTS`: each copy compares a bypassed block 4 KiB by 4 KiB with what IT holds and sends only differing parts (`split_bypassed`, `Shadow::take_compared`) | DROPPED | CODE, a correctness hole in the rig config: with `VICTORY_UNIFIED_BACK=1` + `KEEP_STORES=0` a copy with `ub_left` holds shader stores title memory does not. A title store of the bytes title memory already holds (a counter reset to 0 the GPU incremented) compares "alike", is not sent, and the card keeps the shader's value. The default path sends it whole (shadow.rs:7233 comment: "at 0 a page the title wrote goes up whole ... a reset to a value the copy held before is sent"). (B) is `keep_stores 1` at 4 KiB, the config PROJECT.md lists as judged broken picture. It also left every other consumer (texture pass, journal) taking the block at every asking. |

## 1. Design: compare mode `VICTORY_GUARD_HOT=c<N>`

The N=2 failure (MEASURED, run 20261205-011226): a bypassed block reported written at EVERY asking
made every consumer re-take 64 KiB at every asking (~6 askings a frame, ~988 bypassed blocks): copies
147-182 MB/frame vs ~47, `card_record` 123-134 ms. The report was the cost, not the bypass.

Compare mode keeps the bypass (hot block left writable: no arm, no fault, no opening) and replaces
"reported at every asking" with an exact central observation of the block's bytes (`hot::detect`):

1. One 64 KiB snapshot per bypassed block = the bytes read from title memory by the last asking that
   REPORTED it.
2. Each asking that meets the block (inside `guard`, after the guards' lock is let go) reads the block
   (`host::read_into`, safe on an unmapped page) and compares 16 x 4 KiB with the snapshot.
   Changed / no snapshot / unreadable / bytes put in beside the guard (`BESIDE`) -> reported (journal
   note as a fault's would be) and the bytes just read become the snapshot (buffer swap, no copy).
   All the same -> NOT reported; no consumer takes it again.
3. "Since that consumer's previous take" stays the journal's, per consumer, as for every block: a
   consumer that did not take since a reporting asking finds that asking's number and takes.

So a hot block costs, per asking, one 64 KiB read + compare on the asking thread, and a re-copy only
when its bytes changed: once per change, as the guard did, not once per asking.

### Why no write is lost (CODE; the rule)

- A title store at time t is either in the snapshot (then the asking that installed it read it and
  reported the block; every consumer takes after that report, reading at a later time) or not (then
  the block differs from the snapshot at the next asking and is reported there).
- Askings of one block never overlap: the only caller of `guard` is `writes_with`, which holds
  `Asking::hold(first, last)` (watch.rs:1999) until `note_found` has put the answer in the journal
  (ASKING doc, watch.rs:604: "until the answer is in the journal no other thread may ask about any of
  the same pages"). So "the next asking" is defined and no consumer reads the journal between a
  snapshot install and its report.
- A store racing the read lands in a 4 KiB part read before it (differs next time) or after (in the
  snapshot and reported now). Snapshots are only ever installed from a reporting asking's own read
  buffer, so a snapshot never holds bytes no report covered.
- What compare cannot see: a store of the bytes already there (and an ABA pair between askings).
  For a consumer whose copy holds only what title memory held, nothing it holds changes, so nothing is
  lost. Where a copy holds bytes title memory does not (`ub_left`: unified_back shader stores left in
  the copy; `wcnoback` CARD_ONLY), the title's store must go over them. Such a copy REFUSES the
  compare (`Shadow::hot_refused` -> `hot::refuse`): it takes the bypassed blocks of its range whole at
  that asking, and they are guarded normally from the next asking on, never bypassed again until their
  mapping changes. Counted `refusals` / `refused_now` / `refused_kept`. The limitation itself is
  information-theoretic for a content compare (a same-value store leaves no trace in the bytes): only a
  store observer (fault, dirty bit) sees it. Labelled I_Lim for our design (we can keep such blocks
  guarded, which we do), not a reason to call compare mode impossible.
- ARCH-2 on: compare mode bypasses nothing (`decide` -> Normal, counted `hot_excluded`): its parts,
  backing and epoch snapshots assume every store of a guarded block faults. The rig config has ARCH-2
  off.
- Cooling: no re-check re-arm in compare mode (the content is observed directly). A bypassed block
  with no change seen (compare or fault) for `COOL_FRAMES`=2 whole frames is un-bypassed; its next
  asking reports it once more (it was never armed: not clean) and arms it.
- Texture pass: told on a reported (changed / first / forced) block only, after the lock, as before.

### Contract map (docs/contracts, kit 10.0.26100.9661)

| rule | what compare mode does | status |
|---|---|---|
| WT-A1 (GUARANTEE: a title write to its writable memory never faults or waits but on time) | hot blocks are left writable: ~one fault per hot block per frame removed from title threads | KEPT, better than the guard (fewer faults; our fault is only "timing" under A1's freedom) |
| WT-A19 / CP-A25 (every CPU write before the submit is in the journal before the work reads it) | every content change is reported at the first asking after it; a same-value store is reported for copies that hold non-title bytes (refusal) | KEPT (argument above + tests k, l, m) |
| MEM-A10 (graphics protection values may be passed to protection calls) / MEM-A11 + MEM-A33 (a query reports the protection) | a bypassed block shows the title's own protection (writable) to a query instead of our read-only guard | KEPT, closer to the title's view than the guard (README row 18 deviation shrinks) |
| WT-A20 / WT-A22 (DirectStorage / kernel writes into title pages, no fault) | a compare sees them (bytes change); the guard did not (refresh_check exists for that) | KEPT; stricter than the guard here |
| WT-A26 (SILENT: title's own protection on memory the GPU reads) | not touched (no protection call from the bypass; leases still hold, test c) | SILENT, unchanged |
| design rule "title wins" (copy_now sends a written block whole) | kept for every copy with non-title bytes (refusal); for the rest a same-value store sends nothing, which changes no byte the copy holds | STRICTER rule kept where it matters; SILENT elsewhere, counted (`detect[same]`) |

## 2. What was considered and not built

- Kernel write-watch over the hot set (GetWriteWatch with reset): NOT REACHABLE for these blocks
  (FIX-1 sec. 2a, CODE + EXA: GetWriteWatch answers only for MEM_WRITE_WATCH allocations; the title's
  memory is placeholder section views, `xmem.rs` "placeholders cannot be watched"). OS API limit as
  given: H_Lim for the API; I_Lim for our memory representation (`VICTORY_LOW_PRIVATE_WATCH` is the
  alternative, parked for cost 3.7 ms/frame, not impossible).
- Per-consumer take generations with no observation: cannot satisfy the rule alone (a write between
  two takes of one consumer is unobserved without a fault, a dirty bit or a read). U_Lim -> resolved by
  the compare above, which IS the observation.
- Hash instead of snapshot: halves the bytes read but a collision would drop a write; rejected
  (more permissive, however unlikely). Snapshot memory = 64 KiB per bypassed block (~14 MB at the
  measured hot8 set).
- In-place compare without the read copy (fault-tolerant compare straight from title memory, early
  exit): would cut the per-asking cost roughly in half; I_Lim, next step if `detect_ms` matters.

EXA (search words only): Ryujinx `RegionHandle` makes a tracking handle "volatile" after
`VolatileThreshold = 5` frequent dirty/consume rounds in a row and stops re-protecting it (the same
"hot block" idea); KVM's shadow MMU counts `write_flooding_count` and unsyncs page tables that are
written too often instead of write-protecting them; Flycast's WASM port falls back to hashing source
bytes where page protection is unavailable; KytyPS5 notes the two questions (CPU changed since upload /
GPU changed since read) a page manager must answer with no help from the game. That a volatile Ryujinx
texture is then checked by content (checksum) is GUESS from memory, not confirmed in this session.

## 3. Switches

| switch | values | default | live? |
|---|---|---|---|
| `VICTORY_GUARD_HOT` | `0` off / `1` count / `2..64` bypass reported every asking (the failed N=2 arm, kept for A/B) / **`c2..c64` compare mode** | 0 | launch (read once, pre-read in `install` (P2-4)) |
| `VICTORY_GUARD_HOT_RECHECK` | 2..1e6 (not used by `cN`) | 64 | launch |
| `VICTORY_GUARD_HOT_PARTS` | REMOVED (the WIP's per-copy compare; never built or run) | - | - |

0 and 1: byte-identical behaviour to 3bb330fd4 (no bit set, `compare()` false after one relaxed load;
`hot_compared` stays empty, so `written` is untouched; `Shadow::hot_refused` returns at its first
load). `N` without `c`: 3bb330fd4 + the WIP (A) fixes.

## 4. Tests (must-fails) - MEASURED (cargo test through tools\lock)

Commit 984ab2cdc on exp/guard-hot (one commit on the WIP ba1349f96). Targeted run `watch::tests::compare_mode
watch::hot::` single-threaded: 14/14 pass; the wider `watch::` run: 69/70 before the one test fix below, then all pass.

| test | pins | mutation that makes it fail (run, caught, restored) |
|---|---|---|
| (k) `compare_mode_reports_a_store_between_two_askings_and_not_an_unchanged_block` | THE RULE: a store into a bypassed (writable, no fault) block between two askings of ONE frame reaches the copy; an asking with nothing written takes 0 bytes (the N=2 failure); every compare accounted | M1 never report: FAIL. M2 always report: FAIL |
| (l) `compare_mode_a_store_one_consumers_asking_saw_reaches_the_other` | per-consumer "since my previous take" via the journal: consumer B whose own compare finds "same" still gets the store A's asking saw | M1: FAIL |
| (m) `compare_mode_a_copy_with_shader_stores_left_refuses_the_compare` | positive control first (a plain copy DOES miss a same-value store over poked shader bytes: the hazard is real); a `ub_left` copy refuses, takes whole (title wins), the block is armed again and never re-bypassed, `refusals=1` | M3 no refusal: FAIL (also M1, M2) |
| (n) `compare_mode_a_block_that_stops_changing_cools_and_is_guarded_again` | idle cool after 2 frames, armed again, snapshot gone, `cooled_idle=1`, `rechecks=0`, line names `c2 compare` | M4 no idle cool: FAIL (also M1, M2) |
| `the_switch_reads_n_and_compare_mode` (hot.rs) | `c8`->(8,compare), `c1`/`c0` no compare, plain N no compare, junk 0 | - |
| kept: (a)-(d), counters, (e), (f), (g) | 0/1 arm as before (d), N=2 bypass unchanged, P1-1/P2-5/P2-6 | as in 3bb330fd4 / FIX-1 |

One test expectation corrected (not the code): in (m) the refusal happens at the copy's FIRST asking after the
bypass and its second asking already re-arms the block, so the later direct asking finds it clean.

## 5. Check line (quoted)

- 04:44 CHECK build-guard-hot 984ab2cdc vs base 4fce9302e: hostpoolcount 0/0 (NO TESTS RAN); injector_admission 0/0 (NO TESTS RAN); unified_back 6/0; keep_left 0/0 (NO TESTS RAN); shadow 161/0; replan 23/0; lock 239/0; ladder 0/0 (NO TESTS RAN); foxcopyup 4/0; cpuonly_count 0/0 (NO TESTS RAN); blockcount 0/0 (NO TESTS RAN); readcensus 0/0 (NO TESTS RAN); refreshclass 0/0 (NO TESTS RAN); coz 0/0 (NO TESTS RAN); arch2 66/0; prot 69/0; NO NEW FAILURES; log check-logs61205-044000-build-guard-hot.log

(NO TESTS RAN groups are no observation, not passes; none of them holds a test of this change.)

## 6. Exe and settings

- `rel045-dev2-check\cause-b1-rev\play-coolfoxictory-guard-hot2-9cdcdbcf.exe`, sha256
  9cdcdbcf92d54c636aaf1c5db1af1512577ce3c523e2b7038e0bc6e08fb39a83, `cargo build --release -p victory` through the
  lock (1m07s, exit 0), embeds 984ab2cdc (clean tree). The earlier rig exes 716e7500 / 85f09b7e are untouched.
- `my-settings-guardhot2.txt` (CRLF) = `my-settings-lazy-3.txt` + `VICTORY_GUARD_HOT=c8` + `victory_gpu::watch=info`
  in VICTORY_LOG. Canary NOT added (brief); `VICTORY_REFRESH_CHECK=1` is the in-game missed-write detector if wanted.
- Sources used: graphify code graph (`guard` callers: only `writes_with`, under `Asking::hold`), contracts
  (WT, MEM, CP rule ids above), Exa (sec. 2). Kit files themselves not opened: the contract rows already cite them.

## 7. What the run must read (the lines that show the ms saved)

One launch, `my-settings-guardhot2.txt` (= lazy-3 + `VICTORY_GUARD_HOT=c8` + `victory_gpu::watch=info`).
Compare against the count run 20261205-003330 (same config, `=1`: 50-51 ms at 4600-4800 draws,
guard_cycles 476-511, hot8 217-231, vp_by hold_guard 9021 / drop_guard 9159 per line).

1. `guard hot (VICTORY_GUARD_HOT=c8 compare, cool 2 frames) per frame:` -
   - `arms_skipped` = guard cycles removed per frame (expect ~200, the hot8 set);
   - `guard_cycles` should fall from ~500 toward ~300;
   - `detect[asked,changed,same,first,unread,forced]`: `asked` is the compare count (NO OBSERVER if 0
     while `bypassing_now` > 0); `same` per frame = whole-block re-takes the N=2 arm made and this
     does not (`reports_saved_MB`); `changed` ~ the blocks really written per frame;
   - `detect_ms` = the cost on the asking threads, per frame; `detect_MB` the bytes read;
   - `refusals` / `refused_now` / `refused_kept`: how much of the hot set the `ub_left` copies keep
     guarded (if `refused_now` ~ the hot set, compare mode cannot help this scene: say so);
   - `hot_reported_MB/frame` should be near `changed + first` x 64 KiB, NOT ~63 MB/asking as in N=2.
2. `preparing split per frame`: `copies ... MB` back near ~47 MB (not 147-182), `card_record` back to
   the baseline's, `guards` ms down, title-thread `faults` count/ms down by roughly `arms_skipped`.
3. `ARCH1 SECTION per frame` `vp_by` hold_guard / drop_guard down by ~2 x `arms_skipped`;
   `prot vq` not up (P1-1 fast paths: `view_known[..., bypassed, ...]` > 0, `view_asked` not up).
4. The frame line: ms/frame at matched draws vs 50-51 ms. Expected saving (GUESS, from CODE + the
   count run): ~200 fault cycles x ~65 us of title-thread fault time (~13 ms of title-thread CPU)
   plus ~400 VirtualProtect calls, against `detect_ms` (~200 blocks x ~6 askings x ~5-8 us = 6-10 ms
   on asking threads). Net frame time depends on which side is critical; the run decides.

Stop rules: any `VERFAST stale`, a B1 mismatch, `refresh_check` lines repeating on one address
(only with `VICTORY_REFRESH_CHECK=1`), `copies` MB at N=2 levels.

## 8. Not checked

- No game launched; no exe run (agents never launch). Costs in sec. 7 are GUESS.
- No independent review of this diff yet (CONDUCTOR step 6 is owed before a run).
- Same-value store into a GPU-written TEXTURE that is not copied back (texture pass told only on a
  change): not found in this config, not tested. U_Lim; the guard path covers it today, compare mode
  might not.
- `refresh_check`'s sampled canary is the in-game detector for a missed write; it is OFF in lazy-3.
