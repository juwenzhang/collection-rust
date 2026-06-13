use std::collections::BinaryHeap;

/// Dijkstra 最短路径（非负权图）
///
/// graph[i] = [(neighbor, weight), ...]
/// 返回从 start 到各节点的最短距离，不可达为 i32::MAX。
pub fn dijkstra(graph: &[Vec<(usize, i32)>], start: usize) -> Vec<i32> {
    let n = graph.len();
    let mut dist = vec![i32::MAX; n];
    let mut heap = BinaryHeap::new();

    dist[start] = 0;
    heap.push(std::cmp::Reverse((0, start)));

    while let Some(std::cmp::Reverse((d, node))) = heap.pop() {
        if d > dist[node] {
            continue; // 已找到更短路径
        }
        for &(neighbor, weight) in &graph[node] {
            let new_dist = d + weight;
            if new_dist < dist[neighbor] {
                dist[neighbor] = new_dist;
                heap.push(std::cmp::Reverse((new_dist, neighbor)));
            }
        }
    }

    dist
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dijkstra() {
        // 0 → 1 (4), 0 → 2 (1)
        // 2 → 1 (2), 2 → 3 (5)
        // 1 → 3 (1)
        let graph = vec![
            vec![(1, 4), (2, 1)],
            vec![(3, 1)],
            vec![(1, 2), (3, 5)],
            vec![],
        ];
        let dist = dijkstra(&graph, 0);
        assert_eq!(dist[0], 0);
        assert_eq!(dist[1], 3); // 0→2→1 = 3
        assert_eq!(dist[2], 1);
        assert_eq!(dist[3], 4); // 0→2→1→3 = 4
    }

    #[test]
    fn test_dijkstra_unreachable() {
        let graph = vec![vec![], vec![]];
        let dist = dijkstra(&graph, 0);
        assert_eq!(dist[0], 0);
        assert_eq!(dist[1], i32::MAX);
    }
}
