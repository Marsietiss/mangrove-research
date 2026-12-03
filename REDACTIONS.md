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

## Limits (do not read this as "clean")
- Verbatim kit fragments shorter than 8 words and not quoted may remain.
- Paraphrases of the kit, API identifiers, bare header file names and the contracts' rule structure are kept.
- Notes name the game, the platform, public handles and other people's work. These were **not** removed.
- Third-party posts quoted or relayed in notes are kept (PROVENANCE.md).
- The scan is pattern-based. Review before widening access.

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
- A collaborator branch's set of kit findings (`friend/max-gdkx-findings`, `docs/gdkx-findings`): kit-derived, not copied.
- `docs/zero-copy/findings/` on the published branch (duplicates of workspace notes).
- lxcky77's stage design documents (referenced by commit).
- Third-party patch sets, gists and reference packages, and the local reference clones.
- Scout drops and community chat exports.
- The Verus tool binaries and build outputs; one shader source dump; code and notes graphs.
- Session transcripts, assistant memory, drafts in the Downloads folder, documents in online editors.
- `c7a5bb0` and the other public-branch heads exist in the private remote's archive refs, not necessarily locally.
