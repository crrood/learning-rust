use rand::random_range;
use serde::{Deserialize, Serialize};
use std::{cmp::Ordering, collections::HashMap, fmt, fmt::Debug, hash::Hash, io};

#[derive(Debug)]
pub enum GameError {
    Io(io::Error),
    Serde(serde_json::Error),
}

impl From<io::Error> for GameError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

impl From<serde_json::Error> for GameError {
    fn from(error: serde_json::Error) -> Self {
        Self::Serde(error)
    }
}

impl fmt::Display for GameError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(f, "I/O error: {error}"),
            Self::Serde(error) => write!(f, "Serialization error: {error}"),
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GameStats {
    pub wins: HashMap<Difficulty, u8>,
    pub losses: HashMap<Difficulty, u8>,
}

impl GameStats {
    pub fn new() -> Self {
        Self {
            wins: HashMap::new(),
            losses: HashMap::new(),
        }
    }
}

impl Default for GameStats {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Difficulty {
    Easy,
    Medium,
    Hard,
}

impl Difficulty {
    fn attempts(&self) -> u8 {
        match self {
            Difficulty::Easy => 10,
            Difficulty::Medium => 5,
            Difficulty::Hard => 3,
        }
    }
}

impl fmt::Display for Difficulty {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Easy => write!(f, "Easy"),
            Self::Medium => write!(f, "Medium"),
            Self::Hard => write!(f, "Hard"),
        }
    }
}
pub enum GuessResult {
    TooLow,
    TooHigh,
    JustRight,
    AlreadyGuessed,
}

#[derive(PartialEq, Eq, Debug)]
pub enum TargetType {
    Char,
    Num,
}

pub trait GuessTarget: Ord {
    fn generate() -> Self;
}

const MAX_TARGET_NUMBER: u8 = 20;
impl GuessTarget for u8 {
    fn generate() -> Self {
        random_range(1..=MAX_TARGET_NUMBER)
    }
}

impl GuessTarget for char {
    fn generate() -> Self {
        random_range(b'a'..=b'z') as char
    }
}

pub struct Game<T> {
    difficulty: Difficulty,
    target: T,
    attempts_left: u8,
    guesses: Vec<T>,
}

impl<T: GuessTarget + Debug + Copy> Game<T> {
    pub fn new(difficulty: Difficulty) -> Self {
        let target = T::generate();
        println!("The target is {target:?}"); // For debugging

        Self {
            difficulty,
            target,
            attempts_left: difficulty.attempts(),
            guesses: Vec::new(),
        }
    }

    pub fn give_guess_feedback(&mut self, guess: T) -> GuessResult {
        if self.guesses.contains(&guess) {
            return GuessResult::AlreadyGuessed;
        }

        self.attempts_left = self.attempts_left.saturating_sub(1);
        self.guesses.push(guess);
        match guess.cmp(&self.target) {
            Ordering::Less => GuessResult::TooLow,
            Ordering::Equal => GuessResult::JustRight,
            Ordering::Greater => GuessResult::TooHigh,
        }
    }

    pub fn attempts_left(&self) -> u8 {
        self.attempts_left
    }

    pub fn difficulty(&self) -> Difficulty {
        self.difficulty
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn attempts_set_correctly() {
        assert_eq!(Game::<u8>::new(Difficulty::Easy).attempts_left(), Difficulty::Easy.attempts());
        assert_eq!(Game::<u8>::new(Difficulty::Medium).attempts_left(), Difficulty::Medium.attempts());
        assert_eq!(Game::<u8>::new(Difficulty::Hard).attempts_left(), Difficulty::Hard.attempts());
    }

    #[test]
    fn attempts_left_decrements() {
        let mut game = Game::<u8>::new(Difficulty::Hard);
        game.target = 0;
        game.give_guess_feedback(1);
        assert_eq!(game.attempts_left(), game.difficulty().attempts() - 1);
    }

    #[test]
    fn duplicate_guesses_dont_count() {
        let mut game = Game::<u8>::new(Difficulty::Hard);
        game.target = 0;
        for _ in 0..3 {
            game.give_guess_feedback(1);
        }
        assert_eq!(game.attempts_left(), game.difficulty().attempts() - 1);
    }

    #[test]
    fn attempts_left_is_never_negative() {
        let mut game = Game::<u8>::new(Difficulty::Hard);
        game.target = 0;
        for i in 0..game.difficulty().attempts() + 1 {
            game.give_guess_feedback(i + 1);
        }
        assert_eq!(game.attempts_left(), 0);
    }
}
