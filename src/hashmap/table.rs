use std::hash::{Hash, Hasher};

/// 手写 HashMap（开放寻址法 + 线性探测）
pub struct SimpleMap<K, V> {
    buckets: Vec<Option<(K, V)>>,
    len: usize,
}

impl<K: Eq + Hash, V> SimpleMap<K, V> {
    const LOAD_FACTOR: f64 = 0.7;

    pub fn new() -> Self {
        SimpleMap { buckets: (0..8).map(|_| None).collect(), len: 0 }
    }

    pub fn len(&self) -> usize { self.len }
    pub fn is_empty(&self) -> bool { self.len == 0 }

    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        if (self.len + 1) as f64 / self.buckets.len() as f64 > Self::LOAD_FACTOR {
            self.resize(self.buckets.len() * 2);
        }
        let old = self.insert_entry(key, value);
        if old.is_none() {
            self.len += 1;
        }
        old
    }

    pub fn get(&self, key: &K) -> Option<&V> {
        let n = self.buckets.len();
        let mut idx = self.hash(key);
        loop {
            match &self.buckets[idx] {
                Some((k, v)) if k == key => return Some(v),
                None => return None,
                _ => idx = (idx + 1) % n,
            }
        }
    }

    pub fn remove(&mut self, key: &K) -> Option<V> {
        let n = self.buckets.len();
        let mut idx = self.hash(key);
        loop {
            match &self.buckets[idx] {
                Some((k, _)) if k == key => {
                    let (_, v) = self.buckets[idx].take().unwrap();
                    self.len -= 1;
                    idx = (idx + 1) % n;
                    while let Some((k, v)) = self.buckets[idx].take() {
                        self.len -= 1;
                        self.insert(k, v);
                        idx = (idx + 1) % n;
                    }
                    return Some(v);
                }
                None => return None,
                _ => idx = (idx + 1) % n,
            }
        }
    }

    fn hash(&self, key: &K) -> usize {
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        key.hash(&mut hasher);
        hasher.finish() as usize % self.buckets.len()
    }

    fn resize(&mut self, new_cap: usize) {
        let old = std::mem::replace(
            &mut self.buckets,
            (0..new_cap).map(|_| None).collect(),
        );
        self.len = 0;
        for bucket in old {
            if let Some((k, v)) = bucket {
                self.insert(k, v);
            }
        }
    }

    fn insert_entry(&mut self, key: K, value: V) -> Option<V> {
        let n = self.buckets.len();
        let mut idx = self.hash(&key);
        loop {
            match &mut self.buckets[idx] {
                Some((k, v)) if k == &key => {
                    return Some(std::mem::replace(v, value));
                }
                None => {
                    self.buckets[idx] = Some((key, value));
                    return None;
                }
                _ => idx = (idx + 1) % n,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_insert_get() {
        let mut map = SimpleMap::new();
        assert_eq!(map.insert(1, "one"), None);
        assert_eq!(map.insert(2, "two"), None);
        assert_eq!(map.get(&1), Some(&"one"));
        assert_eq!(map.get(&2), Some(&"two"));
        assert_eq!(map.get(&3), None);
    }

    #[test]
    fn test_update() {
        let mut map = SimpleMap::new();
        map.insert(1, 10);
        assert_eq!(map.insert(1, 20), Some(10));
        assert_eq!(map.get(&1), Some(&20));
    }

    #[test]
    fn test_remove() {
        let mut map = SimpleMap::new();
        map.insert(1, "one");
        map.insert(2, "two");
        assert_eq!(map.remove(&1), Some("one"));
        assert_eq!(map.get(&1), None);
        assert_eq!(map.len(), 1);
    }

    #[test]
    fn test_large() {
        let mut map = SimpleMap::new();
        for i in 0..100 {
            map.insert(i, i * 10);
        }
        assert_eq!(map.len(), 100);
        assert_eq!(map.get(&50), Some(&500));
        assert_eq!(map.get(&200), None);
    }
}
