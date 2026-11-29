// 0022. Generate Parentheses
// Problem definition: https://leetcode.com/problems/generate-parentheses/

pub struct Solution;

impl Solution {
    /// Backtracking (DFS) with a single reusable byte buffer.
    /// - Time Complexity: O(4^n / sqrt(n)) (n-th Catalan number of strings, each of length 2n)
    /// - Space Complexity: O(n) auxiliary (buffer + call stack, excluding output)
    ///
    /// Tracks how many `'('` remain to be opened (`to_open`) and how many unclosed
    /// `'('` are currently open (`to_close`), emitting valid sequences in
    /// lexicographical order.
    pub fn generate_parenthesis(n: i32) -> Vec<String> {
        let n = n.max(0) as usize;
        let mut result = Vec::new();
        let mut current = Vec::with_capacity(n * 2);
        Self::backtrack(n, 0, &mut current, &mut result);
        result
    }

    fn backtrack(to_open: usize, to_close: usize, current: &mut Vec<u8>, result: &mut Vec<String>) {
        if to_open == 0 && to_close == 0 {
            result.push(String::from_utf8(current.clone()).unwrap());
            return;
        }

        if to_open > 0 {
            current.push(b'(');
            Self::backtrack(to_open - 1, to_close + 1, current, result);
            current.pop();
        }

        if to_close > 0 {
            current.push(b')');
            Self::backtrack(to_open, to_close - 1, current, result);
            current.pop();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(n: i32, expected: &[&str]) {
        let expected: Vec<String> = expected.iter().map(|&s| s.to_string()).collect();
        assert_eq!(Solution::generate_parenthesis(n), expected);
    }

    #[test]
    fn test_lc_case_1() {
        check(3, &["((()))", "(()())", "(())()", "()(())", "()()()"]);
    }

    #[test]
    fn test_lc_case_2() {
        check(1, &["()"]);
    }

    #[test]
    fn test_n_zero_and_two() {
        check(0, &[""]);
        check(2, &["(())", "()()"]);
    }

    #[test]
    fn test_n_four() {
        check(
            4,
            &[
                "(((())))", "((()()))", "((())())", "((()))()", "(()(()))", "(()()())", "(()())()",
                "(())(())", "(())()()", "()((()))", "()(()())", "()(())()", "()()(())", "()()()()",
            ],
        );
    }
}
