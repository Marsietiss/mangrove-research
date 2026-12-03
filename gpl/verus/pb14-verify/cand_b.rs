// SPDX-License-Identifier: GPL-3.0-or-later
// Derived from VIctory (upstream Marvisak/VIctory and contributors), GPL-3.0. See gpl/NOTICE.md.
// Candidate B: full production-module shape (no main, pub(crate), boundary witness).
#[cfg(verus)]
use vstd::prelude::*;

#[cfg(verus)]
verus! {
    pub open spec fn span_ok_math(start: int, len: int) -> bool {
        len >= 0x100_0000 && start + len <= 0x1_0000_0000
    }

    proof fn boundary_witness() {
        assert(span_ok_math(0x1_0000_0000int - 0x100_0000int, 0x100_0000int));
        assert(!span_ok_math(0x1_0000_0000int - 0x100_0000int, 0x100_0000int + 1));
        assert(!span_ok_math(1int, u64::MAX as int));
        assert(!span_ok_math(0int, 0x100_0000int - 1));
    }
}

#[cfg(not(verus))]
macro_rules! proof { ($($tt:tt)*) => {}; }

#[cfg_attr(verus, verus_spec)]
pub const L0_DMA_MIN: u64 = 16 << 20;

#[cfg_attr(verus, verus_spec(b =>
    ensures b == span_ok_math(start as int, len as int),
))]
pub(crate) fn l0_span_allowed(start: u64, len: u64) -> bool {
    proof! {
        assert((1u64 << 32) == 0x1_0000_0000u64) by (bit_vector);
        assert(L0_DMA_MIN == 0x100_0000u64) by (bit_vector);
    }
    len >= L0_DMA_MIN && match start.checked_add(len) {
        Some(end) => end <= (1 << 32),
        None => false,
    }
}
