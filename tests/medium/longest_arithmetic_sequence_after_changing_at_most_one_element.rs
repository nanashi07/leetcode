// 3872. Longest Arithmetic Sequence After Changing At Most One Element
// https://leetcode.com/problems/longest-arithmetic-sequence-after-changing-at-most-one-element/

use std::collections::HashMap;

struct Solution;

impl Solution {
    pub fn longest_arithmetic(nums: Vec<i32>) -> i32 {
        let n = nums.len();
        if n <= 2 {
            return n as i32;
        }

        // The common difference must be non-zero. dp_end[i][d]: length of the longest
        // arithmetic subsequence ending at index i with common difference d != 0,
        // using no changed element. dp_start[i][d]: same, but starting at index i.
        let mut dp_end: Vec<HashMap<i64, i32>> = vec![HashMap::new(); n];
        let mut dp_start: Vec<HashMap<i64, i32>> = vec![HashMap::new(); n];

        for i in 0..n {
            for j in 0..i {
                let d = nums[i] as i64 - nums[j] as i64;
                if d == 0 {
                    continue;
                }
                let len = dp_end[j].get(&d).copied().unwrap_or(1) + 1;
                if len > dp_end[i].get(&d).copied().unwrap_or(0) {
                    dp_end[i].insert(d, len);
                }
            }
        }

        for i in (0..n).rev() {
            for k in i + 1..n {
                let d = nums[k] as i64 - nums[i] as i64;
                if d == 0 {
                    continue;
                }
                let len = dp_start[k].get(&d).copied().unwrap_or(1) + 1;
                if len > dp_start[i].get(&d).copied().unwrap_or(0) {
                    dp_start[i].insert(d, len);
                }
            }
        }

        let mut ans = 2i32;
        for map in &dp_end {
            for &len in map.values() {
                ans = ans.max(len);
            }
        }

        // The changed element is the last (or first) element of the subsequence:
        // set its value to extend any existing arithmetic subsequence by one.
        for map in dp_end.iter().take(n - 1) {
            for &len in map.values() {
                ans = ans.max(len + 1);
            }
        }
        for map in &dp_start[1..] {
            for &len in map.values() {
                ans = ans.max(len + 1);
            }
        }

        // The changed element sits between nums[i] and nums[k] (some index strictly
        // between them is used): its value must be the midpoint, so nums[k] - nums[i]
        // has to be a non-zero even number and d = (nums[k] - nums[i]) / 2.
        for i in 0..n {
            for k in i + 2..n {
                let diff = nums[k] as i64 - nums[i] as i64;
                if diff != 0 && diff % 2 == 0 {
                    let d = diff / 2;
                    let len = dp_end[i].get(&d).copied().unwrap_or(1)
                        + 1
                        + dp_start[k].get(&d).copied().unwrap_or(1);
                    ans = ans.max(len);
                }
            }
        }

        ans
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

    #[test]
    fn test_longest_arithmetic_3() {
        let nums = [
            15933, 15933, 51384, 58272, 48704, 99172, 24967, 59700, 15933, 15933,
        ]
        .to_vec();
        assert_eq!(3, Solution::longest_arithmetic(nums));
    }
}
