/// Computes `floor((a + b) / 2)` without overflowing `u64`.
pub fn checked_average(a: u64, b: u64) -> u64 {
    if a <= b {
        a + (b - a) / 2
    } else {
        b + (a - b) / 2
    }
}

#[cfg(test)]
mod tests {
    use super::checked_average;

    #[test]
    fn basics() {
        assert_eq!(checked_average(0, 0), 0);
        assert_eq!(checked_average(1, 2), 1);
        assert_eq!(checked_average(2, 1), 1);
        assert_eq!(checked_average(3, 5), 4);
        assert_eq!(checked_average(u64::MAX, u64::MAX), u64::MAX);
        assert_eq!(checked_average(u64::MAX - 1, u64::MAX), u64::MAX - 1);
        assert_eq!(checked_average(0, u64::MAX), u64::MAX / 2);
    }
}
