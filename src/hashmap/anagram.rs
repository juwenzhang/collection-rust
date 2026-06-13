use std::collections::HashMap;

/// 字母异位词分组
///
/// 将所有字母相同但顺序不同的字符串分到同一组。
/// 排序后作为 key 也可行，这里用字符计数签名避免排序 O(n log n)。
pub fn group_anagrams(strs: Vec<String>) -> Vec<Vec<String>> {
    let mut groups: HashMap<Vec<u8>, Vec<String>> = HashMap::new();

    for word in strs {
        let mut count = vec![0u8; 26];
        for ch in word.bytes() {
            if ch.is_ascii_lowercase() {
                count[(ch - b'a') as usize] += 1;
            }
        }
        groups.entry(count).or_default().push(word);
    }

    groups.into_values().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sort_groups(groups: Vec<Vec<String>>) -> Vec<Vec<String>> {
        let mut result: Vec<Vec<String>> = groups
            .into_iter()
            .map(|mut g| {
                g.sort();
                g
            })
            .collect();
        result.sort_by(|a, b| a[0].cmp(&b[0]));
        result
    }

    #[test]
    fn test_group_anagrams() {
        let input = vec![
            "eat".into(),
            "tea".into(),
            "tan".into(),
            "ate".into(),
            "nat".into(),
            "bat".into(),
        ];
        let result = sort_groups(group_anagrams(input));
        assert_eq!(result[0], vec!["ate", "eat", "tea"]);
        assert_eq!(result[1], vec!["bat"]);
        assert_eq!(result[2], vec!["nat", "tan"]);
    }

    #[test]
    fn test_group_single() {
        let input = vec!["hello".into()];
        let result = group_anagrams(input);
        assert_eq!(result.len(), 1);
        assert_eq!(result[0], vec!["hello"]);
    }

    #[test]
    fn test_group_empty() {
        let input: Vec<String> = vec![];
        assert!(group_anagrams(input).is_empty());
    }
}
