use std::array;

pub fn is_valid_board(board: &[[u8; 9]; 9]) -> bool {
    // valid rows
    board.iter().all(is_valid_combo)

        // valid cols
        && (0..9).all(|col_idx| is_valid_combo(&get_col(board, col_idx)))

        // valid blocks (3x3)
        && (0..3).all(|block_row_idx| {
            (0..3).all(|block_col_idx| is_valid_combo(&get_block(board, block_row_idx, block_col_idx)))
        })
}

fn get_col(board: &[[u8; 9]; 9], col_idx: usize) -> [u8; 9] {
    array::from_fn(|row_idx| board[row_idx][col_idx])
}

fn get_block(board: &[[u8; 9]; 9], row_idx: usize, col_idx: usize) -> [u8; 9] {
    array::from_fn(|i| {
        let cell_row_idx = row_idx * 3 + i / 3;
        let cell_col_idx = col_idx * 3 + i % 3;
        board[cell_row_idx][cell_col_idx]
    })
}

fn is_valid_combo(combo: &[u8; 9]) -> bool {
    let mut found = [0u8; 9];
    for num in combo {
        if *num == 0 {
            return false;
        }
        found[(*num - 1) as usize] = *num;
    }
    found == [1, 2, 3, 4, 5, 6, 7, 8, 9]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_valid_combo() {
        let row = &[1, 2, 4, 5, 3, 6, 9, 7, 8];
        assert!(is_valid_combo(row));
    }

    #[test]
    fn test_invalid_row_duplicate_num() {
        let row = &[1, 2, 4, 5, 1, 6, 9, 7, 8];
        assert!(!is_valid_combo(row));
    }

    #[test]
    fn test_invalid_row_with_zeros() {
        let row = &[0, 2, 4, 5, 1, 6, 9, 7, 8];
        assert!(!is_valid_combo(row));
    }

    #[test]
    fn test_valid_board() {
        let board: [[u8; 9]; 9] = [
            [4, 6, 3, 5, 9, 1, 7, 2, 8],
            [2, 9, 7, 4, 6, 8, 3, 1, 5],
            [8, 5, 1, 7, 3, 2, 6, 9, 4],
            [3, 1, 2, 6, 8, 4, 9, 5, 7],
            [5, 4, 9, 1, 2, 7, 8, 3, 6],
            [7, 8, 6, 3, 5, 9, 2, 4, 1],
            [9, 7, 4, 2, 1, 6, 5, 8, 3],
            [6, 3, 8, 9, 4, 5, 1, 7, 2],
            [1, 2, 5, 8, 7, 3, 4, 6, 9],
        ];
        assert!(is_valid_board(&board));
    }

    #[test]
    fn test_invalid_board_with_dups() {
        let board: [[u8; 9]; 9] = [
            [4, 6, 3, 5, 9, 1, 7, 2, 3],
            [2, 9, 7, 4, 6, 8, 3, 1, 5],
            [8, 5, 1, 7, 3, 2, 6, 9, 4],
            [3, 1, 2, 6, 8, 4, 9, 5, 7],
            [5, 4, 9, 1, 2, 7, 8, 3, 6],
            [7, 8, 6, 3, 5, 9, 2, 4, 1],
            [9, 7, 4, 2, 1, 6, 5, 8, 3],
            [6, 3, 8, 9, 4, 5, 1, 7, 2],
            [1, 2, 5, 8, 7, 3, 4, 6, 9],
        ];
        assert!(!is_valid_board(&board));
    }

    #[test]
    fn test_invalid_board_with_empty() {
        let board: [[u8; 9]; 9] = [
            [4, 6, 3, 5, 9, 1, 7, 2, 0],
            [2, 9, 7, 4, 6, 8, 3, 1, 5],
            [8, 5, 1, 7, 3, 2, 6, 9, 4],
            [3, 1, 2, 6, 8, 4, 9, 5, 7],
            [5, 4, 9, 1, 2, 7, 8, 3, 6],
            [7, 8, 6, 3, 5, 9, 2, 4, 1],
            [9, 7, 4, 2, 1, 6, 5, 8, 3],
            [6, 3, 8, 9, 4, 5, 1, 7, 2],
            [1, 2, 5, 8, 7, 3, 4, 6, 9],
        ];
        assert!(!is_valid_board(&board));
    }

    #[test]
    fn test_get_block() {
        let board: [[u8; 9]; 9] = [
            [4, 6, 3, 5, 9, 1, 7, 2, 8],
            [2, 9, 7, 4, 6, 8, 3, 1, 5],
            [8, 5, 1, 7, 3, 2, 6, 9, 4],
            [3, 1, 2, 6, 8, 4, 9, 5, 7],
            [5, 4, 9, 1, 2, 7, 8, 3, 6],
            [7, 8, 6, 3, 5, 9, 2, 4, 1],
            [9, 7, 4, 2, 1, 6, 5, 8, 3],
            [6, 3, 8, 9, 4, 5, 1, 7, 2],
            [1, 2, 5, 8, 7, 3, 4, 6, 9],
        ];

        let expect_0_0 = [4, 6, 3, 2, 9, 7, 8, 5, 1];
        let expect_1_2 = [9, 5, 7, 8, 3, 6, 2, 4, 1];

        assert_eq!(expect_0_0, get_block(&board, 0, 0));
        assert_eq!(expect_1_2, get_block(&board, 1, 2));
    }
}
