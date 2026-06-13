use std::collections::HashMap;

/// 统计字符串中各字符出现次数
pub fn char_frequency(s: &str) -> HashMap<char, usize> {
    let mut freq = HashMap::new();
    for ch in s.chars() {
        *freq.entry(ch).or_insert(0) += 1;
    }
    freq
}

/// 返回第一个不重复字符的索引，若不存在返回 None
pub fn first_unique_char(s: &str) -> Option<usize> {
    let mut freq = HashMap::new();
    for ch in s.chars() {
        *freq.entry(ch).or_insert(0) += 1;
    }
    for (i, ch) in s.chars().enumerate() {
        if freq[&ch] == 1 {
            return Some(i);
        }
    }
    None
}

/// 判断两个字符串是否互为字母异位词（anagram）
pub fn is_anagram(a: &str, b: &str) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut freq = HashMap::new();
    for ch in a.chars() {
        *freq.entry(ch).or_insert(0) += 1;
    }
    for ch in b.chars() {
        match freq.get_mut(&ch) {
            Some(count) if *count > 0 => *count -= 1,
            _ => return false,
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_char_frequency() {
        let freq = char_frequency("hello");
        assert_eq!(freq[&'h'], 1);
        assert_eq!(freq[&'e'], 1);
        assert_eq!(freq[&'l'], 2);
        assert_eq!(freq[&'o'], 1);
    }

    #[test]
    fn test_char_frequency_empty() {
        assert!(char_frequency("").is_empty());
    }

    #[test]
    fn test_first_unique_char() {
        assert_eq!(first_unique_char("leetcode"), Some(0));  // 'l'
        assert_eq!(first_unique_char("loveleetcode"), Some(2)); // 'v'
        assert_eq!(first_unique_char("aabb"), None);
    }

    #[test]
    fn test_is_anagram_basic() {
        assert!(is_anagram("listen", "silent"));
        assert!(is_anagram("anagram", "nagaram"));
        assert!(!is_anagram("rat", "car"));
    }

    #[test]
    fn test_is_anagram_empty() {
        assert!(is_anagram("", ""));
        assert!(!is_anagram("a", ""));
    }
}
