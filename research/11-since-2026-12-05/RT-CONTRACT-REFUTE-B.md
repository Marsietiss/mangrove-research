# RT-CONTRACT-REFUTE-B (lens B: evidence, cost, can the tests fail)

Target: docs/contracts/RT.md draft 1 (33.7 KB). Tree read: max/host-rt 7bc63cdbf (`git show`), plus 54c909db1
for hostrt.rs. Nothing built, run, or edited except this note.
Sources: graphify-code/kit MCP were deferred and NOT loaded (used git grep on the committed tree and grep/sed on the kit
instead); Exa not used (offline mirror `ref/api-docs/.../Raytracing.md` read for A16); kit read directly under
`[kit-dir:8cb40271]`. Labels: KIT / CODE / EXA / GUESS.

## VERDICT: BUILD WITH CHANGES
The contract may NOT gate stage 4 as written. Two P0s: its picture of where console bytes live is contradicted by
`memory.rs`, and the guard (D4) it relies on has no mechanism at the cited sites. The count-only stages (1-3) it leaves
open are fine. Every must-fail case below that I tried to break by "would it pass if the claim were false?" is listed
in sec. 5; most pass vacuously or only against a model.

## P0

**P0-1 Representation premise is wrong for the shipping RT configuration (sec. 4.2, 6, D9, C4, S1, option (a), sec. 5).**
CODE `memory.rs:1-75` (module doc, committed): with `VICTORY_BVH_BUILDER=1` the builder DLL's programs run translated on the
card and their stores go to **arena pages on the card**; "Structures and scratch memory stay on the card"; only builder
results in title buffers of at most BACK = 256 KiB come back to title memory; "an arena's page is the only place a
structure is whole". RT.md sec. 6 says the console representation is "bytes in title memory, readable by C1/C4/C5", D9
speaks of "native bytes in title memory", S1 asks whether title memory may "stop receiving" builder bytes. In the default
RT config it already does not (for big ranges). Consequences, each a rule that is stated against the wrong baseline:
- Option (a) "console rep kept alongside" costs card arena pages (MOST = 3 GiB, 64 MiB arenas, SWEEP 128 frames), not title
  memory; c9's "structure MB" must be arena pages held, not RT-A10's 120-140 B/tri model.
- C4 / RT-A13: a title CPU read of a structure range **already** reads whatever the title last wrote, not built bytes. So
  "no CPU reader seen" is not evidence the title is safe; it may be evidence it already fails silently. The observer must
  report reads and classify them against this baseline.
- P8 / D9 "put-back must stay 0": today it is NOT 0 by design for small title buffers (BACK). The probe (LAND-CHANGED) is
  not on this branch (RT.md admits it). D9's positive control "a forced landing on a structure range is seen" cannot run.
- Lifetime: `memory.rs` already ends a packed structure when "title memory has no header of it any more (looked at over
  SWEEP frames)" and re-takes a packed structure whole on re-stream ("run light-3: unpacked a second time, into garbage").
  That is an existing lifetime/invalidation mechanism (a k5) that sec. 5 never mentions; rehydrate is in place (KIT, rehydrate
  page Remarks), is NOT idempotent, and k2's "overlapping rehydrate drops the record" is exactly the re-stream case.
Smallest fix: add a sec. 6 "Representation today (CODE)" paragraph naming arena pages, BACK, the header sweep and the
re-stream rule; restate D9/P8/C4 against it; add a counter c11 "bytes put back to title memory by builder stores, by
destination class (>BACK buffer / <=BACK buffer / arena)" as baseline before D9 can be a gate. Label: I_Lim (our design).

**P0-2 D4 (before-submit guard) is not built on the sites it cites, and its fail-safe (iii) cannot be per-structure.**
(a) CODE `draw.rs:4261` and `:5721` (RT.md says 4266/5731; both 5-10 lines off) call `skips_dispatch(p)`. That function
(`pipeline.rs:544`) is `cascade_alpha_skipped() && is_cascade_alpha(p)`: one hash (`f133e35efed2a48a`), a live toggle,
**compute only**; the second site is `kind == 2` (indirect dispatch) only. There is no equivalent site for graphics draws
(HOST-RT-1 sec. 0: the 85 programs include 2 pixel shaders, sec. 3 lists "7c649c42 final picture (pixel)"), mesh (kind 10),
or copies (C5). The cite shows a precedent for a gate, not a gate. It is reached on every compute dispatch in the default
config (call evaluated, returns false), so "exists and reached" holds; "guards RT readers" does not.
(b) fail-safe (iii) "run the walk with the no-hit word (`intersect.rs:140-143`)": the word is `USER_STRUCTURES`, a root
value read via `draw.rs:2006` -> `structures_walked()` = `!no_hit() || BUILT`, a single **global** per-bind word. It cannot
say "structure X native-only, structure Y console-valid" inside one dispatch. A dispatch that walks both gets all-or-nothing
no-hit (the documented "dark tiles" artefact), so (iii) is a whole-dispatch block, and the contract should say so and
count blocked rays' share, not claim per-record prevention.
(c) the C2 binding check needs a size for root views, and `pipeline.rs:396-430` doc says "a root view has no size". By-address
loads (SLOT_MEMORY) have no binding at all. So the guard for C2 is realistically "any non-replaced program with SLOT_MEMORY
loads is blocked or console-forced while any record is native-only", a static program-set test, not a range overlap test.
Smallest fix: rewrite D4 as (1) a program-level classification at translation (see P1-1) plus (2) per-dispatch decision
`any native-only record exists && program in {C1,C2-by-address} && !replaced`; name the three new sites (draw, indirect draw,
copy) and make the test run against each; say (iii) is per dispatch. Label: I_Lim.

## P1

**P1-1 "the flag is set on every translated program" (C1, "by construction") has no code behind it.** `translate()`
(`pipeline.rs:354-396`) returns Translated {host, threads, used, tables, stores, stores_by_address, picks}; nothing records
"contains a node test". The facts that exist: `host.user_data` carries a `USER_STRUCTURES` root entry (tested at
`intersect_tests.rs:718`) and `root_srvs` contains SLOT_MEMORY (`intersect_tests.rs:711`). Those are the real C1/C2-by-address
identifiers. Also `translated()` is lazy (`get_or_init` on first use, :259-300): a program created but not yet used has not
been translated, so "every program passes translate() before it can run" is true but the census at exit only lists programs
that ran in that session (see P1-3). Fix: define the flag as `user_data has USER_STRUCTURES` / `root_srvs has SLOT_MEMORY`,
add `loads_by_address` beside `stores_by_address` (`pipeline.rs:698`), and add a named test that fails if a known walker's
translation lacks it (positive control from `intersect_tests`).

**P1-2 D10 and sec. 4.2 contradict each other, so option (c) can never be met, or is met vacuously.** C2 "no static proof,
U_Lim; empirical only", but D10 requires "C2 proven not to read it or replaced". If empirical counts count as proof, a
quiet scene proves anything; if they do not, no record ever qualifies and (c) collapses to "guard blocks all unreplaced
by-address programs" (P0-2c). State which. U_Lim here is right, but the gate must be written for it: closed set = programs
(by hash) not records, exercised-and-listed plus an explicit "never exercised in census scenes" residue handled by guard.

**P1-3 G3/G4/G5 can be met vacuously (CONDUCTOR "vacuous zero").** Missing denominators: (i) no count of programs created vs
translated vs executed per scene, so an unexercised C2 reader reports 0 reads = "no events" and "no observation" alike;
(ii) "over the matched scenes" is undefined (how many, which: menu, driving, interior, water, cutscene, mission restart;
RT1b's artefact scenes in HOST-RT-1 R8 are the ones that matter); (iii) c8's "set equals the replacement table" is checkable
only for programs that ran. Fix: each of c2/c6/c8 prints `programs_created / programs_translated / programs_executed` and
the scene list is a gate row (named scenes, min frames each); G3 closes only when `created == translated` (force
pre-translation in census mode; cost is CPU at load, measure) so the node-test set is the title's whole set.

**P1-4 c2 GPU read tap: cost unquantified, observer effect vs c9, and cannot be a cargo test.** A counter per by-address load
in every walker means an atomic per load per ray (walkers issue tens of node tests per ray at pixel rate); on a card-bound
RT frame that is not "free", and the directory lookup in `lower.rs:3851-3877` is already the hot path. RT.md gives no budget
and no sampling plan. G7 (c9, build ms) is measured in the same "real configuration run with positive control in the same
run" as G4 (tap on): the tap perturbs the ms. Fix: two runs (tap off: c9 and frame ms; tap on: c2/c6), a stated ceiling
(e.g. < 1 ms card or sampling 1 in N waves, wave-aggregated atomic), and the tap restricted to programs with SLOT_MEMORY
(bound-view readers are caught by the binding check). D4's test line "the read tap counts native-only bytes read > 0"
needs a GPU run; the intersect tests are CPU interpreters, so label it an eye/run test, not `contract_rt_d4_*` under cargo.

**P1-5 C4 CPU-read observer has no mechanism.** CODE: no read-fault or PAGE_NOACCESS read tracking for title ranges exists
(git grep: only reservations in `host.rs`/`dlss_window.rs`); WT tracks writes. Structure ranges share 64 KiB pages with
"the title's own objects" (memory.rs doc), so a read trap would fault on neighbours. c4's "expected positive control: a
deliberate read in a test" tests a hypothetical observer. G5 "with positive controls" is therefore unmeetable as written.
Fix: say "design owed" (U_Lim), give the candidate (guard-page on structure-only pages only, or sampled), and its cost bound;
until then RT-A13 stays a user sign-off (S1) with the risk named, not "observer guarded".

**P1-6 Missing producer: title CPU writes into a record's range (reuse by plain data).** k3 lists only P6/P7 (title copy /
shader stores). The B-3 case ("arena sub-allocation freed to the arena, reused for other data") is most likely a title CPU
write, which WT already sees. c4 lists CPU writes as "expected only on rehydrate sources (P5)" but D5 has no invalidation
rule for them. Add P9 / k6: any WT-observed title CPU write into [dest, dest+size) of a live non-rehydrate record invalidates
it (rehydrate source writes are the excepted class, tagged by c4). Test must-fail: write 4 bytes into B's range, then a TLAS
naming B must be stale.

**P1-7 Records are only valid in frames where the builder ran whole.** CODE `pipeline.rs:396-430`: all-or-none, `builder_rests`
for the rest of the frame and the next, `BUILT` global. thunk calls (c1) can be > 0 while the builder is off (a stage could
not be bound); then "records alive" (c3) describe structures that were never built. Add `builder_whole_frames /
builder_rest_frames` to every census line and make gates G1/G2/G4 count only whole frames. Positive control: a forced
`builder_rests` frame (the existing path) must show up in the line.

**P1-8 P4/c7 and the "default count configuration".** Sec. 9 says each counter has a positive control "in the default count
configuration". The default of `VICTORY_HOST_RT` is 0 (CODE `hostrt.rs`, `parse_mode`), and `VICTORY_BVH_BUILDER` default is 0
in code (launchers set it, `release_defaults.rs:261`). Reword to "in the shipping RT launcher with HOST_RT=count"; add a test
that fails if the launcher line loses either variable (`release_defaults` style).

## P2

- Cite drift (CODE): draw.rs:4266 -> 4261, 5731 -> 5721 (and kind == 2 only). Others hold at 7bc63cdbf: translate 354,
  skips_dispatch 544, is_builder 211 (`:598` is the `This` form), intersect 65-84 / 140-143, xmem.rs XMemFree ~753-756 (sees
  `allocclass::forget` then the title hook; the "whole-block frees only" claim is CNF-derived, our exe unverified: sec. 5 says so).
  Builder doc is `pipeline.rs:396-430` (a doc comment, not code; the code is the `BUILDER` static, `of_builder`, `builder_rests`).
  Sec. 11 already warns HOST-RT-FIX-1 moves lines; add the commit sha per cite.
- Positive control for `is_builder()` rests on `spills()` (a heuristic on a spilled user-data table, `pipeline.rs:211`); if the
  DLL changes, dispatches 0 with calls > 0 reads as "builder off", indistinguishable from "builder filtered out". Add "pipelines
  classified builder == 53 (HOST-RT-1 sec. 0)" as a printed number.
- D1 test and D5/D6 tests exercise the registry model (state machine over a fake arena). They can fail (mutation-checkable) but
  say nothing about bytes on the card. Add one GPU-byte test per persistent kind (build, compare arena bytes after a
  native-only update with and without console update), or label the D-tests as model tests. D2's "live toggle" test needs the
  replacement-table toggle, which does not exist yet (only `bvh_no_hit` and `cascade_alpha` toggles exist).
- D12 "kept" cites `off_binds_as_before` (bvhbuilder.rs:146): that pins HLE thunk binding only; D12 claims "nothing in this
  file runs". Fine for stage 1; do not extend "kept" to later stages.
- 0 `contract_rt_*` tests exist (git grep); sec. 7 says unproven/open, honest.
- README (docs/contracts/README.md sec. 1) expects six parts per contract: code map, tests as existing/missing, open questions
  with cheapest measurement, judge's review + Struck list. RT.md has 1-3, 5, 6 informally; no code map (the P0-1 gap would
  have shown there) and no Struck list.

## Kit citations (KIT; kit 10.0.26100.9661 pages all exist at the cited paths)
- RT-A15 **mis-tagged S**. The Xbox build-desc page says Dest and Source memory "must be in state RAYTRACING_ACCELERATION_
  STRUCTURE" and scratch in UAV state (Members, "Important" blocks). So the console states the state rule; what is SILENT is
  only how raw title memory (no resource object) gets that state. Split: A15a G (state rule), A15b S (raw-memory path).
- RT-A3 drops the page's own exception: the non-increasing size guarantee for smaller builds is stated for pre-compaction
  and explicitly "does not apply post-compaction". D8's "never smaller" check is unaffected, but the axiom as worded is
  wrong for compacted sizes. Reword.
- RT-A4 omits the copy page's rule that the destination range must not overlap the source (any mode); this is a title-visible
  LIMIT and the k2 rule must exempt copies from "overlap means reuse" only after checking it. Add RT-A4b (L).
- RT-A1 "the only valid size" overreaches: page says the prebuild result is the amount required; larger destination is not
  said to be invalid. Reword to "at least". RT-A2: kit says "any other form of overlap" is invalid, text says "partial"; fix.
- RT-A5 omits that rehydrate is normally **in place** (Remarks) and that DEHYDRATE is a build flag: both matter to K3 and k2.
- RT-A16 tagged G but sourced EXA (PC spec, `Raytracing.md:2001-2021`, 2300-2306 verified); README says the kit decides tags;
  re-tag "G (PC API pages shipped with the kit)" only if a kit page is cited, else mark EXA. The spec row "apps may not inspect
  contents" is the PC rule, not a console statement; RT-A13 correctly stays S.
- Missing title-visible axioms: TAPU / NumberOfElementsAllocated sizing of top-level instance nodes (`[kit-ref:29902493]`, TAPU
  and Batched2X parameters: title-visible size inputs, relevant to D8), MINIMIZE_MEMORY (FP16 rescale, changes layout and
  sizes), k-DOP (extra BLAS data), UAV-barrier-after-build (build page Remarks line 60; D13 cites EXA only).
- Own words: no row copies kit sentences verbatim (A3, A4 are closest paraphrase; acceptable). Tags G/L/S/REF are the
  contracts' own (GX.md uses the same).

## What I tried and could not break
- Off byte-identical (D12): `hostrt::mode()` default 0, `off_binds_as_before` exists at bvhbuilder.rs:146; frame-line /
  NOT OBSERVED / MISMATCH logic present in hostrt.rs (:438, :565, :629, :641-644): HOST-RT-REVIEW-1 P1-1 is answered by
  54c909db1, and sec. 9's "print even when zero" matches that code.
- intersect.rs:65-84 bvh() and :140-143 `built` word (USER_STRUCTURES) exist as cited and are reached when
  VICTORY_BVH_BUILDER=1 (no-hit default on with it, `pipeline.rs:567`). The no-hit mitigation is real, just global (P0-2b).
- Persistent-vs-per-frame labelling is honestly GUESS/U_Lim; "nothing is H_Lim" holds: every limit I met is I_Lim or U_Lim
  (C2 completeness = U_Lim; no per-structure no-hit = I_Lim; CPU read observer = U_Lim).
- The need for k2 (overlap without free) is sound given KIT overlap rules; A2/A16 rows verified against the PC spec.
- Stage ordering (only 1-3 authorised) is respected: nothing in sec. 8 asks for stage-4 code before the gates.

## Smallest set of changes to turn this into BUILD
1. Add the representation paragraph and c11 (P0-1). 2. Rewrite D4 around program classes + three real sites; call (iii)
whole-dispatch (P0-2). 3. Define C1/C2 identifiers from `user_data`/`root_srvs`; add `loads_by_address` (P1-1).
4. Resolve D10 vs sec. 4.2 and add program-count denominators and a named scene list to G3/G4 (P1-2, P1-3).
5. Cost ceiling and two-run split for c2 vs c9 (P1-4). 6. Mark the CPU-read observer as design owed (P1-5). 7. Add P9/k6 and
builder-whole conditioning (P1-6, P1-7). 8. Kit row fixes (A15, A3, A4, A1, A2, A5, A16).
