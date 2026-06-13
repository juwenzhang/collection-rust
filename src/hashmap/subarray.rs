use std::collections::HashMap;

/// 和为 K 的子数组个数
///
/// 前缀和 + HashMap，O(n)。
pub fn subarray_sum(nums: &[i32], k: i32) -> usize {
    let mut count = 0;
    let mut prefix_sum = 0;
    // 前缀和 → 出现次数
    let mut map: HashMap<i32, usize> = HashMap::new();
    map.insert(0, 1); // 空前缀

    for &num in nums {
        prefix_sum += num;
        // 如果之前有前缀和为 prefix_sum - k，则中间这段和为 k
        if let Some(&c) = map.get(&(prefix_sum - k)) {
            count += c;
        }
        *map.entry(prefix_sum).or_insert(0) += 1;
    }

    count
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_subarray_sum_basic() {
        assert_eq!(subarray_sum(&[1, 1, 1], 2), 2);
        // [1,1] (idx 0,1) 和 [1,1] (idx 1,2)
    }

    #[test]
    fn test_subarray_sum_mixed() {
        assert_eq!(subarray_sum(&[1, 2, 3], 3), 2);
        // [1,2] 和 [3]
    }

    #[test]
    fn test_subarray_sum_negative() {
        assert_eq!(subarray_sum(&[1, -1, 0], 0), 3);
        // [1,-1], [-1,0,1?], [0] — actually: subarrays with sum 0:
        // [1,-1] sum=0, [-1,1] no, [0] sum=0, [1,-1,0] sum=0 → 3
    }

    #[test]
    fn test_subarray_sum_empty() {
        assert_eq!(subarray_sum(&[], 5), 0);
    }
}
