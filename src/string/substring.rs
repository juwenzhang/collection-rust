use std::collections::HashSet;

/// 无重复字符的最长子串（滑动窗口）
pub fn longest_unique_substring(s: &str) -> String {
    let chars: Vec<char> = s.chars().collect();
    let n = chars.len();
    if n <= 1 {
        return s.to_string();
    }

    let mut set = HashSet::new();
    let mut left = 0;
    let mut max_start = 0;
    let mut max_len = 0;

    for right in 0..n {
        while set.contains(&chars[right]) {
            set.remove(&chars[left]);
            left += 1;
        }
        set.insert(chars[right]);

        let current_len = right - left + 1;
        if current_len > max_len {
            max_len = current_len;
            max_start = left;
        }
    }

    chars[max_start..max_start + max_len].iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_unique_substring_abc() {
        assert_eq!(longest_unique_substring("abcabcbb"), "abc");
    }

    #[test]
    fn test_unique_substring_all_same() {
        assert_eq!(longest_unique_substring("bbbbb"), "b");
    }

    #[test]
    fn test_unique_substring_window() {
        assert_eq!(longest_unique_substring("pwwkew"), "wke");
    }

    #[test]
    fn test_unique_substring_empty() {
        assert_eq!(longest_unique_substring(""), "");
    }

    #[test]
    fn test_unique_substring_single() {
        assert_eq!(longest_unique_substring("a"), "a");
    }

    #[test]
    fn test_unique_substring_whole() {
        assert_eq!(longest_unique_substring("abcdef"), "abcdef");
    }
}
