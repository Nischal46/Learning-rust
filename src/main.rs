use std::io::{self, Write};

fn main() {
    let mut play_board = [[' ', ' ', ' '], [' ', ' ', ' '], [' ', ' ', ' ']];

    let mut player = Player::X;

    loop {
        board(&mut play_board);
        println!("Turn for player {:?}", player);
        println!("Please enter a input: ");
        let response = taking_user_input();

        place_choice_in_board(response, Some(player));

        player = Player::O;

        clear_screen();
    }
}

#[derive(Debug)]
enum Player {
    X,
    O,
}

fn board(board: &mut [[char; 3]; 3]) {
    println!("\n=========== TIC-TAC-TOE =============\n");
    for n in board.iter() {
        println!("{:?}", n);
    }
}

fn place_choice_in_board(choice: i32, player: Option<Player>) {}

fn check_availablity_or_not(board: &[[char; 3]; 3], row: usize, col: usize) {
    if board[row][col] != ' ' {
        println!("space already occupied. Please select another");
    } else {
        println!("Available space");
    }
}

//for clearing of the screen
fn clear_screen() {
    print!("\x1B[2J\x1B[1;1H");
    io::stdout().flush().unwrap()
}

fn taking_user_input() -> i32 {
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Expected input");

    match input.trim().parse::<i32>() {
        Ok(data) => {
            if data <= 0 || data >= 10 {
                println!("Please enter number between the range of 1 to 9");
                taking_user_input()
            } else {
                return data;
            }
        }
        Err(resp) => {
            println!("Please enter a number not string {}", resp);
            print!("Try again");
            taking_user_input()
        }
    }
}
