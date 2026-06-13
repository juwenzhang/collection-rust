use std::collections::BTreeMap;

/// 统计每个元素出现次数（按 key 升序输出）
pub fn count_sorted(nums: &[i32]) -> BTreeMap<i32, usize> {
    let mut counts = BTreeMap::new();
    for &num in nums {
        *counts.entry(num).or_insert(0) += 1;
    }
    counts
}

/// 合并两个 BTreeMap：相同 key 的 value 相加
pub fn merge_maps(
    a: &BTreeMap<i32, i32>,
    b: &BTreeMap<i32, i32>,
) -> BTreeMap<i32, i32> {
    let mut result = a.clone();
    for (&key, &val) in b {
        *result.entry(key).or_insert(0) += val;
    }
    result
}

/// 在有序 map 中查找 ceiling（≥ target 的最小键）和 floor（≤ target 的最大键）
pub fn ceiling_floor(map: &BTreeMap<i32, i32>, target: i32) -> (Option<i32>, Option<i32>) {
    let ceil = map.range(target..).next().map(|(&k, _)| k);
    let floor = map.range(..=target).next_back().map(|(&k, _)| k);
    (ceil, floor)
}

/// 求 key 在 [low, high] 范围内的所有 value 之和
pub fn range_sum(map: &BTreeMap<i32, i32>, low: i32, high: i32) -> i32 {
    map.range(low..=high).map(|(_, &v)| v).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_count_sorted() {
        let counts = count_sorted(&[3, 1, 2, 1, 3, 1]);
        // key 自动升序：{1: 3, 2: 1, 3: 2}
        assert_eq!(counts.get(&1), Some(&3));
        assert_eq!(counts.get(&2), Some(&1));
        assert_eq!(counts.get(&3), Some(&2));
    }

    #[test]
    fn test_merge() {
        let a: BTreeMap<i32, i32> = [(1, 10), (2, 20)].into_iter().collect();
        let b: BTreeMap<i32, i32> = [(2, 5), (3, 30)].into_iter().collect();
        let merged = merge_maps(&a, &b);
        assert_eq!(merged.get(&1), Some(&10));
        assert_eq!(merged.get(&2), Some(&25));
        assert_eq!(merged.get(&3), Some(&30));
    }

    #[test]
    fn test_ceiling_floor() {
        let map: BTreeMap<i32, i32> = [(10, 1), (20, 2), (30, 3)].into_iter().collect();
        assert_eq!(ceiling_floor(&map, 20), (Some(20), Some(20)));
        assert_eq!(ceiling_floor(&map, 25), (Some(30), Some(20)));
        assert_eq!(ceiling_floor(&map, 5), (Some(10), None));
        assert_eq!(ceiling_floor(&map, 40), (None, Some(30)));
    }

    #[test]
    fn test_range_sum() {
        let map: BTreeMap<i32, i32> = [(1, 1), (2, 2), (3, 3), (4, 4)].into_iter().collect();
        assert_eq!(range_sum(&map, 2, 3), 5);
        assert_eq!(range_sum(&map, 0, 0), 0);
    }
}
