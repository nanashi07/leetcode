// 2301. Match Substring After Replacement
// https://leetcode.com/problems/match-substring-after-replacement/

struct Solution;

impl Solution {
    pub fn match_replacement(s: String, sub: String, mappings: Vec<Vec<char>>) -> bool {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use crate::{hard::match_substring_after_replacement::Solution, shared::vec2d::to_char_vec2d};

    #[test]
    fn test_match_replacement_1() {
        let s = "fool3e7bar".to_string();
        let sub = "leet".to_string();
        let mappings = to_char_vec2d([["e", "3"], ["t", "7"], ["t", "8"]]);
        assert!(Solution::match_replacement(s, sub, mappings));
    }

    #[test]
    fn test_match_replacement_2() {
        let s = "fooleetbar".to_string();
        let sub = "f00l".to_string();
        let mappings = to_char_vec2d([["o", "0"]]);
        assert!(!Solution::match_replacement(s, sub, mappings));
    }

    #[test]
    fn test_match_replacement_3() {
        let s = "Fool33tbaR".to_string();
        let sub = "leetd".to_string();
        let mappings = to_char_vec2d([["e", "3"], ["t", "7"], ["t", "8"], ["d", "b"], ["p", "b"]]);
        assert!(Solution::match_replacement(s, sub, mappings));
    }
}
