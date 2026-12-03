# MAX-GREEN-1
Branch exp/max-green (worktree build-max-green) = exp/max-freeze tip 3b20f0cdd + 1 commit.
Commit 383c11423: unmade/waiting 2D texture slots get a 1x1 neutral stand-in (VICTORY_NEUTRAL_UNMAKE=1, default off = old path). Single file: crates/victory-gpu/src/descriptor/host.rs (+38/-5).
Source: cherry-pick of 86e2dd4d9 (exp/green-trees; the version already authored as the noreply identity). Credit line: upstream PR #1179, author EduardoMFOliveira. Only part 3 of #1179 (parts 1-2 not ported).
Conflicts: none.
Tests (cargo test -p victory-gpu --lib neutral, 3 passed): neutral_unmake_is_off_by_default, a_texture_not_there_yet_has_a_neutral_stand_in, a_neutral_late_to_the_lock_keeps_the_newer_record.
Not pushed, game not launched. Run with VICTORY_NEUTRAL_UNMAKE=1 to test far palm crowns.
