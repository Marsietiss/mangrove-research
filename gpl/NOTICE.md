# GPL material

Everything in this folder is, or is derived from, **VIctory** (upstream Marvisak/VIctory and its contributors), which is
licensed **GPL-3.0-or-later**. The licence text is in [COPYING](COPYING). It stays under that licence with its authors'
copyright. The Mangrove Research License does not apply to it and adds no restriction to it.

| path | what it is | attribution |
|---|---|---|
| `patches/MAX-WAVE1-masked-scratch.rs` | scratch test/fix source from the check of a contributor's merge code | VIctory; code under test by lxcky77; scratch changes by this project (agent-written) |
| `patches/MAX-WAVE1-logs/scratch-tracked-files.patch` | tracked-file diff from the same check | same |
| [`patches/611cbbe04-b1-protection-arbiter.patch`](patches/611cbbe04-b1-protection-arbiter.patch) | B1 protection arbiter and lease changes, exact delta against `2a1859b7b` | VIctory and its contributors. The patch preserves original commit attribution. |
| [`patches/95ed9599a-full-arch-stack.patch`](patches/95ed9599a-full-arch-stack.patch) | FULL-ARCH-1 integration stack (exp/codex-full-arch): UMA levers, title->mirror skip (DIRECT-NO-MIRROR), ARCH-2 ordering fixes and BATCH observer, heap twin admission, alias extra buffers + refusal counters, visual/presentation ports (incl. Darner, GPL-3.0-or-later, credited in the commits), OWN_CPUS launcher default; exact delta against `611cbbe04` | VIctory and its contributors; Darner (tyr0nsur) for the ported parts. The patch preserves original commit attribution. |
| [`patches/b4ea9748c-full-arch-stack.patch`](patches/b4ea9748c-full-arch-stack.patch) | FULL-ARCH-1 step on exp/codex-full-arch (diff 95ed9599a..b4ea9748c): heap twin sync timing merge, alias extra buffers from the twin (late submission, no mapping epoch), pace count merge |
| `verus/spike`, `verus/pb14-verify`, `verus/pb14-review` | Verus harnesses for the L0 span gate (a function inside VIctory) and their outputs | VIctory; harness and proof by this project (agent-written) |

Source files carry an `SPDX-License-Identifier: GPL-3.0-or-later` line added when they were copied. Corresponding full
source is referenced by commit in [../refs/KEY-COMMITS.md](../refs/KEY-COMMITS.md); it is not copied here. Notes outside
this folder may quote short VIctory code excerpts; those excerpts are GPL-3.0-or-later too.

Confidentiality: this archive is kept private. That does not limit anyone's GPL rights in code they already received
under the GPL.
