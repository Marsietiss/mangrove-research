# DESC-DEDUP-1: descriptor making by content (native host execution, NATIVE-RANK-1 rank 3).

Sonnet 5.5 (routine implementation), 2026-12-06. Branch `max/desc-dedup` (worktree `build-desc-dedup`), continued from a predecessor that died on an
account limit with 933 lines uncommitted (committed first as `6c8d5111b`, then integration 9ba59e0fe merged in). No game launched, no push, no post.
Switch: `VICTORY_DESC_BY_CONTENT=0|count|1` (default 0, off = the old path). Count lines also need `VICTORY_PREP_SPLIT=1` (the heap-part split of the
sync stage) and `VICTORY_HEAP_TWIN` on (it is what records the heap's parts; with it off the split reads "NOT OBSERVED", see sec. 3).
Labels: MEASURED (run named in the brief, not by me), CODE (read at this worktree), GUESS, KIT/contract ids. Limits: H_Lim / I_Lim / U_Lim.

## 1. What the making costs and where (LOOK; CODE unless marked)
- Who makes: `descriptor::sync_heaps` runs a round on the `victory-heap-sync` thread (`begin_sync_heaps`; early rounds every 4 ms plus one per
  submission, `VICTORY_HEAP_SYNC_EARLY`). A round: take the written ranges, read the changed pages, sort records (kinds 0..3), then the making:
  `land::each_view(true, ..)` = the `victory-records` pool (6 threads, this thread joins) calls `host.mirror(index, handle)` per record.
  So the making is on "others" threads (matches the measured split: `desc_make` 0 on the submitting thread and helpers).
- What the submitting thread waits on: `heaps_wait` (host.rs `drop(heaps_synced)`, stage "submit: waiting for the heaps' records") = the end of the
  round that covers this submission (`heap_ticket`: a round begun after the title's last submit call). MEASURED (brief): 21 calls, 2.25-2.52 ms a frame.
  A round is read (pages) + sort + making; only the making is deduplicable. The share of that 2.3 ms that is the making is NOT OBSERVED (U_Lim):
  the new clocks below (`spent[2]` already existed as `making` in the sync split line) answer it.
- Why 60 calls cost 17 ms (summed): NOT OBSERVED, U_Lim. 290 us a call is far above a `Create*View` (a few us), so per call it is dominated by
  something else: the slot's lock wait (`self.made.lock(index)`), the stage bookkeeping around the making (`make_locked_primary`: alias epochs,
  `put`, `keep`, twin invalidation), or driver time of the host `Create*View` under contention on a shared descriptor heap. The brief's "60 calls" is
  `desc_make` job count (jobs, one per chunk of records), not records: 3,500 records a frame over ~60 jobs is ~58 records a job, ~4.7 us a record.
  That reading makes ~4.7 us a record, a normal `Create*View` plus bookkeeping cost (GUESS; the clocks below split it).
- Clocks added (count only, under PREP_SPLIT, ANY parts 8 and 9): `desc_lock` (wait for the slot's lock) and `desc_create` (the making), per
  thread; and with a mode on, the line below splits a call's time into lock wait / making / bookkeeping.

## 2. What was built
All behind `VICTORY_DESC_BY_CONTENT` (0 = byte-identical: `Scope::enter` and `Tally::begin` read one cached mode and return; `dedup::make_primary`
and `dedup::null_view` call the old functions when not `counting()`; `forget` is a no-op until the store exists).
- `descdedup.rs` (generic, no D3D12 type): `Store<P>` keyed by the record key (`generation << 32 | i`: the 12 bytes of the 32 the making reads; the
  other 20 are never read, CODE) with the host object identity `ObjId(texture address, base level | first shown level << 32)` compared on lookup.
  Sharded (16 locks), 8,192 entries, first-in-first-out eviction counted, `forget(resource)` on release. Categories (18, every record in exactly one,
  `unclassified` = a path nobody named, `unaccounted` = calls - sum, must be 0). Line printed with the sync lines (`descriptor::sync_line`).
- `descriptor/host/dedup.rs` (D3D12 glue): kept descriptors in a CPU-side heap of 8,193 slots (last = the null view). Texture shader views of a title
  object with a host copy are offered; hit = `CopyDescriptorsSimple` from the kept slot (serve) or into this thread's staged scratch slot (count: the
  real making still runs, so count changes no descriptor); miss = real making, then the staged slot is copied into the store. Null views (made null
  record) are offered the same way. Everything else is counted as "not offered" by kind (constant, placed, UAV, sampler, buffers without copy,
  diagnostics-observed, no staged slot), never as a miss. The entry holds the host texture (strong reference): the address in its key cannot be another
  object's while the entry lives (I_Lim: it keeps up to 8,192 host textures alive longer than the title's slot).
- Contract: CP-A13 KEPT (descriptor heap records are plain stores by the title and re-read every time they change: the sync still reads and compares
  every changed record; only the Create is replaced by a copy). Nothing title-visible changes: the host descriptor is the same bytes either way
  (control: in count mode the hit and the real making run side by side; a byte compare of the two descriptors is NOT built, see sec. 6).
  The host descriptor's representation is not visible to the title (MEM-A32 says what the 32-bit heap holds, not the host's form): SILENT, unchanged.
- NEW today: split by heap part (ARCH4-HOME-SCOUT-1 F3 hand-off). `heap_twin::part_rank` / `part_layout` (rank of the title's part by address; parts
  exist only with HEAP_TWIN on), `nativerank` (`sync_record`: per part, changed records, with the view tag, left to a draw's table, waits for a draw,
  no view and slot showed none, made; `unaccounted` per part must be 0; `made` by part and kind with repeats), `descdedup` (category counts and call ms
  per part). Printed as `BY HEAP PART (...layout...)` at the end of both lines. Part names a, b, c, d, e by address (a 10 MiB 0x1004, b 1 MiB 0x1404,
  c 27 MiB "the ring" 0x8404 per the scout note; `none` = in no recorded part).

## 3. How to read the part split (the question F3 asks)
Part c lies in both the 38 MiB descriptor heap placement and the 174 MiB registered buffer. Per part, in the `BY HEAP PART` text of the
NATIVE-RANK line: `changed records` = records the sync found different from what it last saw; `with the view tag` = of them, real descriptor records
(tag word = VIEW_TAG); the rest are bytes that are not views of ours (buffer data / ring contents or null records).
- c: `with the view tag` ~ 0 of a large `changed records` => the ring is not descriptors: what is made there is non-descriptors; stop reading it as
  descriptors (F3's route; this task's dedup does not apply to c).
- c: `with the view tag` large and `made` large => it holds descriptor records and the dedup counts below apply to it.
- "no view, slot showed none" (counted before the making, never reaches `mirror`) and "made" with kind `no views` = non-view records.
Limits: with `VICTORY_HEAP_TWIN` off no part is recorded and everything reads under `none`; the line says so ("NOT OBSERVED"), a zero is not read as
"c holds none". The split is by the record's address (CODE: `start + index * step`), whole records (a record that straddles is the first byte's).

## 4. What a run must read (one launch: FAST + `VICTORY_PREP_SPLIT=1` + `VICTORY_DESC_BY_CONTENT=count` + HEAP_TWIN on, then `=1`; helipad)
Count stage (no frame effect expected beyond the store's own copies; count mode does the real making AND a scratch copy per offered record):
1. `descriptor making by content` line: `unaccounted 0.0` (else a path is uncounted: fix first), `unclassified 0.0`; offered: texture views N of which in the
   store H (hit rate = H / N), null views made; `store ... stored new / replaced (record over another object) / evicted / forgotten`.
2. Cost: `texture view making X us each` (the real Create) against `a hit's copy into a scratch slot Y us each`; null views the same.
   Saving per frame (summed thread time) = hits x (X - Y) + null made x (Xnull - Ynull). Positive control: hits > 0 AND replaced/forgotten > 0 in
   the shipping configuration (the same line prints both; a hit rate of 0 with offered > 0 = the keys never repeat, a real zero).
3. `BY HEAP PART` on both lines (sec. 3).
4. The prep split line: `desc_make` ms by thread, `desc_lock`, `desc_create`; `heaps_wait` ms and calls (the wall bound).
Serve stage (`=1`): same lines; frame median against the ledgered helipad FAST 30.5 / 30.2 ms (launch noise 2.6 ms; the prep split line is the finer
instrument), `heaps_wait` before / after.
What the count stage shows it would save in wall ms on the submitting thread: NOT MEASURED (nothing was run: no game by agents). Upper bound known today:
`heaps_wait` 2.25-2.52 ms; the dedup removes only the Create part of the making (a fraction of a round that also reads and sorts), so the wall gain is
bounded by (`making` share of the round) x (saving fraction) x 2.3 ms. By the brief's numbers (92 % of records "made before", lower bound) the ceiling
is below 2.3 ms; a gain above 1 ms would need the making to dominate the round (U_Lim, the `making` split in the sync line answers it).
PARK NUMBER: park it if, in the serve run, `heaps_wait` falls by less than 0.5 ms (about a fifth of its 2.3 ms; below the launch noise of the frame)
AND the count line's summed saving (hits x (X - Y)) is under 2 ms a frame; or if the hit rate of offered texture views is under 30 %. Labelled I_Lim
(this implementation's store and copy cost), not H_Lim: a different key (per object generation) or serving from the title's own table could change it.

## 5. Tests (targeted, through `tools\lock.cmd run --kind test`: not check.py)
`cargo test -p victory-gpu --lib -- descdedup:: nativerank:: heap_twin::tests::a_part_rank`: RESULT 17 passed, 0 failed (14:16, lock slot, exit 0), plus `cargo check -p victory-gpu --lib --features diagnostics` clean (14:17). One test failed on the first run (a global lossy table shared between two tests: my new test reused record bytes); fixed by distinct bytes.
Must-fail cases: the same record over another object must MISS (`the_same_record_over_another_object_misses`: lookup over texture 2 and over another
base level is `Found::Object`, never served); a recreated object misses (`a_recreated_object_misses`: forget + a new address); a stale entry after free
is not served (`a_stale_entry_after_free_is_not_served`, and a forget that drops everything fails the second lookup); the mutation (key without
object identity: `ignore_object` test flag) is caught (`the_mutation_without_object_identity_is_caught`: the real store passes the check the
mutant fails); bounded + FIFO eviction; the switch is off unless `1` / `count`; every record in one category with unaccounted as a positive control;
the counters are wired where the work is (source look: the jobs enter the scope, `mirror` keeps a tally, `forget` calls the store, every category is
set somewhere); by-part: parts add up to totals (`the_split_by_heap_part_adds_up*`, the control: an unsorted changed record shows as `unaccounted 1.0`),
`a_part_rank_is_its_place_by_address` (a gap address has no part).
NOT tested: the D3D12 glue (`dedup.rs`) has no device test (no device in unit tests): `CopyDescriptorsSimple` hit/miss equality is not checked byte-for-byte.

## 6. NOT verified
- No run. No compile of other crates (only `victory-gpu` lib tests built); the full check.py is for the train.
- Whether a copy equals the made descriptor: not compared (a count-mode byte compare of the scratch copy against the real making's descriptor would
  be the observer; reading a descriptor back is not possible on a CPU heap through the API except by copying it to a readable place: U_Lim / I_Lim).
  The risk is a key that omits something the descriptor is made from (format override, plane, mip clamp, sampler-feedback, the resource's other
  state): the key includes the record words, host texture, base level and first-shown level only. A SILENT field is a reason to compare in a count run.
- `observed()` (diagnostics photo / object-motion) leaves the making alone; not exercised.
- Sampler heaps are never offered (counted as samplers).
