// 3500. Minimum Cost to Divide Array Into Subarrays
// https://leetcode.com/problems/minimum-cost-to-divide-array-into-subarrays/

struct Solution;

impl Solution {
    pub fn minimum_cost(nums: Vec<i32>, cost: Vec<i32>, k: i32) -> i64 {
        let n = nums.len();

        // pref[i] = sum of nums[0..=i]; q[j] = sum of cost[0..j-1], with q[0] = 0.
        let mut pref = Vec::with_capacity(n);
        let mut acc = 0_i64;
        for &x in &nums {
            acc += i64::from(x);
            pref.push(acc);
        }
        let mut q = vec![0_i64; n + 1];
        for (j, &c) in cost.iter().enumerate() {
            q[j + 1] = q[j] + i64::from(c);
        }

        // dp[t][j] = minimum total cost of dividing nums[0..j] into exactly t subarrays:
        //   dp[t][j] = min_{i < j} dp[t-1][i] + (pref[j-1] + k*t) * (q[j] - q[i])
        // For a fixed layer t, every cut position i defines the line
        //   y(x) = (-q[i]) * x + dp[t-1][i],  queried at x = pref[j-1] + k*t.
        // Slopes are added in strictly decreasing order and queries arrive in
        // strictly increasing order, so a monotone convex hull trick solves each layer.
        const INF: i64 = i64::MAX / 4;
        let k = i64::from(k);
        let mut prev = vec![INF; n + 1];
        prev[0] = 0; // dp[0][0]
        let mut ans = INF;

        for t in 1..=n {
            let kt = k * (t as i64);
            let mut cur = vec![INF; n + 1];
            let mut hm: Vec<i64> = Vec::with_capacity(n); // hull slopes
            let mut hb: Vec<i64> = Vec::with_capacity(n); // hull intercepts

            for j in t..=n {
                // Add the line for cut position i = j - 1, if reachable.
                let b = prev[j - 1];
                if b < INF {
                    let m = -q[j - 1];
                    // Pop trailing lines made obsolete by the new one: with
                    // decreasing slopes m0 > m1 > m, line (m1, b1) is useless
                    // iff its crossover with the new line happens no later than
                    // its crossover with (m0, b0).
                    while hm.len() >= 2 {
                        let l = hm.len();
                        let (m0, b0) = (hm[l - 2], hb[l - 2]);
                        let (m1, b1) = (hm[l - 1], hb[l - 1]);
                        if (b - b1) * (m0 - m1) <= (b1 - b0) * (m1 - m) {
                            hm.pop();
                            hb.pop();
                        } else {
                            break;
                        }
                    }
                    hm.push(m);
                    hb.push(b);
                }

                // Query the hull at x = pref[j-1] + k*t (binary search: the
                // values along a valid hull are unimodal in the line index).
                let x = pref[j - 1] + kt;
                if !hm.is_empty() {
                    let mut lo = 0_usize;
                    let mut hi = hm.len() - 1;
                    while lo < hi {
                        let mid = (lo + hi) / 2;
                        if hm[mid] * x + hb[mid] > hm[mid + 1] * x + hb[mid + 1] {
                            lo = mid + 1;
                        } else {
                            hi = mid;
                        }
                    }
                    cur[j] = q[j] * x + (hm[lo] * x + hb[lo]);
                }
            }

            ans = ans.min(cur[n]);
            prev = cur;
        }

        ans
    }
}

#[cfg(test)]
mod tests {
    use crate::hard::minimum_cost_to_divide_array_into_subarrays::Solution;

    #[test]
    fn test_minimum_cost_1() {
        let nums = [3, 1, 4].to_vec();
        let cost = [4, 6, 6].to_vec();
        let k = 1;
        assert_eq!(110, Solution::minimum_cost(nums, cost, k));
    }

    #[test]
    fn test_minimum_cost_2() {
        let nums = [4, 8, 5, 1, 14, 2, 2, 12, 1].to_vec();
        let cost = [7, 2, 8, 4, 2, 2, 1, 1, 2].to_vec();
        let k = 7;
        assert_eq!(985, Solution::minimum_cost(nums, cost, k));
    }
}
