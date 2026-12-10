# LANE-PAR-2-FIX-1: check mode's 394-467 ms a frame (Opus 5.5, 2026-12-07)

Full section: notes\current\LANE-PAR-2.md, section "LANE-PAR-2-FIX-1". Commit 01b693f88 on max/lane-par2.

## Scope table
| id | status | evidence |
|---|---|---|
| S1 | done | Cause: the check's judge reads back windows in card memory the CPU maps across the bus (below). Fix: such copies are never judged, counted apart. Must-fail test `lanepar2::tests::the_check_never_reads_a_copy_in_card_memory_the_cpu_maps`: fails with e836825db's judge-every-span `check_front` (`logs\lane-par-2-fix-1-mutation.log`, 1 FAILED, "the check read a window in card memory the CPU maps (early)"), passes on the fix (`logs\lane-par-2-fix-1-test1.log`, 30 passed incl. lanepar + queue::behind). Off path untouched. Game confirmation pending: the next launch (lines below) |
| S2 | done (answers); the remaining 25.6/f not handed is NOT built: I_Lim, smallest change named | Mode 1 does not run the judge (CODE). NotHanded at the menu = LANE-PAR-1's own split (CODE + MEASURED). In gameplay stage 2 is handed at the same moments as LANE-PAR-1, so ~17.9 of 46.4 entries a frame can be prepared ahead (GUESS from LANE-PAR-1's MEASURED split) |

