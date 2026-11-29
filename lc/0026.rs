// 0026. Remove Duplicates from Sorted Array
// Problem definition: https://leetcode.com/problems/remove-duplicates-from-sorted-array/

pub struct Solution;

impl Solution {
    /// Solution 1: Two-pointer in-place compaction.
    /// - Time Complexity: O(n)
    /// - Space Complexity: O(1)
    ///
    /// Maintains a write index for the next unique element and scans forward,
    /// copying each value that differs from the last written unique element.
    pub fn remove_duplicates(nums: &mut Vec<i32>) -> i32 {
        if nums.is_empty() {
            return 0;
        }

        let mut write = 1;
        for read in 1..nums.len() {
            if nums[read] != nums[write - 1] {
                nums[write] = nums[read];
                write += 1;
            }
        }

        write as i32
    }

    /// Solution 2: Standard library `Vec::dedup` (mirrors `std::unique` in lc/0026.cpp).
    /// - Time Complexity: O(n)
    /// - Space Complexity: O(1)
    pub fn remove_duplicates_dedup(nums: &mut Vec<i32>) -> i32 {
        nums.dedup();
        nums.len() as i32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(input: &[i32], expected: &[i32]) {
        let mut v1 = input.to_vec();
        let k1 = Solution::remove_duplicates(&mut v1) as usize;
        assert_eq!(k1, expected.len());
        assert_eq!(&v1[..k1], expected);

        let mut v2 = input.to_vec();
        let k2 = Solution::remove_duplicates_dedup(&mut v2) as usize;
        assert_eq!(k2, expected.len());
        assert_eq!(&v2[..k2], expected);
    }

    #[test]
    fn test_lc_cases() {
        check(&[1, 1, 2], &[1, 2]);
        check(&[0, 0, 1, 1, 1, 2, 2, 3, 3, 4], &[0, 1, 2, 3, 4]);
    }

    #[test]
    fn test_cpp_cases() {
        check(&[1, 2, 3], &[1, 2, 3]);
        check(&[1, 1, 2, 2, 3, 3], &[1, 2, 3]);
        check(&[], &[]);
        check(&[1], &[1]);
        check(&[1, 1, 2, 3], &[1, 2, 3]);
        check(&[1, 2, 3, 3, 3], &[1, 2, 3]);
        check(&[1, 1, 1, 1], &[1]);
    }
}
