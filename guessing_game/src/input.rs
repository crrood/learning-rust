use std::io;

use crate::game::Difficulty;

pub enum Command {
    Guess(u8),
    Hint,
    Quit,
}

pub fn get_input() -> String {
    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");
    input.trim().to_lowercase()
}

pub fn parse_difficulty(input: &str) -> Option<Difficulty> {
    match input {
        "easy" => Some(Difficulty::Easy),
        "medium" => Some(Difficulty::Medium),
        "hard" => Some(Difficulty::Hard),
        _ => None,
    }
}

pub fn parse_guess(input: &str) -> Option<Command> {
    match input {
        "hint" => Some(Command::Hint),
        "quit" => Some(Command::Quit),
        "exit" => Some(Command::Quit),
        other => match other.parse::<u8>() {
            Ok(num) => Some(Command::Guess(num)),
            Err(_) => None,
        },
    }
}
