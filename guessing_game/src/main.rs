use guessing_game::game::{self, GameStats, GuessResult};
use guessing_game::input::{self, Command};
use guessing_game::stats::{self};

fn main() {
    let mut stats: GameStats = stats::read_stats();
    println!("Current stats are:\n{stats:?}");

    let difficulty = loop {
        println!("Enter a difficulty (easy, medium, hard)");

        let input = input::get_input();
        if let Some(difficulty) = input::parse_difficulty(&input) {
            break difficulty;
        } else {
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
            Command::Guess(num) => match game.give_guess_feedback(num) {
                GuessResult::TooLow => println!("Too low!"),
                GuessResult::TooHigh => println!("Too high!"),
                GuessResult::JustRight => {
                    println!("You win!");
                    let wins = stats.wins.entry(game.difficulty()).or_insert(0);
                    *wins += 1;
                    break;
                }
                GuessResult::AlreadyGuessed => println!("You already guessed that!"),
            },
        }

        if game.attempts_left() == 0 {
            println!("Out of guesses!");
            let losses = stats.losses.entry(game.difficulty()).or_insert(0);
            *losses += 1;
            break;
        }
    }

    stats::write_stats(stats);
}
