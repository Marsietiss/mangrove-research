# MAX-BATCH7PORTS-1 (2026-11-30)

Branch `exp/max-batch7ports`, worktree `W\build-max-batch7ports` (own target dir), from exp/max-batch6 6f5337409. Tip **40e1e6bc3**. Not pushed, no exe built, no game run.

| commit | what |
|---|---|
| a68a10323 | item 1: section heap opened on a view (VICTORY_SECTION_BY_VIEW, launch, default ON) |
| 39b50559d | menu lines for the 6 batch6 stream switches (they were only in the batch6 working tree; `perf_switches_match_their_module` failed on 6f5337409 for map_first) |
| 40e1e6bc3 | item 3: Batch::title_written_at (VICTORY_WRITTEN_AT, live, default 0) |

Item 2 (#3648): **not ported**, because our tree does not have the code it fixes (see below).

Kit: GDKX 10.0.26100.9661, docs root `[kit-docs-root]/`.

## Item 1: #3650 part 1, the section heap (happyrain01)

**Kit (contract):**
- `[kit-ref:01f50c50]` and `..._openexistingheapfromaddress_public.md` call both openings special-purpose diagnostic heaps that can outlive a GPU fault or a device removal. The ordinary console path for title memory is different: `[kit-ref:e9704767]` maps physical pages, and the GPU reads those same pages. Nothing outlives the title.
- A heap on the section that keeps its commit after the process ends is our deviation, and the "can persist" wording fits it. A heap on a view shows the same pages and does not outlive the process. **The port moves us toward the contract.**
- Kit silent on commit charge.

**Our exposure:**
- `From::Section` is only reached by the in-place probe (`VICTORY_INPLACE_PROBE`).
- On Windows, xmem makes the page pool `SEC_RESERVE` (xmem.rs:999, `SEC_COMMIT` only on Wine), which no heap accepts.
- We have no renderer port or `VICTORY_PORT_SECTIONS` (the fork's leaking caller).
- **So normal game runs here do not leak the ~4.7 GB. The 16 GB / LLVM-OOM symptom from the PR is not ours today.** The switch protects the probe and any later port of the section heaps.

**Port:**
- `inplace::open_section(device, section, by_view)`. With by_view, it maps the whole section, calls `OpenExistingHeapFromAddress` on that view and keeps the view in `SECTION_VIEWS`. `section_view_gone` unmaps it through `host::retire`.
- If the view is refused (over 4 GiB, or reserved pages), the view is unmapped and the open fails. It never falls back to the old call.
- The probe takes the mode as a parameter and unmaps after each heap. A new probe line counts heaps of each kind with their MB.
- `title_memory_section_gone` is unchanged: no title-section heap exists here.

**Tests:**
- `inplace::tests::warp_a_section_heap_on_a_view_shows_what_one_on_the_section_shows`: ok. Both modes give identical answers: GPU reads the view, CPU reads the GPU write, a guard does not stop the GPU, the heap outlives the title view, a reserved section is refused. Our views are gone afterwards.
- `warp_probe_...`: ok.
- `inplace::tests::section_heap_commit_after_the_process_ends` (ignored; child processes on **this RTX 5080, driver 616.56**, 256 MiB section; system commit before and after each child exits):

  | child | commit left after exit |
  |---|---|
  | no heap | -9 MB |
  | heap on a view | -19 MB |
  | heap on the section (old) | **+239 MB** |

  The leak reproduces on our card, and the view path removes it. Because both tests passed, the default is ON, as in the PR. Note: this one measurement left ~239 MB of commit on this PC until reboot.
- Way back: `VICTORY_SECTION_BY_VIEW=0`.

**Judge plan:** nothing to see in a normal run, since the code path is not reached. Only with `VICTORY_INPLACE_PROBE=1`: the line `in place probe: heaps on sections since the start: N on a view ...` should show 0 on the section. "a section made committed (OpenExistingHeapFromAddress on a view ...): ok" plus the VERDICT line should read all true. No run needed for this item alone.

## Item 2: #3648, compile deferral as a thread-local (ghptc)

**Kit (contract):**
- `[kit-ref:04cf228e]` (return value) and `..._creategraphicspipelinestate_public.md`: creation returns a made pipeline or an HRESULT, synchronously.
- `[kit-ref:82164d29]`: console pipelines are compiled or serialized at build time.
- Kit silent on skipping a pipeline the title made. Any permanent drop is our deviation: a compile may pause a draw but never drop it.

**Our shape:**
- **No memguard.rs, no compilemem.rs, no `DEFERRED` thread-local, no `take_deferred` / `refusal`** anywhere in crates/ (grep). The only similar thread-local is `residency.rs:506` STAGING_DEFERRED, which is texture staging and unrelated.
- Nothing in our tree can leave a pipeline un-made through that bug, so there is nothing to port.

**What "N dropped without a host pipeline (0 being made)" is here:**
- Source: host.rs ~14147.
  - `dropped` = `draw::take_dropped()`, the DROPPED counter in draw.rs:1262, incremented at draw.rs:4070/4076/4089/4107/4145/4647/5231/5367.
  - `making` = `pipeline::making()` = make::WAITING. It is +1 when a pipeline first leaves NOT_QUEUED and -1 when a worker finishes. Every `ready()` queues before it waits, so **"0 being made" really means no pipeline is pending**. No stuck-but-makeable state was found; the gate and hole logic only decides whether a draw waits.
- DROPPED counts more than missing pipelines:
  - 4070: VICTORY_SKIP_PIPELINES.
  - **4076: a ray-tracing structure-builder dispatch while the builder is off** (`builder_runs()`, pipeline.rs:629-637: off unless VICTORY_BVH_BUILDER=1).
  - 4089: no host pipeline.
  - 4107: bind failed.
  - 4145: split dispatch over the host limit.
  - 4647 / 5231 / 5367: `!ran` from prepare_for. That covers no pipeline, wrong kind, bind failure (no free table slots, no view heap, root SRV/UAV) and an index buffer with no shadow.
- Never-made paths:
  - `made` OnceLock set to None (make.rs:193-215). It is never retried. The causes are a caught panic, a refuse() reason ("no host pipeline: ... (logged once)"), a translation failure, a refused root signature, or "host pipeline refused" (compute/graphics/mesh).
  - `left_out` (make.rs:87-121): RT resolve unless BVH_BUILDER / RT_RESOLVE, WATER_TRANSMISSION=0, ACTIVATE_RAYS=0. These are never queued.
- **Measured from existing diag logs** (bvh-runs\20261130-021007-max-stretch-series-s-play, 002325 and 003200 lean-diag): per 5 s window, `dropped N` = "a stage of the ray-tracing structure builder, which is off" (70.6-137.3/frame) + "refused [compute 02384a60fda6f2d0]" (1.0/frame). Example: 138 = 137.3 + 1.0.
  - **No graphics draw is in DROPPED.**
  - The "707 indirect" count matches "shades ray-tracing hits without BVH, left out". That counter is separate.
  - The 160-190 seen in lean exes is very likely the same builder-off dispatches, since that number moves with the scene.
- So the rear hatch is **not** explained by DROPPED.
- Compute 02384a60fda6f2d0 is refused once with E_INVALIDARG (`host pipeline refused ... 0x80070057`). It is deterministic, so retrying does not help. Next step is a debug-layer run, or VICTORY_SHADER_SAVE_ONLY=02384a60fda6f2d0 + VICTORY_SHADER_SAVE and the validator offline.
- **Hatch candidates, not counted by DROPPED:**
  - a vertex slot with no shadow, drawn with an empty view (draw.rs ~2114-2120; needs VICTORY_FLICKER_LOG=1, grep `vertex_shadow_missing_drawn`);
  - a graphics bind or index failure (made pipeline, no reason line; leftover = dropped minus the listed reasons while the SUV is on screen; once-lines "descriptor table found no free slots", "reads title memory by address without a view heap", "a shader reads a root view the title did not set");
  - [cool_fox #178](https://github.com/DoubleGhosty/cool_fox/issues/178) two-pass meshlet culling holes (scout 0515 pick 4).
- **Judge plan (hatch):** diag exe, seated in or beside that SUV, VICTORY_FLICKER_LOG=1, with a frame capture. The answer comes in the first 5-10 s of reason lines once the car is on screen. Stop then.

## Item 3: #3524, title_written_at (Maverick0351a)

The brief named **8e374f6**, but that commit is the "graduate verified-clean pages after 8 landings" part. It needs CARD_STEPS_LEARN / put_off / late fills, which we lack, so it was not ported. `Batch::title_written_at` is in the PR's commit **a8ef506**, which is the one ported. The PR's 151-172 -> 33-42 ms figure is for both together; a8ef506's own share is unmeasured.

**Kit (contract):**
- `[kit-ref:0238014e]` and `[kit-ref:2ab7229e]` (as mined in MAX-GDKX-TRACKING-1 s1.3): a CPU write becomes GPU-visible at points the title controls, and the flushes involved are per range.
- `[kit-ref:e9704767]` (Remarks and example): one physical page can be mapped at several addresses, and a write through one shows at all of them.
- Our submission steps must keep recorded order: a read before a write sees the old bytes, and a read after it sees the new ones. A flush scoped to the written range keeps that order exactly if aliases are counted.
- **The port moves toward the range-scoped model, and the alias check is what keeps it correct.**

**Port:** `Batch::title_written_at(dst, len)`, used at the Step::Copy and the free Step::Placed call sites when `written_at` is on.
- Pending fills are done first only if one reads the written range.
- Refreshes are flushed only if one overlaps the range, or textures are due.
- Ahead spans are dropped only where they overlap.
- Textures are cleared as before.
- **Unlike the fork**, `inplace::has_alias(dst, end)` (pages shown at another address) and empty writes take the full old path.
- A Placed copy that is not free does no fills with the switch on (it writes no title memory).
- KEEP_AHEAD is ignored at these two sites while written_at is on.
- New frame line (all builds, not just diag): `title writes of ours per frame (VICTORY_WRITTEN_AT): X flushed all (alias or empty), Y flushed the refreshes they read, Z flushed none`.

**Tests (all ok):**
- `host::refresh_tests::written_at_does_first_whatever_reads_the_written_bytes`: 48 random submissions, each 40 steps of refreshes, fills and writes, with half the rounds starting from ahead spans. Scoped path and old path alternate. At each write, every refresh or fill whose bytes the write touches already holds the pre-write bytes. At the end, every one holds the bytes of when it was asked: no lost writes, nothing seen early.
- `written_at_does_all_first_for_pages_shown_twice`: two views of one section; a write at A flushes the refresh pending at B.
- Mutation check: with the overlap flush or the alias check removed, both tests FAIL.
- The existing `narrow_title_write_*` tests and all 9 refresh_tests pass.

**Judge plan:**
- Same exe, A/B with the live switch (menu or port `written_at` 0 -> 1 -> 0), ~60 s per phase in the same scene. Heavy outdoor city is best (the fork's scene: many indirect executes).
- Look at:
  - frame line "N preparing" ms and the copies ms;
  - the new written_at line: Z ("flushed none") should be most writes and X small. If X dominates, the alias fallback eats the gain and the pages are shown twice;
  - diag only: FLUSHES / "refresh ranges ..." per frame should drop.
- Correctness: no new flicker or stale geometry, especially water, sky and UI in the same scene. Any visual change means switch back to 0 and stop.
- Expected: fewer full flushes per frame. The fork's 32-46 flushes/frame were 23-32 ms on a 5080 Laptop.

## Not ported (candidates only, from #3650)

- (a) exact-run refresh spans (VICTORY_SPAN_GAP_KB / SPAN_ENVELOPE).
- (b) HostList::certify plus the REOPENED ring (VICTORY_LIST_CERTAIN). The author found a hang: certify must run before the list is marked done.
- (c) landing blocks resting open VICTORY_LAND_REST_MS=50.
- (d) card copies from title memory (VICTORY_CARD_FROM_TITLE) was not asked for either.
- 8e374f6 (clean-page graduation) needs card_steps late/put_off.

## Notes

- BUILD-HOLD incident: around 05:10-05:20 PC clock one `ls` showed `play-coolfox\BUILD-HOLD` present just before my own echo overwrote it, and my cleanup then removed it. No cargo, rustc or victory process was running at the time or right after. If another agent held it, its hold was lost; it should re-create it. Every later cargo checked first.
- The batch6 working tree still has its uncommitted modmenu and perf edits. The perf.rs one is a blank line; the menu lines are now committed here as 39b50559d.
