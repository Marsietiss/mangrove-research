# HYBRID-PLACE-2 part B: the edits, to be applied with Edit in W\build-hybrid-place2 (NOT applied; see ../HYBRID-PLACE-2.md sec. B)

Base: integration 729103f48 (worktree W\build-hybrid-place2, branch max/hybrid-place2, clean). Each hunk is one Edit: old text -> new text.
The anchors were checked to occur exactly once in 729103f48.

## crates/victory-gpu/src/heap_twin.rs
1. Imports:
   old `use std::collections::BTreeMap;` + `use std::sync::atomic::{AtomicBool, AtomicU64,`
   new `use std::collections::{BTreeMap, HashMap};` + `use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU64,`
2. `launch_var!("VICTORY_TWIN_HOME", ...)` description: append before the closing `"`:
   `. ranges+offsets (HYBRID-PLACE-2): ranges, plus an offset census per 64 KiB block of the heap: GPU binds counted when bound for a draw or dispatch on every block they cover, by kind, with the descriptor-table entries each shader reads; CPU bytes from the book; the four populations, the binds crossing between them, and with VICTORY_TWIN_OFFSETS_MAP=<file> the per-block table (no behaviour change)`
3. `parse_home`: `Some("ranges") => Home::Ranges,` -> `Some("ranges") | Some("ranges+offsets") => Home::Ranges,` (with a one-line comment).
4. After the end of `fn ranges_report` (before `// Allocation type bits`): insert `census_block.rs` (this folder) whole.
5. In `fn ranges_line`, between `let line = ranges_report(...);` and `book_reset(b);`:
   ```rust
   // HYBRID-PLACE-2 (`ranges+offsets`): the census reads the book's CPU columns before the reset.
   if offsets() {
       census_line(b, frames, binds.iter().sum());
   }
   ```
6. At the end of the file: append `census_tests.rs` (this folder) whole (module `offset_census_tests`, 6 tests).

## crates/victory-gpu/src/draw.rs
7. After `crate::heap_twin::gpu_use(crate::heap_twin::Use::Vertex, v.address);` add
   `crate::heap_twin::drawn(crate::heap_twin::Drawn::Vertex, v.address, u64::from(v.size));`
8. After `crate::heap_twin::gpu_use(crate::heap_twin::Use::Index, v.address);` add
   `crate::heap_twin::drawn(crate::heap_twin::Drawn::Index, v.address, u64::from(v.size));`
9. After the root CBV/SRV `crate::heap_twin::gpu_use(if srv { ...Structured } else { ...Constant }, address);` add
   ```rust
   // HYBRID-PLACE-2 census (`ranges+offsets`; off: one load): a root
   // view has no size, its first block only.
   crate::heap_twin::drawn(
       if srv { crate::heap_twin::Drawn::RootStructured } else { crate::heap_twin::Drawn::RootConstant },
       address,
       1,
   );
   ```
10. After `crate::heap_twin::gpu_use(crate::heap_twin::Use::Unordered, address);` add
    `crate::heap_twin::drawn(crate::heap_twin::Drawn::RootUnordered, address, 1);`
11. In `bind_timed`'s stage loop, just before `lap.part(part::ROOT_VIEWS);` (after the root UAV loop):
    ```rust
    // HYBRID-PLACE-2 census (`VICTORY_TWIN_HOME=ranges+offsets`; off: one
    // load): the descriptor-table entries this stage's shader reads,
    // counted at the bind on the title memory each entry's view covers.
    // Entries a shader picks by a computed index are NOT OBSERVED here.
    if crate::heap_twin::offsets() {
        for u in t.used.iter().filter(|u| u.root == RootType::Table && u.kind != ResourceType::Sampler) {
            if let Some(view) = self.bound_table_view(compute, (u.slot, u.table_offset_dwords))
                && let Some((kind, at, len)) = table_entry_span(u.kind, &view)
            {
                crate::heap_twin::drawn(kind, at, len);
            }
        }
    }
    ```
12. After `crate::heap_twin::gpu_use(crate::heap_twin::Use::Indirect, arguments);` (execute_indirect; `len` = stride x most is in scope) add
    `crate::heap_twin::drawn(crate::heap_twin::Drawn::Indirect, arguments, len);`
13. Before `/// Shader interface metadata shared by every pipeline variant and draw.` + `pub(crate) struct TablePlan {` insert:
    ```rust
    /// HYBRID-PLACE-2 (`VICTORY_TWIN_HOME=ranges+offsets`): the title memory a
    /// descriptor-table entry a shader reads covers, and its kind for the census.
    /// Buffers: the view's range; textures: the resource's span from its first
    /// level (`texture::title_span`); a texture placed in memory: its first byte
    /// (no layout here); samplers: none.
    fn table_entry_span(kind: ResourceType, view: &View) -> Option<(crate::heap_twin::Drawn, u64, u64)> {
        use crate::heap_twin::Drawn;
        match view {
            View::Constant(address, size) => Some((Drawn::TableConstant, *address, u64::from(*size))),
            View::Sampler(_) | View::ConsoleSampler(_) => None,
            _ => {
                let unordered = kind == ResourceType::Uav || matches!(view, View::Unordered(..) | View::Placed(true, ..));
                if let Some((at, len)) = crate::descriptor::host::buffer_range(view) {
                    return Some((if unordered { Drawn::TableUnordered } else { Drawn::TableStructured }, at, len));
                }
                let (at, len) = match view {
                    View::Shader(r, _) | View::Unordered(r, _, _) => crate::texture::title_span(*r as This, 0)?,
                    View::Placed(_, _, desc) => (u64::from(desc[10]) | u64::from(desc[11]) << 32, 1),
                    _ => return None,
                };
                Some((if unordered { Drawn::TableUnordered } else { Drawn::TableTexture }, at, len))
            }
        }
    }
    ```

## Then
`tools\lock run --kind test --owner HYBRID-PLACE-2 -- cargo test --manifest-path W\build-hybrid-place2\Cargo.toml -p victory-gpu --lib -- heap_twin --test-threads=1`
(expect HYBRID-PLACE-1's known base failure `heap_twin_admission_obeys_effective_late_submission` only), a `cargo check -p victory-gpu` and one with `--features diagnostics`, commit, `merge_train.py add max/hybrid-place2 --owner HYBRID-PLACE-2 --switch "VICTORY_TWIN_HOME=ranges+offsets (+ VICTORY_TWIN_OFFSETS_MAP=<file>)" --worktree W\build-hybrid-place2`.
