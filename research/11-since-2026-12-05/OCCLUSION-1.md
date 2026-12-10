# OCCLUSION-1: what we answer to the title's occlusion queries, and real answers behind a switch

Branch `max/occlusion` (worktree `W\build-occlusion`, from integration 41ebc40ad). Owner OCCLUSION-1 (Opus 5.5, acct 5), 2026-12-07.
Zeo's text (AMERICAS-*) was read as claims only; nothing of theirs is copied.

## Scope table

| id | status | evidence / what is left |
|---|---|---|
| S1 | done (code + unit test); NOT MEASURED in the game | Count line `occlusion queries (OCCLUSION-1, occlusion_queries=off\|real), per frame: ...` every second, target `victory_gpu::host`, in every build and with the switch off. Begins / ends / resolve calls / queries resolved by kind (occlusion, binary, timestamp, statistics, other); resolves on a list that ended queries itself vs one that ended none; lists resolving; how each resolved occlusion/binary query was answered (constant = old path, not written, ticket, old answer beyond the heap) with `unaccounted` (must be 0); positive control = the frame line's draws (`observer armed` / `NOT OBSERVED`). The constant we return today: occlusion 1<<20, binary 1 (CODE `list.rs` `resolve_queries`). Before/after the fence: CODE, see S1 below; whether the title READS before its fence: U_Lim (no observer). Test `the_line_balances_and_says_when_nothing_was_observed`. |
| S2 | done in code; the WARP must-fail test's rerun after the scene fix is NOT RUN (lock disk floor) | `VICTORY_OCCLUSION_QUERIES` / live `occlusion_queries` = off (default, old path) \| real. Larp's segment design ported with credit (CHANGES.md); generation binding added; WARP must-fail test `a_query_hidden_behind_an_occluder_reads_hidden_only_with_the_switch`. |
| S3 | done (recipe below); the run itself is MAX's | Recipe and the SILENT contract points needing the user's sign-off are in section S3. |

## S1: what we answer today

- CODE (`crates/victory-gpu/src/list.rs` `resolve_queries`, at 41ebc40ad l.~2023): every `ResolveQueryData` writes, through `defer_write`
  (landed with the list), occlusion = 1<<20 samples, binary = 1, timestamps = GPU clock, pipeline statistics = 0. `BeginQuery`/`EndQuery`
  (`query_mark`, slots 28/29) did nothing outside a diagnostics coverage mark. No host query ran. So the title was always told "visible".
- CODE, before/after the fence: an answer is a bottom-of-pipe write of its list. With the relay, the flight's writes are queued right after
  its `Late::Run` (host.rs l.12306/12532) and a title fence signalled behind it is a later `Late::Signal` (l.7629); landing goes in that order
  (l.11880-11890, l.12754-12759). Synchronous path: written after the GPU wait (l.~14139). So the answer is in title memory before the fence
  value the title waits on is set. Whether the title reads the buffer only after waiting for that fence: **NOT OBSERVED, U_Lim** (would need a
  guard on the destination page between our write and the fence; not built: cost and noise, and GX-A10 says a title reads GPU results after a
  fence it waited for). SetPredication (slot 31) is not in our method table (CODE: `MORE_METHODS`), and Larp's comment says the title resolves
  occlusion counts only (CLAIM, Larp CODE comment): answers are read on the CPU.
- New count line (S1 needs no switch: one relaxed atomic per Begin/End/Resolve, plus one `host_list` load and one atomic per End for "by
  list"). Line text, field by field, in `occlusion.rs` `text()`. `unaccounted` = resolved occlusion+binary queries - (constant + not written +
  tickets + old answer at the resolve); a second `unaccounted` for landed tickets = landed - (hidden + visible + fallbacks).
- Positive control: the frame line's draws are printed in the same line; with draws > 0 and resolves 0, zero means "the title resolved none",
  not "no observer". A test fails when a resolved query is not accounted (`unaccounted 1`).
- MEASURED: none yet (no game run by this task). Zeo's numbers (42 % hidden of measured, 98.3 % measured) are CLAIMS on their rig.

## S2: real answers behind a switch

### How Larp answers them (CODE, `W\ref\larp-20261207` 1e2ebf4, `crates/larp-gpu/src/query.rs`, `list.rs` l.1855-1935, `queue.rs` l.895-930)
- Always on (no switch). A title occlusion heap holds one answer word per query (+ a diagnostics "pending" word).
- Title Begin/End on a host list: the host occlusion query open there is ended, and while title queries are open a new one is begun
  ("segments"), so one host query is active although the title nests; each segment's slot is added to every title query open for it.
- At End: steps put off until the list has run: answer := 0 (if begun on this list), then answer += each segment's read-back count.
- At the host list's close: open segment ended, queries still open get the old answer (1<<20), one `ResolveQueryData` per 512-slot chunk into
  a mapped read-back buffer.
- At a cut (list split at a memory wait / bottom-of-pipe write): open queries handed to the next part (`hand_over` / `take_over`).
- Title `ResolveQueryData` (occlusion kind only): a step reading the answer word when the resolving list has run.
- Draws note "recorded or dropped"; a query whose draws all dropped gets the old answer. Their own pass inside a query is bracketed out.
- Gaps (CODE reading): no generation: a resolve landing before the ending list (or after a newer Begin landed) gets whatever the word holds
  (an earlier frame's answer or a partly landed count) as if measured; they count it only in diagnostics (`C_LATE`). Binary queries: the old
  answer. Begin/End are recorded at the call (their tree has no thin recording).

### Ours (port + what is added), `crates/victory-gpu/src/occlusion.rs`
- Port, with credit (CHANGES.md): segments, answer words, close / cut steps, recorded-vs-dropped draws. Re-written for this tree behind a
  `Recorder` trait (host list; a bare list in tests).
- Added: **generation binding**. Each query has [answer, generation begun, generation landed]. Begin bumps "begun" (record time). The ending
  list's first landed step marks "landed" = generation | IN_FLIGHT and zeroes the answer; its last step (only if every draw of the query was
  recorded on the host and it had a host slot) marks "landed" = generation. A resolve takes a `Ticket` (address, binary bit, generation's low
  16 bits) at record time; when the resolving list lands, the title gets the counted answer only if "landed" equals the ticket's generation
  (not in flight). Else the old answer, counted: never begun / ending list not landed (in flight) / a newer Begin landed / unfinished or not
  counted. So a stale, partial or unfinished answer is never delivered as measured.
- Added: binary occlusion answered as (count > 0). Draws counted at the list method (before anything may drop them: sr_draw, indirect
  layouts, mesh-X indirect) and "recorded" at the host record sites (draw / indexed / mesh in draw.rs, ExecuteIndirect in list.rs); any
  draw not recorded => old answer (Larp: only when none recorded).
- Added: with `VICTORY_THIN=1` (on in every rig .cmd we checked: 34 settings lines) Begin/End are not written down by thin (slots 28/29 are
  in its NOTHING list), so they go in through `crate::list::external`, i.e. at their place in the translated list. Off: `query_mark` as
  before plus the counters.
- Not ported: Larp's `outside` bracket around a pass of theirs. Our own passes inside an open title query add samples: can only make an
  answer more visible, never hidden (GUESS: few; NOT OBSERVED).
- Off path: `HostList::close` / `reset` take one atomic load (`touched`), `Heap` gains an empty `OnceLock` (nothing allocated), resolve does the
  old writes plus two atomics. Not byte-identical in machine code (counters), identical in what the title is told and what the host records.

### Switch
| name | kind | values | default |
|---|---|---|---|
| `VICTORY_OCCLUSION_QUERIES` / live `occlusion_queries` | live (`crate::perf::OCCLUSION_QUERIES`) | off \| real | off |
Live semantics: queries begun after the flip run on the host; a query begun before `real` and ended after is "ended without a Begin on the
list" (old answer); flipping to off leaves open queries "open at close" (old answer). Both counted.

### Tests (module only)
- `occlusion::tests::the_line_balances_and_says_when_nothing_was_observed`
- `occlusion::tests::an_answer_is_measured_only_at_its_own_generation` (must fail if a hidden query lands visible, if an in-flight / newer /
  unfinished answer is delivered)
- `occlusion::tests::tickets_keep_sixteen_bits_of_the_generation`
- `occlusion::tests::device::a_query_hidden_behind_an_occluder_reads_hidden_only_with_the_switch` (WARP: occluder at 0.2; query behind ->
  0, MUST FAIL otherwise; in front -> samples; nested -> both; binary behind -> 0; draw not recorded -> old; open at close -> old; before the
  list ran -> old; off -> no ticket, old path's constant; a list that never ran -> old, the older generation's answer still stands)
- `query::tests::*` (heap creation unchanged)
- RUN STATUS: see "Test run" at the end.

## S3: the one-launch recipe for MAX

1. Exe: integration after the train with `max/occlusion`. Launch as usual (thin on is fine). Default off.
2. Spot: one standing spot with depth complexity (city street / interior with walls); hold the camera still (same view for both phases).
3. Phase A (off, 30-60 s): read once a second
   - the frame line: `... draws N ...` and ms;
   - `occlusion queries (OCCLUSION-1, occlusion_queries=off), per frame: draws N (...; observer armed); begins occlusion X, binary Y ...;
     resolve calls ...; queries resolved occlusion R ...; answered at the resolve: constant (old path) R ... unaccounted 0`.
     This is S1's measurement: how many queries the title runs and resolves a frame, by kind and by list. R = 0 with draws > 0: the title runs
     none here (then real answers cannot cut anything at this spot).
4. Phase B: `set_switch occlusion_queries real` (live), wait ~5 s, read 30-60 s:
   - `landed tickets T: measured hidden H, measured visible V, fallback F (never begun a, ending list not landed b, a newer Begin landed c,
     unfinished / not counted d), unaccounted 0`; `not counted at record: open at a list's close ..., draws not all recorded ...`;
   - the frame line's draws N' and ms. The title's own cut = N - N' at the same view (the effect Zeo could not show: they had no scene match).
5. Phase A again (`set_switch occlusion_queries off`) to check N returns. ABA at one spot answers: does a real answer make the title draw
   less (U_Lim today), and what does it cost (host queries + landing steps).
6. Stop as soon as both phases are read. Watch the picture in B for popping (objects missing for a frame): a real answer that is late by a
   frame can hide something that just came into view; the console behaves the same way only if its answers are as late as ours (U_Lim).

Lines that say it went wrong: `unaccounted` not 0 (either one); `chunks made` growing every second (slot leak); fallback >> measured (the
generation rule too strict for the title's pattern: e.g. resolves recorded before the ending list is translated -> "ending list not landed").

### Contracts (docs/contracts GX, CP; kit copy under [kit-dir:52e6d8ab], own words)
- GX / CP / LD / MEM / WT: no rule names queries (grep "quer|resolve" over GX.md and CP.md: one unrelated hit). **SILENT.** By the standing
  rule a SILENT rule is not a licence: answering with real counts changes title-visible behaviour (what the title draws). **Needs the user's
  sign-off before any default other than off.**
- KIT (ResolveQueryData page, own words): resolving a query that was begun and not ended, or never initialised, is undefined (hang /
  removal possible); binary writes 0/1 in the low bit; occlusion writes samples passed; the destination must be in the copy-destination
  state. Ours keeps it: host resolves only slots begun and ended on the same host list; the title's own resolve never reaches the host.
- KIT/GX-A10 (title reads GPU results after a fence it waited for) is the title's duty; we keep "answer in memory before the fence value"
  (CODE above). GX-A6 SILENT on queue completion order: our landing order is our own (in submission order), stricter than the contract.
- Spec mirror (`ref/api-docs/win32-docs/desktop-src/direct3d12/queries.md` l.57): a Begin/End query must not span command list boundaries;
  only the resolve may be in another list. That is why our segments live per host list and a cut hands them over.
- EXA (untrusted): Microsoft Learn BeginQuery/EndQuery/D3D12_QUERY_TYPE pages; D3D11On12 issue #17 (a resolve per query hurts parallelism:
  ours resolves once per list at its close, as Larp's).

### Sources used
- Code graph (`graphify-code`): queried resolve_queries / query_mark (snapshot older; lines checked in the worktree by hand).
- Kit graph (`graphify-kit`): found the ResolveQueryData and SetPredication pages; read the ResolveQueryData page in the kit copy.
- Exa: one search (D3D12 occlusion query rules); results above.
- Spec mirror: queries.md, CountersAndQueries.md exist; queries.md l.57 used.
- Notes graph: not queried (graphify-notes was still connecting); grep of WORKBOARD/notes via the harness hits instead.

## Recommendations / not done
- The "title reads before its fence" observer (S1 part) is not built: U_Lim. Proposed: a one-shot guard page on one resolve destination
  between our write and the fence value. Ask before building.
- Generation rule may be strict with thin (resolve translated before the ending list): MAX sees it as "ending list not landed" / "a newer
  Begin landed". If large, a follow-up can bind at submission instead of record time (I_Lim).

## Test run
- 08:10 run 1 (`cargo test -p victory-gpu --lib -- occlusion:: query::tests`, through tools\lock): did not compile (3 errors in the test module). Fixed.
- 08:11 run 2: 6 passed, 1 FAILED: `device::a_query_hidden_behind_an_occluder_reads_hidden_only_with_the_switch` at "in front: samples counted (0)".
  Cause: a fault in the test scene, not in the code under test. The vertex shader read the depth constant from the start vertex, but
  SV_VertexID does not include the start vertex, so every triangle drew at depth 0 and the "in front" draw failed the LESS test against the
  occluder. The hidden assertions (behind -> 0, before the list ran -> old answer) passed before the failure. Fix in 2dc057a06: depth now comes
  from a root constant.
- Rerun of the fixed test: **NOT RUN.** It was queued at 08:12 (session 1) and again at 08:17 (session 2). tools\lock refused both times on its
  disk floor: 61.6 GB free minus a 12 GB build reserve is under 50 GB. I cancelled the queued run so nothing is left waiting. The rerun needs
  a slot. Command: `tools\lock run --kind test --owner <x> -- cargo test --manifest-path build-occlusion\Cargo.toml -p victory-gpu --lib -- occlusion:: query::tests`
  (or the train's check on integration).
- Target dir deleted at hand-back.
