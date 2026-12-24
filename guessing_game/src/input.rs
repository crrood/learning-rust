use std::{io, str::FromStr};

use crate::game::{Difficulty, GameError, TargetType};

#[derive(PartialEq, Eq, Debug)]
pub enum Command<T> {
    Guess(T),
    Hint,
    Quit,
}

// TODO: It would be nice to wrap this in the command parsing, so that control
// input like "exit" gets handled no matter where we are in the program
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_valid_difficulties() {
        assert_eq!(parse_difficulty("easy"), Some(Difficulty::Easy));
        assert_eq!(parse_difficulty("medium"), Some(Difficulty::Medium));
        assert_eq!(parse_difficulty("hard"), Some(Difficulty::Hard));
    }

    #[test]
    fn parse_valid_target_types() {
        assert_eq!(parse_target_type("char"), Some(TargetType::Char));
        assert_eq!(parse_target_type("num"), Some(TargetType::Num));
    }

    #[test]
    fn parse_valid_commands() {
        assert_eq!(parse_guess::<u8>("hint"), Some(Command::Hint));
        assert_eq!(parse_guess::<u8>("quit"), Some(Command::Quit));
        assert_eq!(parse_guess::<u8>("exit"), Some(Command::Quit));
        assert_eq!(parse_guess::<u8>("1"), Some(Command::Guess(1)));
        assert_eq!(parse_guess::<char>("a"), Some(Command::Guess('a')));
    }

    #[test]
    fn parse_invalid_inputs() {
        assert!(parse_difficulty("bananas").is_none());
        assert!(parse_difficulty("189").is_none());
        assert!(parse_difficulty("😀").is_none());
        assert!(parse_target_type("bananas").is_none());
        assert!(parse_target_type("189").is_none());
        assert!(parse_target_type("😀").is_none());
        assert!(parse_guess::<u8>("bananas").is_none());
        assert!(parse_guess::<char>("189").is_none());
        assert!(parse_guess::<u8>("😀").is_none());
        assert!(parse_guess::<u8>("256").is_none());
    }
}
