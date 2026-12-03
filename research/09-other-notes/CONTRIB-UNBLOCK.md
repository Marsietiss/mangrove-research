# Unblock for the DPP row_mask contributor

You confirmed the bug at `lower.rs:8994` on `e9129ed77` (Wave32 split, lanes 32-63 use row-mask
bits 0-1) and your AMD adapter runs both Wave32 and Wave64 — perfect for the regression test.
Answers to your two blockers:

## 1. Entry files (PROJECT/CLAUDE/AGENTS/CONDUCTOR/WORKBOARD)
They live in the **work root W, NOT in the git repo** — that's why neither the base commit nor the
tools archive has them. They're attached in `contrib-entry-files.zip` (PROJECT.md, CLAUDE.md,
AGENTS.md, CONDUCTOR.md, CONTRIB-DPP-ROWMASK.md). Put them in your worktree root (or just follow
them). WORKBOARD.md is our shared log; you don't need the whole thing — **create a one-line
workboard in your worktree** for your own notes, and hand back your result; MAX folds it into the
main board. The rules that matter for your task: work in your own worktree, change behind the
existing translator path (off = byte-identical), neutral commit text (no game/console company
names), builds/tests through `tools/lock.py`, no game run needed.

## 2. Baseline "C" for check.py
"C" just means "the base commit to compare against". The fork has no literal `C` ref. **Use your
base commit `e9129ed77`** (exp/exp2-patches):
```
python -I tools/check.py <your-worktree> --base e9129ed77
```
`base none` only means check.py couldn't resolve a comparison ref — your own unit tests still run
and are valid. With `--base e9129ed77` it compares failures against that base; "NO NEW FAILURES"
is the goal. Your must-fail wave64 test (row masks 0x3/0x4/0x5/0x8/0xA/0xC, upper-half rows 2-3)
is the real deliverable regardless.

## 3. IMPORTANT: public history was rewritten
The public Mangrove history was scrubbed (all SHAs changed). If you cloned Mangrove, **re-clone or
`git fetch --prune` + reset**. Your base `e9129ed77` is on the PRIVATE fork (Chezzuss) /
exp/exp2-patches — if your worktree is off that, you're fine; just be aware public refs moved.

## Go ahead
Patch `ri` to use `console_thread() & 63` (not host lane >> 4) at lower.rs:8994 (and the related
:7407/:7863 sites), add the must-fail wave64 test, bump the translator version, run check.py
--base e9129ed77, hand back branch + commit + test-fail-before/pass-after + note. No game run.
