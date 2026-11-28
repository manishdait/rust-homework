use rand::RngExt;
use std::{cmp::Ordering, io};

fn main() {
    println!("Guessing Game");
    let secret = rand::rng().random_range(0..101);

    'loop1: loop {
        let mut guess = String::new();
        println!("Enter a number: ");
        io::stdin()
            .read_line(&mut guess)
            .expect("Unable to read user input");

        let guess: i32 = match guess.trim().parse() {
            Ok(x) => x,
            Err(err) => panic!("Error parsing the number, enter a valid number, {}", err),
        };

        match guess.cmp(&secret) {
            Ordering::Less => println!("Guess is less"),
            Ordering::Greater => println!("Guess is greater"),
            Ordering::Equal => {
                println!("You win");
                break 'loop1;
            }
        };
    }
}
