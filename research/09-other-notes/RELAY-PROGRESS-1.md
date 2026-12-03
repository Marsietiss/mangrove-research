# RELAY-PROGRESS-1: progress lines for the waits for landings (VICTORY_RELAY_WAIT_LOG)

12-01 PC. Branch max/relay-progress d8e4833fd (off max/title-raise3 5f8084bbc), worktree build-relayprog. Host-only logging: the kit is silent / not needed (no title-visible behaviour). Idea: pablogonz12/ScarLight 04e9c7972 (GPL-3.0), read via gh as untrusted text, re-written; credit in CREDITS.md and CHANGES.md.
Sources: ScarLight diff (gh GET), code graph / grep for LINE_LANDED, SCARLIGHT-11-14-12.md, FREEZE-CYCLE-1.md. No Exa (not needed).

## What it is (CODE)
- `VICTORY_RELAY_WAIT_LOG` (launch var, default 0). New file crates/victory-gpu/src/host/relay_progress.rs; the three untimed `LINE_LANDED.wait` loops (relay_wait, sender_wait, relay_wait_unlocked) now call `line_wait` -> `relay_progress::wait_done`.
- Off (and FREEZE_HOLDER off): `while !done(&g) { g = cv.wait(g) }`, the same calls as the base. Only extra cost: one `Option<Instant>` on `Flight` (None when both switches are off) and two OnceLock/atomic reads per wait.
- On: after 250 ms one line, then every 1 s (scheduled at 250, 1250, 2250 ms ...), one end line when the wait lasted over 250 ms. Line: site, reason, ms, thread id, flights in the line, things being landed, oldest flight number and age ms, lists, fence completed vs target, landing vs waiting for the card.
- No wake-up lost: `done` is looked at with the lock held before every wait and again after every return (notify, timeout, spurious). The lock is let go only inside the condvar wait (atomic with parking) and while a line is said (then re-locked and `done` is looked at before any wait). So the loop ends at the first locked look that finds `done`, as the old loop did.
- Freeze dump (VICTORY_FREEZE_HOLDER=1): waiters are noted in a leaf-lock table (32 slots); the stall dump in victory-hle freeze_holder.rs says one line "stall N waiting for landings: thread T "name" in SITE for REASON, MS ms; line: <detail>" (detail only if LINE.try_lock succeeds). With FREEZE_HOLDER=1 and LOG=0 the waits are noted but stay untimed and silent.
- Log filter: modules log as victory_gpu::host::relay_progress; the launcher's VICTORY_LOG has `victory_gpu::host=info`, which covers it (checked in Play-mangrove.cmd; prefix match).

## Tests (8 in relay_progress, 1 in freeze_holder; all pass)
off_has_no_timeout_loop (0 timed calls, also noted-only); a_short_wait_is_silent; a_600_ms_wait_says_one_line_and_its_end (2 lines); a_2500_ms_wait_says_three_lines_and_its_end (3 + end); a_notify_while_the_line_is_said_is_not_lost (real loop exits < 600 ms; the cfg(test) `lossy` variant that does not look at done after a line must wait out a timeout, >= 900 ms: the must-fail case); fence_target_reached_exits_at_once (0 waits when already met; leaves at the notify, not the next timeout); waiters_are_noted_for_the_dump_while_they_wait; the_lines_name_what_the_wait_is; freeze_holder::the_dump_names_the_relay_waiters.
Not tested (labelled): a real game run (none), the lines on real flights, whether the freezes are relay waits (that is what the exe is for).

## Check
See WORKBOARD. Only NEW failure: inherited menu every_victory_variable_read_is_declared (CULL_COUNT(_HASHES), DESC_MIRROR_CAP, SKIP_UNREAD_TWINS, THIN_PEEPHOLE(_COPIES) from title-raise3's base); VICTORY_RELAY_WAIT_LOG is declared and not in that list.

## Exe
Release through the lock (cargo build --release -p victory -j 8, 1m08s): sha256 73b9d445d79335adc908692311a2d8991cbcd8363b9322dbe1aad5f94656e4c9, in rel045-dev2-check\relayprog\play-coolfox (copy of raise3\play-coolfox as it stands, + VICTORY_RELAY_WAIT_LOG=1 in my-settings.txt). Not run. Look in the log for "relay wait (VICTORY_RELAY_WAIT_LOG=1)" and, in a stall dump, "waiting for landings".
