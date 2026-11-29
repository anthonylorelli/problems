// 0017. Letter Combinations of a Phone Number
// Problem definition: https://leetcode.com/problems/letter-combinations-of-a-phone-number/

const KEYPAD: [&str; 8] = [
    "abc",  // 2
    "def",  // 3
    "ghi",  // 4
    "jkl",  // 5
    "mno",  // 6
    "pqrs", // 7
    "tuv",  // 8
    "wxyz", // 9
];

pub struct Solution;

impl Solution {
    /// Backtracking (DFS) with precomputed output capacity.
    /// - Time Complexity: O(n * 4^n), where n is `digits.len()`
    /// - Space Complexity: O(n) auxiliary (reusable buffer + call stack, excluding output)
    ///
    /// Computes the exact number of combinations up front to avoid reallocating
    /// the output vector, then builds each string using a single reusable string buffer.
    pub fn letter_combinations(digits: String) -> Vec<String> {
        let digits = digits.as_bytes();
        if digits.is_empty() {
            return Vec::new();
        }

        let total: usize = digits
            .iter()
            .map(|&d| KEYPAD[(d - b'2') as usize].len())
            .product();

        let mut result = Vec::with_capacity(total);
        let mut current = String::with_capacity(digits.len());
        Self::backtrack(digits, 0, &mut current, &mut result);
        result
    }

    fn backtrack(digits: &[u8], idx: usize, current: &mut String, result: &mut Vec<String>) {
        if idx == digits.len() {
            result.push(current.clone());
            return;
        }

        for ch in KEYPAD[(digits[idx] - b'2') as usize].chars() {
            current.push(ch);
            Self::backtrack(digits, idx + 1, current, result);
            current.pop();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(digits: &str, expected: &[&str]) {
        let expected: Vec<String> = expected.iter().map(|&s| s.to_string()).collect();
        assert_eq!(Solution::letter_combinations(digits.to_string()), expected);
    }

    #[test]
    fn test_lc_case_1() {
        check(
            "23",
            &["ad", "ae", "af", "bd", "be", "bf", "cd", "ce", "cf"],
        );
    }

    #[test]
    fn test_lc_case_2() {
        check("", &[]);
    }

    #[test]
    fn test_lc_case_3() {
        check("2", &["a", "b", "c"]);
    }

    #[test]
    fn test_four_letter_digit() {
        check(
            "79",
            &[
                "pw", "px", "py", "pz", "qw", "qx", "qy", "qz", "rw", "rx", "ry", "rz", "sw", "sx",
                "sy", "sz",
            ],
        );
    }
}
