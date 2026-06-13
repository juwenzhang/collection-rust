use std::collections::BTreeSet;

/// 去重并排序（BTreeSet 天然有序去重）
pub fn dedup_sorted(nums: &[i32]) -> Vec<i32> {
    nums.iter().copied().collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}

/// 获取集合中的最小值和最大值
pub fn min_max(set: &BTreeSet<i32>) -> (Option<i32>, Option<i32>) {
    (set.first().copied(), set.last().copied())
}

/// 返回 key 在 [low, high] 范围内的所有元素
pub fn range_between(set: &BTreeSet<i32>, low: i32, high: i32) -> Vec<i32> {
    set.range(low..=high).copied().collect()
}

/// 找比 target 大的最小元素（ceiling）和比 target 小的最大元素（floor）
pub fn ceiling_floor(set: &BTreeSet<i32>, target: i32) -> (Option<i32>, Option<i32>) {
    let ceil = set.range(target..).next().copied();
    let floor = set.range(..=target).next_back().copied();
    (ceil, floor)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dedup_sorted() {
        assert_eq!(dedup_sorted(&[3, 1, 2, 1, 3]), vec![1, 2, 3]);
        assert_eq!(dedup_sorted(&[]), vec![]);
    }

    #[test]
    fn test_min_max() {
        let set: BTreeSet<i32> = [3, 1, 2].into_iter().collect();
        assert_eq!(min_max(&set), (Some(1), Some(3)));

        let empty: BTreeSet<i32> = BTreeSet::new();
        assert_eq!(min_max(&empty), (None, None));
    }

    #[test]
    fn test_range_between() {
        let set: BTreeSet<i32> = [10, 20, 30, 40, 50].into_iter().collect();
        assert_eq!(range_between(&set, 20, 40), vec![20, 30, 40]);
        assert_eq!(range_between(&set, 0, 5), vec![]);
    }

    #[test]
    fn test_ceiling_floor() {
        let set: BTreeSet<i32> = [10, 20, 30].into_iter().collect();
        assert_eq!(ceiling_floor(&set, 20), (Some(20), Some(20)));
        assert_eq!(ceiling_floor(&set, 25), (Some(30), Some(20)));
        assert_eq!(ceiling_floor(&set, 5), (Some(10), None));
        assert_eq!(ceiling_floor(&set, 40), (None, Some(30)));
    }
}
