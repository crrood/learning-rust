use guessing_game::game::{self, GuessResult};
use guessing_game::input::{self, Command};

fn main() {
    let difficulty = loop {
        println!("Enter a difficulty (easy, medium, hard)");

        let input = input::get_input();
        if let Some(difficulty) = input::parse_difficulty(&input) {
            break difficulty;
        }
        else {
            println!("{input} is not a valid difficulty");
        }
    };
    let mut game = game::Game::new(difficulty);

    println!("Guess the number!");

    loop {
        println!("{} guesses remaining", game.attempts_left());
        let input = input::get_input();
        let Some(command) = input::parse_guess(&input) else {
            println!("{input} is not a valid command");
            continue;
        };

        match command {
            Command::Hint => println!("Keep guessing!"),
            Command::Quit => break,
            Command::Guess(num) => {
                match game.give_guess_feedback(num) {
                    GuessResult::TooLow => println!("Too low!"),
                    GuessResult::TooHigh => println!("Too high!"),
                    GuessResult::JustRight => {
                        println!("You win!");
                        break;
                    },
                }
            }
        }

        if game.attempts_left() == 0 {
            println!("Out of guesses!");
            break;
        }
    }
}
