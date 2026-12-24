// 0034. Find First and Last Position of Element in Sorted Array
// Problem definition: https://leetcode.com/problems/find-first-and-last-position-of-element-in-sorted-array/

pub struct Solution;

impl Solution {
    /// Two binary searches via `slice::partition_point` (mirrors lower/upper_bound in lc/0034.cpp).
    /// - Time Complexity: O(log n)
    /// - Space Complexity: O(1)
    ///
    /// Locates the first index where `nums[i] >= target`; if `target` is present,
    /// searches the remaining suffix `nums[start..]` for the first index where
    /// `nums[i] > target` to obtain the inclusive ending index.
    pub fn search_range(nums: Vec<i32>, target: i32) -> Vec<i32> {
        let start = nums.partition_point(|&x| x < target);
        if start == nums.len() || nums[start] != target {
            return vec![-1, -1];
        }

        let end = start + nums[start..].partition_point(|&x| x <= target) - 1;
        vec![start as i32, end as i32]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(nums: &[i32], target: i32, expected: [i32; 2]) {
        assert_eq!(Solution::search_range(nums.to_vec(), target), expected);
    }

    #[test]
    fn test_lc_cases() {
        check(&[5, 7, 7, 8, 8, 10], 8, [3, 4]);
        check(&[5, 7, 7, 8, 8, 10], 6, [-1, -1]);
        check(&[], 0, [-1, -1]);
    }

    #[test]
    fn test_local_and_edge_cases() {
        check(&[5, 7, 8, 10, 11, 12], 9, [-1, -1]);
        check(&[5, 7, 8, 9, 10, 11, 12], 9, [3, 3]);
        check(&[5, 7, 8, 9, 10, 11, 12], 12, [6, 6]);
        check(&[8], 8, [0, 0]);
        check(&[2, 2, 2, 2], 2, [0, 3]);
    }
}
