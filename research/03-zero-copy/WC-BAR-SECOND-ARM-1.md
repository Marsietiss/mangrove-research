# WC-BAR SECOND ARM 1 (test sub-agent, 2026-12-02)

Worktree `build-ringbook`, branch `max/ringbook`, one commit `c620c3311`
(parent `80ddafd5e`). No game run, no exe, no push, no subagents, Exa NOT
connected. Files: `crates/victory-gpu/src/shadow.rs` only.

## What was wrong

`VICTORY_WC_BAR=3` placed nothing in the game: the gate was
`mode3 && !allow_uav` and every write-combined (WC) copy the title makes is
shader-written (UAV), so every copy was turned down (GPU-UPLOAD-CANARY-1,
CODE + MEASURED). Upstream mode 3 has a second arm, `len >= cutoff` whatever
the resource flag (WCBAR-1 section 2, CODE from upstream 5bb09130); our port
kept only the first arm. This restores that arm, switch-gated.

## The change

- `wc_bar_allowed_at(min, mode, allow_uav, len)`:
  `mode == "3" && (!allow_uav || (min != 0 && len >= min))`.
  With the cutoff off (`min` 0) this is exactly today's `!allow_uav`, byte for
  byte.
- `VICTORY_WC_BAR_MIN_KB` (launch, read once): unset or 0 means the size arm
  is off (today's path). Set to N means copies of at least N KiB are placed
  even when shader-written; a set non-number means 256. `VICTORY_WC_BAR=3` is
  still required.
- The placed D3D12 buffer takes `ALLOW_UNORDERED_ACCESS` for these copies
  (`mapped_card_buffer(size, allow_uav)`); the read-only arm still passes
  false, as before. If the runtime or card refuses the UAV upload resource,
  `wc_mapped_for` returns None, the copy falls back to the ordinary two-sided
  copy, and the line counts it as "refused by the card" (fail-closed).

### The ground (safety)

A size-arm copy is shader-written, so what shaders write must stay on the
card, exactly as `VICTORY_WC_NO_BACK=2` does for card copies (LD-A1 / MEM-A26
break, experimental, user-eyed). The port carries that ground on the copy
itself, so it does not depend on `VICTORY_WC_NO_BACK` being set:

- new `Shadow::wc_bar_uav`, set only by the size-arm placement;
- `gpu_writes` asks it FIRST (before `unified_back` and `wc_no_back`) and
  returns after `wcnoback::left(len)`: no snapshot, no compare, no landing,
  so the CPU mapping of card memory is never read for a declared write.
  (`wc_upstream_keeps` refuses mapped copies, and `wc_card_only` refuses
  them, so without this branch a mapped UAV copy would take the declared
  path and snapshot the mapping.)
- Placement is refused where OUR translation is known to read the copy: the
  read census must say `Clear` over the whole copy. `Read` is refused (reason
  4 "our translation reads it") and `Blind` is refused too (reason 5 "the
  read census blind"), fail-closed as in `crate::home`. A shader-read-only
  (non-UAV) copy is unaffected: the census is title memory's reader and title
  memory is that copy's truth.
- Consequence for runs: the size arm places only with census coverage, so a
  run needs `VICTORY_READ_CENSUS=1` (the live census watches every fresh
  reservation from creation) or a learned clean site. Without it the copy
  line says "the read census blind" and nothing is placed. This is stated
  rather than silently relaxed.

### Line and counters

`wc_bar_text()` keeps its old text byte for byte when the arm is off. With
it on it adds "{second} of them through the size arm
(VICTORY_WC_BAR_MIN_KB={N})" and the two new turn-down reasons. Counters:
`WC_PLACED[3]` (copies, bytes, size-arm copies), `WC_TURNED_DOWN[6]` (0
shader-written below the arm, 1 not wholly WC, 2 caps/budget, 3 card
refused, 4 our translation reads it, 5 census blind). Reason 1 is now also
reported when a shader-written copy lies outside WC memory (before, reason 0
was used); placement behaviour is unchanged.

## Switch table

| name | kind | values | default |
|---|---|---|---|
| `VICTORY_WC_BAR` | launch | 3 | unset (off) |
| `VICTORY_WC_BAR_MB` | launch | MiB cap | 1024 |
| `VICTORY_WC_BAR_MIN_KB` | launch, read once | unset/0 off; N KiB (non-number 256) | unset |
| `VICTORY_READ_CENSUS` | launch, diag | 1 gives the size arm its clearance | 0 |

`VICTORY_WC_BAR_MIN_KB` is declared beside its read (`launch_var!`), so the
switch index takes it; `switches::tests::every_victory_variable_read_is_declared`
does not name it (it still names the old DESC_MIRROR_CAP, SKIP_UNREAD_TWINS,
THIN_PEEPHOLE(_COPIES), GUARD_SHARDED, LOCK_TRIM, AB_MIN_DRAWS, which is the
known failure in that group).

## Tests

10 in `shadow::fox_zerocopy_tests`, all pass (`--test-threads=1` per test,
and all 10 together):

- new `wc_bar_size_arm_places_large_shader_written_copies`: at the cutoff
  placed, one byte below not, cutoff unset never, mode 3 required, read-only
  copies at any size; through `wc_bar_decision` with a clean census.
- new `wc_bar_size_arm_refuses_a_copy_our_translation_reads`: Blind refused
  (reason 5), Clear placed, a read block over any portion refused (reason 4),
  the read does not refuse a read-only copy.
- new `wc_bar_report_adds_the_size_arms_counts`: arm off reads as before
  byte for byte; arm on adds the size-arm and reason counts.
- new `a_size_arm_copy_keeps_its_writes_on_the_card`: an ordinary placed copy
  is not marked, a size-arm copy is (the branch `gpu_writes` asks first).
- kept: `wc_bar_places_only_read_only_write_combined_buffers` (now with the
  arm off), `wc_bar_says_why_it_placed_nothing`, `wc_bar_falls_back_over_the_caps`,
  `l0_dma_refuses_anything_a_shader_writes`,
  `l0_dma_routes_the_gpu_ro_subrange_of_a_shader_writable_buffer`,
  `range_is_gpu_readonly_reads_the_titles_protection`.

Mutations (each applied, the named test run, then restored):

1. drop the UAV gate and the cutoff (place every WC copy): both
   `wc_bar_places_only_read_only_write_combined_buffers` and
   `wc_bar_size_arm_places_large_shader_written_copies` FAIL.
2. drop the cutoff (second arm never applies):
   `wc_bar_size_arm_places_large_shader_written_copies` FAILS.
3. drop the census gate (Read/Blind both pass):
   `wc_bar_size_arm_refuses_a_copy_our_translation_reads` FAILS.

Limitation: the keep-on-card test checks the field and the branch predicate,
not `gpu_writes` end to end (unit tests have no `HostList`); removing the
branch in `gpu_writes` is not caught by it. Same shape as the other tests in
this group.

## Check

`python -I tools/check.py build-ringbook --base 4030004c9`, alone, no game:

```
- 13:45 CHECK build-ringbook c620c3311 vs base 4030004c9: unified_back 6/0; keep_left 0/0; shadow 116/0; inplace 15/0; replan 23/0; lock 158/0; smoke 336/0; foxcopyup 4/0; NO NEW FAILURES; log check-logs\20261202-134256-build-ringbook.log
```

(shadow 116 = 112 before plus the 4 new tests.)

## Labels, residuals, limits

- CODE, not measured: no run, no placement, no ms. The arm's value is the
  `prep_copy` causal lever (MAX-ZEROCOPY-STATUS); unmeasured here.
- Residual (same as WC_NO_BACK=2's ground): a title CPU store into a page
  the shaders wrote is refreshed into the mapping whole (the mapped refresh
  is page-runs; no dword diff, which would need a CPU read of the mapping).
  Upstream's mapped refresh is page-whole too unless SEND_CHANGED. The title
  CPU reading what shaders wrote sees the old bytes (LD-A1 broken by design
  on this ground; the arm is off by default).
- Our-reader check is past tense and needs coverage: a reader that first
  touches the range after placement is not caught. Placement is refused
  when the census is blind, so the count/line shows it.
- ALLOW_UNORDERED_ACCESS on a GPU_UPLOAD resource is UNPROVEN here (the
  canary used neither the flag nor a shader write; upstream's mapped buffers
  always carry it, WCBAR-1 section 2). Class: U_Lim (unknown until a run),
  not H_Lim; a refusal falls back to the two-sided copy and is counted.
- The refresh/landing/deadlock surfaces of the existing `wc_mapped_buffer`
  path are unchanged; the new branch only removes work (no declaration) for
  the size-arm copies. Lock order unchanged: the census call runs at the
  same site and in the same order as `crate::home::wanted`, which is called
  there today.
- The graph is a snapshot (`docs/graph/src-current`, older line numbers);
  every line was checked in the worktree. Kit (graphify-kit) not used: this
  is host D3D12 placement, not a console-visible contract; the D3D12 GPU
  upload heap reference in `ref/api-docs` was read for the heap rules. Exa
  not connected, so not used. Notes graph used: WCBAR-1, GPU-UPLOAD-CANARY-1,
  MAX-ZEROCOPY-STATUS, RING-PUTBACK, EPOCH-COUNT lines via WORKBOARD.

## Next (not this task)

Run with `VICTORY_WC_BAR=3`, `VICTORY_WC_BAR_MIN_KB=256`,
`VICTORY_READ_CENSUS=1` (the clearance), the WC_NO_BACK=2 head config, 256
lists. Read the copy line: placed copies, of those size-arm, and the
turn-down split. If "card refused" dominates, the UAV upload resource is the
wall (U_Lim); if "census blind/read" dominates, the census coverage or our
readers are; if placements appear, judge the picture (faces, hair, glass,
exposure) on WC_NO_BACK=2's ground and then the ms.