# FAST-MANIFEST-1: three profiles + manifests for stack 420c79a9a (no game, no build, no push)

Resumed 12-06 04:0x (Sonnet, acct 4). The old thread is gone (`thread_not_found`), so the brief was rebuilt from the
board lines 03:4x, 03:5x and 04:1x, plus the user's identity-block addition. The old agent left nothing on disk.

## Delivered
- `tools\make_profiles.py`: generator; rerun it for every build (`--check` writes nothing)
- `rel045-dev2-check\cause-b1-rev\play-coolfox\profile-{reference,fast,audit}.txt` (CRLF), each with its identity
  block as `#@identity i/n` lines, plus `profile-{...}.identity.json` beside each
- `tools-ab\exp-stack-{reference,fast,audit}.json`, each with a top-level `identity` block (schema 1)
- `tools\PROFILES.md`: the profile rules and the identity block schema
- `notes\current\FAST-MANIFEST-1.generated.md`: the manifest (switch / value / role / present in the exe / why; runtime
  proof per mechanism; kept off, with labels; correctness limits)
- `tools\profiles_replay.py`: replays every activation pattern through `tools\bench\identity.py`'s matcher over logs

Identity, computed now: exe `rel045-dev2-check\cause-b1-rev\play-coolfox\victory-stack-420c79a9.exe`, sha256
`e2ac46a80103acb58a5962fa868c73e9cd589195c211df0e1fc846cfb73034be` (hashed from the file), commit `420c79a9a`
(in the exe's bytes; its log says `emulator 420c79a9a (max/stack-run)`).

## Checks (quoted)
- make_profiles: `wrote 3 profiles, 3 experiments, the manifest; sha256 e2ac46a8...; problems 0`
- The launcher's own findstr parse (lines 287-290 of Play-mangrove.cmd, run on each file): REFERENCE 28/28, FAST
  37/37 and AUDIT 38/38 VICTORY_ lines set, `SKIPPED=0`. `VICTORY_LOG` arrives whole. The longest line is 915 bytes
  (the identity is chunked: one line would have been 8050 bytes against findstr's 8191 limit on redirected input).
- `ab.py --dry-run`, all three: exe sha256 ok, one EXE line ok, effective_config 80/89/90 keys, all activations listed.
  The only `WOULD REFUSE` is `C: has 15.7-17.4 GB free (< 20)` while other sessions' cargo builds ran (2-5 processes).
- Replay (`profiles_replay.py`) over 033635 (FAST v0), 032253 (stack, ro twin, canary) and 194339 (twinsync-alias-perf):
  every pattern PASSES where its mechanism ran and was logged, and MISSES where it was off. Those misses are the
  must-fail cases: unified_back on the UNIFIED_BACK=0 run; heap_twin and the twin-sync patterns on the ro run; canary
  on the CANARY=0 run; cnf/honest on exe b04d3dcc.

## Findings (each one changed a profile or is recorded in it)
1. **FAST v0 (033635) ran a diagnostic it had switched off.** `VICTORY_MOD_MENU=1`, set by the launcher, times the prep
   stages whatever `PREP_SPLIT` says (`prepsplit.rs:52` `level_for(switch, menu_on())`). The log shows `prep_split=1`
   in 170 of 170 lines with `PREP_SPLIT=0`. Cost measured at 0.117 ms/frame (STATS-PLATE-2). FAST and REFERENCE now set
   `MOD_MENU=0`. The control port and the start state do not need the menu (`host/modmenu.rs:127-133`). CODE+MEASURED.
2. **FAST v0 had no runtime proof for 4 of its mechanisms.** `HEAP_SYNC_FIRST`, `SYNC_FINE` and `SYNC_IN_PLACE` log on
   `victory_gpu::descriptor`, which was not in v0's `VICTORY_LOG` (194339 had it: rounds first 18.7, in place 160.3).
   `LAZY_LAND` logs on `victory_gpu::lazy` (`lazy.rs:1016`, every 5 s), a target that no rig run has ever logged.
   Both targets were added (`descriptor::host=warn` keeps its 500+ per-view lines out). LAZY_LAND is U_Lim until a run
   shows its line. Note: `victory_gpu::lazy=info` also prints one line per copy turned lazy (`lazy.rs:379`); the volume
   is unknown, and the first run reads it.
3. **No runtime counter at all (I_Lim):** `PROT_STRIPES/PROT_LAZY/PROT_FORGET_BATCH` (`prot::cost()` is printed only by
   the ARCH-1 section line, `shadow/arch1_section.rs:573`). `WINDOWS_BAR_MB` (U_Lim: no line found). These are recorded
   as config-only in `identity.notes`; none gets a pattern that could pass without it. All are in all three profiles, so
   they do not move the FAST-REFERENCE delta. Fix: a per-frame prot line.
4. **Weak proofs, named as such:** `twin_join` (askings + the code's echo of `join_on()`), `sync_fine` (the code's echo of
   `sync_jobs()!=SYNC_PAGES`). Neither has a count of its own (I_Lim).
5. **The exe has no `build identity:` line.** The gate will refuse 420c79a9 with `IDENTITY_NOT_OBSERVED` (correct). The
   line is being added on FREECAM-KEY-1's build. Once that exe exists, rerun make_profiles.py with its path and commit.
   All six files and the manifest regenerate with the new hash.
6. **033635's exe is recoverable.** `check-logs\run-fast2-0336.out` holds ab.py's line `exe copy
   victory-t-stack-fast-shop.exe sha256 e2ac46a8...034be`, the same as victory-stack-420c79a9.exe, and its log says
   `emulator 420c79a9a`. (MAX 04:4x wrote that the hash was not recoverable.)
7. **LAND_CHANGED's plant and put-back probe have no off switch.** They run in FAST (033635: 196 pages probed, plant
   PASS). Recorded as a diagnostic that stays on; its cost is unmeasured and likely small (one plant per 128 compares,
   a probe of up to 32 pages).
8. **`VICTORY_FETCH_CHECK=1` (launcher default) is a correctness guard.** It refetches torn pieces, at a code-estimated
   3-4 ms per 96 MB of hashing (`host/torn.rs:33`). It stays on in all three profiles: it is a guard, not a diagnostic.
   A FAST arm without it needs the user's word.
9. **The twin's contract break is visible in FAST's own log.** `HEAP_TWIN=1`: "shader writes declared on the twin 48.7
   (1916.95 MB, ro: must be 0)" per frame in 033635. Recorded as a correctness limit (LD-A1 + MEM-A26).
10. **`TWIN_CANARY` in AUDIT changes no mechanism here.** `fills_new()` = AHEAD || JOIN || canary || late
    (`heap_twin.rs:1293`), and FAST already has AHEAD, JOIN and late submission. So AUDIT = FAST's mechanisms + instruments.

## Choices MAX/user may overturn
- REFERENCE = REF-PERF (12-05) + `CNF_BARRIER_FIX=1` + `HONEST_PACING=all`, so that FAST minus REFERENCE is the FAST
  mechanisms only. It is therefore NOT the 194807 number. The exact REF-PERF arm is profile-reference without those two lines.
- Kept OFF in every profile; each is in the exe. This is a recommendation, not an exclusion (Assigned scope rule):
  - ARCH-1 B1 (U_Lim: only run all-on, synchronous submission, check-bound)
  - L0 DMA/prompt (I_Lim: README rows 30/31 and RING-PUTBACK-1; the GPU_RO_LEAVES fix is not in this exe)
  - ARCH-2 BATCH/VERFAST/COPYFAST (U_Lim: never measured with the checks off or under late submission)
  - DNM (U_Lim: measured parity, never with the twin; exclusive with ARCH-2)
  - UMAPOS (I_Lim: measured loss of +14.9 ms)

  Candidate FAST-X launches, if wanted: FAST + ARCH2_{PARTS,BATCH,VERFAST,COPYFAST}=1 with the ARCH2 canary off; FAST + DNM.
  Neither has been run under late submission, so either may refuse or break.
- FAST keeps `HONEST_PACING=all`, a fix whose flip hold is ~15 ms per frame on the flip thread (033635). Its frame cost
  is not separated.

## Not done / open
- No game run (none allowed). The gate (BENCH-IDENTITY-GATE-1) is not finished in bench.py; ab.py already reads the
  blocks in its dry-run.
- The rig `my-settings.txt` is ABSENT (`my-settings.txt.aside-fast` sits there since the 03:36 run). ab.py runs rely on
  that. Restoring it is MAX's call.
- C: had 15.7 GB free at the dry-run (below the 20 GB rule).

## Sources
Board lines 3373-3452 + tail; run logs 033635, 032253, 194339; code on max/stack-run 420c79a9a (build-stats-plate:
prepsplit.rs, modmenu.rs, descriptor.rs, lazy.rs, heap_twin.rs, landchanged.rs, host/torn.rs, prot.rs);
tools/bench/identity.py (schema). Graphs: graphify-code/kit/notes and Exa were not used. The MCP servers were still
connecting at the start, and the work is config/log/code reading of named sites, which `rg` on the exact worktree
answered (the graph snapshot is src-current, not this stack branch). The kit: no title-visible behaviour was changed;
the contract rows are cited from docs/contracts/README.md.
