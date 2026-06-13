use std::ptr;
use crate::mini_vec::MiniVec;

/// 原地去除已排序 MiniVec 中的连续重复元素。
///
/// 不要求 `Clone` 或 `Copy`，重复元素直接 drop。
pub fn dedup_sorted<T: Eq>(v: &mut MiniVec<T>) {
    if v.len() <= 1 {
        return;
    }

    let mut write = 1;
    for read in 1..v.len() {
        if v[read] != v[write - 1] {
            v.swap(read, write);
            write += 1;
        }
    }

    // 丢弃尾部重复元素
    if std::mem::size_of::<T>() > 0 {
        for i in write..v.len() {
            unsafe { ptr::drop_in_place(v.ptr.add(i)) };
        }
    }
    v.len = write;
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
    fn test_dedup_no_duplicates() {
        let mut v = make_vec([1, 2, 3, 4, 5]);
        dedup_sorted(&mut v);
        assert_eq!(v.as_slice(), &[1, 2, 3, 4, 5]);
    }

    #[test]
    fn test_dedup_all_same() {
        let mut v = make_vec([7, 7, 7, 7]);
        dedup_sorted(&mut v);
        assert_eq!(v.as_slice(), &[7]);
        assert_eq!(v.len(), 1);
    }

    #[test]
    fn test_dedup_mixed() {
        let mut v = make_vec([1, 1, 2, 2, 2, 3, 3, 4]);
        dedup_sorted(&mut v);
        assert_eq!(v.as_slice(), &[1, 2, 3, 4]);
    }

    #[test]
    fn test_dedup_empty() {
        let mut v: MiniVec<i32> = MiniVec::new();
        dedup_sorted(&mut v);
        assert!(v.as_slice().is_empty());
    }

    #[test]
    fn test_dedup_single() {
        let mut v = make_vec([42]);
        dedup_sorted(&mut v);
        assert_eq!(v.as_slice(), &[42]);
    }

    #[test]
    fn test_dedup_two_same() {
        let mut v = make_vec([5, 5]);
        dedup_sorted(&mut v);
        assert_eq!(v.as_slice(), &[5]);
    }

    #[test]
    fn test_dedup_two_diff() {
        let mut v = make_vec([1, 2]);
        dedup_sorted(&mut v);
        assert_eq!(v.as_slice(), &[1, 2]);
    }

    #[test]
    fn test_dedup_head_tail_dupes() {
        let mut v = make_vec([1, 1, 2, 3, 4, 4]);
        dedup_sorted(&mut v);
        assert_eq!(v.as_slice(), &[1, 2, 3, 4]);
    }

    #[test]
    fn test_dedup_strings() {
        let mut v = MiniVec::new();
        v.push("a".to_string());
        v.push("a".to_string());
        v.push("b".to_string());
        v.push("c".to_string());
        v.push("c".to_string());
        dedup_sorted(&mut v);
        assert_eq!(v.as_slice(), &["a", "b", "c"]);
    }

    #[test]
    fn test_dedup_after_merge() {
        // 模拟归并后的去重场景
        let mut v = make_vec([1, 1, 2, 2, 3, 3, 4, 4, 5, 5]);
        dedup_sorted(&mut v);
        assert_eq!(v.as_slice(), &[1, 2, 3, 4, 5]);
    }
}
