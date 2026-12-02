// 1202. Smallest String With Swaps
// https://leetcode.com/problems/smallest-string-with-swaps/

struct Solution;

impl Solution {
    pub fn smallest_string_with_swaps(s: String, pairs: Vec<Vec<i32>>) -> String {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use crate::medium::smallest_string_with_swaps::Solution;
    use crate::shared::vec2d::to_vec2d;

    #[test]
    fn test_smallest_string_with_swaps_1() {
        let s = "dcab".to_string();
        let pairs = to_vec2d([[0, 3], [1, 2]]);
        assert_eq!(
            "bacd".to_string(),
            Solution::smallest_string_with_swaps(s, pairs)
        )
    }

    #[test]
    fn test_smallest_string_with_swaps_2() {
        let s = "dcab".to_string();
        let pairs = to_vec2d([[0, 3], [1, 2], [0, 2]]);
        assert_eq!(
            "abcd".to_string(),
            Solution::smallest_string_with_swaps(s, pairs)
        )
    }

    #[test]
    fn test_smallest_string_with_swaps_3() {
        let s = "cba".to_string();
        let pairs = to_vec2d([[0, 1], [1, 2]]);
        assert_eq!(
            "abc".to_string(),
            Solution::smallest_string_with_swaps(s, pairs)
        )
    }
}
