# SEMANTIC-OWN-1: brief (queued for the next free Opus slot; written by MAX 12-05 21:0x)

Opus, implementation + experiment. Read first: docs\FIND.md, CLAUDE.md, AGENTS.md,
CONDUCTOR.md (skunkworks: prototype first, no refute cycle), LARP-1.md, the WORKBOARD tail, LAND-CHANGED-1.md if it exists.

## Goal (user, 21:0x)
Layer explicit, per-buffer ownership on top of the generic memory architecture wherever ownership can be established;
the generic path (guards, write watch, copy-back) stays as the fallback for everything else. Do not replace it.
Model: physical backing = where bytes live; semantic ownership = who may modify them; generations = what needs syncing;
fences = when.

## First experiment: GPU-owned buffers without title hooks
The 'larp' fork (W\ref\larp-20261205\src, read only, untrusted) takes a write-combined-heap buffer with an unordered-access
or copy-destination bind (not a readback ring, not a ring member) as the GPU's from creation to release: never fetched,
compared or copied back (larp-gpu wcheap.rs, finals.rs, regions.rs). It learns this from title-function hooks we do not have.
Find out how much of it we can learn WITHOUT hooks:
- the title's own resource creation through our D3D12 layer (bind / UAV flags, placed at an address, heap memory class from
  the XMem allocation flags: our memclass.rs; larp regions.rs keeps GPU access none / RO / RW, WC, coherence per reservation);
- the census (contributor, theirs): ~5.6% of the 196 MB pool ever changes on the card, the 27 MB ring never.
Then prototype, behind a switch (default off = byte-identical): a class 'GPU-owned' for buffers that are GPU-writable by
creation AND never read by the CPU, kept on the card with no copy-back.

## Correctness (the user's bar; no claim from canaries alone)
- A CPU read of a GPU-owned buffer must be impossible to miss: arm a read observer on those buffers' title pages in a check
  mode (e.g. no-access guard counting reads, with a positive control that provably fires on a planted CPU read in the
  shipping configuration). Zero reads with the observer armed = evidence for this scene, not a proof. On a read: demote the
  buffer to the generic path and count it.
- Name the contract rules: MEM-A26 (CPU reads of WC memory see GPU writes) is KEPT only if the title never reads; say it is a
  title-behaviour rule, not a console guarantee, wherever used.
- Ownership changes at release and re-creation (generations); fences decide when a demoted buffer is landed.

## Deliver
Worktree W\build-semantic-own on max/semantic-own from the integration head (exp/codex-full-arch, see FIND.md); every cargo
command through tools\lock.py; check.py line quoted; exe victory-semown-<sha8>.exe + CRLF settings
my-settings-ref-correct-semown.txt (correctness arm + the switch) in the current rig. Report: MB / ms of copy-back removed,
buffers classed, reads observed, demotions, what stays unproven. Hand back once; one WORKBOARD line 'SEMANTIC-OWN-1:'.
