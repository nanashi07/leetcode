// 2301. Match Substring After Replacement
// https://leetcode.com/problems/match-substring-after-replacement/

use std::collections::HashMap;

struct Solution;

impl Solution {
    /// Shift-And (bitap) substring search where every pattern position is a character
    /// class: `sub[j]` matches text char `c` when `c == sub[j]`, or `sub[j] -> c` is one of
    /// the given replacements. Replacements are single-step, so no transitive closure.
    ///
    /// Time: O(n * ceil(m / 64)), Space: O(k * m / 64) where k = distinct characters that
    /// appear in `sub` or as a replacement target (<= alphabet size).
    pub fn match_replacement(s: String, sub: String, mappings: Vec<Vec<char>>) -> bool {
        let m = sub.chars().count();
        if m == 0 {
            return true;
        }

        // replacements[src] = characters src may turn into (at most one replacement).
        let mut replacements: HashMap<char, Vec<char>> = HashMap::new();
        for mapping in &mappings {
            if let [src, dst] = mapping.as_slice() {
                replacements.entry(*src).or_default().push(*dst);
            }
        }

        // mask[c] bit j is set when pattern position j can produce character c.
        let words = m.div_ceil(64);
        let mut masks: HashMap<char, Vec<u64>> = HashMap::new();
        for (j, src) in sub.chars().enumerate() {
            Self::set_bit(masks.entry(src).or_insert_with(|| vec![0; words]), j);
            if let Some(dsts) = replacements.get(&src) {
                for &dst in dsts {
                    Self::set_bit(masks.entry(dst).or_insert_with(|| vec![0; words]), j);
                }
            }
        }

        // state bit j is set when sub[..=j] matches the text prefix ending here.
        let mut state = vec![0u64; words];
        let hit_word = (m - 1) >> 6;
        let hit_mask = 1u64 << ((m - 1) & 63);
        for c in s.chars() {
            if let Some(allowed) = masks.get(&c) {
                // Shift the state left by one (bit 0 seeded with 1), then intersect.
                let mut carry = 1u64;
                for (slot, &mask) in state.iter_mut().zip(allowed) {
                    let prev = *slot;
                    *slot = ((prev << 1) | carry) & mask;
                    carry = prev >> 63;
                }
            } else {
                // No pattern position accepts this character: nothing can extend.
                state.fill(0);
            }
            if state[hit_word] & hit_mask != 0 {
                return true;
            }
        }

        false
    }

    fn set_bit(bits: &mut [u64], index: usize) {
        bits[index >> 6] |= 1u64 << (index & 63);
    }
}

#[cfg(test)]
mod tests {
    use crate::{hard::match_substring_after_replacement::Solution, shared::vec2d::to_char_vec2d};

    #[test]
    fn test_match_replacement_1() {
        let s = "fool3e7bar".to_string();
        let sub = "leet".to_string();
        let mappings = to_char_vec2d([["e", "3"], ["t", "7"], ["t", "8"]]);
        assert!(Solution::match_replacement(s, sub, mappings));
    }

    #[test]
    fn test_match_replacement_2() {
        let s = "fooleetbar".to_string();
        let sub = "f00l".to_string();
        let mappings = to_char_vec2d([["o", "0"]]);
        assert!(!Solution::match_replacement(s, sub, mappings));
    }

    #[test]
    fn test_match_replacement_3() {
        let s = "Fool33tbaR".to_string();
        let sub = "leetd".to_string();
        let mappings = to_char_vec2d([["e", "3"], ["t", "7"], ["t", "8"], ["d", "b"], ["p", "b"]]);
        assert!(Solution::match_replacement(s, sub, mappings));
    }
}
