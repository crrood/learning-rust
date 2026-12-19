use guessing_game::{Command, Game, GuessResult, get_input, parse_difficulty, parse_guess};

fn main() {
    let difficulty = loop {
        println!("Enter a difficulty (easy, medium, hard)");

        let input = get_input();
        if let Some(difficulty) = parse_difficulty(&input) {
            break difficulty;
        }
        else {
            println!("{input} is not a valid difficulty");
        }
    };
    let mut game = Game::new(difficulty);

    println!("Guess the number!");

    loop {
        println!("{} guesses remaining", game.attempts_left());
        let input = get_input();
        let Some(command) = parse_guess(&input) else {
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
