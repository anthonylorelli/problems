// 0041. First Missing Positive
// Problem definition: https://leetcode.com/problems/first-missing-positive/

pub struct Solution;

impl Solution {
    /// In-place cyclic sort.
    /// - Time Complexity: O(n) (each swap places at least one value into its final index)
    /// - Space Complexity: O(1) auxiliary
    ///
    /// Places each value `v` in `1..=n` at index `v - 1`. Once arranged, the first
    /// index `i` where `nums[i] != i + 1` yields the smallest missing positive integer;
    /// if all `1..=n` are present, the answer is `n + 1`.
    pub fn first_missing_positive(nums: Vec<i32>) -> i32 {
        let mut nums = nums;
        let n = nums.len();

        for i in 0..n {
            while nums[i] > 0 && (nums[i] as usize) <= n {
                let dest = (nums[i] - 1) as usize;
                if nums[dest] == nums[i] {
                    break;
                }
                nums.swap(i, dest);
            }
        }

        for (i, &val) in nums.iter().enumerate() {
            if val != (i + 1) as i32 {
                return (i + 1) as i32;
            }
        }

        (n + 1) as i32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(nums: &[i32], expected: i32) {
        assert_eq!(Solution::first_missing_positive(nums.to_vec()), expected);
    }

    #[test]
    fn test_lc_cases() {
        check(&[1, 2, 0], 3);
        check(&[3, 4, -1, 1], 2);
        check(&[7, 8, 9, 11, 12], 1);
    }

    #[test]
    fn test_local_and_edge_cases() {
        check(&[], 1);
        check(&[1], 2);
        check(&[0, 2, 1], 3);
        check(&[1, -1, 4, 3], 2);
        check(&[12, 11, 10, 9, 8, 7], 1);
        check(&[2, 2, 2, 2, 0, 3], 1);
        check(&[i32::MIN, i32::MAX, 1], 2);
    }
}
