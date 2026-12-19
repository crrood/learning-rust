use std::{cmp::Ordering, io};

use rand::random_range;

enum Difficulty {
    Easy,
    Medium,
    Hard,
}

struct Game {
    target: u8,
    attempts_left: u8,
}

impl Game {
    fn new(difficulty: Difficulty) -> Self {
        let target = random_range(1..=20);
        println!("The target number is {}", target); // For debugging
        let attempts_left = match difficulty {
            Difficulty::Easy => 10,
            Difficulty::Medium => 5,
            Difficulty::Hard => 3,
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

enum Command {
    Guess(u8),
    Hint,
    Quit,
}

fn main() {
    let difficulty = loop {
        println!("Enter a difficulty (easy, medium, hard)");

        let input = get_input();
        if let Some(difficulty) = parse_difficulty(&input) {
            break difficulty;
        }
    };
    let mut game = Game::new(difficulty);

    println!("Guess the number!");

    loop {
        println!("{} guesses remaining", game.attempts_left);
        let input = get_input();
        let Some(command) = parse_guess(&input) else {
            continue;
        };

        match command {
            Command::Hint => println!("Keep guessing!"),
            Command::Quit => break,
            Command::Guess(num) => {
                if game.give_guess_feedback(num) {
                    break;
                }
            }
        }

        if game.attempts_left == 0 {
            println!("Out of guesses!");
            break;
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

fn parse_difficulty(input: &str) -> Option<Difficulty> {
    match input.trim().to_lowercase().as_str() {
        "easy" => Some(Difficulty::Easy),
        "medium" => Some(Difficulty::Medium),
        "hard" => Some(Difficulty::Hard),
        other => {
            println!("{other} is not a valid difficulty");
            None
        }
    }
}

fn parse_guess(input: &str) -> Option<Command> {
    match input.trim().to_lowercase().as_str() {
        "hint" => Some(Command::Hint),
        "quit" => Some(Command::Quit),
        other => match other.parse::<u8>() {
            Ok(num) => Some(Command::Guess(num)),
            Err(_) => {
                println!("Please enter 'hint', 'quit', or a number");
                None
            }
        },
    }
}
