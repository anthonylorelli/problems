// 0035. Search Insert Position
// Problem definition: https://leetcode.com/problems/search-insert-position/

pub struct Solution;

impl Solution {
    /// Binary search lower bound via `slice::partition_point` (mirrors lc/0035.cpp).
    /// - Time Complexity: O(log n)
    /// - Space Complexity: O(1)
    ///
    /// Returns the first index `i` such that `nums[i] >= target`, or `nums.len()`
    /// if all elements are strictly smaller than `target`.
    pub fn search_insert(nums: Vec<i32>, target: i32) -> i32 {
        nums.partition_point(|&x| x < target) as i32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(nums: &[i32], target: i32, expected: i32) {
        assert_eq!(Solution::search_insert(nums.to_vec(), target), expected);
    }

    #[test]
    fn test_lc_cases() {
        check(&[1, 3, 5, 6], 5, 2);
        check(&[1, 3, 5, 6], 2, 1);
        check(&[1, 3, 5, 6], 7, 4);
        check(&[1, 3, 5, 6], 0, 0);
    }

    #[test]
    fn test_local_and_edge_cases() {
        check(&[1, 3, 5, 6], 1, 0);
        check(&[1, 3, 5, 6], 3, 1);
        check(&[1, 3, 5, 6], 6, 3);
        check(&[], 5, 0);
    }
}
