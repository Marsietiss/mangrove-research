// SPDX-License-Identifier: GPL-3.0-or-later
// Derived from VIctory (upstream Marvisak/VIctory and contributors), GPL-3.0. See gpl/NOTICE.md.
// SPIKE: production body VERBATIM + one NEW trusted external assumption:
// an assume_specification for Option::is_some_and (absent from vstd at this
// release). The spec below is tailored to expression-bodied closures whose
// inferred ensures is an equality (ret == body); for a general FnOnce with a
// weaker ensures it would be UNSOUND. Documented as an audited axiom.
use vstd::prelude::*;

fn main() {}

verus! {

const L0_DMA_MIN: u64 = 16 << 20;

pub assume_specification<T, F: FnOnce(T) -> bool>[ Option::<T>::is_some_and ](
    opt: Option<T>, f: F) -> (b: bool)
    requires
        opt.is_some() ==> f.requires((opt.unwrap(),)),
    ensures
        opt.is_none() ==> !b,
        opt.is_some() ==> (b == f.ensures((opt.unwrap(),), true)),
;

fn l0_span_allowed(start: u64, len: u64) -> (b: bool)
    ensures
        b == (len >= L0_DMA_MIN && start as int + len as int <= 0x1_0000_0000),
{
    len >= L0_DMA_MIN && start.checked_add(len).is_some_and(|end| end <= (1 << 32))
}

} // verus!
