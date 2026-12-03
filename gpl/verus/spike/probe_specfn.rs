// SPDX-License-Identifier: GPL-3.0-or-later
// Derived from VIctory (upstream Marvisak/VIctory and contributors), GPL-3.0. See gpl/NOTICE.md.
// PROBE: does the open spec fn unfold to the inline arithmetic?
use vstd::prelude::*;

fn main() {}

verus! {

pub open spec fn span_ok_math(start: int, len: int) -> bool {
    len >= 0x100_0000 && start + len <= 0x1_0000_0000
}

proof fn unfold_test(start: u64, len: u64) {
    assert(span_ok_math(start as int, len as int)
        == (len as int >= 0x100_0000 && start as int + len as int <= 0x1_0000_0000));
}

} // verus!
