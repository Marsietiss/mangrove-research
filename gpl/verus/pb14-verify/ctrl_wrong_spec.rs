// SPDX-License-Identifier: GPL-3.0-or-later
// Derived from VIctory (upstream Marvisak/VIctory and contributors), GPL-3.0. See gpl/NOTICE.md.
// MUST FAIL control on the HARNESS: correct production-equivalent body but a
// deliberately WRONG specification (drops the 4 GiB bound from span_ok_math).
// If this passed, the checker would not be relating body to spec and the
// verification proves nothing. Same proof hints as the good variant.
#[cfg(verus)]
use vstd::prelude::*;

#[cfg(verus)]
verus! {
    // WRONG SPEC: the 2^32 bound is dropped.
    pub open spec fn span_ok_math(start: int, len: int) -> bool {
        len >= 0x100_0000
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
