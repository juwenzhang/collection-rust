use std::collections::HashSet;

/// 判断数组中是否存在两个相同元素，且它们的索引差绝对值 ≤ k
pub fn contains_nearby_duplicate(nums: &[i32], k: usize) -> bool {
    let mut window = HashSet::new();

    for (i, &num) in nums.iter().enumerate() {
        if !window.insert(num) {
            return true;
        }
        // 保持窗口大小 ≤ k
        if i >= k {
            window.remove(&nums[i - k]);
        }
    }

    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_nearby_true() {
        assert!(contains_nearby_duplicate(&[1, 2, 3, 1], 3)); // 索引 0 和 3，差 3 ≤ 3
        assert!(contains_nearby_duplicate(&[1, 0, 1, 1], 1)); // 索引 2,3 差 1
    }

    #[test]
    fn test_nearby_false() {
        assert!(!contains_nearby_duplicate(&[1, 2, 3, 1, 2, 3], 2));
        // 重复元素索引差值 > 2
    }

    #[test]
    fn test_nearby_empty() {
        assert!(!contains_nearby_duplicate(&[], 5));
        assert!(!contains_nearby_duplicate(&[1], 5));
    }
}
