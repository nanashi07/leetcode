// 2295. Replace Elements in an Array
// https://leetcode.com/problems/replace-elements-in-an-array/

struct Solution;

impl Solution {
    pub fn array_change(nums: Vec<i32>, operations: Vec<Vec<i32>>) -> Vec<i32> {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use crate::{medium::replace_elements_in_an_array::Solution, shared::vec2d::to_vec2d};

    #[test]
    fn test_array_change_1() {
        let nums = [1, 2, 4, 6].to_vec();
        let operations = to_vec2d([[1, 3], [4, 7], [6, 1]]);
        assert_eq!(
            [3, 2, 7, 1].to_vec(),
            Solution::array_change(nums, operations)
        );
    }

    #[test]
    fn test_array_change_1() {
        let nums = [1, 2].to_vec();
        let operations = to_vec2d([[1, 3], [2, 1], [3, 2]]);
        assert_eq!([2, 1].to_vec(), Solution::array_change(nums, operations));
    }
}
