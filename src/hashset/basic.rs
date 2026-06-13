use std::collections::HashSet;

/// 判断数组中是否存在重复元素
pub fn contains_duplicate(nums: &[i32]) -> bool {
    let mut seen = HashSet::new();
    for &num in nums {
        if !seen.insert(num) {
            return true;
        }
    }
    false
}

/// 两数之和：返回和为 target 的两个数的索引
pub fn two_sum(nums: &[i32], target: i32) -> Option<(usize, usize)> {
    // val → index
    let mut map = std::collections::HashMap::new();
    for (i, &num) in nums.iter().enumerate() {
        let complement = target - num;
        if let Some(&j) = map.get(&complement) {
            return Some((j, i));
        }
        map.insert(num, i);
    }
    None
}

/// 找出 0..n 中缺失的数字（数组包含 n 个不重复元素，范围 0..=n）
pub fn missing_number(nums: &[i32]) -> i32 {
    let n = nums.len() as i32;
    let expected_sum = n * (n + 1) / 2;
    let actual_sum: i32 = nums.iter().sum();
    expected_sum - actual_sum
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_contains_duplicate_true() {
        assert!(contains_duplicate(&[1, 2, 3, 1]));
    }

    #[test]
    fn test_contains_duplicate_false() {
        assert!(!contains_duplicate(&[1, 2, 3, 4]));
        assert!(!contains_duplicate(&[]));
        assert!(!contains_duplicate(&[42]));
    }

    #[test]
    fn test_two_sum_found() {
        assert_eq!(two_sum(&[2, 7, 11, 15], 9), Some((0, 1)));
        assert_eq!(two_sum(&[3, 2, 4], 6), Some((1, 2)));
        assert_eq!(two_sum(&[3, 3], 6), Some((0, 1)));
    }

    #[test]
    fn test_two_sum_not_found() {
        assert_eq!(two_sum(&[1, 2, 3], 10), None);
        assert_eq!(two_sum(&[], 5), None);
    }

    #[test]
    fn test_missing_number() {
        assert_eq!(missing_number(&[3, 0, 1]), 2);
        assert_eq!(missing_number(&[0, 1]), 2);
        assert_eq!(missing_number(&[9, 6, 4, 2, 3, 5, 7, 0, 1]), 8);
    }

    #[test]
    fn test_missing_number_edge() {
        assert_eq!(missing_number(&[0]), 1);
        assert_eq!(missing_number(&[1]), 0);
    }
}
