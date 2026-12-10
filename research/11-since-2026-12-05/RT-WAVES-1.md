# RT-WAVES-1: dependent builds in one host RT batch, the compacted-size slot, a hang diagnostic (2026-12-06)

Agent: Opus 5.5 (RT-WAVES-1). Brief: `notes\process\WHIPLASH-PORTS-BRIEF.md` sec. RT-WAVES-1; source finds R1, R2 (and R4) of `notes\upstream\WHIPLASH-HUNT-1.md`.
Branch `max/rt-waves` (worktree `W\build-rt-waves`, from integration 14d43b85a). No game launched. Nothing ported from Whiplash: the code is our own (their `hwrt.rs` waves idea, `sizes.rs` idea only; no lines copied).
Labels: MEASURED / CODE / KIT / EXA / CLAIM / GUESS; "cannot" carries H_Lim / I_Lim / U_Lim.

## Switches (all new, all launch-time, all default off = old path)

| switch | values | default | what |
|---|---|---|---|
| `VICTORY_HOST_RT_WAVES` | `count`, `1` | 0 | (a) R2. `count`: classify every build of a host RT batch phase against the earlier builds of its wave; nothing recorded changes. `1`: also a UAV barrier before each dependent build. Needs `VICTORY_HOST_RT=shadow` (the only mode that builds host structures). |
| `VICTORY_BVH_SIZES_BOUND` | `count` | 0 | (b) R1 count only: compacting copies whose compacted-size ask had not landed. Copies are seen only with `VICTORY_HOST_RT=count|shadow`. No `=1` (bound) mode built. |
| `VICTORY_HANG_DRED` | `light` (= `1`), `faults` | 0 | (c) device-removed data (DRED) in ANY build. The existing `VICTORY_D3D12_DRED` is compiled out of the integration exe (CODE: `host.rs dred_on/dred_light/dred_faults` are `cfg!(feature = "diagnostics") && ...`; `merge_train.py` BUILD = `cargo build --release -p victory -p mangrove`, no features). With it, a removal logs the page-fault VA + allocation names (both), the breadcrumb progress of every list and the stopped command's op (`light`), plus the last 8 host RT batches recorded (frame, bottom / top count, dependent pairs, barriers added). |

Off-path proof (CODE): waves: `classifies()` false => `waves` is `None`, the build loop records the same calls in the same order (`SourceAccelerationStructureData` computed by the same expression, hoisted); sizes bound: `on()` false => `asked` / `copied` return at once, no host step added; hang: `hang_dred()` None => the three `dred_*` functions return what they did.

## (a) R2: dependent builds inside one batch

What our code does (CODE, `hostrt/build.rs record_builds`): step 3 prepares jobs in order (bottom levels first) and **puts each record into `records()` as it goes**; a later job of the same batch looks up `existing = records().get(job.dest)` and `source = records().get(job.source)`, so it can get the buffer of an earlier job of the same batch. Step 4 records all bottom levels, one UAV barrier, all top levels, one UAV barrier. So two builds of one phase with:
- the same title destination and a buffer large enough => the same host buffer written twice, no barrier (write after write);
- an update whose source is an earlier job's destination => it reads a buffer an earlier build of the phase is writing (read after write);
- a destination equal to an earlier job's update source (the `reuse` filter only excludes the job's OWN source) => written while an earlier build reads it (write after read).
DXR needs a UAV barrier between a build that writes a structure and an operation that reads or writes it (EXA: DXR spec, "Synchronizing acceleration structure memory writes/reads", and the update-source overlap rule = RT-A2). A top level never shares a phase with bottom levels (always a barrier between: CODE), so "top built with a bottom it names and no barrier" is 0 by construction (the line prints how many batches had both levels).
Whether the title ever puts such a pair in one batched call: U_Lim (that is what `count` answers).

The classifier works on host buffer addresses (`Buf.gpu`; every structure buffer is its own committed resource, so equal start = same buffer, different = disjoint: CODE `dest_buffer` / `card_buffer`). An in-place update (source == dest) alone is independent.

Line (every 120 frames, after the `host ray tracing (shadow)` line, and at exit):
`host rt waves (count|1): over N frames, batches B (with dependents D, with both levels L: always a barrier between the levels), builds X = independent I + dependent waw W + raw R + war A + unaccounted 0; barriers added K; control ok`
- `NOT EXERCISED: no batch recorded in the window, not zero dependents` when B = 0.
- control = the classifier run once on a known pair of each kind at the first batch (`ok` / `FAILED` / `not run`).
- With `1`: `barriers added` = W + R + A (each dependent build starts a new wave).

## (b) R1: is the compacted-size race reachable with host RT on?

**Yes (CODE).** Host RT is additive: the four builder imports go through thunks that call the console DLL exactly as the title did and then report (`hostrt.rs` module doc; `after_build`, `after_copy` run after the DLL answered). The console builder's programs (including the one-thread program that stores a compacted size) are still dispatched on the console path (`memory.rs ready`, `asks_size`), and the title still reads the slot on its CPU and sizes its compacting copy by it. Nothing on the host RT path touches the slot. The HOST structures are immune: a host compact copy is recorded as a CLONE of the host source, sized by the host source buffer (`record_copy`: `dest_buffer(..., src.buf.size)`; `S::CopyCompactAsClone`), never by the title's number. What stays exposed is the CONSOLE structures in title memory (a too-small place => the DLL's copy writes over the neighbour), walked by every ray site that is not replaced by host rays with `RT_SITES=host`, and read by the DLL's later top-level builds (TAPU, RT-A18).

`VICTORY_BVH_SIZE_COPY=1` (set by `Play-best-base.cmd` / `Play-mangrove.cmd`, so in run 165544 too, per MAX 18:58) does NOT close this race (CODE `host\place.rs:342-383`): it makes a GPU copy of the size inside the same list take the card's value at its place, and defers a small copy into CPU-only memory to after the list ran. It does nothing for the title's CPU reading the slot before the asking submission finished, which is the race light-11 measured (99 of 230 copies, `memory.rs:865`). `VICTORY_BVH_SIZES_WAIT=1` was tried for that and did not help (light-15, MEASURED then: 33 of 154 still stale, 109 vs 90 ms). So the hunt note's "both answers OFF" is wrong for SIZE_COPY, but the conclusion "race open in the measured config" stands (CODE; how often: unmeasured).

Built: `VICTORY_BVH_SIZES_BOUND=count` (`crates\victory-gpu\src\sizebound.rs`, hook in `memory.rs ready` beside `size_page`, and in `hostrt::after_copy` for mode 1):
- at each compacted-size ask (mode 1 of the size program) recorded into a list: a ticket set at that list's submission (host step, our memory only);
- at each title compacting copy (DLL copy, mode 1) of structure S: S's latest ask is landed (its submission finished: `host::submissions().1`), in flight, unsubmitted, or not seen.
Line every 120 frames:
`bvh sizes bound (count): over N frames, compacted-size asks Q, compact copies C = landed L + STALE (in flight F + unsubmitted U) + no ask seen Z + unaccounted 0; asks forgotten (cap) G`
- `NOT OBSERVED` when `VICTORY_HOST_RT` is off (the copy thunks are not bound: zero copies would be no observer).
- `ASK OBSERVER SILENT` when copies came but no ask at all was matched in the window.
- Caveats: "landed" = the asking submission finished; that the value then is in title memory is the memory module's rule (CODE, not checked per slot). Z large would mean the size program's structure address and the copy's source are not the same key (U_Lim until seen; both are masked to 40 bits).

## (c) hang diagnostic

Ours already had DRED (`VICTORY_D3D12_DRED` = full / `light` / `faults`, `host.rs` ~1607 settings, `removal_data` ~13439 report) but only in diagnostics builds (CODE above): **the integration exe that hung in 165544 could not have named the operation.** `VICTORY_HANG_DRED` turns the same settings and report on in a release build (light: breadcrumbs + page faults; faults: page faults only; no markers, no texts, so no per-command formatting; list names are diagnostics-only so the stopped list is named by its index / breadcrumb op). Cost: CLAIM (Microsoft) auto-breadcrumbs are cheap but not free; `faults` is near free. NVIDIA Aftermath (CNF `aftermath.rs`): not ported (needs the user's own Aftermath DLL; DRED first, I_Lim).

## Contract map

| claim | rule | status |
|---|---|---|
| a dependent build pair needs a barrier between; update source = dest or disjoint | RT-A2 (kit, L), RT-A16 (EXA, PC spec) + DXR spec sync section (EXA) | `1` keeps it on the host; today's phase layout may break it inside a phase (count says) |
| top level after the bottom levels it names | RT-A16 | kept (always a barrier between phases, CODE) |
| title reads the compacted size to size the copy | RT-A11 (kit) | the race: the value can be read before it lands (ours, an emulation timing fault, not a kit rule) |
| title-visible size never smaller than the console structure's need | RT-D8 (open, S2) | count stage changes no title-visible value; a bound (`=1`) would write a title-visible number: S2 territory, needs the user's sign-off; NOT built |
| order of builds inside one console batched call | SILENT in RT.md (kit graph query on batched builds: no ordering promise found; U_Lim) | waves keep the title's order, only add barriers |
| the host-side barrier / DRED changes | host only, nothing title-visible | SILENT (no title rule touched) |

## The ONE run arm

Measured config + the three switches, one launch (Series X, `VICTORY_HOST_RT=shadow`, `VICTORY_RT_SITES=host`, `VICTORY_HOST_RT_BARRIER_FIRST=1`, DLSS balanced, the rig's `VICTORY_BVH_SIZE_COPY=1` as launched), plus:
`VICTORY_HOST_RT_WAVES=count` `VICTORY_BVH_SIZES_BOUND=count` `VICTORY_HANG_DRED=light`
Answers (grep the run's victory.log):
- `host rt waves (count)`: dependent waw / raw / war > 0 => R2 is real here, next arm `VICTORY_HOST_RT_WAVES=1` (barriers added = that sum, frame time cost to read off the same line window); all 0 with batches > 0 and control ok => R2 is not our hang (for this scene).
- `bvh sizes bound (count)`: STALE > 0 => R1 is live with host RT on; its share of compact copies is the number to beat with a bound (S2 sign-off first).
- If the device is removed: `device-removed data; page fault at ... ; breadcrumbs ... ; a list stopped at command N of M (op K)` and `host ray tracing at the removal; last host structure batches recorded: [...]`. Op K = the D3D12 auto-breadcrumb op (a build of a raytracing structure / a copy / a dispatch).
Lines come from the first world frames on (asks and copies come with streaming; batches every frame with RT on). 2-3 minutes in the world answers (a) and (b); (c) only matters if a hang happens (1 in 5 launches MEASURED 12-06).
Note `VICTORY_HANG_DRED=light` may cost frame time (breadcrumbs on every list): do not read ms/frame from this arm; it is a diagnostic arm. Drop it if the arm is also to be timed.

## Tests (module only, through tools\lock)

MEASURED (toolsock test, 19:00): 10 passed, 0 failed (`cargo test -p victory-gpu --lib -- waves sizebound`); the first try failed my own wrong expected wave count (4 vs 3), test fixed, planner unchanged. Tests: `waves_parse`, `waves_hang_dred_parse`, `waves_control_finds_every_kind`, `waves_dependent_pairs_found_and_split` (must-fail: today's in-phase order holds waw / raw / war, the planner names each, and with a barrier before each dependent build no wave holds a pair), `waves_in_place_update_alone_is_independent`, `waves_line_accounts_and_says_not_exercised`, `sizebound_parse`, `sizebound_stale_versus_landed` (must-fail: unsubmitted / in-flight asks are stale), `sizebound_cap_forgets_oldest`, `sizebound_line_accounts`.

## Not verified

- Nothing ran in the game. No line above has been seen in a log yet.
- The barrier in `=1` is a global UAV barrier (null resource), as the existing phase barriers; cost per added barrier unmeasured.
- The size program's structure address == the copy's source address: assumed (Z in the line checks it).
- DRED via `D3D12GetDebugInterface` in a release build without the SDK layers: the settings interface is in the core runtime (EXA / CLAIM, Microsoft docs); the code warns `crash tracing asked for and not there` if not.
- No Whiplash code was read beyond the hunt note's description; ideas only.

Sources: code graph: the MCP server answered, but the brief-named snapshot graph is stale / missing (hunt note), so code read in the worktree at the named lines; notes: grep of WORKBOARD / MAX-*.md for the switch names (none judged; 18:58 MAX correction on SIZE_COPY used); contracts: `docs\contracts\RT.md` RT-A2, A11, A16, A18, D8; kit: graphify-kit query on batched builds / order (no ordering promise found); Exa: DXR spec synchronization section and update-source overlap rule.
