use std::io::{self, BufRead, Write};

use wordlers::{GuessAttempt, Round};
use wordlers::{MAX_GUESSES, WORD_LEN};
use wordlers::{check_guess, game_won, get_emoji_status, is_valid_word};

fn input_word(buffer: &mut impl BufRead) -> io::Result<String> {
    let mut input = String::new();

    loop {
        input.clear();
        if buffer.read_line(&mut input)? == 0 {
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

fn get_spaced_string(s: &str) -> String {
    let mut spaced_word = String::from("");
    for ch in s.chars() {
        spaced_word.push(ch);
        spaced_word.push(' ');
    }
    spaced_word
}

fn main() -> io::Result<()> {
    println!("\n==== WORDLERS ====");
    println!("{WORD_LEN} Letters, {MAX_GUESSES} Guesses");

    let stdin = io::stdin();
    let mut buffer = stdin.lock();

    let mut round = Round::new();

    loop {
        print!("\n[{}] Guess a word: ", round.attempts.len() + 1);
        io::stdout().flush()?;

        let input = input_word(&mut buffer)?;
        println!();

        let result = check_guess(round.secret_word, &input)?;
        let won = game_won(&result);

        round.attempts.push(GuessAttempt {
            word: input,
            result,
        });

        for item in &round.attempts {
            let emoji = get_emoji_status(item);
            let word = get_spaced_string(&item.word);
            println!("{word}");
            println!("{emoji}");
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
    use std::io::Cursor;

    #[test]
    fn test_input_works() {
        let mut buffer = Cursor::new("apple");
        assert_eq!(input_word(&mut buffer).unwrap(), "apple");
    }

    #[test]
    fn test_eof_input() {
        let mut buffer = Cursor::new("");
        let err = input_word(&mut buffer).unwrap_err();

        assert_eq!(err.kind(), io::ErrorKind::UnexpectedEof);
    }

    #[test]
    fn test_input_retries_until_valid() {
        let mut buf = Cursor::new("d\napple\n");

        assert_eq!(input_word(&mut buf).unwrap(), "apple");
    }
}
