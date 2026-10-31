// 0009. Palindrome Number
// Problem definition: https://leetcode.com/problems/palindrome-number/

/// 100-byte lookup table mapping every 2-digit number `00..=99` to its 2-digit reversal.
const REV2_LUT: [u8; 100] = {
    let mut lut = [0u8; 100];
    let mut i = 0;
    while i < 100 {
        lut[i] = ((i % 10) * 10 + (i / 10)) as u8;
        i += 1;
    }
    lut
};

#[derive(Copy, Clone)]
struct FastDivParams {
    hi_mul: u64,
    lo_mul: u64,
    lo_scale: u32,
}

/// Precomputed 64-bit reciprocal multipliers indexed by decimal digit count `d` (1..=10).
/// For `k = d / 2`, stores `ceil(2^64 / 10^(d - k))`, `ceil(2^64 / 10^k)`, and `10^(5 - k)`.
const PARAMS_64: [FastDivParams; 16] = {
    let mut arr = [FastDivParams {
        hi_mul: 0,
        lo_mul: 0,
        lo_scale: 0,
    }; 16];
    let pow10 = [1u32, 10, 100, 1_000, 10_000, 100_000];
    let mut d = 2usize;
    while d <= 10 {
        let k = d / 2;
        let div_hi = pow10[d - k] as u128;
        let mod_lo = pow10[k] as u128;
        let scale = pow10[5 - k];
        arr[d] = FastDivParams {
            hi_mul: ((1u128 << 64) / div_hi + 1) as u64,
            lo_mul: ((1u128 << 64) / mod_lo + 1) as u64,
            lo_scale: scale,
        };
        d += 1;
    }
    arr
};

pub struct Solution;

impl Solution {
    /// Solution 1: Zero-Branch Reciprocal Split (`mulhi`) + 2-Digit Lookup Table
    /// - Time Complexity: O(1) — fixed number of instructions, zero loops, zero conditional branches
    /// - Space Complexity: O(1) — static 100-byte LUT and 16-entry parameter table in L1 cache
    ///
    /// Eliminates loop-exit branch mispredictions and serial division chains by:
    /// 1. Computing the exact decimal digit count `d` branchlessly via `(n | 1).ilog10() + 1`.
    /// 2. Splitting `n` into its upper `k = d / 2` digits (`hi`) and lower `k` digits in parallel
    ///    using 64-bit high-half reciprocal multiplications (`((n as u128) * mul) >> 64`).
    /// 3. Normalizing the lower `k` digits to 5 digits via `(n % 10^k) * 10^(5 - k) == n * 10^(5 - k) - q_lo * 100_000`.
    /// 4. Reversing all 5 digits in parallel using `REV2_LUT`.
    pub fn is_palindrome(x: i32) -> bool {
        let non_neg = x >= 0;
        let n = (x & !(x >> 31)) as u32;
        let d = ((n | 1).ilog10() as usize + 1) & 15;
        let p = &PARAMS_64[d];

        let hi = (((n as u128) * (p.hi_mul as u128)) >> 64) as u32;
        let q_lo = (((n as u128) * (p.lo_mul as u128)) >> 64) as u32;
        let lo_scaled = n
            .wrapping_mul(p.lo_scale)
            .wrapping_sub(q_lo.wrapping_mul(100_000));

        let rev_lo = (REV2_LUT[(lo_scaled % 100) as usize] as u32) * 1_000
            + (REV2_LUT[((lo_scaled / 100) % 100) as usize] as u32) * 10
            + (lo_scaled / 10_000);

        non_neg & (hi == rev_lo)
    }

    /// Solution 2: Standard Signed Half-Reversal Loop (Mirrors lc/0009.cpp)
    /// - Time Complexity: O(log10(x))
    /// - Space Complexity: O(1)
    pub fn is_palindrome_standard(x: i32) -> bool {
        if x < 0 || (x != 0 && x % 10 == 0) {
            return false;
        }

        let mut x = x;
        let mut reversed = 0;
        while x > reversed {
            reversed = (reversed * 10) + (x % 10);
            x /= 10;
        }

        x == reversed || x == reversed / 10
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(input: i32, expected: bool) {
        assert_eq!(
            Solution::is_palindrome(input),
            expected,
            "zero-branch failed for {input}"
        );
        assert_eq!(
            Solution::is_palindrome_standard(input),
            expected,
            "standard failed for {input}"
        );
    }

    #[test]
    fn test_lc_cases() {
        let cases = [
            (121, true),
            (-121, false),
            (10, false),
            (-101, false),
            (1, true),
            (12344321, true),
            (0, true),
            (11, true),
            (12321, true),
            (123321, true),
            (1234321, true),
            (123454321, true),
            (2147447412, true),
            (i32::MAX, false),
            (i32::MIN, false),
        ];

        for (input, expected) in cases {
            check(input, expected);
        }
    }
}
