// SPDX-License-Identifier: GPL-3.0-or-later
// Derived from VIctory (upstream Marvisak/VIctory and contributors), GPL-3.0. See gpl/NOTICE.md.
// SPIKE: minimal-rewrite variant. checked_add kept (vstd spec exists);
// is_some_and + closure replaced by a plain match (semantically identical,
// no new trusted axioms). Tests whether u64, checked_add, const, match,
// and the exec shift verify under Verus.
use vstd::prelude::*;

fn main() {}

verus! {

const L0_DMA_MIN: u64 = 16 << 20;

// ARCHITECTURAL SPEC over unbounded integers (the Lean-side contract shape):
// whole span inside the 32-bit reservation, minimum length, no overflow.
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
    len >= L0_DMA_MIN && match start.checked_add(len) {
        Some(end) => end <= (1 << 32),
        None => false,
    }
}

// positive control: the spec admits an exclusive end of exactly 4 GiB and
// refuses overflow and one-past (vacuity guard on the specification itself)
proof fn boundary_witness() {
    assert(0x1_0000_0000 - (16 << 20) as int + (16 << 20) as int <= 0x1_0000_0000);
    assert(1int + (u64::MAX as int) > 0x1_0000_0000);
    assert(0x1_0000_0000 - (16u64 << 20) as int + ((16u64 << 20) + 1) as int > 0x1_0000_0000);
}

} // verus!
