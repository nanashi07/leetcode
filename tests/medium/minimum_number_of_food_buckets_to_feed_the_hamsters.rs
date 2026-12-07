// 2086. Minimum Number of Food Buckets to Feed the Hamsters
// https://leetcode.com/problems/minimum-number-of-food-buckets-to-feed-the-hamsters/

struct Solution;

impl Solution {
    pub fn minimum_buckets(hamsters: String) -> i32 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use crate::medium::minimum_number_of_food_buckets_to_feed_the_hamsters::Solution;

    #[test]
    fn test_minimum_buckets_1() {
        let hamsters = "H..H".to_string();
        assert_eq!(2, Solution::minimum_buckets(hamsters));
    }

    #[test]
    fn test_minimum_buckets_2() {
        let hamsters = ".H.H.".to_string();
        assert_eq!(1, Solution::minimum_buckets(hamsters));
    }

    #[test]
    fn test_minimum_buckets_3() {
        let hamsters = ".HHH.".to_string();
        assert_eq!(-1, Solution::minimum_buckets(hamsters));
    }
}
