// 3738. Longest Non-Decreasing Subarray After Replacing at Most One Element
// https://leetcode.com/problems/longest-non-decreasing-subarray-after-replacing-at-most-one-element/

struct Solution;

impl Solution {
    pub fn longest_subarray(nums: Vec<i32>) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        medium::longest_non_decreasing_subarray_after_replacing_at_most_one_element::Solution,
        shared::vec2d::to_vec2d,
    };

    #[test]
    fn test_longest_subarray_1() {
        let nums = [1, 2, 3, 1, 2].to_vec();
        assert_eq!(4, Solution::longest_subarray(nums));
    }

    #[test]
    fn test_longest_subarray_2() {
        let nums = [2, 2, 2, 2, 2].to_vec();
        assert_eq!(5, Solution::longest_subarray(nums));
    }
}
