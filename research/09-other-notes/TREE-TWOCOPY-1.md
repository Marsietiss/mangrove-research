# TREE-TWOCOPY-1: the two-copy count (H1), built

2026-12-01, MAX-agent (implementation only: one switch, diagnostics only, off by default; no run, no game).
Worktree `W/build-tree-twocopy`, branch `max/tree-twocopy` off `exp/exp2-patches` (`e9129ed77`).
Line numbers below are that worktree's at the commit named at the end.

Source of the hypothesis: `TREE-MECHANISM-1.md` §1.3 (the one unproven link) and `FLUXER-CORPUS-1.md` T1
(the donor's "two views, two host copies" defect: a view that cannot start 16-byte aligned gets its own
exact host copy, ~7,000 a frame on a sibling tree; their fix = one raw view at offset 0 plus a
base-offset side table). Labels: **CODE** (read at the line), **MEASURED** (a log or binary on disk),
**KIT** (own words, rule ids from `docs/contracts/`), **GUESS**.

Sources used, per the rule and what each gave:
- **graphify-code** (`docs/graph/src-current`, the 11-30 snapshot): `execute_indirect` (draw.rs L5562 in the
  snapshot) -> `find_any` (shadow.rs L8746), `.bind`, `.bind_timed`, `.tables`, `.roots_ref`,
  `buffer_range` (descriptor/host.rs L4361), `find` (shadow.rs L8726), `lookup` (shadow.rs L8761),
  `clamp_now`/`bound_with`/`bound_ahead`/`bound_split_console_groups` (indirect.rs), `dispatch`
  (draw.rs L4141), `dispatch_mesh`, `heap_buffers`. Every call site then re-read in the worktree (the graph
  is a snapshot; the worktree is newer).
- **graphify-notes**: "tree vanish / copy identity / cull / indirect" -> TREE-VANISH-1/2, CULL-READBACK-1/2,
  TREE-MECHANISM-1, TREE-LEADS-1. Nothing newer on the copy-identity link.
- **graphify-kit**: not re-queried here: the contract map below is TREE-MECHANISM-1 §4's, unchanged by a
  diagnostic that reads copies and nothing else; the kit is SILENT on when the card reads indirect
  argument bytes (CP-A2), which is why the count exists rather than a citation.
- **Exa**: not used (MCP down). Nothing in this build depends on a web fact: it counts our own host copies.

---

## 1. What was built (CODE)

Two counts, one switch, `crates/victory-gpu/src/twocopy.rs` (`mod twocopy`, Windows only, unconditional on
the `diagnostics` feature so a release build carries it):

### 1.1 The page held in two copies

`shadow::exact` (`shadow.rs:9723`; hooked at its new-copy point beside `EXACT_STATS[1]`) is the only
maker of a copy of a single view's own bytes; its only caller is `view_home`
(`descriptor/host.rs:1813`), which asks for one when `off_elements` (`:1788`) says the view cannot begin
where the console lets it: a raw view off 16 bytes, a structured view off its elements, a typed one off
16 when its element is no divisor. Each copy made is counted on the 4 KiB title page of its start
address.

Per second the line gives: copies made a frame, pages that got one, pages that got two or more (the page
is then held in the buffer's own copy **and** the view's), the most one page got, and the top three pages.
This is FLUXER's "how many `shadow::exact` copies exist per title page", with the plain copy counted as
the 1 every page inside a buffer always has.

### 1.2 The cull's copy against the clamp's

The counted culls are `CULLS` (`twocopy.rs`): `55679a0547649d0b` (tree), `89d08e561897d4e5` (its imposter
form), then grass/prop culls and the particle draw batch, in that order. At every dispatch of one of them
— direct (`draw.rs` `dispatch`, after `Dispatch`) and indirect (after `ExecuteIndirect`, kind DISPATCH) —
the note walks the stage's used resources, takes each **unordered access buffer view bound through a
table**, resolves it with `descriptor/host.rs::buffer_copy` (`:4543`, the copy the slot shows: the same
lookup `buffer_uav` (`:4914`) made the slot with), and records `(title address, bytes, copy id)`.
`Shadow::id` (`shadow.rs:4914`) is "a number no other copy has had", the copy's identity.

At every indirect draw the clamp (`draw.rs` `execute_indirect`, `find_any` -> `args`, line 5742 at the base
commit) records `(arguments, len, args.id())`, and the count buffer's copy too (`find_any(at, 4)`, line
5750). A read whose range overlaps a cull-written range this frame is counted SAME or DIFFER for that
cull. A read recorded before this frame's cull is compared against the frame before's cull writes (a draw
may be recorded first: the title's order is its own), and counted apart.

Per second, per cull: frames it ran, frames where a clamp read a range it wrote, SAME frames, DIFFER
frames, records, frames no clamp read, frames with no table view. The first 8 DIFFER and 8 SAME reads of
the run are logged singly with both copies' numbers, the range and the cull's name.

## 2. The bar and the controls (pre-registered, before any run)

- **GO H1**: the copies DIFFER on **>= 90 % of the frames in which a counted cull ran and a clamp read a
  range it wrote** (the tree cull read first; each cull's own line stands apart).
- **NO-GO**: they are SAME on >= 90 % of those frames — the clamp reads the copy the cull wrote, and H1
  as stated (a copy-identity split) is dead; the one-frame vanish would then need another mechanism
  (H2's landing side, H1b's heap pass, TREE-MECHANISM-1 §3).
- **Nothing proved** if `read` is 0 a frame: `unread 1.00` / `with no view 1.00` in the line says the run
  answered nothing (202452's lesson: M = 0 proves nothing).
- **Must-fail controls**: `VICTORY_TWO_COPY_COUNT=control` plants, at start, two made-up reads through the
  same classifier — one through the cull's own copy (must say SAME, `ok`), one through another copy (must
  say DIFFER, `ok`), and one outside the range (must say nothing, `ok`) — and logs all three with `ok` or
  `FAIL`. Unit tests carry the same three plus the per-cull tally and the page numbers; either class fails
  if the comparison is inverted (`twocopy.rs` tests).

## 3. What the count does not answer (said plainly)

- **Only the ranges the cull's UAV views cover.** If the args buffer is written by a program not in
  `CULLS`, no read is compared: the run then shows `tree: ran 1.00, read 0.00, with no view ...` and
  proves nothing about H1 rather than disproving it. `CULL_COUNT_HASHES`-style re-listing was not added;
  the list is the code's.
- **Only views bound through a table.** Root-descriptor UAVs are not resolved (the same limit
  `cullcount.rs` in `codex/cull-readback` records). Counted as `with no view`.
- **Same-buffer but stale** stays invisible: if the two resolve to the same copy, the draw may still read
  one-frame-old bytes because `Step::Refresh` copies title memory into that copy at submit
  (`host.rs:13864` at the base). That is `cullreadback`'s question, not this one.
- **Copy identity is not frame provenance.** The count says the draw did not read what the cull wrote
  through its own copy; it does not say the picture went blank. The FLAG (`cullreadback`) or the user's
  eye still owns that.
- **It makes no copy of its own** but `buffer_copy`/`find` can make the plain copy if the slot handed the
  title's memory back and it was let go; rare, diagnostic-only, noted for honesty.

## 4. Contract map (unchanged from TREE-MECHANISM-1 §4; the count only reads)

| rule | what it says | the count | status |
|---|---|---|---|
| CP-A2 | when the card reads bytes behind an address is SILENT as a rule | counted, not licensed | **SILENT -> counted** |
| GX-A6 | packets go through the command processor in sequence | a draw reading a copy the cull did not write is out of that order | **the break the count measures** |
| LD-A1 | one copy of graphics memory on the console | every extra host copy is ours | **read only** |
| MEM-A16 | the same pages at many addresses show the same bytes | two host copies of one page do not share card-side writes (`shadow.rs:5022-5055`) | **counted per page (§1.1)** |
| WT-A19 | every CPU write before the submit is in the journal | unchanged | KEPT |

## 5. Switch table

| switch | kind | values | default | off |
|---|---|---|---|---|
| `VICTORY_TWO_COPY_COUNT` | launch (`launch_var!`) | `0`, `1`, `control` | `0` | one cached flag read a cull dispatch and an indirect draw; nothing else |

When off the binary is byte-identical in behaviour: the only calls are `crate::twocopy::on()` at the cull
dispatch and at the indirect clamp, and `start()`/`line()` from the existing per-second frame-line block.

## 6. The count run (prepared, NOT run: MAX reads the diff and the gates first)

Folder `W/rel045-dev2-check/tree-twocopy/play-coolfox`: the `cull-readback-fixed` play-coolfox copied
(its launcher auto-loads `my-settings.txt` by hand, the 4j trap), the new `victory.exe`, `Play-twocopy.cmd`
with `victory_gpu::shadow=info,victory_gpu::twocopy=info` added to its `VICTORY_LOG`, and:

- `my-settings.txt` = the exp2-patches line (`LATE_WAIT_LISTS=256`, `WC_NO_BACK=2`, `MIN_KB=256`,
  `UNIFIED_BACK=0`, `REPLAN_ASK/TAKE=1`, `SKIP_UNREAD_TWINS=1`, `DESC_MIRROR_CAP=1`,
  `THIN_PEEPHOLE=1`, `THIN_PEEPHOLE_COPIES=0`) plus `VICTORY_TWO_COPY_COUNT=1`, `VICTORY_CULL_COUNT=1`
  (`_HASHES` = the five production culls), `VICTORY_CULL_READBACK=1`, `VICTORY_SUBMIT_SPLIT=0`.
  `CULL_COUNT`/`CULL_READBACK` are no-ops in this branch (`cullcount`/`cullreadback` are not in `exp2`);
  they are kept for a later joined exe and cost nothing.
- `my-settings-control.txt` = the same with `VICTORY_TWO_COPY_COUNT=control`, to run **first** (a few
  seconds in-world): its three `ok` words are the must-pass gate for the count run. Start it with
  `MANGROVE_SETTINGS_FILE=...\my-settings-control.txt`, or rename the two files.

The count's own lines carry the explicit target `victory_gpu::host` and print under every launcher;
`shadow::exact_line` (whose own module `victory_gpu::shadow` **no** launcher we checked lists — the
passframe trap, TREE-MECHANISM-1 T2) prints in this one because the module was added.

Run: 256 lists, free-roam save, the look-away-and-back spot; read the first `two copies control:` line
(must be `ok, ok, ok`), then the `two copies (VICTORY_TWO_COPY_COUNT):` line per second. The question is
answered the moment the cull's `read` is non-zero and the SAME/DIFFER split is clear, not at a fixed
length. Stop with `play-coolfox\STOP-RUN`.

## 7. Results

- **Branch** `max/tree-twocopy`, base `exp/exp2-patches` `e9129ed77`; **commit `d7978bab3`**
  ("two_copy_count: the cull's copies against the indirect clamp's (VICTORY_TWO_COPY_COUNT, off)").
  Files: new `crates/victory-gpu/src/twocopy.rs`; hooks in `lib.rs` (mod), `shadow.rs:9820`
  (`exact_made`), `descriptor/host.rs:4565` (`shown_copy`), `draw.rs:4921,4952` (cull side),
  `draw.rs:5806-5808` (clamp side), `host.rs` frame line (`start()`/`line()`).
- **check.py** (base `e9129ed77`): `unified_back 6/0; keep_left 0/0; shadow 87/0; replan 23/0; reuse 0/0;
  NO NEW FAILURES` (log `check-logs\20261202-000342-build-tree-twocopy.log`).
- **twocopy's own tests** (`cargo test -p victory-gpu --lib --features diagnostics twocopy::`): **5 passed,
  0 failed**. **Must-fail shown**: with the comparison inverted, the same run fails
  `a_planted_same_copy_reads_same_and_a_planted_two_copy_reads_differ` and
  `a_read_outside_the_culls_ranges_is_not_compared` (3 passed, 2 failed), and passes again after the
  revert.
- **Exe**: `cargo build --locked --release -p victory --features diagnostics` through the lock;
  `--version` = `victory 0.1.0`; sha256 **60c15063620a914a8430a24696286bbd21bde1f3b7fbefd6d7d71440d9221887**
  (20,255,232 B); the count's strings are in it. Staged as
  `rel045-dev2-check\tree-twocopy\play-coolfox\victory.exe`.
- **Not done (MAX's, by the brief)**: no game run, no run of the count; the bar stands unmeasured until
  the staged run (section 6). `CULL_COUNT` in `my-settings.txt` is inert in this branch.