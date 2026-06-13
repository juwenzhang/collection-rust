/// 编辑距离（Levenshtein Distance）
///
/// 将一个字符串转换成另一个所需的最少单字符编辑操作次数
///（插入、删除、替换各算一次）。
pub fn edit_distance(a: &str, b: &str) -> usize {
    let a_chars: Vec<char> = a.chars().collect();
    let b_chars: Vec<char> = b.chars().collect();
    let m = a_chars.len();
    let n = b_chars.len();

    // dp[i][j] = a[0..i] 与 b[0..j] 的编辑距离
    let mut dp = vec![vec![0usize; n + 1]; m + 1];

    for i in 0..=m {
        dp[i][0] = i; // 全部删除
    }
    for j in 0..=n {
        dp[0][j] = j; // 全部插入
    }

    for i in 1..=m {
        for j in 1..=n {
            let cost = if a_chars[i - 1] == b_chars[j - 1] { 0 } else { 1 };
            dp[i][j] = (dp[i - 1][j] + 1)          // 删除
                .min(dp[i][j - 1] + 1)             // 插入
                .min(dp[i - 1][j - 1] + cost);     // 替换/不变
        }
    }

    dp[m][n]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_edit_same() {
        assert_eq!(edit_distance("hello", "hello"), 0);
    }

    #[test]
    fn test_edit_empty() {
        assert_eq!(edit_distance("", ""), 0);
        assert_eq!(edit_distance("abc", ""), 3);
        assert_eq!(edit_distance("", "abc"), 3);
    }

    #[test]
    fn test_edit_replace() {
        assert_eq!(edit_distance("kitten", "sitten"), 1); // k → s
        assert_eq!(edit_distance("sitten", "sittin"), 1); // e → i
    }

    #[test]
    fn test_edit_insert_delete() {
        assert_eq!(edit_distance("horse", "ros"), 3);
        // horse → rorse (h→r) → rose (删 r) → ros (删 e)
    }

    #[test]
    fn test_edit_chinese() {
        assert_eq!(edit_distance("你好世界", "你好"), 2);
        assert_eq!(edit_distance("编程", "编码"), 1);
    }

    #[test]
    fn test_edit_completely_different() {
        assert_eq!(edit_distance("abc", "xyz"), 3);
    }
}
