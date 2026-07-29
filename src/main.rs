#[cfg(test)]
mod tests;

use rand::seq::SliceRandom;
use std::fmt;
use std::io::{self, Write};

const CHOICES: [&str; 3] = ["rock", "paper", "scissors"];

#[derive(Debug, PartialEq, Eq)]
enum Outcome {
    Win,
    Tie,
    Lose,
}

impl fmt::Display for Outcome {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            Outcome::Win => "You win!",
            Outcome::Tie => "It's a tie!",
            Outcome::Lose => "You lose!",
        };
        write!(f, "{}", message)
    }
}

fn main() {
    println!("Let's play rock-paper-scissors!");
    let mut rng = rand::thread_rng();

    loop {
        println!("Enter your choice (rock, paper, or scissors):");
        print!("> ");
        io::stdout().flush().unwrap();
        let mut user_choice = String::new();
        io::stdin().read_line(&mut user_choice).unwrap();
        let user_choice = user_choice.trim().to_lowercase();
        if !is_valid_choice(&user_choice) {
            println!("Invalid choice. Please enter rock, paper, or scissors.");
            continue;
        }
        let computer_choice = CHOICES.choose(&mut rng).unwrap();
        println!("You chose: {}", capitalize(&user_choice));
        println!("Computer chose: {}", capitalize(computer_choice));

        let result = determine_winner(&user_choice, computer_choice);
        println!("{}", result);

        if let Outcome::Win = result {
            println!("Congratulations! {}", Outcome::Win);
            break;
        }
    }
}

fn is_valid_choice(s: &str) -> bool {
    CHOICES.contains(&s.to_lowercase().as_str())
}

fn capitalize(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        None => String::new(),
        Some(first) => first.to_uppercase().to_string() + chars.as_str(),
    }
}

fn determine_winner(user_choice: &str, computer_choice: &str) -> Outcome {
    match (user_choice, computer_choice) {
        ("rock", "scissors") | ("paper", "rock") | ("scissors", "paper") => Outcome::Win,
        ("rock", "rock") | ("paper", "paper") | ("scissors", "scissors") => Outcome::Tie,
        _ => Outcome::Lose,
    }
}
