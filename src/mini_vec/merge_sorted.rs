use crate::mini_vec::MiniVec;

/// 合并两个已排序的 MiniVec，返回新的有序 MiniVec。
///
/// 目前需要 `Clone`——等 MiniVec 实现 `into_iter` 后可以去掉 Clone 约束，
/// 改为 move 语义零拷贝合并。
pub fn merge_sorted<T: Ord + Clone>(a: &MiniVec<T>, b: &MiniVec<T>) -> MiniVec<T> {
    let total = a.len() + b.len();
    let mut result = MiniVec::with_capacity(total);

    let mut i = 0;
    let mut j = 0;

    while i < a.len() && j < b.len() {
        if a[i] <= b[j] {
            result.push(a[i].clone());
            i += 1;
        } else {
            result.push(b[j].clone());
            j += 1;
        }
    }

    // 剩余元素
    while i < a.len() {
        result.push(a[i].clone());
        i += 1;
    }
    while j < b.len() {
        result.push(b[j].clone());
        j += 1;
    }

    result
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
    fn test_merge_basic() {
        let a = make_vec([1, 3, 5]);
        let b = make_vec([2, 4, 6]);
        let result = merge_sorted(&a, &b);
        assert_eq!(result.as_slice(), &[1, 2, 3, 4, 5, 6]);
        // 原始 vec 不受影响
        assert_eq!(a.as_slice(), &[1, 3, 5]);
        assert_eq!(b.as_slice(), &[2, 4, 6]);
    }

    #[test]
    fn test_merge_a_empty() {
        let a: MiniVec<i32> = MiniVec::new();
        let b = make_vec([1, 2, 3]);
        let result = merge_sorted(&a, &b);
        assert_eq!(result.as_slice(), &[1, 2, 3]);
    }

    #[test]
    fn test_merge_b_empty() {
        let a = make_vec([1, 2, 3]);
        let b: MiniVec<i32> = MiniVec::new();
        let result = merge_sorted(&a, &b);
        assert_eq!(result.as_slice(), &[1, 2, 3]);
    }

    #[test]
    fn test_merge_both_empty() {
        let a: MiniVec<i32> = MiniVec::new();
        let b: MiniVec<i32> = MiniVec::new();
        let result = merge_sorted(&a, &b);
        assert!(result.as_slice().is_empty());
    }

    #[test]
    fn test_merge_single_each() {
        let a = make_vec([10]);
        let b = make_vec([5]);
        let result = merge_sorted(&a, &b);
        assert_eq!(result.as_slice(), &[5, 10]);
    }

    #[test]
    fn test_merge_all_a_smaller() {
        let a = make_vec([1, 2, 3]);
        let b = make_vec([4, 5, 6]);
        let result = merge_sorted(&a, &b);
        assert_eq!(result.as_slice(), &[1, 2, 3, 4, 5, 6]);
    }

    #[test]
    fn test_merge_all_b_smaller() {
        let a = make_vec([4, 5, 6]);
        let b = make_vec([1, 2, 3]);
        let result = merge_sorted(&a, &b);
        assert_eq!(result.as_slice(), &[1, 2, 3, 4, 5, 6]);
    }

    #[test]
    fn test_merge_duplicates() {
        let a = make_vec([1, 2, 2, 4]);
        let b = make_vec([2, 3, 3, 5]);
        let result = merge_sorted(&a, &b);
        assert_eq!(result.as_slice(), &[1, 2, 2, 2, 3, 3, 4, 5]);
    }

    #[test]
    fn test_merge_strings() {
        let mut a = MiniVec::new();
        a.push("apple".to_string());
        a.push("cherry".to_string());
        let mut b = MiniVec::new();
        b.push("banana".to_string());
        b.push("date".to_string());
        let result = merge_sorted(&a, &b);
        assert_eq!(
            result.as_slice(),
            &["apple", "banana", "cherry", "date"]
        );
    }
}
