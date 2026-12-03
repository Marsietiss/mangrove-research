# EXP4-REVIEW-1: independent pre-publication review of Mangrove 0.4.5-exp4 (2026-12-03)

Reviewer: independent (not the author). Re-derived every gate; did not trust the handbacks.
Under review: worktree `build-rel-exp4`, branch `rel/0.4.5-exp4`, HEAD `32e766b65`, two commits on
base `ceca2936a` (tag `v0.4.5-exp3`):
- `7ff9f2548` exe defaults + merged `VICTORY_EXPERIMENTAL_PERF` + preset corrections (17 files, +360/-80).
- `32e766b65` declare the 46 undeclared DLSS-PR launch variables (36 files, +50/-0).
Shared external target `target-rel-exp4`. Branch NOT pushed, tagged, published or modified by this review.

## VERDICT: PASS WITH FINDINGS

The four authorized changes are implemented correctly and exactly; the declaration commit is
behaviour-neutral; every gate re-derived green; zero-copy is absent. One real finding (F1, P1)
should be fixed before tagging: the new `Live::with_default` launch default is not propagated to
`Entry::default()`, so the user-facing F8 menu help, the control-port registry and the generated
switch docs report `map_decouple`'s default as 0 while the exe actually launches at 3, and the
golden tables plus the `defaults_are_the_values_at_launch` test are stale/vacuous for it. It is a
metadata/display/test-integrity defect, not a game-behaviour or settings defect (the live value,
reset, and settings-file precedence are all correct). Behaviourally this is safe to publish; fix
F1 first (small, bounded) or accept it with explicit disclosure. F2 to F5 are minor.

## Gates re-derived (my own output, not the builder's)

1. Registration test (the gate that failed on exp3), through `tools\lock.py`, owner EXP4-REVIEW:
```
test switches::tests::every_victory_variable_read_is_declared ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1325 filtered out; finished in 0.35s
lock: released test at 02:15:59 after 1s; exit 0
```
2. `python -I tools\check.py build-rel-exp4 --base ceca2936a` (exit 0). My own WORKBOARD line:
```
- 02:15 CHECK build-rel-exp4 32e766b65 vs base ceca2936a: unified_back 6/0; shadow 93/0; menu 154/0; launcher 78/0; replan 23/0; lock 119/0; ladder 0/0; smoke 327/0; foxcopyup 0/0; cpuonly_count 0/0; NO NEW FAILURES; log check-logs\20261203-020938-build-rel-exp4.log
```
   Menu is 154/0: the one exp3 menu failure WAS the registration test, now fixed. No new failures.
   Matches the builder's claim. No test was added to the let-be list (`docs/switches-unregistered.txt`
   diff = 0 lines); no test weakened by editing (but see F1: one test's guarantee is voided by the
   mechanism change, not by an edit).
3. Release build `cargo build --release -p victory -p mangrove` through the lock: exit 0, 40.49 s,
   only pre-existing dead_code warnings.
   - `victory.exe` rebuilt at **15,592,448 B** (exactly the claimed size), sha256
     `F0CA0D640AE77879B5BD685E6EFF79A15ADE5B7D2FC961D6C93C5EB1DFF82DF0`.
   - `mangrove.exe` **unchanged**: still 690,688 B, timestamp 01:25 (cargo skipped it), sha256
     `D037162172C83287D04852B7F89EDFB940546F6E184E7A04490E0E2F08844A09`. Claim verified: the
     mangrove app depends only on `windows-sys` (no victory crate), commit 2 touches no app source,
     and its build.rs embeds only manifest/icon (no git label), so the dependency graph did not change.
   - Note: my victory.exe sha differs from the builder's (`C11CE46C...`) only because my build embeds
     build commit `32e766b65` while the builder's 02:00 build predated commit 2 and embedded
     `7ff9f2548`. Source identical, size identical. MAX rebuilds from the tag for publication anyway.

## Per-authorized-change verification

| # | Authorized change | Verified | Evidence |
|---|---|---|---|
| 1 | `VICTORY_MAP_DECOUPLE` 0 -> 3 | YES | `perf.rs` `MAP_DECOUPLE = Live::with_default(..., \|\| 3)`; `MAP_DECOUPLE_CHOICES` still `["0","1","2","3"]`; `watch.rs:2716 map_decouple() = MAP_DECOUPLE.now() as u8`, so choice index = level. |
| 1 | `VICTORY_LAZY_HOLDBACK` unset -> on | YES | `lazy.rs holdback_on(None)=true`; `holdback()` gated by `min().is_some()`. Explicit "1" on, anything else off. |
| 1 | `VICTORY_LAZY_COMPARE_MB` unset -> 64 | YES | `lazy.rs compare_mb(None)=Some(64)`; explicit 0/empty/non-number -> None (off). Acts only when >0. |
| 1 | No OTHER exe default changed | YES | Only runtime default edits are the three above + the new switch + `late_most_launch`. `release_defaults.rs` RELEASE array entries unchanged (diff has no `("VICTORY_...` entry lines). All other diff is docs/tests/launchers/scanner. |
| 2 | `Live::with_default` added, choices NOT reordered | YES | New `launch_default: fn()->usize` field; `Live::new` sets `first_choice` (0), so `chosen()` `unwrap_or_else(launch_default)` is byte-identical for every existing switch. Only `MAP_DECOUPLE` and `UNIFIED_BACK` use `with_default`; no other Live/Custom choice list moved. |
| 2 | map_decouple index = level | YES | choices `["0","1","2","3"]` unchanged; `now() as u8` = index = level. |
| 3 | `VICTORY_EXPERIMENTAL_PERF` launch, default 0 | YES | `launch_var!("VICTORY_EXPERIMENTAL_PERF","0",...)` beside its read in perf.rs; `perf_on` accepts 1/on/true, else off. |
| 3 | ON supplies unified_back 1 + 256 lists ONLY where unset | YES | `UNIFIED_BACK` launch_default `\|\| if experimental_perf() {1} else {0}` (choices[1]="1"); `host.rs late_most_launch(None,true)=256`, `(None,false)=32`. |
| 3 | Explicit pair values and rt WIN | YES | `parse(choices, Some(v))` returns the explicit index before launch_default is consulted; `late_most_launch(Some(v),_)` ignores perf. rt sets switch 0 + pair 0/32 after fastcopy; exe `memclass::held_off` forces unified_back 0 under RT. |
| 3 | Existing my-settings.txt not overridden | YES | Window merges presets+threads+my-settings into MANGROVE_SETTINGS_FILE; each launcher applies those lines AFTER all defaults and after fastcopy/rt, so explicit values win (pre-existing structure, unchanged). |
| 3 | fastcopy maps to the switch in all four launchers | YES | Play-mangrove, -16gb, -sweep, Warm: `fastcopy` sets EXPERIMENTAL_PERF=1 and clears the pair (16gb keeps 32 lists explicit); unconditional EXPERIMENTAL_PERF=0 default added; rt sets switch 0 + 0/32 last. |
| 3 | 16 GB launcher keeps 32 lists + LAZY_COMPARE_MB=0 | YES | -16gb.cmd: LATE_WAIT_LISTS=32 unconditional, fastcopy does not clear it; LAZY_COMPARE_MB=0 in the low-RAM block (line 301), so the flicker fix stays off there (min()=None gates holdback). |
| 4 | Stale fastcopy stretch warning withdrawn | YES | Removed/corrected in 4 launchers' headers+FASTCOPY comments, window FASTCOPY_TEXT, choices.rs doc, README (3 places), host.rs parse_late_most doc, perf.rs UNIFIED_BACK doc (also fixed the wrong "release launchers start it at 1" -> 0), release_defaults.rs comments. Honest caveats kept (face close-up at 256 never judged; RT flicker separate; not the console's contract; upstream 1440p/ultrawide reports). |
| 4 | Three hardware presets accurate | YES | 16gb-card.txt sets nothing, TESTED_THREADS=32 (presets.rs:51). 16gb-ram.txt matches -16gb.cmd (LOW_RAM=1, smaller pools, 32 lists, PW cap 8 at line 193, SWEEP_UNMAPPED=1); commented WINDOWS_BAR_MB=3072 is the pre-existing Resizable BAR option (shadow.rs:935), not zero-copy. 8gb-card.txt matches -sweep.cmd; CARD_BUFFERS_MB exists (shadow.rs:412); "512 MB up to 12 GiB" cap verified (shadow.rs default_card_limits_mb: budget<=12GiB -> 512); 97% budget stop verified (shadow.rs:9297). Preset files unchanged in both commits. |
| 4 | No test weakened to pass | YES (edits) | release_defaults.rs and cmd_words.rs assertions updated to pin the NEW mechanism equally strictly (fastcopy -> switch 1 + pair cleared; rt -> switch 0 + 0/32 after fastcopy; the drift-guard undo loop still requires rt to restore each name's default on a later line). Not relaxed. BUT see F1: `defaults_are_the_values_at_launch` is now vacuous for map_decouple (mechanism change, not an edit). |

## Declaration commit (behaviour-neutral): verification

- Diff is additions only: `git diff --numstat 7ff9f2548..32e766b65` = 36 files, 50 insertions,
  0 deletions. The 50 added lines are 46 `launch_var!` + 3 reason-comment lines + 1 blank. No read
  site, no OnceLock/LazyLock, no Live/Custom static, no choice list, no golden table, no launcher
  touched (perf.rs, switches.rs, apps/, play-coolfox/, docs/, *.txt all absent from the diff).
- Macro is compile-time only: `launch_var!` expands to `const _: () = victory_core::switches::declared(var,default,what)`
  (victory-core/src/switches.rs:38-45); `declared` is a `const fn` name check that keeps nothing and
  runs nothing. The code reads every variable exactly as before.
- All 46 defaults reproduce the old effective unset behaviour. Verified at the read sites:
  - 40 boolean opt-ins (`==Ok("1")`, `is_ok_and(=="1")`, or `crate::switch::on` = "set and not 0",
    unset=off): declared "0". Swept every read site; all are opt-in. Negative gates
    (NATIVE_TAA_PHOTOMETRY "not 1" at native_temporal_trace.rs:102 and collector/mod.rs:16) pass when
    unset, as before.
  - Exception SERIES_X_DLSS_RESERVE declared "1": xmem.rs:162 `reserve()` returns None only
    `if on_wine() || var_os(...).is_some_and(|v| v=="0")`. Unset holds the reservation on Windows;
    only "0" skips; Wine always skips. "1" reproduces unset. CORRECT.
  - Exception NATIVE_MOTION_SAMPLE_RECT "": native_motion_grid.rs:62 `NotPresent -> Ok(None)` ->
    default grid. CORRECT.
  - Exception NATIVE_TAA_ARM_FILE "": native_temporal_trace.rs:69 `var_os(...)?` None -> no arm file. CORRECT.
  - Exception NORMAL_PAN_TOKEN "": ab_pan_study.rs:43 `start()` requires `var(...)==Ok(token)`; unset
    refuses (and a 32-char token can never be empty). CORRECT.
  - Exception SERIES_X_DLSS_ROUTE "": strict_router.rs:54 preflight refuses strict only if
    `var_os(...).is_some_and(|v| !v.is_empty())`; unset/empty -> stock X route. CORRECT.
  - PHOTO_FIXTURE_CHILD "0": read inside an `#[ignore]` `#[test]` fn (native_photo_fixture.rs:31);
    unset fails the child-marker assert (test refuses). Declared at module level. Behaviour-neutral.
    (Note F5: the module IS cfg(test)-gated via a `#[path]` include; the scanner counts it because it
    scans file text independently. Outcome correct, the note's phrasing is imprecise.)
- Multi-read variables declared exactly once (the registration test fails on a double declaration);
  the test passing confirms no duplicates.
- PLACEMENT EXCEPTION (fingerprint): VICTORY_SR_CACHE_KEYS is read at shader_cache.rs:280
  (`note_sr_cache_entry`, diagnostics-gated). build.rs hashes the whole bytes of shader_cache.rs +
  victory-shader/Cargo.toml + victory-shader/src/** + Cargo.lock + rust-toolchain.toml into
  VICTORY_TRANSLATOR (the fingerprint prefixed to every cached shader translation). It was declared
  in descriptor/host/sr_provenance.rs instead (module level, shipped code, with a reason comment).
  VERIFIED: `git diff ceca2936a..HEAD -- shader_cache.rs crates/victory-shader/ Cargo.lock
  rust-toolchain.toml crates/victory-gpu/build.rs` = EMPTY. The fingerprint inputs are byte-identical
  to exp3, so VICTORY_TRANSLATOR is unchanged and every user's shader cache survives. The release
  rebuild relinked victory.exe (build commit label changed) but the translator fingerprint did not.
- let-be list (`docs/switches-unregistered.txt`) untouched (diff 0 lines); nothing added, nothing
  removed; no variable renamed (0 deletions); no live switch converted.

## Zero-copy exclusion evidence

- Source: `grep -rniE` for lowprivate, LOW_PRIVATE_WATCH, VICTORY_L0_, LOW_L0_DMA, RING_SUB,
  placeonion, placegarlic, placepool, HOST_POOLS, VICTORY_WC_BAR, EPOCH_CLASS, ringbook, ASK_FLUSH,
  GPU_RO_LEAVES, PACE_COUNT, VICTORY_SECTION_MB, VICTORY_MAP_TIME over crates/ and apps/ = **0 hits**.
  Launchers/presets (incl. VICTORY_PLACE_) = **0 hits**.
- The only "onion" in crates is the pre-existing coherent-memory-class nickname (memclass.rs comments);
  0 "onion" strings in either built exe. VICTORY_PLACE_PAD (resource.rs:980) is the pre-existing
  padding toggle (present in base ceca2936a, in neither commit's diff), not the zero-copy substrate.
- Built exes binary scan: all zero-copy substrate tokens = **0** in victory.exe and mangrove.exe.
  The single VICTORY_PLACE_ hit in victory.exe is VICTORY_PLACE_PAD (pre-existing). No zero-copy
  switch exists, so none defaults on.
- New switch present: VICTORY_EXPERIMENTAL_PERF = 2 hits in victory.exe (0 in mangrove.exe, which
  sends the `fastcopy` word rather than embedding the var). MAP_DECOUPLE/LAZY_HOLDBACK/LAZY_COMPARE_MB
  present.

## Findings (severity, smallest fix)

### F1 (P1, fix before publish recommended): `Entry::default()` ignores `launch_default`
`crates/victory-gpu/src/switches.rs:160-164` still returns `l.choices[0]` for every Live switch
("the value with nothing set at launch"). `Live::with_default` broke that invariant for
`map_decouple` (launch default 3) and `unified_back` (follows the perf switch). Consequences:
- User-visible: the F8 menu row help (`window/panel.rs:1115 default_of`) for `map_decouple` renders
  "default 0, launched with 3". `map_decouple` is on the Performance page (AdvancedPerformance),
  which is NOT hidden in public labelled builds (only Cat::Dev is hidden, panel.rs:49). So a public
  user sees the headline freeze fix labelled "default 0" and misattributed to the launcher. The live
  value shown is correct (3) and reset (R) is safe (panel.rs:818-824 resets to the launch value, not
  to default()), so no game behaviour or settings change.
- Developer-visible: control-port `list_registry`/`list_switches` "default" field
  (control.rs:443) and generated `docs/switches.md` (switches.rs:296) report 0.
- Stale golden artifacts: `tests/golden/switches/menu-table.txt` (map_decouple value at launch 0),
  `perf-registry.txt` (text at launch 0, header still "choices (first: default)"), `port-list.txt`
  (value at launch 0), `frame-line.txt` (map_decouple=0 in both the frame line and get_stats).
- Test guarantee void: `defaults_are_the_values_at_launch` (switches/tests.rs:103) passes only
  because the stale golden (0) and the stale `default()` (0) agree with each other, not with the
  real launch value (3). Its stated guarantee ("the declared default is what the switch shows at
  launch with nothing set") no longer holds for with_default switches. This is the "no test
  weakened" concern: not weakened by an edit, but silently invalidated by the mechanism change.
Smallest fix (bounded): expose the launch default index on `Live` (make `launch_default` pub(crate)
or add `pub(crate) fn default_index(&self)->usize {(self.launch_default)()}`); change
`Entry::default()` Live arm to `l.choices[l.default_index()]`; regenerate the four golden files with
`VICTORY_SWITCH_GOLDEN_OUT=<dir> cargo test -p victory-gpu --lib dump_the_switch_tables -- --test-threads=1`
and copy them in; re-run the menu group. For Live::new switches default_index()=0, so nothing else
changes. unified_back's closure reads the perf switch (unset -> 0), consistent with the golden dump.

### F2 (P2, cosmetic, disclosed): version label still 0.4.5-exp2
`apps/mangrove/src/lib.rs:31 RELEASE = "0.4.5-exp2"` and the four launcher banners read 0.4.5-exp2.
The window title and the drift guard tie to RELEASE. For a corrected release after exp3 was
withdrawn, an exp2 label cannot distinguish exp4 and mildly misleads. The builder disclosed this.
Smallest fix: bump RELEASE and the four banners together (the drift guard requires both). Outside
the authorized change scope, so it is MAX's call; accept-with-disclosure is reasonable.

### F3 (P3, nit): holdback read changed var_os -> var (non-UTF8 edge)
`lazy.rs holdback()` now uses `env::var(...).ok()` where exp3 used `env::var_os(...)`. An explicit
non-UTF8 value (unpaired surrogates) made var_os return Some (old: != "1" -> off) but makes var()
return Err -> None -> holdback_on(None)=true (on). Extremely rare on Windows. Smallest fix:
`std::env::var_os("VICTORY_LAZY_HOLDBACK").map_or(true, |v| v == "1")` keeps unset->on and any
explicit value (incl. non-UTF8) -> v=="1".

### F4 (P3, nit): unified_back ON-branch not asserted at exe level
`the_release_exe_defaults` asserts `(UNIFIED_BACK.launch_default)() == usize::from(experimental_perf())`,
which in the test env (perf unset) is 0==0; it never forces perf=1 and checks chosen()==1. The lists
ON path IS tested (late_most_launch(None,true)=256) and the non-first default IS tested
(MAP_DECOUPLE launch_default()==3), so the mechanism is exercised; only this specific branch lacks a
direct must-fail. Smallest fix: a test setting VICTORY_EXPERIMENTAL_PERF=1 before first read and
asserting UNIFIED_BACK.chosen()==1, or make the closure take a bool for testability.

### F5 (P3, doc nit, internal note only): PHOTO_FIXTURE_CHILD gating phrasing
EXP4-SWITCH-DECLARATIONS.md says the fixture test fn is "NOT cfg(test)-gated". The module IS
cfg(test)-gated via `#[cfg(test)] #[path="native_photo_fixture.rs"] mod tests;`
(native_photo_observer.rs:55-56); the scanner counts the read because it scans each file's text
independently of the parent's include gating. The outcome (declaration covers it, behaviour-neutral)
is correct; only the explanation is imprecise. No code or release impact.

## Attack analysis

- Existing my-settings.txt user: explicit VICTORY_UNIFIED_BACK / VICTORY_LATE_WAIT_LISTS lines are
  applied by the launcher after the fastcopy clear and after rt, so they win (unchanged structure).
  Explicit LAZY_HOLDBACK=0 or LAZY_COMPARE_MB=0 turns the flicker fix off. No existing settings value
  changes meaning (no choice list reordered). The new switch cannot appear in an old file.
- Bare exe run (no launcher, no env): MAP_DECOUPLE 3 (was 0), LAZY_COMPARE_MB 64 + holdback on
  (was off), safe pair unified_back 0 / 32 lists (perf off). These are the authorized DEFAULT
  CHANGES. The 16 GB launcher path keeps the flicker fix off (COMPARE_MB=0).
- CHANGES.md honesty: YES. It has an explicit "DEFAULT CHANGES: a bare exe run now differs from
  0.4.5-exp3" section naming all three switches with was/now values and off values, states the fast
  pair is opt-in and not the console's contract, and lists the zero-copy exclusion. Honest.
- Window version label: still 0.4.5-exp2 (F2). Mildly misleading for a corrected release; disclosed.
- F1 is the one user-visible misreport introduced by this release (menu "default 0" on the freeze
  fix). It does not change behaviour, but it is the same family of misleading-text problem that got
  exp3 withdrawn, so it warrants a fix before tagging.

## Impossibility classification
No impossibility claimed. F1 to F5 are all I_Lim (implementation choices: a metadata accessor not
updated, a label not bumped, a var_os->var substitution, a test-coverage gap, a note phrasing). Each
has a concrete bounded fix; none is hardware or architecture bound.

## Disk
C: was 19 GB free at this review's start (below the 20 GB floor, another session's build). check.py's
debug test tree (7.0 GB) took it to 12 GB transiently. I removed ONLY my own scratch
(`target-rel-exp4\debug`, recreated by this review's check.py run); the release exes (shipped) and the
shared commit-keyed base cache (`check-logs\base-target`) were kept. Nothing shared or shipped was
pruned. Free space recovered to 25 GB. No game launched; no interference with other sessions.

## Plain publish-safety statement
Behaviourally SAFE to publish: the authorized default changes, the merged switch and its precedence,
the preset corrections and the behaviour-neutral declaration commit are all correct, every gate is
green, and zero-copy is absent. Recommend fixing F1 before tagging (a ~10-line accessor change plus
golden regeneration) because it misreports the headline freeze-fix default in the user-facing menu
and voids the defaults_are_the_values_at_launch guarantee; if MAX accepts that wrong annotation with
explicit disclosure, publication is otherwise safe. F2 to F5 are accept-or-fix-later. This review did
not push, tag, publish or modify the branch.