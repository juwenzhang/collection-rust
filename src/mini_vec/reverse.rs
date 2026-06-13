pub fn reverse<T>(v: &mut Vec<T>) {
    let n = v.len();
    for i in 0..n / 2 {
        v.swap(i, n - 1 - i);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_reverse() {
        let mut v = vec![1, 2, 3, 4, 5];
        reverse(&mut v);
        assert_eq!(&v[..], &[5, 4, 3, 2, 1]);
    }

    #[test]
    fn test_reverse_empty() {
        let mut v: Vec<i32> = vec![];
        reverse(&mut v);
        assert!(v.is_empty());
    }

    #[test]
    fn test_reverse_single() {
        let mut v = vec![42];
        reverse(&mut v);
        assert_eq!(&v[..], &[42]);
    }

    #[test]
    fn test_reverse_strings() {
        let mut v = vec!["a", "b", "c"];
        reverse(&mut v);
        assert_eq!(&v[..], &["c", "b", "a"]);
    }
}
