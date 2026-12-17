// 3872. Longest Arithmetic Sequence After Changing At Most One Element
// https://leetcode.com/problems/longest-arithmetic-sequence-after-changing-at-most-one-element/

struct Solution;

impl Solution {
    pub fn longest_arithmetic(nums: Vec<i32>) -> i32 {
        let n = nums.len();
        // Any block of at most 3 elements can be made arithmetic by changing one end.
        if n <= 3 {
            return n as i32;
        }

        // A contiguous block is arithmetic iff all its consecutive differences are
        // equal. Changing one element of a block either drops one end diff (change at
        // a block end, no constraint on it) or drops two adjacent inner diffs q and
        // q + 1, whose sum nums[p + 1] - nums[p - 1] must equal twice the remaining
        // common difference d (the changed value becomes their midpoint).
        let m = n - 1;
        let mut diffs: Vec<i64> = Vec::with_capacity(m);
        for w in nums.windows(2) {
            diffs.push(i64::from(w[1]) - i64::from(w[0]));
        }

        // run_end[i]: length of the constant run ending at diffs[i];
        // run_start[i]: length of the constant run starting at diffs[i].
        let mut run_end = vec![1usize; m];
        for i in 1..m {
            if diffs[i] == diffs[i - 1] {
                run_end[i] = run_end[i - 1] + 1;
            }
        }
        let mut run_start = vec![1usize; m];
        for i in (0..m - 1).rev() {
            if diffs[i] == diffs[i + 1] {
                run_start[i] = run_start[i + 1] + 1;
            }
        }

        let mut ans = 2usize;
        // No change: a maximal constant-diff run plus one element.
        // Change a block end: the run can also absorb one neighbouring diff.
        let mut i = 0usize;
        while i < m {
            let len = run_start[i];
            ans = ans.max(len + 1);
            if i > 0 || i + len < m {
                ans = ans.max(len + 2);
            }
            i += len;
        }

        // Change an inner element: drop the adjacent diff pair (q, q + 1); every other
        // diff in the block must equal d = (diffs[q] + diffs[q + 1]) / 2, so the block
        // additionally spans the constant runs of value d touching the pair.
        for q in 0..m - 1 {
            let sum = diffs[q] + diffs[q + 1];
            if sum % 2 != 0 {
                continue;
            }
            let d = sum / 2;
            // The pair's two diffs plus the block element between them make three.
            let mut len = 3usize;
            if q > 0 && diffs[q - 1] == d {
                len += run_end[q - 1];
            }
            if q + 2 < m && diffs[q + 2] == d {
                len += run_start[q + 2];
            }
            ans = ans.max(len);
        }

        ans as i32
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

    #[test]
    fn test_longest_arithmetic_4() {
        let nums = [1, 1, 1, 1].to_vec();
        assert_eq!(4, Solution::longest_arithmetic(nums));
    }
}
