use std::collections::HashMap;

/// LRU Cache（最近最少使用缓存）
///
/// HashMap + 双向链表，get/put 均为 O(1)。
pub struct LRUCache {
    capacity: usize,
    map: HashMap<i32, usize>, // key → 链表节点索引
    keys: Vec<i32>,           // 双向链表：按使用顺序排列，越靠前越久未使用
    values: Vec<i32>,
}

impl LRUCache {
    pub fn new(capacity: usize) -> Self {
        LRUCache {
            capacity,
            map: HashMap::with_capacity(capacity),
            keys: Vec::with_capacity(capacity),
            values: Vec::with_capacity(capacity),
        }
    }

    /// 获取 key 对应的值，不存在返回 -1。
    /// 访问后将该 key 标记为最近使用。
    pub fn get(&mut self, key: i32) -> i32 {
        match self.map.get(&key) {
            Some(&idx) => {
                let value = self.values[idx];
                // 移到链表尾部（最近使用）
                self.remove_node(idx);
                self.push_back(key, value);
                value
            }
            None => -1,
        }
    }

    /// 插入或更新 key-value。
    /// 如果 key 已存在，更新值并标记为最近使用。
    /// 如果超过容量，移除最久未使用的 key。
    pub fn put(&mut self, key: i32, value: i32) {
        if let Some(&idx) = self.map.get(&key) {
            self.remove_node(idx);
        } else if self.keys.len() >= self.capacity {
            // 淘汰最久未使用（链表头部）
            if self.capacity == 0 {
                return;
            }
            let evicted = self.keys[0];
            self.map.remove(&evicted);
            self.remove_node(0);
        }
        self.push_back(key, value);
    }

    fn remove_node(&mut self, idx: usize) {
        let last = self.keys.len() - 1;
        if idx != last {
            self.keys.swap(idx, last);
            self.values.swap(idx, last);
            // 更新被交换节点的索引
            *self.map.get_mut(&self.keys[idx]).unwrap() = idx;
        }
        self.keys.pop();
        self.values.pop();
    }

    fn push_back(&mut self, key: i32, value: i32) {
        let idx = self.keys.len();
        self.keys.push(key);
        self.values.push(value);
        self.map.insert(key, idx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lru_basic() {
        let mut cache = LRUCache::new(2);
        cache.put(1, 1);
        cache.put(2, 2);
        assert_eq!(cache.get(1), 1);   // 1 变最近使用
        cache.put(3, 3);               // 淘汰 2
        assert_eq!(cache.get(2), -1);  // 2 已被淘汰
        cache.put(4, 4);               // 淘汰 1
        assert_eq!(cache.get(1), -1);
        assert_eq!(cache.get(3), 3);
        assert_eq!(cache.get(4), 4);
    }

    #[test]
    fn test_lru_update() {
        let mut cache = LRUCache::new(2);
        cache.put(1, 1);
        cache.put(2, 2);
        cache.put(1, 10); // 更新 1 的值
        assert_eq!(cache.get(1), 10);
    }

    #[test]
    fn test_lru_single_capacity() {
        let mut cache = LRUCache::new(1);
        cache.put(1, 1);
        cache.put(2, 2);
        assert_eq!(cache.get(1), -1);
        assert_eq!(cache.get(2), 2);
    }
}
