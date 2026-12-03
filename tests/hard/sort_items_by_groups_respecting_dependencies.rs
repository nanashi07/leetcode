// 1203. Sort Items by Groups Respecting Dependencies
// https://leetcode.com/problems/sort-items-by-groups-respecting-dependencies/

struct Solution;

impl Solution {
    pub fn sort_items(n: i32, m: i32, group: Vec<i32>, before_items: Vec<Vec<i32>>) -> Vec<i32> {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use crate::hard::sort_items_by_groups_respecting_dependencies::Solution;

    #[test]
    fn test_sort_items_1() {
        let n = 8;
        let m = 2;
        let group = [-1, -1, 1, 0, 0, 1, 0, -1].to_vec();
        let before_items = vec![
            vec![0],
            vec![6],
            vec![5],
            vec![6],
            vec![3, 6],
            vec![],
            vec![],
            vec![],
        ];
        assert_eq!(
            vec![6, 3, 4, 1, 5, 2, 0, 7],
            Solution::sort_items(n, m, group, before_items)
        );
    }

    #[test]
    fn test_sort_items_2() {
        let n = 8;
        let m = 2;
        let group = [-1, -1, 1, 0, 0, 1, 0, -1].to_vec();
        let before_items = vec![
            vec![],
            vec![6],
            vec![5],
            vec![6],
            vec![3],
            vec![],
            vec![4],
            vec![],
        ];
        assert_eq!(vec![0; 0], Solution::sort_items(n, m, group, before_items));
    }
}
