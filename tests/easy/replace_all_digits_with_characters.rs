// 1844. Replace All Digits with Characters
// https://leetcode.com/problems/replace-all-digits-with-characters/

struct Solution;

impl Solution {
    pub fn replace_digits(s: String) -> String {
        let mut bytes = s.into_bytes();
        for i in 1..bytes.len() {
            if bytes[i].is_ascii_digit() {
                let d = bytes[i] - b'0';
                bytes[i] = (bytes[i - 1] - b'a' + d) % 26 + b'a';
            }
        }
        bytes.into_iter().map(char::from).collect()
    }
}

#[cfg(test)]
mod tests {
    use crate::easy::replace_all_digits_with_characters::Solution;

    #[test]
    fn test_replace_digits_1() {
        let s = "a1c1e1".to_string();
        assert_eq!("abcdef".to_string(), Solution::replace_digits(s));
    }

    #[test]
    fn test_replace_digits_2() {
        let s = "a1b2c3d4e".to_string();
        assert_eq!("abbdcfdhe".to_string(), Solution::replace_digits(s));
    }
}
