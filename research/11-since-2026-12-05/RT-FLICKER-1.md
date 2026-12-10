# RT-FLICKER-1: reflection miss image blink

Earlier items (S1 carry, S2/S3 key diagnosis) are on the board: WORKBOARD 17:1x, 17:28, 17:34 (run 20261207-172935).

## S4 = RT-EPOCH-1: a stable epoch shared by tracer and miss pass (Opus 5.5, 12-07)

User 17:15: the carry is not the fix; replace the mutable frame counter with a recording / submission epoch shared
by the tracer producer and the miss-pass consumer; no default change until correctness and performance are measured.

### Sources, what each gave
- graphify-notes: no earlier reflection epoch; only unrelated epoch counters (EPOCH-COUNT-*). Nothing reused.
- graphify-code: `rtreflect.rs` nodes (answers_now / binds_for / tracer_view / miss_dispatched); `HostList::epoch`
  (host.rs ~14775) is `changed_something()`'s stamp: bumped on any texture-state / twin change in a list, so it is a
  cache-invalidation stamp, NOT a recording epoch (CODE). Candidate (b) rejected on that.
- kit graph (GDKX 10.0.26100.9661) via the contracts: GX-A21 the frame-origin wait is a CPU throttle, not a recording
  boundary (why the title counter, ticked on the frame-wait thread, is no key); GX-A6 SILENT on completion order;
  GX-A4 order between submissions only from the title's fences / barriers.
- Exa: Microsoft Learn (ExecuteCommandLists, design philosophy): lists may be recorded concurrently on several threads;
  GPU order is submission order, not record order.

### Candidates, by evidence
| candidate | verdict | why |
|---|---|---|
| (a) per-layer "views since this layer's last miss" | REJECTED alone | must-not-answer case fails in the tracer-miss interleaved order: a skipped frame's opaque miss takes the previous frame's alpha / water tracers (module test model, CODE) |
| (b) `HostList::epoch` / list identity | REJECTED | not a recording epoch (above); opaque failures had their bind in an EARLIER list (MEASURED 172935), so list identity refuses them too |
| (b') submission order (`queue::issued`, present) | REJECTED | present-only key was worse than title-only (MEASURED); the miss list's submission ordinal is unknown when the clear must be recorded (I_Lim: would need predication resolved at submit) |
| (c) record-order credits + per-layer views | CHOSEN | below |
| (d) dataflow: tracer's output image = miss's input image | NOT BUILT | the exact pairing; needs the tracer's UAV and the miss's input identified (U_Lim: bindings not mapped yet; I_Lim cost) — the follow-up if (c) shows a gap |

### The rule (`VICTORY_RT_REFLECT_CARRY=epoch`, live; default stays 0 = old rule) — CODE, max/rt-reflect-carry
One record-order state under one mutex, no frame counter:
- each reflection-tracer structure view bound moves a sequence on (views, and those with no host top level);
- each tracer DISPATCH whose views are all bound gives one credit (cap 3 = one a layer; extra counted as surplus);
- each miss dispatch of layer L takes the views since L's last miss and one credit (only if there were views).
- Answered iff a tracer is translated AND views since L's last miss > 0 AND a credit was held AND none of those views
  was a NULL structure.
Decided ONCE per miss dispatch at `miss_begin` (draw.rs, right after the Dispatch, before the clear / estimate ask),
held thread-locally for that dispatch (all asks of `answers_now` agree), closed by `miss_dispatched` (same list).

Answers to the brief's questions (module-tested unless marked):
- counter tick mid-list (alpha signature) and between lists (opaque signature): old rule refuses, epoch answers.
- title skips the tracers for a frame: never answered (both orders); the carry=1 model answers it (the reuse ruled out).
- one layer's tracer skipped, others run: that miss finds no credit, others answered (interleaved order).
- two miss dispatches of one layer after one tracer: the second is NOT answered (no new view; cannot be told from a
  skipped tracer without a frame boundary: conservative side, counted); it takes no credit.
- binds from another thread mid-list: the decision is taken at the dispatch's start; a later bind counts for that
  layer's next miss. Order is CPU record order, not GPU order (I_Lim; Exa / GX-A6). GUESS: one-frame lag at a skip
  onset is possible only if threads record a frame's tracers after the next frame's misses.
- banked credits (more tracer dispatches than misses): capped at 3, surplus on the line; non-zero surplus = a skipped
  frame could take a banked answer (watch it).

### Counterfactual on the keys line (every rule)
`reflection keys (RT-FLICKER-1) ...; epoch rule (RT-EPOCH-1, VICTORY_RT_REFLECT_CARRY=<v>: IN FORCE | counterfactual)`
per layer: answered / no tracer view since its last miss / no credit / NULL view / not translated; unaccounted =
lookups not opened + asks with no dispatch open + dispatches left open (must be 0); old x epoch grid; rule in force vs
epoch disagreements; views taken per lookup 0/1-3/4-6/7-9/10+; credits before the lookup 0/1/2/3 (interleaved order
reads 1 everywhere; tracers-first reads 3/2/1); surplus since start.

### Contracts
Miss image is title-visible. RT.md: SILENT on the miss image owner (structures only). GX-A21 kept (used as the reason
the counter is no key). GX-A6 SILENT / GX-A4: the epoch is CPU record order (I_Lim). Nothing writes title memory; only
when the host-side clear / estimate act changes. Design rule stricter than the contract: never answer a miss whose
tracer did not run.

### Arm for MAX (one launch, live switch; the user's reflect profile with CARRY live)
Phases (>= 2 full 10 s windows each, so >= 25 s): 0 -> epoch -> 1 -> 0.
Answering lines: `reflection miss image` (per layer zeroed / left) and the `reflection keys` line's epoch segment.
- PASS: under 0, epoch segment `old only` = 0 per layer and `epoch only` ~= the old misses; under epoch, the miss-image
  line zeroed 0 + left-to-title 0 (except real non-answers), `rule in force answered and epoch not` = 0 under 1 except
  skipped-tracer frames; unaccounted 0; surplus 0. Frame time per phase from the same run.
- FAIL / stop at once: `no credit` > 0 while the old rule answered (`old only` > 0) = the bind setup is not per
  dispatch or a tracer dispatch is not seen (credits undercount) -> back to 0, report.
- Must-not-answer in game: only exercised if tracers stop while misses run (e.g. a menu); if `no tracer view` / `no
  credit` stay 0 the in-game negative case is NOT EXERCISED (module tests cover it).
Stop rule: all four phases seen with two windows each -> STOP-RUN.
