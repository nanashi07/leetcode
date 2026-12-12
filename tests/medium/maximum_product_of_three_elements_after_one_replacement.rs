// 3732. Maximum Product of Three Elements After One Replacement
// https://leetcode.com/problems/maximum-product-of-three-elements-after-one-replacement/

struct Solution;

impl Solution {
    pub fn max_product(nums: Vec<i32>) -> i64 {
        const LIMIT: i64 = 100_000;
        let mut first: i64 = 0;
        let mut second: i64 = 0;
        for x in nums {
            let a = i64::from(x).abs();
            if a > first {
                second = first;
                first = a;
            } else if a > second {
                second = a;
            }
        }
        first * second * LIMIT
    }
}

#[cfg(test)]
mod tests {
    use crate::medium::maximum_product_of_three_elements_after_one_replacement::Solution;

    #[test]
    fn test_max_product_1() {
        let nums = [-5, 7, 0].to_vec();
        assert_eq!(3500000, Solution::max_product(nums));
    }

    #[test]
    fn test_max_product_2() {
        let nums = [-4, -2, -1, -3].to_vec();
        assert_eq!(1200000, Solution::max_product(nums));
    }

    #[test]
    fn test_max_product_3() {
        let nums = [0, 10, 0].to_vec();
        assert_eq!(0, Solution::max_product(nums));
    }
}
