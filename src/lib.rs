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
