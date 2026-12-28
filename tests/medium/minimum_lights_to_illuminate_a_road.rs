// 3964. Minimum Lights to Illuminate a Road
// https://leetcode.com/problems/minimum-lights-to-illuminate-a-road/

struct Solution;

impl Solution {
    pub fn min_lights(lights: Vec<i32>) -> i32 {
        todo!()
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
