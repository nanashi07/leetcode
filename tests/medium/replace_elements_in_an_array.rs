// 2295. Replace Elements in an Array
// https://leetcode.com/problems/replace-elements-in-an-array/

use std::collections::HashMap;

struct Solution;

impl Solution {
    pub fn array_change(nums: Vec<i32>, operations: Vec<Vec<i32>>) -> Vec<i32> {
        let mut nums = nums;
        // Every value in `nums` is distinct, so a value -> index map resolves each
        // operation's target position in O(1).
        let mut pos: HashMap<i32, usize> = HashMap::with_capacity(nums.len());
        for (idx, &value) in nums.iter().enumerate() {
            pos.insert(value, idx);
        }

        for op in operations.iter() {
            let (from, to) = (op[0], op[1]);
            if let Some(idx) = pos.remove(&from) {
                nums[idx] = to;
                pos.insert(to, idx);
            }
        }

        nums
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
    fn test_array_change_2() {
        let nums = [1, 2].to_vec();
        let operations = to_vec2d([[1, 3], [2, 1], [3, 2]]);
        assert_eq!([2, 1].to_vec(), Solution::array_change(nums, operations));
    }
}
