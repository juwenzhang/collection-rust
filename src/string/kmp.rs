/// KMP 子串搜索
///
/// 返回 pattern 在 text 中首次出现的起始索引，若未找到返回 None。
pub fn kmp_search(text: &str, pattern: &str) -> Option<usize> {
    if pattern.is_empty() {
        return Some(0);
    }
    if text.len() < pattern.len() {
        return None;
    }

    let text_bytes = text.as_bytes();
    let pattern_bytes = pattern.as_bytes();
    let lps = build_lps(pattern_bytes);

    let mut i = 0; // text 指针
    let mut j = 0; // pattern 指针

    while i < text_bytes.len() {
        if text_bytes[i] == pattern_bytes[j] {
            i += 1;
            j += 1;
            if j == pattern_bytes.len() {
                return Some(i - j);
            }
        } else if j > 0 {
            j = lps[j - 1];
        } else {
            i += 1;
        }
    }

    None
}

/// 构建 LPS（Longest Proper Prefix which is also Suffix）数组
fn build_lps(pattern: &[u8]) -> Vec<usize> {
    let m = pattern.len();
    let mut lps = vec![0; m];
    let mut len = 0; // 当前最长前缀后缀长度
    let mut i = 1;

    while i < m {
        if pattern[i] == pattern[len] {
            len += 1;
            lps[i] = len;
            i += 1;
        } else if len > 0 {
            len = lps[len - 1];
        } else {
            lps[i] = 0;
            i += 1;
        }
    }

    lps
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_kmp_found() {
        assert_eq!(kmp_search("hello world", "world"), Some(6));
        assert_eq!(kmp_search("abcabcabc", "abc"), Some(0));
        assert_eq!(kmp_search("abcabcabc", "cab"), Some(2));
    }

    #[test]
    fn test_kmp_not_found() {
        assert_eq!(kmp_search("abcdef", "xyz"), None);
        assert_eq!(kmp_search("abc", "abcd"), None);
    }

    #[test]
    fn test_kmp_empty_pattern() {
        assert_eq!(kmp_search("hello", ""), Some(0));
    }

    #[test]
    fn test_kmp_empty_text() {
        assert_eq!(kmp_search("", "a"), None);
    }

    #[test]
    fn test_kmp_repeating_pattern() {
        assert_eq!(kmp_search("aaaaa", "aaa"), Some(0));
        assert_eq!(kmp_search("abababab", "abab"), Some(0));
    }

    #[test]
    fn test_kmp_chinese() {
        assert_eq!(kmp_search("你好世界", "世界"), Some(6)); // UTF-8 字节偏移
    }
}
