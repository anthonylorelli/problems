// 0040. Combination Sum II
// Problem definition: https://leetcode.com/problems/combination-sum-ii/

pub struct Solution;

impl Solution {
    /// Sort + DFS backtracking with same-level deduplication and early pruning.
    /// - Time Complexity: O(2^n * n) worst case
    /// - Space Complexity: O(n) auxiliary (recursion stack + current combination, excluding output)
    ///
    /// Sorts `candidates` so duplicate values are adjacent and branches can break
    /// as soon as `val > remaining`. Skipping `val == candidates[i - 1]` for `i > 0`
    /// prevents duplicate combinations at the same recursion level while still allowing
    /// repeated input elements to be used across distinct positions.
    pub fn combination_sum2(candidates: Vec<i32>, target: i32) -> Vec<Vec<i32>> {
        let mut candidates = candidates;
        candidates.sort_unstable();

        let mut result = Vec::new();
        let mut current = Vec::new();
        Self::backtrack(&candidates, target, &mut current, &mut result);
        result
    }

    fn backtrack(
        candidates: &[i32],
        remaining: i32,
        current: &mut Vec<i32>,
        result: &mut Vec<Vec<i32>>,
    ) {
        if remaining == 0 {
            result.push(current.clone());
            return;
        }

        for (i, &val) in candidates.iter().enumerate() {
            if i > 0 && val == candidates[i - 1] {
                continue;
            }
            if val > remaining {
                break;
            }
            current.push(val);
            Self::backtrack(&candidates[i + 1..], remaining - val, current, result);
            current.pop();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(candidates: &[i32], target: i32, expected: &[&[i32]]) {
        let expected: Vec<Vec<i32>> = expected.iter().map(|c| c.to_vec()).collect();
        assert_eq!(
            Solution::combination_sum2(candidates.to_vec(), target),
            expected
        );
    }

    #[test]
    fn test_lc_case_1() {
        check(
            &[10, 1, 2, 7, 6, 1, 5],
            8,
            &[&[1, 1, 6], &[1, 2, 5], &[1, 7], &[2, 6]],
        );
    }

    #[test]
    fn test_lc_case_2() {
        check(&[2, 5, 2, 1, 2], 5, &[&[1, 2, 2], &[5]]);
    }

    #[test]
    fn test_duplicates_and_no_solution() {
        check(&[1, 1, 1], 2, &[&[1, 1]]);
        check(&[2, 4, 6], 5, &[]);
        check(&[], 3, &[]);
    }
}
