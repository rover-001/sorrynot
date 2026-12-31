//! Overflow-free, total binary search over a sorted slice of `u64`.

/// Returns the index of `target` in a sorted slice `arr`, or `None` if absent.
///
/// Uses a half-open search interval `[lo, hi)` and computes the midpoint as
/// `lo + (hi - lo) / 2` to avoid both index underflow and addition overflow.
pub fn binary_search(arr: &[u64], target: u64) -> Option<usize> {
    let mut lo: usize = 0;
    let mut hi: usize = arr.len();

    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        let val = arr[mid];
        if val == target {
            return Some(mid);
        } else if val < target {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }

    None
}

#[cfg(test)]
mod tests {
    use super::binary_search;

    #[test]
    fn empty_slice_returns_none() {
        assert_eq!(binary_search(&[], 42), None);
    }

    #[test]
    fn single_element_found_and_missing() {
        assert_eq!(binary_search(&[7], 7), Some(0));
        assert_eq!(binary_search(&[7], 6), None);
        assert_eq!(binary_search(&[7], 8), None);
    }

    #[test]
    fn finds_first_middle_and_last() {
        let arr = [1, 3, 5, 7, 9, 11, 13];
        assert_eq!(binary_search(&arr, 1), Some(0));
        assert_eq!(binary_search(&arr, 7), Some(3));
        assert_eq!(binary_search(&arr, 13), Some(6));
    }

    #[test]
    fn missing_elements_return_none() {
        let arr = [2, 4, 6, 8, 10];
        assert_eq!(binary_search(&arr, 1), None);
        assert_eq!(binary_search(&arr, 5), None);
        assert_eq!(binary_search(&arr, 11), None);
    }

    #[test]
    fn handles_extreme_values() {
        let arr = [0, u64::MAX / 2, u64::MAX];
        assert_eq!(binary_search(&arr, 0), Some(0));
        assert_eq!(binary_search(&arr, u64::MAX), Some(2));
        assert_eq!(binary_search(&arr, u64::MAX - 1), None);
    }
}
