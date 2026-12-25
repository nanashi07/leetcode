// 672. Bulb Switcher II
// https://leetcode.com/problems/bulb-switcher-ii/

struct Solution;

impl Solution {
    pub fn flip_lights(n: i32, presses: i32) -> i32 {
        if n <= 0 || presses <= 0 {
            return 1;
        }

        // Every button's toggle pattern repeats every four bulbs.
        let bulb_count = n.min(4) as usize;
        let presses = presses as u32;
        let mut reachable = [false; 16];

        // Only the parity of each button's press count matters. A subset using
        // `used` presses is reachable exactly when the remaining presses can be
        // spent on pairs of presses of the same button.
        for buttons in 0..16u32 {
            let used = buttons.count_ones();
            if used > presses || !(presses - used).is_multiple_of(2) {
                continue;
            }

            let mut state = 0u8;
            for bulb in 0..bulb_count {
                let position = bulb + 1;
                let mut flipped = buttons & 0b0001 != 0;

                if position % 2 == 0 {
                    flipped ^= buttons & 0b0010 != 0;
                } else {
                    flipped ^= buttons & 0b0100 != 0;
                }
                if position % 4 == 1 {
                    flipped ^= buttons & 0b1000 != 0;
                }

                if flipped {
                    state |= 1 << bulb;
                }
            }
            reachable[state as usize] = true;
        }

        reachable
            .iter()
            .filter(|&&is_reachable| is_reachable)
            .count() as i32
    }
}

#[cfg(test)]
mod tests {
    use crate::medium::bulb_switcher_ii::Solution;

    #[test]
    fn test_flip_lights_1() {
        let n = 1;
        let presses = 1;
        assert_eq!(2, Solution::flip_lights(n, presses));
    }

    #[test]
    fn test_flip_lights_2() {
        let n = 2;
        let presses = 1;
        assert_eq!(3, Solution::flip_lights(n, presses));
    }

    #[test]
    fn test_flip_lights_3() {
        let n = 3;
        let presses = 1;
        assert_eq!(4, Solution::flip_lights(n, presses));
    }
}
