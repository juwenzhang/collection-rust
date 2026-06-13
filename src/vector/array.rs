/// 三数之和：返回所有和为 0 且不重复的三元组
pub fn three_sum(nums: &[i32]) -> Vec<Vec<i32>> {
    let mut nums = nums.to_vec();
    nums.sort();
    let n = nums.len();
    let mut result = Vec::new();

    for i in 0..n {
        if i > 0 && nums[i] == nums[i - 1] {
            continue;
        }
        let target = -nums[i];
        let mut l = i + 1;
        let mut r = n - 1;
        while l < r {
            let sum = nums[l] + nums[r];
            match sum.cmp(&target) {
                std::cmp::Ordering::Less => l += 1,
                std::cmp::Ordering::Greater => r -= 1,
                std::cmp::Ordering::Equal => {
                    result.push(vec![nums[i], nums[l], nums[r]]);
                    while l < r && nums[l] == nums[l + 1] { l += 1; }
                    while l < r && nums[r] == nums[r - 1] { r -= 1; }
                    l += 1;
                    r -= 1;
                }
            }
        }
    }

    result
}

/// Kadane 算法：最大子数组和
pub fn max_subarray(nums: &[i32]) -> i32 {
    let mut max_so_far = nums[0];
    let mut current = nums[0];
    for &num in &nums[1..] {
        current = num.max(current + num);
        max_so_far = max_so_far.max(current);
    }
    max_so_far
}

/// 除自身外数组的乘积（不允许除法）
pub fn product_except_self(nums: &[i32]) -> Vec<i32> {
    let n = nums.len();
    let mut result = vec![1; n];

    // 左侧乘积
    let mut left = 1;
    for i in 0..n {
        result[i] = left;
        left *= nums[i];
    }

    // 右侧乘积
    let mut right = 1;
    for i in (0..n).rev() {
        result[i] *= right;
        right *= nums[i];
    }

    result
}

/// 合并重叠区间 [[start, end], ...]
pub fn merge_intervals(intervals: &[Vec<i32>]) -> Vec<Vec<i32>> {
    if intervals.is_empty() {
        return vec![];
    }

    let mut sorted = intervals.to_vec();
    sorted.sort_by_key(|iv| iv[0]);

    let mut result: Vec<Vec<i32>> = vec![sorted[0].clone()];

    for iv in sorted.iter().skip(1) {
        let last = result.last_mut().unwrap();
        if iv[0] <= last[1] {
            last[1] = last[1].max(iv[1]);
        } else {
            result.push(iv.clone());
        }
    }

    result
}

/// 轮转数组：将数组向右旋转 k 步（三次反转，O(1) 空间）
pub fn rotate(nums: &mut Vec<i32>, k: usize) {
    let n = nums.len();
    if n == 0 { return; }
    let k = k % n;
    if k == 0 { return; }
    nums.reverse();
    nums[..k].reverse();
    nums[k..].reverse();
}

/// 移动零：将所有 0 移到数组末尾，保持非零元素相对顺序
pub fn move_zeroes(nums: &mut Vec<i32>) {
    let mut write = 0;
    for read in 0..nums.len() {
        if nums[read] != 0 {
            nums.swap(read, write);
            write += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_three_sum() {
        let result = three_sum(&[-1, 0, 1, 2, -1, -4]);
        assert_eq!(result, vec![vec![-1, -1, 2], vec![-1, 0, 1]]);
    }

    #[test]
    fn test_max_subarray() {
        assert_eq!(max_subarray(&[-2, 1, -3, 4, -1, 2, 1, -5, 4]), 6);
        assert_eq!(max_subarray(&[1]), 1);
        assert_eq!(max_subarray(&[-1]), -1);
    }

    #[test]
    fn test_product_except_self() {
        assert_eq!(product_except_self(&[1, 2, 3, 4]), vec![24, 12, 8, 6]);
        assert_eq!(product_except_self(&[-1, 1, 0, -3, 3]), vec![0, 0, 9, 0, 0]);
    }

    #[test]
    fn test_merge_intervals() {
        let input = vec![
            vec![1, 3], vec![2, 6], vec![8, 10], vec![15, 18],
        ];
        assert_eq!(
            merge_intervals(&input),
            vec![vec![1, 6], vec![8, 10], vec![15, 18]]
        );
    }

    #[test]
    fn test_rotate() {
        let mut nums = vec![1, 2, 3, 4, 5, 6, 7];
        rotate(&mut nums, 3);
        assert_eq!(nums, vec![5, 6, 7, 1, 2, 3, 4]);
    }

    #[test]
    fn test_move_zeroes() {
        let mut nums = vec![0, 1, 0, 3, 12];
        move_zeroes(&mut nums);
        assert_eq!(nums, vec![1, 3, 12, 0, 0]);
    }
}
