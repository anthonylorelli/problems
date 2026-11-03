// 0015. 3Sum
// Problem definition: https://leetcode.com/problems/3sum/

pub struct Solution;

impl Solution {
    /// Sort + two pointers.
    /// - Time Complexity: O(n^2)
    /// - Space Complexity: O(1) auxiliary (excluding output), sorts in place
    ///
    /// After sorting, fixes each distinct value `nums[i]` and sweeps `left`/`right`
    /// pointers inward over the remainder to find pairs summing to `-nums[i]`.
    /// Duplicates are skipped at all three positions so every triplet is unique.
    /// Stops early once `nums[i] > 0`, since no three non-negative values can sum to 0.
    pub fn three_sum(nums: Vec<i32>) -> Vec<Vec<i32>> {
        let mut nums = nums;
        let mut result = Vec::new();
        let n = nums.len();
        if n < 3 {
            return result;
        }

        nums.sort_unstable();

        for i in 0..n - 2 {
            if nums[i] > 0 {
                break;
            }
            if i > 0 && nums[i] == nums[i - 1] {
                continue;
            }

            let mut left = i + 1;
            let mut right = n - 1;
            while left < right {
                let sum = nums[i] + nums[left] + nums[right];
                if sum < 0 {
                    left += 1;
                } else if sum > 0 {
                    right -= 1;
                } else {
                    result.push(vec![nums[i], nums[left], nums[right]]);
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

        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(nums: &[i32], expected: &[[i32; 3]]) {
        let expected: Vec<Vec<i32>> = expected.iter().map(|t| t.to_vec()).collect();
        assert_eq!(Solution::three_sum(nums.to_vec()), expected);
    }

    #[test]
    fn test_lc_case_1() {
        check(&[-1, 0, 1, 2, -1, -4], &[[-1, -1, 2], [-1, 0, 1]]);
    }

    #[test]
    fn test_lc_case_2() {
        check(&[0, 1, 1], &[]);
    }

    #[test]
    fn test_lc_case_3() {
        check(&[0, 0, 0], &[[0, 0, 0]]);
    }

    #[test]
    fn test_empty() {
        check(&[], &[]);
    }

    #[test]
    fn test_single() {
        check(&[0], &[]);
    }

    #[test]
    fn test_many_duplicates() {
        check(&[-2, 0, 0, 2, 2], &[[-2, 0, 2]]);
    }
}
