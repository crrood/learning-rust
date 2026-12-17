use std::{cmp::Ordering, io};

fn main() {
    let target_number: u8 = rand::random_range(1..10);
    println!("The target number is {target_number}");
    println!("Guess the number!");
    
    loop {
        let mut guess: String = String::new();
        io::stdin().read_line(&mut guess).expect("Failed to read line");
        let guess: u8 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Please enter a number");
                continue;
            },
        };
    
        match guess.cmp(&target_number) {
            Ordering::Less => println!("Too small!"),
            Ordering::Equal => {
                println!("That's it!");
                break;
            }
            Ordering::Greater => println!("Too big!"),
        }
    }
}
