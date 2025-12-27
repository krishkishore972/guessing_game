use std::{cmp::Ordering, io};
use rand::Rng;

fn main(){
    println!("Lets play a guessing game");
    let secret_number = rand::rng().random_range(1..=100);
    println!("{}",secret_number);
    loop {
        println!("please input your guess");
        let mut guess = String::new();
        io::stdin()
        .read_line(&mut guess)
        .expect("failed to read line");

        let guess:u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };

        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Too small"),
            Ordering::Greater => println!("Too big"),
            Ordering::Equal => {
                println!("you win!");
                break;
            }
        }
    }
}

