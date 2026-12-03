# TREE-MECHANISM-1: the one-frame foliage/seabed vanish, offline cause and count-only falsifiers

2026-12-01, MAX-agent (research/design only: no code change, no build, no game, no cargo).
Work root W. Code read in `build-codex-cull-readback` (e7cd08abc = the joined freeze-batch + sweep-first + repaired
cull-readback tree the newest exe comes from) and `build-codex-tree-sweep-ready`. Line numbers are that worktree's.
Labels: **KIT** (kit 10.0.26100.9661, own words, rule ids from `docs/contracts/`), **MEASURED** (a log / run / binary on
disk), **CODE** (read at the line), **EXA** (web), **GUESS**.

Sources, per the rule and what each gave:
- **graphify-code** (MCP, `docs/graph/src-current`): `HostList`, `Refreshes`, `Coming`, `refreshes_coming`, `take_coming`,
  `first_use`, `heap_buffers`, `execute_indirect`, `find_any`, `stale_against_title` — call chains, then every line re-read
  in the worktree (the graph is a 11-30 snapshot; the worktree is newer).
- **graphify-notes** (MCP): "tree vanish / landing / stale heap refresh" -> TREE-VANISH-1/2, SWEEP-FIRST-1/2,
  CULL-READBACK-1/2, MAX-DRAIN-1, MAX-PASSFRAME-1, the 175347 analysis, the board lines quoted below. Nothing newer.
- **graphify-kit** (MCP): ExecuteIndirect / indirect-argument pages. It returns the PIX page and the Series
  `D3D12_INDIRECT_ARGUMENT_TYPE` enum page and **no rule on when the argument bytes are read**: KIT is SILENT there,
  which is CP-A2's silence. The only ordering the kit states for a list is the processing sequence of its packets (GX-A6's
  written half) and the compute-queue -> direct-queue indirect-argument hand-off example (GX-A18).
- **Exa**: not used. MCP is down; the HTTP key exists but there is no D3D12/driver fact in this question that the kit,
  the spec mirror and the code do not hold — the question is entirely about our own host copies. Stated, per the rule.
- Code comments in `shadow.rs` and `draw.rs` are our own; they are quoted as CODE, not as contract.

---

## 1. The mechanism that survives every ruled-out arm

### 1.1 Two shortcuts of ours, composed (CODE)

**Shortcut A — a buffer read through a directly indexed heap keeps the copy its *first use* made.**
`shadow.rs:1-16` (header): only the ranges a draw is *known* to read are brought up to date; "buffers read through
directly indexed heaps keep what their first use copied". `draw.rs:2913-2918` (`heap_buffers` doc) says the same for
the picked (SM 6.6 dynamic-resource) path: "A list refreshes them where it first runs such a shader; **title writes
recorded later in the same list are not seen**."

**Shortcut B — a shader's write through one host copy is not told to another copy of the same bytes.**
`shadow.rs:5022-5055` (`gpu_writes`): "another host copy of the same bytes (a title buffer inside this one with a copy
of its own, a texture in it) is not told: **the card's writes are not seen by write watching**." Confirmed as a known
P0 elsewhere in the project (WORKBOARD 03:26, section-holder refute P0-2 "another copy's write in the air is not seen").

Compose them on the cull -> indirect-args dependency:

1. The cull dispatch (e.g. `55679a05` tree, `89d08e56` imposter) writes its output **through a UAV view** — MEASURED
   (TREE-VANISH-1 §1): `s1+8/16/24` UAVs plus one write through a single view of the whole 174 MB title heap.
2. The draw's `ExecuteIndirect` arguments are read by our clamp from **a different copy** of the same title bytes:
   `shadow::find_any(arguments, len)` (`shadow.rs:8920`, `draw.rs:~5850`) picks the copy by address; `args.refresh(...)`
   (`draw.rs:5862`) schedules a `Step::Refresh`, and that step copies **title memory** into that copy at submit
   (`host.rs:13864` -> `batch.add`). MEASURED, TREE-VANISH-1 §2: two homes over the same bytes do not disagree about
   title memory but *do* disagree about card-side writes.
3. So the args copy learns the cull's result only when the card's bytes are **landed into title memory** and then
   refreshed: landing happens after the flight (`land.rs:1-30`: a landing is done whole before the next starts), and the
   next refresh is the *next* frame's submit at the earliest.
4. Therefore every GPU-driven draw of frame N runs from the cull output **the card landed before frame N began** — the
   previous frame's result (or older, if the producing cull did not run).
5. On the console this is not how it works: the list's packets run in the order recorded (GX-A6 written half), so the
   cull's store to the argument buffer precedes the `ExecuteIndirect`'s read of it **inside the same submission**, and the
   card reads argument data at execution (CP-A2's hardware description). Our clamp materialises the read one frame early.

**This is the one-frame vanish.** A one-frame-old cull output is invisible while the view changes smoothly (consecutive
frames are nearly identical). It is visible, for exactly one frame, when the producing cull's output changes
discontinuously — i.e. after a look-away-and-back, or (MEASURED, TREE-VANISH-2 §7) on the first frame
`CS_Tree_BatchCull_ImposterOnly` runs again after 2-4 frames absent. The frame after, our copy holds the good result and
the picture is back. Trees and seabed are the passes drawn through cull-fed batches; that is why both go and the rest of
the picture does not.

### 1.2 Why every ruled-out arm cannot touch it (each is an ordering knob; the fault is a *copy identity* fault)

| ruled out | why it could not have helped |
|---|---|
| cross-frame list overlap / `PRESENT_DRAIN=1` | the args are clamped before the list runs, from title memory; settling every flight at the present makes landings *complete*, it does not make the copy the clamp reads the same copy the cull wrote. MEASURED: drain line "every flight of ours settled" and the vanish stayed. |
| `INDIRECT_BATCH`, `CARD_STEPS`, `THIN_THREADS` | they change how the clamp is recorded/batched, not which copy of the bytes it reads or when landings arrive. |
| Sweep First (waiting and ready-only) | it moves *which list carries the heap pass*; the heap pass is not the actor here (see §2). MEASURED 343/343 with 0 waits and 0 give-ups, flicker unchanged. |
| `SECTION_MB` unset/2/64 | section sizing changes how title windows map, not the copy the cull writes vs the copy the clamp reads. MEASURED: flicker identical at all three. |
| `WAVE_FOLDED` | absent from our tree (MEASURED: 0 strings in both exes); a shader-form fault would not be one-frame-and-gone at a producer resume, and cannot explain 343/343. Still open as a separate shader question (TREE-LEADS A), not this one. |
| `TWIN_EXACT` | raw twins 0/frame (MEASURED); this is the ordinary two-copies-of-one-range case, not the exact-raw-twin path. |

`WC_NO_BACK=2` reducing the flicker (0.4.5-exp, user eye: "REDUCED not gone") fits: `gpu_writes` (`shadow.rs:5022`)
under `wc_keeps()` declares nothing for large write-combined buffers, so those bytes are never landed — one *other* source
of one-frame wrongness (landing an older value over a newer one) is removed, while the args copy stays stale by
construction. Two contributors, one fixed by the switch.

### 1.3 What is not yet pinned (say it plainly)

- **CODE, not yet proven**: that the cull's output buffer *is* consumed by `ExecuteIndirect` through a different copy
  than the one the cull wrote. TREE-VANISH-1 §1 shows the cull's UAV outputs and one whole-heap UAV view; it does not
  show that the args buffer is one of them. This single link is what the count in §3.1 tests.
- **GUESS**: that the title's own pipeline is 1 frame deep, so ours +1 gives the measured ~2 frames after the horizon
  returns. TREE-VANISH-2 measured N=2 on two events only, ±2 title frames of alignment.
- **CODE**: the heap pass (`draw.rs:2919`) is a *second* way to be one frame late (target set computed once, at the
  first picked-buffer list of the frame, on a translating thread: `host.rs:12495-12498`, `host/aside.rs:111-140`
  starts the job at once). It is ranked under H1b below; the cull count says every view the cull reads *was* asked
  (MEASURED, TREE-VANISH-2 §3: "not asked" = 0 in all 10,770 lines), which weakens but does not kill it — "asked"
  means the refresh step exists, not that the cull's own output is in it.

---

## 2. The 343/343 line, explained (and what it does *not* say)

MEASURED (run 200133, module `victory_gpu::host::sweepfirst`, 18:02-20:15Z): "first translated is not first submitted
(VICTORY_SWEEP_FIRST): N of N frames' first lists asking", 343/343 over the run; with "passes given to the first list
asking 1.00 a frame (1.00 of them a list that had not begun the pass)", "waits that gave up 0.00", "lists translated
before their pass was begun 0.00" (WORKBOARD 20:10).

What it measures: the *carrier* of the heap pass — which list's steps hold the refresh — versus the list that began the
pass. In a thin-translated frame they differ in every frame for a mechanical reason (CODE): the pass is begun during
**translation**, by whichever worker first runs a picked-buffer shader (`draw.rs:2919-2997`), in the order the title's
threads hand chunks over; submission order is the line's, and a list can be translated first and still sit behind an
untranslated sibling of its entry (`queue::behind` Job::Lists waits for every recording of the entry). So "first
translated" and "first submitted" are two different orders. That is all 343/343 says.

Why it could not have fixed the flicker: ready-only mode 2 moves the refresh steps to the first *submitted* picker, but
the pass's work is queued the moment the beginner calls `heap_buffers` (`host.rs:12498` -> `aside::begin`, which starts
the job at once, `host/aside.rs:111-140`), and what the steps carry is a range copied at submit from title memory
(`host.rs:13864`). The carrier changes; neither the *target set* nor the *source* changes. And in the mechanism of §1
the cull's output is not a heap-pass range at all, so moving the pass was moving a different actor. 0 waits, 0
give-ups, 0 order violations, and the picture unchanged is exactly the predicted outcome of that reading.

This is the useful negative result of the whole sweep-first line: **the tree bug is not a heap-refresh *ordering* fault;
it is a copy-identity fault.**

---

## 3. Ranked hypotheses, each with a count-only test

Every test below is read off a log; none needs the user's eye. Bars are pre-registered (written before the run).
"Event frame" = the frame the engine itself marks as a whole-pass vanish: the repaired probe's FLAG ("a targeted pipeline
that was complete in both neighbours and drew nothing in this one", CULL-READBACK-2 §2.2) — the no-eye event marker.

### H1 (top): the clamp's args copy is one frame (or more) behind the card — copy split
Confidence: 45%. Fits every arm; explains the producer-resume shape and the 0-event-frames-seen by counters (the cull
ran fine; its *consumer* read the old copy).

**Test T1 (no build).** Exe 195b4908 (`rel045-dev2-check/cull-readback-fixed/play-coolfox`), `CULL_READBACK=1`,
`CULL_COUNT=1`, `SUBMIT_SPLIT=0`, tree spot, 10 min, recorder optional. Nothing else changed.
- **Read**: per frame `; <hash>: C calls, R records, 0 zero`, `FLAG ... a pipeline that drew nothing`, and the probe's
  answer to its own stale-copy question: `clamp read title copy {id}, records at title 0x..`. VICTORY_CULL_READBACK's
  comparison is clamp scratch vs a **GPU peek of the same records through a root view** (CULL-READBACK-1 §"Update
  18:59"): lost / ghost / words differ.
- **GO (H1 survives)**: on ≥ 90% of frames in which the tree/imposter cull ran, `words differ` (or `lost`) > 0 for that
  pipeline's args — i.e. the draw never used the cull's own result; and at least one FLAG frame shows it.
- **NO-GO (H1 dies)**: `words differ` = 0 on ≥ 90% of the frames the cull rewrote its args (the clamp did see the
  card's result); or the targeted set is empty / the tree pipeline never appears (`M of them copied` = 0).
- **Must-fail control (built in)**: the same pipeline must **agree** (0 differences) on frames in which the imposter
  cull did not run (its output unchanged). Agreement is the negative control that says the comparison is not
  permanently "differ". And the probe's existing `a_planted_zero_record_is_flagged` case must still fire.
- Cost: one 10-min run, no code. Risk: the probe's frame cap (`N targeted seen, M of them copied`, 64 calls / 256 KiB a
  frame) — read M first; M = 0 makes the run prove nothing (that was 202452's lesson).

### H1b: once-per-frame heap pass target set (picked views only)
Confidence: 15%. Same family, one frame late, but only for buffers read through a directly indexed heap. The cull-count
"not asked = 0" weakens it; a picked *output* buffer the cull writes and the draw reads would still be missed.

**Test T2 (no build, one launcher line).** Add `victory_gpu::passframe=info` to `VICTORY_LOG` in a copy of the launcher.
The passframe frame line already exists in every current exe (`host.rs:7231`) but is emitted under target
`victory_gpu::passframe`, which **no launcher's filter lists** (the filters list `victory_gpu::host=info`, which covers
`victory_gpu::host::sweepfirst` but not the top-level `passframe` module). MEASURED: 378 sent-ahead/drain lines in
freezebatch run 192941, 0 passframe lines. This is the same blind-counter trap as the DSTORE `tracing::debug` line.
- **Read**: "heap pass {:.2} fired, {:.2} of them while the title's origin count was ahead of their lists' frame (by up
  to {}); frames in line order that wanted it and got none {}, got it twice or more {}".
- **GO (H1b lives)**: in 10 min of driving, `ahead` + `skipped` + `doubled` > 0 in ≥ 1% of the seconds, clustered after
  view changes; and in the same run at `VICTORY_PASS_FRAME=1` (live) all three read 0 by construction.
- **NO-GO**: `ahead` = 0, `skipped` = 0, `doubled` = 0 for the whole run at 0 — the pass always fired exactly once on
  the right frame, and H1b is dead (this is what the 11-30 batch9b counter already suggested: "heap pass 1.00/frame,
  origin never ahead", MEASURED).
- **Must-fail control**: the PASS_FRAME=1 phase must read exactly 0; if it does not, the line is mis-wired and the
  no-go above proves nothing (positive control that the counter can say zero for the right reason).
- Cost: one run, two live phases, no build.

### H2: the args are lost or delayed on the landing side (wc_no_back / unified classes)
Confidence: 25%. `wc_no_back=2`, `UNIFIED_BACK=0` in every tree-flicker run (MEASURED, env.txt): a big write-combined
buffer's shader writes stay on the card and are never landed (`shadow.rs:5045-5055`, `wcnoback.rs`); if the cull's
output or the title's own readback is such a buffer, the title/our copy is stale until something else lands it.

**Test T3 (no build).** Same exe/settings as T1 plus two live phases: `VICTORY_WC_NO_BACK=2` -> `0` (0/1 are live; 2 is
launch-only, so start at 2 and flip to 0), 30-40 s each, same spot.
- **Read**: copy-back MB/frame (0.5 -> ~25 MB, MEASURED before), and the probe's `words differ` / FLAG count per phase.
- **GO (H2 lives)**: `words differ` (or FLAG rate) **falls** in the `WC_NO_BACK=0` phase by ≥ 50%.
- **NO-GO**: unchanged within the run's own A/A noise. Must-fail: the =2 phase must show the difference at all
  (a probe that reads 0 both phases proves nothing).
- Cost: one run, live flip. Risk: the 0 phase restores the judged-worse stretch picture — diagnostic only.

### H3: the title's own readback is stale (its CPU reads GPU-written bytes we have not landed)
Confidence: 10%. Would show as a host count of title CPU reads whose bytes were still card-dirty — we do not have that
count today; the `wtaudit`/`faultbook` diagnostics are the place.

**Test T4 (small code, count only).** Count title CPU reads of pages that a flight still holds as written (the journal's
"pending" set at the read), per frame. Bar: **GO** if ≥ 1 such read in ≥ 1% of frames and it clusters at cull resumes;
**NO-GO** if 0 for a whole run — then the title never reads card-dirty bytes and H3 is dead.
Must-fail: a planted read of a range a live flight declared must raise the count (unit test with the real journal).

### H4: the title's own pipeline depth (nothing of ours is wrong)
Confidence: 5%. Decided only by elimination. If T1, T2, T3 and T4 are all no-go and the FLAG still fires on the
look-away move, the delay is the title's own and only the console's bytes-at-execution (zero copy / in-place) can help.

### H5: wave64 form of the cull (`APPROXIMATE` lowering)
Confidence: <5% for *this* symptom. TREE-LEADS A stands as a separate shader question; it has no 2-frame constant, no
producer-resume rule, and cannot explain 343/343. Falsifier unchanged: the up4526 build (`VICTORY_WAVE_FOLDED` present,
MEASURED 2 strings) vs ours, same save, user eye. Not part of this count.

Ranking rationale, one line each: H1 is the only hypothesis that (a) is one frame by construction, (b) is invisible on a
static view and visible exactly at a discontinuity, (c) survives drain/sweep-first/section/threads by construction,
and (d) matches the "not asked = 0" and "no ghost/lost/changed" negatives (the cull is fine; its consumer is not).

---

## 4. Contract map (kit 10.0.26100.9661; own words; ids from `docs/contracts/`)

| rule | what it says | what the mechanism does | status |
|---|---|---|---|
| CP-A25 | bytes the title wrote before the submit call are what that submission reads; the layer may not lose such a write | the clamp's copy is refreshed at submit from title memory; CPU writes are kept (WT journal, `ask_once`) | **KEPT** (this is not a CPU-write loss) |
| CP-A2 | when the card reads bytes behind an address is SILENT as a rule; the hardware description puts indirect arguments at execution | we read the arguments at submit, one frame early. The silence is **counted, not licensed**: a SILENT rule is not permission to change title-visible behaviour | **SILENT -> counted** (T1) |
| GX-A6 | no page says lists complete in order; but the **processing** order is stated: packets go through the command processor in sequence, events in sequence with draws and dispatches | our clamp reads the argument buffer before the list's own earlier dispatch (the cull) has run, i.e. out of processing order | **BROKEN** (the one contract break of the design; needs the user's sign-off on the fix direction) |
| GX-A18 | a WaitX may leave components out; the page's example is an indirect-argument resource handed from a compute queue to the direct queue | the kit itself allows GPU-made indirect arguments; the ordering is by wait/fence, never by a host read | **KIT evidence**, supports H1 |
| LD-A1 | one copy of graphics memory; a GPU store changes the title's bytes in place; there is no copy-back on the console | our second copy is an artefact; the duty is the card reads what the card's own dispatch wrote in that submission | **artefact KEPT in bytes, BROKEN in timing** |
| LD-A2/A3/A8 | after which event a GPU write is visible to the CPU (the landing) | landing is after the flight, whole (`land.rs:1-30`); the consumer's refresh happens at the next submit | **KEPT** (conservative), and is exactly why the args are one frame old |
| MEM-A16 | the same physical pages at many addresses show the same bytes | two host copies of one range disagree about card-side writes (`shadow.rs:5022-5055` shortcut) | **KEPT on paper, GUESS broken in the card-copy window** — the count in T1 decides |
| MEM-A26 / LD-A11 | CPU reads of write-combined memory work; nothing forbids reading GPU-written WC pages | under `wc_no_back=2` big WC buffers are never landed, so a title CPU read can be stale | **SILENT-adjacent; counted (T3), not licensed** — our design rule is stricter: title wins |
| GX-A12 / GX-A20 | fence semantics; no limit on lists in flight | the probe reads only after the fence and never blocks a submission | KEPT (probe), unchanged |
| WT-A19 | every write that happens-before the submit call is in the journal before the work reads it | true for CPU writes; GPU writes are not journal writes at all | **KEPT for its own subject; the subject does not cover the cull's card writes** |

Where our design rule is stricter than the contract: "title wins, told after every piece" (CLAUDE.md) requires the
draw to read what the title's card work wrote by the time the draw runs — stricter than CP-A2's silence, and the rule
this mechanism breaks.

---

## 5. What cannot be settled without an eye run

- **That the visible vanish is this mechanism.** Counts can show the draw used an older copy and that a pipeline drew
  nothing; they cannot show the user's "trees gone" is that frame and not an adjacent one. The recording-based detector
  (TREE-VANISH-2 §2, 64x36) is automated but its scripts are not in the repo; until they are, the picture verdict needs
  the user or a re-derived detector.
- **Whether the same blank appears on a correct implementation.** If the title's own pipeline is 2 frames deep and the
  console shows the same one-frame blank, the bug is the title's and unfixable by us. Only a reference build (up4526 or
  a later in-place build) compared by eye answers it.
- **The size of the pop vs a full vanish.** The user's eye is the only judge of whether the residual after any fix is
  acceptable; counts can only say "records differ".
- **Smooth Motion.** NvPresent64.dll was loaded in the game and has bent pictures before (WORKBOARD 09:4x); any picture
  verdict needs it off first.

## 6. Not checked / limits

- I did not run `ledger.py seen --exe` (no exe chosen) — grepped WORKBOARD and the notes instead; no judged config is
  re-proposed here (T1/T2/T3 are count-only or live diagnostic phases, not judged settings).
- The cull's argument buffer identity (GPU-written vs title-CPU-written) is the one unproven link; T1's `words differ`
  is the measurement that settles it, and it needs no new code.
- `find_any`'s choice between two copies (`shadow.rs:8920-8960`, the `fine()` window mode) was read but not traced for
  the cull's exact addresses; that trace is the second thing T1's `clamp read title copy {id}` line will show.
- The passframe counter's semantics were read in code (`passframe.rs:147-184, 380-430`); its printing was never seen in
  a log on disk (0 lines in every run checked) — hence T2's launcher fix before any conclusion.
- Exa not used (MCP down; no web fact missing). Kit paraphrased from the graph pages above and `docs/contracts/`, not
  re-derived from the kit files.