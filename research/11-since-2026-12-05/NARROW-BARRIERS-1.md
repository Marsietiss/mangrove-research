# NARROW-BARRIERS-1: Darner's narrow barriers ported as `VICTORY_NARROW_BARRIERS` (Sonnet 5.5, 2026-12-07; no game)

Branch `max/narrow-barriers` (worktree `W\build-narrow-barriers`, from integration `84fefc132`). Code: `crates/victory-gpu/src/list/narrow.rs` (+ `narrow_tests.rs`).

## Scope table

| id | status | evidence |
|---|---|---|
| S1 | done | four sub-modes with Darner's parser, live switch (mod menu, `list_switches`), default off, count line with unaccounted 0, credits (module header, CREDITS.md, CHANGES.md). Every sub-mode has a site (section 2). "Off submits the same barriers" is CODE (every new path sits behind the switch), not compared on a recorded stream |
| S2 | done | contract map (section 4), cases (section 5), a must-fail test per mode, Darner's two tests ported; 12/12 and the real-device test pass. Stated limits, all U_Lim: the list of our own passes is from reading; `groups` trusts the title's stage scopes; items under "Not covered" |
| S3 | done | tests through `tools\lock` (section 9), branch queued on the merge train, this note, WORKBOARD line; arms and answering lines in section 7 |

Branch `max/narrow-barriers`; commits in `git log 84fefc132..max/narrow-barriers`.

## 1. Switches

| switch | live name | values | default | off means |
|---|---|---|---|---|
| `VICTORY_NARROW_BARRIERS` | `narrow_barriers` | `0`, `place`, `groups`, `legacy`, `sync`, comma list, `all` (Darner's parser) | `0` | every site records what it recorded before; nothing counted, no line |
| `VICTORY_NARROW_PLACED` | `narrow_placed` | `0`, `1` | `0` | a copy placed in title memory (heap twin, in place) keeps the full barrier |

`VICTORY_NARROW_PLACED` is not Darner's: Darner names every host copy it finds, placed windows included. It is separate so the conservative default can be tried against Darner's behaviour in one launch.

## 2. Sites (Darner -> ours)

| sub-mode | our site | narrowed form |
|---|---|---|
| `legacy` | `list.rs` `barrier()` | read-only buffer transitions and split begins add nothing; the others get an enhanced buffer barrier (SYNC_ALL/SYNC_ALL, ACCESS_COMMON) per host copy of the range |
| `groups` | `list.rs` `barrier_groups()`, and `list/thin.rs` (classified at record time, tape marker bit 63) | per title barrier: nothing, buffer barriers on the copies, a UAV barrier on the texture (or its depth twin), or a global of that sync scope |
| `sync` | `list.rs` `sync()` | skipped only if every flag is an invalidate or a front-end selector |
| `place` | `host/place.rs` `place_copy` and `place_source` (the counterpart of Darner's placed-copy barriers) | buffer barriers on source and destination instead of `wait_for_all` |
| none | `draw.rs` ray-tile fences (`tile_lists::fences`) | **not narrowed** (not Darner's `place`); only counted |

`snapshot_placed_constants` is unchanged. Every Darner sub-mode has a counterpart; none was left unported.

## 3. What keeps the old barrier (counted as "kept global: reason")

Sub-mode off; `VICTORY_MERGE_SUBMISSIONS=1` (every site); in a legacy call: a UAV barrier on no resource, an aliasing barrier, a texture's shader writes with no host barrier; a range over 64 MiB; over 32 copies; a placed copy (unless `VICTORY_NARROW_PLACED=1`); memory also mapped in place elsewhere; the by-address directory busy (try-lock); no host copy found; no enhanced barriers; in `groups`, a barrier it cannot read. A legacy call is all or nothing: one refusal and it records exactly what the switch off records.

## 4. Contract map (kit 10.0.26100.9661, `docs/contracts/GX.md`; own words)

| rule | what the narrowed form does | verdict | test |
|---|---|---|---|
| layer A5 (keep every barrier / partial flush / fence as an ordering edge), GX-A5 (without one, work overlaps and caches are not coherent) | `legacy`/`groups` on a written buffer: execution waits (SYNC_ALL in `legacy`), visibility for every host copy of the range | KEPT for the named memory. SILENT whether a title may rely on a barrier of one buffer to publish writes to another resource: **no default change without the user's sign-off** | `legacy_never_drops_a_write`, `groups_keep_what_orders_shader_writes` |
| same | read-only transitions add nothing | ASSUMES the write was published by the earlier write-to-read barrier | `narrow_barrier_classification` |
| GX-A29, layer A29 (split barriers) | begin adds nothing, end is narrowed | ASSUMES. The kit's enhanced-barrier page has the console act at the begin side; we act at the end side (later), SILENT whether a title relies on the earlier point. The same is already true of textures today | `legacy_never_drops_a_write` |
| layer A5 (partial flushes are edges) | `sync` keeps every partial flush, idle, write-back, block-data and unknown flag, and a sync with no flags | KEPT for waits; ASSUMES an invalidate alone needs nothing on our card | `sync_keeps_every_wait` |
| none (host barrier classes of Darner's) | `groups`: SYNC_NONE entries and read-to-read add nothing | SILENT | `groups_keep_what_orders_shader_writes` |
| GX-A4 (no flush at a submission boundary) | our barriers are unchanged across lists; with merged submissions every site keeps the old barrier | KEPT | `legacy_falls_back_whole`, `sync_keeps_every_wait`, `place_names_both_ends_of_a_copy` |
| layer A5 | `place`: all earlier work on source and destination done before the copy, later work sees it, later writes of the source wait for the read | KEPT for those two buffers | `place_names_both_ends_of_a_copy`, `narrow_on_a_real_device` |

## 5. What the global barrier protected, case by case

| case | answer | contract label | test |
|---|---|---|---|
| aliases / one title buffer in several host resources (title buffer copy, window, view's own copy, heap twin, by-address arena) | `shadow::holders` walks all of them and names every one, or keeps the full barrier | KEPT (layer A5) | `every_copy_of_a_range_is_found`, `legacy_never_drops_a_write` |
| depth textures (barrier belongs to the colour twin) | `legacy` uses the unchanged `host_barrier` (twin); `groups` names `twin_resource` | KEPT (layer A5; the twin is ours) | `narrow_on_a_real_device` |
| UAV write to a texture or non-buffer in the same batch | `legacy` keeps the full barrier if the texture got no host barrier; aliasing and title-global too | KEPT (layer A5) | `a_call_with_an_unhosted_texture_write_is_not_narrowed`, `legacy_falls_back_whole` |
| split barriers | table 4 | ASSUMES (GX-A29) | `legacy_never_drops_a_write` |
| indirect arguments | `State::synced()` runs at every narrowed or skipped barrier and sync | KEPT (ours: arguments may be shader output from a sync on) | `narrow_on_a_real_device` |
| title syncs name no resource | `sync` only skips; nothing is merged or moved | KEPT for waits (layer A5) | `sync_keeps_every_wait` |
| cross-queue order (separate `ExecuteCommandLists`) | `queue::merge_on()` keeps every barrier | KEPT (GX-A4, layer A4) | `legacy_falls_back_whole`, `sync_keeps_every_wait`, `place_names_both_ends_of_a_copy` |
| our own passes (compare list, fetch from writers, indirect clamp and batch, card copy steps, host RT counts and builds, sends; also placed copies and ray-tile fences) | each records its own barrier or transition; the port changes none except the placed-copy waits under `place` | host-only (no title rule) | `our_own_passes_keep_their_own_barriers` (source guard: fails if one of the named functions loses its barrier). The LIST of passes comes from reading the code, not proven complete (U_Lim): a missed pass would show as corruption in the `legacy` arm |
| copy-queue readers | nothing of the copy queue's is touched | unaffected (no change) | none: there is no changed behaviour to test |

**Main risk of the `groups` arm (U_Lim, no test).** `groups` (as Darner) waits with the title's own sync scopes (for example compute shading -> execute indirect). That is right only where we run a title stage as the same host stage. Where our layer reads or writes the buffer in another stage and records no barrier of its own, the scoped wait can miss it. The indirect clamp, the replaced and RT passes and the placed copies record their own; no full audit was made. `legacy` waits with SYNC_ALL and does not have this risk.

Not covered (U_Lim): a copy that another thread makes for the first time while this list records its barrier is not named (lists are recorded in parallel; first use of a new copy only); a placed copy taken out of the tables while a list still binds it (`in_place_let_go`, title memory remapped under a list) is not found by `holders`; the read-only views of `VICTORY_ALIAS_EXTRA_BUFFERS` are not named (no shader writes them); enhanced buffer barriers on buffers that legacy copies and promotions also use (the DirectX spec asks for COMMON there; Darner and #799 do not do it; the real-device test below says what this driver does).

## 6. Expected effect (GUESS until measured)

The DirectX enhanced-barrier spec has SYNC_ALL wait for all earlier work even on a resource-named barrier: naming a copy narrows the cache and visibility scope, not the wait. So `legacy` most likely gains from the barriers it **drops** (read-only, split begins) and little from those it narrows. `sync` and `groups` can narrow or drop the wait itself. With `VICTORY_HEAP_TWIN=1` (run 152826: about 35,000 buffer lookups a frame answered by the twin) many `legacy` calls may stay global for "copy placed in title memory"; the count line says how many, and `narrow_placed=1` is the live flip for it.

Darner's default is off. External figure only: [trustno1 #799](https://github.com/trustno1-coder/VIctory-NVIDIA/issues/799), RTX 3060, submitter 68.4 -> 63.4 ms, GPU busy 65 -> 73 % (their rig, not ours).

## 7. Arms for MAX (one launch, all live; `VICTORY_CARD_TIMES=0`)

Reference: run 152826 (card busy 27.7 ms of 35.6 ms; stamped title dispatches 13.6 ms). No baseline arm.

| arm | `narrow_barriers` | `narrow_placed` |
|---|---|---|
| 1 | `legacy` | `0` (then `1` in the same arm if the line says "placed") |
| 2 | `sync` | `0` |
| 3 | `groups` | `0` |
| 4 | `place` | `0` |
| 5 | `all` | as the better of arm 1 |

`legacy` first: it is the site COMPUTE-DECOMP-1 named. A mode whose count line shows 0 candidates was not exercised (the title may use only one of `ResourceBarrier` / `Barrier`): that is NOT OBSERVED, not "no gain".

Lines that answer:
1. `the card's clock per frame: nothing of ours queued X ms (...)`: card busy = frame ms - X (152826: 35.6 - 7.9 = 27.7). Frame ms from the frame-rate line.
2. `narrow barriers per frame (VICTORY_NARROW_BARRIERS=...)`: per site `seen = skipped (split begin) + skipped (nothing to order) + narrowed (to N host buffers) + kept global [by reason], unaccounted 0`, and calls with a global barrier. Printed only with a sub-mode on.
3. Only to see which kinds moved: a second, stamped launch with `VICTORY_CARD_TIMES=1`: `TOTAL card busy` and `title dispatches` against 27.7 / 13.6 ms.

Correctness observer: NOT OBSERVED by any counter. Eyes on the frames (flicker, missing geometry, indirect draws) in the arm. The tree-flicker work (TREE-VANISH-3, indirect arguments) is separate: judge it with the switch off.

## 8. Sources used

1. graphify-notes (first), graphify-code: `barrier`, `host_barrier`, `sync`, `barrier_groups`, `buffer_bytes`, shadow tables, callers. graphify-kit: barrier pages.
2. Contracts `docs/contracts/GX.md`; kit pages on enhanced barriers, D3D12.X differences, Scarlett GPU synchronisation, ResourceBarrier, the Scarlett flush flags (own words only).
3. Exa: one search (D3D12 enhanced buffer barrier scope and NVIDIA barrier cost); offline DirectX-Specs for the spec lines.

## 9. Tests (all through `tools\lock`, 2026-12-07)

| run | result |
|---|---|
| module + switch tests | 11/11 `list::narrow` pass; 45 passed, 1 failed, 1 ignored. The failure, `switches::tests::every_victory_variable_read_is_declared`, is the known base failure in `tools/check-groups.json` and names none of these switches |
| `narrow_on_a_real_device` (RTX 5080, ignored test run by name) | pass; **debug layer on: 0 messages, 0 errors**; list closed and ran. MEASURED for copy-promoted buffers and the edges of all four sites; not exercised with a dispatch writing the buffer in the same list (U_Lim) |
| `list::` and `host::place::` | 33 passed, 0 failed, 2 ignored |
| after adding the own-pass guard | `list::narrow` 12 passed, 0 failed, 1 ignored (the real-device test) |

No full `check.py` (per brief). Not run in the game: effect and picture are NOT MEASURED.
