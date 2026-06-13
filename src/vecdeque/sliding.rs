use std::collections::VecDeque;

/// 双端队列判断回文（两端同时向中间比较）
pub fn is_palindrome(s: &str) -> bool {
    let mut deque: VecDeque<char> = s.chars().collect();
    while deque.len() > 1 {
        if deque.pop_front() != deque.pop_back() {
            return false;
        }
    }
    true
}

/// 滑动窗口最大值
///
/// 返回每个大小为 k 的窗口中最大值的数组，O(n)。
pub fn max_sliding_window(nums: &[i32], k: usize) -> Vec<i32> {
    if nums.is_empty() || k == 0 {
        return vec![];
    }

    let mut result = Vec::with_capacity(nums.len() - k + 1);
    let mut deque = VecDeque::new(); // 存储索引，队首=当前窗口最大值

    for (i, &num) in nums.iter().enumerate() {
        // 移除超出窗口范围的索引
        if let Some(&front) = deque.front() {
            if front + k == i {
                deque.pop_front();
            }
        }

        // 维护递减：从队尾移除所有小于当前值的索引
        while let Some(&back) = deque.back() {
            if nums[back] <= num {
                deque.pop_back();
            } else {
                break;
            }
        }

        deque.push_back(i);

        // 窗口形成后记录最大值
        if i >= k - 1 {
            result.push(nums[*deque.front().unwrap()]);
        }
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_palindrome_deque() {
        assert!(is_palindrome("racecar"));
        assert!(is_palindrome("madam"));
        assert!(!is_palindrome("hello"));
        assert!(is_palindrome(""));
        assert!(is_palindrome("a"));
    }

    #[test]
    fn test_sliding_window() {
        assert_eq!(
            max_sliding_window(&[1, 3, -1, -3, 5, 3, 6, 7], 3),
            vec![3, 3, 5, 5, 6, 7]
        );
    }

    #[test]
    fn test_sliding_window_single() {
        assert_eq!(max_sliding_window(&[1], 1), vec![1]);
    }

    #[test]
    fn test_sliding_window_empty() {
        assert_eq!(max_sliding_window(&[], 3), vec![]);
    }

    #[test]
    fn test_sliding_window_all_same() {
        assert_eq!(max_sliding_window(&[7, 7, 7, 7], 2), vec![7, 7, 7]);
    }
}
