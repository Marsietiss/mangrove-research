# ARCH6-LEAN-1: a proved ownership + publication algorithm for ARCH-6 role C (OWN-PUB), with EXACT=1 / EXACT=2 as must-fail cases

2026-12-07. Session cb94429e resumes d6c8c3d1, which ran out of account quota after writing Arch6Model / Arch6Proof / Arch6Counter. This session added `Arch6Owed.lean` (S7), `Arch6Audit.lean`, this note and the board line.
Files: `W\lean\ZeroCopy\Arch6Model.lean` (model), `Arch6Proof.lean` (OWN-PUB + proof), `Arch6Counter.lean` (must-fail), `Arch6Owed.lean` (S7, late publication), `W\lean\Arch6Audit.lean` (axiom census). The only `lakefile.toml` change is the four Arch6 globs; nothing in ZeroCopy.lean or Wave64 was touched.
Levels: L1 (kernel-checked), L2 (axiom audit), L3 (must-fail and mutants), L4 (contract rule per assumption). **L5 is not claimed:** nothing here proves that the Rust follows the model. The table in section 6 lists what the Rust must enforce and the test that pins each item.

## 0. Check output (quoted)
```
lake build                       -> Build completed successfully (18 jobs).
   (only warnings: `declaration uses sorry` at ZeroCopy.lean:1204, :1253 and Limits.lean:453, :474:
    the pre-existing core conjectures, not ours)
lake env lean Arch6Audit.lean    -> 84 theorems:
     57 [propext, Classical.choice, Quot.sound]
     23 [propext]
      4 does not depend on any axioms
   no sorryAx, no pb13_h_lim, no Lean.ofReduceBool (no native_decide anywhere)
```

## 1. Scope table
| id | status | evidence |
|---|---|---|
| S1 | done | `Arch6Model.lean` builds on the core `State` (mem = role A, cardMem = role C twin, dirty = watch, retired / landed / signaled = fence / landing / tell). Events: CPU store (same-value stores included: nothing compares values against the reference), CPU load, submit with declared and actual footprint, GPU store / load, fence, land (publication, role D), tell. `World.view` maps aliases to one physical cell (MEM-A16). The reference `ref` is the console's single copy (LD-A1). Bridge theorems `cpuStore_is_core_titleWrite`, `fence_is_core_retire`, `tell_is_core_signal`, `send_is_core_sync`, `publish_is_core_land` (rfl). |
| S2 | done | `Arch6Counter.lean`: exact1, exact2v1 (a524ef5cf), exact2v2 (85a241795) and exact2v23 (d47fa02dc, head) encoded from `heap_twin.rs`. Section 3 gives one concrete permitted trace per failure class. Spec non-vacuity: `exact1_not_faithful`, `exact2v1_not_faithful`, `exact2v23_not_faithful`. `exact1_class_a_title_memory_right` shows that a title-memory-only spec would pass EXACT=1, so the spec also observes GPU loads. |
| S3 | done | TWIN-EXACT-2 as proposed (v2.3) is NOT provable. The smallest counterexample found is `trD`, 8 events (minimality not proved): the deferral rule leaves the title reading a stale byte after a tell. The smallest fix is F1-F4 (section 2). The fixed algorithm `ownPub` is PROVED: `ownPub_faithful` / `ownPub_correct`, no sorry. Both witnesses are kept: each `ownPub_class_*` theorem is a reachable satisfying run, and each `exact*_class_*` theorem is a violator. Assumptions are in section 5 with labels. |
| S4 | done | Section 7: each model event mapped to its Rust site (file:line checked in `build-twin-exact2` at d47fa02dc and `build-heap-hooks` at 608bd2f41), plus property checks. L5 not claimed. |
| S5 | done (proof), see A1 | OWN-PUB, numbered steps R1-R8 in section 2. All five classes reproduced in section 3. `ownPub_correct` excludes every class under assumptions A1-A6. **A1 (every GPU store is declared) is MEASURED VIOLATED by today's declaration sites** (UNHANDED 81.4 B a frame, run 20261206-224641; 45.1, run 20261206-232116). The guarantee therefore holds for the Rust only once R8 is met. |
| S6 | done (specs; Rust bodies not written, nothing run) | Section 6: every invariant I1-I8 and every step R1-R8 maps to a code site and a named regression test with its must-fail case. No cargo was run: the game was up and the brief allows exact specs. |
| S7 | done | `Arch6Owed.lean`: `owedPub_correct` / `owedPub_exact` PROVED. Counterexamples show that "every write before host execution" is the wrong spec in both directions (`hostExec_spec_too_weak`, `hostExec_spec_too_strong`). The late step is necessary (`late_step_needed`). A page copy in place of an exact send loses card bytes (`pageCopy_loses_card_write` against `exactLateSend_keeps_card_write`). Coordination with HEAP-HOOKS-7: their owed rule is the same rule (section 4); one hazard and one open assumption go to them. |

Hand-back record owed by the harness, "branch queued on the merge train": **no branch.** The deliverable is Lean files in `W\lean`, which is not a git repository, plus test specs. No Rust was changed, so there is nothing to merge. I recommend the assigner record this item as not applicable; that decision is the assigner's, not mine.

## 2. THE ALGORITHM: OWN-PUB (role C, what the Rust must do)
TWIN-EXACT-2 v2.3 is kept with four fixes (F1-F4), each fixing one counterexample:
- **R1 (F1) Physical key.** Each twin part and its record is keyed by PHYSICAL page, not by title address. Every alias of one physical page shares one twin part and one record (MEM-A16). Must-fail: `ownPubByAddr_fails_alias`.
- **R2 (F4) Record at creation.** The record is made WITH the twin, for every byte (twin = record = title at `make`). It is never created lazily at the first send. Must-fail: `ownPub_needs_creation_records`, `exact2v23_class_c_unsent`.
- **R3 Exact send at sync** (kept from EXACT=1/2). At each submission's boundary, every watch-named byte whose title value differs from the record (A != R) is sent: twin := A, record := A. A same-value store (A = R) is correctly not sent. The record is never replaced where the card holds unpublished bytes (`sync_keeps_card_bytes`).
- **R4 Late sends are exact sends.** Any late publication (HEAP-HOOKS-7 `patch_owed`) is the same R3 send: per byte, compared against the record, record updated. It is NEVER a whole-page copy from title to twin. Must-fail: `pageCopy_loses_card_write`.
- **R5 Declared book before the card runs.** Each flight's declared writes are entered in the book before the card can execute it (kept; `flight_numbered`).
- **R6 Land only after the flight's own fence** (kept from v2.1: `wait_fence`). Must-fail: `ownPubNoFence_fails_e`, `exact2v2_class_e`.
- **R7 (F2, F3) Publish every declared byte.** At a landing, publish EVERY byte the flight declared where the card changed it (T != R) and title memory still holds the record (A = R): title := T, record := T. This happens even when another flight still in the air declared the same byte (**no deferral**). It covers the whole twin population, not only ARG_PARTS. Then tell. Must-fail: `ownPubDefer_fails_overlap`, `exact2v23_class_a_outside_args`.
- **R8 (assumption A1 made true) Declarations are complete.** Every GPU store into the twin lies inside its flight's declared writes. Today this is NOT met (UNHANDED). Until it is met, the code must count stores outside the declared writes and refuse role C for those ranges, or route them to a plain copy. Must-fail: `ownPub_fails_undeclared`; `undeclared_not_permitted` shows that the theorem is conditional on A1.

Answers to the four route questions (CONDUCTOR ARCH-6), all PROVED:
- Q1, who owns the latest bytes: the twin where T != R, title memory elsewhere (`Inv.ref`). The card owns a byte only through an unlanded flight that both wrote and declared it (`Inv.owner`).
- Q2, which version a submission sees: the GPU-load case of `step_inv`. Each load returns the single copy.
- Q3, when GPU writes become CPU-visible: at the flight's landing after its fence, before the tell (`land_publishes_declared`, `agreed_title_latest`).
- Q4, when an old version may be reused: the record is replaced only where the card holds nothing unpublished (`sync_keeps_card_bytes`, `card_quiet`).

## 3. The five failure classes (each a concrete permitted trace, checked by `decide`)
| class | trace | EXACT=1 | EXACT=2 v1 | v2 | v2.3 (head) | OWN-PUB |
|---|---|---|---|---|---|---|
| (a) same-value CPU reset after a GPU write | `trA` | FAILS `exact1_class_a` (card reads 9, console 0: the lost reset that made counts grow; run 20261206-204016) | n/a | n/a | escapes inside ARG_PARTS (`exact2v23_class_a_escapes`, publication made the reset a change); FAILS outside ARG_PARTS (`exact2v23_class_a_outside_args`) | correct (`ownPub_class_a`, `_outside_args`) |
| (b) stale GPU data over a newer CPU store | `trB` (= `trD` + reset + land 2) | fails at the `trD` prefix | n/a | as v2.3 | FAILS `exact2v23_class_b`: the deferred 9 is published over the title's reset; title and next card read 9, console 0 (indirect-argument corruption shape) | correct (`ownPub_class_b`) |
| (c) partially written / placed ranges | `trC`, `trUnsent` | escapes `trC` (never publishes) | FAILS `exact2v1_class_c`: 0x5A creation image put back over the title's 0 (run 213224 shape) | as v2.3 | escapes `trC`; FAILS `trUnsent` (`exact2v23_class_c_unsent`: unknown byte never published) | correct (`ownPub_class_c`, `_c_unsent`) |
| (d) overlapping submissions | `trD` | FAILS `exact1_class_d_overlap` | n/a | FAILS `exact2v2_class_d_overlap` | FAILS `exact2v23_class_d_overlap` (deferral; the smallest v2.3 counterexample found) | correct (`ownPub_class_d_overlap`) |
| (d) physical aliases | `trAlias` | FAILS `exact1_class_d_alias` | (same key) | (same key) | FAILS `exact2v23_class_d_alias` | correct (`ownPub_class_d_alias`) |
| (e) publication before the fence | `trE` | n/a (no publication; also fails (f)) | FAILS `exact2v1_class_e` | FAILS `exact2v2_class_e` | refuses the step (`exact2v23_class_e_refused`) | refuses (`ownPub_class_e_refused`) |
| (f) card write never CPU-visible | `trF` | FAILS `exact1_class_f` | | | escapes | correct |

The run 20261206-204016 hang is reproduced as its CAUSE: class (a), a lost reset, so the count grows. The GPU hang at 1.2 M groups that follows is not modelled.

## 4. S7: owed writes (with HEAP-HOOKS-7)
- **What is owed.** Each submission has one boundary: its Execute call / put (CP-A25, WT-A19), or the meet of the title wait that holds it (CP-A1, GX-A17: "a wait is a refresh point"). It is owed title memory as it stands at that boundary. A store after the boundary to a cell the list reads is a title race: the contract promises nothing (`Allowed` = owed value plus racy stores). If the title keeps CP-A25, the read is exact (`owedPub_exact`).
- **`owedPub_correct` (PROVED).** Sync at the boundary. The card reads an allowed value if no late-named store is pending at the boundary, or if a late publication runs between the boundary and the card's read.
- **Why "every write before host execution" is the wrong spec**, both directions PROVED by `decide`:
  - **Too weak** (`hostExec_spec_too_weak`). A list waits on the card for a value. Host execution starts, the title then stores the data and the value, the wait is met. A refresh at host execution satisfies the host-exec spec and reads 0, but the owed value is 5. The host-exec spec accepts a real violation.
  - **Too strong** (`hostExec_spec_too_strong`). A store after the put is not owed. OWN-PUB reads the owed value, which the contract allows; the host-exec spec would demand a late publication that no submission is owed. This is the late-page cost: some of the measured late pages may be in this class (GUESS, not measured).
- **HEAP-HOOKS-7 check** (`build-heap-hooks` 608bd2f41, `heap_events.rs` L2713-2795 `owed_pending_in`, `heap_twin.rs` L3936 `patch_owed`, called at `host.rs` L13571). Its owed rule (first naming since the last take `< put`; held means synced after the wait's release) IS the model's boundary rule. Two findings for HEAP-HOOKS-7:
  1. **Page-copy hazard.** `patch_owed` uses `copy_up`, the sync's own send. With `VICTORY_TWIN_SYNC_EXACT=0` that is a whole-part copy. A part that the card of an in-flight flight wrote then loses the card's bytes (`pageCopy_loses_card_write`, class (b) reversed). Under EXACT=1/2 it is a compared send (safe per R4 only once R1-R3 hold). Requirement: the patch must use the R3 exact send, or refuse parts with a twin-writing flight in the air.
  2. **Naming proxy, assumption A6 (U_Lim).** The patch uses naming time as a stand-in for write time. A write that ended before the put but was named after it is owed yet classed not-owed. The model's `storeLate` shows that such a write is lost unless a late send runs before the card's read (`late_step_needed`). That every owed write is named before its put is their CODE argument, not measured. Test spec T-S7c below.
- **Not modelled:** cached non-coherent memory (CP-A7 / MEM-A27), where the boundary is the write-back, not the store (U_Lim).

## 5. Assumptions (none is a hardware axiom; no new Lean `axiom` was added: all are hypotheses of the theorems)
| id | assumption (where in Lean) | label | evidence |
|---|---|---|---|
| A1 | every GPU store lies inside its flight's declared writes (`rulesDecl`) | U_Lim, MEASURED violated today | UNHANDED 81.4 B/frame run 224641, 45.1 run 232116; `ownPub_fails_undeclared` shows it is load-bearing |
| A2 | the title keeps CP-A25 / GX-A10 / GX-A12 by actual footprint (`ok` cpuStore / cpuLoad) | U_Lim (title's contract duty; GTA's conformance not measured) | contracts CP-A25, GX-A10, GX-A12 |
| A3 | the write watch names every title-changed byte before the next sync (`Inv.watch`, PB-22). Under take it can be late; S7 covers that case | U_Lim | HEAP-HOOKS take "SEEN ONLY" 7-30 pages a frame, run 131932 |
| A4 | a fence value reached means the flight's GPU stores are visible to the CPU (`fence` before `land`) | U_Lim (documented D3D12 fence semantics, not measured here) | GX-A12; `wait_fence` host.rs L4608 |
| A5 | a flight touches only twin bytes in the spans (`Inv.served`); byte-granular compare and publication | I_Lim (code chooses spans / 4 KiB parts) | `served()` heap_twin.rs L3011, `changed_runs` L3999 |
| A6 | every write ended before a boundary is named before that boundary, or a late send runs before the card's read (S7 hypothesis) | U_Lim | heap_events.rs L2713 comment (CODE argument) |
| A7 | coherent / write-combined memory only | U_Lim | CP-A7, MEM-A27 |

## 6. Invariant / step -> Rust requirement -> regression test (S6; specs, not yet written)
| proof item | requirement (code site) | regression test (must-fail case) |
|---|---|---|
| I1 `known` + R2 | records exist for every byte from `make` (`heap_twin.rs` L2509 `make`; `Rec::new` L3864, `is_known` L3868) | `t_records_made_with_the_twin`: card writes a never-sent byte, landing publishes it. MUST FAIL with lazy records (`ownPub_needs_creation_records`) |
| I2 `ref` / Q1 | twin != record means the card owns the byte (`publish_part` L4754) | `t_owner_is_twin_iff_card_changed`: property test over random traces of the 8 events, using the model's reference as the oracle |
| I3 `owner` + R5 | card ownership only via an unlanded, declared flight (`flight_numbered` L4480, book `IN_AIR` in `landed` L4499) | `t_card_write_without_flight_is_counted` (UNHANDED observer fires). MUST FAIL if `ownPub_fails_undeclared`'s trace is accepted silently |
| I4 `quiet` / `sync_keeps_card_bytes` + R3 | the sync never replaces a card-changed unpublished byte (`send_part` L4094, `changed_runs` L3999) | `t_sync_keeps_card_bytes`: flight writes 9, title stores a neighbour byte, sync, land; title reads 9 |
| I5 `watch` + A3 | every title store is named before the next sync (`sync` L2908, `watch::parts_written` L3663) | existing `the_sampler_counts_a_write_while_queued_and_its_control_fires` L7011; add `t_unnamed_store_is_counted` |
| I6 `served` + A5 | flights touch only spans (`served` L3011; `declares` shadow.rs L7188) | existing `observer_counts_gpu_read_only_bytes_inside_the_spans_only` L6912 |
| I7 `lanFen` + R6 | land after own fence (`wait_fence` host.rs L4608 before `landed` at host.rs L11545 Relay, L12429 Settle, L11955 / L12189 Unsent) | existing host.rs L3382/3387 asserts; add `t_land_before_fence_is_refused` (trace `trE`; MUST FAIL without the guard, `ownPubNoFence_fails_e`) |
| I8 `tolLan` | tell after landing (relay / settle order, host.rs L11545 / L12429) | `t_tell_after_publication`: title sees the card's byte at the tell |
| R1 physical key | key twin parts and records by physical page (`part_of` L2237; `Rec` L3850); aliases share one | `t_alias_reads_card_write` (trace `trAlias`). MUST FAIL keyed by address (`ownPubByAddr_fails_alias`). Existing `alias_groups_join_shared_bytes_only` L7119 is related but does not cover it |
| R7 no deferral | delete `subtract(mine, others)` in `hand_now` L4578 / `subtract` L4410 for publication | `t_overlap_publishes_at_first_landing` (trace `trD`) and `t_no_stale_over_reset` (trace `trB`). MUST FAIL with deferral (`ownPubDefer_fails_overlap`, `exact2v23_class_b`) |
| R7 whole population | publish outside ARG_PARTS (L3958 `ARG_PARTS`, `note_arguments` L3971) | `t_reset_outside_args_delivered` (trace `trA` on `wArgs`). MUST FAIL ARG_PARTS-only (`exact2v23_class_a_outside_args`) |
| R3 same-value | same-value store after a GPU write is delivered (EXACT sends) | `t_same_value_reset_after_card_write` (trace `trA`). MUST FAIL under EXACT=1 (`exact1_class_a`) |
| R4 / S7 page copy | `patch_owed` (build-heap-hooks heap_twin.rs L3936) uses the exact send | `t_late_patch_keeps_card_bytes` (preP + page copy + restP). MUST FAIL with a whole-part copy (`pageCopy_loses_card_write`) |
| S7 `owedPub_correct` | late send before the card's execution for owed pages (`owed_pending_in` heap_events.rs L2761; host.rs L13571) | existing `the_owed_patch_closes_the_gap` / `with_the_patch_off_the_owed_page_is_missed` (heap_events.rs L5739 / L5746) = `late_step_delivers` / `late_step_needed` |
| S7 boundary = meet | held submissions refresh after the wait's release, never at host execution start | `t_held_list_sees_write_before_meet` (`hostExec_spec_too_weak`). MUST FAIL refreshing at Execute |
| S7c A6 | an owed write named after the put is detected | `t_write_before_put_named_late_is_owed`: count it; a nonzero count is a positive control, not a pass |

## 7. S4: event -> code site (build-twin-exact2 d47fa02dc unless noted)
- cpuStore: the title's own store; named by the watch at `sync` L2908 via `watch::parts_written` L3663. Hooks (take) in build-heap-hooks `heap_events.rs`.
- submit: `host.rs` L12987 `heap_twin::sync()` on the submitting path. Declared writes: `List::heap_twin_writes` host.rs L2189, `flight_numbered` heap_twin.rs L4480 (host.rs L11948 / L12187).
- gpuStore / gpuLoad: the card's shaders. Declaration site `declares` shadow.rs L7188.
- fence: `wait_fence` host.rs L4608 / `wait_fence_value` L4587.
- land: `landed` heap_twin.rs L4499 -> `hand_now` L4578 -> `hand_back` L4681 -> `publish_part` L4754. Sites: Relay host.rs L11545, Settle L12429, Unsent L11955 / L12189.
- tell: after `landed` at the same relay / settle sites.
- record: `Rec` L3850; deferral `subtract` L4410; population `ARG_PARTS` L3958; EXACT switch `TWIN_SYNC_EXACT` L3761.
- late publication (S7): build-heap-hooks `patch_owed` heap_twin.rs L3936, `owed_pending` heap_events.rs L2744.
- Property-check list for the implementer: drive the eight events in random order on a fake twin, with the reference machine (one copy per physical cell) as the oracle. Every load must equal the oracle. Seed traces: `trA`, `trB`, `trC`, `trD`, `trE`, `trAlias`, `trUnsent`, preP/restP.

## 8. Not proved / limits
- L5 (the Rust refines the model), L6 (hardware). The 4 KiB part granularity and the canary / observer machinery are not modelled. A2-A7 are not established.
- A1 is measured false today, so OWN-PUB's guarantee does not yet transfer to the running code (R8 is open work for the implementer).
- v2.2's GPU-read-only exclusion is not modelled: on permitted traces no GPU store reaches it.

## 9. Sources
Code graph used first (graphify-code: heap_twin `landed` / `publish_part` / `Twin` sites); lines then checked with rg in the two worktrees. Contracts: CP-A1, CP-A7, CP-A25, GX-A10/A12/A17, LD-A1, MEM-A16/A27, WT-A19 (docs/contracts). The kit graph was not queried this session: the contract rows already carry the kit citations. Exa was not used: no D3D12 or Lean question was open after the build.
