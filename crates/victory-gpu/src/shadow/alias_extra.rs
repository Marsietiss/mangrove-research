//! Structured views that need their own element origin over a shared heap.

use super::Shadow;
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, Mutex, RwLockReadGuard};

const ALIGNMENT: u64 = 64 << 10;

victory_core::launch_var!("VICTORY_ALIAS_EXTRA_BUFFERS", "", "Bind misaligned structured read views through extra buffers over the same backing heap. Unset/0 = off");

pub(crate) fn enabled() -> bool {
    static ENABLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ENABLED.get_or_init(|| std::env::var_os("VICTORY_ALIAS_EXTRA_BUFFERS").is_some_and(|value| value == "1"))
}

static STATS: [AtomicU64; 7] = [const { AtomicU64::new(0) }; 7];

/// Why a structured view fell back (FULL-ARCH-1, MAX 12-05: run 183354 had 42362 looked = 42362 fallback,
/// 0 created, reasons lumped): 0 remapping, 1 no section cover, 2 past the section / section not 64 KiB,
/// 3 not GPU-read-only, 4 no placement origin for the stride, 5 raw view bias, 6 heap open failed,
/// 7 heap retiring, 8 placement failed, 9 placement epoch moved, 10 late submission on, 11 len/stride shape.
/// Reason 1 split (run 191543: 218-280 views, all reason 1 or 0): 1 no view holds the first byte, outside the
/// heap twin; 12 inside the heap twin's private heap and the twin did not place it (its mode/class rule); 13 holes
/// (views hold a part only); 14 scattered (views of more than one place).
static REFUSED: [AtomicU64; 15] = [const { AtomicU64::new(0) }; 15];

pub(crate) struct Refuse;

thread_local! {
    /// The last reason [`Refuse::no`] counted on this thread.
    static LAST: std::cell::Cell<usize> = const { std::cell::Cell::new(usize::MAX) };
}

impl Refuse {
    pub(crate) fn no<T>(why: usize) -> Option<T> {
        REFUSED[why].fetch_add(1, Relaxed);
        LAST.with(|last| last.set(why));
        None
    }

    /// A refusal that a later look may not meet (0: a remap held the lock;
    /// 9: the epoch moved while placing). Not kept for the epoch: run 191543
    /// refused 37-86 views a second on 0, each then on the copy path until the
    /// next remap.
    fn passing() -> bool {
        LAST.with(|last| matches!(last.get(), 0 | 9))
    }
}

type ViewKey = (u64, u64, u32, bool);
pub(crate) type Epoch = (u64, u64);

pub(crate) fn epoch() -> Epoch {
    (crate::watch::remap_epoch(), crate::memclass::generation())
}

/// Pin both results for a mapping epoch. Descriptor creation and copy
/// preparation must never disagree because a remap briefly owns the lock.
static VIEWS: Mutex<(Epoch, BTreeMap<ViewKey, Option<Arc<Shadow>>>)> = Mutex::new(((0, 0), BTreeMap::new()));

/// Hold physical mappings stable from the last descriptor refresh through
/// completion of the synchronous submission that consumes those slots.
pub(crate) fn submitting() -> Option<RwLockReadGuard<'static, ()>> {
    (enabled() && !crate::host::late()).then(super::arch1_section::hold_mapping)
}

pub(crate) fn bound() {
    STATS[5].fetch_add(1, Relaxed);
}

/// (An in-place view of the bytes, the mapping epoch that it resolved).
/// The synchronous host path keeps the title's completion behind GPU reads.
/// The section owns the reusable resource and `Shadow` retains the heap.
pub(crate) fn view(address: u64, len: u64, stride: u32, require_raw: bool) -> (Option<Arc<Shadow>>, Option<Epoch>) {
    if !enabled() {
        return (None, None);
    }
    STATS[0].fetch_add(1, Relaxed);
    if len == 0 || stride == 0 || !len.is_multiple_of(u64::from(stride)) {
        STATS[1].fetch_add(1, Relaxed);
        REFUSED[11].fetch_add(1, Relaxed);
        return (None, None);
    }
    // Two admission paths (user 12-05). The heap twin's private heap: no
    // section covers it, and the card reads the twin there already.
    if crate::heap_twin::private_heap(address as usize, len as usize) {
        return twin_view((address, len, stride, require_raw));
    }
    // Late submission: a section view needs the remap hold of a synchronous
    // submission ([`submitting`]). A view in the heap twin does not: it reads
    // the twin's bytes, which the twin's own syncs and waits keep ordered
    // under late submission (FA-TWIN-SYNC-2, O1-O4), as for the twin's
    // buffers. (The twin is private only when admitted: VICTORY_TWIN_LATE=0
    // refuses it under late submission, and then this refuses too.)
    if crate::host::late() && !crate::heap_twin::private_heap(address as usize, len as usize) {
        STATS[1].fetch_add(1, Relaxed);
        REFUSED[10].fetch_add(1, Relaxed);
        return (None, None);
    }
    let mut views = VIEWS.lock().unwrap_or_else(|e| e.into_inner());
    let current = epoch();
    if views.0 != current {
        views.0 = current;
        views.1.clear();
    }
    let key = (address, len, stride, require_raw);
    let shadow = match views.1.get(&key) {
        Some(known) => known.clone(),
        None => {
            LAST.with(|last| last.set(usize::MAX));
            let made_now = (|| {
                let (placed, made, placement_epoch) = super::arch1_section::extra_buffer(
                    &crate::host::host()?.device, address as usize, len as usize, stride, require_raw,
                )?;
                if placement_epoch != current {
                    return Refuse::no(9);
                }
                STATS[2].fetch_add(u64::from(made), Relaxed);
                crate::inplace::counted(true, len);
                Some(Arc::new(Shadow::placed(placed, address, len, true)))
            })();
            // A passing refusal is asked again at the next look.
            if made_now.is_some() || !Refuse::passing() {
                views.1.insert(key, made_now.clone());
            }
            made_now
        }
    };
    if shadow.is_some() {
        STATS[3].fetch_add(1, Relaxed);
        STATS[4].fetch_add(len, Relaxed);
    } else {
        STATS[1].fetch_add(1, Relaxed);
    }
    (shadow.clone(), Some(current))
}

/// Twin views by key. Not cleared at a remap: a twin buffer lives as long as
/// the twin, and the twin's syncs keep its bytes whatever the title maps
/// (`crate::heap_twin`). Refusals are kept until the memory classes change.
static TWIN_VIEWS: Mutex<(u64, BTreeMap<ViewKey, Option<Arc<Shadow>>>)> = Mutex::new((0, BTreeMap::new()));

/// A structured view in the heap twin ([`crate::heap_twin::place_view`]).
/// A served view carries no mapping epoch, so its slot is never rebound
/// (`rebind_alias_slots` walks every epoch-carrying slot at every
/// submission: run 193252, 12.1 ms a frame with every view epoch-bound);
/// a refused one carries the epoch, so its slot is tried again.
fn twin_view(key: ViewKey) -> (Option<Arc<Shadow>>, Option<Epoch>) {
    let (address, len, stride, require_raw) = key;
    let mut views = TWIN_VIEWS.lock().unwrap_or_else(|e| e.into_inner());
    let generation = crate::memclass::generation();
    if views.0 != generation {
        views.0 = generation;
        views.1.retain(|_, served| served.is_some());
    }
    let shadow = views.1.entry(key).or_insert_with(|| {
        let placed = crate::heap_twin::place_view(address, len, stride).or_else(|| Refuse::no(12))?;
        if require_raw && !placed.bias.is_multiple_of(16) {
            return Refuse::no(5);
        }
        STATS[2].fetch_add(1, Relaxed);
        STATS[6].fetch_add(1, Relaxed);
        Some(Arc::new(Shadow::placed(placed, address, len, true)))
    }).clone();
    if shadow.is_some() {
        STATS[3].fetch_add(1, Relaxed);
        STATS[4].fetch_add(len, Relaxed);
        (shadow, None)
    } else {
        STATS[1].fetch_add(1, Relaxed);
        (None, Some(epoch()))
    }
}

pub(crate) fn line(frames: f64) {
    if !enabled() {
        return;
    }
    let [looked, fallback, created, served, bytes, bound, twin_made] = STATS.each_ref().map(|n| n.swap(0, Relaxed));
    let refused: [u64; 15] = REFUSED.each_ref().map(|n| n.swap(0, Relaxed));
    // served share of looks: the direct-read coverage of structured views.
    let served_pct = if looked == 0 { 0.0 } else { 100.0 * served as f64 / looked as f64 };
    tracing::info!(looked, fallback, created, served, served_pct, twin_made, bound, ?refused, view_mib = bytes as f64 / (1048576.0 * frames.max(1.0)),
        "alias extra buffers: structured view coverage since the last frame line");
}

/// (Heap placement offset, descriptor byte offset). Inspect at most one
/// period of the congruence, so an address with no solution also ends quickly.
pub(crate) fn origin(offset: u64, stride: u32) -> Option<(u64, u64)> {
    if stride == 0 || !stride.is_multiple_of(4) || stride > 2048 {
        return None;
    }
    let stride = u64::from(stride);
    let gcd = 1u64 << stride.trailing_zeros().min(ALIGNMENT.trailing_zeros());
    if !offset.is_multiple_of(gcd) {
        return None;
    }
    let mut at = offset / ALIGNMENT * ALIGNMENT;
    for _ in 0..stride / gcd {
        let bias = offset - at;
        if bias.is_multiple_of(stride) {
            return Some((at, bias));
        }
        at = at.checked_sub(ALIGNMENT)?;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Run 191543: refusal 0 (a remap held the lock) was kept for the
    /// epoch. Passing reasons (0, 9) must be asked again; every other reason
    /// is kept (the must-fail side: a lasting refusal reported as passing
    /// would re-ask the section registry on every look).
    #[test]
    fn passing_refusals_are_not_kept() {
        for why in [0, 9] {
            assert!(Refuse::no::<()>(why).is_none());
            assert!(Refuse::passing(), "reason {why} is passing");
        }
        for why in [1, 2, 3, 4, 5, 6, 7, 8, 12, 13, 14] {
            assert!(Refuse::no::<()>(why).is_none());
            assert!(!Refuse::passing(), "reason {why} is kept");
        }
    }

    #[test]
    fn alias_base_preserves_the_physical_byte_for_real_structured_strides() {
        for stride in [1580, 76, 100, 28] {
            let offset = 256 * ALIGNMENT + 12;
            let (base, bias) = origin(offset, stride).expect("an aligned placement exists");
            assert_ne!(base, offset / ALIGNMENT * ALIGNMENT);
            assert!(base.is_multiple_of(ALIGNMENT));
            assert!(bias.is_multiple_of(u64::from(stride)));
            assert_eq!(base + bias, offset);
        }
    }

    #[test]
    fn alias_base_rejects_an_impossible_residue_and_never_wraps_below_the_heap() {
        assert_eq!(origin(ALIGNMENT + 4, 24), None);
        assert_eq!(origin(4, 28), None);
        assert_eq!(origin(ALIGNMENT + 28, 28), Some((ALIGNMENT, 28)));
    }
}
