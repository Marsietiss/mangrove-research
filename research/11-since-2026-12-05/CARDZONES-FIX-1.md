# CARDZONES-FIX-1: the CARDZONES-REVIEW-1 findings on max/cardzones (VICTORY_CARD_TIMES)

12-06. Implementer: Sonnet (resumed after the acct-limit stop of 12-05 23:35). No game, no push, no posting.
Worktree `build-cardzones`, on ca72a8793. Review: `notes\current\CARDZONES-REVIEW-1.md`.

## Contracts
SILENT. A host-side instrument: it touches no title memory and changes no fence or order. It adds card work on the queue the
title's lists run on (timing only). The run with the switch off is the control.

## P1
| finding | answer | test |
|---|---|---|
| P1-1 zeros never observed | read counts per observer (title lists, direct brackets, copy brackets); a group, the attributed sum, UNATTRIBUTED, "between recorded lists", "draws by targets", the PC-memory stretches and the bound views print NOT OBSERVED when nothing could see them; with title lists but no direct bracket, UNATTRIBUTED says our own lists' time is in it; `Summary` fields are `Option` | `groups_never_observed_say_so_and_are_not_zero` |
| P1-2 given-up bracket slot sent again | a bracket given up with unseen stamps is retired (never handed out), counted, "bracket slots retired N" in the line | `a_retired_bracket_is_never_handed_out_again`, and the WARP test (round the ring twice) |
| P1-3 WARP test built the submission by hand | goes through `bracket()` / `register` / `read_pending` (`finished`, `sum`, `give_up`); asserts the order [before, the call's list, behind], nothing read before the card ran it, a 128 MiB copy against an empty bracket, the never-run one given up and retired | `warp_a_bracket_times_known_work_and_an_empty_one_reads_nothing` |
| P1-4 not in the gate; silent pass without a device | group `cardzones` in `tools\check-groups.json` (16 tests, single-threaded); device tests, the off test's host part included, panic `NOT EXERCISED` | the group |

## P2
| # | finding | answer |
|---|---|---|
| 1 | block reuse, no test | test `a_reused_blocks_old_stamps_are_not_taken_for_new_ones`. NOT changed: a given-up title recording still returns its blocks; a very late run could then write into another recording's blocks (wrong numbers only, slabs are never freed). I_Lim: retiring them would cost stamp memory on every list closed and never run |
| 2 | NO_MEMORY mixed | separate `brackets skipped` counter |
| 3 | PENDING grows without presents | capped at 16384; the oldest given up and counted ("dropped over the pending cap") |
| 4 | hook cost not fully counted | NOT fixed: `vertex_bound`'s per-bind lookup and lock stay outside "hooks ms". The off control measures the whole cost |
| 5 | one tick frequency for two copy queues | NOT fixed: one adapter, same queue type; equal frequency is a GUESS (U_Lim) |
| 6 | lock order; first-call ring creation | lock order in the module doc (no LOCK_ORDER.md in this worktree); `cardzones::ready()` makes the direct ring before `QUEUE_ORDER` at the relay's fetch, and at the first present. The copy ring is still made at its first call (not under `QUEUE_ORDER`) |
| 7 | no contract line | above, module doc, commit |
| 8 | `mark_now` opens a recording on any list | NOT fixed: no path marks a closed list today; a closed-list sentinel would also block marks on a reuse path that does not pass `HostList::reset` |
| 9 | vacuous off assertion | uses a one-element slice |

## Mutations
Each applied alone to the committed source, `cargo test -p victory-gpu --lib -- cardzones:: --test-threads=1` through the lock, source put back byte-identical (cmp SAME):
| mutation | result |
|---|---|
| M1 the before and after stamps of `bracket()` swapped | CAUGHT: `warp_a_bracket_times_known_work_and_an_empty_one_reads_nothing` ("the stamp BEFORE the work is not first") |
| M2 `give_up` releases an unseen bracket slot (retire -> release) | CAUGHT: same test ("and its slot is retired") |
| M3 reused block: old stamps count as new (the `olds` comparison dropped) | CAUGHT: `a_reused_blocks_old_stamps_are_not_taken_for_new_ones` |
| M4 an unobserved group prints a number | CAUGHT: `groups_never_observed_say_so_and_are_not_zero` |
All 4 fail with 15 passed / 1 failed; unmutated: 16/16.

## Check
`python -I tools\check.py build-cardzones --base b4ea9748c` (01:10, source unchanged since):
`- 01:10 CHECK build-cardzones ca72a8793+dirty vs base b4ea9748c: hostcopy 11/0; hostpoolcount 0/0 (NO TESTS RAN); shadow 180/0; replan 23/0; ladder 0/0 (NO TESTS RAN); foxcopyup 4/0; cpuonly_count 0/0 (NO TESTS RAN); heap_probe 0/0 (NO TESTS RAN); blockcount 0/0 (NO TESTS RAN); readcensus 0/0 (NO TESTS RAN); looksquiet 0/0 (NO TESTS RAN); refreshclass 0/0 (NO TESTS RAN); coz 0/0 (NO TESTS RAN); arch2 71/1 (1 known); cardzones 16/0; NO NEW FAILURES; log check-logs61206-010116-build-cardzones.log`
The `cardzones` group now runs: 16/0. The "NO TESTS RAN" groups are other groups' filters that match nothing in this worktree (same as on the base); they are not part of this change.
Commit: dba8eceef on max/cardzones (MAX <max@local.invalid>).

## Exe
`rel045-dev2-check\cause-b1-rev\play-coolfoxictory-cardz-DF949871.exe` (release, dba8eceef, 15,964,160 B, built 02:23 through the lock) + `my-settings-cardz.txt` (CRLF 25/25, `VICTORY_CARD_TIMES=1`). The older `victory-cardz-E3FA70BD.exe` (ca72a8793, before these fixes) is stale: do not run it.

## For the run (not run here)
- Settings: `rel045-dev2-check\cause-b1-rev\play-coolfox\my-settings-cardz.txt` (CRLF, `VICTORY_CARD_TIMES=1`, `VICTORY_LOG` has `victory_gpu::host=info`, the target of all four log sites).
- **The instrument's own cost (control):** at the same spot, the same exe with `VICTORY_CARD_TIMES=0`: compare the card's clock line's busy % and ms/frame, on against off. If "on" is heavier by more than the noise floor, read the per-kind split as skewed. The card's cost of a stamp is not in the line's overhead figures.
- Lines that answer: `card times per frame ... TOTAL card busy ... attributed ... UNATTRIBUTED`; `read: N title-list recordings, N direct-queue brackets, N copy-queue brackets`; `brackets skipped`, `bracket slots retired`, `dropped over the pending cap`; the startup line `the device supports / does NOT support timestamps on copy queues`.
- A figure beside a nonzero "brackets skipped" is partial: those calls went out untimed and their time is in UNATTRIBUTED.
