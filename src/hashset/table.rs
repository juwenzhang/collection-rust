use std::hash::{Hash, Hasher};

/// 手写 HashSet（开放寻址法 + 线性探测）
pub struct SimpleSet<K> {
    buckets: Vec<Option<K>>,
    len: usize,
}

impl<K: Eq + Hash> SimpleSet<K> {
    const LOAD_FACTOR: f64 = 0.7;

    pub fn new() -> Self {
        SimpleSet { buckets: (0..8).map(|_| None).collect(), len: 0 }
    }

    pub fn len(&self) -> usize { self.len }
    pub fn is_empty(&self) -> bool { self.len == 0 }

    pub fn insert(&mut self, key: K) -> bool {
        if self.load_factor() > Self::LOAD_FACTOR {
            self.resize(self.buckets.len() * 2);
        }
        if self.insert_inner(key) {
            self.len += 1;
            true
        } else {
            false
        }
    }

    pub fn contains(&self, key: &K) -> bool {
        let n = self.buckets.len();
        let mut idx = self.hash(key);
        loop {
            match &self.buckets[idx] {
                Some(k) if k == key => return true,
                None => return false,
                _ => idx = (idx + 1) % n,
            }
        }
    }

    pub fn remove(&mut self, key: &K) -> bool {
        let n = self.buckets.len();
        let mut idx = self.hash(key);
        loop {
            match &self.buckets[idx] {
                Some(k) if k == key => {
                    self.buckets[idx] = None;
                    self.len -= 1;
                    // 重新插入后续元素
                    idx = (idx + 1) % n;
                    while let Some(k) = self.buckets[idx].take() {
                        self.len -= 1;
                        self.insert(k);
                        idx = (idx + 1) % n;
                    }
                    return true;
                }
                None => return false,
                _ => idx = (idx + 1) % n,
            }
        }
    }

    fn hash(&self, key: &K) -> usize {
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        key.hash(&mut hasher);
        hasher.finish() as usize % self.buckets.len()
    }

    fn load_factor(&self) -> f64 {
        self.len as f64 / self.buckets.len() as f64
    }

    fn insert_inner(&mut self, key: K) -> bool {
        let n = self.buckets.len();
        let mut idx = self.hash(&key);
        loop {
            match &self.buckets[idx] {
                Some(k) if k == &key => return false,
                None => { self.buckets[idx] = Some(key); return true; }
                _ => idx = (idx + 1) % n,
            }
        }
    }

    fn resize(&mut self, new_cap: usize) {
        let old = std::mem::replace(
            &mut self.buckets,
            (0..new_cap).map(|_| None).collect(),
        );
        self.len = 0;
        for bucket in old {
            if let Some(key) = bucket {
                self.insert(key);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_insert_contains() {
        let mut set = SimpleSet::new();
        assert!(set.insert(1));
        assert!(!set.insert(1));
        assert!(set.contains(&1));
        assert!(!set.contains(&2));
    }

    #[test]
    fn test_remove() {
        let mut set = SimpleSet::new();
        set.insert(10);
        set.insert(20);
        assert!(set.remove(&10));
        assert!(!set.contains(&10));
        assert!(set.contains(&20));
    }

    #[test]
    fn test_resize() {
        let mut set = SimpleSet::new();
        for i in 0..50 {
            assert!(set.insert(i));
        }
        for i in 0..50 {
            assert!(set.contains(&i));
        }
        assert_eq!(set.len(), 50);
    }
}
