# LARP-THREADS-1: Larp's thread placement and 8 recording threads, behind switches (Sonnet 5.5, 2026-12-07 ~20:1x, no game, no push)

Worktree `build-larp-threads`, branch `max/larp-threads` from integration a68d878b3. Source: Larp (gamingwithhomie/larp a8d0dee,
GPL-3.0-or-later; credit Larp, and vanya890 for the one-L3 choice 5a81338), `ref\larp-scout-20261207`.

## Scope table
| id | status | what |
|---|---|---|
| S1 | done | placement (`VICTORY_TITLE_CORES=fast`) + recording threads (`VICTORY_SUBRENDER=6..8`) ported, default off; commit ece2abeff, queued on the merge train; module tests 39 passed, 0 failed, 1 ignored (older one) in victory-gpu `cores::`, victory-hle `affinity::` / `subrender_hook::` / `xasync::`, victory-loader `relocate::` / `detour::` / `tls::`; `cargo check -p victory` clean of errors; NOT RUN IN GAME |
| S2 | done | `tools-ab\exp-arm-larpthreads1.json` + answer lines (sec. 3) |

## 1. What we already had, and what was missing
- Already in the measured baseline: `VICTORY_TITLE_AFFINITY=ignore` (the title's masks not given to Windows) and `VICTORY_CACHE_CORES=1`
  (OUR threads get CPU sets on the larger L3, a preference). `VICTORY_OWN_CPUS` (die split) exists and is `off`.
- Missing: the TITLE's threads were bound nowhere (all 32 processors), and its five recording threads stayed five.

## 2. Switches (both launch-only, default off)
| switch | values | what |
|---|---|---|
| `VICTORY_TITLE_CORES` | unset / `fast` | Larp's `LARP_CORES=fast`: hard affinity mask = the better cores (fastest class, then largest L3; two equal dies: the first with 14+ processors), found at run time, within the process mask; nothing bound where all cores are alike. Bound: title main thread, every title `CreateThread` (made suspended, bound, resumed), our threads that run title code (task-queue workers, delayed and async threads, suspend / constrain routines, input poll), our frame threads (every `cores::keep_*` caller: submit, send, relay, late-wait, aside, heap-sync, heap-twin, ask-*, line-*, wide, list translators, landing helpers). Everything else runs on all processors. Implies the affinity-ignore mode. Overrides `VICTORY_CACHE_CORES` / `FAST_CORES` / `OWN_CPUS` for the threads it binds. |
| `VICTORY_SUBRENDER` | unset or 5 / `6`..`8` | the title's render-phase recording threads raised from 5 (Larp `subrender.rs`): 52 per-thread tables moved, 100 "set all six" setters replayed, count / index byte / tags / slot mask patched, **title async compute off**. For build b99f876b only; another build or other bytes: refused, five kept. Larp's default is 8; ours is off. |

Code: `victory-gpu\src\cores.rs`; `victory-hle\src\modules\affinity.rs` (+ 1-line binds in xasync / lifecycle / gameinput);
`victory-hle\src\subrender_hook.rs`; `victory-game\src\subrender{,_table}.rs`; `victory-loader\src\{relocate,replay,after}.rs`
(Larp's, renamed), `detour.rs` (+ call_site / patch / call_stub), `tls.rs` (+ title TLS index, near block). New dependency: iced-x86 1.22.0.
`apps\victory\src\run.rs` applies the recording-thread patch right after imports are bound, before every other title patch.

Differences from Larp: (a) our affinity module tells the title the masks it asked for back (Larp answers with the host's); (b) where the host's
cores are all alike, nothing at all changes (Larp still drops the title's group masks); (c) the recording-thread patch is opt-in.

Overlap check (scan of every title offset in our code against the 52 moved tables and 162 patched places): no overlap (1 hit, a shader
opcode). A later hook of ours on one of those places is refused by its own byte compare; a new READ of a moved table by offset would
be silently stale: check before adding one with `VICTORY_SUBRENDER` on.

## Contract
- `docs\contracts\`: no rule on CPU placement or the title's thread count: **SILENT** (DS V11 is DirectStorage's own mask, untouched).
- Kit 10.0.26100.9661 (MAX-OWNCPUS-1 sec. 1; graph: Core indexing, Floating threads): the title has 7 cores / 14 logical processors and
  places its threads by mask; a masked thread runs only there. **Not kept** by either `fast` or today's `TITLE_AFFINITY=ignore`: the title
  is told its masks, the host places over the 16 better processors. `VICTORY_SUBRENDER` changes title behaviour (more threads, no async
  compute). Both are title-visible changes where our contracts are silent: **default-on needs the user's sign-off**.

## 3. Answer lines (arm `exp-arm-larpthreads1.json`, one launch, 60 s)
1. `thread placement (VICTORY_TITLE_CORES=fast): the title's threads and our frame threads are bound ... bound 0-15 (96 MiB ...; the rest 32 MiB) ... free 0-31`.
   `the host's cores are all alike` or no line = NOT BOUND, no placement verdict.
2. The last `thread placement: bound ...; so far N title threads, M frame threads, R refused`: N > 1 and M > 0, R = 0 (N = 0 or 1 means the
   title's threads did not come through `CreateThread`: placement not exercised). Lines stop after 128 binds, then every 256th.
3. `recording threads: 8 (index bytes [21, 22, 23] for the added ones), 100 setters reach each; async compute off`. Instead
   `... the title keeps its 5` = refused (the reason is in the line): that half NOT EXERCISED.
4. Frame / preparing lines at matched draws, against the ledgered run 20261207-195354 (preparing 18.9-25.3 ms at 1.4-5.6k draws, frame
   25-35 ms). No baseline launch.
5. Picture check (30-frame sheet + blink map) before any verdict.
- Crash or broken picture: relaunch once without `VICTORY_SUBRENDER` (placement alone).

## Limits
- NOT OBSERVED in game: neither switch has run. Gain is unknown (U_Lim); the 1-4 ms in the brief is a GUESS.
- 8 translators + title + our helpers now share 16 logical processors (Larp's design); whether that oversubscribes is for the run (U_Lim).
- Title threads created from inside host DLLs do not pass the `CreateThread` hook (same as Larp).
