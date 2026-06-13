use std::collections::VecDeque;

/// BFS 最短路径：从起点到目标的最短步数（无权图）
pub fn shortest_path(graph: &[Vec<usize>], start: usize, target: usize) -> Option<usize> {
    let n = graph.len();
    if start >= n || target >= n {
        return None;
    }

    let mut queue = VecDeque::new();
    let mut visited = vec![false; n];

    queue.push_back((start, 0));
    visited[start] = true;

    while let Some((node, dist)) = queue.pop_front() {
        if node == target {
            return Some(dist);
        }
        for &neighbor in &graph[node] {
            if !visited[neighbor] {
                visited[neighbor] = true;
                queue.push_back((neighbor, dist + 1));
            }
        }
    }

    None
}

/// 岛屿数量（二维 grid BFS）
pub fn num_islands(grid: &[Vec<char>]) -> usize {
    if grid.is_empty() {
        return 0;
    }

    let rows = grid.len();
    let cols = grid[0].len();
    let mut visited = vec![vec![false; cols]; rows];
    let mut count = 0;

    for r in 0..rows {
        for c in 0..cols {
            if grid[r][c] == '1' && !visited[r][c] {
                count += 1;
                bfs_island(grid, &mut visited, r, c);
            }
        }
    }

    count
}

fn bfs_island(grid: &[Vec<char>], visited: &mut Vec<Vec<bool>>, sr: usize, sc: usize) {
    let rows = grid.len();
    let cols = grid[0].len();
    let mut queue = VecDeque::new();
    queue.push_back((sr, sc));
    visited[sr][sc] = true;

    let dirs = [(0, 1), (1, 0), (0, -1), (-1, 0)];

    while let Some((r, c)) = queue.pop_front() {
        for (dr, dc) in &dirs {
            let nr = r as isize + dr;
            let nc = c as isize + dc;
            if nr >= 0 && nc >= 0 {
                let (nr, nc) = (nr as usize, nc as usize);
                if nr < rows && nc < cols && grid[nr][nc] == '1' && !visited[nr][nc] {
                    visited[nr][nc] = true;
                    queue.push_back((nr, nc));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_shortest_path() {
        let graph = vec![
            vec![1, 2],
            vec![0, 3],
            vec![0, 3],
            vec![1, 2],
        ];
        assert_eq!(shortest_path(&graph, 0, 3), Some(2));
        assert_eq!(shortest_path(&graph, 0, 0), Some(0));
        assert_eq!(shortest_path(&graph, 0, 99), None);
    }

    #[test]
    fn test_num_islands() {
        let grid = vec![
            vec!['1', '1', '0', '0', '0'],
            vec!['1', '1', '0', '0', '0'],
            vec!['0', '0', '1', '0', '0'],
            vec!['0', '0', '0', '1', '1'],
        ];
        assert_eq!(num_islands(&grid), 3);
    }

    #[test]
    fn test_num_islands_empty() {
        let grid: Vec<Vec<char>> = vec![];
        assert_eq!(num_islands(&grid), 0);
    }
}
