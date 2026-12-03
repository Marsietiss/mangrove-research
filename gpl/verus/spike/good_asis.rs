// SPDX-License-Identifier: GPL-3.0-or-later
// Derived from VIctory (upstream Marvisak/VIctory and contributors), GPL-3.0. See gpl/NOTICE.md.
// SPIKE: production body VERBATIM from shadow.rs:1370-1372 @ 9207eb3,
// wrapped in verus! with a specification attached. No extra external specs.
// Question: does it verify as-is? (expected: is_some_and has no vstd spec)
use vstd::prelude::*;

fn main() {}

verus! {

const L0_DMA_MIN: u64 = 16 << 20;

fn l0_span_allowed(start: u64, len: u64) -> (b: bool)
    ensures
        b == (len >= L0_DMA_MIN && start as int + len as int <= 0x1_0000_0000),
{
    len >= L0_DMA_MIN && start.checked_add(len).is_some_and(|end| end <= (1 << 32))
}

} // verus!
