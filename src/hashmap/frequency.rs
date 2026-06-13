use std::collections::{BinaryHeap, HashMap};

/// 返回出现频率最高的 k 个元素
///
/// 先用 HashMap 统计频次，再用最小堆筛选 top k，O(n log k)。
pub fn top_k_frequent(nums: &[i32], k: usize) -> Vec<i32> {
    if nums.is_empty() || k == 0 {
        return vec![];
    }

    // 统计频率
    let mut freq = HashMap::new();
    for &num in nums {
        *freq.entry(num).or_insert(0) += 1;
    }

    // 最小堆（按频次排序）
    let mut heap = BinaryHeap::with_capacity(k);
    for (&num, &count) in &freq {
        // Rust BinaryHeap 是最大堆，用 Reverse 包装转为最小堆
        heap.push(std::cmp::Reverse((count, num)));
        if heap.len() > k {
            heap.pop();
        }
    }

    heap.into_iter().map(|r| r.0 .1).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sorted(mut v: Vec<i32>) -> Vec<i32> {
        v.sort();
        v
    }

    #[test]
    fn test_top_k() {
        let result = sorted(top_k_frequent(&[1, 1, 1, 2, 2, 3], 2));
        assert_eq!(result, vec![1, 2]);
    }

    #[test]
    fn test_top_k_single() {
        assert_eq!(top_k_frequent(&[1], 1), vec![1]);
    }

    #[test]
    fn test_top_k_empty() {
        assert!(top_k_frequent(&[], 3).is_empty());
    }

    #[test]
    fn test_top_k_all_same() {
        assert_eq!(top_k_frequent(&[7, 7, 7, 7], 1), vec![7]);
    }
}
