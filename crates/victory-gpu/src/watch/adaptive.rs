use crate::arch2::{self, Cost};
use std::collections::BTreeMap;
use std::sync::OnceLock;
use std::time::Instant;

const REFAULT_MS: u32 = 8;
/// The whole-open hold's base (`VICTORY_ARCH2_COOLDOWN_MS`, 32 unless given) and
/// its doubling cap (`VICTORY_ARCH2_MAX_STRIKES`, 6 unless given: up to 64x).
/// Measured 2026-12-04 (run 20261204-000724, EPOCH_DIFF): 96.5-99.3% of the
/// blocks re-read in every epoch were byte-identical to the previous epoch's
/// read; the hold, not the title, made them dirty.
fn cooldown_ms() -> u32 {
    static V: OnceLock<u32> = OnceLock::new();
    *V.get_or_init(|| std::env::var("VICTORY_ARCH2_COOLDOWN_MS").ok().and_then(|v| v.trim().parse().ok()).filter(|&v: &u32| v >= 1).unwrap_or(32))
}

fn max_strikes() -> u8 {
    static V: OnceLock<u8> = OnceLock::new();
    *V.get_or_init(|| std::env::var("VICTORY_ARCH2_MAX_STRIKES").ok().and_then(|v| v.trim().parse().ok()).filter(|&v: &u8| v <= 6).unwrap_or(6))
}
const DENSE_PARTS: u32 = 8;

#[derive(Default)]
struct Heat {
    armed: [u32; super::PARTS],
    until: [u32; super::PARTS],
    strikes: [u8; super::PARTS],
    whole_until: u32,
    whole_strikes: u8,
}

pub(super) struct Adaptive(BTreeMap<usize, Heat>);

impl Adaptive {
    pub(super) const fn new() -> Self {
        Self(BTreeMap::new())
    }

    pub(super) fn forget(&mut self, range: std::ops::Range<usize>) {
        let gone: Vec<_> = self.0.range(range).map(|(&block, _)| block).collect();
        for block in gone {
            self.0.remove(&block);
        }
    }

    pub(super) fn armed(&mut self, block: usize, mask: u16) {
        if mask == 0 {
            return;
        }
        let now = now();
        let heat = self.0.entry(block).or_default();
        for part in super::BitsOf(u64::from(mask)) {
            heat.armed[part] = now;
            if heat.until[part] != 0 && !before(now, heat.until[part]) {
                heat.until[part] = 0;
                arch2::count(Cost::Cooled, 1);
            }
        }
    }

    /// Called only on a real write fault. A quick fault after a probationary
    /// close restarts the delay, up to 2 seconds.
    pub(super) fn fault(&mut self, block: usize, part: usize) -> bool {
        let Some(heat) = self.0.get_mut(&block) else {
            return false;
        };
        let now = now();
        let armed = std::mem::take(&mut heat.armed[part]);
        if armed != 0 && now.wrapping_sub(armed) <= REFAULT_MS {
            let n = &mut heat.strikes[part];
            heat.until[part] = deadline(now, *n);
            *n = n.saturating_add(1);
            arch2::count(Cost::Refault, 1);
        } else if armed != 0 {
            heat.strikes[part] = 0;
        }
        hot(heat, now).count_ones() >= DENSE_PARTS
    }

    /// The part budget is exhausted. Whole-open once and leave the block
    /// writable for long enough to amortize the protection changes.
    pub(super) fn escalate(&mut self, block: usize) {
        let heat = self.0.entry(block).or_default();
        let now = now();
        if heat.whole_until == 0 || now.wrapping_sub(heat.whole_until) > cooldown_ms() * 8 {
            heat.whole_strikes = 0;
        }
        heat.whole_until = deadline(now, heat.whole_strikes);
        heat.whole_strikes = heat.whole_strikes.saturating_add(1);
        arch2::count(Cost::Whole, 1);
    }

    pub(super) fn close_mask(&self, block: usize, exposed: u16) -> u16 {
        let Some(heat) = self.0.get(&block) else {
            return exposed;
        };
        let now = now();
        if before(now, heat.whole_until) {
            return 0;
        }
        let kept = exposed & hot(heat, now);
        if kept != 0 {
            arch2::count(Cost::Hot, u64::from(kept.count_ones()));
        }
        exposed & !kept
    }

    pub(super) fn cold_faults(&self, block: usize, exposed: u16) -> u8 {
        let hot = self.0.get(&block).map_or(0, |heat| hot(heat, now()));
        (exposed & !hot).count_ones() as u8
    }

    pub(super) fn whole_history(&self, block: usize) -> bool {
        self.0.get(&block).is_some_and(|heat| heat.whole_until != 0)
    }
}

fn hot(heat: &Heat, now: u32) -> u16 {
    (0..super::PARTS)
        .filter(|&part| before(now, heat.until[part]))
        .fold(0, |mask, part| mask | (1 << part))
}

fn before(now: u32, deadline: u32) -> bool {
    deadline != 0 && (now.wrapping_sub(deadline) as i32) < 0
}

fn deadline(now: u32, strikes: u8) -> u32 {
    now.wrapping_add(cooldown_ms() << strikes.min(max_strikes())).max(1)
}

fn now() -> u32 {
    #[cfg(test)]
    if let Some(now) = TEST_CLOCK.get() {
        return now;
    }
    static START: OnceLock<Instant> = OnceLock::new();
    (START.get_or_init(Instant::now).elapsed().as_millis() as u32)
        .wrapping_add(1)
        .max(1)
}

#[cfg(test)]
thread_local! {
    pub(super) static TEST_CLOCK: std::cell::Cell<Option<u32>> = const { std::cell::Cell::new(None) };
}
