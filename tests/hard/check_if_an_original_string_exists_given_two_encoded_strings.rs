// 2060. Check if an Original String Exists Given Two Encoded Strings
// https://leetcode.com/problems/check-if-an-original-string-exists-given-two-encoded-strings/

struct Solution;

impl Solution {
    pub fn possibly_equals(s1: String, s2: String) -> bool {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use crate::hard::check_if_an_original_string_exists_given_two_encoded_strings::Solution;

    #[test]
    fn test_possibly_equals_1() {
        let s1 = "internationalization".to_string();
        let s2 = "i18n".to_string();
        assert!(Solution::possibly_equals(s1, s2));
    }

    #[test]
    fn test_possibly_equals_2() {
        let s1 = "l123e".to_string();
        let s2 = "44".to_string();
        assert!(Solution::possibly_equals(s1, s2));
    }

    #[test]
    fn test_possibly_equals_3() {
        let s1 = "a5b".to_string();
        let s2 = "c5b".to_string();
        assert!(!Solution::possibly_equals(s1, s2));
    }
}
