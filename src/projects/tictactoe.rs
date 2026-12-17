use std::io::Write;
use std::io::{self, Error};

//for clearing of the screen
fn clear_screen() {
    print!("\x1B[2J\x1B[1;1H");
    io::stdout().flush().unwrap()
}

#[derive(Debug, Clone, Copy)]
enum Player {
    X,
    O,
}

impl Player {
    fn to_char(self) -> char {
        match self {
            Player::X => 'X',
            Player::O => 'O',
        }
    }
}

fn main() {
    println!("This is the starting point of the app");
    // need for board, userinput validation for number only

    let mut board = [[' ', ' ', ' '], [' ', ' ', ' '], [' ', ' ', ' ']];
    let mut player = Player::X;

    loop {
        display_board(&mut board);

        let response = input();
        make_move_in_board(&mut player, response, &mut board);

        if is_board_full(&board) {
            println!("Draw................");
            break;
        }

        if check_game_over(&board, &player) {
            println!("{:?} player wins.......", &player);
            break;
        }

        player = match player {
            Player::X => Player::O,
            Player::O => Player::X,
        }
    }
}

fn input() -> i32 {
    let mut user_input = String::new();
    io::stdin()
        .read_line(&mut user_input)
        .expect("Expect a input");

    match user_input.trim().parse::<i32>() {
        Ok(data) => {
            if data < 0 || data > 10 {
                println!("Please type input within range of 1 to 9");
                input()
            } else {
                clear_screen();
                return data;
            }
        }
        Err(response) => input(),
    }
}

fn display_board(board: &mut [[char; 3]; 3]) {
    println!("= = = = = = TIC - TAC - TOE = = = = = = =\n");

    for piece in board.iter() {
        for slot in piece.iter() {
            print!("| {} |", slot);
        }
        println!("");
    }
}

fn cell_already_occupied_or_not(
    board: &mut [[char; 3]; 3],
    row: usize,
    col: usize,
    player: &mut Player,
) {
    if board[row][col] != ' ' {
        println!("Already occupied");
    } else {
        let selected_player = player.to_char();
        board[row][col] = selected_player;
    }
}

fn make_move_in_board(player: &mut Player, response: i32, board: &mut [[char; 3]; 3]) {
    match response {
        1 => {
            cell_already_occupied_or_not(board, 0, 0, player);
        }
        2 => {
            cell_already_occupied_or_not(board, 0, 1, player);
        }
        3 => {
            cell_already_occupied_or_not(board, 0, 2, player);
        }
        4 => {
            cell_already_occupied_or_not(board, 1, 0, player);
        }
        5 => {
            cell_already_occupied_or_not(board, 1, 1, player);
        }
        6 => {
            cell_already_occupied_or_not(board, 1, 2, player);
        }
        7 => {
            cell_already_occupied_or_not(board, 2, 0, player);
        }
        8 => {
            cell_already_occupied_or_not(board, 2, 1, player);
        }
        9 => {
            cell_already_occupied_or_not(board, 2, 2, player);
        }
        _ => println!("user choose default"),
    }
}

fn check_game_over(board: &[[char; 3]; 3], player: &Player) -> bool {
    let winning_possibilities = [
        // Rows
        [[0, 0], [0, 1], [0, 2]],
        [[1, 0], [1, 1], [1, 2]],
        [[2, 0], [2, 1], [2, 2]],
        // Columns
        [[0, 0], [1, 0], [2, 0]],
        [[0, 1], [1, 1], [2, 1]],
        [[0, 2], [1, 2], [2, 2]],
        // Diagonals
        [[0, 0], [1, 1], [2, 2]],
        [[0, 2], [1, 1], [2, 0]],
    ];

    winning_possibilities.iter().any(|line| {
        line.iter()
            .all(|[row, col]| board[*row][*col] == player.to_char())
    })
}

fn is_board_full(board: &[[char; 3]; 3]) -> bool {
    board.iter().flatten().all(|&cell| cell != ' ')
}
