# LATE-UPLOAD-RACE-DESIGN-1 (order 3: nail the write-too-late race before any further optimisation)

REVISION 2 (post-refute). Independent refute NEXT-VERSION-REFUTE-1 (ae2d20ee) returned BUILD
WITH CHANGES, no P0. Every P1/P2/X-item is answered in the text below (sec 12 "Answers to the
refute"), each with a named failing test and a must-pass counterpart. The withdrawn overclaims
are marked WITHDRAWN at the point they were made and listed in sec 12. The co-owned record
(AllocRecord v1, four fields, per-backing key) is stated IDENTICALLY here (sec 5) and in
ALLOC-VERSION-WAIT-DESIGN-1.md sec 5.2 so the two cannot drift. The "close the window"
overclaim is WITHDRAWN and replaced by the per-dword CAS mechanism (sec 4) with its residual
labelled. Documents only. No cargo, no game, no network write, no subagent, no worktree edit.
Count stage BUILDABLE now (its findings are answered); the FIX arm remains blocked on the count
being read, a re-refute of this changed design, the placed-copy declaration path, and
independent review (sec 12).

Baseline read: `build-l5-pb14` at `8c2ad1e` (base `9207eb3`), crate `victory-gpu`, paths below relative to `crates/victory-gpu/src/`. Every `file:line` was re-read in that worktree (the code graph `src-current` is a different snapshot, `c651a290e`, so its lines were not trusted). `VICTORY_GPU_RO_LEAVES` and `placepool.rs` are NOT in this baseline (they live on `max/substrate-wire` / `build-ringbook`); this design names them as mechanisms to CONSUME, not as code present here.

Sources used (per the holy-grail rule):
- graphify-notes: queried "late upload race put-back landing stale bytes overwrite newer guest writes generation fence"; it surfaced RING-PUTBACK-1, the POMXARK-P3 landing-over-newer-store note, the #4516 stale-baked-skins report, the stretch attribution (late copy-back landing, not the resend route), and the PB-18 epoch nodes. Used to find the prior findings before reading code.
- graphify-code: queried the landing core (`land_card`, `card_merge_relay`, `safecopy::merge`, `SentRuns::near`, `relay_land`, `card_back`); used for structure and callers, then every line re-verified in the worktree.
- kit: via the contract set `docs/contracts/` (LD, MEM, CP, GX, WT, zero-copy), kit 10.0.26100.9661, own words, rule ids. No kit text reproduced. The kit graph was not needed beyond the contracts (the console guarantees here are already paraphrased into LD-A1/A15/A16, MEM-A29/A30, CP-A2/A14/A25, PB-4/7/12/13/18).
- Exa: NOT used. The Exa MCP server is not connected in this session (AGENTS.md records it down, upstream DMCA-blocked). No web claim is made; driver/D3D12 behaviour that the contracts do not fix is labelled GUESS or U_Lim, and the offline spec mirror `ref/api-docs/` is the fallback if a later stage needs it. This is stated per source as the rule requires.

Labels: KIT = console guarantee (via a contract rule id), MEASURED = our run/canary, CODE = read in the baseline tree, GUESS = inference not measured. Limitations carry H_Lim / I_Lim / U_Lim (PB-13 is the only H_Lim).

Prior findings consumed (read, not trusted blindly): RING-PUTBACK-1.md (CONFIRMED by code, MEASURED 0.02-0.06 MB/frame), SNAPSHOT-AUDIT-1.md (rows 2/5/7 internal read-side violations), PERF-LAUNCH-1.md + SETTLE-COUNT-1 (MEASURED settle 0.96 waits/frame, 7.0 ms, all "title wrote" U6), README section 5 rows 15/16/24/30/31, the L5-W2 board finding (four code-confirmed counterexamples at `9207eb3`), RING-ROUTE-REFUTE-A-1 P0-2 (a refused piece on a card fill keeps the hazard; GPU_RO_LEAVES skips only GPU-RO).

---

## 1. CONTRACT MAP FIRST (rule id -> what this design does -> KEPT / SILENT / UNPROVEN + its test)

| Rule | What the design does | Status | Test (must-fail named in sec 7) |
|---|---|---|---|
| LD-A1 (ordering statement 3: a GPU store changes title bytes in place; bytes the GPU never stores keep the CPU's value) | Refuse any landing byte on a GPU-RO range (the card cannot have stored it); refuse any byte the card did not change over a newer title write | KEPT | MF6 (GPU-RO lands 0), MF1 (card-unchanged byte never stored over a title write) |
| LD-A16 (CITE CORRECTED: a REF row, NOT a guarantee. LD.md:34/196 withdrew the draft-1 GUARANTEE "the GPU reads/writes at execution"; the read moment is SILENT (CP-A2), what the title may write after a submission is CP-A25, a wait met by a later CPU store is GX-A17, one-copy is LD-A1) | The no-lost-write duty this design keeps is MEM-7 / PB-12 + CP-A14 ("bytes under a title store win"), NOT a kit LD-A16 guarantee. Our title-wins refuse is STRICTER than the kit's SILENT rows (LD-A15, CP-A2): counted, sign-off before it changes title-visible behaviour. The write moment establishes "the card changed it" precisely (exclude L0 live-copied title bytes; order landings by flight; per-dword CAS, sec 4) and refuses otherwise | KEPT (MEM-7/PB-12/CP-A14 duty); LD-A16 re-tagged REF; title-wins stricter than LD-A15 SILENT | MF1, MF9 (CAS during merge) |
| LD-A15 (SILENT: a byte both the CPU and a GPU store wrote while in flight, order undefined on the console too) | P2 (genuine shader write vs a newer title write): title-wins is STRICTER than the contract. Counted, not judged; changing title-visible behaviour here needs sign-off | SILENT (counted) | count `late_cpu` on GPU-writable ranges; MF5 positive control still lands |
| MEM-7 / PB-12 (a write to a held page loses no bytes; a pre-write lands before the notice) | No landing or upload may overwrite a newer write already present | KEPT | MF1 (injected late write not lost) |
| PB-13 (GPU DMA writes bypass the CPU dirty bit; landings must be DECLARED) | GPU-write ordering uses the DECLARED landing record and the per-allocation last-GPU-writer fence, never the write watch | KEPT | MF2 (late_gpu caught while the watch reads 0) |
| PB-4 (generation changes on destroy/recreate/unmap/remap/page replacement; stale lookups invalidated) | Consume order 1's generation: a landing/upload whose backing generation changed since capture REFUSES | KEPT | MF4 |
| PB-7 / SY-3 (GPU fence and CPU landing are separate edges; home alive until both retire) | An upload to a range a still-in-air flight declared waits for that flight's landing; landings of one range are ordered by flight number | KEPT | MF8 |
| PB-18 (source epoch, amended: bounded by "told done"; a write after the call is the title's race, a write after told-done belongs to a later flight) | The re-ask epoch is the submission's asking. Post-epoch title bytes are refused (write-too-late side). The read-too-early side (premature done) is the SEPARATE ladder, not fixed here | KEPT (write side); read side UNPROVEN here, delegated to DONE-LADDER | MF7 |
| CP-A25 (duty: a submission reads at least what the title wrote before its call; freedom: a write after the call need not be seen) | The retry/re-plan staleness (P4a/P5) breaks the DUTY -> re-ask. The title-wins refuse overrides the FREEDOM (stricter), counted | KEPT (duty); SILENT-counted (freedom) | MF7, count |
| CP-A14 (duty: never write a byte neither the title nor a shader stored; bytes under a title store win) | title-wins at the write moment | KEPT (our rule stricter than LD-A15) | MF1, MF5 |
| MEM-A26 / README row 16 (unified_back class skip breaks legal CPU reads of write-combined memory) | The fix does NOT take the WC class skip. GPU_RO_LEAVES is GPU-RO only (MEM-A29/A30), not WC | KEPT (MEM-A26 not broken) | MF6 WC leg (a WC range still lands) |
| MEM-A29/A30 (the GPU must not write GPU-read-only memory) | Grounds the GPU-RO refuse: a conforming title's GPU-RO range has no shader store to land | KEPT | MF6 |
| README row 24 (no VirtualProtect hook; the class record goes stale after a protection change) | Carry the DECLARE-time decision, not a fresh class read at land (a RW->GPU_RO flip between layout and land must still land the shader write) | KEPT | MF6 flip leg |
| GX-A12/A21/A23 (telling the title; frame origin/flip; token-on-timeout) | The premature-done mechanism (read-too-early) is SEPARATE. This design changes no frame pacing | SILENT (not touched) | the judgement plan reads DONE-LADDER / PACE_COUNT separately |

Project finding ids MEM-7 and SY-3 are cited as the contract set uses them (zero-copy.md: PB-12/PB-13 "Keeps MEM-7", PB-7 "Keeps ... SY-3"): MEM-7 = no lost title write, SY-3 = the GPU-fence/CPU-landing separate-edges ordering. Their full finding text lives in the project findings, not re-read here (honest scope).

---

## 2. THE RACE, PRECISELY (every path where an upload or landing writes AFTER a newer write is already there)

Two directions, kept distinct throughout:
- WRITE-TOO-LATE (this design): a layer write (upload title->card, or landing card->title) puts OLD bytes over a NEWER write (guest CPU or GPU) already present. The newer write is lost.
- READ-TOO-EARLY (the SEPARATE mechanism, not fixed here): a done signal told before the card consumed lets the guest reuse a region early, so the card reads NEWER bytes as the flight's source. CODE-confirmed at `throttle.rs:623` (`_ => return` at level 0 = DEFAULT, no card condition on the frame wait) and `frame.rs:337-383` (L5-W2 board finding); README row 31. Both produce a wrong picture; they are different and the counters distinguish them (sec 8).

The merge rule that most paths share (CODE, `safecopy.rs:181-245`): for each byte, if `now`(card) != `held`(CPU side at refresh) then read the title byte and, if `title != now`, store `now` into the title (dword store), and set `held = now`. So "the card changed it" is approximated by `card != held`. The approximation is the bug: `card != held` is also true when the TITLE changed the bytes between the refresh and the card's read (L0 live copy), and the rule has no version/epoch/fence information to tell a newer title write from a shader write.

### P1. L0 live-copy put-back on a GPU-RO range (CONFIRMED, MEASURED)
Path: `update_free` asks the watch and copies title->held (`shadow.rs:7901` ask, `7907` copy_stale, `8206` held copy, `8209` card_changed_runs->dirty). Layout routes a GPU-RO run >= `L0_RUN_MIN` to `l0_runs` (`host/send.rs:817`, gate `card_l0_dma_allows` `shadow.rs:8511`, `range_is_gpu_readonly` `1687`). Record issues `CopyBufferRegion` from the LIVE title heap (`host/send.rs:942`), so the card reads title bytes AT EXECUTION. `held` is not touched again. Fetch (`host.rs:10361` relay / `10769` card_back). Land: `land_card` (`shadow.rs:8984`), skip = `card.dirty` + `sent.near(fetched_after)` (`8992-8997`), then `land::piece` (`land.rs:687`) -> `safecopy::merge` (`safecopy.rs:181`).

Interleaving (CODE; RING-PUTBACK-1):
1. Refresh R: title = T0, held = T0, dirty noted.
2. Title stores T1 (after R, before the card's copy execution).
3. Card copy executes, reads T1. Card side = T1. held still T0.
4. Title stores T2 (after execution, before land).
5. Land: skip lists hold neither T1 nor T2 (dirty was taken at R and sent; the post-R stores are in no list). merge: now=T1 != held=T0, title=T2 != T1 -> store T1 over T2.
- Wins today: T1 (stale). SHOULD win: T2 (the title's newest CPU store; the card never stored these bytes, GPU-RO, LD-A1/LD-A16).
- Guest-visible corruption: YES, lost title write (MEM-7/PB-12). MEASURED 0.02-0.06 MB/frame of ~3.5 MB sent (run 085042, shop). Any L0-on + UNIFIED_BACK=0 run can corrupt guest memory. The shipped `unified_back=1` leaves GPU-RO on the card and does not reach it (README row 30, zero-copy.md sec G).

### P2. Shader-write put-back over a newer title write (GPU-writable memory, the general case)
Same merge, but `now`=G1 is a GENUINE shader write, held=T0, title=T2 (title wrote after the submit call). merge stores G1 over T2 (`shadow.rs:8846` merge_piece / `safecopy.rs:181`; non-relay `card_merge` `shadow.rs:8772-8780`).
- Wins today: G1. Contract: LD-A15 SILENT (a byte both wrote, either value legal on the console). CP-A14 duty and our title-wins rule are STRICTER: T2 should win.
- Guest-visible: possibly a wrong picture, but console-legal. NOT a provable contract violation. Count separately from P1 (here the card DID store the byte).
- This is the path GPU_RO_LEAVES does NOT cover (it skips only GPU-RO pieces; RING-ROUTE-REFUTE-A P0-2).

### P3. Texture read-back landing (the least protected landing)
Path: `texback::record` (`texback.rs:306`) records a read-back of a GPU-written texture; `texback::land` (`405`) -> `land_with` (`413`).
- `land_with` reads title bytes into `tiled` ONLY to keep bytes the subresources do not cover (`446`), tiles the GPU result over (`467` tile_all), then writes `[from,to)` (`481` copy_mapped) or the WHOLE allocation (`432` texback_whole). There is NO merge against a submit-time snapshot, NO dirty/sent skip list.
- The `same` switch (`428`, VICTORY_TEXBACK_SAME) compares against the title bytes read AT LANDING (`before` = tiled at `446`), so it writes every byte where the GPU result differs from the CURRENT title, i.e. it overwrites a newer title write T2 with the GPU result G1 wherever they differ.
- `ticket.valid` (`419`) catches only an allocation remap/free, not a same-allocation rewrite.
Interleaving: list records read-back; flight runs, GPU writes texture G1; title CPU writes T2 into the same allocation (e.g. streaming) after record; land tiles G1 over T2 and writes it.
- Wins today: G1. SHOULD win: T2 if it is a newer title write to the same bytes (title-wins, stricter than LD-A15), or the read-back must REFUSE if the allocation was re-purposed (generation, PB-4).
- Guest-visible: YES candidate. README row 15 (a GPU-written texture of another kind never landed -> stale baked skins after a long frame, upstream #4516) and row 16 (face vertices pulled when a class is left on the card). NOT proven attributed to this race.

### P4. Missing-heap fallback retry and re-send (the user's "overwrite newer GPU data" fear)
Path: record finds the heap gone (`card_l0_dma` None), `card_l0_again` marks the runs dirty for the NEXT refresh and leaves the CURRENT submission's card side stale (`host/send.rs:944-949`, `shadow.rs:8481`). The retry's dirty ranges are taken at the next `card_dirty` (`shadow.rs:2296`); prepare copies held->upload (`host/send.rs:849`); record `CopyBufferRegion` upload->card side (`host/send.rs:925`).
- P4a (read-side staleness): the current submission's draws read the stale card side. If the title wrote before the call, CP-A25's DUTY is broken (a pre-call write not seen). Internal staleness, guest-visible if the draw uses it. SNAPSHOT-AUDIT row 7: the next submission ships the mirror's bytes as of THAT refresh, a newer epoch than intended (PB-18 substitution).
- P4b (WRITE-TOO-LATE): between the failed send and the retry, a shader writes the card side G1 and it is NOT yet landed into held. The retry sends held (old T0, or bytes landed from a different flight) over G1. The later landing for G1 then sees card==held -> no merge -> G1 lost from title memory too.
Interleaving P4b: R1 held=T0; S1 L0 record heap-gone -> dirty, card side keeps old; S1 shader writes G1 (card side); S2 retry prepare copies held (T0) -> upload; S2 record uploads T0 over G1 BEFORE S1's landing fetch; S1 landing fetch reads T0, held=T0, card==held -> G1 never lands.
- Wins today: the retry upload (T0). SHOULD win: G1 (the newer GPU write must land before any upload overwrites it, or the upload must wait/refuse against the last-GPU-writer fence).
- Guest-visible: YES if G1 lost. CODE-plausible, NOT measured. The ordering question (does the retry send actually run before the writer's landing? `wait_for_other_writers` `host.rs:11415` is meant to prevent sending under a writer's bytes, but the retry dirty mark may bypass it) is U_Lim until counted.

### P5. Re-plan without re-ask
Path: a plan of `refresh_from_writers` is made again once when the line moved (`replan.rs:1-21`, `host.rs:6027` checked_flow, `10657` Bump::Rebuild after a landing). `reask_after_again` (`host.rs:6077`) re-asks the watch ONLY with `VICTORY_REPLAN_ASK` on; OFF (default) = "nothing, as before".
Interleaving: plan made under asking A0; a landing moves the line; plan made again; with REPLAN_ASK off the new plan's refreshes/sends carry bytes as of A0, missing title writes between A0 and the re-plan. A re-planned UPLOAD then carries old held bytes to a card side a newer shader write already occupies (write-too-late, as P4b); a re-planned REFRESH reads old bytes (read-too-early, CP-A25).
- Wins today: old bytes. SHOULD: re-ask before the re-plan (the built `max/replan-fix`, REPLAN_ASK on) or refuse.
- MEASURED read-side staleness (board 4n: stale bytes in 36/37 ask0 lines, 0 in ask1). Write-side not separately measured.

### P6. Copy-queue fetch torn piece
Path: on the copy queue a fetch runs beside later submissions (`host/torn.rs:1-23`); the piece comes down mid-write (a later flight's shader writing it). Torn bytes land into title+held, "to be put right by that submission's own landing". But the compare flags a piece only if it differs at flight end vs the previous end; a clear-and-refill-with-the-same is NOT flagged, NOT fetched, and held keeps the in-between bytes until a refresh sends them up over the right ones (`torn.rs:9-13`).
- Wins today: in-between bytes can be uploaded over the correct GPU result. SHOULD: the later flight's end bytes.
- The torn check (VICTORY_FETCH_CHECK, `torn.rs:30`, default OFF) hashes to catch it; off = no detection. Guest-visible: possibly. A GPU-write-ordering hazard (write-too-late of an upload carrying torn bytes). CODE.

### P7. Placed / direct-read serve, and the REFUSED piece that keeps the hazard
Path: `lookup_with` (`shadow.rs:10505`) asks `placeonion::placed_for` (`placeonion.rs:386`, whole-buffer end check `398`) before the copy path; a genuinely placed range has no copy/fetch/land (`land_card`/`card_merge_relay` return 0, card None/placed). This removes P1/P2 BY CONSTRUCTION for the served range.
- BUT a REFUSED piece filled by card copy inside a host region keeps the hazard (RING-ROUTE-REFUTE-A P0-2): GPU_RO_LEAVES skips only GPU-RO pieces, the GPU-writable pieces (3/4) are uncovered, and a card-copy-inside-host-region has no view and no write watch. The direct-read route does NOT remove the race for refused pieces. This design must cover that card-fill path, not only the placed path.

### P8. merge_under_writes (the existing partial protection, and its limit)
Path: `shadow.rs:7371` puts title bytes under pending shader writes during refresh; it asks the watch (`7409`) and compares stale pages under the `merging` write lock (`7436`) that keeps landings out. It is the title-wins protection on the REFRESH side.
- Limit: it covers only PENDING DECLARED ranges (`has_pending`, `7374`), and it asks the watch, which PB-13 blinds to GPU writes. It is not a landing-side guard and does not protect P1/P3/P4b/P6. Named so the fix does not duplicate it.

### P9. L0_PROMPT early-send (the prompt flight's OWN fence; ADDED, L-P2-1)
Path: `VICTORY_L0_PROMPT` (`prompt_runs`/`prompt_submit`, host/send.rs:909-920) sends the direct
L0 runs in a list of their OWN, ahead of the submission's lists; the deferred list skips them
(`took`, host/send.rs:931-934). `prompt_send` (host/send.rs:365-414) records the runs into the
gear's own list, `ExecuteCommandLists` at once (387), then `Signal`s the gear's OWN fence
(403) and stores `PROMPT_VALUE` (407). The slot is freed only when that fence completes
(`free_slot`, 334-357). The let-go waits this prompt fence SEPARATELY from the submission
FINISHED (shadow.rs:1781-1786, `l0_prompt_completed`).
- Mechanism: the prompt copy is a live title->card read AT EXECUTION (the P1 mechanism: the
  card reads title bytes when the prompt list runs, `held` not touched again). So P1's
  newer-CPU-write hazard applies to the prompt copy's source bytes exactly as to a deferred L0
  run; the GPU-RO leave + CAS landing fix (sec 4) covers the bytes.
- ORDERING hazard (the part P1 did not enumerate): the prompt flight's GPU edge is the GEAR
  fence, NOT the submission FINISHED. A later main-list upload or a retry (P4b) to the SAME
  range must wait on the PROMPT fence before overwriting the card side the prompt copy reads /
  the title bytes it lands. A writer record or waiter that resolves only `FINISHED` (the
  submission fence) would proceed BEFORE the prompt copy executed, because the prompt fence is
  a different fence with its own value space. The shared AllocRecord's `writer_fence` is a
  FenceRef (fence_id, value) precisely so a prompt writer is resolved on `l0_prompt_completed`,
  not FINISHED (sec 5; ALLOC T15).
- Slot-gone fallback: if `prompt_submit` fails (no free slot, record/signal error), the runs
  fall back to the deferred list (`vec![false; ...]`, host/send.rs:919, FALLBACK counted 916);
  the deferred path's own slot-gone fallback (P4a, host/send.rs:944-950) then applies. The
  prompt canary (host/send.rs:417-419) STALLS the submitting thread to compare destinations; it
  is an OBSERVATION effect, not a fix, and does not observe title completion.
- Guest-visible: candidate (an early prompt flight vs a later main-list upload to the same
  range, ordering unmodeled before this row). In-game rate UNKNOWN (U_Lim), counted separately
  (sec 6 P9 counter). CODE present in this baseline (host/send.rs:909-920 live).

Guest-visible corruption vs internal-only staleness, per path:
- P1: guest-visible lost title write (MEASURED).
- P2: console-legal (SILENT), wrong picture only under our stricter title-wins rule.
- P3: guest-visible candidate (stale skins / face vertices), unproven.
- P4a: internal staleness, guest-visible if the draw reads it (CP-A25 duty).
- P4b: guest-visible lost GPU write if it fires (U_Lim).
- P5: read-side guest-visible staleness (MEASURED); write-side U_Lim.
- P6: guest-visible candidate, default off.
- P7: placed = no hazard; refused card-fill = P1/P2 hazard retained.
- P9: prompt early-send = P1 mechanism on the source bytes + a DISTINCT fence-ordering hazard
  (gear fence, not FINISHED); guest-visible candidate, in-game rate UNKNOWN, counted separately.

---

## 3. WHY IT IS NOT ALREADY FIXED (the missing ordering/version information at the late write, per path, from code)

The landing's only "version" information today is:
- `held` (the CPU side at the last refresh, `shadow.rs:8206`), which is a BYTE baseline, not an epoch;
- the skip list `card.dirty` + `sent.near(fetched_after)` (`shadow.rs:8992-8997`, `2268`), which names ranges taken for sends not yet gone up and sends numbered AFTER the fetch. `fetched_after` is the queue order at the fetch (`host.rs:10378-10389`) or the plan's `sent_as` (`10254`).

What is missing, per path:
- P1: the landing never re-asks the write watch, so a title store after the last refresh is in neither skip list. `dirty` is filled only at refresh (`card_changed_runs` from `shadow.rs:8209`) and by the retry (`8486`). It is a DIRTY BIT THE WATCH WAS NEVER RE-ASKED ABOUT, compounded by L0 making `card != held` true for a title store (not a shader store). Not a fence the writer waited on; not a generation. CODE.
- P2: the merge has no epoch to tell "the title wrote after the submit call" from "the title still holds the refresh bytes". `card != held` is treated as a shader write unconditionally. A GENERATION/EPOCH THE LANDING NEVER CHECKED. CODE.
- P3: `land_with` has no submit-time baseline at all (it reads title at LANDING, `texback.rs:446`), no dirty/sent skip, and `ticket.valid` (`419`) is a remap/free check, not a write check. NEITHER a fence NOR a generation NOR a re-ask. CODE.
- P4b: the retry upload does not wait on the last GPU writer's fence before writing the card side; the declared-landing record (`flight.back`) exists but the retry dirty path is not gated by `wait_for_other_writers` (`host.rs:11415`). A FENCE THE WRITER NEVER WAITED ON. CODE + U_Lim (whether it fires).
- P5: the re-plan does not re-ask with REPLAN_ASK off (`host.rs:6079`). A PLAN MADE AGAIN WITHOUT RE-ASKING. CODE.
- P6: the compare is end-vs-end, blind to a clear-and-refill-same; the torn hash check is default off (`torn.rs:30`). A DETECTOR THAT IS OFF, and a compare baseline that cannot see an in-between rewrite. CODE.
- P7 refused piece: no view, no watch, GPU_RO_LEAVES skips only GPU-RO. A CLASS GATE TOO NARROW + no detection on the card-fill. CODE.
- P9 prompt early-send: the prompt flight's GPU edge is its OWN gear fence (host/send.rs:403/407), not the submission FINISHED; a waiter/record resolving only FINISHED misorders a later main-list upload/retry against the prompt copy. A FENCE IDENTITY THE WAITER NEVER DISTINGUISHED. CODE + U_Lim (in-game rate).
- ATOMICITY (P1/P2/P3/P7, L-P1-1): even with a re-ask, the store itself (`safecopy::merge` safecopy.rs:181, the AVX2 `victory_safe_merge` block leg 78-137 and the sub-dword leg 187-207) is COMPARE-THEN-STORE, not a CAS. A guest store between the re-ask and the per-dword store still loses bytes. A STORE-MOMENT ATOMICITY THE MERGE NEVER HAD. CODE. The fix is the per-dword CAS (sec 4.1).

PB-13 is the floor under all GPU-write detection: the watch names 0 for a GPU DMA write (MEASURED, card). So no CPU-watch-based fix can see a newer GPU write; the GPU side must be tracked by DECLARATION (the flights we ourselves issued) and by fence, not by the watch.

---

## 4. THE FIX, per path, with the invariant it restores

Unifying invariant: NO layer write (upload or landing) into a region may overwrite a NEWER write (guest CPU or GPU) already present. "Newer" is established at the WRITE MOMENT by three authorities, each covering what the others cannot:
1. the per-allocation GENERATION (order 1) for remap/re-purpose (PB-4);
2. the title's WRITE-JOURNAL EPOCH, re-asked at the write moment, for newer CPU writes (PB-13 does not blind the watch to CPU stores);
3. the per-allocation LAST-GPU-WRITER FENCE / declared-landing record (order 2) for newer GPU writes (PB-13 blinds the watch, so this is the only authority).
A write that cannot establish it is not overwriting newer data must REFUSE (skip the byte, leave the newer value) or REBASE (re-take the source from the current epoch and re-plan). Never hope the timing works.

Candidate mechanisms evaluated (not assumed):
- (a) per-allocation generation the landing must match: CORRECT for remap/re-purpose (P3 re-purpose, P7, the remap edge of every path). INSUFFICIENT alone for the in-place newer-write race: generation changes only on destroy/recreate/unmap/remap/page-replacement (PB-4), NOT on a CPU store or a shader store. Cost: one counter compare per write (cheap).
- (b) per-allocation last-writer fence the landing/upload must wait on: CORRECT for newer GPU writes (P4b, P6, the GPU ordering of P2). Does NOT catch a newer CPU write the watch was not re-asked about. Cost: a fence wait (the settle today is 7.0 ms/frame MEASURED; per-range scoping is order 2's prize, UNKNOWN fraction).
- (c) byte-compare / watch re-ask before the landing writes: CORRECT for newer CPU writes (P1, P2 title side, P5). PB-13: blind to newer GPU writes, so it must be paired with (b) or the declaration record. Cost: one extra watch ask per landed piece (the ask is ~2 ms/frame total today; per-piece re-ask adds, count it). LIMIT (L-P1-1): the re-ask is per-PIECE, BEFORE the merge; it NARROWS the ~1-frame [refresh, land] window to the merge-duration window, it does NOT close it. A guest store between the re-ask and the per-dword store still loses bytes under the plain compare-then-store. The closure is (d)'s CAS, not the re-ask alone.
- (d) declare the landing and merge instead of overwrite: the existing `safecopy::merge` (safecopy.rs:181) already refuses bytes the card did not change, BUT it is COMPARE-THEN-STORE, not atomic (its own doc 165-170 says the title's threads may be writing beside them; the block leg is the AVX2 `victory_safe_merge` asm, safecopy.rs:78-137, read-blend-mask-store; the sub-dword leg 187-207 is read-compare-store). STRENGTHEN it to a per-dword CAS against `held` (sec 4.1): make "the card changed it AND the title has not written since" precise and ATOMIC at the store. CORRECT for P1 (GPU-RO: refuse whole piece) and the GPU ordering of P2/P6, and closes the [read, store] window for value-changing guest stores. Cost: the merge already runs; the CAS adds a locked compare-exchange per changed dword (counted, sec 4.1).

Per-path fix and invariant:
- P1: CONSUME GPU_RO_LEAVES (declare GPU-RO pieces left at layout, no fetch/land; carry the declare-time decision, land-time recheck only for the protection-flip case). Invariant restored: a GPU-RO range's landing writes 0 bytes (LD-A1 statement 3, MEM-A29/A30). For the general newer-CPU-write case behind it, (c) land-time re-ask + refuse bytes written since the source epoch. REFUSE, not timing. Cost: GPU_RO_LEAVES is a skip (saves the fetch); the re-ask adds one ask per non-RO landed piece.
- P2: (c) land-time re-ask; refuse bytes the title wrote after the submit-call epoch (title-wins). This is STRICTER than LD-A15 (SILENT): counted first, sign-off before it changes title-visible behaviour. Invariant: CP-A14 duty (bytes under a title store win). REFUSE.
- P3: replace the whole-overwrite with (a) generation check + a submit-time snapshot baseline + (d) merge; re-ask (c) for same-allocation newer CPU writes; order by flight (b) for a newer GPU write to the texture. Invariant: LD-A16 + PB-4. The ticket already catches remap; the generation extends it to a re-purpose. REFUSE on generation mismatch; MERGE otherwise. Cost: a snapshot per read-back (memory + copy) or the generation check alone (cheap) for re-purpose; count the snapshot cost.
- P4b/P6: (b) an upload to a range whose last-GPU-writer fence is not retired must WAIT (or refuse) before writing the card side; equivalently the declared-landing record gates the retry/re-send dirty path through `wait_for_other_writers`. Invariant: PB-7/SY-3 (the GPU write lands before an upload overwrites it). WAIT/REFUSE. Interim (before order 2): the per-frame settle (coarser, I_Lim); replaced by the per-range fence when order 2 lands.
- P5: CONSUME REPLAN_ASK (re-ask before the re-plan, the built `max/replan-fix`); the land-time re-ask (c) is the backstop. Invariant: CP-A25 duty. REBASE (re-ask, re-plan).
- P7 refused card-fill: the same (a)+(b)+(c) as P1/P2/P4b, applied to the card-fill inside the host region (no view, no watch): the declaration record + generation + fence are the authorities, since there is no watch. Invariant: LD-A16 on the refused piece. REFUSE/WAIT.
- P8: not duplicated. The fix is the LANDING-side guard that `merge_under_writes` (refresh-side) does not provide.
- P9: the prompt copy's source bytes get the P1 fix (GPU-RO leave + CAS landing); its ORDERING is gated by the prompt gear fence via the shared AllocRecord's FenceRef (sec 5), so a later main-list upload/retry to the same range waits on `l0_prompt_completed`, not FINISHED. REFUSE/WAIT on the prompt fence.

THE STORE MOMENT for every CPU-side landing/upload that writes title memory (P1, P2, P3 after its snapshot merge, P7 refused card-fill) is the per-dword CAS of sec 4.1, not the plain compare-then-store. The re-ask (c) narrows the window and names the written sub-ranges to skip; the CAS closes the [read, store] window for value-changing guest stores at the actual store. The GPU side (b) is a WAIT (correctly ordered, fence/landing edges); the atomicity gap was the CPU-side store only. P3's bulk `copy_mapped`/whole write (texback.rs:481/432) is NOT a merge today; its fix routes the tiled result through the same CAS merge against a submit-time snapshot baseline (K3), so the store moment is atomic there too.

Why REFUSE/REBASE over timing: a fence wait alone (b) still races if the source epoch is stale (the upload carries old bytes even after the wait); a generation alone (a) misses in-place writes; a byte-compare alone (c) is PB-13-blind to GPU writes. The three together establish "newer" at the write moment, which is the only point that can refuse the actual store.

WITHDRAWN OVERCLAIM (L-P1-1): the former sentence "The three together CLOSE THE WINDOW at the write moment" is WITHDRAWN as stated. The piece-level re-ask (c) NARROWS the ~1-frame [refresh, land] window to the merge-duration window; it does NOT close it, because `safecopy::merge` is compare-then-store and a guest store between the re-ask and the per-dword store still loses bytes (the concrete interleaving the refute gave: re-ask says "no write since E"; merge begins; title stores T2; merge reads T2, now=T1 stale, T2 != T1 -> stores T1 over T2). The closure requires the atomic store specified next. The write moment is still the only point that can refuse the actual store; "close the window" is qualified to the mechanism actually specified (CAS), with its residual labelled.

### 4.1 The store-moment atomicity (L-P1-1 smallest fix): per-dword CAS against `held`

Mechanism (I_Lim; a different implementation closes the [read, store] window; NOT H_Lim, PB-13 is unrelated here, the watch DOES see CPU stores, the gap is atomicity not visibility):
- Replace the compare-then-store with a per-dword COMPARE-AND-SWAP against the refresh baseline `held`: store `now` (the card dword) into the title dword ONLY IF the title dword still equals `held` (the value at the last refresh). If the title wrote anything newer (title != held), the CAS FAILS -> REFUSE that dword (leave the guest's newer value), count `refused_bytes`.
- BOTH legs change: the AVX2 block leg (`victory_safe_merge`, safecopy.rs:78-137, currently `vmovdqu` read + `vpblendvb` + `vpmaskmovd`/`vmovdqu` store) becomes a new `victory_safe_merge_cas` routine doing `lock cmpxchg` per changed dword (expected = held dword, desired = now dword); the Rust sub-dword leg (safecopy.rs:187-207) becomes a CAS too. The old asm stays for OFF = byte-identical; the CAS routine is selected only under the fix switch.
- Title == now case: if the title dword already equals `now` (the card value already present, or the guest wrote the same value), nothing to store; treat as success-no-store and advance `held`. This keeps the legitimate-landing positive control (MF5) passing.
- `held` update rule (CRITICAL, keeps the refusal stable): `held` advances to `now` ONLY on a successful store (or title==now), or via a refresh (title->held copy). On a CAS FAILURE, `held` STAYS at the refresh baseline; it is NOT rebased to the observed title value. Rebasing held to the guest's newer T2 would let a LATER landing of the same stale card T1 CAS expected=T2 succeed and store T1 over T2 (the lost write re-appearing on the next landing). Keeping held at the baseline makes every future attempt to land the same stale card bytes fail CAS against the newer title value, until a new refresh re-reads title (T2) into held and advances the epoch. This is the precise "the card changed it AND the title has not written since the refresh" rule.
- The `take` fallback (title memory unreadable/unwritable, held takes now if take) is OUR own memory, no guest race there; unchanged.
- Cost: a locked compare-exchange per CHANGED dword (the merge already stores only changed dwords, sparse) vs the masked SIMD store. Contention is low (a guest store to the same dword during the merge is the rare race). Counted (K2), GUESS until measured; not assumed free.

RESIDUAL, LABELLED (honest, not an overclaim): CAS-against-held closes the [read, store] window for any guest store that leaves a DIFFERENT value. A guest store that writes and then REVERTS the dword to the EXACT `held` baseline value between the re-ask and the CAS is undetectable by value comparison (the CAS expected=held succeeds, storing the stale card value over the reverted guest value). This is PB-18's own write-and-revert limit ("comparing the bytes twice is not enough: a write and a write-back of the same value between the reads is missed"). Class U_Lim: the in-game rate is UNMEASURED; injection A3 (sec 6) proves the mechanism is real and counts it. The piece-level journal re-ask (c) catches a revert that happened BEFORE the re-ask (the journal records the write even if the value reverted); only a revert AFTER the re-ask and BEFORE the CAS survives. FULL closure of that residual needs the held-out-range alternative: write-protect the landed range so guest stores FAULT and BLOCK until the landing releases (the guard/fault path, watch.rs came_back 6833), at a counted cost (I_Lim; the fault handler journals and re-applies, so the blocking must hold the guest out across the compare+store, not just journal). The design adopts CAS as the smallest fix and STATES the revert residual + the held-out alternative; it does NOT claim the window is fully closed by CAS alone.

Must-fail MF9 `contract_late_cas_during_merge` (sec 7, injection A2): a concurrent thread stores T2 into the piece DURING the merge (after the re-ask, before the per-dword store). Compare-then-store MUST FAIL (T1 over T2); CAS passes (title keeps T2). Must-pass counterpart MF5 (a real shader write, title==held, still lands). MF10 `contract_late_revert_residual_counted` (injection A3): a store-and-revert-to-held during the merge is COUNTED (the residual is real); CAS alone does not refuse it (honest), the held-out alternative does. This is the positive counterpart that proves the window is closed for value-changing stores, not just narrowed, and that the residual is named not hidden.

---

## 5. INTERACTION with the two other orders in flight (consume, do not duplicate)

Order 1 (VERSION THE BACKING ALLOCATIONS) and order 2 (TRACK THE LAST GPU WRITER AND FENCE PER ALLOCATION) share a per-allocation record (board 2879, designer cd68d112, ALLOC-VERSION-WAIT-DESIGN-1.md, not yet on disk at this writing). This design CONSUMES that record; it does not build a parallel one.

The interface this fix consumes is the CO-OWNED AllocRecord v1 below. The former three-field
consumed record `{generation, last_gpu_writer, writer_range}` is WITHDRAWN (X-1): it lacked the
CPU landing edge its own ordering rule requires ("the landing orders itself after the last GPU
writer's LANDING"), so a waiter resolving only `last_gpu_writer` (a fence) would proceed after
the GPU fence but BEFORE the CPU landing, reading pre-merge title bytes (the PB-7 must-fail).
The four-field shape carries both edges. This block is VERBATIM-IDENTICAL to
ALLOC-VERSION-WAIT-DESIGN-1.md sec 5.2; any change edits BOTH or it drifts.

<!-- BEGIN SHARED-RECORD v1 (verbatim-identical in ALLOC-VERSION-WAIT-DESIGN-1.md sec 5.2
     and LATE-UPLOAD-RACE-DESIGN-1.md sec 5; any change edits BOTH or it drifts) -->

One entry per BACKING ALLOCATION. Key (MANDATED, per-backing, NOT per-copy):
`(section_identity, generation, page_offset)` [PB-1; page_offset = the 64 KiB page within the
section]. The former "or by shadow id + gen" alternative is WITHDRAWN (X-2 / A-P2-3): it is
per-COPY and would NOT unify two host copies aliasing one backing, missing the cross-copy
hazard order 2 exists to catch. The same-copy exclusion survives as a per-refresh FILTER, not
as the key (below).

```
AllocRecord {
  generation: u64,                        // ORDER 1 owns: PB-4; bumped on destroy/recreate/unmap/remap/page-replace (R1-R8,R10), NOT on protection/commit/coalesce (R9)
  last_writer_flight: Option<FlightRef>,  // ORDER 2 owns: latest flight that DECLARED a GPU write to this backing (card-home OR placed); FlightRef = (flight id, writer kind)
  writer_fence: FenceRef,                 // GPU edge: FenceRef = (fence_id, value); fence_id names the submission fence (FINISHED, host.rs:766) OR the prompt gear fence (l0_prompt_completed, host/send.rs:403/407) for a P9 prompt flight
  writer_landing: LandingMark,            // CPU edge: Relay(mark) for a card-home writer (line.landed_items >= mark, host.rs:4846/7155/10650); InPlaceAtFence for a PLACED writer (the shader store is in title memory at execution, so the CPU edge coincides with the GPU fence; no relay landing)
}
```

This is the FOUR-FIELD shape the brief orders (X-1): it carries the CPU landing edge
(`writer_landing`) the three-field consumed record lacked, so a waiter can never proceed after
the GPU fence but before the CPU landing it needs (the PB-7 must-fail). `writer_range` is NOT a
fifth field: the writer's declared ranges live in the flight's declaration (`flight.back` /
`CopyWrites.ranges`, built by `declared_writes` host.rs:8857 from `Step::GpuWrite`). A waiter
intersects those ranges with the refresh span and applies the SAME-COPY PER-REFRESH FILTER
(`under_others` host.rs:5340; own-range subtraction 5360-5374): a refresh of copy A skips A's
OWN declared ranges but waits on ANOTHER copy's write to the same backing. That is what makes
the per-backing key unify aliases (X-2) without over-waiting on a copy's own writer (A-P2-3).

Resolution (ALLOC sec 5.3): a refresh that READS TITLE MEMORY needs the CPU edge (LD-A1); a
card-served refresh needs the GPU edge. Card-home writer: GPU edge = `FINISHED >=
writer_fence.value` (fence_id = submission); CPU edge = `line.landed_items >=
writer_landing.mark`. PLACED writer: the write is in title memory at execution, so BOTH edges
resolve at the writer's fence (submission FINISHED or prompt gear fence per fence_id). P9
prompt flight: fence_id is the prompt gear fence, NOT the submission FINISHED; resolving only
FINISHED would proceed before the prompt copy executed (the P9 must-fail, ALLOC T15 / LATE MF12).

Invalidation (X-3, CONFIRMED CORRECT by the refute, KEPT, not redesigned): a remap that bumps
`generation` MUST retire the writer entry atomically under the mapping lock with the gen++
(ALLOC sec 7). The pre-remap borrower (PB-8, ALLOC sec 3.4) keeps its OLD record and OLD backing to its
fence; a NEW lookup sees the new gen. The late-upload fix relies on this invalidation; it does
not re-implement it.

Population (A-P1-2 / L-P1-2, CORRECTED): the GPU-write declaration that feeds the wait is
`gpu_writes` (shadow.rs:6314) -> `defer_gpu_write` (host.rs:13677) -> `Step::GpuWrite` ->
`declared_writes` (host.rs:8857) -> `flight.back`. `Shadow::writing` (shadow.rs:6581) is the
REFRESH-side pending/snapshot book, a DIFFERENT book, and it ALSO early-returns for placed
copies (6582). `gpu_writes` RETURNS EARLY for a placed copy (6320-6323; the committed comment
says the aliasing copy "is not told: the card's writes are not seen by write watching"). So
NEITHER book populates placed-copy GPU writes today. The former cite "writing/gpu_writes ->
pending/flights.declare, shadow.rs:6581-6603" is WITHDRAWN as the population source (wrong
book, and blind to placed). A NEW placed-copy declaration path is required (ALLOC sec 5.2b). Until
it is built, the record and the interim settle cover NON-PLACED CARD-HOME writers ONLY;
placed-copy writers are counted separately and are NOT gated. This is exactly the mechanism
PB-13 forces for the writes it CAN declare: a GPU DMA write sets no CPU dirty bit (MEASURED,
card canary, the only H_Lim), so the watch cannot see it; the declaration is the record. The
declaration is I_Lim bookkeeping (our choice), NOT a way around the H_Lim watch floor.

<!-- END SHARED-RECORD v1 -->

How THIS fix consumes the record:
- The landing/upload reads `generation` at the write moment and REFUSES on mismatch with the
  generation its source epoch was captured under (PB-4 stale-home).
- The upload reads `last_writer_flight`/`writer_fence` for its range and WAITS/refuses if that
  fence is not retired (PB-7/SY-3); the landing orders itself after the last GPU writer's CPU
  edge (`writer_landing`) for the same range. For a card-home writer that is the relay landing
  mark; for a PLACED writer it is the fence (InPlaceAtFence); for a P9 prompt writer it is the
  prompt gear fence. The four-field record is what makes "after the last GPU writer's LANDING"
  expressible (X-1), so the upload can never proceed after the GPU fence but before the CPU
  landing (MF13, the PB-7 must-fail).
- The cross-copy aliasing case (two copies over one backing) is unified by the per-backing key
  (X-2, MF11/T17); the same-copy per-refresh filter keeps a copy from waiting on itself.

If this fix must land BEFORE orders 1+2 (correctness first, the user's order), the minimal interim version check it needs, WITH ITS SCOPE LIMIT STATED (X-4 / L-P1-2; the former claim that the interim gates all in-air writers is WITHDRAWN):
- (i) a per-copy generation counter on `Shadow` (the copy already has an `id`), bumped by the remap/free path (`texback` ticket already does this for read-backs; extend it to the landing/upload paths). This is the interim (a), I_Lim, replaced by the per-backing record when order 1 lands. SCOPE LIMIT: a per-COPY gen does NOT unify two copies aliasing one backing (X-2); the interim generation check catches a same-copy remap/re-purpose, NOT the cross-copy alias hazard. The cross-copy case is covered only by the final per-backing key (MF11/T17).
- (ii) the DECLARED-LANDING RECORD as the interim last-GPU-writer authority: `flight.back` ranges + the line order (`host.rs:10522` relay_land lands flights in line order). An upload to a range a still-in-air flight declared waits for that flight's landing via the existing `wait_for_other_writers` (`host.rs:11415`), EXTENDED to gate the retry/re-send dirty path (P4b) and the re-plan send (P5). This is the interim (b), a coarser per-frame settle (I_Lim), replaced by the per-range fence when order 2 lands. SCOPE LIMIT (L-P1-2, the blind spot it inherits): `flight.back` is built from `gpu_writes` (shadow.rs:6314), which RETURNS EARLY for placed copies (6320). So the interim settle gates NON-PLACED CARD-HOME writers ONLY; a PLACED copy's in-air GPU write to a shared backing is NOT in `flight.back` and is NOT gated (MF11/T12). Do NOT claim the interim nails the whole race. The honest prize of the per-range scoping (how much of the MEASURED 7.0 ms settle is unrelated-writer wait) is UNKNOWN until order 2 counts it (board 2880); this fix does not claim it.
- (iii) the land-time watch re-ask (c) is independent of orders 1+2 and can land first; it is the CPU-write authority and needs no new record beyond the submission's asking number (already in the journal, `watch.rs` note_found). The ATOMIC store (sec 4.1 CAS) is also independent of orders 1+2 and can land first; it is the CPU-side store-moment closure. The re-ask narrows, the CAS closes the [read, store] window for value-changing stores; the revert residual (U_Lim) is counted (A3).
- MIGRATION (X-4): the interim per-copy gen maps to the final per-backing gen by RE-KEYING the record from shadow id to (section,gen,offset) when order 1 lands; the interim `flight.back` settle is replaced by the per-backing AllocRecord wait + the NEW placed-copy declaration (ALLOC sec 5.2b) when order 2 lands. Until BOTH land, the fix's P4b/P6 ordering covers non-placed card-home writers only, and placed-copy writers are counted separately (sec 6), NOT gated. The CAS store-moment (sec 4.1) and the GPU-RO leave (P1) and the generation refuse on the interim per-copy gen DO land first and are not blocked on orders 1+2.

Co-owned ledger: the region states (UNLEARNED / BOOK-LIVE / SHADOW / LEARNED / REGRESSED) from the ring-route and instruction-book designs are consumed verbatim; a region graduated by direct-read substitution has no landing (P7 placed), so this fix's counters read 0 there by construction, and the refused-piece card-fill is a REGRESSED-capable region this fix guards. No parallel state set.

---

## 6. THE COUNT-ONLY STAGE (measure how often the race occurs today; default off, byte-identical)

Switch `VICTORY_LATE_UPLOAD_COUNT` (launch, default off = byte-identical: the counters sit AHEAD of the existing store, compute a predicate, and change no byte). One count launch answers "how often, per path, per region".

At each write moment, BEFORE the store, compute and count (no behaviour change):
- `late_cpu`: bytes where the title wrote since the source epoch. Method (CARRIED CORRECTION, STEP1-COUNT-BY-BLOCK-DESIGN-1 rev 3, B-P0-1 / RECHECK F1; the former "re-ask the write watch over the piece at land time (`watch::writes` with the standing asking)" is WITHDRAWN, it RESETS on the uncovered path): use the no-RESETTING `writes_peek` (STEP1 2.10). Tier-1 answers from the journal purely when covered (extending the existing `asked` reader, watch.rs:1891, all three paths: ahead :1896, owned :1903/:1910, guarded && published :1937). Tier-2 for an UNCOVERED write-watched piece runs ONE GetWriteWatch flags=0 walk (NON-resetting, no journal note, no asking advance), coalesced per reservation per frame; late_cpu = the flags=0 dirty pages ∩ piece range that are POST-CAPTURE by the EPOCH COMPARISON (a dirty page whose journal asking number <= the flight's capture epoch, or absent from the journal, is a post-capture store; a page re-asked by a later production refresh was copied and is not dirty). The shorthand "dirty minus the submit-time journal" misses a page written BOTH pre- and post-submit, so the epoch comparison is the precise rule (STEP1 2.10). The journal answer is the SUBMIT-TIME set (answer_ahead :353 / note_found :369); a raw post-submit pre-land title store is in the kernel bit state ONLY (it does not fault), and `ask_ahead_done` (:1478) clears j.ahead unless kept, so a pure no-kernel peek is BLIND to it in BOTH coverage states. The flags=0 walk SEES it without consuming it (RESET is the only state-changing flag), restoring the measurement. U_Lim until the injected control `writes_peek_sees_post_submit_pre_land_store` witnesses a concurrent late store on this driver; if it FAILS, fall back to journal-visible late_cpu only and print the raw-store population n/a (never 0), with would_overwrite carried by the byte-canary / CAS refused_bytes. Per path: land_card / card_merge_relay / card_merge / texback land_with / retry-send / replan-send. Per region: copy id + allocation.
- `late_gpu`: bytes where a newer GPU write is already present. Method: the DECLARED-LANDING RECORD (a later flight declared the range and landed, or the AllocRecord `writer_fence` is newer than the source epoch). PB-13: the watch reads 0 for these, so the counter uses the declaration record, NOT the watch. This is the counter that proves the GPU side is not blind. SCOPE (L-P1-2): it sees NON-PLACED card-home writers only (flight.back); placed-copy writers are counted by `placed_writer_ungated` (sec 6), not here.
- `generation_mismatch`: landings/uploads whose backing generation changed since capture (interim per-copy counter).
- `would_overwrite_bytes`: the bytes today's merge/overwrite would put over a newer value (the actual lost-write size), per path per region. For P1 this should reproduce the MEASURED 0.02-0.06 MB/frame on the GPU-RO ring; that agreement is the counter's calibration.
- `normal_landing`: the positive-control tally (a real shader write, title==held, card!=held) that MUST increment on a known-merging piece.
- When the fix is on (a later arm): `refused_bytes`, `rebased_sources`, `waited_fences`.

Positive control proving the counter is LIVE: a synthetic piece with held != card and title == held (a genuine shader write) must count `normal_landing` > 0 and `late_cpu` == 0. If the counter reads 0 on a known-merging piece, it is dead (the CONDUCTOR's "would the test pass if the claim were false").

INJECTED late-write control proving the detector can SEE the race (a zero without an injected case proves nothing):
- Injection A (CPU): inject a title store V2 into a piece AFTER the refresh epoch and BEFORE the land, with the card holding V1 (an L0 live copy, or a shader write). The counter MUST report `late_cpu` > 0 and `would_overwrite_bytes` > 0 for that piece. Run as a unit/card test through the `Shadow::unbacked_kind(card=true)` + `L0Dma{allow_uav:true}` seam (the RING-PUTBACK-1 must-fail setup), with a thread-local switch seam (launch_var! is a process static).
- Injection B (GPU): inject a later flight's DECLARED write to a range before an earlier flight's upload to it. The counter MUST report `late_gpu` > 0 via the declaration record WHILE the watch tally reads 0 (PB-13). This proves the GPU-side detector is live and does not rely on the watch.
- Injection C (generation): bump the per-copy generation between capture and land; the counter MUST report `generation_mismatch` > 0.
- Injection A2 (DURING-MERGE, L-P1-1b; the atomicity control MF1 lacks): a concurrent thread stores T2 into the piece WHILE `land_card` / `safecopy::merge` runs (AFTER the piece-level re-ask, BEFORE the per-dword store). With the plain compare-then-store this MUST FAIL (T1 stored over T2, the lost write); with the sec 4.1 CAS it passes (title keeps T2, `refused_bytes` > 0). This is the positive counterpart that proves the [read, store] window is CLOSED for value-changing stores, not just narrowed. MF1 (injection A) injects BEFORE the merge and is caught by the re-ask, so MF1 PASSES even with the non-atomic merge; A2 is the control that distinguishes CAS from compare-then-store. Run through the same seam, with the injecting thread synchronized to land between the re-ask and the store (a barrier/hook in the test harness, not a live guest write).
- Injection A3 (STORE-AND-REVERT residual, sec 4.1): a concurrent thread writes T2 then REVERTS the dword to the exact `held` baseline T0 between the re-ask and the CAS. The CAS expected=T0 succeeds and stores the stale card T1 over the reverted T0: the residual is REAL and MUST be counted (`revert_residual` > 0). CAS alone does NOT refuse it (honest, U_Lim); the held-out-range alternative (write-protect, guest store faults and blocks) does. This control proves the residual is named and measured, not hidden by an overclaim. MF10.

P9 and placed-copy counters (L-P2-1 / L-P1-2, counted SEPARATELY so the tallies do not undercount):
- `prompt_early_send`: per frame, prompt flights sent (host/send.rs:909-920), their runs/bytes, and how many later main-list uploads/retries target a range a prompt flight declared (the P9 ordering hazard). The prompt fence is the gear fence, not FINISHED; the counter resolves it via `l0_prompt_completed`. In-game rate UNKNOWN (U_Lim).
- `placed_writer_ungated`: per frame, placed-copy GPU writes declared (observed read-only at the gpu_writes early return, shadow.rs:6320) to a backing that ANOTHER non-placed copy refreshes/uploads, which `flight.back` does NOT carry. This is the cross-copy alias hazard the interim does not gate (L-P1-2); counted so the rate is known before the placed declaration path (ALLOC sec 5.2b) is built. The interim settle's `late_gpu`/wait tallies cover non-placed card-home writers only; this counter names the rest.

CARRIED CORRECTION (STEP1-COUNT-BY-BLOCK-DESIGN-1 rev 3, B-P0-1 / RECHECK F1): the former claim "the count stage is byte-identical off and on (it only counts)" is WITHDRAWN as written. It is FALSE for the ON arm if the re-ask uses `watch::writes`: on the UNCOVERED path (ahead released by `ask_ahead_done`, watch.rs:1478) that falls through to kernel_written (:1971) -> GetWriteWatch with WRITE_WATCH_FLAG_RESET=1 (:720/:734), a STATE-CHANGING call that resets the write-tracking bits, so the next refresh can copy FEWER bytes (the count arm adds the exact hazard it measures). The count stage is byte-identical off and on ONLY with the no-RESETTING `writes_peek` (sec 6 late_cpu method above, STEP1 2.10): tier-1 pure journal, tier-2 a flags=0 NON-resetting walk (no journal note, no asking advance), so no bit is consumed and the next refresh is unchanged. The block is enforced by `block_count_observer_no_resetting_call` wired to the REAL re-ask sites (land_card shadow.rs:8984 / card_merge_relay :8810 / card_merge :8745): a RESETTING GetWriteWatch call in the count arm FAILS the test and cannot join. The FIX arm (refuse/rebase + CAS) is a separate later stage after the count + refute. The injected controls run in the test harness, not in the game run; a game zero is trusted only after the injected case fired, and the positive control injects the ACTUAL post-submit pre-land race (`writes_peek_sees_post_submit_pre_land_store`), not a journal-known write. COUNT OVERHEAD (A-P2-4 / L-P2-3, BOUNDED): the former "the ON arm adds a watch re-ask per landed piece ... per-piece re-ask adds" had NO bound (each uncovered resetting call is 30-70 us whatever the range, code comment watch.rs:867-870; at ~1000 landed pieces a frame that is 30-70 ms, destroying a measured run). REPLACED: the flags=0 walk is COALESCED to one walk per reservation per frame (the ask_by_res shape), so the cost is bounded by the tracked-reservation count (a handful at the shop), not the piece count, well under the 0.5 ms per-arm budget; the per-arm self-cost row prints the walk count and ms. Plus the placed/prompt observations: CPU overhead, stated not hidden. "Byte-identical" is about output BYTES, not timing; do NOT claim a perf win from the count arm (sec 10).

---

## 7. MUST-FAIL CONTROLS (each has a case that MUST fail the old code)

- MF1 (injected late CPU write caught and not overwritten): injection A. With the fix ON, the landing/upload must NOT overwrite (title keeps V2), `refused_bytes` > 0. With the fix OFF, it overwrites (title becomes V1) = the control that MUST FAIL the old code. Asserts both legs.
- MF2 (injected late GPU write caught, PB-13-blind watch): injection B. `late_gpu` > 0 from the declaration record while the watch tally == 0. A detector that relied on the watch would read 0 and FAIL this control. Names what sees it: the declared-landing record / AllocRecord `writer_fence`, not the watch. (Non-placed card-home writer; the placed-copy case is MF11.)
- MF3 (switch off byte-identical): with `VICTORY_LATE_UPLOAD_COUNT` off (and the fix off), a landing that overwrites produces byte-identical output to today. Assert the merged output equals the old `safecopy::merge` / `merge_piece` / texback output over a corpus of pieces (including the P1 V1-over-V2 case). The count-only stage changes no byte.
- MF4 (generation mismatch refuses): injection C. The landing writes 0; the new backing is untouched. A landing that ignored the generation would write stale bytes and FAIL.
- MF5 (positive control, a real shader write still lands): held != card, title == held -> the fix lands it (does not refuse a legitimate landing). A fix that refused everything would FAIL this.
- MF6 (GPU-RO lands 0; WC and GPU-writable still land; protection flip): a GPU-RO piece lands 0 (GPU_RO_LEAVES consumed); a WC piece and a GPU-writable piece with a real shader write still land (MEM-A26 not broken); a piece whose class flipped RW->GPU_RO between layout and land STILL lands the shader write (carry the declare-time decision, README row 24 / RING-PUTBACK refute A P1-1). A land-time fresh class read would drop the flip case and FAIL.
- MF7 (re-plan re-ask backstop): a title write between asking A0 and the re-plan is caught (`late_cpu` > 0 with REPLAN_ASK off via the land-time re-ask; with REPLAN_ASK on the re-plan re-asks). A re-plan that shipped A0 bytes uncaught would FAIL.
- MF8 (retry-send waits for the in-air writer): an upload to a range a still-in-air flight declared waits for that flight's landing; no upload over an un-landed GPU write. A retry that bypassed `wait_for_other_writers` would overwrite G1 and FAIL. SCOPE (L-P1-2): MF8 covers a NON-PLACED card-home writer (in `flight.back`); a placed-copy writer is MF11.

NEW for the refute (each answers a named finding; must-pass counterpart stated):
- MF9 `contract_late_cas_during_merge` (L-P1-1 / L-P1-1b, injection A2): a concurrent thread stores T2 into the piece DURING the merge (after the re-ask, before the per-dword store). The plain compare-then-store MUST FAIL (T1 over T2, lost write); the sec 4.1 CAS passes (title keeps T2, `refused_bytes` > 0). Counterpart MF5: a real shader write (title==held, card!=held) still lands. This is the atomicity control MF1 is NOT (MF1 injects BEFORE the merge and passes even with the non-atomic store).
- MF10 `contract_late_revert_residual_counted` (sec 4.1 residual, injection A3): a store-and-revert-to-held during the merge is COUNTED (`revert_residual` > 0); CAS alone does not refuse it (honest U_Lim), the held-out-range alternative does. Counterpart: a value-CHANGING during-merge store IS refused by CAS (MF9). Proves the residual is named and measured, not hidden.
- MF11 `contract_pb13_placed_copy_writer_declared` (L-P1-2 / A-P1-2 / X-2, = ALLOC T12/T17): a PLACED copy P's in-air GPU write to backing K, and a non-placed copy B aliasing K refreshed/uploaded by a later submission. TODAY the interim settle does NOT gate B (gpu_writes early return 6320, P's write not in flight.back) -> MUST FAIL (B reads pre-F bytes / uploads over F). With the placed declaration + per-backing key, B waits on P's fence -> passes. Counterpart MF2/MF8: a non-placed card-home writer is already gated. Also the two-copies-aliasing-one-backing key test (X-2): a per-copy key misses the cross-copy write; the per-backing key + same-copy filter passes both legs.
- MF12 `contract_p9_prompt_fence_ordering` (L-P2-1, = ALLOC T15): a prompt flight (host/send.rs:365-414) declares a write to range R on its OWN gear fence; a later main-list retry upload to R must wait on `l0_prompt_completed`, NOT the submission FINISHED. MUST FAIL if the waiter resolves only FINISHED and proceeds before the prompt copy executed. Counterpart: a submission-fence writer resolves on FINISHED correctly.
- MF13 `contract_pb07_four_field_cpu_edge` (X-1, = ALLOC T11): a card-home writer's GPU fence is retired but its CPU landing is NOT. A landing/upload that reads title memory MUST NOT proceed after the fence alone. MUST FAIL with the three-field consumed record (no writer_landing): the waiter resolves only the fence and reads pre-merge bytes (the PB-7 must-fail). Counterpart: the four-field record holds until the CPU edge; a card-served read (GPU edge only) correctly proceeds at the fence.

Every control has a named failing test and a must-pass counterpart; the injected cases are synthetic (a separate canary arm), never a live guest write in the count run. MF1 stays (it catches the bulk pre-land [refresh, land] window) but is explicitly NOT the atomicity control; MF9 is.

---

## 8. THE PICTURE GOALS (HARD acceptance: SKINNING FACES and RT FLICKER)

Which of the two the late-upload race could plausibly produce, and what distinguishes it from premature completion:
- SKINNING FACES: PLAUSIBLE via P3 (a texture read-back lands stale GPU bytes over newer streaming/title data, README row 15 stale baked skins) or P1/P2 (a landing puts old skinning-output bytes over a newer title write). The stretch/face symptom was attributed to a late copy-back landing into title memory (PROJECT.md open problem 3, the board's stretch attribution: counter L does NOT follow it, so it is the landing, not the resend route). NOT proven that this race causes the current face goal; it is a candidate.
- RT FLICKER: PLAUSIBLE via P3 (render-target read-back overwrite) or P2 (a shader RT write vs a newer title write), or the class skip leaving RT bytes on the card (README row 16, MEM-A26, which this fix does NOT take). NOT proven.
- The DISTINGUISHING observation (write-too-late vs read-too-early):
  - If the artifact is a landing/upload putting OLD bytes over a NEWER write (P1/P2/P3/P4b/P6), the late-upload counter (`late_cpu` / `late_gpu` / `would_overwrite_bytes`) is NON-ZERO on the affected region at the artifact frame, and the refuse fix removes it.
  - If the artifact is the title reusing a region before the card read it (premature done, README row 31, `throttle.rs:623`), the late-upload counter is ZERO on that region (there is no late write; the hazard is the early read), and the ladder/epoch counters (DONE_LADDER, PACE_COUNT, the card canary) are NON-ZERO.
  - So run BOTH counter sets and read the artifact frame's region. The road artifact is OPEN and UNATTRIBUTED: do NOT claim the late-upload race causes it without this evidence. The road save + coords now exist (ROAD-TEST-KIT-1: spot (-2292,-5547,3,0), clock 12, on foot, 256 lists; save data-9376, stable road-era backup data-9376-backup-ringhost), so it is testable.

Judgement plan picture rows (pass/fail, not optional notes; a perf win regressing either is not a win):
- SKINNING FACES: pass = no stale-skin / stretched-face frame at the observed spots; fail = any. Observed at the SHOP spot (NPCs present) and the ROAD spot (on foot). Where the scene does not show faces, state "not visible" explicitly (board 2880).
- RT FLICKER: pass = no RT lighting/reflection flicker; fail = any. Observed at both spots where RT is active; else "not visible".
- Both rows recorded for EVERY arm (off / count / fix), at both spots, with the recorder on (eye runs autonomous, mark KEEP, never prune).

---

## 9. KILL SEQUENCES (smallest fix, classified; never declare impossibility)

- K1 (P1 GPU-RO put-back): CONSUME GPU_RO_LEAVES (declare GPU-RO left at layout, no fetch/land, carry the decision, land-time recheck for the flip). Smallest fix: port the declare-time leave + the land-time recheck into this baseline. I_Lim (the fix is built on max/substrate-wire, not present here; a different implementation already does it). Not a wall.
- K2 (P1/P2/P5 newer CPU write): land-time watch re-ask (narrows the window, names written sub-ranges to skip) + the per-dword CAS against `held` at the store moment (sec 4.1, closes the [read, store] window for value-changing stores). I_Lim. Cost: one extra ask per landed piece (the ask is ~2 ms/frame total today) + a locked compare-exchange per changed dword (count the ms; GUESS until measured). RESIDUAL: a store-and-revert-to-held between re-ask and CAS survives (U_Lim, counted A3/MF10); full closure needs the held-out range (write-protect, guest store faults and blocks; I_Lim, counted cost). The former "re-ask closes the window" is WITHDRAWN (L-P1-1).
- K3 (P3 texture read-back): generation check (cheap) for re-purpose; submit-time snapshot + merge for the same-allocation newer write. I_Lim. Cost: a snapshot per read-back (memory + copy), counted; the generation check alone is near-free.
- K4 (P4b/P6 upload over newer GPU data): last-GPU-writer fence wait (order 2) or the interim declared-landing settle extended to the retry/re-send path. I_Lim (interim coarser per-frame settle); the per-range scoping prize is U_Lim (UNKNOWN fraction of the 7.0 ms). SCOPE (L-P1-2): the interim settle gates NON-PLACED card-home writers only (gpu_writes early return 6320); a placed-copy writer needs the NEW declaration path (K8). The wait resolves the CPU edge (writer_landing) for a title-memory read, the GPU edge for a card-served read, and the PROMPT gear fence for a P9 prompt writer (K9), never FINISHED alone.
- K5 (remap stale placed resource): generation match (order 1). I_Lim.
- K6 (PB-13 GPU-write detection floor): the write watch CANNOT see a GPU DMA write (MEASURED, card: GPU write names 0). H_Lim, the ONLY one. The design does NOT declare this a dead end: it routes around it with the DECLARED-LANDING RECORD (a CPU-side book of the GPU writes we ourselves issued, complete for our landings) and the fence. Tracking GPU writes by declaration is I_Lim (our bookkeeping), not H_Lim; only the watch mechanism is H_Lim.
- K7 (P7 refused card-fill, no view/no watch): the declaration record + generation + fence are the authorities (there is no watch to re-ask). I_Lim. The narrow GPU_RO_LEAVES class gate is widened to the general title-wins merge for refused pieces (RING-ROUTE-REFUTE-A P0-2 adopted); the store moment is the CAS merge (sec 4.1).
- K8 (placed-copy GPU write not declared, L-P1-2 / A-P1-2): the NEW placed-copy declaration path (ALLOC sec 5.2b) records the placed flight + range into the per-backing AllocRecord (writer kind = placed, writer_landing = InPlaceAtFence) before the gpu_writes early return (shadow.rs:6320), so an aliasing copy's refresh/upload waits on it. I_Lim (our bookkeeping; gpu_writes could declare placed writes at a cost). NOT H_Lim: PB-13 is the watch floor, the declaration is the route around it, and that route is incomplete for placed copies today. Must-fail MF11. Rides V1 / a dedicated declaration stage, NOT the count or the interim.
- K9 (P9 prompt early-send ordering, L-P2-1): the shared AllocRecord's writer_fence is a FenceRef (fence_id, value); a prompt writer resolves on the gear fence (l0_prompt_completed, host/send.rs:403/407), not the submission FINISHED, so a later main-list upload/retry to the same range waits on the prompt fence. I_Lim / U_Lim (the in-game rate is unmeasured). Must-fail MF12. The prompt canary stall (host/send.rs:417-419) is observation, not the fix.

No path is declared impossible. Every kill is I_Lim or U_Lim except the PB-13 watch floor (H_Lim), which the design routes around. A refute's DO NOT BUILD is a cost/risk verdict (I_Lim), never an impossibility.

---

## 10. THE JUDGEMENT PLAN for MAX (one exe, one A/B, switch arms, matched draws)

- exe: this baseline (`build-l5-pb14` 8c2ad1e) + the count-only stage (`VICTORY_LATE_UPLOAD_COUNT`) + the consumed mechanisms (GPU_RO_LEAVES port, REPLAN_ASK) + the interim per-copy generation and the extended declared-landing settle, ALL default off (byte-identical old path).
- Arms (live ABAB in ONE launch, first phase all off):
  - A = OFF (today, byte-identical).
  - B = COUNT (`VICTORY_LATE_UPLOAD_COUNT=1`, no behaviour change): measure `late_cpu` / `late_gpu` / `generation_mismatch` / `would_overwrite_bytes` / `normal_landing` per path per region. This answers "how often the race occurs today".
  - C = FIX (a LATER stage, after the count + refute + independent review): refuse/rebase on. Not built until the count is read and the design survives its refute.
- The injected controls (MF1/MF2/MF4, injections A/B/C) run as unit/card tests BEFORE the game run; a game zero is trusted only after the injected case fired. The positive control (MF5) proves the counter live.
- Spot: SHOP (-2029.14,-5326.99,5.98,0) noon, 256 lists, save data-9376 (the canonical fps bar). Then ROAD (-2292,-5547,3,0) clock 12, on foot, 256 lists, save data-9376 / backup data-9376-backup-ringhost.
- Matched draws (ab.py fit), gameplay camera held; the noise floor ~0.4-1.2 ms (PERF-LAUNCH-1). The count overhead is UNKNOWN vs the baseline (PERF-LAUNCH-1 census ~15k calls/frame); state it, do not claim a perf win from the count arm.
- Counters that answer it: the per-path late-upload tallies (does P1 reproduce 0.02-0.06 MB/frame on the ring? is P2/P3/P4b/P6 non-zero?); the declaration-record `late_gpu` (is the GPU side ever newer? NON-PLACED card-home writers only, L-P1-2); `generation_mismatch`; `prompt_early_send` (P9, the gear-fence ordering hazard rate); `placed_writer_ungated` (the cross-copy placed writers the interim does NOT gate, L-P1-2); `revert_residual` (the CAS store-and-revert residual, sec 4.1, counted not refused). Read alongside DONE-LADDER / PACE_COUNT (the SEPARATE read-too-early ladder) to distinguish the mechanisms at the artifact frame. The count overhead is UNKNOWN vs the baseline; state it, do not claim a perf win from the count arm (A-P2-4 / L-P2-3).
- Picture observations (HARD): SKINNING FACES pass/fail and RT FLICKER pass/fail at BOTH spots, every arm, recorder on, mark KEEP. The road artifact is NOT attributed without the counter evidence (sec 8).
- Gates: independent review of the joined diff (not the author), MAX reads the diff before any run, tools/check.py NO NEW FAILURES (quote its line), the lock gated before a measured run (tools\lock wait-idle --gate 20). Agents never launch or wait on a run; MAX merges ONE exe and runs ONE A/B.

---

## 11. WHAT REMAINS UNKNOWN (honest)

- Whether P4b/P6 (an upload over an un-landed newer GPU write) actually fires in play: the ordering of the retry/re-send vs the writer's landing is U_Lim until counted. The settle wait is meant to prevent it; whether the retry dirty path bypasses it is not measured.
- The per-range scoping prize of order 2 (how much of the MEASURED 7.0 ms settle is unrelated-writer wait): UNKNOWN (board 2880). This fix does not claim it.
- Whether the road artifact is late-upload (write-too-late) or premature-completion (read-too-early): UNATTRIBUTED. Needs both counter sets at the road spot with the save now available.
- Whether SKINNING FACES / RT FLICKER are produced by this race: candidate (README rows 15/16, the stretch attribution), NOT proven. The judgement plan decides.
- The ms cost of the land-time watch re-ask per piece, of the per-dword CAS vs the masked SIMD store, of a per-read-back snapshot, and of the held-out-range alternative (write-protect + fault-block): count them (K2/K3, sec 4.1). GUESS until measured.
- Whether the residual [re-ask, CAS] STORE-AND-REVERT window fires in play (sec 4.1): U_Lim. Injection A3/MF10 proves the mechanism is real and counts it; the in-game rate is UNMEASURED. CAS closes the window for value-changing stores; the revert residual needs the held-out range for full closure (I_Lim, counted cost).
- The in-game rate of the P9 prompt early-send ordering hazard (`prompt_early_send`) and the placed-copy cross-copy staleness (`placed_writer_ungated`): UNKNOWN (U_Lim), counted separately; the interim does not gate placed writers (L-P1-2).
- The exact reservation shape and per-piece alias/unmap rates for the refused-piece card-fill (P7): inherited from the ring-route S1 UNKNOWNs; this fix guards the card-fill regardless.
- MEM-7 / SY-3 full finding text: cited as the contract set uses them; not re-read here. LD-A16 is a REF row (LD.md:34/196), NOT a guarantee; the no-lost-write duty is MEM-7/PB-12/CP-A14 (cite corrected, sec 1).
- Exa absent (MCP down): no web verification of driver/D3D12 behaviour; the offline spec mirror is the fallback. No claim here rests on a web source.

No code, build, run, network write, subagent or worktree edit was made. This is REVISION 2; the independent refute (ae2d20ee) is answered in sec 12, and a changed design is re-refuted (CONDUCTOR step 3 repeat) before the fix arm builds.

---

## 12. Answers to the refute (NEXT-VERSION-REFUTE-1, ae2d20ee; BUILD WITH CHANGES, no P0)

Every P1/P2/X-item mapped to its answer and named test. WITHDRAWN overclaims marked. The
co-owned record is sec 5 (SHARED-RECORD v1, identical in ALLOC-VERSION-WAIT-DESIGN-1.md sec 5.2).

| Finding | Answer (where) | Named failing test | Must-pass counterpart |
|---|---|---|---|
| L-P1-1 fix REFUSE but NOT atomic; "close the window" overclaim | sec 4 WITHDRAWN "close the window"; sec 4.1 per-dword CAS against held (both legs, new victory_safe_merge_cas, off byte-identical); held advances only on refresh/successful store, NOT rebased on CAS failure; residual store-and-revert labelled U_Lim, held-out-range alternative I_Lim | MF9 `contract_late_cas_during_merge` (compare-then-store loses T2 during merge) | MF5 real shader write still lands; CAS keeps T2 |
| L-P1-1b MF1 injects BEFORE merge, blind to residual | sec 6 injection A2 (DURING-MERGE); MF1 stays but is explicitly NOT the atomicity control | MF9 (A2 during-merge) distinguishes CAS from compare-then-store | MF1 catches the bulk pre-land window |
| L-P1-2 consumed record not populated for placed copies | sec 5 population CORRECTED (gpu_writes 6314 chain; writing 6581 wrong book; both skip placed 6320/6582); interim (ii) SCOPE LIMIT non-placed card-home only; sec 6 placed_writer_ungated counter; K8 NEW placed declaration (ALLOC sec 5.2b); former "interim gates all in-air writers" WITHDRAWN | MF11 `contract_pb13_placed_copy_writer_declared` (placed P write, alias B ungated today) | MF2/MF8 non-placed card-home writer gated |
| L-P1-3 / X-1 record lacks CPU edge | sec 5 FOUR-FIELD AllocRecord v1 {generation, last_writer_flight, writer_fence, writer_landing}; three-field consumed record WITHDRAWN; writer_range folded into declaration+key+filter | MF13 `contract_pb07_four_field_cpu_edge` (three-field waiter proceeds after fence before landing) | four-field holds until CPU edge; card-served proceeds at fence |
| X-2 per-copy key would not unify aliases | sec 5 per-backing (section,gen,offset) key MANDATED; "or shadow id + gen" WITHDRAWN; same-copy exclusion as per-refresh filter | MF11 (two copies aliasing one backing; = ALLOC T17) | per-backing key + filter unifies, no over-wait |
| X-3 invalidation agreement | CONFIRMED CORRECT by refute, KEPT unchanged (sec 5): remap retires writer entry atomically with gen++ under mapping lock; pre-remap borrower keeps old backing to fence | MF4 (generation mismatch refuses) + ALLOC T3 | new lookup sees new gen |
| X-4 interim vs final handoff underspecified | sec 5 MIGRATION: interim per-copy gen re-keyed to per-backing; interim flight.back settle replaced by per-backing wait + placed declaration; interim covers non-placed card-home only, stated | MF11 + MF13 (final covers placed + aliases + CPU edge) | interim MF2/MF8 covers non-placed |
| L-P2-1 L0_PROMPT early-send missing | sec 2 P9 ADDED (prompt_runs/prompt_submit host/send.rs:909-920, prompt_send 365-414, own gear fence 403/407, slot-gone fallback 919/944-950, canary stall 417-419 observation); sec 5 FenceRef fence_id; sec 6 prompt_early_send counter; K9 | MF12 `contract_p9_prompt_fence_ordering` (FINISHED-only waiter proceeds before prompt copy) | submission-fence writer resolves on FINISHED |
| L-P2-2 cite corrections | host/send.rs prefix throughout (replace_all); gpu_writes 6314 chain not writing 6581; card_dirty 2296 / card_l0_again 8481 (calls card_changed_runs 8486) re-verified; LD-A16 re-tagged REF row (LD.md:34/196) | (documentation precision) | mechanism confirmed present in baseline |
| L-P2-3 / A-P2-4 count ON overhead | sec 6 COUNT OVERHEAD + sec 10: byte-identical is about BYTES not timing; re-ask + placed/prompt observations add CPU overhead ON, UNKNOWN, stated; no perf win claimed from count arm | (stated, not a code test) | off = byte-identical MF3 |
| A-P1-2 (shared) placed blind spot | same as L-P1-2; ALLOC sec 5.2b owns the new declaration path | MF11 (= ALLOC T12) | MF8 |
| A-P2-3 (shared) same-copy exclusion | sec 5 per-refresh filter on the per-backing key | MF11 (= ALLOC T17) | per-backing + filter |

WITHDRAWN overclaims (explicit, not silent):
1. sec 4 "The three together CLOSE THE WINDOW at the write moment" -> the re-ask NARROWS the
   ~1-frame window to merge-duration; the per-dword CAS (sec 4.1) closes the [read, store]
   window for value-changing guest stores; the store-and-revert residual remains (U_Lim,
   counted A3/MF10), full closure needs the held-out range (I_Lim). "Close the window" is
   qualified to the mechanism specified, not claimed for the re-ask alone.
2. sec 5 interim (ii) "the DECLARED-LANDING RECORD ... An upload to a range a still-in-air
   flight declared waits ..." as if it gates ALL in-air writers -> NON-PLACED CARD-HOME ONLY
   (gpu_writes early return 6320); placed-copy writers are NOT gated by the interim (L-P1-2).
3. the three-field consumed AllocRecord {generation, last_gpu_writer, writer_range} -> the
   four-field co-owned AllocRecord v1 (X-1), per-backing key (X-2).
4. sec 1 contract map LD-A16 as a KEPT guarantee -> LD-A16 is a REF row (LD.md:34/196); the
   no-lost-write duty is MEM-7/PB-12/CP-A14, title-wins stricter than LD-A15 SILENT.
5. the population cite "writing/gpu_writes -> pending/flights.declare, 6581-6603" -> the
   gpu_writes (6314) -> defer_gpu_write (13677) -> declared_writes (8857) -> flight.back chain.

KEPT (the refute could NOT break these, unchanged): the REFUSE/REBASE direction and the
three-authority decomposition (generation for remap, journal epoch for CPU writes, declared
fence for GPU writes); PB-13 routing (declaration I_Lim bookkeeping, the watch floor the only
H_Lim); generation-invalidation + the pre-remap-borrower rule (X-3); the road-artifact
non-attribution and the write-too-late vs read-too-early distinguishing observation (sec 8);
the missing-heap b5 staleness and its K4 fix; the texback P3 hazard (sec 2 P3); the
count-only-first staging and off = byte-identical discipline; the honest-prize framing
(the per-range scoping prize is UNKNOWN, not claimed).

BUILDABILITY:
- COUNT stage (VICTORY_LATE_UPLOAD_COUNT): BUILDABLE NOW. Its findings are answered in the text
  (P9 counter, placed_writer_ungated counter, A2/A3 injections as TEST-harness controls, cite
  corrections, overhead stated). It is genuinely count-only (counters ahead of the existing
  store, no byte change). The injected controls (MF1/MF2/MF4/MF9/MF10/MF11/MF12/MF13) run as
  unit/card tests BEFORE the game run; a game zero is trusted only after the injected case fired.
- FIX arm (refuse/rebase + CAS, VICTORY_LATE_UPLOAD fix switch): the P1s are now answered in the
  TEXT, so the text gate is cleared, but it remains BLOCKED on: (a) the count being read (does
  P1 reproduce 0.02-0.06 MB/frame? are P2/P3/P4b/P6/P9 non-zero?), (b) a RE-REFUTE of this
  changed design (CONDUCTOR step 3 repeat), (c) the co-owned AllocRecord v1 + per-backing key
  implemented identically with ALLOC, (d) the NEW placed-copy declaration path (K8, ALLOC sec
  5.2b) for the P4b/P6 ordering to cover placed writers (until then the fix covers non-placed
  card-home writers only, stated), (e) independent review of the built diff + MAX read before
  any run. The CAS store-moment (sec 4.1), the GPU-RO leave (P1/K1), REPLAN_ASK (P5) and the
  interim per-copy generation refuse CAN land first (independent of orders 1+2); the per-backing
  wait + placed declaration ride orders 1+2.

WHAT REMAINS UNKNOWN: whether P4b/P6/P9 fire in play (U_Lim until counted); the per-range
scoping prize (UNKNOWN, not claimed); the road artifact attribution (needs both counter sets at
the road spot); whether the picture goals are produced by this race (candidate, the judgement
plan decides); the in-game store-and-revert residual rate (A3 proves the mechanism, rate
unmeasured); the ms cost of the CAS / re-ask / snapshot / held-out range. Nothing here is L5;
every KEPT is a design target with a named must-fail, not a verified implementation. PB-13
stays the only H_Lim; the non-atomic store, the placed-declaration gap and the prompt ordering
are I_Lim, the unmeasured rates are U_Lim. No impossibility is declared.
