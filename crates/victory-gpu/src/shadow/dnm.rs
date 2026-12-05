//! DIRECT-NO-MIRROR-1 (PRIVATE research, `VICTORY_DIRECT_NO_MIRROR`; off/unset
//! = today, byte for byte: no look, no count, no line).
//!
//! A copy in the card's memory keeps a CPU side (the "mirror", `Shadow::data`,
//! the mapped staging of its card buffer). Today a dirty range goes title ->
//! mirror at the refresh, then mirror -> upload memory at the send, then
//! upload -> card on the GPU; a run admitted to the direct path skips only the
//! second CPU copy. With the switch on, a refresh of a plain-copy card copy
//! does NOT copy title -> mirror: it notes the range here as STALE (the mirror
//! bytes there are undefined) and pushes it to the card's dirty list as the
//! copy would. The send then reads each stale piece from title memory: a run
//! admitted direct is read by the GPU (no CPU copy at all), any other run goes
//! title -> upload in ONE CPU copy (`copy_mapped`, the refresh's own read).
//!
//! Invariant (each byte `b` of a card copy): either `b` is not stale and the
//! mirror holds what the card side was sent, or `b` is stale and the card
//! side was (or will be, the range being dirty) sent title bytes read after
//! the write-watch ask that cleared `b`'s record. The dirty record is never
//! lost: the stale mark and the card's dirty push are made in the call that
//! consumed the record, before either is visible to a send. Every reader of
//! mirror bytes calls [`Stale::materialize`] first and refreshes the mirror from
//! title memory (`fill`), re-sending it where the reader needs mirror ==
//! card (a diff, an echo compare, a declared shader write's baseline).
//!
//! Contract notes (docs/contracts): CP-A2 (read moment): the CPU path's read
//! of title memory moves from the refresh to the send, still before the
//! submission's lists run; a direct run reads at GPU time as before. WT-A1:
//! no new wait on a title thread (no protection, no lease, no fence).
//! MEM-A10/A11: no protection call is added. LD-A1: a declared shader write's
//! baseline is the mirror filled at the declaration and sent from it, so the
//! landing compares against exactly what the card held. SILENT: the console
//! has no mirror; nothing title-visible changes but the read moment above.

use std::sync::Mutex;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};

victory_core::launch_var!("VICTORY_DIRECT_NO_MIRROR", "", "DIRECT-NO-MIRROR-1 (research): 1 = a refresh of a plain-copy card copy does not copy title memory into its CPU-side mirror; the range is marked stale and the send reads it from title memory (GPU-direct runs: no CPU copy; other runs: title -> upload, one CPU copy instead of two). Readers of mirror bytes refresh it first. poison = the same plus a check: skipped mirror bytes are overwritten with a pattern, and a send of mirror bytes that carries it is counted (must stay 0). Off by VICTORY_SEND_OWN=0 or VICTORY_UPCOPY_CHECK=1. Unset/0 = off");

/// The pattern poison mode writes over a skipped range of the mirror.
pub(crate) const POISON: u8 = 0xdb;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Mode {
    Off,
    On,
    Poison,
}

pub(crate) fn parse(value: Option<&str>, own_off: bool, upcheck: bool) -> Mode {
    let mode = match value.map(str::trim) {
        Some("1") => Mode::On,
        Some("poison") => Mode::Poison,
        _ => Mode::Off,
    };
    if own_off || upcheck { Mode::Off } else { mode }
}

#[cfg(test)]
thread_local! {
    static TEST_MODE: std::cell::Cell<Option<Mode>> = const { std::cell::Cell::new(None) };
}

#[cfg(test)]
pub(crate) fn set_test_mode(mode: Option<Mode>) {
    TEST_MODE.with(|m| m.set(mode));
}

pub(crate) fn mode() -> Mode {
    #[cfg(test)]
    if let Some(mode) = TEST_MODE.with(|m| m.get()) {
        return mode;
    }
    static MODE: OnceLock<Mode> = OnceLock::new();
    *MODE.get_or_init(|| {
        let env = |name: &str| std::env::var(name).ok();
        parse(
            env("VICTORY_DIRECT_NO_MIRROR").as_deref(),
            env("VICTORY_SEND_OWN").is_some_and(|v| v.trim() == "0"),
            env("VICTORY_UPCOPY_CHECK").is_some_and(|v| v.trim() == "1"),
        )
    })
}

pub(crate) fn on() -> bool {
    mode() != Mode::Off
}

/// Ranges of a mirror whose bytes are undefined (offsets in the copy),
/// sorted, disjoint and not touching.
#[derive(Default)]
pub(crate) struct Stale {
    any: AtomicBool,
    ranges: Mutex<Vec<(usize, usize)>>,
}

impl Stale {
    pub(crate) fn any(&self) -> bool {
        self.any.load(std::sync::atomic::Ordering::Acquire)
    }

    /// `[from, to)` is stale (joined with what touches it).
    pub(crate) fn add(&self, from: usize, to: usize) {
        if from >= to {
            return;
        }
        let mut ranges = self.ranges.lock().unwrap_or_else(|e| e.into_inner());
        add_range(&mut ranges, from, to);
        self.any.store(true, std::sync::atomic::Ordering::Release);
    }

    /// The mirror got defined bytes over `[from, to)`: no longer stale.
    pub(crate) fn clear(&self, from: usize, to: usize) {
        if !self.any() || from >= to {
            return;
        }
        let mut ranges = self.ranges.lock().unwrap_or_else(|e| e.into_inner());
        take_range(&mut ranges, from, to);
        self.any.store(!ranges.is_empty(), std::sync::atomic::Ordering::Release);
    }

    /// Defines the stale bytes and then publishes them as fresh. A sender
    /// splitting the same range waits until the mirror bytes are ready.
    pub(crate) fn materialize(&self, from: usize, to: usize, mut fill: impl FnMut(usize, usize)) {
        if !self.any() || from >= to {
            return;
        }
        let mut ranges = self.ranges.lock().unwrap_or_else(|e| e.into_inner());
        let first = ranges.partition_point(|r| r.1 <= from);
        for &(a, b) in ranges[first..].iter().take_while(|r| r.0 < to) {
            fill(a.max(from), b.min(to));
        }
        take_range(&mut ranges, from, to);
        self.any.store(!ranges.is_empty(), std::sync::atomic::Ordering::Release);
    }

    /// `[from, to)` cut at the stale edges: (from, to, stale), in order.
    /// Nothing is taken.
    pub(crate) fn split(&self, from: usize, to: usize) -> Vec<(usize, usize, bool)> {
        if !self.any() || from >= to {
            return vec![(from, to, false)];
        }
        let ranges = self.ranges.lock().unwrap_or_else(|e| e.into_inner());
        split_range(&ranges, from, to)
    }

    pub(crate) fn overlaps(&self, from: usize, to: usize) -> bool {
        self.any() && {
            let ranges = self.ranges.lock().unwrap_or_else(|e| e.into_inner());
            let i = ranges.partition_point(|r| r.1 <= from);
            ranges.get(i).is_some_and(|r| r.0 < to)
        }
    }

    #[cfg(test)]
    pub(crate) fn snapshot(&self) -> Vec<(usize, usize)> {
        self.ranges.lock().unwrap().clone()
    }
}

fn add_range(ranges: &mut Vec<(usize, usize)>, from: usize, to: usize) {
    // First range that ends at or after `from` (touching joins).
    let i = ranges.partition_point(|r| r.1 < from);
    let (mut lo, mut hi) = (from, to);
    let mut j = i;
    while j < ranges.len() && ranges[j].0 <= hi {
        lo = lo.min(ranges[j].0);
        hi = hi.max(ranges[j].1);
        j += 1;
    }
    ranges.splice(i..j, std::iter::once((lo, hi)));
}

fn take_range(ranges: &mut Vec<(usize, usize)>, from: usize, to: usize) -> Vec<(usize, usize)> {
    let i = ranges.partition_point(|r| r.1 <= from);
    let mut taken = Vec::new();
    let mut keep = Vec::new();
    let mut j = i;
    while j < ranges.len() && ranges[j].0 < to {
        let (a, b) = ranges[j];
        taken.push((a.max(from), b.min(to)));
        if a < from {
            keep.push((a, from));
        }
        if b > to {
            keep.push((to, b));
        }
        j += 1;
    }
    ranges.splice(i..j, keep);
    taken
}

fn split_range(ranges: &[(usize, usize)], from: usize, to: usize) -> Vec<(usize, usize, bool)> {
    let mut out = Vec::new();
    let mut at = from;
    let i = ranges.partition_point(|r| r.1 <= from);
    for &(a, b) in ranges[i..].iter().take_while(|r| r.0 < to) {
        let (a, b) = (a.max(from), b.min(to));
        if a > at {
            out.push((at, a, false));
        }
        out.push((a, b, true));
        at = b;
    }
    if at < to {
        out.push((at, to, false));
    }
    out
}

/// Counters, swapped by [`say`].
pub(crate) mod stat {
    /// Refresh calls that looked (the observer: 0 with the switch on = the
    /// skip site was never reached).
    pub(crate) const LOOKED: usize = 0;
    /// Title -> mirror copies not made: bytes, runs.
    pub(crate) const SKIPPED: usize = 1;
    pub(crate) const SKIPPED_RUNS: usize = 2;
    /// Sent title -> upload (one CPU copy): bytes, runs.
    pub(crate) const SENT_TITLE: usize = 3;
    pub(crate) const SENT_TITLE_RUNS: usize = 4;
    /// Stale bytes of runs the GPU read straight from title memory.
    pub(crate) const DIRECT: usize = 5;
    /// Mirror refreshed later on demand, bytes by consumer.
    pub(crate) const FILL_DECLARE: usize = 6;
    pub(crate) const FILL_PAIRS: usize = 7;
    pub(crate) const FILL_TAKE: usize = 8;
    pub(crate) const FILL_NO_OWN: usize = 9;
    pub(crate) const FILL_OTHER: usize = 10;
    /// A landing met stale mirror bytes (must stay 0): the card's bytes were
    /// adopted as the baseline there, the title's bytes kept.
    pub(crate) const LANDING_STALE: usize = 11;
    /// Refresh copies kept (eligible copy, but the skip was refused), bytes by reason.
    pub(crate) const KEPT_DIFF: usize = 12;
    pub(crate) const KEPT_LAZY: usize = 13;
    pub(crate) const KEPT_EPOCH: usize = 14;
    pub(crate) const KEPT_NOT_CARD: usize = 15;
    /// Poison: bytes poisoned; poison seen by a fill (the observer works);
    /// mirror-sourced sends that carried poison (must stay 0).
    pub(crate) const POISONED: usize = 16;
    pub(crate) const POISON_SEEN: usize = 17;
    pub(crate) const POISON_SENT: usize = 18;
    /// Mirror-sourced send bytes looked at for poison.
    pub(crate) const POISON_LOOKED: usize = 19;
    /// Readers that could not tell (title-wrote test, replan count) on stale bytes.
    pub(crate) const UNTOLD: usize = 20;
    /// Refresh bytes whose landing piece still has a declared GPU writer.
    pub(crate) const KEPT_WRITER: usize = 21;
    pub(crate) const KEPT_TWIN: usize = 22;
    /// Direct section runs bounced to a CPU upload when their lease failed.
    pub(crate) const LEASE_FALLBACK: usize = 23;
    /// Judged section canaries for actual direct sends with stale mirrors.
    pub(crate) const DIRECT_JUDGED: usize = 24;
    pub(crate) const DIRECT_MISMATCH: usize = 25;
    /// Runs (calls) behind the `KEPT_*` bytes, in [`KEPT`]'s order.
    pub(crate) const KEPT_DIFF_RUNS: usize = 26;
    pub(crate) const KEPT_LAZY_RUNS: usize = 27;
    pub(crate) const KEPT_EPOCH_RUNS: usize = 28;
    pub(crate) const KEPT_NOT_CARD_RUNS: usize = 29;
    pub(crate) const KEPT_WRITER_RUNS: usize = 30;
    pub(crate) const KEPT_TWIN_RUNS: usize = 31;
    /// Poison's positive control at the send: stale pieces holding a whole
    /// page head looked at in the mirror, and those whose head carried the
    /// pattern (poison mode writes it at every page head of a skipped range,
    /// so both are equal while the observer works).
    pub(crate) const POISON_STALE_LOOKED: usize = 32;
    pub(crate) const POISON_STALE_SEEN: usize = 33;
    pub(crate) const COUNT: usize = 34;

    /// (bytes, runs) slots of each reason a skip was refused, in the order
    /// the count line names them.
    pub(crate) const KEPT: [(usize, usize); 6] = [
        (KEPT_DIFF, KEPT_DIFF_RUNS),
        (KEPT_LAZY, KEPT_LAZY_RUNS),
        (KEPT_EPOCH, KEPT_EPOCH_RUNS),
        (KEPT_NOT_CARD, KEPT_NOT_CARD_RUNS),
        (KEPT_WRITER, KEPT_WRITER_RUNS),
        (KEPT_TWIN, KEPT_TWIN_RUNS),
    ];
}

/// A skip refused for reason `bytes` (a `stat::KEPT_*` bytes slot): `n`
/// bytes in one run.
pub(crate) fn kept(bytes: usize, n: u64) {
    add(bytes, n);
    if let Some(&(_, runs)) = stat::KEPT.iter().find(|k| k.0 == bytes) {
        add(runs, 1);
    }
}

/// Poison mode: the pattern written at each 4 KiB page head (16 bytes, at
/// offsets in the copy that are multiples of 4096) inside `[from, to)` of
/// the mirror at `data`. Only the heads: [`carries_poison`] looks only
/// there, and 16 bytes a page cost a 256th of the copy they stand for, so
/// the check can stay armed in a timed run. Returns the bytes written.
///
/// # Safety
/// `data + [from, to)` is inside the mirror's mapping.
pub(crate) unsafe fn poison_heads(data: *mut u8, from: usize, to: usize) -> u64 {
    const HEAD: usize = 16;
    let mut at = from.next_multiple_of(4096);
    let mut n = 0u64;
    while at + HEAD <= to {
        // SAFETY: inside the caller's range.
        unsafe { std::ptr::write_bytes(data.add(at), POISON, HEAD) };
        n += HEAD as u64;
        at += 4096;
    }
    n
}

/// Whether `[from, to)` (offsets in the copy) holds a whole page head.
pub(crate) fn holds_head(from: usize, to: usize) -> bool {
    from.next_multiple_of(4096) + 16 <= to
}

pub(crate) static STATS: [AtomicU64; stat::COUNT] = [const { AtomicU64::new(0) }; stat::COUNT];

pub(crate) fn add(i: usize, n: u64) {
    STATS[i].fetch_add(n, Relaxed);
}

/// Why a reader refreshed the mirror on demand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Why {
    /// A declared shader write: the landing's baseline (re-sent).
    Declare,
    /// A send's pair words read from the mirror.
    Pairs,
    /// A refresh that diffs or compares against the mirror (re-sent).
    Take,
    /// The card copy sent by the GPU from the staging (no own upload).
    NoOwn,
    Other,
}

impl Why {
    pub(crate) fn slot(self) -> usize {
        match self {
            Why::Declare => stat::FILL_DECLARE,
            Why::Pairs => stat::FILL_PAIRS,
            Why::Take => stat::FILL_TAKE,
            Why::NoOwn => stat::FILL_NO_OWN,
            Why::Other => stat::FILL_OTHER,
        }
    }
}

/// Whether `bytes` (a mirror-sourced send) carries the poison pattern at the
/// head of any 4 KiB page in it (`at`: its offset in the copy). Pure.
pub(crate) fn carries_poison(at: usize, bytes: &[u8]) -> bool {
    const HEAD: usize = 16;
    let mut i = 0usize;
    // The first page head at or after `at`.
    let first = (4096 - at % 4096) % 4096;
    i += first;
    while i + HEAD <= bytes.len() {
        if bytes[i..i + HEAD].iter().all(|&b| b == POISON) {
            return true;
        }
        i += 4096;
    }
    false
}

/// The poison check's verdict from its positive control: of the stale pieces
/// sent (with a whole page head), `looked`, those whose mirror head held the
/// pattern, `seen`. Zero looked is no observation, never a pass. Pure.
pub(crate) fn control(looked: u64, seen: u64) -> &'static str {
    if looked == 0 {
        "NOT EXERCISED (no stale piece with a page head was sent: no observation)"
    } else if seen == looked {
        "PASS (every stale piece sent held the pattern in the mirror: the observer is armed)"
    } else {
        "BROKEN (a stale piece's mirror lost the pattern without being defined, or poison is not written)"
    }
}

/// Poison mode, at the send of a stale piece `[from, to)` (offsets in the
/// copy) out of title memory: whether the mirror at `data` holds the pattern
/// at the piece's first page head (the positive control). Off / on: nothing.
pub(crate) fn note_stale_sent(data: *const u8, from: usize, to: usize) {
    if mode() != Mode::Poison || !holds_head(from, to) {
        return;
    }
    let head = from.next_multiple_of(4096);
    // SAFETY: the caller's piece lies in the mirror's mapping and holds 16
    // bytes from `head` (`holds_head`).
    let bytes = unsafe { std::slice::from_raw_parts(data.add(head), 16) };
    add(stat::POISON_STALE_LOOKED, 1);
    if bytes.iter().all(|&b| b == POISON) {
        add(stat::POISON_STALE_SEEN, 1);
    }
}

/// The once-a-second line (always printed with the switch on).
pub(crate) fn say(frames: f64) {
    if !on() {
        return;
    }
    let f = frames.max(1.0);
    let mb = |i: usize| STATS[i].swap(0, Relaxed) as f64 / f / (1 << 20) as f64;
    let n = |i: usize| STATS[i].swap(0, Relaxed) as f64 / f;
    let looked = STATS[stat::LOOKED].swap(0, Relaxed);
    let skipped = mb(stat::SKIPPED);
    let skipped_runs = n(stat::SKIPPED_RUNS);
    let sent_title = mb(stat::SENT_TITLE);
    let sent_title_runs = n(stat::SENT_TITLE_RUNS);
    let direct = mb(stat::DIRECT);
    let fills = [
        mb(stat::FILL_DECLARE),
        mb(stat::FILL_PAIRS),
        mb(stat::FILL_TAKE),
        mb(stat::FILL_NO_OWN),
        mb(stat::FILL_OTHER),
    ];
    let filled: f64 = fills.iter().sum();
    let landing = STATS[stat::LANDING_STALE].swap(0, Relaxed);
    let kept: Vec<(f64, f64)> = stat::KEPT.iter().map(|&(b, r)| (mb(b), n(r))).collect();
    let lease_fallback = mb(stat::LEASE_FALLBACK);
    let judged = STATS[stat::DIRECT_JUDGED].swap(0, Relaxed);
    let mismatched = STATS[stat::DIRECT_MISMATCH].swap(0, Relaxed);
    let untold = STATS[stat::UNTOLD].swap(0, Relaxed);
    let observer = if looked == 0 { "NOT EXERCISED (the skip site was never reached: no observation)" } else { "reached" };
    tracing::info!(
        "DIRECT-NO-MIRROR per frame (VICTORY_DIRECT_NO_MIRROR={:?}): CPU copy removed {:.2} MB/frame net (title->mirror \
         not made {skipped:.2} MB in {skipped_runs:.0} runs, minus mirror refreshed later on demand {filled:.2} MB); \
         the stale bytes went title->upload {sent_title:.2} MB in {sent_title_runs:.0} runs (one CPU copy instead of two) \
         and GPU-direct {direct:.2} MB (no CPU copy); on demand by consumer MB [declare {:.2}, pairs {:.2}, diff/echo take \
         {:.2}, no own upload {:.2}, other {:.2}]; refreshes forced to copy title->mirror by reason, MB in runs [mirror diffed \
         (diff mode / landing echo) {:.2} in {:.0}, lazy {:.2} in {:.0}, epoch/arch2 {:.2} in {:.0}, not a two-copy card copy \
         (the mirror is what the card reads) {:.2} in {:.0}, pending GPU writer in the piece {:.2} in {:.0}, heap twin {:.2} in \
         {:.0}]; B1 lease fallback {lease_fallback:.2} MB/frame; \
         B1 direct canary {judged} judged, {mismatched} mismatched (zero judged is no observation); stale mirror bytes met by landings {landing} (must be 0); \
         readers that could not tell {untold}; skip site {observer}, {looked} looks since the last line",
        mode(),
        skipped - filled,
        fills[0], fills[1], fills[2], fills[3], fills[4],
        kept[0].0, kept[0].1, kept[1].0, kept[1].1, kept[2].0, kept[2].1,
        kept[3].0, kept[3].1, kept[4].0, kept[4].1, kept[5].0, kept[5].1,
    );
    if mode() == Mode::Poison {
        let poisoned = mb(stat::POISONED);
        let seen = STATS[stat::POISON_SEEN].swap(0, Relaxed);
        let sent = STATS[stat::POISON_SENT].swap(0, Relaxed);
        let looked = mb(stat::POISON_LOOKED);
        let stale_looked = STATS[stat::POISON_STALE_LOOKED].swap(0, Relaxed);
        let stale_seen = STATS[stat::POISON_STALE_SEEN].swap(0, Relaxed);
        let control = control(stale_looked, stale_seen);
        tracing::info!(
            "DIRECT-NO-MIRROR poison check (page heads, 16 B per 4 KiB): {poisoned:.3} MB/frame of pattern written over skipped \
             mirror; mirror-sourced sends looked at {looked:.2} MB/frame, {sent} carried the pattern (a stale mirror byte sent: \
             must be 0, and that 0 counts only with the control PASS); positive control at the send: {stale_seen} of \
             {stale_looked} stale pieces held the pattern in the mirror = {control}; {seen} fills found the pattern before \
             refreshing",
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_switch_parses_and_is_refused_where_the_mirror_is_read_by_the_card() {
        assert_eq!(parse(None, false, false), Mode::Off);
        assert_eq!(parse(Some("0"), false, false), Mode::Off);
        assert_eq!(parse(Some("1"), false, false), Mode::On);
        assert_eq!(parse(Some("poison"), false, false), Mode::Poison);
        // The GPU copies from the staging (mirror) without our own upload.
        assert_eq!(parse(Some("1"), true, false), Mode::Off);
        assert_eq!(parse(Some("1"), false, true), Mode::Off);
    }

    #[test]
    fn stale_ranges_join_split_and_are_taken_exactly() {
        let s = Stale::default();
        assert!(!s.any());
        s.add(100, 200);
        s.add(300, 400);
        s.add(200, 250); // touches: joins
        assert_eq!(s.snapshot(), [(100, 250), (300, 400)]);
        assert!(s.overlaps(240, 260) && !s.overlaps(250, 300) && s.overlaps(399, 500));
        assert_eq!(
            s.split(50, 350),
            [(50, 100, false), (100, 250, true), (250, 300, false), (300, 350, true)]
        );
        // MUST FAIL if a take forgets the part it did not cover.
        let mut filled = Vec::new();
        s.materialize(150, 320, |a, b| filled.push((a, b)));
        assert_eq!(filled, [(150, 250), (300, 320)]);
        assert_eq!(s.snapshot(), [(100, 150), (320, 400)]);
        s.clear(0, 1000);
        assert!(!s.any() && s.snapshot().is_empty());
        assert_eq!(s.split(0, 10), [(0, 10, false)]);
    }

    #[test]
    fn poison_is_seen_at_a_page_head_and_not_elsewhere() {
        let mut bytes = vec![0u8; 3 * 4096];
        assert!(!carries_poison(0, &bytes));
        bytes[4096..4096 + 16].fill(POISON);
        assert!(carries_poison(0, &bytes));
        // A run that starts 100 bytes into a page: its heads are 4096-100 on.
        let mut run = vec![0u8; 8192];
        run[3996..3996 + 16].fill(POISON);
        assert!(carries_poison(100, &run));
        assert!(!carries_poison(0, &run));
    }
}

/// The switch's rules on a card copy (no GPU: `Shadow::unbacked`). Each test
/// names the mutation it must catch.
#[cfg(test)]
mod shadow_tests {
    use super::*;
    use crate::shadow::{PIECE, Shadow};
    use std::sync::Arc;

    const LEN: usize = PIECE;

    struct Rig {
        title: usize,
        data: usize,
        copy: Arc<Shadow>,
    }

    impl Rig {
        fn new() -> Rig {
            use windows_sys::Win32::System::Memory as mem;
            // SAFETY: fresh allocations of our own.
            let alloc = || unsafe { mem::VirtualAlloc(std::ptr::null(), LEN, mem::MEM_RESERVE | mem::MEM_COMMIT, mem::PAGE_READWRITE) as usize };
            let (title, data) = (alloc(), alloc());
            assert!(title != 0 && data != 0);
            crate::watch::writing(title, LEN);
            let rig = Rig { title, data, copy: Shadow::unbacked(title as u64, data as *mut u8, LEN as u64, true) };
            rig.title_bytes().fill(1);
            rig.mirror().fill(1);
            rig
        }
        fn title_bytes(&self) -> &mut [u8] {
            // SAFETY: the test's own memory.
            unsafe { std::slice::from_raw_parts_mut(self.title as *mut u8, LEN) }
        }
        fn mirror(&self) -> &mut [u8] {
            // SAFETY: the test's own memory.
            unsafe { std::slice::from_raw_parts_mut(self.data as *mut u8, LEN) }
        }
        /// The refresh of offsets `[a, b)` (the path `copy_stale` takes).
        fn refresh(&self, a: usize, b: usize, known: bool) {
            self.copy.take(self.title + a, self.title + b, known);
        }
        fn dirty(&self) -> Vec<(usize, usize)> {
            crate::shadow::joined(self.copy.take_dirty())
        }
    }

    struct Mode_(Option<Mode>);
    impl Drop for Mode_ {
        fn drop(&mut self) {
            set_test_mode(self.0);
        }
    }
    fn with(mode: Mode) -> Mode_ {
        set_test_mode(Some(mode));
        Mode_(None)
    }

    /// The danger the brief names: a write-watch record consumed with the
    /// copy skipped must not be lost. MUST FAIL if `dnm_skip` drops the
    /// card's dirty push, or does not mark the mirror stale; the off arm is
    /// the byte-identical control (the copy made, nothing stale).
    #[test]
    fn a_skipped_refresh_keeps_its_dirty_record_and_marks_the_mirror_stale() {
        let rig = Rig::new();
        {
            let _off = with(Mode::Off);
            rig.title_bytes()[5000] = 9;
            rig.refresh(4096, 8192, false);
            assert_eq!(rig.mirror()[5000], 9, "off: the copy is made as before");
            assert!(!rig.copy.dnm_any(), "off: nothing is stale");
            assert_eq!(rig.dirty(), [(4096, 8192)]);
        }
        let _on = with(Mode::On);
        rig.title_bytes()[5000] = 7;
        rig.refresh(4096, 8192, false);
        assert_eq!(rig.mirror()[5000], 9, "on: no title -> mirror copy");
        assert_eq!(rig.dirty(), [(4096, 8192)], "MUST FAIL if the skipped range's dirty record is lost");
        assert_eq!(rig.copy.mirror_stale.snapshot(), [(4096, 8192)], "MUST FAIL if the mirror is not marked stale");
        // A later refresh that copies (here: a diff copy) clears what it defines.
        rig.copy.mirror_stale.clear(0, LEN);
    }

    /// A run sent again after the skip (a direct read whose next frame is
    /// refused, an L0 fallback's resend, any later send of a range whose
    /// mirror stayed stale) reads title memory. MUST FAIL if the send reads
    /// the mirror where it is stale.
    #[test]
    fn a_resend_of_a_stale_range_reads_title_memory() {
        let rig = Rig::new();
        let _on = with(Mode::On);
        rig.title_bytes()[5000] = 9;
        rig.refresh(4096, 8192, false);
        // Frame 1: sent the direct way (the card read title memory): taken.
        assert_eq!(rig.dirty(), [(4096, 8192)]);
        // Frame 2: refused, sent again; the title's byte is still 9.
        rig.copy.resend(4096, 8192);
        let dirty = rig.dirty();
        assert_eq!(dirty, [(4096, 8192)]);
        let mut upload = vec![0u8; 4096];
        let (mut moves, mut title_moves) = (Vec::new(), Vec::new());
        crate::host::send_split_moves_for_test(&rig.copy, &[(4096, 0, 4096)], upload.as_mut_ptr() as usize, &mut moves, &mut title_moves);
        for (src, dst, n) in moves {
            // SAFETY: the test's buffers.
            unsafe { std::ptr::copy_nonoverlapping(src as *const u8, dst as *mut u8, n) };
        }
        for (src, dst, n) in title_moves {
            crate::host::copy_mapped(dst as *mut u8, src as *const u8, n, false);
        }
        assert_eq!(rig.mirror()[5000], 1, "(the mirror is still stale)");
        assert_eq!(upload[5000 - 4096], 9, "MUST FAIL if a stale run is sent out of the mirror");
    }

    #[test]
    fn a_declined_b1_read_fills_upload_without_materializing_the_mirror() {
        let rig = Rig::new();
        let _on = with(Mode::On);
        rig.title_bytes()[4000] = 3;
        rig.title_bytes()[5000] = 9;
        rig.refresh(4096, 8192, false);

        let mut upload = vec![0u8; 8192];
        crate::host::send_direct_fallback_for_test(&rig.copy, 0, upload.len(), upload.as_mut_ptr() as usize);
        assert_eq!(upload[4000], 1, "fresh parts follow the original mirror path");
        assert_eq!(upload[5000], 9, "the stale part goes straight from title memory");
        assert_eq!(rig.mirror()[5000], 1);
        assert!(rig.copy.mirror_stale.overlaps(4096, 8192));
    }

    /// Readers that need mirror == card fill it first and send it again:
    /// a declared shader write (the landing's baseline, LD-A1) and a diff
    /// refresh (an A->B->A store). MUST FAIL if `writing` or `take_now`
    /// reads a stale mirror without filling it.
    #[test]
    fn a_declaration_and_a_diff_refresh_fill_a_stale_mirror_first() {
        let rig = Rig::new();
        let _on = with(Mode::On);
        rig.title_bytes()[5000] = 9;
        rig.refresh(4096, 8192, false);
        let _ = rig.dirty();
        rig.copy.writing(rig.title + 5000, 16);
        assert_eq!(rig.mirror()[5000], 9, "MUST FAIL if a declared range keeps a stale baseline");
        assert!(!rig.copy.dnm_any(), "the declared range's piece is defined");
        assert_eq!(rig.dirty(), [(4096, 8192)], "and sent again from the mirror");

        // A -> B -> A under a diff refresh: the card got B (9) at the send,
        // the title is back to A (1), the stale mirror held A.
        let rig = Rig::new();
        rig.title_bytes()[6000] = 9;
        rig.refresh(4096, 8192, false);
        let _ = rig.dirty();
        rig.title_bytes()[6000] = 1;
        rig.copy.keep_stores();
        rig.refresh(4096, 8192, true);
        let dirty = rig.dirty();
        assert!(
            dirty.iter().any(|&(a, b)| a <= 6000 && 6000 < b),
            "MUST FAIL: an A->B->A store under a diff refresh of a stale mirror is not sent ({dirty:?})"
        );
        assert_eq!(rig.mirror()[6000], 1);
    }

    #[test]
    fn a_refresh_preserves_the_mirror_beside_a_pending_writer() {
        let rig = Rig::new();
        let _on = with(Mode::On);
        rig.copy.writing(rig.title + 5000, 16);
        rig.title_bytes()[9000] = 9;
        rig.refresh(8192, 12288, false);

        assert_eq!(rig.mirror()[9000], 9, "the landing piece needs a defined mirror");
        assert!(!rig.copy.dnm_any());
        assert_eq!(rig.dirty(), [(8192, 12288)]);
    }

    #[test]
    fn an_echo_refresh_keeps_the_landing_comparison_on_the_noted_page() {
        let rig = Rig::new();
        let _on = with(Mode::On);
        assert!(crate::shadow::land_echo(), "positive control: echo checks are enabled");
        rig.copy.note_landing(4096, 8192);
        rig.title_bytes()[9000] = 9;
        rig.refresh(4096, 12288, true);

        assert_eq!(rig.copy.mirror_stale.snapshot(), [(8192, 12288)]);
        assert_eq!(rig.dirty(), [(8192, 12288)], "the unchanged landed page must not be sent again");
    }

    /// A landing compares the card's bytes with the mirror to find what
    /// shaders wrote; against a stale mirror it would take the title's own
    /// newer store for a shader write and put the card's older byte over it.
    /// MUST FAIL if the landing does not adopt the card's bytes where stale.
    #[test]
    fn a_landing_never_merges_against_a_stale_mirror() {
        let rig = Rig::new();
        let _on = with(Mode::On);
        rig.title_bytes()[5000] = 9;
        rig.refresh(4096, 8192, false);
        rig.copy.send_up(11, 0);
        // The card read 9; the title then stored 5 there.
        let mut card = vec![1u8; LEN];
        card[5000] = 9;
        rig.title_bytes()[5000] = 5;
        let mut scratch = Vec::new();
        rig.copy.card_merge_relay(0, &card, 11, &mut scratch);
        assert_eq!(rig.title_bytes()[5000], 5, "MUST FAIL: a stale baseline put the card's old byte over the title's store");
        assert!(!rig.copy.dnm_any());
    }

    /// Poison mode's observer: the skip poisons the page heads only, a fill
    /// sees the poison (the positive control), and a fill defines the bytes.
    #[test]
    fn poison_mode_poisons_the_skip_and_its_fill_sees_it() {
        let rig = Rig::new();
        let _on = with(Mode::Poison);
        let seen = STATS[stat::POISON_SEEN].load(Relaxed);
        rig.refresh(4096, 12288, false);
        assert!(rig.mirror()[4096..4112].iter().all(|&b| b == POISON));
        assert!(rig.mirror()[8192..8208].iter().all(|&b| b == POISON));
        assert_eq!(rig.mirror()[4112], 1, "only the heads are written (the cost stays a 256th of the copy)");
        assert!(carries_poison(rig.data + 4096, &rig.mirror()[4096..12288]), "a send out of it would be seen");
        rig.copy.dnm_fill(0, LEN, Why::Other, false);
        assert!(STATS[stat::POISON_SEEN].load(Relaxed) > seen, "the fill saw the poison");
        assert!(rig.mirror()[4096..12288].iter().all(|&b| b == 1));
    }

    /// The runtime check of the danger the brief names (a write-watch record
    /// consumed, the copy skipped, the mirror then taken as defined): at the
    /// send, every stale piece's mirror holds the pattern (the positive
    /// control, which a zero would not show), and a stale range whose mark is
    /// lost is sent out of the mirror with the pattern in it and counted.
    /// MUST FAIL if `note_stale_sent` or `poison_check` is not wired, or if
    /// the skip does not poison.
    #[test]
    fn the_send_sees_poison_where_stale_and_counts_a_lost_stale_mark() {
        let rig = Rig::new();
        let _on = with(Mode::Poison);
        let at = |i: usize| STATS[i].load(Relaxed);
        let (looked, seen, sent) = (at(stat::POISON_STALE_LOOKED), at(stat::POISON_STALE_SEEN), at(stat::POISON_SENT));
        rig.refresh(4096, 12288, false);
        let _ = rig.dirty();
        let send = |rig: &Rig| {
            let mut upload = vec![0u8; 8192];
            let (mut moves, mut title_moves) = (Vec::new(), Vec::new());
            crate::host::send_split_moves_for_test(&rig.copy, &[(4096, 0, 8192)], upload.as_mut_ptr() as usize, &mut moves, &mut title_moves);
            for &(src, dst, n) in &moves {
                crate::host::send_poison_check_for_test(src, dst, n);
            }
            (moves.len(), title_moves.len())
        };
        assert_eq!(send(&rig), (0, 1), "the stale range goes out of title memory");
        assert_eq!(at(stat::POISON_STALE_LOOKED) - looked, 1);
        assert_eq!(at(stat::POISON_STALE_SEEN) - seen, 1, "positive control: the stale mirror holds the pattern");
        assert!(control(1, 1).starts_with("PASS"));
        assert_eq!(at(stat::POISON_SENT), sent, "nothing stale went out of the mirror");
        // The hazard: the stale mark lost while the mirror was never defined.
        rig.copy.mirror_stale.clear(0, LEN);
        assert_eq!(send(&rig), (1, 0));
        assert!(at(stat::POISON_SENT) > sent, "MUST FAIL if a send of undefined mirror bytes is not seen");
    }

    #[test]
    fn page_heads_and_the_control_verdict() {
        let mut bytes = vec![0u8; 3 * 4096];
        // SAFETY: the test's own buffer.
        let written = unsafe { poison_heads(bytes.as_mut_ptr(), 100, 8300) };
        assert_eq!(written, 32);
        assert!(bytes[4096..4112].iter().all(|&b| b == POISON) && bytes[8192..8208].iter().all(|&b| b == POISON));
        assert_eq!(bytes.iter().filter(|&&b| b == POISON).count(), 32, "nothing outside the heads");
        assert!(!holds_head(100, 4111) && holds_head(100, 4112) && holds_head(0, 16));
        assert!(control(0, 0).starts_with("NOT EXERCISED"), "zero looked is no observation, never a pass");
        assert!(control(4, 4).starts_with("PASS"));
        assert!(control(4, 3).starts_with("BROKEN"));
    }
}
