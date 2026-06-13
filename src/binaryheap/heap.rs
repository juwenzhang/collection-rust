use std::alloc::{self, Layout};
use std::ptr;

/// 手写二叉堆（最大堆）
pub struct MaxHeap<T: Ord> {
    data: *mut T,
    len: usize,
    cap: usize,
}

impl<T: Ord> MaxHeap<T> {
    pub fn new() -> Self {
        MaxHeap {
            data: ptr::NonNull::<T>::dangling().as_ptr(),
            len: 0,
            cap: 0,
        }
    }

    pub fn len(&self) -> usize { self.len }
    pub fn is_empty(&self) -> bool { self.len == 0 }

    pub fn push(&mut self, value: T) {
        if self.len == self.cap {
            self.grow();
        }
        unsafe { ptr::write(self.data.add(self.len), value); }
        self.sift_up(self.len);
        self.len += 1;
    }

    pub fn pop(&mut self) -> Option<T> {
        if self.is_empty() {
            return None;
        }
        let result = unsafe { ptr::read(self.data) };
        self.len -= 1;
        if self.len > 0 {
            unsafe { ptr::copy_nonoverlapping(self.data.add(self.len), self.data, 1); }
            self.sift_down(0);
        }
        Some(result)
    }

    pub fn peek(&self) -> Option<&T> {
        if self.is_empty() {
            None
        } else {
            Some(unsafe { &*self.data })
        }
    }

    fn sift_up(&mut self, mut idx: usize) {
        while idx > 0 {
            let parent = (idx - 1) / 2;
            unsafe {
                if *self.data.add(idx) > *self.data.add(parent) {
                    ptr::swap(self.data.add(idx), self.data.add(parent));
                    idx = parent;
                } else {
                    break;
                }
            }
        }
    }

    fn sift_down(&mut self, mut idx: usize) {
        loop {
            let left = idx * 2 + 1;
            let right = idx * 2 + 2;
            let mut largest = idx;
            unsafe {
                if left < self.len && *self.data.add(left) > *self.data.add(largest) {
                    largest = left;
                }
                if right < self.len && *self.data.add(right) > *self.data.add(largest) {
                    largest = right;
                }
                if largest != idx {
                    ptr::swap(self.data.add(idx), self.data.add(largest));
                    idx = largest;
                } else {
                    break;
                }
            }
        }
    }

    fn grow(&mut self) {
        let new_cap = if self.cap == 0 { 4 } else { self.cap * 2 };
        let new_layout = Layout::array::<T>(new_cap).unwrap();
        let new_ptr = unsafe { alloc::alloc(new_layout) as *mut T };
        if self.len > 0 {
            unsafe {
                ptr::copy_nonoverlapping(self.data, new_ptr, self.len);
            }
        }
        if self.cap > 0 {
            let old_layout = Layout::array::<T>(self.cap).unwrap();
            unsafe { alloc::dealloc(self.data as *mut u8, old_layout); }
        }
        self.data = new_ptr;
        self.cap = new_cap;
    }
}

impl<T: Ord> Drop for MaxHeap<T> {
    fn drop(&mut self) {
        if self.cap > 0 && std::mem::size_of::<T>() > 0 {
            for i in 0..self.len {
                unsafe { ptr::drop_in_place(self.data.add(i)); }
            }
            let layout = Layout::array::<T>(self.cap).unwrap();
            unsafe { alloc::dealloc(self.data as *mut u8, layout); }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_push_pop() {
        let mut heap = MaxHeap::new();
        heap.push(3);
        heap.push(1);
        heap.push(4);
        heap.push(2);
        assert_eq!(heap.pop(), Some(4));
        assert_eq!(heap.pop(), Some(3));
        assert_eq!(heap.pop(), Some(2));
        assert_eq!(heap.pop(), Some(1));
        assert_eq!(heap.pop(), None);
    }

    #[test]
    fn test_peek() {
        let mut heap = MaxHeap::new();
        heap.push(10);
        heap.push(20);
        assert_eq!(heap.peek(), Some(&20));
        assert_eq!(heap.len(), 2);
    }

    #[test]
    fn test_grow() {
        let mut heap = MaxHeap::new();
        for i in 0..100 {
            heap.push(i);
        }
        assert_eq!(heap.len(), 100);
        assert_eq!(heap.pop(), Some(99));
    }

    #[test]
    fn test_empty() {
        let mut heap: MaxHeap<i32> = MaxHeap::new();
        assert!(heap.is_empty());
        assert_eq!(heap.peek(), None);
        assert_eq!(heap.pop(), None);
    }
}
