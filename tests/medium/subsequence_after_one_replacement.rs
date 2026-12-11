// 3983. Subsequence After One Replacement
// https://leetcode.com/problems/subsequence-after-one-replacement/

struct Solution;

impl Solution {
    pub fn can_make_subsequence(s: String, t: String) -> bool {
        const IMPOSSIBLE: usize = usize::MAX;

        let s = s.as_bytes();
        let t = t.as_bytes();
        let (n, m) = (s.len(), t.len());
        if n > m {
            return false;
        }

        // Ascending positions of every letter inside `t`.
        let mut pos: [Vec<u32>; 26] = Default::default();
        for (j, &c) in t.iter().enumerate() {
            pos[(c - b'a') as usize].push(j as u32);
        }

        // `f[i]`: one past the end of `t` after greedily matching `s[..i]` from the left.
        let mut f = vec![IMPOSSIBLE; n + 1];
        f[0] = 0;
        for i in 0..n {
            if f[i] == IMPOSSIBLE {
                break;
            }
            let list = &pos[(s[i] - b'a') as usize];
            let idx = list.partition_point(|&p| (p as usize) < f[i]);
            f[i + 1] = list.get(idx).map_or(IMPOSSIBLE, |&p| p as usize + 1);
        }

        // `g[i]`: start of the window matching `s[i..]` greedily from the right.
        let mut g = vec![IMPOSSIBLE; n + 1];
        g[n] = m;
        for i in (0..n).rev() {
            if g[i + 1] == IMPOSSIBLE {
                break;
            }
            let list = &pos[(s[i] - b'a') as usize];
            let cnt = list.partition_point(|&p| (p as usize) < g[i + 1]);
            g[i] = list
                .get(cnt.wrapping_sub(1))
                .map_or(IMPOSSIBLE, |&p| p as usize);
        }

        // No replacement needed.
        if f[n] != IMPOSSIBLE {
            return true;
        }

        // Replace `s[k]` with any letter matched at some index in `[f[k], g[k + 1])`.
        (0..n).any(|k| f[k] != IMPOSSIBLE && g[k + 1] != IMPOSSIBLE && f[k] < g[k + 1])
    }
}

#[cfg(test)]
mod tests {
    use crate::medium::subsequence_after_one_replacement::Solution;

    #[test]
    fn test_can_make_subsequence_1() {
        let s = "cat".to_string();
        let t = "chat".to_string();
        assert!(Solution::can_make_subsequence(s, t));
    }

    #[test]
    fn test_can_make_subsequence_2() {
        let s = "plane".to_string();
        let t = "apple".to_string();
        assert!(!Solution::can_make_subsequence(s, t));
    }
}
