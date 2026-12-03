# Contributor task: fix the DPP `row_mask` upper-half bug (victory-shader translator)

A bounded, independent task. Provable by unit test alone — **no game run needed**. It does not touch
the copy-back (D1), zero-copy (S5), tree, or freeze lanes, so it can run in parallel with them.

## Setup
- Repo: the private fork `Chezzuss/VIctory` (you have access). Base your worktree on `exp/exp2-patches`
  (e9129ed77) or `dev/0.3.0-dev.1` (02257a00). Work in your OWN worktree, e.g. `build-dpp-rowmask`
  on a new branch `fix/dpp-rowmask`. Never edit another worktree.
- Tools: the `tools-share-20261201.zip` (tools/, tools-ab/, tools-rec/, tools-victory/). Builds/tests
  go through `python -I tools/lock.py run --kind build|test --owner dpp -- cargo ...` (one game at a
  time on the PC; no cargo while a game runs). Tests: `python -I tools/check.py <worktree> --base C`.
- Read PROJECT.md / CLAUDE.md / AGENTS.md / CONDUCTOR.md first. Every change behind a switch / the
  existing translator path, off = byte-identical. Neutral commit text (no game/console company names).

## The bug (community-validated on an RX 9070 XT; code-confirmed in our tree)
In the 32-lane split translation path, the DPP row index is computed from the **host** lane:
`ri = (lane >> 4) & 3` with `lane` in 0..31. The host wave that carries console lanes **32..63**
therefore selects `row_mask` bits 0/1 instead of 2/3. A DPP with `row_mask 0xC` writes **nothing**
in that wave (or writes rows 0-1 of the upper half instead of rows 2-3). On a 64-lane translation it
is correct; on the 32-lane split it is wrong — rows 2-3 keep the sentinel.

## Where (our tree, verify line numbers in your worktree — the graph is a snapshot)
- `crates/victory-shader/src/emit/lower.rs:7863` — `let ri = self.s.m.bin(c, Bin::LShr, a, four);`
  (`a` is the host lane). Related: `lower.rs:7407` `let ri = self.s.m.i32(byte >> 4);`.
- `console_thread()` exists at `lower.rs:4931` — it returns the console lane (0..63).
- DPP row_mask handling: `emit/lower.rs:8917`, `gfx10/sp3.rs:654/676`, `gfx10/fields.rs:180/504`.

## The fix
Compute `ri` from `console_thread() & 63` (the console lane), not the host lane, in the 32-lane split
DPP path. One-line change; keep the 64-lane path and everything else byte-identical. If a switch is
needed to gate it, default off = old behavior; but this is a fidelity fix, so prefer correcting the
existing path with a test that pins it.

## The test (the real deliverable)
Add a case in `crates/victory-shader/src/.../wave64_tests.rs` (find the existing wave64/DPP tests):
- For row masks `0x3, 0x4, 0x5, 0x8, 0xA, 0xC`, translate a DPP that writes a sentinel via the masked
  rows, run both the 64-lane and the 32-lane-split forms, and assert rows 2-3 of the upper half
  (console lanes 32-63) receive the value exactly when the mask selects them.
- **Must-fail:** with the OLD host-lane `ri`, the `row_mask 0xC` upper-half assertion FAILS (rows 2-3
  keep the sentinel). Show this failing run, then the fix making it pass.
- Bump the translator version constant (find it near the emit code).

## Contract / safety
Translator fidelity only — no console contract rule is broken (the kit is SILENT on DPP row masks;
this is reproducing the console's 64-lane semantics). No title-visible resource state changes.

## Hand back
- Branch `fix/dpp-rowmask` + commit sha(s).
- The must-fail test shown failing before / passing after.
- `python -I tools/check.py <worktree> --base C` line: NO NEW FAILURES.
- A short note `DPP-ROWMASK-1.md` (what changed, the test, the version bump).
- One WORKBOARD.md line. No game run, no push to public Mangrove.

## Alternative task (if you prefer measurement)
Copy-up counters: (a) GetWriteWatch walked-vs-asked KiB ratio (the code bridges 8 MiB gaps, so gap
bytes are paid for — log walked vs asked, `ASKS[1]` already has KiB walked); (b) the dirty-4 KiB share
per touched 64 KiB block (~31% dirty on a sibling => one written byte uploads 64 KiB; count the share,
ceiling ~3x less upload). Count-only instrumentation behind a switch, no title-visible change.
