//! `VICTORY_PACE_COUNT=1`: COUNT ONLY what the console's frame pacing would
//! do, at every `frame_throttle` level including 0. Nothing here waits,
//! changes a return value, a token or a landing, or reads title memory.
//! (GX21-FAITHFUL-ORIGIN-1.md, "AFTER REFUTES"; PACE-COUNT-1.md.)
//!
//! Contract map (GX = docs/contracts/GX.md, CP = CP.md):
//! - GX-A21 (origin about to hand token T returns S_OK only once frame T-P
//!   has landed): READ. An origin that hands token T while frame T-P had not
//!   landed is "early" (counted; the title's poll with time-out 0 and
//!   token-on-timeout gets S_FALSE plus a token there, as on the console).
//! - GX-A22 (period P, 1-4, from SetFrameInterval): READ. P is the last one
//!   the title asked, applied at once (looser than "at the next flip" for one
//!   frame; counted as asked / changes); never asked: 3 (assumed, said so).
//! - GX-A23 (S_FALSE with a token on time-out; PresentX of an early token
//!   waits until the real origin): READ. Early presents are counted and the
//!   time the console WOULD have held each is recorded, never waited.
//! - GX-A25 (flip): not read here.
//! - CP-A2 (a direct copy may read late): READ as a window: direct runs of a
//!   frame F still in the air (flight mark not landed) when a token for a
//!   frame >= F + P was handed out. Upper bound, from flight marks only.
//! - Changes nothing the title can see (all rules above are SILENT-free here:
//!   nothing is applied). README sec 5 rows 1, 3, 4, 31 are what it measures.
//! Where the count is looser than the contract: P applies at once; "landed"
//! is our line's mark (all queues), stricter than the display; would-hold
//! times are read at the next look, so they are upper bounds by up to one
//! look, never waits. Off (default): one `OnceLock` read per hook, no lock,
//! no allocation, no walk.
//!
//! Units (PACE-COUNT-REVIEW-1 P0-1): the origin's TOKEN count and the book's
//! FRAME (the title's present count) differ whenever a present carries no
//! origin token or a token is never presented. Every figure here is keyed by
//! token and mapped to a frame through the presents' plane token (as
//! `origin_wait_for` does); a token not yet presented has not landed.
//! Never blocks the title (P1-1): the card's count is read with
//! `Card::try_landed`; a look that would wait is skipped and counted.
//! Lock order: COUNT, then BOOK (BOOK never calls here under its lock).

use std::cell::Cell;
use std::collections::VecDeque;
use std::sync::{LazyLock, Mutex, MutexGuard, OnceLock};
use std::time::Instant;

use super::{BOOK, Book, Card, HostCard};

victory_core::launch_var!("VICTORY_PACE_COUNT", "0", "Count only, at every frame_throttle level: origin S_OK / S_FALSE with a token, early-token presents and the time the console would have held them, run-ahead depth at each origin, and L0 direct runs in flight when a later frame's token went out (default off; changes nothing)");

#[cfg(test)]
thread_local! {
    /// Tests: [`on`] for this thread (the `L0_CLASS_IN_TEST` pattern).
    pub(crate) static IN_TEST: Cell<Option<bool>> = const { Cell::new(None) };
}

/// Whether `VICTORY_PACE_COUNT=1` was given (read once).
pub(crate) fn on() -> bool {
    #[cfg(test)]
    if let Some(on) = IN_TEST.get() {
        return on;
    }
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("VICTORY_PACE_COUNT").is_some_and(|v| v == "1"))
}

/// The period when the title never asked (the measured title's: 3).
const ASSUMED_P: u64 = 3;
/// Entries kept in each list.
const KEPT: usize = 64;

/// What was counted since the last frame line.
#[derive(Default, Debug, PartialEq, Eq, Clone)]
pub(crate) struct Snapshot {
    /// Origin calls, and how they returned.
    pub(crate) origins: u64,
    pub(crate) ok: u64,
    pub(crate) false_token: u64,
    pub(crate) false_bare: u64,
    /// The title's time-out as asked: 0 (poll), finite, infinite; and calls
    /// with the token-on-timeout flag.
    pub(crate) to_poll: u64,
    pub(crate) to_finite: u64,
    pub(crate) to_infinite: u64,
    pub(crate) flag_token: u64,
    /// Tokens handed out; of them early (frame T-P not landed), by what the
    /// origin returned.
    pub(crate) handed: u64,
    pub(crate) early: u64,
    pub(crate) early_false: u64,
    pub(crate) early_ok: u64,
    /// Waits the throttle gave up (levels above 0 only).
    pub(crate) gave_up: u64,
    /// Run-ahead depth at each origin: (newest token handed out) - (newest
    /// present landed); sum, most, and a histogram of 0, 1, 2, 3, 4 or more.
    pub(crate) depth_sum: u64,
    pub(crate) depth_max: u64,
    pub(crate) depth_hist: [u64; 5],
    /// Presents not landed at the origin (the throttle line's figure).
    pub(crate) behind_sum: u64,
    pub(crate) behind_max: u64,
    /// Presents; presents of an early token; of those, resolved (the real
    /// origin met), met at once, would-hold microseconds summed and most;
    /// early tokens older than a present, never presented.
    pub(crate) presents: u64,
    pub(crate) early_presents: u64,
    pub(crate) resolved: u64,
    pub(crate) hold_zero: u64,
    pub(crate) hold_us_sum: u64,
    pub(crate) hold_us_max: u64,
    pub(crate) dropped_early: u64,
    /// L0 direct runs laid out; in flight when a token for a frame >= its
    /// frame + P was handed out (runs, flights).
    pub(crate) l0_runs: u64,
    pub(crate) l0_hazard_runs: u64,
    pub(crate) l0_hazard_flights: u64,
    /// Period asks, changes, refused (0 or > 4).
    pub(crate) period_asked: u64,
    pub(crate) period_changes: u64,
    pub(crate) period_refused: u64,
    /// Looks at the card skipped because its line lock was held (never waited
    /// for); L0 runs laid out that never flew (dropped at the next submit);
    /// frames of flights whose present carried no origin token; per-frame
    /// entries dropped by the cap; open early presents dropped by the cap.
    pub(crate) looks_skipped: u64,
    pub(crate) l0_unflown: u64,
    pub(crate) l0_unmapped: u64,
    pub(crate) l0_dropped: u64,
    pub(crate) dropped_open: u64,
}

#[derive(Debug)]
struct Early {
    token: u64,
    /// The token whose frame's landing is this token's real origin (T - P).
    target: u64,
}

#[derive(Debug)]
struct Pending {
    /// As [`Early::target`]: a token, mapped to its frame at each look.
    target: u64,
    at: Instant,
}

/// The L0 direct runs of one frame (all its flights): the newest mark.
#[derive(Debug)]
struct L0Flight {
    frame: u64,
    mark: u64,
    runs: u64,
}

struct Inner {
    s: Snapshot,
    asked: bool,
    period: u64,
    early: VecDeque<Early>,
    pending: Vec<Pending>,
    l0: VecDeque<L0Flight>,
}

/// What an origin saw when it began.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Sample {
    /// The token whose frame's landing is the token's real origin (T - P).
    pub(crate) target: u64,
    /// Frame of token T-P had not landed (sampled at the BEGIN, before any
    /// hold of ours).
    pub(crate) early: bool,
}

/// How an origin returned.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Return {
    pub(crate) ok: bool,
    pub(crate) handed: bool,
    pub(crate) flag_token: bool,
    pub(crate) timeout_ms: u32,
    pub(crate) token: u64,
}

pub(crate) struct Count {
    st: Mutex<Inner>,
}

fn period_of(i: &Inner) -> u64 {
    if i.asked { i.period } else { ASSUMED_P }
}

/// Pending early presents whose target token's frame has landed now (the
/// card's count `landed`): their would-hold time is closed.
fn resolve_in(i: &mut Inner, book: &Book, landed: u64, now: Instant) {
    let Inner { s, pending, .. } = i;
    pending.retain(|p| {
        if !book.token_landed(p.target, landed) {
            return true;
        }
        let us = now.saturating_duration_since(p.at).as_micros() as u64;
        s.resolved += 1;
        s.hold_us_sum += us;
        s.hold_us_max = s.hold_us_max.max(us);
        false
    });
}

impl Count {
    pub(crate) fn new() -> Self {
        Self {
            st: Mutex::new(Inner {
                s: Snapshot::default(),
                asked: false,
                period: 0,
                early: VecDeque::new(),
                pending: Vec::new(),
                l0: VecDeque::new(),
            }),
        }
    }

    fn lock(&self) -> MutexGuard<'_, Inner> {
        self.st.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// The title asked for period `p` (`SetFrameIntervalX`).
    pub(crate) fn period_asked(&self, p: u32) {
        let mut i = self.lock();
        i.s.period_asked += 1;
        if p == 0 || p > 4 {
            i.s.period_refused += 1;
            return;
        }
        if i.asked && i.period != u64::from(p) {
            i.s.period_changes += 1;
        }
        i.asked = true;
        i.period = u64::from(p);
    }

    /// An origin call begins: token `next` is about to be handed out.
    pub(crate) fn origin_begin(&self, book: &Book, card: &dyn Card, next: u64, now: Instant) -> Sample {
        let p = period_of(&self.lock());
        let target = next.saturating_sub(p);
        let Some(landed) = card.try_landed() else {
            let mut i = self.lock();
            i.s.origins += 1;
            i.s.looks_skipped += 1;
            return Sample { target, early: false };
        };
        let landed_token = book.landed_token(landed);
        let behind = book.unlanded(landed);
        let early = target >= 1 && !book.token_landed(target, landed);
        let mut i = self.lock();
        resolve_in(&mut i, book, landed, now);
        let depth = next.saturating_sub(1).saturating_sub(landed_token);
        let s = &mut i.s;
        s.origins += 1;
        s.depth_sum += depth;
        s.depth_max = s.depth_max.max(depth);
        s.depth_hist[(depth as usize).min(4)] += 1;
        s.behind_sum += behind;
        s.behind_max = s.behind_max.max(behind);
        Sample { target, early }
    }

    /// The origin call returned; `landed`: the card's count now (`None`: the
    /// look would have waited and was skipped).
    pub(crate) fn origin_done(&self, book: &Book, sm: Sample, r: Return, landed: Option<u64>) {
        let mut i = self.lock();
        let p = period_of(&i);
        let s = &mut i.s;
        if r.ok {
            s.ok += 1;
        } else if r.handed {
            s.false_token += 1;
        } else {
            s.false_bare += 1;
        }
        match r.timeout_ms {
            0 => s.to_poll += 1,
            u32::MAX => s.to_infinite += 1,
            _ => s.to_finite += 1,
        }
        if r.flag_token {
            s.flag_token += 1;
        }
        if !r.handed {
            return;
        }
        s.handed += 1;
        if sm.early {
            s.early += 1;
            if r.ok {
                s.early_ok += 1;
            } else {
                s.early_false += 1;
            }
            i.early.push_back(Early { token: r.token, target: sm.target });
            while i.early.len() > KEPT {
                i.early.pop_front();
                i.s.dropped_early += 1;
            }
        }
        let Some(landed) = landed else {
            i.s.looks_skipped += 1;
            return;
        };
        // The CP-A2 window: direct runs of a frame whose later token is out
        // (the frame's own token from its present; not presented yet: kept).
        let Inner { s, l0, .. } = &mut *i;
        let (mut runs, mut flights) = (0u64, 0u64);
        l0.retain(|f| match book.token_of_frame(f.frame) {
            None => true,
            Some(0) => {
                s.l0_unmapped += 1;
                false
            }
            Some(t) => {
                if t + p > r.token {
                    return true;
                }
                if f.mark > landed {
                    runs += f.runs;
                    flights += 1;
                }
                false
            }
        });
        s.l0_hazard_runs += runs;
        s.l0_hazard_flights += flights;
    }

    /// The title's present with plane token `token` (the first plane's).
    pub(crate) fn present(&self, book: &Book, card: &dyn Card, token: u64, now: Instant) {
        let landed = card.try_landed();
        let mut i = self.lock();
        match landed {
            Some(landed) => resolve_in(&mut i, book, landed, now),
            None => i.s.looks_skipped += 1,
        }
        i.s.presents += 1;
        let (mut found, mut stale) = (None, 0u64);
        i.early.retain(|e| {
            if e.token == token {
                found = Some(e.target);
                false
            } else if e.token < token {
                stale += 1;
                false
            } else {
                true
            }
        });
        i.s.dropped_early += stale;
        let Some(target) = found else { return };
        i.s.early_presents += 1;
        if landed.is_some_and(|l| book.token_landed(target, l)) {
            i.s.hold_zero += 1;
            i.s.resolved += 1;
        } else {
            i.pending.push(Pending { target, at: now });
            if i.pending.len() > KEPT {
                i.pending.remove(0);
                i.s.dropped_open += 1;
            }
        }
    }

    /// Closes the would-hold time of early presents whose frame landed.
    pub(crate) fn resolve(&self, book: &Book, card: &dyn Card, now: Instant) {
        let Some(landed) = card.try_landed() else {
            self.lock().s.looks_skipped += 1;
            return;
        };
        resolve_in(&mut self.lock(), book, landed, now);
    }

    /// A flight of frame `frame`, landed at `mark`, with `runs` direct runs:
    /// one entry per frame (runs summed, newest mark), so the cap is in
    /// frames, and a drop is counted.
    pub(crate) fn l0_flight(&self, frame: u64, mark: u64, runs: u64) {
        let mut i = self.lock();
        i.s.l0_runs += runs;
        match i.l0.back_mut() {
            Some(f) if f.frame == frame => {
                f.runs += runs;
                f.mark = f.mark.max(mark);
            }
            _ => i.l0.push_back(L0Flight { frame, mark, runs }),
        }
        while i.l0.len() > KEPT {
            i.l0.pop_front();
            i.s.l0_dropped += 1;
        }
    }

    /// Direct runs laid out by a submission that never flew.
    pub(crate) fn l0_unflown(&self, runs: u64) {
        self.lock().s.l0_unflown += runs;
    }

    pub(crate) fn gave_up(&self) {
        self.lock().s.gave_up += 1;
    }

    /// What was counted since the last take, open early presents, P and
    /// whether the title asked for it.
    pub(crate) fn take(&self) -> (Snapshot, u64, u64, bool) {
        let mut i = self.lock();
        let s = std::mem::take(&mut i.s);
        (s, i.pending.len() as u64, period_of(&i), i.asked)
    }

    /// Whether nothing was ever counted (the off test).
    #[cfg(test)]
    pub(crate) fn untouched(&self) -> bool {
        let i = self.lock();
        i.s == Snapshot::default() && !i.asked && i.early.is_empty() && i.pending.is_empty() && i.l0.is_empty()
    }
}

static COUNT: LazyLock<Count> = LazyLock::new(Count::new);

thread_local! {
    /// The origin call in progress on this thread.
    static BEGUN: Cell<Option<Sample>> = const { Cell::new(None) };
    /// Direct runs laid out on this thread since the last flight entered.
    static L0_LAID: Cell<u64> = const { Cell::new(0) };
}

/// The global count (for tests of the off path).
#[cfg(test)]
pub(crate) fn global() -> &'static Count {
    &COUNT
}

/// `set_interval`: the title asked for period `p`.
pub(crate) fn asked(p: u32) {
    if on() {
        COUNT.period_asked(p);
    }
}

/// `frame_wait`: an origin call begins, token `next` about to be handed out.
pub(crate) fn begin(next: u64) {
    if on() {
        BEGUN.set(Some(COUNT.origin_begin(&BOOK, &HostCard, next, Instant::now())));
    }
}

/// `frame::wait`: the origin call returned (`token`: the newest handed out).
pub(crate) fn done(ok: bool, handed: bool, flag_token: bool, timeout_ms: u32, token: u64) {
    if !on() {
        return;
    }
    if let Some(sm) = BEGUN.take() {
        COUNT.origin_done(&BOOK, sm, Return { ok, handed, flag_token, timeout_ms, token }, HostCard.try_landed());
    }
}

/// An origin wait of the throttle gave up.
pub(crate) fn gave_up() {
    if on() {
        COUNT.gave_up();
    }
}

/// The title's present (`throttle::called`, after the book has it).
pub(crate) fn present(token: u64) {
    if on() {
        COUNT.present(&BOOK, &HostCard, token, Instant::now());
    }
}

/// The lane recorded a present's landing mark: a look for open holds.
pub(crate) fn looked() {
    if on() {
        COUNT.resolve(&BOOK, &HostCard, Instant::now());
    }
}

/// `host/send.rs`: a submission laid out `n` direct runs (this thread).
pub(crate) fn l0_laid_out(n: u64) {
    if on() {
        L0_LAID.set(L0_LAID.get() + n);
    }
}

/// `host.rs` (`Host::submit` entry): runs laid out by an earlier submission
/// of this thread that never flew (an early return, a path with no flight
/// record) are not the next flight's: dropped and counted.
pub(crate) fn l0_reset() {
    if !on() {
        return;
    }
    let n = L0_LAID.replace(0);
    if n > 0 {
        COUNT.l0_unflown(n);
    }
}

/// `host.rs`: the flight of frame `frame` entered the line, landed at `mark`
/// (both flight sites: `send_late` and `execute_own_marked`).
pub(crate) fn l0_flight(frame: u64, mark: u64) {
    if !on() {
        return;
    }
    let n = L0_LAID.replace(0);
    if n > 0 {
        COUNT.l0_flight(frame, mark, n);
    }
}

/// The frame line.
pub(crate) fn line(frames: f64, unmatched: u64) {
    if !on() {
        return;
    }
    COUNT.resolve(&BOOK, &HostCard, Instant::now());
    let (s, open, p, asked) = COUNT.take();
    tracing::info!("{}", text(&s, open, p, asked, frames, unmatched, crate::host::relay()));
}

/// The frame line's text. `unmatched`: presents whose plane token was not an
/// origin token (the book's count); `relay`: [`crate::host::relay`].
pub(crate) fn text(s: &Snapshot, open: u64, p: u64, asked: bool, frames: f64, unmatched: u64, relay: bool) -> String {
    let f = frames.max(1.0);
    // Depth and presents-not-landed are sampled only at a look that was not skipped.
    let o = s.depth_hist.iter().sum::<u64>().max(1) as f64;
    let per = |n: u64| n as f64 / f;
    let resolved_ms = s.hold_us_sum as f64 / 1000.0 / s.resolved.max(1) as f64;
    let blind = if relay {
        ""
    } else {
        "blind: no relay (VICTORY_RELAY off), so the card's landed count is read as everything-landed: depth, early and hazard \
         below are zero by construction, NOT measured; "
    };
    format!(
        "pace count per frame (VICTORY_PACE_COUNT=1): COUNT ONLY, nothing was held or changed; {}relay {}; every ms below is a \
         WOULD-HOLD estimate of the console, not a wait of ours; every figure keyed by token is mapped to a frame through the \
         presents' plane token; presents with no origin token {} (those figures skip them; 'presents not landed' counts frames \
         and does not: numbers invalid if > 0 for that one); looks at the card skipped (its line lock was held, never waited \
         for) {}; origin calls {:.2} (title time-out: poll {:.2}, finite {:.2}, infinite {:.2}; \
         token-on-timeout flag {:.2}): S_OK {:.2}, S_FALSE with a token {:.2} (OUR clock's time-out, not proof that frame T-P \
         had not landed: read early S_FALSE / S_OK instead), S_FALSE without {:.2}, throttle gave up {}; tokens \
         handed {:.2}, early (frame of token T-P not landed, sampled at the BEGIN, before any hold of ours) {:.2} (returned \
         S_FALSE {:.2}, S_OK {:.2}); period P {} ({}; asked {}, changed {}, \
         refused {}); run-ahead depth at the origin (newest token out minus newest token whose present landed): mean {:.2}, most {}, calls at \
         0/1/2/3/4+ {}/{}/{}/{}/{}; presents not landed at the origin: mean {:.2}, most {}; presents {:.2}, with an early token \
         {:.2} (met at once {}, the console WOULD have held them {:.1} ms each over {} closed, most {:.1} ms, read at the next look \
         so an upper bound; {} still open; early tokens never presented {}; open ones dropped by the cap {}); L0 direct runs \
         laid out (upper bound of direct: the prompt list and the fallback take some) {:.1}, in flight when a token for a \
         frame >= its frame+P was out {:.1} runs in {} frames (CP-A2 window, upper bound from flight marks; runs laid out \
         that never flew {}, frames whose present had no origin token {}, frames dropped by the cap {})",
        blind,
        relay,
        unmatched,
        s.looks_skipped,
        per(s.origins),
        per(s.to_poll),
        per(s.to_finite),
        per(s.to_infinite),
        per(s.flag_token),
        per(s.ok),
        per(s.false_token),
        per(s.false_bare),
        s.gave_up,
        per(s.handed),
        per(s.early),
        per(s.early_false),
        per(s.early_ok),
        p,
        if asked { "asked by the title" } else { "assumed: never asked" },
        s.period_asked,
        s.period_changes,
        s.period_refused,
        s.depth_sum as f64 / o,
        s.depth_max,
        s.depth_hist[0],
        s.depth_hist[1],
        s.depth_hist[2],
        s.depth_hist[3],
        s.depth_hist[4],
        s.behind_sum as f64 / o,
        s.behind_max,
        per(s.presents),
        per(s.early_presents),
        s.hold_zero,
        resolved_ms,
        s.resolved,
        s.hold_us_max as f64 / 1000.0,
        open,
        s.dropped_early,
        s.dropped_open,
        per(s.l0_runs),
        per(s.l0_hazard_runs),
        s.l0_hazard_flights,
        s.l0_unflown,
        s.l0_unmapped,
        s.l0_dropped,
    )
}

impl Book {
    /// Whether the frame of the present with plane token `token` has landed
    /// once `landed` things of the line have. Token 0 (none): yes. Older
    /// than every token the book keeps: yes. A token never presented, with a
    /// later token presented: yes (no frame to wait for). Not presented
    /// yet: no.
    pub(super) fn token_landed(&self, token: u64, landed: u64) -> bool {
        if token == 0 {
            return true;
        }
        let st = self.lock();
        if let Some(p) = st.presents.iter().find(|p| p.token == token) {
            return matches!(Self::look(&st, p.frame), super::Look::Mark(m) if m <= landed);
        }
        let tokens = st.presents.iter().map(|p| p.token).filter(|&t| t != 0);
        let (oldest, newest) = tokens.fold((u64::MAX, 0), |(a, b), t| (a.min(t), b.max(t)));
        newest > token || (newest != 0 && token < oldest)
    }

    /// The newest origin token whose present has landed once `landed` things
    /// have (0: none). Tokens older than the book keeps count as landed.
    pub(super) fn landed_token(&self, landed: u64) -> u64 {
        let st = self.lock();
        let kept = st.presents.iter().map(|p| p.token).filter(|&t| t != 0).min().map_or(0, |t| t - 1);
        st.presents
            .iter()
            .filter(|p| p.token != 0 && matches!(Self::look(&st, p.frame), super::Look::Mark(m) if m <= landed))
            .map(|p| p.token)
            .max()
            .unwrap_or(0)
            .max(kept)
    }

    /// The plane token of the present of frame `frame`: `None` if the title
    /// has not called it (or it is gone), `Some(0)` if it carried none.
    pub(super) fn token_of_frame(&self, frame: u64) -> Option<u64> {
        self.lock().presents.iter().find(|p| p.frame == frame).map(|p| p.token)
    }
}
