// 3964. Minimum Lights to Illuminate a Road
// https://leetcode.com/problems/minimum-lights-to-illuminate-a-road/

struct Solution;

impl Solution {
    pub fn min_lights(lights: Vec<i32>) -> i32 {
        let n = lights.len();
        if n == 0 {
            return 0;
        }

        let mut illumination = vec![0_i32; n + 1];
        for (i, &value) in lights.iter().enumerate() {
            if value > 0 {
                let radius = value as usize;
                let left = i.saturating_sub(radius);
                let right = i.saturating_add(radius).min(n - 1);
                illumination[left] += 1;
                illumination[right + 1] -= 1;
            }
        }

        for i in 1..n {
            illumination[i] += illumination[i - 1];
        }

        let mut additional = 0;
        let mut i = 0;
        while i < n {
            if illumination[i] == 0 {
                additional += 1;
                i += 3;
            } else {
                i += 1;
            }
        }
        additional
    }
}

#[cfg(test)]
mod tests {
    use crate::medium::minimum_lights_to_illuminate_a_road::Solution;

    #[test]
    fn test_min_lights_1() {
        let lights = [0, 0, 0, 0].to_vec();
        assert_eq!(2, Solution::min_lights(lights));
    }

    #[test]
    fn test_min_lights_2() {
        let lights = [0, 0, 0, 2, 0].to_vec();
        assert_eq!(1, Solution::min_lights(lights));
    }
}
