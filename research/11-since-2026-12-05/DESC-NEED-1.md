# DESC-NEED-1: which mirrored view records need a host descriptor at all? (COUNT STAGE ONLY)

2026-12-06, Opus 5.5. No game launched. Brief `notes\process\DESC-NEED-1-BRIEF.md` (user 20:12: "if some records never require actual host descriptors, eliminating their processing entirely could be cheaper than optimizing their change detection").
Branch `max/desc-need` (worktree `W\build-desc-need`), from `max/desc-marks3` 5671fab30 (queued, child of integration 729103f48). Switch `VICTORY_DESC_NEED` (launch; `0` default = nothing followed; `count` = the count). Commits 9a051fb6c, 153ea6f05 (head, queued on the merge train).
Labels: MEASURED / CODE / KIT / GUESS. Limits: H_Lim / I_Lim / U_Lim.

## 0. Short answer
1. **Who reads a mirrored host slot (CODE, `draw.rs`)**: only (a) a descriptor table bound IN PLACE (root constant = the table's offset in the title heap, `user_value`; the shader reads the host heap there), and (b) a shader that picks buffer views of the heap by a computed index (`SLOT_STRIDES` → `heap_buffers`), which may read any slot. A table **made afresh** (`tables_core`, `needs_snapshot` / `has_cbv` / zero views) builds its own descriptors in dynamic slots from the title's RECORD and does **not** read the mirror. The sync already leaves slots of such tables to the draws (TABLED); the mirrored records are the rest.
2. **Records inside constant data, CODE finding**: every table group with a constant view is ALWAYS made afresh (`group.has_cbv` forces the snapshot), and the root constant views are root arguments, not slots. So a CONSTANT-kind record the sync mirrors (238 a frame, MEASURED 194434) is read in place by no table; only a heap-indexed shader could reach it, and that pass makes buffer views only. GUESS: the constant class is ~100 % never read. Whether the view-tagged bytes the DESC-MARKS-3 F guess put inside constant data are read as descriptors: the count's "inside constant data bound since its mirror" split says it.
3. **"Lazy at bind" already exists**: it is the made-afresh path. A lazy mirror for in-place tables = check the named slots at bind and make the changed ones. Its cost is set by the slots named per frame, which the count prints ("naming N slots"), against today's asking + compare + making.
4. **Built**: `VICTORY_DESC_NEED=count`. It follows each mirrored view record to the next mirror of its slot and prints read / overwritten unread / live unread, with an exact admission, a carry check, the splits the brief asks for and the cost attributed by count. Count only: nothing the title or the card sees changes.

## 1. Sources used
- Notes: graphify-notes (topic "lazy descriptor mirror at bind / constant data"), which led to DESC-TABLE-HOOK-DESIGN-1 (the bind-time translation is not a pure function of the table bytes; the fresh memo), DIRECT-NO-MIRROR-1 (unrelated: buffer mirrors), DESC-SITES-1 (12-02, its verdict and the 13 ms note), DESC-MARKS-1/2/3, DESC-BOOK-1, WORKBOARD 20:17. Grep of notes / WORKBOARD for "descriptor", "lazy", "never read", "view record". No earlier note counts reads per mirrored record.
- Code graph: not used for line numbers. The live `graph.json` is a snapshot of another tree (DESC-BOOK-1 sec. 1). I read the worktree directly: `descriptor.rs` `sync_heaps` (L474-), `draw.rs` `bind_timed`, `tables_core`, `user_value`, `heap_buffers`, root views; `descmarks.rs` `round` / `take`.
- Kit: graph query "descriptor heap … read at execution": node "Descriptor heaps" (differences from PC) is the source of our CP-A13. I opened no kit file: the rows below are our contracts' own words (kit 10.0.26100.9661).
- Exa: not used. No D3D12 or driver behaviour question: who reads a host slot is our code.

## 2. Contract map
| rule | kept / broken / SILENT | why |
|---|---|---|
| CP-A13 (GUARANTEE; layer rule: may not skip re-reading a slot without a stamp) | KEPT | the count changes no read. A later "never mirror class X" also keeps it: the slot is still read and compared, only the MAKING is skipped. |
| CP-A2 (SILENT: when the GPU reads a record) | SILENT, the hinge | the console reads a record at execution; anything the title's shader can reach must be right by then. A lazy or skipped host descriptor is invisible to the title iff no host work that reads that host slot runs before it is made. The count measures exactly that population (in-place tables + heap-indexed shaders). |
| CP-A25 | KEPT | binds stamp at record time; the sync's round covers the submission (unchanged). |
| GX-A30 (S: descriptor contents carried between lists, PC rules) | SILENT | a never-made slot keeps an older host view; a list that reads it in place gets stale contents. That is the title-visible risk of any "never mirror" mode. The count's read share per class is the evidence; a prototype needs a must-fail test of a stale in-place read and the user's sign-off (SILENT area, title-visible if wrong). |
| MEM-A32 | KEPT | no title memory written; maps are leaked host memory. |
| host lifetime | not title-visible | an unmade slot keeps the old host view's resource alive longer (DESC-MARKS-2 sec. 2). |
Design rule stricter than the contract: "read" is generous (sec. 4), so "never read" is a lower bound.

## 3. What is built (`max/desc-need`)
| file | what |
|---|---|
| `crates\victory-gpu\src\descneed.rs` (new) | switch; `Book` per followed heap: per slot a u64 state (round of mirror, frame, writer, kind, ring bit, pending), stamps of the last in-place bind (seq + compute bit), last fresh cover, last table-CBV cover; per 4 KiB chunk the last root-CBV start; DESC-MARKS' marks since the mirror. `round_begin`, `mirrored`, `table`, `fresh`, `constant`, `heap_indexed`, `writers`, `cost`, `scan`, `take`, `text` / `line`; 7 tests. |
| `descriptor.rs` `sync_heaps` | per non-sampler heap: `round_begin` (follows the first view heap, the DESC-MARKS heap when that is on); waited records (`take`) and view-tagged records pushed to `make` handed on with their kind; the round's asking / compare / making ns and looked / made handed on; `let_go` at heap drop; the line after DESC-MARKS'. |
| `draw.rs` | after `tables()`: `need_note` (per table group: in place or made afresh, span = `max_dword` and the root-constant-picked entries, as `tables_core` makes it); `SLOT_STRIDES` → `heap_indexed`; root CBV → `constant(…, 64 KiB, root)`; fresh-path `View::Constant` → `constant(address, size)`. |
| `descmarks.rs` `round` | hands its taken marks to `descneed::writers` (one load when off). |
Off path: every hook is `on()` (a OnceLock load) or a `None` round. Two clocks per heap round are taken only when followed. Not byte-identical machine code; same behaviour.

## 4. Reading model (why "read" is decided at the sync)
The title writes a record, records draws naming it (our bind stamps the slot then), and submits; the round covering that submission mirrors it, and the card reads it. A record mirrored at round r, whose slot was mirrored before at round p:
- **read, named before its mirror**: an in-place bind stamped the slot at a seq in [p, r);
- **read, named after**: stamped at a seq >= r, found at the slot's next mirror;
- **overwritten UNREAD**: neither, found at the next mirror;
- **live unread**: neither yet (carried; the line's scan splits them, incl. "named since, will count as read").
A bind between two mirrors credits both records: generous, so never-read is a LOWER bound (U_Lim: exact list-to-round matching would need the submission seq at bind).

## 5. The line (one per sync line; per frame)
`descriptor records needed (DESC-NEED-1, ...): observer ARMED (heap 0x…, N slots; writers told by DESC-MARKS | NOT told) | NOT ARMED (…); rounds …; ADMISSION view records mirrored M (waited w) = read by a table bound in place R (before b, after a; by compute c) + overwritten UNREAD O + change of the live unread ±D (live unread now L), unaccounted U (must be 0); scan of the slots: live unread … (carry check … must be 0; named since …; age 0-1 / 2-60 / >60); overwritten UNREAD O (by writer …; by kind objects / constant / placed / waited; ring / persistent; inside constant data: table CBV …, root CBV within 64 KiB (upper bound) …; covered by a table made afresh …; a heap-indexed shader ran since (NOT provably unread) …); live unread (same split, absolute); binds (positive control): tables bound in place graphics g compute c naming S slots (s a table), with root-constant-picked entries …, past the heap's end …; tables made afresh F covering …; constant views into the heap: table … root …; heap-indexed shaders H; heaps not followed …; cost (attributed by count): making X ms over K records (y ns each) -> the overwritten unread's making ~Z ms; reading and comparing … -> their share ~… ms (saved only if marks replace the scan); asking …; lazy mirror at bind: S slot checks + making of the R read, against today's making of all M`.
Positive control (shipping build, default config): `tables bound in place` > 0 and `read` > 0 on any drawing frame. ARMED and rounds > 0 tell a zero from no observer.

## 6. The ONE run arm (measured config: Series X + `VICTORY_HOST_RT=shadow` + `VICTORY_RT_SITES=host` + `VICTORY_HOST_RT_BARRIER_FIRST=1` + DLSS balanced, pinned shop pose)
Arm: `VICTORY_DESC_NEED=count` + `VICTORY_DESC_MARKS=count` (for the writer split; NOT `plant`: dropped marks would show as "not marked"; NEVER `trap`). Log target: the sync line's (`victory_gpu::descriptor=info`, as DESC-MARKS). Count only. Its frame ms are not a timing comparison. The cost answer comes from ratios of the round's own clocks.
Lines that answer (the first ~60 s of draws):
1. Log `DESC-NEED-1: the view heap whose mirrored records are followed` (start = DESC-MARKS' heap); line `observer ARMED … writers told by DESC-MARKS`.
2. Controls: `unaccounted 0`, `carry check 0`, tables bound in place > 0, read > 0. Otherwise the arm proves nothing: stop.
3. **Share never read** = overwritten UNREAD / mirrored, and live unread age > 60 against the slot count. **Not provably** unread = the "heap-indexed shader ran since" part: subtract it.
4. **ms attributable to them**: "the overwritten unread's making ~Z ms" (+ "their share" of compare, only reachable with marks).
5. **Which class**: the writer / kind / ring / constant / fresh splits of the overwritten UNREAD.
6. **Lazy at bind**: slot checks a frame (S) vs today's asking + compare (~6.6 ms MEASURED 190628) + making of the unread.

**Go rule for a switch-gated "never mirror class X" prototype (stated before the run)**: class X has (i) read share < 1 % of its mirrored, (ii) "heap-indexed shader ran since" = 0 for X (or X is not a buffer view kind), and (iii) attributed making of X's unread >= **0.5 ms a frame** (~12 % of `heaps_wait` 4.24 ms; below that it is under the round's noise). The ceiling of the frame-time gain is the part of the making the submitting thread waits for, at most `heaps_wait` (I_Lim, DESC-BOOK-1 sec. 6). **Lazy-at-bind** is worth a prototype if S × ~5 ns (a stamp check) + the read records' making < asking + compare + making today, AND MISSED view records (DESC-MARKS) ≈ 0, because a lazy mirror still needs to know which named slots changed: a mark, or a compare at bind (~109 ns a slot MEASURED, i.e. S × 109 ns).
Expected (GUESS): constant and waited kinds ~100 % unread; objects mostly read (the 13.3k in-place binds a frame); never-read making 0.3-1 ms a frame.

## 7. Tests (through `tools\lock`, owner DESC-NEED-1)
`cargo test -p victory-gpu --lib -- descneed descmarks` and `cargo check -p victory`. Logs `W\logs\desc-need-test.txt`, `desc-need-check.txt`. Result: sec. 9.
| test | holds | must-fail |
|---|---|---|
| `a_record_named_after_its_mirror_is_read_and_one_overwritten_unnamed_is_unread` | slot named after its mirror → read after (and its new record read before); slot never named → overwritten unread; unaccounted 0, carry 0 | the unnamed slot MUST come out unread; without the bind's stamp slot 3 would too |
| `a_bind_before_the_mirror_reads_the_record_and_one_of_another_slot_does_not` | a bind recorded before the round credits the new record; a bind of other slots does not; compute split | yes (slot 20 stays live unread) |
| `the_admission_holds_over_many_rounds_and_the_scan_matches_the_carry` | 200 random rounds: identity exact, scan = carry | both classes exercised |
| `writers_kinds_and_flags_split_the_unread` | marks → writer; kinds; table CBV exact; root CBV chunk; fresh; heap-indexed; ring on the second mirror; marks used up | |
| `without_marks_the_writer_is_not_told_and_out_of_range_binds_are_clamped` | not told; slot past the heap ignored; span clamped | |
| `the_switch_is_count_or_off`, `the_line_says_whether_the_observer_is_armed` | parse, NOT ARMED text | |
| DESC-MARKS' 14 (filter `descmarks`) | unchanged with the `writers` call | |

## 8. Not verified
- Nothing ran in the game. Every split is CODE + tests; the shares are U_Lim until the arm.
- A shader that indexes a descriptor array past `max_dword` and its root-constant-picked entries reads slots the bind does not stamp (U_Lim); counted as "with root-constant-picked entries" only when the plan says so. Such reads would show as false "unread". Mitigation in the reading: a class with any read share is not a candidate.
- Textures picked by index (the bake / early-textures pass) go through tables (stamped) or the texture pass, which makes its own slots; not followed separately.
- Root CBV coverage is an upper bound (64 KiB, a root view has no size); table CBV coverage is exact.
- "ring" (rewritten within 4 frames) is the proxy for "frame allocator's blocks" vs "persistent pool" (GUESS, I_Lim: the allocator's layout is title knowledge).
- Memory: ~25 B a slot of the followed heap (state + 3 stamps + marks; ~12 MB at 0.5M slots), allocated at the first round, only with `count`. The line's slot scan reads the state once a line.
- Writer attribution: a mark taken while the record was unchanged stays until the next mirror and may name the wrong writer (attribution only).
- The merge with other train branches touching `draw.rs` / `descriptor.rs`: not tried beyond the base.

## 9. Test result
(appended when the lock runs end)
MEASURED (lock runs, owner DESC-NEED-1, 20:2x): `cargo test -p victory-gpu --lib -- descneed descmarks`: `ok. 21 passed; 0 failed` (7 new descneed + 14 DESC-MARKS, unchanged), exit 0 (first run on 9a051fb6c; re-run after removing three unused counters, log `logs\desc-need-test2.txt`, no descneed warning). `cargo check -p victory` (the app, with the draw.rs / descriptor.rs wiring) on 9a051fb6c: exit 0. Its only descneed warning was the three unused fields, removed in the head commit (compiled by the re-run test). No check.py, no release exe (as briefed). Target dir deleted at hand-back.
