use std::alloc::{self, Layout};
use std::ptr;
use std::ops::{Index, IndexMut};

pub mod bubble_sort;
pub mod binary_search;
pub mod reverse;
pub mod quick_sort;
pub mod merge_sorted;
pub mod dedup_sorted;
pub mod two_sum_sorted;


// 实现定义我们的结构体呐
pub struct MiniVec<T> {
    ptr: *mut T,  // 可变的指向数据的指针吧
    len: usize,   // 数据长度
    cap: usize, // 容量
}

impl<T> MiniVec<T> {
    // 实现对应的构造函数吧
    pub fn new() -> Self {
        Self {
            ptr: ptr::NonNull::<T>::dangling().as_ptr(),
            len: 0,
            cap: 0,
        }
    }

    pub fn with_capacity(cap: usize) -> Self {
        // 当我们的容量为 0 时，我们直接返回一个空的 MiniVec
        if cap == 0 {
            return Self::new();
        }
        // 创建出对应的数组布局吧，以及伴随着我们的容量大小和指针来实现的呐
        let layout = Layout::array::<T>(cap).expect("capacity overflow");
        // 实现根据 layout 进行分配内存的实现呐
        let ptr = unsafe {
            alloc::alloc(layout) as *mut T
        };
        // 如果 ptr 为空，那么我们直接返回一个空的 MiniVec
        if ptr.is_null() {
            alloc::handle_alloc_error(layout);
        }
        Self {
            ptr,
            len: 0,
            cap,
        }
    }

    pub fn push(&mut self, value: T) {
        // 先实现判断我们的容器是否达到了容量限制
        if self.len == self.cap {
            self.grow();
        }

        unsafe {
            ptr::write(self.ptr.add(self.len), value);
        }

        self.len += 1;
    }

    pub fn pop(&mut self) -> Option<T> {
        if self.len == 0 {
            return None;
        }
        self.len -= 1;
        // 此时就直接读取指针指向的值即可
        unsafe {
            Some(ptr::read(self.ptr.add(self.len)))
        }
    }

    fn grow(&mut self) {
        let new_cap = if self.cap == 0 { 4 } else { self.cap * 2 };
        let new_layout = Layout::array::<T>(new_cap).expect("capacity overflow");

        let new_ptr = if self.cap == 0 {
            // 首次分配内存
            unsafe { alloc::alloc(new_layout) as *mut T }
        } else {
            // 已有内存，realloc 扩容
            let old_layout = Layout::array::<T>(self.cap).expect("capacity overflow");
            unsafe { alloc::realloc(self.ptr as *mut u8, old_layout, new_layout.size()) as *mut T }
        };

        if new_ptr.is_null() {
            alloc::handle_alloc_error(new_layout);
        }

        self.ptr = new_ptr;
        self.cap = new_cap;
    }

    pub fn get(&self, index: usize) -> Option<&T> {
        if index < self.len {
            Some(unsafe {
                &*self.ptr.add(index) 
            })
        } else {
            None
        }
    }

    pub fn get_mut(&mut self, index: usize) -> Option<&mut T> {
        if index < self.len {
            Some(unsafe {
                &mut *self.ptr.add(index)
            })
        } else {
            None
        }
    }

    pub fn swap(&mut self, a: usize, b: usize) {
        assert!(a < self.len && b < self.len);
        unsafe {
            ptr::swap(self.ptr.add(a), self.ptr.add(b));
        }
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn capacity(&self) -> usize {
        self.cap
    }

    pub fn as_slice(&self) -> &[T] {
        unsafe {
            std::slice::from_raw_parts(self.ptr, self.len)
        }
    }

    pub fn as_mut_slice(&mut self) -> &mut [T] {
        unsafe {
            std::slice::from_raw_parts_mut(self.ptr, self.len)
        }
    }

    pub fn insertion_sort(&mut self)
    where
        T: Ord,
    {
        for i in 1..self.len {
            let mut j = i;
            while j > 0 && self.get(j).unwrap() < self.get(j - 1).unwrap() {
                self.swap(j, j - 1);
                j -= 1;
            }
        }
    }

    pub fn clear(&mut self) {
        // 逐个 drop 元素
        if std::mem::size_of::<T>() > 0 {
            for i in 0..self.len {
                unsafe { ptr::drop_in_place(self.ptr.add(i)); }
            }
        }
        self.len = 0;
    }
}

impl<T> Drop for MiniVec<T> {
    fn drop(&mut self) {
        // 逐个 drop 已初始化元素
        if self.cap > 0 && std::mem::size_of::<T>() > 0 {
            for i in 0..self.len {
                unsafe { ptr::drop_in_place(self.ptr.add(i)) };
            }
            let layout = Layout::array::<T>(self.cap).unwrap();
            unsafe { alloc::dealloc(self.ptr as *mut u8, layout); }
        }
    }
}

impl<T> Index<usize> for MiniVec<T> {
    type Output = T;
    fn index(&self, index: usize) -> &Self::Output {
        self.get(index).expect("index out of bounds")
    }
}
impl<T> IndexMut<usize> for MiniVec<T> {
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        self.get_mut(index).expect("index out of bounds")
    }
}

// 需要 Send/Sync 仅当 T: Send / T: Sync
unsafe impl<T: Send> Send for MiniVec<T> {}
unsafe impl<T: Sync> Sync for MiniVec<T> {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new() {
        let v: MiniVec<i32> = MiniVec::new();
        assert_eq!(v.len(), 0);
        assert_eq!(v.capacity(), 0);
        assert!(v.as_slice().is_empty());
    }

    #[test]
    fn test_with_capacity() {
        let v: MiniVec<i32> = MiniVec::with_capacity(4);
        assert_eq!(v.len(), 0);
        assert_eq!(v.capacity(), 4);
    }

    #[test]
    fn test_with_capacity_zero() {
        let v: MiniVec<i32> = MiniVec::with_capacity(0);
        assert_eq!(v.len(), 0);
        assert_eq!(v.capacity(), 0);
    }

    #[test]
    fn test_push_and_pop() {
        let mut v = MiniVec::with_capacity(2);
        v.push(String::from("hello"));
        v.push(String::from("world"));
        assert_eq!(v.len(), 2);
        assert_eq!(v.as_slice(), &["hello", "world"]);

        let popped = v.pop();
        assert_eq!(popped.as_deref(), Some("world"));
        assert_eq!(v.len(), 1);
        assert_eq!(v.as_slice(), &["hello"]);
    }

    #[test]
    fn test_pop_empty() {
        let mut v: MiniVec<String> = MiniVec::new();
        assert_eq!(v.pop(), None);
    }

    #[test]
    fn test_grow_auto() {
        // 初始容量 2，push 3 个元素触发自动扩容
        let mut v = MiniVec::with_capacity(2);
        v.push(1);
        v.push(2);
        assert_eq!(v.capacity(), 2);

        v.push(3); // 触发 grow，capacity 翻倍为 4
        assert_eq!(v.capacity(), 4);
        assert_eq!(v.len(), 3);
        assert_eq!(v.as_slice(), &[1, 2, 3]);
    }

    #[test]
    fn test_grow_from_zero() {
        // new() 初始 cap=0，连续 push 触发 grow
        let mut v: MiniVec<i32> = MiniVec::new();
        v.push(10);
        assert_eq!(v.capacity(), 4);
        assert_eq!(v.as_slice(), &[10]);
    }

    // ── get / get_mut ──

    #[test]
    fn test_get() {
        let mut v = MiniVec::new();
        v.push("a");
        v.push("b");
        assert_eq!(v.get(0), Some(&"a"));
        assert_eq!(v.get(1), Some(&"b"));
        assert_eq!(v.get(2), None);
        assert_eq!(v.get(usize::MAX), None);
    }

    #[test]
    fn test_get_mut() {
        let mut v = MiniVec::new();
        v.push(1);
        v.push(2);
        if let Some(x) = v.get_mut(0) {
            *x = 10;
        }
        assert_eq!(v.as_slice(), &[10, 2]);
        assert!(v.get_mut(99).is_none());
    }

    // ── index / index_mut ──

    #[test]
    fn test_index() {
        let mut v = MiniVec::new();
        v.push("hello");
        v.push("rust");
        assert_eq!(v[0], "hello");
        assert_eq!(v[1], "rust");
    }

    #[test]
    #[should_panic(expected = "index out of bounds")]
    fn test_index_out_of_bounds() {
        let v: MiniVec<i32> = MiniVec::new();
        let _ = v[0];
    }

    #[test]
    fn test_index_mut() {
        let mut v = MiniVec::new();
        v.push(1);
        v.push(2);
        v[1] = 20;
        assert_eq!(v.as_slice(), &[1, 20]);
    }

    // ── swap ──

    #[test]
    fn test_swap() {
        let mut v = MiniVec::new();
        v.push(1);
        v.push(2);
        v.push(3);
        v.swap(0, 2);
        assert_eq!(v.as_slice(), &[3, 2, 1]);
    }

    #[test]
    fn test_swap_same_index() {
        let mut v = MiniVec::new();
        v.push(42);
        v.swap(0, 0);
        assert_eq!(v.as_slice(), &[42]);
    }

    // ── as_mut_slice ──

    #[test]
    fn test_as_mut_slice() {
        let mut v = MiniVec::new();
        v.push(1);
        v.push(2);
        v.push(3);
        let s = v.as_mut_slice();
        s[1] = 99;
        assert_eq!(v.as_slice(), &[1, 99, 3]);
    }

    // ── insertion_sort ──

    #[test]
    fn test_insertion_sort_int() {
        let mut v = MiniVec::new();
        v.push(5);
        v.push(2);
        v.push(8);
        v.push(1);
        v.push(3);
        v.insertion_sort();
        assert_eq!(v.as_slice(), &[1, 2, 3, 5, 8]);
    }

    #[test]
    fn test_insertion_sort_empty() {
        let mut v: MiniVec<i32> = MiniVec::new();
        v.insertion_sort();
        assert!(v.as_slice().is_empty());
    }

    #[test]
    fn test_insertion_sort_single() {
        let mut v = MiniVec::new();
        v.push(42);
        v.insertion_sort();
        assert_eq!(v.as_slice(), &[42]);
    }

    #[test]
    fn test_insertion_sort_already_sorted() {
        let mut v = MiniVec::new();
        v.push(1);
        v.push(2);
        v.push(3);
        v.insertion_sort();
        assert_eq!(v.as_slice(), &[1, 2, 3]);
    }

    #[test]
    fn test_insertion_sort_reverse() {
        let mut v = MiniVec::new();
        v.push(5);
        v.push(4);
        v.push(3);
        v.push(2);
        v.push(1);
        v.insertion_sort();
        assert_eq!(v.as_slice(), &[1, 2, 3, 4, 5]);
    }

    // ── clear ──

    #[test]
    fn test_clear() {
        let mut v = MiniVec::new();
        v.push(1);
        v.push(2);
        v.push(3);
        v.clear();
        assert_eq!(v.len(), 0);
        assert!(v.as_slice().is_empty());
        // 清除后仍可继续 push
        v.push(99);
        assert_eq!(v.as_slice(), &[99]);
        assert_eq!(v.len(), 1);
    }

    // ── large push 压力测试 ──

    #[test]
    fn test_large_push() {
        let mut v = MiniVec::new();
        for i in 0..1000 {
            v.push(i);
        }
        assert_eq!(v.len(), 1000);
        assert_eq!(v[0], 0);
        assert_eq!(v[999], 999);
        // cap 应该是 2 的幂，从 4 开始翻倍直到 >= 1000
        assert!(v.capacity() >= 1000);
        assert!(v.capacity().is_power_of_two());
    }

    // ── drop 正确性：自定义 Drop 类型 ──

    use std::sync::atomic::{AtomicUsize, Ordering};

    static DROP_COUNT: AtomicUsize = AtomicUsize::new(0);

    #[derive(Debug, PartialEq)]
    struct DropCounter {
        id: usize,
    }

    impl DropCounter {
        fn new(id: usize) -> Self {
            Self { id }
        }
    }

    impl Drop for DropCounter {
        fn drop(&mut self) {
            DROP_COUNT.fetch_add(1, Ordering::SeqCst);
        }
    }

    #[test]
    fn test_drop_called() {
        DROP_COUNT.store(0, Ordering::SeqCst);

        {
            let mut v: MiniVec<DropCounter> = MiniVec::new();
            v.push(DropCounter::new(1));
            v.push(DropCounter::new(2));
            v.push(DropCounter::new(3));
            assert_eq!(v.len(), 3);
            // pop 一个，应该触发一次 drop
            v.pop();
            assert_eq!(DROP_COUNT.load(Ordering::SeqCst), 1);
        }
        // v 离开作用域，剩余 2 个元素被 drop
        assert_eq!(DROP_COUNT.load(Ordering::SeqCst), 3);
    }
}
