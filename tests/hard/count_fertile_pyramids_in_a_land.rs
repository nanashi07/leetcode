// 2088. Count Fertile Pyramids in a Land
// https://leetcode.com/problems/count-fertile-pyramids-in-a-land/

struct Solution;

impl Solution {
    pub fn count_pyramids(grid: Vec<Vec<i32>>) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use crate::{hard::count_fertile_pyramids_in_a_land::Solution, shared::vec2d::to_vec2d};

    #[test]
    fn test_count_pyramids_1() {
        let grid = to_vec2d([[0, 1, 1, 0], [1, 1, 1, 1]]);
        assert_eq!(2, Solution::count_pyramids(grid));
    }

    #[test]
    fn test_count_pyramids_2() {
        let grid = to_vec2d([[1, 1, 1], [1, 1, 1]]);
        assert_eq!(2, Solution::count_pyramids(grid));
    }

    #[test]
    fn test_count_pyramids_3() {
        let grid = to_vec2d([
            [1, 1, 1, 1, 0],
            [1, 1, 1, 1, 1],
            [1, 1, 1, 1, 1],
            [0, 1, 0, 0, 1],
        ]);
        assert_eq!(13, Solution::count_pyramids(grid));
    }
}
