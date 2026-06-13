/// 并查集（Disjoint Set Union / Union-Find）
pub struct UnionFind {
    parent: Vec<usize>,
    rank: Vec<usize>,
}

impl UnionFind {
    pub fn new(n: usize) -> Self {
        UnionFind {
            parent: (0..n).collect(),
            rank: vec![0; n],
        }
    }

    /// 查找根节点（路径压缩）
    pub fn find(&mut self, x: usize) -> usize {
        if self.parent[x] != x {
            self.parent[x] = self.find(self.parent[x]);
        }
        self.parent[x]
    }

    /// 合并两个集合（按秩合并）
    pub fn union(&mut self, x: usize, y: usize) {
        let rx = self.find(x);
        let ry = self.find(y);
        if rx == ry {
            return;
        }
        match self.rank[rx].cmp(&self.rank[ry]) {
            std::cmp::Ordering::Less => self.parent[rx] = ry,
            std::cmp::Ordering::Greater => self.parent[ry] = rx,
            std::cmp::Ordering::Equal => {
                self.parent[ry] = rx;
                self.rank[rx] += 1;
            }
        }
    }

    /// 判断两个节点是否在同一集合
    pub fn connected(&mut self, x: usize, y: usize) -> bool {
        self.find(x) == self.find(y)
    }

    /// 独立的连通分量数量
    pub fn count_sets(&mut self) -> usize {
        let n = self.parent.len();
        let mut roots: Vec<usize> = (0..n).map(|i| self.find(i)).collect();
        roots.sort();
        roots.dedup();
        roots.len()
    }
}

/// 用并查集判断无向图是否有环
pub fn has_cycle_undirected(n: usize, edges: &[(usize, usize)]) -> bool {
    let mut uf = UnionFind::new(n);
    for &(u, v) in edges {
        if uf.connected(u, v) {
            return true; // 同属一个集合，有环
        }
        uf.union(u, v);
    }
    false
}

/// 用并查集统计无向图连通分量数
pub fn count_components_uf(n: usize, edges: &[(usize, usize)]) -> usize {
    let mut uf = UnionFind::new(n);
    for &(u, v) in edges {
        uf.union(u, v);
    }
    uf.count_sets()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_union_find_basic() {
        let mut uf = UnionFind::new(5);
        uf.union(0, 1);
        uf.union(1, 2);
        assert!(uf.connected(0, 2));
        assert!(!uf.connected(0, 3));
    }

    #[test]
    fn test_has_cycle_undirected() {
        assert!(has_cycle_undirected(3, &[(0, 1), (1, 2), (0, 2)]));
        assert!(!has_cycle_undirected(3, &[(0, 1), (1, 2)]));
    }

    #[test]
    fn test_count_components() {
        assert_eq!(
            count_components_uf(5, &[(0, 1), (1, 2), (3, 4)]),
            2
        );
    }
}
