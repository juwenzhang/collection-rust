pub fn bubble_sort<T: Ord>(v: &mut Vec<T>) {
    let n = v.len();
    if n <= 1 {
        return;
    }
    for i in 0..n - 1 {
        let mut swapped = false;
        for j in 0..n - i - 1 {
            if v[j] > v[j + 1] {
                v.swap(j, j + 1);
                swapped = true;
            }
        }
        if !swapped {
            break;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sort_int() {
        let mut v = vec![5, 2, 8, 1, 3];
        bubble_sort(&mut v);
        assert_eq!(&v[..], &[1, 2, 3, 5, 8]);
    }

    #[test]
    fn test_sort_empty() {
        let mut v: Vec<i32> = vec![];
        bubble_sort(&mut v);
        assert!(v.is_empty());
    }

    #[test]
    fn test_sort_single() {
        let mut v = vec![42];
        bubble_sort(&mut v);
        assert_eq!(&v[..], &[42]);
    }

    #[test]
    fn test_sort_already_sorted() {
        let mut v = vec![1, 2, 3, 4, 5];
        bubble_sort(&mut v);
        assert_eq!(&v[..], &[1, 2, 3, 4, 5]);
    }

    #[test]
    fn test_sort_reverse() {
        let mut v = vec![5, 4, 3, 2, 1];
        bubble_sort(&mut v);
        assert_eq!(&v[..], &[1, 2, 3, 4, 5]);
    }

    #[test]
    fn test_sort_duplicates() {
        let mut v = vec![3, 1, 2, 1, 3];
        bubble_sort(&mut v);
        assert_eq!(&v[..], &[1, 1, 2, 3, 3]);
    }

    #[test]
    fn test_sort_strings() {
        let mut v = vec!["zebra", "apple", "moon", "banana"];
        bubble_sort(&mut v);
        assert_eq!(&v[..], &["apple", "banana", "moon", "zebra"]);
    }

    #[test]
    fn test_sort_same_elements() {
        let mut v = vec![7, 7, 7, 7];
        bubble_sort(&mut v);
        assert_eq!(&v[..], &[7, 7, 7, 7]);
    }

    #[test]
    fn test_sort_two_elements() {
        let mut v = vec![2, 1];
        bubble_sort(&mut v);
        assert_eq!(&v[..], &[1, 2]);
    }
}
