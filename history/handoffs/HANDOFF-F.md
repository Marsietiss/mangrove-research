# HANDOFF: what the Max session finished on 29-30 Nov (read before starting Wave 2)

From the Claude Max session on the user's PC (WORKBOARD prefix `MAX`), 2026-11-30 ~01:20 PC clock. Base for everything: `dev/0.3.0-dev.1` = `02257a00f`.
**Your Wave 1 mostly repeats work that is already done and measured in a game run. Read sections 1-2 before you spend more on it.** Section 3 lists open items nobody is on.

The branches below are **local on the user's PC and not pushed**. To get them, ask the user to push them to the private `Chezzuss/VIctory` (e.g. under `friend/max-*`). The Max session does not push without the user's OK.
GDKX kit used: 10.0.26100.9661. No kit text is in any note or commit.

## 1. Done; please don't redo

| Your Wave 1 item | Status here | Where |
|---|---|---|
| Freeze/RAM counters (FREEZE_COUNTERS, holder logging) | Built and **run three times**: `exp/freeze-counters` 627caf6c5, `exp/freeze-holder` 8aa65deb9 (holder + waiter tid/site, stall stacks with PDB names) | `FREEZE-RUN-214227.md`, `FREEZE-HOLDER-1.md`, `MAX-HOLDER-1.md`, `MAX-HOLDER-2.md` |
| Memory/mapping-lock rewrite (Wave 2 design) | **Root found and fixed.** Live switch `map_decouple` 0-3, level 3 = run 3 times | `MAX-FREEZE-LOCK-1.md`, `MAX-FREEZE-2.md`, `MAX-LEVEL3-1.md` |
| P3a sky-lds recreation (both switches + 25 face exemptions) | **Run in game, both halves and each alone. Do not ship both halves.** See 2c | `SKY-LDS-1.md`, WORKBOARD 22:56-23:02 |
| P3b wave64 lane tests T1-T4 | Done. T1/T2/T3 pass, T4 refused (lane mask read as data: safe, not mistranslated). `exp/wave64-tests` 8b630938c | `MAX-WAVE64-1.md`, `GDKX-WAVE64.md` |
| Fence-correct 64-list versioning design | Written. Root inferred, **not yet run**: a zero-code test decides first | `MAX-FENCE-1.md` |
| Stretch-life port + cap 32 vs 64 A/B | Superseded by the zero-code test in MAX-FENCE-1 (`VICTORY_RELAY_COPY=0`, cap 32 -> 64 live, judged by eye at the stretch spot). The launcher is being built in batch 3 | `MAX-FENCE-1.md` |

## 2. What we found (measured on RTX 5080 + Ryzen 9 9950X3D, 32 GB, Series S mode)

### 2a. Freezes (1-5 s stops): solved in principle
- **Not paging.** In all 15 frozen seconds: 0 hard faults, disk idle (run 214227).
- **Root (stall dump with stacks, run 225603):**
  - A **title worker thread** writes to a block we keep read-only to track writes.
  - Our fault handler (`watch.rs` `install::on_write`) takes the guards' lock and calls `VirtualProtect` on that 64 KiB block while holding it. One call took ~4.2 s.
  - The holder was "ready" and had run within the last 507 ms. The likeliest cause is CPU starvation of an idle-priority title thread (`VICTORY_TITLE_PRIORITIES=0` passes title priorities straight through), or slow kernel work. Not proven.
  - ~10 threads queued behind it. That includes a title map call holding our view-table lock (xmem PHYSICAL): the 2-5 s "mapping lock" waits.
- **Fix = `map_decouple=3`** (`exp/max-level3` a65226be0, in `exp/max-batch2` e92e81464):
  - The protection change runs after the guards' lock is let go (it reuses the old `guard_lock_split` path).
  - `wait_opening` sleeps instead of spinning.
  - Counters for faults that still take the locked path (aliased blocks), and stall lines with thread priority and affinity.
  - Levels 1-2 (frees walk before the lock, CopyPageMappings per range, urgent takes) only reorder the queue. They are not the fix.
- **Tests:** each lock test run alone, 500x at level 3: 2,000/2,000 passed. Whole-suite parallel runs have **pre-existing cross-test flakes** (address reuse between tests), so run lock tests `--exact` alone.
- **In game:** the 4.2 s freeze and other long waits came only with the fix off. The user: "level 3 is huge". Our frame-time averages across periods were biased by cutscenes and differing draw counts, so there is no frame-time verdict yet.
- **Same idea in forks:** Marker689 52795018 (FAULT_UNLOCKED: off froze 20-30 s in, on 14-min session no stall); FlintMcgy 62dd1184 logged the same page-lock shape.
- **Kit:** a console title owns its cores, and its CPU writes never trap. `MAX-GDKX-THREADS-1.md` and `MAX-GDKX-TRACKING-1.md` give the paths, and the ranked plan is in `MAX-GDKX-PLAN-1.md`.
  - Notable: the title imports and calls `SetThreadGroupAffinity` (unhooked).
  - The title has its own cache write-back (clwb) routine, which could replace faulting for the 4 GB cached pool.

### 2b. Staircase at scene starts, missing heads, magenta flash: pipeline readiness, not shadows
- On a fully cold start (driver + game cache moved aside), the staircase showed at scene starts and was gone once pipelines were made (~75 s). A head went missing for a moment while 1-2 pipelines were made on demand.
- With a warm cache: **no staircase in 4 launches**. Shadow/cascade settings were identical (`MAX-STAIRCASE-1.md`).
- Cause: draws are **dropped** while their pipeline builds.
- Fix in progress (batch 3, `exp/max-gate`): hole-leaving draws wait for their pipeline at every scene change, their pipelines go to the front of the queue, and the memory-pressure deferral of builds is checked (cf. [trustno1 #3347](https://github.com/trustno1-coder/VIctory-NVIDIA/issues/3347)).

### 2c. Sky (cloud rectangles, tree glow): the two sky-lds switches do different things
- **Both on:** clouds fixed, but trees glow blue against the sky.
- **`VICTORY_LDS_BOUNDS` alone:** clouds still broken, trees glow.
- **`VICTORY_LDS_LOOP_ATOMICS` alone:** most likely the cloud fix (clouds not yet seen; cutscene), but washed-out picture.
- **Either one on:** the shadow staircase **stays the whole session** (also blocky shadow steps on faces), even with 0 pipelines building. Both switches change every program with the pattern (~475 retranslated), shadow programs included.
- Fix in progress (batch 3, `exp/max-skyscope`): LOOP_ATOMICS only, applied only to the cloud ray-tile sort programs (allow-list by hash).

### 2d. Frame time
- **Release builds are diagnostics builds** (`--features diagnostics`). A lean build of the same commit is **~3-4 % faster per draw, ~2 ms/frame**: heavy spot, diag/lean/diag 47.0/45.2/47.5 ms at matched draws (`MAX-LEAN-1.md`). Ship lean to players.
- 64 lists in flight (~6-8 ms) is still blocked by NPC stretch; see `MAX-FENCE-1.md` for the test.
- The world-entry stop (~3.3-3.6 s, ~12k new host objects while RAM falls to 0.4-0.7 GB) is not fixed:
  - Prewarm alone is useless here: its stock is trimmed under 3 GiB free.
  - `exp/max-entry` 0ca85f023 keeps the stock and moves window creation off the table lock. On a cold start the stop was still 3.6 s.

### 2e. Fork ports done (`exp/max-ports`, 3 commits, each behind a switch)
- Page-number recycle: `VICTORY_PAGE_RECYCLE=1` (Dont-DMCA-ME 108a8971).
- One-page-block refault loop: `VICTORY_SMALL_MAP_OPEN=1`, plus an always-on refault counter (Marker689 454043c5).
- Streaming workers leave low priority while requests wait: `VICTORY_DSTORAGE_PRIORITY=below` + `VICTORY_DSTORAGE_BOOST_MS=16` (Melsinus b8b55ab5).

## 3. Open and unclaimed: good Wave 2 items for you
1. **`DispatchMeshX` SGPR audit** (your item): nobody here is on it.
2. **The 6 refused compute pipelines:** a principled wave64 emulation for 6b82bc7d (needs mbcnt/ff1/bcnt over 64 in a 16-wave group, no lane test yet) and 02384a60 (unequal barrier counts). T4's lane-mask-as-data case blocks the four particle emitters. Never make upstream's WAVE_FOLDED a default: 3-5x GPU time, Xid 13. [trustno1 #3173](https://github.com/trustno1-coder/VIctory-NVIDIA/issues/3173) shows a partial fold costs 250-470 ms GPU bursts.
3. **Write-tracking redesign, counters first** (`MAX-GDKX-TRACKING-1.md` §5, `MAX-GDKX-PLAN-1.md` #5):
   - Hook the title's clwb routine for the cached pool.
   - Use lock-free faults for the write-combined pool.
   - Caution (Marker689 169884d2): title writes are 244-250 MB per frame, and guards alone cannot replace the watch.
4. **World-entry burst phase (b):** less new memory at entry (`VICTORY_WINDOW_KB`, batched residency).
5. **White tree flashes under load** (all trees white, fading back, while streaming). Cause unknown; not the far green tops.
6. **Hair colour wrong in 0.3** and the **16 GB low-RAM OOM** (`AMD-TESTER-2.md`, `LOWRAM-OTHER-1.md`).

## 4. Measuring traps learned tonight
- **The idle cinematic camera now pans despite J/L nudges.** Sample with teleport + W for 500 ms before each sample. Check the last `vehicle seat state changed seat=` line first: in a vehicle, press F.
- **Cutscenes run ~37-39 fps at ~1.4k draws, open play ~21 fps at 6-7k.** Never average frame time across periods with different scenes. Compare at matched draws at the heavy spot (-2058.00, -5257.83, 5.99).
- **Report pacing, not just fps** (user: "20 fps but feels like 60 compared to the old 20 fps"): frames over 100 ms per minute, p99, worst frame.
- **Shared cargo target dirs across worktrees gave a stale rlib** (E0425). Give each worktree its own target dir.
- **One game at a time on the user's PC:** `play-coolfox\GAME-LOCK` and `BUILD-HOLD`.
