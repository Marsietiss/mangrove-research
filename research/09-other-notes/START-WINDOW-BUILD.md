# START-WINDOW-BUILD (12-01): the spare for the title's heap, built (Sonnet)

Branch `max/start-window` (worktree `build-startwin`, repo `ext\VIctory`), off rel/0.4.5-exp 2f35691b6. Labels: CODE / MEASURED (unit tests on this PC, Windows 11 build 26200) / UPSTREAM / KIT / EXA.

## Sources used
- Code graph (`graphify explain` on `xmem.rs::address_range`, 5 connections, L122): XMemVirtualAlloc, watched_reservation and one test are its only callers. `Section::window` is not in the (old) snapshot; read in the worktree.
- Kit graph (graphify-kit, GDKX 10.0.26100.9661): XMemVirtualAlloc reference and "Virtual Memory Allocator" pages exist; nothing in them about a PC address window. KIT: the console guarantees an ordinary 2 MiB aligned placeholder to the title (MEM-A4/A5); the [4 GiB, 2^37) window is OUR rule (decision 0001 / #218), the kit is SILENT. Kept: MEM-A4/A5. Title-visible change: only the heap's address, still inside the window.
- Exa (search words only): Microsoft VirtualFree page (split = `MEM_RELEASE | MEM_PRESERVE_PLACEHOLDER`; full release needs size 0), a write-up on placeholder split/replace rules (replace needs exact base and size; section replace only for data/pagefile sections).
- gh GET (untrusted data): authors read from commits and PRs: f72cec771 = trustno1-coder (commit), #2263 = botto854 (for the report #2081), #3353 = kibagami-nc, #3787 = Lyrnc, #4935 = lingbz112 (464ac0dd7, d567da7fc). No upstream code copied: the module is written again (VirtualQueryEx first fit, split hand-out, own tests).

## Where it starts (CODE)
First place: `apps/victory/src/main.rs`, the `Run` arm, right before `victory_hle::runtime::set_title_args` / `run::run`. After `d3d12_runtime::choose()` (which only picks the SDK version number; d3d12.dll is delay-loaded) and logging; before `streamline::init` (run.rs, the first Streamline / NGX load), before `host.rs:1511` (the host D3D12 device) and before `upload::reserve_early` (host.rs:1620, after the device). So the spare is taken before the driver's D3D12 device exists. Whether the NVIDIA driver loads nvcuda during device creation itself: not measured by us (UPSTREAM #2081 says NGX/NVAPI); the spare is in place before either way.

## What it does (commit 1, 266b4a144, switch `VICTORY_TITLE_SPARE_MB`, default unset = no call)
- New `crates/victory-hle/src/modules/title_spare.rs`. `VICTORY_TITLE_SPARE_MB=<n>` (capped 16 GiB) or `auto` (6,300 Series X, 4,200 Series S; the test value is 6300). Unset, empty, 0, junk: nothing is called (test `off_makes_no_call` counts OS calls = 0). Wine: no spare (log line).
- Reserve: `VirtualQueryEx` walk from 4 GiB, lowest 2 MiB aligned free run that holds the size, inside [4 GiB, 2^37); then `VirtualAlloc2(base, MEM_RESERVE | MEM_RESERVE_PLACEHOLDER, PAGE_NOACCESS)` at that exact base with no address requirements (those failed with placeholders on build 26300, #4935). Reserve only: no commit, no commit charge. Never touches the low 4 GiB.
- Hand-out: in `XMemVirtualAlloc`, only a constrained (no base) request that is a placeholder (the title's heap: kind 64 KiB pages, no commit) and is at least max(1 GiB, spare/2) and fits the left part and its alignment: the front is split off with `VirtualFree(base, size, MEM_RELEASE | MEM_PRESERVE_PLACEHOLDER)` and returned as it is: the title gets an ordinary placeholder, the same as `VirtualAlloc2` would have made, so every later call (map views over it, `MEM_REPLACE_PLACEHOLDER`) works as today. All the bookkeeping after the call (memory class, GPU notes) is unchanged. A request equal to the whole spare is handed over without a split (Windows refuses a split of the whole: 487).
- MEM_REPLACE_PLACEHOLDER paths (probed, test `what_replaces_a_placeholder`, build 26200): plain `VirtualAlloc2` reserve and reserve+commit, the same with `MEM_WRITE_WATCH`, and `MapViewOfFile3` of a pagefile section all accept it. The hand-out itself needs none of them (the title's heap is a placeholder). Non-placeholder requests (reserve/commit, write-watched blocks, `watched_reservation`) never use the spare.
- Give back: a thread polls `frames_begun()`; at the first frame or 60 s the left part is released (`VirtualFree(base, 0, MEM_RELEASE)`), log "title spare given back". Any refusal of a constrained request while some spare is left gives it back and asks Windows once more. Any failure of a split gives the whole spare back, logs once (warn), and the request goes on exactly as today.
- Log lines: `title spare reserved (VICTORY_TITLE_SPARE_MB)` (at, mb), `title spare handed out` (at, size, left), `title spare given back` (why, left, ok), `title spare: ... going on without`.

## Switch 2 (commit 2, 2e65ec2a4, `VICTORY_SECTION_VIEW_HIGH=1`, default off)
`Section::window` (the kept whole-section view for writes): with the switch, a free run above 2^37 (to 2^47) is found by the same first fit, held as a placeholder and the section mapped over it (`MapViewOfFile3`, `MEM_REPLACE_PLACEHOLDER`). Any refusal releases the placeholder and falls back to `MapViewOfFile` where Windows picks, as today. Idea of #4935 (lingbz112), written again. Not title-visible: the title never sees this address (it is our write view). Off = same code path as before (one extra branch on a cached bool).

## Tests (must-fail cases built in; all MEASURED here)
`cargo test -p victory-hle title_spare::` 7 of 7 and `the_high_section_view...` 1 of 1 pass, single-threaded and in the smoke group.
- (a) `a_full_window_refuses_the_request_unless_a_spare_was_held`: control first: a 160 MiB window filled with 2 MiB placeholders, the scaled 90 MiB request is refused (assert, so the case proves itself); then with a 96 MiB spare held and the window filled again: no filler lands in the spare, Windows alone still refuses, the request is served from the spare, as a placeholder of exactly 90 MiB.
- (b) `a_plain_reserve_does_not_consume_the_spare` and `xmem_virtual_alloc_serves_a_placeholder_from_the_spare` (through the real `XMemVirtualAlloc`): reserve/commit and plain reserve do not touch it, a small placeholder is not served from it, the placeholder request is.
- (c) `a_wrong_size_split_returns_487_and_leaves_the_spare_whole`: probed answers on 26200: split of the whole placeholder = 487, of an address that is no placeholder = 487, longer than the placeholder = 87 (not 487); the spare stays whole after each; our own `take` makes no call for an oversize request. Note: a 4 KiB-off size is accepted by Windows (granule 4 KiB), so no assert there.
- (d) `after_giving_up_the_old_path_works`: a refused split (fault hook) gives the whole spare back once; the request refused before (control assert) then succeeds by the old path.
- (e) `off_makes_no_call`: parse table, and zero OS calls from reserve / hand-out / retry with the switch unset.
- Commit 2: `the_high_section_view_lies_above_the_window_and_falls_back`: view at or above 2^37 and 2 MiB aligned, bytes shared with a second view, address free after unmap, a refused map (bad handle) returns None and leaves the same room free for the next try.

## check.py (quote)
`- 17:53 CHECK build-startwin 2e65ec2a4 vs base 2f35691b6: smoke 334/0; NO NEW FAILURES; log check-logs\20261201-175316-build-startwin.log`

## Title-visible (the addresses a title gets)
Same range as today: the heap placeholder lies in [4 GiB, 2^37) (the spare is searched there only, 2 MiB aligned; the handed block is at the spare's base, the lowest free 2 MiB aligned run that held the whole spare). Without a spare Windows picks the lowest fit that satisfies the requirements too; the exact address can differ from today's (0xeea600000 was seen with DLSS off). Nothing else the title sees changes: kind, size, protection, alignment and the "placeholder, 64 KiB pages, no commit" state are the same. Spare off: byte-identical calls. Owed: an eye/count run with DLSS on and `VICTORY_MEMORY_MAP=1` (not done: no game).

## Not done / risks (GUESS unless marked)
- Not run in a game. Whether the 5080 line ever fails is unmeasured (#8 is not reproduced here).
- With `auto` the spare is held until the first frame; Streamline/NGX then see 6.3 GiB less in the window during that time: harmless for CUDA's 36 + 28 GiB only if enough room is left elsewhere (UPSTREAM #2263 says CUDA moves its 28 GiB above 2^37).
- The `frames_begun()` counter counts frames the title has begun; if the title never begins one, the 60 s timer gives it back.
- #3787 (room check before every constrained VirtualAlloc2, Series S hang) is NOT ported here (separate stage).
