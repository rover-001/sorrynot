/// Searches a sorted slice of `u64` for `target`.
/// Returns `Some(i)` such that `arr[i] == target`, or `None` if absent.
pub fn binary_search(arr: &[u64], target: u64) -> Option<usize> {
    let mut lo: usize = 0;
    let mut hi: usize = arr.len();
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if arr[mid] == target {
            return Some(mid);
        } else if arr[mid] < target {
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
    fn basics() {
        assert_eq!(binary_search(&[], 5), None);
        assert_eq!(binary_search(&[5], 5), Some(0));
        assert_eq!(binary_search(&[5], 4), None);
        assert_eq!(binary_search(&[1, 3, 5, 7, 9], 1), Some(0));
        assert_eq!(binary_search(&[1, 3, 5, 7, 9], 5), Some(2));
        assert_eq!(binary_search(&[1, 3, 5, 7, 9], 9), Some(4));
        assert_eq!(binary_search(&[1, 3, 5, 7, 9], 6), None);
        assert_eq!(binary_search(&[1, 3, 5, 7, 9], 10), None);
    }
}
