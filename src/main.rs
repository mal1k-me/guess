use colored::Colorize;
use std::cmp::Ordering;
use std::io::{self, Write};
use std::sync::LazyLock;

static SECRET_MAX: u8 = 100;
static SECRET: LazyLock<u8> = LazyLock::new(|| rand::random_range(1..=SECRET_MAX));

fn main() {
    print!("Guess the number!");
    let _ = io::stdout().flush();
    print_secret();

    loop {
        print!("Please input your number: ");
        let _ = io::stdout().flush();

        if let Some(guess) = guess() {
            // The syntax `&*SECRET` dereferences the LazyLock to get the u8 value,
            // then takes a reference to it for the comparison.
            // - `*SECRET` dereferences the LazyLock<u8> to get the u8 value
            // - `&` takes a reference to that u8 value
            // - This is needed because cmp() expects both sides to be the same type
            match guess.cmp(&*SECRET) {
                Ordering::Less => println!("{}", "Too small!".yellow()),
                Ordering::Greater => println!("{}", "Too big!".yellow()),
                Ordering::Equal => {
                    println!("{}", "You win!".green());
                    break;
                }
            }
        }
    }
}

fn guess() -> Option<u8> {
    let mut guess = String::new();
    match io::stdin().read_line(&mut guess) {
        Ok(0) => {
            // EOF (Ctrl+D) - exit the program
            std::process::exit(0);
        }
        Ok(_) => {
            // do nothing
        }
        Err(_) => {
            eprintln!("{}", "\nFailed to read line".red());
            std::process::exit(1);
        }
    }

    let guess: u8 = match guess.trim().parse() {
        Ok(num) if num >= 1 && num <= SECRET_MAX => num,
        Ok(_) => {
            println!(
                "{}",
                format!("Please enter a valid number! (>= 1, <= {})", SECRET_MAX).red()
            );
            return None;
        }
        Err(_) => {
            println!(
                "{}",
                format!("Please enter a valid number! (>= 1, <= {})", SECRET_MAX).red()
            );
            return None;
        }
    };
    Some(guess)
}

fn print_secret() {
    let is_test = std::env::args().any(|arg| arg == "--test");
    if is_test {
        println!(
            "{}",
            format!(" (The secret number is {})", *SECRET).bright_black()
        );
    } else {
        println!();
    }
}
