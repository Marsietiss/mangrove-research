# C1-EXACT: card test C1 of the `exact` store pass (Sonnet, 2026-12-01)

Built, NOT RUN on the card (the user plays on it). Branch `max/c1-exact` (worktree `build-c1`) off `max/byte-store` 272ab80f4 (contains 0e3bb85b5, bytes.rs 8623ecfd2, condrace `Var::Host`). The store unit of `max/zerocopy-store` 4d6f7d2d8 is already in that branch (store.rs identical, `git diff` empty), so nothing was cherry-picked. Commit 8a50b7d01. New file `crates/victory-gpu/src/host/inplace_land/c1.rs` (test-only module, `#[cfg(test)]`; nothing the game loads).

## What the pass is (the test's own copy, not store.rs)
Thread per dword, 4 lines a group; the group learns each line's changed dwords (card side vs twin). All four bytes changed: ONE plain 32-bit store (raw view, root UAV). Partly changed: only the changed bytes, each through an `R8_UINT` typed view (descriptor table; typed buffers cannot be root descriptors, EXA) of the SAME part. Split form: 8 back-to-back dispatches, dispatch j stores the j-th run of each line (the others return), no barrier between. Then a UAV barrier and a refresh dispatch (twin := card side), timed apart.
SIMPLIFICATION (GUESS on cost): no line list / indirect counts as in store.rs; every dispatch launches all threads and most return at once. So the split form is somewhat dearer here than the real one.

## Commands (MAX runs them with no game; each card test refuses to start beside one)
Built and checked (3 unit tests, no card, pass): `python -I tools\lock.py run --kind test --owner MAX -- cargo test --release -p victory-gpu --lib host::inplace_land::c1:: -j 8` (in `W\build-c1`, about 70 s warm).
Card tests, one after the other, in `W\build-c1`, each wrapped in `python -I ..\tools\lock.py run --kind test --owner MAX --` after `tools\lock wait-idle --gate 20 --owner MAX` (as for a measured run), then `cargo test --release -p victory-gpu --lib <name> -- --ignored --nocapture --test-threads=1`:
1. `host::inplace_land::c1::card_c1_view64` (about 1 min, GUESS)
2. `host::inplace_land::c1::card_c1_cost` (48 rows x 230 rounds; GUESS 5 to 15 min; `VICTORY_C1_BLOCKS=8,140` halves it; `VICTORY_C1_REPEATS` default 220, below 200 refused unless `VICTORY_C1_QUICK=1`)
3. `host::inplace_land::c1::card_c1_safety` (GUESS 6 to 15 min: two normal cases up to 300 s each, four controls up to 30 s each; `VICTORY_C1_STORES` default 4e8 CPU stores a normal case; `VICTORY_C1_VARS=host,wc`)
4. Optional test of the test (about 3 min): the safety test with `VICTORY_C1_COMPARE=0` MUST FAIL (controls not caught, zero denominators).
Whole run GUESS 15 to 30 min. Output: markdown rows on stderr (`--nocapture`).

## Rows that decide
`card_c1_cost` prints a table and at its end `C1 DECIDES`: pass median / p95 ms at 8 and 140 blocks, per layout (scattered / 2-run / 7-8-run lines), bus idle and busy, best of one pass or 8 dispatches. Pass time excludes the card-side generation and the refresh; the table also gives pass+refresh. MEASURED mix per block: 3,894 whole + 3,192 partly changed dwords (545,177 and 446,936 over 140 blocks); partly changed ones have 1/2/3 changed bytes at 10/18/72 % (mean 2.62 = 1.17 MB / 446,936 MEASURED; the weights are a GUESS).
Bar (the number MAX reads): cost of 8 and 140 blocks in ms. For scale, W4A-2 DERIVED 1 to 25 ms a frame for all 140 blocks; the first slice is up to 8 blocks.
FAIL, any one: `wrong` > 0 in any cost row (part not as the model, or a stray store in the guard blocks); view64 wrong > 0; in an exact-pass safety case `undone` > 0, card bytes missing > 0, title bytes wrong or stray bytes changed; a zero denominator (looks while a dispatch was in flight, card bytes checked, fewer than 1e6 CPU stores); a control NOT caught (a missed planted clobber).

## Safety design (A P0-2)
Region of 4,096 lines in a 4 MiB part on `Var::Host` (and `PlainWc`), R8 view over all of it. Per line the card owns whole dwords and partly changed ones (masks 0101, 0001, 1110, 0111, 0011); the CPU owns every other byte. Seven writer threads: plain 1, 2, 4, 8-byte stores, non-temporal 4-byte stores, 16-byte SSE, 32-byte AVX (two SSE if no AVX), beside card dwords (-4/+4), inside partly changed dwords (the other bytes), and in the same 32/64-byte line. Each writer LOOKS before its next store (rising per-byte pattern); a value that went back = undone. Printed denominator: looks made while a dispatch was in flight. Rounds alternate one pass and 8 dispatches. Also checked: every card-owned byte after each round (missing/wrong), every title byte at the end, every byte outside the region (stray).
Controls that must lose: `plant=whole` (whole dword over a partly changed one), `plant=wide` (16-byte store with the twin's old neighbours), `plant=omit` (a card dword left out; the card-side check must name it), plain CPU piece copy (a thread putting stale line images back). A control not caught fails the test. The same plants run on the software adapter in the unit test `the_exact_pass_stores_only_changed_bytes_and_the_plants_are_seen` (passes): exact bytes, and each plant is seen by the same check.

## Contract map (docs/contracts; kit 10.0.26100.9661)
| Rule | Use here | Standing |
|---|---|---|
| LD-A1 / LD-A14 duty (only proven bytes) | exact bytes only; `wrong`, `stray` | tested |
| LD-A15 (same byte, or a byte of the same dword or line, by both) SILENT | canaries sit on neighbour bytes, dwords and the same line; a same-byte race is NOT built (either value) | SILENT; neighbour cases counted |
| LD-A13 (store by address) | not leaned on: typed and raw view stores are tested, not assumed | kit SILENT on views |
| GX-A5 / A6 (one queue) | one queue for the pass; the busy bus is a COPY queue on other buffers, never the part | ours |

## Sources used, each
- Code graph (`graphify-code` query): only the CPU landing's `exact` names in shadow.rs; the base graph holds no inplace_land branch code. The branch was read with git (store.rs head, bytes.rs, gate.rs, private.rs, rig.rs, mix.rs helpers).
- Kit graph: one query on store width; returned only the memory-encryption partial-writes page (a cost statement, a store narrower than 16 bytes is a read-modify-write there) and DXC intrinsics; nothing on view store widths or byte enables to host memory: SILENT.
- Exa (words only): R8_UINT typed UAV formats are supported as a set on D3D12 hardware; typed buffers cannot be root descriptors (so the typed view is a table, the raw one a root UAV); nothing on byte granularity of typed stores into host memory or PCIe merging, so a card merge losing a CPU store stays a GUESS that the canaries test.

## Not covered (a pass here does not close these)
Game load and other queues; `exact` on any card but the 5080; a title store to the SAME byte as a card store (A15, either value); store.rs's line list / indirect form (cost here is the simpler pass); the real byte positions of the mix (layouts follow the measured counts and the run clustering; the byte positions inside a dword are random). Cost is the card's GPU time by timestamps; CPU-side effects (write-combined stores, the write watch) are not in it. Bus busy = a copy queue moving 32 MiB each way in a loop (about PCIe-saturating, GUESS), not the title's real traffic.
The typed view over a 64 MiB part (listed "not checked") is `card_c1_view64`: the first, a middle and the last 64 KiB block, the part's last byte included.
