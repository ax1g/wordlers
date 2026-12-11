use rand::RngExt;
use std::error::Error;
use std::fmt;
use std::io::{self, BufRead, Write};

const MAX_GUESSES: usize = 6;
const WORD_LEN: usize = 5;
const WORDS: &[&str] = &[
    "apple", "brave", "crane", "delta", "eagle", "flame", "grape", "heart", "ivory", "jazzy",
    "knife", "lemon", "mango", "noble", "ocean", "pearl", "quiet", "river", "stone", "tiger",
    "union", "vivid", "whale", "xenon", "yield", "zebra", "amber", "beach", "cloud", "dream",
    "ember", "frost", "globe", "haven", "index", "juice", "karma", "light", "maple", "night",
    "olive", "plant", "quest", "realm", "spark", "track", "unity", "vapor", "world", "xylan",
    "yacht", "zonal", "alert", "bloom", "charm", "drift", "equal", "feast", "grain", "honor",
    "ideal", "joint", "kayak", "logic", "mirth", "nurse", "orbit", "prism", "quilt", "ridge",
    "solar", "toast", "upper", "valid", "wrist", "young", "brisk", "crisp", "dwell", "evoke",
    "float", "gleam", "hinge", "inlay", "jolly", "kneel", "lucid", "motif", "nerve", "onset",
    "poise", "rumor", "scout", "trend", "usher", "vigor", "woven", "yarns", "zesty", "flint",
];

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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LetterResult {
    Correct,
    Present,
    Absent,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum WordError {
    InvalidLength,
    NonAlphabetic,
}

impl fmt::Display for WordError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            WordError::InvalidLength => write!(f, "word must be {WORD_LEN} letters long"),
            WordError::NonAlphabetic => {
                write!(f, "word must contain only ASCII alphabetic characters")
            }
        }
    }
}

impl Error for WordError {}

impl From<WordError> for io::Error {
    fn from(err: WordError) -> Self {
        io::Error::new(io::ErrorKind::InvalidInput, err)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct GuessAttempt {
    word: String,
    result: [LetterResult; WORD_LEN],
}

fn consume(consumed: &mut [Option<char>], ch: char) {
    // HELPER FUNC: removes the value as consumed to avoid duplicate flagging as letter is present in another place
    // for example: secret word = APPLE, guess = ALLEY -> only first 'L' is flagged Present, the second is Absent.
    if let Some(pos) = consumed.iter().position(|x| *x == Some(ch)) {
        consumed[pos] = None;
    }
}

fn check_guess(secret: &str, guess: &str) -> Result<[LetterResult; WORD_LEN], WordError> {
    let cleaned_guess = &guess.trim().to_ascii_lowercase();
    is_valid_word(cleaned_guess)?;

    let cleaned_secret = &secret.trim().to_ascii_lowercase();
    is_valid_word(cleaned_secret)?;

    let mut result = [LetterResult::Absent; WORD_LEN];
    let mut consumed_secret: [Option<char>; WORD_LEN] = [None; WORD_LEN];

    for (i, ch) in cleaned_secret.chars().enumerate() {
        consumed_secret[i] = Some(ch);
    }

    // PASS 1: for correct letters
    for (idx, (s_char, g_char)) in cleaned_secret
        .chars()
        .zip(cleaned_guess.chars())
        .enumerate()
    {
        if s_char == g_char {
            result[idx] = LetterResult::Correct;
            consume(&mut consumed_secret, g_char);
        }
    }

    // PASS 2: for remainings
    for (idx, (_, g_char)) in cleaned_secret
        .chars()
        .zip(cleaned_guess.chars())
        .enumerate()
    {
        if result[idx] == LetterResult::Correct {
            continue;
        } else if consumed_secret.contains(&Some(g_char)) {
            result[idx] = LetterResult::Present;
            consume(&mut consumed_secret, g_char);
        }
    }

    Ok(result)
}

fn game_won(result: &[LetterResult]) -> bool {
    !result.is_empty() && result.iter().all(|value| *value == LetterResult::Correct)
}

fn is_valid_word(word: &str) -> Result<(), WordError> {
    if word.len() != WORD_LEN {
        return Err(WordError::InvalidLength);
    } else if word.chars().any(|ch| !ch.is_ascii_alphabetic()) {
        return Err(WordError::NonAlphabetic);
    }

    Ok(())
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
    println!("{WORD_LEN} Letters, {MAX_GUESSES} Guesses\n");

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
                "Congratulations! You won in {} guesses!\n",
                round.attempts.len()
            );
            break;
        }

        if round.attempts.len() >= MAX_GUESSES {
            println!("Game Over! You are out of guesses.");
            println!("The word was {}.\n", round.secret_word);
            break;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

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
