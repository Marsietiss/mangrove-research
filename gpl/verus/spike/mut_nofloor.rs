// SPDX-License-Identifier: GPL-3.0-or-later
// Derived from VIctory (upstream Marvisak/VIctory and contributors), GPL-3.0. See gpl/NOTICE.md.
// MUST FAIL mutant (d): the minimum-length floor dropped. A tiny span inside
// the reservation is wrongly admitted.
use vstd::prelude::*;

fn main() {}

verus! {

const L0_DMA_MIN: u64 = 16 << 20;

pub open spec fn span_ok_math(start: int, len: int) -> bool {
    len >= 0x100_0000 && start + len <= 0x1_0000_0000
}

fn l0_span_allowed(start: u64, len: u64) -> (b: bool)
    ensures
        b == span_ok_math(start as int, len as int),
{
    proof {
        assert((1u64 << 32) == 0x1_0000_0000u64) by (bit_vector);
        assert(L0_DMA_MIN == 0x100_0000u64) by (bit_vector);
    }
    match start.checked_add(len) {
        Some(end) => end <= (1 << 32),
        None => false,
    }
}

} // verus!
