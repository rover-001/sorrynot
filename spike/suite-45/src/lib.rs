// 45 pure, safe, sequential Rust functions extracted via Charon + Aeneas
// and verified in Lean 4 (`spike/lean-proofs/Spike/Suite45.lean`).
// Combined with the 5 Phase 0 crates, this gives 50 kernel-checked Rust functions.

// === 1. Checked & Saturating Arithmetic (9) ===

pub fn clamp_u64(x: u64, lo: u64, hi: u64) -> u64 {
    if x < lo {
        lo
    } else if x > hi {
        hi
    } else {
        x
    }
}

pub fn saturating_sub_u64(a: u64, b: u64) -> u64 {
    if a >= b {
        a - b
    } else {
        0
    }
}

pub fn saturating_add_u64(a: u64, b: u64) -> u64 {
    a.saturating_add(b)
}

pub fn abs_diff_u64(a: u64, b: u64) -> u64 {
    if a >= b {
        a - b
    } else {
        b - a
    }
}

pub fn min_u64(a: u64, b: u64) -> u64 {
    if a <= b { a } else { b }
}

pub fn max_u64(a: u64, b: u64) -> u64 {
    if a >= b { a } else { b }
}

pub fn div_ceil_u64(a: u64, b: u64) -> Option<u64> {
    if b == 0 {
        return None;
    }
    let q = a / b;
    let r = a % b;
    if r == 0 {
        Some(q)
    } else {
        Some(q + 1)
    }
}

pub fn round_down_multiple(x: u64, m: u64) -> Option<u64> {
    if m == 0 {
        return None;
    }
    Some((x / m) * m)
}

pub fn add_checked_u64(a: u64, b: u64) -> Option<u64> {
    if a <= u64::MAX - b {
        Some(a + b)
    } else {
        None
    }
}

// === 2. Ranges & Comparisons (9) ===

pub fn in_range_inclusive(x: u64, lo: u64, hi: u64) -> bool {
    x >= lo && x <= hi
}

pub fn in_range_half_open(x: u64, lo: u64, hi: u64) -> bool {
    x >= lo && x < hi
}

pub fn ranges_overlap(a0: u64, a1: u64, b0: u64, b1: u64) -> bool {
    a0 < b1 && b0 < a1
}

pub fn distance_to_range(x: u64, lo: u64, hi: u64) -> u64 {
    if x < lo {
        lo - x
    } else if x > hi {
        x - hi
    } else {
        0
    }
}

pub fn clamp_i64(x: i64, lo: i64, hi: i64) -> i64 {
    if x < lo {
        lo
    } else if x > hi {
        hi
    } else {
        x
    }
}

pub fn sign_i64(x: i64) -> i64 {
    if x > 0 {
        1
    } else if x < 0 {
        -1
    } else {
        0
    }
}

pub fn saturating_inc_u64(x: u64) -> u64 {
    if x == u64::MAX {
        u64::MAX
    } else {
        x + 1
    }
}

pub fn saturating_dec_u64(x: u64) -> u64 {
    if x == 0 {
        0
    } else {
        x - 1
    }
}

pub fn range_len_u64(lo: u64, hi: u64) -> u64 {
    if hi >= lo {
        hi - lo
    } else {
        0
    }
}

// === 3. Bitwise & Packing (9) ===

pub fn is_nonzero(x: u64) -> bool {
    x != 0
}

pub fn is_even_u64(x: u64) -> bool {
    (x % 2) == 0
}

pub fn is_odd_u64(x: u64) -> bool {
    (x % 2) == 1
}

pub fn set_bit_u64(x: u64, idx: u32) -> Option<u64> {
    if idx >= 64 {
        return None;
    }
    Some(x | (1u64 << idx))
}

pub fn clear_bit_u64(x: u64, idx: u32) -> Option<u64> {
    if idx >= 64 {
        return None;
    }
    Some(x & !(1u64 << idx))
}

pub fn toggle_bit_u64(x: u64, idx: u32) -> Option<u64> {
    if idx >= 64 {
        return None;
    }
    Some(x ^ (1u64 << idx))
}

pub fn get_bit_u64(x: u64, idx: u32) -> Option<bool> {
    if idx >= 64 {
        return None;
    }
    Some(((x >> idx) & 1) == 1)
}

pub fn pack_u32_pair(hi: u32, lo: u32) -> u64 {
    ((hi as u64) << 32) | (lo as u64)
}

pub fn unpack_u32_lo(v: u64) -> u32 {
    (v & 0xffff_ffff) as u32
}

// === 4. Rate Limiting, Counters & Accounting (9) ===

pub fn backoff_delay_cap(base: u64, shift: u32, max_delay: u64) -> u64 {
    if shift >= 64 {
        return max_delay;
    }
    let scaled = base << shift;
    if scaled > max_delay {
        max_delay
    } else {
        scaled
    }
}

pub fn quota_remaining(limit: u64, used: u64) -> u64 {
    if used >= limit {
        0
    } else {
        limit - used
    }
}

pub fn quota_can_consume(limit: u64, used: u64, cost: u64) -> bool {
    quota_remaining(limit, used) >= cost
}

pub fn quota_consume(limit: u64, used: u64, cost: u64) -> Option<u64> {
    if quota_remaining(limit, used) >= cost {
        Some(used + cost)
    } else {
        None
    }
}

pub fn window_expired(now: u64, start: u64, ttl: u64) -> bool {
    if now < start {
        false
    } else {
        (now - start) >= ttl
    }
}

pub fn sub_checked_u64(a: u64, b: u64) -> Option<u64> {
    if a >= b {
        Some(a - b)
    } else {
        None
    }
}

pub fn credit_transfer(from: u64, to: u64, amt: u64) -> Option<(u64, u64)> {
    if from < amt {
        return None;
    }
    if to > u64::MAX - amt {
        return None;
    }
    Some((from - amt, to + amt))
}

pub fn split_evenly(total: u64, parts: u64) -> Option<(u64, u64)> {
    if parts == 0 {
        return None;
    }
    Some((total / parts, total % parts))
}

pub fn saturating_add_capped(cur: u64, add: u64, cap: u64) -> u64 {
    let next = cur.saturating_add(add);
    if next > cap { cap } else { next }
}

// === 5. Slices, Tuples & Loops (9) ===

pub fn slice_is_empty(s: &[u64]) -> bool {
    s.len() == 0
}

pub fn slice_first(s: &[u64]) -> Option<u64> {
    if s.len() == 0 {
        None
    } else {
        Some(s[0])
    }
}

pub fn slice_last(s: &[u64]) -> Option<u64> {
    let n = s.len();
    if n == 0 {
        None
    } else {
        Some(s[n - 1])
    }
}

pub fn slice_get_opt(s: &[u64], idx: usize) -> Option<u64> {
    if idx < s.len() {
        Some(s[idx])
    } else {
        None
    }
}

pub fn pair_swap(a: u64, b: u64) -> (u64, u64) {
    (b, a)
}

pub fn sort2(a: u64, b: u64) -> (u64, u64) {
    if a <= b { (a, b) } else { (b, a) }
}

pub fn median3(a: u64, b: u64, c: u64) -> u64 {
    if a <= b {
        if b <= c {
            b
        } else if a <= c {
            c
        } else {
            a
        }
    } else if a <= c {
        a
    } else if b <= c {
        c
    } else {
        b
    }
}

pub fn linear_search(s: &[u64], target: u64) -> Option<usize> {
    let mut i: usize = 0;
    while i < s.len() {
        if s[i] == target {
            return Some(i);
        }
        i += 1;
    }
    None
}

pub fn count_eq(s: &[u64], target: u64) -> usize {
    let mut i: usize = 0;
    let mut count: usize = 0;
    while i < s.len() {
        if s[i] == target {
            count += 1;
        }
        i += 1;
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn smoke() {
        assert_eq!(clamp_u64(5, 1, 10), 5);
        assert_eq!(clamp_u64(0, 1, 10), 1);
        assert_eq!(clamp_u64(99, 1, 10), 10);
        assert_eq!(saturating_sub_u64(3, 5), 0);
        assert_eq!(saturating_add_u64(u64::MAX, 1), u64::MAX);
        assert_eq!(abs_diff_u64(2, 9), 7);
        assert_eq!(div_ceil_u64(7, 3), Some(3));
        assert_eq!(div_ceil_u64(6, 3), Some(2));
        assert_eq!(div_ceil_u64(1, 0), None);
        assert_eq!(credit_transfer(10, 5, 4), Some((6, 9)));
        assert_eq!(credit_transfer(3, 5, 4), None);
        assert_eq!(split_evenly(17, 5), Some((3, 2)));
        assert_eq!(pack_u32_pair(0x1234, 0x5678), 0x0000_1234_0000_5678);
        assert_eq!(unpack_u32_lo(0x0000_1234_0000_5678), 0x5678);
        assert_eq!(sort2(9, 2), (2, 9));
        assert_eq!(median3(3, 1, 2), 2);
        assert_eq!(linear_search(&[4, 2, 7, 2], 2), Some(1));
        assert_eq!(count_eq(&[4, 2, 7, 2], 2), 2);
        assert_eq!(set_bit_u64(0, 3), Some(8));
        assert_eq!(get_bit_u64(8, 3), Some(true));
        assert_eq!(clear_bit_u64(8, 3), Some(0));
        assert_eq!(toggle_bit_u64(8, 3), Some(0));
    }
}
