// 2053. Kth Distinct String in an Array
// https://leetcode.com/problems/kth-distinct-string-in-an-array/

use std::collections::HashMap;

struct Solution;

impl Solution {
    pub fn kth_distinct(arr: Vec<String>, k: i32) -> String {
        let mut counts: HashMap<&str, usize> = HashMap::with_capacity(arr.len());
        for s in &arr {
            *counts.entry(s.as_str()).or_insert(0) += 1;
        }

        arr.iter()
            .filter(|s| counts[s.as_str()] == 1)
            .nth((k - 1) as usize)
            .cloned()
            .unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use crate::{easy::kth_distinct_string_in_an_array::Solution, shared::vec2d::to_string_vec};

    #[test]
    fn test_kth_distinct_1() {
        let arr = to_string_vec(["d", "b", "c", "b", "c", "a"]);
        let k = 2;
        assert_eq!("a".to_string(), Solution::kth_distinct(arr, k));
    }

    #[test]
    fn test_kth_distinct_2() {
        let arr = to_string_vec(["aaa", "aa", "a"]);
        let k = 1;
        assert_eq!("aaa".to_string(), Solution::kth_distinct(arr, k));
    }

    #[test]
    fn test_kth_distinct_3() {
        let arr = to_string_vec(["a", "b", "a"]);
        let k = 3;
        assert_eq!("".to_string(), Solution::kth_distinct(arr, k));
    }
}
