/// 在已排序数组中查找两数之和等于 target 的索引对。
///
/// 使用双指针法，时间复杂度 O(n)，空间 O(1)。
/// 返回 `(i, j)` 其中 `i < j`，若不存在则返回 `None`。
pub fn two_sum_sorted<T: Ord + std::ops::Add<Output = T>>(
    v: &[T],
    target: T,
) -> Option<(usize, usize)>
where
    T: Copy,
{
    if v.len() < 2 {
        return None;
    }

    let mut i = 0;
    let mut j = v.len() - 1;

    while i < j {
        let sum = v[i] + v[j];
        match sum.cmp(&target) {
            std::cmp::Ordering::Less => i += 1,
            std::cmp::Ordering::Greater => j -= 1,
            std::cmp::Ordering::Equal => return Some((i, j)),
        }
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_found() {
        let v = vec![1, 2, 3, 4, 6];
        assert_eq!(two_sum_sorted(&v, 6), Some((1, 3))); // 2 + 4 = 6
    }

    #[test]
    fn test_found_edges() {
        let v = vec![1, 2, 3, 4];
        assert_eq!(two_sum_sorted(&v, 5), Some((0, 3))); // 1 + 4 = 5
    }

    #[test]
    fn test_not_found() {
        assert_eq!(two_sum_sorted(&[1, 2, 3, 4], 10), None);
    }

    #[test]
    fn test_not_found_between() {
        let v = vec![1, 3, 5, 7];
        assert_eq!(two_sum_sorted(&v, 4), Some((0, 1)));
    }

    #[test]
    fn test_empty() {
        let v: Vec<i32> = vec![];
        assert_eq!(two_sum_sorted(&v, 10), None);
    }

    #[test]
    fn test_single() {
        assert_eq!(two_sum_sorted(&[5], 10), None);
    }

    #[test]
    fn test_two_elements_found() {
        assert_eq!(two_sum_sorted(&[3, 7], 10), Some((0, 1)));
    }

    #[test]
    fn test_two_elements_not_found() {
        assert_eq!(two_sum_sorted(&[3, 7], 100), None);
    }

    #[test]
    fn test_duplicates() {
        assert_eq!(two_sum_sorted(&[2, 2, 3, 4], 4), Some((0, 1)));
    }

    #[test]
    fn test_negative_numbers() {
        assert_eq!(two_sum_sorted(&[-5, -2, 0, 3, 8], 3), Some((0, 4)));
    }

    #[test]
    fn test_large() {
        let v: Vec<i32> = (0..100).collect();
        assert_eq!(two_sum_sorted(&v, 197), Some((98, 99)));
    }
}
