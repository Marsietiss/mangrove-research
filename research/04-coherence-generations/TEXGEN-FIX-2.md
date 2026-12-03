# TEXGEN-FIX-2: the re-review's P1-B and P1-A, fixed (build-texcam, max/texcam)

Worktree `build-texcam` on `max/texcam`, from the stacked head `604a25b00` (texgen2 + camfix).
Spec: `TEXGEN-REVIEW-2.md` (P1-B, P1-A, Q3). No game run, no push. Every cargo went through
`tools\lock` (owner TEXGEN-FIX2), `CARGO_INCREMENTAL=0`. Sources used first: the notes graph
(graphify-notes, road/shore/bar/prison spots), the review and fix notes, the worktree code (the
src-current code graph is stale for texgen/texture, as REVIEW-2 states), `docs/contracts` as named
below. Kit text copied nowhere. Exa not needed (the question is our own code and our own records).

## Commits (one per item)

| item | SHA |
|---|---|
| P1-B plant drop counter scoped | `21ab00327` |
| P1-A refresh_unlocked arms blind | `0b51433a7` |

Gate on the head, quoted (check.py, base 604a25b00):

```
- 16:58 CHECK build-texcam 0b51433a7 vs base 604a25b00: refreshclass 85/0; hostpoolcount 37/0; NO NEW FAILURES; log check-logs\20261203-165747-build-texcam.log
```

Release exe (tree clean at 0b51433a7, `cargo build --release -p victory` through the lock, 16:59):
`W\texcam2-exe\victory.exe`, 15,569,920 B, SHA256
`524E1AA596AF62CE97ECEF46E0D3C014B9C9D56581DEBC743AED1AC88B41DEE5`
(embeds `0b51433a7`, `check_plant`, `into guarded textures on passed-over turns`, `missed writers: `).
Fresh byte copies (hashes verified identical) in `cause-texcheck` and `cause-texplant`
`play-coolfox\victory.exe`. `cause-off`/`cause-hold`/`cause-split`/`cause-gen1` untouched.

## P1-B: the plant drop counter (21ab00327)

Contract: CP-A25 (a title store before the submit is in the bytes; no bookkeeping of ours may lose
it), TX.md:137 (the hot-hash policy). House rule: absence of evidence is never evidence of absence
(CONDUCTOR reachability / vacuous-zero). The review's finding: `PLANT_DROPPED` counted EVERY dropped
FILE bump, including reads into memory that is no texture's, so a still scene said `NOT CAUGHT
(this run is VOID)` with a sound check, and FILE writes guarded textures only while streaming.

Fix (the review's option 1, made at the asking rather than the bump, which is strictly stronger):
- Every FILE bump is still DROPPED in `check_plant` (the mechanism is unchanged). The dropped range
  is recorded apart in `PLANTED_BUMPS` (a `BTreeMap` by 4 KiB page, numbered off the SAME `CLOCK` as
  `BUMPED`, under the `BUMPED` lock for the number), cleared at `line()` (one window) and at `floor()`
  (off->on).
- The COUNT is made in `judge_turn_with`, at the asking the drop overlaps, and only when that asking
  is a guarded texture's backing AND the turn is one the check counts a miss on: `!exact && unwritten`
  (past the early Read), `asking.hashed && !changed && !exposed` (exactly the condition under which
  `hashed(true)` increments `TURNS[MISSED]`). A dropped bump over the range numbered after the number
  the texture held (`before`, sampled before `sample_with`) increments `PLANT_DROPPED` once.
- So a drop the turn reads anyway is NOT counted: a non-texture file read (no asking overlaps it), an
  exposed texture (partly mapped / >MANY_VIEWS / pending read), a journal-marked one (`unwritten`
  false), one never hashed. `NOT CAUGHT` (dropped>0, K=0) now means a real miss: a FILE write into a
  guarded texture backing that the generation passed over and the hash did not catch.
- The range put/walk are shared helpers now (`put`, `moved`), the same logic as the old inline code.
  The line says what dropped counts: `dropped D into guarded textures on passed-over turns`, and
  `NOT FIRED (no bump of that class into a guarded texture on a turn the generation passed over; ...)`.
- Lock order: `BUMPED -> PLANTED_BUMPS`, both leaves; `last` (texture) -> `PLANTED_BUMPS` as it already
  took `BUMPED`. Off, `check` and `1` take no new lock and make no new decision (byte-identical).
  `PLANTED_BUMPS` is touched only when `planted()` (the `check_plant` runtime value, in the shipping
  binary, not cfg(test)).

Tests (through `judge_turn`, the call site's function):
- `refreshclass_texgen_the_plant_is_caught`: the real-entry leg (a private allocation,
  `title_memory_written` + `kernel_writing`) now expects `dropped 0, NOT FIRED`; the CAUGHT, NOT CAUGHT
  (same-value write) and NOT FIRED legs kept.
- NEW `refreshclass_texgen_the_plant_counts_only_a_texture_drop`: (1) 8 FILE bumps into a private
  allocation -> dropped 0, NOT FIRED, no VOID; (2) a FILE bump into the guarded view on a passed-over
  turn -> dropped 1, CAUGHT, K=1; (3) an exposed texture (private asking) -> dropped 0; (4) a
  journal-marked texture (`unwritten:false`) -> dropped 0; (5) never hashed (`hashed:false`) -> dropped 0.
- Must-fail (quoted, single plant: the unscoped bump-time `PLANT_DROPPED.fetch_add` restored):
  `the_plant_counts_only_a_texture_drop` FAILED at tests.rs:509 "a non-texture file write is no miss:
  ... dropped 8 into guarded textures on passed-over turns, NOT CAUGHT (... VOID)";
  `the_plant_is_caught` FAILED at tests.rs:445 (dropped 2, expected 1). Restored, baseline 15/0.

Residuals (P2, documented, not blocking the plant): a planted write that writes the SAME bytes is
counted as a drop but cannot show as a miss (K=0 -> NOT CAUGHT); two textures sharing a backing could
count one drop twice; a drop late in a window whose asking falls in the next is not counted (the map
is cleared at the line) but K>0 still says CAUGHT. The kernel-write start bump is recorded before the
bytes land, but an asking during that window sees the blocks OPEN (exposed) and does not count it.

## P1-A: refresh_unlocked arms the sticky blind bit (0b51433a7)

Contract: TX.md:137, CP-A25. The review's finding: `refresh_unlocked` (texture.rs, the
`VICTORY_TEXTURE_NO_WAIT=1` kernel read while the runtime remaps, DEFAULT OFF) hashed and counted a
miss but never called `found_blind`, so a blind change seen there did not stick; once the hot window
expired and the views dropped, `1` passed the quiet texture over for good (permanent stale).

Fix (the review's smallest fix): in `refresh_unlocked`, when `last.hash != Some(hash)` and
`why == refreshclass::Why::TexUnmarked` (guarded && the journal saw no write), call
`crate::texgen::found_blind(&mut last.texgen)`, as the partial and in-place paths do. The site pin
(`the_texture_site_is_wired`) now counts 2 `found_blind(&mut last.texgen)` calls (the closure and the
unlocked refresh). Minimal: it arms the sticky bit; it does not extend `hot_until` (the closure's
extra nicety), the sticky bit is the safety property.

Test through the REAL path (NEW, in `texture/remap_tests.rs`,
`refreshclass_texgen_a_blind_change_in_the_unlocked_refresh_sticks`): a child process with a WARP
device, `NO_WAIT=1 FIRST_WAIT=0 GUARD=1 HOT=1 TEXTURE_GEN=1 VIEW_GUARD=0`; a 256x128 RGBA8 texture at
a 64 KiB index that is a multiple of 8 (a hash turn at frame 0 and 64), two views of one section.
First fill keeps the hash; the blind write goes through the OTHER view (VIEW_GUARD=0 so it is not
covered: no fault, no bump) while `title_memory_remapping()` is held, so `reading_range_now` is None
and the refresh reads through the kernel (`refresh_unlocked`); `UNLOCKED[0]` attests that path ran,
the staged bytes and hash are the new ones. After 64 `frame::test_advance()` (the hot window's end)
the quiet texture is still READ on its turn (SIZE bytes), twice.
- Must-fail (quoted, single plant: the `found_blind` call removed): FAILED at remap_tests.rs:322
  "a blind writer was found in it: never passed over again, left: 0, right: 131072" (the texture is
  passed over for good). Restored, baseline 16/0 (the WARP child ran, 1/0).

## Part B: the s3-texroute recipe (a count, not a timing claim)

`W\tools\bench\recipes\s3-texroute-0b51433a7.json`, modelled on `s2-texgen-604a25b00.json` but a
ROUTE fixture (`fixture.kind = moving`, `fixture.route` = 8 spots, per-spot `dwell_s`; bench.py
`cmd_run`/`pin`/`hold_for` cycle them). `claim: "count"`, NO timing arm, draw band wide [200, 20000]
(route scenes vary), camera not held/attested (`camera_required:false`, `cam_tol_deg:360`,
`cam_settle_tol_deg:180`, `cam_settle_s:3`) because teleports change heading and the claim is the
count. Arms: `check` (cause-texcheck) and `plant` (cause-texplant, `expect_fail:true`) only, both
exe = texcam2 (0b51433a7, SHA256 524E1AA5..DEE5). `order: [check, plant]`; warmup 120 s, window 300 s
(8 x 25 s = 200 s a cycle, ~1.5 cycles in the window). The zero counter regex matches the current
integer line `missed writers: (\d+) among (\d+)`.

Spots (real, recorded; provenance in the recipe question): shop front (-2029.14,-5326.99,5.98),
prison staircase (-2770.48,-2920.81,12.29), heavy (-2099.18,-5535.08,5.81), garage (-74.0,3598.1,3.8),
road artifact (-2292,-5547,3), bar cutscene (-1293,400,1.9), shore (-2023.96,-5120.31,2.02), old fixed
(-2058.0,-5257.83,5.99). The km-scale hops (local cluster <-> prison/garage/bar) evict and re-stream
the resident texture set, which is what the plant needs (Q3: FILE writes guarded textures only while
streaming).

- bench.py `--self-test`: OK, 155 checks passed.
- `bench.py preflight s3-texroute-0b51433a7.json --arm check`: **preflight OK** (exit 0, nothing
  launched; machine idle, no game, 21.0 GB free C:, 13.9 GB RAM free). `--arm plant` refuses only on
  order (the next run is check), as designed.

Reading rules for the run (unchanged from REVIEW-2, now with P1-B fixed): `check` passes only with
`missed writers: 0 among N`, N>0, hook reached, AND MAX reads `hash changed with generation moved:
M>0` (M=0 with K=0 = NOT EXERCISED). `plant` passes only with K>0 FROM A TEXTURE FILE WRITE; after
P1-B, `NOT FIRED` = the control was not exercised on a passable turn (re-run, the order logic re-runs
a VOID arm), `NOT CAUGHT` = a real miss (VOID). Do NOT take ms from any arm. `gen1` (`1`) stays
blocked until the streaming plant is CAUGHT and the check covers video/loading/streaming/heavy with
K=0, M>0 (and P2-C, the unbounded staleness for a late blind writer, stays on the record).

## Not done (outside this brief)
- REVIEW-2 P2-C (no staleness bound for a blind writer that first writes after the hot window on a
  quiet texture, inherent to `1`), P2-D, the DISTRUST leak, the `exposed()`->views lock pair not in
  LOCK_ORDER.md, the ON-state costs unmeasured, the off-state A/A not done. REVIEW-1 P2-2/3/4/5/7.
- The s3 recipe is written and preflighted, NOT run (no game launched by this agent).
- No independent review of this diff yet (the author's "done" is not a review); MAX reads it before
  any run, per CONDUCTOR step 6.
