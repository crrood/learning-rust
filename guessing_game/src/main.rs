use std::{cmp::Ordering, io};

use rand::random_range;

const MAX_DIFFICULTY: u8 = 5;

struct Game {
    target: u8,
    attempts_left: u8,
}

impl Game {
    fn new(difficulty: u8) -> Self {
        let target = random_range(1..=20);
        println!("The target number is {}", target); // For debugging
        let attempts_left = match difficulty {
            1 => 10,
            2 => 8,
            3 => 5,
            4 => 3,
            5 => 1,
            _ => panic!("Invalid difficulty passed to Game::new")
        };
        Self {
            target,
            attempts_left,
        }
    }

    fn give_guess_feedback(&mut self, guess: u8) -> bool {
        self.attempts_left = self.attempts_left.saturating_sub(1);
        match guess.cmp(&self.target) {
            Ordering::Less => {
                println!("Too small!");
                false
            }
            Ordering::Equal => {
                println!("That's it!");
                true
            }
            Ordering::Greater => {
                println!("Too big!");
                false
            }
        }
    }
}

fn main() {
    let difficulty = loop {
        println!("Select a difficulty (1-{MAX_DIFFICULTY})");
        // TODO: make this a separate method from the guessing one
        let input = parse_input();
        if (1..=MAX_DIFFICULTY).contains(&input) {
            break input;
        }
    };
    let mut game = Game::new(difficulty);

    println!("Guess the number!");

    loop {
        println!("{} guesses remaining", game.attempts_left);
        if game.give_guess_feedback(parse_input()) {
            break;
        }
        if game.attempts_left == 0 {
            println!("Out of guesses!");
            break;
        }
    }
}

fn parse_input() -> u8 {
    loop {
        let input = get_input();
        match input.trim() {
            "hint" => println!("Keep guessing!"),
            "quit" => std::process::exit(0),
            other => match other.parse::<u8>() {
                Ok(num) => break num,
                Err(_) => println!("Please enter a number"),
            },
        }
    }
}

fn get_input() -> String {
    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");
    input
}
