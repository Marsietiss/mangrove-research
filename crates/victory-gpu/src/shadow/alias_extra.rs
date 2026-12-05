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

static STATS: [AtomicU64; 6] = [const { AtomicU64::new(0) }; 6];

/// Why a structured view fell back (FULL-ARCH-1, MAX 12-05: run 183354 had 42362 looked = 42362 fallback,
/// 0 created, reasons lumped): 0 remapping, 1 no section cover, 2 past the section / section not 64 KiB,
/// 3 not GPU-read-only, 4 no placement origin for the stride, 5 raw view bias, 6 heap open failed,
/// 7 heap retiring, 8 placement failed, 9 placement epoch moved, 10 late submission on, 11 len/stride shape.
static REFUSED: [AtomicU64; 12] = [const { AtomicU64::new(0) }; 12];

pub(crate) struct Refuse;

impl Refuse {
    pub(crate) fn no<T>(why: usize) -> Option<T> {
        REFUSED[why].fetch_add(1, Relaxed);
        None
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
    if crate::host::late() || len == 0 || stride == 0 || !len.is_multiple_of(u64::from(stride)) {
        STATS[1].fetch_add(1, Relaxed);
        REFUSED[if crate::host::late() { 10 } else { 11 }].fetch_add(1, Relaxed);
        return (None, None);
    }
    let mut views = VIEWS.lock().unwrap_or_else(|e| e.into_inner());
    let current = epoch();
    if views.0 != current {
        views.0 = current;
        views.1.clear();
    }
    let key = (address, len, stride, require_raw);
    let shadow = views.1.entry(key).or_insert_with(|| {
        let (placed, made, placement_epoch) = super::arch1_section::extra_buffer(
            &crate::host::host()?.device, address as usize, len as usize, stride, require_raw,
        )?;
        if placement_epoch != current {
            return Refuse::no(9);
        }
        STATS[2].fetch_add(u64::from(made), Relaxed);
        crate::inplace::counted(true, len);
        Some(Arc::new(Shadow::placed(placed, address, len, true)))
    });
    if shadow.is_some() {
        STATS[3].fetch_add(1, Relaxed);
        STATS[4].fetch_add(len, Relaxed);
    } else {
        STATS[1].fetch_add(1, Relaxed);
    }
    (shadow.clone(), Some(current))
}

pub(crate) fn line(frames: f64) {
    if !enabled() {
        return;
    }
    let [looked, fallback, created, served, bytes, bound] = STATS.each_ref().map(|n| n.swap(0, Relaxed));
    let refused: [u64; 12] = REFUSED.each_ref().map(|n| n.swap(0, Relaxed));
    tracing::info!(looked, fallback, created, served, bound, ?refused, view_mib = bytes as f64 / (1048576.0 * frames.max(1.0)),
        "alias extra buffers: structured view coverage since the last frame line");
}

/// (Heap placement offset, descriptor byte offset). Inspect at most one
/// period of the congruence, so an address with no solution also ends quickly.
pub(super) fn origin(offset: u64, stride: u32) -> Option<(u64, u64)> {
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
