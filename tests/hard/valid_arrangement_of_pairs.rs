// 2097. Valid Arrangement of Pairs
// https://leetcode.com/problems/valid-arrangement-of-pairs/

struct Solution;

impl Solution {
    pub fn valid_arrangement(pairs: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use crate::hard::valid_arrangement_of_pairs::Solution;
    use crate::shared::vec2d::to_vec2d;

    #[test]
    fn test_valid_arrangement_1() {
        let pairs = to_vec2d([[5, 1], [4, 5], [11, 9], [9, 4]]);
        let output = to_vec2d([[11, 9], [9, 4], [4, 5], [5, 1]]);
        assert_eq!(output, Solution::valid_arrangement(pairs));
    }

    #[test]
    fn test_valid_arrangement_12() {
        let pairs = to_vec2d([[1, 3], [3, 2], [2, 1]]);
        let output = to_vec2d([[1, 3], [3, 2], [2, 1]]);
        assert_eq!(output, Solution::valid_arrangement(pairs));
    }

    #[test]
    fn test_valid_arrangement_3() {
        let pairs = to_vec2d([[1, 2], [1, 3], [2, 1]]);
        let output = to_vec2d([[1, 2], [2, 1], [1, 3]]);
        assert_eq!(output, Solution::valid_arrangement(pairs));
    }
}
