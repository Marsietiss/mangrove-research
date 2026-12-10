# PROFILER-FIX-1: why the Tracy exe died at start-up (0xC0000409), and the fix.

Opus 5.5 child, 2026-12-06 ~22:00. Worktree `W\build-prof-fix`, branch `max/prof-fix` (from integration 989510c2a). One file changed:
`crates/victory-hle/src/modules/kernel.rs`. Never launched the game.

## Cause (CODE + MEASURED; not yet confirmed by a launch)

The host CRT allows ONE "thread-local exit callback of the exe" a process and ends the process when a second one is registered.
With Tracy, our exe registers one first, and the title's CRT start-up registers the second.

1. CODE, UCRT source 10.0.26100.0 `ucrt/startup/exit.cpp:166-175`: `_register_thread_local_exe_atexit_callback`: "Can only set the
   callback once": if one is already set, it calls `terminate()` (then `abort` -> fail-fast 0xC0000409; no exception is dispatched,
   so our vectored handler, the unhandled-exception filter and the panic hook see nothing, and nothing is logged).
2. CODE, vcruntime 14.51 `exe_common.inl:278-282`: every exe's CRT start-up calls it when `__dyn_tls_dtor_callback` is non-null.
   That is the case only when `tlsdtor.obj` is linked (`tlsdtor.cpp:156`), i.e. the exe has C++ `thread_local`s with destructors.
3. MEASURED (PDB symbol names, `builds\integration-989510c2a\`): the default exe's PDB has no `__tlregdtor` / `__dyn_tls_dtor` / `tlsdtor.obj`;
   the `-tracy` PDB has all three. The Tracy client (C++) has destructor-bearing `thread_local`s (`TracyProfiler.cpp:1445,1459`:
   `s_token_detail`, `s_token`), so ONLY the Tracy exe takes the slot at our own start-up.
4. MEASURED (strings of the prepared title image `cache-0.4.5\images\victory-image-b99f876b74d4a77f.dll`): the title imports
   `_register_thread_local_exe_atexit_callback` from `api-ms-win-crt-runtime-l1-1-0.dll`. CODE: our HLE `kernel` module serves
   `api-ms-win-crt-runtime-*` but did not export this name, so it was bound to the host CRT ("host" binding).
5. MEASURED fit with the failed run (20261206-213939): the death comes right after the last set-up line before title code runs
   (`heap_twin ... is looked for`), before the title creates its D3D12 device; no panic text, no line in `crashes.log`, no WER record,
   exit -1073740791 = 0xC0000409. The default exe of the same commit has no prior registration, so the title's is the only one.
6. EXA (untrusted, consistent): a commit in another VIctory fork (rorodev6/victory 4c139cd46f, 2026-11-30) titled "Tracy build: keep the
   title's thread-local exit callback from the host CRT" reports the same death ("ucrtbase!abort (0xC0000409), 35 ms into its start") and
   the same remedy. Nothing was copied from it; the code here was written from the UCRT / vcruntime sources above.

None of the brief's candidates (a) to (d) was the cause: the Tracy client's crash handler is off (`TRACY_NO_CRASH_HANDLER`, CODE `build.rs`),
zones are inert without a viewer, and the train's `-p victory -p mangrove` build differs from `prof.py build`'s `-p victory` only in
`windows-sys` binding features of mangrove (no behaviour).

## Fix (all under `cfg(feature = "tracy")`)

`kernel.rs`: a new HLE export `_register_thread_local_exe_atexit_callback` (Tracy build only) keeps the title's callback (module
`title_tls_exit`) and logs one line; a second title registration ends the process as the CRT does (logged first). The title's `exit`
(HLE) runs the kept callback once, `(null, DLL_PROCESS_DETACH, null)`, before `host::exit`, which is where UCRT's `exit` would run it
(before the exit functions). The title's other threads are unaffected (their thread-local destructors come from their TLS callbacks,
which `victory-loader/threads.rs` passes on). Not covered: the title's `_cexit` (only reached on the managed-app path of the CRT
start-up; GUESS that a native title never calls it).

Title-visible: no change in the default exe. In the Tracy exe the title now gets the same behaviour as in the default exe (registration
accepted; its exit destructors run at `exit`). Contracts: SILENT (CRT start-up internals, not a GDK rule).

## Tests

- `modules::kernel::tests::with_tracy_the_titles_tls_exit_callback_does_not_end_the_process` (`--features tracy`): two child processes of
  the test binary (which links the Tracy client, so its CRT took the slot). The case that must fail: a registration through the HOST CRT
  (what the title's import was bound to) ends the child with 0xC0000409, the fault outside the game. The fix: through our binding the child
  lives on and the callback runs exactly once, at the title's `exit`.
- `without_tracy_the_title_tls_exit_slot_is_the_host_crts` (default features): no such export without the feature.
- `cargo check --profile tracy -p victory --features tracy`.
Results (MEASURED 22:0x, through tools\lock): `--features tracy` kernel tests 9 passed (incl. the child test: host-CRT child exit 0xC0000409, HLE child exit 0, callback ran once); default features 8 passed; `cargo check --profile tracy -p victory --features tracy` clean, no warning in kernel.rs. Logs: `logsprof-fix-test-tracy.log`, `prof-fix-test-default.log`, `prof-fix-check-tracy.log`. Commit 999d649bf.

## Default exe unchanged: how checked

`git diff integration..max/prof-fix`: one file, additions only; every non-test addition is under `#[cfg(feature = "tracy")]` (the export,
its list entry, the module, the call in `exit`). Not checked by building a default exe (the train builds it; `prof.py verify-exe
--expect absent` on it then also shows no Tracy symbol).

## What MAX checks in the next launch (after the train and `python -I tools\prof.py build`)

The same `-prof` arm on the new `-tracy` exe. In `victory.log`, right after `VICTORY_HEAP_TWIN: the title's 32-bit graphics heap is looked
for`, a line `PROFILER-FIX-1: the title's thread-local exit callback is kept from the host CRT (Tracy build: our exe holds the CRT's one slot)
callback=0x...`, then `crash tracing on (device-removed data)` and `host D3D12 device ready` as in the default exe. That line plus the device
line = cause confirmed and fixed. If the line appears and the process still dies with 0xC0000409, there is a second cause after this point
(U_Lim: not known; the next candidate to look at would be Tracy's symbol thread, which runs `SymInitialize` on the whole process at start).
If the line does not appear and it still dies at the same place: the cause above is wrong (it would then be a binding the title does not use).

## Not verified

- Not launched (agents never launch). The cause is proven in code and by the symbol and import evidence, not by a launch.
- Whether the title registers through any other route (GUESS: no; its CRT start-up is the only caller).
- Tracy behaviour later in a run (zones, capture) is untouched by this task.
