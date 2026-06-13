# collection

Rust 数据结构与算法练习库 —— 手写底层实现 + 标准库算法合集。

## 目录结构

```
src/
├── mini_vec/         # 手写 Vec + 排序/搜索算法
├── vector/           # Rust Vec 算法（三数之和、最大子数组…）
├── string/           # 字符串算法（回文、KMP、编辑距离…）
├── hashset/          # Rust HashSet 算法 + 手写开放寻址 Set
├── hashmap/          # Rust HashMap 算法 + 手写开放寻址 Map
├── btreemap/         # Rust BTreeMap 算法（日历预订…）
├── btreeset/         # Rust BTreeSet 算法（范围查询…）
├── vecdeque/         # Rust VecDeque 算法 + 手写环形缓冲区
├── binaryheap/       # Rust BinaryHeap 算法 + 手写最大堆
├── linkedlist/       # Rust LinkedList 算法 + 手写单向链表
├── stack/            # 单调栈（每日温度、柱状图最大矩形、逆波兰…）
└── graph/            # 图论（BFS/DFS/Dijkstra/拓扑排序/并查集）
```

## 手写数据结构

| 结构 | 实现 | 文件 |
|---|---|---|
| `MiniVec<T>` | 裸指针 `*mut T` 动态数组 | `mini_vec/mod.rs` |
| `SinglyList<T>` | `Box<Node<T>>` 单向链表 | `linkedlist/singly.rs` |
| `RingDeque<T>` | 裸指针环形缓冲区 | `vecdeque/ring.rs` |
| `MaxHeap<T>` | 裸指针数组堆 | `binaryheap/heap.rs` |
| `SimpleSet<K>` | `Vec<Option<K>>` 开放寻址 | `hashset/table.rs` |
| `SimpleMap<K,V>` | `Vec<Option<(K,V)>>` 开放寻址 | `hashmap/table.rs` |

## 算法全景（12 模块 × 70+ 算法）

### mini_vec — 手写 Vec 上跑的算法

| 算法 | 说明 |
|---|---|
| `bubble_sort` | 冒泡排序 + 提前终止优化 |
| `quick_sort` | Lomuto 分区快排 |
| `insertion_sort` | 插入排序（MiniVec 方法） |
| `binary_search` | 二分查找 |
| `dedup_sorted` | 已排序数组原地去重 |
| `merge_sorted` | 归并两个已排序数组 |
| `reverse` | 原地反转 |
| `two_sum_sorted` | 已排序数组双指针两数之和 |

### vector — Rust Vec 算法

| 算法 | 技巧 | 复杂度 |
|---|---|---|
| `three_sum` | 排序 + 双指针 | O(n²) |
| `max_subarray` | Kadane 算法 | O(n) |
| `product_except_self` | 左右前缀积 | O(n) |
| `merge_intervals` | 排序 + 合并 | O(n log n) |
| `rotate` | 三次反转 | O(n), O(1) 空间 |
| `move_zeroes` | 双指针 | O(n) |

### string — 字符串算法

| 难度 | 算法 | 技巧 |
|---|---|---|
| ★ | `reverse_string` | 迭代器 `.rev()` |
| ★★ | `is_palindrome` | 双指针 + 过滤 |
| ★ | `char_frequency` | HashMap |
| ★★ | `first_unique_char` | 两次遍历 |
| ★★ | `is_anagram` | 计数抵消 |
| ★★ | `longest_common_prefix` | 纵向扫描 |
| ★★ | `valid_parentheses` | Vec 栈 |
| ★★★ | `roman_to_int` | 减法规则 |
| ★★★★ | `longest_palindrome` | 中心扩展 O(n²) |
| ★★★★ | `longest_unique_substring` | 滑动窗口 O(n) |
| ★★★★★ | `kmp_search` | KMP O(n+m) |
| ★★★★★ | `edit_distance` | DP O(mn) |

### hashset — HashSet 算法

| 难度 | 算法 | 技巧 |
|---|---|---|
| ★ | `contains_duplicate` | 插入检测 |
| ★★ | `two_sum` | HashMap 补数 |
| ★★ | `missing_number` | 数学法 |
| ★★ | `intersection` / `union` / `difference` | 泛型集合运算 |
| ★★★ | `is_happy` | 判环 |
| ★★★ | `contains_nearby_duplicate` | 滑动窗口 |
| ★★★★ | `longest_consecutive` | 只从起点展开 O(n) |

### hashmap — HashMap 算法

| 难度 | 算法 | 技巧 |
|---|---|---|
| ★ | `word_count` | `entry().or_insert()` |
| ★★ | `majority_element` | Boyer-Moore 投票 |
| ★★ | `first_repeating_char` | 边插入边检测 |
| ★★★ | `group_anagrams` | 26 位计数签名 |
| ★★★ | `top_k_frequent` | 最小堆 O(n log k) |
| ★★★★ | `subarray_sum` | 前缀和 + HashMap |
| ★★★★★ | `LRUCache` | HashMap + Vec 链表 O(1) |

### btreemap — BTreeMap 算法

| 算法 | 技巧 |
|---|---|
| `count_sorted` | 自动 key 排序 |
| `merge_maps` | 按 key 合并求和 |
| `ceiling_floor` | `.range()` 前驱后继 |
| `range_sum` | 区间 value 求和 |
| `MyCalendar` | 区间预订去重叠 O(log n) |

### btreeset — BTreeSet 算法

| 算法 | 技巧 |
|---|---|
| `dedup_sorted` | 天然有序去重 |
| `min_max` | `.first()` / `.last()` O(1) |
| `range_between` | `.range(low..=high)` |
| `ceiling_floor` | 前驱后继查询 |
| `contains_nearby_almost_duplicate` | 滑动窗口 + 值差 |

### vecdeque — 双端队列算法

| 算法 | 技巧 |
|---|---|
| `is_palindrome` | 两端 pop 对比 |
| `max_sliding_window` | 单调递减队列 O(n) |

### binaryheap — 堆算法

| 算法 | 技巧 |
|---|---|
| `kth_largest` | 最小堆维持 k 大小 |
| `merge_k_sorted` | 多路归并 O(N log k) |

### linkedlist — 链表算法

| 算法 | 技巧 |
|---|---|
| `reverse` | `push_front` 重建 |
| `reverse_in_place` | `split_off` + `push_front` |
| `remove_all` | filter 重建 |
| `middle_value` | 快慢指针 |
| `merge_sorted_lists` | `peekable` 双迭代器 |

### stack — 单调栈

| 算法 | 技巧 |
|---|---|
| `daily_temperatures` | 单调递减栈 O(n) |
| `next_greater_element` | 单调栈 + HashMap |
| `largest_rectangle` | 单调递增栈 O(n) |
| `eval_rpn` | Vec 栈表达式求值 |

### graph — 图论

| 算法 | 技巧 |
|---|---|
| `shortest_path` | BFS 无权最短路 |
| `num_islands` | BFS 泛洪填充 |
| `dfs_order` | 递归 DFS |
| `connected_components` | DFS 统计分量 |
| `has_cycle` | 三色法判环 |
| `dijkstra` | BinaryHeap 最短路 O(E log V) |
| `topological_sort` | Kahn 算法（入度表） |
| `can_finish` | 课程表（判环变体） |
| `UnionFind` | 路径压缩 + 按秩合并 |

## 运行

```bash
# 运行全部测试
cargo test --lib

# 只跑某个模块
cargo test --lib string
cargo test --lib graph
cargo test --lib hashmap
```
