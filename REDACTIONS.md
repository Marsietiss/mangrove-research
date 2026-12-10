# Redactions and exclusions

Originals were not touched. `MANIFEST.tsv` records for every copied file its source path, source time, source SHA-256
and the redaction counts.

## Replaced in the copies

| marker | what | count at build |
|---|---|---|
| `[kit-ref:xxxxxxxx]` | a path to a file of the platform development kit. The 8 hex digits are the first 8 of SHA-1 over the lower-cased kit-relative path (relative to the documentation root when under it, `/` separators), so someone with the kit can resolve it | 882 paths (this marker and the two below) |
| `[kit-dir:xxxxxxxx]`, `[kit-docs-root]`, `[kit-dir]` | kit directories | |
| `[REDACTED: kit text]` | a run of 8 or more words found verbatim in the kit documentation or headers | 36 |
| `[REDACTED: kit quote]` | a short quoted phrase of 4 to 7 words on a line that cites the kit | 36 |
| `[section redacted]` | kit section headings cited after a path | 309 |
| `[secret redacted]` | lock gate tokens in board lines; the search also covered common token formats, private keys and the web-search key | 4 |
| `[email redacted]` | e-mail addresses | 7 |
| `W`, `%USERPROFILE%`, `[workspace]`, `[personal id redacted]` | local paths and personal identifiers | 325 |

Why: kit files and text are not ours to copy and project rules keep them out of notes and commits; credentials and
personal details have no research value.

## 2026-12-04 sync
Nine note copies (research/07: ARCH1-B1-1, ARCH1-B1-LEASE-1, ARCH1-LEASEFIX-1, ARCH1-LEASE-LOOKUP-REVIEW,
CODEX-B1-LEASE-1, CODEX-B1-REV-1, ARCH2-VERSION-FASTPATH-1, ARCH2-VERFAST-REVIEW, CODEX-VERFAST-1) were scanned for
local user paths, e-mails, tokens and kit paths/text: 0 redactions needed (they already use the `W` marker and
rule-id paraphrase; kit name/version mentions are kept, as elsewhere in the archive). Six run excerpts
(evidence/runs/20261203-225957, 20261204-003459, -003716, -011645, -013632, -014635) were generated with the
workspace root replaced by `W`, remaining personal paths/e-mails redacted (counts per file in MANIFEST.tsv) and
ANSI colour codes stripped. Authored docs (SYNC-2026-12-04.md, ALIAS-EXTRABUF-AB-1.md) contain no local user
paths, kit text or credentials. The three residual pattern hits of the original sweep were re-checked and are
benign: a board line describing a leak scan (history/board/WORKBOARD.md), a scrub-test pattern table
(research/09-other-notes/COORD-ISSUE-DESIGN-1.md) and made-up fixture paths in a review
(research/09-other-notes/REL-045-EXP-REVIEW.md).

## 2026-12-10 public pass

Before publication every file was passed through one redactor again: the notes added by this sync, and the files that
were already here (the first build had missed kit paths in short forms, the game folder path, and some real names).

| what | in the files added 12-10 | in the files already here |
|---|---|---|
| kit paths (`[kit-ref:]`, `[kit-dir:]`, `[kit-dir]`) | 64 | 100 |
| kit text (`[REDACTED: kit text]`, 8+ word runs) | 3 | 0 |
| kit quotes (`[REDACTED: kit quote]`) | 19 | 0 |
| kit section headings (`[section redacted]`) | 8 | 0 |
| lock gate tokens and other secrets (`[secret redacted]`) | 1 | 0 |
| local paths of the workspace (`W`, `[workspace]`) | 45 | 0 |
| personal names, user folder, game folder (`%USERPROFILE%`, `[game folder]`, `[personal id redacted]`, public handle in place of a real name) | 65 | 105 |
| title, company and character names, headings and top-level documents only | 0 | 2 |
| passages relaying a contributor's unpublished plan or package (`[withheld: ...]`) | 0 | 14, in 4 files |
| "private / confidential" banners and header tags removed | 380 | 39 |

Markers new in this pass: `[game folder]` (the local path of the game dump) and
`[withheld: a contributor's unpublished plan or package]`.

The git history of the code branch that is published was rewritten with the same redactor, executables were removed from
it, and author and committer identities were replaced by public handles with no-reply addresses.

## 2026-12-10 kit-derived findings addition

The kit-derived findings notes the owner's decision of 12-10 asked for were added as `docs/gdkx-findings/`:
the consolidated 93-finding set (10 files, from the collaborator branch `friend/max-gdkx-findings` of the code
repository, written 11-29/11-30) and the 16 early mining notes of 11-29 (`docs/gdkx-findings/early/`, from the
workspace's old-root archive). Same redactor as the public pass above, plus a citation pre-pass: the findings'
shorthand kit citations (`docs/`, `inc/`, `gamekit/`, `ref/`, `ds/`, `cd/`, ellipsis and brace forms) were resolved
against the kit file index (read only) and replaced by the same `[kit-ref:]` / `[kit-dir:]` markers, so every
marker resolves exactly like the archive's existing ones.

| what | count |
|---|---|
| kit citations resolved to `[kit-ref:]` / `[kit-dir:]` markers (findings set) | 208 |
| kit paths redacted (`[kit-ref:]`, `[kit-dir:]`, `[kit-dir]`; both sets) | 283 |
| kit text (`[REDACTED: kit text]`, 8+ word runs) | 3 |
| kit quotes (`[REDACTED: kit quote]`) | 1 |
| personal identifiers / user folder | 1 |
| kit file-list clauses and path keys rewritten in own words (manual) | 25 |

`docs/gdkx-findings/README.md`'s path key (it spelled out kit directories) was replaced by an explanation of the
marker scheme. **GDKX-INDEX.md is excluded**: it is an index of the kit's own files and directories (a kit file
listing), which the standing rule keeps out of anything published; the early notes' mentions of it refer to that
excluded file. After the pass, an independent 8-word-run scan of all 26 added files against the kit found 0
non-public matches. Per-file counts: MANIFEST.tsv (`gdkx-findings-pass-2026-12-10`).

## Withheld
By the owner's decision of 2026-12-10, removed from the files and from the whole git history:

| what | removed |
|---|---|
| a contributor's zero-copy master plan (no terms recorded) | `ZEROCOPY-MASTER-PLAN-1.md` |
| notes mostly built from that contributor's placement design and heap-type prior | `PLACE-ONION-1.md`, `HEAP-TYPE-HYPOTHESIS-1.md`, `HEAP-TYPE-REFUTE-1.md` |
| a walk-through of that contributor's reference package | `RING-ROUTE-REFERENCE-1.md` |
| a copy of a relayed reply (public at [its source](https://github.com/readmet3xt-lab/foxhound/issues/413#issuecomment-7333168483)) | `NICK-413-REPLY.md` |
| passages that relay the plan, the package or documents sent with them | 10 board lines, 2 passages of `STEP1-COUNT-BY-BLOCK-DESIGN-1.md`, 1 each of `RING-HOST-1.md` and `MAX-ZEROCOPY-STATUS.md` |

Not removed: single figures and mechanisms that this project's own notes cite from that contributor, marked THEIRS, and
file names of the removed notes where later notes refer to them.

Results by **lxcky77** (four notes and the lines elsewhere that carried their figures) were held back in the first pass
and are now included, with credit.

Also left out: other people's documents, and correspondence with a contributor that includes unsent drafts.

## Limits (do not read this as "clean")
- Verbatim kit fragments shorter than 8 words and not quoted may remain.
- Paraphrases of the kit, API identifiers, bare header file names and the contracts' rule structure are kept.
- Notes name the game, the platform, public handles and other people's work. These were **not** removed (game and
  company names are neutralised only in headings and top-level documents added or touched on 12-10).
- Third-party posts quoted or relayed in notes are kept (PROVENANCE.md, THIRD-PARTY-SOURCES.md).
- The scan is pattern-based. It can miss things; report anything that should not be here.
- Screenshots, recordings and images are not in the archive, so links to them in notes lead nowhere.

## Excluded on purpose
- Platform SDK / kit files and header mirrors.
- Game binaries, executables, saves, pipeline caches, `known-*.bin`.
- Credentials, tokens, `env.txt`.
- VIctory source trees, and loose source copies and patches in the workspace root (referenced by commit instead).
- Full run logs (excerpts and paths in `evidence/runs`), `ledger/runs.jsonl` (about 3 MB), `runs.sqlite`,
  `launchsets.jsonl` (full switch sets), recordings, screenshots.
- 41 root notes outside the research scope or carrying community, tester, release, publication-scrub or scout material
  (for example `RELEASE-*`, `TESTER-*`, `SCOUT-*`, `STRUCTURE-*`, export analyses, `PROJECT.md`, `CLAUDE.md`,
  `AGENTS.md`).

## Missing materials worth fetching later
- ~~A collaborator branch's set of kit findings (`friend/max-gdkx-findings`, `docs/gdkx-findings`)~~: added
  2026-12-10 as `docs/gdkx-findings/` (see the addition section above); the early GDKX-* notes of 11-29 are in
  `docs/gdkx-findings/early/`. GDKX-INDEX.md stays out (kit file listing).
- `docs/zero-copy/findings/` on the published branch (duplicates of workspace notes).
- lxcky77's stage design documents (referenced by commit).
- Third-party patch sets, gists and reference packages, and the local reference clones.
- Scout drops and community chat exports.
- The Verus tool binaries and build outputs; one shader source dump; code and notes graphs.
- Session transcripts, assistant memory, drafts in the Downloads folder, documents in online editors.
- `c7a5bb0` and the other earlier public-branch heads are not part of this published repository.
- The ALIAS extra-buffer A/B run id, commit, branch and switch name (user-relayed board line 01:1x 12-04; the
  parallel session has not handed back). ALIAS-EXTRABUF-AB-1.md carries the relayed figures meanwhile.
- `CODEX-VERFAST-2.md` was never written (the agent hit its usage limit before committing); the second VERFAST
  round is recorded in the board line 03:5x, commit `601b701b2` and CODEX-VERFAST-1.md. Nothing to fetch.
- 12-05 archive (FULL-ARCH-1 notes, run summary, 95ed9599a patch): scanned for workspace paths, user paths, e-mails and gate tokens; 0 found, nothing redacted (counts in MANIFEST.tsv).
- 12-05 evening archive (b4ea9748c patch, run summary): scanned for workspace paths, user paths, e-mails and gate tokens; 0 found, nothing redacted.
