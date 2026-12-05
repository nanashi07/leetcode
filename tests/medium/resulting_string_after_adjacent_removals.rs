// 3561. Resulting String After Adjacent Removals
// https://leetcode.com/problems/resulting-string-after-adjacent-removals/

struct Solution;

impl Solution {
    pub fn resulting_string(s: String) -> String {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use crate::medium::resulting_string_after_adjacent_removals::Solution;

    #[test]
    fn test_resulting_string_1() {
        let s = "abc".to_string();
        assert_eq!("c".to_string(), Solution::resulting_string(s));
    }

    #[test]
    fn test_resulting_string_2() {
        let s = "adcb".to_string();
        assert_eq!("".to_string(), Solution::resulting_string(s));
    }

    #[test]
    fn test_resulting_string_3() {
        let s = "zadb".to_string();
        assert_eq!("db".to_string(), Solution::resulting_string(s));
    }
}
