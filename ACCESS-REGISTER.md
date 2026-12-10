# Access register

> **Historical.** Written while this archive was private (2026-12-03 to 12-10). The confidentiality rule was lifted on
> 2026-12-10 ([CONFIDENTIALITY.md](CONFIDENTIALITY.md)); nothing below restricts access now. Kept as a record of who saw
> what.

## This archive

| who | what | since | granted by |
|---|---|---|---|
| Owner (GitHub account Marsietiss) | https://github.com/Marsietiss/mangrove-research, owner only; issues, wiki and projects off | 2026-12-03 (board "22:1x") | n/a |

No collaborator, team, deploy key or app grant is recorded for it. GitHub cannot switch off forking for a private
repository owned by a user account (organisation-only setting); with no collaborators nobody can fork it. Record every
grant here **before** making it: who, what, when, on what terms (sections 1 and 7 of the earlier private licence, replaced on 2026-12-10).

Agents running on the owner's PC (including a friend's Codex session that works there, see HANDOFF-FRIEND) can read the
local copy. Whether that friend can read this folder has not been decided in anything recorded.

## Other private places and who can reach them

| place | access recorded | grant date |
|---|---|---|
| https://github.com/Chezzuss/VIctory (private, another account's repository) | its owner; write collaborators GrapeJuice429, fever308, lxcky77 (board "22:3x") | **not recorded** |
| https://codefloe.com/Marsietiss/VIctory (private) | owner; other collaborators not recorded and not checked | n/a |
| https://codefloe.com/Marsietiss/Mangrove | public mirror until 12-03 ~22:1x, then set private | n/a |

## Research handed to others (from the board and notes; may be incomplete)

| when (2026) | to | what |
|---|---|---|
| 11-30 | collaborators of Chezzuss/VIctory | zero-copy branches `friend/lxcky77-zerocopy-*` live there (pushed from the contributor's side) |
| 11-30 | a friend (via a copy to the Downloads folder) | zero-copy handoff note |
| 12-01 ~03:0x | Chezzuss/VIctory | `rel/0.4.6-dev.1` (1ae06f579) |
| 12-01 ~23:5x | Chezzuss/VIctory ("collaborator share", with the owner's OK) | `rel/0.4.5-exp2` 89a83c2fc, `max/title-raise3` 5f8084bbc, `max/relay-progress` d8e4833fd, `max/section-mb2` 418779c4d, `max/replan-fix` c1244b1ac, `max/sweep-first2` b33a203f5, `max/cull-readback` 06fd4cc9d, `codex/cull-readback` e7cd08abc, `max/beside-fix2` 30baf0595; and a tools zip |
| 12-02 | procotos-art | a zero-copy handoff note; replies relayed back |
| ongoing | a friend's Codex session on the owner's PC | local workspace |

`friend/*` and `max/*` refs seen in local clones are listed in [refs/BRANCHES.tsv](refs/BRANCHES.tsv).

## Previous public exposure

Already public before the privacy rule. This cannot be undone by this archive.

### As recorded on the board (verbatim)

> 22:3x MAX: CONFIDENTIALITY SWEEP (user): all architectural research STRICTLY PRIVATE until cleared. Rule appended to CONDUCTOR.md, AGENTS.md, HANDOFF-FRIEND.md; pre-push allow-list hook -> CONF-GUARD agent. EXPOSED (all before the 12-03 ~20:2x private rule): GitHub Marsietiss/Mangrove (PUBLIC, forks lxcky77/Chezzuss/fever308) branches zero-copy (docs/contracts/zero-copy.md, lean/, zero-copy-architecture.html, last 16:28 12-03), rtx5080/zerocopy-gate, rtx5080/zc-ports, rtx5080/stretch-life, codex/zero-copy-l0-heap-lifetime + op1-op8-followup, PRs #14/#15 OPEN, #10 closed; foxhound#413 6 comments by Marsietiss 12-02 (L0 DMA findings + link to zero-copy branch); CodeFloe Marsietiss/Mangrove PUBLIC mirror (MAX 12-03 21:0x, same branches). NOT exposed: ARCH-1/ARCH-2/generation model/leases/BAR (only in private Chezzuss/VIctory + private CodeFloe VIctory + local). Private fork Chezzuss/VIctory has write collaborators GrapeJuice429, fever308, lxcky77 (see max/*, rtx5080/substrate-wire). Nothing deleted or rewritten.

### Sweep that followed (verbatim)

> 22:1x MAX: ZERO-COPY GIT SWEEP (user 'the git is not sweeped on zero copy material'): PRESERVED first in PRIVATE github.com/Marsietiss/mangrove-research as archive/public-mangrove/* (zero-copy 4e2ba3e, rtx5080/zerocopy-gate 4f7145e, rtx5080/zc-ports 7666632, codex/zero-copy-l0-heap-lifetime 6cd1a2a, codex/zero-copy-op1-op8-followup c7a5bb0, rtx5080/table-wait-count 5bb88d9, rtx5080/count-batch 762dbbb, rtx5080/perf-ports e88cd5a, pr-10/14/15 heads; SHAs verified), then DELETED those 8 branches from public Marsietiss/Mangrove (PRs #14/#15 auto-closed). CodeFloe Marsietiss/Mangrove mirror set PRIVATE. KEPT PUBLIC: dev/0.4.5-exp*/tags + releases (they ship zero-copy code in released binaries: GPL source obligation), main TESTING.md:36 mention of rtx5080/zerocopy-gate, closed PR pages #10/#14/#15 (GitHub keeps refs/pull), foxhound#413 comments (12-02), forks lxcky77/Chezzuss/fever308. No history rewritten.

### Further public posts found in the board and notes while building this archive

The sweep line above does not list these. **Their current visibility was not checked** (this build used no web access).

| where | what |
|---|---|
| [trustno1-coder/VIctory-NVIDIA discussion #3952](https://github.com/trustno1-coder/VIctory-NVIDIA/discussions/3952) | zero-copy stage 0 results (posted 11-30 14:49) |
| same, pull request [#3838](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/3838) | comments on the copy-back change |
| same, discussion [#3556](https://github.com/trustno1-coder/VIctory-NVIDIA/discussions/3556) | comments (ids include 20026519, 20027019, 20034131, 20058370, 20059273) |
| same, issue #4425 | copy-back defect report (11-30 ~22:55) and follow-ups |
| same, discussion [#4515](https://github.com/trustno1-coder/VIctory-NVIDIA/discussions/4515) | design thread (ids include 20039082, 20042318, 20045020, 20047824, 20057586, 20059232), including in-place store status and dead ends |
| same, pull request #4526 and #4751 | comments |
| notes on #996, #1268 and [ScarlettPort #254](https://github.com/ZigZagBoi1/ScarlettPort/issues/254) | related public comments |
| Marsietiss/Mangrove pull requests #7 (fever308) and #10 (lxcky77) | third parties' public submissions |
| readmet3xt-lab / [foxhound issue #413](https://github.com/readmet3xt-lab/foxhound/issues/413) | includes a scoped zero-copy question tagging procotos-art besides the 12-02 findings |
| a shared development document (artifact, created 11-29) | findings and research log; sharing state not checked |
| a "run log" artifact | run results; link-shared on purpose before the rule |

**Suggested follow-up for the owner:** check the sharing state of the two artifacts, and decide about the comments that
are still public. Forks and `refs/pull` copies keep deleted branches reachable.

## State of the private remote

The sweep preserved the removed public branches in the private remote as `archive/public-mangrove/*` before this
archive was built. The branch built here (`main`) has its own, unrelated history.
