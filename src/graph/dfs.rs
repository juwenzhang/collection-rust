/// DFS 遍历图，返回访问顺序
pub fn dfs_order(graph: &[Vec<usize>], start: usize) -> Vec<usize> {
    let n = graph.len();
    let mut visited = vec![false; n];
    let mut order = Vec::new();

    fn dfs(graph: &[Vec<usize>], node: usize, visited: &mut [bool], order: &mut Vec<usize>) {
        visited[node] = true;
        order.push(node);
        for &neighbor in &graph[node] {
            if !visited[neighbor] {
                dfs(graph, neighbor, visited, order);
            }
        }
    }

    if start < n {
        dfs(graph, start, &mut visited, &mut order);
    }

    order
}

/// 无向图连通分量数量
pub fn connected_components(n: usize, edges: &[(usize, usize)]) -> usize {
    let mut graph = vec![Vec::new(); n];
    for &(u, v) in edges {
        graph[u].push(v);
        graph[v].push(u);
    }

    let mut visited = vec![false; n];
    let mut count = 0;

    for node in 0..n {
        if !visited[node] {
            count += 1;
            dfs_visit(&graph, node, &mut visited);
        }
    }

    count
}

fn dfs_visit(graph: &[Vec<usize>], node: usize, visited: &mut [bool]) {
    visited[node] = true;
    for &neighbor in &graph[node] {
        if !visited[neighbor] {
            dfs_visit(graph, neighbor, visited);
        }
    }
}

/// 有向图环检测（三色法）
pub fn has_cycle(n: usize, edges: &[(usize, usize)]) -> bool {
    let mut graph = vec![Vec::new(); n];
    for &(u, v) in edges {
        graph[u].push(v);
    }

    // 0=white, 1=gray, 2=black
    let mut color = vec![0u8; n];

    for node in 0..n {
        if color[node] == 0 && dfs_cycle(&graph, node, &mut color) {
            return true;
        }
    }

    false
}

fn dfs_cycle(graph: &[Vec<usize>], node: usize, color: &mut [u8]) -> bool {
    color[node] = 1; // gray：正在访问
    for &neighbor in &graph[node] {
        if color[neighbor] == 1 {
            return true; // 回边，有环
        }
        if color[neighbor] == 0 && dfs_cycle(graph, neighbor, color) {
            return true;
        }
    }
    color[node] = 2; // black：访问完成
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dfs_order() {
        let graph = vec![
            vec![1, 2],
            vec![0, 3],
            vec![0],
            vec![1],
        ];
        let order = dfs_order(&graph, 0);
        assert_eq!(order[0], 0);
        assert_eq!(order.len(), 4);
    }

    #[test]
    fn test_connected_components() {
        let edges = vec![(0, 1), (1, 2), (3, 4)];
        assert_eq!(connected_components(5, &edges), 2);
    }

    #[test]
    fn test_has_cycle_true() {
        assert!(has_cycle(3, &[(0, 1), (1, 2), (2, 0)]));
    }

    #[test]
    fn test_has_cycle_false() {
        assert!(!has_cycle(3, &[(0, 1), (1, 2)]));
    }
}
