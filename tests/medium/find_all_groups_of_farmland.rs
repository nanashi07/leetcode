// 1992. Find All Groups of Farmland
// https://leetcode.com/problems/find-all-groups-of-farmland/

struct Solution;

impl Solution {
    pub fn find_farmland(land: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
        let rows = land.len();
        if rows == 0 {
            return Vec::new();
        }
        let cols = land[0].len();
        let mut result = Vec::new();

        for r in 0..rows {
            for c in 0..cols {
                // Top-left corner of a group: cell is farmland, and neither the
                // cell above nor the cell to the left is farmland.
                if land[r][c] != 1 {
                    continue;
                }
                let above_is_land = r > 0 && land[r - 1][c] == 1;
                let left_is_land = c > 0 && land[r][c - 1] == 1;
                if above_is_land || left_is_land {
                    continue;
                }

                // Groups are rectangles: extend right along this row, then down
                // along the first column to find the bottom-right corner.
                let mut c2 = c;
                while c2 < cols && land[r][c2] == 1 {
                    c2 += 1;
                }
                let mut r2 = r;
                while r2 < rows && land[r2][c] == 1 {
                    r2 += 1;
                }

                result.push(vec![r as i32, c as i32, (r2 - 1) as i32, (c2 - 1) as i32]);
            }
        }

        result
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
