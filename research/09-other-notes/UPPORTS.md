# UPPORTS: upstream fixes ported by hand into our line

Worktree `build-upports`, branch `max/upports`, from `rel/0.4.5-dev.2` at 89c424147.
Every item is behind its own switch, default off; off is the old path. Labels:
MEASURED (we ran or read it), UPSTREAM-TESTED (a tester's numbers there), GUESS.
Builders work one after another; each appends its group below.

Note for any run: every switch whose value is `alt` flips on the same 20 s clock
(`perf.rs` ALT_FROM). Put at most one of these switches on `alt` in one run;
give the others a fixed value, or the halves are confounded.

## GROUP G1 Textures: first uploads (black faces), queue order, stand-ins

Builder 1. Commits on `max/upports` (oldest first): T1 60e73276f, T2 e573a5682,
T3 e8828c4f7, T4 9667e54ef, T6 77f833d9e. T5 and T7 not ported (reasons below).

### T1 `texture_first_upload` (live) - first uploads just over the room line ("black face fix")

- Switch: live `texture_first_upload`, launch variable `VICTORY_TEXTURE_FIRST_UPLOAD_MB`,
  choices `0` (off, launch default), `128`, `alt` (0 and 128 in turn), `256`, `512`.
  Side knobs (read once): `VICTORY_TEXTURE_FIRST_UPLOAD_WINDOW_MS` (5000),
  `VICTORY_TEXTURE_FIRST_UPLOAD_WINDOW_MB` (unset: the window cap is the headroom).
- On: when `resource::room` says no, a due slot picked by index whose host copy of its
  own view was never made (the slots that waited black or flat; draw.rs refusal at
  `!room && !source`) is made anyway if all hold:
  host copies of filled textures + this one stay under room line + allowance, never past
  80 % of the budget; if it needs new card memory, the card stays under its budget; over
  the budget it must fit a free range of the texture blocks that exists now
  (`pool::texture_widest_free`, aligned 4 KiB up to 64 KiB, else 64 KiB); the 5 s window
  has headroom left; the PC's commit admits the pass (else the pass stops, window unspent).
  `VICTORY_TEXTURE_BUDGET_MB` stays absolute. After a first upload the card is asked again.
  While on, the ordinary queue's room line is lower by `VICTORY_FACE_HEADROOM_MB` (256,
  0-512; upstream 25b3b5ce9), kept for these slots; the `no room` warn's `limit_mb` shows it.
  On our 90 % line the 80 % texture-copy ceiling and the whole-card budget are the binding
  bounds, so the MB value acts mostly as on/off unless `VICTORY_TEXTURE_ROOM_PERCENT` < 80.
- Look for (log): once `texture_first_upload on (...)`; at the first admission
  `first host texture admitted just over the room line (texture_first_upload)`; every 5 s
  `texture_first_upload=128: first host textures admitted just over the room line in the
  last 5 s: N; decisions: A allowed, B refused by VICTORY_TEXTURE_BUDGET_MB, C without the
  card's numbers, D with the allowance 0, E at the copies' ceiling, F at the whole card's
  budget, G at VICTORY_TEXTURE_KEEP_FREE_MB's cap`. It only acts while the card is past
  the line: the existing warn `no room for textures picked by index` must be there too.
- Frames: character faces and skin in close-ups after the card has filled (minutes into
  play, cutscenes after a drive); slots that stayed black or flat. Expected: textured
  faces where off shows black/flat. With `alt`: compare 20 s halves in the same scene.
- Watch: the `memory now` lines (card in use against budget) - the allowance lets the
  card go past our 90 % line, up to the budget; any 0x8007000E / list that does not close.
- Untested: MEASURED only by unit tests (decision, window, widest range). Not run in the
  game. UPSTREAM-TESTED: #4095 (faces) closed "confirmed fixed in .30.02"; PR 4199's author
  (RTX 5070 12 GB, 7 h): without the per-pool range 1.25 million admissions in 20 min and
  0 refused at the whole card; with it refusals counted again. Not ported: upstream's
  `sampled_lately` look (only slots a shader sampled in the last 120 frames; no such record
  here, item S-SAMPLED); PR 4199's two-pool split (our pool.rs has one pool; ported as the
  alignment choice). GUESS: on a 16 GB card past the line this cures waiting black faces.

### T2 `texture_fresh_first` (live) - never-uploaded slots first in the texture queue

- Switch: live `texture_fresh_first`, variable `VICTORY_TEXTURE_FRESH_FIRST`, `0` (off),
  `1`, `alt`.
- On: `TextureQueue::due` hands out never-looked-at (fresh) slots first, newest and oldest
  write in turns as before, and keeps every 8th place for slots looked at before (memory
  not there yet, uploaded in part, re-looks after a whole upload); a lane that runs out
  leaves its places to the other. Off: every re-look goes ahead of every fresh slot
  (descriptor/host.rs `due`), so a pass the re-looks fill hands out no fresh slot.
  Remapped slots: in our queue a slot made due by its memory being mapped, unmapped or
  written goes through `TextureQueue::changed`, which clears its looks, so it is already
  in the fresh lane; no extra flag needed (unlike the tree upstream discussion 3556 is
  about).
- Look for: once `texture_fresh_first on (...)`; every 5 s (while 1 or alt, both halves
  counted) `texture_fresh_first=1: the queue of textures picked by index in the last 5 s,
  N passes; per pass X slots due looked at before (again) and Y never looked at (fresh);
  handed out A again and B fresh; the fresh ones had waited W frames since their write on
  average, M at most`. The first run answers how often `again` fills a pass (off half:
  B near 0 while Y > 0).
- Frames: textures that show white or gray first and then right (the flicker), entering
  new areas and after camera cuts. Expected: shorter fresh wait (W, M) and fewer such
  flashes with 1. GUESS that it causes the flicker.
- Untested: unit tests only (order, share, lane counting keeps the old order). Never run.

### T3 `VICTORY_NEUTRAL_ALL_KINDS=1` - gray stand-ins for 1D, 3D and cube slots

- Switch: environment `VICTORY_NEUTRAL_ALL_KINDS` (read once, like its neighbour
  `VICTORY_NEUTRAL_UNMAKE`), `1` on, default off.
- On: a slot waiting for its texture whose view is 1D, 1D array, 3D, cube or cube array
  shows a gray stand-in of its kind (1 texel, 1x1x1, 1x1 with all six faces; the
  `VICTORY_NEUTRAL_RGBA` texel) instead of a null view (zeros, black). 2D views unchanged.
- Look for: once `textures: 1D, 3D and cube slots waiting for their texture show a gray
  stand-in of their kind`; once per kind made `textures: gray stand-in made for Cube views`;
  every 5 s `texture slots shown a gray stand-in since the start, by kind
  (VICTORY_NEUTRAL_ALL_KINDS=1): 2D a, 1D b, 3D c, cube d`.
- Frames: reflections, sky/ambient lookups, volume fog while streaming in (first seconds
  after load, fast travel). Expected: black blotches from waiting cubes/volumes turn gray.
  If c and d stay 0, nothing changes in that scene.
- Untested: the GPU test makes each stand-in and checks kinds (needs the card); not run in
  game. Upstream gives no numbers (author only). GUESS which artifacts it touches.

### T4 `heap_windows_used` (live) - heap-pass windows stamped as used

- Switch: live `heap_windows_used`, variable `VICTORY_HEAP_WINDOWS_USED`, `0`, `1`, `alt`.
- On: each window of title memory the heap buffer pass names (draw.rs `heap_buffer_pass`)
  gets `used` set to now (`shadow::heap_used`). In our tree the windows the pass holds are
  never let go anyway (their Arc is held; shadow.rs `let_go_idle`), so the stamp only
  matters for a window the pass drops when its slot is written again, for the LRU of
  `window_budget_mb` and the low-RAM shed once nothing holds it, and for the window audit.
- Look for: once `heap_windows_used on (...)`; every 5 s `heap_windows_used=1: window
  stamps by the heap pass in the last 5 s: N`. Compare `sweep: N host copies of windows
  ... let go` trail lines and window re-makes between halves.
- Expected: GUESS little or nothing on a 16 GB card. UPSTREAM-TESTED (#4036, RTX 5060 8 GB:
  card time 57-60 -> 32 ms) came from its `card_late` window order and 8 GB window room,
  which we do not have; not ported.
- Untested: unit test of the stamp (needs the card). Never run.

### T5 `VICTORY_SMALL_WHEN_FULL` - NOT PORTED

- Reason: upstream PR 2493 (52bce7915) is about 500 lines across resource.rs (make_small,
  grow_small, small_base, a `small` level on each texture's host state, a want_level
  exception), draw.rs and descriptor/host.rs; it changes how host copies are made and
  replaced, and the inventory puts it after T1, which may remove the need. Too large to
  port safely in this slot. Where it would go: our draw.rs refusal (`!room && !source`,
  now beside the T1 branch) and resource.rs `want_level` (~1408) / host copy making.
  Do it only if a T1 run still shows black or clay textures on a full card.

### T6 `VICTORY_TEXTURE_KEEP_FREE_MB` - part of the budget kept free of host copies

- Switch: environment `VICTORY_TEXTURE_KEEP_FREE_MB` (read once, like its neighbours
  `VICTORY_TEXTURE_BUDGET_MB` / `_ROOM_PERCENT`), MB, 0 off (default), at most 8192;
  upstream's default is 512.
- On: cap for all host textures = budget - N - (card bytes that are not host textures).
  A T1 first upload is refused past the cap (reason "keep free"); the idle sweep
  (resource.rs `let_go_idle`), past the cap, takes copies idle 5 s and more down to it.
  Normal (under-the-line) uploads are not touched, as upstream.
- Look for: once `host texture copies keep N MB of the card's budget free`; every 5 s
  `VICTORY_TEXTURE_KEEP_FREE_MB=512: host textures X MB against a cap of Y MB now; sweeps
  that went down to the cap in the last 5 s: S`; T1's line counts G refusals.
- For 8 GB testers ending in 0x8007000E / 0x887A0007. On our 5080 GUESS no effect unless
  the card runs within N MB of its budget.
- Untested: unit tests (cap, fit, sweep). UPSTREAM-TESTED weakly (author's 8 GiB run; a
  scout noted 8 GB cards still ending 0x8007000E). Never run here.

### T7 texture-queue write batching (`VICTORY_QUEUE_BATCH_MAX`) - NOT PORTED

- Reason: upstream's batch (PR 1937, PR 3514) keeps the order of writes from several
  recording threads with a per-slot state word (`slot_state`, a seqlock-like counter
  checked before and after each batched op is applied). Our queue has no such state:
  `queue_texture` (descriptor/host.rs ~3517) takes the queue lock per write. Batching
  without it can apply a stale write after a newer one from another thread. It would need
  that machinery first; and our queue lock wait has never been measured (no lock-wait
  counter in our descriptor code), so the gain is unknown. Measure the wait first.
