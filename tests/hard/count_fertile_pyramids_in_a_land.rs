// 2088. Count Fertile Pyramids in a Land
// https://leetcode.com/problems/count-fertile-pyramids-in-a-land/

struct Solution;

impl Solution {
    pub fn count_pyramids(grid: Vec<Vec<i32>>) -> i32 {
        let m = grid.len();
        let n = grid[0].len();
        // reach[r * n + c] = min(left_run, right_run) at (r, c): the largest t
        // such that row r contains fertile cells covering columns c - t + 1..=c + t - 1.
        let mut reach = vec![0usize; m * n];
        for r in 0..m {
            let row = &grid[r];
            let base = r * n;
            let mut run = 0usize;
            for c in 0..n {
                run = if row[c] == 1 { run + 1 } else { 0 };
                reach[base + c] = run;
            }
            let mut run = 0usize;
            for c in (0..n).rev() {
                run = if row[c] == 1 { run + 1 } else { 0 };
                reach[base + c] = reach[base + c].min(run);
            }
        }

        let mut total: i64 = 0;
        for r in 0..m {
            for c in 0..n {
                if reach[r * n + c] == 0 {
                    continue;
                }
                // Pyramids with apex (r, c): row r + t must cover columns c - t..=c + t.
                let mut h = 1usize;
                while r + h < m && reach[(r + h) * n + c] >= h + 1 {
                    h += 1;
                }
                total += h as i64 - 1;
                // Inverse pyramids with apex (r, c): row r - t must cover columns c - t..=c + t.
                let mut h = 1usize;
                while r >= h && reach[(r - h) * n + c] >= h + 1 {
                    h += 1;
                }
                total += h as i64 - 1;
            }
        }
        total as i32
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
