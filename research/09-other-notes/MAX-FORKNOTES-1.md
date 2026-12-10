# Fork notes 1 (drafts only, nothing posted)

Checked with read-only gh calls on 2026-11-29. Chezzuss/VIctory is PRIVATE, so only the Mangrove release is linked:
https://github.com/Marsietiss/Mangrove/releases/tag/v0.3.0-dev.1

Credits source: build-exp-pipespeed1/CREDITS-pipe-speed-1.md (early-seed list idea = [ScarlettPort #154](https://github.com/ZigZagBoi1/ScarlettPort/issues/154), seed-and-fill follow-up #254; workers/slow-lane limits, extra-worker prewarm, compute/base-first order, world-entry gate = ours). Prefetch at the title's first pipeline = idea of [VIctory-NVIDIA #1268](https://github.com/trustno1-coder/VIctory-NVIDIA/issues/1268) (PIPE-SPEED-2.md); our code, not a copy.

Numbers (final counts, RTX 5080 + Ryzen 9 9950X3D, Series S mode, fresh exe name = cold driver cache, empty pipeline cache, empty save, one run each, not a ranking):
no speedups 76,472 dropped draws; pipe-speed-1 4,914; 0.3 check without books 8,456; cold first start of 0.3 code 9,374 (cut short); with a local pipeline book 797 (players do not have one).

Other PRs scanned (#2580, #2188, #1989, #3527, #3565, #2228c7c5, Broadside PRECOMPILE): marked SKIP / not used in RECIPES, so no comment. Only 3 targets.

## 1. [trustno1-coder/VIctory-NVIDIA #1268](https://github.com/trustno1-coder/VIctory-NVIDIA/issues/1268)
URL: https://github.com/trustno1-coder/VIctory-NVIDIA/pull/1268
State: OPEN, not locked. Comments by cxy0072019-sketch, mrp1no (author), NotADonky43, trustno1-coder (says an earlier version was merged into main). No comment by Marsietiss yet.
Why: we took its idea (start the early list at the title's first pipeline, on its own thread) as an opt-in prefetch.
Caveat: the prefetch starts nothing on an empty cache; it needs a book.

```
Hi, a note from a fork. We took the idea of this PR (start the early list at the title's first pipeline, on its own thread) and built our own version of it as an opt-in prefetch. It is in our pre-release: https://github.com/Marsietiss/Mangrove/releases/tag/v0.3.0-dev.1

The prefetch starts nothing on an empty cache, because it needs a book with shaders, so a true first start does not get it from this alone. Whether a player's own book helps on later starts is not measured yet.

What helped a first start more was the rest of the batch: more workers, a slow lane, compute and base pipelines first, a seeded early list, and holding the first world frames briefly. The seeded list idea comes from ScarlettPort #154 and #254 (ZigZagBoi1/ScarlettPort); the rest is ours.

Dropped draws on a first start, one run each, RTX 5080 + Ryzen 9 9950X3D, Series S mode, fresh exe name (cold driver cache), empty pipeline cache, empty save, not a ranking:
- no speedups: 76,472 (waits up to about 45 s, heads and faces missing)
- first batch: 4,914
- 0.3 check without books: 8,456
- cold first start of 0.3 code: 9,374 (cut short)
- with a local pipeline book (players do not have one): 797

So roughly 8-15x fewer dropped draws on a first start. Thanks for the idea.
```

## 2. [ZigZagBoi1/ScarlettPort #154](https://github.com/ZigZagBoi1/ScarlettPort/issues/154)
URL: https://github.com/ZigZagBoi1/ScarlettPort/pull/154
State: CLOSED (author: superseded by #223/#249-#254), not locked. Only comment is the author's. Not told by us.
Why: the shipped/seeded early pipeline list idea is where our early seed comes from.
Note: closed thread, so keep it short; could instead be posted once on #254 only (author's choice to avoid two pings).

```
Hi, a short thank-you from a fork. The idea in this PR (seed the early pipeline list so a first start does not begin with an empty book) is in our pre-release as an early seed: https://github.com/Marsietiss/Mangrove/releases/tag/v0.3.0-dev.1

Ours is a separate implementation for a different project, built from our own recorded runs, together with more workers, a slow lane, compute and base pipelines first, and a short hold of the first world frames. Dropped draws on a first start (RTX 5080 + Ryzen 9 9950X3D, Series S mode, fresh exe name for a cold driver cache, empty pipeline cache, empty save, one run each, not a ranking): 76,472 without the speedups, 4,914 with the first batch, 8,456 and 9,374 (cut short) for two later checks without books, 797 with a local pipeline book that players do not have. So roughly 8-15x fewer on a first start. The seed alone is not the whole gain; the rest is ours.
```

## 3. [ZigZagBoi1/ScarlettPort #254](https://github.com/ZigZagBoi1/ScarlettPort/issues/254)
URL: https://github.com/ZigZagBoi1/ScarlettPort/pull/254
State: MERGED, not locked, no comments at all. Not told by us.
Why: seed-and-fill follow-up (--seed/--fill from the player's own files); credited in our CREDITS file. Our line does not decode the title's own cache yet (planned, would be our own code), so say so.

```
Hi, a short thank-you from a fork. Seeding the pipeline book before the first run (--seed, with --fill to build them) is the direction we are following for a first start, and the idea is credited in our pre-release: https://github.com/Marsietiss/Mangrove/releases/tag/v0.3.0-dev.1

We do not decode the title's own cache yet; our seed comes from our own recorded runs, and a player's own files would be the next step. Dropped draws on a first start (RTX 5080 + Ryzen 9 9950X3D, Series S mode, fresh exe name for a cold driver cache, empty pipeline cache, empty save, one run each, not a ranking): 76,472 without the speedups, 4,914 with our first batch, 8,456 and 9,374 (cut short) for two later checks without books, 797 with a local pipeline book (players do not have one). So roughly 8-15x fewer on a first start, from several changes together, not the seed alone.
```
