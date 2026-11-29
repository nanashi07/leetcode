// 2076. Process Restricted Friend Requests
// https://leetcode.com/problems/process-restricted-friend-requests/

struct Solution;

impl Solution {
    pub fn friend_requests(
        n: i32,
        restrictions: Vec<Vec<i32>>,
        requests: Vec<Vec<i32>>,
    ) -> Vec<bool> {
        let mut parent: Vec<usize> = (0..n as usize).collect();

        fn find(parent: &mut [usize], mut x: usize) -> usize {
            while parent[x] != x {
                parent[x] = parent[parent[x]];
                x = parent[x];
            }
            x
        }

        let mut allowed = Vec::with_capacity(requests.len());
        for req in &requests {
            let a = find(&mut parent, req[0] as usize);
            let b = find(&mut parent, req[1] as usize);
            if a == b {
                allowed.push(false);
                continue;
            }
            let blocked = restrictions.iter().any(|r| {
                let x = find(&mut parent, r[0] as usize);
                let y = find(&mut parent, r[1] as usize);
                (x == a && y == b) || (x == b && y == a)
            });
            if blocked {
                allowed.push(false);
            } else {
                parent[b] = a;
                allowed.push(true);
            }
        }
        allowed
    }
}

#[cfg(test)]
mod tests {
    use crate::hard::process_restricted_friend_requests::Solution;
    use crate::shared::vec2d::to_vec2d;

    #[test]
    fn test_friend_requests_1() {
        let n: i32 = 3;
        let restrictions = to_vec2d([[0, 1]]);
        let requests = to_vec2d([[0, 2], [2, 1]]);
        assert_eq!(
            [true, false].to_vec(),
            Solution::friend_requests(n, restrictions, requests)
        );
    }

    #[test]
    fn test_friend_requests_2() {
        let n: i32 = 3;
        let restrictions = to_vec2d([[0, 1]]);
        let requests = to_vec2d([[1, 2], [0, 2]]);
        assert_eq!(
            [true, false].to_vec(),
            Solution::friend_requests(n, restrictions, requests)
        );
    }

    #[test]
    fn test_friend_requests_3() {
        let n: i32 = 5;
        let restrictions = to_vec2d([[0, 1], [1, 2], [2, 3]]);
        let requests = to_vec2d([[0, 4], [1, 2], [3, 1], [3, 4]]);
        assert_eq!(
            [true, false, true, false].to_vec(),
            Solution::friend_requests(n, restrictions, requests)
        );
    }

    #[test]
    fn test_friend_requests_4() {
        let n: i32 = 7;
        let restrictions = to_vec2d([[0, 6], [6, 2]]);
        let requests = to_vec2d([[0, 2], [2, 3], [0, 2], [6, 4], [6, 4]]);
        assert_eq!(
            [true, true, true, true, true].to_vec(),
            Solution::friend_requests(n, restrictions, requests)
        );
    }
}
