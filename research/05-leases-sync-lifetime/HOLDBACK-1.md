# HOLDBACK-1: `lazy::hold_back` reconnected behind VICTORY_LAZY_HOLDBACK (tree SUSPECT, not proven)

Branch **max/holdback**, worktree `build-holdback`, off `exp/exp2-patches` **e9129ed77**.
Commits: `922dd1a54` (the switch, the call, the counters, 6 tests), `696a3a6ac` (held-back runs made
before the plan is built; the held copies keyed by address). No game, no push, no release change.

## 1. The find, confirmed

`crates/victory-gpu/src/host/lazy.rs:181 pub(super) fn hold_back(shadow, runs) -> Vec<CardSpan>` has
**no caller** in any branch: grep of `crates/` and `apps/` finds the definition only. It was called in
`0cee88766^` (initial import line, `75e590bac`) at `crates/victory-gpu/src/host.rs:7563`, inside
`Host::card_before`'s sync list, in the loop that records the hash passes of the ranges a send up covers:

```rust
// Pending pieces keep their hashes (`lazy`).
let runs = if lazy::on(shadow) && !whole.iter().any(|s| Arc::ptr_eq(s, shadow)) {
    lazy::hold_back(shadow, runs)
} else { runs };
```

It was dropped in **0cee88766** ("0.2.0-dev.15: sample-mask reset on bind, DirectStorage queue
options and Query1, temporal switch, diagnostics, credits", 2026-11-29 03:44 +0200) — the commit that
added the send-overlap path (`!crate::perf::send_overlap()`, the `CardJobs`/`record_sync`/`record_check`
closures) and with it split `card_before` into `card_whole` / `card_record` / the closures. The diff
moves the hash loop into `record_sync` and deletes exactly the three gate lines; `hold_back` itself
stays, unused. The message names nothing about lazy compare. **Verdict: accidental (CODE), not a
decision** — nothing in the commit or on the board says the gate was wrong.

## 2. What it protects (CODE, from the module's own text)

`host/lazy.rs` header, lines 25-26: "Left out: shader bytes in a 4 KiB page that the CPU sends up
before the piece's compare are lost." The mechanism:

- `select` leaves declared pieces out of a submission's compare and marks them **pending**; their
  stored 128-bit hash (`before`) is the record of what the card held at their last compare.
- A send up copies the CPU's bytes into the card copy for the title's written ranges (4 KiB pages),
  and the sync list then **hashes those pieces again**. With a pending piece that hash now records the
  CPU's bytes: a shader write in the rest of the same 64 KiB piece (or any earlier one the send
  covers) is folded into the baseline and the compare after the submission can never flag it. Lost.
- `hold_back` leaves those pieces out of the hash pass and sets `forced[p] = true`, so `select`
  (declared spans) or `sweep` (the rest) compares them **in this submission**; the compare flags the
  piece and `Shadow::card_merge` puts the bytes that differ from the CPU side into title memory
  (shader.rs:7230 `card_merge`). Only the bytes the title itself sent over are lost, which is the
  console's own order (a later CPU store wins).

`forced` is written **only** by `hold_back` (lazy.rs:232). So in every build since the removal the
lazy line's `forced=` field is **structurally 0**, not merely quiet.

## 3. The evidence the mechanism used to fire (MEASURED, our own logs)

| builds | lazy lines | with `forced>0` |
|---|---|---|
| old rig `bvh-runs\20261128-*` and `20261129-*` (mod17/mod19 binaries, before 0cee88766) | 11,682 | 4,910 (42 %) |
| `freezerun-20261129-213123` + `rel045-dev2-check/*` (every build since, 11-29 21:31 onward) | 10,482 | **0** |

Per-line values before the removal: `forced` 639-1,935 per 5 s (e.g. 20261128-061249 04:13:35Z). This
also matches the collaborator's "0 in every line" (their 536-line sample; ours is larger, same
direction).

## 4. What was built

**Switch** (launch, read once; `victory_core::launch_var!` beside the read):

| name | values | default | effect |
|---|---|---|---|
| `VICTORY_LAZY_HOLDBACK` | `0` / `1` | `0` | `1`: with `VICTORY_LAZY_COMPARE_MB>0` and the copy at least that size, the hash passes after a send leave pending pieces out and force them into this submission's compare. `0`: the old passes, every sent piece hashed again; no counters, no line. |

**Call site** (`Host::card_record`, host.rs): the send list is recorded *after* the plan in this tree,
so reconnecting at the hash passes alone would compare the forced pieces one submission late. The
held runs are therefore made before the plan is built (before the `for (shadow, decl_ranges) in
&declared` loop that calls `lazy::select`), through the new free fn `send_hash_runs` (the old run
building factored out, byte-identical when the switch is off):

```rust
let send_own = taken_own.is_some() || send::own();
let mut held_back: Vec<(*const Shadow, Vec<CardSpan>)> = Vec::new();
if lazy::holdback() {
    for (shadow, sent) in &dirty {                      // copies this send brings up to date
        if whole... || !lazy::on(shadow) || !twin { continue; }
        let joins = rehash_runs() || send_own;
        let runs = send_hash_runs(shadow, sent.as_slice(), false, joins);
        let runs = if joins { joined_piece_runs(runs) } else { runs };
        held_back.push((Arc::as_ptr(shadow), lazy::after_send(shadow, runs, false)));
    }
}
```

and the `record_sync` hash loop takes `held_back`'s runs for those copies, else the unchanged
`send_hash_runs` path. `after_send` = `holdback() && on(shadow) && !whole ? hold_back(..) : runs`.

**Counter line** (only when the switch is on; 5 s cadence, target `victory_gpu::host::lazy`):

```
lazy hold-back (VICTORY_LAZY_HOLDBACK): held=<pieces left out and forced> sent=<pieces in those passes>
  frames=<frames> per_frame=<held per frame>
```

Plus the existing lazy line's `forced=` (STATS[1], from `sweep`) must go non-zero in a run — the
cheapest proof the forced pieces are being compared.

## 5. Tests and must-fail

`crates/victory-gpu/src/host/lazy.rs`, `holdback_tests` (6): pending piece left out of the pass and
compared this submission; off → hashed again and nothing forced; control (no pending → nothing
forced, passes unchanged); only the pending pieces held back (partial); whole copy hashed whole;
wiring (`host.rs` records its send passes through `lazy::after_send`, count == 1).

Pass: 6/6 (`cargo test -p victory-gpu --lib -- holdback_tests`).
CHECK (tools/check.py; the groups the changed files pick):
`- 00:09 CHECK build-holdback 696a3a6ac vs base e9129ed77: shadow 87/0; replan 23/0; NO NEW FAILURES;
log check-logs\20261202-000627-build-holdback.log`.
Menu group (the switch-declaration test; run at 4e24ef220, its only later change is the held copies'
address key): `menu 150/1 (1 known)` — the one failure is
`switches::tests::every_victory_variable_read_is_declared` and it fails on the base too (the four
exp2 switches still undeclared on this branch); the test's own output lists exactly those four and
**not** `VICTORY_LAZY_HOLDBACK`, so this branch's declaration is recognized.
**Must-fail shown** (temporary mutations, reverted): with `after_send` not calling `hold_back` **and**
the site call replaced by `runs`, 3 failed / 3 passed —
`a_pending_piece_is_left_out_of_the_hash_pass_and_forced_into_the_compare`,
`only_the_pending_pieces_of_a_send_are_held_back`,
`the_send_hash_pass_is_recorded_through_after_send` (left 0, right 1). Shown at `4e24ef220`; at
`696a3a6ac` the same run was queued but cancelled (a measured run — MAX's back-split A/B — held the
PC), and the only change between the two is the held copies' address key (pointer → `usize`), which
neither test exercises. The switch-read line itself (`holdback() && on(shadow)`) is not covered by a
unit test — the count run's line is its proof.

## 6. Contract view (labels: KIT / CODE / GUESS)

| rule | what it says | what this does | label |
|---|---|---|---|
| LD-A1 | **GUARANTEE** (console): one copy of graphics memory; a GPU store changes the title's bytes in place; bytes the GPU never stores keep what the CPU left. | On the console a shader's bytes cannot be lost by a copy step. Our copy-back must reproduce that shape; folding a shader write into the hash baseline loses it, which is a divergence from LD-A1's one-copy behaviour. | KIT guarantee; the loss path and the fix are CODE |
| CP-A2 | **SILENT**: no rule states when the GPU reads the bytes behind an address; the hash compare is our own device. | Neither forbids nor licenses hashing a piece after a send; the duty comes from LD-A1, not from this silence. Counted, not licensed. | KIT silent / CODE |
| CP-A25 | **LIMIT** (title duty): bytes written before the submit are what that submission reads; "no bookkeeping of ours may lose such a write". | The CPU bytes sent up ARE read back by our own compare, so CP-A25 is kept for the title's bytes; it does not cover the GPU's earlier stores — those are LD-A1's. The fix loses no title byte: a merged piece takes the card's byte only where the card changed it. | KIT limit; mapping CODE |
| LD-A14 / LD-A16 | byte-exactness of narrow GPU writes is SILENT; the read moment is CP-A2. | Not touched: the fix changes which pieces are compared, not what a compare means. | KIT |

Consoles page cite: the kit 10.0.26100.9661 pages behind `docs/contracts/LD.md` LD-A1 and
`docs/contracts/CP.md` CP-A2/A25 (own words; no kit text here). **This was not independently
refuted** (single read by the author; CONDUCTOR's refute gate for a run that holds memory still
applies to whoever queues it).

## 7. Trees: a SUSPECT, not a proven cause

- The exp2 launchers run `VICTORY_LAZY_COMPARE_MB=64` and `VICTORY_LAZY_NARROW=1`; every copy at
  least 64 MiB is on this path, and the 174 MB heap that holds the tree cull's data is one of them.
  `GUESS` (not MEASURED): a tree cull's argument/output buffer in that heap can lose a shader write
  when the title also sends the same 64 KiB piece up in that submission — one stale frame of cull
  data is the shape of the seen vanish (one to two frames after a look-away).
- TREE-MECHANISM-1's copy-identity hypothesis (the clamp reading args from a different host copy) is
  a **different** fault; this fix does not touch it and can at most remove one of several ways a
  piece goes stale. Nothing in the run logs yet ties a vanish to a held-back piece: the new counter
  line only counts (`GUESS` until a run pairs them).

## 8. Run plan prepared, NOT run

Rig: `rel045-dev2-check/holdback/play-coolfox` (copy of the exp2-patches rig; save copy
`bvh-runs/data-9376` + backup). Exe: release `victory.exe` sha256
**ffb42a8dda382585f9c9688854796ab9dcd2974a28f2b60a2d24edb0b1f279a4**, 14,725,120 B, `--version` =
`victory 0.1.0`; the binary carries both `VICTORY_LAZY_HOLDBACK` and the `lazy hold-back` line. Arms:
`Play-mangrove.cmd` (`VICTORY_LAZY_HOLDBACK=1`, line 176) and `Play-mangrove-holdback0.cmd` (same
launcher, `=0`, control); `RUN-SPEC.md` beside the rig repeats the plan. Both already carry
`VICTORY_LAZY_COMPARE_MB=64`, `VICTORY_LAZY_NARROW=1`, `victory_gpu::host=info` (the new line's
target); the exp2 `my-settings.txt` (256 lists, WC_NO_BACK=2, UNIFIED_BACK=0) is copied unchanged and
does not set the switch (4j trap: check `env.txt` per run).

1. **COUNT run** (no eye needed): arm 1 at the tree spot, ~5 min. GO if the new `lazy hold-back` line
   appears and `held>0` within the first minute in world, and the lazy line's `forced>` 0. NO-GO if
   the line never appears (switch not read — check `env.txt`) or `sent>0, held=0` all run (then
   nothing is pending at sends in this config and the fix cannot matter here).
2. **EYE run** (user): same save, same spot, look-away-and-back ~10 reps per arm, arms back to back
   (1 then 0, then 1 again if the first pair is ambiguous). Stop on any crash, any stall > 2 s, or
   any log ERROR; record the arm and the minute of each vanish.
3. Do not judge speed from the count run (the counters themselves cost); a measured A/B, if wanted
   after a picture verdict, is `tools-ab` with `VICTORY_AB` and this switch flipped per phase — not
   prepared here.

## 9. Not checked / owed

- Independent review (CONDUCTOR gate) of the diff before any run; not sought (MAX runs the gate).
- Behaviour of the sub-case `VICTORY_FLIGHT_CAPTURE` + holdback (capture copies skip lazy; the early
  loop skips via `lazy::on` only — flight capture is checked in the plan, not here). Latent.
- Cost: held pieces cost a fetch + merge each; pre-removal counts were 640-1,935 pieces per 5 s
  (~4-13 a frame at 30 fps, ~0.3-0.9 MB/frame) — GUESS until the new line reports it.
- No push (private branch only). The worktree's `target/` was deleted at handback (keeps C: above the
  20 GB rule; the staged exe does not need it). C: 30 GB free at handback.