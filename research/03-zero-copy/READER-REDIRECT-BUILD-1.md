# READER-REDIRECT BUILD 1: reader kinds (R0), producer exemption (R1), per-piece gate (R2)

Implementation sub-agent, 2026-12-02. Worktree `build-ringbook`, branch `max/ringbook`, one commit
`33058f8e8` (parent `c620c3311`, the WC_BAR second arm). Base for `check.py`: `4030004c9`.
No game run, no exe, no push, no subagents. Files: `crates/victory-gpu/src/{readcensus,memclass,shadow,
host,host/send,host/place,host/card_steps,host/upcheck,copykeep,inplace,texture}.rs`.

Design read first: `READER-REDIRECT-1.md` (R0/R1/R2, R3 needs sign-off), `WC-BAR-SECOND-ARM-1.md`,
`READ-CENSUS-1.md`, `READ-CENSUS-REVIEW-1` and `HOMES-2-REVIEW-1` (board), contracts MEM-A29 / LD-A12 /
CP-A13 / LD-A1 / LD-A11 / MEM-A26.

## Switches (all launch-only; every one off = the old path)

| name | kind | values | default |
|---|---|---|---|
| `VICTORY_READER_CLASS` | launch, diag | 1: per-kind counts and the refused copies' ranges and readers (needs `VICTORY_READ_CENSUS=1`) | unset/0 off |
| `VICTORY_CENSUS_PRODUCER_EXEMPT` | launch | 1: a producer read does not block the WC size arm's placement | unset/0 off |
| `VICTORY_CENSUS_PIECE_GATE` | launch | 1: the placement gate asks per memory piece (GPU-RO pieces need no read check) | unset/0 off |
| `VICTORY_READ_CENSUS` | launch, diag | 1: the live census (unchanged) | 0 |
| `VICTORY_WC_BAR`, `VICTORY_WC_BAR_MIN_KB` | launch | unchanged (`=3`, the size arm) | unset |

## R0: reader kinds

`readcensus::Kind`: `Refresh`, `Send`, `Compare`, `Land`, `CopyRun` (producers) and `Other` (consumer).
Untagged sites are `Other`, so an uninstrumented reader counts as a consumer and blocks placement (fail
closed). A thread-local kind, set only while `kinds_on()` (`READER_CLASS` or `PRODUCER_EXEMPT`), and a
per-page bit mask in the census's page map (a page costs one read lock when its kind is already marked).

Tagged entry points (the read of title memory they perform is the copy's own production):

- refresh: `Shadow::copy_now`, `Shadow::take_now`, `Shadow::take_landed_in`, `Shadow::refresh_check`,
  `Staging::refresh_timed` (texture);
- send: `send::prepare`, `send::take`, `Host::fill`, `Host::run_deferred`;
- compare: `Shadow::same_as_reference`, `Shadow::stale_against_title`, `stale_pages`, `upcheck::look`;
- land: `Shadow::card_merge`, `Shadow::card_merge_relay`, `Shadow::copy_back_with`, `Shadow::relay_merge`,
  `Shadow::merge_page_under_writes`;
- copy run: `copykeep::print`, `card_steps::check`, `card_steps::mapped`, `card_steps::take_steps`,
  `place::Copy::prepare`, `inplace::real_part`.

Frame line (the census line, after its old text, only with `VICTORY_READER_CLASS=1`), for all six kinds:
`; refresh: N reads a frame, X MB, P pages; send: ...; compare: ...; land: ...; copy-run: ...; consumer: ...`.
`P` is the 4 KiB pages that kind first marked. Off, the line is byte for byte the old one.

Refused copies: with the class on, every size-arm copy turned down for a read logs one line with its
range and the kinds found there, so the 54 refused copies' bytes and readers become known:
`VICTORY_WC_BAR=3: a copy at 0x... +0x... (N KiB) was turned down: our translation reads it (refresh, consumer there)`.
The kinds text says `no live read counted (a learned read site, or none)` when the census has no mark
there.

## R1: producer exemption

`memclass::read_census_exempt` is `read_census` with the live census's consumer bit only: a page only a
producer read is not `Read`; a consumer read still is; the learned file (`VICTORY_UNIFIED_READ_BLOCKS`,
the title's own reader probe) still answers `Read`, and coverage still must be whole. The WC size arm's
gate asks it with the switch on (`shadow::wc_bar_reads`). Home placement is unchanged (it asks
`read_census`). Rationale (design 2.1): the refresh reads title memory as the copy's truth; there is no
other side to redirect it to, so it can only be exempted. Without the exemption every copied buffer is
refused forever (I_Lim of the census design, not H_Lim).

## R2: per-piece gate

`memclass::read_census_pieces(a, b, exempt)`: `memclass::pieces` cuts the copy by memory class. A
`GPU_RO` piece is skipped entirely (no read check, no coverage check): by contract no conforming GPU
store happens there (MEM-A29 / LD-A12). Every other piece (WC, and UNKNOWN where no record covers it)
must be `Clear` under `read_census` / `read_census_exempt`; `Blind` in one piece makes the copy's answer
`Blind` (refused, reason 5), `Read` in one makes it `Read` (refused, reason 4).

### Split placement is NOT built (I_Lim)

The brief's R2 also names split placement (place the clean pages of a mixed copy, keep the read pages
two-sided). This commit refuses the whole copy on a read in any checked piece instead. Reasons, CODE:

- a `Shadow` has one CPU side (`data`); a placed copy's `buffer` is a `D3D12_HEAP_TYPE_GPU_UPLOAD`
  resource, which cannot be a GPU copy destination, so read pages cannot be sent into the same placed
  resource (the local D3D12 GPU-upload-heap note, 2026-11-30, gives the heap's properties; the upload
  heap's copy-destination rule is the standard one);
- the two shapes that would work each need work this commit cannot validate without a game run:
  (a) two destinations and a per-run refresh route plus a send that skips placed runs (design 2.2's
  "fixed page-run list"), a change to the hot refresh and send paths; (b) keep the whole copy mapped
  and let read pages take the ordinary card-None declared-write landing, which snapshots `data`, here a
  CPU read of card memory at about 294 us a 4 KiB page (READCOUNT-1), and whose landing on mapped
  memory is unproven.
- class: I_Lim (our Shadow's shape and our landing path), not H_Lim. Next step: (a) behind its own
  switch, with a routing test and a kept-range snapshot cost count.

Consequence today: a copy with any consumer read in a non-GPU_RO piece stays unplaced, exactly as
before; R2 adds the GPU-RO pieces and the per-piece coverage answer. R1 is expected to clear most of
the 54 (the design's prediction); R0's line names them in the next run.

## Must-fails (each run alone, `--test-threads=1`)

| test | what must fail it |
|---|---|
| `shadow::fox_zerocopy_tests::the_size_arm_places_a_copy_only_its_producers_read` | the gate ignoring the exemption (mutation applied: FAILED) |
| `shadow::fox_zerocopy_tests::the_size_arm_still_refuses_a_copy_a_consumer_reads` | the exempt answer asking the producer bits instead of the consumer bit (mutation applied: FAILED) |
| `shadow::fox_zerocopy_tests::the_piece_gate_exempts_a_gpu_read_only_piece` | the GPU-RO piece being read-checked (mutation applied: FAILED) |
| `shadow::fox_zerocopy_tests::a_placed_copy_never_enters_the_send` | a placed copy carrying a `Card` (mutation applied: FAILED) |
| `shadow::fox_zerocopy_tests::a_placed_pages_refresh_is_byte_exact` | the refresh writing the wrong side (mutation applied: FAILED); it compares the mapping with a kept copy of the pattern, so a wrong-side write cannot pass |
| `readcensus::tests::a_producer_read_is_not_a_consumer_read` | producer and consumer bits not kept apart |
| `readcensus::tests::the_frame_line_counts_each_kind` | the line not counting per kind, or printing kinds with the switch off |
| `readcensus::tests::the_exempt_answer_still_needs_coverage` | the exemption also exempting coverage |
| `memclass::tests::the_gate_reads_by_kind_and_by_piece` | the gate whole-copy and kind-blind |

Off path: the existing `wc_bar_report_adds_the_size_arms_counts` (arm-off text byte for byte) and the
readcensus line's old prefix pass; with every new switch unset `wc_bar_reads` calls `read_census`
exactly as before and `record` marks every read with the consumer bit only.

## Tests run

- `cargo test -p victory-gpu --lib -- --test-threads=1 readcensus::` 8/8; `memclass::` 7/7.
- The five new shadow tests alone, 5/5, plus the module's existing tests through `check.py` (shadow 121/0).
- `python -I tools/check.py build-ringbook --base 4030004c9` (alone):

```
- 14:47 CHECK build-ringbook 33058f8e8 vs base 4030004c9: unified_back 6/0; keep_left 0/0; shadow 121/0; inplace 15/0; replan 23/0; lock 158/0; smoke 336/0; card_steps 24/0; foxcopyup 4/0; NO NEW FAILURES; log check-logs\20261202-144511-build-ringbook.log
```

Two earlier full runs of the same sources flagged `lock: watch::tests::stores_and_copies_of_the_title_leave_the_guard`
and once `smoke: modules::xmem::tests::copy_page_mappings_lets_a_title_map_run_between_ranges`. Both are
timing tests outside the changed files (`watch.rs`, `titlewrite.rs`, `epochs.rs` are byte-identical to
the parent; `git diff c620c3311` empty). Evidence: the watch test passes alone 3/3, passes with the
parent sources 2/2 and with partial subsets of this change, failed 3/3 in one build of the full change,
and passed 3/3 in a later rebuild of the same commit; the smoke test passes alone and at
`--test-threads=4`, and failed only with the group's default parallelism. Both shift with build layout
and machine load, not with the change's behaviour (neither test executes any changed path: the census
is off in them, and no tagged function is on their path).

## Residuals

- Thread hops: the kind is per thread. A producer tag around a fan-out whose copies run on other threads
  (`send` fill slices, some `card_steps` jobs) does not reach those threads, so their reads count as
  consumers. Fail-closed direction; R0 under-reports producers by that share.
- Readers still uninstrumented (lazy page fill, inplace and titlewrite compares, memory word reads,
  the DirectStorage decoder, texture's raw slice) are consumers or blind: fail closed, as READ-CENSUS-1
  lists. R0b is not built.
- The census is past tense: a consumer read that first appears after placement is not caught (U_Lim,
  unchanged).
- A page read by two kinds counts in both kinds' pages; `kinds_read` is an OR over the range.
- The learned read file still blocks under R1: it is the title's own reader, not ours.
- `read_census_pieces` allocates the piece list once per shadow creation (the gate's call site), not per
  read.
- No run shows any placement effect; the count run (`VICTORY_READ_CENSUS=1`, `VICTORY_READER_CLASS=1`,
  `VICTORY_WC_BAR=3`, `VICTORY_WC_BAR_MIN_KB=256`, and R1/R2 as separate arms) is what names and counts.

## Sources

- graphify-code (the snapshot under `docs/graph/src-current`, 21246 nodes): used for `read_into` /
  `copy_mapped` and the shadow readers; line numbers are the snapshot's, every line checked in the
  worktree. The MCP server does not hold this worktree's graph (`build-ringbook/graphify-out` absent),
  so the shared snapshot was queried.
- graphify-kit: used; it has no page on host reads of engine memory, as READER-REDIRECT-1 section 8
  says. The two rules this rests on are in the contracts (MEM-A29, LD-A12, CP-A13).
- Exa: NOT connected, so not used; nothing here needed a web source (host behaviour and our own code).
- Local D3D12 spec mirror: the GPU upload heap note (`ref/api-docs/DirectX-Specs/d3d/D3D12GPUUploadHeaps.md`)
  for the heap's properties. No kit text copied.