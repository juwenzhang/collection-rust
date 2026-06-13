use std::collections::HashSet;

/// 快乐数：对一个正整数，每次将其替换为各位数字的平方和，
/// 重复这个过程，如果最终得到 1 则是快乐数，否则会进入循环。
pub fn is_happy(n: i32) -> bool {
    let mut seen = HashSet::new();
    let mut current = n;

    while current != 1 {
        if !seen.insert(current) {
            return false; // 进入循环
        }
        current = digit_square_sum(current);
    }

    true
}

fn digit_square_sum(mut n: i32) -> i32 {
    let mut sum = 0;
    while n > 0 {
        let d = n % 10;
        sum += d * d;
        n /= 10;
    }
    sum
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_happy_numbers() {
        assert!(is_happy(19));
        // 19 → 82 → 68 → 100 → 1
        assert!(is_happy(1));
        assert!(is_happy(7));
        assert!(is_happy(10));
        assert!(is_happy(100));
    }

    #[test]
    fn test_unhappy_numbers() {
        assert!(!is_happy(2));
        assert!(!is_happy(3));
        assert!(!is_happy(4));
    }
}
