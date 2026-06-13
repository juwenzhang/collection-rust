/// 手写单向链表节点
struct Node<T> {
    value: T,
    next: Option<Box<Node<T>>>,
}

/// 手写单向链表
pub struct SinglyList<T> {
    head: Option<Box<Node<T>>>,
    len: usize,
}

impl<T> SinglyList<T> {
    pub fn new() -> Self {
        SinglyList { head: None, len: 0 }
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// 头插
    pub fn push_front(&mut self, value: T) {
        self.head = Some(Box::new(Node {
            value,
            next: self.head.take(),
        }));
        self.len += 1;
    }

    /// 头删
    pub fn pop_front(&mut self) -> Option<T> {
        self.head.take().map(|mut node| {
            self.head = node.next.take();
            self.len -= 1;
            node.value
        })
    }

    /// 尾插
    pub fn push_back(&mut self, value: T) {
        let new_node = Box::new(Node { value, next: None });
        let mut current = &mut self.head;
        while let Some(node) = current {
            current = &mut node.next;
        }
        *current = Some(new_node);
        self.len += 1;
    }

    pub fn iter(&self) -> Iter<'_, T> {
        Iter { current: self.head.as_deref() }
    }

    pub fn into_vec(mut self) -> Vec<T> {
        let mut result = Vec::with_capacity(self.len);
        let mut current = self.head.take();
        while let Some(mut node) = current {
            result.push(node.value);
            current = node.next.take();
        }
        result
    }
}

pub struct Iter<'a, T> {
    current: Option<&'a Node<T>>,
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;
    fn next(&mut self) -> Option<Self::Item> {
        self.current.map(|node| {
            self.current = node.next.as_deref();
            &node.value
        })
    }
}

impl<T> Drop for SinglyList<T> {
    fn drop(&mut self) {
        let mut current = self.head.take();
        while let Some(mut node) = current {
            current = node.next.take();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_push_pop_front() {
        let mut list = SinglyList::new();
        list.push_front(1);
        list.push_front(2);
        assert_eq!(list.len(), 2);
        assert_eq!(list.pop_front(), Some(2));
        assert_eq!(list.pop_front(), Some(1));
        assert_eq!(list.pop_front(), None);
    }

    #[test]
    fn test_push_back() {
        let mut list = SinglyList::new();
        list.push_back(1);
        list.push_back(2);
        list.push_back(3);
        assert_eq!(list.into_vec(), vec![1, 2, 3]);
    }

    #[test]
    fn test_iter() {
        let mut list = SinglyList::new();
        list.push_back(10);
        list.push_back(20);
        let items: Vec<i32> = list.iter().copied().collect();
        assert_eq!(items, vec![10, 20]);
    }
}
