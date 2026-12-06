// 2097. Valid Arrangement of Pairs
// https://leetcode.com/problems/valid-arrangement-of-pairs/

struct Solution;

impl Solution {
    pub fn valid_arrangement(pairs: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
        use std::collections::HashMap;

        let n = pairs.len();
        if n == 0 {
            return vec![];
        }

        // Map node values to dense indices (and keep the reverse map).
        let mut id_of: HashMap<i32, usize> = HashMap::with_capacity(n * 2);
        let mut val_of: Vec<i32> = Vec::new();
        let mut edges: Vec<(usize, usize)> = Vec::with_capacity(n);
        for pair in &pairs {
            let next_id = |map: &mut HashMap<i32, usize>, vals: &mut Vec<i32>, val: i32| {
                let len = map.len();
                *map.entry(val).or_insert_with(|| {
                    vals.push(val);
                    len
                })
            };
            let from = next_id(&mut id_of, &mut val_of, pair[0]);
            let to = next_id(&mut id_of, &mut val_of, pair[1]);
            edges.push((from, to));
        }

        // Build adjacency lists of edge indices.
        let node_count = id_of.len();
        let mut adj: Vec<Vec<usize>> = vec![Vec::new(); node_count];
        for (i, &(from, _)) in edges.iter().enumerate() {
            adj[from].push(i);
        }

        // Find the start node: out-degree - in-degree == 1 if it exists,
        // otherwise any node with outgoing edges (Eulerian circuit).
        let mut indeg = vec![0usize; node_count];
        for &(_, to) in &edges {
            indeg[to] += 1;
        }
        let mut start = None;
        for v in 0..node_count {
            if !adj[v].is_empty() && adj[v].len() - indeg[v] == 1 {
                start = Some(v);
                break;
            }
        }
        let start = match start {
            Some(s) => s,
            None => adj.iter().position(|a| !a.is_empty()).unwrap_or(0),
        };

        // Iterative Hierholzer's algorithm.
        let mut used = vec![false; n];
        let mut ptr = vec![0usize; node_count];
        let mut stack = vec![start];
        let mut circuit: Vec<usize> = Vec::with_capacity(n + 1);

        while let Some(&v) = stack.last() {
            if ptr[v] < adj[v].len() {
                let e = adj[v][ptr[v]];
                ptr[v] += 1;
                if !used[e] {
                    used[e] = true;
                    stack.push(edges[e].1);
                }
            } else {
                circuit.push(v);
                stack.pop();
            }
        }

        if circuit.len() != n + 1 {
            return vec![]; // no valid arrangement uses all pairs
        }
        circuit.reverse();

        let mut result: Vec<Vec<i32>> = Vec::with_capacity(n);
        for i in 0..n {
            result.push(vec![val_of[circuit[i]], val_of[circuit[i + 1]]]);
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use crate::hard::valid_arrangement_of_pairs::Solution;
    use crate::shared::vec2d::to_vec2d;

    #[test]
    fn test_valid_arrangement_1() {
        let pairs = to_vec2d([[5, 1], [4, 5], [11, 9], [9, 4]]);
        let output = to_vec2d([[11, 9], [9, 4], [4, 5], [5, 1]]);
        assert_eq!(output, Solution::valid_arrangement(pairs));
    }

    #[test]
    fn test_valid_arrangement_12() {
        let pairs = to_vec2d([[1, 3], [3, 2], [2, 1]]);
        let output = to_vec2d([[1, 3], [3, 2], [2, 1]]);
        assert_eq!(output, Solution::valid_arrangement(pairs));
    }

    #[test]
    fn test_valid_arrangement_3() {
        let pairs = to_vec2d([[1, 2], [1, 3], [2, 1]]);
        let output = to_vec2d([[1, 2], [2, 1], [1, 3]]);
        assert_eq!(output, Solution::valid_arrangement(pairs));
    }
}
