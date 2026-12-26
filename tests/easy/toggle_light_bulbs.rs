// 3842. Toggle Light Bulbs
// https://leetcode.com/problems/toggle-light-bulbs/

struct Solution;

impl Solution {
    pub fn toggle_light_bulbs(bulbs: Vec<i32>) -> Vec<i32> {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use crate::easy::toggle_light_bulbs::Solution;

    #[test]
    fn test_toggle_light_bulbs_1() {
        let bulbs = [10, 30, 20, 10].to_vec();
        assert_eq!([20, 30].to_vec(), Solution::toggle_light_bulbs(bulbs));
    }

    #[test]
    fn test_toggle_light_bulbs_2() {
        let bulbs = [100, 100].to_vec();
        assert_eq!([0; 0].to_vec(), Solution::toggle_light_bulbs(bulbs));
    }
}
