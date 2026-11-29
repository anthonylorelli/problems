// 0027. Remove Element
// Problem definition: https://leetcode.com/problems/remove-element/

pub struct Solution;

impl Solution {
    /// Solution 1: Order-preserving in-place `Vec::retain` (mirrors lc/0027.cpp).
    /// - Time Complexity: O(n)
    /// - Space Complexity: O(1)
    pub fn remove_element(nums: &mut Vec<i32>, val: i32) -> i32 {
        nums.retain(|&x| x != val);
        nums.len() as i32
    }

    /// Solution 2: Swap-with-end two pointers (minimizes writes when `val` is rare).
    /// - Time Complexity: O(n)
    /// - Space Complexity: O(1)
    ///
    /// Replaces each occurrence of `val` with the last active element and shrinks
    /// the active range, avoiding shifting subsequent elements when order is ignored.
    pub fn remove_element_swap(nums: &mut Vec<i32>, val: i32) -> i32 {
        let mut i = 0;
        let mut n = nums.len();
        while i < n {
            if nums[i] == val {
                n -= 1;
                nums[i] = nums[n];
            } else {
                i += 1;
            }
        }
        n as i32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(input: &[i32], val: i32, expected: &[i32]) {
        let mut v1 = input.to_vec();
        let k1 = Solution::remove_element(&mut v1, val) as usize;
        assert_eq!(k1, expected.len());
        assert_eq!(&v1[..k1], expected);

        let mut v2 = input.to_vec();
        let k2 = Solution::remove_element_swap(&mut v2, val) as usize;
        assert_eq!(k2, expected.len());
        let mut actual_sorted = v2[..k2].to_vec();
        let mut expected_sorted = expected.to_vec();
        actual_sorted.sort_unstable();
        expected_sorted.sort_unstable();
        assert_eq!(actual_sorted, expected_sorted);
    }

    #[test]
    fn test_lc_case_1() {
        check(&[3, 2, 2, 3], 3, &[2, 2]);
    }

    #[test]
    fn test_lc_case_2() {
        check(&[0, 1, 2, 2, 3, 0, 4, 2], 2, &[0, 1, 3, 0, 4]);
    }

    #[test]
    fn test_edge_cases() {
        check(&[], 1, &[]);
        check(&[1, 1, 1], 1, &[]);
        check(&[1, 2, 3], 4, &[1, 2, 3]);
    }
}
