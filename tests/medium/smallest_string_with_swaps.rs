// 1202. Smallest String With Swaps
// https://leetcode.com/problems/smallest-string-with-swaps/

use std::collections::HashMap;

struct Solution;

impl Solution {
    pub fn smallest_string_with_swaps(s: String, pairs: Vec<Vec<i32>>) -> String {
        fn find(parent: &mut [usize], mut x: usize) -> usize {
            while parent[x] != x {
                parent[x] = parent[parent[x]];
                x = parent[x];
            }
            x
        }

        let n = s.len();
        let mut parent: Vec<usize> = (0..n).collect();
        let mut rank: Vec<u32> = vec![0; n];

        for p in &pairs {
            let a = find(&mut parent, p[0] as usize);
            let b = find(&mut parent, p[1] as usize);
            if a == b {
                continue;
            }
            match (rank[a], rank[b]) {
                (ra, rb) if ra > rb => parent[b] = a,
                (ra, rb) if ra < rb => parent[a] = b,
                _ => {
                    parent[a] = b;
                    rank[b] += 1;
                }
            }
        }

        let bytes = s.into_bytes();
        let mut groups: HashMap<usize, Vec<(usize, u8)>> = HashMap::new();
        for (i, c) in bytes.iter().enumerate() {
            let root = find(&mut parent, i);
            groups.entry(root).or_default().push((i, *c));
        }

        let mut result = vec![0u8; n];
        for group in groups.values_mut() {
            group.sort_unstable();
            let mut chars: Vec<u8> = group.iter().map(|&(_, c)| c).collect();
            chars.sort_unstable();
            for ((idx, _), c) in group.iter().zip(chars) {
                result[*idx] = c;
            }
        }

        String::from_utf8(result).unwrap()
    }
}

#[cfg(test)]
mod tests {
    use crate::medium::smallest_string_with_swaps::Solution;
    use crate::shared::vec2d::to_vec2d;

    #[test]
    fn test_smallest_string_with_swaps_1() {
        let s = "dcab".to_string();
        let pairs = to_vec2d([[0, 3], [1, 2]]);
        assert_eq!(
            "bacd".to_string(),
            Solution::smallest_string_with_swaps(s, pairs)
        )
    }

    #[test]
    fn test_smallest_string_with_swaps_2() {
        let s = "dcab".to_string();
        let pairs = to_vec2d([[0, 3], [1, 2], [0, 2]]);
        assert_eq!(
            "abcd".to_string(),
            Solution::smallest_string_with_swaps(s, pairs)
        )
    }

    #[test]
    fn test_smallest_string_with_swaps_3() {
        let s = "cba".to_string();
        let pairs = to_vec2d([[0, 1], [1, 2]]);
        assert_eq!(
            "abc".to_string(),
            Solution::smallest_string_with_swaps(s, pairs)
        )
    }
}
