# GX: GPU command translation and lists in flight (contract draft 1, 2026-12-01)

Source of axioms: the GDK documentation (page paths are relative to its documentation root). Every sentence below is our own wording. Code refs: `crates/victory-gpu/src/` on the release line (rel045-dev2 worktree, lines checked there; the code graph snapshot agreed on every line used). Owner: GX. Leads taken from the project's own kit findings (SY-*, FP-*, CL-*, MI-*) and the two zero-copy kit mines were each re-checked against the pages; where I could not confirm a lead it is marked LEAD, not an axiom.

## 1. Scope

GX is everything between "the title calls a queue or list method" and "the title can observe that the GPU did it": translating command lists to host lists, the order of lists, signals, waits and presents on each queue, how many lists and frames may be in flight, when a fence, label or frame event is told, and the state a list carries (bound state inside a list, bundle inheritance, resource and descriptor state across lists). Borders: **MEM** owns what the title's memory and views are (aliases, pools, mappings); GX only asks it for "the bytes the GPU would read when the list runs". **WT** owns how the title's CPU writes are noticed; GX relies on it to say which ranges changed before a list runs. **CP** owns title-to-card copies (frame preparation, refresh) and **LD** card-to-title copies (landing, copy-back); GX owns only the point in time at which a fence value, label or frame event may be told, which is after LD for the work behind it (the version rule "N+1 is given bytes an older flight will still change" is shared CP/GX and written in CP). Out of GX: pipelines and shaders (PL), textures (TX), present pacing, frame generation and the display path (PR; GX keeps only the token and event rules that order lists), threads and affinity (TH).

## 2. Axioms

Tags: G = GUARANTEE (the title may rely on it), L = LIMIT (the title must not; the kind of failure the documentation names is given), S = SILENT (the documentation does not say; the layer guesses), REF = stated in another contract (pointer only, not counted). Generation: the pages under `R d3d12_x/` (execute, list wait, frame events, frame interval, PresentX, SignalX) are labelled for the first console family; the Series reference has no page of its own for these methods and links to them, so A2, A3, A7, A16, A17 and A21 to A24 are taken as in force on Series by inheritance. Pages under `R d3d12/` are the PC API pages shipped in the documentation. Pages: `gpu-sync` = `[kit-ref:3f277511]`; `diff-pc` = `[kit-ref:f1533fe9]`; `R` = `[kit-dir:a2a7d8de]/`.

| Id | Tag | Statement (own words) | Citation (page :: section) |
|---|---|---|---|
| GX-A1 | G | A queue told to wait on a fence returns at once; from then on that queue executes no work until the fence has reached the value. That other queues are not held follows from the wait being the queue's own (not a sentence of the page). PC API page shipped in the documentation. | `R [kit-ref:40ff546e]` :: [section redacted] |
| GX-A2 | G | A list may be executed before it is closed (graphics, compute, DMA). Everything given to that queue after it is held back and reaches the GPU only when the list is closed; commands recorded after the execute go to the GPU segment by segment (automatically, or at a kickoff call); closing submits the last segment and what is pending. (Page labelled for the first console family; the Series reference has no page of its own for it and links to this one, so it is taken as in force.) Owner of this fact for CP-A3, CP-A19, WT-A18. | `R [kit-ref:a0fa9fb2]` :: [section redacted] |
| GX-A3 | L | Rules for GX-A2: an open list may not be executed again on any queue until closed; the thread finishing it must not use that queue until the close (deadlock); all must be closed before Suspend and before Present under capture; no protection against recording and executing at once; a failure after execution leaves a partly executed list with indeterminate barrier state. The page names deadlock and "indeterminate", not an error code. | same page :: Asynchronous execution |
| GX-A4 | G | The console issues no complete-GPU flush at a list-submission boundary, so access with no barrier across ExecuteCommandLists is not supported. Ordering of memory between submissions comes only from fences, flushes and barriers the title records. Owner of this fact for CP-A6, LD-A6. | `[kit-ref:9e5961b5]` :: [section redacted] |
| GX-A5 | G | Without a fence, a partial flush or a barrier, producer and consumer work may overlap on the GPU, and the GPU's caches are not coherent with each other. | gpu-sync :: Pipelining (and its cache-coherency part) |
| GX-A6 | S | No page says that lists on one queue complete in submission order, or that a signal is executed only after all earlier work of its queue has finished. What is written is the order of processing: packets go through the command processor in sequence and events flow through the pipeline in sequence with draws and dispatches; and that without a sync the work itself overlaps (GX-A5). Only the open-list and wait pages (A1, A2) say later work is held. Owner of this silence for CP-A19, LD-A17. | (absence; checked gpu-sync, the Signal/SignalX/Signal2X pages, ExecuteCommandLists; `[kit-ref:798aa357]` :: [section redacted] |
| GX-A7 | L | The title must make sure the GPU is not still reading a submitted list from an earlier execution before it executes it again. No error is named; on the retail driver parameters are not checked and misuse leads to corruption, crash or hang. (First-family page, in force as GX-A2.) Owner of this fact for CP-A4. | `R [kit-ref:a0fa9fb2]` :: [section redacted] ; diff-pc :: Retail, instrumented, and debug drivers |
| GX-A8 | G | A list may be Reset while it is still executing (the usual pattern is submit, then Reset to reuse the list object). Reset needs a closed list and an allocator not used by another recording list. | `R [kit-ref:f8b9ea46]` :: [section redacted] |
| GX-A9 | L (discouraged) | An allocator is Reset only when the GPU has finished every list recorded from it; Reset on an allocator with a list still executing is "not recommended", and the debug layer warns when it cannot prove otherwise. PC API page. Owner of this fact for CP-A5. | `R [kit-ref:dc5a620c]` :: [section redacted] |
| GX-A10 | L (duty, consequence unnamed) | **Ordering statement 4, stated half** (when a title may reuse memory; with GX-A31; stated here and nowhere else). A title gives up or reuses what the GPU uses only after the GPU is done with it, and it knows that through a fence it has waited for: before the last reference to a resource is released there must be a fence after its last GPU access, and the fence must have been crossed. The same shape is written for a list executed again (GX-A7), an allocator Reset (GX-A9), CPU-written memory rewritten for a later list (CP-A25) and the pool pages of a page-mapping copy (MEM-A23). Owner of this fact for CP-A15, LD-A18, MEM-A31. | diff-pc :: General differences |
| GX-A11 | L (corruption or hang) | Command queues are not thread-safe: the title serialises its own threads on each queue; failing to do so can corrupt the commands and hang or crash the GPU. Exactly one graphics queue exists; compute and DMA queues exist one per pipe and queue index. Owner of this fact for CP-A18. | diff-pc :: General differences |
| GX-A12 | G | A fence is a 64-bit value; a wait (queue or CPU) ends when the completed [REDACTED: kit text] wanted one. The completed-value call returns the current value (all ones after device removal). With a null event the CPU wait returns only when the value is reached; that call is safe from several threads. Owner of this fact for LD-A7. | `R [kit-ref:17fbac21]` :: [section redacted] ; `R [kit-ref:c858d1b6]` :: [section redacted] ; `R [kit-ref:35b9f6f2]` :: [section redacted] |
| GX-A13 | REF | The flush-choosing signal forms (any set of flushes, including none; the top-of-pipe block of the newer form is ignored). Stated in LD, with what a signal publishes. | see LD-A4 |
| GX-A14 | REF | What a plain Signal flushes is not listed anywhere. Stated in LD (SILENT). | see LD-A5 |
| GX-A15 | REF | Bottom-of-pipe means the work finished, not that its memory writes are visible; data is in memory before a fence or label value only when that release carries a write-back; fence write-back memory is GPU-uncached. Ordering statement 2, stated in LD. | see LD-A2, LD-A3, LD-A8 |
| GX-A16 | L (hang) | A wait whose condition is never met hangs the GPU: a 32/64-bit memory wait never satisfied, a fence waited for and never signalled, fences waiting in a circle, or a fence value written to memory the GPU cannot write. (The wait page is a first-family page, in force as GX-A2.) | `R [kit-ref:2e0f7eb3]` :: [section redacted] ; `[kit-ref:94ddb198]` :: [section redacted] |
| GX-A17 | G | A list-side 32-bit wait is satisfied when (memory value masked) compares true against the reference with the given function; the engine polls the memory word until then. That a CPU write made after the list was submitted may satisfy it follows from the polling and from shared memory (LD-A1); the wait page does not say who writes the word. The 64-bit form has no mask. (First-family page, in force as GX-A2.) Owner of this fact for CP-A1, LD-A16. | `R [kit-ref:2e0f7eb3]` :: [section redacted] ; gpu-sync :: Pipelining (fences, the wait packet) |
| GX-A18 | G | WaitX lets the title pick which command-processor components (prefetch parser, constant engine) take part in a queue wait and which cache flushes follow once the wait is met; a plain Wait gives no such choice. The page's example for leaving components out is a resource in the indirect-argument state handed from a compute queue to the direct queue (an example, not the only case). Series page. | `R [kit-ref:17fbac21]` :: [section redacted] |
| GX-A19 | REF | When the GPU reads title memory that lists point at, relative to the submit call, is not stated as a rule. Stated once, in CP (SILENT), with the ordering rule that bounds it. | see CP-A2, CP-A25 |
| GX-A20 | S | No page limits lists, submissions or bytes in flight. Only frame bounds exist (A21, A22; legacy path: maximum queued frames 1 to 16, default 3). The platform keeps a command-queue ring (device parameter, default 4 MB, 128 KB minimum in 64 KB steps), but what a full ring does to a submit call is not said. | `R [kit-ref:462c974b]` :: [section redacted] ; `R [kit-ref:4b9ffd3f]` :: [section redacted] |
| GX-A21 | G | The frame-origin wait is the CPU throttle: in general (the page's own hedge) a new frame token is given only if earlier [REDACTED: kit text] their deadlines are still ahead. With GX-A22 this means: when the origin of frame N+P is signalled, frame N has been presented and flipped. "Completed" is about presentation; the pages do not say that every list of the frame has finished (see GX-A26, GX-A31). (Page labelled for the first console family; the Series reference has no page of its own for it and links to this one, so it is taken as in force.) Owner of this fact for CP-A16, LD-A19. | `R [kit-ref:f03dc5b6]` :: [section redacted] ; `R [kit-ref:d9db9f60]` :: [section redacted] |
| GX-A22 | G | The frame period (1 to 4 intervals) is the title's run-ahead bound; a frame not shown by the end of the interval period-1 after its origin holds the next frame until it has been presented and flipped. A new interval takes effect at the next flip. | `R [kit-ref:d9db9f60]` :: [section redacted] |
| GX-A23 | G | With the token-on-timeout flag the origin wait may hand out a token before the origin time; work may start, but a PresentX with that token blocks until the real origin signal. | `R [kit-ref:f03dc5b6]` :: [section redacted] |
| GX-A24 | G | Every token from the origin wait is ended by one PresentX, in creation order, no drops or reordering; a token is required for a resource to be shown; a plane is kept by presenting the same resource and token again; a resource queued or on screen cannot be released. The token is an identification only (opaque, not sequential); ExecuteCommandLists2X names the frame an execute belongs to and its flags change only kickoff. | `R [kit-ref:c9a4726e]` :: [section redacted] ; `R [kit-ref:88035654]` :: [section redacted] |
| GX-A25 | G | Throttling happens at the frame-event wait, not at present; the flip event is the documentation's cue that a swap buffer may be cycled again. | `[kit-ref:1a1188b2]` :: [section redacted] |
| GX-A26 | S | The page set never says whether PresentX is executed behind all earlier work of its queue, nor what ordering it has against work on other queues (a sample presents from a compute queue). The period/flip pages say a frame is "completed and flipped", not how the present orders the frame's lists. | (absence; PresentX page; xfest page names a compute-queue present sample only) |
| GX-A27 | G | Binding a new graphics pipeline resets the per-quad sample mask to the pipeline's own; the title must set OMSetSampleMaskX after every SetPipelineState. Compute binds are not mentioned. | `R [kit-ref:a166f269]` :: [section redacted] |
| GX-A28 | G | A bundle inherits all state of the calling list except the pipeline state and primitive topology, and what a bundle sets is set on the caller afterwards. (PC rule, repeated by the console's own page set.) | `R [kit-ref:1c5aec09]` :: [section redacted] |
| GX-A29 | L (discouraged, validation warning) | A split barrier on a buffer, or one with the common layout, should not begin in one ExecuteCommandLists and end in another; the validation layer may only warn because of legacy allowances. | `[kit-ref:9e5961b5]` :: [section redacted] |
| GX-A30 | S | What a list starts with (bound state, heaps, root arguments), and what resource states and descriptor contents carry from one list or queue to the next, are not restated: only the PC rules apply (Reset starts a recording list; resource state is per resource, not per list). | (absence; Reset and ClearState pages are the PC pages) |
| GX-A31 | S | **Ordering statement 4, silent half.** Not written anywhere: (a) whether freeing, decommitting or remapping raw graphics memory (no resource object) under GPU work carries the fence duty of GX-A10; (b) whether the frame events alone (origin handed out, flip told: GX-A21, GX-A22, GX-A25) license a title to overwrite per-frame CPU-written memory that an earlier frame's lists read, or to read an earlier frame's GPU results, with no fence of its own. The frame pages speak of latency and of the display, not of memory. Added by the M8 review. Owner of this silence for MEM-A31, CP-A15, CP-A17. | (absence; checked diff-pc, the frame-event and frame-interval pages, the page-mapping copy page) |

Counts after the M8 review: G 15 (A1, A2, A4, A5, A8, A12, A17, A18, A21, A22, A23, A24, A25, A27, A28), L 7 (A3, A7, A9, A10, A11, A16, A29), S 5 (A6, A20, A26, A30, A31), REF 4 (A13, A14, A15, A19: stated in LD or CP, kept here as pointers); 31 ids. Draft 1 had 30 axioms, 17 / 7 / 6.

Leads not made axioms (not re-confirmed): mesh dispatch with Y and Z of one and a four-word console indirect record (MI-1: the mesh page confirms only that group counts differ from PC); maximum 65,535 commands per indirect call (MI-2); descriptor records as write-combined memory read at execution (SY-10); DMA queues order only by their own memory waits (SY-8).

## 3. What the layer may do, and may not

| Id | Freedom or duty |
|---|---|
| A1 | The layer must hold a queue's later work behind an unmet Wait, and only that queue's. It may never release a held wait early to "keep things moving" (see violation V6). |
| A2 | An executed-before-closed list may be queued whole at Close; until then later work on that queue is invisible to the card, so holding it is faithful. Needs a closed-ness check per executed list. |
| A3 | The layer owes nothing for misuse of A3 (undefined on the console). It must not deadlock on a legal use: executing an open list and closing it from another thread. |
| A4 | The layer may join several title submissions into fewer host submissions (no flush is promised between them), and may split one. It may not add ordering the title could observe as a stall only if that stall is bounded. |
| A5 | The layer may reorder or overlap work inside a queue only where the title has given no sync; it must keep every fence, partial flush and barrier as an ordering edge. |
| A6 | Guess: queue order is FIFO and signals sit behind earlier work. Keep the guess (it is the safe reading) and keep it testable. |
| A7 | The layer may take the list's host side at submit and let the title Reset or re-record at once (detach); it need not wait for the GPU to finish a list it executes. A re-execute while ours still runs is the title's undefined case. |
| A8 | The layer must tolerate Reset of a list already submitted and give back its host list only after the card ran it. |
| A9 | The layer may release an allocator's backing only after the card ran every flight that used it; before that, Reset must not free it. |
| A10 | The layer may defer destroying host resources until the flights using them have landed; a title that fences correctly has already waited for our told values, so this is a check, not a wait (MEM-owned for pages, GX-owned for host resource objects). |
| A11 | The layer may take no lock on a queue across title calls; it may run work on its own thread as long as the title-visible order is the call order. |
| A12 | A fence value told is monotone from the title's side; the layer may set it any time at or after the work behind it ran and landed, never before. Waiters are woken when completed >= wanted. |
| A13 | The layer may treat every signal as the strongest (flush everything) because any weaker one is a subset; it may not give a value earlier than landing of the data the title can observe through it unless the flags say no write-back (zero-copy mine, item 4: needs the flag counts first). |
| A14 | Treat plain Signal as full flush: data behind it must be landed before the value is told. |
| A15 | A bottom-of-pipe write without write-back obliges no landing before it; the layer may store it when the card has run the list. It must still store it after the shader work that precedes it in the same list. Fence memory must reach the CPU view quickly (the title polls it). |
| A16 | No obligation to survive a title wait that is never met; the layer may use a give-up bound only if it turns a hang into a counted log line, never a silent skip (violation V6). |
| A17 | The layer must honour mask and compare function, and must let a CPU write after submit satisfy the wait while the list is held; so the held part must be re-tested when the title writes (the line's 1 ms wake and `wake`). |
| A18 | The layer may implement WaitX as Wait (a wider stall is allowed); it may not ignore it (violation V3). |
| A19 | Guess to keep honest: the card reads title memory at run time, so the layer may defer reads to the time the card runs (late/relay flights) provided a title rewrite between two submissions is read as the console would. This is the unproven premise of the stretch bug; do not lean on it for new code without the A/B. |
| A20 | The layer may bound lists in flight (cap 32 lists, 64 submissions, one present line) as a resource measure; a title cannot tell a smaller bound from a slow GPU except through timing. The bound must never change an ordering or a told value. |
| A21 | The layer must not hand a new origin token before frame N-P has landed in the title's view; being stricter is always legal, being earlier is not. A tick-driven origin is a deviation (V1). |
| A22 | The layer may use the title's period as the run-ahead depth (now logged only) and may give a stricter gate (N-1) at a frame-time cost. |
| A23 | The layer may give early tokens; its PresentX of an early token must wait for the real origin (not implemented, V5). |
| A24 | One present per token, in order, never dropped: the layer's present line must keep order and must apply the do-not-wait and immediate flags (ignored now, V4). Plane persistence needs the same-resource-and-token rule. |
| A25 | The layer may tell flip only when the frame's present has been handed to the card and its flights landed; never earlier, since titles cycle swap buffers on flip. |
| A26 | Guess: present sits behind its frame's lists in queue order. Keep, mark as guess, count where it is relied on (throttle level `flip`). |
| A27 | The layer must reset the quad mask at graphics bind and keep it at compute bind; this holds today and is tested. |
| A28 | Bundle expansion in the host list must start from the caller's state minus PSO and topology. |
| A29 | The layer may host-translate a split barrier as a plain transition at the end half; across ExecuteCommandLists it may not rely on the pair being intact. |
| A30 | The layer must carry per-resource state across lists itself (host barriers are from the state the list tracked); a list must start with no bound state. Both are PC rules, not console statements. |
| A31 | The layer's guess: it treats a told fence, a returned origin of frame N+P and a told flip of frame N each as the title's licence to reuse frame N's memory, so each of the three may be given only after frame N's flights have read what they read and landed what they wrote. A count of title writes into ranges of flights still in the air decides how much of this is needed. |

## 4. Code map

`F` = file under `crates/victory-gpu/src/`. Callers: the title reaches every `extern "system"` function below through the queue or list vtable (slot tables `FUNCTIONS` / `NEWER_FUNCTIONS`, queue.rs:1380-1500), so "callers" lists internal ones. Marks: OK = implements, ASSUMES = relies without a check, VIOLATES = contradicts the axiom, HOST = no axiom behind it.

| Axiom | Where the layer implements or relies on it | Mark |
|---|---|---|
| A1 | queue.rs:808 `wait` (held via `Held::Wait` in `queue(this).held`, `release_held` queue.rs:312, `value_met` queue.rs:489); with the line thread: queue/behind.rs `Lane::serve` (wait in line, queue order kept). Callers of `release_held`: `signal` 777, `execute` 646, `present` 1066, `host::late_signal` path. | OK; VIOLATES for WaitX (V3) and for `forces()` at present (V6) |
| A2 | `execute` queue.rs:575 takes `host_list(l)` of each list; no test for "list not yet closed"; `close` list.rs:730 only calls `host.close()`. | VIOLATES: not implemented (V7) |
| A3 | none (no thread-of-close rule modelled). | ASSUMES (title does not use it) |
| A4 | Joining: `VICTORY_MERGE_SUBMISSIONS`, `submit_split` queue.rs:213, `submit_cut` queue.rs:133; fence value stays in submission order (host.rs `Late::Signal`). | OK |
| A5 | Barriers kept as ordering: list.rs:854 `barrier`, `host_barrier` list.rs:~790 (BEGIN_ONLY halves dropped, end half transitions whole resource). | ASSUMES (split barrier translated as end-half transition; subresources not told apart, per its shortcut comment) |
| A6 | `signal` queue.rs:777 (behind held work: `hold`; behind flights: `host::late_signal` host.rs:6461 pushes `Late::Signal` after the line); FIFO in `behind::Lane`. | ASSUMES (guess is the safe reading) |
| A7 | `list::detach` list.rs:526 moves host side out of the title's list at submit; `behind.rs` header lists this as the reason title Reset/re-record is safe. | OK |
| A8 | list.rs:738 `reset`: comment "every submission of the list has run (submissions are waited for)" is stale for late/relay/behind; safe only because of `detach`. | OK; ASSUMES in comment (fix the comment) |
| A9 | Host lists reset and given back by the settling thread after landing (`late_release` family, host.rs `settle` 10475; perf `VICTORY_...` switch at perf.rs:238). Title allocator Reset itself: list.rs reset path; no check that flights still read the allocator memory. | ASSUMES |
| A10 | Retire-after-landing: behind.rs `queued()` ("what is retired waits for what is in the line"), `resource.rs` drop paths; MEM owns pages. | OK (host objects); GX/MEM border |
| A11 | Lane thread is the only runner (`behind::OURS`); direct path takes locks `submission lock` (host.rs `submit`). Title-side thread-safety not enforced. | OK |
| A12 | fence.rs:85 `completed`, 95 `set_event_on_completion`, 150 `block_until`, 185 `stand_for`, 211 `set`, 231 `signal`. `set` stores the value without a max: a lower later signal lowers `completed`. | OK; ASSUMES monotone signals (V8) |
| A13 | queue.rs:766 `signal2_x` (drops both sync params, calls `signal`), 916 `signal_x` (drops `_flush`), 761 `execute_x` (drops `_token`, `_flags`). | ASSUMES full flush (conservative, legal) |
| A14 | same as A13: every signal is told after landing (host.rs `landing_from` 5417, `settle` 10475; `late_signal` 6461). | ASSUMES (full flush) |
| A15 | list.rs:2628 `write32`, 2632 `write64` (flush and flags ignored, `defer_write`, `value_written`); told after the flight ran (host.rs `settle`). Fence memory is the fence object's value (fence.rs:244 `gpu_address`), the title polls it; `WakeByAddressAll` in `set`. | OK (stricter: told after landing) |
| A16 | `host::late_met` host.rs:6486 asks memory again after settle; `unmet_waits` list.rs:2503; present forces held waits (V6). Bounds: `fence::block_until` falls back to settle after 250 ms (fence.rs:150, `stand`). | HOST (give-ups) |
| A17 | list.rs `ValueWait` (`met`, `holds_for`, `place`), `queue.rs::value_met` 489, `host::late_met_known` host.rs:6500. 32-bit mask honoured; 64-bit exact. | OK |
| A18 | queue.rs `wait` treats every wait as full; WaitX slot 37 is "a logged stub" (queue.rs:~1418 comment, `QUEUE_SLOTS` 40). | VIOLATES (V3) |
| A19 | host.rs:3830 `late` doc: "what it assumes beyond today: memory the title rewrites between two submissions ... may be seen by the first's shaders"; `late_blocked`, `stale_under_flights`; `passframe.rs` keys per-frame passes. | ASSUMES (the stretch premise) |
| A20 | caps: host.rs:4127 `late_most` (32 lists, x2 with `settle_room`), `parse_late_most` host.rs:4140; behind.rs:1011 `runs_most` 64 submissions, 1019 `frames_most` 1; throttle.rs `MOST` 250 ms; drain.rs `HOLD_MS` 250. | HOST (no axiom behind any of these numbers) |
| A21 | frame.rs:335 `wait` (a clock tick by default; with `VICTORY_FRAME_UNCAP=max` ends at once), hook `throttle::frame_wait` throttle.rs:606 (levels 0/flip/gate/writer/writer_n; default 0); `origin_wait` throttle.rs:359, `origin_wait_for` 366, `flip_wait` 410, `wait_frame` 430; present-time drain: host/drain.rs:124 `gate`. | VIOLATES at default (V1) |
| A22 | frame.rs:101 `set_interval` (period "logged, not yet used"); depth fixed per mode (`gate_frames` drain.rs:61, 1 to 3, default 1; throttle level). | VIOLATES (period unused, V2) |
| A23 | frame.rs:335 gives a token when `TOKEN_ON_TIMEOUT` is set and the wait times out, no tick taken; no counterpart in `present` queue.rs:1033. | OK for the token; VIOLATES for the present block (V5) |
| A24 | queue.rs:1033 `present`: token read at 1074, one present per call, order by call; `note_plane` queue.rs:687 reads the plane block; `_parameters` (flags) unused (queue.rs:1037). Line order: behind.rs `shows()`. | OK for order; VIOLATES for flags (V4) |
| A25 | frame.rs flip kind (`FLIPPED`), throttle `flip` level: throttle.rs:410 `flip_wait` ("oldest presented frame not landed yet has landed"). | OK only with throttle `flip` or higher; default is a clock |
| A26 | throttle.rs header ("a present is processed in queue order behind its frame's work, so a flip of frame F means F's work is done"); mark of frame set in `throttle::sent` before the host's present. | ASSUMES |
| A27 | list.rs:2012 `sample_mask_x`, draw.rs:1650 `set_sample_mask`; pipeline bind clears the override in draw.rs state (test at draw.rs:6901). | OK |
| A28 | no bundle path found in list.rs by grep (`execute_bundle` absent). | UNKNOWN: unimplemented or never used (check) |
| A29 | list.rs `host_barrier`: BEGIN_ONLY returns `None`, so the begin half is dropped and the end half transitions; across submissions the state comes from `HostList::transition` host.rs:12155. | ASSUMES |
| A30 | `with_state` / `state.reset(pipeline)` in list.rs:738 reset; resource state tracking host.rs:12155 and 17105 `transition`; descriptor epochs `descriptor.rs:371 title_submitted`, `heap_ticket`. | ASSUMES (PC rule) |
| A31 | throttle.rs levels (default 0: nothing waits), `host.rs` `stale_under_flights` 4981 (writer half only), the fence path (told after landing). No count of title writes under flights in the air on the release line. | ASSUMES |

Code with no axiom behind it (host guesses, in the order they matter):
1. Heap pass, picked-view turn and write marks "once a frame" (`passframe.rs`, key = origin count unless `VICTORY_PASS_FRAME=1`): the console reads at run time, never per frame (the file's own header says so). A host stand-in for A19.
2. Caps and give-ups: 32 lists, 64 submissions, 250 ms frame-wait bound, 250 ms present hold, 20 s stall cut and 60 s hold cap (frame.rs / drain.rs / throttle.rs `MOST`).
3. `forces()` (queue.rs:121, default on): a present releases what queues still hold even if their fences were not reached. No axiom: a wait that crosses a present is legal (A1).
4. `set_interval` replaces the title's interval by the live or loader-chosen one (frame.rs:101-123). Pacing (PR), but it changes what A22 promises the title.
5. `VICTORY_MERGE_SUBMISSIONS_US` 200 µs window (behind.rs:~1005): merging is allowed by A4, the window is a guess.
6. Stale comment in list.rs:738 (see A8).

Violations found, with a short id used above:
- V1 (A21): origin and flip are clock ticks by default; the origin never looks at GPU completion or at our landings. Levels flip/gate/writer/writer_n exist but are off (default 0) and gate costs about 8-9 ms of frame time (project measurements, WORKBOARD batch9b).
- V2 (A22): the title's period (3) is logged and never used; gate depth is fixed.
- V3 (A1, A18): WaitX is a stub. No log shows whether the title calls it; if it does, a queue that should stall does not.
- V4 (A24): PresentX parameter block flags (do-not-wait, immediate, threshold) are ignored; immediate does not trigger the next origin.
- V5 (A23): a PresentX with an early token does not wait for the real origin (our origin is a tick).
- V6 (A1, A16): `forces()` releases held waits at present; `fence::block_until` and frame waits give up after bounds. These turn console hangs or legal long waits into continued execution without the value the title waited for.
- V7 (A2, A3): execution of an unclosed list is not modelled.
- V8 (A12): fence `set` is not a max; a lower value signalled later lowers `completed`.

## 5. Conformance tests

Existing tests (found through the code graph; all `cargo test -p victory-gpu <name>`):

| Axiom | Test (file) |
|---|---|
| A1, A12 | `signals_set_waiting_events`, `a_narrow_fence_wait_is_met_by_an_earlier_value_in_order`, `a_narrow_fence_wait_waits_for_its_value_alone`, `a_narrow_fence_wait_settles_once_it_has_stood`, `a_wide_fence_wait_settles_first` (fence.rs:272, 397, 336, 367, 315) |
| A1, A6 | `queues_keep_their_order_and_wait_for_each_others_fences`, `a_gathering_takes_other_queues_behind_a_signal_it_carries`, `submissions_take_those_behind_them_along` (queue/behind.rs:1441, 1392, 1463) |
| A12, A13 | `queue_signals_complete_at_once` (queue.rs:1455), `console_queue_slots_answer_in_both_layouts`, `newer_queues_have_their_methods_two_slots_later` (queue.rs:1485, 1522) |
| A15 | `timestamps_and_values_are_written` (queue.rs:1560) |
| A17 | `a_wait_compares_the_masked_bits` (list.rs:2854) |
| A21 (our modelled form) | `random_timelines_never_return_early`, `random_writer_timelines_never_return_before_the_writers_landed`, `level_0_is_the_default_and_waits_for_nothing` (throttle.rs:1070, 1224, 898) |
| A21, A25 | `the_flip_waits_for_the_oldest_unlanded_frame_and_nothing_else`, `the_gate_waits_for_the_previous_tokens_frame_and_no_more`, `writer_n_waits_for_the_frame_before_the_previous`, `a_stalled_card_gives_up_at_the_bound_and_counts_it_by_cause` (throttle.rs:828, 736, 1192, 875) |
| A21 (drain) | `the_gate_waits_for_the_latest_present_sent_at_or_before_the_frame`, `counts_are_per_frame_and_the_drain_is_apart` (host/drain.rs:368, 336) |
| A23 | `waits_end_on_ticks_and_count_frames` (frame.rs:556; checks ticks, not the early-token present) |
| A24 | `a_present_goes_behind_everything_before_it_met_or_not`, `a_held_present_lets_the_next_frame_through_after_a_while`, `the_title_goes_on_and_is_told_in_order` (queue/behind.rs:1491, 1621, 1519) |
| A19 (stand-in) | `passes_keyed_by_the_origin_count_fire_for_the_wrong_frame_and_lane_keys_never_do`, `the_gate_gives_each_frame_one_pass_in_any_order` (passframe.rs:448, 506); `a_copy_behind_a_flight_reads_what_the_flight_wrote` (host/card_steps.rs:2757) |
| A27 | `graphics_bind_clears_the_sample_mask_override_compute_keeps_it` (draw.rs:6901) |
| A30 | replay: `a_frame_is_recorded_and_replayed` (tests/replay.rs:1597); descriptor: `records_copied_as_bytes_are_made_at_the_next_sync` (descriptor.rs:2032) |

Missing tests, each a single assertion (names follow `contract_gx_<nn>_`):

| Id | One-line assertion |
|---|---|
| contract_gx_01 | A queue given Wait(f, 5) then a submission runs the submission only after `fence::set(f, 5)`, and a second queue's submission is not held. |
| contract_gx_02 | A list executed before Close is not sent to the card until Close; later submissions on that queue are sent after it. |
| contract_gx_03 | Closing an executed open list from another thread while the queue is used by a third thread does not deadlock. |
| contract_gx_04 | Two submissions with no sync, merged by `VICTORY_MERGE_SUBMISSIONS`, still give each fence value only after the work behind it ran. |
| contract_gx_06 | Signal on a queue with earlier flights in the air is told after those flights landed (never before), for plain Signal, SignalX and Signal2X. |
| contract_gx_07 | After Execute then Reset then re-record of the same list, the flight still runs the first recording's commands. |
| contract_gx_09 | An allocator's memory is not reused by a flight while an earlier flight that read it has not run. |
| contract_gx_12 | A lower value signalled after a higher one leaves `completed` at the higher value (decides V8). |
| contract_gx_13 | A bottom-of-pipe write with no write-back flag is stored when its list ran, not after the landing; with the flag it is stored after the landing of every earlier write. |
| contract_gx_16 | A queue that waits for a fence nobody signals still holds its later work at a present with `VICTORY_WAIT_FORCE=0`, and the default path logs and counts the release (decides V6). |
| contract_gx_17 | A held memory wait is satisfied by a title CPU write made after the submit call, within one line wake. |
| contract_gx_18 | WaitX with a null parameter block holds the queue exactly as Wait does (fails today: V3). |
| contract_gx_21 | With throttle `gate` an origin token T is not returned before frame T-1's last writer flight landed (exists in model form; add a real-host version on WARP). |
| contract_gx_22 | With period P the throttle holds token N until frame N-P landed (fails today: P unused, V2). |
| contract_gx_23 | PresentX with an early token does not return before the origin tick it was taken ahead of (fails today: V5). |
| contract_gx_24 | The immediate flag raises the next origin at once; do-not-wait on a still-queued resource returns the still-drawing code (fails today: V4). |
| contract_gx_24b | Presents are handed to the card in token order across two queues and threads. |
| contract_gx_26 | A flip event for frame F is never signalled before F's present was handed to the card and its flights landed. |
| contract_gx_28 | A bundle inherits the caller's root signature, heaps and bindings but not the caller's pipeline state, and its binds persist in the caller (first decide if the title uses bundles; then test). |
| contract_gx_29 | A BEGIN_ONLY barrier in one submission and its END_ONLY in the next leaves the resource in the end state at the second. |
| contract_gx_30 | A new list after Reset has no bound heaps, root signature or topology from the previous list. |

## 6. Open questions and the cheapest measurement

| Question | Cheapest measurement |
|---|---|
| Does this title call WaitX, ExecuteCommandLists2X, Signal2X, Wait32/64BitValueX, execute-before-close? (A18, A2, A13, A17) | Count the queue and list slots called per frame in one log run (the queue and list tables already log first calls); no new code beyond a counter per slot. |
| What flush flags do its SignalX, Signal2X and bottom-of-pipe writes carry, and how often does the CPU read the label words? (A13-A15) | Zero-copy mine item 4 count: per-frame labels by write-back flag, plus the reader probe on label pages. |
| What does a plain Signal flush (A14)? | The documentation is silent; only a PIX capture of a title Signal on a console would say. On PC-side: assume full and test the count of title Signals not followed by a CPU read. |
| Is queue order of completion guaranteed (A6)? | Same as A14; a capture of two lists with no sync on one queue. Keep FIFO as the layer's rule. |
| When does the GPU sample title memory relative to the submit (A19)? Is a title rewrite between submissions seen by the earlier list? | The stretch A/B itself: throttle 0 against `writer_n` with the rewrite counter inside the plan's read ranges (zero-copy mine item 2). A documentation search for "record-then-execute" samples (frame-scheduling-and-presentation sample code) is already negative. |
| Does the frame-event wait bound alone allow reuse of per-frame memory without a fence (A21 plus A10)? | The title's polling pattern is already logged (period 3, time-out 0, early token, blocks on flip); the open part is whether the console's present of an early token is the actual bound. Measure: log, per frame, origin T return time against present return time. |
| What is the title's real limit on lists in flight? Does the platform ring block the submit (A20)? | Count peak lists in the air per frame (drain.rs already counts), and the title's submit-call duration on the console is unmeasurable here; set `VICTORY_LATE_WAIT_LISTS` 32 against 256 and see only timing change. |
| Is a bundle used (A28), are split barriers crossing a submission (A29)? | Count `ExecuteBundle` calls and BEGIN_ONLY barriers whose END_ONLY is in a later submission; two counters in list.rs. |
| Are fence signals monotone in this title (A12, V8)? | Assert in `fence::set` under diagnostics (log when value < current); one run. |
| What do mesh-dispatch Y/Z and the console indirect record look like (MI-1, MI-2)? | Read the mesh page's full section for the count rule; compare to the shader lane tests in indirect.rs (`warp_clamp_doubles_split_console_groups_along_x`, `four_records_of_a_group`). |


## 7. Judge's review (M8, 2026-12-01)

Every axiom's page was re-opened. GX owns ordering statement 4 (when a title may reuse memory): GX-A10 for what is written, GX-A31 (new) for what is not. It is also the owner of the list, queue, fence and frame-event facts that CP, LD and WT had restated.

Changes made in this file:

- GX-A31 added (SILENT): the two reuse cases no page covers. MEM-A31 and CP-A17 point here.
- GX-A10 widened into the stated half of the reuse rule and made its single home.
- GX-A13, A14, A15 are REF rows to LD (what a signal or a bottom-of-pipe value publishes is ordering statement 2). GX-A19 is a REF row to CP-A2 / CP-A25.
- GX-A21: "a signalled origin implies the frame one period earlier has finished and flipped" kept only in the form the two pages support together (origin of N+P implies N presented and flipped), with the page's hedge and the limit that "completed" is about the display.
- GX-A18: the draft's "blocks the prefetch parser and constant engine" and "matters only for" were over-read from an example; reworded. GX-A1 and GX-A17: inferred halves marked. GX-A6: what is written about processing order added.
- Generation note added to the head of section 2 for the pages labelled for the first console family (A2, A3, A7, A16, A17, A21 to A24) and for the PC API pages.

Code-map entries checked against the code graph (explain) and, for bodies, the worktree:

| Entry | Graph | Verdict |
|---|---|---|
| A1 `queue.rs:808 wait` | `path::wait` did not resolve (ambiguous); grep: `fn wait` at :808 | right |
| A1 `release_held` queue.rs:312 and its callers | L312; callers `execute` :646, `present` :1055 | right |
| A2 `execute` queue.rs:575 | L575 | right: no open-list test |
| A7 `list::detach` list.rs:526 | L526; callers `execute` :617, `submit_cut` :164, `submit_split` :276, `behind::jobs_of` :1181 | right |
| A8 `list.rs:738 reset` | L738; called by `reset_x` :1932 | right |
| A12 `fence.rs:211 set` | L211; body: plain store of the value, no max | right: V8 confirmed |
| A16 / V6 `forces()` queue.rs:121 | L121; called by `present` :1066; default on unless `VICTORY_WAIT_FORCE=0` | right |
| A18 WaitX stub queue.rs:~1418 | comment at :1417-1418 ("ours only as logged stubs") | right |
| A21 `frame.rs:335 wait`, `throttle::frame_wait` throttle.rs:606 | L335 (calls `frame_wait` :350, `next_tick` :352); L606 (calls `origin_wait`, `origin_wait_for`, `flip_wait`) | right |
| A22 `frame.rs:101 set_interval` | L101; calls `load_interval`, `live`, `asked` | right |
| A24 `present` queue.rs:1033, `_parameters` :1037 | L1033; `_parameters` is passed to `note_plane` only (:1045) | right: flags never read |
| A27 `list.rs:2012 sample_mask_x` | L2012 | right |

### Struck

- From GX-A18: "a queue Wait blocks the prefetch parser and constant engine" and "prefetch participation matters only for ...": read out of an example.
- From GX-A21: the unconditional "a signalled origin implies ...": the page hedges, and the implication needs GX-A22.
- GX-A13, A14, A15, A19 as axioms of their own: duplicates of LD / CP statements; rows kept as pointers.