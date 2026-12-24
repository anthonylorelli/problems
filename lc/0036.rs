// 0036. Valid Sudoku
// Problem definition: https://leetcode.com/problems/valid-sudoku/

pub struct Solution;

impl Solution {
    /// Single-pass validation with 9-bit row, column, and 3x3 box bitmasks.
    /// - Time Complexity: O(1) (fixed 9x9 board, 81 cells)
    /// - Space Complexity: O(1) (three `[u16; 9]` bitmask arrays on the stack)
    ///
    /// Scans each cell once and checks all three constraints in a single bitwise OR
    /// against the digit's bit before recording it in the row, column, and box masks.
    pub fn is_valid_sudoku(board: Vec<Vec<char>>) -> bool {
        let mut rows = [0u16; 9];
        let mut cols = [0u16; 9];
        let mut boxes = [0u16; 9];

        for (r, row) in board.iter().enumerate() {
            for (c, &cell) in row.iter().enumerate() {
                let bit = match cell {
                    '.' => continue,
                    '1'..='9' => 1u16 << (cell as u8 - b'1'),
                    _ => return false,
                };

                let b = (r / 3) * 3 + (c / 3);
                if (rows[r] | cols[c] | boxes[b]) & bit != 0 {
                    return false;
                }
                rows[r] |= bit;
                cols[c] |= bit;
                boxes[b] |= bit;
            }
        }

        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn to_board(rows: &[&str; 9]) -> Vec<Vec<char>> {
        rows.iter().map(|r| r.chars().collect()).collect()
    }

    #[test]
    fn test_lc_case_1_valid() {
        let board = to_board(&[
            "53..7....",
            "6..195...",
            ".98....6.",
            "8...6...3",
            "4..8.3..1",
            "7...2...6",
            ".6....28.",
            "...419..5",
            "....8..79",
        ]);
        assert!(Solution::is_valid_sudoku(board));
    }

    #[test]
    fn test_lc_case_2_invalid_col_and_box() {
        let board = to_board(&[
            "83..7....",
            "6..195...",
            ".98....6.",
            "8...6...3",
            "4..8.3..1",
            "7...2...6",
            ".6....28.",
            "...419..5",
            "....8..79",
        ]);
        assert!(!Solution::is_valid_sudoku(board));
    }

    #[test]
    fn test_duplicate_in_row() {
        let board = to_board(&[
            "53..7...5",
            ".........",
            ".........",
            ".........",
            ".........",
            ".........",
            ".........",
            ".........",
            ".........",
        ]);
        assert!(!Solution::is_valid_sudoku(board));
    }

    #[test]
    fn test_duplicate_in_box_only() {
        let board = to_board(&[
            "5........",
            ".5.......",
            ".........",
            ".........",
            ".........",
            ".........",
            ".........",
            ".........",
            ".........",
        ]);
        assert!(!Solution::is_valid_sudoku(board));
    }
}
