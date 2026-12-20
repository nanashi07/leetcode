// 2104. Sum of Subarray Ranges
// https://leetcode.com/problems/sum-of-subarray-ranges/

struct Solution;

impl Solution {
    pub fn sub_array_ranges(nums: Vec<i32>) -> i64 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use crate::medium::sum_of_subarray_ranges::Solution;

    #[test]
    fn test_sub_array_ranges_1() {
        let nums = [1, 2, 3].to_vec();
        assert_eq!(4, Solution::sub_array_ranges(nums));
    }

    #[test]
    fn test_sub_array_ranges_2() {
        let nums = [1, 3, 3].to_vec();
        assert_eq!(4, Solution::sub_array_ranges(nums));
    }

    #[test]
    fn test_sub_array_ranges_3() {
        let nums = [4, -2, -3, 4, 1].to_vec();
        assert_eq!(59, Solution::sub_array_ranges(nums));
    }
}
