//! Binary search with classic planted bugs for demonstration purposes.
//!
//! Planted defects:
//! 1. `let mut hi = arr.len() - 1;` underflows `usize` on an empty slice.
//! 2. `let mid = (lo + hi) / 2;` risks integer overflow for huge bounds.
//! 3. `hi = mid - 1;` underflows `usize` when `mid == 0` and `target < arr[0]`.

/// Returns the index of `target` in a sorted slice `arr`, or `None` if absent.
///
/// INTENTIONALLY BUGGY — do not copy into production code.
pub fn binary_search(arr: &[u64], target: u64) -> Option<usize> {
    let mut lo: usize = 0;
    let mut hi: usize = arr.len() - 1; // BUG: underflows when arr is empty

    while lo <= hi {
        let mid = (lo + hi) / 2; // BUG: can overflow for large lo + hi
        let val = arr[mid];
        if val == target {
            return Some(mid);
        } else if val < target {
            lo = mid + 1;
        } else {
            hi = mid - 1; // BUG: underflows when mid == 0
        }
    }

    None
}

#[cfg(test)]
mod tests {
    use super::binary_search;

    #[test]
    fn finds_middle_element() {
        let arr = [1, 3, 5, 7, 9];
        assert_eq!(binary_search(&arr, 5), Some(2));
    }

    #[test]
    fn regression_empty_slice_underflows() {
        // Fails with subtraction overflow in debug builds (or panics/wraps in release).
        assert_eq!(binary_search(&[], 42), None);
    }

    #[test]
    fn regression_target_smaller_than_first_underflows() {
        // Fails with subtraction overflow at `hi = mid - 1` when `mid == 0`.
        assert_eq!(binary_search(&[10, 20, 30], 1), None);
    }
}
