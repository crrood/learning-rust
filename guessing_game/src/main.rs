use std::{cmp::Ordering, io};

use rand::random_range;

fn main() {
    const MAX_DIFFICULTY: u8 = 5;
    let difficulty = loop {
        println!("Select a difficulty (1-{MAX_DIFFICULTY})");
        let input = parse_input();
        if (1..=MAX_DIFFICULTY).contains(&input) {
            break input;
        }
    };

    let target_number = random_range(1..=difficulty * 20);
    println!("The target number is {target_number}"); // For debugging
    println!("Guess the number!");

    loop {
        if give_guess_feedback(parse_input(), target_number) {
            break;
        }
    }
}

fn parse_input() -> u8 {
    loop {
        let input = get_input();
        match input.trim() {
            "hint" => println!("Keep guessing!"),
            "quit" => std::process::exit(0),
            other => match other.parse::<u8>() {
                Ok(num) => break num,
                Err(_) => println!("Please enter a number"),
            },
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

fn give_guess_feedback(guess: u8, target: u8) -> bool {
    match guess.cmp(&target) {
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
