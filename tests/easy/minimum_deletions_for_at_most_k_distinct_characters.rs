// 3545. Minimum Deletions for At Most K Distinct Characters
// https://leetcode.com/problems/minimum-deletions-for-at-most-k-distinct-characters/

struct Solution;

impl Solution {
    pub fn min_deletion(s: String, k: i32) -> i32 {
        let mut counts = [0_i32; 26];
        for byte in s.bytes() {
            counts[usize::from(byte - b'a')] += 1;
        }

        let mut frequencies: Vec<i32> = counts.into_iter().filter(|&count| count > 0).collect();
        frequencies.sort_unstable();

        let deletions = frequencies.len() as i32 - k;
        if deletions <= 0 {
            return 0;
        }

        frequencies.into_iter().take(deletions as usize).sum()
    }
}

#[cfg(test)]
mod tests {
    use crate::easy::minimum_deletions_for_at_most_k_distinct_characters::Solution;

    #[test]
    fn test_min_deletion_1() {
        let s = "abc".to_string();
        let k = 2;
        assert_eq!(1, Solution::min_deletion(s, k));
    }

    #[test]
    fn test_min_deletion_2() {
        let s = "aabb".to_string();
        let k = 2;
        assert_eq!(0, Solution::min_deletion(s, k));
    }

    #[test]
    fn test_min_deletion_3() {
        let s = "yyyzz".to_string();
        let k = 1;
        assert_eq!(2, Solution::min_deletion(s, k));
    }
}
