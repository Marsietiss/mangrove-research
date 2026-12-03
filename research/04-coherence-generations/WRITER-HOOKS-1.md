# WRITER-HOOKS-1: who writes the guarded blocks (stage 0, count only), and the hook design (stage 1, not built)

Worktree `build-count-batch`, branch `max/count-batch`, on top of TEX-GEN (3a910d25e). No game run, no push, no merge. Every cargo went through `tools\lock.cmd` (owner WRITER-HOOKS). Amended by MAX from CONTRIB-APPLY-1.md (items 1-4), and re-ordered: stage 1 waits for a Coz session (JOB 4) that ranks the guard / asking / refresh regions as causal.

## Commits

| SHA | subject |
|---|---|
| `3f11b43db` | refresh: the guard's sources tell a title write through another view of a page apart from a mapping change, and a block left unclean because another view rests apart from its own rest; VICTORY_BLOCK_COUNT=2 adds a census of the writers per guard fault (instruction, decoded store, function and two callers by the unwind table, view) with the unchanged re-reads booked to each block's last writer (count only) |
| `fd2a8142a` | refresh: an opening with no cause named is told apart from a mapping change, whose openings name their cause; the split's test goes through the real remap |

Gate on fd2a8142a, quoted:

```
- 14:47 CHECK build-count-batch fd2a8142a vs base 92670e84d: hostpoolcount 37/0; injector_admission 8/0; unified_back 6/0; keep_left 0/0 (NO TESTS RAN); shadow 156/0; inplace 15/0; menu 150/1 (1 known); replan 23/0; lock 178/0; ladder 13/0; smoke 336/0; firstread 0/0 (NO TESTS RAN); foxcopyup 4/0; cpuonly_count 0/0 (NO TESTS RAN); heap_probe 0/0 (NO TESTS RAN); blockcount 63/0; readcensus 14/0; memclass 7/0; lowroom 0/0 (NO TESTS RAN); refreshclass 74/0; NO NEW FAILURES; log check-logs\20261203-144214-build-count-batch.log
```

- The menu failure is the known base failure. No variable was added: `VICTORY_BLOCK_COUNT` gained the value `2`.
- `tools/check-groups.json`: the `refreshclass` group also selects on writers.rs, writers/tests.rs, titlewrite.rs, titlewrite/decode.rs and blockcount.rs.

Release exe (tree clean, built 14:48 through the lock): `W\writers-exe\victory.exe` (a copy of build-count-batch\target\release\victory.exe at fd2a8142a, kept aside), 15,513,600 B, SHA256 `2CA728D97EC8FBAB2E5A30E0162CAC5E9DB92914CAB9A9300C56A1DFA02C4D9E`.

## Stage 0, part 1: the two sources split (amendment 1)

The hypothesis to prove or refute:
- The 11.77 MB "another view" and the 15.79 MB "REST" buckets are mostly the SAME title writes through the CPU view (0x100000000), which leave the GPU view (0x500000000) unclean.
- If so, hooks could reach ~30.5 MB, not 18.8.
The split decides it. Count only, with the refresh count (`VICTORY_READ_CENSUS=1 VICTORY_READER_CLASS=1`); nothing with it off.

New journal sources (refreshclass.rs `Source`, 16 → 18; both count as "guard report with no title write seen" in the REFRESH-CAUSE cause line, so the cause totals are unchanged):

| source | log name | set where |
|---|---|---|
| `GuardAlias` (16) | `guard: a title write through another view of the page` | watch.rs `note_alias_opened` (~:3540): the other views opened or made unclean by an opening with no cause named (a fault of the title's, a title store). Called from `open_aliased_note` (~:6592, the unlocked fault path) and from `open` (both the one-view branch and the all-views branch) |
| `GuardAliasRests` (17) | `guard: reported before, not re-armed because another view of the page rests` | watch.rs `note_alias_rests` (~:3556): `cover` (~:5618) / `cover_armed` (~:6655) could not cover a block, and one of its other views rests after a title write (`g.rests`, the refusal in `protect_alias` ~:5651 / `alias_note`) |
| `GuardOther` (3), renamed | `guard: opened another way (a mapping change, a new view, a free)` | now only the openings that name it: `title_memory_remapped`, `_unmapping`, `_freed`, `_splitting`, `views_mapped` (each sets `open_cause(GuardOther)`), and `title_memory_changed`'s retag |
| `GuardAgain` (5), unchanged | `guard: reported before, no opening since (rest, left alone, not re-armed)` | now only the block's OWN rest, left alone, etc. |

How the cause is kept apart: the thread's opening cause defaults to a new value `UNNAMED` (watch.rs ~:3494). For the block itself it means `GuardOther` (and a faulting block is told as the title's by `Guards::opened` right after). For its other views it means `GuardAlias`. Every mapping-change path names `GuardOther` explicitly.

Log: the REFRESH-CAUSE/WHO `by source` lists on the census line (`64 KiB mark only ... [by source: ...]`) now carry the two new names. Read:
- `a title write through another view of the page` against the old "another view" 11.77 MB;
- `not re-armed because another view of the page rests` against the old REST 15.79 MB.
If most of both move into these two, the hypothesis holds. Absolute ms on that arm include the judging's cost; read shares.

## Stage 0, part 2: the writers' census (amendments 2 and 1's attribution)

Switch: `VICTORY_BLOCK_COUNT=2` (launch). It is the block count (`=1`) plus the census, so no new variable. Off and `=1`: one look at a launch flag in the fault handler and in the refresh books. The handler hook is at watch.rs ~:8114, at the top of the write-fault branch, before a store can be put beside the guard (which moves `Rip` on). It only counts guard faults of the title's (`ours.is_none()` and the block guarded).

Per fault (writers.rs `describe`):
- the instruction (`Rip`);
- the store, decoded by OUR decoder (titlewrite/decode.rs `store`; `Store` gained base/index/scale/displacement fields; `titlewrite::operand` ~:456 reads the instruction and keeps no bytes). This gives bytes per store and the address as `[base+index*scale+disp]`, printed as `(r9 = address - 0x9e)` where it is base+disp. Where it does not decode, the register nearest below the address within 4 KiB (`not decoded; rsi = address - 0x40`). No disassembler was downloaded; none is needed;
- the function and two callers by the unwind table (`RtlLookupFunctionEntry` / `RtlVirtualUnwind`; with no entry, a leaf, whose caller is read at the stack pointer, bounded by the thread's stack limits);
- the view: the reservation the address is in (`blockcount::lookup`, e.g. 0x100000000 for the CPU view).

Per writer (the instruction): faults, distinct blocks, faults per view, bytes per store, operand (with `(varies)` if it differs), function, callers. The writer is also kept as the LAST writer of the faulting block AND of every other view of its page (`inplace::pages_of`). With `VICTORY_READ_CENSUS=1 VICTORY_READER_CLASS=1` as well, every unchanged re-read under a 64 KiB-only mark (refreshclass.rs ~:857) is booked to its block's last writer, by source: title fault, its rest, a title write through another view, another view rests. Blocks with no writer known are booked apart.

Log (target `victory_gpu::host`, info, once a second, since the start):
```
writers' census (WRITER-HOOKS, VICTORY_BLOCK_COUNT=2, since the start, N frames): F guard faults of the title's (x a frame) by W writers (D faults of writers not kept); the top three P %; not decoded U %, no unwind data L %; re-read MB a frame booked to the last writer: R (of blocks with no writer known: ...); #1 <image>+0x... (P %, F faults, B blocks): function <image>+0x..., called from <image>+0x... and <image>+0x...; store 4 B xF [r9+0x9e] (r9 = address - 0x9e); views 0x100000000 F; re-read MB a frame title fault a, rest after it b, a title write through another view c, another view rests d; #2 ...
```
- `NOT REACHED (no guard fault of the title's)` with no fault.
- `re-read ...: NOT REACHED (needs VICTORY_READ_CENSUS=1 VICTORY_READER_CLASS=1, ...)` without the class arm.
- Images are named by their file where Windows knows the module, else `0x<image base>+0x<offset>`. Offsets only, no code bytes.

Run recipe for the decision: `VICTORY_BLOCK_COUNT=2 VICTORY_READ_CENSUS=1 VICTORY_READER_CLASS=1`, still view. A count run: its ms are not a speed.

## Must-fail (each single-change plant failed the named tests; tree restored and checked clean after each)

| plant | failed |
|---|---|
| W1 a title write through another view kept as "opened another way" | `watch::tests::refreshclass_who_the_guard_again_and_another_view`, `watch::tests::refreshclass_writers_the_alias_and_the_rest_split` |
| W2 the other view's rest not told | `..the_alias_and_the_rest_split` |
| W3 the handler does not call the census | `watch::tests::refreshclass_writers_the_handler_counts`, `writers::tests::refreshclass_writers_the_books_are_wired` |
| W4 the census in the handler with it off | `..the_handler_counts` |
| W5 the other views get no last writer | `..the_handler_counts`, `writers::tests::refreshclass_writers_the_census_per_writer` |
| W6 re-read slots swapped | `..the_handler_counts`, `..the_census_per_writer` |
| W7 the farthest register taken | `writers::tests::refreshclass_writers_a_fault_described` |
| W8 the scale decoded wrong | `..a_fault_described` |
| W9 a mapping change (the real remap) tagged as another view | `..the_alias_and_the_rest_split` (its first form, a retag in `title_memory_changed`, survived; that showed the test was not going through the real remap. The test now does, and the remap paths name their cause) |
| W10 the books do not call the census | `..the_books_are_wired` |
| W11 the default cause told as another view for the block itself | survived: an equivalent change, because the faulting block is always re-told as the title's by `Guards::opened` right after |

Tests drive the real asking, guard, fault handler and remap with two views of one section. `the_alias_and_the_rest_split`:
- a store through view two → view one's block is `GuardAlias`;
- while view two's block rests → `GuardAliasRests`;
- a store through its own view → `GuardAgain`;
- the real remap → `GuardOther`, and its other view is not `GuardAlias`.

`the_handler_counts`: a store of the test's code into a guarded view → one writer, decoded, function by the unwind table, the other view's last writer set; nothing with it off. `a_fault_described` checks the decoder on our own instruction bytes: base+disp, base+index*scale+disp, not decoded → nearest register, and the leaf caller.

## Stage 1 (the hook switch): DESIGN ONLY, and after Coz

Not built: it needs the stage-0 run (few writers covering most?) and, by MAX's new order, a Coz session ranking the guard / asking / refresh regions as causal first.

- **Switch:** a live `writer_hooks` (`VICTORY_WRITER_HOOKS` = `0` default | `check` | `1`). Off is the old path byte for byte. The guard stays armed as the backup in every mode.
- **Vehicle A (first, amendment 3): STORE_BESIDE.** titlewrite.rs `store` (~:472, called from watch.rs on_write ~:8121) already does a single-field store through our own never-guarded view (`put_beside`, watch.rs ~:2801). The reported top writer (60 %, `r9 = address - 0x9e`) is the single-field kind it decodes (≤ `MOST`=32 / `A_STORE`=8 per block before it refuses, titlewrite.rs ~:233). The reviewed fixes of max/beside-fix2 30baf0595 are **already in this base**: titlewrite.rs and decode.rs are byte-identical to 30baf0595, and all its watch.rs tests are present (via 99af15d75), so no cherry-pick is needed. It must run WITHOUT COPY_BESIDE: both on stalled 21 s in an earlier A/B.
- **Vehicle B: entry hooks.** For the copy/fill leaf with no unwind data (18.7 %), use victory-loader/src/callhook.rs `hook_entry_scan` (~:281) and the ring-hook pattern (victory-hle/src/ringhook.rs). From the entry registers (destination, length), store through our view and tell the range before returning.
- **The tell (amendment 4).** Today `put_beside` keeps ONE BESIDE bit per 64 KiB block, so the GPU view is re-read whole. Stage 1 must tell the exact 4 KiB parts written, on EVERY view of the page (`inplace::pages_of`), into the journal's part notes, so `shadow.rs by_parts` (~:5582) reads only those parts at the GPU view. That also lets the GPU view's block be re-covered, because the CPU view's block no longer opens or rests (this is what removes the `GuardAliasRests` re-reads).
- **Generation and contracts.** Bump the TEX-GEN generation (`texgen::bump`, OURS kind) for the told range. Tell same-value stores too (CP-A25 / LD-A1). Tell before the next asking on every view (MEM-A16).
- **`check`:** stores through the hook AND keeps the block guarded, so the next fault or asking byte-compares the bytes the hook told against a copy. It counts changes neither told nor faulted (a writer the hook missed) and bytes told twice.
- **Scope.** Hooks do NOT address mapping changes. What they reach of the old 11.77 MB "another view" bucket is exactly what the split shows as `a title write through another view of the page` (plus `another view rests`). Whatever stays under `opened another way (a mapping change, a new view, a free)` is out of their reach.

## What the runs will and will not tell

**Will tell:**
- whether the other-view and rest re-reads are the CPU view's title writes (the split);
- which instructions and functions write, at which view, with what store form;
- how many MB of unchanged re-reads each writer causes;
- whether a few writers cover most (the stage-1 go / no-go).

**Will not tell:**
- the frame-ms a hook would save (Coz ranks, a TIMING A/B confirms);
- writers whose stores never fault (writes through a view we are not told of);
- the cost of a hook;
- per-writer times.

The census's own cost is included in a `=2` run (decode, unwind and two map updates per fault, about 200 faults a frame), so its ms are not a speed.
