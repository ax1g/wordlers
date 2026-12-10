use rand::RngExt;
use std::io;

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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LetterResult {
    Correct,
    Present,
    Absent,
}

struct GuessAttempt {
    word: String,
    result: Vec<LetterResult>,
}

fn consume(consumed: &mut [Option<char>], ch: char) {
    // HELPER FUNC: removes the value as consumed to avoid duplicate flagging as letter is present in another place
    // for example: secret word = APPLE, guess = ALLEY -> only first 'L' is flagged Present, the second is Absent.
    if let Some(pos) = consumed.iter().position(|x| *x == Some(ch)) {
        consumed[pos] = None;
    }
}

fn check_guess(secret: &str, guess: &str) -> Vec<LetterResult> {
    // sanitize and validate the words
    let guess = &guess.trim().to_lowercase();
    let secret = &secret.trim().to_lowercase();
    if !(is_valid_word(secret) && is_valid_word(guess)) {
        panic!("Unwanted behavior occurred!");
    }

    let mut result = vec![LetterResult::Absent; WORD_LEN];
    let mut consumed_secret: Vec<Option<char>> = secret.chars().map(Some).collect();

    // PASS 1: for correct letters
    for (idx, (s_char, g_char)) in secret.chars().zip(guess.chars()).enumerate() {
        if s_char == g_char {
            result[idx] = LetterResult::Correct;
            consume(&mut consumed_secret, g_char);
        }
    }

    // PASS 2: for remainings
    for (idx, (_, g_char)) in secret.chars().zip(guess.chars()).enumerate() {
        if result[idx] == LetterResult::Correct {
            continue;
        } else if consumed_secret.contains(&Some(g_char)) {
            result[idx] = LetterResult::Present;
            consume(&mut consumed_secret, g_char);
        }
    }

    result
}

fn game_won(result: &[LetterResult]) -> bool {
    !result.is_empty() && result.iter().all(|value| *value == LetterResult::Correct)
}

fn is_valid_word(word: &str) -> bool {
    word.len() == WORD_LEN && word.chars().all(|ch| ch.is_ascii_alphabetic())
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

fn input_word() -> String {
    loop {
        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("couldn't read input.");

        input = input.trim().to_lowercase();
        if is_valid_word(&input) {
            return input;
        } else {
            println!("Invalid word. Must be 5 letters.\n");
            println!("Guess Again: ");
        }
    }
}

fn main() -> io::Result<()> {
    println!("\n=== WORDLE-RS ===");
    println!("{} Letters, {} Guesses\n", WORD_LEN, MAX_GUESSES);

    let mut history: Vec<GuessAttempt> = Vec::new();

    let secret_word = WORDS[rand::rng().random_range(0..WORDS.len())];

    loop {
        println!("\n[{}] Guess a word: ", history.len() + 1);
        let input = input_word();
        println!();

        let result = check_guess(secret_word, &input);
        let won = game_won(&result);

        history.push(GuessAttempt {
            word: input,
            result,
        });

        for item in &history {
            display_guess_status(item);
        }

        if won {
            println!("Congratulations! You won in {} guesses!\n", history.len());
            break;
        }

        if history.len() >= MAX_GUESSES {
            println!("Game Over! You are out of guesses.");
            println!("The word was {secret_word}.\n");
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
        assert!(is_valid_word("apple"));
        assert!(is_valid_word("APPLE"));
        assert!(!is_valid_word("rust"));
        assert!(!is_valid_word("rustacean"));
        assert!(!is_valid_word("12345"));
        assert!(!is_valid_word("abc@#"));
    }

    #[test]
    fn test_game_won_on_empty_result() {
        let result = [];
        assert!(!game_won(&result))
    }

    #[test]
    fn validate_guess_algorithm() {
        assert_eq!(
            check_guess("apple", "alley"),
            [
                LetterResult::Correct,
                LetterResult::Present,
                LetterResult::Absent,
                LetterResult::Present,
                LetterResult::Absent
            ]
        );

        assert_eq!(
            check_guess("APPLE", "PPPPP"),
            [
                LetterResult::Absent,
                LetterResult::Correct,
                LetterResult::Correct,
                LetterResult::Absent,
                LetterResult::Absent
            ]
        );

        assert_eq!(
            check_guess("LEVEL", "LLLLL"),
            [
                LetterResult::Correct,
                LetterResult::Absent,
                LetterResult::Absent,
                LetterResult::Absent,
                LetterResult::Correct
            ]
        );

        assert_eq!(
            check_guess("CRANE", "CRANE"),
            [
                LetterResult::Correct,
                LetterResult::Correct,
                LetterResult::Correct,
                LetterResult::Correct,
                LetterResult::Correct
            ]
        );

        assert_eq!(
            check_guess("CRANE", "XXXXX"),
            [
                LetterResult::Absent,
                LetterResult::Absent,
                LetterResult::Absent,
                LetterResult::Absent,
                LetterResult::Absent
            ]
        );
    }
}
