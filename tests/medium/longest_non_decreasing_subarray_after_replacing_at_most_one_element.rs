// 3738. Longest Non-Decreasing Subarray After Replacing at Most One Element
// https://leetcode.com/problems/longest-non-decreasing-subarray-after-replacing-at-most-one-element/

struct Solution;

impl Solution {
    pub fn longest_subarray(nums: Vec<i32>) -> i32 {
        let n = nums.len();

        // L[i]: length of the longest non-decreasing run ending at i.
        let mut l = vec![1usize; n];
        for i in 1..n {
            if nums[i] >= nums[i - 1] {
                l[i] = l[i - 1] + 1;
            }
        }

        // R[i]: length of the longest non-decreasing run starting at i.
        let mut r = vec![1usize; n];
        for i in (0..n - 1).rev() {
            if nums[i] <= nums[i + 1] {
                r[i] = r[i + 1] + 1;
            }
        }

        // Without any replacement: the longest run.
        let mut ans = l.iter().max().copied().unwrap_or(0);

        // Replace element at position k; extend with runs on both sides when
        // a value can fit between nums[k - 1] and nums[k + 1].
        for k in 0..n {
            let left = if k > 0 { l[k - 1] } else { 0 };
            let right = if k + 1 < n { r[k + 1] } else { 0 };
            let fits = (k == 0 || k + 1 >= n) || nums[k - 1] <= nums[k + 1];
            let candidate = if fits {
                1 + left + right
            } else {
                // No value can sit between the neighbors; extend one side only.
                (1 + left).max(1 + right)
            };
            ans = ans.max(candidate);
        }

        i32::try_from(ans).unwrap_or(i32::MAX)
    }
}

#[cfg(test)]
mod tests {
    use crate::medium::longest_non_decreasing_subarray_after_replacing_at_most_one_element::Solution;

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
