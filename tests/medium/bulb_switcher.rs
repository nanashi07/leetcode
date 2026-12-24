// 319. Bulb Switcher
// https://leetcode.com/problems/bulb-switcher/

struct Solution;

impl Solution {
    pub fn bulb_switch(n: i32) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use crate::medium::bulb_switcher::Solution;

    #[test]
    fn test_bulb_switch_1() {
        let n = 3;
        assert_eq!(1, Solution::bulb_switch(n));
    }

    #[test]
    fn test_bulb_switch_2() {
        let n = 0;
        assert_eq!(0, Solution::bulb_switch(n));
    }

    #[test]
    fn test_bulb_switch_3() {
        let n = 1;
        assert_eq!(1, Solution::bulb_switch(n));
    }
}
