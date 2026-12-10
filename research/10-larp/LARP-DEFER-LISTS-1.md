# LARP-DEFER-LISTS-1: [upstream #3863](https://github.com/larpcity/larp/pull/3863) LARP_DEFER_LISTS ported onto the play line (Opus 5.5; no game, nothing pushed)

RESTARTED 12-10 09:5x by the supervisor (stages not tested one by one; off path not byte-identical). Both now delivered, below.

Branch `perf/larp-defer-lists` (worktree W\larp-defer-lists), from perf/larp-cache-key2 53253e4; head **c9f4408**. 14 one-commit stages: the PR's 11 (2729f9d..45b3004), our tests 706ab7e (3e98964 + cb0f970 squashed: 3e98964 alone aborted its test binary), then 8242a12 (cargo feature `defer-lists`) and c9f4408 (no base line moves; pipeline digest).

## Exes (release, `cargo build --release -p larp`, toolchain as base)
| exe | build | sha256 | use |
|---|---|---|---|
| `W\builds\larp-defer-lists\plain\larp.exe` (+pdb) | `cargo build --release -p larp` (no feature) | **ee92b02d675bee607869e9489ace84d5d22e74722e9b5e9dcfb70b8a3e13d007** | = 53253e4's code: the old path byte for byte (below); LARP_DEFER_LISTS is not in it |
| `W\builds\larp-defer-lists\feature\larp.exe` (+pdb) | `... --features defer-lists` | **d8beaed3f27e4aa67a6fd619ed57a5b2e278cb008b9f9129205a875c59345ed3** | the experiment exe: LARP_DEFER_LISTS unset / 1 / auto at launch |
| `W\builds\larp-defer-lists\release\larp.exe` | cb0f970 (before the restart) | 5efbfbd5f751... | kept: MAX's f0950 ABAB ran on it; same PR code as the feature exe |

## Off = byte-identical old path (delivered for the default build)
- **Source:** every compiled or hashed file the port touches, with the port's parts taken out (`/*dl{*/../*}dl*/` within a line, `// dl{`..`// }dl` / `# dl{`..`# }dl` blocks; list/thin.rs and list/thin/ left out by name), is 53253e4 byte for byte: `python -I W\builds\larp-defer-lists\offtext.py W\larp-defer-lists 53253e4 WORKTREE` -> 13 IDENTICAL, 2 LEFT OUT, 1 DIFFERS = docs/environment-variables.md (the PR's docs row; neither compiled nor hashed). Each part taken out is a `#[cfg(feature = "defer-lists")]` item/statement or a `#[cfg(not(...))]` attribute, so feature off compiles exactly that text. No base line moves (hooks packed onto existing lines, new items at file ends), so panic/log line numbers do not move either.
- **Compiler front end:** `RUSTC_BOOTSTRAP=1 cargo rustc -p <crate> -- -Zunpretty=expanded` (macro-expanded, cfg-stripped source), base 53253e4 vs head c9f4408 feature off: **larp-gpu 154,150 lines, identical (sha 6ae4033b7d58 both)**, the cache-key digest `code_part("6fb7cc84...")` included; larp-hle identical but for 2 kept marker comment lines (`/*dl{*/`, `/*}dl*/`, no code); larp 26,412 lines, 1 line differs: the build commit stamp `53253e46d304` -> `c9f44085de14`. (Before c9f4408, with 8242a12's cfg lines on their own lines: 246 + 106 lines differed in source line numbers, and the digest differed.)
- **Exe** (`python -I W\builds\larp-defer-lists\pecmp.py`), plain vs builds\larp-cache-key2\bin\larp.exe (53253e4, sha 7fac6c27): same size 20,854,272; **.text 12,206,592 B IDENTICAL, .data, .pdata, .reloc IDENTICAL**; .rdata differs in 34 bytes, all named: the link timestamp (PE header + 3 debug-directory copies), the PDB GUID (RSDS record), the 12-character commit stamp. Those differ between any two links, also of 53253e4 with itself (timestamp, GUID) and at any new commit (stamp): I_Lim of the toolchain's default (no /Brepro, stamped build), not of the port.
- **Pipeline cache:** build.rs (feature off) hashes the marker-stripped text and skips list::thin, so LARP_DESCRIPTION_CODE equals 53253e4's (seen in the expansion): a plain build keeps a warm manifest a 53253e4 build made. With 8242a12 alone it did not (every larp-gpu edit changes it): the first launch would have been cold.
- **Feature exe, switch unset:** the old behaviour plus the dispatch checks (one switch read per list made, a function-table compare where lists are looked up, `thin_on()` in ExecuteCommandLists, a thread-local test on descriptor writes). A switch read at launch must be read somewhere: that exe cannot be byte-identical with the switch off (I_Lim: logical for a launch switch in one exe). The byte-identical old path is the default build; the A arm of the experiment (same exe, switch unset) is the feature exe by the brief's own design. **Question to MAX:** which exe is "the" hand-back exe for the merge into the play line (default build = old code, deferral not present; feature build = switch present)? I recommend the feature exe for the experiment and the default build for the play line until the experiment says otherwise.

## Tests (quoted)
Per stage (`cargo test -p larp-gpu --lib` at each commit alone, through tools\lock, source copy builds\larp-defer-lists\stages-src, logs builds\larp-defer-lists\stages\):
| stage | commit | result |
|---|---|---|
| base | 53253e4 | `test result: ok. 625 passed; 0 failed; 34 ignored` |
| 1 | 2729f9d deferral (opt-in) | `ok. 625 passed; 0 failed; 34 ignored` |
| 2 | 49bbf08 auto | `ok. 632 passed; 0 failed` |
| 3 | b5d4429 coverage test | `ok. 633 passed; 0 failed` |
| 4 | 0dc074f thread count fixed | `ok. 633 passed; 0 failed` |
| 5 | ec3e1ad docs | `ok. 633 passed; 0 failed` |
| 6 | 457da23 per-table locks | `ok. 634 passed; 0 failed` |
| 7 | a5c62c5 10 threads <=12 CPUs | `ok. 634 passed; 0 failed` |
| 8 | a5d698e AllocateUpload not null | `ok. 635 passed; 0 failed` |
| 9 | 4369466 auto scores hitches | `ok. 636 passed; 0 failed` |
| 10 | c9a7792 auto retries after 5 s | `ok. 637 passed; 0 failed` |
| 11 | 45b3004 pool 8 MiB | `ok. 639 passed; 0 failed` |
| 12 | 706ab7e order tests (+must-fail) | `ok. 642 passed; 0 failed; 34 ignored; 0 measured; 0 filtered out; finished in 21.94s` |
| 13 | 8242a12 feature gate | off `ok. 625 passed; 0 failed`; on `ok. 642 passed; 0 failed` |
| 14 | c9f4408 no line moves, digest | off `test result: ok. 625 passed; 0 failed; 34 ignored; 0 measured; 0 filtered out; finished in 2.10s`; on `test result: ok. 642 passed; 0 failed; 34 ignored; 0 measured; 0 filtered out; finished in 1.43s`; `cargo check -p larp` off and on: exit 0 |
Same failures as base at every stage: none. Must-fail cases: `a_planted_reorder_of_chunks_is_caught ... ok` (order check catches a planted chunk swap); offview/offtext checkers run on the ungated head 706ab7e: 9 of 9 files DIFFER (the checker can fail).
- No correctness harness in the PR beyond its unit tests. check.py not run (agent: module tests only, per CONDUCTOR merge train).
- Sources used: gh (PR, diff, 13 comments/reviews); graphify-larp (list.rs neighbourhood; rc2 graph predates the port, lines checked in the worktree; the restart's caller search: graph had no answer, compiler used); graphify-notes (VICTORY_LATE_WAIT_LISTS, LIST-STEPS-1, VICTORY_SLOT_DEFER -> section 4); Exa (VIctory #2586/#3182 thin lists, D3D12 work-submission page); graphify-kit (ECL node; rules CP/GX/LD read in docs/contracts, all SILENT, section 2).

## 1. The PR (gh pr view/diff 3863 -R larpcity/larp, read 12-10 ~07:55)
- State: **OPEN**, not merged. Head 679812f438, base main 9b3d8db. 11 commits, 12 files, +2019/-21 (`list/thin.rs` 1475, `list/thin/adapt.rs` 361). Split out of #2837 (closed).
- What it does: with `LARP_DEFER_LISTS=1` a title list made after the host device is a "front": each list call only appends its arguments (and copies of what D3D12 reads at the call: arrays, RTV/DSV records, clear values) to a word stream. Every 384 words a chunk goes to `larp-list-N` threads, which run the stream in order, through the old list methods, on a "back" list of ours. `ExecuteCommandLists` closes the front, waits until its stream is translated to the end (translating it on the submitting thread if no worker has taken it), and submits the back lists in the title's order. `auto`: always writes down; `adapt.rs` alternates 1 s windows of workers / title threads (6 pairs, mean + half frame-to-frame change + longest frame), keeps the winner 60 s (retry after 5 s if a trial compared nothing).
- Threads: logical CPUs - 2, at most 8 (at most 10 on <= 12 logical). On this rig (RTX 5080 box) that is 8.
- Locks: a global-table rewrite (`hooks.rs::global_table_bound`, once a frame) takes per-table write locks for each persistent table it writes (`tablefill::will_write` from descriptor writes/copies); a draw being translated reads its persistent table under that table's read lock (`draw.rs` stage site). 128 tables, aliasing above (adds contention only).
- Reviews: jfm1894 (off path inert, checked line by line; latched-off warning added in 8f3e127), vanya890 (pool byte ceiling, fixed 679812f; in-flight chunk high-water unmeasured), kadiratesdev (triage; unsafe all have SAFETY). No approval; no maintainer merge.
- Tester results (upstream): +12 to +24% on CPU-bound boxes with idle cores (Xeon 15.5 -> 36.6 fps; 3600 + 3080 -24% frame time); tie on GPU-bound; **slower** on 5900X + 4090 Windows; 3800X + 3080: no gain and frame-to-frame 3.6 -> 7.3 ms (uneven); RX 9070 XT Linux #2837 build: 39.6 -> 31.4 fps with hitching. Translator priority HIGHEST removes the uneven pairs (DarthPotato, arthurbcanfild); not in the PR.
- **Known bugs, not fixed in the PR:** p99 worse on several machines even where the mean gains; mouse-camera jerks (#3706); writes to tables 32 and 33 outside a rewrite that no lock covers (happyrain01, menus); 2 menu crashes in 4 launches on Linux + RX 9070 (one possible cause, AllocateUpload null, fixed 07de6b3); one device removal after 1 h 40 on a 3080, cause unknown. PIX markers on a front list are logged, not forwarded.

## 2. The port
- All 11 commits applied without a conflict (5 by cherry-pick; 6 by `git am` of GitHub's patch, the partial clone lacked a base blob). Our 81 commits since 9b3d8db touch list.rs only with LARP_AMORTIZE (inside the methods the stream replays, so it is deferred with them) and add no list-table method: the PR's coverage test (`every_implemented_list_method_is_written_down_or_kept_on_purpose`) passes on our table.
- Checked against our additions: DLSS/FSR (`dlss.rs:1837`, `fsr.rs:409`) and RT (`rt.rs:2498/3165`) record through `with_state` / `with_recording`, which the PR sends through `thin::for_external` (waits for the stream so far, uses the back list); `dlssfg::dispatched` keys on `submitted_as`. heapfeed / heapmirror / FEED_DIRECT act on heap events, not list calls: unchanged.
- Ours: 706ab7e (order tests), 8242a12 + c9f4408 (feature gate, placement, build.rs digest). The PR's code is unchanged in behaviour; in placement, `with_state` takes the back list inline, `set_table`/`set_table_noted` sit in a feature-only `impl State` at the end of draw.rs, `root_size` reaches thin through a feature-only wrapper (no widened visibility).

### Switch table
| switch | kind | values | default | notes |
|---|---|---|---|---|
| cargo feature `defer-lists` (larp -> larp-hle -> larp-gpu) | build | absent / `--features defer-lists` | absent | absent = the old code (section "Off = byte-identical") |
| `LARP_DEFER_LISTS` (feature exe only) | env, launch (latched at the first list made after the host device) | `0` / unset, `1`, `auto` | off | `1` = workers translate; `auto` = tries both. Set it in the launch environment (`set LARP_DEFER_LISTS=1` in the per-run .cmd or the launcher's env), not a live switch. Asked for before the device: a warn line and off for the run. |
Log lines that prove it took: `deferred lists: list calls are written down and translated by threads of ours ... threads=8` (info, once); auto: `deferred lists (auto): ... translate for the next 60 s`.

### Title-visible points (on), each named
1. **ExecuteCommandLists / ExecuteCommandLists2X** (`queue.rs::execute` ~L770): returns only after its lists are translated; the host gets the same lists in the same order (back lists in the title's order). Visible to the title only as call duration. Contract: CP ECL row; duration SILENT.
2. **Fences: queue Signal / Wait / Signal2X, list value writes and waits (write32/64, wait_value/64, sync_cache/sync_wait)**: written down and replayed in place, in order, on the back list; the queue sees them after the same submission as before, so every fence value the title reads is the same. GX-A6 / LD-A5 SILENT as before (no change in what they promise).
3. **Close / Reset (and Reset_X)**: Close returns S_OK at once (translation later); Reset with a null allocator still E_INVALIDARG; Reset begins a new recording and abandons an unsubmitted one (its calls are skipped). Same return values as before.
4. **Execute before close (GX-A2)**: `submitted()` closes the front, so calls recorded after that execute are dropped. The old path is already marked VIOLATES (GX.md row A2, V7). Unchanged class; not observed for this title (count owed by GX.md:193).
5. **AllocateUpload (0x4a0)**: returns a block at the call (never null, 07de6b3); the block's bytes are taken where a root view inside it is translated, i.e. later than before: any title write between the bind call and the submission is now seen. Closer to the console (card reads at run time); SILENT.
6. **Descriptor tables / heaps / constants / indirect args**: read at translation, later than before but before the submission runs. The console card reads them at run time, so the title must keep them unchanged until then (the PR's argument). Exception named: the once-a-frame global table rewrite (locked), and **tables 32/33 written outside a rewrite (upstream-known, unlocked)**: U_Lim whether this title does it at the waterfront.
7. **Queries / timestamps** (begin/end/resolve): replayed in order; same results.
8. **Upscaler / RT builds recorded from title hooks**: `for_external` waits for the stream so far, so they land in their place in the list.
9. **PIX markers**: logged, not forwarded (front has no host list). Title-invisible; PIX captures of a deferred run lack markers.
10. **Cross-list interleaving**: two lists recorded one after the other on one title thread may now translate interleaved on two workers. Their host lists are separate and submitted in the title's order; Larp-global side effects during translation (barrier/resource state, shadow, amortize graph) interleave differently. U_Lim: no ordering test spans lists; upstream testers saw no picture change. The picture check covers it.
graphify-kit: CP/GX/LD rows looked up (ECL page node found); no rule changed, all SILENT as listed.

## 3. Tests
- PR's own (14): pool byte ceiling (2), coverage (1), table locks (1), closed-list upload (1), auto controller (9). All pass on our base.
- Ours (`list::thin::order_tests`, 3): a test-only `PROBE` call notes its words when translated;
  - `a_lists_calls_are_translated_in_order_across_chunks_and_threads`: 20 chunks recorded while 3 threads keep asking for the stream so far (`wait(false)`, as an upscaler call does); then the submission's wait (`wait(true)`): done, translated == handed, all 7,680 calls in order.
  - `a_submission_translates_its_list_itself_when_no_thread_took_it`: no worker; nothing translated before the wait; after it, all in order.
  - must-fail `a_planted_reorder_of_chunks_is_caught`: a test-only field swaps two middle chunks once; the order check must report it.
  - These run on real host lists: the test process opens the RTX 5080 (log line "gpu NVIDIA GeForce RTX 5080 ..."). A first plant (all chunks newest first) put CLOSE before RESET on a real host list and aborted the test binary; the plant now swaps only two probe-only chunks.
- Result lines: see "Tests (quoted)" above.

## 4. Lessons from earlier deferral work (graphify-notes)
VIctory's own deferral line (VICTORY_DEFER_LISTS #3182 / VICTORY_THIN, Exa: same design, "thin lists"; this PR names it) and VICTORY_LATE_WAIT_LISTS (MAX-PERF3500-1: "lists in the air" cost 14-17 ms/frame of settle waits; STAIRCASE-2: late flights wrote under tile-mask reads -> stepped shadows). Transfer: work moved later can change what memory a read sees; here only reads moved later (5, 6 above), never writes past a fence. So the experiment needs the 30-frame picture check (foliage, shadows, water) and not only frame ms.

## 5. Experiment for MAX (one launch, waterfront night spot, ~8,300 draws)
Exe: builds\larp-defer-lists\feature\larp.exe (d8beaed3; or 5efbfbd5, same PR code). Same exe for both arms (the switch is a launch env, not live): plan two short launches of this exe in one gate, or one launch each way if MAX's ABAB rig only does live switches:
- A: `LARP_DEFER_LISTS` unset (must match the plain arms a1/a2 21.8/21.4 ms within launch spread; else the exe differs and nothing below counts).
- B: `LARP_DEFER_LISTS=1`. (`auto` only if B wins, to see whether it picks workers here.)
Keep everything else as n0650 a1 (LARP_FRAME_RATE=60, no CARD_TIMES, same settings file).
What answers it: median ms/frame at ~8,300 draws (B vs A); larp's "ms preparing" and frame-to-frame / longest frame of the 5 s lines (upstream: uneven pairs on 8-core boxes); log line `deferred lists: ... threads=` present in B and absent in A.
Expected (GUESS, labelled): ceiling ~1-1.5 ms (MEASURED card idle the plain build can recover at this spot); the 10 Hz capture (n0700-q1) shows the title's recording threads mostly waiting (56-92% of samples) with only 5-9% each in Larp (~0.6 thread summed), so the recording threads are not saturated: deferral helps only if Larp's translation is on the frame's critical path (the d0750 "title had not submitted" share says something on the title's side is, U_Lim which). A tie is a plausible outcome.
Picture: 30-frame contact sheet (whole + foliage/shadow crop) and A-B-A blink map, B vs A, before any verdict (CLAUDE.md first rule). Stop the run as soon as B's 5 s lines are steady (~60 s).
Stop/broken signs: device removal, hitching (frame-to-frame p95 doubling), missing geometry or flicker in foliage (point 6/10).

## MAX run g1155 (12-10 12:0x): ABAB on the accepted restart exe
- Exe Desktop\Larp\bin\larp-defer2.exe = W\builds\larp-defer-lists\feature\larp.exe, sha256 d8beaed3 (c9f4408, --features defer-lists). Waterfront night spawn, LARP_FRAME_RATE=60, no CARD_TIMES, 90 s per arm, 30 window shots per arm.
- off (unset): ga1 22.30 ms @ 6,495 draws (sd 1.52, max 28.3), ga2 21.85 ms @ 7,179 (sd 0.45). prep 5.0.
- on (LARP_DEFER_LISTS=1): gb1 20.25 ms @ 7,147 (sd 0.36), gb2 20.45 ms @ 7,567 (sd 0.13). prep 4.0-4.1.
- MEASURED: ~-1.7 ms median with more draws on the ON arms, and steadier frames; repeats f0950 (-2.05 ms at matched draws) on the restarted, staged build.
- Correctness observers: 0 ERROR lines, no device removal, 0 draws without a host pipeline / 0 indirect dropped in all arms. Picture: sheets + crop + blink of all four normal (W\recordings\night\ga*/gb*-*.png).
- Not checked: p99 over a long session, device removal over hours (upstream saw one at 1h40 on a 3080), other scenes (downtown, driving). Next: the user's longer play check with LARP_DEFER_LISTS=1 before any default.
