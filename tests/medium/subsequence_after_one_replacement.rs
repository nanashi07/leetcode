// 3983. Subsequence After One Replacement
// https://leetcode.com/problems/subsequence-after-one-replacement/

struct Solution;

impl Solution {
    pub fn can_make_subsequence(s: String, t: String) -> bool {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use crate::medium::subsequence_after_one_replacement::Solution;

    #[test]
    fn test_can_make_subsequence_1() {
        let s = "cat".to_string();
        let t = "chat".to_string();
        assert!(Solution::can_make_subsequence(s, t));
    }

    #[test]
    fn test_can_make_subsequence_2() {
        let s = "plane".to_string();
        let t = "apple".to_string();
        assert!(!Solution::can_make_subsequence(s, t));
    }
}
