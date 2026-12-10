use rand::RngExt;
use std::io;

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

fn five_letter_words() -> Vec<&'static str> {
    vec![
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
    ]
}

fn check_guess(secret: &str, guess: &str) -> Vec<LetterResult> {
    let mut result = vec![LetterResult::Absent; 5];
    let mut consumed_secret: Vec<Option<char>> = secret.chars().map(Some).collect();

    // PASS 1: for correct letters
    for (idx, (s_char, g_char)) in secret.chars().zip(guess.chars()).enumerate() {
        if s_char == g_char {
            result[idx] = LetterResult::Correct;

            // removing the value as consumed to aovid duplicate flag as present
            if let Some(pos) = consumed_secret.iter().position(|x| *x == Some(g_char)) {
                consumed_secret[pos] = None;
            }
        }
    }

    for (idx, (_, g_char)) in secret.chars().zip(guess.chars()).enumerate() {
        if result[idx] == LetterResult::Correct {
            continue;
        } else if consumed_secret.contains(&Some(g_char)) {
            result[idx] = LetterResult::Present;
            // removing the value as consumed to aovid duplicate flag as present
            if let Some(pos) = consumed_secret.iter().position(|x| *x == Some(g_char)) {
                consumed_secret[pos] = None;
            }
        }
    }

    result
}

fn game_won(result: &[LetterResult]) -> bool {
    result.iter().all(|value| *value == LetterResult::Correct)
}

fn is_valid_word(word: &str) -> bool {
    word.len() == 5 && word.chars().all(|ch| ch.is_ascii_alphabetic())
}

fn display_guess_status(result: &[LetterResult]) {
    let mut s = String::new();
    for guess in result {
        if *guess == LetterResult::Correct {
            s.push_str("🟩");
        } else if *guess == LetterResult::Present {
            s.push_str("🟨");
        } else {
            s.push_str("⬜");
        }
    }

    println!("{s}");
}

fn main() -> io::Result<()> {
    println!("WORDLE-RS");

    let mut history: Vec<GuessAttempt> = Vec::new();

    let mut attempts = 0;
    let guess = 6;
    let words = five_letter_words();

    let secret_word = words[rand::rng().random_range(0..words.len())];

    loop {
        let mut input = String::new();
        println!("\nEnter a word: ");
        io::stdin().read_line(&mut input)?;
        input = input.trim().to_lowercase();

        if is_valid_word(&input) {
            attempts += 1;

            let result = check_guess(&secret_word, &input);

            history.push(GuessAttempt {
                word: input,
                result,
            });

            for item in &history {
                display_guess_status(&item.result);
            }

            let last_attempt = history.last().unwrap();

            if game_won(&last_attempt.result) {
                println!("Congratulations! You win in {attempts} guesses!");
                break;
            }

            println!("Guess: {attempts}");

            if attempts >= guess {
                println!("Game Over! You are out of guesses.");
                println!("The word was: {secret_word}");
                break;
            }
        } else {
            println!("Invalid word. Must be 5 letter alphabets.");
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
    fn validate_guess_algorithm() {
        // APPLE	ALLEY	C P A C A
        // APPLE	PPPPP	A C A A A
        // LEVEL	LLLLL	C A A A A
        // CRANE	CRANE	C C C C C
        // CRANE	XXXXX	A A A A A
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
