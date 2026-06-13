/// 最长回文子串（中心扩展法）
pub fn longest_palindrome(s: &str) -> String {
    let chars: Vec<char> = s.chars().collect();
    let n = chars.len();
    if n <= 1 {
        return s.to_string();
    }

    let mut start = 0;
    let mut max_len = 0;

    for i in 0..n {
        let len1 = expand(&chars, i, i);       // 奇数长度
        let len2 = expand(&chars, i, i + 1);   // 偶数长度
        let len = len1.max(len2);

        if len > max_len {
            max_len = len;
            start = i - (len - 1) / 2;
        }
    }

    chars[start..start + max_len].iter().collect()
}

fn expand(chars: &[char], mut left: usize, mut right: usize) -> usize {
    while right < chars.len() && chars[left] == chars[right] {
        if left == 0 {
            return right - left + 1;
        }
        left -= 1;
        right += 1;
    }
    // 回退前一轮
    right - left - 1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_palindrome_odd() {
        assert_eq!(longest_palindrome("babad"), "bab"); // or "aba"
        let result = longest_palindrome("babad");
        assert!(result == "bab" || result == "aba");
    }

    #[test]
    fn test_palindrome_even() {
        assert_eq!(longest_palindrome("cbbd"), "bb");
    }

    #[test]
    fn test_palindrome_single() {
        assert_eq!(longest_palindrome("a"), "a");
    }

    #[test]
    fn test_palindrome_empty() {
        assert_eq!(longest_palindrome(""), "");
    }

    #[test]
    fn test_palindrome_all_same() {
        assert_eq!(longest_palindrome("aaaa"), "aaaa");
    }
}
