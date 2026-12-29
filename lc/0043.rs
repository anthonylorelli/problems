// 0043. Multiply Strings
// Problem definition: https://leetcode.com/problems/multiply-strings/

pub struct Solution;

impl Solution {
    /// Grade-school digit-by-digit multiplication into a flat `u8` buffer.
    /// - Time Complexity: O(m * n), where `m = num1.len()` and `n = num2.len()`
    /// - Space Complexity: O(m + n)
    ///
    /// Accumulates each partial product `d1 * d2` directly at `digits[i + j + 1]`
    /// and propagates the carry into `digits[i + j]`. Because immediate carrying
    /// keeps each intermediate sum at most `9 * 9 + 9 + 9 = 99`, every slot fits
    /// safely in `u8`.
    pub fn multiply(num1: String, num2: String) -> String {
        if num1 == "0" || num2 == "0" {
            return "0".to_string();
        }

        let b1 = num1.as_bytes();
        let b2 = num2.as_bytes();
        let mut digits = vec![0u8; b1.len() + b2.len()];

        for i in (0..b1.len()).rev() {
            let d1 = b1[i] - b'0';
            for j in (0..b2.len()).rev() {
                let sum = digits[i + j + 1] + d1 * (b2[j] - b'0');
                digits[i + j + 1] = sum % 10;
                digits[i + j] += sum / 10;
            }
        }

        let start = digits
            .iter()
            .position(|&d| d != 0)
            .unwrap_or(digits.len() - 1);
        digits[start..]
            .iter()
            .map(|&d| (d + b'0') as char)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(num1: &str, num2: &str, expected: &str) {
        assert_eq!(
            Solution::multiply(num1.to_string(), num2.to_string()),
            expected
        );
    }

    #[test]
    fn test_lc_cases() {
        check("2", "3", "6");
        check("123", "456", "56088");
    }

    #[test]
    fn test_edge_and_large_cases() {
        check("0", "0", "0");
        check("0", "12345", "0");
        check("999", "999", "998001");
        check("123456789", "987654321", "121932631112635269");
    }
}
