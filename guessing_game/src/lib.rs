mod game;
mod input;
pub use game::{Difficulty, GuessResult, Game};
pub use input::{Command, get_input, parse_difficulty, parse_guess};
