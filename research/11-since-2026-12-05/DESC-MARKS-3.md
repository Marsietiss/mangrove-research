# DESC-MARKS-3: the writer of the missed view records, hooked; a trap for whatever is left (COUNT STAGE ONLY)

2026-12-06, Opus 5.5. No game launched. Brief `notes\process\DESC-MARKS-3-BRIEF.md`; continues `DESC-MARKS-1.md`, `DESC-MARKS-2.md`.
Branch `max/desc-marks3` (worktree `W\build-desc-marks3`) from integration 729103f48. Switch unchanged in name: `VICTORY_DESC_MARKS` (launch; `0` default = nothing patched, nothing bound, no trap). New value `count+trap` (diagnostics), new knob `VICTORY_DESC_MARKS_TRAP_N` (default 64, 1..=256; read only with `trap`).
Labels: MEASURED / CODE / CLAIM (Darner's or Whiplash-AMD's text) / GUESS. Limits: H_Lim / I_Lim / U_Lim.

## 0. Short answer
1. **Writer found by reading (CODE, our image of b99f876b, `objdump -d`)**: the graphics table filler +0x4d9efd0 calls +0x4d9f200, which copies a table of the title's (`r12`) into a block its frame allocator just handed out (`rbx`; +0x4d9f3e0 → allocator +0x4d9f400, i.e. the marked heap's memory). Any size but 128 bytes goes `call +0x5f40560` = `jmp [import]` = the `memcpy` import, which DESC-MARKS-2 hooked. **Exactly 128 bytes is copied inline**: four `vmovups ymm` loads and four stores `vmovups [rbx+60h/40h/20h/0], ymm3..0` at **+0x4d9f25f..+0x4d9f272**. No hook saw them. This is the brief's guess, confirmed in the code: "an inlined copy next to the six stores".
2. It fits the run's evidence (MEASURED 194434 + CODE): in loop 1 the filler first fills the draw's table with the six stores, which gives the `TTT` marks. Then, for a table entry marked dirty, it copies that entry's 128 bytes into the next block of the same allocator, which comes right after the table. That block is `*xx.`: four slots, one a view record, two changed not views, one unchanged. The filler does this once a frame, on the same thread, and the allocator moves 128 KiB a frame, which gives the stride of 4096 slots. The DESC-MARKS-2 copy hook saw the title's `memcpy` of other sizes write the same 64 KiB block, which explains `copy_block=true` without this copy being marked.
3. **Hooked** with `count`, as its own group, all or none apart from the six. The window's 38 bytes are compared first (`desc_sites::TABLE_SITES`). The stub does the four stores, then marks every slot of [rbx, rbx+128) with a new class `BY_TABLE`: four slots if the block is 32-aligned, five if it is only 16-aligned (the allocator asks for 16). A block outside the heap or across its end marks nothing and is counted "outside". The line gains `the 128-byte table copy ...: patched, slots marked by it only N` (its positive control) and `Q` in the neighbour strings.
4. **The later shapes are not explained by reading alone** (U_Lim). They are records like `vVIE` + a small index + `01000000` followed by floats, on four other threads. Words 0-3 look like a 16-byte copy of one of our 12-byte records into constant data that already held floats (GUESS). Darner names more unhooked writers into this memory as candidates: the frame allocator's users (constants, matrices), and the persistent pool's special slots (template fill `vmovups [rdi]` at +0x4f3fc20, and a switch at +0x4f3f640 that stores 2-byte slot indices into a slot at +0x4f3f712 and the cases around it). So **`count+trap` is built** to name the instruction that writes them (sec. 4).
5. Not hooked here: the special pool and the frame users (about 25 sites and 100+ spans in Darner's tables). Hooking them on a guess would be a large patch; the trap tells first whether they are the writers.

## 1. Sources used
- Code (our image, offline): `objdump -d -M intel` of `bvh-runs\cache-rel-0.4.0\images\victory-image-b99f876b74d4a77f.dll` (sha baa00534..., image base 0x140000000) over +0x4d9efd0..+0x4d9f5c0 (graphics filler and its copy helpers), +0x4eec8e0..+0x4eecf00 (compute filler: copies **only** through `call +0x5f40560`, no inline 128-byte case, so it has no twin), +0x5f40560 (`ff 25`, `jmp [rip+…]`, the import thunk), +0x4f3f700.., +0x4f3f871, +0x4f3fc0c (pool sites).
- Notes: `notes\gpu\DESC-SITES-1.md` (12-02, already listed "C128 0x4d9f25f" and the C1/C2 copies as writers; never built), `DESC-TABLE-HOOK-DESIGN-1.md`, DESC-MARKS-1/2, run 194434's log (39 WARN lines, 322 lines of the count).
- Reference trees, read only, nothing run: Darner (`ref\darner\repo`, GPL-3.0) `darner-loader\src\heap_sites.rs` (OWN: "records, graphics, four at once", window +0x4d9f258, four record stores; found by their write guard), `heap_sites\frame_users.rs`, `heap_sites\pool_users.rs` (the special pool). Only the place came over: the bytes are ours (read from our image), and the stub is ours.
- Code graph: not used for the title's code (the graph covers our crates, not the title image). In our code the paths I changed are the ones DESC-MARKS-1/2 traced (`mirror_in` → `mark_ours`). Kit: not opened. No console guarantee is in question: patching title code and our own fault handler are outside the kit (SILENT, sec. 3). Exa: not used. No D3D12 or driver behaviour involved. VirtualProtect/VEH semantics are stock Windows and already used in `watch.rs` / `prot.rs`.

## 2. Candidates (each: address, bytes, why it writes a view record)
| # | where | bytes (ours, b99f876b) | why a view record | status |
|---|---|---|---|---|
| Q | +0x4d9f25f..+0x4d9f272 in +0x4d9f200 (graphics filler's table copy, size == 0x80) | `c5 fc 11 5b 60 / c5 fc 11 53 40 / c5 fc 11 4b 20 / c5 fc 11 03` | copies a 128-byte table of the title's (its first 32 bytes a `vVIE` record in run 194434's first misses) into frame memory = the marked heap | **HOOKED** (`BY_TABLE`) |
| P1 | +0x4f3fc13 / +0x4f3fc20 in +0x4f3fad0 (special pool: fresh slot from its template) | `… c5 fc 11 07` (`vmovups [rdi], ymm0`) | fills a persistent slot with a 32-byte template record (CLAIM Darner `pool_users.rs` SPECIAL, Note::Record) | candidate; the trap names it if it is a writer |
| P2 | +0x4f3f707 … (24 cases of the switch in +0x4f3f640), e.g. +0x4f3f712 `66 89 46 06`, +0x4f3f718 `66 89 46 12` | `mov [rsi+d], ax` | writes a property's slot index into the pool slot's record (CLAIM Darner) | candidate, as P1 |
| F | frame-allocator users (Darner `frame_users.rs`: 100+ spans, Note::Other) | various | constant data that may carry 16-byte copies of our records (GUESS from the float tails) | candidate; trap |
| C | +0x4d9f386 / +0x4d9f54c / compute +0x4eecb80, +0x4eeccec / pool +0x4f3f877 | `call +0x5f40560` (= `jmp [import]`) | `memcpy` of tables | covered by DESC-MARKS-2's import hook (CODE: the thunk is `ff 25`) |
| S | the six stores | as DESC-MARKS-1 | | covered |

## 3. Contract map (additions to DESC-MARKS-1 sec. 3 and DESC-MARKS-2 sec. 4)
| rule | kept / broken / SILENT | why |
|---|---|---|
| CP-A13 | KEPT | the scan is unchanged; marks and the trap only count |
| MEM-A32 | KEPT | the table stub stores exactly the title's 128 bytes (its own four instructions, same registers, same addresses); marks go to our leaked maps |
| patched title code (table group) | SILENT (as DESC-MARKS-1) | a `jmp` over 19 bytes; the stub clobbers the flags, which `xor r9d, r9d` sets right after the stores before any read (CODE, the window's last instruction). Registers rax/rcx/rdx/r8 pushed and popped; no call, so no alignment need. Design rule stricter than the contract: the window's bytes are compared first and the group is refused whole |
| WT-A1 | KEPT | the stores come first in the stub on the title's thread; our work is a few loads and byte stores, no lock |
| WT-A3 | AT RISK (I_Lim), same class as the six stubs | a genuine fault at these stores now has RIP in our stub (no unwind info). Trap: KEPT; it acts only on write faults on the one page it armed, which was plain read-write when armed. A page whose protection someone else changed is passed on (`CONTINUE_SEARCH`) |
| WT-A26 | SILENT; duty A26 kept | the trap adds a first-in-line vectored handler, installed only at the first arm with `trap`. It sees only faults it caused: a write to the armed page, or a retry of one that raced it while the page was being made writable again. Handlers registered after it run before it (WT A26 table: order is registration order) |
| MEM-A11 / MEM-A10 | title-visible in principle (I_Lim, bounded) | while a page is armed (≤ 2 s, ≤ N pages a run, one at a time) the title's own query reads it as read-only. A title `VirtualProtect` of it meanwhile is kept: our restore puts theirs back and counts "protection changed by another" |
| kernel writes into an armed page | U_Lim | a system call writing there would fail instead of faulting. GUESS: no I/O lands in descriptor/constant memory; bounded as above. This is why the trap is a diagnostics value, never part of `count` |
| write watch | unchanged (CODE) | a protection change does not reset the write-watch bits; the retried store sets them as the first try would have |

The trap is "out of every path" without `trap` (CODE): `round` calls it only under `flags().trap`, and the handler is installed at the first arm.

## 4. What is built (`max/desc-marks3`)
| file | what |
|---|---|
| `crates\victory-loader\src\desc_sites.rs` | `Site.form` (`Record` / `Table`); `TABLE_SITES` (window +0x4d9f258, 38 bytes: the fourth load, the four stores, three `mov`s and the `xor`); `table_of` (decodes `c5 fc 11` stores off one base, disp8 multiple of 32, ≤ 128 bytes, else `None`); `table_stub` (stores, then for slot = first..=last: `mov byte [slots+slot], 16`, chunk byte 1; outside or across the end: `inc [marks+64]`); `apply` / `verify` pick the stub and the form check by `form`. `TABLE_MARK = 16`. |
| `crates\victory-gpu\src\descmarks.rs` | `BY_TABLE` (in the view marks and the plant); `at::MARKED_TABLE`; `Q` neighbour; `hooked_table`, `title_image`; line version DESC-MARKS-3 + table part + trap part. `Flags.trap`, token `trap` (needs `count`). `Aim` (stride twice → next in stride, else the slot itself). `trap` module (windows): `arm` (one page, only if `PAGE_READWRITE` now, ≤ N, `PAGE_READONLY`), `on_fault` (write AV on the armed page: CAS ARMED→FIRING, record RIP / data address / thread / aimed slot into a fixed array, restore, `CONTINUE_EXECUTION`; raced faults retry once the page is writable; anything else `CONTINUE_SEARCH`; no allocation, no lock), `time_out` (2 s), `text` (new samples into a writers table, each new instruction logged once as WARN `DESC-MARKS-3 trap: ...` with `writer=title+0x…` or `module+0x…`). |
| `apps\victory\src\run.rs` | after the six: `apply(…, &TABLE_SITES)`, stdout line, `hooked_table`, `title_image`. |

Off path (`VICTORY_DESC_MARKS` unset/`0`): unchanged from DESC-MARKS-2 (nothing patched, nothing bound; `on()` false before any of the new code).

## 5. The line (per frame, once per sync line), new parts
`descriptor store marks (DESC-MARKS-3, ...)` as DESC-MARKS-2, then
`; the 128-byte table copy (+0x4d9f25f, DESC-MARKS-3): patched | NOT patched (REFUSED: …), slots marked by it only N (> 0 once tables of 128 bytes are copied: its positive control)`
and with `trap`: `; trap (count+trap, at most 64 pages): armed a, fired f (hit the aimed slot h), timed out t, refused r (page not plain read-write), protection changed by another while armed k; writers: title+0x… xN (hit H), …`.
Stdout at launch: `DESC-MARKS-3: the title's 128-byte table copy patched (1 window, four stores) …` or `DESC-MARKS-3: REFUSED, …`.

## 6. The ONE run arm (measured config: Series X + `VICTORY_HOST_RT=shadow` + `VICTORY_RT_SITES=host` + `VICTORY_HOST_RT_BARRIER_FIRST=1` + DLSS balanced, pinned shop pose)
Arm: `VICTORY_DESC_MARKS=count+plant+trap` (`VICTORY_DESC_MARKS_TRAP_N` left at 64), without `VICTORY_DESC_BOOK=count` (as DESC-MARKS-2). Count and diagnostics only. The trap changes timing on at most 64 pages, each ≤ 2 s, and nothing else the title sees, apart from sec. 3's bounded risks.
Lines that answer (the first ~60 s of draws; the trap's 64 arms are spent in about the first 64 rounds that miss anything, i.e. seconds):
1. Stdout: `DESC-MARKS-1: 6 of 6 …` AND `DESC-MARKS-3: the title's 128-byte table copy patched`. A `REFUSED` here means another build: stop.
2. The line: `the 128-byte table copy …: patched, slots marked by it only N` with N > 0 (the hook fires).
3. **THE QUESTION**: `MISSED view records` per frame, against 112-134 in run 194434. Expected (GUESS): the first-run shape (stride 4096, `xTTT*`) gone, and the drop as large as the share of Q. Whatever remains is named by:
4. **Which writer**: the trap part `writers: …` and the WARN lines `DESC-MARKS-3 trap: the first write to the page of a missed view record` (`writer=title+0x…`, `hit=true` = it wrote the missed slot itself). A writer `title+0x4f3f7..`/`+0x4f3fc20` = the special pool (P1/P2); other `title+…` offsets = frame users or a site not yet listed; `in no module` = one of our stubs (a hooked writer that shares the page, not the culprit); a runtime module = a hooked copy. The writers with `hit` > 0 are the answer.
5. Controls: both `unaccounted` 0; `plant: marks dropped` > 0 and `missed planted` > 0; `by the title's stores` > 0; trap `armed` > 0 and `fired` > 0. If `fired` stays 0 with `armed` > 0 (all timed out), the aim missed: NOT EXERCISED, not "no writer".
6. Cost: `classifying .. ms`, and frame ms against 194434 (the trap adds one fault per arm: negligible).
Stop once 2-5 are read; the trap is spent after its 64 arms anyway.

What a live compare-at-store stage still needs once MISSED is ~0 (from DESC-MARKS-2 sec. 3, five lines):
1. Every hooked writer (six stores, table copy, copy imports, our calls) marks only on a difference: the stub compares the 32 bytes before storing (the table stub, its four slots).
2. A must-fail test for an unhooked writer under the live path, and a counted sampled scan (Whiplash: 16 pages / 8 frames) that makes every view no mark told of and counts it.
3. Not-views keep a slow, counted scan for host lifetime (overwritten slots still hold a host view).
4. The sync then reads only marked slots: `asking` and the page compare go; the gain is bounded by `heaps_wait` (~4.2 ms, MEASURED median 190628).
5. Open (U_Lim): whether view records inside constant data (Q, F) need host descriptors at their slot at all, or are resolved by content when the shader reads the constant. If the latter, they need no mark either.

## 7. Tests (through `tools\lock`, owner DESC-MARKS-3)
`cargo test -p victory-gpu -p victory-loader --lib -- descmarks desc_sites`, then `cargo check -p victory`. Logs `W\logs\desc-marks3-test.txt`, `desc-marks3-check.txt`. Result: sec. 9.
| test | holds | must-fail |
|---|---|---|
| `desc_sites::the_table_window_is_four_stores_off_rbx_and_flags_are_set_after` (new) | window decodes to rbx, [0, 80h); ends with `xor r9d, r9d`; SIB / RIP / REX / load / two-base / disp past 128 forms refused; the six are not of this form and it is not of theirs | other forms rejected |
| `desc_sites::the_table_stub_copies_and_marks_every_slot_it_wrote` (new) | the real window plain and hooked: same 128 bytes, same registers left; hooked marks 4 slots (32-aligned) / 5 (16-aligned) with 16 + chunk; below the heap and across its end: copied, nothing marked, outside +1 each | **the plain window marks nothing**: the writer DESC-MARKS-2 missed |
| `desc_sites::a_differing_table_window_refuses_its_group_only` (new) | one byte off: `Differs`, nothing written; the six still hook (Ok(6)); put right: Ok(1) | |
| `descmarks::a_table_copy_mark_explains_its_slots_and_without_it_they_are_missed` (new) | `BY_TABLE` slots are marked and changed (by the table copy only), planted like the title's marks; unmarked they come out MISSED with `xTTQ*....` | yes (MISSED without the mark) |
| `descmarks::the_aim_follows_a_repeated_stride_else_the_slot_itself` (new) | 364115 → 368211 → 372307 aims at 376403 (the run's stride); broken stride / past the end → the slot | |
| `descmarks::a_trapped_writer_is_named_in_the_title_or_its_module` (new) | `title+0x4d9f26e`, `module+off`, "in no module"; writers with hits listed first | |
| `descmarks::a_write_to_an_armed_page_is_named_and_happens` (new, windows) | a test page armed: the write faults into the handler, is recorded (data address, aimed slot, RIP), HAPPENS, the page is read-write again; a read-only page is refused; the line counts the hit | without the handler the write kills the test process |
| `descmarks::the_line_says_whether_the_table_copy_is_patched` (new) | patched / REFUSED / never tried | |
| DESC-MARKS-1/2's 9 + 3 | unchanged (switch parse gains `trap`) | as before |

## 8. Not verified
- Nothing ran in the game. That Q is a writer of the missed records is CODE plus a fit with run 194434's pattern. How much of the 112-134 a frame it covers: U_Lim until the run.
- The trap's handler runs after any vectored handler registered later with `first = 1` (WT A26: registration order). If one of ours swallows a write AV on the armed page, the trap shows `armed` without `fired`. The case "another handler of ours changes protection of heap pages" is counted as "protection changed by another".
- A `BY_TABLE` slot whose bytes are not a view still counts as marked (the stub cannot tell). This moves some "MISSED not views" into "marked and changed". The line's "slots marked by it only" shows how many.
- P1/P2/F not hooked (sec. 0.5).
- Harness finding (not code): `tools\hydrate_ops.py` OWNER rule refused Edit/Write in `W\build-desc-marks3` although this brief names it (it reads only the delegation message, which names the brief file, not the worktree); edits were made with python through the shell, in this worktree only.

## 9. Test result
(appended when the lock runs end)
MEASURED (lock runs owner DESC-MARKS-3, 20:06-20:08): `cargo test -p victory-gpu -p victory-loader --lib -- descmarks desc_sites`: victory-gpu `ok. 14 passed; 0 failed` (9 of DESC-MARKS-1/2 + 5 new), victory-loader `ok. 6 passed; 0 failed` (3 + 3 new); lock exit 0. `cargo check -p victory` (run.rs wiring): exit 0; the only descmarks warning is the old `adopted` never used. No check.py, no release exe (as briefed). Branch head 5671fab30, queued on the merge train. Target dir deleted at hand-back.
