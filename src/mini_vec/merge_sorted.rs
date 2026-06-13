/// 合并两个已排序的 slice，返回新的有序 Vec
pub fn merge_sorted<T: Ord + Clone>(a: &[T], b: &[T]) -> Vec<T> {
    let total = a.len() + b.len();
    let mut result = Vec::with_capacity(total);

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

    #[test]
    fn test_merge_basic() {
        let a = vec![1, 3, 5];
        let b = vec![2, 4, 6];
        let result = merge_sorted(&a, &b);
        assert_eq!(result, vec![1, 2, 3, 4, 5, 6]);
        // 原始 vec 不受影响
        assert_eq!(a, vec![1, 3, 5]);
        assert_eq!(b, vec![2, 4, 6]);
    }

    #[test]
    fn test_merge_a_empty() {
        let a: Vec<i32> = vec![];
        let b = vec![1, 2, 3];
        assert_eq!(merge_sorted(&a, &b), vec![1, 2, 3]);
    }

    #[test]
    fn test_merge_b_empty() {
        let a = vec![1, 2, 3];
        let b: Vec<i32> = vec![];
        assert_eq!(merge_sorted(&a, &b), vec![1, 2, 3]);
    }

    #[test]
    fn test_merge_both_empty() {
        let a: Vec<i32> = vec![];
        let b: Vec<i32> = vec![];
        assert!(merge_sorted(&a, &b).is_empty());
    }

    #[test]
    fn test_merge_single_each() {
        assert_eq!(merge_sorted(&[10], &[5]), vec![5, 10]);
    }

    #[test]
    fn test_merge_all_a_smaller() {
        assert_eq!(merge_sorted(&[1, 2, 3], &[4, 5, 6]), vec![1, 2, 3, 4, 5, 6]);
    }

    #[test]
    fn test_merge_all_b_smaller() {
        assert_eq!(merge_sorted(&[4, 5, 6], &[1, 2, 3]), vec![1, 2, 3, 4, 5, 6]);
    }

    #[test]
    fn test_merge_duplicates() {
        assert_eq!(
            merge_sorted(&[1, 2, 2, 4], &[2, 3, 3, 5]),
            vec![1, 2, 2, 2, 3, 3, 4, 5]
        );
    }

    #[test]
    fn test_merge_strings() {
        let a = vec!["apple", "cherry"];
        let b = vec!["banana", "date"];
        let result = merge_sorted(&a, &b);
        assert_eq!(result, vec!["apple", "banana", "cherry", "date"]);
    }
}
