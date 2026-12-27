// 3894. Traffic Signal Color
// https://leetcode.com/problems/traffic-signal-color/

struct Solution;

impl Solution {
    pub fn traffic_signal(timer: i32) -> String {
        match timer {
            0 => "Green",
            30 => "Orange",
            31..=90 => "Red",
            _ => "Invalid",
        }
        .to_string()
    }
}

#[cfg(test)]
mod tests {
    use crate::easy::traffic_signal_color::Solution;

    #[test]
    fn test_traffic_signal_1() {
        let timer = 60;
        assert_eq!("Red".to_string(), Solution::traffic_signal(timer));
    }

    #[test]
    fn test_traffic_signal_2() {
        let timer = 5;
        assert_eq!("Invalid".to_string(), Solution::traffic_signal(timer));
    }
}
