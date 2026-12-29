// 0045. Jump Game II
// Problem definition: https://leetcode.com/problems/jump-game-ii/

pub struct Solution;

impl Solution {
    /// Single-pass greedy BFS-level scan.
    /// - Time Complexity: O(n)
    /// - Space Complexity: O(1)
    ///
    /// Treats each jump as a BFS frontier `[.., current_end]` and tracks the
    /// `farthest` index reachable from anywhere in the current frontier. Whenever
    /// the scan reaches `current_end`, increments `jumps`, advances the frontier
    /// to `farthest`, and exits early once the last index is covered.
    pub fn jump(nums: Vec<i32>) -> i32 {
        let last = nums.len().saturating_sub(1);
        let mut jumps = 0;
        let mut current_end = 0;
        let mut farthest = 0;

        for (i, &reach) in nums.iter().enumerate().take(last) {
            farthest = farthest.max(i + reach as usize);
            if i == current_end {
                jumps += 1;
                current_end = farthest;
                if current_end >= last {
                    break;
                }
            }
        }

        jumps
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(nums: &[i32], expected: i32) {
        assert_eq!(Solution::jump(nums.to_vec()), expected);
    }

    #[test]
    fn test_lc_cases() {
        check(&[2, 3, 1, 1, 4], 2);
        check(&[2, 3, 0, 1, 4], 2);
    }

    #[test]
    fn test_edge_cases() {
        check(&[5], 0);
        check(&[4, 0], 1);
        check(&[1, 1, 1, 1], 3);
        check(&[1, 2, 1, 1, 1], 3);
    }
}
