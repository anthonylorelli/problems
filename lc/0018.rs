// 0018. 4Sum
// Problem definition: https://leetcode.com/problems/4sum/

use std::cmp::Ordering;

pub struct Solution;

impl Solution {
    /// Sort + two nested loops + two pointers with `i64` arithmetic and bound pruning.
    /// - Time Complexity: O(n^3)
    /// - Space Complexity: O(1) auxiliary (excluding output), sorts in place
    ///
    /// Sorts `nums`, fixes distinct pairs `(nums[i], nums[j])`, and runs a two-pointer
    /// sweep over the remaining suffix. Uses `i64` for intermediate sums to avoid
    /// 32-bit signed overflow when values are near `±10^9`, and prunes branches whose
    /// minimum or maximum achievable sum cannot reach `target`.
    pub fn four_sum(nums: Vec<i32>, target: i32) -> Vec<Vec<i32>> {
        let mut nums = nums;
        let mut result = Vec::new();
        let n = nums.len();
        if n < 4 {
            return result;
        }

        nums.sort_unstable();
        let target = target as i64;

        for i in 0..n - 3 {
            if i > 0 && nums[i] == nums[i - 1] {
                continue;
            }

            let min_i =
                nums[i] as i64 + nums[i + 1] as i64 + nums[i + 2] as i64 + nums[i + 3] as i64;
            if min_i > target {
                break;
            }
            let max_i =
                nums[i] as i64 + nums[n - 3] as i64 + nums[n - 2] as i64 + nums[n - 1] as i64;
            if max_i < target {
                continue;
            }

            for j in i + 1..n - 2 {
                if j > i + 1 && nums[j] == nums[j - 1] {
                    continue;
                }

                let min_j =
                    nums[i] as i64 + nums[j] as i64 + nums[j + 1] as i64 + nums[j + 2] as i64;
                if min_j > target {
                    break;
                }
                let max_j =
                    nums[i] as i64 + nums[j] as i64 + nums[n - 2] as i64 + nums[n - 1] as i64;
                if max_j < target {
                    continue;
                }

                let mut left = j + 1;
                let mut right = n - 1;
                while left < right {
                    let sum =
                        nums[i] as i64 + nums[j] as i64 + nums[left] as i64 + nums[right] as i64;
                    match sum.cmp(&target) {
                        Ordering::Less => left += 1,
                        Ordering::Greater => right -= 1,
                        Ordering::Equal => {
                            result.push(vec![nums[i], nums[j], nums[left], nums[right]]);
                            let (last_l, last_r) = (nums[left], nums[right]);
                            while left < right && nums[left] == last_l {
                                left += 1;
                            }
                            while left < right && nums[right] == last_r {
                                right -= 1;
                            }
                        }
                    }
                }
            }
        }

        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(nums: &[i32], target: i32, expected: &[[i32; 4]]) {
        let expected: Vec<Vec<i32>> = expected.iter().map(|q| q.to_vec()).collect();
        assert_eq!(Solution::four_sum(nums.to_vec(), target), expected);
    }

    #[test]
    fn test_lc_case_1() {
        check(
            &[1, 0, -1, 0, -2, 2],
            0,
            &[[-2, -1, 1, 2], [-2, 0, 0, 2], [-1, 0, 0, 1]],
        );
    }

    #[test]
    fn test_lc_case_2() {
        check(&[2, 2, 2, 2, 2], 8, &[[2, 2, 2, 2]]);
    }

    #[test]
    fn test_too_short() {
        check(&[1, 2, 3], 6, &[]);
    }

    #[test]
    fn test_overflow_guard() {
        check(
            &[1_000_000_000, 1_000_000_000, 1_000_000_000, 1_000_000_000],
            -294_967_296,
            &[],
        );
    }
}
