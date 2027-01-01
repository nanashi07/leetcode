// 278. First Bad Version
// https://leetcode.com/problems/first-bad-version/

struct Solution;

// The API isBadVersion is defined for you.
// isBadVersion(version:i32)-> bool;
// to call it use self.isBadVersion(version)

/// Version at which the bad-version sequence begins for the local stand-in API.
const FIRST_BAD_VERSION: i32 = 4;

impl Solution {
    pub fn first_bad_version(&self, n: i32) -> i32 {
        let mut left = 1;
        let mut right = n;
        while left < right {
            let mid = left + (right - left) / 2;
            if self.is_bad_version(mid) {
                right = mid;
            } else {
                left = mid + 1;
            }
        }
        left
    }

    /// Local stand-in for the platform-provided `isBadVersion` API:
    /// every version from `FIRST_BAD_VERSION` onward is bad.
    fn is_bad_version(&self, version: i32) -> bool {
        version >= FIRST_BAD_VERSION
    }
}

#[cfg(test)]
mod tests {
    use crate::easy::first_bad_version::Solution;

    #[test]
    fn finds_first_bad_version() {
        let solution = Solution;
        assert_eq!(solution.first_bad_version(5), 4);
    }

    #[test]
    fn first_version_is_bad() {
        let solution = Solution;
        assert_eq!(solution.first_bad_version(1), 1);
    }

    #[test]
    fn large_n() {
        let solution = Solution;
        assert_eq!(solution.first_bad_version(2_126_753_390), 4);
    }
}
