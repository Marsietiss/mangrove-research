//! The title's frame waits held on the card's landings
//! (`VICTORY_FRAME_THROTTLE`, live `frame_throttle`: `0`, `flip`, `gate`,
//! `writer`, `writer_n`; default 0: the clock of `crate::frame`, as before).
//! Our design with its review's amendments A2-A6, with `pass_frame`; then
//! `writer` and `writer_n`.
//!
//! The console's rules: the origin wait hands out a frame only when earlier
//! frames have finished on the card and reached the display, or while their
//! display deadlines are still ahead; a frame that misses its deadline holds
//! the next one until it is flipped (the frame-event wait and the frame
//! interval). The flip event fires when presented planes are flipped, and a
//! present is processed in queue order behind its frame's work, so a flip of
//! frame F means F's work is done. Ours: origin and flip are clock ticks, and with
//! `VICTORY_FRAME_UNCAP=max` every wait ends at once.
//!
//! - `flip` (A2): a flip wait returns once the oldest presented frame not
//!   landed yet has landed: the console's next flip. With nothing presented
//!   and unlanded, at once (counted: nothing to flip).
//! - `gate` (A3, a frame-event gate: the title's frame N held until the
//!   card has completed N-1): the origin wait that hands out token T returns
//!   once the present whose plane token was T-1 has landed.
//!   Not called yet, on another thread than the one that presents: waited
//!   for (bounded). On the presenting thread itself, or when the planes'
//!   tokens are not the origin's: the newest present.
//! - `writer`: as `gate`, but the origin handing
//!   out token T waits only until frame T-1's last flight that writes title
//!   memory has landed (copy-backs of shader writes, copies in the card's
//!   memory fetched and merged, read-backs, texels copied back, copies done
//!   on the card, bottom-of-pipe writes: [`Book::flight`]'s `writes`), and
//!   the flights of every older frame that do. Frame T-1's present must
//!   have been handed to the card first, so that all of its flights are in
//!   the line. Its flights that write no title memory (render targets,
//!   post-processing into host textures, the present copy) keep flying
//!   under the title's frame T. Landings go in line order, so waiting for a
//!   writer's mark covers every flight before it.
//! - `writer_n`: the same for frame T-2 (one frame more slack).
//!
//! What "landed" is: a frame's mark (A4) is recorded where its present is
//! handed to the card ([`sent`], before the host's present, frame generation
//! and their pacing), or, if that present flew nothing, as everything in the
//! line then. Flights the title gave in frame F that enter the line after
//! F's present (another queue's, held at a wait) raise F's mark (A6,
//! [`flight`]); one recorded after F's wait passed is counted.
//!
//! Every wait is bounded by [`MOST`] and counted when it gives up; give-ups
//! while draws are held for pipelines (`VICTORY_GATE_ALWAYS=3`), before the
//! world was entered or on a loading screen count apart (A5). Nothing here
//! waits under a lock of ours other than the book's own, which no landing
//! needs; the card's landings take neither.

pub(crate) mod count;
pub(crate) mod probe;

use std::collections::VecDeque;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::{Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant};

/// How long a frame wait is held at most.
pub(crate) const MOST: Duration = Duration::from_millis(250);

/// Presents and frames kept.
const KEPT: usize = 16;

/// What the card has landed (`crate::host::wait_landed`'s count).
pub(crate) trait Card {
    /// Things of the line landed so far (`u64::MAX`: everything).
    fn landed(&self) -> u64;
    /// [`Card::landed`] without ever blocking the caller: `None` if the card
    /// would have made it wait (`VICTORY_PACE_COUNT` reads only this).
    fn try_landed(&self) -> Option<u64> {
        Some(self.landed())
    }
    /// Waits until `mark` things have landed, or `until`: whether they have.
    fn wait_landed(&self, mark: u64, until: Instant) -> bool;
}

#[derive(Clone, Copy, Debug)]
struct Present {
    /// The title's present count at it.
    frame: u64,
    /// Its plane token.
    token: u64,
    /// The line's count once it has landed (0: nothing to wait for), once
    /// recorded.
    mark: Option<u64>,
}

/// The flights the title gave in one frame.
#[derive(Debug, Default)]
struct Flights {
    frame: u64,
    /// The highest mark of them, and of those that write title memory.
    most: u64,
    writer: u64,
    /// Every one's mark, in the order they entered the line.
    marks: Vec<u64>,
    /// How many write title memory.
    writers: u64,
}

/// What a frame's wait waits for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Want {
    /// Its present and every flight of it and of older frames (`gate`).
    Present,
    /// Its and older frames' flights that write title memory, once its
    /// present was handed to the card (`writer`, `writer_n`).
    Writers,
}

struct State {
    presents: VecDeque<Present>,
    /// Per frame the title gave flights in, oldest first.
    flights: VecDeque<Flights>,
    /// Whether the last present's plane token was one of the origin's.
    ours: bool,
    /// The thread of the last present call.
    present_thread: u64,
    /// The newest frame a wait returned for.
    passed: u64,
}

/// Frames as the title presents them and the line hands them to the card.
pub(crate) struct Book {
    state: Mutex<State>,
    moved: Condvar,
    /// Flights recorded for a frame whose wait had passed (A6).
    late: AtomicU64,
    /// Presents whose plane token was not an origin token.
    unmatched: AtomicU64,
}

/// A frame's mark as far as it is known.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Look {
    Mark(u64),
    NotYet,
}

impl Book {
    pub(crate) const fn new() -> Self {
        Self {
            state: Mutex::new(State {
                presents: VecDeque::new(),
                flights: VecDeque::new(),
                ours: false,
                present_thread: 0,
                passed: 0,
            }),
            moved: Condvar::new(),
            late: AtomicU64::new(0),
            unmatched: AtomicU64::new(0),
        }
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// The title called its present of frame `frame` with plane token `token`
    /// on `thread`; the origin had handed out `origin` tokens.
    pub(crate) fn called(&self, frame: u64, token: u64, thread: u64, origin: u64) {
        let mut st = self.lock();
        st.ours = token != 0 && token <= origin;
        if !st.ours {
            self.unmatched.fetch_add(1, Relaxed);
        }
        st.present_thread = thread;
        st.presents.push_back(Present { frame, token, mark: None });
        while st.presents.len() > KEPT {
            st.presents.pop_front();
        }
        drop(st);
        self.moved.notify_all();
    }

    /// Frame `frame`'s present was handed to the card: landed at `mark` (0:
    /// nothing to wait for). The first record stands.
    pub(crate) fn sent(&self, frame: u64, mark: u64) {
        let mut st = self.lock();
        match st.presents.iter().position(|p| p.frame == frame) {
            Some(i) if st.presents[i].mark.is_none() => st.presents[i].mark = Some(mark),
            Some(_) => return,
            // (A present nobody called: one of ours.)
            None if st.presents.back().is_none_or(|p| p.frame < frame) => {
                st.presents.push_back(Present { frame, token: 0, mark: Some(mark) });
                while st.presents.len() > KEPT {
                    st.presents.pop_front();
                }
            }
            None => return,
        }
        drop(st);
        self.moved.notify_all();
    }

    /// A flight the title gave in frame `frame` entered the line, landed at
    /// `mark`; `writes`: it writes title memory when it lands
    /// (`crate::host`'s `writes_title`).
    pub(crate) fn flight(&self, frame: u64, mark: u64, writes: bool) {
        let mut st = self.lock();
        if frame <= st.passed {
            self.late.fetch_add(1, Relaxed);
        }
        let i = match st.flights.iter().position(|f| f.frame == frame) {
            Some(i) => i,
            None => {
                let at = st.flights.iter().position(|f| f.frame > frame).unwrap_or(st.flights.len());
                st.flights.insert(at, Flights { frame, ..Flights::default() });
                at
            }
        };
        let f = &mut st.flights[i];
        f.most = f.most.max(mark);
        f.marks.push(mark);
        if writes {
            f.writer = f.writer.max(mark);
            f.writers += 1;
        }
        while st.flights.len() > KEPT {
            st.flights.pop_front();
        }
        drop(st);
        self.moved.notify_all();
    }

    /// Frame `frame`'s mark: its present's and its and older frames' flights'.
    fn look(st: &State, frame: u64) -> Look {
        Self::look_for(st, frame, Want::Present)
    }

    /// Frame `frame`'s mark for `want`: its present's and its and older
    /// frames' flights' (`Present`), or, once its present is known, only
    /// its and older frames' flights that write title memory (`Writers`; 0
    /// if none does).
    fn look_for(st: &State, frame: u64, want: Want) -> Look {
        if frame == 0 || st.presents.front().is_some_and(|p| frame < p.frame) {
            return Look::Mark(0);
        }
        let Some(mark) = st.presents.iter().find(|p| p.frame == frame).and_then(|p| p.mark) else {
            return Look::NotYet;
        };
        let older = st.flights.iter().filter(|f| f.frame <= frame);
        match want {
            Want::Present => Look::Mark(mark.max(older.map(|f| f.most).max().unwrap_or(0))),
            Want::Writers => Look::Mark(older.map(|f| f.writer).max().unwrap_or(0)),
        }
    }

    /// Of frame `frame` once `landed` things have: its flights in the air,
    /// its flights, those that write title memory, whether its present is
    /// in the air.
    fn in_air(&self, frame: u64, landed: u64) -> (u64, u64, u64, bool) {
        let st = self.lock();
        let (air, all, writers) = st.flights.iter().find(|f| f.frame == frame).map_or((0, 0, 0), |f| {
            (f.marks.iter().filter(|&&m| m > landed).count() as u64, f.marks.len() as u64, f.writers)
        });
        let present = st.presents.iter().find(|p| p.frame == frame).and_then(|p| p.mark).is_some_and(|m| m > landed);
        (air, all, writers, present)
    }

    /// Waits until frame `frame`'s mark for `want` is recorded, or `until`.
    fn wait_mark(&self, frame: u64, until: Instant, want: Want) -> Option<u64> {
        let mut st = self.lock();
        loop {
            if let Look::Mark(m) = Self::look_for(&st, frame, want) {
                return Some(m);
            }
            let now = Instant::now();
            if now >= until {
                return None;
            }
            st = self.moved.wait_timeout(st, until - now).unwrap_or_else(|e| e.into_inner()).0;
        }
    }

    /// Waits until the present with plane token `token` was called (or one
    /// after it), or `until`: its frame (`None`: not called).
    fn wait_token(&self, token: u64, until: Instant) -> Option<u64> {
        let mut st = self.lock();
        loop {
            if let Some(p) = st.presents.iter().find(|p| p.token == token) {
                return Some(p.frame);
            }
            if let Some(p) = st.presents.back().filter(|p| p.token > token || !st.ours) {
                return Some(p.frame);
            }
            let now = Instant::now();
            if now >= until {
                return None;
            }
            st = self.moved.wait_timeout(st, until - now).unwrap_or_else(|e| e.into_inner()).0;
        }
    }

    /// A wait returned for frame `frame`.
    fn passed(&self, frame: u64) {
        let mut st = self.lock();
        st.passed = st.passed.max(frame);
    }

    /// Presents not landed (or not handed to the card) by `landed`.
    fn unlanded(&self, landed: u64) -> u64 {
        let st = self.lock();
        st.presents
            .iter()
            .filter(|p| match Self::look(&st, p.frame) {
                Look::NotYet => true,
                Look::Mark(m) => m > landed,
            })
            .count() as u64
    }
}

/// How an origin wait found the frame it waits for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum How {
    /// By the previous token, on a present.
    Token,
    /// The newest present (the caller presents, or tokens are not ours).
    Newest,
    /// The present was not called yet: waited for the call.
    Called,
    /// Nothing to wait for.
    Nothing,
}

/// What a wait did.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Held {
    pub(crate) how: How,
    /// The frame waited for, and the mark it waited for.
    pub(crate) frame: u64,
    pub(crate) mark: u64,
    pub(crate) us: u64,
    pub(crate) gave_up: bool,
    /// Presents not landed when it began.
    pub(crate) behind: u64,
    /// Of the frame waited for, when it returned: its flights still in the
    /// air, its flights, those that write title memory, whether its present
    /// was still in the air.
    pub(crate) in_air: u64,
    pub(crate) flights: u64,
    pub(crate) writers: u64,
    pub(crate) present_in_air: bool,
}

fn held(how: How, frame: u64, mark: u64, began: Instant, gave_up: bool, behind: u64) -> Held {
    Held {
        how,
        frame,
        mark,
        us: began.elapsed().as_micros() as u64,
        gave_up,
        behind,
        in_air: 0,
        flights: 0,
        writers: 0,
        present_in_air: false,
    }
}

/// `gate`: the origin wait about to hand out token `next`, on `thread`.
pub(crate) fn origin_wait(book: &Book, card: &dyn Card, next: u64, thread: u64, until: Instant) -> Held {
    origin_wait_for(book, card, next, thread, until, Want::Present, 1)
}

/// The origin wait about to hand out token `next`, on `thread`: for the
/// frame `back` tokens before it (`gate`, `writer`: 1; `writer_n`: 2), what
/// `want` says.
pub(crate) fn origin_wait_for(
    book: &Book,
    card: &dyn Card,
    next: u64,
    thread: u64,
    until: Instant,
    want: Want,
    back: u64,
) -> Held {
    let began = Instant::now();
    let behind = book.unlanded(card.landed());
    let back = back.max(1);
    let token = next.saturating_sub(back);
    // The newest present stands for the previous token's; the frame `back`
    // tokens before the next one is `back - 1` presents before it.
    let newest_back = |n: u64| n.checked_sub(back - 1).filter(|&f| f > 0);
    let (target, how) = {
        let st = book.lock();
        let newest = st.presents.back().map(|p| p.frame);
        let oldest_token = st.presents.iter().map(|p| p.token).filter(|&t| t != 0).min();
        match newest {
            _ if token == 0 => (None, How::Nothing),
            None => (None, How::Nothing),
            Some(n) if !st.ours => (newest_back(n), How::Newest),
            Some(n) => match st.presents.iter().find(|p| p.token == token) {
                Some(p) => (Some(p.frame), How::Token),
                None if oldest_token.is_some_and(|t| token < t) => (None, How::Nothing),
                None if st.present_thread == thread => (newest_back(n), How::Newest),
                None => (None, How::Called),
            },
        }
    };
    let frame = match (target, how) {
        (Some(f), _) => f,
        (None, How::Called) => match book.wait_token(token, until) {
            Some(f) => f,
            None => return held(How::Called, 0, 0, began, true, behind),
        },
        (None, _) => return held(How::Nothing, 0, 0, began, false, behind),
    };
    wait_frame_for(book, card, frame, how, began, until, behind, want)
}

/// `flip`: the flip wait: the oldest presented frame not landed yet.
pub(crate) fn flip_wait(book: &Book, card: &dyn Card, until: Instant) -> Held {
    let began = Instant::now();
    let landed = card.landed();
    let behind = book.unlanded(landed);
    let target = {
        let st = book.lock();
        st.presents
            .iter()
            .find(|p| match Book::look(&st, p.frame) {
                Look::NotYet => true,
                Look::Mark(m) => m > landed,
            })
            .map(|p| p.frame)
    };
    match target {
        Some(frame) => wait_frame(book, card, frame, How::Newest, began, until, behind),
        None => held(How::Nothing, 0, 0, began, false, behind),
    }
}

fn wait_frame(book: &Book, card: &dyn Card, frame: u64, how: How, began: Instant, until: Instant, behind: u64) -> Held {
    wait_frame_for(book, card, frame, how, began, until, behind, Want::Present)
}

#[allow(clippy::too_many_arguments)]
fn wait_frame_for(
    book: &Book,
    card: &dyn Card,
    frame: u64,
    how: How,
    began: Instant,
    until: Instant,
    behind: u64,
    want: Want,
) -> Held {
    let Some(mark) = book.wait_mark(frame, until, want) else {
        return held(how, frame, 0, began, true, behind);
    };
    let landed = card.wait_landed(mark, until);
    book.passed(frame);
    let mut h = held(how, frame, mark, began, !landed, behind);
    (h.in_air, h.flights, h.writers, h.present_in_air) = book.in_air(frame, card.landed());
    h
}

/// Since the last frame line.
struct Stats {
    /// Origin (0), flip (1): waits, microseconds, most, given up, given up
    /// while held or loading, nothing to wait for.
    waits: [[AtomicU64; 6]; 2],
    /// Origin targets: by token, newest, waited for the call.
    how: [AtomicU64; 3],
    /// Presents not landed at the origin: summed, most.
    behind: [AtomicU64; 2],
    /// Of the origin's frame, when it returned ([`FRAME_IN_AIR`]..).
    frame: [AtomicU64; 5],
}

/// [`Stats::frame`]: flights still in the air (summed, most), its flights,
/// those that write title memory, origin returns with its present still in
/// the air.
const FRAME_IN_AIR: usize = 0;
const FRAME_IN_AIR_MOST: usize = 1;
const FRAME_FLIGHTS: usize = 2;
const FRAME_WRITERS: usize = 3;
const FRAME_PRESENT_IN_AIR: usize = 4;

const WAITS: usize = 0;
const US: usize = 1;
const MOST_US: usize = 2;
const GAVE_UP: usize = 3;
const GAVE_UP_HELD: usize = 4;
const NOTHING: usize = 5;

impl Stats {
    const fn new() -> Self {
        Self {
            waits: [const { [const { AtomicU64::new(0) }; 6] }; 2],
            how: [const { AtomicU64::new(0) }; 3],
            behind: [const { AtomicU64::new(0) }; 2],
            frame: [const { AtomicU64::new(0) }; 5],
        }
    }

    /// A wait (origin or flip) ended; `holding`: draws were held for
    /// pipelines or the title loads (asked only on a give-up).
    fn record(&self, origin: bool, h: &Held, holding: impl FnOnce() -> bool) {
        let w = &self.waits[usize::from(!origin)];
        w[WAITS].fetch_add(1, Relaxed);
        w[US].fetch_add(h.us, Relaxed);
        w[MOST_US].fetch_max(h.us, Relaxed);
        if h.gave_up {
            w[if holding() { GAVE_UP_HELD } else { GAVE_UP }].fetch_add(1, Relaxed);
        }
        if h.how == How::Nothing {
            w[NOTHING].fetch_add(1, Relaxed);
        }
        if origin {
            match h.how {
                How::Token => self.how[0].fetch_add(1, Relaxed),
                How::Newest => self.how[1].fetch_add(1, Relaxed),
                How::Called => self.how[2].fetch_add(1, Relaxed),
                How::Nothing => 0,
            };
            self.behind[0].fetch_add(h.behind, Relaxed);
            self.behind[1].fetch_max(h.behind, Relaxed);
            let f = &self.frame;
            f[FRAME_IN_AIR].fetch_add(h.in_air, Relaxed);
            f[FRAME_IN_AIR_MOST].fetch_max(h.in_air, Relaxed);
            f[FRAME_FLIGHTS].fetch_add(h.flights, Relaxed);
            f[FRAME_WRITERS].fetch_add(h.writers, Relaxed);
            f[FRAME_PRESENT_IN_AIR].fetch_add(u64::from(h.present_in_air), Relaxed);
        }
    }
}

static BOOK: Book = Book::new();
static STATS: Stats = Stats::new();

/// What a writer flight writes into title memory when it lands
/// (`crate::host`'s `writes_title`): shader writes copied back or fetched
/// from copies in the card's memory, read-backs (texels, buffers, queries),
/// copies into title memory done on the card, bottom-of-pipe writes.
pub(crate) const WRITES_BACK: u8 = 1;
pub(crate) const WRITES_READ_BACK: u8 = 2;
pub(crate) const WRITES_CARD_COPY: u8 = 4;
pub(crate) const WRITES_BOTTOM: u8 = 8;

/// Since the last frame line: flights sent ahead, writer flights, by kind
/// (as the `WRITES_` bits), and those whose only title write is a
/// bottom-of-pipe write.
static KINDS: [AtomicU64; 7] = [const { AtomicU64::new(0) }; 7];

/// A flight entered the line writing `writes` (`WRITES_` bits; 0: none).
pub(crate) fn writer_kinds(writes: u8) {
    KINDS[0].fetch_add(1, Relaxed);
    if writes == 0 {
        return;
    }
    KINDS[1].fetch_add(1, Relaxed);
    for (i, bit) in [WRITES_BACK, WRITES_READ_BACK, WRITES_CARD_COPY, WRITES_BOTTOM].into_iter().enumerate() {
        if writes & bit != 0 {
            KINDS[2 + i].fetch_add(1, Relaxed);
        }
    }
    if writes == WRITES_BOTTOM {
        KINDS[6].fetch_add(1, Relaxed);
    }
}

/// The first thread of the title's origin wait, flip wait, present.
static THREADS: [AtomicU64; 3] = [const { AtomicU64::new(0) }; 3];

fn thread_id() -> u64 {
    // SAFETY: no arguments.
    u64::from(unsafe { windows_sys::Win32::System::Threading::GetCurrentThreadId() })
}

/// The live level: 0, 1 (flip), 2 (gate), 3 (writer), 4 (writer_n).
pub(crate) fn level() -> u8 {
    crate::perf::frame_throttle()
}

struct HostCard;

impl Card for HostCard {
    fn landed(&self) -> u64 {
        crate::host::landed_items()
    }

    fn try_landed(&self) -> Option<u64> {
        crate::host::landed_items_try()
    }

    fn wait_landed(&self, mark: u64, until: Instant) -> bool {
        crate::host::wait_landed(mark, until.saturating_duration_since(Instant::now()))
    }
}

/// The title calls its present of frame `frame` with plane token `token`.
pub(crate) fn called(frame: u64, token: u64) {
    let thread = thread_id();
    let _ = THREADS[2].compare_exchange(0, thread, Relaxed, Relaxed);
    BOOK.called(frame, token, thread, crate::frame::current());
    count::present(token);
}

/// Frame `frame`'s present was handed to the card, landed at `mark` (the
/// first record stands).
pub(crate) fn sent(frame: u64, mark: u64) {
    BOOK.sent(frame, mark);
    count::looked();
}

/// A flight of the title's frame `frame` entered the line, landed at `mark`;
/// `writes`: it writes title memory when it lands.
pub(crate) fn flight(frame: u64, mark: u64, writes: bool) {
    BOOK.flight(frame, mark, writes);
}

/// The title's frame wait, on its thread, before the clock: an origin wait
/// about to hand out token `next` (`gate`), or a flip wait (`flip`).
pub(crate) fn frame_wait(origin: bool, next: u64) {
    // `VICTORY_PACE_COUNT`: look at the card as this origin begins (off: one read).
    if origin {
        count::begin(next);
    }
    let thread = thread_id();
    let _ = THREADS[usize::from(!origin)].compare_exchange(0, thread, Relaxed, Relaxed);
    let until = Instant::now() + MOST;
    let h = match (level(), origin) {
        (2, true) => {
            let _waiting = crate::timeline::span("the title's origin waits for its last frame to land");
            origin_wait(&BOOK, &HostCard, next, thread, until)
        }
        (l @ (3 | 4), true) => {
            let _waiting = crate::timeline::span("the title's origin waits for its last frame's writers to land");
            origin_wait_for(&BOOK, &HostCard, next, thread, until, Want::Writers, u64::from(l - 2))
        }
        (1, false) => {
            let _waiting = crate::timeline::span("the title's flip waits for the oldest frame to land");
            flip_wait(&BOOK, &HostCard, until)
        }
        _ => return,
    };
    tracing::debug!(target: "victory_gpu::frame", origin, frame = h.frame, mark = h.mark, us = h.us, gave_up = h.gave_up, "frame wait held on the card");
    STATS.record(origin, &h, crate::pipeline::held_or_loading);
    if origin && h.gave_up {
        count::gave_up();
    }
}

/// For the frame line.
pub(crate) fn line(frames: f64) {
    let per = |a: &AtomicU64| a.swap(0, Relaxed) as f64 / frames.max(1.0);
    let take = |a: &AtomicU64| a.swap(0, Relaxed);
    // (Taken here, before the format below, for `count::line`.)
    let unmatched = BOOK.unmatched.swap(0, Relaxed);
    let [o, f] = &STATS.waits;
    let (ow, fw) = (take(&o[WAITS]), take(&f[WAITS]));
    let ms = |us: u64, n: u64| us as f64 / 1000.0 / n.max(1) as f64;
    let behind = take(&STATS.behind[0]);
    let fr = &STATS.frame;
    let origin_us = take(&o[US]);
    tracing::info!(
        "frame throttle per frame (VICTORY_FRAME_THROTTLE={}): origin waits {:.2}, held {:.2} ms each (most {:.1}), given up {} \
         (+{} while draws were held for pipelines or loading), nothing to wait for {:.2}; its frame by plane token {:.2}, the \
         newest present {:.2}, waited for the present call {:.2}; presents not landed at the origin {:.2} (most {}); flip waits \
         {:.2}, held {:.2} ms each (most {:.1}), given up {} (+{}), nothing to flip {:.2}; flights of a frame after its wait \
         passed {}; presents whose plane token was not an origin token {}; first threads: origin {}, flip {}, present {}; \
         origin held {:.2} ms per frame; per origin wait, of the frame it waited for: flights {:.1}, of them writing title \
         memory {:.1}, still in the air at its return {:.2} (most {}), its present still in the air {:.2}; flights sent ahead \
         {:.1}, writers {:.1} (copy-backs {:.1}, read-backs {:.1}, copies on the card {:.1}, bottom-of-pipe {:.1}; only \
         bottom-of-pipe {:.1})",
        crate::perf::FRAME_THROTTLE.text(),
        ow as f64 / frames.max(1.0),
        ms(origin_us, ow),
        take(&o[MOST_US]) as f64 / 1000.0,
        take(&o[GAVE_UP]),
        take(&o[GAVE_UP_HELD]),
        per(&o[NOTHING]),
        per(&STATS.how[0]),
        per(&STATS.how[1]),
        per(&STATS.how[2]),
        behind as f64 / ow.max(1) as f64,
        take(&STATS.behind[1]),
        fw as f64 / frames.max(1.0),
        ms(take(&f[US]), fw),
        take(&f[MOST_US]) as f64 / 1000.0,
        take(&f[GAVE_UP]),
        take(&f[GAVE_UP_HELD]),
        per(&f[NOTHING]),
        BOOK.late.swap(0, Relaxed),
        unmatched,
        THREADS[0].load(Relaxed),
        THREADS[1].load(Relaxed),
        THREADS[2].load(Relaxed),
        origin_us as f64 / 1000.0 / frames.max(1.0),
        take(&fr[FRAME_FLIGHTS]) as f64 / ow.max(1) as f64,
        take(&fr[FRAME_WRITERS]) as f64 / ow.max(1) as f64,
        take(&fr[FRAME_IN_AIR]) as f64 / ow.max(1) as f64,
        take(&fr[FRAME_IN_AIR_MOST]),
        take(&fr[FRAME_PRESENT_IN_AIR]) as f64 / ow.max(1) as f64,
        per(&KINDS[0]),
        per(&KINDS[1]),
        per(&KINDS[2]),
        per(&KINDS[3]),
        per(&KINDS[4]),
        per(&KINDS[5]),
        per(&KINDS[6]),
    );
    probe::line(frames);
    count::line(frames, unmatched);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use std::sync::atomic::AtomicBool;

    /// A card that lands things of the line one by one.
    #[derive(Default)]
    struct Fake {
        landed: Mutex<u64>,
        moved: Condvar,
    }

    impl Fake {
        fn land_to(&self, n: u64) {
            let mut l = self.landed.lock().unwrap();
            *l = (*l).max(n);
            drop(l);
            self.moved.notify_all();
        }
    }

    impl Card for Fake {
        fn landed(&self) -> u64 {
            *self.landed.lock().unwrap()
        }

        fn wait_landed(&self, mark: u64, until: Instant) -> bool {
            let mut l = self.landed.lock().unwrap();
            while *l < mark {
                let now = Instant::now();
                if now >= until {
                    return false;
                }
                l = self.moved.wait_timeout(l, until - now).unwrap().0;
            }
            true
        }
    }

    fn soon(ms: u64) -> Instant {
        Instant::now() + Duration::from_millis(ms)
    }

    /// The origin handing out token T waits for the present with plane token
    /// T-1 and the flights of its frame, and for nothing newer.
    #[test]
    fn the_gate_waits_for_the_previous_tokens_frame_and_no_more() {
        let book = Book::new();
        let card = Fake::default();
        // Frames 1..3 presented with tokens 1..3: flights then the present.
        for f in 1..=3u64 {
            book.called(f, f, 7, f);
            book.flight(f, f * 10 - 2, true);
            book.sent(f, f * 10);
        }
        card.land_to(20);
        // Token 3 wants frame 2 (landed at 20): at once.
        let h = origin_wait(&book, &card, 3, 9, soon(50));
        assert_eq!((h.how, h.frame, h.mark, h.gave_up), (How::Token, 2, 20, false));
        // Token 4 wants frame 3 (30): held until it lands.
        let card = Arc::new(card);
        let c = card.clone();
        let lander = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(20));
            c.land_to(29);
            std::thread::sleep(Duration::from_millis(20));
            c.land_to(30);
        });
        let began = Instant::now();
        let h = origin_wait(&book, &*card, 4, 9, soon(2_000));
        assert_eq!((h.how, h.frame, h.mark, h.gave_up), (How::Token, 3, 30, false));
        assert!(card.landed() >= 30 && began.elapsed() >= Duration::from_millis(35));
        lander.join().unwrap();
        assert_eq!(book.unlanded(card.landed()), 0);
    }

    /// A4: a frame whose present was called but not handed to the card yet
    /// is waited for first, its mark is never taken from the frame before.
    #[test]
    fn a_present_not_handed_to_the_card_yet_is_waited_for_first() {
        let book = Arc::new(Book::new());
        let card = Arc::new(Fake::default());
        book.called(1, 1, 7, 1);
        book.sent(1, 5);
        book.called(2, 2, 7, 2);
        card.land_to(5);
        let (b, c) = (book.clone(), card.clone());
        let lane = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(15));
            b.flight(2, 8, true);
            b.sent(2, 9);
            std::thread::sleep(Duration::from_millis(15));
            c.land_to(9);
        });
        let h = origin_wait(&book, &*card, 3, 1, soon(2_000));
        assert_eq!((h.frame, h.mark, h.gave_up), (2, 9, false));
        assert!(card.landed() >= 9);
        lane.join().unwrap();
    }

    /// A3: the present of T-1 not called yet: another thread waits for the
    /// call; the presenting thread itself takes the newest present.
    #[test]
    fn the_previous_present_not_called_yet_is_waited_for_unless_the_caller_presents() {
        let book = Arc::new(Book::new());
        let card = Arc::new(Fake::default());
        book.called(1, 1, 7, 1);
        book.sent(1, 4);
        card.land_to(4);
        // On the presenting thread (7): the newest, frame 1.
        let h = origin_wait(&book, &*card, 3, 7, soon(50));
        assert_eq!((h.how, h.frame, h.gave_up), (How::Newest, 1, false));
        // On another thread: waits for the call of token 2, then its landing.
        let (b, c) = (book.clone(), card.clone());
        let presenter = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(15));
            b.called(2, 2, 7, 3);
            b.sent(2, 6);
            std::thread::sleep(Duration::from_millis(10));
            c.land_to(6);
        });
        let h = origin_wait(&book, &*card, 3, 8, soon(2_000));
        assert_eq!((h.how, h.frame, h.mark, h.gave_up), (How::Called, 2, 6, false));
        presenter.join().unwrap();
        // Never called: given up at the bound, counted.
        let h = origin_wait(&book, &*card, 9, 8, soon(20));
        assert_eq!((h.how, h.gave_up), (How::Called, true));
        // Tokens that are not the origin's: the newest present.
        book.called(3, 0, 7, 3);
        book.sent(3, 6);
        let h = origin_wait(&book, &*card, 4, 8, soon(50));
        assert_eq!((h.how, h.frame, h.gave_up), (How::Newest, 3, false));
        assert_eq!(book.unmatched.load(Relaxed), 1);
    }

    /// A2: the flip waits for the oldest presented frame not landed yet; with
    /// none, at once.
    #[test]
    fn the_flip_waits_for_the_oldest_unlanded_frame_and_nothing_else() {
        let book = Book::new();
        let card = Arc::new(Fake::default());
        let h = flip_wait(&book, &*card, soon(50));
        assert_eq!((h.how, h.gave_up), (How::Nothing, false));
        for f in 1..=3u64 {
            book.called(f, f, 7, f);
            book.sent(f, f * 10);
        }
        card.land_to(10);
        let c = card.clone();
        let lander = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(15));
            c.land_to(20);
        });
        let h = flip_wait(&book, &*card, soon(2_000));
        assert_eq!((h.frame, h.mark, h.gave_up), (2, 20, false));
        assert_eq!(card.landed(), 20, "frame 3 not waited for");
        lander.join().unwrap();
        card.land_to(30);
        assert_eq!(flip_wait(&book, &*card, soon(50)).how, How::Nothing);
    }

    /// A6: a flight of frame F that enters the line after F's present
    /// raises F's mark; one after F's wait passed is counted.
    #[test]
    fn late_flights_raise_their_frames_mark_and_are_counted_after_its_wait() {
        let book = Book::new();
        let card = Fake::default();
        book.called(1, 1, 7, 1);
        book.sent(1, 10);
        book.flight(1, 12, true);
        card.land_to(12);
        let h = origin_wait(&book, &card, 2, 7, soon(50));
        assert_eq!((h.frame, h.mark), (1, 12));
        assert_eq!(book.late.load(Relaxed), 0);
        book.flight(1, 14, true);
        assert_eq!(book.late.load(Relaxed), 1);
        // Frame 2's wait covers frame 1's late flight too.
        book.called(2, 2, 7, 2);
        book.sent(2, 13);
        assert_eq!(Book::look(&book.lock(), 2), Look::Mark(14));
    }

    /// A stalled card: the wait gives up at its bound; counted apart when
    /// draws are held or the title loads (A5).
    #[test]
    fn a_stalled_card_gives_up_at_the_bound_and_counts_it_by_cause() {
        let book = Book::new();
        let card = Fake::default();
        book.called(1, 1, 7, 1);
        book.sent(1, 3);
        let began = Instant::now();
        let h = origin_wait(&book, &card, 2, 7, soon(30));
        assert!(h.gave_up && began.elapsed() >= Duration::from_millis(29) && began.elapsed() < Duration::from_secs(5));
        let s = Stats::new();
        s.record(true, &h, || false);
        s.record(true, &h, || true);
        s.record(false, &h, || true);
        assert_eq!((s.waits[0][GAVE_UP].load(Relaxed), s.waits[0][GAVE_UP_HELD].load(Relaxed)), (1, 1));
        assert_eq!((s.waits[1][GAVE_UP].load(Relaxed), s.waits[1][GAVE_UP_HELD].load(Relaxed)), (0, 1));
        assert_eq!(s.waits[0][WAITS].load(Relaxed), 2);
        // Asked only on a give-up.
        let ok = Held { gave_up: false, ..h };
        s.record(true, &ok, || panic!("asked without a give-up"));
    }

    /// The live switch at 0 does nothing (the clock as before), and its
    /// registry entry starts there.
    #[test]
    fn level_0_is_the_default_and_waits_for_nothing() {
        assert_eq!(crate::perf::FRAME_THROTTLE.choices[0], "0");
        if level() == 0 {
            let began = Instant::now();
            frame_wait(true, 5);
            frame_wait(false, 5);
            assert!(began.elapsed() < Duration::from_millis(50));
            assert_eq!(STATS.waits[0][WAITS].load(Relaxed) + STATS.waits[1][WAITS].load(Relaxed), 0);
        }
    }

    struct Rng(u64);
    impl Rng {
        fn next(&mut self) -> u64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            self.0
        }
        fn below(&mut self, n: u64) -> u64 {
            self.next() % n.max(1)
        }
    }

    /// What one timeline found.
    #[derive(Default, Debug)]
    struct Found {
        waits: u64,
        gave_up: u64,
        /// Origin returns with flights or the present of the frame waited
        /// for still in the air.
        tail_in_air: u64,
    }

    /// One timeline: the title (origin with the gate, flip, present) on one
    /// thread, the line's thread `lag` presents behind (flights of the frame,
    /// the present, sometimes another queue's flight of the frame after its
    /// present), the card landing in order with random delays, stalled
    /// `stall` once if asked. At every return that did not give up: the
    /// frame's present and every flight of it recorded before its present
    /// have landed; for the origin, that frame is the previous token's.
    fn timeline(seed: u64, bound: Duration, stall: Option<Duration>) -> Found {
        timeline_for(seed, bound, stall, Want::Present, 1)
    }

    /// [`timeline`] with the origin waiting for `want` of the frame `back`
    /// tokens before: each flight writes title memory or not at random. For
    /// `Writers`, at every return that did not give up, every flight that
    /// writes title memory of that frame and older ones, recorded before
    /// their presents, has landed.
    fn timeline_for(seed: u64, bound: Duration, stall: Option<Duration>, want: Want, back: u64) -> Found {
        let mut rng = Rng(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1);
        let frames = 4 + rng.below(9);
        let lag = rng.below(4);
        let book = Arc::new(Book::new());
        let card = Arc::new(Fake::default());
        let pushed = Arc::new(AtomicU64::new(0));
        // Per frame, the mark its wait must cover (present and the flights
        // before it), set by the line's thread before the present is sent.
        let due = Arc::new(Mutex::new(vec![0u64; frames as usize + 2]));
        // Per frame, its last flight that writes title memory before its
        // present.
        let due_writer = Arc::new(Mutex::new(vec![0u64; frames as usize + 2]));
        let handled = Arc::new((Mutex::new(0u64), Condvar::new()));
        let (tx, rx) = std::sync::mpsc::channel::<u64>();
        let done = Arc::new(AtomicBool::new(false));
        let lane_seed = rng.next();
        let card_seed = rng.next();
        let stall_at = stall.map(|_| 1 + rng.below(frames * 3));
        let lane = {
            let (book, pushed, due, due_writer, handled) =
                (book.clone(), pushed.clone(), due.clone(), due_writer.clone(), handled.clone());
            std::thread::spawn(move || {
                let mut rng = Rng(lane_seed | 1);
                for f in rx {
                    let mut most = 0;
                    let mut writer = 0;
                    for _ in 0..rng.below(6) {
                        let m = pushed.fetch_add(1, Relaxed) + 1;
                        let writes = rng.below(2) == 0;
                        book.flight(f, m, writes);
                        most = m;
                        if writes {
                            writer = m;
                        }
                    }
                    let m = pushed.fetch_add(1, Relaxed) + 1;
                    due.lock().unwrap()[f as usize] = m.max(most);
                    due_writer.lock().unwrap()[f as usize] = writer;
                    book.sent(f, m);
                    if rng.below(4) == 0 {
                        // Another queue's flight of the frame, after its present.
                        let m = pushed.fetch_add(1, Relaxed) + 1;
                        book.flight(f, m, rng.below(2) == 0);
                    }
                    let (n, cv) = &*handled;
                    *n.lock().unwrap() += 1;
                    cv.notify_all();
                }
            })
        };
        let lander = {
            let (card, pushed, done) = (card.clone(), pushed.clone(), done.clone());
            std::thread::spawn(move || {
                let mut rng = Rng(card_seed | 1);
                let mut landed = 0;
                loop {
                    if landed < pushed.load(Relaxed) {
                        if rng.below(3) == 0 {
                            std::thread::sleep(Duration::from_micros(rng.below(300)));
                        }
                        landed += 1;
                        if Some(landed) == stall_at {
                            std::thread::sleep(stall.unwrap_or_default());
                        }
                        card.land_to(landed);
                    } else if done.load(Relaxed) {
                        break;
                    } else {
                        std::thread::sleep(Duration::from_micros(50));
                    }
                }
            })
        };
        let mut found = Found::default();
        let mut check = |h: Held, origin_token: Option<u64>| {
            found.waits += 1;
            if h.gave_up {
                found.gave_up += 1;
                return;
            }
            if h.how == How::Nothing {
                return;
            }
            if let Some(t) = origin_token {
                assert_eq!(h.frame, t - back, "seed {seed}: the origin's frame is the one {back} tokens before");
            }
            let due = if origin_token.is_some() && want == Want::Writers {
                due_writer.lock().unwrap()[..=h.frame as usize].iter().copied().max().unwrap_or(0)
            } else {
                due.lock().unwrap()[h.frame as usize]
            };
            assert!(h.mark >= due, "seed {seed}: frame {} waited for {} of {due}", h.frame, h.mark);
            assert!(card.landed() >= h.mark, "seed {seed}: returned before frame {} landed", h.frame);
            if origin_token.is_some() && (h.in_air > 0 || h.present_in_air) {
                found.tail_in_air += 1;
            }
        };
        for f in 1..=frames {
            check(origin_wait_for(&book, &*card, f, 1, Instant::now() + bound, want, back), Some(f));
            check(flip_wait(&book, &*card, Instant::now() + bound), None);
            book.called(f, f, 1, f);
            tx.send(f).unwrap();
            // The line holds the title at most `lag` presents ahead.
            let (n, cv) = &*handled;
            let mut n = n.lock().unwrap();
            while f - *n > lag {
                n = cv.wait(n).unwrap();
            }
        }
        drop(tx);
        lane.join().unwrap();
        done.store(true, Relaxed);
        lander.join().unwrap();
        found
    }

    /// 2,000 random timelines: no origin or flip wait returns before its
    /// frame landed, the origin's frame is always the previous token's, and
    /// nothing gives up unless the card stalled longer than the bound (then
    /// it is counted). Under a watchdog.
    #[test]
    fn random_timelines_never_return_early() {
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let mut waits = 0;
            let mut stalled_give_ups = 0;
            for seed in 1..=2_000u64 {
                let stalled = seed % 100 == 0;
                let f = if stalled {
                    timeline(seed, Duration::from_millis(15), Some(Duration::from_millis(80)))
                } else {
                    timeline(seed, MOST, None)
                };
                waits += f.waits;
                if stalled {
                    stalled_give_ups += f.gave_up;
                } else {
                    assert_eq!(f.gave_up, 0, "seed {seed}: gave up without a stall");
                }
            }
            tx.send((waits, stalled_give_ups)).unwrap();
        });
        let (waits, stalled_give_ups) = rx.recv_timeout(Duration::from_secs(120)).expect("watchdog: the timelines hung");
        assert!(waits >= 2_000 * 8, "{waits}");
        // A stall shows where a wait was under way across it: in some of
        // the 20 stalled timelines at least.
        assert!(stalled_give_ups >= 1, "a stall longer than the bound was never given up on");
        eprintln!("random timelines: {waits} waits, {stalled_give_ups} given up in the 20 stalled ones, 0 elsewhere");
    }

    /// A card that lands only when told to.
    fn frame_of(book: &Book, frame: u64, token: u64, kinds: &str, first: u64) -> u64 {
        // `kinds`: W (writes title memory), R (does not), then the present.
        book.called(frame, token, 7, token);
        let mut m = first;
        for k in kinds.chars() {
            book.flight(frame, m, k == 'W');
            m += 1;
        }
        book.sent(frame, m);
        m
    }

    /// `writer`: the origin returns once the previous frame's last flight
    /// that writes title memory has landed, with its read-only tail and its
    /// present still in the air.
    #[test]
    fn writer_returns_after_the_last_writer_and_before_the_read_only_tail() {
        let book = Book::new();
        let card = Arc::new(Fake::default());
        // Frame 1: W1 R2 W3 R4 R5, present 6.
        assert_eq!(frame_of(&book, 1, 1, "WRWRR", 1), 6);
        card.land_to(2);
        let c = card.clone();
        let lander = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(25));
            c.land_to(3);
        });
        let began = Instant::now();
        let h = origin_wait_for(&book, &*card, 2, 9, soon(2_000), Want::Writers, 1);
        lander.join().unwrap();
        assert_eq!((h.how, h.frame, h.mark, h.gave_up), (How::Token, 1, 3, false));
        assert!(began.elapsed() >= Duration::from_millis(20), "waited for the second writer");
        assert_eq!(card.landed(), 3, "R4 R5 and the present not waited for");
        assert_eq!((h.flights, h.writers, h.in_air, h.present_in_air), (5, 2, 2, true));
        // The gate on the same book waits for all of it.
        let gate = origin_wait(&book, &*card, 2, 9, soon(30));
        assert!(gate.gave_up && gate.mark == 6);
    }

    /// `writer`: an older frame's writer still in the air is waited for
    /// (landings go in line order); a frame without writers waits only for
    /// its present to be handed to the card.
    #[test]
    fn writer_covers_older_frames_writers_and_needs_no_landing_without_writers() {
        let book = Book::new();
        let card = Fake::default();
        // Frame 1: W1, present 2. Frame 2: R3 R4, present 5.
        frame_of(&book, 1, 1, "W", 1);
        frame_of(&book, 2, 2, "RR", 3);
        let h = origin_wait_for(&book, &card, 3, 9, soon(30), Want::Writers, 1);
        assert_eq!((h.frame, h.mark, h.gave_up), (2, 1, true), "frame 1's writer not landed");
        card.land_to(1);
        let h = origin_wait_for(&book, &card, 3, 9, soon(2_000), Want::Writers, 1);
        assert_eq!((h.frame, h.mark, h.gave_up, h.writers, h.in_air, h.present_in_air), (2, 1, false, 0, 2, true));
        // No writer anywhere: nothing to land.
        let book = Book::new();
        let card = Fake::default();
        frame_of(&book, 1, 1, "RRR", 1);
        let began = Instant::now();
        let h = origin_wait_for(&book, &card, 2, 9, soon(2_000), Want::Writers, 1);
        assert_eq!((h.mark, h.gave_up), (0, false));
        assert!(began.elapsed() < Duration::from_millis(100));
    }

    /// `writer` (A4): the previous frame's present not handed to the card
    /// yet: its writers may still be coming, so the wait waits for it first.
    #[test]
    fn writer_waits_for_the_present_to_be_handed_to_the_card_first() {
        let book = Arc::new(Book::new());
        let card = Arc::new(Fake::default());
        frame_of(&book, 1, 1, "W", 1);
        book.called(2, 2, 7, 2);
        card.land_to(2);
        let (b, c) = (book.clone(), card.clone());
        let lane = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(15));
            b.flight(2, 3, false);
            b.flight(2, 4, true);
            b.flight(2, 5, false);
            b.sent(2, 6);
            std::thread::sleep(Duration::from_millis(15));
            c.land_to(4);
        });
        let h = origin_wait_for(&book, &*card, 3, 1, soon(2_000), Want::Writers, 1);
        lane.join().unwrap();
        assert_eq!((h.frame, h.mark, h.gave_up), (2, 4, false));
        assert!(card.landed() >= 4);
    }

    /// `writer_n`: the origin handing out token T waits for frame T-2's
    /// writers, not T-1's.
    #[test]
    fn writer_n_waits_for_the_frame_before_the_previous() {
        let book = Book::new();
        let card = Fake::default();
        // Frame 1: W1 present 2; frame 2: W3 present 4; frame 3: W5 present 6.
        for f in 1..=3u64 {
            frame_of(&book, f, f, "W", f * 2 - 1);
        }
        card.land_to(3);
        let h = origin_wait_for(&book, &card, 4, 9, soon(2_000), Want::Writers, 2);
        assert_eq!((h.how, h.frame, h.mark, h.gave_up), (How::Token, 2, 3, false));
        // `writer` on the same book needs frame 3's writer.
        let h = origin_wait_for(&book, &card, 4, 9, soon(30), Want::Writers, 1);
        assert_eq!((h.frame, h.mark, h.gave_up), (3, 5, true));
        // Token 2 with `writer_n`: nothing before frame 1.
        assert_eq!(origin_wait_for(&book, &card, 2, 9, soon(30), Want::Writers, 2).how, How::Nothing);
        // On the presenting thread with the token not found: the newest
        // present less one.
        let book = Book::new();
        book.called(1, 0, 7, 0);
        book.sent(1, 1);
        book.called(2, 0, 7, 0);
        book.sent(2, 2);
        let h = origin_wait_for(&book, &card, 9, 7, soon(2_000), Want::Writers, 2);
        assert_eq!((h.how, h.frame), (How::Newest, 1));
    }

    /// 2,000 random timelines with `writer` and 1,000 with `writer_n`: no
    /// origin returns before the writers of its frame (and older frames)
    /// landed, its frame is always the one 1 (2) tokens before, nothing gives
    /// up unless the card stalled, and some returns came before the frame's
    /// read-only flights or present had landed. Under a watchdog.
    #[test]
    fn random_writer_timelines_never_return_before_the_writers_landed() {
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let mut out = [(0u64, 0u64, 0u64); 2];
            for (i, (back, runs)) in [(1u64, 2_000u64), (2, 1_000)].into_iter().enumerate() {
                for seed in 1..=runs {
                    let stalled = seed % 100 == 0;
                    let f = if stalled {
                        timeline_for(seed, Duration::from_millis(15), Some(Duration::from_millis(80)), Want::Writers, back)
                    } else {
                        timeline_for(seed, MOST, None, Want::Writers, back)
                    };
                    out[i].0 += f.waits;
                    out[i].2 += f.tail_in_air;
                    if stalled {
                        out[i].1 += f.gave_up;
                    } else {
                        assert_eq!(f.gave_up, 0, "seed {seed} back {back}: gave up without a stall");
                    }
                }
            }
            tx.send(out).unwrap();
        });
        let out = rx.recv_timeout(Duration::from_secs(180)).expect("watchdog: the timelines hung");
        for (i, (waits, stalled, tail)) in out.iter().enumerate() {
            assert!(*waits >= 1_000 * 8, "{waits}");
            assert!(*tail > 0, "back {}: never returned with the frame's read-only tail in the air", i + 1);
            eprintln!("random writer timelines (back {}): {waits} waits, {stalled} given up in stalled ones, {tail} origin returns with the frame's read-only tail in the air", i + 1);
        }
        assert!(out[0].1 >= 1, "a stall longer than the bound was never given up on");
    }

    /// Writer flights are counted by kind; one whose only title write is
    /// a bottom-of-pipe write apart.
    #[test]
    fn writer_kinds_are_counted() {
        let before: Vec<u64> = KINDS.iter().map(|k| k.load(Relaxed)).collect();
        writer_kinds(0);
        writer_kinds(WRITES_BACK | WRITES_BOTTOM);
        writer_kinds(WRITES_BOTTOM);
        writer_kinds(WRITES_READ_BACK | WRITES_CARD_COPY);
        let d: Vec<u64> = KINDS.iter().zip(before).map(|(k, b)| k.load(Relaxed) - b).collect();
        assert_eq!(d, [4, 3, 1, 1, 1, 2, 1]);
    }

    /// The live switch's choices, in the mod menu too.
    #[test]
    fn the_writer_levels_are_registered() {
        assert_eq!(crate::perf::FRAME_THROTTLE_CHOICES, ["0", "flip", "gate", "writer", "writer_n"]);
        assert!(crate::host::modmenu::SWITCHES.iter().any(|s| s.name == "frame_throttle"
            && s.var == "VICTORY_FRAME_THROTTLE"
            && s.choices == crate::perf::FRAME_THROTTLE_CHOICES));
    }

    // ---- `VICTORY_PACE_COUNT` (throttle/count.rs): count only. ----

    /// The tests that use the process-global count (the hooks) one at a time.
    static GLOBAL_COUNT: Mutex<()> = Mutex::new(());

    fn ret(ok: bool, token: u64) -> count::Return {
        count::Return { ok, handed: true, flag_token: true, timeout_ms: 0, token }
    }

    /// One turn of a title that polls the origin (time-out 0, token on
    /// time-out) and presents with that token (frame == token); the lane
    /// records the present.
    fn poll_turn(c: &count::Count, book: &Book, card: &Fake, next: u64, ok: bool, at: Instant) {
        let s = c.origin_begin(book, card, next, at);
        c.origin_done(book, s, ret(ok, next), card.try_landed());
        book.called(next, next, 7, next);
        book.sent(next, next * 10);
        c.present(book, card, next, at);
    }

    /// A card whose line lock is always held: any blocking read is a bug.
    struct Busy;

    impl Card for Busy {
        fn landed(&self) -> u64 {
            panic!("the count blocked on the card's line lock");
        }

        fn try_landed(&self) -> Option<u64> {
            None
        }

        fn wait_landed(&self, _: u64, _: Instant) -> bool {
            panic!("the count waited");
        }
    }

    /// GX-A21/A23: a card that is behind (nothing landed, P = 3) makes the
    /// polling title's origin return S_FALSE with a token and its present
    /// carry an early token; both are counted, and the would-hold time of
    /// each early present is closed once its frame T-P has landed. A counter
    /// that does nothing fails every assertion here.
    #[test]
    fn pace_count_sees_an_early_token() {
        let (book, card, c) = (Book::new(), Fake::default(), count::Count::new());
        c.period_asked(3);
        let t0 = Instant::now();
        for f in 1..=5u64 {
            poll_turn(&c, &book, &card, f, false, t0 + Duration::from_millis(f));
        }
        let (s, open, p, asked) = c.take();
        assert!(s.false_token > 0, "S_FALSE with a token not counted");
        assert_eq!((s.origins, s.false_token, s.ok, s.to_poll, s.flag_token), (5, 5, 0, 5, 5));
        // Tokens 1..=3 have no frame T-P yet; 4 and 5 are early.
        assert_eq!((s.handed, s.early, s.early_false, s.early_ok), (5, 2, 2, 0));
        assert!(s.early_presents > 0, "early presents not counted");
        assert_eq!((s.presents, s.early_presents, open, p, asked), (5, 2, 2, 3, true));
        // Token 4 waits for frame 1 (mark 10), token 5 for frame 2 (mark 20).
        card.land_to(10);
        c.resolve(&book, &card, t0 + Duration::from_millis(40));
        let (s, open, ..) = c.take();
        assert_eq!((s.resolved, s.hold_us_sum, open), (1, 36_000, 1), "token 4 presented at +4 ms, frame 1 seen landed at +40");
        card.land_to(20);
        c.resolve(&book, &card, t0 + Duration::from_millis(50));
        let (s, open, ..) = c.take();
        assert_eq!((s.resolved, s.hold_us_sum, s.hold_us_max, open), (1, 45_000, 45_000, 0));
    }

    /// Exact run-ahead depth on a hand-built timeline (P = 3): newest token
    /// out (next - 1) minus the newest present landed, at each origin.
    #[test]
    fn pace_count_depth_matches_a_known_timeline() {
        let (book, card, c) = (Book::new(), Fake::default(), count::Count::new());
        c.period_asked(3);
        let t0 = Instant::now();
        for next in 1..=3u64 {
            poll_turn(&c, &book, &card, next, true, t0);
        }
        card.land_to(10);
        for next in 4..=5u64 {
            poll_turn(&c, &book, &card, next, true, t0);
        }
        card.land_to(40);
        poll_turn(&c, &book, &card, 6, true, t0);
        let (s, ..) = c.take();
        // Depths 0, 1, 2 | frame 1 landed: 2, 3 | frames 1-4 landed: 1.
        assert_eq!((s.depth_sum, s.depth_max, s.depth_hist), (9, 3, [1, 2, 2, 1, 0]));
        // Presents not landed at each origin: 0, 1, 2, 2, 3, 1.
        assert_eq!((s.behind_sum, s.behind_max), (9, 3));
        // Only token 5 went out with frame 2 (T-P) not landed.
        assert_eq!((s.early, s.early_ok, s.ok), (1, 1, 6));
        // The CP-A2 window: frame 1's direct runs, in the air when token 4 went out.
        let c = count::Count::new();
        c.period_asked(3);
        c.l0_flight(1, 10, 4);
        c.l0_flight(2, 20, 2);
        let done = |c: &count::Count, t: u64, landed: u64| {
            c.origin_done(&book, count::Sample::default(), ret(true, t), Some(landed));
        };
        done(&c, 3, 0);
        assert_eq!(c.take().0.l0_hazard_runs, 0, "token 3 is not for a frame >= 1 + 3");
        done(&c, 4, 0);
        let s = c.take().0;
        assert_eq!((s.l0_hazard_runs, s.l0_hazard_flights), (4, 1));
        done(&c, 5, 20);
        assert_eq!(c.take().0.l0_hazard_runs, 0, "frame 2 had landed when token 5 went out");
    }

    /// P0-1: the book's frames are the title's PRESENT count, the origin's
    /// tokens its token count; a present carrying no origin token (overlay,
    /// loading) must not shift depth or early by one. With frame == token
    /// arithmetic the numbers below come out one lower (depth) and not early.
    #[test]
    fn pace_count_unmatched_present_does_not_shift() {
        let (book, card, c) = (Book::new(), Fake::default(), count::Count::new());
        c.period_asked(2);
        // (frame, token): frames 1 and 4 carry no origin token.
        for (frame, token) in [(1u64, 0u64), (2, 1), (3, 2), (4, 0), (5, 3)] {
            book.called(frame, token, 7, 3);
            book.sent(frame, frame * 10);
        }
        assert_eq!(book.unmatched.load(Relaxed), 2);
        let t0 = Instant::now();
        // Frames 1 and 2 landed: the newest token landed is 1; token 2 (frame 3) is not.
        card.land_to(20);
        let sm = c.origin_begin(&book, &card, 4, t0);
        assert_eq!((sm.target, sm.early), (2, true), "token 4 needs token 2's frame (3), which has not landed");
        // Frames 1-3 landed: newest token landed 2.
        card.land_to(30);
        let sm = c.origin_begin(&book, &card, 4, t0);
        assert_eq!((sm.target, sm.early), (2, false));
        // Everything landed: newest token landed 3.
        card.land_to(50);
        let _ = c.origin_begin(&book, &card, 4, t0);
        let (s, ..) = c.take();
        assert_eq!((s.depth_sum, s.depth_max, s.depth_hist), (2 + 1, 2, [1, 1, 1, 0, 0]));
        // The line says so, and says what it skips.
        let line = count::text(&s, 0, 2, true, 1.0, 2, true);
        assert!(line.contains("presents with no origin token 2") && line.contains("numbers invalid if > 0"), "{line}");
    }

    /// P1-1: the count never takes the card's blocking lock: a card that is
    /// busy is skipped and the skip counted (the title's thread never waits).
    #[test]
    fn pace_count_never_blocks_on_a_busy_card() {
        let (book, c) = (Book::new(), count::Count::new());
        let t0 = Instant::now();
        let sm = c.origin_begin(&book, &Busy, 4, t0);
        c.origin_done(&book, sm, ret(true, 4), None);
        c.present(&book, &Busy, 4, t0);
        c.resolve(&book, &Busy, t0);
        let s = c.take().0;
        assert_eq!((s.origins, s.handed, s.presents, s.looks_skipped), (1, 1, 1, 4));
        assert_eq!(s.depth_hist, [0; 5], "a skipped look makes no depth");
    }

    /// P1-2: without the relay the card reads as all-landed; the line says
    /// it is blind instead of printing zeros as a measurement.
    #[test]
    fn pace_count_line_says_blind_without_relay() {
        let s = count::Snapshot::default();
        assert!(count::text(&s, 0, 3, false, 1.0, 0, false).contains("blind: no relay"));
        let seen = count::text(&s, 0, 3, false, 1.0, 0, true);
        assert!(!seen.contains("blind: no relay") && seen.contains("relay true"), "{seen}");
        assert!(seen.contains("sampled at the BEGIN") && seen.contains("OUR clock's time-out") && seen.contains("upper bound of direct"));
    }

    /// P1-4: the L0 list is capped in frames, not flights: many flights of
    /// one frame stay one entry with their runs summed, and a drop is counted.
    #[test]
    fn pace_count_l0_cap_is_in_frames_and_counted() {
        let (book, card, c) = (Book::new(), Fake::default(), count::Count::new());
        c.period_asked(3);
        book.called(5, 5, 7, 5);
        book.sent(5, 50);
        for m in 0..100u64 {
            c.l0_flight(5, 100 + m, 1);
        }
        c.origin_done(&book, count::Sample::default(), ret(true, 8), Some(card.landed()));
        let s = c.take().0;
        assert_eq!((s.l0_runs, s.l0_hazard_runs, s.l0_hazard_flights, s.l0_dropped), (100, 100, 1, 0));
        // 70 frames with no present yet: the cap (64) drops 6, counted.
        for f in 1..=70u64 {
            c.l0_flight(1000 + f, 1, 1);
        }
        assert_eq!(c.take().0.l0_dropped, 6);
        // An open early present dropped by its cap is counted as well (review Q2).
        let t0 = Instant::now();
        for t in 1..=100u64 {
            c.origin_done(&book, count::Sample { target: 1000, early: true }, ret(false, t), Some(0));
            c.present(&book, &card, t, t0);
        }
        let (s, open, ..) = c.take();
        assert_eq!((s.dropped_open, open), (36, 64));
    }

    /// P1-3: direct runs laid out by a submission that never flew are not
    /// the next flight's: the next submit entry drops them and counts them;
    /// both flight sites call `l0_flight`.
    #[test]
    fn pace_count_unflown_runs_are_not_the_next_flights() {
        let _g = GLOBAL_COUNT.lock().unwrap_or_else(|e| e.into_inner());
        count::IN_TEST.set(Some(true));
        let _ = count::global().take();
        count::l0_laid_out(3); // a submission that returned before its flight
        count::l0_reset(); // the next submit's entry
        count::l0_laid_out(2);
        count::l0_flight(9, 90); // its flight: only its own 2 runs
        count::IN_TEST.set(None);
        let s = count::global().take().0;
        assert_eq!((s.l0_unflown, s.l0_runs), (3, 2));
        count::global().take();
    }

    /// The hooks are wired: a title's origin wait (`frame_wait` then
    /// `frame::wait`) and present (`called`, `sent`) move the count when it
    /// is on. An unwired hook leaves these at zero.
    #[test]
    fn pace_count_hooks_are_wired() {
        let _g = GLOBAL_COUNT.lock().unwrap_or_else(|e| e.into_inner());
        count::IN_TEST.set(Some(true));
        let _ = count::global().take();
        let null = std::ptr::null();
        let mut token = 0u64;
        // Origin, time-out 0, token on time-out (flags 2): handed either way.
        let _ = crate::frame::wait(null, 0, 0, std::ptr::null(), 2, &mut token);
        assert!(token > 0, "the origin handed no token");
        called(1, token);
        sent(1, 5);
        count::IN_TEST.set(None);
        let (s, ..) = count::global().take();
        assert_eq!((s.origins, s.handed, s.presents, s.to_poll, s.flag_token), (1, 1, 1, 1, 1), "a hook is unwired: {s:?}");
        count::global().take();
    }

    /// Off (the default): the hooks touch no state of the count, the book is
    /// only read by the count, and the frame wait hands tokens as before.
    #[test]
    fn pace_count_off_changes_nothing() {
        let _g = GLOBAL_COUNT.lock().unwrap_or_else(|e| e.into_inner());
        count::IN_TEST.set(Some(false));
        frame_wait(true, 5);
        frame_wait(false, 5);
        count::begin(7);
        count::done(false, true, true, 0, 7);
        count::asked(3);
        count::present(7);
        count::looked();
        count::l0_laid_out(4);
        count::l0_reset();
        count::l0_flight(1, 2);
        called(1, 1);
        sent(1, 5);
        flight(1, 6, true);
        line(1.0);
        let null = std::ptr::null();
        let (mut a, mut b) = (0u64, 0u64);
        let _ = crate::frame::wait(null, 0, 0, std::ptr::null(), 2, &mut a);
        let _ = crate::frame::wait(null, 0, 0, std::ptr::null(), 2, &mut b);
        // (The token counter is process-global: other tests may advance it too.)
        assert!(b > a, "tokens count frames as before");
        assert!(count::global().untouched(), "off: the count's state was touched");
        count::IN_TEST.set(None);
        // Counting only reads the book and the card.
        let (book, card, c) = (Book::new(), Fake::default(), count::Count::new());
        let t0 = Instant::now();
        poll_turn(&c, &book, &card, 1, false, t0);
        poll_turn(&c, &book, &card, 2, false, t0);
        let st = book.lock();
        assert_eq!((st.presents.len(), st.passed, st.flights.len()), (2, 0, 0));
        drop(st);
        assert_eq!((book.late.load(Relaxed), book.unmatched.load(Relaxed), card.landed()), (0, 0, 0));
    }
}
