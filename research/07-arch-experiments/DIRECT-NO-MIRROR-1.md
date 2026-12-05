# DIRECT-NO-MIRROR (ARCH-1 B1 title->mirror elimination, "decide before copy")

Agent FA-DNM-2 (Opus), continuing DIRECT-NO-MIRROR-1 (died at its rate limit, no note).
Branch `exp/direct-no-mirror`, worktree `W\build-direct-no-mirror`, base b61026de3 (UMA-POSITIVE-1).

## Commits
- 83c6742ce DIRECT-NO-MIRROR-1 (previous agent): the switch, the stale set, the skip, title->upload send, fills, poison, tests.
- a8e8967b9 DIRECT-NO-MIRROR-2 (this agent): the previous agent's uncommitted fixes (backup
  `W\recovered-uncommitted\build-direct-no-mirror-83c6742ce-1810.patch`), reviewed and finished, plus the count line by reason
  and a cheap armed poison check with a positive control.

## Exe and settings
- Exe: `W\rel045-dev2-check\cause-b1-rev\play-coolfox\victory-dnm-a8e8967b.exe`,
  sha256 `683c4ec6e3e6466c3b0d0d11973a057d1a422bced5ebc53dd143f05ecbbc3626`, 15,614,976 B; `cargo build --release -p victory`
  through tools\lock (owner DNM2); embeds a8e8967b9 and the new line text. Not run (no game, by brief).
- Settings: `my-settings-dnm-on.txt` (CRLF) = `my-settings-umapos-copy.txt` (the COPY baseline of run 045200: no direct reads)
  + `VICTORY_DIRECT_NO_MIRROR=poison` + log target `victory_gpu::shadow::dnm=info` (already under `victory_gpu::shadow=info`).
  `poison` = the mechanism ON (same as `1`) with the check armed. For a check-free timing arm: `=1` (one line).
  The rig already has `unified-read-blocks.txt` (UNIFIED_BACK=1 read guard).

## What it does (switch `VICTORY_DIRECT_NO_MIRROR`; unset/0 = today byte for byte: no look, no count, no line)
Today a card copy (a buffer in the card's own memory with a CPU-side staging = "mirror") pays two CPU copies per dirty byte:
title -> mirror at the refresh, mirror -> upload memory at the send (then upload -> card on the GPU). With the switch on, the
refresh of a plain two-copy card copy does NOT copy: it marks the range stale and pushes it to the card's dirty list in the same
call (`Shadow::dnm_skip`, shadow.rs). The send reads stale pieces straight from title memory into upload memory
(`split_moves` -> `title_moves`, send.rs): one CPU copy instead of two. Readers that need the mirror fill it first
(`dnm_fill` under the stale lock: a declared shader write's baseline, pair words, a diff/echo refresh, the no-own-upload
staging copy); a landing that meets a stale mirror adopts the card's bytes there (`dnm_adopt`, counted, must be 0).
Refused (the refresh copies as before), counted by reason in MB and runs: the mirror is diffed (changes_only / SEND_CHANGED /
keep-stores / landing echo), lazy pages ahead, epoch / ARCH-2 canary or shared block, not a two-copy card copy (the mirror is
what the card reads: host copies in shared memory, placed copies), a pending GPU writer in the same 64 KiB piece, the twinned heap.
Forced off by VICTORY_SEND_OWN=0 or VICTORY_UPCOPY_CHECK=1 (the card copies out of the mirror).

## Run lines (what answers it)
- `DIRECT-NO-MIRROR per frame (VICTORY_DIRECT_NO_MIRROR=Poison): CPU copy removed X MB/frame net (title->mirror not made ... MB
  in ... runs, minus mirror refreshed later on demand ... MB); title->upload ... MB in ... runs; GPU-direct ... MB; on demand by
  consumer MB [declare, pairs, diff/echo take, no own upload, other]; refreshes forced to copy title->mirror by reason, MB in runs
  [...]; ...; skip site reached/NOT EXERCISED`. Positive control of the mechanism: `skip site reached` + skipped MB > 0.
- `DIRECT-NO-MIRROR poison check (page heads ...)`: `N carried the pattern` must be 0, and that 0 counts only with
  `positive control at the send: k of k stale pieces held the pattern = PASS`. `NOT EXERCISED` = no observation.
- Frame line `preparing ... copies X ms Y MB` and `preparing split ... front (+copies)`: COPY 045200 had copies 11.3 ms /
  58.8 MB, front +10.0 ms; card copies sent up 24.4 MB/frame (`host copies in the card's memory` line), own send 22.9 MB in 1.49 ms.

## Correctness, per mechanism (ordering kept / what guarantees it / must-fail test, mutation-checked)
1. Skip + stale mark (the danger case: a consumed write-watch/guard record with a skipped copy). Ordering: the card must get
   title bytes read after the ask that cleared the record. Guarantee: STRUCTURAL - the only way to skip is `dnm_skip`, which
   marks stale and pushes the card's dirty range in the same call, before either is visible to a send (under the pending lock);
   the stale mark is removed only by a fill (title bytes into the mirror), `copy_now` (same) or a landing adopt. A stale range
   never needs a new write-watch record to be fixed: every mirror reader fills first. Tests: `a_skipped_refresh_keeps_its_dirty_
   record_and_marks_the_mirror_stale` (off arm = control), `a_resend_of_a_stale_range_reads_title_memory`,
   `a_declaration_and_a_diff_refresh_fill_a_stale_mirror_first`. Mutations: M1 no stale mark -> 8 tests FAIL; M2 no card dirty
   push -> 3 FAIL. Restored.
2. Send of stale pieces out of title memory (CP-A2: read inside Host::submit, before Execute; moved from the refresh to the send,
   both after the asking: KEPT; the read moment of the CPU path is a design choice the contract allows (CP.md row 82)).
3. Landing baseline (LD-A1): a declared write fills its 64 KiB pieces at the declaration and a refresh beside a pending writer
   refuses the skip (piece granularity), so a landing compares against what the card was sent. Tests
   `a_refresh_preserves_the_mirror_beside_a_pending_writer`, `a_landing_never_merges_against_a_stale_mirror`,
   `an_echo_refresh_keeps_the_landing_comparison_on_the_noted_page`.
4. Runtime check (the vacuous-canary fix): poison writes 0xdb x16 at every 4 KiB page head of a skipped range (a 256th of the
   bytes: cheap enough to stay on in a timed run). Every mirror-sourced send is looked at (source heads, the cached mirror, not
   the write-combined upload); every stale piece sent is checked to hold the pattern = the positive control (fires whenever a
   stale piece with a page head is sent, i.e. on the main path every frame). Test `the_send_sees_poison_where_stale_and_counts_
   a_lost_stale_mark` (control fires; a lost stale mark is caught). Mutations: M3 control unwired -> FAIL; M4 poison not written
   -> 3 FAIL; M5 poison_check never counts -> FAIL. Restored. Limits: the check sees mirror-sourced sends through `split_moves`
   and the B1 fallback; a reader that bypasses both is not observed (audited: 47 mirror reader sites in shadow.rs/host.rs/send.rs,
   card copies' readers all fill or adopt; non-card readers never meet a stale mirror because non-card copies are never skipped).
   A legit title run of 16 x 0xdb at a page head would show as a false 'carried' (not seen as a stale byte; report it, not a pass).
5. B1 with the switch on (not in the delivered settings): a section run is read direct only under an installed, untainted lease
   (`arch1_lease::active`; test `a_failed_acquisition_id_does_not_authorize_a_direct_read`); a refused lease sends the run from its
   own upload reservation (`fill_direct_fallback`, title bytes where stale; test `a_declined_b1_read_fills_upload_without_
   materializing_the_mirror`); split_send is off when DNM and sections are both on. CODE + unit tests only: not exercised in a run.
WT-A1: no new wait or protection on a title thread (no lease, no VirtualProtect, no fence in the DNM path). MEM-A10/A11: no
protection call added. SILENT: the console has no mirror; nothing title-visible changes but the CPU path's read moment above.

## MAX's binding requirement: grow the direct set without a VirtualProtect per run? NOT DONE - the numbers (I_Lim)
- Measured run sizes: run 044633 (B1 ON) refused 51 runs / 9.1 MiB per frame as not read-only = ~183 KB/run; COPY 045200 own
  send 22.9 MB in 258 runs in 1.49 ms = 15.4 GB/s, ~89 KB/run. memcpy of a 183 KB run ~12 us; all 9.1 MiB ~0.62 ms/frame.
- A lease on a writable page = 2 VirtualProtect (protect + release) = 2 x 6.8 us uncontended, 2 x 21 us under the stripes
  (UMA-POSITIVE-1 MEASURED) = 14-42 us, before any title fault. Break-even run size vs memcpy at 15.4 GB/s: ~210 KB
  uncontended, ~650 KB contended. Our runs are 89-183 KB: a lease loses even with zero faults.
- The not-RO pages are refused BECAUSE the title writes them: a lease there turns each title store into a fault (~69 us each,
  COPY run: 546 faults/frame 37.6 ms) plus a wait until the fence (ON run: wait 491 ms/s, prot takes 84.7k/s). The copy is what
  lets the title keep writing (WT-A1).
- Class: I_Lim (the VirtualProtect lease mechanism's per-call kernel cost and the title's writes inside the GPU latency window),
  not H_Lim. Smallest alternatives that could change it: (a) title-side pacing that guarantees no store before the fence
  (PB-23 lead, frame throttle writer_n: frame pacing is SILENT, needs the user's sign-off); (b) leases only on runs >= ~650 KB
  (UMAPOS_MIN_KB=640) - few runs that size here; (c) RO-only direct (UMAPOS_RO_ONLY=1, 0 VirtualProtect) stacked with this switch:
  those runs now skip both CPU copies, but the B1 section machinery itself cost +7.6 ms in run 044633, so it is not in the
  delivered settings. RECOMMENDED EXCLUSION (MAX decides; until then it stays in scope, state above): growing the direct set by
  leases at these run sizes. The copy removal this delivers instead is the title->mirror copy of every two-copy card copy.

## Six-state row (B1 title->mirror elimination)
| 1 implemented elsewhere | 2 ported | 3 integrated | 4 enabled + exercised | 5 correctness tested | 6 perf on our rig |
|---|---|---|---|---|---|
| ours (no donor) | exp/direct-no-mirror 83c6742ce + a8e8967b9 | exe victory-dnm-a8e8967b (on b61026de3; NOT yet on the integration branch exp/codex-full-arch) | pending: my-settings-dnm-on.txt (read 'skip site reached', skipped MB > 0) | CODE: 13 shadow::dnm tests + 1 arch1_lease test, 5 mutations caught, check line below; runtime poison check armed with positive control, pending a run | pending vs COPY 045200 (30.2 ms @ 3274 draws). Expected (GUESS): up to ~24 MB/frame title->mirror removed (the card copies' share of 58.8 MB), a few ms of preparing |

## Not checked
No game run (MAX runs it). Not cherry-picked onto exp/codex-full-arch (one-commit stage, should apply: it touches send.rs, shadow.rs,
host.rs, arch1_lease.rs, dnm.rs). Not independently reviewed (CONDUCTOR step 6). B1 path with DNM: unit tests only. Sources:
graphify-code not used (the MCP graph is the 12-02 snapshot; the DNM symbols are new, read in the worktree instead, every mirror
reader enumerated by grep); kit not opened (contracts docs/contracts CP/LD/WT used, kit 10.0.26100.9661 through them); Exa not
used (nothing outside our code to look up: the question was our own mirror readers and measured run sizes).

## Check (tools/check.py)
- 18:25 CHECK build-direct-no-mirror a8e8967b9 vs base b61026de3: hostcopy 11/0; hostpoolcount 0/0 (NO TESTS RAN); unified_back 6/0; keep_left 0/0 (NO TESTS RAN); shadow 176/0; replan 23/0; ladder 0/0 (NO TESTS RAN); foxcopyup 4/0; cpuonly_count 0/0 (NO TESTS RAN); blockcount 0/0 (NO TESTS RAN); readcensus 0/0 (NO TESTS RAN); refreshclass 0/0 (NO TESTS RAN); coz 0/0 (NO TESTS RAN); arch2 66/0; prot 73/0; NO NEW FAILURES; log check-logs\20261205-182202-build-direct-no-mirror.log
(The shadow group holds the 13 shadow::dnm tests and the arch1_lease test.)

## FA-DNM-3: run 20261205-182638 (dnm-on, exe 683c4ec6) read against COPY 045200 (MEASURED from the logs; no code change)
The mechanism ran and its check held (MAX): 23.7-24.3 MB/frame CPU copy removed, poison control PASS, 0 carried. Forced-to-copy
reasons per frame: mirror diffed 6.3-6.4 MB in ~220 runs (windows: changes_only), not a two-copy card copy 13.7-13.8 MB in ~310
runs, pending writer 0.01 MB; filled on demand 0.35 MB (declarations).

**Slow seconds = the focused-window state, and the time is `heaps_wait`.** Per-second `preparing split` lines:
- slow seconds (e.g. 16:28:53-16:29:20): preparing 37-48 ms, of which heaps_wait 15-27 ms per frame; relay "fetches of card
  copies' pieces" 8.4-10.4 ms, landing 15-18.5 ms; Host::submit in all 40-52 ms.
- fast seconds (16:29:21-27, 16:29:31-43): preparing 19.2-20.6, heaps_wait 0.37-0.6; relay fetch waits 1.6-1.7, landing 5.2-5.4.
- the submitting thread's own work is the SAME in both: gather 0.22-0.24, steps 2.12-2.39, card 2.63-3.07, copies 9-12 ms.
  So the slow state does not do more work: other threads of ours answer it late.
- `heaps_wait` (host.rs:12365) is the submitting thread waiting in `drop(heaps_synced)` for a round of the `victory-heap-sync`
  thread (descriptor.rs:244 `begin_sync_heaps`, the round = `sync_heaps` descriptor.rs:466, CPU work on our landing helpers via
  `land::each_view`, descriptor.rs:513). It has no GPU or present wait in it.
- Not the present: the present drain line says `waiting 0.00 ms at the present` and settles `for a synchronous submission or
  present 0.0` in the slow seconds too. The frame intervals (frame::pace bands) spread over 38-85 ms, not in vblank steps.
  Present is `p.swap_chain.Present(0, DXGI_PRESENT(0))` (host.rs:17483, FLIP_DISCARD host.rs:17535, 2 buffers
  VICTORY_SWAP_BUFFERS host.rs:16561). VERDICT on the tearing lead: a tearing present (FA-INTEG's VICTORY_TEARING) is not expected
  to remove heaps_wait or the landing time (both CPU work of our threads). It may remove part of the relay's fetch waits
  (+7 ms) if a flip wait holds the queue. That part is GUESS until the arm below runs.
- Lead for the cause (CODE + EXA, not measured): the launcher sets `VICTORY_OWN_CPUS=auto` (Play-mangrove.cmd:256).
  `cores.rs:273 own_of` puts every thread of ours (submit, relay, heap-sync, landing helpers, driver and DirectStorage threads)
  on the die that is not processor 0's (processors 16-31 on the 9950X3D = the frequency die without the stacked cache), and
  `cores.rs:399 own_cpus` makes it the process default (`SetProcessDefaultCpuSets`). AMD's 3D V-Cache driver, with Game Bar
  detecting a foreground game, parks the second die while the game is in the foreground ([Hardware Busters: 7950X3D core
  parking](https://hwbusters.com/cpu/amd-ryzen-9-7950x3d-core-parking-problem-solution/?form=MG0AV3); [Nexus Mods: AMD PPM
  Provisioning Driver](https://www.nexusmods.com/battlefield6/articles/2); forum reports for the 9950X3D). That is exactly our
  die. The submitting thread (above normal, already running) keeps its pace. Threads that sleep and wake (heap-sync rounds, the
  relay, helpers) wait for a parked core. That fits all the numbers above. It hits every config (COPY included). COPY 045200
  stayed in the fast state (heaps_wait 0.18-0.50 all 23 lines).
- Second focus-only site (CODE): the FPS overlay is shown only while the game window is in front
  (host/modmenu/window/frame_overlay.rs:71-77: `GetForegroundWindow()`; a topmost popup moved and redrawn over the game). It may
  change how DWM presents the game (composition over flip). It is a GPU/present effect, not the CPU heaps_wait.
- ARM to decide it (settings only, no code): `my-settings-dnm-on-owncpus-off.txt` = dnm-on + `VICTORY_OWN_CPUS=off` (asks
  nothing, as before #183; the log says `VICTORY_OWN_CPUS: nothing is asked, as before` = the arm's positive control). Run
  it FOCUSED. If heaps_wait stays ~0.5 and the relay landing ~5 ms, the die split is the cause. The fix is then the launcher
  default (OWN_CPUS=auto off, or ours on processor 0's die), a user-facing default, so the user signs off. If heaps_wait is still
  15+ ms, the overlay or present (tearing arm) is next.

**Fast state, DNM vs COPY (the comparison that counts):** preparing 19.2-20.6 vs 20.2-22.4 ms; copies 9.0-9.8 ms / ~49 MB vs
10.3-11.7 ms / ~58 MB (-1.5 ms on the submitting thread). The frame is 29.7-30.8 ms @ ~2900 draws vs COPY 29.6-31.7 @ ~3280:
parity, not a win yet, and at fewer draws. Open lead, measured but not explained: title-thread faults cost 63-67 ms/s in every
second of this run (~490 faults, ~132 us each) against 34-39 ms/s in COPY (~540, ~65 us each). Waits for a guard opening (another
thread's VirtualProtect): 44.7 ms in 170 waits vs 23.4 ms in 182 (262 vs 128 us each). That is ~+0.9 ms/frame of title-thread
time against the -1.5 ms removed. The DNM path adds no protection call (copies are user-mode `safecopy` rep movsb reads of
title pages, `VICTORY_SAFE_COPY` default on). The process working set was larger (18.9 vs 16.8 GB) and the spot differed
(2900 vs 3280 draws). U_Lim: the clean way to settle it is a fast-state COPY vs dnm-on pair at the same spot, both with
OWN_CPUS=off.
