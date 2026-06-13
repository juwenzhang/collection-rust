use std::collections::HashSet;
use std::hash::Hash;

/// 两个集合的交集
pub fn intersection<T: Eq + Hash + Clone>(a: &HashSet<T>, b: &HashSet<T>) -> HashSet<T> {
    a.iter().filter(|x| b.contains(x)).cloned().collect()
}

/// 两个集合的并集
pub fn union<T: Eq + Hash + Clone>(a: &HashSet<T>, b: &HashSet<T>) -> HashSet<T> {
    let mut result = a.clone();
    result.extend(b.iter().cloned());
    result
}

/// 差集：a - b（在 a 中但不在 b 中）
pub fn difference<T: Eq + Hash + Clone>(a: &HashSet<T>, b: &HashSet<T>) -> HashSet<T> {
    a.iter().filter(|x| !b.contains(x)).cloned().collect()
}

/// 判断 a 是否为 b 的子集
pub fn is_subset<T: Eq + Hash>(a: &HashSet<T>, b: &HashSet<T>) -> bool {
    a.iter().all(|x| b.contains(x))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set(arr: &[i32]) -> HashSet<i32> {
        arr.iter().copied().collect()
    }

    #[test]
    fn test_intersection() {
        let a = set(&[1, 2, 3, 4]);
        let b = set(&[3, 4, 5, 6]);
        let result = intersection(&a, &b);
        assert_eq!(result, set(&[3, 4]));
    }

    #[test]
    fn test_intersection_empty() {
        let a = set(&[1, 2]);
        let b = set(&[3, 4]);
        assert!(intersection(&a, &b).is_empty());
    }

    #[test]
    fn test_union() {
        let a = set(&[1, 2]);
        let b = set(&[2, 3]);
        assert_eq!(union(&a, &b), set(&[1, 2, 3]));
    }

    #[test]
    fn test_difference() {
        let a = set(&[1, 2, 3, 4]);
        let b = set(&[3, 4, 5]);
        assert_eq!(difference(&a, &b), set(&[1, 2]));
    }

    #[test]
    fn test_is_subset_true() {
        let a = set(&[1, 2]);
        let b = set(&[1, 2, 3, 4]);
        assert!(is_subset(&a, &b));
        assert!(is_subset(&a, &a)); // 自己
    }

    #[test]
    fn test_is_subset_false() {
        let a = set(&[1, 5]);
        let b = set(&[1, 2, 3]);
        assert!(!is_subset(&a, &b));
    }
}
