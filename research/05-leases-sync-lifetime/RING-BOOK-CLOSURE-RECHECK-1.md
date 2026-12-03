# RING-BOOK-CLOSURE-RECHECK-1: independent closure re-check of both REVISION 2 designs

Independent checker, not the author of either design. Documents only: no code, no cargo, no
game, no network writes, no worktree edits, no subagents, no background loops. Scope: verify
every claimed closure of RING-ROUTE-REFUTE-A-1, RING-ROUTE-REFUTE-B-1 and INSTRUCTION-BOOK-REFUTE-1
really closes; attack the NEW mechanisms the revisions introduced; check the two designs against
each other on the co-owned ledger; confirm withdrawal propagation.

Targets: W RING-ROUTE-DESIGN-1.md REVISION 2 (1161 lines, section 12 closure table, 42 named
tests) and W INSTRUCTION-BOOK-DESIGN-1.md REVISION 2 (1062 lines, its own closure table).
Code baseline read-only: build-l5-pb14 at 8c2ad1e (base 9207eb3). The PB-14 commit touches only
build.rs, l0_span.rs, lib.rs, shadow.rs (shadow.rs net -7: 1 insertion, 8 deletions, confirmed
by git diff --numstat); ringbook.rs, ringhook.rs, watch.rs, memclass.rs, upload.rs, placeonion.rs
are byte-identical at both commits, so the book design's base/HEAD line mapping is sound.
placepool.rs is NOT in build-l5-pb14 (confirmed); it is in build-ringbook (confirmed present),
as both designs state. Every load-bearing file:line below was re-read in that worktree, not
taken from a graph snapshot or from the designs' own claims.

Sources used (holy-grail rule, per source):
- graphify-notes: not re-walked as a graph. The hook-injected WORKBOARD tail (RINGROUTE/INSTRBOOK
  lines 2835-2858), MAX-MORNING.md and the primary docs were read directly; the load-bearing
  prior findings (PB-13, PB-18(c), the put-back, BOOK-LIVE) were verified in docs/contracts and
  in the baseline code rather than taken from a design summary. The kept notes graph indexes the
  same prior designs the brief names; nothing newer overrides this re-check.
- graphify-code: not queried for lines. The kept graph indexes another worktree (src-current),
  not build-l5-pb14; the brief requires verifying every citation in this baseline, so direct
  Read/Grep of build-l5-pb14 (and build-ringbook for placepool) was the grounded route, the same
  choice both refuters and both revisions recorded.
- graphify-kit: not re-walked. Every rule used here is already kit-cited in own words with rule
  ids in docs/contracts (MEM, WT, CP, GX, LD) and zero-copy.md (PB-1..22), which were read. No
  kit text is reproduced; the kit's statements enter only via those paraphrased rows.
- Exa: not used. Down per AGENTS.md, and every fact this re-check rests on is local code, the
  kit-cited contracts, or a recorded reference run (THEIRS). No web claim was needed; no network
  writes made.
- Contracts read: docs/contracts/{MEM,WT,CP,GX,LD}.md and zero-copy.md (PB-1..22, section G).
  CONDUCTOR.md, CLAUDE.md, AGENTS.md, PROJECT.md read first per the session rule.

Labels: KIT / MEASURED / CODE (read in build-l5-pb14 unless noted) / THEIRS / GUESS. Every
limitation is H_Lim / I_Lim / U_Lim per the hard rule; default I_Lim/U_Lim; nothing here is
called impossible. PB-13 is confirmed the only H_Lim in both designs. No em dashes. Repo-relative
code paths, W-relative docs, worktree identifiers only; no kit text, no personal handles, no
local user paths.

## VERDICT (scoped to S1 / stage-A count-only)

**BUILD THE COUNT ONLY.**

Both count stages are safe to build as written: ring S1 (VICTORY_RING_SUB_COUNT + VICTORY_RING_BOOK
+ VICTORY_POOL_COUNT) and book stage A (VICTORY_INSTR_BOOK_COUNT) are count-only, off = byte-identical,
and their positive controls are synthetic injected events or a separate canary arm, never a live
guest write in the count arm (refute B's "is S1 count-only" exception 1 is honoured in both). Every
P0 and P1 of all three refutes is CLOSED in the operative text with a named test that can fail
(Part 1). The closures are real mechanisms verified in the tree, not prose assertions.

Three NEW P1 findings (Part 2 / Part 3) are text fixes required BEFORE the later stages, not
blockers for the count stage:
- N1 (co-owned ledger): the ring design's restated config safe-states list omits BOOK-LIVE.
- N2 (co-owned ledger): the book design's by=Substitution gate prose refuses non-GPU-RO outright,
  contradicting the ring design's bus-probe-conditional gate (and the book's own 0g).
- N3 (canary attribution): the A-P1-2 exclusion positive controls do not cover a title write
  OVERLAPPING a declared landing; range-level subtraction could mask a real title write.
S2 (live serve) and stage B/C/D (BOOK-LIVE config, SHADOW attribution, LEARNED) stay gated on these
fixes plus the existing witness / bus-probe / ms-bar / road-ladder gates. Nothing is declared
impossible; every new finding is I_Lim, fixable in text.

## PART 1. CLOSURE HONESTY (finding-by-finding)

Ruling key: CLOSED = the fix is in the operative sections AND the named test genuinely fails with
the claim false. NOT CLOSED = the fix is absent or only asserted in prose. TEST CANNOT FAIL = the
named test would pass with the claim false (mock, wrong premise, or blind counter).

### RING-ROUTE-REFUTE-A-1, the three P0s

| Finding | Ruling | Ground (verified in build-l5-pb14) |
|---|---|---|
| A P0-1 fallback loses live bytes; "per-piece preserve is error 87" wrong | CLOSED | The design adopts the FULL lowprivate::back sequence (section 2 fallback steps 1-7), verified at crates/victory-hle/src/modules/xmem/lowprivate.rs:262-373: let heap go + wait flights (:272, comment :267-272 "only PHYSICAL held"), going-back note before RUNS drop (:280, PB-10), RO window (:288), copy OUT into section pages (copy_page out=true :294, helper :184-209, COPIED_OUT count :296), MEM_RELEASE\|MEM_PRESERVE_PLACEHOLDER (:304, LEGAL after let-go), re-map views (:338-350), failed-free restore + fail loudly (:309-336). Retained slices (step 1) survive XMemFreePhysicalPages dropping the table entry (xmem.rs:1147). Serialized under PHYSICAL (step 6). contract_pb12_13_a_title_write_survives_a_region_fallback genuinely fails under a bare release (the re-mapped views hold the section's older bytes, V gone) and passes under copy-out (V copied to pages then re-mapped). Error-87 withdrawal propagated (W1, K6, section 10, step 2 "WHILE the heap stands", MC5). |
| A P0-2 refused-live card fill keeps lost write; GPU_RO_LEAVES skips only GPU_RO; hybrid unimplementable | CLOSED | The in-region hybrid is STRUCK everywhere (W5, 0b, step 6, section 3, K7, section 11). A refused-live registered buffer stays WHOLLY old-shape (views+guards+watch) with the GENERAL title-wins merge, not GPU_RO_LEAVES. Verified the merge exists and the placed serve removes landing: shadow.rs gpu_writes early-returns on place (:6320), card_merge_relay returns 0 on card None (:8814-8816), land_card returns 0 on card None (:8985-8987), Shadow::placed card None (:6282) + NOT_WATCHED (:6211). contract_pb12_14_a_title_write_after_a_live_fill_survives_the_landing fails under the struck hybrid + GPU_RO_LEAVES-only (3/4 are GPU-writable, not skipped); the design honestly notes the live-fill premise never occurs in the shipped all-live-or-all-old-shape disposition, so the test is a regression guard against re-introducing the hybrid and the real protection is the existing land suite on the old-shape buffer. Not TEST CANNOT FAIL: it pins the strike. |
| A P0-3 make window answers a flags-7 32-bit request above 4 GiB | CLOSED | Corrected window (step 1): address_range(flags) INTERSECT below-2^37 INTERSECT 2 MiB. Verified xmem.rs:107 GRAPHICS=3, :109 ADDRESS_32BIT=4, :126-135 address_range(7) returns (0, u32::MAX). HighestEndingAddress = 2^32-1 inclusive => exclusive end <= 2^32, satisfying MEM-A7 (low 4 GB) and the machine-verified PB-14 bound (l0_span.rs:102-111: len >= 16 MiB && checked_add end <= (1<<32)). The substituted 174/185 MiB region is admitted by l0_span_allowed; the placed serve takes precedence so L0 does not double-open (K8). A non-32-bit shape is refused by wanted (expects flags 7 / kind 0x42000). No span the gate must refuse is offered to substitution. contract_mem_07_a_32bit_request_returns_below_4gib fails under the old (1<<32) floor. Old window withdrawn (W3, section 11). |

### RING-ROUTE-REFUTE-B-1, the two P0s

| Finding | Ruling | Ground |
|---|---|---|
| B P0-1 (=A P1-11) ring-only substitution inert; smallest live unit is the registered buffer | CLOSED | Verified placeonion.rs:386-409 placed_for, the start+len<=end check at :398 (refute B cited :405; the book design's correction to :398 is accurate), bias = start - placement.at (:402). shadow.rs lookup_with len = entry.end - key.0 (:10544) for the WHOLE registered 0xae00000 key, placed_for(key.0, len) (:10548). Arithmetic 0x1b00000+0x2f00000+0x6400000 = 0xae00000 holds; a ring-only placement (end pool+0x2600000) cannot serve the key (end pool+0xb900000). Whole-registered-buffer granularity accepted (0b, 1b, S2); per-range serve NAMED + DESCOPED to S3 research (I_Lim, not a wall); ring-alone S2 withdrawn (W4, section 11). contract_mc4_14_the_registered_buffer_resolves_placed_only_when_the_placement_covers_it fails for a ring-only placement (asks served = 0). Book design 0g + MF13 state the same unit. |
| B P0-2 epoch gate has no witness on the live route | CLOSED | VERIFIED the load-bearing subtlety: ringbook.rs chunk.reader is declared :134, initialized 0 in Chunk::new :150, and the ONLY assignment is :595 inside live_pages (grep confirms no other `.reader =`; set_submissions_for_test :260 sets the global submission watermarks, not chunk.reader). epoch_violations rises only in chunk_taken (:315-317) and chunk_given_back (:360-362), both gated on reader != 0 && reader > finished_now(). On the live route live_pages is never called for the substituted unit, so reader stays 0 and the counter is INERT (K15 real). The revision adds the live-route reader-recording point (section 3 item 2, at the placed-serve/list-record point), the write-before-fence counter (item 3, witnesses a TOLD in-place rewrite of a held chunk), and the GPU-side readback canary arm (item 4, expected bytes, separate arm, witnesses untold rewrites). PROSPECTIVE admission (item 6, a preventing mechanism required; count validates, not licenses). The injected early-done positive models ringbook.rs:715-727 / :730-743 (verified: set reader=9/finished=8 via live_pages then give-back/take raises epoch_violations). contract_pb18_21 (in-place rewrite counted, fails today), contract_pb18_22 (live route records reader, fails with reader=0), contract_pb18_23 (GPU canary sees stale live read), contract_pb18_24 (RelevantDone identified not presumed) each can fail. The existing inplace.rs:2207 card canary is a COPY canary (L0 direct copy byte-exact), not a live-read canary, confirmed; the new LIVE-READ canary is named (MC4, B P2-2). |

### RING-ROUTE-REFUTE-A-1, the twelve P1s

| Finding | Ruling | Ground |
|---|---|---|
| A P1-1 plain release/decommit not no-oped; records cleared before host 87 | CLOSED | Verified xmem.rs title_virtual_free :2698; the record-clearing order :2721-2731 (title_memory_freed :2722, WC released/decommitted :2724/:2729, protection_freed :2731) runs BEFORE host VirtualFree :2737. The design's fallbacks add a plain release/decommit no-op inside a held region (return success, keep region+class, count, never clear records before a host call that can fail). contract_pb11_14 fails today's order. |
| A P1-2 VirtualProtect export reachability / wrong *old / unrecorded class / not byte-identical off | CLOSED | Verified xmem.rs module() :2744-2764 exports VirtualFree but NOT VirtualProtect. The design adds the export ONLY when VICTORY_RING_SUB is ON (off = no export), *old = the guest's tracked previous asked protection, notes the asked GPU protection in the class record, non-RW protect -> refuse/sign-off, S1 counts reachability. contract_mem_10_14 (*old), mc3_off_installs_no_protect_export. |
| A P1-3 make-before-no-op ordering; first store faults | CLOSED | Verified xmem.rs:166 placeholder branch, :168 MEM_REPLACE_PLACEHOLDER check, :172 return base (before the garlic check :200-210). The design inserts the MAKE at the piece commit BEFORE :168; step-3 no-op only for an ALREADY-substituted piece; map no-op only on a made range. contract_pb17_14_a_store_into_a_substituted_piece_after_its_commit_succeeds fails under a literal step-3 no-op (piece stays PAGE_NOACCESS). |
| A P1-4 CopyPageMappingsX not intercepted/censused | CLOSED | Verified queue.rs:1312 copy_page_mappings, source = pool + r.start*PAGE (:1351), the tiled-heap streaming comment (:1306-1311), and that it returns S_OK even on a failed mapping (:1365-1369, warn only). Under substitution the pool source has no section backing. S1 counts pool hits; nonzero -> REFUSE the block (fail-closed to old shape, which keeps tiled streaming working) or copy-in/redirect. contract_mem_22_14. Refusal is safe (Part 3). |
| A P1-5 content-bearing maps have no copy-in | CLOSED | Verified lowprivate::make copy-in at lowprivate.rs:435-441 (copy_page out=false, section->private). The design copies in at map time (one-time per mapping) or refuses when a source page carries non-zero committed bytes. contract_mem_14_14_a_map_shows_the_pages_it_maps fails under the bare no-op (zeros). |
| A P1-6 epoch admission retrospective; observer blind to held-chunk write; 99.9% withdrawn | CLOSED | Prospective admission (section 3 item 6), write-before-fence counter, add the chunk users or prove they do not write (section 4 item 11), coverage MEASURED not proven, bar = package figures (4.8-6.6% / 11-19%), 99.9% withdrawn (W2/W7). contract_pb18_20_an_early_origin_tick_makes_the_live_arm_refuse. See B P0-2. |
| A P1-7 DirectStorage by page number lands in section, not pool | CLOSED | Verified lowprivate.rs write :490-526 and copy_page :184-209. S1 counts the destination form; for page numbers copy the page into the pool at completion or refuse. contract_wt_22_14 fails under the bare no-op (pool keeps zeros). Minor helper nit: the completion copy is section->pool (copy_page out=false), not write(data buffer); the operative requirement is correct (Part 3, nit-2). |
| A P1-8 fallback re-reserve races; slices not retained | CLOSED | Verified XMemFreePhysicalPages drops the table entry (xmem.rs:1147); lowprivate::back holds PHYSICAL and retains run.slices. The design serializes release/re-reserve under PHYSICAL + allocator switches, retains the last map's Slices/protection/class per piece, counts a free, fails loudly on a failed re-reserve. contract_pb11_15. |
| A P1-9 per-part table SUBSTITUTABLE while text gates | CLOSED | All pieces UNKNOWN until S1 (0b corrected table); SUBSTITUTABLE only when alias/content/epoch answers in AND preventing mechanism in AND (GPU-writable) bus probe admits; config-set disposition refused. contract_ledger_config_learned_without_proof_is_refused (co-owned). |
| A P1-10 whole-block end-state has no per-region fallback, contradicting MC11 | CLOSED | Fallback granularity stated per stage: live unit = registered buffer (one ledger region), its fallback whole-unit copy-out; pieces 0/1 separate; "never global" = never re-guard OTHER ledger regions; whole-block end-state one region (no per-piece fallback inside, stated honestly). contract_mc11_14. |
| A P1-11 ring-only 1b inert (= B P0-1) | CLOSED | See B P0-1. |
| A P1-12 scatter gate must be per address | CLOSED | Verified xmem.rs:1744 XMemMapPhysicalPagesScatter takes n addresses (per-address loop :1763-1778). The design filters pool pages PER ENTRY, returns success when all were pool pages, counts mixed calls. contract_mem_19_14 fails under a whole-call no-op (the non-pool page left unmapped). |

### RING-ROUTE-REFUTE-B-1, the ten P1s

| Finding | Ruling | Ground |
|---|---|---|
| B P1-1 no pre-registered ms bar; asking ~4.5 is THEIRS | CLOSED | Bar > 1.5 ms pool asking+guard+compare share before S2 (section 5/6, vs ~1.2 ms noise floor); OUR asking quoted (~2.0-2.2 refute B / ~3.1-3.4 board) next to THEIRS 4.5; W10. contract_s2_bar_pool_share_below_threshold_refuses_the_run. (W10 not fully propagated in the BOOK design, Part 4.) |
| B P1-2 OFF arm confounds the substrate | CLOSED | my-settings aside for BOTH arms, same substrate switches explicit in both, only difference VICTORY_RING_SUB, check env.txt, hook cost separate, diagnostics identical (section 9). mc_ab_arms_differ_only_by_the_route_switch. |
| B P1-3 several blind-zero counters | CLOSED | Instrument-live matrix: every zero counter has a positive at the same spot (OFF arm > 0 or calls-seen > 0), named per counter (section 7/9); missing-line gate greps and STOP-RUNs (void) if a line is absent. |
| B P1-4 shop is CPU-bound; route costs card time | CLOSED | Heavy/card-bound spot at matched draws + card meter; shop verdict CPU-side only, not shippable alone; bus cost needs an intervene A/B (Coz cannot speed a card-bound wait). mc_ab_includes_a_card_bound_spot. |
| B P1-5 pieces 3/4 bus cost not measurable by the CPU census | CLOSED | Verified readcensus.rs:1-20 censuses OUR OWN CPU reads, not title reads, not GPU traffic; guard faults count title CPU writes; PB-13 hides GPU traffic. Default 3/4 REFUSED for live; GPU-side probe named with a numeric threshold; S1 cannot decide them. contract_pb13_14_a_gpu_written_piece_is_not_admitted_by_the_cpu_census. |
| B P1-6 MC11/12/13 partly ledger-level; MC11 contradicts S3 | CLOSED | Fallback granularity per stage (A P1-10); MC12/MC13 name the exact co-owned ledger gate assertions. (The by=Substitution gate prose differs between the designs, N2 below; the ring's MC13 test is the correct conditional.) |
| B P1-7 RelevantDone presumed by the ladder | CLOSED | Identification procedure (section 3 item 6): per give-back record the latest done before / earliest after; a signal that always separates give-back from reuse with none intervening is the candidate; validate with the injected early-done control; else hold or refuse. contract_pb18_24. |
| B P1-8 S2 epoch gate needs a ROAD run | CLOSED | Road count run (ladder + run-ahead, recorder on, live arm off) is an S1 output / S2 gate; a shop-only ladder cannot clear S2. mc_s2_gate_requires_a_road_ladder. |
| B P1-9 the 99.9% bar is a withdrawn figure | CLOSED | Bar from package measured misses (4.8-6.6% best, ~8% lag 6, 11-19% mirror written pages); 60% labelled our summary; reference coverage guard-fault-based upper bound, canary target strictly harder. W2/W7. |
| B P1-10 MC9 tests the property, not the 1.7x cost | CLOSED | MC9 restated PROPERTY only (one cache attribute, no section view); the 1.7x cost moves to the judgement plan's card-meter A/B (cached vs WC on our card), THEIRS/U_Lim until measured. W8. |

### INSTRUCTION-BOOK-REFUTE-1, the four P0s

| Finding | Ruling | Ground |
|---|---|---|
| A-P0-1 canary window measures post-submit, not the pre-submit duty | CLOSED | Corrected window (4.2): baseline = PREVIOUS submit/consume snapshot, diff at CURRENT submit (net full inter-submit change); submit->consume kept as a SEPARATE epoch detector. A pre-submit-only writer's bytes changed since the baseline -> in the diff -> flagged if the book missed it. The net-zero transient blind spot is NAMED and bounded (X->Y->X harmless for copy, NOT for live serve; canary_net_zero_transient_write must-fail; event ladder + card canary are the live detectors). canary_flags_presubmit_only_writer fails on the old snapshot-at-submit window (write baked into baseline); canary_confirms_booked_presubmit_writer defines the numerator. CP-A25 duty (pre-submit) vs freedom (post-submit) confirmed in CP.md. |
| A-P0-2 REGRESSED recovery does not journal the already-happened write | CLOSED | Recovery (4.1): journal the canary DIFF RANGES DIRECTLY via title_memory_written at the canonical home (verified watch.rs:6609, page destinations reported at each address); keep MEM_WRITE_WATCH ARMED on graduated private runs so a re-ask (kernel_written, watch.rs:702) recovers window writes; for VIEW regions (no write watch, upload.rs:162 is a private-allocation flag) diff-journaling is the ONLY recovery, NAMED. regressed_journals_already_happened_open_page_write fails if recovery relies on the re-armed guard (faults on FUTURE writes only) and fails for a view region with no watch. Re-guard latency consistent with detection (A-P1-1: <= 1 frame canary / same-fault fault path). |
| A-P0-3 LEARNED is config-settable, bypassing the gate | CLOSED (book design); N1 (ring restatement) | Book 4.1: config/inspector accept ONLY UNLEARNED/BOOK-LIVE/SHADOW/REGRESSED; LEARNED runtime-gated only; a config LEARNED refused fail-closed to UNLEARNED, counted. config_learned_without_proof_refused_failclosed fails if guards are removed; config_book_live_accepted_and_inert_where_uncovered is the must-pass. MF11 operative. The gate is in the operative section and the test can fail. BUT the ring design 0c restates the safe-states list as "UNLEARNED/SHADOW/REGRESSED", OMITTING BOOK-LIVE (N1, Part 2). |
| B-P0-1 canary cost unaccounted, permanent in LEARNED | CLOSED | Corrected criterion (4.5): (tell + hook + CANARY) ms/frame MEASURED < (asking + guard) ms removed; canary alone exceeds prize -> LEARNED REFUSED ON COST (I_Lim); canary scoped to LEARNED regions only; stage A measures canary ms/frame + resident bytes (4.2), GUESS figures replaced before any cost verdict. learned_refused_when_canary_alone_exceeds_prize fails if the region graduates on the old tell+hook-only criterion; learned_admitted_when_total_cost_below_prize is the must-pass. MF12 operative. |

### INSTRUCTION-BOOK-REFUTE-1, the P1s

| Finding | Ruling | Ground |
|---|---|---|
| A-P1-1 MF7 "same frame" contradicts latency; ARMING lock does not stop title writes | CLOSED | Verified watch.rs arm_run :4758-4768 sets PROTECTED/ARMING under the guards' lock (:4762-4763), settled :4778-4783 waits for ARMING to clear, and the comment :4791-4794 "Until finish has made a block read-only, a write to it lands with no fault". The lock serializes guard OPERATIONS, not title writes (WT-A1). MF7 corrected: <= 1 frame canary / same-fault fault path; the title-write window recovered by the armed watch + diff journaling, NOT the lock; one stale submission COUNTED, SILENT sign-off. regressed_reguard_latency_bounded_and_write_journaled / fault_path_reguard_same_fault. |
| A-P1-2 canary diff not attributed; our landings/copies pollute coverage | CLOSED (as stated); N3 (overlap gap) | 4.2 attribution subtracts (a) declared GPU landings (land_echo/compare names them) and (b) our own copy/merge write activity (the journal knows what we wrote); authority over TITLE writes net of declared activity; each exclusion has a positive control (canary_excludes_declared_landing_not_title_write, canary_flags_injected_title_write). The original finding is closed. NEW gap N3: the controls do not cover a title write OVERLAPPING a declared landing, and range-level subtraction could mask it (Part 3). |
| A-P1-3 BOOK-LIVE intermediate omitted (the KEY P1) | CLOSED | BOOK-LIVE added as the PRIMARY graduation target, VERIFIED already implemented: ringbook.rs:8-13 Mode::Live header ("Nothing owned by the book is unguarded"), live_pages :564-598 (Mode::Live :565, guarded_all :570, full 4 KiB :573, find_holding :577, given_back/degraded/misses :583, named page :588, asks_avoided :594, reader set :595), note_guard_write :540-558 (misses += 1 even inside a named span :552-553, REVIEW-1 P0-2), fault wiring watch.rs:7507-7508, and the consumer shadow.rs update_free at HEAD :7889-7897 (tell :7890, live() :7891, live_pages :7892, copy_stale :7893, skips watch::writes :7901 on Some). book_live_miss_falls_back_to_asking (model ringbook.rs:701-712), book_live_open_page_forces_watch, book_live_not_a_guard_removal; must-pass book_live_skips_asking_guards_armed (model :686-698). |
| B-P1-1 cost-LOSS headline cherry-picks the single-ask baseline | CLOSED | Both ask numbers cited (3.5 single-ask mirror, 6.6-7.4 per-submit); tell 5.95-6.92 labelled guards-on check-mode; fair baseline for our per-flush route is 6.6-7.4 -> roughly break-even; gate is OUR measured (tell+hook+canary) vs OUR (asking+guard). Evidence framing corrected; stage_a_measures_our_asking_and_tell_per_region. |
| B-P1-2 reference coverage 93.4-95.2% is a guard-fault-based upper bound | CLOSED | Labelled guard-fault-based (blind to open-page writes); canary-based 100% target strictly harder; span book's canary-based coverage never measured; negative conclusion rests on residual unhooked writers (THEIRS 360-377), not the 93-95% number. canary_based_coverage_not_guard_fault_based. |
| B-P1-3 MF2 is one-sided (suppression only) | CLOSED | MF2 two-sided: (i) suppress real guard faults -> book STILL predicts from its own sources; (ii) inject fake guard faults -> book must NOT predict them (no leakage); (iii) canary positive control. book_ignores_poisoned_guard_log fails if the book leaks the guard log; book_predicts_with_guard_log_suppressed. |
| B-P1-4 instruction-site hook infra not costed; open-page writer SITE discovery unsolved | CLOSED | Verified ringhook.rs:30-33 hooks SIX function-entry sites via callhook::hook_entry_scan (:19, refuses a prologue it cannot copy whole); no per-instruction site hooks. The canary detects missed WRITES (byte diff), gives no rip, does NOT enumerate missed SITES; open-page site discovery U_Lim with no cheap mechanism; practical graduation BOOK-LIVE for allocator-span regions; instruction-level coverage a research direction, not a build plan; indirect stores not marked hookable without costing the infra. canary_diff_does_not_enumerate_missed_sites. |

### INSTRUCTION-BOOK-REFUTE-1 P2s and the two OVERSTATED claims (noted)

| Finding | Ruling |
|---|---|
| A-P2-1 MF4 ambiguous (refusal vs physical-page keying) | CLOSED: committed to REFUSAL (fail-closed); MF4 tests the refusal; late-mapped alias after graduation caught by the canary diff at the canonical home -> REGRESSED (named backstop); MF4b separate, not built. aliased_region_refused_from_learned / late_alias_after_graduation_regresses. |
| A-P2-2 pieces 0/1 writers unknown until census | CLOSED: triage marks pieces 0/1 epoch-observer coverage UNKNOWN until census; pieces_01_observer_coverage_requires_census / census_maps_pieces_01_writers. |
| B-P2-1 MF1 primary leg tests the detector, not title coverage | CLOSED: MF1 BOTH legs required (neutered real title hook = coverage; raw store from our thread = detector); each names the claim it refutes. |
| B-P2-2 MF10 must cover every NEW hook's wiring | CLOSED: MF10 per-hook, every added site (ten-path set + any instruction site) gets a wiring test (fake Regs/stub slot, booked + return address restored); new_hook_miswire_fails_wiring_test. |
| B-P2-3 LEARNED bar strict, may admit few regions; provisional | CLOSED: bar is for LEARNED (guard removal), deliberately strict; graduation PROVISIONAL (canary+re-guard permanent net); practical win BOOK-LIVE; end-state number asking+guard ms removed over BOOK-LIVE and LEARNED SEPARATELY. learned_coverage_is_window_provisional. |
| RING-ROUTE-REFUTE-B-1 P0-1 granularity (co-owned) | CLOSED: 0g three units stated honestly; MF13 ring_only_placement_cannot_serve_registered_buffer / whole_registered_buffer_placement_serves_at_bias. |
| Claim 1 REDUNDANCY overstated | CLOSED: substitution SHAPE uniform; LIVE SERVE unconditional only in CLASS for GPU-RO 0/1/2; 3/4 SUBSTITUTABLE-CONDITIONAL on bus cost else REFUSED to copy + declared landings (PB-13), not book-graduable; serve unit whole registered buffer. triage_marks_3_4_conditional. |
| Claim 2 COST-LOSS overstated | CLOSED: negative conclusion sound on COVERAGE (residual writers never told), not a proven cost loss; tell vs per-submit ask roughly break-even; tell guards-on check-mode; coverage figure guard-fault-based upper bound. cost_gate_uses_our_measured_numbers. |

No P0 or P1 of any of the three refutes is NOT CLOSED or TEST CANNOT FAIL. The two qualified rows
(A-P0-3 ring restatement, A-P1-2 overlap) are NEW findings N1/N3, not failures of the original
closure: the book design's own gate and controls are correct and operative; the gaps are in the
ring design's restatement (N1) and in an attack the original refute did not name (N3).

## PART 2. THE CO-OWNED LEDGER

States: BOTH designs use UNLEARNED / BOOK-LIVE / SHADOW / LEARNED(by=Book | by=Substitution) /
REGRESSED. The book design 4.1 is authoritative; the ring design 0c/4.1 consumes it. Same states,
same `by` field. CONFIRMED consistent.

BOOK-LIVE default graduation target: book design YES (PRIMARY, 4.1/4.3); ring design 0c calls it
"the practical, cheaper graduation for a region that STAYS on the copy route" and 4.1 routes a
guarded region UNLEARNED -> BOOK-LIVE -> SHADOW -> LEARNED by=Book. CONFIRMED consistent.

Transitions: book 4.1 PRIMARY progression UNLEARNED -> BOOK-LIVE -> SHADOW -> LEARNED, REGRESSED
from any, SHADOW also reachable from UNLEARNED, substitution path UNLEARNED -> LEARNED(by=Substitution)
NOT via BOOK-LIVE/SHADOW, re-enter UNLEARNED or SHADOW after a fix. Ring 0c: same progression,
REGRESSED from any, "a region can re-enter SHADOW after a fix", substitution graduation requires
the runtime gate. The re-entry targets differ in wording (book also names UNLEARNED/BOOK-LIVE) but
do not contradict. CONFIRMED consistent (minor wording, not a finding).

by=Substitution requires the corrected epoch witness + copy-out fallback: book 4.1 co-owned gate
assertions consume the ring's epoch_violations + write_before_fence + GPU-side canary arm with
injected positives, and REGRESSED for by=Substitution uses the ring's copy-out-before-release
fallback (lowprivate::back pattern), NOT a bare release; the ledger does not define its own release.
Ring MC6/MC13 + section 2 fallback match. CONFIRMED consistent.

by=Book refuses gpu_written (PB-13): book MF6/4.1 graduate(by=Book) REFUSES when gpu_written(region);
ring MC12 contract_ledger_gpu_written_region_refuses_book_graduation. CONFIRMED consistent.

Can a region be LEARNED by one route while the other's gate refuses it? Yes, correctly: a
GPU-writable piece 3/4 that the bus probe ADMITS can be LEARNED by=Substitution, while by=Book
refuses it (gpu_written). The `by` field records which; the gates are per-route, not contradictory.
A REFUSED registered buffer (bus probe refuses 3/4) stays old-shape copy route and cannot graduate
by=Book either (gpu_written true, PB-13 floor); it may use BOOK-LIVE (guards+watch+declared landings
stay, book section 7), which is not LEARNED. CONFIRMED consistent in principle.

Granularity / the finer per-region chip-away claim: book 0g states THREE units honestly: live-serve
(by=Substitution) = whole registered buffer; BOOK-LIVE (copy route) = booked chunk / refresh range
wholly inside one booked chunk, FINER, works today; LEARNED by=Book (copy route) = ledger region.
The finer chip-away applies to the COPY route (BOOK-LIVE / by=Book), NOT to substitution inside a
substituted buffer (inert, ring P0-1). The claim SURVIVES, correctly scoped. Ring 0b/S3 match
(per-range serve descoped to research). CONFIRMED consistent.

Region id schema: both use the placepool Piece record (reservation base, off, len, protect, class,
allow_uav, gpu_ro), verified in build-ringbook placepool.rs:457-465 (class = of_protection(protect),
allow_uav = protect & GPU_WRITE, gpu_ro = class == GPU_RO), plus the registered-buffer id and the
reservation identity + PB-4 generation. map_event classification verified at placepool.rs:489
(MapClass Same/New/Alias/Unmap/Remap). CONFIRMED consistent.

### LEDGER INCONSISTENCIES (new P1 findings)

N1 (I_Lim, P1): the config safe-states list differs.
- Book design 4.1 (authoritative): "CONFIG AND INSPECTOR ACCEPT ONLY THE SAFE STATES: UNLEARNED,
  BOOK-LIVE, SHADOW, REGRESSED." MF11 must-pass config_book_live_accepted_and_inert_where_uncovered.
- Ring design 0c: "the launch registry and inspector accept only UNLEARNED/SHADOW/REGRESSED"
  (OMITS BOOK-LIVE).
- Concrete sequence: a launcher sets VICTORY_BOOK_LEDGER=<id>:BOOK-LIVE for a one-scene A/B. The
  book ledger accepts it (guards armed, book replaces asking where covered, inert elsewhere). The
  ring route, consuming its own 0c safe-states list, treats BOOK-LIVE as not config-settable and
  refuses it fail-closed to UNLEARNED. The BOOK-LIVE arm is silently inert, asks_avoided reads 0,
  and the graduation the A/B meant to measure is lost. The two designs disagree on whether a
  config BOOK-LIVE is accepted.
- Smallest fix: ring 0c align its restated safe-states list to the authoritative
  UNLEARNED/BOOK-LIVE/SHADOW/REGRESSED (BOOK-LIVE is safe: guards armed, miss falls back to asking).
  One line. The LEARNED runtime-only gate is already consistent in both.

N2 (I_Lim, P1): the by=Substitution gate's treatment of a bus-admitted GPU-writable piece differs.
- Ring design MC13 (the co-owned test): contract_ledger_substitution_refuses_non_gpu_ro_without_bus_probe
  refuses by=Substitution when gpu_ro(region) is false AND the bus probe has NOT admitted it
  (so gpu_ro false AND bus-admitted -> ALLOWED). Ring 0c: "Pieces 3/4 graduate by=Substitution ONLY
  if the bus probe admits them."
- Book design 4.1 prose gate: "graduate(by=Substitution) REFUSES when !gpu_ro(region) for the served
  pieces, OR the epoch witness is unproven, OR the bus cost is refused, OR the unit is not the whole
  registered buffer." Read literally, !gpu_ro alone refuses, regardless of bus admission.
- The book design's own 0g says the registered-buffer graduation is "gated on every piece's coverage
  + bus cost + epoch" (implying a bus-admitted GPU-writable piece CAN graduate), so 4.1's prose also
  contradicts 0g internally.
- Concrete sequence: S1's GPU-side bus probe ADMITS pieces 3/4 (live access costs the card less than
  the threshold). The whole registered buffer (ring+3+4, gpu_ro(region) false because 3/4 are
  GPU-writable) is offered for by=Substitution. The ring gate (MC13) admits it (bus probe admitted).
  An implementer coding the ledger gate from the book 4.1 prose refuses it (!gpu_ro), so
  LEARNED(by=Substitution) is unreachable for the registered buffer and the ring's entire S2 live
  serve is blocked by the ledger. The ring's MC13 must-pass (a bus-admitted registered buffer
  graduates) fails against the book's prose gate.
- Smallest fix: book 4.1 align the gate to the ring's conditional: "REFUSES when (!gpu_ro(region)
  AND the bus probe has not admitted it) OR the epoch witness is unproven OR the bus cost is refused
  OR the unit is not the whole registered buffer." This matches MC13, 0g, and ring 0c. One clause.

No other state or transition is defined by one design and contradicted by the other. The two
inconsistencies are both in the BOOK design's prose restatements vs the ring's precise gate/test
(N1 is the ring's restatement vs the book's authoritative list; N2 is the book's prose vs the
ring's test and the book's own 0g). Both are I_Lim text fixes, co-owned, required before stage B
(N1) and S2 (N2).

## PART 3. ATTACK THE NEW MECHANISMS (concrete sequences)

1. Copy-out fallback under a concurrent title write. Sequence: the unit is substituted, the title
   writes V, REGRESSED fires. The fallback (lowprivate::back pattern) takes the changing note
   (title_memory_remapping_in, :275) BEFORE the RO protect (:288) and the copy (:289-295). A title
   store after the changing note waits via came_back/change_done (bounded ~1 s, watch.rs:6799-6817,
   verified the 1 s cap at :6812); a store before it is included in the copy. No write is lost.
   COULD NOT BREAK (the design adopts the proven ordering whole).

2. Copy-out fallback under an in-flight card read / let-go timeout. Sequence: a flight still reads
   the heap when REGRESSED fires. title_memory_low_private_let_go (:272) waits the flights (the ~5 s
   bound, shadow.rs:1766 verified Duration::from_secs(5), checked :1771). If the bound expires the
   heap may still stand, so MEM_RELEASE|PRESERVE (:304) fails with 87. BUT the copy-out (:289-295)
   already ran BEFORE the free, so V is in the section pages; lowprivate::back's !freed branch
   (:309-336) restores the run RW, re-inserts it, and fails loudly. No byte loss. NIT-1 (I_Lim, P2):
   the design's fallback step list names "on a failed re-reserve fail LOUDLY" but does not explicitly
   name the let-go-timeout -> free-fails-87 -> restore path; since it adopts lowprivate::back whole
   the path is included by reference, but the operative steps should name it so an implementer does
   not drop the restore. Smallest fix: add "if the let-go times out and the free fails 87, restore
   the region RW (the bytes are already in the pages), count, fail loudly; never hand the guest a
   broken address." Not a P0: the bytes survive via copy-out before the free.

3. Retained slices + serialized re-reserve against a race. Sequence: between MEM_RELEASE|PRESERVE
   (:304) and the re-map (:348) the range is a placeholder. The whole back() holds PHYSICAL
   (physical: &mut Physical), so our own mapping calls (which take physical()) block; the design
   adds the allocator switches and no-ops title protect/release on the pool. The retained slices
   (Arc<Section> + index) keep the section alive even after XMemFreePhysicalPages dropped the table
   entry (xmem.rs:1147). A failed re-reserve fails loudly. COULD NOT BREAK. contract_pb11_15 pins it.

4. CopyPageMappingsX census/refusal: is refusal safe, or does it break tiled streaming? Sequence:
   S1 counts a nonzero pool hit. The design REFUSES the block fail-closed to the OLD placeholder +
   views shape. On the old shape the pool pages have section backing, so copy_page_mappings'
   map(at, source, len) (queue.rs:1353) resolves the source section and the tiled heap reads the
   pool bytes as today. Refusal does NOT break tiled streaming; it forgoes the direct-read prize
   for the pool (I_Lim cost verdict). The alternative (copy-in/redirect for the aliased pool pages)
   is a NEW mechanism, named as research, with contract_mem_22_14 requiring the destination to
   resolve to the pool bytes OR the refusal to fire. COULD NOT BREAK the refusal's safety. Note
   (verified): copy_page_mappings returns S_OK even when a mapping fails (:1365-1369, warn only),
   so the design must refuse the SUBSTITUTION fail-closed, not rely on the call failing. It does.

5. Content-map copy-in: right bytes, right time? Sequence: a source physical page carries committed
   non-zero bytes; the title maps it into the pool and reads it there. The design's step-4 copy-in
   (copy_page out=false, lowprivate.rs:184-209/435-441) copies the SECTION page's bytes INTO the
   pool private region at map time, before the title reads/rewrites. Verified copy_page out=false
   copies from the section view `there` to `at` (:203), skipping uncommitted pages (:185, a zero
   page has nothing to copy in, and the pool is zero at commit). Right bytes (the source content),
   right time (at map). contract_mem_14_14 fails under the bare no-op. COULD NOT BREAK.

6. DirectStorage page-number copy-in. Sequence: the title allocates physical pages, maps them into
   the pool (no-oped under substitution), and a DirectStorage request writes by PAGE NUMBER. The
   hardware writes the SECTION pages; the pool private region keeps zeros. The design copies the
   page into the pool at completion (or refuses). The hazard is real and the fix is named;
   contract_wt_22_14 fails under the bare no-op. NIT-2 (I_Lim, P2): the design cites lowprivate::write
   (:490-526) for the completion copy-in, but write() copies a DATA BUFFER to the private address
   (verified :504-522); the storage completion needs a SECTION->POOL copy, which is copy_page
   out=false (:184-209), the make copy-in pattern. The operative requirement ("copy the page into
   the pool at completion") is correct; the helper citation is loose. Smallest fix: cite
   copy_page(out=false) for the section->pool completion copy. Not a closure failure.

7. Protect export returning a tracked *old and noting the class; byte-identical off? Verified
   module() (xmem.rs:2744-2764) exports VirtualFree, not VirtualProtect, today. The design installs
   the export ONLY when VICTORY_RING_SUB is ON (off = no export, mc3_off_installs_no_protect_export),
   returns the guest's tracked previous asked protection in *old (not always RW), notes the asked
   GPU protection in the class record, and refuses/sign-off on a non-RW protect. Off is byte-identical
   (no export added). COULD NOT BREAK. contract_mem_10_14 fails with *old always RW.

8. Make-before-no-op ordering: does the first store still fault? Verified the piece commit
   (kind 0x20406000 = PAGES_64K | MEM_RESERVE | MEM_REPLACE_PLACEHOLDER, no MEM_COMMIT) hits the
   placeholder branch xmem.rs:166 and returns base at :172. The design inserts the MAKE BEFORE :168
   (inside the placeholder branch, before the REPLACE early return), so the piece is committed RW
   when the commit returns; the step-3 no-op applies only to LATER calls on an already-made piece.
   A literal step-3 no-op on the FIRST commit would leave the PAGE_NOACCESS placeholder and fault
   the first store (contract_pb17_14, the named failing test). The design's ordering avoids it.
   COULD NOT BREAK. (Citation nit: the RESERVATION kind 0x42000 carries MEM_RESERVE_PLACEHOLDER
   0x40000 directly and does NOT hit the :166 PAGES_64K shortcut; the :166 branch applies to the
   PIECE commits. The design's section-0 phrase "the pool reservation is a PLACEHOLDER (xmem.rs:166)"
   is loose; the consequence, onion never fires for the reservation because :274 requires MEM_COMMIT,
   holds. Substance correct.)

9. Instrument-live matrix: can a counter read zero because the instrument was never installed?
   The design requires every zero counter to have a positive at the same spot (OFF arm > 0, or a
   calls-seen counter > 0), named per counter (section 7/9), plus the missing-line gate (grep the
   first 60 s for each expected line, STOP-RUN void if absent). The NEW S1 instruments (live-route
   reader point, write-before-fence counter) have synthetic injected positives in the count arm
   (MC2, never a live guest write). A zero is read only with its positive fired. COULD NOT BREAK
   the matrix's design; it is the correct answer to the blind-zero. The residual risk (an untold
   writer the hooks never see) is honestly named as the coverage gap the GPU canary cross-checks
   (canary FAIL while book 0 = coverage gap, route closed), not hidden.

### NEW P1 finding from the attacks

N3 (I_Lim, P1): the canary attribution can mask a title write that OVERLAPS a declared landing.
- Sequence: in SHADOW (or LEARNED) on a GPU-writable refused region, our declared landing writes
  bytes L to range R (the land_echo/compare machinery names it). The title then writes T over part
  of R AFTER the landing. The canary's net diff vs the baseline shows T (T != baseline). The
  attribution (4.2) "subtracts declared GPU landings" and "our own copy/merge write activity". If
  the subtraction is by RANGE (remove R because a landing was declared there), T is masked: the
  canary reports no unpredicted write, coverage reads 100%, and the region graduates LEARNED with
  a real title write the book never predicted. With guards removed, that write is a silent lost
  write at the next landing (PB-12 / MEM-7).
- The design's positive controls (canary_excludes_declared_landing_not_title_write,
  canary_flags_injected_title_write) do not name the OVERLAP case: an injected title write into a
  NON-landed range passes while the overlap case is untested. The original A-P1-2 finding (subtract
  our activity, each with a control) is closed; this is an attack the refute did not name.
- Smallest fix: specify the subtraction as VALUE-level, not range-level: remove only the byte
  changes attributable to our declared activity (the landing's expected bytes / our copy's written
  bytes); a later title write that changes those bytes is still a diff and is flagged. Add the
  positive control canary_flags_title_write_overlapping_a_declared_landing (a title write over our
  landed bytes MUST be flagged, not excluded). This keeps the attribution's authority over TITLE
  writes net of our activity without masking an overlap.
- Class I_Lim (detector/attribution specification). Not a count-stage blocker (stage A measures
  canary cost; the attribution authority is exercised in SHADOW/LEARNED). Required before stage C/D.

## PART 4. WITHDRAWAL PROPAGATION

Ring revision 2 lists 11 withdrawn/re-labelled claims (W1-W11). Each checked EVERYWHERE it was
asserted, not just the withdrawal section:

| Withdrawal | Propagated? | Where checked |
|---|---|---|
| W1 error-87 per-piece preserve "impossible" | YES | W1, K6 (re-labelled I_Lim, lowprivate::back proves it), section 10 register, step 2 ("error 87 WHILE the heap stands... let the heap go first"), MC5 must-fail (real host PRESERVE under the STANDING heap fails 87), section 11 (no bare release+re-reserve). No surviving "never a per-piece PRESERVE" wall. |
| W2 99.9% / 60% as PACKAGE facts | YES | W2, section 3 item 7 ("NOT the withdrawn 99.9%"), section 4 ("The bar is the PACKAGE's measured misses... NOT the withdrawn ~99.9%"), section 4 item 8 (60% labelled OUR note's summary), B P1-9 answer. Package figures (84-85% of guard faults; 4.8-6.6% / ~8% / 11-19% misses) used. |
| W3 above-4-GiB window (1<<32, (1<<37)-1) | YES | W3, step 1 corrected window, K2, section 11 ("does not answer a 32-bit request above 4 GiB"), MC1. |
| W4 ring-alone live graduation | YES | W4, 0b honest granularity, 1b, S2 (registered buffer), section 11 ("does not graduate the RING ALONE"), S3 per-range serve descoped. |
| W5 in-region card-copy hybrid (poolfill) | YES | W5 STRUCK, 0b, step 6, section 3, K7, section 11. The BOOK design mentions the hybrid only as a STRUCK hazard (0, 7), consistent. |
| W6 canary-FAIL put-back misattribution | YES | W6, section 1 PB-18 CORRECTED (A P2-6: the 070512 FAIL is the epoch hazard, not the put-back), section 3 ("The put-back is NOT the road quilt"). |
| W7 "the reference's ~99.9% is the bar" | YES | W7, B P1-9, section 3/4 bar = package misses. |
| W8 MC9 as a 1.7x COST test | YES | W8, MC9 restated PROPERTY only, section 1 MEM-A17, B P1-10, cost moved to the card-meter A/B. |
| W9 header prize 35->25 ms as OURS | YES | W9, header THE PRIZE RESTATED HONESTLY (THEIRS at the beach incl unbooked 3/4), section 5, B P2-1. |
| W10 asking ~4.5 ms as OURS | PARTIAL | Ring design: YES (W10, header, section 5, B P1-1: OURS ~2.0-2.2 / ~3.1-3.4, THEIRS ~4.5). BOOK design: NOT fully. Book 0 CORRECTED COST CLAIM says "our asking is ~4.5 ms total (4.6)" and 4.6 says "asking ~4.5 ms/frame total (THEIRS + ours)" and "bounded by the asking ~4.5 ms plus the guard cost". The book DOES carry the correct our-number elsewhere ("our measured write-watch asking ~2.0-2.2 ms median, our per-flush cost unmeasured"), but the 4.6/0 "~4.5 total (THEIRS + ours)" leftover reads 4.5 as partly ours, contradicting the ring's W10 (4.5 is THEIRS). NIT-3 (I_Lim, P2 framing): book 4.6/0 relabel "~4.5 ms (THEIRS reference total); OUR measured write-watch asking ~2.0-2.2 ms, per-flush unmeasured". Not a mechanism failure; the cost GATE in both is OUR measured numbers, so the verdict is unaffected. |
| W11 former H_Lim labels re-labelled I_Lim | YES | Ring section 10: error 87, PB-6 one-allocation, the 2^37 directory reach all re-labelled I_Lim with measured evidence + in-tree workaround; the ~40 MB/s CPU read of card memory kept as a MEASURED PCIe cost fact AVOIDED by construction (PC memory), not a route H_Lim. PB-13 the ONLY H_Lim. Book design: PB-13 the only H_Lim (header, 4.7, K3, section 6/10). CONFIRMED PB-13 is the only H_Lim in BOTH designs. |

PB-13 only-H_Lim confirmation: ring section 10 "H_Lim (the ONLY one): GPU DMA writes bypass the CPU
dirty bit (PB-13, MEASURED)"; book 4.7 "PB-13 HARD FLOOR ... H_Lim MEASURED", section 6 "Every limit
is I_Lim / U_Lim except PB-13". The PCIe CPU-read cost is a hardware fact the route avoids by
construction (host PC memory), honestly labelled as not a route limitation, consistent with the
hard rule (H_Lim = a proven hardware limitation THIS route meets). No other H_Lim survives in
either design. The former H_Lim re-labels are justified: error 87 holds only WHILE the heap stands
(lowprivate::back lets it go first, verified :272/:304); PB-6 is satisfied by construction (one
committed region, private_whole verified inplace.rs:737-747) and OpenExistingHeapFromAddress1 takes
parts (inplace.rs:18-22); the 2^37 reach is our shader emit's TITLE_TOP_BITS=37 (xmem.rs:117),
widen-able at cost. All I_Lim, none impossible.

## NEW FINDINGS SUMMARY (smallest fixes, all I_Lim)

- N1 (P1, co-owned ledger): ring 0c's config safe-states list omits BOOK-LIVE. Fix: align to the
  authoritative UNLEARNED/BOOK-LIVE/SHADOW/REGRESSED. Required before stage B (the BOOK-LIVE config
  A/B). Sequence and ground in Part 2.
- N2 (P1, co-owned ledger): book 4.1's by=Substitution gate prose refuses !gpu_ro outright,
  contradicting ring MC13's bus-probe conditional and the book's own 0g. Fix: "REFUSES when
  (!gpu_ro(region) AND the bus probe has not admitted it) OR epoch unproven OR bus refused OR unit
  not the whole registered buffer." Required before S2. Sequence and ground in Part 2.
- N3 (P1, canary attribution): the A-P1-2 exclusion controls do not cover a title write overlapping
  a declared landing; range-level subtraction could mask a real title write and admit a false
  LEARNED graduation. Fix: value-level subtraction + canary_flags_title_write_overlapping_a_declared_landing
  positive control. Required before stage C/D. Sequence in Part 3.
- NIT-1 (P2, copy-out): name the let-go-timeout -> free-fails-87 -> restore path explicitly in the
  fallback steps (lowprivate::back:309-336 already does it; bytes survive via copy-out before free).
- NIT-2 (P2, DirectStorage): the completion copy-in is section->pool (copy_page out=false), not
  lowprivate::write(data buffer); correct the helper citation. Operative requirement already right.
- NIT-3 (P2, framing): book 4.6/0 still reads asking ~4.5 as partly ours; relabel 4.5 as THEIRS
  (W10 propagation). The cost GATE in both is OUR measured numbers, so no verdict changes.

None of these is a count-stage blocker. N1/N2 are co-owned ledger text fixes; N3 is a shadow/graduation
detector fix; the nits are completeness/framing. All I_Lim, none impossible.

## WHAT I COULD NOT BREAK

- The whole-registered-buffer granularity: placed_for start+len<=end (placeonion.rs:398), lookup_with
  len = entry.end - key.0 (shadow.rs:10544), the 0xae00000 arithmetic, a ring-only placement inert.
  Both designs state it identically; the per-range serve is honestly descoped, not claimed.
- The corrected window: address_range(7) = (0, u32::MAX) (xmem.rs:126-135), exclusive end <= 2^32,
  l0_span_allowed admits the substituted span (l0_span.rs:102-111, machine-verified), MEM-A7 and
  PB-14 satisfied, the placed serve takes precedence over L0 (no double heap). The old above-4-GiB
  window is gone everywhere.
- The copy-out fallback's byte survival: the FULL lowprivate::back sequence is in the tree and the
  design adopts it whole (let-go, going-back note, RO window, copy-out before free, MEM_RELEASE|PRESERVE,
  re-map, failed-free restore). A concurrent title write waits (changing note + RO + came_back ~1 s);
  an in-flight card read is waited (~5 s) and even a let-go timeout loses no bytes (copy-out ran first).
- The struck hybrid + the general title-wins merge: a placed range has no landing (gpu_writes early
  return :6320, card_merge_relay/land_card return 0 on card None), a refused-live buffer stays
  old-shape where the existing merge protects the newer write. GPU_RO_LEAVES is correctly moot for
  placed and insufficient for GPU-writable landed; the design no longer relies on it for 3/4.
- BOOK-LIVE already implemented and safe: live_pages requires guarded_all + one booked chunk + no
  miss + full pages, else falls back to asking; note_guard_write marks a chunk missed even inside a
  named span; the consumer skips the watch only on Some. "Nothing owned by the book is unguarded."
- The epoch witness necessity: chunk.reader is set ONLY by live_pages (:595), so on the live route
  it stays 0 and epoch_violations is inert (K15 real). The revision's reader-recording point +
  write-before-fence counter + GPU readback canary are necessary and correctly specified, each with
  an injected positive that can fail; admission is prospective (a preventing mechanism, not a count).
- PB-13 the only H_Lim in both designs; the error-87 / PB-6 / 2^37 re-labels to I_Lim are justified
  by in-tree workarounds; the PCIe CPU-read cost is a hardware fact the route avoids by construction.
- Off-by-default byte-identical: no VirtualProtect export off, placering behind wanted/holds, the
  placeonion off-test pattern (placeonion.rs:736) as the MC3 model.
- The instrument-live matrix + missing-line gate: every zero has a positive at the same spot; the
  new S1 instruments use synthetic injected positives, never a live guest write in the count arm.
- The refusal safety of CopyPageMappingsX: fail-closed to the old shape keeps tiled streaming working.
- The make-before-no-op ordering: the make at the piece commit before xmem.rs:168 avoids the
  PAGE_NOACCESS first-store fault; the named test pins it.

## CITATION VERIFICATION APPENDIX

Verified in build-l5-pb14 at 8c2ad1e (read, not trusted): xmem.rs:107/109/117/126-135/137/144/166-172/
200-210/216/255/260/269/274-276/288/291-302/311-326/342/397/1040/1065/1139-1150/1488-1496/1586/1602/
1648-1675/1744/2698/2712-2713/2721-2731/2737/2744-2764; memclass.rs:11-26/16-17/22-24/87-105;
ringbook.rs:8-13/89-119/105-106/134/150/219-234/260/290-293/298-334/315-317/350-366/360-362/487/
540-558/564-598/595/686-698/701-712/715-727/730-743; ringhook.rs (victory-hle):19/30-33/35-37;
placeonion.rs:110-112/270/289/328/386-409/398/402/414-445/736; l0_span.rs:91/102-111; inplace.rs:13-36/
18-22/230-240/353-360/356/737-747/1625/2207; lowprivate.rs (victory-hle xmem):74-94/184-209/262-373/
267-272/280/288/289-295/304/309-336/338-350/435-441/490-526; shadow.rs:1075-1088/1356/1382/1687/1704/
1766/6204/6211/6282/6320/7889-7897/8810/8814-8816/8984/8985-8987/10407/10511-10526/10536/10541-10543/
10544/10548; watch.rs:702/4758-4783/4762-4763/4778/4791-4794/6609/6799-6817/7507-7508; upload.rs:138-169/
162; queue.rs:1306-1312/1351/1353/1365-1369; throttle.rs:606; readcensus.rs:1-20. In build-ringbook:
placepool.rs:436-468/457-465/489 (Piece record + map_event), and confirmed ABSENT from build-l5-pb14.

Citation nits (substance confirmed, line loose; not findings):
- Book design 0g gives the shadow.rs len line as "base 10544 / HEAD 10537"; actual HEAD len is :10544
  (base :10551), placed_for HEAD :10548 (base :10555). The placed_for lines are right; the len line
  is off by 7 in the book design. The ring design's :10544 (HEAD) is correct. Substance (len = whole
  registered key) confirmed in both.
- Ring design section 0 "the pool reservation is a PLACEHOLDER (xmem.rs:166)": the reservation kind
  0x42000 carries MEM_RESERVE_PLACEHOLDER (0x40000) directly; the :166 PAGES_64K shortcut applies to
  the PIECE commits (0x20406000), not the reservation. The consequence (onion never fires, :274 needs
  MEM_COMMIT) holds.
- host.rs:7483-7515 "share 0% print bug": I read the range (the per-frame log lines) and could not
  isolate the exact share-0% computation there; it is a secondary judgement-plan diagnostic ("fixed
  first"), not load-bearing for any P0/P1 closure. Flagged as not fully confirmed.
- Not re-read in full (secondary, descoped/research or collectively verified by refute A): the full
  set of shadow.rs place early-return lines (:6704/:6920/:7041/:7123/:7724/:7799/:8361) and the canary
  compare site (:8393); titlewrite.rs:375/414-431 and decode.rs:141 (the instruction census, which the
  book design frames as U_Lim research, not a build plan); placepool.rs:312/344 (reservation census).
  I verified one representative early return (:6320) plus land_card/card_merge_relay return-0, which
  together establish the put-back removal for a placed range; refute A code-verified the full set.

## HANDBACK

Note: W RING-BOOK-CLOSURE-RECHECK-1.md (this file). Independent closure re-check, not the author.
Verdict BUILD THE COUNT ONLY scoped to S1 / stage-A count-only. Every P0 and P1 of all three refutes
is CLOSED with a named test that can fail, grounded in code re-read at build-l5-pb14 8c2ad1e (and
build-ringbook for placepool). The co-owned ledger states/transitions/granularity/region-id are
consistent; TWO prose-gate inconsistencies (N1 config safe-states, N2 by=Substitution bus conditional)
and ONE new mechanism gap (N3 canary attribution overlap) are P1 text fixes required before stage B /
S2 / stage C-D respectively, not count-stage blockers. Three P2 nits (let-go timeout path naming,
DirectStorage copy-in helper, W10 asking-4.5 framing in the book design). Withdrawals W1-W11 propagated
except W10's leftover in book 4.6/0 (nit-3). PB-13 confirmed the only H_Lim in both designs. Nothing
declared impossible; every finding I_Lim. No code, no cargo, no game, no network writes, no subagents,
no worktree edits. Next per CONDUCTOR: the authors answer N1/N2/N3 in the text (co-owned), then MAX
reads, then the count stage behind VICTORY_RING_SUB_COUNT / VICTORY_INSTR_BOOK_COUNT. One WORKBOARD line
prefixed MAX-RINGBOOK-RECHECK (appended ASCII via shell, the legacy-encoding rule).