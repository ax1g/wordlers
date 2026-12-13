use std::fs::OpenOptions;
use std::io::{self, BufRead, Write, stdout};
use std::path::Path;

use wordlers::{FILENAME, MAX_GUESSES, format_history, load_history_file};
use wordlers::{GuessAttempt, HistoryEntry, Round, WordError, append_history_entry, today};
use wordlers::{
    check_guess, clear_screen, game_won, get_emoji_board, get_emoji_status, get_spaced_string,
    is_real_word, is_valid_word, pause, read_line,
};

fn input_word(buffer: &mut impl BufRead) -> io::Result<String> {
    loop {
        let word = read_line(buffer)?;

        match is_valid_word(&word) {
            Ok(()) => {
                if !is_real_word(&word) {
                    println!("Error: {}\n", WordError::NotInDictionary);
                } else {
                    return Ok(word);
                }
            }
            Err(err) => println!("Error: {err}\n"),
        }

        print!("Guess Again: ");
        io::stdout().flush()?;
    }
}

fn save_game(round: &Round, won: bool) -> io::Result<()> {
    let guess_words = round
        .attempts
        .iter()
        .map(|attempt| attempt.word.clone())
        .collect();

    let entry = HistoryEntry {
        date: today(),
        secret_word: round.secret_word.to_string(),
        won,
        guess_words,
        emoji_grid: get_emoji_board(&round.attempts),
    };

    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(FILENAME)?;

    append_history_entry(&mut file, &entry)?;

    Ok(())
}

fn play_round(buffer: &mut impl BufRead) -> io::Result<()> {
    let mut round = Round::new();

    loop {
        println!();
        print!("[{}] Guess a word: ", round.attempts.len() + 1);
        io::stdout().flush()?;

        let input = input_word(buffer)?;
        println!();

        let result = check_guess(round.secret_word, &input)?;
        let won = game_won(&result);

        round.attempts.push(GuessAttempt {
            word: input,
            result,
        });

        for item in &round.attempts {
            let word = get_spaced_string(&item.word);
            let emoji = get_emoji_status(&item.result);
            println!("{word}");
            println!("{emoji}");
        }

        if won {
            println!();
            println!(
                "Congratulations! You won in {} guesses!",
                round.attempts.len()
            );
            println!();
            println!("{}", get_emoji_board(&round.attempts));
            println!();

            if let Err(e) = save_game(&round, won) {
                eprintln!("Warning: could not save history: {e}");
            } else {
                println!("Saved locally!");
            }

            pause(buffer)?;
            break;
        }

        if round.attempts.len() >= MAX_GUESSES {
            println!();
            println!("Game Over! You are out of guesses.");
            println!("The word was {}.", round.secret_word);
            println!();
            println!("{}", get_emoji_board(&round.attempts));
            println!();

            if let Err(e) = save_game(&round, false) {
                eprintln!("Warning: could not save history: {e}");
            } else {
                println!("Saved locally!");
            }

            pause(buffer)?;
            break;
        }
    }

    Ok(())
}

fn menu() -> io::Result<()> {
    clear_screen()?;
    println!("--- Wordlers ---");
    println!();
    println!("Press 1 to START a game");
    println!("Press 2 to view your GAME HISTORY");
    println!("Press 0 to EXIT");
    println!();
    Ok(())
}

fn get_menu_choice(buffer: &mut impl BufRead) -> io::Result<u8> {
    print!("Enter a number: ");
    stdout().flush()?;

    loop {
        let input = read_line(buffer)?;

        match input.parse::<u8>() {
            Ok(val @ 0..=2) => return Ok(val),
            _ => {
                println!("Error: invalid choice");
                println!();
                println!("Enter Again: ");
            }
        }
    }
}

fn play(buffer: &mut impl BufRead) -> io::Result<()> {
    loop {
        menu()?;

        let choice = get_menu_choice(buffer)?;

        match choice {
            0 => {
                clear_screen()?;
                println!("--- Wordlers ---");
                println!();
                println!("See you later. Alligator!");
                break;
            }

            1 => {
                clear_screen()?;
                println!("--- Wordlers ---");
                play_round(buffer)?
            }

            2 => {
                clear_screen()?;
                println!("--- Wordlers ---");
                println!();

                let history_entry = load_history_file(Path::new(FILENAME));

                match history_entry {
                    Ok(entries) => {
                        if entries.is_empty() {
                            println!("no games yet");
                        } else {
                            println!("{}", format_history(&entries));
                        }
                    }

                    Err(e) => eprintln!("Error: {e}"),
                }

                println!();
                pause(buffer)?;
            }

            _ => {
                println!("Oops! something went wrong!!");
            }
        }
    }

    Ok(())
}

fn main() -> io::Result<()> {
    let stdin = io::stdin();
    let mut buffer = stdin.lock();

    play(&mut buffer)?;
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
    fn test_menu_choice() {
        let text = "8\nx\n2";
        let mut buf = Cursor::new(text);

        assert_eq!(get_menu_choice(&mut buf).unwrap(), 2);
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

    #[test]
    fn test_invalid_non_dictionary_word() {
        let mut buf = Cursor::new("zzzzz\nwater\n");

        assert_eq!(input_word(&mut buf).unwrap(), "water");
    }
}
