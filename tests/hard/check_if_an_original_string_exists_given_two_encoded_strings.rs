// 2060. Check if an Original String Exists Given Two Encoded Strings
// https://leetcode.com/problems/check-if-an-original-string-exists-given-two-encoded-strings/

use std::cmp::Ordering;
use std::collections::HashMap;

// Signed arbitrary-precision integer used for the decoded-length difference.
// `(sign, magnitude)` where magnitude is little-endian base-10 digits with no
// trailing zeros; zero is represented as `(0, vec![])`.
// (A type alias cannot live inside an `impl`, so this stays at module level.)
type Diff = (i8, Vec<u8>);

struct Solution;

impl Solution {
    pub fn possibly_equals(s1: String, s2: String) -> bool {
        let s1 = s1.as_bytes();
        let s2 = s2.as_bytes();
        let mut memo = HashMap::new();
        Self::dfs(s1, s2, 0, 0, &Self::diff_zero(), &mut memo)
    }

    fn diff_zero() -> Diff {
        (0, Vec::new())
    }

    fn diff_one() -> Diff {
        (1, vec![1])
    }

    fn neg_diff(diff: &Diff) -> Diff {
        if diff.0 == 0 {
            Self::diff_zero()
        } else {
            (-diff.0, diff.1.clone())
        }
    }

    fn cmp_mag(a: &[u8], b: &[u8]) -> Ordering {
        if a.len() != b.len() {
            return a.len().cmp(&b.len());
        }
        for idx in (0..a.len()).rev() {
            if a[idx] != b[idx] {
                return a[idx].cmp(&b[idx]);
            }
        }
        Ordering::Equal
    }

    fn add_mag(a: &[u8], b: &[u8]) -> Vec<u8> {
        let mut result = Vec::with_capacity(a.len().max(b.len()) + 1);
        let mut carry = 0u8;
        for idx in 0..a.len().max(b.len()) {
            let sum = carry + a.get(idx).copied().unwrap_or(0) + b.get(idx).copied().unwrap_or(0);
            result.push(sum % 10);
            carry = sum / 10;
        }
        if carry > 0 {
            result.push(carry);
        }
        result
    }

    // Requires `a >= b` in magnitude.
    fn sub_mag(a: &[u8], b: &[u8]) -> Vec<u8> {
        let mut result = Vec::with_capacity(a.len());
        let mut borrow = 0i16;
        for (idx, &digit_a) in a.iter().enumerate() {
            let mut digit = digit_a as i16 - borrow - b.get(idx).copied().unwrap_or(0) as i16;
            if digit < 0 {
                digit += 10;
                borrow = 1;
            } else {
                borrow = 0;
            }
            result.push(digit as u8);
        }
        while result.last() == Some(&0) {
            result.pop();
        }
        result
    }

    fn add_diff(a: &Diff, b: &Diff) -> Diff {
        if a.0 == 0 {
            return b.clone();
        }
        if b.0 == 0 {
            return a.clone();
        }
        if a.0 == b.0 {
            return (a.0, Self::add_mag(&a.1, &b.1));
        }
        match Self::cmp_mag(&a.1, &b.1) {
            Ordering::Equal => Self::diff_zero(),
            Ordering::Greater => (a.0, Self::sub_mag(&a.1, &b.1)),
            Ordering::Less => (b.0, Self::sub_mag(&b.1, &a.1)),
        }
    }

    fn diff_from_ascii(digits: &[u8]) -> Diff {
        let mut magnitude = Vec::with_capacity(digits.len());
        for &digit in digits.iter().rev() {
            magnitude.push(digit - b'0');
        }
        (1, magnitude)
    }

    // All ways to parse a number starting at `pos`: every prefix of the digit run,
    // rejecting a leading zero (a length is at least 1 and has no leading zeros).
    fn parse_numbers(bytes: &[u8], pos: usize) -> Vec<(usize, Diff)> {
        if pos >= bytes.len() || !bytes[pos].is_ascii_digit() || bytes[pos] == b'0' {
            return Vec::new();
        }
        let mut result = Vec::new();
        let mut end = pos;
        while end < bytes.len() && bytes[end].is_ascii_digit() {
            end += 1;
            result.push((end, Self::diff_from_ascii(&bytes[pos..end])));
        }
        result
    }

    // Upper bound on the decoded length of `bytes[pos..]`: each letter counts as 1
    // and each digit run counts as one whole number (splitting a run only lowers
    // its total). Used to prune a difference the behind side can never catch up.
    fn max_suffix_len(bytes: &[u8], pos: usize) -> Diff {
        let mut total = Self::diff_zero();
        let mut idx = pos;
        while idx < bytes.len() {
            if bytes[idx].is_ascii_digit() {
                let start = idx;
                while idx < bytes.len() && bytes[idx].is_ascii_digit() {
                    idx += 1;
                }
                if bytes[start] != b'0' {
                    total = Self::add_diff(&total, &Self::diff_from_ascii(&bytes[start..idx]));
                }
            } else {
                total = Self::add_diff(&total, &Self::diff_one());
                idx += 1;
            }
        }
        total
    }

    fn dfs(
        s1: &[u8],
        s2: &[u8],
        i: usize,
        j: usize,
        diff: &Diff,
        memo: &mut HashMap<(usize, usize, i8, Vec<u8>), bool>,
    ) -> bool {
        let key = (i, j, diff.0, diff.1.clone());
        if let Some(&cached) = memo.get(&key) {
            return cached;
        }
        let result = Self::dfs_inner(s1, s2, i, j, diff, memo);
        memo.insert(key, result);
        result
    }

    fn dfs_inner(
        s1: &[u8],
        s2: &[u8],
        i: usize,
        j: usize,
        diff: &Diff,
        memo: &mut HashMap<(usize, usize, i8, Vec<u8>), bool>,
    ) -> bool {
        if i == s1.len() && j == s2.len() {
            return diff.0 == 0;
        }
        match diff.0 {
            0 => {
                if i == s1.len() || j == s2.len() {
                    return false;
                }
                match (s1[i].is_ascii_digit(), s2[j].is_ascii_digit()) {
                    (false, false) => {
                        s1[i] == s2[j] && Self::dfs(s1, s2, i + 1, j + 1, &Self::diff_zero(), memo)
                    }
                    (true, false) => Self::parse_numbers(s1, i).iter().any(|&(end, ref value)| {
                        let new_diff = Self::add_diff(value, &Self::neg_diff(&Self::diff_one()));
                        Self::dfs(s1, s2, end, j + 1, &new_diff, memo)
                    }),
                    (false, true) => Self::parse_numbers(s2, j).iter().any(|&(end, ref value)| {
                        let new_diff = Self::add_diff(&Self::diff_one(), &Self::neg_diff(value));
                        Self::dfs(s1, s2, i + 1, end, &new_diff, memo)
                    }),
                    (true, true) => Self::parse_numbers(s1, i)
                        .iter()
                        .any(|&(end1, ref value1)| {
                            Self::parse_numbers(s2, j)
                                .iter()
                                .any(|&(end2, ref value2)| {
                                    let new_diff = Self::add_diff(value1, &Self::neg_diff(value2));
                                    Self::dfs(s1, s2, end1, end2, &new_diff, memo)
                                })
                        }),
                }
            }
            // `s1` is ahead by `diff` wildcard characters from a numeric token;
            // only advance the behind side (`s2`).
            1 => {
                if j == s2.len()
                    || Self::cmp_mag(&diff.1, &Self::max_suffix_len(s2, j).1) == Ordering::Greater
                {
                    return false;
                }
                if s2[j].is_ascii_digit() {
                    Self::parse_numbers(s2, j).iter().any(|&(end, ref value)| {
                        let new_diff = Self::add_diff(diff, &Self::neg_diff(value));
                        Self::dfs(s1, s2, i, end, &new_diff, memo)
                    })
                } else {
                    let new_diff = Self::add_diff(diff, &Self::neg_diff(&Self::diff_one()));
                    Self::dfs(s1, s2, i, j + 1, &new_diff, memo)
                }
            }
            // Symmetric: `s2` is ahead; only advance `s1`.
            _ => {
                if i == s1.len()
                    || Self::cmp_mag(&diff.1, &Self::max_suffix_len(s1, i).1) == Ordering::Greater
                {
                    return false;
                }
                if s1[i].is_ascii_digit() {
                    Self::parse_numbers(s1, i).iter().any(|&(end, ref value)| {
                        let new_diff = Self::add_diff(diff, value);
                        Self::dfs(s1, s2, end, j, &new_diff, memo)
                    })
                } else {
                    let new_diff = Self::add_diff(diff, &Self::diff_one());
                    Self::dfs(s1, s2, i + 1, j, &new_diff, memo)
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::hard::check_if_an_original_string_exists_given_two_encoded_strings::Solution;

    #[test]
    fn test_possibly_equals_1() {
        let s1 = "internationalization".to_string();
        let s2 = "i18n".to_string();
        assert!(Solution::possibly_equals(s1, s2));
    }

    #[test]
    fn test_possibly_equals_2() {
        let s1 = "l123e".to_string();
        let s2 = "44".to_string();
        assert!(Solution::possibly_equals(s1, s2));
    }

    #[test]
    fn test_possibly_equals_3() {
        let s1 = "a5b".to_string();
        let s2 = "c5b".to_string();
        assert!(!Solution::possibly_equals(s1, s2));
    }
}
