// 1203. Sort Items by Groups Respecting Dependencies
// https://leetcode.com/problems/sort-items-by-groups-respecting-dependencies/

use std::collections::{HashMap, VecDeque};

struct Solution;

impl Solution {
    pub fn sort_items(n: i32, m: i32, group: Vec<i32>, before_items: Vec<Vec<i32>>) -> Vec<i32> {
        let n = n as usize;
        let m = m as usize;

        // Step 1: item-level cycle detection (edges j -> i for j in before_items[i]).
        let mut in_degree = vec![0usize; n];
        let mut adj: Vec<Vec<usize>> = vec![Vec::new(); n];
        for (i, deps) in before_items.iter().enumerate() {
            for &j in deps {
                let j = j as usize;
                if j == i {
                    continue;
                }
                adj[j].push(i);
                in_degree[i] += 1;
            }
        }
        let mut queue: VecDeque<usize> = (0..n).filter(|&i| in_degree[i] == 0).collect();
        let mut visited = 0usize;
        while let Some(u) = queue.pop_front() {
            visited += 1;
            for &v in &adj[u] {
                in_degree[v] -= 1;
                if in_degree[v] == 0 {
                    queue.push_back(v);
                }
            }
        }
        if visited < n {
            return Vec::new();
        }

        // Step 2: build group/free-item graph.
        // Node ids: 0..m-1 for groups, then one node per free item (group == -1).
        let mut item_node = vec![0usize; n];
        let mut free_node_to_item: HashMap<usize, usize> = HashMap::new();
        let mut next_node = m;
        for (i, &g) in group.iter().enumerate() {
            if g >= 0 {
                item_node[i] = g as usize;
            } else {
                item_node[i] = next_node;
                free_node_to_item.insert(next_node, i);
                next_node += 1;
            }
        }
        let total_nodes = next_node;

        let mut g_adj: Vec<Vec<usize>> = vec![Vec::new(); total_nodes];
        let mut g_in_degree = vec![0usize; total_nodes];
        for (i, deps) in before_items.iter().enumerate() {
            for &j in deps {
                let j = j as usize;
                if j == i {
                    continue;
                }
                let node_i = item_node[i];
                let node_j = item_node[j];
                if node_i == node_j {
                    continue;
                }
                g_adj[node_j].push(node_i);
                g_in_degree[node_i] += 1;
            }
        }

        // Step 3: stack-based Kahn's topological sort over the group graph.
        let mut stack: Vec<usize> = (0..total_nodes)
            .filter(|&u| g_in_degree[u] == 0)
            .rev()
            .collect();
        let mut result: Vec<i32> = Vec::with_capacity(n);
        while let Some(u) = stack.pop() {
            if u < m {
                // Group node: emit its items in intra-group topological order.
                let items: Vec<usize> = (0..n).filter(|&i| group[i] == u as i32).collect();
                result.extend(
                    intra_group_order(&items, &group, &before_items, u)
                        .into_iter()
                        .map(|i| i as i32),
                );
            } else {
                // Free item node: emit the single item.
                result.push(free_node_to_item[&u] as i32);
            }
            for &v in &g_adj[u] {
                g_in_degree[v] -= 1;
                if g_in_degree[v] == 0 {
                    stack.push(v);
                }
            }
        }

        if result.len() != n {
            return Vec::new();
        }
        result
    }
}

/// Topological order of the given items (all in the same group), respecting
/// intra-group `before_items` edges. Stack-based Kahn's with the lowest-id
/// zero-in-degree node on top.
fn intra_group_order(
    items: &[usize],
    group: &[i32],
    before_items: &[Vec<i32>],
    g: usize,
) -> Vec<usize> {
    let mut in_degree: HashMap<usize, usize> = items.iter().map(|&i| (i, 0usize)).collect();
    let mut adj: HashMap<usize, Vec<usize>> = HashMap::new();
    for &i in items {
        for &j in &before_items[i] {
            let j = j as usize;
            if j == i || group[j] != g as i32 {
                continue;
            }
            adj.entry(j).or_default().push(i);
            *in_degree.get_mut(&i).unwrap() += 1;
        }
    }
    let mut stack: Vec<usize> = items
        .iter()
        .copied()
        .filter(|&i| in_degree[&i] == 0)
        .rev()
        .collect();
    let mut result = Vec::with_capacity(items.len());
    while let Some(u) = stack.pop() {
        result.push(u);
        if let Some(v) = adj.get(&u) {
            for &w in v {
                let d = in_degree.get_mut(&w).unwrap();
                *d -= 1;
                if *d == 0 {
                    stack.push(w);
                }
            }
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use crate::hard::sort_items_by_groups_respecting_dependencies::Solution;

    #[test]
    fn test_sort_items_1() {
        let n = 8;
        let m = 2;
        let group = [-1, -1, 1, 0, 0, 1, 0, -1].to_vec();
        let before_items = vec![
            vec![0],
            vec![6],
            vec![5],
            vec![6],
            vec![3, 6],
            vec![],
            vec![],
            vec![],
        ];
        assert_eq!(
            vec![6, 3, 4, 1, 5, 2, 0, 7],
            Solution::sort_items(n, m, group, before_items)
        );
    }

    #[test]
    fn test_sort_items_2() {
        let n = 8;
        let m = 2;
        let group = [-1, -1, 1, 0, 0, 1, 0, -1].to_vec();
        let before_items = vec![
            vec![],
            vec![6],
            vec![5],
            vec![6],
            vec![3],
            vec![],
            vec![4],
            vec![],
        ];
        assert_eq!(vec![0; 0], Solution::sort_items(n, m, group, before_items));
    }
}
