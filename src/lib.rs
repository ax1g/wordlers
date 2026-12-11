use std::error::Error;
use std::fmt;
use std::io;

pub const MAX_GUESSES: usize = 6;
pub const WORD_LEN: usize = 5;
pub const WORDS: &[&str] = &[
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
pub enum LetterResult {
    Correct,
    Present,
    Absent,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WordError {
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

pub fn is_valid_word(word: &str) -> Result<(), WordError> {
    if word.len() != WORD_LEN {
        return Err(WordError::InvalidLength);
    } else if word.chars().any(|ch| !ch.is_ascii_alphabetic()) {
        return Err(WordError::NonAlphabetic);
    }

    Ok(())
}

pub fn game_won(result: &[LetterResult]) -> bool {
    !result.is_empty() && result.iter().all(|value| *value == LetterResult::Correct)
}
