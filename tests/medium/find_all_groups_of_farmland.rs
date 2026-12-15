// 1992. Find All Groups of Farmland
// https://leetcode.com/problems/find-all-groups-of-farmland/

struct Solution;

impl Solution {
    pub fn find_farmland(land: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use crate::{medium::find_all_groups_of_farmland::Solution, shared::vec2d::to_vec2d};

    #[test]
    fn test_find_farmland_1() {
        let land = to_vec2d([[1, 0, 0], [0, 1, 1], [0, 1, 1]]);
        let output = to_vec2d([[0, 0, 0, 0], [1, 1, 2, 2]]);
        assert_eq!(output, Solution::find_farmland(land));
    }

    #[test]
    fn test_find_farmland_2() {
        let land = to_vec2d([[1, 1], [1, 1]]);
        let output = to_vec2d([[0, 0, 1, 1]]);
        assert_eq!(output, Solution::find_farmland(land));
    }

    #[test]
    fn test_find_farmland_3() {
        let land = to_vec2d([[0]]);
        let output = to_vec2d([[0; 0]; 0]);
        assert_eq!(output, Solution::find_farmland(land));
    }
}
