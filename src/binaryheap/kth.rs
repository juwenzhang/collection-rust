use std::collections::BinaryHeap;

/// 返回数组中第 k 大的元素（堆选择，O(n log k)）
pub fn kth_largest(nums: &[i32], k: usize) -> Option<i32> {
    if nums.is_empty() || k == 0 || k > nums.len() {
        return None;
    }

    let mut heap = BinaryHeap::with_capacity(k + 1);
    for &num in nums {
        heap.push(std::cmp::Reverse(num)); // 最小堆
        if heap.len() > k {
            heap.pop();
        }
    }

    heap.peek().map(|r| r.0)
}

/// 合并 k 个已排序数组（最小堆多路归并，O(N log k)）
pub fn merge_k_sorted(arrays: Vec<Vec<i32>>) -> Vec<i32> {
    let mut result = Vec::new();
    // (value, array_index, element_index)
    let mut heap = BinaryHeap::new();

    for (i, arr) in arrays.iter().enumerate() {
        if !arr.is_empty() {
            heap.push(std::cmp::Reverse((arr[0], i, 0)));
        }
    }

    while let Some(std::cmp::Reverse((value, arr_idx, elem_idx))) = heap.pop() {
        result.push(value);
        let next = elem_idx + 1;
        if next < arrays[arr_idx].len() {
            heap.push(std::cmp::Reverse((arrays[arr_idx][next], arr_idx, next)));
        }
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_kth_largest() {
        assert_eq!(kth_largest(&[3, 2, 1, 5, 6, 4], 2), Some(5));
        assert_eq!(kth_largest(&[3, 2, 3, 1, 2, 4, 5, 5, 6], 4), Some(4));
    }

    #[test]
    fn test_kth_edge() {
        assert_eq!(kth_largest(&[1], 1), Some(1));
        assert_eq!(kth_largest(&[], 1), None);
        assert_eq!(kth_largest(&[1, 2], 5), None);
    }

    #[test]
    fn test_merge_k_sorted() {
        let arrays = vec![
            vec![1, 4, 7],
            vec![2, 5, 8],
            vec![3, 6, 9],
        ];
        assert_eq!(merge_k_sorted(arrays), vec![1, 2, 3, 4, 5, 6, 7, 8, 9]);
    }

    #[test]
    fn test_merge_k_with_empty() {
        let arrays = vec![vec![1, 2], vec![], vec![3, 4]];
        assert_eq!(merge_k_sorted(arrays), vec![1, 2, 3, 4]);
    }

    #[test]
    fn test_merge_k_single() {
        let arrays = vec![vec![5, 6, 7]];
        assert_eq!(merge_k_sorted(arrays), vec![5, 6, 7]);
    }
}
