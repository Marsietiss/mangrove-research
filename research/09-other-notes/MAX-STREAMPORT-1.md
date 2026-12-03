# MAX-STREAMPORT-1: three trustno1 streaming PRs ported behind switches

2026-11-30, MAX streamport agent. Branch `exp/max-streamport` (from `exp/max-stream` bec82db5f), worktree `build-max-streamport`.
No game launched, nothing pushed, no exe built (cargo test only, BUILD-HOLD taken around each run).
Kit: GDKX 10.0.26100.9661, `[kit-docs-root]/` (`DS\` = `[kit-dir:6293b636]\`,
`REF\` = `[kit-dir:a01514bb]\`). Our tree is older than the PRs' base: none of the three was present.

All three are OFF by default (old path), live switches in `victory-gpu/src/perf.rs` (menu, `set_switch`, launch variable).

| Switch (live name) | Launch variable | PR | Default |
|---|---|---|---|
| `dstorage_overwrite` | `VICTORY_DSTORAGE_OVERWRITE=1` | #3607 (tphira612) | 0 |
| `dstorage_file_hold` | `VICTORY_DSTORAGE_FILE_HOLD=1` | #3586 (fl4rion) | 0 |
| `hash_slices` | `VICTORY_HASH_SLICES=1` | #3592 (fl4rion) | 0 |

## 1. #3607 zeroing (`dstorage_overwrite`)
Kit: silent on buffer contents; the contract that matters is only that the destination gets the decoded bytes (`DS\directstorage-compression.md`,
zlib then BCPack, `IntermediateSize` = size after zlib). Nothing in the kit says anything about our scratch memory.
Our tree has no spare-buffer pool at all (the PR's `Scratch` does not exist here): the source is `vec![0; size]` + `read_into`, the intermediate
`vec![0; intermediate_size]` + `inflate` + `truncate(n)`. Merely dropping the zeroing would need uninitialised memory handed to safe code, so
the port adds a small per-thread spare (one source buffer, one intermediate, up to 16 MiB each) and `Scratch::for_overwrite`: a spare buffer is
resized (only the part past its old length is zeroed), never zeroed whole. Every byte was initialised once, so no uninitialised read.
Equivalent output: the source is filled whole by `read_into` or the request fails and the buffer is dropped unread; the intermediate is cut to the
`n` bytes zlib wrote before BCPack reads it. The scattered-page write buffer stays zeroed (untouched). Not always-on: it is new machinery
(the gain in the PR comes from reuse; with a fresh calloc the zeroing is nearly free for big buffers), so it needs the switch and a measurement.
Tests (hle): `a_buffer_to_write_over_is_reused_without_zeroing`, `requests_through_reused_buffers_give_the_same_bytes` (6 zlib file requests of
different sizes through one worker, each equal to the plain bytes). PR micro numbers are the author's (5900X): 8 MiB 1,559 -> 845 us; ours not measured.

## 2. #3586 file hold (`dstorage_file_hold`)
Kit: `[kit-ref:02338412]` (Close, explicit or by the last release, blocks until all outstanding I/O
on the file is complete) and `DS\directstorage-overview.md` ~322-326 (same, both ways to close). So on the console a title may release the file
right after enqueue and its reads still complete with the file's bytes; our `release` freed the object under the workers. Our tree had no
equivalent (`Read` was `Copy`, the worker read through the raw pointer; `grep FileHold` none). Port: `FileHold` (add_ref at enqueue, released after the read
by the worker, outside the scheduler lock, or when the read is dropped unrun). Difference to the console: Release returns at once, the close happens later
(the title cannot see the difference except through `GetHandle`). Our file vtable has no explicit `Close` slot (all `missing`), so only the release path exists.
Tests: `a_file_released_with_reads_in_flight_is_read` (8 x 64 KiB, released right after submit, S_OK and exact bytes),
`a_read_holds_its_file_only_with_the_switch` (refcount +1 with hold, unchanged off, none for memory sources, given back on drop).

## 3. #3592 piece-hash slices (`hash_slices`)
Kit: silent (our own card-copy design). `grep 'first whole copies'` in our tree: no such log label; the allocation is in `shadow.rs`
`card_make_before` (one `uav_buffer(card_hash_bytes(size))` per copy, called from `host.rs` card-copy preparation on the submitting thread) -
exactly the PR's target. Port: `Before {buffer, gpu, class}`, shared 4 MiB buffers, classes 256 B..4 MiB, leftovers of a replaced block go to the free
lists, slices return in `Shadow::drop`. The two places that bound the hash buffer as a root UAV (`host.rs`, the first-hash pass and the compare)
now use `Shadow::card_before_gpu()` (the slice address; for an own buffer it is the same address as before). Switch off: `make(bytes)` per copy as before.
Note: the PR text says slices lie on a multiple of their own size; they do not (only 256 B), which root views allow; the leftover split respects the real alignment.
Lifetime assumption (from the PR, same as before for per-copy buffers): a slice is given back when the `Shadow` is dropped, which happens after the card ran the last
submission holding it (`CardPlan` holds the copies).
Tests (gpu): `hash_classes`, `hash_slices_lie_apart_and_come_back` (3,000 copies of mixed sizes: no overlap, inside block, 1 shared buffer, a given-back slice is the next
of its size), `the_end_of_a_block_is_not_lost`. The pool is generic over the buffer type so these need no GPU. "Same hashes" is NOT tested on a GPU: the hash and compare
shaders are unchanged, only the address passed to them; the proof is the run (watch card-copy mismatch/stale-piece lines, `card copies` summary, VRAM).
Perf claims (871 ms -> 0, ~240 MB) are the author's from an RTX 5070 Ti; nothing measured here.

## Tests run (targeted, no full suite)
hle `dstorage::tests` 6 named (4 new) ok; gpu `shadow::hash_pool_tests` (3) and `perf::tests::the_registry...` ok. `cargo check -p victory-hle --tests` clean.
Not run: full suites, an exe build.
