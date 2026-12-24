// 319. Bulb Switcher
// https://leetcode.com/problems/bulb-switcher/

struct Solution;

impl Solution {
    pub fn bulb_switch(n: i32) -> i32 {
        if n <= 0 {
            return 0;
        }
        // A bulb ends on iff it is toggled an odd number of times, i.e. iff
        // it has an odd number of divisors, i.e. iff its index is a perfect
        // square. So the count is floor(sqrt(n)).
        let n = n as i64;
        let mut ans = (n as f64).sqrt() as i64;
        while (ans + 1) * (ans + 1) <= n {
            ans += 1;
        }
        while ans * ans > n {
            ans -= 1;
        }
        ans as i32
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
