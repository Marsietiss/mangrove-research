# RT-CUBES-3: the S4 compare stage (host query vs the title's walk, ray by ray)

2026-12-06 16:47-, Opus 5.5. No game run by this task. Full text: `RT-CUBES-1.md` section 8.
Labels: MEASURED / CODE / KIT / EXA / GUESS; limits H_Lim / I_Lim / U_Lim.

- Branch `max/rt-cubes3` (worktree `build-rt-cubes3`, from integration f07c947d4), commit f3d890e4b (+ 0d5719c2e, test-only heap_twin fix), queued on the merge train.
- Switch: `VICTORY_RT_SITES=compare` (launch; default unset = off = byte-identical: no translation, key or bind changes).
- Built: the compare for the 6 sites without a candidate body (f607780a 2, 0873f80d 3, 32ed072b 1). Each walk is KEPT (the
  title's committed result unchanged); the ray E had is saved; at the walk's exit the host query traces it, plus a control
  query with instance mask 0 (must miss). One ray kind + one control kind per lane into a CPU-mapped counts buffer (root UAV
  u247), region 0 / region 1 by whether the dispatch's structure views found host top levels. Line every 120 frames:
  `host query vs title walk per frame (...): <VERDICT>; ... rays sampled = agree + differ (by kind) + not comparable (by reason);
  unaccounted N; control: ...`, then one line per program.
- NOT built: the 25 candidate-body sites of 36f04a4e, 3592426e, b58eb3ca, f22a76fc (need a renamed second copy of the
  body; I_Lim, size). In compare mode those programs translate with their walks and the line names them `not compared`.
- Waiver (the conductor's / user's, not a build blocker): the compare run needs the console structures
  (`VICTORY_BVH_BUILDER=1`), which holds `unified_back` at 0 against the FAST identity block: identity `none-diagnostic`,
  no frame time taken from it. Contract: SILENT (RT has no contract file; docs\contracts README sec. 6). Question for the user in
  RT-CUBES-1 sec. 8.5.
- Tests: see RT-CUBES-1 sec. 8.6.
- Also on this branch (conductor notices 17:00 / 17:18): `VICTORY_HOST_RT_BARRIER_FIRST=1` (launch, default 0), a UAV
  barrier before every host build batch, the next experiment for the 16:56 device hang (run 165544: hung at the first world
  frames, the rtbind line never printed; lead = a build into a REUSED host buffer with no barrier after the same list's traces,
  CODE + GUESS; the user's NULL-structure candidate is not supported by the code). And the ambient stand-in is held off when
  ScreenProbes f22a76fc runs as host queries (`RT_SITES=host`), with one log line. Details: RT-CUBES-1 sec. 8.8, 8.9.
- The arm (sec. 8.4): FAST + `VICTORY_BVH_BUILDER=1 VICTORY_HOST_RT=shadow VICTORY_RT_SITES=compare VICTORY_CARD_TIMES=1`;
  read `host query vs title walk per frame`: AGREE / DIFFER by kind with `control differ` > 0 and `unaccounted 0`.
- NOT OBSERVED: everything on the card (no game run): whether the compare pipelines are made, any agreement figure, the
  control firing in the game, the hang's cause, the ambient line.
