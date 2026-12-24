// 0039. Combination Sum
// Problem definition: https://leetcode.com/problems/combination-sum/

pub struct Solution;

impl Solution {
    /// Sort + DFS backtracking with early pruning.
    /// - Time Complexity: O(N^(T/M + 1)) worst case, where N = `candidates.len()`,
    ///   T = `target`, and M = `min(candidates)`
    /// - Space Complexity: O(T/M) auxiliary (recursion stack + current combination, excluding output)
    ///
    /// Sorts `candidates` so the loop can stop as soon as `candidates[i] > remaining`.
    /// Passing `i` (rather than `i + 1`) to the recursive call allows unlimited reuse
    /// of each candidate while preventing duplicate combinations in different orders.
    pub fn combination_sum(candidates: Vec<i32>, target: i32) -> Vec<Vec<i32>> {
        let mut candidates = candidates;
        candidates.sort_unstable();

        let mut result = Vec::new();
        let mut current = Vec::new();
        Self::backtrack(&candidates, 0, target, &mut current, &mut result);
        result
    }

    fn backtrack(
        candidates: &[i32],
        start: usize,
        remaining: i32,
        current: &mut Vec<i32>,
        result: &mut Vec<Vec<i32>>,
    ) {
        if remaining == 0 {
            result.push(current.clone());
            return;
        }

        for i in start..candidates.len() {
            let val = candidates[i];
            if val > remaining {
                break;
            }
            current.push(val);
            Self::backtrack(candidates, i, remaining - val, current, result);
            current.pop();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn normalize(mut combos: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
        for combo in &mut combos {
            combo.sort_unstable();
        }
        combos.sort_unstable();
        combos
    }

    fn check(candidates: &[i32], target: i32, expected: &[&[i32]]) {
        let actual = normalize(Solution::combination_sum(candidates.to_vec(), target));
        let expected = normalize(expected.iter().map(|c| c.to_vec()).collect());
        assert_eq!(actual, expected);
    }

    #[test]
    fn test_lc_case_1() {
        check(&[2, 3, 6, 7], 7, &[&[2, 2, 3], &[7]]);
    }

    #[test]
    fn test_lc_case_2() {
        check(&[2, 3, 5], 8, &[&[2, 2, 2, 2], &[2, 3, 3], &[3, 5]]);
    }

    #[test]
    fn test_lc_case_3_and_small() {
        check(&[2], 1, &[]);
        check(&[1], 1, &[&[1]]);
        check(&[1], 2, &[&[1, 1]]);
        check(&[3, 5, 8], 11, &[&[3, 8], &[3, 3, 5]]);
    }

    #[test]
    fn test_cpp_many_combinations() {
        check(
            &[2, 7, 6, 3, 5, 1],
            9,
            &[
                &[2, 7],
                &[2, 6, 1],
                &[2, 3, 1, 1, 1, 1],
                &[2, 3, 3, 1],
                &[2, 5, 1, 1],
                &[2, 1, 1, 1, 1, 1, 1, 1],
                &[2, 2, 3, 1, 1],
                &[2, 2, 5],
                &[2, 2, 1, 1, 1, 1, 1],
                &[2, 2, 2, 3],
                &[2, 2, 2, 1, 1, 1],
                &[2, 2, 2, 2, 1],
                &[7, 1, 1],
                &[6, 3],
                &[6, 1, 1, 1],
                &[3, 5, 1],
                &[3, 1, 1, 1, 1, 1, 1],
                &[3, 3, 1, 1, 1],
                &[3, 3, 3],
                &[5, 1, 1, 1, 1],
                &[1, 1, 1, 1, 1, 1, 1, 1, 1],
            ],
        );
    }
}
