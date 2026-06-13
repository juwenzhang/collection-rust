use std::collections::BTreeSet;

/// 存在性检查：数组中是否存在两个不同索引 i,j 满足：
/// |nums[i] - nums[j]| ≤ valueDiff 且 |i - j| ≤ indexDiff
///
/// 使用 BTreeSet 维护大小为 indexDiff 的滑动窗口，O(n log n)。
pub fn contains_nearby_almost_duplicate(
    nums: &[i32],
    index_diff: usize,
    value_diff: i32,
) -> bool {
    let mut window = BTreeSet::new();

    for (i, &num) in nums.iter().enumerate() {
        // 查找窗口内是否有值在 [num - value_diff, num + value_diff] 范围内
        let lower = num.checked_sub(value_diff).unwrap_or(i32::MIN);
        if let Some(&x) = window.range(lower..).next() {
            if x <= num + value_diff {
                return true;
            }
        }

        window.insert(num);

        // 保持窗口大小 ≤ index_diff
        if i >= index_diff {
            window.remove(&nums[i - index_diff]);
        }
    }

    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_almost_duplicate_true() {
        assert!(contains_nearby_almost_duplicate(&[1, 2, 3, 1], 3, 0));
    }

    #[test]
    fn test_almost_duplicate_basic() {
        assert!(contains_nearby_almost_duplicate(
            &[1, 3, 6, 2],
            3,
            1
        )); // 3(idx 1) 和 2(idx 3): |3-2|=1 ≤ 1, |1-3|=2 ≤ 3 → true
    }

    #[test]
    fn test_almost_duplicate_false() {
        assert!(!contains_nearby_almost_duplicate(&[1, 2, 3], 1, 0));
        assert!(!contains_nearby_almost_duplicate(&[], 5, 3));
    }
}
