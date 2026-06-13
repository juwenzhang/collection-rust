pub fn binary_search<T: Ord>(v: &[T], target: &T) -> Option<usize> {
    let mut lo = 0;
    let mut hi = v.len();
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        match v[mid].cmp(target) {
            std::cmp::Ordering::Less => lo = mid + 1,
            std::cmp::Ordering::Greater => hi = mid,
            std::cmp::Ordering::Equal => return Some(mid),
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_found_first() {
        let v = vec![1, 2, 3, 4, 5];
        assert_eq!(binary_search(&v, &1), Some(0));
    }

    #[test]
    fn test_found_last() {
        let v = vec![1, 2, 3, 4, 5];
        assert_eq!(binary_search(&v, &5), Some(4));
    }

    #[test]
    fn test_found_middle() {
        let v = vec![1, 2, 3, 4, 5];
        assert_eq!(binary_search(&v, &3), Some(2));
    }

    #[test]
    fn test_not_found_less() {
        let v = vec![10, 20, 30];
        assert_eq!(binary_search(&v, &5), None);
    }

    #[test]
    fn test_not_found_greater() {
        let v = vec![10, 20, 30];
        assert_eq!(binary_search(&v, &99), None);
    }

    #[test]
    fn test_not_found_between() {
        let v = vec![10, 30];
        assert_eq!(binary_search(&v, &20), None);
    }

    #[test]
    fn test_empty() {
        let v: Vec<i32> = vec![];
        assert_eq!(binary_search(&v, &42), None);
    }

    #[test]
    fn test_single_found() {
        let v = vec![42];
        assert_eq!(binary_search(&v, &42), Some(0));
    }

    #[test]
    fn test_single_not_found() {
        let v = vec![42];
        assert_eq!(binary_search(&v, &99), None);
    }

    #[test]
    fn test_duplicates() {
        let v = vec![1, 2, 2, 2, 3];
        let idx = binary_search(&v, &2).unwrap();
        assert_eq!(v[idx], 2);
    }

    #[test]
    fn test_strings() {
        let v = vec!["apple", "banana", "cherry", "date"];
        assert_eq!(binary_search(&v, &"cherry"), Some(2));
        assert_eq!(binary_search(&v, &"kiwi"), None);
    }

    #[test]
    fn test_large() {
        let v: Vec<i32> = (0..1000).collect();
        assert_eq!(binary_search(&v, &0), Some(0));
        assert_eq!(binary_search(&v, &500), Some(500));
        assert_eq!(binary_search(&v, &999), Some(999));
        assert_eq!(binary_search(&v, &1000), None);
    }
}
