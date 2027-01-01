// 278. First Bad Version
// https://leetcode.com/problems/first-bad-version/

struct Solution;

// The API isBadVersion is defined for you.
// isBadVersion(version:i32)-> bool;
// to call it use self.isBadVersion(version)

impl Solution {
    pub fn first_bad_version(&self, n: i32) -> i32 {
        #[cfg(test)]
        use crate::easy::first_bad_version::tests::BadVersionApi;

        let mut left = 1;
        let mut right = n;
        while left < right {
            let mid = left + (right - left) / 2;
            if self.isBadVersion(mid) {
                right = mid;
            } else {
                left = mid + 1;
            }
        }
        left
    }
}

#[cfg(test)]
mod tests {
    use crate::easy::first_bad_version::Solution;

    /// Version at which the local stand-in API starts reporting bad versions.
    const FIRST_BAD_VERSION: i32 = 4;

    /// Local stand-in for the platform-injected `isBadVersion` API. On the
    /// judge, `Solution` carries an inherent `isBadVersion` method that
    /// shadows this trait; locally this trait supplies the method.
    pub trait BadVersionApi {
        fn isBadVersion(&self, version: i32) -> bool;
    }

    impl BadVersionApi for Solution {
        fn isBadVersion(&self, version: i32) -> bool {
            version >= FIRST_BAD_VERSION
        }
    }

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
