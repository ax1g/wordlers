use rand::RngExt;
use serde::Deserialize;
use serde::Serialize;
use std::error::Error;
use std::fmt;
use std::fs::File;
use std::io;
use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::sync::OnceLock;

pub const FILENAME: &str = "history.jsonl";
pub const MAX_GUESSES: usize = 6;
pub const WORD_LEN: usize = 5;
pub const WORDS_RAW: &str = include_str!("../data/words.txt");

static WORDS: OnceLock<Vec<&str>> = OnceLock::new();

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Round {
    pub secret_word: &'static str,
    pub attempts: Vec<GuessAttempt>,
}

impl Round {
    pub fn new() -> Self {
        let list = words();

        Self {
            secret_word: list[rand::rng().random_range(0..list.len())],
            attempts: Vec::with_capacity(MAX_GUESSES),
        }
    }
}

impl Default for Round {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LetterResult {
    Correct,
    Present,
    Absent,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuessAttempt {
    pub word: String,
    pub result: [LetterResult; WORD_LEN],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WordError {
    InvalidLength,
    NonAlphabetic,
    NotInDictionary,
}

impl fmt::Display for WordError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            WordError::InvalidLength => write!(f, "word must be {WORD_LEN} letters long"),
            WordError::NonAlphabetic => {
                write!(f, "word must contain only ASCII alphabetic characters")
            }
            WordError::NotInDictionary => {
                write!(f, "word must be in dictionary")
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

#[derive(Debug, Deserialize, Serialize, PartialEq, Eq, Clone)]
pub struct HistoryEntry {
    pub date: String,
    pub secret_word: String,
    pub won: bool,
    pub guess_words: Vec<String>,
    pub emoji_grid: String,
}

pub fn today() -> String {
    chrono::Local::now().format("%Y-%m-%d").to_string()
}

pub fn append_history_entry(writer: &mut impl Write, entry: &HistoryEntry) -> io::Result<()> {
    let json_str = serde_json::to_string(entry)?;
    writeln!(writer, "{json_str}")?;

    Ok(())
}

pub fn load_history(reader: impl BufRead) -> io::Result<Vec<HistoryEntry>> {
    let mut entries = Vec::new();

    for line in reader.lines() {
        let line = line?;

        if line.trim().is_empty() {
            continue;
        }

        let entry: HistoryEntry = serde_json::from_str(&line)?;
        entries.push(entry)
    }

    Ok(entries)
}

pub fn load_history_file(path: &Path) -> io::Result<Vec<HistoryEntry>> {
    match File::open(path) {
        Ok(file) => load_history(BufReader::new(file)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(e) => Err(e),
    }
}

pub fn format_history(entries: &[HistoryEntry]) -> String {
    let mut display_string = String::new();

    for (index, entry) in entries.iter().enumerate() {
        let date = &entry.date;
        let secret_word = &entry.secret_word;
        let count = entry.guess_words.len();
        let status = if entry.won { "won" } else { "lost" };

        if index > 0 {
            display_string.push_str("\n\n");
            display_string.push_str("--------------------------");
            display_string.push_str("\n\n");
        }

        let combined = format!("{date} {secret_word} {status} in {count}\n");
        display_string.push_str(&combined);
        display_string.push_str(&entry.emoji_grid);
    }

    display_string
}

fn dictionary(content: &str) -> Vec<&str> {
    let mut words = Vec::new();
    for word in content.lines() {
        words.push(word);
    }
    words
}

fn words() -> &'static [&'static str] {
    WORDS.get_or_init(|| dictionary(WORDS_RAW))
}

pub fn read_line(buffer: &mut impl BufRead) -> io::Result<String> {
    let mut input = String::new();

    input.clear();
    if buffer.read_line(&mut input)? == 0 {
        return Err(io::Error::new(
            io::ErrorKind::UnexpectedEof,
            "unexpected EOF on stdin",
        ));
    }

    let word = input.trim().to_ascii_lowercase();
    Ok(word)
}

pub fn clear_screen() -> io::Result<()> {
    let mut stdout = io::stdout();
    // \x1b[2J  : clear visible screen
    // \x1b[3J  : clear scrollback buffer (optional)
    // \x1b[H   : move cursor to top-left (row 1, col 1)
    write!(stdout, "\x1b[2J\x1b[3J\x1b[H")?;
    stdout.flush()
}

pub fn pause(buffer: &mut impl BufRead) -> io::Result<()> {
    let mut stdout = io::stdout();
    print!("Press Enter to continue...");
    stdout.flush()?;

    let mut input = String::new();
    buffer.read_line(&mut input)?;
    Ok(())
}

pub fn is_valid_word(word: &str) -> Result<(), WordError> {
    if word.len() != WORD_LEN {
        return Err(WordError::InvalidLength);
    } else if word.chars().any(|ch| !ch.is_ascii_alphabetic()) {
        return Err(WordError::NonAlphabetic);
    }

    Ok(())
}

pub fn is_real_word(word: &str) -> bool {
    words().contains(&word)
}

pub fn game_won(result: &[LetterResult]) -> bool {
    !result.is_empty() && result.iter().all(|value| *value == LetterResult::Correct)
}

pub fn get_spaced_string(s: &str) -> String {
    let mut spaced_word = String::from("");
    for ch in s.chars() {
        spaced_word.push(ch);
        spaced_word.push(' ');
    }
    spaced_word
}

pub fn get_emoji_status(result: &[LetterResult]) -> String {
    let mut emoji_row = String::new();
    for guess in result {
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

pub fn get_emoji_board(attempts: &[GuessAttempt]) -> String {
    let mut board = String::new();
    for (index, attempt) in attempts.iter().enumerate() {
        if index > 0 {
            board.push('\n');
        }
        board.push_str(&get_emoji_status(&attempt.result));
    }
    board
}

fn consume(consumed: &mut [Option<char>], ch: char) {
    // HELPER FUNC: removes the value as consumed to avoid duplicate flagging as letter is present in another place
    // for example: secret word = APPLE, guess = ALLEY -> only first 'L' is flagged Present, the second is Absent.
    if let Some(pos) = consumed.iter().position(|x| *x == Some(ch)) {
        consumed[pos] = None;
    }
}

pub fn check_guess(secret: &str, guess: &str) -> Result<[LetterResult; WORD_LEN], WordError> {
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

#[cfg(test)]
mod tests {

    use super::*;
    use std::io::Cursor;

    #[test]
    fn today_returns_yyyy_mm_dd() {
        use chrono::NaiveDate;

        let is_yyyy_mm_dd = |s: &str| -> bool {
            let b = s.as_bytes();
            b.len() == 10
                && b[4] == b'-'
                && b[7] == b'-'
                && b[0..4].iter().all(u8::is_ascii_digit)
                && b[5..7].iter().all(u8::is_ascii_digit)
                && b[8..10].iter().all(u8::is_ascii_digit)
                && NaiveDate::parse_from_str(s, "%Y-%m-%d").is_ok()
        };

        assert!(!is_yyyy_mm_dd("26-12-12"));
        assert!(!is_yyyy_mm_dd("2026-02-30"));
        assert!(is_yyyy_mm_dd(&today().to_string()));
    }

    #[test]
    fn test_missing_path_returns_empty_vec_on_loading_history() {
        let fake_path = Path::new("/non_existing/data.txt");
        assert_eq!(load_history_file(fake_path).unwrap(), vec![]);
    }

    #[test]
    fn test_pause_screen() {
        let text = "\n";
        let mut cursor = Cursor::new(text);

        assert_eq!(pause(&mut cursor).unwrap(), ());
    }

    #[test]
    fn test_read_line_input() {
        let text = "    hi \n";
        let mut cursor = Cursor::new(text);

        assert_eq!(read_line(&mut cursor).unwrap(), "hi");
    }

    #[test]
    fn validates_five_ascii_letters() {
        assert_eq!(is_valid_word("apple"), Ok(()));
        assert_eq!(is_valid_word("APPLE"), Ok(()));
        assert_eq!(is_valid_word("rust"), Err(WordError::InvalidLength));
        assert_eq!(is_valid_word("rustacean"), Err(WordError::InvalidLength));
        assert_eq!(is_valid_word("12345"), Err(WordError::NonAlphabetic));
    }

    #[test]
    fn test_history_entry() {
        let entry = HistoryEntry {
            date: "2026-12-12".to_string(),
            secret_word: "water".to_string(),
            won: true,
            guess_words: vec![
                "apple".to_string(),
                "crane".to_string(),
                "water".to_string(),
            ],
            emoji_grid: "🟨⬜⬜⬜🟨\n⬜🟨🟨⬜🟨\n🟩🟩🟩🟩🟩".to_string(),
        };

        let json_str = serde_json::to_string(&entry).unwrap();
        let parsed: HistoryEntry = serde_json::from_str(&json_str).unwrap();

        assert_eq!(entry, parsed);
    }

    #[test]
    fn test_append_history() {
        let entry1 = HistoryEntry {
            date: "2026-12-12".to_string(),
            secret_word: "water".to_string(),
            won: true,
            guess_words: vec![
                "apple".to_string(),
                "crane".to_string(),
                "water".to_string(),
            ],
            emoji_grid: "🟨⬜⬜⬜🟨\n⬜🟨🟨⬜🟨\n🟩🟩🟩🟩🟩".to_string(),
        };

        let entry2 = HistoryEntry {
            date: "2026-12-15".to_string(),
            secret_word: "zones".to_string(),
            won: false,
            guess_words: vec![
                "apple".to_string(),
                "brave".to_string(),
                "crane".to_string(),
                "delta".to_string(),
                "eagle".to_string(),
                "flame".to_string(),
            ],
            emoji_grid: "⬜⬜⬜⬜🟨\n⬜⬜⬜⬜🟨\n⬜⬜⬜🟨🟨\n⬜🟨⬜⬜⬜\n🟨⬜⬜⬜⬜\n⬜⬜⬜⬜🟨"
                .to_string(),
        };

        let mut buf = Vec::new();

        assert_eq!(append_history_entry(&mut buf, &entry1).unwrap(), ());
        assert_eq!(append_history_entry(&mut buf, &entry2).unwrap(), ());

        let content = String::from_utf8(buf).unwrap();
        let lines: Vec<&str> = content.lines().collect();

        let parsed_entry1: HistoryEntry = serde_json::from_str(lines.first().unwrap()).unwrap();
        let parsed_entry2: HistoryEntry = serde_json::from_str(lines.last().unwrap()).unwrap();

        assert!(content.lines().count() == 2);
        assert_eq!(entry1, parsed_entry1);
        assert_eq!(entry2, parsed_entry2);
    }

    #[test]
    fn test_load_history() {
        let entry1 = HistoryEntry {
            date: "2026-12-12".to_string(),
            secret_word: "water".to_string(),
            won: true,
            guess_words: vec![
                "apple".to_string(),
                "crane".to_string(),
                "water".to_string(),
            ],
            emoji_grid: "🟨⬜⬜⬜🟨\n⬜🟨🟨⬜🟨\n🟩🟩🟩🟩🟩".to_string(),
        };

        let entry2 = HistoryEntry {
            date: "2026-12-15".to_string(),
            secret_word: "zones".to_string(),
            won: false,
            guess_words: vec![
                "apple".to_string(),
                "brave".to_string(),
                "crane".to_string(),
                "delta".to_string(),
                "eagle".to_string(),
                "flame".to_string(),
            ],
            emoji_grid: "⬜⬜⬜⬜🟨\n⬜⬜⬜⬜🟨\n⬜⬜⬜🟨🟨\n⬜🟨⬜⬜⬜\n🟨⬜⬜⬜⬜\n⬜⬜⬜⬜🟨"
                .to_string(),
        };

        let text = r#"{"date":"2026-12-12","secret_word":"water","won":true,"guess_words":["apple","crane","water"],"emoji_grid":"🟨⬜⬜⬜🟨\n⬜🟨🟨⬜🟨\n🟩🟩🟩🟩🟩"}
        {"date":"2026-12-15","secret_word":"zones","won":false,"guess_words":["apple","brave","crane","delta","eagle","flame"],"emoji_grid":"⬜⬜⬜⬜🟨\n⬜⬜⬜⬜🟨\n⬜⬜⬜🟨🟨\n⬜🟨⬜⬜⬜\n🟨⬜⬜⬜⬜\n⬜⬜⬜⬜🟨"}"#;

        let loaded = load_history(Cursor::new(text)).unwrap();
        assert_eq!(loaded, vec![entry1, entry2]);
    }

    #[test]
    fn test_history_display_format() {
        let entry = [HistoryEntry {
            date: "2026-12-12".to_string(),
            secret_word: "water".to_string(),
            won: true,
            guess_words: vec![
                "apple".to_string(),
                "crane".to_string(),
                "water".to_string(),
            ],
            emoji_grid: "🟨⬜⬜⬜🟨\n⬜🟨🟨⬜🟨\n🟩🟩🟩🟩🟩".to_string(),
        }];

        let text = "2026-12-12 water won in 3\n\n🟨⬜⬜⬜🟨\n⬜🟨🟨⬜🟨\n🟩🟩🟩🟩🟩";

        assert_eq!(format_history(&entry), text);
    }

    #[test]
    fn test_not_in_dictionary_display_message() {
        assert_eq!(
            WordError::NotInDictionary.to_string(),
            "word must be in dictionary"
        );
    }

    #[test]
    fn test_dictionary_fetch_from_file() {
        let words = words();

        assert_eq!(words.len(), 4502);
        assert_eq!(words.first(), Some(&"aaron"));
    }

    #[test]
    fn test_real_word() {
        let word1 = "brave";
        let word2 = "zzzzz";

        assert!(is_real_word(word1));
        assert!(!is_real_word(word2));
    }

    #[test]
    fn test_game_won_on_empty_result() {
        let result = [];
        assert!(!game_won(&result))
    }

    #[test]
    fn test_emoji_row_display_correctly() {
        let result = [
            LetterResult::Correct,
            LetterResult::Present,
            LetterResult::Absent,
            LetterResult::Present,
            LetterResult::Absent,
        ];

        assert_eq!(get_emoji_status(&result), "🟩🟨⬜🟨⬜");
    }

    #[test]
    fn test_emoji_board() {
        let attempts = [
            GuessAttempt {
                word: String::from("water"),
                result: [
                    LetterResult::Correct,
                    LetterResult::Present,
                    LetterResult::Absent,
                    LetterResult::Present,
                    LetterResult::Absent,
                ],
            },
            GuessAttempt {
                word: String::from("zones"),
                result: [
                    LetterResult::Correct,
                    LetterResult::Correct,
                    LetterResult::Absent,
                    LetterResult::Correct,
                    LetterResult::Present,
                ],
            },
        ];

        assert_eq!(get_emoji_board(&attempts), "🟩🟨⬜🟨⬜\n🟩🟩⬜🟩🟨");
    }

    #[test]
    fn test_spaced_word_display_correctly() {
        let guess_attempt = GuessAttempt {
            word: String::from("water"),
            result: [
                LetterResult::Correct,
                LetterResult::Present,
                LetterResult::Absent,
                LetterResult::Present,
                LetterResult::Absent,
            ],
        };

        assert_eq!(get_spaced_string(&guess_attempt.word), "w a t e r ");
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
