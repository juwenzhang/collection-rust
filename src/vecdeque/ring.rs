use std::alloc::{self, Layout};
use std::ptr;

/// 手写环形缓冲区 VecDeque
pub struct RingDeque<T> {
    ptr: *mut T,
    cap: usize,
    head: usize,
    tail: usize,
}

impl<T> RingDeque<T> {
    pub fn new() -> Self {
        RingDeque {
            ptr: ptr::NonNull::<T>::dangling().as_ptr(),
            cap: 0,
            head: 0,
            tail: 0,
        }
    }

    pub fn with_capacity(cap: usize) -> Self {
        if cap == 0 {
            return Self::new();
        }
        let layout = Layout::array::<T>(cap).unwrap();
        let ptr = unsafe { alloc::alloc(layout) as *mut T };
        RingDeque { ptr, cap, head: 0, tail: 0 }
    }

    pub fn len(&self) -> usize {
        if self.cap == 0 {
            return 0;
        }
        if self.tail >= self.head {
            self.tail - self.head
        } else {
            self.cap - self.head + self.tail
        }
    }

    pub fn is_empty(&self) -> bool {
        self.head == self.tail
    }

    pub fn is_full(&self) -> bool {
        self.len() + 1 >= self.cap
    }

    fn grow(&mut self) {
        let old_cap = self.cap;
        let new_cap = if old_cap == 0 { 4 } else { old_cap * 2 };
        let new_layout = Layout::array::<T>(new_cap).unwrap();
        let new_ptr = unsafe { alloc::alloc(new_layout) as *mut T };

        let len = self.len();
        if len > 0 {
            if self.head < self.tail {
                unsafe {
                    ptr::copy_nonoverlapping(self.ptr.add(self.head), new_ptr, len);
                }
            } else {
                let right = old_cap - self.head;
                unsafe {
                    ptr::copy_nonoverlapping(self.ptr.add(self.head), new_ptr, right);
                    ptr::copy_nonoverlapping(self.ptr, new_ptr.add(right), self.tail);
                }
            }
        }

        if old_cap > 0 {
            let old_layout = Layout::array::<T>(old_cap).unwrap();
            unsafe { alloc::dealloc(self.ptr as *mut u8, old_layout); }
        }

        self.ptr = new_ptr;
        self.cap = new_cap;
        self.head = 0;
        self.tail = len;
    }

    pub fn push_front(&mut self, value: T) {
        if self.is_full() || self.cap == 0 {
            self.grow();
        }
        self.head = if self.head == 0 { self.cap - 1 } else { self.head - 1 };
        unsafe { ptr::write(self.ptr.add(self.head), value); }
    }

    pub fn push_back(&mut self, value: T) {
        if self.is_full() || self.cap == 0 {
            self.grow();
        }
        unsafe { ptr::write(self.ptr.add(self.tail), value); }
        self.tail = (self.tail + 1) % self.cap;
    }

    pub fn pop_front(&mut self) -> Option<T> {
        if self.is_empty() {
            return None;
        }
        let value = unsafe { ptr::read(self.ptr.add(self.head)) };
        self.head = (self.head + 1) % self.cap;
        Some(value)
    }

    pub fn pop_back(&mut self) -> Option<T> {
        if self.is_empty() {
            return None;
        }
        self.tail = if self.tail == 0 { self.cap - 1 } else { self.tail - 1 };
        Some(unsafe { ptr::read(self.ptr.add(self.tail)) })
    }
}

impl<T: Clone> RingDeque<T> {
    pub fn to_vec(&self) -> Vec<T> {
        let mut result = Vec::with_capacity(self.len());
        let mut idx = self.head;
        for _ in 0..self.len() {
            unsafe { result.push((&*self.ptr.add(idx)).clone()); }
            idx = (idx + 1) % self.cap;
        }
        result
    }
}

impl<T> Drop for RingDeque<T> {
    fn drop(&mut self) {
        if self.cap > 0 && std::mem::size_of::<T>() > 0 {
            let mut idx = self.head;
            for _ in 0..self.len() {
                unsafe { ptr::drop_in_place(self.ptr.add(idx)); }
                idx = (idx + 1) % self.cap;
            }
            let layout = Layout::array::<T>(self.cap).unwrap();
            unsafe { alloc::dealloc(self.ptr as *mut u8, layout); }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_push_pop() {
        let mut dq = RingDeque::new();
        dq.push_back(1);
        dq.push_back(2);
        dq.push_front(0);
        assert_eq!(dq.len(), 3);
        assert_eq!(dq.pop_front(), Some(0));
        assert_eq!(dq.pop_back(), Some(2));
        assert_eq!(dq.pop_front(), Some(1));
        assert!(dq.is_empty());
    }

    #[test]
    fn test_grow() {
        let mut dq = RingDeque::with_capacity(2);
        dq.push_back(1);
        dq.push_back(2);
        dq.push_back(3);
        assert_eq!(dq.len(), 3);
        assert_eq!(dq.to_vec(), vec![1, 2, 3]);
    }

    #[test]
    fn test_wrap_around() {
        let mut dq = RingDeque::with_capacity(4);
        dq.push_back(1);
        dq.push_back(2);
        assert_eq!(dq.pop_front(), Some(1));
        dq.push_back(3);
        dq.push_back(4);
        dq.push_back(5);
        assert_eq!(dq.to_vec(), vec![2, 3, 4, 5]);
    }
}
