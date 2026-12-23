// 2262. Total Appeal of A String
// https://leetcode.com/problems/total-appeal-of-a-string/

struct Solution;

impl Solution {
    pub fn appeal_sum(s: String) -> i64 {
        let mut last_occurrence = [0_i64; 26];
        let mut ending_appeal = 0_i64;
        let mut total_appeal = 0_i64;

        for (index, byte) in s.bytes().enumerate() {
            let position = i64::try_from(index + 1).expect("string length must fit in i64");
            let char_index = usize::from(byte - b'a');
            ending_appeal += position - last_occurrence[char_index];
            last_occurrence[char_index] = position;
            total_appeal += ending_appeal;
        }

        total_appeal
    }
}

#[cfg(test)]
mod tests {
    use crate::hard::total_appeal_of_a_string::Solution;

    #[test]
    fn test_appeal_sum_1() {
        let s = "abbca".to_string();
        assert_eq!(28, Solution::appeal_sum(s));
    }

    #[test]
    fn test_appeal_sum_2() {
        let s = "code".to_string();
        assert_eq!(20, Solution::appeal_sum(s));
    }
}
