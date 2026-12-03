# PACE-COUNT-1: count what the console's frame pacing would do (written 2026-12-02, NOT COMPILED, NOT RUN)

Switch `VICTORY_PACE_COUNT=1` (`victory_core::launch_var!`, default 0 = off). Worktree `build-pace-count`, branch `max/pace-count`.
Code: `crates/victory-gpu/src/throttle/count.rs` (new), hooks in `throttle.rs`, `frame.rs`, `host.rs`, `host/send.rs`.
Spec: GX21-FAITHFUL-ORIGIN-1.md "AFTER REFUTES". COUNT ONLY: no wait, no changed return, token, landing or title byte.

## Contract map (GX.md, CP.md; kit 10.0.26100.9661, own words)
| Rule | What the count does | Status |
|---|---|---|
| GX-A21 origin T returns S_OK only once frame T-P landed | READS it: a token handed while T-P had not landed is "early" | measured, not applied |
| GX-A22 period P (1-4) | P = last one the title asked (set_interval), applied at once (looser than "next flip"); never asked: 3, printed "assumed" | READ; P=0/>4 refused, counted |
| GX-A23 S_FALSE + token on time-out; PresentX of an early token waits for the real origin | counts S_FALSE (token / none), early presents, and the time the console WOULD hold each = until frame T-P is seen landed | READ; recorded, never waited |
| GX-A25 flip | not touched | - |
| CP-A2 (late direct read legal) | window = direct runs of frame F in the air when a token for frame >= F+P was handed out | READ, upper bound |
Changes nothing title-visible. README sec 5 rows 1, 3, 4, 31 are what it measures. Stricter than the contract: "landed" = our
line's mark (all queues). Looser: P at once; would-hold ms read at the next look (an upper bound by up to one look).

## What is counted (per frame, one line "pace count per frame (VICTORY_PACE_COUNT=1): ...", at EVERY throttle level)
1. Origin: calls; title time-out poll / finite / infinite; token flag; S_OK; S_FALSE with token; S_FALSE without; throttle give-ups.
   Early = token T handed while frame T-P not landed (split by what was returned).
2. Early presents: PresentX whose first plane token is in the early book; met at once; would-hold ms (mean, most, closed, open).
3. Depth at each origin = (newest token out = next-1) - (newest present landed); mean, most, histogram 0/1/2/3/4+;
   plus "presents not landed at the origin" mean/most (throttle.rs figure, printed here so it shows at level 0).
4. L0: direct runs laid out (send.rs prepare, thread-local, joined to the flight at host.rs flight record); runs/flights in the
   air (mark > landed) when a token for a frame >= F+P was handed out. No write watch.
Labels: the ms are WOULD-HOLD estimates of the console, never waits of ours (said in the line).

## Reading it (decides, per the spec)
Depth <= P-1 and early presents ~0 => pacing is not the road quilt's door; PB-23 snapshot stays. Depth >= P with early presents
> 0 => build the GX-A23 PresentX hold behind a switch and A/B it.

## Limits (say so in any verdict)
- Target frame is T-P (GX21 s2 row GX-A21); the brief's "N-P+1" is the same frame if N is the next token. One place to change: `Sample.target`.
- Only the first plane's token (REFUTE-A P1-4). P applied at once. L0 runs are joined to a flight by thread (late path); direct
  runs of a submission whose flight is recorded on another thread are missed or land on the next flight.
- Would-hold ms resolve at the next origin / present / sent / frame line, not at the landing itself.

## Tests (throttle.rs tests; `-- pace_count`)
pace_count_sees_an_early_token, pace_count_depth_matches_a_known_timeline (also the L0 window), pace_count_off_changes_nothing;
OWED for a later hold (placeholders deleted from the code): period_hold_binds_when_title_never_flips, origin_total_wait_never_exceeds_timeout.

## REVIEW ANSWERED (PACE-COUNT-REVIEW-1, 2026-12-02; compiled, tests run through tools\lock)
Finding -> fix -> test (all in throttle.rs tests, `-- pace_count`):
- P0-1 token vs frame -> every figure keyed by token; Book::token_landed / landed_token / token_of_frame map token<->frame through the presents' plane token (absent = not landed; older than the book = landed; skipped token = landed; L0 flights map frame->token, not yet presented = kept). Book.unmatched printed ("numbers invalid if > 0" for presents-not-landed, which counts frames). Test pace_count_unmatched_present_does_not_shift.
- P1-1 title never blocked -> Card::try_landed + host::landed_items_try (LINE.try_lock; a busy look is skipped and COUNTED as looks_skipped). Chosen over an AtomicU64 mirror because it leaves the landing code (host.rs ~10585) untouched. Test pace_count_never_blocks_on_a_busy_card (panics if landed() is called).
- P1-2 relay off -> line prints "relay <bool>" and "blind: no relay ..." . Test pace_count_line_says_blind_without_relay.
- P1-3 L0_LAID drain -> l0_reset() at Host::submit entry (unflown runs counted as l0_unflown), l0_flight at BOTH flight sites (send_late and execute_own_marked); prepare's `memory()?` early return is covered by the reset at the next submit. Test pace_count_unflown_runs_are_not_the_next_flights (reset + flight; the call sites themselves are by reading).
- P1-4 caps -> L0 list is one entry per frame (runs summed, newest mark), cap 64 frames, drops counted (l0_dropped); pending.remove(0) counted (dropped_open). Test pace_count_l0_cap_is_in_frames_and_counted.
- Tests: pace_count_hooks_are_wired (real hooks: frame::wait + called + sent, IN_TEST on); racy assert now `b > a`; global-count tests serialised by GLOBAL_COUNT; the two #[ignore] placeholders removed (names kept above).
- P2-1/2/3 -> the line says: early sampled at the BEGIN (before any hold); S_FALSE with a token is OUR clock's time-out; "L0 direct runs laid out (upper bound of direct)". Test: same blind test asserts the phrases.
Off path: every new path behind count::on(); no new lock on the off path (l0_reset, begin, done, present, looked all return at on()). Line text takes `unmatched` from throttle::line (taken before the format, same swap).
