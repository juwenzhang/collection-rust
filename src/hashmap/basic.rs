use std::collections::HashMap;

/// 统计文本中每个单词的出现次数（按空白字符分词）
pub fn word_count(text: &str) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for word in text.split_whitespace() {
        let word = word.trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase();
        if !word.is_empty() {
            *counts.entry(word).or_insert(0) += 1;
        }
    }
    counts
}

/// 找出数组中的多数元素（出现次数 > n/2）
///
/// Boyer-Moore 投票算法，O(n) 时间 O(1) 空间。
pub fn majority_element(nums: &[i32]) -> Option<i32> {
    if nums.is_empty() {
        return None;
    }

    let mut candidate = nums[0];
    let mut count = 1;

    for &num in &nums[1..] {
        if count == 0 {
            candidate = num;
        }
        count += if num == candidate { 1 } else { -1 };
    }

    // 验证是否真正占多数
    let occurrences = nums.iter().filter(|&&n| n == candidate).count();
    if occurrences > nums.len() / 2 {
        Some(candidate)
    } else {
        None
    }
}

/// 返回第一个出现次数 ≥ 2 的字符，若没有则返回 None
pub fn first_repeating_char(s: &str) -> Option<char> {
    let mut seen = HashMap::new();
    for ch in s.chars() {
        let count = seen.entry(ch).or_insert(0);
        *count += 1;
        if *count == 2 {
            return Some(ch);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_word_count() {
        let counts = word_count("hello world hello rust");
        assert_eq!(counts.get("hello"), Some(&2));
        assert_eq!(counts.get("world"), Some(&1));
        assert_eq!(counts.get("rust"), Some(&1));
    }

    #[test]
    fn test_word_count_punctuation() {
        let counts = word_count("Rust is fast. Rust is safe!");
        assert_eq!(counts.get("rust"), Some(&2));
    }

    #[test]
    fn test_majority_element() {
        assert_eq!(majority_element(&[3, 2, 3]), Some(3));
        assert_eq!(majority_element(&[2, 2, 1, 1, 1, 2, 2]), Some(2));
    }

    #[test]
    fn test_majority_no_majority() {
        assert_eq!(majority_element(&[1, 2, 3]), None);
        assert_eq!(majority_element(&[]), None);
    }

    #[test]
    fn test_first_repeating_char() {
        assert_eq!(first_repeating_char("abcba"), Some('b'));
        assert_eq!(first_repeating_char("abcdef"), None);
    }
}
