pub fn quick_sort<T: Ord>(v: &mut Vec<T>) {
    let n = v.len();
    if n <= 1 {
        return;
    }
    quick_sort_range(v, 0, n - 1);
}

fn quick_sort_range<T: Ord>(v: &mut Vec<T>, lo: usize, hi: usize) {
    if lo >= hi {
        return;
    }
    let p = partition(v, lo, hi);
    if p > lo {
        quick_sort_range(v, lo, p - 1);
    }
    quick_sort_range(v, p + 1, hi);
}

/// Lomuto partition：选最后一个元素为 pivot，返回 pivot 最终位置
fn partition<T: Ord>(v: &mut Vec<T>, lo: usize, hi: usize) -> usize {
    let mut i = lo;
    for j in lo..hi {
        if v[j] <= v[hi] {
            v.swap(i, j);
            i += 1;
        }
    }
    v.swap(i, hi);
    i
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sort_int() {
        let mut v = vec![5, 2, 8, 1, 3];
        quick_sort(&mut v);
        assert_eq!(&v[..], &[1, 2, 3, 5, 8]);
    }

    #[test]
    fn test_sort_empty() {
        let mut v: Vec<i32> = vec![];
        quick_sort(&mut v);
        assert!(v.is_empty());
    }

    #[test]
    fn test_sort_single() {
        let mut v = vec![42];
        quick_sort(&mut v);
        assert_eq!(&v[..], &[42]);
    }

    #[test]
    fn test_sort_already_sorted() {
        let mut v = vec![1, 2, 3, 4, 5];
        quick_sort(&mut v);
        assert_eq!(&v[..], &[1, 2, 3, 4, 5]);
    }

    #[test]
    fn test_sort_reverse() {
        let mut v = vec![5, 4, 3, 2, 1];
        quick_sort(&mut v);
        assert_eq!(&v[..], &[1, 2, 3, 4, 5]);
    }

    #[test]
    fn test_sort_duplicates() {
        let mut v = vec![3, 1, 2, 1, 3];
        quick_sort(&mut v);
        assert_eq!(&v[..], &[1, 1, 2, 3, 3]);
    }

    #[test]
    fn test_sort_same_elements() {
        let mut v = vec![7, 7, 7, 7];
        quick_sort(&mut v);
        assert_eq!(&v[..], &[7, 7, 7, 7]);
    }

    #[test]
    fn test_sort_two_elements() {
        let mut v = vec![2, 1];
        quick_sort(&mut v);
        assert_eq!(&v[..], &[1, 2]);

        let mut v = vec![1, 2];
        quick_sort(&mut v);
        assert_eq!(&v[..], &[1, 2]);
    }

    #[test]
    fn test_sort_strings() {
        let mut v = vec!["delta", "alpha", "charlie", "bravo"];
        quick_sort(&mut v);
        assert_eq!(&v[..], &["alpha", "bravo", "charlie", "delta"]);
    }

    #[test]
    fn test_sort_large() {
        let mut v: Vec<i32> = (0..500).rev().collect();
        quick_sort(&mut v);
        for i in 0..500 {
            assert_eq!(v[i], i as i32);
        }
    }

    #[test]
    fn test_sort_random_large() {
        let items = [42, 17, 89, 3, 56, 99, 23, 78, 11, 64, 33, 50, 7, 88, 29];
        let mut v = items.to_vec();
        quick_sort(&mut v);
        let mut expected = items.to_vec();
        expected.sort();
        assert_eq!(&v[..], expected.as_slice());
    }
}
