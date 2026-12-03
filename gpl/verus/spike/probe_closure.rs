// SPDX-License-Identifier: GPL-3.0-or-later
// Derived from VIctory (upstream Marvisak/VIctory and contributors), GPL-3.0. See gpl/NOTICE.md.
// PROBE: what spec does Verus infer for the production closure
// |end| end <= (1 << 32) ? Each assert tests one hypothesis.
use vstd::prelude::*;

fn main() {}

verus! {

proof fn probe_eq() {
    let f = |end: u64| end <= (1u64 << 32);
    // hypothesis: ensures is ret == (end <= 4GiB), so ensures((v,), true) <=> v <= 4GiB
    assert(f.ensures((0x1_0000_0000u64,), true));
    assert(!f.ensures((0x1_0000_0001u64,), true));
}

} // verus!
