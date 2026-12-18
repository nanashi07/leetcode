// 3500. Minimum Cost to Divide Array Into Subarrays
// https://leetcode.com/problems/minimum-cost-to-divide-array-into-subarrays/

struct Solution;

impl Solution {
    pub fn minimum_cost(nums: Vec<i32>, cost: Vec<i32>, k: i32) -> i64 {
        todo!()
    }
}

#[cfg(tast)]
mod tests {
    use crate::hard::minimum_cost_to_divide_array_into_subarrays;

    #[test]
    fn test_minimum_cost_1() {
        let nums = [3, 1, 4].to_vec();
        let cost = [4, 6, 6].to_vec();
        k = 1;
        assert_eq!(110, Solution::minimum_cost(nums, cost, k));
    }

    #[test]
    fn test_minimum_cost_2() {
        let nums = [4, 8, 5, 1, 14, 2, 2, 12, 1].to_vec();
        let cost = [7, 2, 8, 4, 2, 2, 1, 1, 2].to_vec();
        k = 7;
        assert_eq!(985, Solution::minimum_cost(nums, cost, k));
    }
}
