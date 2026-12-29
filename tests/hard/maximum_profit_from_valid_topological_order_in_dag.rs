// 3530. Maximum Profit from Valid Topological Order in DAG
// https://leetcode.com/problems/maximum-profit-from-valid-topological-order-in-dag/

struct Solution;

impl Solution {
    pub fn max_profit(n: i32, edges: Vec<Vec<i32>>, score: Vec<i32>) -> i32 {
        let n = n as usize;
        let full = 1usize << n;
        let mut preds = vec![0usize; n];
        for e in &edges {
            preds[e[1] as usize] |= 1 << e[0] as usize;
        }

        let mut dp = vec![i32::MIN; full];
        dp[0] = 0;
        for mask in 0..full {
            if dp[mask] == i32::MIN {
                continue;
            }
            let pos = i64::from(mask.count_ones()) + 1;
            for i in 0..n {
                if mask & (1 << i) == 0 && preds[i] & !mask == 0 {
                    let next = i64::from(dp[mask]) + i64::from(score[i]) * pos;
                    let slot = &mut dp[mask | 1 << i];
                    if i64::from(*slot) < next {
                        *slot = next as i32;
                    }
                }
            }
        }
        dp[full - 1]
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
    fn test_max_profit_2() {
        let n = 3;
        let edges = to_vec2d([[0, 1], [0, 2]]);
        let score = [1, 6, 3].to_vec();
        assert_eq!(25, Solution::max_profit(n, edges, score));
    }
}
