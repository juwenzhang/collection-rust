use crate::mini_vec::MiniVec;

pub fn binary_search<T: Ord>(v: &MiniVec<T>, target: &T) -> Option<usize> {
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
    use crate::mini_vec::MiniVec;

    fn make_vec<T>(items: impl IntoIterator<Item = T>) -> MiniVec<T> {
        let mut v = MiniVec::new();
        for item in items {
            v.push(item);
        }
        v
    }

    #[test]
    fn test_found_first() {
        let v = make_vec([1, 2, 3, 4, 5]);
        assert_eq!(binary_search(&v, &1), Some(0));
    }

    #[test]
    fn test_found_last() {
        let v = make_vec([1, 2, 3, 4, 5]);
        assert_eq!(binary_search(&v, &5), Some(4));
    }

    #[test]
    fn test_found_middle() {
        let v = make_vec([1, 2, 3, 4, 5]);
        assert_eq!(binary_search(&v, &3), Some(2));
    }

    #[test]
    fn test_not_found_less() {
        let v = make_vec([10, 20, 30]);
        assert_eq!(binary_search(&v, &5), None);
    }

    #[test]
    fn test_not_found_greater() {
        let v = make_vec([10, 20, 30]);
        assert_eq!(binary_search(&v, &99), None);
    }

    #[test]
    fn test_not_found_between() {
        let v = make_vec([10, 30]);
        assert_eq!(binary_search(&v, &20), None);
    }

    #[test]
    fn test_empty() {
        let v: MiniVec<i32> = MiniVec::new();
        assert_eq!(binary_search(&v, &42), None);
    }

    #[test]
    fn test_single_found() {
        let v = make_vec([42]);
        assert_eq!(binary_search(&v, &42), Some(0));
    }

    #[test]
    fn test_single_not_found() {
        let v = make_vec([42]);
        assert_eq!(binary_search(&v, &99), None);
    }

    #[test]
    fn test_duplicates() {
        let v = make_vec([1, 2, 2, 2, 3]);
        let idx = binary_search(&v, &2).unwrap();
        // 二分查找不保证返回的是第几个重复元素，只要值正确即可
        assert_eq!(v[idx], 2);
    }

    #[test]
    fn test_strings() {
        let mut v = MiniVec::new();
        v.push("apple".to_string());
        v.push("banana".to_string());
        v.push("cherry".to_string());
        v.push("date".to_string());
        assert_eq!(binary_search(&v, &"cherry".to_string()), Some(2));
        assert_eq!(binary_search(&v, &"kiwi".to_string()), None);
    }

    #[test]
    fn test_large() {
        let mut v = MiniVec::new();
        for i in 0..1000 {
            v.push(i);
        }
        assert_eq!(binary_search(&v, &0), Some(0));
        assert_eq!(binary_search(&v, &500), Some(500));
        assert_eq!(binary_search(&v, &999), Some(999));
        assert_eq!(binary_search(&v, &1000), None);
    }
}