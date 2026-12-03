# GUARD-PARTS-REFUTE-A: independent refute of WRITER-HOOKS-DESIGN-2, lens = contract and DATA LOSS

Refute sub-agent for MAX, 2026-12-03 16:52 PC clock. Read-only: no cargo, no game, no commit, no edit
outside this note and the one WORKBOARD line. I did not write the design and was not told its hope.
Worktree read: `build-count-batch` at `684102ee1` (clean). Every `file:line` below was read in that
worktree, not from the graph snapshot (the graph `src-current` is at e8b0eae95, behind this head;
`graphify explain guard` gave the call shape, the lines were verified in the tree).

## VERDICT: BUILD THE COUNT ONLY

S0 (the parts-per-block histogram + writers' census, count arm, off = nothing) is behavior-free and may
be built. The per-part BEHAVIOR (S2 to S5) must NOT be built until the design text answers P0-1, P0-2,
P1-1 and P1-2 below with named must-fails, then is re-refuted (CONDUCTOR step 4). The diagnosis is right
(the I_Lim is our whole-block handler, the refresh side `by_parts`/Journal.parts already exists), but the
mechanism as written ("keep ALL block-level bitsets and the lock/opening protocol EXACTLY as today" plus
"KEEP it in protected/PROTECTED") LOSES TITLE WRITES on the resting open part and on its aliases. Two P0,
two P1, three P2. Nothing here is H_Lim; every finding is I_Lim (a different implementation can keep the
write) and the fixes are named.

## Sources used (holy-grail rule, why each, what was not used)
- **graphify-code**: `graphify explain "crates/victory-gpu/src/watch.rs::guard" --graph docs/graph/src-current/graphify-out/graph.json`
  gave guard <- writes_with, guard -> cover_armed/guard_run/note. Snapshot at e8b0eae95; lines re-verified in the worktree.
- **graphify-notes**: the design already surfaced GUARD-WRITTEN-1 / REFRESH-WHO-1 / MAX-PORTGUARD-1 / WCNB-R4S-3.
  I read GUARD-WRITTEN-1.md in full (the prior analysis of this exact re-read, its §1.4 conservative re-report
  and its must-fail twin "a block resting after a write fault must still count written at the next asking").
- **Kit / contracts**: GDKX 10.0.26100.9661, in our own words in `docs/contracts/` MEM, CP, LD, WT (read).
  Rules used: CP-A25 (ordering statement 1), MEM-7/WT-A19 (write between flushes found), MEM-A16/WT-A9
  (one physical page at many addresses), WT-A1 + layer duty A1 (no title-visible block/fail), WT-A20
  (kernel destination writable unguarded whole duration), WT-A22 (our view write told at every address),
  LD-A1 (one copy, same-value store is a write), WT-A26 (SILENT, title's own protection), MEM-A1/A5.
- **Code**: build-count-batch watch.rs / titlewrite.rs / shadow.rs / inplace.rs, read directly (lines below).
- **Offline official specs** (SPEC, reference text): the design's 4 KiB protection granularity and 64 KiB
  view-placement granularity are settled by the spec mirror it cites; I relied on the contract + code
  (KERNEL_PAGE=4096, pages_of K64 check) rather than re-opening the mirror.
- **Exa web search: NOT used.** Reason: Exa MCP is down (AGENTS.md); the OS facts needed (per-4KiB
  VirtualProtect, 64KiB-aligned views, error-87 opened-range lock) are in the offline spec mirror, the
  contracts, and the MEASURED 5080 probe (board 07:1x, run 055907). No web fact remained for this lens.
- **MEASURED** cited from the board/design: runs 110231/123403/124021/060128 (the guard buckets), the
  07:1x error-87 + dual-view probe. I ran nothing.

Labels: KIT = contract/kit; MEASURED = our run/log; CODE = file:line read; SPEC = offline spec mirror;
GUESS = inference. Limitation classes: H_Lim proven hardware; I_Lim implementation; U_Lim understanding.

## What I verified in the code (the mechanism the design changes)
- `PAGE=64<<10` watch.rs:36, `KERNEL_PAGE=4096` :38, `PARTS=16` :41, `WHOLE=u16::MAX` :43. (CODE)
- `Journal::note(page,parts,now)` :60: a WHOLE note removes the parts entry (:62-63); the first part note
  seeds all 16 with the page's previous mark `before` (:68), then stamps the named parts. `parts_since`
  :90 answers WHOLE when there is no entry (:93). `note_found` :448 notes `(page,parts)` straight through
  `j.note(page,parts,now)` :471. (CODE)
- `writes_with` :2177 hardcodes `(p, WHOLE)` for every guard page; `note_found` :2217. (CODE)
- `guard()` :4823: `known = clean & !(BESIDE|in_air) | absent` :4975; every not-known block goes to
  `written` :4980. For each written block: if `protected` :5052 and `clean` :5059 continue; else
  `cover`/`cover_armed` :5062 and **if covered, `g.clean.insert(block)` :5064**; else if `rearmable`
  :5066 re-protect via guard_run; else leave it not-clean (resting/unarmable, reported every asking). (CODE)
- `cover` :5620 re-protects the OTHER views (`protect_alias` :5636); if any refuses, `clean.remove` :5640
  + `note_alias_rests` :5641. For a block with NO other views, `elsewhere` is empty and cover returns
  `all=true` trivially. (CODE)
- `protect_alias` :5653: **if `g.protected.contains(block)` it returns `!unsole && !armed_with_aliases`
  at :5657-5662, never reaching the rest/left_alone/busy refusal at :5667.** VirtualProtect whole BLOCK
  :5679. `armed_with_aliases` :6584 = ALIAS_ARMINGS && arming (about arming, NOT rest). (CODE)
- `rest()` :3419 default 3000us (:3431), off -> ZERO (:3428). `rests(block)` :3586 = `opened` HashMap
  elapsed < rest (per-BLOCK). `rearmable` :3577 = !foreign && !left_alone && !rests && !busy &&
  !armed_with_aliases. `opened(block)` :3591 stamps Instant::now. (CODE)
- The fault handler `on_write` :8057: `at=ExceptionInformation[1]` :8089, `block=at/BLOCK` :8102.
  Store-beside first :8123-8131. Three open paths, ALL whole-block and ALL clearing protected:
  alone (`open_alone_here` :6060 = protected && !aliased && !arming; `open_alone_note` :6068 clears
  protected :6077; `open_alone_finish` :6152 VirtualProtect BLOCK :6166, PROTECTED.clear :6179);
  together (`open_aliased_note` :6594 + open_alone_finish per view); locked `open(&mut g,at,at+1)` :8210
  -> `open` :5855 rounds to blocks :5857 -> `unguard` :6933 (clears protected/clean/PUBLISHED :6943-6945,
  VirtualProtect BLOCK :6964, `guardable(old)` WT-A26 check :6965, PROTECTED.clear :6977). `g.opened(block)`
  :8221 stamps rest. (CODE)
- The OPENING invariant comment :5917-5935: "Every note (protected, clean, PUBLISHED) changes under the
  lock BEFORE the page turns writable; PROTECTED stays set until it is. While the bit is set nobody makes
  the block read-only again ... so no re-arm can come between our note and our protection change and be
  undone by it (a block noted clean and left writable: a lost write)." (CODE)
- `put_beside(block,weight,put)` :2803 receives ONLY the block, not `at`/len; sets a block-level
  `BESIDE.claim(view/BLOCK)` :2842 on every view. `titlewrite::store` :472: `end=store.at+store.size`
  :491, **refuses a store spanning two BLOCKS (:492 `store.at/BLOCK != (end-1)/BLOCK`) but NOT two PARTS
  within one block**; calls `put_beside(store.at/BLOCK, ...)` :507/:530 with a closure that runs the whole
  `store.size` put. Same-value told on purpose :503. (CODE)
- `by_parts` shadow.rs:5588: all-WHOLE early return :5590; cuts re-read runs to the set part bits :5601;
  a run NOT held before (`!known`) is pushed WHOLE :5596 (first takes never cut). (CODE)
- `pages_of` inplace.rs:600: requires `within.is_multiple_of(K64)` :606, else empty (whole fallback);
  returns the same physical 64KiB page's address in every view :609. Part index maps 1:1 for aligned
  views (SPEC + CODE). error-87 opened-range lock inplace.rs:33-36 (CODE; MEASURED on the 5080, board 07:1x).
- Kernel/our writes keep whole opens: `kernel_writing` :7044 -> `open` :7057; `title_memory_written`
  :7141 -> `open` :7179 (both unguard whole, clear protected). (CODE)

## P0-1 (I_Lim, DATA LOSS): "keep protected" + today's cover->clean marks a resting open part CLEAN
Rule broken: **CP-A25** (ordering statement 1, CP.md:83), **MEM-7 / WT-A19** (a write between flushes is
found), WT layer duty A19. Concrete sequence (CODE, no alias needed):
1. A lone guarded 64KiB block (no other view), title stores into 4KiB part p. Fault. The per-part open
   (design §5.2) does VirtualProtect(at&~4095,4096,READWRITE), sets mask{p}, removes clean, but KEEPS
   protected/PROTECTED, and `g.opened(block)` stamps rest (the block rests 3ms).
2. Next asking: `guard()` :4975 the block is not clean -> `written`. :5052 `protected.contains` is TRUE
   (kept). :5059 not clean. :5062 `cover(block,block+1)`: the block has no other views, `elsewhere` is
   empty, cover returns `all=true` trivially. :5064 **`g.clean.insert(block)`**.
3. The block is now CLEAN while part p is still WRITABLE and resting. At the following asking :4975
   `known = clean & !(BESIDE|in_air)` is TRUE -> the block is NOT in `written` -> not reported, mask{p}
   never reaches the journal, `by_parts` never re-reads part p.
4. The title stores into part p again during the rest window (writable, NO fault, no opening). The store
   is UNSEEN. The card copy of part p is stale. The GPU reads old bytes. Lost title write.
Today this cannot happen: `unguard` CLEARS protected (:6943), so the block is not-protected at guard(),
takes the `rearmable` branch :5066, `rests` is true -> not rearmable -> left NOT-clean -> reported every
asking (the conservative REST re-read, GUARD-WRITTEN-1 §1.4). The design's "KEEP protected" reroutes the
block into the cover->clean branch and breaks that. The design's §5.5 "the block is clean when the mask
is empty" states the right intent, but "keep ALL block-level bitsets EXACTLY as today" plus the existing
:5064 contradicts it.
- Smallest fix: a block with a non-empty open-part mask is NEVER clean and NEVER `known`. Change the
  `known` computation :4975 to exclude non-empty-mask blocks, and do NOT `clean.insert` at :5064 while
  the mask is non-empty; route a partially-open block to the report-and-rest path (report its mask every
  asking), re-protecting its open parts only AFTER the take (design §5.5), clearing the mask bit then.
  Equivalently: `protected` must keep meaning "fully read-only by our hand"; introduce a separate
  partially-open state so the cover/clean/rearmable consumers are not fed a half-open block.
- Must-fail coverage: risk 4's `parts_a_store_during_rest_is_seen` names the CONSEQUENCE, but its plant is
  "skip the report of a resting part" (a direct skip). It does NOT drive the real cover->clean path, so as
  described it would not catch this. Wire the must-fail through a real per-part fault open + an asking that
  covers + a store during rest, and assert the part is re-read; the plant is "let cover insert clean while
  the mask is non-empty". The design must name the :4975/:5064 change explicitly.

## P0-2 (I_Lim, DATA LOSS): protect_alias skips the rest refusal when protected is kept -> alias copy stale
Rule broken: **MEM-A16 / WT-A9** (a store through any address is a store to the same bytes; note once per
view), **CP-A25**. Concrete sequence (CODE, two views A=CPU 0x100000000, B=GPU 0x500000000 of one page):
1. Title stores via view A part p. Per-part open: A part p writable, mask_A{p}, clean_A removed,
   protected_A KEPT, A rests. Alias propagation (design §5.4): mask_B{p}, clean_B removed, B part p stays
   read-only (OPEN_ONE_VIEW), protected_B kept.
2. Asking N: guard() reports A (resting, mask{p}) and B (protected, not clean). For B, :5062 `cover(B)`
   calls `protect_alias(A)` :5636. **`protect_alias(A)` :5657 sees `protected_A` TRUE (kept) and returns
   `!unsole(A) && !armed_with_aliases(A)` = TRUE, never reaching the `rests(A)` refusal at :5667.** So
   cover(B) succeeds -> :5064 `clean_B.insert(B)`.
3. B is CLEAN while A part p is open and resting. At asking N+1 B is `known` -> not reported. The title
   stores via A part p during rest (no fault). A is reported (mask_A{p}) so A's card copy refreshes, but
   B's does NOT. The GPU reads via B -> stale bytes. Lost write at the alias.
Today: `unguard` clears protected_A, so `protect_alias(A)` falls to :5667, `rests(A)` true -> returns
FALSE -> cover(B) fails -> `clean_B.remove` :5640 + note_alias_rests -> B reported every asking (the
GuardAliasRests bucket, safe). The design CLAIMS to shrink GuardAliasRests via per-part cover refusal
(§5.4), but keeping protected makes protect_alias SKIP the refusal, so the bucket's safety is removed
instead of shrunk. Rest stays per-block (§5.5) while cover refusal is claimed per-part: the early return
at :5657 does not consult rest at all when protected is set.
- Smallest fix: `protect_alias` must refuse cover of a part whose corresponding part on ANY view is
  open/resting, EVEN when protected is set (the per-part cover refusal must check the source part's
  open/rest state, not just the protected bit). And a block whose mask is non-empty must not be marked
  clean on cover success (same as P0-1). The alias mask bit persists until the source part is re-covered.
- Must-fail coverage: NOT caught. Risk 3 `parts_an_alias_part_is_told` tests propagation (the mark), not
  its persistence through cover; risk 4 tests the resting part's OWN view. Add a must-fail: store via view
  A part p, then an asking that covers view B while A part p rests, then a store via A part p during rest;
  view B's part p MUST be re-read. Plant: let protect_alias return covered while the source part rests.

## P1-1 (I_Lim, DATA LOSS): a beside store straddling two 4KiB parts masks only one
Rule broken: **CP-A25**, **MEM-7 / WT-A19**, **LD-A1** (one copy; the beside put changes the bytes).
Concrete sequence (CODE):
1. Title does a 4-byte store at block_base+4094 (part 0's last 2 bytes, spanning into part 1's first 2).
   Part 0 read-only -> fault. `titlewrite::store` :472 decodes it: store.at=base+4094, size=4,
   end=base+4098. :492 `store.at/BLOCK == (end-1)/BLOCK` (same 64KiB block) -> NOT refused (the refusal
   is only for cross-BLOCK stores). The beside path runs.
2. `put_beside(store.at/BLOCK, A_STORE, closure)` :530 writes all 4 bytes through our never-guarded view,
   changing part 0 AND part 1. put_beside receives only the BLOCK (:2803), sets a block BESIDE bit (:2842).
   The faulting instruction's RIP is advanced (:512); NO part is opened, both stay read-only.
3. Design §5.7: "put_beside records the put's exact part (it knows at)". Inaccurate: put_beside does NOT
   receive `at` or `size`; the caller does. If the mask records only the part of `at` (part 0), part 1's
   beside-written bytes are NOT masked. The refresh reads part 0 only; part 1's card copy is stale. The
   GPU reads part 1 -> wrong bytes. (A future store to part 1 would fault and be caught, but THIS put's
   bytes are already changed and unreported.)
The 64KiB block edge IS safe for beside (:492 refuses cross-block -> falls to the open path, which faults
per part). The 4KiB PART edge within a block is NOT refused and is the hole. Non-temporal/AVX wide stores
that decode::store does not recognize fall to the open path (safe via per-part retry, P1-2/escalation);
any wide store that IS decoded and emulated beside has the same full-range requirement.
- Smallest fix: the beside mask must cover EVERY part the put range [store.at, store.at+store.size)
  touches, on EVERY view (pages_of). Pass the range to put_beside (or compute the mask in the caller from
  store.at/size). Never mask only the part of `at`.
- Must-fail coverage: NOT caught. No straddling/wide-store test in risks 1-9. Add: a store at a part
  boundary emulated beside must mark BOTH parts on every view; plant = mask only the first part -> the
  driven refresh test fails (second part not re-read). Add an 8-byte and a decoded-wide variant.

## P1-2 (I_Lim, DATA LOSS if implemented naively): "keep protected" vs the three whole-block open paths; the report rule and the zero mask
Rule broken: **CP-A25**, **MEM-7**. The design §5.2 describes only the locked `open` path becoming
per-part. But the fault handler has THREE open paths (alone :8186, together :8190, locked :8210), and
TODAY all three VirtualProtect the WHOLE block and CLEAR protected (open_alone_finish :6166/:6179,
unguard :6964/:6977). Two hazards:
(a) If "KEEP protected/PROTECTED" is applied to the alone/together paths WITHOUT changing their
whole-block VirtualProtect, the block becomes WHOLE-writable but stays protected with a PARTIAL mask ->
guard() cover branch -> clean (P0-1) -> stores to the other 15 parts unseen. Lost write. The alone path
is common (`open_alone_here` :6060 = any protected lone non-arming block).
(b) The report rule must be explicit and total: a PROTECTED block with open parts reports its MASK; a
NOT-protected not-clean block (whole-open: escalated, kernel/our write, mapping change, left_alone, first
asking) reports WHOLE. **A ZERO mask must NEVER be noted**: `note_found` :471 -> `Journal::note(page,0,now)`
:60 takes the parts branch (0 != WHOLE), seeds all 16 with `before` and stamps NONE; if `before <= taken`,
`parts_since` returns 0 -> nothing re-read for a block that WAS reported written. Lost write. After
escalation (design §5.6) unguard clears protected and the mask is cleared (empty); guard() must report
WHOLE for that not-protected resting block, not the empty mask.
- Smallest fix: state the invariant "protected set <=> only the masked parts are writable; protected
  clear <=> the whole block is writable and the report is WHOLE". Scope "keep protected" to the NEW
  per-part open path only; the whole-block paths (alone/together/unguard/kernel/escalation/re-arm) keep
  clearing protected and reporting WHOLE. Adapt or exclude the outside-lock paths (open_alone_finish /
  open_aliased_note do whole-block VirtualProtect) so they cannot leave a whole-writable block protected
  with a partial mask. Guarantee mask != 0 for every part note; an empty mask is reported as WHOLE or the
  block is clean (never a zero part note).
- Must-fail coverage: risk 9 `parts_escalation_is_today_s_whole_open` covers escalation only. NOT caught:
  the alone and together (aliased outside-lock) paths under per-part, and the zero-mask note. Add
  must-fails: a lone-block fault and an aliased outside-lock fault each leave the block consistent
  (per-part: protected+mask, or whole: protected clear+WHOLE); a reported-written block is never noted
  with mask 0; an escalated block's note is WHOLE.

## P2-1 (I_Lim, hygiene, NOT data loss): free/remap/reset of a block with open parts
When a block is freed/remapped/re-created while parts are open (mask non-empty, `opened` timestamp set),
the mask and opened entries should be dropped. I tried to turn this into a lost write and COULD NOT: a
mapping change reports WHOLE (design §5.3), and a stale non-empty mask keeps the block not-clean
(OVER-report, conservative). A stale mask bit causes an extra 4KiB re-read, never a skipped one. So this
is a leak/cost item, not data loss. The design does not name mask/opened clearing on
title_memory_freed/remapping/views_mapped; add it to the stage plan (S2 bookkeeping) with a test that the
map does not grow across free/remap. Rule: MEM-A9/A14 (free/remap), kept (over-report is safe).

## P2-2 (U_Lim, pre-existing): "EVERY view" vs the MANY_VIEWS cut
The design §5.4 / MEM-A16 row claims propagation to EVERY view. WT-A9's code map ASSUMES a cut at
MANY_VIEWS=64 (:5600): pages shown at more than 64 places are handled each for itself, a write through one
alias not told at the others. `pages_of` :609 clones the full list (no cut), but `views_of_section` :625
and `elsewhere`/cover use the cut. Verify which path per-part propagation uses; if it inherits the cut,
>64-view pages lose writes at un-told views. This is PRE-EXISTING (today's whole-block has it too), not
worsened by per-part, but the "EVERY view" claim is overstated. Name the cut, count it (WT-A9 ASSUMES),
and keep the claim honest. Not a new P0.

## P2-3 (I_Lim, pre-existing, design excludes): error-87 opened ranges
inplace.rs:33-36 (CODE; MEASURED 5080 board 07:1x): VirtualProtect inside an opened-heap range fails
error 87. The design excludes opened ranges from per-part (risk 6, §5 risk 6). The exclusion must be at
ARM time (do not arm per-part guards on a range that is or becomes an opened heap), not only at open time:
if a part is armed read-only and later the range is opened, the per-part VirtualProtect fails (error 87),
the part stays read-only with the mask saying open, and a title store faults into a handler that cannot
open it -> after the 3 retries (:8144) the title gets a real access violation (WT-A1 break). The existing
`guardable(old)` check (:6965/:5687) detects foreign protection and the design's risk 6 must-fail
`parts_an_opened_range_falls_back_to_whole` covers the fallback. Keep the exclusion at arm time and count
refusals. Pre-existing shape, design correctly excludes; noted for completeness.

## What I tried and COULD NOT break (these are sound)
- **Fault-open straddling store (non-beside)**: a store spanning two parts/blocks that is NOT emulated
  beside falls to the open path; the handler opens the faulted part, the instruction retries and faults
  on the next read-only part, which is opened and masked too. Each fault masks its own part before the
  retry; the fault-budget escalation bounds the count. Both parts end up masked. Safe. (The beside path
  is the hole, P1-1, because it skips the retry.)
- **Journal seed blur (risk 8)**: WHOLE note removes parts (:62-63); a part note seeds the previous mark
  (:68) and never erases a whole mark; `parts_since` answers WHOLE with no entry (:93). A part note after
  a WHOLE mark inherits it conservatively. Could not make a written part read as clean through the seed.
- **by_parts first takes**: a run not held before (`!known`) is pushed WHOLE (:5596), never cut. The
  per-part cut applies only to re-reads. Safe.
- **pages_of 1:1 part index**: views are 64KiB-aligned (SPEC; :606 K64 check), so part p of one view is
  the same physical 4KiB as part p of every other; a non-aligned page yields empty -> whole fallback.
  Could not break the index mapping for real views.
- **Kernel/our writes (WT-A20/A22)**: kernel_writing :7057 and title_memory_written :7179 open WHOLE
  blocks and clear protected -> reported WHOLE (not-protected). Unchanged by per-part. Safe IF the report
  rule of P1-2 is made explicit (not-protected -> WHOLE).
- **Same-value store (LD-A1)**: the fault marks its part regardless of value; beside tells same-value on
  purpose (titlewrite.rs:503). Could not make a same-value store silent.
- **The check arm observer (vacuous-zero standard)**: S3 `check` = per-part open + note parts + a
  whole-block shadow byte-compare at the next asking counting changes neither masked nor faulted, with a
  planted-store positive control (CAUGHT else VOID). This compare WOULD catch P0-1/P0-2/P1-1 at runtime
  (the stale shadow differs from title memory), so the check is a sound authority. But it is a runtime
  net, not a CI must-fail: the named must-fail list must still drive the specific sequences (above) so
  they fail in tests, not only in a check run. The design's reachability section (observer armed only in
  the shipping per-part config, plant must fire, NOT REACHED vs 0) is correct and meets the CONDUCTOR
  standard; keep it.

## Reachability / vacuous zero (CONDUCTOR standard) applied to this refute
- Every mechanism I cite names its site and the config that reaches it: P0-1/P0-2 reach via the DEFAULT
  per-part config (VICTORY_GUARD_PARTS=1, OPEN_ONE_VIEW default ON, GUARD_REST default 3000, a committed
  guarded view block not in an opened range). The cover->clean path :5064 and protect_alias early return
  :5657 are on the default asking path, not behind a test-only flag. P1-1 reaches via STORE_BESIDE on a
  part-boundary store (the beside path is live in the fault handler :8123). P1-2 reaches via the alone
  path :8186 (any lone protected block) and escalation.
- The dangerous zero here: "lost writes = 0" from the check arm read as "safe to enable per-part" while
  the check observer was never armed, OR while the named must-fails never drove the cover/alias/beside
  sequences. The design's plant-else-VOID rule answers the first; this refute answers the second by
  naming the sequences the must-fail list currently misses.

## Bottom line
The design's diagnosis (whole-block handler is the I_Lim, refresh side exists) is correct and the count
stage is safe. But "keep ALL block-level bitsets and the lock/opening protocol EXACTLY as today" is
incompatible with "KEEP protected/PROTECTED" while parts are writable: the existing guard()/cover/
protect_alias/rearmable consumers assume protected <=> fully read-only, and feeding them a half-open
protected block marks it clean and loses writes (P0-1 own view, P0-2 alias). The beside mask must cover
the full put range (P1-1), and the report rule across the three open paths plus the zero-mask hazard must
be made explicit (P1-2). Answer these in the text with the named must-fails, re-refute, then build the
behavior. Until then: BUILD THE COUNT ONLY (S0).