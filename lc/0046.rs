// 0046. Permutations
// Problem definition: https://leetcode.com/problems/permutations/

pub struct Solution;

impl Solution {
    /// In-place swap backtracking with precomputed `n!` output capacity.
    /// - Time Complexity: O(n * n!)
    /// - Space Complexity: O(n) auxiliary (call stack only, excluding output)
    ///
    /// Fixes each element for position `start` by swapping it into place,
    /// recursing on the suffix `start + 1..`, and restoring the original order
    /// on unwind.
    pub fn permute(nums: Vec<i32>) -> Vec<Vec<i32>> {
        let mut nums = nums;
        let total: usize = (1..=nums.len()).product();
        let mut result = Vec::with_capacity(total);
        Self::backtrack(&mut nums, 0, &mut result);
        result
    }

    fn backtrack(nums: &mut [i32], start: usize, result: &mut Vec<Vec<i32>>) {
        if start == nums.len() {
            result.push(nums.to_vec());
            return;
        }

        for i in start..nums.len() {
            nums.swap(start, i);
            Self::backtrack(nums, start + 1, result);
            nums.swap(start, i);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(nums: &[i32], expected: &[&[i32]]) {
        let mut actual = Solution::permute(nums.to_vec());
        let mut expected: Vec<Vec<i32>> = expected.iter().map(|p| p.to_vec()).collect();
        actual.sort_unstable();
        expected.sort_unstable();
        assert_eq!(actual, expected);
    }

    #[test]
    fn test_lc_cases() {
        check(
            &[1, 2, 3],
            &[
                &[1, 2, 3],
                &[1, 3, 2],
                &[2, 1, 3],
                &[2, 3, 1],
                &[3, 1, 2],
                &[3, 2, 1],
            ],
        );
        check(&[0, 1], &[&[0, 1], &[1, 0]]);
        check(&[1], &[&[1]]);
    }

    #[test]
    fn test_unsorted_inputs() {
        let expected: &[&[i32]] = &[
            &[1, 2, 3],
            &[1, 3, 2],
            &[2, 1, 3],
            &[2, 3, 1],
            &[3, 1, 2],
            &[3, 2, 1],
        ];
        check(&[3, 2, 1], expected);
        check(&[2, 3, 1], expected);
    }
}
