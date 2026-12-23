use std::{io, str::FromStr};

use crate::game::{Difficulty, GameError, TargetType};

pub enum Command<T> {
    Guess(T),
    Hint,
    Quit,
}

pub fn get_input() -> Result<String, GameError> {
    let mut input = String::new();
    io::stdin().read_line(&mut input)?;
    Ok(input.trim().to_lowercase())
}

pub fn parse_difficulty(input: &str) -> Option<Difficulty> {
    match input {
        "easy" => Some(Difficulty::Easy),
        "medium" => Some(Difficulty::Medium),
        "hard" => Some(Difficulty::Hard),
        _ => None,
    }
}

pub fn parse_target_type(input: &str) -> Option<TargetType> {
    match input {
        "char" => Some(TargetType::Char),
        "num" => Some(TargetType::Num),
        _ => None,
    }
}

pub fn parse_guess<T: FromStr>(input: &str) -> Option<Command<T>> {
    match input {
        "hint" => Some(Command::Hint),
        "quit" | "exit" => Some(Command::Quit),
        other => match other.parse::<T>() {
            Ok(input) => Some(Command::Guess(input)),
            Err(_) => None,
        },
    }
}
