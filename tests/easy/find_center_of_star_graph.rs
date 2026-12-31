// 1791. Find Center of Star Graph
// https://leetcode.com/problems/find-center-of-star-graph/

struct Solution;

impl Solution {
    pub fn find_center(edges: Vec<Vec<i32>>) -> i32 {
        // The center belongs to every edge, while each leaf appears in exactly one.
        let first = &edges[0];
        let mut center = first[0];
        if !edges.iter().all(|e| e.contains(&center)) {
            center = first[1];
        }
        center
    }
}

#[cfg(test)]
mod tests {
    use crate::{easy::find_center_of_star_graph::Solution, shared::vec2d::to_vec2d};

    #[test]
    fn test_find_center_1() {
        let edges = to_vec2d([[1, 2], [2, 3], [4, 2]]);
        assert_eq!(2, Solution::find_center(edges));
    }

    #[test]
    fn test_find_center_2() {
        let edges = to_vec2d([[1, 2], [5, 1], [1, 3], [1, 4]]);
        assert_eq!(1, Solution::find_center(edges));
    }
}
