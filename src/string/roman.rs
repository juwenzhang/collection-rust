use std::collections::HashMap;

/// 罗马数字转整数
///
/// 支持 I(1) V(5) X(10) L(50) C(100) D(500) M(1000)
pub fn roman_to_int(s: &str) -> i32 {
    let map: HashMap<char, i32> = [
        ('I', 1),
        ('V', 5),
        ('X', 10),
        ('L', 50),
        ('C', 100),
        ('D', 500),
        ('M', 1000),
    ]
    .into_iter()
    .collect();

    let chars: Vec<char> = s.chars().collect();
    let mut result = 0;

    for i in 0..chars.len() {
        let current = map[&chars[i]];
        if i + 1 < chars.len() && current < map[&chars[i + 1]] {
            result -= current;
        } else {
            result += current;
        }
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_roman_basic() {
        assert_eq!(roman_to_int("III"), 3);
        assert_eq!(roman_to_int("LVIII"), 58); // 50 + 5 + 3
        assert_eq!(roman_to_int("MCMXCIV"), 1994); // 1000 + 900 + 90 + 4
    }

    #[test]
    fn test_roman_subtract() {
        assert_eq!(roman_to_int("IV"), 4);
        assert_eq!(roman_to_int("IX"), 9);
        assert_eq!(roman_to_int("XL"), 40);
        assert_eq!(roman_to_int("XC"), 90);
        assert_eq!(roman_to_int("CD"), 400);
        assert_eq!(roman_to_int("CM"), 900);
    }

    #[test]
    fn test_roman_single() {
        assert_eq!(roman_to_int("I"), 1);
        assert_eq!(roman_to_int("M"), 1000);
    }
}
