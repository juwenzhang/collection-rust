/// 查找字符串数组的最长公共前缀
pub fn longest_common_prefix(strs: &[String]) -> String {
    if strs.is_empty() {
        return String::new();
    }

    let first = &strs[0];
    for (i, ch) in first.chars().enumerate() {
        for s in strs.iter().skip(1) {
            if s.chars().nth(i) != Some(ch) {
                return first[..i].to_string();
            }
        }
    }

    first.clone()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn to_strings(arr: &[&str]) -> Vec<String> {
        arr.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn test_common_prefix() {
        let strs = to_strings(&["flower", "flow", "flight"]);
        assert_eq!(longest_common_prefix(&strs), "fl");
    }

    #[test]
    fn test_no_common_prefix() {
        let strs = to_strings(&["dog", "racecar", "car"]);
        assert_eq!(longest_common_prefix(&strs), "");
    }

    #[test]
    fn test_all_same() {
        let strs = to_strings(&["rust", "rust", "rust"]);
        assert_eq!(longest_common_prefix(&strs), "rust");
    }

    #[test]
    fn test_empty_list() {
        assert_eq!(longest_common_prefix(&[]), "");
    }

    #[test]
    fn test_single() {
        let strs = to_strings(&["hello"]);
        assert_eq!(longest_common_prefix(&strs), "hello");
    }
}
