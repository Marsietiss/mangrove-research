# REVIEW-MERGE-1: independent review of the play/stack-merged merges (2026-12-06, 06:4x)

Read-only: no commit, no edit in `build-playable`. The uncommitted MAX edit in
`crates/victory-gpu/src/prepsplit.rs` was not touched.

Reviewed: `485ade078` (play/0.4.6-perf into the stack), `583edf9da` (max/stack-run), `e333911c0`
(rel/0.4.6-dev.1), `641e4078a` (compile fixes), all in `W\build-playable`.

## Verdict: MERGE OK for the default path; FIX FIRST (one item) before any run with `VICTORY_ASK_FLUSH=1`

- P0: none found.
- P1: 1 (a release fix dropped from `ask_more`; only reachable with `VICTORY_ASK_FLUSH=1`).
- P2: 6.

Not run by me: compile or tests. The lock queue was behind MAX's measured-run gate (no grant before about 06:57,
mem 1.1 GB free), and MAX's `check.py` of this worktree is the compile evidence. Everything below is static:
diffs against both parents plus a mechanical "lines added by a parent that are absent from the merge" scan
(per file, whitespace-normalised, lines over 12 characters).

## Findings

### P1-1: `ask_more` lost the release's "standing asking may have ended" guard (WT-A7, CP-A25)
- Where: `crates/victory-gpu/src/watch.rs:1260` (kept check) versus `:1352-1354` (`ahead` extended).
  The release's version (`9498c7bc2:crates/victory-gpu/src/watch.rs`, `ask_more`, the final block) wrapped the
  extension in `if j.kept { let mut all = take(&mut j.ahead); all.extend(asked); j.ahead = disjoint(all); }` with the
  comment "(The standing asking may have ended meanwhile: the pages found are noted all the same, the kernel's
  bits are reset; what `ahead` held is cleared with it, and nothing is added to it.)". It came with commit
  `9ccaa5b1d` (ASK_FLUSH). The merge kept the stack's by-reservation (S3) `ask_more`, which checks
  `journal().kept` once at the top, drops the read lock, walks the kernel, then extends `ahead` unconditionally.
- Failure sequence (`VICTORY_ASK_FLUSH=1`):
  1. Flush thread A enters `ask_more` and passes `journal().kept` at `:1260`.
  2. A walks the kernel and resets the write-watch bits of its pieces.
  3. Thread B calls `ask_once_end()` (`watch.rs:1925`: "title memory was written in a way the journal was not
     told" or the submission ends). That sets `kept = false` and `ahead.clear()`.
  4. A takes `journal_mut()`, extends `ahead` with `asked`, and notes the pages.
  5. `kept` is false but `ahead` now covers those ranges. `asked()` (`watch.rs:2078-2095`) tests
     `covers(&j.ahead, ..)` with no `kept` check and answers from the journal.
  6. Title writes after A's asking are never asked for until the next `ask_ahead_done()`/`ask_once_end()` clears
     `ahead` (`:1582`). A card copy of those ranges can then miss a title write: a lost title write (WT-A7: bits
     reset only by an asking whose answer the journal keeps; CP-A25).
- Pre-existing on the stack as well (the stack's `ask_more` had the same hole), so not a regression against the
  stack, but a regression against the release, which had fixed it.
- Smallest fix: re-add the guard around `:1352-1354`: `if j.kept { ...extend ahead... }`; keep `note_any` and the
  `j.res` push unconditional only if `j.kept` (the `by_res` marks name the asking). Add a must-fail test: end the
  asking between the top check and the lock (a test hook like `ASK_FLUSH_IN_TEST`) and assert `!covers(ahead)`.
- Default path: unaffected. `ask_more` is reached only through `ask_flush_more` (needs `ask_flush()`), and the
  launcher `Play-mangrove.cmd` does not set `VICTORY_ASK_FLUSH`.
- Class: I_Lim (our code; trivial change).

## P2

### P2-1: the kept `ask_more` re-asks ranges `ahead` already holds (cost, ASK_FLUSH=1 only)
- The release skipped pieces `covers(&j.ahead, ..)` (its fifth counter, "left to the standing asking"). The merge
  keeps the stack's rule and says so at `watch.rs:1378-1385` and in the test (`:9275-9279`). Each flush asks the
  held ranges again, which costs kernel askings for pages the standing asking already covers. Correctness is
  safe: a write between two flushes is still found (test `ask_flush_asks_a_flush_once_and_a_later_write_is_still_found`).
  This is a deliberate single-implementation choice; record it so the release's saved cost is not assumed.
- The frame line lost the release's "ranges left to the standing asking that held them" field
  (`host.rs`, `flush_asks` print). Any A/B note that quoted that number cannot be reproduced on this build.

### P2-2: stale doc on the rewritten ASK_FLUSH test
- `watch.rs:9227-9237` still says "a range the standing asking holds is left to it" and lists the release's
  must-fail control (2) ("one that asks the ranges `ahead` holds again notes page 6's write"). The assertions at
  `:9262` and `:9279` now require the opposite (`[1, 1, 1, 3]`; page 6 re-noted). Control (2) is inverted, not
  missing a must-fail: fix the comment so the next reader does not "restore" the release rule.

### P2-3: the ARCH-1-on branch of `XMemAllocatePhysicalPages` has no test (the conflict resolution asked about)
- `xmem.rs:1442-1445`: `per = if arch1_section_enabled() { (256 << 20) / PAGE } else { section_pages() }`. Tests
  drive `allocate_pages(.., per)` directly, so neither the 256 MiB size nor "ARCH-1 ignores `VICTORY_SECTION_MB`" is
  asserted (ARCH-1 is off in unit tests). Mutating `256 << 20` or swapping the branches passes the suite.
- Fix: factor `fn sections_per(arch1: bool, mb: usize) -> usize` and add a test with a must-fail (swapped branch).
- I read the logic and it is correct: ARCH-1 on gives 4096-page sections (256 MiB / 64 KiB) with a smaller last
  one; off gives `VICTORY_SECTION_MB` (0: one section). `per_section = sections.first().pages` is right for both
  because only the last section is short. `XMemFreePhysicalPages` `section_spans` still uses `slice.index * PAGE`
  per section, which matches.

### P2-4: `VICTORY_SECTION_MB=2` is silently ignored when ARCH-1 is on
- `Play-mangrove.cmd:256` sets it, and the `launch_var!` text (`xmem.rs:1383`) does not mention the override.
  A playable run with ARCH-1 on gets 256 MiB sections, not the 2 MiB freeze fix, with no log line, so a "freeze fix
  on" claim for an ARCH-1 run is wrong. Separately, `inplace::section_mb_on()` (`inplace.rs:1582`) re-reads the
  variable and merges the census lines even when ARCH-1 made the sections 256 MiB. Fix: one log line at the first
  allocation naming the size in effect and why, and have the census ask `xmem`, not the environment.
- Also unverified by me: the earlier run of this review noted the generated `ab.py` profiles do not carry
  `VICTORY_SECTION_MB` (only the launcher does). If so, profile runs use one 6.1 GiB section. MAX to check
  `tools-ab` profiles when judging the freeze fix.

### P2-5: default-on switches differ from the stack when no launcher sets them
- `0.4.6-perf` flipped in-code defaults: `VICTORY_MAP_DECOUPLE` 0 to 3, `VICTORY_LAZY_COMPARE_MB` unset to 64,
  `VICTORY_LAZY_HOLDBACK` 0 to 1, and `unified_back` now uses `Live::with_default` (follows `VICTORY_EXPERIMENTAL_PERF`;
  default still 0). "All switches off" on 641e4078a is therefore not the stack's baseline: a harness profile that
  leaves them unset runs the freeze fix and the lazy compare. For an A/B against stack numbers pin
  `VICTORY_MAP_DECOUPLE=0`, `VICTORY_LAZY_COMPARE_MB=0`, `VICTORY_LAZY_HOLDBACK=0`. Rule: SILENT (pacing and copy
  scheduling are not in the contracts); title-visible effect of MAP_DECOUPLE=3 together with the ARCH-1 lease
  (`arch1_section_freeing`) path has no test I could find (U_Lim, not a defect).

### P2-6: `title_memory_section` re-registration leaks the `whole` view (pre-existing in both parents)
- `inplace.rs:447` `v.whole.remove(&section)` drops our `beside`/`section_whole` base without unmapping it. The
  stack re-registers a section as committed when it imports it (`commit_section`), so a lease-canary view made
  before the import is leaked and a second one is mapped later. The old `Vec::retain` did the same; the merge only
  keeps it. The comment says the view stays mapped on purpose ("someone may be writing through it"), so it is a
  leak, not a use-after-free (I_Lim).

## What I checked and could not break

- `xmem.rs` allocation sectioning (`:1426-1509`): `make_section` delegates to `make_physical_section` with
  `arch1_section_enabled()`; the test counters `made()`/`unmade()` pair up (Drop at `:1121`); all earlier sections
  are dropped when a later one fails; the page numbers are one run `FRAMES` apart whatever the sections.
- `MapTimed` placement: after `pages.to_vec()` and before the heap-twin early returns in `XMemMapPhysicalPages`;
  at the top of `map_alias`; in `map_aliases` after the early `all(map_alias)` fallback, so no double count. It is
  declared before the guards, so it drops last and the 1 Hz log line is written with no lock held. Off: one
  `LazyLock<bool>` read.
- `follows()` replaces the `ptr_eq`/`index` run test at all four run sites (`runs`, `XMemMapPhysicalPages`,
  `map_kept`, `map_alias_coalesced`); `page_window` counts a split at a section end (`BOUND_BUFFERED`).
- `inplace.rs` `Views.sections`/`whole` as `BTreeMap`: every use compiled to keyed access (`:443-460, :767, :867-916,
  :937, :1574`). A re-given handle replaces the entry and drops `whole` (as before); `title_memory_section_gone`
  now also removes the `sections` entry (the release's change; `section_whole`/`section_source` then return None
  for a closed handle, and a handle is closed only after its views are gone). The 3000-section test uses its own
  handles and the census tests only use `contains`, so they do not interfere under parallel `cargo test`.
- ASK_FLUSH is one implementation: one `launch_var!("VICTORY_ASK_FLUSH")` (watch.rs:1105), one `ask_flush()`, one
  `FLUSH_ASKS` (4 counters), `ask_flush_ahead`/`ask_flush_textures` for the release's call sites. Off path:
  `ask_flush_more` returns false with nothing counted, so `ask_ahead` runs as before; the textures site has the
  same three-way condition as the stack's. No launch var is declared twice in the tree (231 scanned; the one
  repeat is the `VICTORY_VAR` doc example).
- `descriptor/host.rs` (merge 1): the stack's `alias_epoch` is threaded through `make_locked_primary` (3 `false`
  sites, 1 `true` site in `mirror`), `make_observed_aux`, `make_observed`, and the `ListView.alias_epoch` write at
  `:3827`; `note_alias_slot` follows each make. The release's `sr_provenance`, photo book, aux views,
  `LOOK_QUIET` and `native_sr_encoder` hooks are all present. The compile fix (`let mut create`) changes nothing
  else.
- `host.rs`/`send.rs` (merge 1): the release moved the submission impls into `host/submission.rs`; the merge keeps
  them inline in `host.rs`. Of 5300 lines of the release's `submission.rs`, 41 are absent from the merged
  `host.rs`; 38 were already gone from the base (the stack changed them) and the other 3 are
  equivalent forms (`for (slot,list) in runs`, `wait_ok`, `prelude.record(.., &mut record)`; `wait_ok` is kept at
  `host.rs:13052`). `Own` keeps the `diagnostics` `probe` field next to `l0_in_layout`. The merge-1 `Prepared`
  line in `send.rs` that my scan flagged is the same line with the extra fields.
- Merge 2 (`583edf9da`): a clean auto-merge; no line of either parent is missing.
- Merge 3 outside `xmem.rs`/`inplace.rs`: `cullcount.rs`, `list.rs`, `dropwhy.rs`, `shadow.rs` (`update_inner` wrapper
  and `cullcount::left_out`), `pipeline.rs::hashes_of` and `Play-mangrove.cmd` are additions only; the release test
  `the_release_launcher_starts_with_two_mib_sections` matches the launcher line.
- Tests: the inplace/xmem test sets of both sides are present and concatenated (no duplicate test names); the stack's
  own ASK_FLUSH tests were adapted (`[1,1,1,3]`) and still carry their must-fail controls.

## Sources used
- graphify-code: `query_graph`, `get_node`, `get_neighbors`, `affected` on `section_whole`, `views_mut`,
  `make_physical_section`. The graph snapshot predates the merge (it lacks `allocate_pages`/`make_section`), so
  each hit was re-read in the worktree at the named range.
- graphify-notes: one query on `ask_more`/standing asking; nothing recorded on the race.
- graphify-kit and Exa: not used. No title-visible kit claim and no driver/D3D12 behaviour is asserted; the
  rule ids (WT-A7, CP-A25) are quoted from the code comments of `watch.rs`, not re-derived from the contracts.
- Git diffs of the merges against both parents and a mechanical lost-line scan (a review tool over the merge
  commits, not a lookup sweep of the tree).
