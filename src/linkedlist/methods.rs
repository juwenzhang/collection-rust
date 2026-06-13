use std::collections::LinkedList;

/// 反转链表（返回新的链表）
pub fn reverse(list: &LinkedList<i32>) -> LinkedList<i32> {
    let mut result = LinkedList::new();
    for &item in list.iter() {
        result.push_front(item);
    }
    result
}

/// 原地反转链表
pub fn reverse_in_place(list: &mut LinkedList<i32>) {
    let mut tail = list.split_off(0);
    while let Some(val) = tail.pop_front() {
        list.push_front(val);
    }
}

/// 删除链表中所有等于 target 的节点
pub fn remove_all(list: &mut LinkedList<i32>, target: i32) {
    // LinkedList 不便于按位置删除，最简洁的方式：收集保留的值后重建
    let kept: Vec<i32> = list.iter().copied().filter(|&x| x != target).collect();
    list.clear();
    for val in kept {
        list.push_back(val);
    }
}

/// 返回链表中间节点的值（快慢指针，单次遍历）
pub fn middle_value(list: &LinkedList<i32>) -> Option<i32> {
    if list.is_empty() {
        return None;
    }

    let mut slow = list.iter();
    let mut fast = list.iter();

    loop {
        fast.next(); // 快指针走两步
        if fast.next().is_none() {
            break;
        }
        slow.next(); // 慢指针走一步
    }

    slow.next().copied()
}

/// 合并两个已排序链表
pub fn merge_sorted_lists(
    a: &LinkedList<i32>,
    b: &LinkedList<i32>,
) -> LinkedList<i32> {
    let mut result = LinkedList::new();
    let mut iter_a = a.iter().copied().peekable();
    let mut iter_b = b.iter().copied().peekable();

    loop {
        match (iter_a.peek(), iter_b.peek()) {
            (Some(&x), Some(&y)) if x <= y => {
                result.push_back(x);
                iter_a.next();
            }
            (Some(_), Some(&y)) => {
                result.push_back(y);
                iter_b.next();
            }
            (Some(&x), None) => {
                result.push_back(x);
                iter_a.next();
            }
            (None, Some(&y)) => {
                result.push_back(y);
                iter_b.next();
            }
            (None, None) => break,
        }
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    fn list(arr: &[i32]) -> LinkedList<i32> {
        arr.iter().copied().collect()
    }

    #[test]
    fn test_reverse() {
        let l = list(&[1, 2, 3]);
        let reversed = reverse(&l);
        assert_eq!(Vec::from_iter(reversed), vec![3, 2, 1]);
    }

    #[test]
    fn test_reverse_in_place() {
        let mut l = list(&[1, 2, 3, 4]);
        reverse_in_place(&mut l);
        assert_eq!(Vec::from_iter(l), vec![4, 3, 2, 1]);
    }

    #[test]
    fn test_remove_all() {
        let mut l = list(&[1, 2, 3, 2, 4]);
        remove_all(&mut l, 2);
        assert_eq!(Vec::from_iter(l), vec![1, 3, 4]);
    }

    #[test]
    fn test_middle_value() {
        assert_eq!(middle_value(&list(&[1, 2, 3, 4, 5])), Some(3));
        assert_eq!(middle_value(&list(&[1, 2, 3, 4])), Some(3));
        assert_eq!(middle_value(&LinkedList::new()), None);
    }

    #[test]
    fn test_merge_sorted() {
        let a = list(&[1, 3, 5]);
        let b = list(&[2, 4, 6]);
        let merged = merge_sorted_lists(&a, &b);
        assert_eq!(Vec::from_iter(merged), vec![1, 2, 3, 4, 5, 6]);
    }
}
