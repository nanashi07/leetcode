// 3561. Resulting String After Adjacent Removals
// https://leetcode.com/problems/resulting-string-after-adjacent-removals/

struct Solution;

impl Solution {
    // Stack simulation: repeatedly deleting the leftmost removable pair is equivalent to
    // scanning left to right and cancelling each character against the current stack top,
    // because any pair still living inside the reduced prefix has a smaller index than a
    // pair formed with the incoming character.
    pub fn resulting_string(s: String) -> String {
        let mut stack: Vec<u8> = Vec::with_capacity(s.len());

        for c in s.into_bytes() {
            if let Some(&top) = stack.last() {
                // Adjacent letters in the alphabet, with 'a' and 'z' treated as neighbours.
                let diff = top.max(c) - top.min(c);
                if diff == 1 || diff == 25 {
                    stack.pop();
                    continue;
                }
            }
            stack.push(c);
        }

        String::from_utf8(stack).unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use crate::medium::resulting_string_after_adjacent_removals::Solution;

    #[test]
    fn test_resulting_string_1() {
        let s = "abc".to_string();
        assert_eq!("c".to_string(), Solution::resulting_string(s));
    }

    #[test]
    fn test_resulting_string_2() {
        let s = "adcb".to_string();
        assert_eq!("".to_string(), Solution::resulting_string(s));
    }

    #[test]
    fn test_resulting_string_3() {
        let s = "zadb".to_string();
        assert_eq!("db".to_string(), Solution::resulting_string(s));
    }
}
