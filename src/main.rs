use rand::RngExt;

use std::io::{self, BufRead, Write};

use wordlers::LetterResult;
use wordlers::{MAX_GUESSES, WORD_LEN, WORDS};
use wordlers::{check_guess, game_won, is_valid_word};

#[derive(Debug, Clone, PartialEq, Eq)]
struct Round {
    secret_word: &'static str,
    attempts: Vec<GuessAttempt>,
}

impl Round {
    fn new() -> Self {
        Self {
            secret_word: WORDS[rand::rng().random_range(0..WORDS.len())],
            attempts: Vec::with_capacity(MAX_GUESSES),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct GuessAttempt {
    word: String,
    result: [LetterResult; WORD_LEN],
}

fn display_guess_status(guess_attempt: &GuessAttempt) {
    let mut emoji_row = String::new();
    for guess in &guess_attempt.result {
        if guess == &LetterResult::Correct {
            emoji_row.push('🟩');
        } else if guess == &LetterResult::Present {
            emoji_row.push('🟨');
        } else {
            emoji_row.push('⬜');
        }
    }

    for ch in guess_attempt.word.chars() {
        print!("{ch} ");
    }
    println!();
    println!("{emoji_row}");
}

fn input_word() -> io::Result<String> {
    let stdin = io::stdin();
    let mut handle = stdin.lock();
    let mut input = String::new();

    loop {
        input.clear();
        if handle.read_line(&mut input)? == 0 {
            return Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "unexpected EOF on stdin",
            ));
        }

        let word = input.trim().to_ascii_lowercase();

        match is_valid_word(&word) {
            Ok(()) => return Ok(word),
            Err(err) => println!("Error: {err}\n"),
        }

        print!("Guess Again: ");
        io::stdout().flush()?;
    }
}

fn main() -> io::Result<()> {
    println!("\n==== WORDLERS ====");
    println!("{WORD_LEN} Letters, {MAX_GUESSES} Guesses");

    let mut round = Round::new();

    loop {
        print!("\n[{}] Guess a word: ", round.attempts.len() + 1);
        io::stdout().flush()?;

        let input = input_word()?;
        println!();

        let result = check_guess(round.secret_word, &input)?;
        let won = game_won(&result);

        round.attempts.push(GuessAttempt {
            word: input,
            result,
        });

        for item in &round.attempts {
            display_guess_status(item);
        }

        if won {
            println!(
                "\nCongratulations! You won in {} guesses!",
                round.attempts.len()
            );
            break;
        }

        if round.attempts.len() >= MAX_GUESSES {
            println!("\nGame Over! You are out of guesses.");
            println!("The word was {}.", round.secret_word);
            break;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use wordlers::WordError;

    #[test]
    fn validates_five_ascii_letters() {
        assert_eq!(is_valid_word("apple"), Ok(()));
        assert_eq!(is_valid_word("APPLE"), Ok(()));
        assert_eq!(is_valid_word("rust"), Err(WordError::InvalidLength));
        assert_eq!(is_valid_word("rustacean"), Err(WordError::InvalidLength));
        assert_eq!(is_valid_word("12345"), Err(WordError::NonAlphabetic));
    }

    #[test]
    fn test_game_won_on_empty_result() {
        let result = [];
        assert!(!game_won(&result))
    }

    #[test]
    fn duplicate_letters_show_absent() {
        assert_eq!(
            check_guess("apple", "alley"),
            Ok([
                LetterResult::Correct,
                LetterResult::Present,
                LetterResult::Absent,
                LetterResult::Present,
                LetterResult::Absent
            ])
        );

        assert_eq!(
            check_guess("APPLE", "PPPPP"),
            Ok([
                LetterResult::Absent,
                LetterResult::Correct,
                LetterResult::Correct,
                LetterResult::Absent,
                LetterResult::Absent
            ])
        );
    }

    #[test]
    fn validate_guess_algorithm() {
        assert_eq!(
            check_guess("APPLE", "PPPPP"),
            Ok([
                LetterResult::Absent,
                LetterResult::Correct,
                LetterResult::Correct,
                LetterResult::Absent,
                LetterResult::Absent
            ])
        );

        assert_eq!(
            check_guess("LEVEL", "LLLLL"),
            Ok([
                LetterResult::Correct,
                LetterResult::Absent,
                LetterResult::Absent,
                LetterResult::Absent,
                LetterResult::Correct
            ])
        );

        assert_eq!(
            check_guess("CRANE", "CRANE"),
            Ok([
                LetterResult::Correct,
                LetterResult::Correct,
                LetterResult::Correct,
                LetterResult::Correct,
                LetterResult::Correct
            ])
        );

        assert_eq!(
            check_guess("CRANE", "XXXXX"),
            Ok([
                LetterResult::Absent,
                LetterResult::Absent,
                LetterResult::Absent,
                LetterResult::Absent,
                LetterResult::Absent
            ])
        );
    }
}
