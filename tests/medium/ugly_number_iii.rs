// 1201. Ugly Number III
// https://leetcode.com/problems/ugly-number-iii/

struct Solution;

impl Solution {
    pub fn nth_ugly_number(n: i32, a: i32, b: i32, c: i32) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use crate::medium::ugly_number_iii::Solution;

    #[test]
    fn test_nth_ugly_number_1() {
        let n = 3;
        let a = 2;
        let b = 3;
        let c = 5;
        assert_eq!(4, Solution::nth_ugly_number(n, a, b, c));
    }

    #[test]
    fn test_nth_ugly_number_2() {
        let n = 4;
        let a = 2;
        let b = 3;
        let c = 4;
        assert_eq!(6, Solution::nth_ugly_number(n, a, b, c));
    }

    #[test]
    fn test_nth_ugly_number_3() {
        let n = 5;
        let a = 2;
        let b = 11;
        let c = 13;
        assert_eq!(10, Solution::nth_ugly_number(n, a, b, c));
    }
}
