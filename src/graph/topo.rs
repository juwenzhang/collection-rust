/// 拓扑排序（Kahn 算法：BFS + 入度表）
///
/// 返回拓扑顺序，若存在环则返回 None。
pub fn topological_sort(n: usize, edges: &[(usize, usize)]) -> Option<Vec<usize>> {
    let mut graph = vec![Vec::new(); n];
    let mut indegree = vec![0; n];

    for &(u, v) in edges {
        graph[u].push(v);
        indegree[v] += 1;
    }

    let mut queue: Vec<usize> = (0..n).filter(|&i| indegree[i] == 0).collect();
    let mut order = Vec::with_capacity(n);

    while let Some(node) = queue.pop() {
        order.push(node);
        for &neighbor in &graph[node] {
            indegree[neighbor] -= 1;
            if indegree[neighbor] == 0 {
                queue.push(neighbor);
            }
        }
    }

    if order.len() == n {
        Some(order)
    } else {
        None // 有环
    }
}

/// 课程表问题：能否修完所有课程（等价于判断无环）
pub fn can_finish(num_courses: usize, prerequisites: &[(usize, usize)]) -> bool {
    topological_sort(num_courses, prerequisites).is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_topo_valid() {
        let order = topological_sort(4, &[(1, 0), (2, 0), (3, 1), (3, 2)]);
        assert!(order.is_some());
        let order = order.unwrap();
        // (u, v) 表示 u → v，即 u 必须在 v 之前
        for &(u, v) in &[(1, 0), (2, 0), (3, 1), (3, 2)] {
            let pos_u = order.iter().position(|&x| x == u).unwrap();
            let pos_v = order.iter().position(|&x| x == v).unwrap();
            assert!(pos_u < pos_v, "{} must be before {}", u, v);
        }
    }

    #[test]
    fn test_topo_cycle() {
        assert_eq!(topological_sort(2, &[(0, 1), (1, 0)]), None);
    }

    #[test]
    fn test_can_finish() {
        assert!(can_finish(2, &[(1, 0)]));
        assert!(!can_finish(2, &[(0, 1), (1, 0)]));
    }
}
