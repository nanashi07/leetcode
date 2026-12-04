// 3884. First Matching Character From Both Ends
// https://leetcode.com/problems/first-matching-character-from-both-ends/

struct Solution;

impl Solution {
    pub fn first_matching_index(s: String) -> i32 {
        let bytes = s.as_bytes();
        let last = bytes.len().saturating_sub(1);

        for left in 0..=last / 2 {
            if bytes[left] == bytes[last - left] {
                return left as i32;
            }
        }

        -1
    }
}

#[cfg(test)]
mod tests {
    use crate::easy::first_matching_character_from_both_ends::Solution;

    #[test]
    fn test_first_matching_index_1() {
        let s = "abcacbd".to_string();
        assert_eq!(1, Solution::first_matching_index(s));
    }

    #[test]
    fn test_first_matching_index_2() {
        let s = "abc".to_string();
        assert_eq!(1, Solution::first_matching_index(s));
    }

    #[test]
    fn test_first_matching_index_3() {
        let s = "abcdab".to_string();
        assert_eq!(-1, Solution::first_matching_index(s));
    }
}
