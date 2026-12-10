# DESC-MARKS-1: the title's descriptor stores mark their slots (COUNT STAGE ONLY)

2026-12-06, Opus 5.5. No game launched. Brief: `notes\process\WHIPLASH-PORTS-BRIEF.md` sec. DESC-MARKS-1; source: `notes\upstream\WHIPLASH-HUNT-1.md` F1; context `notes\current\DESC-BOOK-1.md`.
Branch `max/desc-marks` (worktree `W\build-desc-marks`) from integration 14d43b85a. Switch `VICTORY_DESC_MARKS` (launch; default `0`).
Labels: MEASURED / CODE / KIT / CLAIM / GUESS. Limits: H_Lim / I_Lim / U_Lim.

## 0. Short answer
- Built (CODE): `VICTORY_DESC_MARKS=count` patches the title's six descriptor-record stores (+0x4d9efd0 graphics, +0x4eec8e0 compute, three loops each) so each also marks its slot in maps of ours; our own descriptor calls mark too. The heap sync's page scan is NOT changed: it only hands the slots it found changed to a classifier, which splits them into marked / NOT marked per round and prints one line beside the sync line.
- All six sites are byte-checked BEFORE anything is written; one differing site refuses the whole mechanism (nothing written, `REFUSED` line at launch and `observer NOT ARMED (REFUSED: ...)` in every line). Whiplash-AMD patched site by site.
- No live mode (`=1` parses as off). Nothing measured yet: every game-side number is from a run still to come.

## 1. Sources used
- Code graph: `graphify explain descriptor.rs::mirror_in` (callers: `mirror`, `mirror_run` only = all our descriptor calls funnel there; used for `mark_ours`). The rest read in the worktree at the lines named.
- Notes: WHIPLASH-HUNT-1 F1, DESC-BOOK-1 (whole), WORKBOARD grep for DESC_MARKS / PORT_DESCRIPTORS (absent before 18:49).
- Archive (read only, nothing executed): `Whiplash-AMD\crates\whiplash-loader\src\descriptor_sites.rs`, `whiplash-gpu\src\port_descriptors.rs`, `apps\whiplash\src\run.rs` L400-415. GPL-3.0-or-later: sites, stub and its test ported with credit (commit message).
- Contracts: CP.md (CP-A13), WT.md (A1, A3), MEM.md (A32). Kit: not opened: no console guarantee is in question (patching host-loaded title code is outside what the kit describes; SILENT, sec. 3). Exa: not used: no D3D12 / driver behaviour involved.

## 2. What is built
| file | what |
|---|---|
| `crates\victory-loader\src\desc_sites.rs` (new, windows) | `SITES` (6 windows: offsets + expected bytes), `lea_of`, `stub`, `verify` (no write), `apply` (all or none: verify, build and place all stubs, then write; a protect failure puts back the ones written). Stub = the original store first (same registers), then `push rax/rdx/rcx`, slot = (addr - start)/32 if inside, mark slot byte + 128-slot chunk byte, else `inc qword [marks+64]` (stores outside), pops, `jmp` back. Flags clobbered: every window ends in `movzx` + `cmp` (part of the compared bytes). |
| `crates\victory-gpu\src\descmarks.rs` (new) | switch parse; `Marks` cells (repr C, align 64, 128 B: start, len, slots, chunks; outside count at +64 on its own line); `adopt` (first placed shader-visible VIEW heap, only if stores were patched), `let_go`, `mark_ours`, `take`, the per-round classifier `Book::round` with a one-round carry, the line. |
| `crates\victory-gpu\src\descriptor.rs` | `create_heap`: adopt placed view heap; `Heap::drop`: let_go; `mirror_in`: mark_ours (one atomic load while nothing is adopted); `sync_heaps`: when counting, each part pushes `(slot, new record is a view)` for the slots `Copied::changes` returned; after the parts joined and BEFORE `drop(copied)` (rounds of one heap in turn), `descmarks::round`; line printed after DESC-BOOK's. |
| `apps\victory\src\run.rs` | before `write_sites`: if on, `desc_sites::apply`, result to `descmarks::hooked`. |
| `crates\victory-hle\src\lib.rs`, `victory-gpu\src\lib.rs`, `victory-loader\src\lib.rs` | module lines / re-export. |

Off path (CODE): no patch, no adoption; per heap per round one `on()` check; per `mirror_in` one atomic load of a 0. Not byte-identical machine code, behaviour identical.

### The classifier (per round of the marked heap; marks taken after the pages were compared)
- changed = marked and changed + EARLY (marked the round before and unchanged then: store after that round's page read) + deferred.
- deferred of the round before = LATE (marked this round: page read after the store, mark taken later) + MISSED view records + MISSED not views + missed planted.
- marked = marked and changed + marked and unchanged (same bytes rewritten, or a page the watch tells next round).
- `unaccounted` (both) must be 0.

## 3. Contract map
| rule | kept / broken / SILENT | why |
|---|---|---|
| CP-A13 (the layer may not skip re-reading a slot without a stamp) | KEPT | the scan is unchanged; marks are only compared. The marks are exactly the "stamp" CP.md L94 says is missing: a later live mode would rely on them, and this count is the evidence that it may (MISSED = 0 on real configs). |
| MEM-A32 (descriptor heap memory is the title's) | KEPT | nothing written to title data memory; the stub's store is the title's own store. |
| WT-A1 (no title thread blocks / fails on our bookkeeping) | KEPT | the store runs first in the stub with the title's registers: a guard fault is the same fault (`titlewrite` decodes at the stub's RIP; an undecoded one opens the block as before). Timing only. |
| WT-A3 (genuine access violations reach the title unchanged) | AT RISK (I_Lim) | a GENUINE fault at a patched store now has RIP in our stub, which has no unwind info: an SEH unwind from there is not the one from the title's function. Same for stack walks (STALL_STACKS) through a stub. Fix if needed: register unwind info for the stub region (`RtlAddFunctionTable`). Not done. |
| title code bytes | SILENT | contracts and kit do not cover a host patching title code; a title reading its own `.text` would see `jmp` (title-visible in principle). Same class as existing `write_sites` / `frame_rate` / CNF hooks. Not counted. |
| where the marks live | not title-visible (CODE) | `Box::leak` of host allocator memory + a static of ours; the only title-side code touching it is our stubs. Stub code memory: `stubs::near` (VirtualAlloc within ±2 GB of the image), as `write_sites`. |
| design rule "title wins" | stricter than contract | all-or-nothing refusal on any byte difference. |

## 4. The line (once per sync line, per frame)
`descriptor store marks (DESC-MARKS-1, VICTORY_DESC_MARKS: count=1 plant=..; count only, the scan is unchanged; per frame): observer ARMED (6 of 6 stores patched; heap 0x..., N slots) | NOT ARMED (...); rounds of the marked heap ..; ADMISSION changed slots .. (view records ..) = marked and changed .. + EARLY .. + deferred .., unaccounted .. (must be 0); deferred of the round before .. = LATE .. + MISSED view records .. + MISSED not views .. + missed planted .., unaccounted .. (must be 0); marked .. (by the title's stores ..: positive control; by our calls only ..) = marked and changed .. + marked and unchanged ..; plant: marks dropped .., of them changed ..; stores outside the marked heap .. (approximate); changed in heaps without marks .. in .. rounds (k other placed view heaps seen); classifying .. ms`
A zero is told from no observer: the observer state is on every line, and "by the title's stores" counts the stubs firing.

## 5. The ONE run arm (measured config: Series X + `VICTORY_HOST_RT=shadow` + `VICTORY_RT_SITES=host` + `VICTORY_HOST_RT_BARRIER_FIRST=1` + DLSS balanced, pinned shop pose)
Arm: `VICTORY_DESC_MARKS=count+plant` + `VICTORY_DESC_BOOK=count` (can share the DESC-BOOK arm-1 launch; both count only). `plant` drops marks only from the classifier's view; it changes nothing the title or card sees, so one arm carries both the answer and its control.
Answers (first ~60 s of draws are enough):
1. Launch stdout: `DESC-MARKS-1: 6 of 6 descriptor record stores ... patched` (else `REFUSED: <why>`: stop, the build is not ours).
2. Log: `DESC-MARKS-1: the title's placed view heap whose slots the stores mark` (start, count).
3. The line: observer ARMED; `by the title's stores` > 0; both `unaccounted` 0.
4. THE QUESTION: `MISSED view records` per frame vs `changed slots (view records)`. 0 (or a small explained number) = the six stores + our calls are every writer of views into the heap: live mode is worth building. Large = another writer exists (U_Lim which one).
5. Adoption check: `stores outside the marked heap` ~0 and `changed in heaps without marks` small; if large, the tables go to another heap (first-placed adoption wrong: I_Lim, fix the choice).
6. Control: `plant: marks dropped` > 0 AND `missed planted` > 0. If `missed planted` stays 0 with drops > 0 of changed > 0: classifier broken, the arm proves nothing. If `of them changed` = 0: NOT EXERCISED.
7. Cost of the count: `classifying .. ms` and the sync line's ms vs DESC-BOOK arm 1 / ledger.
Stop as soon as 3-6 are read on a few lines.

## 6. Tests (through `tools\lock`, owner DESC-MARKS-1)
`cargo test -p victory-gpu -p victory-loader --lib -- descmarks desc_sites` and `cargo check -p victory`: result in sec. 8 (appended when the lock run ends; logs `W\logs\desc-marks-test.txt`, `desc-marks-check.txt`).
| test | holds | must-fail |
|---|---|---|
| `desc_sites::the_sites_lea_their_stores_address` | the six stores decode; each window ends movzx + cmp | other forms rejected |
| `desc_sites::a_hooked_site_stores_and_marks_its_slot` | each window run plain and hooked: same record stored, same registers, slot + chunk marked; outside: nothing marked, outside count +1 | - |
| `desc_sites::one_differing_site_refuses_all_of_them` | one byte off in site 4 of 6: `Differs`, NOTHING written; fixed: all 6 hooked | fails on Whiplash-AMD's per-site apply (5 written) |
| `descmarks::a_changed_slot_never_marked_is_missed` | unmarked changed slots end as MISSED (view / not view) | fails if unmarked were counted as marked |
| `descmarks::every_changed_marked_slot_is_marked_and_changed`, `a_mark_a_round_early_or_late_is_a_race_not_a_miss`, `the_plant_is_caught_apart_from_real_misses`, `the_maps_are_taken_ascending_and_cleared`, `the_line_says_whether_the_observer_is_armed`, `the_switch_parses_and_an_unknown_token_is_off` | classes, carry, plant, take, line, parse | plant caught apart from real misses |

## 7. Not verified
- Nothing ran in the game. The site bytes match Whiplash-AMD's / CNF's table for b99f876b (CLAIM, ours = that build per CNF-SCAN-FULL-1); the launch's verify is the real check.
- Adoption = first placed shader-visible view heap (as Whiplash-AMD). Whether the tables land there: U_Lim until the line.
- Concurrent sync rounds of the same heap are serialized by the held `copied` guard (CODE); rounds of different heaps do not touch the book.
- Any other writer of OURS into the title view heap that does not go through `mirror_in` shows as MISSED (by design; would need a mark).
- WT-A3 unwind gap (sec. 3), not fixed.
- Merge with other train branches touching `descriptor.rs` (DESC-BOOK merged): not tried beyond the integration base.

## 8. Test result
(appended below)
MEASURED (lock runs owner DESC-MARKS-1, 19:00-19:01): `cargo test -p victory-gpu -p victory-loader --lib -- descmarks desc_sites`: victory-gpu `ok. 7 passed; 0 failed`, victory-loader `ok. 3 passed; 0 failed` (lock exit 0, 1m46s). `cargo check -p victory` (the app, run.rs wiring): exit 0, no new warnings from these files. No check.py, no release exe (as briefed). Target dir deleted after hand-back.
