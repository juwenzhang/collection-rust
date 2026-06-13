use crate::mini_vec::MiniVec;

pub fn bubble_sort<T: Ord>(v: &mut MiniVec<T>) {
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
    use crate::mini_vec::MiniVec;

    fn make_vec<T>(items: impl IntoIterator<Item = T>) -> MiniVec<T> {
        let mut v = MiniVec::new();
        for item in items {
            v.push(item);
        }
        v
    }

    #[test]
    fn test_sort_int() {
        let mut v = make_vec([5, 2, 8, 1, 3]);
        bubble_sort(&mut v);
        assert_eq!(v.as_slice(), &[1, 2, 3, 5, 8]);
    }

    #[test]
    fn test_sort_empty() {
        let mut v: MiniVec<i32> = MiniVec::new();
        bubble_sort(&mut v);
        assert!(v.as_slice().is_empty());
    }

    #[test]
    fn test_sort_single() {
        let mut v = make_vec([42]);
        bubble_sort(&mut v);
        println!("test_sort_single: {:?}", v.as_slice());
        assert_eq!(v.as_slice(), &[42]);
    }

    #[test]
    fn test_sort_already_sorted() {
        let mut v = make_vec([1, 2, 3, 4, 5]);
        bubble_sort(&mut v);
        assert_eq!(v.as_slice(), &[1, 2, 3, 4, 5]);
    }

    #[test]
    fn test_sort_reverse() {
        let mut v = make_vec([5, 4, 3, 2, 1]);
        bubble_sort(&mut v);
        assert_eq!(v.as_slice(), &[1, 2, 3, 4, 5]);
    }

    #[test]
    fn test_sort_duplicates() {
        let mut v = make_vec([3, 1, 2, 1, 3]);
        bubble_sort(&mut v);
        assert_eq!(v.as_slice(), &[1, 1, 2, 3, 3]);
    }

    #[test]
    fn test_sort_strings() {
        let mut v = MiniVec::new();
        v.push("zebra".to_string());
        v.push("apple".to_string());
        v.push("moon".to_string());
        v.push("banana".to_string());
        bubble_sort(&mut v);
        assert_eq!(
            v.as_slice(),
            &["apple", "banana", "moon", "zebra"]
        );
    }

    #[test]
    fn test_sort_same_elements() {
        let mut v = make_vec([7, 7, 7, 7]);
        bubble_sort(&mut v);
        assert_eq!(v.as_slice(), &[7, 7, 7, 7]);
    }

    #[test]
    fn test_sort_two_elements() {
        let mut v = make_vec([2, 1]);
        bubble_sort(&mut v);
        assert_eq!(v.as_slice(), &[1, 2]);
    }
}
