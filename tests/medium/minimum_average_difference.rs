// 2256. Minimum Average Difference
// https://leetcode.com/problems/minimum-average-difference/

struct Solution;

impl Solution {
    pub fn minimum_average_difference(nums: Vec<i32>) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use crate::hard::stone_game_viii::Solution;

    #[test]
    fn test_minimum_average_difference_1() {
        let nums = [2, 5, 3, 9, 5, 3].to_vec();
        assert_eq!(3, Solution::stone_game_viii(nums));
    }

    #[test]
    fn test_minimum_average_difference_2() {
        let nums = [0].to_vec();
        assert_eq!(0, Solution::stone_game_viii(nums));
    }
}
