// 3530. Maximum Profit from Valid Topological Order in DAG
// https://leetcode.com/problems/maximum-profit-from-valid-topological-order-in-dag/

struct Solution;

impl Solution {
    pub fn max_profit(n: i32, edges: Vec<Vec<i32>>, score: Vec<i32>) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        hard::maximum_profit_from_valid_topological_order_in_dag::Solution, shared::vec2d::to_vec2d,
    };

    #[test]
    fn test_max_profit_1() {
        let n = 2;
        let edges = to_vec2d([[0, 1]]);
        let score = [2, 3].to_vec();
        assert_eq!(8, Solution::max_profit(n, edges, score));
    }

    #[test]
    fn test_max_profit_1() {
        let n = 3;
        let edges = to_vec2d([[0, 1], [0, 2]]);
        let score = [1, 6, 3].to_vec();
        assert_eq!(25, Solution::max_profit(n, edges, score));
    }
}
