// SPDX-License-Identifier: GPL-3.0-or-later
// Derived from VIctory (upstream Marvisak/VIctory and contributors), GPL-3.0. See gpl/NOTICE.md.
// Codegen-equivalence probe: the former is_some_and body vs the match variant.
// Compiled -O; if the two functions' machine code is identical (modulo the
// symbol name), the semantics-preserving rewrite adds zero runtime cost.
const L0_DMA_MIN: u64 = 16 << 20;

#[inline(never)]
pub fn orig_is_some_and(start: u64, len: u64) -> bool {
    len >= L0_DMA_MIN && start.checked_add(len).is_some_and(|end| end <= (1 << 32))
}

#[inline(never)]
pub fn match_variant(start: u64, len: u64) -> bool {
    len >= L0_DMA_MIN && match start.checked_add(len) {
        Some(end) => end <= (1 << 32),
        None => false,
    }
}
