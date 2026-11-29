// 0016. 3Sum Closest
// Problem definition: https://leetcode.com/problems/3sum-closest/

use std::cmp::Ordering;

pub struct Solution;

impl Solution {
    /// Sort + two pointers with bound pruning.
    /// - Time Complexity: O(n^2)
    /// - Space Complexity: O(1) auxiliary (sorts in place)
    ///
    /// Sorts `nums`, fixes each distinct `nums[i]`, and sweeps `left`/`right`
    /// pointers inward to minimize `|sum - target|`. Skips duplicate values and
    /// prunes iterations when the smallest or largest achievable triplet for `i`
    /// already bounds `target`.
    pub fn three_sum_closest(nums: Vec<i32>, target: i32) -> i32 {
        let mut nums = nums;
        let n = nums.len();
        nums.sort_unstable();

        let mut closest = nums[0] + nums[1] + nums[2];

        for i in 0..n - 2 {
            if i > 0 && nums[i] == nums[i - 1] {
                continue;
            }

            let min_sum = nums[i] + nums[i + 1] + nums[i + 2];
            if min_sum >= target {
                if min_sum.abs_diff(target) < closest.abs_diff(target) {
                    closest = min_sum;
                }
                break;
            }

            let max_sum = nums[i] + nums[n - 2] + nums[n - 1];
            if max_sum <= target {
                if max_sum.abs_diff(target) < closest.abs_diff(target) {
                    closest = max_sum;
                }
                if max_sum == target {
                    return target;
                }
                continue;
            }

            let mut left = i + 1;
            let mut right = n - 1;
            while left < right {
                let sum = nums[i] + nums[left] + nums[right];
                if sum.abs_diff(target) < closest.abs_diff(target) {
                    closest = sum;
                }
                match sum.cmp(&target) {
                    Ordering::Equal => return target,
                    Ordering::Less => {
                        let val = nums[left];
                        while left < right && nums[left] == val {
                            left += 1;
                        }
                    }
                    Ordering::Greater => {
                        let val = nums[right];
                        while left < right && nums[right] == val {
                            right -= 1;
                        }
                    }
                }
            }
        }

        closest
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(nums: &[i32], target: i32, expected: i32) {
        assert_eq!(Solution::three_sum_closest(nums.to_vec(), target), expected);
    }

    #[test]
    fn test_lc_case_1() {
        check(&[-1, 2, 1, -4], 1, 2);
    }

    #[test]
    fn test_lc_case_2() {
        check(&[0, 0, 0], 1, 0);
    }

    #[test]
    fn test_lc_case_3() {
        check(&[1, 1, 1, 0], -100, 2);
    }

    #[test]
    fn test_exact_match() {
        check(&[4, 0, 5, -5, 3, 3, 0, -4, -5], -2, -2);
    }

    #[test]
    fn test_large_target() {
        check(&[-10, -5, 0, 5, 10], 100, 15);
    }
}
