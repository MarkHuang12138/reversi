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
//convert the input character into (row, col) coordinates
fn parse_input(input: &str) -> Option<(usize, usize)> {
    if input.len() == 2 {
        let row_char = input.chars().nth(0).unwrap();
        let col_char = input.chars().nth(1).unwrap();
        let row = (row_char as u8 - b'a') as usize;
        let col = (col_char as u8 - b'a') as usize;
        if row < 8 && col < 8 {
            return Some((row, col));
        }
    }
    None
}

//If the current position is not ‘.’, return false directly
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
            //Boundary Check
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

fn apply_move(board: &mut [[char; 8]; 8], row: usize, col: usize, player: char) {
    let opponent = if player == 'B' { 'W' } else { 'B' };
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

    board[row][col] = player; //Place the pieces on the board
    for (dr, dc) in directions {
        let mut r = row as isize + dr;
        let mut c = col as isize + dc;
        let mut path: Vec<(usize, usize)> = Vec::new();
        while r >= 0 && r < 8 && c >= 0 && c < 8 {
            let cell = board[r as usize][c as usize];
            if cell == opponent {
                path.push((r as usize, c as usize));
            } else if cell == player {
                //Encountering one's own pieces
                for (rr, cc) in path {
                    board[rr][cc] = player //Flip the opponent's piece
                }
                break;
            } else {
                break;
            }
            r += dr;
            c += dc;
        }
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

    if let Some((row, col)) = parse_input(input) {
        //Detect input
        if is_valid_move(&board, row, col, 'B') {
            //Verify Legality
            apply_move(&mut board, row, col, 'B'); //If legal—drop the piece and flip it
        } else {
            println!("Invalid move.");
        }
    }

    print_board(&board);
}
