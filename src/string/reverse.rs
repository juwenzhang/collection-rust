/// 反转字符串
pub fn reverse_string(s: &str) -> String {
    s.chars().rev().collect()
}

/// 判断是否为回文串（忽略大小写、只比字母数字）
pub fn is_palindrome(s: &str) -> bool {
    let chars: Vec<char> = s
        .chars()
        .filter(|c| c.is_alphanumeric())
        .map(|c| c.to_ascii_lowercase())
        .collect();
    let len = chars.len();
    for i in 0..len / 2 {
        if chars[i] != chars[len - 1 - i] {
            return false;
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_reverse() {
        assert_eq!(reverse_string("hello"), "olleh");
        assert_eq!(reverse_string("rust"), "tsur");
        assert_eq!(reverse_string(""), "");
        assert_eq!(reverse_string("a"), "a");
        assert_eq!(reverse_string("你好世界"), "界世好你");
    }

    #[test]
    fn test_palindrome_basic() {
        assert!(is_palindrome("racecar"));
        assert!(is_palindrome("madam"));
        assert!(!is_palindrome("hello"));
    }

    #[test]
    fn test_palindrome_ignore_case() {
        assert!(is_palindrome("RaceCar"));
        assert!(is_palindrome("A man a plan a canal Panama"));
        assert!(!is_palindrome("Rust"));
    }

    #[test]
    fn test_palindrome_empty() {
        assert!(is_palindrome(""));
        assert!(is_palindrome("a"));
    }
}
