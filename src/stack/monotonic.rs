/// 每日温度：对每一天，找到需要等待几天才能遇到更高温度
pub fn daily_temperatures(temps: &[i32]) -> Vec<usize> {
    let n = temps.len();
    let mut result = vec![0; n];
    let mut stack: Vec<usize> = Vec::new(); // 单调递减栈，存索引

    for (i, &t) in temps.iter().enumerate() {
        while let Some(&top) = stack.last() {
            if temps[top] < t {
                result[top] = i - top;
                stack.pop();
            } else {
                break;
            }
        }
        stack.push(i);
    }

    result
}

/// 下一个更大元素：对 nums1 中每个元素，找它在 nums2 中的下一个更大元素
pub fn next_greater_element(nums1: &[i32], nums2: &[i32]) -> Vec<i32> {
    let mut nge = std::collections::HashMap::new();
    let mut stack: Vec<i32> = Vec::new();

    for &num in nums2 {
        while let Some(&top) = stack.last() {
            if top < num {
                nge.insert(top, num);
                stack.pop();
            } else {
                break;
            }
        }
        stack.push(num);
    }

    nums1.iter().map(|&x| nge.get(&x).copied().unwrap_or(-1)).collect()
}

/// 柱状图中最大矩形面积（单调递增栈）
pub fn largest_rectangle(heights: &[i32]) -> i32 {
    let mut max_area = 0;
    let mut stack: Vec<usize> = Vec::new();

    for (i, &h) in heights.iter().enumerate() {
        while let Some(&top) = stack.last() {
            if heights[top] > h {
                stack.pop();
                let width = if let Some(&prev) = stack.last() {
                    i - prev - 1
                } else {
                    i
                } as i32;
                max_area = max_area.max(heights[top] * width);
            } else {
                break;
            }
        }
        stack.push(i);
    }

    // 处理栈中剩余元素
    let n = heights.len();
    while let Some(top) = stack.pop() {
        let width = if let Some(&prev) = stack.last() {
            n - prev - 1
        } else {
            n
        } as i32;
        max_area = max_area.max(heights[top] * width);
    }

    max_area
}

/// 逆波兰表达式求值（Vec 模拟栈）
pub fn eval_rpn(tokens: &[String]) -> i32 {
    let mut stack: Vec<i32> = Vec::new();

    for token in tokens {
        match token.as_str() {
            "+" => {
                let b = stack.pop().unwrap();
                let a = stack.pop().unwrap();
                stack.push(a + b);
            }
            "-" => {
                let b = stack.pop().unwrap();
                let a = stack.pop().unwrap();
                stack.push(a - b);
            }
            "*" => {
                let b = stack.pop().unwrap();
                let a = stack.pop().unwrap();
                stack.push(a * b);
            }
            "/" => {
                let b = stack.pop().unwrap();
                let a = stack.pop().unwrap();
                stack.push(a / b);
            }
            _ => stack.push(token.parse().unwrap()),
        }
    }

    stack[0]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tokens(arr: &[&str]) -> Vec<String> {
        arr.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn test_daily_temperatures() {
        assert_eq!(
            daily_temperatures(&[73, 74, 75, 71, 69, 72, 76, 73]),
            vec![1, 1, 4, 2, 1, 1, 0, 0]
        );
    }

    #[test]
    fn test_next_greater() {
        assert_eq!(
            next_greater_element(&[4, 1, 2], &[1, 3, 4, 2]),
            vec![-1, 3, -1]
        );
        assert_eq!(
            next_greater_element(&[2, 4], &[1, 2, 3, 4]),
            vec![3, -1]
        );
    }

    #[test]
    fn test_largest_rectangle() {
        assert_eq!(largest_rectangle(&[2, 1, 5, 6, 2, 3]), 10);
        assert_eq!(largest_rectangle(&[2, 4]), 4);
        assert_eq!(largest_rectangle(&[]), 0);
    }

    #[test]
    fn test_eval_rpn() {
        assert_eq!(eval_rpn(&tokens(&["2", "1", "+", "3", "*"])), 9);
        assert_eq!(eval_rpn(&tokens(&["4", "13", "5", "/", "+"])), 6);
        assert_eq!(
            eval_rpn(&tokens(&["10", "6", "9", "3", "/", "-", "*"])),
            30
        );
    }
}
