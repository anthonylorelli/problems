// 0033. Search in Rotated Sorted Array
// Problem definition: https://leetcode.com/problems/search-in-rotated-sorted-array/

pub struct Solution;

impl Solution {
    /// Single-pass binary search over half-open range `[left, right)`.
    /// - Time Complexity: O(log n)
    /// - Space Complexity: O(1)
    ///
    /// At every step, at least one of `[left..=mid]` or `[mid..right]` is strictly
    /// sorted. Determines which half is sorted, checks whether `target` lies within
    /// its bounds, and discards the other half without needing a separate pivot scan.
    pub fn search(nums: Vec<i32>, target: i32) -> i32 {
        let (mut left, mut right) = (0, nums.len());

        while left < right {
            let mid = left + (right - left) / 2;
            let mid_val = nums[mid];
            if mid_val == target {
                return mid as i32;
            }

            if nums[left] <= mid_val {
                if nums[left] <= target && target < mid_val {
                    right = mid;
                } else {
                    left = mid + 1;
                }
            } else if mid_val < target && target <= nums[right - 1] {
                left = mid + 1;
            } else {
                right = mid;
            }
        }

        -1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(nums: &[i32], target: i32, expected: i32) {
        assert_eq!(Solution::search(nums.to_vec(), target), expected);
    }

    #[test]
    fn test_lc_cases() {
        check(&[4, 5, 6, 7, 0, 1, 2], 0, 4);
        check(&[4, 5, 6, 7, 0, 1, 2], 3, -1);
        check(&[1], 0, -1);
    }

    #[test]
    fn test_edge_cases() {
        check(&[], 0, -1);
        check(&[1], 1, 0);
        check(&[1, 0], 0, 1);
        check(&[1, 0], 1, 0);
        check(&[1, 3], 0, -1);
        check(&[5, 1, 3], 5, 0);
        check(&[5, 1, 3], 3, 2);
    }
}
