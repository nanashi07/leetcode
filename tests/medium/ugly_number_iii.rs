// 1201. Ugly Number III
// https://leetcode.com/problems/ugly-number-iii/

struct Solution;

impl Solution {
    pub fn nth_ugly_number(n: i32, a: i32, b: i32, c: i32) -> i32 {
        let (a, b, c) = (a as u64, b as u64, c as u64);
        let ab = Self::lcm(a, b);
        let ac = Self::lcm(a, c);
        let bc = Self::lcm(b, c);
        let abc = Self::lcm(ab, c);

        // Count how many numbers in 1..=x are divisible by a, b or c.
        let count = |x: u64| -> u64 { x / a + x / b + x / c - x / ab - x / ac - x / bc + x / abc };

        let n = n as u64;
        // The nth ugly number never exceeds 2 * 10^9.
        let (mut lo, mut hi) = (1_u64, 2_000_000_000_u64);
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            if count(mid) >= n {
                hi = mid;
            } else {
                lo = mid + 1;
            }
        }

        lo as i32
    }

    fn gcd(x: u64, y: u64) -> u64 {
        let (mut x, mut y) = (x, y);
        while y != 0 {
            (x, y) = (y, x % y);
        }
        x
    }

    fn lcm(x: u64, y: u64) -> u64 {
        x / Self::gcd(x, y) * y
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
