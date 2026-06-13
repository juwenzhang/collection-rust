use std::collections::HashSet;

/// 最长连续序列的长度
///
/// 给定无序数组，找出其中最长连续数字序列的长度（要求 O(n) 时间）。
pub fn longest_consecutive(nums: &[i32]) -> usize {
    let set: HashSet<i32> = nums.iter().copied().collect();
    let mut max_len = 0;

    for &num in &set {
        // 只从序列起点开始拓展（前驱不在集合中）
        if !set.contains(&(num - 1)) {
            let mut current = num;
            let mut len = 1;

            while set.contains(&(current + 1)) {
                current += 1;
                len += 1;
            }

            max_len = max_len.max(len);
        }
    }

    max_len
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_consecutive_basic() {
        assert_eq!(longest_consecutive(&[100, 4, 200, 1, 3, 2]), 4);
        // 1,2,3,4 长度为 4
    }

    #[test]
    fn test_consecutive_duplicates() {
        assert_eq!(longest_consecutive(&[0, 0, -1, 1]), 3);
        // -1,0,1
    }

    #[test]
    fn test_consecutive_single() {
        assert_eq!(longest_consecutive(&[0, 3, 7, 2, 5, 8, 4, 6, 0, 1]), 9);
    }

    #[test]
    fn test_consecutive_empty() {
        assert_eq!(longest_consecutive(&[]), 0);
    }

    #[test]
    fn test_consecutive_one() {
        assert_eq!(longest_consecutive(&[5]), 1);
    }

    #[test]
    fn test_consecutive_all_same() {
        assert_eq!(longest_consecutive(&[7, 7, 7, 7]), 1);
    }
}
