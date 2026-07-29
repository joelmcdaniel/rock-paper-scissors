use crate::{capitalize, determine_winner, is_valid_choice, Outcome};

#[test]
fn test_determine_winner_user_wins() {
    assert_eq!(determine_winner("rock", "scissors"), Outcome::Win);
    assert_eq!(determine_winner("paper", "rock"), Outcome::Win);
    assert_eq!(determine_winner("scissors", "paper"), Outcome::Win);
}

#[test]
fn test_determine_winner_ties() {
    assert_eq!(determine_winner("rock", "rock"), Outcome::Tie);
    assert_eq!(determine_winner("paper", "paper"), Outcome::Tie);
    assert_eq!(determine_winner("scissors", "scissors"), Outcome::Tie);
}

#[test]
fn test_determine_winner_user_loses() {
    assert_eq!(determine_winner("scissors", "rock"), Outcome::Lose);
    assert_eq!(determine_winner("rock", "paper"), Outcome::Lose);
    assert_eq!(determine_winner("paper", "scissors"), Outcome::Lose);
}

#[test]
fn test_capitalize_basic_words() {
    assert_eq!(capitalize("rock"), "Rock");
    assert_eq!(capitalize("paper"), "Paper");
    assert_eq!(capitalize("scissors"), "Scissors");
}

#[test]
fn test_capitalize_empty_string() {
    assert_eq!(capitalize(""), "");
}

#[test]
fn test_capitalize_already_capitalized() {
    assert_eq!(capitalize("Rock"), "Rock");
}

#[test]
fn test_is_valid_choice_accepts_known_choices() {
    assert!(is_valid_choice("rock"));
    assert!(is_valid_choice("paper"));
    assert!(is_valid_choice("scissors"));
}

#[test]
fn test_is_valid_choice_rejects_unknown_word() {
    assert!(!is_valid_choice("lizard"));
}

#[test]
fn test_is_valid_choice_rejects_empty_string() {
    assert!(!is_valid_choice(""));
}

#[test]
fn test_is_valid_choice_is_case_insensitive() {
    assert!(is_valid_choice("ROCK"));
    assert!(is_valid_choice("Paper"));
}

#[test]
fn test_outcome_display_messages() {
    assert_eq!(Outcome::Win.to_string(), "You win!");
    assert_eq!(Outcome::Tie.to_string(), "It's a tie!");
    assert_eq!(Outcome::Lose.to_string(), "You lose!");
}
