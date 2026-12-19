// 1961. Check If String Is a Prefix of Array
// https://leetcode.com/problems/check-if-string-is-a-prefix-of-array/

struct Solution;

impl Solution {
    pub fn is_prefix_string(s: String, words: Vec<String>) -> bool {
        let sb = s.as_bytes();
        let mut i = 0;
        for w in &words {
            if i == sb.len() {
                return true;
            }
            let wb = w.as_bytes();
            if i + wb.len() > sb.len() || !sb[i..i + wb.len()].eq(wb) {
                return false;
            }
            i += wb.len();
        }
        i == sb.len()
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        easy::check_if_string_is_a_prefix_of_array::Solution, shared::vec2d::to_string_vec,
    };

    #[test]
    fn test_is_prefix_string_1() {
        let s = "iloveleetcode".to_string();
        let words = to_string_vec(["i", "love", "leetcode", "apples"]);
        assert!(Solution::is_prefix_string(s, words));
    }

    #[test]
    fn test_is_prefix_string_2() {
        let s = "iloveleetcode".to_string();
        let words = to_string_vec(["apples", "i", "love", "leetcode"]);
        assert!(!Solution::is_prefix_string(s, words));
    }
}
