// 1796. Second Largest Digit in a String
// https://leetcode.com/problems/second-largest-digit-in-a-string/

struct Solution;

impl Solution {
    pub fn second_highest(s: String) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use crate::easy::second_largest_digit_in_a_string::Solution;

    #[test]
    fn test_second_highest_1() {
        let s = "dfa12321afd".to_string();
        assert_eq!(2, Solution::second_highest(s));
    }

    #[test]
    fn test_second_highest_2() {
        let s = "abc1111".to_string();
        assert_eq!(-1, Solution::second_highest(s));
    }
}
