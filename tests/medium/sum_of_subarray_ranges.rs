// 2104. Sum of Subarray Ranges
// https://leetcode.com/problems/sum-of-subarray-ranges/

struct Solution;

impl Solution {
    pub fn sub_array_ranges(nums: Vec<i32>) -> i64 {
        Self::extrema_sum(&nums, true) - Self::extrema_sum(&nums, false)
    }

    /// Sum of subarray maximums (`is_max`) or minimums over all subarrays.
    ///
    /// Each index contributes `nums[i] * left * right`, where `left`/`right`
    /// are the distances to the previous/next element that would take over
    /// as the extremum. One side uses a strict comparison and the other a
    /// non-strict one so equal values are counted exactly once.
    fn extrema_sum(nums: &[i32], is_max: bool) -> i64 {
        let n = nums.len();
        if n == 0 {
            return 0;
        }

        let mut left = Vec::with_capacity(n);
        let mut stack: Vec<usize> = Vec::with_capacity(n);
        for i in 0..n {
            while let Some(&top) = stack.last() {
                let should_pop = if is_max {
                    nums[top] <= nums[i]
                } else {
                    nums[top] >= nums[i]
                };
                if !should_pop {
                    break;
                }
                stack.pop();
            }
            left.push(match stack.last() {
                Some(&prev) => i - prev,
                None => i + 1,
            });
            stack.push(i);
        }

        let mut total = 0_i64;
        stack.clear();
        for i in (0..n).rev() {
            while let Some(&top) = stack.last() {
                let should_pop = if is_max {
                    nums[top] < nums[i]
                } else {
                    nums[top] > nums[i]
                };
                if !should_pop {
                    break;
                }
                stack.pop();
            }
            let right = match stack.last() {
                Some(&next) => next - i,
                None => n - i,
            };
            total += i64::from(nums[i]) * left[i] as i64 * right as i64;
            stack.push(i);
        }
        total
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
