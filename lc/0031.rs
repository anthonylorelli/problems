// 0031. Next Permutation
// Problem definition: https://leetcode.com/problems/next-permutation/

pub struct Solution;

impl Solution {
    /// Single-pass suffix pivot + swap + reverse.
    /// - Time Complexity: O(n)
    /// - Space Complexity: O(1)
    ///
    /// Finds the rightmost ascending adjacent pair `nums[i] < nums[i + 1]`.
    /// If found, swaps `nums[i]` with the rightmost element in `nums[i + 1..]`
    /// strictly greater than `nums[i]`, then reverses `nums[i + 1..]` to produce
    /// the smallest lexicographical suffix. If no ascending pair exists, the
    /// entire slice is reversed into ascending order.
    pub fn next_permutation(nums: &mut Vec<i32>) {
        if let Some(pivot) = nums.windows(2).rposition(|w| w[0] < w[1]) {
            let swap_idx = (pivot + 1..nums.len())
                .rev()
                .find(|&j| nums[j] > nums[pivot])
                .unwrap();
            nums.swap(pivot, swap_idx);
            nums[pivot + 1..].reverse();
        } else {
            nums.reverse();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(input: &[i32], expected: &[i32]) {
        let mut nums = input.to_vec();
        Solution::next_permutation(&mut nums);
        assert_eq!(nums, expected);
    }

    #[test]
    fn test_lc_case_1() {
        check(&[1, 2, 3], &[1, 3, 2]);
    }

    #[test]
    fn test_lc_case_2() {
        check(&[3, 2, 1], &[1, 2, 3]);
    }

    #[test]
    fn test_lc_case_3() {
        check(&[1, 1, 5], &[1, 5, 1]);
    }

    #[test]
    fn test_edge_cases() {
        check(&[1], &[1]);
        check(&[1, 5, 1], &[5, 1, 1]);
        check(&[1, 3, 2], &[2, 1, 3]);
        check(&[2, 3, 1, 3, 3], &[2, 3, 3, 1, 3]);
    }
}
