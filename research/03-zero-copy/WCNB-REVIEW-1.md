# WCNB-REVIEW-1 (independent review, read-only; Sonnet 5.5)

Commits: 4d97b1b0d (wc_no_back=2) and d5f419139 (WC_KEEP_LEFT). Labels: CODE / MEASURED (my test runs) / EXA / KIT.
Sources: code graph (copy_stale, stale_runs found; graph is a snapshot, lines checked in the worktrees); kit graph (query gave only generic memory pages, nothing on write-combined reads beyond what MEM-A26 already cites; contracts read directly); notes graph (not queried: WORKBOARD tail grepped instead, said so); Exa (write watch exists only for VirtualAlloc MEM_WRITE_WATCH memory; section views are not watched: matches refresh_check's own comment).

## Verdicts
- 4d97b1b0d: RUN (as a measured speed option that knowingly breaks MEM-A26 / LD-A1 / LD-A11).
- d5f419139: RUN only with the P1 below answered in the log reading; FIX FIRST for the label (P1-2). No data-loss P0 found that the base commit does not already have.

## Q1 Off = byte-identical? (CODE)
Not bit-identical, but behaviour-identical. Unconditional new work with the switch at 0:
- 4d97: `gpu_writes` calls `wc_upstream_keeps()` per declared write = one OnceLock read (shadow.rs ~5208, first call reads the env var once, allocates); `take_now` one relaxed atomic load of `wcnb_up` (~6904); `Shadow` +1 byte field; `Live::set` one name string compare; `wcnoback::on()` is now `now()==1` (same for 0/1/alt); WC_NO_BACK_CHOICES moves `alt` from index 2 to 3 (parse is by text; menu/port order changes); `LINE`/`TOTAL` arrays grew; KEEP counters swapped every frame line. No lock, no allocation per call.
- d5f4: `copy_stale` computes `keep` (one atomic load, `keep_left()` only if wcnb_up==3); `stale_runs` has an extra argument and returns a struct with two empty Vecs and a `KeepGaps` (no heap); `CopiedState` +24 bytes; `take_now` body moved to `take_compared` (SEND counters same order). `cover` stays empty when off (test off_makes_no_cover). No new lock.

## Q2 Can the cover answer a page the title wrote? (CODE)
The cover trusts exactly what the old `write > taken` test trusts: the journal's last-write per 64 KiB page, persistent (watch.rs journal `written`). Sequences tried:
- write after the watch read, before the take bytes: bytes include it, compare sends changed dwords (or same value: not sent); next asking reports W'>since, cover clears, the page then goes up whole. Window = one submission; old code sent such a page whole at once. Same-value only. P2.
- two askers, older asking takes the lock later: its list lacks the page (write 0, no-op), cover holds only what the newer take recorded; compare is against the CPU side the newer take already updated. Could not break.
- merge_under_writes / `landed` set `pages[]` without telling the cover: conservative (a later journal write > since clears it). Could not break.
- alias / other view writes (DirectStorage destinations): no watch event at all. Old code kept the page "current" (never retaken) unless its slot was lost; when lost it sent it whole, including a same-value write. New: compare only, same-value alias write is not sent. NEW narrow blind spot (P2).
- kernel writes into watched memory: GetWriteWatch sees them. GUARDED view memory: not watched (see alias).
- lazy pages: `take_quiet` uses `lazy_runs`, so ahead pages are not read; cover still records them as taken (the old `pages[]` does too). Not worse.
- page written during the compare: torn read, event next asking, whole retake. Could not break.
- decommit/recommit of title memory: cover is not cleared by `memory_gone` (value 2 has no such hook at all). A recommitted zero page that equals the CPU side but not the shader-changed card bytes stays unsent. P2, same class as MEM-A9, unproven.

## Q3 Lock order (CODE)
`take_quiet` runs under `copied`, as `take_all` already does. Calls inside: `lazy_runs` (lazy lock), `copy_mapped` (can fault into lazy/guard handlers), `changed`, `card_changed_runs`, `upcheck::note`: all already reached by `take_now` under `copied` in send_changed mode. No new lock edge found. New: compare runs serially on the caller (take_all spreads over `wide_each`), so cost, not deadlock. `get_or_insert_default` allocates a Box under the lock (Vecs are already allocated there). P2 cost.

## Q4 Does the watch close the CP-A25 blind spot in THIS tree?
True for watched copies (journal), with the one-submission race and the alias case above. Not claimed true, and not true, for unwatched copies: they never reach `copy_stale` (update_free -> `copy`), so they go up whole (no cover, no compare). The doc comment in `keep_left` ("cannot occur") should say "for watched, non-view memory".

## Q5 Counters (CODE)
- P1-2: `upstream_sent` (take_now top) adds the requested length of every take, including compare takes that send only dwords, so "MB sent up" is MB taken, not sent; with keep_left on, quiet parts are excluded (take_quiet bypasses take_now), so the figure falls without the card getting less by that account. A reader comparing a 4d97-only log with a keep_left log sees a drop that is partly a relabel. Smallest fix: rename to "MB taken whole or compared (excl. quiet)" and print `looked` and `sent` side by side, or add the quiet bytes into the same figure.
- Line text contains a pasted run of spaces ("went up              as dwords"): cosmetic. `line()` returns None when value is 2 and only KEEP counters moved: cosmetic.
- The frame-line label "what the title wrote, or a first fill" is wrong: it also counts whole retakes where the title wrote nothing (that is what keep_left removes).
- Old logs: the "MB sent up over them" figure exists only from 4d97 on, so older runs are not misled; value 1 lines are unchanged.

## Q6 unified_back_tests in parallel (MEASURED, through tools\lock --kind test, default threads)
- 4d97b1b0d: 4 of 6 fail (2 pass). d5f419139: 3 of 6 fail. Baseline d4d0f46df (git archive, scratchpad, same target cache): run 1: 3 fail, run 2: 3 fail, run 3: 4 fail. Different tests fail each run. => Fail WITHOUT the change; global-switch races in the module (no mutex like WC_TEST). Not caused by either commit. P2: give the module a mutex.

## Q7 Must-fail controls
4d97: table test has an oracle that is independent per row and the ray-tracing row must skip none; fails if windows/mapped/unwatched were refused. It does not exercise `take_now`/`upstream_sent` or the integration through `gpu_writes`. d5f4: written page whole vs dwords differ (control present); counter-reset test distinguishes whole vs nothing; off-makes-no-cover; Cover::MOST. Missing: a case with an alias write (no watch event, same value), an integration test through `copy_stale` with a real watch, and `wcnb_up` going 3 then live value 0. P2.

## Q8 Credits
CREDITS.md and commit messages name trustno1-coder/VIctory-NVIDIA, readmet3xt-lab, Lyrnc (#4340, head 72b3a2448). Licence status of the upstream code is not recorded in the commit; the standing rule (unlicensed upstream may be ported with credit, switch, own A/B) applies. Not checked: whether Lyrnc's name should be given as handle only.

## Q9 5-10 minute run at 32 and 256 lists on a COPY of a save
Safe in the sense of no save risk (switches change card/title-memory copies, nothing writes the save; use the copy anyway). Expect visible artefacts: value 2 breaks MEM-A26 by design (title reads of shader-written WC pages see old bytes). Stop at once on corrupted geometry/black screen. Run with WC_KEEP_LEFT=1 only as the second leg after the 4d97-only leg, so the delta is attributable. Do not read "MB sent up" across legs (P1-2).

## P0 / P1 / P2
P0: none beyond the already documented break of MEM-A26 / LD-A11 / LD-A1.
P1-1 (d5f4, doc): `keep_left` comment says the blind spot "cannot occur"; false for alias/view writes (shadow.rs keep_left doc). Fix: say so; count `Refused::Views` copies in the keep line.
P1-2 (both): counter meaning, see Q5 (shadow.rs ~6904, wcnoback.rs line()).
P2: wcnb_up never leaves 3 when the live value is set to 0, so keep_left stays active (shadow.rs ~6734); cover not cleared on memory_gone; serial compare; alias same-value; unified_back_tests race (baseline); menu `alt` index moved; `unbacked_kind` is non-test API used only by tests.

## Could not break
Lock order, lost watch event across two askers, torn write during compare, lazy-ahead pages, Cover::MOST bounds (64 ranges per 64 KiB page: small), off-path equivalence.

## Not checked
No game run; no byte-level binary compare of off exes; notes graph not queried; memory behaviour under real alias traffic.
