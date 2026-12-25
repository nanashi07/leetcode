// 672. Bulb Switcher II
// https://leetcode.com/problems/bulb-switcher-ii/

struct Solution;

impl Solution {
    pub fn flip_lights(n: i32, presses: i32) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use crate::medium::bulb_switcher_ii::Solution;

    #[test]
    fn test_flip_lights_1() {
        let n = 1;
        let presses = 1;
        assert_eq!(2, Solution::flip_lights(n, presses));
    }

    #[test]
    fn test_flip_lights_2() {
        let n = 2;
        let presses = 1;
        assert_eq!(3, Solution::flip_lights(n, presses));
    }

    #[test]
    fn test_flip_lights_3() {
        let n = 3;
        let presses = 1;
        assert_eq!(4, Solution::flip_lights(n, presses));
    }
}
