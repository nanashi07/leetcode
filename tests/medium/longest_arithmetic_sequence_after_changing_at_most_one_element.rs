// 3872. Longest Arithmetic Sequence After Changing At Most One Element
// https://leetcode.com/problems/longest-arithmetic-sequence-after-changing-at-most-one-element/

struct Solution;

impl Solution {
    pub fn longest_arithmetic(nums: Vec<i32>) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use crate::medium::longest_arithmetic_sequence_after_changing_at_most_one_element::Solution;

    #[test]
    fn test_longest_arithmetic_1() {
        let nums = [9, 7, 5, 10, 1].to_vec();
        assert_eq!(5, Solution::longest_arithmetic(nums));
    }

    #[test]
    fn test_longest_arithmetic_2() {
        let nums = [1, 2, 6, 7].to_vec();
        assert_eq!(3, Solution::longest_arithmetic(nums));
    }
}
