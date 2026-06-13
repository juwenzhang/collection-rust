/// 判断括号是否合法匹配
///
/// 支持 `()` `[]` `{}` 三种括号，支持嵌套。
pub fn valid_parentheses(s: &str) -> bool {
    let mut stack = Vec::new();
    for ch in s.chars() {
        match ch {
            '(' | '[' | '{' => stack.push(ch),
            ')' => {
                if stack.pop() != Some('(') {
                    return false;
                }
            }
            ']' => {
                if stack.pop() != Some('[') {
                    return false;
                }
            }
            '}' => {
                if stack.pop() != Some('{') {
                    return false;
                }
            }
            _ => {} // 忽略其他字符
        }
    }
    stack.is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_valid_basic() {
        assert!(valid_parentheses("()"));
        assert!(valid_parentheses("()[]{}"));
        assert!(valid_parentheses("{[()]}"));
    }

    #[test]
    fn test_invalid() {
        assert!(!valid_parentheses("(]"));
        assert!(!valid_parentheses("([)]"));
        assert!(!valid_parentheses("(()"));
    }

    #[test]
    fn test_empty() {
        assert!(valid_parentheses(""));
    }

    #[test]
    fn test_single() {
        assert!(!valid_parentheses("("));
        assert!(!valid_parentheses("]"));
    }

    #[test]
    fn test_with_other_chars() {
        // 忽略非括号字符
        assert!(valid_parentheses("(a + b)"));
        assert!(valid_parentheses("a + [b - (c * d)]"));
    }
}
