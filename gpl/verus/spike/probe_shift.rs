// SPDX-License-Identifier: GPL-3.0-or-later
// Derived from VIctory (upstream Marvisak/VIctory and contributors), GPL-3.0. See gpl/NOTICE.md.
// PROBE: is the exec shift (1 << 32) the culprit? Test its spec value and a
// closure with a literal bound instead of a shift.
use vstd::prelude::*;

fn main() {}

verus! {

proof fn shift_value() {
    assert((1u64 << 32) == 0x1_0000_0000u64);
}

proof fn closure_literal() {
    let g = |end: u64| end <= 0x1_0000_0000u64;
    assert(g.ensures((0x1_0000_0000u64,), true));
    assert(!g.ensures((0x1_0000_0001u64,), true));
}

} // verus!
