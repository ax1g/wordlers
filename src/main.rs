use std::io::{self, BufRead, Write};

use wordlers::{GuessAttempt, LetterResult, Round};
use wordlers::{MAX_GUESSES, WORD_LEN};
use wordlers::{check_guess, game_won, is_valid_word};

fn get_emoji_status(guess_attempt: &GuessAttempt) -> String {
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

    emoji_row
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
            let emoji = get_emoji_status(item);

            for ch in item.word.chars() {
                print!("{ch} ");
            }

            println!();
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
