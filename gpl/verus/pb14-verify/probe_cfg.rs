// SPDX-License-Identifier: GPL-3.0-or-later
// Derived from VIctory (upstream Marvisak/VIctory and contributors), GPL-3.0. See gpl/NOTICE.md.
// Probe: does the Verus driver set --cfg verus?
// If yes, the cfg(verus) block is active and we get "1 verified".
// If no, the block is gated out and we get "0 verified".
#[cfg(verus)]
use vstd::prelude::*;

#[cfg(verus)]
verus! {
    proof fn cfg_is_set() {
        assert(1int + 1 == 2);
    }
}

fn main() {}
