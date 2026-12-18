use std::{cmp::Ordering, io};

use rand::random_range;

fn main() {
    const MAX_DIFFICULTY: u8 = 5;
    let difficulty = loop {
        println!("Select a difficulty (1-{MAX_DIFFICULTY})");
        let input = read_number();
        if (1..=MAX_DIFFICULTY).contains(&input) {
            break input;
        }
    };

    let target_number = random_range(1..difficulty * 20);
    println!("The target number is {target_number}"); // For debugging
    println!("Guess the number!");

    loop {
        if give_guess_feedback(read_number(), target_number) {
            break;
        }
    }
}

fn read_number() -> u8 {
    loop {
        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read line");
        match input.trim().parse() {
            Ok(num) => break num,
            Err(_) => println!("Please enter a number")
        };
    }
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
