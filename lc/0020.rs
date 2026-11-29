// 0020. Valid Parentheses
// Problem definition: https://leetcode.com/problems/valid-parentheses/

pub struct Solution;

impl Solution {
    /// Stack of expected closing brackets.
    /// - Time Complexity: O(n)
    /// - Space Complexity: O(n)
    ///
    /// Rejects odd-length strings immediately. For each opening bracket, pushes its
    /// matching closing bracket onto the stack; for each closing bracket, verifies
    /// that it matches the top of the stack.
    pub fn is_valid(s: String) -> bool {
        let bytes = s.as_bytes();
        if bytes.len() % 2 == 1 {
            return false;
        }

        let half = bytes.len() / 2;
        let mut stack = Vec::with_capacity(half);
        for &b in bytes {
            let expected_close = match b {
                b'(' => b')',
                b'[' => b']',
                b'{' => b'}',
                _ => {
                    if stack.pop() != Some(b) {
                        return false;
                    }
                    continue;
                }
            };
            if stack.len() == half {
                return false;
            }
            stack.push(expected_close);
        }

        stack.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(input: &str, expected: bool) {
        assert_eq!(Solution::is_valid(input.to_string()), expected);
    }

    #[test]
    fn test_lc_cases() {
        let cases = [
            ("()", true),
            ("()[]{}", true),
            ("(]", false),
            ("([)]", false),
            ("{[]}", true),
        ];

        for (input, expected) in cases {
            check(input, expected);
        }
    }

    #[test]
    fn test_edge_cases() {
        check("", true);
        check("(", false);
        check(")", false);
        check("(((", false);
        check("((((", false);
        check(")))", false);
        check("((({[]})))", true);
    }
}
