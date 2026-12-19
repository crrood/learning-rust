use std::cmp::Ordering;

use rand::random_range;

pub enum Difficulty {
    Easy,
    Medium,
    Hard,
}

pub enum GuessResult {
    TooLow,
    TooHigh,
    JustRight,
}

pub struct Game {
    target: u8,
    attempts_left: u8,
}

impl Game {
    pub fn new(difficulty: Difficulty) -> Self {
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

    pub fn give_guess_feedback(&mut self, guess: u8) -> GuessResult {
        self.attempts_left = self.attempts_left.saturating_sub(1);
        match guess.cmp(&self.target) {
            Ordering::Less => GuessResult::TooLow,
            Ordering::Equal => GuessResult::JustRight,
            Ordering::Greater => GuessResult::TooHigh,
        }
    }

    pub fn attempts_left(&self) -> u8 {
        self.attempts_left
    }
}
