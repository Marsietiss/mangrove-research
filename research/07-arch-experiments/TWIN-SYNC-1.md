# TWIN-SYNC-1: heap twin and Darner's sync timing, ordering kept under late submission (FA-TWIN-SYNC-2)

Opus, 12-05. No game was run, nothing was pushed. Branch `exp/twin-sync` in `W\build-twin-sync`, base `b61026de3`.
TWIN-SYNC-1 died at its rate limit. Its work-in-progress referenced a `canary` module that did not exist, so I reset the file to HEAD and rewrote the work. The backups are `W\recovered-uncommitted\build-twin-sync-b61026de3-1810.patch` and `%TEMP%\twin-sync-1-wip.patch`.

- **Commit:** `548b5bba0`. Darner code is GPL-3.0-or-later; credit is in the commit and the file header (tyr0nsur tree e3dc83a). No build-specific heap offsets were copied.
- **Sources:**
  - graphify-code: callers of `heap_twin::sync`, `begin_sync_heaps`, `relay_wait`, `settle`.
  - The contracts in `docs/contracts/` (CP, GX, LD, MEM, WT, from kit 10.0.26100.9661).
  - Darner's tree, read by hand: it is not in any graph.
  - Exa was not used. Every question here was about our code or Darner's code; none was about driver or web behaviour.

## 1. The waits and what they cost (runs 045554 TWIN and 045200 COPY, ANSI stripped; per frame, MEASURED)

| Site | What it waits for | TWIN | COPY |
|---|---|---|---|
| `host.rs:12053` → `heap_twin::sync` (`heap_twin.rs:958`) → `sync_run` (`:1537`) → `watch::writes_now` (`watch.rs:1937/1944`, the kernel write-watch asking) | Twin sync before each submission | 20 syncs, 3.66 ms, of which **3.17 ms is the asking**. 1325 parts copied (5.2 MB). | — |
| Every kernel asking over the heap | | 150 askings, 3.6 ms. 41.7 of them (1.56 ms) are the descriptor heaps' askings. | — |
| `descriptor::begin_sync_heaps` (`host.rs:12070`), joined in `SyncedHeaps::drop` (`descriptor.rs:426`) | The descriptor heaps' records round | heaps_wait **1.80 ms**, tail 1.81 | 0.18 / 0.18 |
| List-cap settle, `host.rs:11131` (`most`) → `relay_wait(WHY_MOST)` `:11158` / `settle` | Fewer than `late_most()` (=32) lists in the air | "on the GPU" **6.0 ms**, 2.5 cap settles | 2.9 ms, 1.3 settles |
| Prep split, submitting thread | | sweep 4.28 (includes the twin sync), after 6.15, Host::submit 22.5 | sweep 0.74, after 3.00, Host::submit 25.74 |
| Relay thread | | 16.5 ms waiting for the card, 5.3 ms landing | 17.4 / 7.1 |

Of the TWIN-only extras: 234 lookups per frame cross a part's edge, so the twin cannot answer them (40 GB asked). 110 shader writes per frame are declared on the twin.

Under the twin, heaps_wait grows from 0.18 to 1.80 ms. The reason (CODE + MEASURED): the descriptor heaps live in the private, write-watched title heap. Their records' round now asks the kernel, 41.7 askings for 1.56 ms, where under COPY it read guard state.

## 2. Darner's sync timing, ported behind switches

Every switch defaults to off.

| Switch | What it does | Darner's counterpart |
|---|---|---|
| `VICTORY_TWIN_AHEAD=1` | **Cover-skip.** A submission whose lists were all put before a complete sync began skips its own sync. The `victory-heap-twin` thread syncs as soon as the title submits (`title_submitted` → `ahead`, `heap_twin.rs:1278`). | `title_submits`, `covered`, `ahead` |
| `VICTORY_TWIN_JOIN=1` | **Cheaper asking.** Where every used chunk stands at one asking (`can_join`, `:1312`), it asks once per run of used chunks. Otherwise it asks in parallel pieces through `land::each_view` (`sync_joined`, `:1320`). | `sync_one` / `can_join` / parallel pieces |
| `VICTORY_HEAP_SYNC_FIRST=1` | Starts the descriptor round before the twin sync (`host.rs:11987`). If the submission then has to wait for flights (`redo`), the first round is forgotten and started again. | `heap_sync_first` (mem::forget) |
| `VICTORY_SYNC_FINE=1` | Records the descriptor sync in jobs of 2 pages and 64 records (`descriptor.rs:737`, `sync_jobs` `:764`). | `SYNC_FINE` |
| `VICTORY_SYNC_IN_PLACE=1` | Reads descriptor pages in place when they lie in the private heap, instead of `read_into` (`descriptor.rs:578`). | `sync_in_place` |
| `VICTORY_TWIN_CANARY=1` | The runtime check (§5). | (ours) |
| `VICTORY_TWIN_LATE` (default **1**) | `0` restores the refusal: no twin while late submission is on, whether by `VICTORY_LATE_WAIT` or by the relay default (`late_refused`, `heap_twin.rs:232`). | — |

Darner's `HEAP_SYNC_AT_SUBMIT` corresponds to our existing `VICTORY_HEAP_TICKET`, so it was not ported a second time. ASYNC_SUBMIT, RELAY=2, WC_NO_BACK, NONCOHERENT_NO_BACK and WIDE_BACK are not sync timing and are outside this component.

**Off is byte-identical.**
- Without `VICTORY_HEAP_TWIN`, every hook returns at once on `live()`: `wrote_through`, `ours_at`, `ours`, `flight_sent`, `twin_order`, and `twin_writes` in the push sites.
- The descriptor switches and `first_heaps` are gated on their own switches.
- In `behind.rs`, a thread-local stamp is set and read only by the twin.

**Behaviour change under `VICTORY_HEAP_TWIN=1`, stated openly.** Late submission now **admits** the twin, with the ordering in §4. Before, it was refused only under an explicit `VICTORY_LATE_WAIT`, and under the relay default it ran **unguarded** (run 045554).
- `VICTORY_TWIN_LATE=0` gives the refusal, which is what FA-INTEG's `266780d00` on `exp/codex-full-arch` does.
- **Merge note:** keep `266780d00`'s refusal as the `VICTORY_TWIN_LATE=0` path. Admit under late submission only where these ordering waits are present.

Two gaps that existed before this work are now fixed. Both are behind the twin switch; the fills run when late submission or any of my switches is on.
- **New placements were never filled before first use.** `fill_uncovered` (`heap_twin.rs:1232`) now copies title bytes where no earlier span covers them.
- **A CPU title copy never reached the twin within its own submission.** `wrote_through`, called from `run_deferred` `Step::Copy` (`host.rs:14404`), now writes it through.

## 3. "GPU +2.6 ms"

The "on the GPU" figure is `SUBMISSION_US[1]`. It is **not card execution time**: it is the submitting thread's wait at the list cap (`host.rs:11131/11158`).

- **MEASURED:** TWIN 6.0 ms against COPY 2.9 ms. Cap settles 2.5 against 1.3 per frame.
- **CODE reading:** the twin cuts prep by 4.5 ms (copies 10.8 → 6.7 ms), so the submitting thread reaches the 32-list cap sooner and more often, and waits there. The time moved from prep into the cap wait.
- **Does the card itself run slower on the twin?** This is the brief's suspicion: GPU-written classes in the GPU_UPLOAD twin against a default heap. It is **U_Lim**. No GPU timestamps exist in these configs, and the relay's card wait (16.5 against 17.4 ms) does not show it.
- **No code change was made for it.** There was no cheap fix whose effect I could show without a run.
- **Next step:** a run with card timestamps on the same pair, or the cap raised in an A/B (`VICTORY_LATE_WAIT_LISTS`). That decides whether the wait is the cap (I_Lim, moveable) or the card.

The roughly 6 ms of frame time that prep + GPU + copy-back does not explain stays unexplained (U_Lim).

## 4. ORDERING TABLE (binding)

| # | Wait removed, moved or added | Ordering it enforced | What guarantees it now (fence or sequence, plus contract rule) | Must-fail test (mutation-checked) | Runtime witness |
|---|---|---|---|---|---|
| W1 → O1 | **Removed:** the sync at every submission. It is now skipped when covered (AHEAD) or joined (JOIN). | A title write before a submit is in the twin before the card reads it. | Sequence: each list is stamped at put (`sync_clock`, `queue/behind.rs`). A held list (a title wait, a merge, a taken-along entry) is stamped 0, meaning "not known", so it is never covered. The cover is a complete sync whose asking **began after** the stamp. The kernel journal reports every write finished before the asking (`watch::writes_now`). **CP-A25** (bytes written before submit are what it reads) is kept. GX-A17: held lists are never skipped. | `a_sync_covers_only_what_the_title_put_in_before_it_began`: each clause is asserted (same stamp, later stamp, ours, stamp 0, new writer, no sync). `the_joined_sync_loses_no_write`. **m3** (join ignores askings) → CAUGHT. | Canary `LOST` (must be 0) |
| O2 | **Not added** (no wait). The ahead thread writes the twin while flights read it. | A CPU twin write against an in-flight GPU read. | Our fences are honest, and bottom-of-pipe writes are told only after the card ran them. The title may write only memory it was told is free, so it cannot be told while a flight reads (**CP-A2, GX-A10/A12**). Reading later is CP-A25's freedom. | Structural; no unit test can hold a card. Labelled: I_Lim (would need a host rig). | Canary `in air` (parts sampled with flights up), `LOST` |
| O3 | **Added:** in `twin_order` (`host.rs:11360`), `relay_wait(WHY_READ, no line.written overlaps the spans)`. Without the relay it is `settle`. | A GPU write through a non-twin copy reaches the twin. | Landing, then a sync. One copy of the bytes (**LD-A1**). WRITERS counts the flights sent (`flight_sent`, `host.rs:11144/11337`), and a cover with a different count is void. | `overlapping_ranges_are_found_and_beside_ones_are_not` (**m5**, touching counted as overlap → CAUGHT). Cover test (**m1**, cover ignores writer flights → CAUGHT). `twin_order` itself has no unit test: it needs a Host (I_Lim). | `WaitWriters`, `WaitWritersUs`, `WritersSent` |
| O4 | **Added:** in `twin_order`, a `settle(WHY_READ)` of all flights. It applies before a submission whose CPU steps (`Step::Copy`/`Placed` into served spans, or any `Step::Run`) write twin-served memory while flights are up. | Our CPU steps against in-flight reads of the twin. | Settle first. Then write-through (`wrote_through`) and `ours`, which forces the next sync and voids the cover. **CP-A20** (known early write at submit). | `a_copy_of_ours_is_written_through_inside_the_spans_only` (**m6** → CAUGHT). `a_new_placement_is_filled_around_the_earlier_ones` (**m4**, fill skips gaps → CAUGHT). | `WaitOurs`, `WaitOursUs`, `WroteThrough` |
| — | Canary classification | Telling a lost write from a later write. | — | `the_canary_tells_a_lost_write_from_a_later_one` (**m2**, every difference taken as title-ahead → CAUGHT) | — |

- **What stays:** the list-cap settle (flow control, about 6 ms) and the descriptor heaps' round join (1.80 ms). Neither was removed. SYNC_FIRST only starts the round earlier.
- **Costs to be measured:** O3 and O4 are new waits, and their ms cost is **pending a run**. If the non-twin whole-heap copies (234 per frame across part edges) declare writes over served spans, O3 can serialize submissions.
- **Mutations:** m1–m6 were run with `cargo test` through tools\lock, and the sources were restored afterwards (`git diff` was clean).

## 5. Runtime check (VICTORY_TWIN_CANARY=1)

- **Sample:** after a sync, one random 4 KiB part inside the served spans, chosen to be GPU-read-only (`memclass::pieces`, **MEM-A29/A30, CP-A23**). The title bytes are compared with the twin bytes.
- **When they differ:** the 64 KiB page is asked. "Written since the sync" → `ahead` (legal). Otherwise → **`LOST`, which must be 0**. A Lost is warned at most 16 times, with its address.
- **Positive control:** on 1 in 8 syncs, before the copy, the first part of the first run is compared. `differ` **must be > 0**; if it is 0, the check is blind.
- **Log line (once a second):** `heap twin sync per frame (FA-TWIN-SYNC-2; ...)`, which carries covered, covered-after-lock, ahead syncs and ms, askings, write-through, ours, waits (ours and writers), writers sent, syncs with flights up, canary looked / same / ahead / LOST / in air, positive control looked / differ, and new placements filled. The descriptor switches print `the heaps' records' timing per frame (FA-TWIN-SYNC-2; ...)`, which needs `victory_gpu::descriptor=info`.

## 6. What a run should read (MAX)

1. Use `my-settings-twinsync.txt` (CRLF) against the COPY and TWIN runs (045200 / 045554). The pair should run focused, with `VICTORY_OWN_CPUS=off` (board 19:0x).
2. **Correctness first:** canary LOST = 0, and positive-control differ > 0. Look for any "twin" warn.
3. **Then costs:**
   - twin sync ms per frame (3.66 before) and askings per frame (150 before);
   - Covered / AheadSyncs;
   - WaitWritersUs + WaitOursUs (the cost of O3 and O4);
   - heaps_wait (1.80 before) and "on the GPU" (6.0 before);
   - ms per frame at matched draws.
4. **The answer is in the first 30 s of steady shop lines.** Stop the run as soon as LOST, the control and the wait ms are read.

## 7. Risks and limits (labelled)

- **Partly verified only (I_Lim).** `twin_order` (O3/O4) is not unit-tested because it needs a Host. It is covered by the counters and by the canary at runtime.
- **The O3 wait could eat the gain (U_Lim until measured).** Recommended follow-up: serve the cross-part runs from the twin in mode All, so fewer non-twin copies write served memory.
- **In-place descriptor reads (I_Lim, small).** If the title releases the whole heap in the middle of a round, an in-place read could touch freed memory. It is behind `VICTORY_SYNC_IN_PLACE`.
- **The canary samples; it does not prove (I_Lim).** It covers GPU-read-only parts at sync time, not at the card's read moment. Between them, O2's structural argument stands.
- **The +2.6 ms card-side cause (U_Lim)** is covered in §3.
- **No exclusions recommended.** Every item in the brief is in this work. The one not yet done is item 3's fix: explained, not fixed, with the reason in §3.

## Six-state row (this component)

| implemented elsewhere | ported | integrated | exercised | correctness tested | performance |
|---|---|---|---|---|---|
| Darner e3dc83a, in the user's live Darner config (log header 20261205-011228); its timing gain not measured by us | CODE: `548b5bba0` | CODE: exe built (see the WORKBOARD line) | pending (MAX's run) | unit + mutations: CODE. Canary: pending | pending |

## Deliverables

- Commit `548b5bba0` on `exp/twin-sync`.
- Check: `- 19:10 CHECK build-twin-sync 548b5bba0 vs base b61026de3: heap_twin 23/0; descriptor_sync 15/0; queue_behind 9/0; shadow 162/0; lock 217/0; NO NEW FAILURES; log check-logs\20261205-183354-build-twin-sync.log`. The groups heap_twin, descriptor_sync and queue_behind were added to `tools/check-groups.json`; before that, no group ran these tests.
- Exe: `W\rel045-dev2-check\cause-b1-rev\play-coolfox\victory-twin-sync-9d37c3df.exe`, sha256 `9d37c3dfc80fd34d063824784f5405cd8bf7853aa346bf1555fa5e9ffb972370`, 15,630,848 B. Built with `cargo build --release -p victory` through tools\lock (owner TWINSYNC2, 59 s).
- Settings: `W\rel045-dev2-check\cause-b1-rev\play-coolfox\my-settings-twinsync.txt` (CRLF). It is `my-settings-umapos-twin.txt` plus the switches in §2 and `victory_gpu::descriptor=info`.
