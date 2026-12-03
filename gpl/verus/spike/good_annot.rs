// SPDX-License-Identifier: GPL-3.0-or-later
// Derived from VIctory (upstream Marvisak/VIctory and contributors), GPL-3.0. See gpl/NOTICE.md.
// SPIKE: production EXEC body textually unchanged (same tokens, same order),
// with GHOST insertions only:
//   1. assume_specification for Option::is_some_and (NEW trusted assumption).
//      SOUND for any F: the real result of f(v) must satisfy f's ensures,
//      in both directions. For an equality-ensures closure this yields the
//      full equivalence. Still an audited external assumption (assume_spec).
//   2. an ensures annotation on the production closure (erased at compile)
//   3. a bit_vector proof hint for the shift constant (erased at compile)
use vstd::prelude::*;

fn main() {}

verus! {

const L0_DMA_MIN: u64 = 16 << 20;

// ARCHITECTURAL SPEC over unbounded integers (the Lean-side contract shape).
pub open spec fn span_ok_math(start: int, len: int) -> bool {
    len >= 0x100_0000 && start + len <= 0x1_0000_0000
}

pub assume_specification<T, F: FnOnce(T) -> bool>[ Option::<T>::is_some_and ](
    opt: Option<T>, f: F) -> (b: bool)
    requires
        opt.is_some() ==> f.requires((opt.unwrap(),)),
    ensures
        opt.is_none() ==> !b,
        opt.is_some() && b ==> f.ensures((opt.unwrap(),), true),
        opt.is_some() && !b ==> f.ensures((opt.unwrap(),), false),
;

fn l0_span_allowed(start: u64, len: u64) -> (b: bool)
    ensures
        b == span_ok_math(start as int, len as int),
{
    proof {
        assert((1u64 << 32) == 0x1_0000_0000u64) by (bit_vector);
        assert(L0_DMA_MIN == 0x100_0000u64) by (bit_vector);
    }
    len >= L0_DMA_MIN && start.checked_add(len).is_some_and(|end| -> (res: bool)
        ensures res == (end <= (1u64 << 32))
    {
        end <= (1 << 32)
    })
}

} // verus!
