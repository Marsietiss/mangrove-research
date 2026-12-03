# RINGBOOK-1: the ring book, stage 1 (shadow -> live for booked ring spans)

Worktree `build-ringbook`, branch `max/ringbook`, from head c98882eb2 (base for
check.py: 4030004c9). One commit, 7174fd8a8. No game run, no exe, no push, no
subagents.
Switch `VICTORY_RING_BOOK`: unset/0 = off (nothing installed, no book calls);
`1` or `check` = hooks report and each refresh compares the book with the
write watch (counts only); `live` = for a refresh wholly inside one booked
chunk with no miss, the book's pages are the written set and the watch is not
asked for it.

The title's bytes are not in the repo. The site offsets, the state and node
field offsets (top +0x90, left +0x98, node base +0x10, node next +0x38, the
TLS fields) are the reference doc's; the runtime prologues are read at
install by `callhook::hook_entry_scan` (new), which takes whole instructions
until at least five bytes and refuses anything that is rip-relative or a
branch or a call. The prologues were confirmed against the title image
outside the repo (all are pushes: 5 or 6 bytes) and the scanner revalidates
each at install, so a different build skips the hook instead of patching it.

## Sites hooked (title offsets)

| Site | Hook | Reports |
|---|---|---|
| +0x4d9f450 | entry, after-stub | allocator slow path: state `rcx`; after return, top `+0x90`, bytes left `+0x98` |
| +0x4e32460 | entry, after-stub | the second allocator's slow path, same shape (state `rcx`, same bump allocator) |
| +0x5c280 | entry, after-stub | chunk take: returned node's base `+0x10`; usable length = pool chunk size `+0x75df1cc` less the 0x18 tail record |
| +0x1f75eb0 | entry | chunk give-back: `r8` chunk-node chain through `+0x38`, each node's base `+0x10` |
| +0x24749d0 | entry | the second give-back, same `r8` chain |
| +0x325b4f0 | entry, after-stub | per-pass writer: TLS block via `gs:[0x58]` entry `tls::title_index`; records `+0x8f0`/`+0x910` (24 B), words `+0x8f8`/`+0x918` (4 B), transforms `+0x900`/`+0x91c` (48 B) |

Only chunks whose base lies in the ring (`+0x75df138` start, `+0x75df1d0`
length) are booked; the pool is shared with other users of the take.

New in the loader: `tls::title_index()` (public; set by the TLS redirect) and
`callhook::hook_entry_scan` (runtime prologue). The book is
`victory-gpu/src/ringbook.rs`, the hooks `victory-hle/src/ringhook.rs`;
`run.rs` installs them beside the mouse hook.

## Book semantics

A chunk is `[base, base + usable)`; its spans are:

- the allocator's moving top: the first look names `[top, end)`, and each
  time the top moves down the part it moved over `[top, old top)` is a new
  span, stamped with the watch's asking number;
- the writer's three arrays: the part of each array the counters grew over
  `[ptr + old * size, ptr + new * size)`, or the whole old extent when a
  counter went backwards; one entry per array tag per chunk;
- a span list is capped (32 top spans, 3 arrays). An overflow marks the
  chunk `degraded`, and the live path never takes it.

`tell()` polls the remembered allocator states once per submission (the
submission being built, `host::submissions().0`), re-deriving each chunk's
base as `top - left`; the book's lock is not held while title memory is
read. The title's top moves are the only polled part; the writer's arrays
arrive through the hook.

## The safety net (why live cannot lose a write silently)

- The guards are never removed in stage 1. `live_pages` is used only while
  the range is guarded (`watch::guarded`), so a write the book did not name
  faults.
- The fault handler (`watch::install`'s VEH) calls
  `ringbook::note_guard_write(at)`: a fault in a booked chunk that no span
  names increments that chunk's `misses` and the `tell_miss` counter.
- `live_pages` refuses a chunk with `misses > 0`, with no span, or marked
  degraded or given back; the normal write-watch ask then runs and copies
  what was written. A miss therefore falls back to the watch for that span,
  it is not lost.
- The stage-1 residual: a write to a page the watch had already opened
  (not currently guarded) would not fault, and a skipped ask would not see
  it. That is why live is a separate switch and why the guards stay on; the
  book is not allowed to own memory here.

## Epoch / reuse detection

Every span is tied to the submission that read it: `live_pages` records
`host::submissions().0` (the submission being prepared) on the chunk. A
give-back compares it with `host::submissions().1` (the newest submission all
before which have finished): reader > finished counts `epoch_violations`.
A take of a chunk the book still holds counts `reuses`, and counts the same
violation if its reader has not finished; the take resets the chunk, so the
reused chunk's old spans are never read as seen. The book counts; it does
not claim the bytes were valid.

## Counters

`ringbook::counters()` and the per-512-tell log line: booked spans, bytes
told, tell-miss (guard faults outside the spans), asks avoided, fallbacks,
give-backs, reuses, epoch violations, state polls, writer calls, check
pairs, ask-misses and over-told (check mode's comparison).

## Tests (new, single-threaded)

- `callhook::tests::a_prologue_is_taken_whole_and_straight` (accepts the
  pushes / sub forms; refuses rip-relative, branch, call, short) and
  `a_scanned_prologue_hooks_the_function` (patch, run, return seen).
- `ringbook::tests::off_changes_nothing`,
  `a_told_span_is_the_written_set`, `a_miss_falls_back_to_the_watch`,
  `a_give_back_before_the_readers_fence_is_counted`,
  `a_reuse_before_the_reading_submission_finished_is_counted`,
  `the_tell_records_where_the_top_moved`,
  `a_chunk_given_back_is_not_read_live`,
  `check_compares_the_book_with_the_watch`,
  `the_three_arrays_are_three_tags`.

The must-fails: a miss makes `live_pages` return `None` (the watch is asked;
the counter says so), and a give-back or reuse before the reading
submission's finished watermark increments `epoch_violations`. The off test
asserts every counter stays zero.

One test-build fix outside the feature: `host/send.rs`'s prompt-list test
named `ID3D12Fence` without importing it (the head's fix commit left this
one line), so `victory-gpu`'s test build did not compile. The import is
added; no behaviour changes.

## Verification

- The scanner's decoder was run offline on the first 32 bytes of each of the
  six sites in the title image (outside the repo, no bytes kept): accepted
  with 5 bytes for the two allocator slow paths, the take and the two
  give-backs, and 6 for the writer. The prologues confirmed the register
  arguments: `rcx` is the allocator state, the take's `rax` is the node
  (`+0x10` its base), the give-backs' `r8` chains the nodes (`+0x38`).
- `cargo check -p victory-loader -p victory-hle -p victory-gpu`: clean (only
  pre-existing warnings).
- callhook tests (single-threaded): `cargo test -p victory-loader --lib
  callhook::tests -- --test-threads=1`: 5 passed, 0 failed.
- ringbook tests (single-threaded): `cargo test -p victory-gpu --lib
  ringbook::tests -- --test-threads=1`: 9 passed, 0 failed.
- `python -I tools/check.py build-ringbook --base 4030004c9`:
  `- 11:46 CHECK build-ringbook 7174fd8a8 vs base 4030004c9: unified_back
  6/0; keep_left 0/0; shadow 110/0; inplace 15/0; replan 23/0; lock 158/0;
  smoke 336/0; foxcopyup 4/0; NO NEW FAILURES; log
  check-logs\20261202-114203-build-ringbook.log`

## Residuals

- The doc's 15 to 21 percent of guard faults in booked memory a span does
  not name (the TLS arrays rewritten in place below their old count, the
  taken chunks' writers, the pool's node tails). In live mode those chunks
  fall back to the watch as soon as a fault marks them.
- The TLS-array *setup* places (+0x3370a, +0x3a168, +0x3a18f, +0x5574f) and
  other TLS writers are not taken over; only the per-pass writer is.
- The context-local old-chunk release (`+0x144da9f80`) is not one of the two
  hooked give-backs; a chunk cached in a context and reused by its next slow
  path is detected when the take reports it again, not at that release.
- The tell costs are not measured here (no run). The doc's tell was 4 to 7
  ms a frame against the ask's 3.5, so live is not yet a win by itself; this
  stage is the mechanism and the counts.
- The take/give-back node fields were confirmed from the title image outside
  the repo; a title build that changes them is filtered out by the ring-span
  check for the base, but a node whose `+0x10` coincidentally lies in the
  ring would be booked wrongly. Off by default, check first.
- Off path: `on()`/`mode()` are atomic loads in the refresh and fault paths;
  no hooks, no book, no counter changes.