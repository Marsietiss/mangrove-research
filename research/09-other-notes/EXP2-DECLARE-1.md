# EXP2-DECLARE-1: the four exp2 switches declared (2026-12-01)

Branch `max/exp2-declare` in `build-exp2-declare`, on `exp/exp2-patches` e9129ed77.
Clears the check.py NEW failure `switches::tests::every_victory_variable_read_is_declared`
(exp2 lineage: "declare DESC_MIRROR_CAP, SKIP_UNREAD_TWINS, THIN_PEEPHOLE(_COPIES)").

## Why it failed
`every_victory_variable_read_is_declared` (crates/victory-gpu/src/switches/tests.rs:258) requires
every whole `VICTORY_*` string literal read in shipped code to be declared: a `Live`/`Custom`
switch, or `victory_core::launch_var!("NAME", "default", "what")` beside its read; otherwise it must
be on `docs/switches-unregistered.txt` (that list only shrinks, and a new read may not be added).
The three exp2 commits (be282cdf4, 7bdcf2bc0, e9129ed77) read four variables with no declaration
and no list entry.

## The declarations (launch-only, all read once through a OnceLock; unset = off)
| variable | file:line of the read | default | what it does |
|---|---|---|---|
| VICTORY_DESC_MIRROR_CAP | crates/victory-gpu/src/descriptor.rs:801 (`desc_mirror_cap`) | 0 | heap sync asks for changed pages of the slots that have host counterparts only; off = the whole heap, as before |
| VICTORY_SKIP_UNREAD_TWINS | crates/victory-gpu/src/descriptor/host.rs:4659 (`skip_unread_twins`) | 0 | a list view's raw twin left unmade where nothing reads it; off = made as before |
| VICTORY_THIN_PEEPHOLE | crates/victory-gpu/src/list/thin.rs:811 (`peep_on`) | 0 | the peephole drops list calls that change nothing and empty barriers; off = every call made |
| VICTORY_THIN_PEEPHOLE_COPIES | crates/victory-gpu/src/list/thin.rs:827 (`peep_copies`) | 0 | with the peephole, contiguous buffer copies in one window join; off = not joined |

Kind: launch for all four (`std::env::var_os(...) == "1"` read once, `OnceLock`; VICTORY_AB can
still flip VICTORY_THIN_PEEPHOLE in diagnostics builds, which is a separate variable). None is a
menu/registry live switch, so no golden table (switch-order.txt, menu-table.txt, perf-registry.txt)
changes; off = byte-identical path, no behaviour touched. Declarations only: no read site changed.

## Verification
`python -I tools/check.py build-exp2-declare --groups menu,reuse --base 2f35691b6`
(menu runs `switches::`/`host::modmenu`/`perf::`; reuse covers the changed descriptor/host.rs path;
2f35691b6 = exp2 ancestor before the three switch commits, its menu/reuse base results were cached).
The run was made with these edits uncommitted; commit 2649b7f28 contains exactly that tree
(`git status` clean after it), so the result stands for the commit.

```
group  passed  failed  new  known  note
menu   151     0       0    0
reuse  0       0       0    0
- 22:27 CHECK build-exp2-declare e9129ed77+dirty vs base 2f35691b6: menu 151/0; reuse 0/0; NO NEW FAILURES; log check-logs\20261201-222508-build-exp2-declare.log
```
`test switches::tests::every_victory_variable_read_is_declared ... ok` (log line 147).
No exe built, no game launched, switch behaviour unchanged.