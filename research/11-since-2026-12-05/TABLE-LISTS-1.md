# TABLE-LISTS-1: Larp's descriptor table model (programs read tables as lists of host slots) (Opus 5.5, acct 2, 2026-12-08 01:45-02:xx; no game)

Branch `max/table-lists` (worktree `W\build-table-lists`, from max/mirror df4a0f30d). Switch **`VICTORY_TABLE_LISTS=0|1`** (launch; default 0). Run it with **`VICTORY_DESC_MIRROR=larpbind`**: then Larp's whole table model is on (MIRROR-1's fill/bind side and slot hold-back, plus these lists).

Credit: **Larp** (gamingwithhomie/larp, GPL-3.0-or-later). Donors: `W\ref\larp-scout-20261207` (a8d0dee) and `W\ref\larp-allkinds-20261207` (1e2ebf4). The code is copied with only its interfaces adapted. Each file names its donor path and lines in its header, and the commit message does too.

Labels: MEASURED (log named) / CODE (file:line) / TEST / KIT / GUESS.

## 0. Items of the brief
| # | item | state |
|---|---|---|
| 1 | Translator behind `VICTORY_TABLE_LISTS`, 0 byte-identical + same key, 1 list reads + new key | DONE: commit below; TEST 4 shader tests + must-fail |
| 2 | GPU side: list filling, place/copy between chunks, half twins, entries by their bytes' place, constants in the heap, wired to larpbind | DONE: commit below; TEST device test + must-fail (sec. 5) |
| 3 | Admission line, unaccounted 0, positive control | DONE: `TABLE-LISTS-1 ...` line (sec. 6); TEST identity |
| 4 | Tests through tools\lock: translator, device, must-fail | DONE (sec. 5) |
| 5 | This note | DONE |
| 6 | Commit with attribution, merge train, board line, target dir deleted | DONE: max/table-lists 37e86040a, queued; merge-tree clean on max/tables-align and integration 9a2643280 |

## 1. What the switch does
- **Off (0).** Translation and cache key are byte-identical to before.
  - CODE: every translator edit sits inside `// TABLE-LISTS{ ... // TABLE-LISTS}` regions, or in the TABLE-LISTS files that `victory-shader/xlate_mask.rs` keeps out of the key (LISTS_FILES).
  - Checked by script: with the regions taken out, lower.rs, emit/mod.rs and shader_cache.rs equal HEAD byte for byte.
  - The GPU side costs one atomic load per site (`tablelists::on()`).
  - `HostHeap::new` reserves the heap-view slot only while the switch is on.
- **On (1).** A translated program reads each **view** table as a list of host view slots.
  - The list is read through `t243`, a root SRV at the card address of the bind's scratch chunk.
  - A table's user-data dword is the list's byte offset there times 8.
  - The descriptor at byte b of the table is the view at the host slot in list dword b/32.
  - Sampler tables are read as before (as in Larp).
  - A constant view's word gives one of:
    - `CONSTANTS_IN_HEAP | 16-byte units` in the heap view (the fed heap, read in place);
    - the slot of a raw view of the constants.
  - A buffer view read only as bytes may get `BYTES_IN_HEAP | units`.
  - A place where the program moves 16-bit halves as unsigned integers gets a single slot holding the unsigned twin view.
  - The cache key takes `VICTORY_TABLE_LISTS=1;slot=243;<hash of the lists code>`, plus a per-program `table-lists:lists` or `table-lists:ours:<fix>`.
  - First launch is **cold**: every program is translated again.
- **Our shader fixes are untouchable** (user 12-07 20:48). This is enforced in code by `table_lists::ours_of`, which is called before the lists lowering. A covered program is translated the old way and its key says so. It is covered by any of:
  - `progreplace::covering_live`: water tile, wave pairs, wave wide, tree cull wide, RT wave wide / rtchain, SKY-LDS;
  - the host RT site programs;
  - Larp's resolve rules;
  - the water tile container.
  - Counted: translator `kept on our fix`; host `our shader fix`.

## 2. Larp function -> our site (donor a8d0dee unless named)
| Larp | donor path:line | ours |
|---|---|---|
| binding scheme, `SLOT_TABLES`, `CONSTANTS_IN_HEAP`, `BYTES_IN_HEAP`, `CONSTANTS_REACH`, `heap_view_slot` | larp-shader `emit/mod.rs` 9-34, `emit/shader.rs` 78-132 | `victory-shader/src/emit/table_lists.rs` (slot 243, not 252 = our strides; heap view = slot before our null slot) |
| `HostShader::slot_views`, `EVERY_ENTRY`, `half_views`, `half_accesses` | larp-shader `emit/mod.rs` 262-298 | `table_lists::Info`, kept by DXIL hash + cache trailer `TLS1` (our HostShader unchanged) |
| `heap_slot` (Table arm) | larp-shader `lower.rs` 9911-9946 | `table_lists_lower.rs` `list_slot`, called at the end of our `heap_index` / `fetched_index` |
| `in_heap`, `through_tables`, `table_constants`, `constants_row/dword` | larp-shader `lower.rs` 9336-9480 | `table_lists_lower.rs` same names |
| smem table-constants arm / buffer table-constants arm | larp-shader `lower.rs` 8208-8233 / 13763-13784 | `lists_constants_scalar` / `lists_constants_vector` |
| `listed` / `listed_shift`, `note_slot` | larp-shader `lower.rs` 9262-9270, 9713-9720, 9308-9326 | `lists_handle`, `lists_bias`, `note_slot` |
| halves (read as halves, half place, unsigned handle) | larp-shader `halves.rs` 1-230, `lower.rs` 13703-13708, 14022-14030, 14079-14092 | `read_only_as_halves`, `places_read_as_halves`, `half_place`, `lists_half_load`, `lists_half_store` |
| `State::table_lists`, `stage_lists` | larp-gpu `draw.rs` 4964-5285 | `victory-gpu/src/draw_table_lists.rs` `State::table_lists` (own lists put together, 3 copy rounds into one chunk, made = offset*8) |
| `stand` | larp-gpu `draw.rs` 5304-5460 | `State::lists_stand` (stands on larpbind's fill + persistent writes, else on the special entries' records) |
| `place` / `put` | larp-gpu `draw.rs` 5698-5737 | `lists_place` / `lists_put` (`HostList::scratch_held`) |
| `list_entry` (constant arm) + `table_constants` + `null_constants` | larp-gpu `draw.rs` 5766-5995, 1473-1584, 6074-6083 | `lists_constants` (in heap via `one_owner_heap::lists_in_heap` -> placed copy -> scratch `defer_fill`), `lists_null_constants` |
| `twin_entry` + `half_twins` | larp-gpu `draw.rs` 6022-6039, 6933-6962 | `lists_twin` + `crate::halves::looked` |
| `halves.rs` (`buffer_format`, `unsigned_twin`, `UNSIGNED`, `twin`, `looked`) | larp-gpu `halves.rs` 1-187 | `victory-gpu/src/halves.rs` |
| `bytes_word` | larp-gpu `draw.rs` 6982-6989 | `lists_bytes` |
| `single` | larp-gpu `draw.rs` 6087-6104 | `lists_single` (our list's dynamic slab, `alloc_dynamic`) |
| `HostHeap::heap_view` | larp-gpu `descriptor/host.rs` | `tablelists::heap_view` (raw view over ONE-OWNER-HEAP-1's fed buffer at `heap_view_slot`, else null raw) |
| `entries_in` | larp-gpu `draw.rs` 1424 | in `lists_stand`: a place past the heap's end reads the null slot |

**Interfaces adapted (CODE), and why:**
- **Entry words.**
  - Larp: the host slot of its staged view (`descriptor::stage`).
  - Ours: the slot our tables already read. That is the title's slot `heap.index(table)+k` for a table bound in place (the descriptor step mirrors it), or the dynamic slot `tables_core` made the table afresh at. Their readable work is `tables_core`'s, which runs before the lists; MIRROR-1's `larp_in_place` does it under larpbind.
- **Constant views.**
  - With lists, a constant view no longer forces a fresh table and is not made into the table's slots (thread-local `LISTS_STAGE`, draw.rs).
- **The list view.**
  - Larp: a raw view at a single slot per chunk.
  - Ours: a root SRV, kept as a root descriptor in `pipeline/host.rs`.
- **Undescribed tables.**
  - Larp drops a draw whose table nothing described.
  - Ours lists it anyway and stands it on the records of its special entries.
- **The fed copy.**
  - Larp's fed copy = ONE-OWNER-HEAP-1's fed buffer (`crate::one_owner_heap`, the existing port).
  - A list's read of it goes into the list's book (`bound_fed_table`), as Larp's refresh ask orders the submission behind the fed copies.
- **In-heap bytes.**
  - Larp adds the in-heap offset through its view shifts.
  - Our translator adds it at the raw read sites (`lists_bias`). Every other use of the entry is noted as a slot view, so the host keeps a view there.

## 3. How it combines with TABLES-ALIGN-1 (VICTORY_TABLES_ALIGN, t244/t245)
- **Lists win** for a program translated through lists.
  - It reads table constants as raw bytes at any 16-byte place, so it needs no 256-byte window and no shift.
  - `lower.rs` `table_cbv_shift` returns None under lists, so the program binds neither 244 nor 245.
  - `plan.cbv_shifted` is false for it.
- A program read the **old way** (our fix, lists form refused) keeps TABLES-ALIGN-1 exactly as without lists.
- Both switches may be on together. They act on disjoint sets of programs.
- `one_owner_heap::lists_in_heap` never binds a window (no `window_made`), so TABLES-ALIGN's window counts are untouched.

## 4. Contract map (kit GDKX 10.0.26100.9661, graphify-kit "Descriptor heaps", d3d12x-differences-from-pc L161; own words)
**Contract question: what does the console guarantee about table contents at draw time, and when may a title rewrite them?**
- KIT: the console page on descriptor heaps differs from PC only in one way: any heap may be the source of a descriptor copy. It says nothing about when the GPU reads a table's records.
- Contract CP-A2: no page gives the moment the GPU reads a descriptor record.
- Contract GX-A30: PC rules apply. The records a bound table names must be valid when the list executes, and (non-volatile ranges) may not change until it finishes.
- CP-A25 (ordering statement 1): the bytes written before the submit call are the bytes that submission reads.

| rule | what the lists do | verdict |
|---|---|---|
| CP-A13 (heaps are WC memory written by plain stores; copies from any heap) | view entries' words name the host slots the descriptor step makes from the records (MIRROR-1 / old step) at submission | KEPT, as before |
| CP-A25 for descriptor records | constant, half-place and byte-entry records are read **at the bind** (Larp does the same); the old fresh-table path also read records at the bind (record hash) | KEPT where the title fills a table whole before binding it (Larp's tablefill premise, counted by MIRROR-1); a record rewritten between bind and submit is missed. The risk is not new: the fresh-table path has it today. Stricter design rule: under larpbind a refill or persistent write rebuilds the list |
| CP-A25 for constant bytes | in the heap view: read on the card at execution from the fed buffer (the list's book takes the bind); scratch: `defer_fill` at submission; placed copy: as the old path | KEPT (bytes as of submission) |
| GX-A30 / PC volatility | a bound list's words live in the host list's scratch until its reset; singles are given back only after the submission ran (`tables_done`) | KEPT |
| title-visible | nothing: host slots past the title's (dynamic, heap view slot before null) | SILENT, host-only |
| halves: unsigned twin instead of the console's 16-bit float/signed conversion | the program moves the halves as integers; the twin carries the same bits | KEPT for UINT/twin formats; other formats counted `unhandled` (read unconverted) |
- Not proven: what the card reads past a table constant's size through the heap view (the heap view shows the following bytes; the console view reads 0). Larp has the same (U_Lim). Through a raw view slot (placed/scratch) reads past the size read 0.

## 5. Tests (MEASURED, tools\lock, --test-threads=1)
- Translator (victory-shader): `cargo test -p victory-shader --lib table_lists`: 4 passed, 0 failed (logs\table-lists-1-test1.log).
  - `a_table_read_lowers_to_a_list_read_only_with_lists`: under 1 a table read becomes a `t243` raw load; under 0 the DXIL is unchanged.
  - `the_cache_key_changes_only_with_lists`.
  - `a_program_our_fixes_cover_keeps_our_translation`.
  - `a_draw_reads_the_descriptor_its_list_names_on_the_device`: a REAL D3D12 dispatch of the translated program. The list `[2,0,3,1,1]` points the table's entries at the real buffer and UAV past decoys, and the draw reads the real one.
  - Must-fail `TABLE_LISTS_MUSTFAIL=1`: the device test FAILED (decoy read), exit 101 (logs\table-lists-1-mustfail1.log).
- GPU side (victory-gpu): `cargo test -p victory-gpu --lib table_lists`: **4 passed, 0 failed** (logs	able-lists-1-gputest2.log; ran on the device: no "no D3D12 device" line).
  - `draw::table_lists::tests::table_lists_name_the_host_slot_of_each_entry_on_the_device`: on the real D3D12 device with a placed title heap. It checks:
    - the list in scratch memory names, at the SRV entry, the host slot whose view was made from the record;
    - at the CBV entry, a dynamic single slot holding a raw view of the constants (scratch filled at submission);
    - the second bind stands;
    - the root view address and dword are offset*8;
    - TABLES 2 = built 1 + stood 1, unaccounted 0.
  - Other tests: `halves::tests::table_lists_half_twins_take_the_unsigned_format_of_the_layout`, `tablelists::tests::table_lists_in_heap_words_are_16_byte_units_inside_the_view`, `tablelists::tests::table_lists_line_accounts_for_every_table`.
  - Must-fail `TABLE_LISTS_MUSTFAIL=1` (each list names the entry after its own): the device test **FAILED as required**, exit 101: the SRV entry's word named slot 4, not 3 (logs	able-lists-1-gpumustfail1.log).
- `cargo check -p victory-gpu --tests`: exit 0 (logs\table-lists-1-gpucheck2.log). Translator check exit 0 (logs\table-lists-1-check2.log).
- NOT tested here (no game: agents never launch):
  - the whole chain in one process;
  - the heap-view path (needs the heap feed: `VICTORY_HEAP_TWIN=1` + feed), which has its pure test only;
  - halves on real title programs.

## 6. Log lines for the run (with the frame line, per frame; nothing while off)
- `TABLE-LISTS-1 (VICTORY_TABLE_LISTS=1, Larp's table model) per frame: TABLES BOUND a = THROUGH LISTS b (built, stood, unset root) + OLD PATH c (our shader fix, lists form refused, other, sampler tables) + dropped with the draw d + unaccounted 0; stages through lists s, t243 bound s' (control: equal), stages dropped; lists copied between chunks, words written; constant entries: in the heap view / placed copy / scratch / null; entries by their bytes' place; half twins (looked, unhandled); single slots. Translator since start: programs through lists, with no table, kept on our fix, lists form refused, half accesses`
- **Positive control (shipping configuration):**
  - `stages through lists` > 0 and `t243 bound` equal to it;
  - THROUGH LISTS > 0;
  - translator `programs through lists` > 0.
  - If `other` is > 0, a translation carried no note (stale cache entry without its trailer): report it.
- Expected in larpmem3 + larpbind:
  - `our shader fix` > 0 (the 76-program canonical list's fixed programs);
  - `in the heap view` > 0 only with the heap feed and twin all.
- Also read: `shader cache: TABLE-LISTS-1 key part` (info, at start); the MIRROR-1 line (`STAGE TABLES`); ONE-OWNER-HEAP-1's line.
- `VICTORY_TABLE_LISTS_WHY=1` prints why the translator refused a program's lists form.

## 7. Profile lines and expected ms
- **MEASURED base.** Run 20261207-081201, prep split line `recording threads per draw`: tables 12.2-13.2 us per draw at about 7,850 draws, about 95-103 ms a frame summed over the recording threads. It was the largest part of the bind there (the whole bind 120-130 ms summed).
- **GUESS.**
  - Lists drop the fresh tables that only a constant view forced: per bind, the record hash of n slots, the dynamic slots and the per-CBV scratch copy into the table's slot.
  - Under larpbind a list stands per fill, so a repeated bind does no record read.
  - Guess: 25-50% of the `tables` part, i.e. 3-6.5 us per draw, about 25-50 ms summed on the recording threads. Wall time on the frame is about 1-4 ms, depending on how the recording threads overlap the submitting thread.
  - Added cost: the list words (n words per built list), one scratch allocation per stage (256-byte rounding), and the singles.
- **Measure with:** `VICTORY_PREP_SPLIT` line (`tables` us per draw), frame ms at matched draws, Tracy zones of `State::bind`. The A/B is larpmem3 + `VICTORY_DESC_MIRROR=larpbind` with lists 0 vs 1, with the picture check (30-frame sheet + blink map). The table model changes what every program reads.
- **First launch is cold:** every program is translated again with the lists key (a different cache key). Expect the shader-compile stutter of a fresh cache in the first minutes. Judge frame time only after it settles, or launch twice.

## 8. Profile
`VICTORY_TABLE_LISTS=1` with `VICTORY_DESC_MIRROR=larpbind` on top of larpmem3. For in-heap constants also the heap feed with the twin on all (`VICTORY_HEAP_TWIN=1`, the profile's feed). Merge train: `max/table-lists`, switch `VICTORY_TABLE_LISTS=1 (with VICTORY_DESC_MIRROR=larpbind)`.

## 9. Sources used
- graphify-code: lower.rs table reads, shader_cache key, draw.rs `tables_core` / `larp_in_place` / `larp_fresh`, `Translated`, pipeline root descriptors.
- graphify-notes: MIRROR-1, TABLES-ALIGN-1.
- graphify-kit: Descriptor heaps, SetComputeRootDescriptorTable, CopyDescriptors. Page read: d3d12x-differences-from-pc "Descriptor heaps".
- Contracts: CP-A2, CP-A13, CP-A25, GX-A30.
- Exa: not used. The kit, the contracts and the donor code answered every question.
