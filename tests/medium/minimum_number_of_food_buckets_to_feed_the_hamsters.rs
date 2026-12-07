// 2086. Minimum Number of Food Buckets to Feed the Hamsters
// https://leetcode.com/problems/minimum-number-of-food-buckets-to-feed-the-hamsters/

struct Solution;

impl Solution {
    pub fn minimum_buckets(hamsters: String) -> i32 {
        let barn = hamsters.as_bytes();
        let n = barn.len();

        let mut buckets = 0;
        let mut last_bucket: Option<usize> = None;

        for i in 0..n {
            if barn[i] != b'H' {
                continue;
            }

            // Already fed by a bucket placed on the previous stall.
            if matches!(last_bucket, Some(pos) if pos + 1 == i) {
                continue;
            }

            // Prefer putting the bucket on the right so it can feed more hamsters.
            if i + 1 < n && barn[i + 1] == b'.' {
                last_bucket = Some(i + 1);
                buckets += 1;
            } else if i > 0 && barn[i - 1] == b'.' {
                last_bucket = Some(i - 1);
                buckets += 1;
            } else {
                return -1;
            }
        }

        buckets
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
