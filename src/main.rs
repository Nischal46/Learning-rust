use std::io::Write;
use std::io::{self, Error};

//for clearing of the screen
fn clear_screen() {
    print!("\x1B[2J\x1B[1;1H");
    io::stdout().flush().unwrap()
}

enum Player {
    X,
    O,
}

fn main() {
    println!("This is the starting point of the app");
    // need for board, userinput validation for number only

    let mut board = [['X', ' ', ' '], [' ', ' ', ' '], [' ', ' ', ' ']];

    let mut player = Player::X;

    loop {
        display_board(&mut board);
        let response = input();
        make_move_in_board(&player, response, &mut board);
        player = Player::O;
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
                return data;
            }
        }
        Err(response) => input(),
    }
}

fn display_board(board: &mut [[char; 3]; 3]) {
    for piece in board.iter() {
        for slot in piece.iter() {
            print!(" | {} | ", slot);
        }
        println!("");
    }
}

fn make_move_in_board(player: &Player, response: i32, board: &mut [[char; 3]; 3]) {
    match response {
        1 => println!("user choose 1"),
        2 => println!("user choose 2"),
        _ => println!("user choose default"),
    }
}
