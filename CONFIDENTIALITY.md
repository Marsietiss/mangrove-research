# Confidentiality

Standing rule of the owner, 2026-12-03: all architectural research is STRICTLY PRIVATE until the owner explicitly
clears a named item for publication. It overrides earlier habits of posting findings.

## What is private
Zero copy, L0 direct reads, read leases, ARCH-1 canonical backing, ARCH-2 parts, physical-backing coherence and write
generations, ring work, copy-back elimination, BAR placement, formal contracts and Lean models, benchmark results,
WORKBOARD, CONDUCTOR, MAX-*, HANDOFF-*, CODEX-* and agent notes, run logs. This whole repository counts.

## Not allowed
- Pushing research branches or documents to any public place (the public Mangrove repository and its forks, its
  CodeFloe mirror, releases, gists).
- Pull-request or issue comments, chat pastes, shared documents or artifact links carrying research or numbers.
- Public Mangrove receives only feature or fix lines under the GPL that the owner has cleared.
- Every agent brief on these topics says: PRIVATE, no push, no posting.

Public GPL obligations stay: anything already released in binary or source keeps its source and attribution.

## Private places
- **https://github.com/Marsietiss/mangrove-research** : this archive. PRIVATE, owner only, issues, wiki and projects off.
  GitHub cannot switch off forking for a private repository owned by a user account (it is an organisation-only
  setting); with no collaborators nobody can fork it. Adding a collaborator also gives them the ability to fork.
- https://github.com/Chezzuss/VIctory : private, with collaborators (see ACCESS-REGISTER.md).
- https://codefloe.com/Marsietiss/VIctory : private.
- Local worktrees on the owner's PC.

## Push guard
A `pre-push` hook (source: `tools/git-hooks/pre-push` in the workspace) refuses any push whose URL is not exactly one of
the three remotes above. It is installed in this repository's `.git/hooks` and in the workspace's main repositories.
`VICTORY_PUBLIC_PUSH_OK=1` overrides it and is only for the owner's explicit clearance of a named item; agents must not
set it.

The guard does not cover: `git push --no-verify`; uploads through a web page, `gh` or an API; new clones, which start
without the hook; repositories where it was not installed. It is a seat belt, not access control.

Clones of this repository must install the hook again.
