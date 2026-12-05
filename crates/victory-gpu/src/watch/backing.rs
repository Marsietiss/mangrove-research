//! ARCH-2 tracking for physical pages shown at more than one title address.

use super::{ARMING, BLOCK, Guards, KERNEL_PAGE, PARTS, PUBLISHED, SOLE, WHOLE, busy};
use std::collections::{BTreeMap, HashMap};
use std::sync::atomic::{
    AtomicBool, AtomicPtr, AtomicU16, AtomicU32, AtomicU64,
    Ordering::{AcqRel, Acquire, Relaxed, Release},
    fence,
};
use std::sync::{Arc, Mutex, Weak};

pub(super) type Key = (usize, u64);
use crate::arch2::{self, Cost, Timed};

/// The per-backing generations and exposure, as atomics so a copy can read
/// them and consume its own take without the guards' lock (ARCH2-COPYFAST;
/// with the switch off they are read under the lock exactly as before).
struct PageShared {
    written: [AtomicU64; PARTS],
    /// OR of the parts any view has exposed (writable): stores may be landing
    /// there without a fault until the next re-arm.
    open: AtomicU32,
    capped: AtomicBool,
}

/// One version vector for the section page. The view entries describe actual
/// protection, and the consumers describe bytes held by individual copies.
struct Backing {
    shared: Arc<PageShared>,
    exposed: BTreeMap<usize, u16>,
    consumers: BTreeMap<(u64, usize), Arc<Consumer>>,
    fallback: bool,
    /// ARCH2-VERFAST: this Key's version (0: never bumped). Changed by [`bump`]
    /// under the guards' lock in the critical section of every mutation that can
    /// make a clean answer dirty, and mirrored lock-free into each view's slot.
    version: u64,
}

struct Consumer {
    taken: [AtomicU64; PARTS],
    /// The parts this copy asked to cover (an atomic: the entry is shared with
    /// the copies that hold its `Arc`, and `snapshot_in` only ORs bits in).
    wanted: AtomicU16,
    /// The frame of the last asking. Shared with the copy's verfast cache, so a
    /// fast-path hit keeps the consumer from being pruned as idle (else every
    /// eighth frame would recreate it and re-read a clean block whole).
    last_ask: Arc<AtomicU64>,
    lifetime: Weak<()>,
    /// ARCH2-COPYFAST: still in its backing's consumer map. A copy that holds
    /// its `Arc` reads this after consuming; false means a prune or a mapping
    /// change let it go, so the take cannot claim to be clean.
    live: AtomicBool,
}

pub(super) struct Backings {
    clock: u64,
    pages: BTreeMap<Key, Backing>,
    views: BTreeMap<usize, Key>,
}

impl Backings {
    pub(super) const fn new() -> Self {
        Self {
            clock: 0,
            pages: BTreeMap::new(),
            views: BTreeMap::new(),
        }
    }

    fn next(&mut self) -> u64 {
        self.clock = self
            .clock
            .checked_add(1)
            .expect("physical write generation exhausted");
        self.clock
    }

    fn advance(&mut self, key: Key, mask: u16) {
        if mask == 0 {
            return;
        }
        let next = self.next();
        let page = self.pages.get_mut(&key).unwrap();
        for (part, generation) in page.shared.written.iter().enumerate() {
            if mask & (1 << part) != 0 {
                generation.store(next, Release);
            }
        }
    }

    /// A mapping change detaches consumers of that address. Survivors owe all
    /// bytes across the change. Never apply a completion to a reused address.
    pub(super) fn forget(&mut self, range: std::ops::Range<usize>) -> (Vec<usize>, Vec<usize>) {
        let gone: Vec<_> = self
            .views
            .range(range)
            .map(|(&view, &key)| (view, key))
            .collect();
        // ARCH2-EPOCH: a mapping change detaches these views; no snapshot of the
        // old mapping may be read for them again.
        super::epoch::invalidate(gone.iter().map(|&(view, _)| view));
        let mut affected = Vec::new();
        for (view, key) in gone {
            // ARCH2-VERFAST: the view shows no backing any more.
            unpublish(view, Site::Forget);
            self.views.remove(&view);
            let page = self.pages.get_mut(&key).unwrap();
            page.exposed.remove(&view);
            note_open(page);
            page.consumers.retain(|&(_, at), consumer| {
                if at == view {
                    consumer.live.store(false, Release);
                    false
                } else {
                    true
                }
            });
            if page.exposed.is_empty() {
                self.pages.remove(&key);
            } else {
                self.advance(key, WHOLE);
                bump(self, key, Site::ForgetSurvivor);
                affected.push(key);
            }
        }
        affected.sort_unstable();
        affected.dedup();
        let mut single = Vec::new();
        let mut dirty = Vec::new();
        for key in affected {
            let Some(page) = self.pages.get(&key) else {
                continue;
            };
            dirty.extend(page.exposed.keys().copied());
            if page.exposed.len() != 1 {
                continue;
            }
            let view = *page.exposed.first_key_value().unwrap().0;
            unpublish(view, Site::Forget);
            self.views.remove(&view);
            self.pages.remove(&key);
            single.push(view);
        }
        (single, dirty)
    }

    pub(super) fn tracks(&self, block: usize) -> bool {
        self.views.contains_key(&block)
    }
}

/// Register newly shared pages with a full generation and account for any
/// writable view inherited from the ordinary guard path.
fn resolve(g: &mut Guards, block: usize) -> Option<Key> {
    let _walk = Timed::new(Cost::Alias);
    let (key, shown) = crate::inplace::arch2_views(block)?;
    join(g, key, shown)
}

fn join(g: &mut Guards, key: Key, shown: Option<Vec<usize>>) -> Option<Key> {
    let Some(shown) = shown else {
        if let Some(page) = g.arch2_backing.pages.get_mut(&key) {
            page.shared.capped.store(true, Release);
            invalidate(g, key);
        }
        return None;
    };
    if !g.arch2_backing.pages.contains_key(&key) {
        let generation = g.arch2_backing.next();
        g.arch2_backing.pages.insert(
            key,
            Backing {
                shared: Arc::new(PageShared {
                    written: std::array::from_fn(|_| AtomicU64::new(generation)),
                    open: AtomicU32::new(0),
                    capped: AtomicBool::new(false),
                }),
                exposed: BTreeMap::new(),
                consumers: BTreeMap::new(),
                fallback: false,
                version: 0,
            },
        );
    }
    arch2::count(Cost::Views, shown.len() as u64);
    let mut joined = false;
    for view in shown.into_iter().map(|at| at / BLOCK) {
        if g.arch2_backing.views.insert(view, key) == Some(key) {
            continue;
        }
        // ARCH2-VERFAST: whatever this view's slot showed is gone before its
        // PUBLISHED bit is cleared; `invalidate` below publishes the new Key.
        unpublish(view, Site::Join);
        joined = true;
        let part = g
            .open_parts
            .remove(&view)
            .map_or(0, |(mask, faults)| if faults > 0 { mask } else { 0 });
        let exposed = if g.protected.contains(view) && !g.arming.contains(view) && !busy(view) {
            part
        } else {
            WHOLE
        };
        let page = g.arch2_backing.pages.get_mut(&key).unwrap();
        page.exposed.insert(view, exposed);
        note_open(page);
        g.clean.remove(view);
        PUBLISHED.clear(view);
        SOLE.clear(view);
        g.aliased.insert(view);
    }
    if joined {
        invalidate(g, key);
    }
    Some(key)
}

/// Publish the OR of the view masks a copy reads without the lock.
fn note_open(page: &Backing) {
    let open = page.exposed.values().fold(0u16, |all, &mask| all | mask);
    page.shared.open.store(u32::from(open), Release);
}

/// Mapping publishes the new view before this hook. Join tracked physical
/// pages even when no old view is protected and the legacy hook would skip.
pub(crate) fn mapped(section: usize, offset: u64, len: usize) {
    if len == 0 {
        return;
    }
    let mut g = super::guards();
    let base = offset / BLOCK as u64 * BLOCK as u64;
    let end = offset.saturating_add(len as u64);
    let known: Vec<_> = g
        .arch2_backing
        .pages
        .range((section, base)..(section, end))
        .filter_map(|(_, page)| page.exposed.first_key_value().map(|(&view, _)| view))
        .collect();
    for block in known {
        resolve(&mut g, block);
    }
}

pub(super) fn invalidate(g: &mut Guards, key: Key) {
    // ARCH2-VERFAST: the version moves before the PUBLISHED bits cleared HERE
    // and before Windows lets a store land (open_part bumps through this ahead
    // of the RW change). It does NOT precede every PUBLISHED clear: open (one
    // view), open_aliased_note (one) and title_memory_splitting clear a view's
    // bit earlier in the same critical section, then reach this. So only
    // `VerCache::clean`, whose skip makes no lasting claim, reads the version
    // lock-free; `still_closed` always takes the lock (review P1-1). Every
    // caller is in the same critical section as its mutation (cap, join,
    // fallback, advance: a told write, a part or whole open, a re-arm close).
    bump(&mut g.arch2_backing, key, Site::Invalidate);
    for &view in g.arch2_backing.pages[&key].exposed.keys() {
        g.clean.remove(view);
        PUBLISHED.clear(view);
    }
}

fn advance(g: &mut Guards, key: Key, mask: u16) {
    if mask != 0 {
        invalidate(g, key);
        g.arch2_backing.advance(key, mask);
        epoch_drop(g, key);
    }
}

/// ARCH2-EPOCH: a tracked write (a told writer, a part open, a close that
/// publishes the last unfaulted stores) made every view's bytes newer than the
/// open epoch's snapshot of them. Drop the snapshot, so the rest of this epoch
/// reads title memory again instead of serving bytes from before that write.
/// The generation model is unchanged: this only lets go of the transfer.
fn epoch_drop(g: &Guards, key: Key) {
    if super::epoch::current().is_none() {
        return;
    }
    if let Some(page) = g.arch2_backing.pages.get(&key) {
        super::epoch::invalidate(page.exposed.keys().copied());
    }
}

fn exposure(page: &Backing) -> u16 {
    page.shared.open.load(Relaxed) as u16
}

/// The journal is a separate consumer. Its current bit becomes visible
/// through publish only once the asking has committed its journal note.
pub(super) fn journal_report(g: &mut Guards, block: usize) {
    let Some(&key) = g.arch2_backing.views.get(&block) else {
        return;
    };
    prune(g, key, crate::frame::current());
    rearm(g, block, key);
    let page = &g.arch2_backing.pages[&key];
    if !page.fallback && !page.shared.capped.load(Relaxed) && exposure(page) == 0 {
        g.clean.insert(block);
    }
}

/// The legacy guard must leave shared views to their backing's re-arm.
pub(super) fn manages(g: &Guards, block: usize) -> bool {
    crate::arch2::on() && g.arch2_backing.tracks(block)
}

/// Mark a whole open before Windows makes the source writable. All aliases
/// immediately owe the new version, even if they remain read-only.
pub(super) fn whole_open(g: &mut Guards, block: usize) {
    if !crate::arch2::on() {
        return;
    }
    if let Some(key) = tracked_key(g, block) {
        let page = g.arch2_backing.pages.get_mut(&key).unwrap();
        page.exposed.insert(block, WHOLE);
        note_open(page);
        advance(g, key, WHOLE);
    }
}

pub(super) fn fallback(g: &mut Guards, block: usize) {
    if let Some(key) = tracked_key(g, block) {
        g.arch2_backing.pages.get_mut(&key).unwrap().fallback = true;
        invalidate(g, key);
        epoch_drop(g, key);
    }
}

/// Tell about a write that bypasses virtual protection, including landing.
pub(super) fn written(g: &mut Guards, at: usize, len: usize) -> u64 {
    if len == 0 {
        return 0;
    }
    let mut pages = 0;
    let end = at.saturating_add(len);
    for block in at / BLOCK..end.div_ceil(BLOCK) {
        if let Some(key) = tracked_key(g, block) {
            advance(g, key, parts_of(block, at, end));
            pages += 1;
        }
    }
    pages
}

/// Resolve an unregistered virtual block once on its first part fault.
pub(super) fn prepare_part(g: &mut Guards, block: usize) -> Result<Option<Key>, ()> {
    let _generation = Timed::new(Cost::FaultGeneration);
    if let Some(key) = g.arch2_backing.views.get(&block).copied() {
        return if g.arch2_backing.pages[&key].shared.capped.load(Relaxed) {
            Err(())
        } else {
            Ok(Some(key))
        };
    }
    let _walk = Timed::new(Cost::Alias);
    let Some((key, shown)) = crate::inplace::arch2_views(block) else {
        return Ok(None);
    };
    join(g, key, shown).map(Some).ok_or(())
}

pub(super) fn part_open(g: &mut Guards, key: Key, block: usize, mask: u16) {
    let _generation = Timed::new(Cost::FaultGeneration);
    let page = g.arch2_backing.pages.get_mut(&key).unwrap();
    *page.exposed.get_mut(&block).unwrap() |= mask;
    note_open(page);
    advance(g, key, mask);
}

pub(super) fn exposed_parts(g: &Guards, block: usize) -> Option<u16> {
    let key = g.arch2_backing.views.get(&block)?;
    g.arch2_backing.pages.get(key)?.exposed.get(&block).copied()
}

pub(super) fn cached_aliases(g: &Guards, block: usize) -> Option<Vec<usize>> {
    let key = g.arch2_backing.views.get(&block)?;
    let page = g.arch2_backing.pages.get(key)?;
    (!page.shared.capped.load(Relaxed)).then(|| page.exposed.keys().copied().collect())
}

/// ARCH2-EPOCH: the backing's canonical key, every virtual block shown for it,
/// and whether it is of the repeating population (an open part, or a whole-block
/// fallback). `None` when the block is not tracked, or the alias walk was capped
/// (every view cannot be named, so no snapshot is shared for it). The generation
/// model is not touched: this only reads what is already kept.
pub(crate) fn epoch_views(g: &Guards, block: usize) -> Option<((usize, u64), Vec<usize>, bool)> {
    let &key = g.arch2_backing.views.get(&block)?;
    let page = g.arch2_backing.pages.get(&key)?;
    if page.shared.capped.load(Relaxed) {
        return None;
    }
    let hot = page.fallback || exposure(page) != 0;
    Some((key, page.exposed.keys().copied().collect(), hot))
}

fn tracked_key(g: &mut Guards, block: usize) -> Option<Key> {
    if let Some(&key) = g.arch2_backing.views.get(&block) {
        return (!g.arch2_backing.pages[&key].shared.capped.load(Relaxed)).then_some(key);
    }
    resolve(g, block)
}

/// Keep our kernel copy from being re-protected while the kernel writes.
pub(crate) struct Write(usize, usize, usize, usize);

pub(crate) fn writer(at: usize, len: usize) -> Option<Write> {
    let first = at / BLOCK;
    let last = at.saturating_add(len).div_ceil(BLOCK);
    if !crate::inplace::has_shared_block(first, last) {
        return None;
    }
    super::guards().kernel.push((first, last));
    Some(Write(first, last, at, len))
}

impl Drop for Write {
    fn drop(&mut self) {
        let mut g = super::guards();
        written(&mut g, self.2, self.3);
        if let Some(index) = g.kernel.iter().position(|&range| range == (self.0, self.1)) {
            g.kernel.swap_remove(index);
        }
    }
}

fn parts_of(block: usize, from: usize, to: usize) -> u16 {
    let start = block * BLOCK;
    let first = from.saturating_sub(start) / KERNEL_PAGE;
    let last = (to - start).div_ceil(KERNEL_PAGE).min(PARTS);
    (first..last).fold(0, |mask, part| mask | (1 << part))
}

pub(crate) struct Snapshot {
    key: Key,
    written: [u64; PARTS],
    pub(crate) dirty: u16,
    pub(crate) known: bool,
    covered: u16,
    /// The backing's version under the guards' lock. A version of zero cannot
    /// serve VERFAST or validate BATCH without the guards' lock.
    version: u64,
    /// No view of the backing was exposed (and it was not capped) at `version`.
    closed: bool,
    fallback: bool,
    requested: u16,
    /// This copy's consumer's last-ask frame (only with the switch on).
    stamp: Option<Arc<AtomicU64>>,
    /// ARCH2-COPYFAST reads the backing atomics and this copy's consumer
    /// entry so [`consumed`] can advance the consumer without the guards' lock.
    shared: Arc<PageShared>,
    consumer: Arc<Consumer>,
}

/// Verify the batch's answer at the point where this copy will act on it.
pub(crate) fn batch_current(block: usize, snapshot: &Snapshot) -> bool {
    if snapshot.version != 0 {
        return snapshot.consumer.live.load(Acquire)
            && unchanged(block, snapshot.key, snapshot.version).is_ok();
    }
    let g = super::arch2_guards(Cost::TakeLock);
    g.arch2_backing.views.get(&block) == Some(&snapshot.key)
        && g.arch2_backing.pages.get(&snapshot.key).is_some_and(|page| {
            Arc::ptr_eq(&page.shared, &snapshot.shared)
                && snapshot.consumer.live.load(Relaxed)
                && !page.shared.capped.load(Relaxed)
                && !page.fallback
                && page.shared.written.iter().zip(&snapshot.written).all(|(now, then)| now.load(Relaxed) == *then)
                && exposure(page) & snapshot.requested == 0
        })
}

pub(crate) fn still_closed(block: usize, snapshot: &Snapshot) -> bool {
    // Always the locked path, also with ARCH2-COPYFAST. The question is about
    // view/exposure STRUCTURE, not this copy's own bookkeeping: three callers
    // clear PUBLISHED before `invalidate` bumps in the same critical section
    // (watch.rs open/one-view, open_aliased_note/one, title_memory/splitting),
    // so a lock-free version match can see a mutator mid-section, and this
    // answer makes a lasting claim (the page's journal stamp). It stays on the
    // lock (review P1-1); COPYFAST takes the consume and the range snapshot off
    // it.
    let g = super::arch2_guards(Cost::TakeLock);
    let _generation = Timed::new(Cost::TakeGeneration);
    g.arch2_backing.views.get(&block) == Some(&snapshot.key)
        && g.arch2_backing
            .pages
            .get(&snapshot.key)
            .is_some_and(|page| {
                !page.shared.capped.load(Relaxed)
                    && page.shared.written.iter().zip(&snapshot.written).all(|(now, then)| now.load(Relaxed) == *then)
                    && exposure(page) == 0
            })
}

pub(crate) fn snapshot(
    lifetime: &Arc<()>,
    block: usize,
    span: (usize, usize),
    range: (usize, usize),
) -> Option<Snapshot> {
    super::install();
    let mut g = super::arch2_guards(Cost::TakeLock);
    snapshot_in(&mut g, lifetime, block, span, range)
}

/// ARCH2-BATCH (`VICTORY_ARCH2_BATCH=1`): [`snapshot`] of every `(block, range)`
/// under ONE take of the guards' lock, each by the same body (prune, re-arm,
/// consumer bookkeeping unchanged). Run 20261204-001645: `snapshot` was ~39-40k
/// of ~40-42k guards takes a frame, and ~99% of them found nothing dirty.
pub(crate) fn snapshots(
    lifetime: &Arc<()>,
    span: (usize, usize),
    items: &[(usize, (usize, usize))],
) -> Vec<Option<Snapshot>> {
    super::install();
    let mut g = super::arch2_guards(Cost::TakeLock);
    crate::arch2::note_batch_take(items.len());
    items.iter().map(|&(block, range)| snapshot_in(&mut g, lifetime, block, span, range)).collect()
}

fn snapshot_in(
    g: &mut Guards,
    lifetime: &Arc<()>,
    block: usize,
    span: (usize, usize),
    range: (usize, usize),
) -> Option<Snapshot> {
    let key = g
        .arch2_backing
        .views
        .get(&block)
        .copied()
        .or_else(|| resolve(g, block))?;
    let frame = crate::frame::current();
    let copy = Arc::as_ptr(lifetime) as u64;
    if g.arch2_backing.pages[&key].shared.capped.load(Relaxed) {
        return None;
    }
    prune(g, key, frame);
    rearm(g, block, key);
    let _generation = Timed::new(Cost::TakeGeneration);
    let requested = parts_of(block, range.0, range.1);
    let eligible = covers_parts(block, span, range);
    let page = g.arch2_backing.pages.get_mut(&key).unwrap();
    if page.shared.capped.load(Relaxed) {
        return None;
    }
    let exposed = exposure(page);
    let (version, fallback) = (page.version, page.fallback);
    let consumer = page
        .consumers
        .entry((copy, block))
        .or_insert_with(|| {
            Arc::new(Consumer {
                taken: std::array::from_fn(|_| AtomicU64::new(0)),
                wanted: AtomicU16::new(0),
                last_ask: Arc::new(AtomicU64::new(frame)),
                lifetime: Arc::downgrade(lifetime),
                live: AtomicBool::new(true),
            })
        });
    consumer.last_ask.store(frame, Relaxed);
    consumer.wanted.fetch_or(eligible, Relaxed);
    let mut known = true;
    for (part, taken) in consumer.taken.iter().enumerate() {
        if requested & (1 << part) == 0 {
            continue;
        }
        known &= taken.load(Relaxed) != 0;
    }
    let written: [u64; PARTS] = page.shared.written.each_ref().map(|g| g.load(Relaxed));
    // Exposure itself owes a read even when the last take observed this
    // generation. Further stores can land without a fault until re-arm.
    let dirty = if fallback {
        WHOLE
    } else {
        (0..PARTS)
            .filter(|&part| written[part] > consumer.taken[part].load(Relaxed))
            .fold(exposed, |mask, part| mask | (1 << part))
    };
    let verfast = crate::arch2::verfast() && version != 0;
    Some(Snapshot {
        key,
        written,
        dirty: dirty & requested,
        known,
        covered: eligible,
        version,
        closed: exposed == 0,
        fallback,
        requested,
        stamp: verfast.then(|| consumer.last_ask.clone()),
        shared: Arc::clone(&page.shared),
        consumer: Arc::clone(consumer),
    })
}

fn prune(g: &mut Guards, key: Key, frame: u64) {
    const IDLE_FRAMES: u64 = 8;
    let consumers = &mut g.arch2_backing.pages.get_mut(&key).unwrap().consumers;
    let before = consumers.len();
    consumers.retain(|_, consumer| {
        let keep = consumer.lifetime.strong_count() != 0
            && frame.saturating_sub(consumer.last_ask.load(Relaxed)) < IDLE_FRAMES;
        if !keep {
            // ARCH2-COPYFAST: a copy still holding this entry must not consume
            // into a consumer the page no longer knows.
            consumer.live.store(false, Release);
        }
        keep
    });
    if consumers.len() != before {
        // ARCH2-VERFAST: a removed consumer would start again from nothing taken.
        bump(&mut g.arch2_backing, key, Site::Prune);
    }
}

pub(crate) fn consumed(lifetime: &Arc<()>, block: usize, snapshot: &Snapshot) -> (bool, bool) {
    // ARCH2-COPYFAST: the take is this copy's own consumer, and the page's
    // generations and exposure are atomics, so the consume needs no guards take.
    // `live` says the entry is still the page's (a prune or a mapping change let
    // it go); if not, no clean answer may be made. The journal's lasting claim is
    // not made here: `still_closed` keeps the lock.
    if crate::arch2::copyfast() {
        crate::arch2::note_copyfast_saved(crate::arch2::CF_CONSUMED);
        return consumed_fast(block, snapshot);
    }
    let mut g = super::arch2_guards(Cost::TakeLock);
    let _generation = Timed::new(Cost::TakeGeneration);
    let key = snapshot.key;
    if g.arch2_backing.views.get(&block) != Some(&key) {
        return (true, false);
    }
    let page = g.arch2_backing.pages.get_mut(&key).unwrap();
    let Some(consumer) = page
        .consumers
        .get_mut(&(Arc::as_ptr(lifetime) as u64, block))
    else {
        return (true, false);
    };
    let taken_parts = snapshot.covered & snapshot.dirty;
    for (part, taken) in consumer.taken.iter().enumerate() {
        if taken_parts & (1 << part) != 0 {
            let was = taken.load(Relaxed);
            taken.store(was.max(snapshot.written[part]), Relaxed);
        }
    }
    let changed = (0..PARTS)
        .any(|part| page.shared.written[part].load(Relaxed) != snapshot.written[part]);
    let clean = !changed
        && !page.shared.capped.load(Relaxed)
        && (0..PARTS).all(|part| {
            consumer.taken[part].load(Relaxed) == page.shared.written[part].load(Relaxed)
        })
        && exposure(page) == 0;
    (changed, clean)
}

/// [`consumed`] without the guards' lock (ARCH2-COPYFAST). It advances only this
/// copy's own `taken` (for the parts it actually copied: `covered & dirty`), so a
/// write that lands after the snapshot stays dirty (`written > taken`).
fn consumed_fast(block: usize, snapshot: &Snapshot) -> (bool, bool) {
    let _generation = Timed::new(Cost::TakeGeneration);
    let taken_parts = snapshot.covered & snapshot.dirty;
    for (part, taken) in snapshot.consumer.taken.iter().enumerate() {
        if taken_parts & (1 << part) != 0 {
            taken.fetch_max(snapshot.written[part], AcqRel);
        }
    }
    let written = |part: usize| snapshot.shared.written[part].load(Acquire);
    // A generation that moved since the snapshot is owed (a write in or after
    // the copy); the next take re-reads it.
    let changed = (0..PARTS).any(|part| written(part) != snapshot.written[part]);
    // The view must still show this backing at this version (a remap, a join of
    // another view or a prune would have moved it), and the page must not be
    // capped or exposed: the same identity check `VerCache::clean` trusts.
    let closed = !changed
        && snapshot.consumer.live.load(Acquire)
        && !snapshot.shared.capped.load(Acquire)
        && snapshot.shared.open.load(Acquire) == 0
        && snapshot.version != 0
        && unchanged(block, snapshot.key, snapshot.version).is_ok();
    // Every part the copy held must equal the page's generation, and the page
    // must not have moved while the scan ran.
    let clean = closed
        && (0..PARTS).all(|part| {
            snapshot.consumer.taken[part].load(Relaxed) == written(part)
        })
        && (0..PARTS).all(|part| written(part) == snapshot.written[part]);
    (changed, clean)
}

fn covers_parts(block: usize, span: (usize, usize), range: (usize, usize)) -> u16 {
    let base = block * BLOCK;
    (0..PARTS)
        .filter(|&part| {
            let start = (base + part * KERNEL_PAGE).max(span.0);
            let end = (base + (part + 1) * KERNEL_PAGE).min(span.1);
            start < end && range.0 <= start && end <= range.1
        })
        .fold(0, |mask, part| mask | (1 << part))
}

fn rearm(g: &mut Guards, block: usize, key: Key) {
    let page = &g.arch2_backing.pages[&key];
    let open = exposure(page);
    if open == 0 || page.shared.capped.load(Relaxed) {
        return;
    }
    if page.consumers.values().any(|consumer| {
        (0..PARTS).any(|part| {
            consumer.wanted.load(Relaxed) & open & (1 << part) != 0
                && consumer.taken[part].load(Relaxed) != page.shared.written[part].load(Relaxed)
        })
    }) {
        return;
    }
    let exposed: Vec<_> = page
        .exposed
        .iter()
        .filter(|&(_, &mask)| mask != 0)
        .map(|(&view, &mask)| (view, mask))
        .collect();
    let rest = super::rest();
    if exposed
        .iter()
        .any(|&(view, _)| !g.rearmable(view, rest) || ARMING.any(view, view + 1))
    {
        return;
    }
    let mut closed = 0;
    for (view, mask) in exposed {
        let close = g.arch2_adaptive.close_mask(view, mask);
        let done = super::arch2_close(g, view, close, mask);
        if done != 0 {
            let page = g.arch2_backing.pages.get_mut(&key).unwrap();
            page.exposed.insert(view, mask & !done);
            note_open(page);
            crate::arch2::note_backing_rearm();
            closed |= done;
        }
    }
    // Stores into already-writable parts could land up to the protection
    // change. Their final contents belong to a new, fully protected version.
    advance(g, key, closed);
    if closed != 0 {
        // A mapping may have joined the view table while Windows was changing
        // protection. Later mappings see protected views in their own hook.
        resolve(g, block);
    }
}

pub(crate) struct Observation {
    backing: Arc<PageShared>,
    version: u64,
    written: [u64; PARTS],
    pub(crate) clean: u16,
}

pub(crate) fn observe(lifetime: &Arc<()>, block: usize) -> Option<Observation> {
    let g = super::arch2_guards(Cost::TakeLock);
    let _generation = Timed::new(Cost::TakeGeneration);
    let page = g
        .arch2_backing
        .pages
        .get(g.arch2_backing.views.get(&block)?)?;
    let consumer = page.consumers.get(&(Arc::as_ptr(lifetime) as u64, block))?;
    let writer_open = g.kernel.iter().any(|&(first, last)| {
        page.exposed.range(first..last).next().is_some()
    });
    let clean = if page.shared.capped.load(Relaxed) || writer_open {
        0
    } else {
        (0..PARTS)
            .filter(|&part| {
                consumer.taken[part].load(Relaxed) == page.shared.written[part].load(Relaxed)
            })
            .fold(0, |mask, part| mask | (1 << part))
            & !exposure(page)
    };
    Some(Observation {
        backing: page.shared.clone(),
        version: page.version,
        written: page.shared.written.each_ref().map(|g| g.load(Relaxed)),
        clean,
    })
}

impl Observation {
    pub(crate) fn stable(&self, after: &Self) -> u16 {
        if !Arc::ptr_eq(&self.backing, &after.backing) || self.version != after.version {
            return 0;
        }
        let same = (0..PARTS)
            .filter(|&part| self.written[part] == after.written[part])
            .fold(0, |mask, part| mask | (1 << part));
        self.clean & after.clean & same
    }
}

// --- Backing versions for VERFAST and BATCH. With both off, no slots are
// allocated and `unpublish` only looks for an existing slot. ---
//
// A per-Key version, published lock-free per view block. Invariants
// (ARCH2-VERSION-FASTPATH-1.md):
// 1. complete invalidation: every mutation that can turn a clean answer dirty
//    calls [`bump`] (or [`unpublish`]) in its own critical section. The sites
//    are named by [`Site`]; the tests plant each one away and must fail.
// 2. stable identity: the slot holds the FULL Key with the version under a
//    seqlock; a reader compares both, and a republish between its two reads
//    sends it to the lock. Versions come from one process-wide source and are
//    never reused, so a reused Key never revalidates an old cached version.
// 3. publication: the slot is written with Release under the guards' lock and
//    read with Acquire. The fast path asserts only "unchanged since the cached
//    snapshot"; the caller's epoch/submission rules (watch/epoch.rs) apply to
//    every take exactly as before, and with the canary on nothing is skipped.
//
// Mutations that need no bump, and why: a consumer's `taken` rising
// ([`consumed`]) and a consumer being added, its `last_ask` or `wanted` changing
// (snapshot_in): they only touch the asking copy's own consumer and only move
// it toward clean; a cached entry is only made from a clean take, and a consumer
// leaves only by prune (bumps) or a mapping change (unpublishes). The journal's
// `g.clean` insert (journal_report) is guard state the snapshot never reads.

/// The mutation sites that move a Key's version, so a test can plant one away.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Site {
    /// [`invalidate`]: cap, join, fallback, and every [`advance`] (told write,
    /// part open, whole open, re-arm close), ahead of PUBLISHED being cleared.
    Invalidate,
    /// [`Backings::forget`]: a backing that keeps other views owes them WHOLE.
    ForgetSurvivor,
    /// [`Backings::forget`]: a view detached by a mapping change (and the single
    /// view collapsed after it).
    Forget,
    /// [`join`]: a view newly shown for a Key.
    Join,
    /// [`prune`]: a consumer let go as dead or idle.
    Prune,
}

#[cfg(test)]
thread_local! {
    static PLANT: std::cell::Cell<Option<Site>> = const { std::cell::Cell::new(None) };
    static NO_SEQLOCK: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static BETWEEN: std::cell::RefCell<Option<Box<dyn FnOnce()>>> = const { std::cell::RefCell::new(None) };
}

/// Tests (must-fail plants): skip one mutation site's bump on this thread.
#[cfg(test)]
pub(crate) fn test_plant(site: Option<Site>) {
    PLANT.with(|p| p.set(site));
}

/// Tests (must-fail plant): drop the seqlock's re-check.
#[cfg(test)]
pub(crate) fn test_no_seqlock(on: bool) {
    NO_SEQLOCK.with(|p| p.set(on));
}

/// Tests: run `hook` between a reader's identity read and its version read.
#[cfg(test)]
pub(crate) fn test_between(hook: Box<dyn FnOnce()>) {
    BETWEEN.with(|b| *b.borrow_mut() = Some(hook));
}

#[cfg(test)]
fn planted(site: Site) -> bool {
    PLANT.with(|p| p.get()) == Some(site)
}

/// The one source of versions. Only advanced under the guards' lock.
static VERSIONS: AtomicU64 = AtomicU64::new(0);

/// A view block's published (Key, version) under a seqlock (odd `seq`: being
/// written). Version 0 means the view shows no tracked backing.
struct Slot {
    seq: AtomicU64,
    section: AtomicU64,
    offset: AtomicU64,
    version: AtomicU64,
}

/// Slots of 1 GiB of address space (16 Ki blocks, 512 KiB), made when first
/// published and never let go (as [`super::Bits`]).
const SLOTS: usize = 1 << 14;
/// 128 TiB of blocks, what a process has.
const PIECES: usize = 1 << 17;
static TABLE: [AtomicPtr<Slot>; PIECES] = [const { AtomicPtr::new(std::ptr::null_mut()) }; PIECES];

fn slot(block: usize, make: bool) -> Option<&'static Slot> {
    let place = TABLE.get(block / SLOTS)?;
    let mut piece = place.load(Acquire);
    if piece.is_null() {
        if !make {
            return None;
        }
        let fresh: Box<[Slot]> = (0..SLOTS)
            .map(|_| Slot {
                seq: AtomicU64::new(0),
                section: AtomicU64::new(0),
                offset: AtomicU64::new(0),
                version: AtomicU64::new(0),
            })
            .collect();
        let fresh = Box::into_raw(fresh) as *mut Slot;
        piece = match place.compare_exchange(std::ptr::null_mut(), fresh, Release, Acquire) {
            Ok(_) => fresh,
            Err(theirs) => {
                // SAFETY: made just now from a boxed slice of SLOTS slots, and
                // another thread's piece is in place.
                drop(unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(fresh, SLOTS)) });
                theirs
            }
        };
    }
    // SAFETY: a piece of SLOTS slots, published above or by another thread, and
    // never freed.
    Some(unsafe { &*piece.add(block % SLOTS) })
}

/// Write a view's slot. Only under the guards' lock (one writer at a time).
fn publish(view: usize, key: Key, version: u64) {
    let Some(slot) = slot(view, version != 0) else {
        return;
    };
    let seq = slot.seq.load(Relaxed);
    slot.seq.store(seq + 1, Relaxed);
    fence(Release);
    slot.section.store(key.0 as u64, Relaxed);
    slot.offset.store(key.1, Relaxed);
    slot.version.store(version, Relaxed);
    slot.seq.store(seq + 2, Release);
}

/// The view shows no tracked backing any more (or not the one it showed).
fn unpublish(view: usize, _site: Site) {
    #[cfg(test)]
    if planted(_site) {
        return;
    }
    publish(view, (0, 0), 0);
}

/// A new version for `key`, mirrored into the slot of every view that shows it.
fn bump(b: &mut Backings, key: Key, _site: Site) {
    if !crate::arch2::verfast() && !crate::shadow::arch2_batch() {
        return;
    }
    #[cfg(test)]
    if planted(_site) {
        return;
    }
    let Backings { pages, views, .. } = b;
    let Some(page) = pages.get_mut(&key) else {
        return;
    };
    let version = VERSIONS.fetch_add(1, Relaxed) + 1;
    page.version = version;
    for &view in page.exposed.keys() {
        if views.get(&view) == Some(&key) {
            publish(view, key, version);
        }
    }
}

/// Whether `block` still shows `key` at `version`, without the guards' lock.
/// `Err` is the miss reason (an `crate::arch2::VF_*` index).
fn unchanged(block: usize, key: Key, version: u64) -> Result<(), usize> {
    use crate::arch2::{VF_FIRST, VF_IDENTITY, VF_SEQLOCK, VF_VERSION};
    if version == 0 {
        return Err(VF_FIRST);
    }
    let Some(slot) = slot(block, false) else {
        return Err(VF_IDENTITY);
    };
    let seq = slot.seq.load(Acquire);
    if seq & 1 != 0 {
        return Err(VF_SEQLOCK);
    }
    let shown = (slot.section.load(Relaxed) as usize, slot.offset.load(Relaxed));
    #[cfg(test)]
    if let Some(hook) = BETWEEN.with(|b| b.borrow_mut().take()) {
        hook();
    }
    let now = slot.version.load(Relaxed);
    fence(Acquire);
    #[cfg(test)]
    let checked = !NO_SEQLOCK.with(|p| p.get());
    #[cfg(not(test))]
    let checked = true;
    if checked && slot.seq.load(Relaxed) != seq {
        return Err(VF_SEQLOCK);
    }
    if now == 0 || shown != key {
        return Err(VF_IDENTITY);
    }
    if now != version {
        return Err(VF_VERSION);
    }
    Ok(())
}

/// One copy's clean snapshots, by view block: what it may skip without the lock.
struct Cached {
    key: Key,
    version: u64,
    requested: u16,
    eligible: u16,
    stamp: Arc<AtomicU64>,
}

#[derive(Clone, Copy)]
pub(crate) struct HitStamp {
    key: Key,
    version: u64,
}

/// The canary re-check of one fast hit ([`VerCache::recheck`]).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Recheck {
    /// The locked path also answers clean.
    Agree,
    /// The slot still validates under the lock, the locked path owes the block:
    /// a missed bump.
    Stale,
    /// The backing identity or version changed: not judged.
    Raced,
}

/// ARCH2-VERFAST: a copy's cache of its clean snapshots. A LEAF mutex: never
/// held while another lock is taken (the guards' lock in particular).
#[derive(Default)]
pub(crate) struct VerCache(Mutex<HashMap<usize, Cached>>);

impl VerCache {
    fn map(&self) -> std::sync::MutexGuard<'_, HashMap<usize, Cached>> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// For each `(block, range)`: true when this copy's last clean snapshot of
    /// the block still stands (the same Key at the same version, for no more
    /// parts than it covered). A hit refreshes the consumer's last ask and
    /// supplies its stamp to the observer while the cache lock is held.
    pub(crate) fn clean(
        &self,
        span: (usize, usize),
        items: &[(usize, (usize, usize))],
        mut on_hit: impl FnMut(usize, HitStamp),
    ) -> Vec<bool> {
        use crate::arch2::{VF_FIRST, VF_HIT, note_verfast};
        let map = self.map();
        let frame = crate::frame::current();
        items
            .iter()
            .enumerate()
            .map(|(index, &(block, range))| {
                let Some(cached) = map.get(&block) else {
                    note_verfast(VF_FIRST);
                    return false;
                };
                let requested = parts_of(block, range.0, range.1);
                let eligible = covers_parts(block, span, range);
                if requested & !cached.requested != 0 || eligible & !cached.eligible != 0 {
                    note_verfast(VF_FIRST);
                    return false;
                }
                match unchanged(block, cached.key, cached.version) {
                    Ok(()) => {
                        cached.stamp.fetch_max(frame, Relaxed);
                        note_verfast(VF_HIT);
                        on_hit(index, HitStamp { key: cached.key, version: cached.version });
                        true
                    }
                    Err(miss) => {
                        note_verfast(miss);
                        false
                    }
                }
            })
            .collect()
    }

    /// ARCH2-VERFAST canary (review P1-2): re-check a fast hit of `block` for
    /// `range` against the locked snapshot. Under the guards' lock no publisher
    /// runs, so the slot shows the state of the last finished critical section:
    /// if it STILL validates the cached (Key, version) while the locked answer
    /// owes the block, a mutation skipped its bump (`Stale`, a correctness
    /// failure, counted, never a pass). A stamp change before or during the
    /// snapshot leaves the original hit unjudged (`Raced`).
    pub(crate) fn recheck(
        stamp: HitStamp,
        lifetime: &Arc<()>,
        block: usize,
        span: (usize, usize),
        range: (usize, usize),
    ) -> Recheck {
        let mut g = super::arch2_guards(Cost::TakeLock);
        if unchanged(block, stamp.key, stamp.version).is_err() {
            return Recheck::Raced;
        }
        let clean = snapshot_in(&mut g, lifetime, block, span, range).is_some_and(|s| s.dirty == 0);
        // Snapshot maintenance can also move the version under this lock.
        if unchanged(block, stamp.key, stamp.version).is_err() {
            Recheck::Raced
        } else if clean {
            Recheck::Agree
        } else {
            Recheck::Stale
        }
    }

    /// Keep a snapshot taken under the lock if it was clean for this copy (no
    /// part owed, nothing exposed, no fallback), else forget the block's entry.
    pub(crate) fn keep(&self, block: usize, snapshot: Option<&Snapshot>) {
        let mut map = self.map();
        match snapshot {
            Some(s) if s.version != 0 && s.closed && !s.fallback && s.dirty == 0 && s.stamp.is_some() => {
                map.insert(
                    block,
                    Cached {
                        key: s.key,
                        version: s.version,
                        requested: s.requested,
                        eligible: s.covered,
                        stamp: s.stamp.clone().unwrap(),
                    },
                );
            }
            _ => {
                map.remove(&block);
            }
        }
    }
}

/// Tests: publish a slot as a remap would.
#[cfg(test)]
pub(crate) fn test_publish(block: usize, key: Key, version: u64) {
    publish(block, key, version);
}

/// Tests: the (Key, version) a snapshot carries.
#[cfg(test)]
pub(crate) fn test_version(snapshot: &Snapshot) -> (Key, u64) {
    (snapshot.key, snapshot.version)
}

/// Tests: cap the block's backing as an alias walk past its limit does.
#[cfg(test)]
pub(super) fn test_cap(g: &mut Guards, block: usize) {
    let key = g.arch2_backing.views[&block];
    join(g, key, None);
}

/// Tests: show the block's backing at one more view block, as a new mapping does
/// (writable, so WHOLE exposed; with `closed`, then set as read-only as the
/// rig's views are, before anything is cached).
#[cfg(test)]
pub(super) fn test_join(g: &mut Guards, block: usize, extra: usize, closed: bool) {
    let key = g.arch2_backing.views[&block];
    let mut shown: Vec<usize> = g.arch2_backing.pages[&key].exposed.keys().map(|&v| v * BLOCK).collect();
    shown.push(extra * BLOCK);
    join(g, key, Some(shown));
    if closed {
        let page = g.arch2_backing.pages.get_mut(&key).unwrap();
        page.exposed.insert(extra, 0);
        note_open(page);
    }
}

#[cfg(test)]
pub(super) fn test_generations(lifetime: &Arc<()>, block: usize, part: usize) -> (u64, u64) {
    let g = super::guards();
    let page = &g.arch2_backing.pages[&g.arch2_backing.views[&block]];
    (
        page.shared.written[part].load(Relaxed),
        page.consumers[&(Arc::as_ptr(lifetime) as u64, block)].taken[part].load(Relaxed),
    )
}
