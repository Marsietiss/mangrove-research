// SPDX-License-Identifier: GPL-3.0-or-later
// Derived from VIctory (upstream Marvisak/VIctory and contributors), GPL-3.0. See gpl/NOTICE.md.
// MUST FAIL control on the HARNESS: correct production-equivalent body but a
// deliberately WRONG specification (drops the 4 GiB bound). If this passed,
// the checker would not be relating body to spec and the spike proves nothing.
use vstd::prelude::*;

fn main() {}

verus! {

const L0_DMA_MIN: u64 = 16 << 20;

fn l0_span_allowed(start: u64, len: u64) -> (b: bool)
    ensures
        b == (len >= L0_DMA_MIN),
{
    proof {
        assert((1u64 << 32) == 0x1_0000_0000u64) by (bit_vector);
    }
    len >= L0_DMA_MIN && match start.checked_add(len) {
        Some(end) => end <= (1 << 32),
        None => false,
    }
}

} // verus!
