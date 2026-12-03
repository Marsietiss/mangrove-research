// SPDX-License-Identifier: GPL-3.0-or-later
// Derived from VIctory (upstream Marvisak/VIctory and contributors), GPL-3.0. See gpl/NOTICE.md.
// Positive control (both-witnesses rule): the architectural spec admits an
// exclusive end of exactly 2^32, and refuses one-past, overflow, and a length
// below the 16 MiB floor. This is the same boundary_witness embedded in the
// production module; isolated here for a dedicated log.
#[cfg(verus)]
use vstd::prelude::*;

#[cfg(verus)]
verus! {
    pub open spec fn span_ok_math(start: int, len: int) -> bool {
        len >= 0x100_0000 && start + len <= 0x1_0000_0000
    }

    proof fn boundary_witness() {
        // exclusive end exactly 2^32 is admitted (start = 2^32 - 16MiB, len = 16MiB)
        assert(span_ok_math(0x1_0000_0000int - 0x100_0000int, 0x100_0000int));
        // one past 2^32 is refused
        assert(!span_ok_math(0x1_0000_0000int - 0x100_0000int, 0x100_0000int + 1));
        // overflowing start + len is refused
        assert(!span_ok_math(1int, u64::MAX as int));
        // a length below the floor is refused
        assert(!span_ok_math(0int, 0x100_0000int - 1));
    }
}
