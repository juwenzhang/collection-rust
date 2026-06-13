/// 原地去除已排序 Vec 中的连续重复元素
pub fn dedup_sorted<T: Eq>(v: &mut Vec<T>) {
    if v.len() <= 1 {
        return;
    }

    let mut write = 1;
    for read in 1..v.len() {
        if v[read] != v[write - 1] {
            v.swap(read, write);
            write += 1;
        }
    }

    v.truncate(write);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dedup_no_duplicates() {
        let mut v = vec![1, 2, 3, 4, 5];
        dedup_sorted(&mut v);
        assert_eq!(&v[..], &[1, 2, 3, 4, 5]);
    }

    #[test]
    fn test_dedup_all_same() {
        let mut v = vec![7, 7, 7, 7];
        dedup_sorted(&mut v);
        assert_eq!(&v[..], &[7]);
        assert_eq!(v.len(), 1);
    }

    #[test]
    fn test_dedup_mixed() {
        let mut v = vec![1, 1, 2, 2, 2, 3, 3, 4];
        dedup_sorted(&mut v);
        assert_eq!(&v[..], &[1, 2, 3, 4]);
    }

    #[test]
    fn test_dedup_empty() {
        let mut v: Vec<i32> = vec![];
        dedup_sorted(&mut v);
        assert!(v.is_empty());
    }

    #[test]
    fn test_dedup_single() {
        let mut v = vec![42];
        dedup_sorted(&mut v);
        assert_eq!(&v[..], &[42]);
    }

    #[test]
    fn test_dedup_two_same() {
        let mut v = vec![5, 5];
        dedup_sorted(&mut v);
        assert_eq!(&v[..], &[5]);
    }

    #[test]
    fn test_dedup_two_diff() {
        let mut v = vec![1, 2];
        dedup_sorted(&mut v);
        assert_eq!(&v[..], &[1, 2]);
    }

    #[test]
    fn test_dedup_head_tail_dupes() {
        let mut v = vec![1, 1, 2, 3, 4, 4];
        dedup_sorted(&mut v);
        assert_eq!(&v[..], &[1, 2, 3, 4]);
    }

    #[test]
    fn test_dedup_strings() {
        let mut v = vec!["a", "a", "b", "c", "c"];
        dedup_sorted(&mut v);
        assert_eq!(&v[..], &["a", "b", "c"]);
    }

    #[test]
    fn test_dedup_after_merge() {
        let mut v = vec![1, 1, 2, 2, 3, 3, 4, 4, 5, 5];
        dedup_sorted(&mut v);
        assert_eq!(&v[..], &[1, 2, 3, 4, 5]);
    }
}
