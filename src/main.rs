use std::io;
use std::io::Write;

fn print_board(board: &[[char; 8]; 8]) {
    println!("  abcdefgh");
    for (i, row) in board.iter().enumerate() {
        let row_label = (b'a' + i as u8) as char;
        print!("{}", row_label);
        for &cell in row.iter() {
            print!("{}", cell);
        }
        println!();
    }
}

fn main() {
    let mut board = [['.'; 8]; 8];

    board[3][3] = 'W';
    board[3][4] = 'B';
    board[4][3] = 'B';
    board[4][4] = 'W';

    print_board(&board);

    print!("Enter move for colour B (RowCol): ");
    io::stdout().flush().unwrap();
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let input = input.trim();

    if input.len() == 2 {
        let row_char = input.chars().nth(0).unwrap();
        let col_char = input.chars().nth(1).unwrap();

        let row = (row_char as u8 - b'a') as usize;
        let col = (col_char as u8 - b'a') as usize;
        board[row][col] = 'B';
    }

    print_board(&board);
}

//If the current position is not ‘.’, return false directly.
fn is_valid_move(board: &[[char; 8]; 8], row: usize, col: usize, player: char) -> bool {
    if board[row][col] != '.' {
        return false;
    }
    let opponent = if player == 'B' { 'W' } else { 'B' }; //If you are ‘B’, opponent is ‘W’, and vice versa
    let directions = [
        (-1, -1),
        (-1, 0),
        (-1, 1),
        (0, -1),
        (0, 1),
        (1, -1),
        (1, 0),
        (1, 1),
    ];
    for (dr, dc) in directions {
        let mut r = row as isize + dr;
        let mut c = col as isize + dc;
        let mut found_opponent = false;

        while r >= 0 && r < 8 && c >= 0 && c < 8 {
            let cell = board[r as usize][c as usize];
            if cell == opponent {
                found_opponent = true;
            } else if cell == player {
                if found_opponent {
                    return true;
                } else {
                    break;
                }
            } else {
                break;
            }
            r += dr;
            c += dc;
        }
    }
    false
}
