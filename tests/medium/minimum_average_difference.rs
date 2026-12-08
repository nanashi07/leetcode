// 2256. Minimum Average Difference
// https://leetcode.com/problems/minimum-average-difference/

struct Solution;

impl Solution {
    pub fn minimum_average_difference(nums: Vec<i32>) -> i32 {
        let n = nums.len();
        let total: i64 = nums.iter().map(|&x| i64::from(x)).sum();
        let mut prefix: i64 = 0;
        let (mut best_diff, mut best_index) = (i64::MAX, 0);
        for (i, &num) in nums.iter().enumerate() {
            prefix += i64::from(num);
            let left_count = i as i64 + 1;
            let right_count = n as i64 - left_count;
            let left_avg = prefix / left_count;
            let right_avg = if right_count > 0 {
                (total - prefix) / right_count
            } else {
                0
            };
            let diff = (left_avg - right_avg).abs();
            if diff < best_diff {
                best_diff = diff;
                best_index = i as i32;
            }
        }
        best_index
    }
}

#[cfg(test)]
mod tests {
    use crate::medium::minimum_average_difference::Solution;

    #[test]
    fn test_minimum_average_difference_1() {
        let nums = [2, 5, 3, 9, 5, 3].to_vec();
        assert_eq!(3, Solution::minimum_average_difference(nums));
    }

    #[test]
    fn test_minimum_average_difference_2() {
        let nums = [0].to_vec();
        assert_eq!(0, Solution::minimum_average_difference(nums));
    }
}
