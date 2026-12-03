// SPDX-License-Identifier: GPL-3.0-or-later
// Derived from VIctory (upstream Marvisak/VIctory and contributors), GPL-3.0. See gpl/NOTICE.md.
// Reviewer probe: confirm match variant == std is_some_and on edge cases,
// including the None (overflow) case, at runtime on the production toolchain.
const L0_DMA_MIN: u64 = 16 << 20;

fn orig_is_some_and(start: u64, len: u64) -> bool {
    len >= L0_DMA_MIN && start.checked_add(len).is_some_and(|end| end <= (1 << 32))
}

fn match_variant(start: u64, len: u64) -> bool {
    len >= L0_DMA_MIN && match start.checked_add(len) {
        Some(end) => end <= (1 << 32),
        None => false,
    }
}

fn main() {
    let limit = 1u64 << 32;
    let cases: [(u64, u64, &str); 7] = [
        (0, L0_DMA_MIN, "floor len at 0, end=16MiB -> true"),
        (limit - L0_DMA_MIN, L0_DMA_MIN, "end exactly 2^32 -> true"),
        (limit - L0_DMA_MIN, L0_DMA_MIN + 1, "one past 2^32 -> false"),
        (limit, L0_DMA_MIN, "start at limit, end>2^32 -> false"),
        (0, L0_DMA_MIN - 1, "below floor -> false"),
        (1, u64::MAX, "overflow None -> false"),
        (u64::MAX, u64::MAX, "overflow None -> false"),
    ];
    let mut all_eq = true;
    for (s, l, desc) in cases {
        let a = orig_is_some_and(s, l);
        let b = match_variant(s, l);
        let none_case = s.checked_add(l).is_none();
        println!("start={s} len={l} none={none_case} orig={a} match={b} eq={} | {desc}", a == b);
        if a != b { all_eq = false; }
    }
    println!("ALL_EQUAL={all_eq}");
    assert!(all_eq, "match and is_some_and disagree on an edge case");
}
